# Записи 170001–171000

[По модулям](README.md) · [Предыдущий том](symbols-0170.md) · [Следующий том](symbols-0172.md)

<a id="sym-170001"></a>

## UAssetDefinition_FontFace::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FontFace::GetAssetClass() const
```

Возвращает результат UFontFace::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UFontFace::StaticClass()
```

<a id="sym-170002"></a>

## UAssetDefinition_FontFace::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FontFace::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::UI };
23 Возвращает Categories
```

<a id="sym-170003"></a>

## UAssetDefinition_FontFace::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 25 · function

```
FAssetSupportResponse UAssetDefinition_FontFace::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-170004"></a>

## UAssetDefinition_FontFace::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_FontFace::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169994)

<a id="sym-170005"></a>

## UAssetDefinition_FontFace::CanExecuteReimport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 35 · prototype

```
bool UAssetDefinition_FontFace::CanExecuteReimport(const TArray<TWeakObjectPtr<UFontFace>> Objects) const
```

Комментарий исходника

```
Can we execute a reimport for the selected objects?
```

<a id="sym-170006"></a>

## UAssetDefinition_FontFace::ExecuteReimport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 38 · prototype

```
void UAssetDefinition_FontFace::ExecuteReimport(const TArray<TWeakObjectPtr<UFontFace>> Objects) const
```

Комментарий исходника

```
Handler for when Reimport is selected
```

<a id="sym-170007"></a>

## UAssetDefinition_ForceFeedbackAttenuation::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackAttenuation.h, строка 17 · function

```
FText UAssetDefinition_ForceFeedbackAttenuation::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ForceFeedbackAttenuation", "Force Feedback Attenuation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ForceFeedbackAttenuation", "Force Feedback Attenuation")
```

<a id="sym-170008"></a>

## UAssetDefinition_ForceFeedbackAttenuation::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackAttenuation.h, строка 18 · function

```
FLinearColor UAssetDefinition_ForceFeedbackAttenuation::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(175, 0, 0))
```

<a id="sym-170009"></a>

## UAssetDefinition_ForceFeedbackAttenuation::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackAttenuation.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ForceFeedbackAttenuation::GetAssetClass() const
```

Возвращает результат UForceFeedbackAttenuation::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UForceFeedbackAttenuation::StaticClass()
```

<a id="sym-170010"></a>

## UAssetDefinition_ForceFeedbackAttenuation::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackAttenuation.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ForceFeedbackAttenuation::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "ForceFeedbackAttenuation_SubMenu", "Force Feedback"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170011"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 17 · function

```
FText UAssetDefinition_ForceFeedbackEffect::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_ForceFeedbackEffect", "Force Feedback Effect". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("AssetTypeActions_ForceFeedbackEffect", "Force Feedback Effect")
```

<a id="sym-170012"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_ForceFeedbackEffect::GetAssetColor() const
```

Возвращает результат FColor с аргументами 175, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FColor(175, 0, 0)
```

<a id="sym-170013"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 27 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ForceFeedbackEffect::GetAssetClass() const
```

Возвращает результат UForceFeedbackEffect::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UForceFeedbackEffect::StaticClass()
```

<a id="sym-170014"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ForceFeedbackEffect::GetAssetCategories() const
```

AST · строки 32–36

```
34 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "ForceFeedbackEffect_SubMenu", "Force Feedback"), ECategoryMenuType::Section) };
35 Возвращает Categories
```

<a id="sym-170015"></a>

## MenuExtension_ForceFeedbackEffect::IsEffectPlaying

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 43 · function

```
bool MenuExtension_ForceFeedbackEffect::IsEffectPlaying(const TArray<TWeakObjectPtr<UForceFeedbackEffect>> & Objects)
```

AST · строки 43–58

```
45 Если (UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect)
47   Перебор — for (const TWeakObjectPtr<UForceFeedbackEffect>& EffectPtr : Objects)
49     Объявляет — UForceFeedbackEffect* Effect = EffectPtr.Get();
50     Если (Effect && UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect == Effect)
52       Возвращает true
57 Возвращает false
```

<a id="sym-170016"></a>

## MenuExtension_ForceFeedbackEffect::IsEffectPlaying

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 60 · function

```
bool MenuExtension_ForceFeedbackEffect::IsEffectPlaying(const UForceFeedbackEffect * ForceFeedbackEffect)
```

AST · строки 60–63

```
62 Возвращает UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect && UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect == ForceFeedbackEffect
```

<a id="sym-170017"></a>

## MenuExtension_ForceFeedbackEffect::IsEffectPlaying

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 65 · function

```
bool MenuExtension_ForceFeedbackEffect::IsEffectPlaying(const FAssetData & AssetData)
```

AST · строки 65–79

```
67 Если (UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect)
69   Если (UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect->GetFName() == AssetData.AssetName)
71     Если (UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect->GetOutermost()->GetFName() == AssetData.PackageName)
73       Возвращает true
78 Возвращает false
```

<a id="sym-170018"></a>

## MenuExtension_ForceFeedbackEffect::StopEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 81 · function

```
void MenuExtension_ForceFeedbackEffect::StopEffect()
```

AST · строки 81–90

```
83 Вызывает UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ResetDeviceProperties()
84 Записывает в UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect значение nullptr
86 Если (IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface())
88   Вызывает InputInterface->SetForceFeedbackChannelValues(0, FForceFeedbackValues())
```

<a id="sym-170019"></a>

## MenuExtension_ForceFeedbackEffect::PlayEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 92 · function

```
void MenuExtension_ForceFeedbackEffect::PlayEffect(UForceFeedbackEffect * Effect)
```

AST · строки 92–105

```
94 Если (Effect)
96   Записывает в UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ForceFeedbackEffect значение Effect
97   Записывает в UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().PlayTime значение 0.f
98   Записывает в UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().PlatformUser значение IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser()
99   Вызывает UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect().ActivateDeviceProperties()
101 Иначе
103   Вызывает StopEffect()
```

<a id="sym-170020"></a>

## MenuExtension_ForceFeedbackEffect::CanExecutePlayCommand

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 107 · function

```
bool MenuExtension_ForceFeedbackEffect::CanExecutePlayCommand(const FToolMenuContext & InContext)
```

AST · строки 107–111

```
109 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
110 Возвращает Context->SelectedAssets.Num() == 1
```

<a id="sym-170021"></a>

## MenuExtension_ForceFeedbackEffect::ExecutePlayEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 113 · function

```
void MenuExtension_ForceFeedbackEffect::ExecutePlayEffect(const TArray<TWeakObjectPtr<UForceFeedbackEffect>> & Objects)
```

AST · строки 113–124

```
115 Перебор — for (const TWeakObjectPtr<UForceFeedbackEffect>& EffectPtr : Objects)
117   Если (UForceFeedbackEffect* Effect = EffectPtr.Get())
120     Вызывает PlayEffect(Effect)
121     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-170022"></a>

## MenuExtension_ForceFeedbackEffect::ExecutePlayEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 126 · function

```
void MenuExtension_ForceFeedbackEffect::ExecutePlayEffect(const FToolMenuContext & InContext)
```

AST · строки 126–138

```
128 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
130 Объявляет — TArray<UObject*> SelectedForceFeedbackEffectObjects;
131 Объявляет — AssetViewUtils::FLoadAssetsSettings Settings{ // Default settings };
135 Вызывает AssetViewUtils::LoadAssetsIfNeeded(Context->SelectedAssets, SelectedForceFeedbackEffectObjects, Settings)
136 Объявляет — const TArray<TWeakObjectPtr<UForceFeedbackEffect>>& Objects = FObjectEditorUtils::GetTypedWeakObjectPtrs<UForceFeedbackEffect>(SelectedForceFeedbackEffectObjects);
137 Вызывает ExecutePlayEffect(Objects)
```

<a id="sym-170023"></a>

## MenuExtension_ForceFeedbackEffect::ExecuteStopEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 140 · function

```
void MenuExtension_ForceFeedbackEffect::ExecuteStopEffect()
```

Передаёт управление StopEffect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает StopEffect()
```

<a id="sym-170024"></a>

## MenuExtension_ForceFeedbackEffect::ExecuteStopEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 145 · function

```
void MenuExtension_ForceFeedbackEffect::ExecuteStopEffect(const FToolMenuContext & InContext)
```

Передаёт управление ExecuteStopEffect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ExecuteStopEffect()
```

<a id="sym-170025"></a>

## MenuExtension_ForceFeedbackEffect::__anonf093e9b10102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 150 · function

```
MenuExtension_ForceFeedbackEffect::__anonf093e9b10102
```

Лямбда AST · строки 150–182

```
150 Захват лямбды — []
151 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UForceFeedbackEffect::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> PlayLabel = LOCTEXT("ForceFeedbackEffect_PlayEffect", "Play"); const TAttribute<FText> PlayToolTip = LOCTEXT("ForceFeedbackEffect_PlayEffectTooltip", "Plays the selected force feedback effect."); const FSlateIcon PlayIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetAction.PlayIcon"); FToolUIAction PlayUIAction; PlayUIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlayEffect); PlayUIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlayCommand); InSection.AddMenuEntry(TEXT("ForceFeedbackEffect_PlayEffect"), PlayLabel, PlayToolTip, PlayIcon, PlayUIAction); const TAttribute<FText> StopLabel = LOCTEXT("ForceFeedbackEffect_StopEffect", "Stop"); const TAttribute<FText> StopToolTip = LOCTEXT("ForceFeedbackEffect_StopEffectTooltip", "Stops the selected force feedback effect."); const FSlateIcon StopIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetAction.StopIcon"); FToolUIAction StopUIAction; StopUIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteStopEffect); InSection.AddMenuEntry(TEXT("ForceFeedbackEffect_StopEffect"), StopLabel, StopToolTip, StopIcon, StopUIAction); } })); }))
```

<a id="sym-170026"></a>

## MenuExtension_ForceFeedbackEffect::__anonf093e9b10102::__anonf093e9b10202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 152 · function

```
MenuExtension_ForceFeedbackEffect::__anonf093e9b10102::__anonf093e9b10202()
```

Лямбда AST · строки 152–181

```
151 Захват лямбды — []
153 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
154 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UForceFeedbackEffect::StaticClass());
156 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
157 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> PlayLabel = LOCTEXT("ForceFeedbackEffect_PlayEffect", "Play"); const TAttribute<FText> PlayToolTip = LOCTEXT("ForceFeedbackEffect_PlayEffectTooltip", "Plays the selected force feedback effect."); const FSlateIcon PlayIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetAction.PlayIcon"); FToolUIAction PlayUIAction; PlayUIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlayEffect); PlayUIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlayCommand); InSection.AddMenuEntry(TEXT("ForceFeedbackEffect_PlayEffect"), PlayLabel, PlayToolTip, PlayIcon, PlayUIAction); const TAttribute<FText> StopLabel = LOCTEXT("ForceFeedbackEffect_StopEffect", "Stop"); const TAttribute<FText> StopToolTip = LOCTEXT("ForceFeedbackEffect_StopEffectTooltip", "Stops the selected force feedback effect."); const FSlateIcon StopIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetAction.StopIcon"); FToolUIAction StopUIAction; StopUIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteStopEffect); InSection.AddMenuEntry(TEXT("ForceFeedbackEffect_StopEffect"), StopLabel, StopToolTip, StopIcon, StopUIAction); } }))
```

<a id="sym-170027"></a>

## MenuExtension_ForceFeedbackEffect::__anonf093e9b10102::__anonf093e9b10202::__anonf093e9b10302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 158 · function

```
MenuExtension_ForceFeedbackEffect::__anonf093e9b10102::__anonf093e9b10202::__anonf093e9b10302(FToolMenuSection& InSection)
```

Лямбда AST · строки 158–180

```
157 Захват лямбды — []
159 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
161   Объявляет — const TAttribute<FText> PlayLabel = LOCTEXT("ForceFeedbackEffect_PlayEffect", "Play");
162   Объявляет — const TAttribute<FText> PlayToolTip = LOCTEXT("ForceFeedbackEffect_PlayEffectTooltip", "Plays the selected force feedback effect.");
163   Объявляет — const FSlateIcon PlayIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetAction.PlayIcon");
165   Объявляет — FToolUIAction PlayUIAction;
166   Записывает в PlayUIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecutePlayEffect)
167   Записывает в PlayUIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlayCommand)
169   Вызывает InSection.AddMenuEntry(TEXT("ForceFeedbackEffect_PlayEffect"), PlayLabel, PlayToolTip, PlayIcon, PlayUIAction)
171   Объявляет — const TAttribute<FText> StopLabel = LOCTEXT("ForceFeedbackEffect_StopEffect", "Stop");
172   Объявляет — const TAttribute<FText> StopToolTip = LOCTEXT("ForceFeedbackEffect_StopEffectTooltip", "Stops the selected force feedback effect.");
173   Объявляет — const FSlateIcon StopIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetAction.StopIcon");
175   Объявляет — FToolUIAction StopUIAction;
176   Записывает в StopUIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteStopEffect)
178   Вызывает InSection.AddMenuEntry(TEXT("ForceFeedbackEffect_StopEffect"), StopLabel, StopToolTip, StopIcon, StopUIAction)
```

<a id="sym-170028"></a>

## UAssetDefinition_ForceFeedbackEffect::ActivateAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 188 · function

```
EAssetCommandResult UAssetDefinition_ForceFeedbackEffect::ActivateAssets(const FAssetActivateArgs & InActivateArgs) const
```

AST · строки 188–214

```
190 Если (InActivateArgs.ActivationMethod == EAssetActivationMethod::Previewed)
192   Объявляет — TArray<UObject*> Objects = InActivateArgs.LoadObjects<UObject>();
193   Перебор — for (UObject* Object : Objects)
195     Если (UForceFeedbackEffect* TargetEffect = Cast<UForceFeedbackEffect>(Object))
198       Объявляет — TArray<TWeakObjectPtr<UForceFeedbackEffect>> EffectList;
199       Вызывает EffectList.Add(MakeWeakObjectPtr(TargetEffect))
200       Если (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(EffectList))
202         Вызывает MenuExtension_ForceFeedbackEffect::ExecuteStopEffect()
204       Иначе
206         Вызывает MenuExtension_ForceFeedbackEffect::ExecutePlayEffect(EffectList)
209       Возвращает EAssetCommandResult::Handled
213 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-170029"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 216 · function

```
TSharedPtr<SWidget> UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

AST · строки 216–286

```
218 Объявляет — auto OnGetDisplayBrushLambda = [this, InAssetData]() -> const FSlateBrush* { if (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)) { return FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Large"); } return FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Large"); };
227 Объявляет — auto OnClickedLambda = [InAssetData]() -> FReply { if (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)) { MenuExtension_ForceFeedbackEffect::StopEffect(); } else { // Load and play asset MenuExtension_ForceFeedbackEffect::PlayEffect(Cast<UForceFeedbackEffect>(InAssetData.GetAsset())); } return FReply::Handled(); };
241 Объявляет — auto OnToolTipTextLambda = [this, InAssetData]() -> FText { if (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)) { return LOCTEXT("Thumbnail_StopForceFeedbackToolTip", "Stop selected force feedback effect"); } return LOCTEXT("Thumbnail_PlayForceFeedbackToolTip", "Play selected force feedback effect"); };
250 Объявляет — TSharedRef<SBox> Box = SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2));
255 Объявляет — auto OnGetVisibilityLambda = [this, Box, InAssetData]() -> EVisibility { if (Box->IsHovered() || MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)) { return EVisibility::Visible; } return EVisibility::Hidden; };
264 Объявляет — TSharedRef<SButton> BoxContent = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText_Lambda(OnToolTipTextLambda) .Cursor(EMouseCursor::Default) // The outer widget can specify a DragHand cursor, so we need to override that here .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .OnClicked_Lambda(OnClickedLambda) .Visibility_Lambda(OnGetVisibilityLambda) [ SNew(SBox) .MinDesiredWidth(16.f) .MinDesiredHeight(16.f) [ SNew(SImage) .Image_Lambda(OnGetDisplayBrushLambda) ] ];
282 Вызывает Box->SetContent(BoxContent)
283 Вызывает Box->SetVisibility(EVisibility::Visible)
285 Возвращает Box
```

<a id="sym-170030"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 219 · function

```
const FSlateBrush * UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10402()
```

Лямбда AST · строки 219–225

```
218 Захват лямбды — [this, InAssetData]
220 Если (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData))
222   Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Large")
224 Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Large")
```

<a id="sym-170031"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10502

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 228 · function

```
FReply UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10502()
```

Лямбда AST · строки 228–239

```
227 Захват лямбды — [InAssetData]
229 Если (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData))
231   Вызывает MenuExtension_ForceFeedbackEffect::StopEffect()
233 Иначе
236   Вызывает MenuExtension_ForceFeedbackEffect::PlayEffect(Cast<UForceFeedbackEffect>(InAssetData.GetAsset()))
238 Возвращает FReply::Handled()
```

<a id="sym-170032"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10602

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 242 · function

```
FText UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10602()
```

Лямбда AST · строки 242–248

```
241 Захват лямбды — [this, InAssetData]
243 Если (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData))
245   Возвращает LOCTEXT("Thumbnail_StopForceFeedbackToolTip", "Stop selected force feedback effect")
247 Возвращает LOCTEXT("Thumbnail_PlayForceFeedbackToolTip", "Play selected force feedback effect")
```

<a id="sym-170033"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10702

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 256 · function

```
EVisibility UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay::__anonf093e9b10702()
```

Лямбда AST · строки 256–262

```
255 Захват лямбды — [this, Box, InAssetData]
257 Если (Box->IsHovered() || MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData))
259   Возвращает EVisibility::Visible
261 Возвращает EVisibility::Hidden
```

<a id="sym-170034"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 288 · function

```
bool UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

AST · строки 288–323

```
290 Записывает в OutActionOverlayInfo.IsActionPlayingDelegate значение FIsActionPlaying::CreateLambda([InAssetData] () { return MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData); })
295 Объявляет — auto OnClickedLambda = [InAssetData]() -> FReply { if (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)) { MenuExtension_ForceFeedbackEffect::StopEffect(); } else { // Load and play asset MenuExtension_ForceFeedbackEffect::PlayEffect(Cast<UForceFeedbackEffect>(InAssetData.GetAsset())); } return FReply::Handled(); };
309 Объявляет — auto OnToolTipTextLambda = [InAssetData]() -> FText { if (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)) { return LOCTEXT("Thumbnail_StopForceFeedbackToolTip", "Stop selected force feedback effect"); } return LOCTEXT("Thumbnail_PlayForceFeedbackToolTip", "Play selected force feedback effect"); };
318 Записывает в OutActionOverlayInfo.ActionButtonArgs значение SButton::FArguments() .ToolTipText_Lambda(OnToolTipTextLambda) .OnClicked_Lambda(OnClickedLambda)
322 Возвращает true
```

<a id="sym-170035"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay::__anonf093e9b10802

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 291 · function

```
UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay::__anonf093e9b10802()
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [InAssetData]
292 Возвращает MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData)
```

<a id="sym-170036"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay::__anonf093e9b10902

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 296 · function

```
FReply UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay::__anonf093e9b10902()
```

Лямбда AST · строки 296–307

```
295 Захват лямбды — [InAssetData]
297 Если (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData))
299   Вызывает MenuExtension_ForceFeedbackEffect::StopEffect()
301 Иначе
304   Вызывает MenuExtension_ForceFeedbackEffect::PlayEffect(Cast<UForceFeedbackEffect>(InAssetData.GetAsset()))
306 Возвращает FReply::Handled()
```

<a id="sym-170037"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay::__anonf093e9b10a02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 310 · function

```
FText UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay::__anonf093e9b10a02()
```

Лямбда AST · строки 310–316

```
309 Захват лямбды — [InAssetData]
311 Если (MenuExtension_ForceFeedbackEffect::IsEffectPlaying(InAssetData))
313   Возвращает LOCTEXT("Thumbnail_StopForceFeedbackToolTip", "Stop selected force feedback effect")
315 Возвращает LOCTEXT("Thumbnail_PlayForceFeedbackToolTip", "Play selected force feedback effect")
```

<a id="sym-170038"></a>

## FPreviewForceFeedbackEffect::IsTickable

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 325 · function

```
bool FPreviewForceFeedbackEffect::IsTickable() const
```

AST · строки 325–328

```
327 Возвращает (ForceFeedbackEffect != nullptr)
```

<a id="sym-170039"></a>

## FPreviewForceFeedbackEffect::Tick

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 330 · function

```
void FPreviewForceFeedbackEffect::Tick(float DeltaTime)
```

AST · строки 330–345

```
332 Объявляет — FForceFeedbackValues ForceFeedbackValues;
334 Если (!Update(DeltaTime, ForceFeedbackValues))
336   Вызывает ResetDeviceProperties()
337   Записывает в ForceFeedbackEffect значение nullptr
340 Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
341 Если (InputInterface)
343   Вызывает InputInterface->SetForceFeedbackChannelValues(0, ForceFeedbackValues)
```

<a id="sym-170040"></a>

## FPreviewForceFeedbackEffect::GetStatId

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 347 · function

```
TStatId FPreviewForceFeedbackEffect::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPreviewForceFeedbackEffect, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPreviewForceFeedbackEffect, STATGROUP_Tickables)
```

<a id="sym-170041"></a>

## FPreviewForceFeedbackEffect::AddReferencedObjects

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.cpp, строка 352 · function

```
void FPreviewForceFeedbackEffect::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ForceFeedbackEffect. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает Collector.AddReferencedObject(ForceFeedbackEffect)
```

<a id="sym-170042"></a>

## FPreviewForceFeedbackEffect::IsTickable

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 15 · prototype

```
bool FPreviewForceFeedbackEffect::IsTickable() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170038)

Комментарий исходника

```
FTickableEditorObject Implementation
```

<a id="sym-170043"></a>

## FPreviewForceFeedbackEffect::Tick

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 16 · prototype

```
void FPreviewForceFeedbackEffect::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0171.md#sym-170039)

<a id="sym-170044"></a>

## FPreviewForceFeedbackEffect::GetStatId

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 17 · prototype

```
TStatId FPreviewForceFeedbackEffect::GetStatId() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170040)

<a id="sym-170045"></a>

## FPreviewForceFeedbackEffect::AddReferencedObjects

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 20 · prototype

```
void FPreviewForceFeedbackEffect::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0171.md#sym-170041)

Комментарий исходника

```
FGCObject Implementation
```

<a id="sym-170046"></a>

## FPreviewForceFeedbackEffect::GetReferencerName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 21 · function

```
FString FPreviewForceFeedbackEffect::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPreviewForceFeedbackEffect". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("FPreviewForceFeedbackEffect")
```

<a id="sym-170047"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 34 · prototype

```
FText UAssetDefinition_ForceFeedbackEffect::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170011)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-170048"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 35 · prototype

```
FLinearColor UAssetDefinition_ForceFeedbackEffect::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170012)

<a id="sym-170049"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 36 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ForceFeedbackEffect::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170013)

<a id="sym-170050"></a>

## UAssetDefinition_ForceFeedbackEffect::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 37 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ForceFeedbackEffect::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170014)

<a id="sym-170051"></a>

## UAssetDefinition_ForceFeedbackEffect::ActivateAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 38 · prototype

```
EAssetCommandResult UAssetDefinition_ForceFeedbackEffect::ActivateAssets(const FAssetActivateArgs & InActivateArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170028)

<a id="sym-170052"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 39 · prototype

```
TSharedPtr<SWidget> UAssetDefinition_ForceFeedbackEffect::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170029)

<a id="sym-170053"></a>

## UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 40 · prototype

```
bool UAssetDefinition_ForceFeedbackEffect::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170034)

<a id="sym-170054"></a>

## UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ForceFeedbackEffect.h, строка 45 · function

```
FPreviewForceFeedbackEffect & UAssetDefinition_ForceFeedbackEffect::GetPreviewForceFeedbackEffect()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static FPreviewForceFeedbackEffect Instance;
48 Возвращает Instance
```

<a id="sym-170055"></a>

## UAssetDefinition_HLODLayer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODLayer.h, строка 18 · function

```
FText UAssetDefinition_HLODLayer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_HLODLayer", "HLOD Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_HLODLayer", "HLOD Layer")
```

<a id="sym-170056"></a>

## UAssetDefinition_HLODLayer::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODLayer.h, строка 19 · function

```
FLinearColor UAssetDefinition_HLODLayer::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(0, 200, 200))
```

<a id="sym-170057"></a>

## UAssetDefinition_HLODLayer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODLayer.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_HLODLayer::GetAssetClass() const
```

Возвращает результат UHLODLayer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UHLODLayer::StaticClass()
```

<a id="sym-170058"></a>

## UAssetDefinition_HLODLayer::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODLayer.h, строка 21 · function

```
FAssetSupportResponse UAssetDefinition_HLODLayer::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-170059"></a>

## UAssetDefinition_HLODLayer::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODLayer.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_HLODLayer::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::World, NSLOCTEXT("AssetDefinition", "HLODLayer_SubMenu", "World"), ECategoryMenuType::Section) };
25 Возвращает Categories
```

<a id="sym-170060"></a>

## UAssetDefinition_HLODProxy::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODProxy.h, строка 17 · function

```
FText UAssetDefinition_HLODProxy::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_HLODProxy", "HLOD Proxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_HLODProxy", "HLOD Proxy")
```

<a id="sym-170061"></a>

## UAssetDefinition_HLODProxy::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODProxy.h, строка 18 · function

```
FLinearColor UAssetDefinition_HLODProxy::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(0, 200, 200))
```

<a id="sym-170062"></a>

## UAssetDefinition_HLODProxy::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODProxy.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_HLODProxy::GetAssetClass() const
```

Возвращает результат UHLODProxy::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UHLODProxy::StaticClass()
```

<a id="sym-170063"></a>

## UAssetDefinition_HLODProxy::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HLODProxy.h, строка 20 · function

```
FAssetSupportResponse UAssetDefinition_HLODProxy::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-170064"></a>

## UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectBuffer.h, строка 17 · function

```
FText UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_HapticFeedbackEffectBuffer", "Haptic Feedback Buffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_HapticFeedbackEffectBuffer", "Haptic Feedback Buffer")
```

<a id="sym-170065"></a>

## UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectBuffer.h, строка 18 · function

```
FLinearColor UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(175, 0, 0))
```

<a id="sym-170066"></a>

## UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectBuffer.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetClass() const
```

Возвращает результат UHapticFeedbackEffect_Buffer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UHapticFeedbackEffect_Buffer::StaticClass()
```

<a id="sym-170067"></a>

## UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectBuffer.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_HapticFeedbackEffectBuffer::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "HapticFeedbackEffectBuffer_SubMenu", "Haptic Feedback"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170068"></a>

## UAssetDefinition_HapticFeedbackEffectCurve::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectCurve.h, строка 17 · function

```
FText UAssetDefinition_HapticFeedbackEffectCurve::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_HapticFeedbackEffectCurve", "Haptic Feedback Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_HapticFeedbackEffectCurve", "Haptic Feedback Curve")
```

<a id="sym-170069"></a>

## UAssetDefinition_HapticFeedbackEffectCurve::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectCurve.h, строка 18 · function

```
FLinearColor UAssetDefinition_HapticFeedbackEffectCurve::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(175, 0, 0))
```

<a id="sym-170070"></a>

## UAssetDefinition_HapticFeedbackEffectCurve::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectCurve.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_HapticFeedbackEffectCurve::GetAssetClass() const
```

Возвращает результат UHapticFeedbackEffect_Curve::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UHapticFeedbackEffect_Curve::StaticClass()
```

<a id="sym-170071"></a>

## UAssetDefinition_HapticFeedbackEffectCurve::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectCurve.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_HapticFeedbackEffectCurve::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "HapticFeedbackEffectCurve_SubMenu", "Haptic Feedback"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170072"></a>

## UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectSoundWave.h, строка 17 · function

```
FText UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_HapticFeedbackEffectSoundWave", "Haptic Feedback Sound Wave". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_HapticFeedbackEffectSoundWave", "Haptic Feedback Sound Wave")
```

<a id="sym-170073"></a>

## UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectSoundWave.h, строка 18 · function

```
FLinearColor UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(175, 0, 0))
```

<a id="sym-170074"></a>

## UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectSoundWave.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetClass() const
```

Возвращает результат UHapticFeedbackEffect_SoundWave::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UHapticFeedbackEffect_SoundWave::StaticClass()
```

<a id="sym-170075"></a>

## UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_HapticFeedbackEffectSoundWave.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_HapticFeedbackEffectSoundWave::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "HapticFeedbackEffectSoundWave_SubMenu", "Haptic Feedback"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170076"></a>

## UAssetDefinition_InstancedFoliageSettings::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_InstancedFoliageSettings.h, строка 17 · function

```
FText UAssetDefinition_InstancedFoliageSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_InstancedFoliageSettings", "Static Mesh Foliage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_InstancedFoliageSettings", "Static Mesh Foliage")
```

<a id="sym-170077"></a>

## UAssetDefinition_InstancedFoliageSettings::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_InstancedFoliageSettings.h, строка 18 · function

```
FLinearColor UAssetDefinition_InstancedFoliageSettings::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(12, 173, 12))
```

<a id="sym-170078"></a>

## UAssetDefinition_InstancedFoliageSettings::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_InstancedFoliageSettings.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_InstancedFoliageSettings::GetAssetClass() const
```

Возвращает результат UFoliageType_InstancedStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UFoliageType_InstancedStaticMesh::StaticClass()
```

<a id="sym-170079"></a>

## UAssetDefinition_InstancedFoliageSettings::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_InstancedFoliageSettings.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_InstancedFoliageSettings::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Foliage };
23 Возвращает Categories
```

<a id="sym-170080"></a>

## UAssetDefinition_LandscapeGrassType::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeGrassType.h, строка 17 · function

```
FText UAssetDefinition_LandscapeGrassType::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_LandscapeGrassType", "Landscape Grass Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_LandscapeGrassType", "Landscape Grass Type")
```

<a id="sym-170081"></a>

## UAssetDefinition_LandscapeGrassType::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeGrassType.h, строка 18 · function

```
FLinearColor UAssetDefinition_LandscapeGrassType::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,255,128))
```

<a id="sym-170082"></a>

## UAssetDefinition_LandscapeGrassType::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeGrassType.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LandscapeGrassType::GetAssetClass() const
```

Возвращает результат ULandscapeGrassType::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает ULandscapeGrassType::StaticClass()
```

<a id="sym-170083"></a>

## UAssetDefinition_LandscapeGrassType::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeGrassType.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LandscapeGrassType::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Foliage };
23 Возвращает Categories
```

<a id="sym-170084"></a>

## UAssetDefinition_LandscapeLayer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeLayer.h, строка 17 · function

```
FText UAssetDefinition_LandscapeLayer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_LandscapeLayer", "Landscape Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_LandscapeLayer", "Landscape Layer")
```

<a id="sym-170085"></a>

## UAssetDefinition_LandscapeLayer::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeLayer.h, строка 18 · function

```
FLinearColor UAssetDefinition_LandscapeLayer::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,192,255))
```

<a id="sym-170086"></a>

## UAssetDefinition_LandscapeLayer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeLayer.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LandscapeLayer::GetAssetClass() const
```

Возвращает результат ULandscapeLayerInfoObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает ULandscapeLayerInfoObject::StaticClass()
```

<a id="sym-170087"></a>

## UAssetDefinition_LandscapeLayer::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LandscapeLayer.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LandscapeLayer::GetAssetCategories() const
```

AST · строки 20–27

```
22 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc, NSLOCTEXT("AssetDefinition", "LandscapeLayer_SubMenu", "Other"), ECategoryMenuType::Section) };
26 Возвращает Categories
```

<a id="sym-170088"></a>

## UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LightWeightInstance.h, строка 17 · function

```
FText UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_LightWeightInstance", "Light Weight Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_LightWeightInstance", "Light Weight Instance")
```

<a id="sym-170089"></a>

## UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LightWeightInstance.h, строка 18 · function

```
FLinearColor UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255, 105, 180))
```

<a id="sym-170090"></a>

## UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LightWeightInstance.h, строка 19 · function

```
TSoftClassPtr<UObject> UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetClass() const
```

Возвращает результат ADEPRECATED_LightWeightInstanceManager::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает ADEPRECATED_LightWeightInstanceManager::StaticClass()
```

<a id="sym-170091"></a>

## UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_LightWeightInstance.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UDEPRECATED_AssetDefinition_LightWeightInstance::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, NSLOCTEXT("AssetDefinition", "LightWeightInstance_SubMenu", "Other")) };
23 Возвращает Categories
```

<a id="sym-170092"></a>

## UAssetDefinition_NeuralProfile::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NeuralProfile.h, строка 17 · function

```
FText UAssetDefinition_NeuralProfile::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NeuralProfile", "Neural Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NeuralProfile", "Neural Profile")
```

<a id="sym-170093"></a>

## UAssetDefinition_NeuralProfile::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NeuralProfile.h, строка 18 · function

```
FLinearColor UAssetDefinition_NeuralProfile::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128, 128, 255))
```

<a id="sym-170094"></a>

## UAssetDefinition_NeuralProfile::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NeuralProfile.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NeuralProfile::GetAssetClass() const
```

Возвращает результат UNeuralProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UNeuralProfile::StaticClass()
```

<a id="sym-170095"></a>

## UAssetDefinition_NeuralProfile::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NeuralProfile.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NeuralProfile::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Profiles", "Profiles"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170096"></a>

## UAssetDefinition_NodeMappingContainer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NodeMappingContainer.h, строка 17 · function

```
FText UAssetDefinition_NodeMappingContainer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_NodeMappingContainer", "Node Mapping Container". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_NodeMappingContainer", "Node Mapping Container")
```

<a id="sym-170097"></a>

## UAssetDefinition_NodeMappingContainer::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NodeMappingContainer.h, строка 18 · function

```
FLinearColor UAssetDefinition_NodeMappingContainer::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(112,146,190))
```

<a id="sym-170098"></a>

## UAssetDefinition_NodeMappingContainer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NodeMappingContainer.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NodeMappingContainer::GetAssetClass() const
```

Возвращает результат UNodeMappingContainer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UNodeMappingContainer::StaticClass()
```

<a id="sym-170099"></a>

## UAssetDefinition_NodeMappingContainer::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_NodeMappingContainer.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NodeMappingContainer::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation };
23 Возвращает Categories
```

<a id="sym-170100"></a>

## UAssetDefinition_ObjectLibrary::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ObjectLibrary.h, строка 17 · function

```
FText UAssetDefinition_ObjectLibrary::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ObjectLibrary", "Object Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ObjectLibrary", "Object Library")
```

<a id="sym-170101"></a>

## UAssetDefinition_ObjectLibrary::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ObjectLibrary.h, строка 18 · function

```
FLinearColor UAssetDefinition_ObjectLibrary::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255, 63, 108))
```

<a id="sym-170102"></a>

## UAssetDefinition_ObjectLibrary::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ObjectLibrary.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ObjectLibrary::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "ObjectLibrary", "Other"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170103"></a>

## UAssetDefinition_ObjectLibrary::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ObjectLibrary.h, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ObjectLibrary::GetAssetClass() const
```

Возвращает результат UObjectLibrary::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает UObjectLibrary::StaticClass()
```

<a id="sym-170104"></a>

## UAssetDefinition_PhysicalMaterial::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterial.h, строка 17 · function

```
FText UAssetDefinition_PhysicalMaterial::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PhysicalMaterial", "Physical Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PhysicalMaterial", "Physical Material")
```

<a id="sym-170105"></a>

## UAssetDefinition_PhysicalMaterial::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterial.h, строка 22 · function

```
FLinearColor UAssetDefinition_PhysicalMaterial::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FLinearColor(FColor(200,192,128))
```

<a id="sym-170106"></a>

## UAssetDefinition_PhysicalMaterial::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterial.h, строка 27 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PhysicalMaterial::GetAssetClass() const
```

Возвращает результат UPhysicalMaterial::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UPhysicalMaterial::StaticClass()
```

<a id="sym-170107"></a>

## UAssetDefinition_PhysicalMaterial::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterial.h, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PhysicalMaterial::GetAssetCategories() const
```

AST · строки 32–39

```
34 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, NSLOCTEXT("AssetDefinition", "PhysicalMaterial_SubMenu", "Physical Material"), ECategoryMenuType::Section) };
38 Возвращает Categories
```

<a id="sym-170108"></a>

## MenuExtension::PhysicalMaterialMask::GetResolvedSourceFilePaths

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.cpp, строка 13 · function

```
void MenuExtension::PhysicalMaterialMask::GetResolvedSourceFilePaths(const UPhysicalMaterialMask * InMaterialMask,TArray<FString> & OutSourceFilePaths)
```

AST · строки 13–41

```
15 Если (!InMaterialMask)
17   Вызывает OutSourceFilePaths.Emplace(FString())
18   Завершает вызов без значения
21 Объявляет — TArray<FString> ExtractedFilenames;
22 Если (UAssetImportData* AssetImportData = InMaterialMask->AssetImportData)
24   Если (AssetImportData->GetSourceFileCount() > 0)
26     Если (!AssetImportData->GetSourceData().SourceFiles[0].RelativeFilename.IsEmpty())
28       Вызывает InMaterialMask->AssetImportData->ExtractFilenames(ExtractedFilenames)
33 Если (ExtractedFilenames.Num() > 0)
35   Вызывает OutSourceFilePaths.Emplace(ExtractedFilenames[0])
37 Иначе
39   Вызывает OutSourceFilePaths.Emplace(FString())
```

<a id="sym-170109"></a>

## MenuExtension::PhysicalMaterialMask::IsOneAssetSelected

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.cpp, строка 43 · function

```
bool MenuExtension::PhysicalMaterialMask::IsOneAssetSelected(const FToolMenuContext & InContext)
```

AST · строки 43–53

```
45 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
46 Если (CBContext == nullptr)
48   Возвращает false
51 Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
52 Возвращает AssetData.Num() == 1
```

<a id="sym-170110"></a>

## MenuExtension::PhysicalMaterialMask::ExecuteImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.cpp, строка 55 · function

```
void MenuExtension::PhysicalMaterialMask::ExecuteImport(const FToolMenuContext & InContext)
```

AST · строки 55–77

```
57 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
58 Если (CBContext == nullptr)
60   Завершает вызов без значения
63 Объявляет — TArray<FAssetData> AssetData = CBContext->SelectedAssets;
64 Если (AssetData.Num() != 1)
66   Завершает вызов без значения
69 Объявляет — TArray<FString> OutResolvedFilePaths;
70 Объявляет — UPhysicalMaterialMask* SelectedMask = CBContext->LoadFirstSelectedObject<UPhysicalMaterialMask>();
71 Вызывает GetResolvedSourceFilePaths(SelectedMask, OutResolvedFilePaths)
73 Если (SelectedMask && OutResolvedFilePaths.Num() == 1 && OutResolvedFilePaths[0].IsEmpty())
75   Вызывает FPhysicalMaterialMaskImport::ImportMaskTexture(SelectedMask)
```

<a id="sym-170111"></a>

## MenuExtension::PhysicalMaterialMask::__anon9fcd6ce80102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.cpp, строка 80 · function

```
MenuExtension::PhysicalMaterialMask::__anon9fcd6ce80102
```

Лямбда AST · строки 80–116

```
79 Захват лямбды — []
81 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Physical Material Mask Action Registration { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UPhysicalMaterialMask::StaticClass()); FToolMenuSection& PhysicalMaterialMaskSection = Menu->FindOrAddSection("GetAssetActions"); PhysicalMaterialMaskSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UPhysicalMaterialMask::StaticClass()->GetClassPathName()) { // Import Mask Texture { const TAttribute<FText> Label = LOCTEXT("PhysicalMaterialMask_ImportMaskTextureLabel", "Import Mask Texture"); const TAttribute<FText> ToolTip = LOCTEXT("PhysicalMaterialMask_ImportMaskTextureTooltip", "Imports a texture to use as a physical material mask."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteImport); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected); InSection.AddMenuEntry("PhysicalMaterialMask_Import", Label, ToolTip, Icon, UIAction); } } } } })); } }))
```

<a id="sym-170112"></a>

## MenuExtension::PhysicalMaterialMask::__anon9fcd6ce80102::__anon9fcd6ce80202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.cpp, строка 82 · function

```
MenuExtension::PhysicalMaterialMask::__anon9fcd6ce80102::__anon9fcd6ce80202()
```

Лямбда AST · строки 82–115

```
81 Захват лямбды — []
83 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
87 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UPhysicalMaterialMask::StaticClass());
89 Объявляет — FToolMenuSection& PhysicalMaterialMaskSection = Menu->FindOrAddSection("GetAssetActions");
90 Вызывает PhysicalMaterialMaskSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UPhysicalMaterialMask::StaticClass()->GetClassPathName()) { // Import Mask Texture { const TAttribute<FText> Label = LOCTEXT("PhysicalMaterialMask_ImportMaskTextureLabel", "Import Mask Texture"); const TAttribute<FText> ToolTip = LOCTEXT("PhysicalMaterialMask_ImportMaskTextureTooltip", "Imports a texture to use as a physical material mask."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteImport); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected); InSection.AddMenuEntry("PhysicalMaterialMask_Import", Label, ToolTip, Icon, UIAction); } } } } }))
```

<a id="sym-170113"></a>

## MenuExtension::PhysicalMaterialMask::__anon9fcd6ce80102::__anon9fcd6ce80202::__anon9fcd6ce80302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.cpp, строка 91 · function

```
MenuExtension::PhysicalMaterialMask::__anon9fcd6ce80102::__anon9fcd6ce80202::__anon9fcd6ce80302(FToolMenuSection& InSection)
```

Лямбда AST · строки 91–113

```
90 Захват лямбды — []
92 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
94   Если (Context->SelectedAssets.Num() > 0)
96     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
97     Если (AssetData.AssetClassPath == UPhysicalMaterialMask::StaticClass()->GetClassPathName())
101       Объявляет — const TAttribute<FText> Label = LOCTEXT("PhysicalMaterialMask_ImportMaskTextureLabel", "Import Mask Texture");
102       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("PhysicalMaterialMask_ImportMaskTextureTooltip", "Imports a texture to use as a physical material mask.");
103       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material");
105       Объявляет — FToolUIAction UIAction;
106       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteImport)
107       Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsOneAssetSelected)
108       Вызывает InSection.AddMenuEntry("PhysicalMaterialMask_Import", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170114"></a>

## UAssetDefinition_PhysicalMaterialMask::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.h, строка 15 · function

```
FText UAssetDefinition_PhysicalMaterialMask::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_PhysicalMaterialMask", "Physical Material Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_PhysicalMaterialMask", "Physical Material Mask")
```

<a id="sym-170115"></a>

## UAssetDefinition_PhysicalMaterialMask::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.h, строка 20 · function

```
FLinearColor UAssetDefinition_PhysicalMaterialMask::GetAssetColor() const
```

Возвращает результат FColor с аргументами 200,162,108. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(200,162,108)
```

<a id="sym-170116"></a>

## UAssetDefinition_PhysicalMaterialMask::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.h, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PhysicalMaterialMask::GetAssetClass() const
```

Возвращает результат UPhysicalMaterialMask::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UPhysicalMaterialMask::StaticClass()
```

<a id="sym-170117"></a>

## UAssetDefinition_PhysicalMaterialMask::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.h, строка 30 · function

```
bool UAssetDefinition_PhysicalMaterialMask::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-170118"></a>

## UAssetDefinition_PhysicalMaterialMask::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicalMaterialMask.h, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PhysicalMaterialMask::GetAssetCategories() const
```

AST · строки 35–42

```
37 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, NSLOCTEXT("AssetDefinition", "AssetDefinition_PhysicalMaterialMaskSubMenu", "Physical Material"), ECategoryMenuType::Section) };
41 Возвращает Categories
```

<a id="sym-170119"></a>

## UAssetDefinition_PhysicsAsset::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.cpp, строка 14 · function

```
UThumbnailInfo * UAssetDefinition_PhysicsAsset::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 14–17

```
16 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-170120"></a>

## UAssetDefinition_PhysicsAsset::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.cpp, строка 19 · function

```
EAssetCommandResult UAssetDefinition_PhysicsAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 19–45

```
21 Объявляет — TArray<IPhysicsAssetEditorOverride*> ExternalEditors = IModularFeatures::Get().GetModularFeatureImplementations<IPhysicsAssetEditorOverride>(IPhysicsAssetEditorOverride::ModularFeatureName);
23 Перебор — for (UPhysicsAsset* PhysicsAsset : OpenArgs.LoadObjects<UPhysicsAsset>())
25   Объявляет — bool bHandledExternally = false;
27   Перебор — for(IPhysicsAssetEditorOverride* OverrideEditor : ExternalEditors)
29     Если (OverrideEditor->OpenAsset(PhysicsAsset))
31       Записывает в bHandledExternally значение true
35   Если (bHandledExternally)
37     Переходит к следующей итерации — continue;
40   Объявляет — IPhysicsAssetEditorModule* PhysicsAssetEditorModule = &FModuleManager::LoadModuleChecked<IPhysicsAssetEditorModule>("PhysicsAssetEditor");
41   Вызывает PhysicsAssetEditorModule->CreatePhysicsAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, PhysicsAsset)
44 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170121"></a>

## UAssetDefinition_PhysicsAsset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.h, строка 17 · function

```
FText UAssetDefinition_PhysicsAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PhysicsAsset", "Physics Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PhysicsAsset", "Physics Asset")
```

<a id="sym-170122"></a>

## UAssetDefinition_PhysicsAsset::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.h, строка 22 · function

```
FLinearColor UAssetDefinition_PhysicsAsset::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FLinearColor(FColor(255,192,128))
```

<a id="sym-170123"></a>

## UAssetDefinition_PhysicsAsset::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.h, строка 27 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PhysicsAsset::GetAssetClass() const
```

Возвращает результат UPhysicsAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UPhysicsAsset::StaticClass()
```

<a id="sym-170124"></a>

## UAssetDefinition_PhysicsAsset::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.h, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PhysicsAsset::GetAssetCategories() const
```

AST · строки 32–39

```
34 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, NSLOCTEXT("AssetDefinition", "PhysicalMaterial_SubMenu", "Physical Material"), ECategoryMenuType::Section) };
38 Возвращает Categories
```

<a id="sym-170125"></a>

## UAssetDefinition_PhysicsAsset::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.h, строка 41 · prototype

```
EAssetCommandResult UAssetDefinition_PhysicsAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170120)

<a id="sym-170126"></a>

## UAssetDefinition_PhysicsAsset::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PhysicsAsset.h, строка 42 · prototype

```
UThumbnailInfo * UAssetDefinition_PhysicsAsset::LoadThumbnailInfo(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170119)

<a id="sym-170127"></a>

## UAssetDefinition_PreviewMeshCollection::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PreviewMeshCollection.h, строка 16 · function

```
FText UAssetDefinition_PreviewMeshCollection::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PreviewMeshCollection", "Preview Mesh Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PreviewMeshCollection", "Preview Mesh Collection")
```

<a id="sym-170128"></a>

## UAssetDefinition_PreviewMeshCollection::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PreviewMeshCollection.h, строка 17 · function

```
FLinearColor UAssetDefinition_PreviewMeshCollection::GetAssetColor() const
```

AST · строки 17–17

```
17 Возвращает FLinearColor(FColor(190, 20, 70))
```

<a id="sym-170129"></a>

## UAssetDefinition_PreviewMeshCollection::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PreviewMeshCollection.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PreviewMeshCollection::GetAssetClass() const
```

Возвращает результат UPreviewMeshCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UPreviewMeshCollection::StaticClass()
```

<a id="sym-170130"></a>

## UAssetDefinition_PreviewMeshCollection::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_PreviewMeshCollection.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PreviewMeshCollection::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "PreviewMeshCollection_SubMenu", "Other"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170131"></a>

## UAssetDefinition_ProceduralFoliageSpawner::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ProceduralFoliageSpawner.h, строка 17 · function

```
FText UAssetDefinition_ProceduralFoliageSpawner::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ProceduralFoliageSpawner", "Procedural Foliage Spawner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ProceduralFoliageSpawner", "Procedural Foliage Spawner")
```

<a id="sym-170132"></a>

## UAssetDefinition_ProceduralFoliageSpawner::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ProceduralFoliageSpawner.h, строка 18 · function

```
FLinearColor UAssetDefinition_ProceduralFoliageSpawner::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(7, 103, 7))
```

<a id="sym-170133"></a>

## UAssetDefinition_ProceduralFoliageSpawner::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ProceduralFoliageSpawner.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ProceduralFoliageSpawner::GetAssetClass() const
```

Возвращает результат UProceduralFoliageSpawner::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UProceduralFoliageSpawner::StaticClass()
```

<a id="sym-170134"></a>

## UAssetDefinition_ProceduralFoliageSpawner::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ProceduralFoliageSpawner.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProceduralFoliageSpawner::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Foliage };
23 Возвращает Categories
```

<a id="sym-170135"></a>

## RedirectorUtilities::FindTargets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 19 · function

```
void RedirectorUtilities::FindTargets(const TArray<UObjectRedirector * > & Redirectors)
```

AST · строки 19–36

```
21 Объявляет — TArray<UObject*> ObjectsToSync;
22 Цикл — for (auto RedirectorIt = Redirectors.CreateConstIterator(); RedirectorIt; ++RedirectorIt)
24   Объявляет — const UObjectRedirector* Redirector = *RedirectorIt;
25   Если ( Redirector && Redirector->DestinationObject )
27     Вызывает ObjectsToSync.Add(Redirector->DestinationObject)
31 Если ( ObjectsToSync.Num() > 0 )
33   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
34   Вызывает AssetTools.SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-170136"></a>

## MenuExtension_Redirector::ExecuteFindTarget

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 41 · function

```
void MenuExtension_Redirector::ExecuteFindTarget(const FToolMenuContext & MenuContext)
```

AST · строки 41–48

```
43 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
45   Объявляет — TArray<UObjectRedirector*> Redirectors = Context->LoadSelectedObjects<UObjectRedirector>();
46   Вызывает RedirectorUtilities::FindTargets(Redirectors)
```

<a id="sym-170137"></a>

## MenuExtension_Redirector::ExecuteFixUp

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 50 · function

```
void MenuExtension_Redirector::ExecuteFixUp(const FToolMenuContext & MenuContext)
```

AST · строки 50–89

```
58 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
60   Объявляет — FScopedSlowTask SlowTask(3, LOCTEXT("FixupRedirectorsSlowTask", "Fixing up redirectors"));
61   Вызывает SlowTask.MakeDialog(true)
63   Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("FixupRedirectors_LoadAssets", "Loading Assets..."))
64   Объявляет — TArray<UObject*> Objects;
65   Объявляет — AssetViewUtils::FLoadAssetsSettings Settings{ .bFollowRedirectors = false, .bAllowCancel = true, };
69   Объявляет — AssetViewUtils::ELoadAssetsResult Result = AssetViewUtils::LoadAssetsIfNeeded(Context->SelectedAssets, Objects, Settings);
70   Если (Result != AssetViewUtils::ELoadAssetsResult::Cancelled && !SlowTask.ShouldCancel())
72     Объявляет — TArray<UObjectRedirector*> Redirectors;
73     Перебор — for (UObject* Object : Objects)
75       Если (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object))
77         Вызывает Redirectors.Add(Redirector)
81     Если (Redirectors.Num() > 0)
83       Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("FixupRedirectors_FixupReferencers", "Fixing up referencers..."))
84       Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
85       Вызывает AssetTools.FixupReferencers(Redirectors, /*bCheckoutDialogPrompt=*/true, ERedirectFixupMode::PromptForDeletingRedirectors)
```

<a id="sym-170138"></a>

## MenuExtension_Redirector::__anon3b3d34e30102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 91 · function

```
MenuExtension_Redirector::__anon3b3d34e30102
```

Лямбда AST · строки 91–118

```
91 Захват лямбды — []
92 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UObjectRedirector::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("Redirector_FindTarget", "Find Target"); const TAttribute<FText> ToolTip = LOCTEXT("Redirector_FindTargetTooltip", "Finds the asset that this redirector targets in the asset tree."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ObjectRedirector"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindTarget); InSection.AddMenuEntry("Redirector_FindTarget", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Redirector_UpdateReferencers", "Update Redirector References"); const TAttribute<FText> ToolTip = LOCTEXT("Redirector_FixUpTooltip", "Finds references to selected redirectors and resaves the referencing assets if possible, so that they reference the target of the redirector directly instead."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ObjectRedirector"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFixUp); InSection.AddMenuEntry("Redirector_UpdateReferencers", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170139"></a>

## MenuExtension_Redirector::__anon3b3d34e30102::__anon3b3d34e30202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 93 · function

```
MenuExtension_Redirector::__anon3b3d34e30102::__anon3b3d34e30202()
```

Лямбда AST · строки 93–117

```
92 Захват лямбды — []
94 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
95 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UObjectRedirector::StaticClass());
97 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
98 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("Redirector_FindTarget", "Find Target"); const TAttribute<FText> ToolTip = LOCTEXT("Redirector_FindTargetTooltip", "Finds the asset that this redirector targets in the asset tree."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ObjectRedirector"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindTarget); InSection.AddMenuEntry("Redirector_FindTarget", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Redirector_UpdateReferencers", "Update Redirector References"); const TAttribute<FText> ToolTip = LOCTEXT("Redirector_FixUpTooltip", "Finds references to selected redirectors and resaves the referencing assets if possible, so that they reference the target of the redirector directly instead."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ObjectRedirector"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFixUp); InSection.AddMenuEntry("Redirector_UpdateReferencers", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170140"></a>

## MenuExtension_Redirector::__anon3b3d34e30102::__anon3b3d34e30202::__anon3b3d34e30302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 99 · function

```
MenuExtension_Redirector::__anon3b3d34e30102::__anon3b3d34e30202::__anon3b3d34e30302(FToolMenuSection& InSection)
```

Лямбда AST · строки 99–116

```
98 Захват лямбды — []
101 Объявляет — const TAttribute<FText> Label = LOCTEXT("Redirector_FindTarget", "Find Target");
102 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Redirector_FindTargetTooltip", "Finds the asset that this redirector targets in the asset tree.");
103 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ObjectRedirector");
104 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindTarget);
106 Вызывает InSection.AddMenuEntry("Redirector_FindTarget", Label, ToolTip, Icon, UIAction)
109 Объявляет — const TAttribute<FText> Label = LOCTEXT("Redirector_UpdateReferencers", "Update Redirector References");
110 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Redirector_FixUpTooltip", "Finds references to selected redirectors and resaves the referencing assets if possible, so that they reference the target of the redirector directly instead.");
111 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ObjectRedirector");
112 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFixUp);
114 Вызывает InSection.AddMenuEntry("Redirector_UpdateReferencers", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170141"></a>

## UAssetDefinition_Redirector::ActivateAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Redirector.cpp, строка 121 · function

```
EAssetCommandResult UAssetDefinition_Redirector::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 121–135

```
123 Если ( ActivateArgs.ActivationMethod == EAssetActivationMethod::DoubleClicked || ActivateArgs.ActivationMethod == EAssetActivationMethod::Opened )
126   Объявляет — TArray<UObjectRedirector*> Redirectors = ActivateArgs.LoadObjects<UObjectRedirector>();
127   Если ( Redirectors.Num() > 0 )
129     Вызывает RedirectorUtilities::FindTargets(Redirectors)
130     Возвращает EAssetCommandResult::Handled
134 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-170142"></a>

## UAssetDefinition_SlateBrush::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateBrush.h, строка 17 · function

```
FText UAssetDefinition_SlateBrush::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SlateBrush", "Slate Brush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SlateBrush", "Slate Brush")
```

<a id="sym-170143"></a>

## UAssetDefinition_SlateBrush::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateBrush.h, строка 18 · function

```
FLinearColor UAssetDefinition_SlateBrush::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(105, 165, 60))
```

<a id="sym-170144"></a>

## UAssetDefinition_SlateBrush::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateBrush.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SlateBrush::GetAssetClass() const
```

Возвращает результат USlateBrushAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USlateBrushAsset::StaticClass()
```

<a id="sym-170145"></a>

## UAssetDefinition_SlateBrush::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateBrush.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SlateBrush::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::UI, NSLOCTEXT("AssetDefinition", "SlateBrush_SubMenu", "Slate"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170146"></a>

## UAssetDefinition_SlateWidgetStyle::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.cpp, строка 10 · function

```
EAssetCommandResult UAssetDefinition_SlateWidgetStyle::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 10–33

```
12 Операция — struct Local { static TArray<UObject*> GetSubObjects(const TArray<UObject*>& InObjects) { TArray<UObject*> SubObjects; for(UObject* Object : InObjects) { auto Style = Cast<USlateWidgetStyleAsset>(Object); if(Style && Style->CustomStyle) { SubObjects.Add(Style->CustomStyle); } } return SubObjects; } }
29 Объявляет — const TArray<UObject*> Objects(OpenArgs.LoadObjects<USlateWidgetStyleAsset>());
30 Вызывает FSimpleAssetEditor::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Objects, FSimpleAssetEditor::FGetDetailsViewObjects::CreateStatic(&Local::GetSubObjects))
32 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170147"></a>

## UAssetDefinition_SlateWidgetStyle::OpenAssets::Local::GetSubObjects

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.cpp, строка 14 · function

```
TArray<UObject * > UAssetDefinition_SlateWidgetStyle::OpenAssets::Local::GetSubObjects(const TArray<UObject * > & InObjects)
```

AST · строки 14–26

```
16 Объявляет — TArray<UObject*> SubObjects;
17 Перебор — for(UObject* Object : InObjects)
19   Объявляет — auto Style = Cast<USlateWidgetStyleAsset>(Object);
20   Если (Style && Style->CustomStyle)
22     Вызывает SubObjects.Add(Style->CustomStyle)
25 Возвращает SubObjects
```

<a id="sym-170148"></a>

## UAssetDefinition_SlateWidgetStyle::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.h, строка 17 · function

```
FText UAssetDefinition_SlateWidgetStyle::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SlateStyle", "Slate Widget Style". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SlateStyle", "Slate Widget Style")
```

<a id="sym-170149"></a>

## UAssetDefinition_SlateWidgetStyle::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.h, строка 18 · function

```
FLinearColor UAssetDefinition_SlateWidgetStyle::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(62, 140, 35))
```

<a id="sym-170150"></a>

## UAssetDefinition_SlateWidgetStyle::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SlateWidgetStyle::GetAssetClass() const
```

Возвращает результат USlateWidgetStyleAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USlateWidgetStyleAsset::StaticClass()
```

<a id="sym-170151"></a>

## UAssetDefinition_SlateWidgetStyle::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SlateWidgetStyle::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::UI, NSLOCTEXT("AssetDefinition", "SlateStyle_SubMenu", "Slate"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170152"></a>

## UAssetDefinition_SlateWidgetStyle::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SlateWidgetStyle.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_SlateWidgetStyle::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170146)

<a id="sym-170153"></a>

## MenuExtension_SparseVolumeTexture::ExecuteCreateMaterial

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 17 · function

```
void MenuExtension_SparseVolumeTexture::ExecuteCreateMaterial(const FToolMenuContext & InContext)
```

AST · строки 17–32

```
19 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
21 Вызывает IAssetTools::Get().CreateAssetsFrom<USparseVolumeTexture>( CBContext->LoadSelectedObjects<USparseVolumeTexture>(), GetDefault<USparseVolumeTextureMaterialFactoryNew>()->GetSupportedClass(), TEXT("_Mat"), [](USparseVolumeTexture* SourceObject) { USparseVolumeTextureMaterialFactoryNew* Factory = NewObject<USparseVolumeTextureMaterialFactoryNew>(); Factory->InitialTexture = SourceObject; return Factory; } )
```

<a id="sym-170154"></a>

## MenuExtension_SparseVolumeTexture::ExecuteCreateMaterial::__anonb09b60e70102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 26 · function

```
MenuExtension_SparseVolumeTexture::ExecuteCreateMaterial::__anonb09b60e70102(USparseVolumeTexture* SourceObject)
```

Лямбда AST · строки 26–30

```
25 Захват лямбды — []
27 Объявляет — USparseVolumeTextureMaterialFactoryNew* Factory = NewObject<USparseVolumeTextureMaterialFactoryNew>();
28 Записывает в Factory->InitialTexture значение SourceObject
29 Возвращает Factory
```

<a id="sym-170155"></a>

## MenuExtension_SparseVolumeTexture::ExecuteCreateMaterialInstance

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 34 · function

```
void MenuExtension_SparseVolumeTexture::ExecuteCreateMaterialInstance(const FToolMenuContext & InContext)
```

AST · строки 34–49

```
36 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
38 Вызывает IAssetTools::Get().CreateAssetsFrom<USparseVolumeTexture>( CBContext->LoadSelectedObjects<USparseVolumeTexture>(), GetDefault<USparseVolumeTextureMaterialInstanceFactoryNew>()->GetSupportedClass(), TEXT("_MIC"), [](USparseVolumeTexture* SourceObject) { USparseVolumeTextureMaterialInstanceFactoryNew* Factory = NewObject<USparseVolumeTextureMaterialInstanceFactoryNew>(); Factory->InitialTexture = SourceObject; return Factory; } )
```

<a id="sym-170156"></a>

## MenuExtension_SparseVolumeTexture::ExecuteCreateMaterialInstance::__anonb09b60e70202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 43 · function

```
MenuExtension_SparseVolumeTexture::ExecuteCreateMaterialInstance::__anonb09b60e70202(USparseVolumeTexture* SourceObject)
```

Лямбда AST · строки 43–47

```
42 Захват лямбды — []
44 Объявляет — USparseVolumeTextureMaterialInstanceFactoryNew* Factory = NewObject<USparseVolumeTextureMaterialInstanceFactoryNew>();
45 Записывает в Factory->InitialTexture значение SourceObject
46 Возвращает Factory
```

<a id="sym-170157"></a>

## MenuExtension_SparseVolumeTexture::ExtendAssetActions

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 51 · function

```
void MenuExtension_SparseVolumeTexture::ExtendAssetActions()
```

AST · строки 51–97

```
53 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
55 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USparseVolumeTexture::StaticClass())->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); { const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterial", "Create Material"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialTooltip", "Creates a new material using this sparse volume texture."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterial); InSection.AddMenuEntry("Texture_CreateMaterial", Label, ToolTip, Icon, UIAction); } } } ) )
76 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USparseVolumeTexture::StaticClass())->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); { const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterialInstance", "Create Material Instance"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialInstanceTooltip", "Creates a new material instance using this sparse volume texture."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterialInstance); InSection.AddMenuEntry("Texture_CreateMaterialInstance", Label, ToolTip, Icon, UIAction); } } } ) )
```

<a id="sym-170158"></a>

## MenuExtension_SparseVolumeTexture::ExtendAssetActions::__anonb09b60e70302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 59 · function

```
MenuExtension_SparseVolumeTexture::ExtendAssetActions::__anonb09b60e70302(UToolMenu* InMenu)
```

Лямбда AST · строки 59–72

```
58 Захват лямбды — []
60 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
61 Если (Context && Context->SelectedAssets.Num() > 0)
63   Объявляет — FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions");
65   Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterial", "Create Material");
66   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialTooltip", "Creates a new material using this sparse volume texture.");
67   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material");
68   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterial);
69   Вызывает InSection.AddMenuEntry("Texture_CreateMaterial", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170159"></a>

## MenuExtension_SparseVolumeTexture::ExtendAssetActions::__anonb09b60e70402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 80 · function

```
MenuExtension_SparseVolumeTexture::ExtendAssetActions::__anonb09b60e70402(UToolMenu* InMenu)
```

Лямбда AST · строки 80–93

```
79 Захват лямбды — []
81 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
82 Если (Context && Context->SelectedAssets.Num() > 0)
84   Объявляет — FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions");
86   Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterialInstance", "Create Material Instance");
87   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialInstanceTooltip", "Creates a new material instance using this sparse volume texture.");
88   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material");
89   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterialInstance);
90   Вызывает InSection.AddMenuEntry("Texture_CreateMaterialInstance", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170160"></a>

## MenuExtension_SparseVolumeTexture::__anonb09b60e70502

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.cpp, строка 102 · function

```
MenuExtension_SparseVolumeTexture::__anonb09b60e70502
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateStatic(&ExtendAssetActions))
```

<a id="sym-170161"></a>

## UAssetDefinition_SparseVolumeTexture::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 18 · function

```
FText UAssetDefinition_SparseVolumeTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SparseVolumeTexture", "BaseSparseVolumeTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SparseVolumeTexture", "BaseSparseVolumeTexture")
```

<a id="sym-170162"></a>

## UAssetDefinition_SparseVolumeTexture::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 19 · function

```
FLinearColor UAssetDefinition_SparseVolumeTexture::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(255, 128, 64))
```

<a id="sym-170163"></a>

## UAssetDefinition_SparseVolumeTexture::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SparseVolumeTexture::GetAssetClass() const
```

Возвращает результат USparseVolumeTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает USparseVolumeTexture::StaticClass()
```

<a id="sym-170164"></a>

## UAssetDefinition_SparseVolumeTexture::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SparseVolumeTexture::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { EAssetCategoryPaths::Texture };
24 Возвращает Categories
```

<a id="sym-170165"></a>

## UAssetDefinition_SparseVolumeTexture::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 26 · function

```
bool UAssetDefinition_SparseVolumeTexture::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-170166"></a>

## UAssetDefinition_StaticSparseVolumeTexture::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 37 · function

```
FText UAssetDefinition_StaticSparseVolumeTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_StaticSparseVolumeTexture", "StaticSparseVolumeTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_StaticSparseVolumeTexture", "StaticSparseVolumeTexture")
```

<a id="sym-170167"></a>

## UAssetDefinition_StaticSparseVolumeTexture::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 38 · function

```
TSoftClassPtr<UObject> UAssetDefinition_StaticSparseVolumeTexture::GetAssetClass() const
```

Возвращает результат UStaticSparseVolumeTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает UStaticSparseVolumeTexture::StaticClass()
```

<a id="sym-170168"></a>

## UAssetDefinition_AnimatedSparseVolumeTexture::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 49 · function

```
FText UAssetDefinition_AnimatedSparseVolumeTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimatedSparseVolumeTexture", "AnimatedSparseVolumeTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimatedSparseVolumeTexture", "AnimatedSparseVolumeTexture")
```

<a id="sym-170169"></a>

## UAssetDefinition_AnimatedSparseVolumeTexture::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SparseVolumeTexture.h, строка 50 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimatedSparseVolumeTexture::GetAssetClass() const
```

Возвращает результат UAnimatedSparseVolumeTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает UAnimatedSparseVolumeTexture::StaticClass()
```

<a id="sym-170170"></a>

## UAssetDefinition_SpecularProfile::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SpecularProfile.h, строка 17 · function

```
FText UAssetDefinition_SpecularProfile::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SpecularProfile", "Specular Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SpecularProfile", "Specular Profile")
```

<a id="sym-170171"></a>

## UAssetDefinition_SpecularProfile::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SpecularProfile.h, строка 18 · function

```
FLinearColor UAssetDefinition_SpecularProfile::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128, 128, 255))
```

<a id="sym-170172"></a>

## UAssetDefinition_SpecularProfile::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SpecularProfile.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SpecularProfile::GetAssetClass() const
```

Возвращает результат USpecularProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USpecularProfile::StaticClass()
```

<a id="sym-170173"></a>

## UAssetDefinition_SpecularProfile::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SpecularProfile.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SpecularProfile::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Profiles", "Profiles"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170174"></a>

## UAssetDefinition_StaticMesh::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 23 · function

```
UThumbnailInfo * UAssetDefinition_StaticMesh::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 23–26

```
25 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-170175"></a>

## UAssetDefinition_StaticMesh::GetAssetOpenSupport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 28 · function

```
FAssetOpenSupport UAssetDefinition_StaticMesh::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View)
```

<a id="sym-170176"></a>

## UAssetDefinition_StaticMesh::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_StaticMesh::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–43

```
35 Объявляет — IStaticMeshEditorModule* StaticMeshEditorModule = &FModuleManager::LoadModuleChecked<IStaticMeshEditorModule>( "StaticMeshEditor" );
37 Перебор — for (UStaticMesh* Mesh : OpenArgs.LoadObjects<UStaticMesh>())
39   Вызывает StaticMeshEditorModule->CreateStaticMeshEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Mesh)
42 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170177"></a>

## MenuExtension_StaticMesh::ExecuteSaveGeneratedLODsInPackage

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 63 · function

```
void MenuExtension_StaticMesh::ExecuteSaveGeneratedLODsInPackage(const FToolMenuContext & InContext)
```

AST · строки 63–72

```
65 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
67   Перебор — for (UStaticMesh* StaticMesh : CBContext->LoadSelectedObjects<UStaticMesh>())
69     Вызывает StaticMesh->GenerateLodsInPackage()
```

<a id="sym-170178"></a>

## MenuExtension_StaticMesh::ExecuteRemoveVertexColors

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 74 · function

```
void MenuExtension_StaticMesh::ExecuteRemoveVertexColors(const FToolMenuContext & InContext)
```

AST · строки 74–88

```
76 Объявляет — const FText WarningMessage = LOCTEXT("Warning_RemoveVertexColors", "Are you sure you want to remove vertex colors from all selected meshes?  There is no undo available.");
77 Если (FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage) == EAppReturnType::Yes)
79   Объявляет — FScopedSlowTask SlowTask(1.0f, LOCTEXT("RemovingVertexColors", "Removing Vertex Colors"));
80   Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
82     Перебор — for (UStaticMesh* StaticMesh : CBContext->LoadSelectedObjects<UStaticMesh>())
84       Вызывает StaticMesh->RemoveVertexColors()
```

<a id="sym-170179"></a>

## MenuExtension_StaticMesh::IsNaniteEnabled

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 94 · function

```
bool MenuExtension_StaticMesh::IsNaniteEnabled(const FAssetData & StaticMeshAsset)
```

AST · строки 94–98

```
96 Объявляет — bool bNaniteEnabled = false;
97 Возвращает StaticMeshAsset.GetTagValue<bool>(NAME_NaniteEnabled, bNaniteEnabled) && bNaniteEnabled
```

<a id="sym-170180"></a>

## MenuExtension_StaticMesh::ModifyNaniteEnable

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 100 · function

```
void MenuExtension_StaticMesh::ModifyNaniteEnable(const TArray<UStaticMesh * > & Objects,bool bNaniteEnable)
```

AST · строки 100–129

```
102 Объявляет — TArray<UStaticMesh*> Meshes;
103 Вызывает Meshes.Reserve(Objects.Num())
105 Перебор — for (UStaticMesh* Mesh: Objects)
107   Если (Mesh && Mesh->GetNaniteSettings().bEnabled != bNaniteEnable)
109     Вызывает Meshes.Add(Mesh)
113 Объявляет — FStaticMeshCompilingManager::FFinishCompilationOptions FinishCompilationOptions;
114 Записывает в FinishCompilationOptions.bIncludeDependentMeshes значение true
115 Вызывает FStaticMeshCompilingManager::Get().FinishCompilation(Meshes, FinishCompilationOptions)
117 Перебор — for (UStaticMesh* Mesh : Meshes)
119   Записывает в Mesh->GetNaniteSettings().bEnabled значение bNaniteEnable
122 Вызывает UStaticMesh::BatchBuild(Meshes)
124 Перебор — for (UStaticMesh* Mesh : Meshes)
126   Вызывает Mesh->MarkPackageDirty()
127   Вызывает Mesh->OnMeshChanged.Broadcast()
```

<a id="sym-170181"></a>

## MenuExtension_StaticMesh::ExecuteNaniteEnable

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 131 · function

```
void MenuExtension_StaticMesh::ExecuteNaniteEnable(const FToolMenuContext & InContext)
```

AST · строки 131–138

```
133 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
134 Объявляет — TArray<UStaticMesh*> RegularMeshes = Context->LoadSelectedObjectsIf<UStaticMesh>([](const FAssetData& AssetData) { return !IsNaniteEnabled(AssetData); });
137 Вызывает ModifyNaniteEnable(RegularMeshes, true)
```

<a id="sym-170182"></a>

## MenuExtension_StaticMesh::ExecuteNaniteEnable::__anon702685650102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 134 · function

```
MenuExtension_StaticMesh::ExecuteNaniteEnable::__anon702685650102(const FAssetData& AssetData)
```

Лямбда AST · строки 134–136

```
134 Захват лямбды — []
135 Возвращает !IsNaniteEnabled(AssetData)
```

<a id="sym-170183"></a>

## MenuExtension_StaticMesh::ExecuteNaniteDisable

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 140 · function

```
void MenuExtension_StaticMesh::ExecuteNaniteDisable(const FToolMenuContext & InContext)
```

AST · строки 140–147

```
142 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
143 Объявляет — TArray<UStaticMesh*> NaniteMeshes = Context->LoadSelectedObjectsIf<UStaticMesh>([](const FAssetData& AssetData) { return IsNaniteEnabled(AssetData); });
146 Вызывает ModifyNaniteEnable(NaniteMeshes, false)
```

<a id="sym-170184"></a>

## MenuExtension_StaticMesh::ExecuteNaniteDisable::__anon702685650202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 143 · function

```
MenuExtension_StaticMesh::ExecuteNaniteDisable::__anon702685650202(const FAssetData& AssetData)
```

Лямбда AST · строки 143–145

```
143 Захват лямбды — []
144 Возвращает IsNaniteEnabled(AssetData)
```

<a id="sym-170185"></a>

## MenuExtension_StaticMesh::GetNaniteMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 149 · function

```
void MenuExtension_StaticMesh::GetNaniteMenu(UToolMenu * Menu)
```

AST · строки 149–224

```
151 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
153 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("NaniteActions");
156 Объявляет — const TAttribute<FText> Label = LOCTEXT("StaticMesh_NaniteToggle", "Nanite");
157 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("StaticMesh_NaniteToggleTooltip", "Toggle Nanite support on the selected meshes.");
158 Объявляет — const FSlateIcon Icon = FSlateIcon();
160 Объявляет — FToolUIAction UIAction;
161 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext)) { const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); }); const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); }); if ((bContainsTrue && bContainsFalse) || bContainsTrue) { ExecuteNaniteDisable(InContext); } else { ExecuteNaniteEnable(InContext); } } })
178 Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext)) { const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); }); const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); }); return bContainsTrue && bContainsFalse ? ECheckBoxState::Undetermined : (bContainsTrue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked); } return ECheckBoxState::Undetermined; })
190 Вызывает Section.AddMenuEntry("StaticMesh_NaniteToggle", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton)
193 Вызывает Section.AddSeparator("Nanite_EnableDisableOptions")
195 Объявляет — const int32 NaniteMeshes = Algo::Accumulate(Context->SelectedAssets, 0, [](int32 Value, const FAssetData& StaticMeshAsset) { bool bNaniteEnabled = false; return (StaticMeshAsset.GetTagValue<bool>(NAME_NaniteEnabled, bNaniteEnabled) && bNaniteEnabled) ? Value + 1 : Value; });
202 Объявляет — const int32 RegularMeshes = Context->SelectedAssets.Num() - NaniteMeshes;
204 Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("StaticMesh_NaniteEnableAll", "Enable Nanite ({0} Meshes)"), RegularMeshes);
205 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("StaticMesh_NaniteEnableAllTooltip", "Enables support for Nanite on the selected meshes.");
206 Объявляет — const FSlateIcon Icon = FSlateIcon();
208 Объявляет — FToolUIAction UIAction;
209 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNaniteEnable)
210 Вызывает UIAction.CanExecuteAction.BindLambda([RegularMeshes](const FToolMenuContext&) { return RegularMeshes > 0; })
211 Вызывает Section.AddMenuEntry("StaticMesh_EnableNanite", Label, ToolTip, Icon, UIAction)
215 Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("StaticMesh_NaniteDisableAll", "Disable Nanite ({0} Meshes)"), NaniteMeshes);
216 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("StaticMesh_NaniteDisableAllTooltip", "Disables support for Nanite on the selected meshes.");
217 Объявляет — const FSlateIcon Icon = FSlateIcon();
219 Объявляет — FToolUIAction UIAction;
220 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNaniteDisable)
221 Вызывает UIAction.CanExecuteAction.BindLambda([NaniteMeshes](const FToolMenuContext&) { return NaniteMeshes > 0; })
222 Вызывает Section.AddMenuEntry("StaticMesh_DisableNanite", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170186"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 162 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 162–177

```
161 Захват лямбды — []
163 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
165   Объявляет — const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); });
166   Объявляет — const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); });
168   Если ((bContainsTrue && bContainsFalse) || bContainsTrue)
170     Вызывает ExecuteNaniteDisable(InContext)
172   Иначе
174     Вызывает ExecuteNaniteEnable(InContext)
```

<a id="sym-170187"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650302::__anon702685650402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 165 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650302::__anon702685650402(const FAssetData& InAsset)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает IsNaniteEnabled(InAsset)
```

<a id="sym-170188"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650302::__anon702685650502

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 166 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650302::__anon702685650502(const FAssetData& InAsset)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает !IsNaniteEnabled(InAsset)
```

<a id="sym-170189"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650602

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 179 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 179–188

```
178 Захват лямбды — []
180 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
182   Объявляет — const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); });
183   Объявляет — const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); });
184   Возвращает bContainsTrue && bContainsFalse ? ECheckBoxState::Undetermined : (bContainsTrue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
187 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-170190"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650602::__anon702685650702

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 182 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650602::__anon702685650702(const FAssetData& InAsset)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — []
182 Возвращает IsNaniteEnabled(InAsset)
```

<a id="sym-170191"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650602::__anon702685650802

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 183 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650602::__anon702685650802(const FAssetData& InAsset)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Возвращает !IsNaniteEnabled(InAsset)
```

<a id="sym-170192"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650902

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 196 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650902(int32 Value, const FAssetData& StaticMeshAsset)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — []
197 Объявляет — bool bNaniteEnabled = false;
198 Возвращает (StaticMeshAsset.GetTagValue<bool>(NAME_NaniteEnabled, bNaniteEnabled) && bNaniteEnabled) ? Value + 1 : Value
```

<a id="sym-170193"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650a02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 210 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650a02(const FToolMenuContext&)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [RegularMeshes]
210 Возвращает RegularMeshes > 0
```

<a id="sym-170194"></a>

## MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650b02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 221 · function

```
MenuExtension_StaticMesh::GetNaniteMenu::__anon702685650b02(const FToolMenuContext&)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [NaniteMeshes]
221 Возвращает NaniteMeshes > 0
```

<a id="sym-170195"></a>

## MenuExtension_StaticMesh::ExecuteImportMeshLOD

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 229 · function

```
void MenuExtension_StaticMesh::ExecuteImportMeshLOD(const FToolMenuContext &,FAssetData StaticMeshAsset,int32 LOD,bool bReimportWithNewFile)
```

AST · строки 229–235

```
231 Если (UStaticMesh* Mesh = Cast<UStaticMesh>(StaticMeshAsset.GetAsset()))
233   Вызывает FbxMeshUtils::ImportMeshLODDialog(Mesh, LOD, true, bReimportWithNewFile)
```

<a id="sym-170196"></a>

## MenuExtension_StaticMesh::ExecuteImportHiResMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 237 · function

```
void MenuExtension_StaticMesh::ExecuteImportHiResMesh(const FToolMenuContext & InContext)
```

AST · строки 237–247

```
239 Если (UStaticMesh* StaticMesh = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UStaticMesh>(InContext))
241   Если (FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(StaticMesh))
243     Вызывает FEditorDelegates::RefreshEditor.Broadcast()
244     Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-170197"></a>

## MenuExtension_StaticMesh::ExecuteReimportHiResMeshWithNewFile

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 249 · function

```
void MenuExtension_StaticMesh::ExecuteReimportHiResMeshWithNewFile(const FToolMenuContext & InContext)
```

AST · строки 249–260

```
251 Если (UStaticMesh* StaticMesh = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UStaticMesh>(InContext))
253   Записывает в StaticMesh->GetHiResSourceModel().SourceImportFilename значение FString()
254   Если (FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(StaticMesh))
256     Вызывает FEditorDelegates::RefreshEditor.Broadcast()
257     Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-170198"></a>

## MenuExtension_StaticMesh::ExecuteRemoveHiResMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 262 · function

```
void MenuExtension_StaticMesh::ExecuteRemoveHiResMesh(const FToolMenuContext & InContext)
```

AST · строки 262–272

```
264 Если (UStaticMesh* StaticMesh = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UStaticMesh>(InContext))
266   Если (FbxMeshUtils::RemoveStaticMeshHiRes(StaticMesh))
268     Вызывает FEditorDelegates::RefreshEditor.Broadcast()
269     Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-170199"></a>

## MenuExtension_StaticMesh::HasHiResMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 275 · function

```
TOptional<bool> MenuExtension_StaticMesh::HasHiResMesh(const FAssetData & StaticMeshAsset)
```

AST · строки 275–284

```
277 Объявляет — bool bHasHiResMesh = false;
278 Если (StaticMeshAsset.GetTagValue<bool>(NAME_HasHiResMesh, bHasHiResMesh))
280   Возвращает bHasHiResMesh
283 Возвращает TOptional<bool>()
```

<a id="sym-170200"></a>

## MenuExtension_StaticMesh::GetImportHiResMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 286 · function

```
void MenuExtension_StaticMesh::GetImportHiResMenu(UToolMenu * Menu)
```

AST · строки 286–342

```
288 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
289 Вызывает check(Context->SelectedAssets.Num() == 1)
290 Объявляет — const FAssetData& StaticMeshAsset = Context->SelectedAssets[0];
292 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("HighResMeshActions");
294 Объявляет — const TOptional<bool> bHasHighResMesh = HasHiResMesh(StaticMeshAsset);
298 Если (!bHasHighResMesh.Get(false))
300   Объявляет — const TAttribute<FText> Label = LOCTEXT("Import_HighRes", "Import High Res...");
301   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Import_HighResTip", "Adds a high resolution version of the mesh. Used instead of LOD0 by systems that can benefit from more detailed geometry (Nanite, modeling, etc.).");
302   Объявляет — const FSlateIcon Icon = FSlateIcon();
304   Объявляет — FToolUIAction UIAction;
305   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteImportHiResMesh)
306   Вызывает Section.AddMenuEntry("Import_HighRes", Label, ToolTip, Icon, UIAction)
308 Иначе
311   Объявляет — const TAttribute<FText> Label = LOCTEXT("Reimport_HighRes", "Reimport High Res");
312   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Reimport_HighRes_Tip", "Reimport over existing the existing high res mesh.");
313   Объявляет — const FSlateIcon Icon = FSlateIcon();
315   Объявляет — FToolUIAction UIAction;
316   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteImportHiResMesh)
317   Вызывает Section.AddMenuEntry("Reimport_HighRes", Label, ToolTip, Icon, UIAction)
320   Объявляет — const TAttribute<FText> Label = LOCTEXT("Reimport_HighRes_WithNewFile", "Reimport High Res with new file...");
321   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Reimport_HighRes_WithNewFileTip", "Reimport the high resolution version of the mesh with a new file.");
322   Объявляет — const FSlateIcon Icon = FSlateIcon();
324   Объявляет — FToolUIAction UIAction;
325   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteReimportHiResMeshWithNewFile)
326   Вызывает Section.AddMenuEntry("Reimport_HighRes_WithNewFile", Label, ToolTip, Icon, UIAction)
333 Объявляет — const TAttribute<FText> Label = LOCTEXT("Remove_HighRes", "Remove High Res");
334 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Remove_HighRes_Tip", "Remove the high res version of the mesh");
335 Объявляет — const FSlateIcon Icon = FSlateIcon();
337 Объявляет — FToolUIAction UIAction;
338 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteRemoveHiResMesh)
339 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([bHasHighResMesh](const FToolMenuContext& Context) { return bHasHighResMesh.Get(true); })
340 Вызывает Section.AddMenuEntry("Remove_HighRes", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170201"></a>

## MenuExtension_StaticMesh::GetImportHiResMenu::__anon702685650c02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 339 · function

```
MenuExtension_StaticMesh::GetImportHiResMenu::__anon702685650c02(const FToolMenuContext& Context)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [bHasHighResMesh]
339 Возвращает bHasHighResMesh.Get(true)
```

<a id="sym-170202"></a>

## MenuExtension_StaticMesh::ExecuteCopyLODSettings

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 344 · function

```
void MenuExtension_StaticMesh::ExecuteCopyLODSettings(const FToolMenuContext & InContext)
```

AST · строки 344–350

```
346 Если (UStaticMesh* StaticMesh = UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset<UStaticMesh>(InContext))
348   Записывает в LODCopyMesh значение StaticMesh
```

<a id="sym-170203"></a>

## MenuExtension_StaticMesh::ExecutePasteLODSettings

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 352 · function

```
void MenuExtension_StaticMesh::ExecutePasteLODSettings(const FToolMenuContext & InContext)
```

AST · строки 352–396

```
354 Если (!LODCopyMesh.IsValid())
356   Завершает вызов без значения
360 Операция — struct FLODSettings { FMeshReductionSettings ReductionSettings; float ScreenSize; }
366 Объявляет — TArray<FLODSettings> LODSettings;
367 Вызывает LODSettings.AddZeroed(FMath::Min(LODCopyMesh->GetNumSourceModels(), MAX_STATIC_MESH_LODS))
368 Цикл — for (int32 i = 0; i < LODSettings.Num(); i++)
370   Записывает в LODSettings[i].ReductionSettings значение LODCopyMesh->GetSourceModel(i).ReductionSettings
371   Записывает в LODSettings[i].ScreenSize значение LODCopyMesh->GetSourceModel(i).ScreenSize.Default
374 Объявляет — const bool bAutoComputeLODScreenSize = LODCopyMesh->GetAutoComputeLODScreenSize();
376 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
379 Перебор — for (UStaticMesh* Mesh : Context->LoadSelectedObjects<UStaticMesh>())
381   Объявляет — const int32 LODCount = LODSettings.Num();
382   Вызывает Mesh->SetNumSourceModels(LODCount)
384   Цикл — for (int32 i = 0; i < LODCount; i++)
386     Объявляет — FStaticMeshSourceModel& SrcModel = Mesh->GetSourceModel(i);
387     Записывает в SrcModel.ReductionSettings значение LODSettings[i].ReductionSettings
388     Записывает в SrcModel.ScreenSize.Default значение LODSettings[i].ScreenSize
391   Вызывает Mesh->SetAutoComputeLODScreenSize(bAutoComputeLODScreenSize)
393   Вызывает Mesh->PostEditChange()
394   Вызывает Mesh->MarkPackageDirty()
```

<a id="sym-170204"></a>

## MenuExtension_StaticMesh::CanPasteLODSettings

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 398 · function

```
bool MenuExtension_StaticMesh::CanPasteLODSettings(const FToolMenuContext & InContext)
```

Возвращает результат LODCopyMesh.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает LODCopyMesh.IsValid()
```

<a id="sym-170205"></a>

## MenuExtension_StaticMesh::GetNumberOfLODs

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 404 · function

```
int32 MenuExtension_StaticMesh::GetNumberOfLODs(const FAssetData & StaticMeshAsset)
```

AST · строки 404–408

```
406 Объявляет — int32 NumberOfLODs = 0;
407 Возвращает StaticMeshAsset.GetTagValue<int32>(NAME_LODs, NumberOfLODs) ? NumberOfLODs : 0
```

<a id="sym-170206"></a>

## MenuExtension_StaticMesh::GetImportLODMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 410 · function

```
void MenuExtension_StaticMesh::GetImportLODMenu(UToolMenu * Menu,bool bReimportWithNewFile)
```

AST · строки 410–439

```
412 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
413 Вызывает check(Context->SelectedAssets.Num() == 1)
415 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ImportLODMenu");
417 Объявляет — const FAssetData& StaticMeshAsset = Context->SelectedAssets[0];
420 Объявляет — const int32 OriginalLodCount = GetNumberOfLODs(StaticMeshAsset);
421 Объявляет — const int32 LodCount = OriginalLodCount+ (bReimportWithNewFile ? 0 : 1);
423 Цикл — for (int32 LOD = 1; LOD < LodCount; ++LOD)
425   Объявляет — FText Label = FText::Format(LOCTEXT("Reimport LOD (number)", "Reimport LOD {0}"), LOD);
426   Объявляет — FText ToolTip = LOCTEXT("ReimportTip", "Reimport over existing LOD");
427   Если (LOD == OriginalLodCount)
429     Записывает в Label значение FText::Format(LOCTEXT("Add LOD (number)", "Add LOD {0}"), LOD)
430     Записывает в ToolTip значение LOCTEXT("NewImportTip", "Import new LOD")
434   Объявляет — const FSlateIcon Icon = FSlateIcon();
435   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteImportMeshLOD, StaticMeshAsset, LOD, bReimportWithNewFile);
436   Вызывает Section.AddMenuEntry(*FString::Printf(TEXT("LOD_%d"), LOD), Label, ToolTip, Icon, UIAction)
```

<a id="sym-170207"></a>

## MenuExtension_StaticMesh::GetLODMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 441 · function

```
void MenuExtension_StaticMesh::GetLODMenu(UToolMenu * Menu)
```

AST · строки 441–503

```
443 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
444 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("LODActions");
446 Если (Context->SelectedAssets.Num() == 1)
448   Объявляет — constexpr bool bReimportWithNewFile = true;
449   Вызывает Section.AddSubMenu( "ImportLODsMenu", NSLOCTEXT("AssetTypeActions_StaticMesh", "StaticMesh_ImportLOD", "Import LOD"), NSLOCTEXT("AssetTypeActions_StaticMesh", "StaticMesh_ImportLODtooltip", "Imports meshes into the LODs"), FNewToolMenuDelegate::CreateStatic(&GetImportLODMenu, !bReimportWithNewFile) )
456   Вызывает Section.AddSubMenu( "ReimportLODsWithNewFileMenu", NSLOCTEXT("AssetTypeActions_StaticMesh", "StaticMesh_ImportLODWithNewFile", "Reimport LOD With New File"), NSLOCTEXT("AssetTypeActions_StaticMesh", "StaticMesh_ImportLODWithNewFiletooltip", "Reimports meshes LODs with new file."), FNewToolMenuDelegate::CreateStatic(&GetImportLODMenu, bReimportWithNewFile) )
464 Вызывает Section.AddSeparator("CopyPaste")
467 Объявляет — const TAttribute<FText> Label = LOCTEXT("StaticMesh_CopyLOD", "Copy LOD");
468 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("StaticMesh_CopyLODTooltip", "Copies the LOD settings from the selected mesh.");
469 Объявляет — const FSlateIcon Icon = FSlateIcon();
471 Объявляет — FToolUIAction UIAction;
472 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCopyLODSettings)
473 Вызывает UIAction.CanExecuteAction.BindLambda([](const FToolMenuContext& Context) { return UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(Context) == 1; })
474 Вызывает Section.AddMenuEntry("StaticMesh_CopyLOD", Label, ToolTip, Icon, UIAction)
478 Объявляет — FText Label = FText(LOCTEXT("StaticMesh_PasteLOD", "Paste LOD"));
479 Если (LODCopyMesh.IsValid())
481   Записывает в Label значение FText::Format(LOCTEXT("StaticMesh_PasteLODWithName", "Paste LOD from {0}"), FText::FromString(LODCopyMesh->GetName()))
484 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("StaticMesh_PasteLODToltip", "Pastes LOD settings to the selected mesh(es).");
485 Объявляет — const FSlateIcon Icon = FSlateIcon();
487 Объявляет — FToolUIAction UIAction;
488 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecutePasteLODSettings)
489 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanPasteLODSettings)
490 Вызывает Section.AddMenuEntry("StaticMesh_PasteLOD", Label, ToolTip, Icon, UIAction)
493 Если (Context->SelectedAssets.Num() == 1)
495   Вызывает Section.AddSeparator("HighRes")
496   Вызывает Section.AddSubMenu( "ImportHighResMenu", NSLOCTEXT("AssetTypeActions_StaticMesh", "StaticMesh_HiRes", "High Res"), NSLOCTEXT("AssetTypeActions_StaticMesh", "StaticMesh_HiRestooltip", "High resolution version of the mesh. Used instead of LOD0 by systems that can benefit from more detailed geometry (Nanite, modeling, etc.)"), FNewToolMenuDelegate::CreateStatic(&GetImportHiResMenu) )
```

<a id="sym-170208"></a>

## MenuExtension_StaticMesh::GetLODMenu::__anon702685650d02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 473 · function

```
MenuExtension_StaticMesh::GetLODMenu::__anon702685650d02(const FToolMenuContext& Context)
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — []
473 Возвращает UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(Context) == 1
```

<a id="sym-170209"></a>

## MenuExtension_StaticMesh::__anon702685650e02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 505 · function

```
MenuExtension_StaticMesh::__anon702685650e02
```

Лямбда AST · строки 505–559

```
505 Захват лямбды — []
506 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UStaticMesh::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); if (Context && Context->bCanBeModified) { if (CVarEnableSaveGeneratedLODsInPackage.GetValueOnGameThread() != 0) { const TAttribute<FText> Label = LOCTEXT("ObjectContext_SaveGeneratedLODsInPackage", "Save Generated LODs"); const TAttribute<FText> ToolTip = LOCTEXT("ObjectContext_SaveGeneratedLODsInPackageTooltip", "Run the mesh reduce and save the generated LODs as part of the package."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteSaveGeneratedLODsInPackage); InSection.AddMenuEntry("ObjectContext_SaveGeneratedLODsInPackage", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("ObjectContext_ClearVertexColors", "Remove Vertex Colors"); const TAttribute<FText> ToolTip = LOCTEXT("ObjectContext_ClearVertexColorsTooltip", "Removes vertex colors from all LODS in all selected meshes."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.RemoveVertexColors"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteRemoveVertexColors); InSection.AddMenuEntry("ObjectContext_ClearVertexColors", Label, ToolTip, Icon, UIAction); } { InSection.AddSubMenu( "StaticMesh_NaniteMenu", LOCTEXT("StaticMesh_NaniteMenu", "Nanite"), LOCTEXT("StaticMesh_NaniteTooltip", "Nanite Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetNaniteMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") ); } { InSection.AddSubMenu( "StaticMesh_LODMenu", LOCTEXT("StaticMesh_LODMenu", "Level Of Detail"), LOCTEXT("StaticMesh_LODTooltip", "LOD Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetLODMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD") ); } } })); }))
```

<a id="sym-170210"></a>

## MenuExtension_StaticMesh::__anon702685650e02::__anon702685650f02

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 507 · function

```
MenuExtension_StaticMesh::__anon702685650e02::__anon702685650f02()
```

Лямбда AST · строки 507–558

```
506 Захват лямбды — []
508 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
509 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UStaticMesh::StaticClass());
511 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
512 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); if (Context && Context->bCanBeModified) { if (CVarEnableSaveGeneratedLODsInPackage.GetValueOnGameThread() != 0) { const TAttribute<FText> Label = LOCTEXT("ObjectContext_SaveGeneratedLODsInPackage", "Save Generated LODs"); const TAttribute<FText> ToolTip = LOCTEXT("ObjectContext_SaveGeneratedLODsInPackageTooltip", "Run the mesh reduce and save the generated LODs as part of the package."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteSaveGeneratedLODsInPackage); InSection.AddMenuEntry("ObjectContext_SaveGeneratedLODsInPackage", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("ObjectContext_ClearVertexColors", "Remove Vertex Colors"); const TAttribute<FText> ToolTip = LOCTEXT("ObjectContext_ClearVertexColorsTooltip", "Removes vertex colors from all LODS in all selected meshes."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.RemoveVertexColors"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteRemoveVertexColors); InSection.AddMenuEntry("ObjectContext_ClearVertexColors", Label, ToolTip, Icon, UIAction); } { InSection.AddSubMenu( "StaticMesh_NaniteMenu", LOCTEXT("StaticMesh_NaniteMenu", "Nanite"), LOCTEXT("StaticMesh_NaniteTooltip", "Nanite Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetNaniteMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") ); } { InSection.AddSubMenu( "StaticMesh_LODMenu", LOCTEXT("StaticMesh_LODMenu", "Level Of Detail"), LOCTEXT("StaticMesh_LODTooltip", "LOD Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetLODMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD") ); } } }))
```

<a id="sym-170211"></a>

## MenuExtension_StaticMesh::__anon702685650e02::__anon702685650f02::__anon702685651002

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.cpp, строка 513 · function

```
MenuExtension_StaticMesh::__anon702685650e02::__anon702685650f02::__anon702685651002(FToolMenuSection& InSection)
```

Лямбда AST · строки 513–557

```
512 Захват лямбды — []
514 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection);
515 Если (Context && Context->bCanBeModified)
517   Если (CVarEnableSaveGeneratedLODsInPackage.GetValueOnGameThread() != 0)
519     Объявляет — const TAttribute<FText> Label = LOCTEXT("ObjectContext_SaveGeneratedLODsInPackage", "Save Generated LODs");
520     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ObjectContext_SaveGeneratedLODsInPackageTooltip", "Run the mesh reduce and save the generated LODs as part of the package.");
521     Объявляет — const FSlateIcon Icon = FSlateIcon();
523     Объявляет — FToolUIAction UIAction;
524     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteSaveGeneratedLODsInPackage)
525     Вызывает InSection.AddMenuEntry("ObjectContext_SaveGeneratedLODsInPackage", Label, ToolTip, Icon, UIAction)
528   Объявляет — const TAttribute<FText> Label = LOCTEXT("ObjectContext_ClearVertexColors", "Remove Vertex Colors");
529   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ObjectContext_ClearVertexColorsTooltip", "Removes vertex colors from all LODS in all selected meshes.");
530   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.RemoveVertexColors");
532   Объявляет — FToolUIAction UIAction;
533   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteRemoveVertexColors)
534   Вызывает InSection.AddMenuEntry("ObjectContext_ClearVertexColors", Label, ToolTip, Icon, UIAction)
537   Вызывает InSection.AddSubMenu( "StaticMesh_NaniteMenu", LOCTEXT("StaticMesh_NaniteMenu", "Nanite"), LOCTEXT("StaticMesh_NaniteTooltip", "Nanite Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetNaniteMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") )
547   Вызывает InSection.AddSubMenu( "StaticMesh_LODMenu", LOCTEXT("StaticMesh_LODMenu", "Level Of Detail"), LOCTEXT("StaticMesh_LODTooltip", "LOD Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetLODMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD") )
```

<a id="sym-170212"></a>

## UAssetDefinition_StaticMesh::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 17 · function

```
FText UAssetDefinition_StaticMesh::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_StaticMesh", "Static Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_StaticMesh", "Static Mesh")
```

<a id="sym-170213"></a>

## UAssetDefinition_StaticMesh::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 18 · function

```
FLinearColor UAssetDefinition_StaticMesh::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(0, 255, 255))
```

<a id="sym-170214"></a>

## UAssetDefinition_StaticMesh::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_StaticMesh::GetAssetClass() const
```

Возвращает результат UStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UStaticMesh::StaticClass()
```

<a id="sym-170215"></a>

## UAssetDefinition_StaticMesh::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StaticMesh::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic };
23 Возвращает Categories
```

<a id="sym-170216"></a>

## UAssetDefinition_StaticMesh::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 25 · function

```
bool UAssetDefinition_StaticMesh::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-170217"></a>

## UAssetDefinition_StaticMesh::GetAssetOpenSupport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 26 · prototype

```
FAssetOpenSupport UAssetDefinition_StaticMesh::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170175)

<a id="sym-170218"></a>

## UAssetDefinition_StaticMesh::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 28 · prototype

```
UThumbnailInfo * UAssetDefinition_StaticMesh::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170174)

<a id="sym-170219"></a>

## UAssetDefinition_StaticMesh::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_StaticMesh.h, строка 29 · prototype

```
EAssetCommandResult UAssetDefinition_StaticMesh::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170176)

<a id="sym-170220"></a>

## UAssetDefinition_SubUVAnimation::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubUVAnimation.h, строка 17 · function

```
FText UAssetDefinition_SubUVAnimation::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SubUVAnimation", "Sub UV Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SubUVAnimation", "Sub UV Animation")
```

<a id="sym-170221"></a>

## UAssetDefinition_SubUVAnimation::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubUVAnimation.h, строка 18 · function

```
FLinearColor UAssetDefinition_SubUVAnimation::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255,255,255))
```

<a id="sym-170222"></a>

## UAssetDefinition_SubUVAnimation::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubUVAnimation.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SubUVAnimation::GetAssetClass() const
```

Возвращает результат USubUVAnimation::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USubUVAnimation::StaticClass()
```

<a id="sym-170223"></a>

## UAssetDefinition_SubUVAnimation::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubUVAnimation.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SubUVAnimation::GetAssetCategories() const
```

AST · строки 20–27

```
22 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc, NSLOCTEXT("AssetDefinition", "SubUVAnimation_SubMenu", "Other"), ECategoryMenuType::Section) };
26 Возвращает Categories
```

<a id="sym-170224"></a>

## FSubsurfaceProfileTexturePreviewContext::UpdateTexture

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 52 · function

```
void FSubsurfaceProfileTexturePreviewContext::UpdateTexture(int32 Width,int32 Height)
```

AST · строки 52–93

```
54 Если (!Texture || Texture->GetSizeX()!= Width || Texture->GetSizeY()!= Height || Pixels.Num() != Width * Height)
59   Если (Texture)
61     Вызывает Texture->RemoveFromRoot()
64   Записывает в Texture значение UTexture2D::CreateTransient(Width, Height, PF_B8G8R8A8)
65   Вызывает Texture->AddToRoot()
66   Записывает в Texture->SRGB значение true
67   Записывает в Texture->Filter значение TF_Bilinear
68   Записывает в Texture->AddressX значение TA_Clamp
69   Записывает в Texture->AddressY значение TA_Clamp
72 Если (Texture && Pixels.Num() > 0)
74   Вызывает checkf(Width * Height == Pixels.Num(), TEXT("Texture size does not match pixel color dimension"))
76   Объявляет — FTexturePlatformData* PlatformData = Texture->GetPlatformData();
77   Если (PlatformData && PlatformData->Mips.Num() > 0)
79     Объявляет — FByteBulkData& BulkData = PlatformData->Mips[0].BulkData;
80     Объявляет — void* Data = BulkData.Lock(LOCK_READ_WRITE);
81     Вызывает FMemory::Memcpy(Data, Pixels.GetData(), Width * Height * sizeof(FColor))
82     Вызывает BulkData.Unlock()
83     Вызывает Texture->UpdateResource()
87 Вызывает Brush.SetResourceObject(Texture)
88 Записывает в Brush.ImageSize значение FVector2D(Width, Height)
89 Записывает в Brush.DrawAs значение ESlateBrushDrawType::Image
90 Записывает в Brush.Tiling значение ESlateBrushTileType::NoTile
92 Вызывает Image->SetImage(&Brush)
```

<a id="sym-170225"></a>

## GetSubsurfaceProfilePresets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 103 · prototype

```
const TArray<FSubsurfaceProfilePreset> GetSubsurfaceProfilePresets()
```

[Разбор связанной реализации](symbols-0171.md#sym-170236)

<a id="sym-170226"></a>

## FPreviewUtil::ComputeDiffuseMeanFreePathInMm

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 111 · function

```
FLinearColor FPreviewUtil::ComputeDiffuseMeanFreePathInMm(const FSubsurfaceProfileStruct & Settings)
```

AST · строки 111–119

```
113 Вызывает ensure(Settings.bEnableMeanFreePath)
115 Объявляет — FLinearColor SurfaceAlbedo = Settings.SurfaceAlbedo;
116 Объявляет — FLinearColor MFP = Settings.MeanFreePathColor * Settings.MeanFreePathDistance;
117 Объявляет — FLinearColor DMFP = SubsurfaceScattering::BurleyNormalized::GetDiffuseMeanFreePathFromMeanFreePath(SurfaceAlbedo, MFP);
118 Возвращает DMFP * CmToMm
```

<a id="sym-170227"></a>

## FPreviewUtil::CalculateThickness

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 121 · function

```
float FPreviewUtil::CalculateThickness(float ThicknessFraction,float ExtinctionScale)
```

AST · строки 121–129

```
126 Объявляет — const float ScaledMaxTransmissionDistance = MaxTransmissionDistance / (ExtinctionScaleConstant * FMath::Max(ExtinctionScale, 0.001f));
128 Возвращает ThicknessFraction * ScaledMaxTransmissionDistance
```

<a id="sym-170228"></a>

## FPreviewUtil::ComputeTransmission

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 131 · function

```
FLinearColor FPreviewUtil::ComputeTransmission(float ThicknessFraction,const FSubsurfaceProfileStruct & Settings)
```

AST · строки 131–149

```
133 Объявляет — const FLinearColor SurfaceAlbedo = Settings.SurfaceAlbedo;
134 Объявляет — const FLinearColor DiffuseMeanFreePathInMm = ComputeDiffuseMeanFreePathInMm(Settings);
135 Объявляет — const FVector ScalingFactor = SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(SurfaceAlbedo);
137 Объявляет — const float SubsurfaceScatteringUnitInCm = 0.1f;
138 Объявляет — const float UnitScale = (Settings.WorldUnitScale * Settings.DistanceScale) / SubsurfaceScatteringUnitInCm;
139 Объявляет — float InvUnitScale = 1.0 / UnitScale;
141 Объявляет — float ThicknessMm = ThicknessFraction * MaxTransmissionDistance * CmToMm * InvUnitScale;
143 Объявляет — float QueryThicknessMm = ThicknessMm;
144 Объявляет — FVector Transmission = SubsurfaceScattering::BurleyNormalized::TransmissionProfile(QueryThicknessMm, SurfaceAlbedo, ScalingFactor, DiffuseMeanFreePathInMm);
145 Объявляет — FLinearColor Color(Transmission.X, Transmission.Y, Transmission.Z, 1.0f);
146 Обновляет Color операцией *= с Settings.TransmissionTintColor
147 Записывает в Color.A значение 1.0f
148 Возвращает Color.GetClamped()
```

<a id="sym-170229"></a>

## FPreviewUtil::Compute1DDiffusionLUT

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 160 · function

```
TArray<FLinearColor> FPreviewUtil::Compute1DDiffusionLUT(float PixelToMm,int32 NumPixels,float CircleRadiusInMm,const FSubsurfaceProfileStruct & Settings)
```

AST · строки 160–252

```
162 Объявляет — const int32 IntegrateSampleCount = 32;
163 Объявляет — const FLinearColor SurfaceAlbedo = Settings.SurfaceAlbedo;
164 Объявляет — const FLinearColor DiffuseMeanFreePathInMm = ComputeDiffuseMeanFreePathInMm(Settings);
165 Объявляет — const FVector ScalingFactor = SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(SurfaceAlbedo);
167 Объявляет — auto ArcCos = [](float t, float d, float a) { if (t < 1e-12f) { return 0.5f * UE_PI; } return FMath::Acos((d * d + t * t - a * a)/(2*d*t)); };
175 Объявляет — auto Func = [&](float t, float d, float a){ return SubsurfaceScattering::BurleyNormalized::DiffusionProfile( t, FLinearColor::White, ScalingFactor, DiffuseMeanFreePathInMm) * ArcCos(t, d, a); };
180 Объявляет — auto IntegrateSimpson = [&](int32 NumSample /*Event number*/, float u, float v, float d, float a) { float h = (v - u) / NumSample; FVector Sum = Func(u, d, a) + Func(v, d, a); // 1 4 1 // 1 4 1 // ... 1 // 1 4 1 // 1 4 2 4 2...2 4 1 // 0 1 2 3 4... for (int32 i = 1; i < NumSample; ++i) { float t = u + i * h; FVector Value = Func(t, d, a); if (i % 2 == 0) // even number { Sum += Value * 2.0f; } else { Sum += Value * 4.0f; } } return (h / 3.0f) * Sum; };
208 Объявляет — TArray<FLinearColor> LUT;
209 Вызывает LUT.SetNumUninitialized(NumPixels)
211 Цикл — for (int32 i = 0; i < NumPixels; ++i)
213   Объявляет — float DistanceToCenterInMm = i * PixelToMm;
214   Объявляет — FLinearColor Color;
215   Если (i == 0)
218     Объявляет — FVector Transmission = SubsurfaceScattering::BurleyNormalized::TransmissionProfile( CircleRadiusInMm - DistanceToCenterInMm, FLinearColor::White, ScalingFactor, DiffuseMeanFreePathInMm);
220     Записывает в Color значение FLinearColor::White - FLinearColor(Transmission.X, Transmission.Y, Transmission.Z)
222   Иначе
226     Объявляет — float MinBound = 0.5f * PixelToMm;
228     Объявляет — float InnerRadius = CircleRadiusInMm - DistanceToCenterInMm;
229     Объявляет — float LowerBound = FMath::Max(FMath::Abs(DistanceToCenterInMm - CircleRadiusInMm), MinBound);
230     Объявляет — FVector Diffusion = 2.0f * IntegrateSimpson( IntegrateSampleCount, LowerBound, DistanceToCenterInMm + CircleRadiusInMm, DistanceToCenterInMm, CircleRadiusInMm);
237     Если (InnerRadius > MinBound)
239       Объявляет — FVector Transmission = SubsurfaceScattering::BurleyNormalized::TransmissionProfile( InnerRadius, FLinearColor::White, ScalingFactor, DiffuseMeanFreePathInMm);
241       Обновляет Diffusion операцией += с FVector(1 - Transmission.X, 1 - Transmission.Y, 1 - Transmission.Z)
244     Записывает в Color значение FLinearColor(Diffusion.X, Diffusion.Y, Diffusion.Z)
247   Записывает в LUT[i] значение Color
250 Возвращает LUT
```

<a id="sym-170230"></a>

## FPreviewUtil::Compute1DDiffusionLUT::__anonf113bed40102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 167 · function

```
FPreviewUtil::Compute1DDiffusionLUT::__anonf113bed40102(float t, float d, float a)
```

Лямбда AST · строки 167–173

```
167 Захват лямбды — []
168 Если (t < 1e-12f)
170   Возвращает 0.5f * UE_PI
172 Возвращает FMath::Acos((d * d + t * t - a * a)/(2*d*t))
```

<a id="sym-170231"></a>

## FPreviewUtil::Compute1DDiffusionLUT::__anonf113bed40202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 175 · function

```
FPreviewUtil::Compute1DDiffusionLUT::__anonf113bed40202(float t, float d, float a)
```

Лямбда AST · строки 175–178

```
175 Захват лямбды — [&]
176 Возвращает SubsurfaceScattering::BurleyNormalized::DiffusionProfile( t, FLinearColor::White, ScalingFactor, DiffuseMeanFreePathInMm) * ArcCos(t, d, a)
```

<a id="sym-170232"></a>

## FPreviewUtil::Compute1DDiffusionLUT::__anonf113bed40302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 180 · function

```
FPreviewUtil::Compute1DDiffusionLUT::__anonf113bed40302(int32 NumSample , float u, float v, float d, float a)
```

Лямбда AST · строки 180–206

```
180 Захват лямбды — [&]
181 Объявляет — float h = (v - u) / NumSample;
183 Объявляет — FVector Sum = Func(u, d, a) + Func(v, d, a);
190 Цикл — for (int32 i = 1; i < NumSample; ++i)
192   Объявляет — float t = u + i * h;
193   Объявляет — FVector Value = Func(t, d, a);
195   Если (i % 2 == 0)
197     Обновляет Sum операцией += с Value * 2.0f
199   Иначе
201     Обновляет Sum операцией += с Value * 4.0f
205 Возвращает (h / 3.0f) * Sum
```

<a id="sym-170233"></a>

## FPreviewUtil::Sample1DDiffusionLUT

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 254 · function

```
FLinearColor FPreviewUtil::Sample1DDiffusionLUT(float DistanceInMm,float PixelToMm,const TArray<FLinearColor> & CircleDiffusionLUT)
```

AST · строки 254–269

```
256 Объявляет — int32 Num = CircleDiffusionLUT.Num();
257 Объявляет — float Index = DistanceInMm / PixelToMm;
258 Объявляет — int32 Index0 = FMath::Floor(Index);
259 Объявляет — int32 Index1 = FMath::CeilToInt(Index);
261 Если (Index1 >= Num)
263   Возвращает CircleDiffusionLUT[Num - 1]
266 Объявляет — float p = Index - Index0;
268 Возвращает FMath::Lerp(CircleDiffusionLUT[Index0], CircleDiffusionLUT[Index1], p)
```

<a id="sym-170234"></a>

## FPreviewUtil::GetIndexOfPresetByPredicate

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 271 · function

```
int32 FPreviewUtil::GetIndexOfPresetByPredicate(const FSubsurfaceProfileStruct & Settings)
```

AST · строки 271–283

```
273 Объявляет — const TArray<FSubsurfaceProfilePreset>& Presets = GetSubsurfaceProfilePresets();
275 Объявляет — int32 Index = Presets.IndexOfByPredicate([&](const FSubsurfaceProfilePreset& Preset) { return Preset.SurfaceAlbedo.Equals(Settings.SurfaceAlbedo, 0.01f) && Preset.MeanFreePathColor.Equals(Settings.MeanFreePathColor, 0.001f) && FMath::IsNearlyEqual(Preset.MeanFreePathDistance, Settings.MeanFreePathDistance, 0.001f); });
282 Возвращает Index
```

<a id="sym-170235"></a>

## FPreviewUtil::GetIndexOfPresetByPredicate::__anonf113bed40402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 276 · function

```
FPreviewUtil::GetIndexOfPresetByPredicate::__anonf113bed40402(const FSubsurfaceProfilePreset& Preset)
```

Лямбда AST · строки 276–280

```
275 Захват лямбды — [&]
277 Возвращает Preset.SurfaceAlbedo.Equals(Settings.SurfaceAlbedo, 0.01f) && Preset.MeanFreePathColor.Equals(Settings.MeanFreePathColor, 0.001f) && FMath::IsNearlyEqual(Preset.MeanFreePathDistance, Settings.MeanFreePathDistance, 0.001f)
```

<a id="sym-170236"></a>

## GetSubsurfaceProfilePresets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 286 · function

```
const TArray<FSubsurfaceProfilePreset> GetSubsurfaceProfilePresets()
```

AST · строки 286–305

```
288 Объявляет — static const TArray<FSubsurfaceProfilePreset> Presets = { // mfp = 1 / sigma_t' = 1 / (sigma_a + sigma_s') {LOCTEXT("PresetApple" , "Apple"), FLinearColor(0.85f, 0.84f, 0.53f), FLinearColor(0.879f, 0.842f, 1.000f), 0.0496f}, {LOCTEXT("PresetChicken1" , "Chicken1"), FLinearColor(0.31f, 0.15f, 0.10f), FLinearColor(1.000f, 0.575f, 0.289f), 0.6061f}, {LOCTEXT("PresetChicken2" , "Chicken2"), FLinearColor(0.32f, 0.16f, 0.10f), FLinearColor(1.000f, 0.615f, 0.400f), 0.4808f}, {LOCTEXT("PresetCream" , "Cream"), FLinearColor(0.98f, 0.90f, 0.73f), FLinearColor(0.429f, 0.579f, 1.000f), 0.0316f}, {LOCTEXT("PresetKetchup" , "Ketchup"), FLinearColor(0.16f, 0.01f, 0.00f), FLinearColor(1.000f, 0.232f, 0.163f), 0.4149f}, {LOCTEXT("PresetMarble" , "Marble"), FLinearColor(0.83f, 0.79f, 0.75f), FLinearColor(1.000f, 0.835f, 0.729f), 0.0456f}, {LOCTEXT("PresetPotato" , "Potato"), FLinearColor(0.77f, 0.62f, 0.21f), FLinearColor(0.982f, 0.945f, 1.000f), 0.1493f}, {LOCTEXT("PresetSkimmilk" , "Skimmilk"), FLinearColor(0.81f, 0.81f, 0.69f), FLinearColor(1.000f, 0.574f, 0.366f), 0.1426f}, {LOCTEXT("PresetSkin1" , "Skin1"), FLinearColor(0.44f, 0.22f, 0.13f), FLinearColor(1.000f, 0.735f, 0.518f), 0.1295f}, {LOCTEXT("PresetSkin2" , "Skin2"), FLinearColor(0.63f, 0.44f, 0.34f), FLinearColor(1.000f, 0.664f, 0.570f), 0.0907f}, {LOCTEXT("PresetWholemilk", "Wholemilk"), FLinearColor(0.91f, 0.88f, 0.76f), FLinearColor(1.000f, 0.794f, 0.674f), 0.0392f} };
304 Возвращает Presets
```

<a id="sym-170237"></a>

## FSubsurfaceProfileEditor::InitEditor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 319 · function

```
void FSubsurfaceProfileEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USubsurfaceProfile * InSubsurfaceProfile)
```

AST · строки 319–360

```
324 Записывает в SubsurfaceProfile значение InSubsurfaceProfile
325 Записывает в CachedSettings значение InSubsurfaceProfile->Settings
326 Записывает в ActivePresetIndex значение FPreviewUtil::GetIndexOfPresetByPredicate(CachedSettings)
329 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
330 Объявляет — FDetailsViewArgs DetailsViewArgs;
331 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
332 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
333 Вызывает DetailsView->SetObject( SubsurfaceProfile )
334 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FSubsurfaceProfileEditor::OnFinishedChangingProperties)
337 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_SubsurfaceProfileEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FSubsurfaceProfileEditorTabs::DetailsID, ETabState::OpenedTab) ) );
351 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FSubsurfaceProfileEditorAppName, StandaloneDefaultLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, SubsurfaceProfile )
```

<a id="sym-170238"></a>

## FSubsurfaceProfileEditor::~FSubsurfaceProfileEditor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 362 · function

```
FSubsurfaceProfileEditor::~FSubsurfaceProfileEditor()
```

AST · строки 362–378

```
364 Если (DiffusionProfileContext.Texture)
366   Вызывает DiffusionProfileContext.Texture->RemoveFromRoot()
369 Если (TransmissionGradientContext.Texture)
371   Вызывает TransmissionGradientContext.Texture->RemoveFromRoot()
374 Если (TransmissionGraphContext.Texture)
376   Вызывает TransmissionGraphContext.Texture->RemoveFromRoot()
```

<a id="sym-170239"></a>

## FSubsurfaceProfileEditor::RegisterTabSpawners

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 380 · function

```
void FSubsurfaceProfileEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 380–388

```
382 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
384 Вызывает InTabManager->RegisterTabSpawner( FSubsurfaceProfileEditorTabs::DetailsID, FOnSpawnTab::CreateSP(this, &FSubsurfaceProfileEditor::SpawnTab)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details"))
```

<a id="sym-170240"></a>

## FSubsurfaceProfileEditor::UnregisterTabSpawners

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 390 · function

```
void FSubsurfaceProfileEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 390–394

```
392 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
393 Вызывает InTabManager->UnregisterTabSpawner(FSubsurfaceProfileEditorTabs::DetailsID)
```

<a id="sym-170241"></a>

## FSubsurfaceProfileEditor::GetToolkitFName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 396 · function

```
FName FSubsurfaceProfileEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "SubsurfaceProfileEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает TEXT("SubsurfaceProfileEditor")
```

<a id="sym-170242"></a>

## FSubsurfaceProfileEditor::GetBaseToolkitName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 397 · function

```
FText FSubsurfaceProfileEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "Toolkit_AppLabel", "Subsurface Profile Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает LOCTEXT("Toolkit_AppLabel", "Subsurface Profile Editor")
```

<a id="sym-170243"></a>

## FSubsurfaceProfileEditor::GetWorldCentricTabPrefix

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 398 · function

```
FString FSubsurfaceProfileEditor::GetWorldCentricTabPrefix() const
```

AST · строки 398–398

```
398 Возвращает LOCTEXT("Toolkit_TabPrefix", "SubsurfaceProfileEditor").ToString()
```

<a id="sym-170244"></a>

## FSubsurfaceProfileEditor::GetWorldCentricTabColorScale

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 399 · function

```
FLinearColor FSubsurfaceProfileEditor::GetWorldCentricTabColorScale(void) const
```

AST · строки 399–399

```
399 Возвращает FLinearColor::White
```

<a id="sym-170245"></a>

## FSubsurfaceProfileEditor::GetEditingAssetTypeName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 401 · function

```
FName FSubsurfaceProfileEditor::GetEditingAssetTypeName() const
```

AST · строки 401–401

```
401 Возвращает USubsurfaceProfile::StaticClass()->GetFName()
```

<a id="sym-170246"></a>

## FSubsurfaceProfileEditor::SpawnTab

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 404 · function

```
TSharedRef<SDockTab> FSubsurfaceProfileEditor::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 404–620

```
406 Вызывает check( Args.GetTabId() == FSubsurfaceProfileEditorTabs::DetailsID)
408 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("SubsurfaceProfileEditor", "PropertiesTab", "Details")) .OnCanCloseTab_Lambda([]() { return false; }) [ // Details (60%) | Preview (40%) SNew(SSplitter) .Orientation(Orient_Horizontal) +SSplitter::Slot() .Value(0.6f) [ DetailsView.ToSharedRef() ] +SSplitter::Slot() .Value(0.4f) [ // add content inside a scroll box SNew(SScrollBox) + SScrollBox::Slot() [ // --------------- // Preset selector // Diffusion // Difussion image // Transmission // Transmission image // Transmission text // Slider SNew(SVerticalBox) // --- Subsurface profile preset picker + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 8.0f, 8.0f, 4.0f) [ SNew(SBox) .WidthOverride(PreviewSize) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ProfilePresetLabel", "Profile Preset:")) .Font(FCoreStyle::GetDefaultFontStyle("Bold",10)) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ // Combo Button SNew(SComboButton) .OnGetMenuContent_Raw(this, &FSubsurfaceProfileEditor::BuildSubsurfaceProfilePresetsMenu) .ButtonContent() [ SNew(STextBlock) .Text_Raw(this, &FSubsurfaceProfileEditor::GetActiveProfilePresetText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) ] ] ] ] // End preset picker // -- Add diffusion text + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("DiffusionLabel", "Diffusion")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] // -- Add diffusion profile image + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 0.0f) [ SNew(SBox) .WidthOverride(PreviewSize) .HeightOverride(PreviewSize) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(DiffusionProfileContext.Image, SImage) ] // Circle light info + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(4.0f, 0.0f, 0.0f, 20.0f) [ SNew(STextBlock) .Text_Raw(this, &FSubsurfaceProfileEditor::GetResolutionText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] // resolution text overlay at bottom-left + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(4.0f) [ SNew(STextBlock) .Text_Raw(this, &FSubsurfaceProfileEditor::GetDiffusionCircleLightInfoText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] // -- Add transmission text + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TransmissionLabel", "Transmission")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] // -- Add transmission gradient image + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 0.0f) [ SNew(SBox) .WidthOverride(PreviewSize) .HeightOverride(TransmissionGradientHeight) [ SAssignNew(TransmissionGradientContext.Image, SImage) ] ] // -- Add transmission graph image + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 8.0f, 8.0f, 0.0f) [ SNew(SBox) .WidthOverride(PreviewSize) .HeightOverride(TransmissionGraphHeight) [ SAssignNew(TransmissionGraphContext.Image, SImage) ] ] // -- Add Thickness, transmission info + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 8.0f, 8.0f, 2.0f) [ SNew(SBox) .WidthOverride(PreviewSize) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.4f) [ SNew(STextBlock) .Text_Raw(this, &FSubsurfaceProfileEditor::GetThicknessText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] +SHorizontalBox::Slot() .FillWidth(0.6f) [ SNew(STextBlock) .Text_Raw(this, &FSubsurfaceProfileEditor::GetTransmissionText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 2.0f, 8.0f, 2.0f) [ SNew(STextBlock) .Text_Raw(this, &FSubsurfaceProfileEditor::GetMaxTransmissionDistanceText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] // -- Add slider + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 0.0f) [ SNew(SBox) .WidthOverride(PreviewSize) [ SAssignNew(ThicknessSlider, SSlider) .Value(0.0f) .OnValueChanged_Raw(this, &FSubsurfaceProfileEditor::OnThicknessChanged) ] ] ] ] ];
617 Вызывает UpdateGraph()
619 Возвращает SpawnedTab
```

<a id="sym-170247"></a>

## FSubsurfaceProfileEditor::SpawnTab::__anonf113bed40502

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 410 · function

```
FSubsurfaceProfileEditor::SpawnTab::__anonf113bed40502()
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — []
410 Возвращает false
```

<a id="sym-170248"></a>

## FSubsurfaceProfileEditor::BuildSubsurfaceProfilePresetsMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 623 · function

```
TSharedRef<SWidget> FSubsurfaceProfileEditor::BuildSubsurfaceProfilePresetsMenu()
```

AST · строки 623–645

```
625 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
627 Объявляет — const TArray<FSubsurfaceProfilePreset>& Presets = GetSubsurfaceProfilePresets();
628 Цикл — for (int Index = 0; Index < Presets.Num(); ++Index)
630   Объявляет — const FSubsurfaceProfilePreset& Preset = Presets[Index];
631   Вызывает MenuBuilder.AddMenuEntry( Preset.Name, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSubsurfaceProfileEditor::ApplyProfilePreset, Index), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, Index] () { return ActivePresetIndex == Index;}) ), NAME_None, EUserInterfaceActionType::RadioButton)
644 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-170249"></a>

## FSubsurfaceProfileEditor::BuildSubsurfaceProfilePresetsMenu::__anonf113bed40602

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 638 · function

```
FSubsurfaceProfileEditor::BuildSubsurfaceProfilePresetsMenu::__anonf113bed40602()
```

Лямбда AST · строки 638–638

```
638 Захват лямбды — [this, Index]
638 Возвращает ActivePresetIndex == Index
```

<a id="sym-170250"></a>

## FSubsurfaceProfileEditor::GetActiveProfilePresetText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 647 · function

```
FText FSubsurfaceProfileEditor::GetActiveProfilePresetText() const
```

AST · строки 647–659

```
649 Если (ActivePresetIndex != INDEX_NONE)
651   Объявляет — const TArray<FSubsurfaceProfilePreset>& Presets = GetSubsurfaceProfilePresets();
652   Если (Presets.IsValidIndex(ActivePresetIndex))
654     Возвращает Presets[ActivePresetIndex].Name
658 Возвращает LOCTEXT("SelectPreset", "Custom")
```

<a id="sym-170251"></a>

## FSubsurfaceProfileEditor::ApplyProfilePreset

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 661 · function

```
void FSubsurfaceProfileEditor::ApplyProfilePreset(int32 PresetIndex)
```

AST · строки 661–690

```
663 Объявляет — const TArray<FSubsurfaceProfilePreset>& Presets = GetSubsurfaceProfilePresets();
664 Если (!SubsurfaceProfile || !Presets.IsValidIndex(PresetIndex))
666   Завершает вызов без значения
669 Объявляет — const FSubsurfaceProfilePreset& Preset = Presets[PresetIndex];
670 Объявляет — const FScopedTransaction Transaction( FText::Format(LOCTEXT("ApplyProfilePreset","Apply Subsurface Profile Preset: {0}"), Preset.Name));
673 Вызывает SubsurfaceProfile->Modify()
674 Записывает в SubsurfaceProfile->Settings.SurfaceAlbedo значение Preset.SurfaceAlbedo
675 Записывает в SubsurfaceProfile->Settings.MeanFreePathColor значение Preset.MeanFreePathColor
676 Записывает в SubsurfaceProfile->Settings.MeanFreePathDistance значение Preset.MeanFreePathDistance
679 Вызывает SubsurfaceProfile->PostEditChange()
682 Если (DetailsView.IsValid())
684   Вызывает DetailsView->ForceRefresh()
687 Записывает в CachedSettings значение SubsurfaceProfile->Settings
688 Записывает в ActivePresetIndex значение PresetIndex
689 Вызывает UpdateGraph()
```

<a id="sym-170252"></a>

## FSubsurfaceProfileEditor::GenerateTransmissionGradientImage

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 692 · function

```
void FSubsurfaceProfileEditor::GenerateTransmissionGradientImage()
```

AST · строки 692–717

```
694 Объявляет — const int32 GradientWidth = ImageWidth;
695 Объявляет — const int32 GradientHeight = 1;
696 Объявляет — TArray<FColor>& Pixels = TransmissionGradientContext.Pixels;
697 Вызывает Pixels.SetNumZeroed(ImageWidth * GradientHeight)
699 Цикл — for (int i = 0; i < ImageWidth; ++i)
701   Объявляет — const float T = (float) i / (GradientWidth - 1);
702   Объявляет — FLinearColor Color = FPreviewUtil::ComputeTransmission(T,CachedSettings);
703   Записывает в Pixels[i] значение Color.GetClamped().ToFColor(true)
705 Записывает в Pixels[ImageWidth - 1] значение FColor(0, 0, 0, 0)
709 Объявляет — const int32 X = FMath::Clamp((int32)(SelectedThicknessFraction * (GradientWidth - 1)), 0, GradientWidth - 1);
710 Цикл — for (int32 Y = 0; Y < GradientHeight; ++Y)
712   Записывает в Pixels[Y * GradientWidth + X] значение FColor::White
716 Вызывает TransmissionGradientContext.UpdateTexture(GradientWidth, GradientHeight)
```

<a id="sym-170253"></a>

## FSubsurfaceProfileEditor::GenerateTransmissionGraphImage

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 719 · function

```
void FSubsurfaceProfileEditor::GenerateTransmissionGraphImage()
```

AST · строки 719–791

```
721 Объявляет — const int32 GraphWidth = ImageWidth;
722 Объявляет — const int32 GraphHeight = TransmissionGraphHeight;
724 Объявляет — TArray<FColor>& Pixels = TransmissionGraphContext.Pixels;
725 Вызывает Pixels.SetNumZeroed(GraphWidth * GraphHeight)
728 Цикл — for (int i = 0; i < GraphWidth * GraphHeight; ++i)
730   Записывает в Pixels[i] значение FColor(20, 20, 20, 255)
734 Перебор — for (float Value : {0.25f, 0.5f, 0.75f})
736   Объявляет — int32 CurrentY = (GraphHeight - 1) - FMath::Clamp((int32) FMath::Floor(Value * (GraphHeight - 1) + 0.5f), 0, GraphHeight - 1);
738   Цикл — for (int32 X = 0; X < GraphWidth; ++X)
740     Записывает в Pixels[CurrentY * GraphWidth + X] значение FColor(50, 50, 50)
745 Объявляет — auto PlotChannel = [&](int32 ChannelIndex, FColor ChannelColor) { int32 PreviousY = -1; for (int i = 0; i < GraphWidth; ++i) { const float T = ((float)i + 0.5f)/ (GraphWidth - 1); FLinearColor Transmission = FPreviewUtil::ComputeTransmission(T, CachedSettings); float Value = ChannelIndex == 0 ? Transmission.R : (ChannelIndex == 1 ? Transmission.G : Transmission.B); Value = FMath::Clamp(Value, 0.0f, 1.0f); int32 CurrentY = (GraphHeight - 1) - FMath::Clamp((int32) FMath::Floor(Value * (GraphHeight - 1) + 0.5f), 0, GraphHeight - 1); if (i > 0) { int32 MinY = FMath::Min(CurrentY, PreviousY); int32 MaxY = FMath::Max(CurrentY, PreviousY); // Draw vertical bars between previous and current y to avoid gaps. for (int32 j = MinY; j <= MaxY; ++j) { Pixels[j * GraphWidth + i] = ChannelColor; } } else { Pixels[CurrentY * GraphWidth + i] = ChannelColor; } PreviousY = CurrentY; } };
776 Вызывает PlotChannel(0, FColor::Red)
777 Вызывает PlotChannel(1, FColor::Green)
778 Вызывает PlotChannel(2, FColor::Blue)
782 Объявляет — const int32 X = FMath::Clamp((int32)(SelectedThicknessFraction * (GraphWidth - 1)), 0, GraphWidth - 1);
783 Цикл — for (int32 Y = 0; Y < GraphHeight; ++Y)
785   Записывает в Pixels[Y * GraphWidth + X] значение FColor::White
789 Вызывает TransmissionGraphContext.UpdateTexture(ImageWidth, TransmissionGraphHeight)
```

<a id="sym-170254"></a>

## FSubsurfaceProfileEditor::GenerateTransmissionGraphImage::__anonf113bed40702

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 746 · function

```
FSubsurfaceProfileEditor::GenerateTransmissionGraphImage::__anonf113bed40702(int32 ChannelIndex, FColor ChannelColor)
```

Лямбда AST · строки 746–774

```
745 Захват лямбды — [&]
747 Объявляет — int32 PreviousY = -1;
748 Цикл — for (int i = 0; i < GraphWidth; ++i)
750   Объявляет — const float T = ((float)i + 0.5f)/ (GraphWidth - 1);
751   Объявляет — FLinearColor Transmission = FPreviewUtil::ComputeTransmission(T, CachedSettings);
752   Объявляет — float Value = ChannelIndex == 0 ? Transmission.R : (ChannelIndex == 1 ? Transmission.G : Transmission.B);
753   Записывает в Value значение FMath::Clamp(Value, 0.0f, 1.0f)
755   Объявляет — int32 CurrentY = (GraphHeight - 1) - FMath::Clamp((int32) FMath::Floor(Value * (GraphHeight - 1) + 0.5f), 0, GraphHeight - 1);
758   Если (i > 0)
760     Объявляет — int32 MinY = FMath::Min(CurrentY, PreviousY);
761     Объявляет — int32 MaxY = FMath::Max(CurrentY, PreviousY);
763     Цикл — for (int32 j = MinY; j <= MaxY; ++j)
765       Записывает в Pixels[j * GraphWidth + i] значение ChannelColor
768   Иначе
770     Записывает в Pixels[CurrentY * GraphWidth + i] значение ChannelColor
772   Записывает в PreviousY значение CurrentY
```

<a id="sym-170255"></a>

## FSubsurfaceProfileEditor::GenerateDiffusionProfileImage

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 793 · function

```
void FSubsurfaceProfileEditor::GenerateDiffusionProfileImage()
```

AST · строки 793–843

```
795 Объявляет — TArray<FColor>& Pixels = DiffusionProfileContext.Pixels;
796 Вызывает Pixels.SetNumZeroed(ImageWidth * ImageWidth)
798 Объявляет — const int32 ImageResolution = ImageWidth;
800 Объявляет — const FLinearColor TransmissionAtThickness = FPreviewUtil::ComputeTransmission(SelectedThicknessFraction, CachedSettings);
804 Объявляет — const FLinearColor PreScatteringSurfaceExitance = (SelectedThicknessInCm == 0.0f ? CachedSettings.SurfaceAlbedo : TransmissionAtThickness) * CenterLightIrradiance;
806 Объявляет — const FLinearColor SurfaceAlbedo = CachedSettings.SurfaceAlbedo;
807 Объявляет — const FVector ScalingFactor = SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(SurfaceAlbedo);
809 Объявляет — const FLinearColor DMFPMm = FPreviewUtil::ComputeDiffuseMeanFreePathInMm(CachedSettings);
812 Записывает в CircleDiffusion1DLUT значение FPreviewUtil::Compute1DDiffusionLUT(PixelToMm, (int32)(Center*FMath::Sqrt(2.0f)), CenterLightRadiusMm, CachedSettings)
814 Цикл — for (int32 Y = 0; Y < ImageResolution; ++Y)
816   Цикл — for (int32 X = 0; X < ImageResolution; ++X)
818     Объявляет — const float PxMm = (X - Center + 0.5f) * PixelToMm;
819     Объявляет — const float PyMm = (Y - Center + 0.5f) * PixelToMm;
820     Объявляет — const float DistanceFromCenterMm = FMath::Sqrt(PxMm * PxMm + PyMm * PyMm);
822     Объявляет — FLinearColor Color;
823     Записывает в Color значение FPreviewUtil::Sample1DDiffusionLUT(DistanceFromCenterMm, PixelToMm, CircleDiffusion1DLUT)
824     Обновляет Color операцией *= с PreScatteringSurfaceExitance
826     Если (DistanceFromCenterMm <= CenterLightRadiusMm)
829       Записывает в Color значение FMath::Lerp(SurfaceAlbedo * CenterLightIrradiance, Color, CachedSettings.Tint)
831     Иначе
834       Записывает в Color значение FMath::Lerp(FLinearColor::Black, Color, CachedSettings.Tint)
837     Записывает в Color.A значение 1.0f
838     Записывает в Pixels[Y * ImageResolution + X] значение Color.GetClamped().ToFColor(/*bSRGB=*/true)
842 Вызывает DiffusionProfileContext.UpdateTexture(ImageWidth, ImageWidth)
```

<a id="sym-170256"></a>

## FSubsurfaceProfileEditor::OnFinishedChangingProperties

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 845 · function

```
void FSubsurfaceProfileEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & Event)
```

AST · строки 845–874

```
848 Если (Event.Property)
850   Объявляет — const FName PropName = Event.Property->GetFName();
851   Если (PropName == GET_MEMBER_NAME_CHECKED(FSubsurfaceProfileStruct, SurfaceAlbedo) || PropName == GET_MEMBER_NAME_CHECKED(FSubsurfaceProfileStruct, MeanFreePathColor) || PropName == GET_MEMBER_NAME_CHECKED(FSubsurfaceProfileStruct, MeanFreePathDistance))
855     Если (SubsurfaceProfile)
857       Записывает в ActivePresetIndex значение FPreviewUtil::GetIndexOfPresetByPredicate(SubsurfaceProfile->Settings)
859     Иначе
861       Записывает в ActivePresetIndex значение INDEX_NONE
868 Если (SubsurfaceProfile)
870   Записывает в CachedSettings значение SubsurfaceProfile->Settings
872   Вызывает UpdateGraph()
```

<a id="sym-170257"></a>

## FSubsurfaceProfileEditor::OnThicknessChanged

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 876 · function

```
void FSubsurfaceProfileEditor::OnThicknessChanged(float NewValue)
```

AST · строки 876–881

```
878 Записывает в SelectedThicknessFraction значение NewValue
880 Вызывает UpdateGraph()
```

<a id="sym-170258"></a>

## FSubsurfaceProfileEditor::UpdateGraph

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 883 · function

```
void FSubsurfaceProfileEditor::UpdateGraph()
```

AST · строки 883–892

```
885 Записывает в ResolvedMaxTransmissionDistanceInCm значение FPreviewUtil::CalculateThickness(1.0f, CachedSettings.ExtinctionScale)
886 Записывает в SelectedThicknessInCm значение FPreviewUtil::CalculateThickness(SelectedThicknessFraction, CachedSettings.ExtinctionScale)
887 Записывает в SelectedTransmission значение FPreviewUtil::ComputeTransmission(SelectedThicknessFraction, CachedSettings)
889 Вызывает GenerateTransmissionGradientImage()
890 Вызывает GenerateTransmissionGraphImage()
891 Вызывает GenerateDiffusionProfileImage()
```

<a id="sym-170259"></a>

## FSubsurfaceProfileEditor::GetDiffusionCircleLightInfoText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 894 · function

```
FText FSubsurfaceProfileEditor::GetDiffusionCircleLightInfoText() const
```

AST · строки 894–907

```
896 Объявляет — FNumberFormattingOptions FormattingOptions;
897 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
898 Объявляет — float CenterLightRadiusInCm = CenterLightRadiusMm / FPreviewUtil::CmToMm;
900 Объявляет — const float SubsurfaceScatteringUnitInCm = 0.1f;
901 Объявляет — const float UnitScale = CachedSettings.WorldUnitScale / SubsurfaceScatteringUnitInCm;
903 Возвращает FText::Format( LOCTEXT("CenterLightInfoFmt", "Irradiance: {1} W/m^2 Light Radius : {0} cm"), FText::AsNumber(CenterLightRadiusInCm * UnitScale, &FormattingOptions), FText::AsNumber(CenterLightIrradiance, &FormattingOptions))
```

<a id="sym-170260"></a>

## FSubsurfaceProfileEditor::GetResolutionText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 909 · function

```
FText FSubsurfaceProfileEditor::GetResolutionText() const
```

AST · строки 909–922

```
911 Объявляет — FNumberFormattingOptions FormattingOptions;
912 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
913 Объявляет — float ResolutionInCm = ImageWidth * PixelToMm / FPreviewUtil::CmToMm;
915 Объявляет — const float SubsurfaceScatteringUnitInCm = 0.1f;
916 Объявляет — const float UnitScale = CachedSettings.WorldUnitScale / SubsurfaceScatteringUnitInCm;
918 Возвращает FText::Format( LOCTEXT("ResolutionFmt", "Resolution: {0} cm x {1} cm"), FText::AsNumber(ResolutionInCm * UnitScale, &FormattingOptions), FText::AsNumber(ResolutionInCm * UnitScale, &FormattingOptions))
```

<a id="sym-170261"></a>

## FSubsurfaceProfileEditor::GetThicknessText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 924 · function

```
FText FSubsurfaceProfileEditor::GetThicknessText() const
```

AST · строки 924–932

```
926 Объявляет — FNumberFormattingOptions FormattingOptions;
927 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
929 Возвращает FText::Format( LOCTEXT("ThicknessFmt", "Thickness: {0} cm"), FText::AsNumber(SelectedThicknessInCm, &FormattingOptions))
```

<a id="sym-170262"></a>

## FSubsurfaceProfileEditor::GetTransmissionText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 934 · function

```
FText FSubsurfaceProfileEditor::GetTransmissionText() const
```

AST · строки 934–944

```
936 Объявляет — FNumberFormattingOptions FormattingOptions;
937 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
939 Возвращает FText::Format( LOCTEXT("TransmissionFmt", "Transmission: ({0},{1},{2})"), FText::AsNumber(SelectedTransmission.R, &FormattingOptions), FText::AsNumber(SelectedTransmission.G, &FormattingOptions), FText::AsNumber(SelectedTransmission.B, &FormattingOptions))
```

<a id="sym-170263"></a>

## FSubsurfaceProfileEditor::GetMaxTransmissionDistanceText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 946 · function

```
FText FSubsurfaceProfileEditor::GetMaxTransmissionDistanceText() const
```

AST · строки 946–954

```
948 Объявляет — FNumberFormattingOptions FormattingOptions;
949 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
951 Возвращает FText::Format( LOCTEXT("MaxTransmissionDistanceFmt", "Max Transmission Distance: {0} cm"), FText::AsNumber(ResolvedMaxTransmissionDistanceInCm, &FormattingOptions))
```

<a id="sym-170264"></a>

## UAssetDefinition_SubsurfaceProfile::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.cpp, строка 1003 · function

```
EAssetCommandResult UAssetDefinition_SubsurfaceProfile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 1003–1012

```
1005 Перебор — for (USubsurfaceProfile* Profile : OpenArgs.LoadObjects<USubsurfaceProfile>())
1007   Объявляет — TSharedRef<FSubsurfaceProfileEditor> Editor = MakeShared<FSubsurfaceProfileEditor>();
1008   Вызывает Editor->InitEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Profile)
1011 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170265"></a>

## UAssetDefinition_SubsurfaceProfile::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.h, строка 17 · function

```
FText UAssetDefinition_SubsurfaceProfile::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SubsurfaceProfile", "Subsurface Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SubsurfaceProfile", "Subsurface Profile")
```

<a id="sym-170266"></a>

## UAssetDefinition_SubsurfaceProfile::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.h, строка 18 · function

```
FLinearColor UAssetDefinition_SubsurfaceProfile::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255, 196, 128))
```

<a id="sym-170267"></a>

## UAssetDefinition_SubsurfaceProfile::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SubsurfaceProfile::GetAssetClass() const
```

Возвращает результат USubsurfaceProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USubsurfaceProfile::StaticClass()
```

<a id="sym-170268"></a>

## UAssetDefinition_SubsurfaceProfile::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SubsurfaceProfile::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Profiles", "Profiles"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170269"></a>

## UAssetDefinition_SubsurfaceProfile::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_SubsurfaceProfile.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_SubsurfaceProfile::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170264)

<a id="sym-170270"></a>

## UAssetDefinition_Texture::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 26 · function

```
EAssetCommandResult UAssetDefinition_Texture::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 26–35

```
28 Перебор — for (UTexture* Texture : OpenArgs.LoadObjects<UTexture>())
30   Объявляет — ITextureEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<ITextureEditorModule>("TextureEditor");
31   Вызывает TextureEditorModule->CreateTextureEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Texture)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170271"></a>

## UAssetDefinition_Texture::GetAssetOpenSupport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 37 · function

```
FAssetOpenSupport UAssetDefinition_Texture::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit || OpenSupportArgs.OpenMethod == EAssetOpenMethod::View)
```

<a id="sym-170272"></a>

## MenuExtension_Texture::ExecuteCreateMaterial

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 47 · function

```
void MenuExtension_Texture::ExecuteCreateMaterial(const FToolMenuContext & InContext)
```

AST · строки 47–59

```
49 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
51 Вызывает IAssetTools::Get().CreateAssetsFrom<UTexture>( CBContext->LoadSelectedObjects<UTexture>(), UMaterial::StaticClass(), TEXT("_Mat"), [](UTexture* SourceObject) { UMaterialFactoryNew* Factory = NewObject<UMaterialFactoryNew>(); Factory->InitialTexture = SourceObject; return Factory; } )
```

<a id="sym-170273"></a>

## MenuExtension_Texture::ExecuteCreateMaterial::__anon7725f3010102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 53 · function

```
MenuExtension_Texture::ExecuteCreateMaterial::__anon7725f3010102(UTexture* SourceObject)
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — []
54 Объявляет — UMaterialFactoryNew* Factory = NewObject<UMaterialFactoryNew>();
55 Записывает в Factory->InitialTexture значение SourceObject
56 Возвращает Factory
```

<a id="sym-170274"></a>

## MenuExtension_Texture::ExecuteResizeTextureSource

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 61 · function

```
void MenuExtension_Texture::ExecuteResizeTextureSource(const UContentBrowserAssetContextMenuContext * CBContext)
```

AST · строки 61–67

```
63 Если (CBContext)
65   Вызывает UE::TextureAssetActions::TextureSource_Resize_WithDialog(CBContext->LoadSelectedObjects<UTexture>())
```

<a id="sym-170275"></a>

## MenuExtension_Texture::ExecuteResizeToPowerOfTwoTextureSource

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 69 · function

```
void MenuExtension_Texture::ExecuteResizeToPowerOfTwoTextureSource(const UContentBrowserAssetContextMenuContext * CBContext)
```

AST · строки 69–75

```
71 Если (CBContext)
73   Вызывает UE::TextureAssetActions::TextureSource_ResizeToPowerOfTwo_WithDialog(CBContext->LoadSelectedObjects<UTexture>())
```

<a id="sym-170276"></a>

## MenuExtension_Texture::Execute8bitTextureSource

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 77 · function

```
void MenuExtension_Texture::Execute8bitTextureSource(const UContentBrowserAssetContextMenuContext * CBContext)
```

AST · строки 77–83

```
79 Если (CBContext)
81   Вызывает UE::TextureAssetActions::TextureSource_ConvertTo8bit_WithDialog(CBContext->LoadSelectedObjects<UTexture>())
```

<a id="sym-170277"></a>

## MenuExtension_Texture::ExecuteJPEGTextureSource

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 85 · function

```
void MenuExtension_Texture::ExecuteJPEGTextureSource(const UContentBrowserAssetContextMenuContext * CBContext)
```

AST · строки 85–91

```
87 Если (CBContext)
89   Вызывает UE::TextureAssetActions::TextureSource_JPEG_WithDialog(CBContext->LoadSelectedObjects<UTexture>())
```

<a id="sym-170278"></a>

## MenuExtension_Texture::ExecuteConvertToVirtualTexture

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 93 · function

```
void MenuExtension_Texture::ExecuteConvertToVirtualTexture(const FToolMenuContext & InContext)
```

AST · строки 93–100

```
95 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
97   Объявляет — IVirtualTexturingEditorModule* Module = FModuleManager::Get().GetModulePtr<IVirtualTexturingEditorModule>("VirtualTexturingEditor");
98   Вызывает Module->ConvertVirtualTexturesWithDialog(CBContext->LoadSelectedObjects<UTexture2D>(), false)
```

<a id="sym-170279"></a>

## MenuExtension_Texture::ExecuteConvertToRegularTexture

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 102 · function

```
void MenuExtension_Texture::ExecuteConvertToRegularTexture(const FToolMenuContext & InContext)
```

AST · строки 102–109

```
104 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
106   Объявляет — IVirtualTexturingEditorModule* Module = FModuleManager::Get().GetModulePtr<IVirtualTexturingEditorModule>("VirtualTexturingEditor");
107   Вызывает Module->ConvertVirtualTexturesWithDialog(CBContext->LoadSelectedObjects<UTexture2D>(), true)
```

<a id="sym-170280"></a>

## MenuExtension_Texture::ExecuteFindMaterials

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 111 · function

```
void MenuExtension_Texture::ExecuteFindMaterials(const FToolMenuContext & InContext)
```

AST · строки 111–129

```
113 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
115   Объявляет — TArray<FAssetData> MaterialsUsingTexture;
119   Если ( const FAssetData* TextureAsset = CBContext->GetSingleSelectedAssetOfType(UTexture::StaticClass()) )
121     Вызывает UAssetRegistryHelpers::FindReferencersOfAssetOfClass(TextureAsset->PackageName, { UMaterialInterface::StaticClass(), UMaterialFunction::StaticClass() }, MaterialsUsingTexture)
124   Если (MaterialsUsingTexture.Num() > 0)
126     Вызывает IAssetTools::Get().SyncBrowserToAssets(MaterialsUsingTexture)
```

<a id="sym-170281"></a>

## MenuExtension_Texture::MakeTextureSourceActionMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 131 · function

```
TSharedRef<SWidget> MenuExtension_Texture::MakeTextureSourceActionMenu(const UContentBrowserAssetContextMenuContext * Context)
```

AST · строки 131–164

```
133 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
136 Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_ResizeSourceToPowerOfTwo", "Resize To Power of Two");
137 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ResizeSourceToPowerOfTwoTooltip", "Change texture source dimensions to the nearest power of two.");
138 Объявляет — const FUIAction UIAction = FUIAction(FExecuteAction::CreateStatic(&ExecuteResizeToPowerOfTwoTextureSource, Context), FCanExecuteAction());
139 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), UIAction)
143 Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_ResizeSource", "Reduce Size");
144 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ResizeSourceTooltip", "Reduce texture asset size by shrinking the texture source dimensions.");
145 Объявляет — const FUIAction UIAction = FUIAction(FExecuteAction::CreateStatic(&ExecuteResizeTextureSource, Context), FCanExecuteAction());
146 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), UIAction)
150 Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_ConvertTo8bit", "Convert To 8 bit or minimum bit depth");
151 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertTo8bitTooltip", "Reduce texture asset size by converting 16/32 bit source data to 8 bit or minimum compatible bit depth.");
152 Объявляет — const FUIAction UIAction = FUIAction(FExecuteAction::CreateStatic(&Execute8bitTextureSource, Context), FCanExecuteAction());
153 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), UIAction)
157 Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture2D_JPEGSource", "Compress With JPEG");
158 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_JPEGSourceTooltip", "Reduce texture asset size by compressing source with JPEG.");
159 Объявляет — const FUIAction UIAction = FUIAction(FExecuteAction::CreateStatic(&ExecuteJPEGTextureSource, Context), FCanExecuteAction());
160 Вызывает MenuBuilder.AddMenuEntry(Label, ToolTip, FSlateIcon(), UIAction)
163 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-170282"></a>

## MenuExtension_Texture::__anon7725f3010202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 167 · function

```
MenuExtension_Texture::__anon7725f3010202
```

Лямбда AST · строки 167–269

```
167 Захват лямбды — []
168 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); { UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTexture::StaticClass())->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); { const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterial", "Create Material"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialTooltip", "Creates a new material using this texture."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterial); InSection.AddMenuEntry("Texture_CreateMaterial", Label, ToolTip, Icon, UIAction); } if ( Context->SelectedAssets.Num() == 1 ) { const TAttribute<FText> Label = LOCTEXT("Texture_FindMaterials", "Find Materials Using This"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_FindMaterialsTooltip", "Finds all materials that use this material in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials); InSection.AddMenuEntry("Texture_FindMaterials", Label, ToolTip, Icon, UIAction); } if (Context->bCanBeModified) { const TAttribute<FText> Label = LOCTEXT("Texture_SourceActions", "Texture Source Actions"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_SourceActionsTooltip", "Actions that modify the texture source"); InSection.AddSubMenu("Texture_SourceActions", Label, ToolTip, FNewToolMenuChoice { FOnGetContent::CreateStatic(&MakeTextureSourceActionMenu, Context) }, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D")); } } })); } { // VT actions should only be on Texture2D , not all UTexture UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTexture2D::StaticClass())->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0) { FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); static const auto CVarVirtualTexturesEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VirtualTextures")); check(CVarVirtualTexturesEnabled); bool bVTEnabled = !! CVarVirtualTexturesEnabled->GetValueOnAnyThread(); static const auto CVarVirtualTexturesMenuRestricted = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.MenuRestricted")); check(CVarVirtualTexturesMenuRestricted); bool bVTMenuRestricted = !! CVarVirtualTexturesMenuRestricted->GetValueOnAnyThread(); if ( bVTEnabled && ! bVTMenuRestricted ) { const bool bHasVirtualTextures = Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); return VirtualTextured; }); const bool bHasNonVirtualTextures = Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); return !VirtualTextured; }); if (bHasVirtualTextures) { const TAttribute<FText> Label = LOCTEXT("Texture_ConvertToRegular", "Convert VT to Regular Texture"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertToRegularTooltip", "Converts this texture to a regular 2D texture if it is a virtual texture."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToRegularTexture); InSection.AddMenuEntry("Texture_ConvertToRegular", Label, ToolTip, Icon, UIAction); } if (bHasNonVirtualTextures) { const TAttribute<FText> Label = LOCTEXT("Texture_ConvertToVT", "Convert to Virtual Texture"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertToVTTooltip", "Converts this texture to a virtual texture if it exceeds the specified size."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToVirtualTexture); InSection.AddMenuEntry("Texture_ConvertToVT", Label, ToolTip, Icon, UIAction); } } } })); } }))
```

<a id="sym-170283"></a>

## MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 169 · function

```
MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302()
```

Лямбда AST · строки 169–268

```
168 Захват лямбды — []
170 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
173 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTexture::StaticClass())->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); { const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterial", "Create Material"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialTooltip", "Creates a new material using this texture."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterial); InSection.AddMenuEntry("Texture_CreateMaterial", Label, ToolTip, Icon, UIAction); } if ( Context->SelectedAssets.Num() == 1 ) { const TAttribute<FText> Label = LOCTEXT("Texture_FindMaterials", "Find Materials Using This"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_FindMaterialsTooltip", "Finds all materials that use this material in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials); InSection.AddMenuEntry("Texture_FindMaterials", Label, ToolTip, Icon, UIAction); } if (Context->bCanBeModified) { const TAttribute<FText> Label = LOCTEXT("Texture_SourceActions", "Texture Source Actions"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_SourceActionsTooltip", "Actions that modify the texture source"); InSection.AddSubMenu("Texture_SourceActions", Label, ToolTip, FNewToolMenuChoice { FOnGetContent::CreateStatic(&MakeTextureSourceActionMenu, Context) }, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D")); } } }))
214 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTexture2D::StaticClass())->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0) { FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); static const auto CVarVirtualTexturesEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VirtualTextures")); check(CVarVirtualTexturesEnabled); bool bVTEnabled = !! CVarVirtualTexturesEnabled->GetValueOnAnyThread(); static const auto CVarVirtualTexturesMenuRestricted = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.MenuRestricted")); check(CVarVirtualTexturesMenuRestricted); bool bVTMenuRestricted = !! CVarVirtualTexturesMenuRestricted->GetValueOnAnyThread(); if ( bVTEnabled && ! bVTMenuRestricted ) { const bool bHasVirtualTextures = Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); return VirtualTextured; }); const bool bHasNonVirtualTextures = Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); return !VirtualTextured; }); if (bHasVirtualTextures) { const TAttribute<FText> Label = LOCTEXT("Texture_ConvertToRegular", "Convert VT to Regular Texture"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertToRegularTooltip", "Converts this texture to a regular 2D texture if it is a virtual texture."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToRegularTexture); InSection.AddMenuEntry("Texture_ConvertToRegular", Label, ToolTip, Icon, UIAction); } if (bHasNonVirtualTextures) { const TAttribute<FText> Label = LOCTEXT("Texture_ConvertToVT", "Convert to Virtual Texture"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertToVTTooltip", "Converts this texture to a virtual texture if it exceeds the specified size."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToVirtualTexture); InSection.AddMenuEntry("Texture_ConvertToVT", Label, ToolTip, Icon, UIAction); } } } }))
```

<a id="sym-170284"></a>

## MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 174 · function

```
MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010402(UToolMenu* InMenu)
```

Лямбда AST · строки 174–209

```
173 Захват лямбды — []
175 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
176 Если (Context && Context->SelectedAssets.Num() > 0)
178   Объявляет — FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions");
181   Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_CreateMaterial", "Create Material");
182   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateMaterialTooltip", "Creates a new material using this texture.");
183   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Material");
184   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateMaterial);
185   Вызывает InSection.AddMenuEntry("Texture_CreateMaterial", Label, ToolTip, Icon, UIAction)
188   Если ( Context->SelectedAssets.Num() == 1 )
190     Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_FindMaterials", "Find Materials Using This");
191     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_FindMaterialsTooltip", "Finds all materials that use this material in the content browser.");
192     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find");
193     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials);
194     Вызывает InSection.AddMenuEntry("Texture_FindMaterials", Label, ToolTip, Icon, UIAction)
197   Если (Context->bCanBeModified)
199     Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_SourceActions", "Texture Source Actions");
200     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_SourceActionsTooltip", "Actions that modify the texture source");
201     Вызывает InSection.AddSubMenu("Texture_SourceActions", Label, ToolTip, FNewToolMenuChoice { FOnGetContent::CreateStatic(&MakeTextureSourceActionMenu, Context) }, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"))
```

<a id="sym-170285"></a>

## MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010502

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 215 · function

```
MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010502(UToolMenu* InMenu)
```

Лямбда AST · строки 215–266

```
214 Захват лямбды — []
216 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
217 Если (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0)
219   Объявляет — FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions");
221   Объявляет — static const auto CVarVirtualTexturesEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VirtualTextures"));
222   Вызывает check(CVarVirtualTexturesEnabled)
224   Объявляет — bool bVTEnabled = !! CVarVirtualTexturesEnabled->GetValueOnAnyThread();
226   Объявляет — static const auto CVarVirtualTexturesMenuRestricted = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.MenuRestricted"));
227   Вызывает check(CVarVirtualTexturesMenuRestricted)
229   Объявляет — bool bVTMenuRestricted = !! CVarVirtualTexturesMenuRestricted->GetValueOnAnyThread();
231   Если ( bVTEnabled && ! bVTMenuRestricted )
233     Объявляет — const bool bHasVirtualTextures = Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); return VirtualTextured; });
240     Объявляет — const bool bHasNonVirtualTextures = Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); return !VirtualTextured; });
247     Если (bHasVirtualTextures)
249       Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_ConvertToRegular", "Convert VT to Regular Texture");
250       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertToRegularTooltip", "Converts this texture to a regular 2D texture if it is a virtual texture.");
251       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D");
252       Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToRegularTexture);
253       Вызывает InSection.AddMenuEntry("Texture_ConvertToRegular", Label, ToolTip, Icon, UIAction)
256     Если (bHasNonVirtualTextures)
258       Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_ConvertToVT", "Convert to Virtual Texture");
259       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_ConvertToVTTooltip", "Converts this texture to a virtual texture if it exceeds the specified size.");
260       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D");
261       Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToVirtualTexture);
262       Вызывает InSection.AddMenuEntry("Texture_ConvertToVT", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170286"></a>

## MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010502::__anon7725f3010602

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 234 · function

```
MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010502::__anon7725f3010602(const FAssetData& AssetData)
```

Лямбда AST · строки 234–238

```
234 Захват лямбды — []
235 Объявляет — bool VirtualTextured = false;
236 Вызывает AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured)
237 Возвращает VirtualTextured
```

<a id="sym-170287"></a>

## MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010502::__anon7725f3010702

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.cpp, строка 241 · function

```
MenuExtension_Texture::__anon7725f3010202::__anon7725f3010302::__anon7725f3010502::__anon7725f3010702(const FAssetData& AssetData)
```

Лямбда AST · строки 241–245

```
241 Захват лямбды — []
242 Объявляет — bool VirtualTextured = false;
243 Вызывает AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured)
244 Возвращает !VirtualTextured
```

<a id="sym-170288"></a>

## UAssetDefinition_Texture::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 17 · function

```
FText UAssetDefinition_Texture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Texture", "BaseTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Texture", "BaseTexture")
```

<a id="sym-170289"></a>

## UAssetDefinition_Texture::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 18 · function

```
FLinearColor UAssetDefinition_Texture::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(192, 64, 64))
```

<a id="sym-170290"></a>

## UAssetDefinition_Texture::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Texture::GetAssetClass() const
```

Возвращает результат UTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTexture::StaticClass()
```

<a id="sym-170291"></a>

## UAssetDefinition_Texture::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Texture::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Texture };
23 Возвращает Categories
```

<a id="sym-170292"></a>

## UAssetDefinition_Texture::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 25 · function

```
bool UAssetDefinition_Texture::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-170293"></a>

## UAssetDefinition_Texture::GetAssetOpenSupport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 27 · prototype

```
FAssetOpenSupport UAssetDefinition_Texture::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170271)

<a id="sym-170294"></a>

## UAssetDefinition_Texture::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_Texture::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170270)

<a id="sym-170295"></a>

## MenuExtension_Texture2D::ExecuteCreateSlateBrush

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.cpp, строка 29 · function

```
void MenuExtension_Texture2D::ExecuteCreateSlateBrush(const FToolMenuContext & MenuContext)
```

AST · строки 29–62

```
31 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
32 Объявляет — TArray<UTexture2D*> SelectedTextures = Context->LoadSelectedObjects<UTexture2D>();
34 Объявляет — const FString DefaultSuffix = TEXT("_Brush");
36 Объявляет — TArray<UObject*> ObjectsToSync;
38 Перебор — for (UTexture2D* Texture : SelectedTextures)
41   Объявляет — FString Name;
42   Объявляет — FString PackageName;
43   Вызывает IAssetTools::Get().CreateUniqueAssetName(Texture->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
46   Объявляет — USlateBrushAssetFactory* Factory = NewObject<USlateBrushAssetFactory>();
47   Записывает в Factory->InitialTexture значение Texture
49   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
50   Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), USlateBrushAsset::StaticClass(), Factory);
52   Если ( NewAsset )
54     Вызывает ObjectsToSync.Add(NewAsset)
58 Если ( ObjectsToSync.Num() > 0 )
60   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-170296"></a>

## MenuExtension_Texture2D::ExecuteCreateTextureArray

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.cpp, строка 64 · function

```
void MenuExtension_Texture2D::ExecuteCreateTextureArray(const FToolMenuContext & MenuContext)
```

AST · строки 64–90

```
66 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
67 Объявляет — TArray<UTexture2D*> SelectedTextures = Context->LoadSelectedObjects<UTexture2D>();
68 Если (SelectedTextures.Num() > 0)
70   Объявляет — const FString DefaultSuffix = TEXT("_Array");
71   Объявляет — FString Name;
72   Объявляет — FString PackagePath;
73   Вызывает IAssetTools::Get().CreateUniqueAssetName(SelectedTextures[0]->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
76   Объявляет — UTexture2DArrayFactory* Factory = NewObject<UTexture2DArrayFactory>();
77   Вызывает Factory->InitialTextures.Empty()
80   Цикл — for (int32 TextureIndex = 0; TextureIndex < SelectedTextures.Num(); ++TextureIndex)
82     Вызывает Factory->InitialTextures.Add(SelectedTextures[TextureIndex])
86   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
87   Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UTexture2DArray::StaticClass(), Factory)
```

<a id="sym-170297"></a>

## MenuExtension_Texture2D::ExecuteCreateVolumeTexture

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.cpp, строка 92 · function

```
void MenuExtension_Texture2D::ExecuteCreateVolumeTexture(const FToolMenuContext & MenuContext)
```

AST · строки 92–113

```
94 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
95 Объявляет — const FString DefaultSuffix = TEXT("_Volume");
97 Если (Context->SelectedAssets.Num() == 1)
99   Если (UTexture2D* Object = Cast<UTexture2D>(Context->SelectedAssets[0].GetAsset()))
102     Объявляет — FString Name;
103     Объявляет — FString PackagePath;
104     Вызывает IAssetTools::Get().CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
107     Объявляет — UVolumeTextureFactory* Factory = NewObject<UVolumeTextureFactory>();
108     Записывает в Factory->InitialTexture значение Object
109     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
110     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UVolumeTexture::StaticClass(), Factory)
```

<a id="sym-170298"></a>

## MenuExtension_Texture2D::__anondf6e08b70102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.cpp, строка 115 · function

```
MenuExtension_Texture2D::__anondf6e08b70102
```

Лямбда AST · строки 115–163

```
115 Захват лямбды — []
116 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTexture2D::StaticClass())->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0) { TSharedRef<FPathPermissionList> ClassPathPermissionList = IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset); FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); if (ClassPathPermissionList->PassesFilter(USlateBrushAsset::StaticClass()->GetClassPathName().ToString())) { const TAttribute<FText> Label = LOCTEXT("Texture2D_CreateSlateBrush", "Create Slate Brush"); const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_CreateSlateBrushToolTip", "Creates a new slate brush using this texture."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(USlateBrushAsset::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSlateBrush); InSection.AddMenuEntry("Texture2D_CreateSlateBrush", Label, ToolTip, Icon, UIAction); } if (ClassPathPermissionList->PassesFilter(UTexture2DArray::StaticClass()->GetClassPathName().ToString())) { static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation")); if (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() != 0) { const TAttribute<FText> Label = LOCTEXT("Texture_Texture2DArray", "Create Texture Array"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateTexture2DArrayTooltip", "Creates a new texture array."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UTexture2DArray::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTextureArray); InSection.AddMenuEntry("Texture_Texture2DArray", Label, ToolTip, Icon, UIAction); } } if (Context->SelectedAssets.Num() == 1 && ClassPathPermissionList->PassesFilter(UVolumeTexture::StaticClass()->GetClassPathName().ToString())) { const TAttribute<FText> Label = LOCTEXT("Texture2D_CreateVolumeTexture", "Create Volume Texture"); const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_CreateVolumeTextureToolTip", "Creates a new volume texture using this texture."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UVolumeTexture::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateVolumeTexture); InSection.AddMenuEntry("Texture2D_CreateVolumeTexture", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-170299"></a>

## MenuExtension_Texture2D::__anondf6e08b70102::__anondf6e08b70202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.cpp, строка 117 · function

```
MenuExtension_Texture2D::__anondf6e08b70102::__anondf6e08b70202()
```

Лямбда AST · строки 117–162

```
116 Захват лямбды — []
118 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
119 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTexture2D::StaticClass())->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0) { TSharedRef<FPathPermissionList> ClassPathPermissionList = IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset); FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions"); if (ClassPathPermissionList->PassesFilter(USlateBrushAsset::StaticClass()->GetClassPathName().ToString())) { const TAttribute<FText> Label = LOCTEXT("Texture2D_CreateSlateBrush", "Create Slate Brush"); const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_CreateSlateBrushToolTip", "Creates a new slate brush using this texture."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(USlateBrushAsset::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSlateBrush); InSection.AddMenuEntry("Texture2D_CreateSlateBrush", Label, ToolTip, Icon, UIAction); } if (ClassPathPermissionList->PassesFilter(UTexture2DArray::StaticClass()->GetClassPathName().ToString())) { static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation")); if (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() != 0) { const TAttribute<FText> Label = LOCTEXT("Texture_Texture2DArray", "Create Texture Array"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateTexture2DArrayTooltip", "Creates a new texture array."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UTexture2DArray::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTextureArray); InSection.AddMenuEntry("Texture_Texture2DArray", Label, ToolTip, Icon, UIAction); } } if (Context->SelectedAssets.Num() == 1 && ClassPathPermissionList->PassesFilter(UVolumeTexture::StaticClass()->GetClassPathName().ToString())) { const TAttribute<FText> Label = LOCTEXT("Texture2D_CreateVolumeTexture", "Create Volume Texture"); const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_CreateVolumeTextureToolTip", "Creates a new volume texture using this texture."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UVolumeTexture::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateVolumeTexture); InSection.AddMenuEntry("Texture2D_CreateVolumeTexture", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-170300"></a>

## MenuExtension_Texture2D::__anondf6e08b70102::__anondf6e08b70202::__anondf6e08b70302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.cpp, строка 120 · function

```
MenuExtension_Texture2D::__anondf6e08b70102::__anondf6e08b70202::__anondf6e08b70302(UToolMenu* InMenu)
```

Лямбда AST · строки 120–161

```
119 Захват лямбды — []
121 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
122 Если (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0)
124   Объявляет — TSharedRef<FPathPermissionList> ClassPathPermissionList = IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset);
125   Объявляет — FToolMenuSection& InSection = InMenu->FindOrAddSection("GetAssetActions");
127   Если (ClassPathPermissionList->PassesFilter(USlateBrushAsset::StaticClass()->GetClassPathName().ToString()))
129     Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture2D_CreateSlateBrush", "Create Slate Brush");
130     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_CreateSlateBrushToolTip", "Creates a new slate brush using this texture.");
131     Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(USlateBrushAsset::StaticClass());
132     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSlateBrush);
134     Вызывает InSection.AddMenuEntry("Texture2D_CreateSlateBrush", Label, ToolTip, Icon, UIAction)
137   Если (ClassPathPermissionList->PassesFilter(UTexture2DArray::StaticClass()->GetClassPathName().ToString()))
139     Объявляет — static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation"));
140     Если (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() != 0)
142       Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_Texture2DArray", "Create Texture Array");
143       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateTexture2DArrayTooltip", "Creates a new texture array.");
144       Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UTexture2DArray::StaticClass());
145       Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTextureArray);
147       Вызывает InSection.AddMenuEntry("Texture_Texture2DArray", Label, ToolTip, Icon, UIAction)
151   Если (Context->SelectedAssets.Num() == 1 && ClassPathPermissionList->PassesFilter(UVolumeTexture::StaticClass()->GetClassPathName().ToString()))
153     Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture2D_CreateVolumeTexture", "Create Volume Texture");
154     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture2D_CreateVolumeTextureToolTip", "Creates a new volume texture using this texture.");
155     Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UVolumeTexture::StaticClass());
156     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateVolumeTexture);
158     Вызывает InSection.AddMenuEntry("Texture2D_CreateVolumeTexture", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170301"></a>

## UAssetDefinition_Texture2D::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.h, строка 17 · function

```
FText UAssetDefinition_Texture2D::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Texture2D", "Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Texture2D", "Texture")
```

<a id="sym-170302"></a>

## UAssetDefinition_Texture2D::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Texture2D::GetAssetClass() const
```

Возвращает результат UTexture2D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UTexture2D::StaticClass()
```

<a id="sym-170303"></a>

## UAssetDefinition_Texture2D::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2D.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Texture2D::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { EAssetCategoryPaths::Texture, EAssetCategoryPaths::Basic };
22 Возвращает Categories
```

<a id="sym-170304"></a>

## UAssetDefinition_Texture2DArray::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2DArray.h, строка 17 · function

```
FText UAssetDefinition_Texture2DArray::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Texture2DArray", "Texture 2D Array". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Texture2DArray", "Texture 2D Array")
```

<a id="sym-170305"></a>

## UAssetDefinition_Texture2DArray::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2DArray.h, строка 18 · function

```
FLinearColor UAssetDefinition_Texture2DArray::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(0, 64, 128))
```

<a id="sym-170306"></a>

## UAssetDefinition_Texture2DArray::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2DArray.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Texture2DArray::GetAssetClass() const
```

Возвращает результат UTexture2DArray::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTexture2DArray::StaticClass()
```

<a id="sym-170307"></a>

## UAssetDefinition_Texture2DArray::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Texture2DArray.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Texture2DArray::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture) };
23 Возвращает Categories
```

<a id="sym-170308"></a>

## MenuExtension_TextureCubeArray::ExecuteCreateTextureArray

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.cpp, строка 23 · function

```
void MenuExtension_TextureCubeArray::ExecuteCreateTextureArray(const FToolMenuContext & MenuContext)
```

AST · строки 23–51

```
25 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
27   Объявляет — TArray<UTextureCube*> SelectedTextureCubes = Context->LoadSelectedObjects<UTextureCube>();
28   Если (SelectedTextureCubes.Num() > 0)
30     Объявляет — const FString DefaultSuffix = TEXT("_Array");
31     Объявляет — FString Name;
32     Объявляет — FString PackagePath;
33     Вызывает IAssetTools::Get().CreateUniqueAssetName(SelectedTextureCubes[0]->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
36     Объявляет — UTextureCubeArrayFactory* Factory = NewObject<UTextureCubeArrayFactory>();
37     Вызывает Factory->InitialTextures.Empty()
40     Цикл — for (int32 TextureIndex = 0; TextureIndex < SelectedTextureCubes.Num(); ++TextureIndex)
42       Вызывает Factory->InitialTextures.Add(SelectedTextureCubes[TextureIndex])
46     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
47     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UTextureCubeArray::StaticClass(), Factory)
```

<a id="sym-170309"></a>

## MenuExtension_TextureCubeArray::__anon58a3eea00102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.cpp, строка 53 · function

```
MenuExtension_TextureCubeArray::__anon58a3eea00102
```

Лямбда AST · строки 53–81

```
53 Захват лямбды — []
54 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureCube::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { TSharedRef<FPathPermissionList> ClassPathPermissionList = IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset); // check that UTextureCubeArray classes are allowed in this project : if (ClassPathPermissionList->PassesFilter(UTextureCubeArray::StaticClass()->GetClassPathName().ToString())) { // share the AllowTexture2DArrayCreation CVar to toggle this rather than make a separate one for cubes static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation")); if (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() != 0) { const TAttribute<FText> Label = LOCTEXT("Texture_TextureCubeArray", "Create Texture Cube Array"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateTextureCubeArrayTooltip", "Creates a new texture cube array."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UTextureCubeArray::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTextureArray); InSection.AddMenuEntry("Texture_TextureCubeArray", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-170310"></a>

## MenuExtension_TextureCubeArray::__anon58a3eea00102::__anon58a3eea00202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.cpp, строка 55 · function

```
MenuExtension_TextureCubeArray::__anon58a3eea00102::__anon58a3eea00202()
```

Лямбда AST · строки 55–80

```
54 Захват лямбды — []
56 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
57 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureCube::StaticClass());
59 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
60 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { TSharedRef<FPathPermissionList> ClassPathPermissionList = IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset); // check that UTextureCubeArray classes are allowed in this project : if (ClassPathPermissionList->PassesFilter(UTextureCubeArray::StaticClass()->GetClassPathName().ToString())) { // share the AllowTexture2DArrayCreation CVar to toggle this rather than make a separate one for cubes static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation")); if (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() != 0) { const TAttribute<FText> Label = LOCTEXT("Texture_TextureCubeArray", "Create Texture Cube Array"); const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateTextureCubeArrayTooltip", "Creates a new texture cube array."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UTextureCubeArray::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTextureArray); InSection.AddMenuEntry("Texture_TextureCubeArray", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-170311"></a>

## MenuExtension_TextureCubeArray::__anon58a3eea00102::__anon58a3eea00202::__anon58a3eea00302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.cpp, строка 61 · function

```
MenuExtension_TextureCubeArray::__anon58a3eea00102::__anon58a3eea00202::__anon58a3eea00302(FToolMenuSection& InSection)
```

Лямбда AST · строки 61–79

```
60 Захват лямбды — []
62 Объявляет — TSharedRef<FPathPermissionList> ClassPathPermissionList = IAssetTools::Get().GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset);
65 Если (ClassPathPermissionList->PassesFilter(UTextureCubeArray::StaticClass()->GetClassPathName().ToString()))
68   Объявляет — static const auto AllowTextureArrayAssetCreationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowTexture2DArrayCreation"));
69   Если (AllowTextureArrayAssetCreationVar->GetValueOnGameThread() != 0)
71     Объявляет — const TAttribute<FText> Label = LOCTEXT("Texture_TextureCubeArray", "Create Texture Cube Array");
72     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Texture_CreateTextureCubeArrayTooltip", "Creates a new texture cube array.");
73     Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(UTextureCubeArray::StaticClass());
74     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTextureArray);
76     Вызывает InSection.AddMenuEntry("Texture_TextureCubeArray", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170312"></a>

## UAssetDefinition_TextureCube::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.h, строка 17 · function

```
FText UAssetDefinition_TextureCube::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureCube", "Texture Cube". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureCube", "Texture Cube")
```

<a id="sym-170313"></a>

## UAssetDefinition_TextureCube::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.h, строка 18 · function

```
FLinearColor UAssetDefinition_TextureCube::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(192,64,128))
```

<a id="sym-170314"></a>

## UAssetDefinition_TextureCube::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCube.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureCube::GetAssetClass() const
```

Возвращает результат UTextureCube::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTextureCube::StaticClass()
```

<a id="sym-170315"></a>

## UAssetDefinition_TextureCubeArray::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCubeArray.h, строка 17 · function

```
FText UAssetDefinition_TextureCubeArray::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureCubeArray", "Texture Cube Array". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureCubeArray", "Texture Cube Array")
```

<a id="sym-170316"></a>

## UAssetDefinition_TextureCubeArray::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCubeArray.h, строка 18 · function

```
FLinearColor UAssetDefinition_TextureCubeArray::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(192, 192, 128))
```

<a id="sym-170317"></a>

## UAssetDefinition_TextureCubeArray::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCubeArray.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureCubeArray::GetAssetClass() const
```

Возвращает результат UTextureCubeArray::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTextureCubeArray::StaticClass()
```

<a id="sym-170318"></a>

## UAssetDefinition_TextureCubeArray::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureCubeArray.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureCubeArray::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "TextureCubeArray_SubMenu", "Texture Array"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170319"></a>

## UAssetDefinition_TextureLightProfile::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureLightProfile.h, строка 17 · function

```
FText UAssetDefinition_TextureLightProfile::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureLightProfile", "Texture Light Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureLightProfile", "Texture Light Profile")
```

<a id="sym-170320"></a>

## UAssetDefinition_TextureLightProfile::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureLightProfile.h, строка 18 · function

```
FLinearColor UAssetDefinition_TextureLightProfile::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(192,64,192))
```

<a id="sym-170321"></a>

## UAssetDefinition_TextureLightProfile::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureLightProfile.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureLightProfile::GetAssetClass() const
```

Возвращает результат UTextureLightProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTextureLightProfile::StaticClass()
```

<a id="sym-170322"></a>

## MenuExtension_TextureRenderTarget::ExecuteCreateStaticTexture

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.cpp, строка 26 · function

```
void MenuExtension_TextureRenderTarget::ExecuteCreateStaticTexture(const FToolMenuContext & MenuContext)
```

AST · строки 26–71

```
28 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
30   Объявляет — TArray<UTextureRenderTarget*> SelectedRenderTargets = Context->LoadSelectedObjects<UTextureRenderTarget>();
31   Перебор — for (UTextureRenderTarget* RenderTarget : SelectedRenderTargets)
33     Объявляет — FString Name;
34     Объявляет — FString PackageName;
35     Вызывает IAssetTools::Get().CreateUniqueAssetName(RenderTarget->GetOutermost()->GetName(), TEXT("_Tex"), PackageName, Name)
37     Объявляет — UObject* NewObj = nullptr;
38     Объявляет — UTextureRenderTarget2D* TexRT = Cast<UTextureRenderTarget2D>(RenderTarget);
39     Объявляет — UTextureRenderTarget2DArray* TexRT2DArray = Cast<UTextureRenderTarget2DArray>(RenderTarget);
40     Объявляет — UTextureRenderTargetCube* TexRTCube = Cast<UTextureRenderTargetCube>(RenderTarget);
41     Объявляет — UTextureRenderTargetVolume* TexRTVolume = Cast<UTextureRenderTargetVolume>(RenderTarget);
42     Если ( TexRTCube )
45       Записывает в NewObj значение TexRTCube->ConstructTextureCube( CreatePackage(*PackageName), Name, RenderTarget->GetMaskedFlags() )
47     Иначе
47       Если (TexRTVolume)
49         Записывает в NewObj значение TexRTVolume->ConstructTextureVolume(CreatePackage( *PackageName), Name, RenderTarget->GetMaskedFlags())
51       Иначе
51         Если (TexRT2DArray)
53           Записывает в NewObj значение TexRT2DArray->ConstructTexture2DArray(CreatePackage(*PackageName), Name, RenderTarget->GetMaskedFlags())
55         Иначе
55           Если ( TexRT )
58             Записывает в NewObj значение TexRT->ConstructTexture2D( CreatePackage(*PackageName), Name, RenderTarget->GetMaskedFlags(), CTF_Default, nullptr )
61     Если ( NewObj )
64       Вызывает NewObj->MarkPackageDirty()
67       Вызывает FAssetRegistryModule::AssetCreated(NewObj)
```

<a id="sym-170323"></a>

## MenuExtension_TextureRenderTarget::__anonf6ee12080102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.cpp, строка 73 · function

```
MenuExtension_TextureRenderTarget::__anonf6ee12080102
```

Лямбда AST · строки 73–92

```
73 Захват лямбды — []
74 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureRenderTarget::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("TextureRenderTarget_CreateStatic", "Create Static Texture"); const TAttribute<FText> ToolTip = LOCTEXT("TextureRenderTarget_CreateStaticTooltip", "Creates a static texture from the selected render targets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateStaticTexture); InSection.AddMenuEntry("TextureRenderTarget_CreateStatic", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170324"></a>

## MenuExtension_TextureRenderTarget::__anonf6ee12080102::__anonf6ee12080202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.cpp, строка 75 · function

```
MenuExtension_TextureRenderTarget::__anonf6ee12080102::__anonf6ee12080202()
```

Лямбда AST · строки 75–91

```
74 Захват лямбды — []
76 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
77 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UTextureRenderTarget::StaticClass());
79 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
80 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("TextureRenderTarget_CreateStatic", "Create Static Texture"); const TAttribute<FText> ToolTip = LOCTEXT("TextureRenderTarget_CreateStaticTooltip", "Creates a static texture from the selected render targets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateStaticTexture); InSection.AddMenuEntry("TextureRenderTarget_CreateStatic", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170325"></a>

## MenuExtension_TextureRenderTarget::__anonf6ee12080102::__anonf6ee12080202::__anonf6ee12080302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.cpp, строка 81 · function

```
MenuExtension_TextureRenderTarget::__anonf6ee12080102::__anonf6ee12080202::__anonf6ee12080302(FToolMenuSection& InSection)
```

Лямбда AST · строки 81–90

```
80 Захват лямбды — []
83 Объявляет — const TAttribute<FText> Label = LOCTEXT("TextureRenderTarget_CreateStatic", "Create Static Texture");
84 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("TextureRenderTarget_CreateStaticTooltip", "Creates a static texture from the selected render targets.");
85 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D");
86 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateStaticTexture);
88 Вызывает InSection.AddMenuEntry("TextureRenderTarget_CreateStatic", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170326"></a>

## UAssetDefinition_TextureRenderTarget::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.h, строка 17 · function

```
FText UAssetDefinition_TextureRenderTarget::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureRenderTarget", "Texture Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureRenderTarget", "Texture Render Target")
```

<a id="sym-170327"></a>

## UAssetDefinition_TextureRenderTarget::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.h, строка 18 · function

```
FLinearColor UAssetDefinition_TextureRenderTarget::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,64,64))
```

<a id="sym-170328"></a>

## UAssetDefinition_TextureRenderTarget::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureRenderTarget::GetAssetClass() const
```

Возвращает результат UTextureRenderTarget::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTextureRenderTarget::StaticClass()
```

<a id="sym-170329"></a>

## UAssetDefinition_TextureRenderTarget::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget.h, строка 20 · function

```
bool UAssetDefinition_TextureRenderTarget::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-170330"></a>

## UAssetDefinition_TextureRenderTarget2D::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget2D.h, строка 17 · function

```
FText UAssetDefinition_TextureRenderTarget2D::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureRenderTarget2D", "Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureRenderTarget2D", "Render Target")
```

<a id="sym-170331"></a>

## UAssetDefinition_TextureRenderTarget2D::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget2D.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureRenderTarget2D::GetAssetClass() const
```

Возвращает результат UTextureRenderTarget2D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UTextureRenderTarget2D::StaticClass()
```

<a id="sym-170332"></a>

## UAssetDefinition_TextureRenderTarget2D::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget2D.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureRenderTarget2D::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture) };
22 Возвращает Categories
```

<a id="sym-170333"></a>

## UAssetDefinition_TextureRenderTarget2DArray::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget2DArray.h, строка 17 · function

```
FText UAssetDefinition_TextureRenderTarget2DArray::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureRenderTarget2DArray", "2D Array Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureRenderTarget2DArray", "2D Array Render Target")
```

<a id="sym-170334"></a>

## UAssetDefinition_TextureRenderTarget2DArray::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget2DArray.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureRenderTarget2DArray::GetAssetClass() const
```

Возвращает результат UTextureRenderTarget2DArray::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UTextureRenderTarget2DArray::StaticClass()
```

<a id="sym-170335"></a>

## UAssetDefinition_TextureRenderTarget2DArray::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTarget2DArray.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureRenderTarget2DArray::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "TextureRenderTarget2DArray_SubMenu", "Render Target"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170336"></a>

## UAssetDefinition_TextureRenderTargetCube::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTargetCube.h, строка 17 · function

```
FText UAssetDefinition_TextureRenderTargetCube::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureRenderTargetCube", "Cube Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureRenderTargetCube", "Cube Render Target")
```

<a id="sym-170337"></a>

## UAssetDefinition_TextureRenderTargetCube::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTargetCube.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureRenderTargetCube::GetAssetClass() const
```

Возвращает результат UTextureRenderTargetCube::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UTextureRenderTargetCube::StaticClass()
```

<a id="sym-170338"></a>

## UAssetDefinition_TextureRenderTargetCube::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTargetCube.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureRenderTargetCube::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "TextureRenderTargetCube_SubMenu", "Render Target"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170339"></a>

## UAssetDefinition_TextureRenderTargetVolume::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTargetVolume.h, строка 17 · function

```
FText UAssetDefinition_TextureRenderTargetVolume::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TextureRenderTargetVolume", "Volume Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TextureRenderTargetVolume", "Volume Render Target")
```

<a id="sym-170340"></a>

## UAssetDefinition_TextureRenderTargetVolume::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTargetVolume.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TextureRenderTargetVolume::GetAssetClass() const
```

Возвращает результат UTextureRenderTargetVolume::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UTextureRenderTargetVolume::StaticClass()
```

<a id="sym-170341"></a>

## UAssetDefinition_TextureRenderTargetVolume::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TextureRenderTargetVolume.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TextureRenderTargetVolume::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "TextureRenderTargetVolume_SubMenu", "Render Target"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170342"></a>

## UAssetDefinition_ToonProfile::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ToonProfile.h, строка 17 · function

```
FText UAssetDefinition_ToonProfile::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ToonProfile", "Toon Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ToonProfile", "Toon Profile")
```

<a id="sym-170343"></a>

## UAssetDefinition_ToonProfile::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ToonProfile.h, строка 18 · function

```
FLinearColor UAssetDefinition_ToonProfile::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128, 128, 255))
```

<a id="sym-170344"></a>

## UAssetDefinition_ToonProfile::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ToonProfile.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ToonProfile::GetAssetClass() const
```

Возвращает результат UToonProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UToonProfile::StaticClass()
```

<a id="sym-170345"></a>

## UAssetDefinition_ToonProfile::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ToonProfile.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ToonProfile::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Profiles", "Profiles"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170346"></a>

## UAssetDefinition_TouchInterface::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TouchInterface.h, строка 17 · function

```
FText UAssetDefinition_TouchInterface::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TouchInterface", "Touch Interface Setup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TouchInterface", "Touch Interface Setup")
```

<a id="sym-170347"></a>

## UAssetDefinition_TouchInterface::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TouchInterface.h, строка 18 · function

```
FLinearColor UAssetDefinition_TouchInterface::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(175, 0, 128))
```

<a id="sym-170348"></a>

## UAssetDefinition_TouchInterface::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TouchInterface.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TouchInterface::GetAssetClass() const
```

Возвращает результат UTouchInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UTouchInterface::StaticClass()
```

<a id="sym-170349"></a>

## UAssetDefinition_TouchInterface::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_TouchInterface.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TouchInterface::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "TouchInterface_SubMenu", "Touchscreen"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170350"></a>

## UAssetDefinition_UserDefinedEnum::GetAssetDescription

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.cpp, строка 11 · function

```
FText UAssetDefinition_UserDefinedEnum::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 11–14

```
13 Возвращает AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUserDefinedEnum, EnumDescription))
```

<a id="sym-170351"></a>

## UAssetDefinition_UserDefinedEnum::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.cpp, строка 16 · function

```
EAssetCommandResult UAssetDefinition_UserDefinedEnum::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 16–26

```
18 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
20 Перебор — for (UUserDefinedEnum* UDEnum : OpenArgs.LoadObjects<UUserDefinedEnum>())
22   Вызывает BlueprintEditorModule.CreateUserDefinedEnumEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, UDEnum)
25 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170352"></a>

## UAssetDefinition_UserDefinedEnum::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 17 · function

```
FText UAssetDefinition_UserDefinedEnum::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Enum", "Enumeration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Enum", "Enumeration")
```

<a id="sym-170353"></a>

## UAssetDefinition_UserDefinedEnum::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 18 · function

```
FLinearColor UAssetDefinition_UserDefinedEnum::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255, 200, 200))
```

<a id="sym-170354"></a>

## UAssetDefinition_UserDefinedEnum::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UserDefinedEnum::GetAssetClass() const
```

Возвращает результат UUserDefinedEnum::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UUserDefinedEnum::StaticClass()
```

<a id="sym-170355"></a>

## UAssetDefinition_UserDefinedEnum::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UserDefinedEnum::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Blueprint, NSLOCTEXT("AssetDefinition", "Enum", "Composite Variables"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170356"></a>

## UAssetDefinition_UserDefinedEnum::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 25 · function

```
FAssetSupportResponse UAssetDefinition_UserDefinedEnum::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-170357"></a>

## UAssetDefinition_UserDefinedEnum::GetAssetDescription

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 29 · prototype

```
FText UAssetDefinition_UserDefinedEnum::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170350)

<a id="sym-170358"></a>

## UAssetDefinition_UserDefinedEnum::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedEnum.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_UserDefinedEnum::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170351)

<a id="sym-170359"></a>

## UAssetDefinition_UserDefinedStruct::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.cpp, строка 13 · function

```
EAssetCommandResult UAssetDefinition_UserDefinedStruct::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 13–26

```
15 Если (FStructureEditorUtils::UserDefinedStructEnabled())
17   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
19   Перебор — for (UUserDefinedStruct* UDStruct : OpenArgs.LoadObjects<UUserDefinedStruct>())
21     Вызывает BlueprintEditorModule.CreateUserDefinedStructEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, UDStruct)
25 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170360"></a>

## UAssetDefinition_UserDefinedStruct::GetAssetDescription

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.cpp, строка 28 · function

```
FText UAssetDefinition_UserDefinedStruct::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 28–38

```
30 Объявляет — FString Description = AssetData.GetTagValueRef<FString>("Tooltip");
31 Если (!Description.IsEmpty())
33   Вызывает Description.ReplaceInline(TEXT("\\n"), TEXT("\n"))
34   Возвращает FText::FromString(MoveTemp(Description))
37 Возвращает FText::GetEmpty()
```

<a id="sym-170361"></a>

## UAssetDefinition_UserDefinedStruct::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 17 · function

```
FText UAssetDefinition_UserDefinedStruct::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Struct", "Structure". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Struct", "Structure")
```

<a id="sym-170362"></a>

## UAssetDefinition_UserDefinedStruct::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 18 · function

```
FLinearColor UAssetDefinition_UserDefinedStruct::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(103, 206, 218))
```

<a id="sym-170363"></a>

## UAssetDefinition_UserDefinedStruct::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UserDefinedStruct::GetAssetClass() const
```

Возвращает результат UUserDefinedStruct::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UUserDefinedStruct::StaticClass()
```

<a id="sym-170364"></a>

## UAssetDefinition_UserDefinedStruct::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UserDefinedStruct::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Blueprint, NSLOCTEXT("AssetDefinition", "Struct", "Composite Variables"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-170365"></a>

## UAssetDefinition_UserDefinedStruct::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 25 · function

```
FAssetSupportResponse UAssetDefinition_UserDefinedStruct::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-170366"></a>

## UAssetDefinition_UserDefinedStruct::GetAssetDescription

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 29 · prototype

```
FText UAssetDefinition_UserDefinedStruct::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170360)

<a id="sym-170367"></a>

## UAssetDefinition_UserDefinedStruct::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_UserDefinedStruct.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_UserDefinedStruct::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170359)

<a id="sym-170368"></a>

## UAssetDefinition_VectorField::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorField.h, строка 17 · function

```
FText UAssetDefinition_VectorField::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_VectorField", "Vector Field". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_VectorField", "Vector Field")
```

<a id="sym-170369"></a>

## UAssetDefinition_VectorField::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorField.h, строка 18 · function

```
FLinearColor UAssetDefinition_VectorField::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(200,128,128))
```

<a id="sym-170370"></a>

## UAssetDefinition_VectorField::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorField.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VectorField::GetAssetClass() const
```

Возвращает результат UVectorField::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UVectorField::StaticClass()
```

<a id="sym-170371"></a>

## UAssetDefinition_VectorFieldAnimated::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorFieldAnimated.h, строка 17 · function

```
FText UAssetDefinition_VectorFieldAnimated::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_VectorFieldAnimated", "Animated Vector Field". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_VectorFieldAnimated", "Animated Vector Field")
```

<a id="sym-170372"></a>

## UAssetDefinition_VectorFieldAnimated::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorFieldAnimated.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VectorFieldAnimated::GetAssetClass() const
```

Возвращает результат UVectorFieldAnimated::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UVectorFieldAnimated::StaticClass()
```

<a id="sym-170373"></a>

## UAssetDefinition_VectorFieldStatic::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorFieldStatic.h, строка 17 · function

```
FText UAssetDefinition_VectorFieldStatic::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_VectorFieldStatic", "Static Vector Field". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_VectorFieldStatic", "Static Vector Field")
```

<a id="sym-170374"></a>

## UAssetDefinition_VectorFieldStatic::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorFieldStatic.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VectorFieldStatic::GetAssetClass() const
```

Возвращает результат UVectorFieldStatic::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UVectorFieldStatic::StaticClass()
```

<a id="sym-170375"></a>

## UAssetDefinition_VectorFieldStatic::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VectorFieldStatic.h, строка 19 · function

```
bool UAssetDefinition_VectorFieldStatic::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-170376"></a>

## UAssetDefinition_VolumeTexture::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VolumeTexture.h, строка 17 · function

```
FText UAssetDefinition_VolumeTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_VolumeTexture", "Volume Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_VolumeTexture", "Volume Texture")
```

<a id="sym-170377"></a>

## UAssetDefinition_VolumeTexture::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VolumeTexture.h, строка 18 · function

```
FLinearColor UAssetDefinition_VolumeTexture::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(192, 128, 64))
```

<a id="sym-170378"></a>

## UAssetDefinition_VolumeTexture::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VolumeTexture.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VolumeTexture::GetAssetClass() const
```

Возвращает результат UVolumeTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UVolumeTexture::StaticClass()
```

<a id="sym-170379"></a>

## UAssetDefinition_VolumeTexture::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_VolumeTexture.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VolumeTexture::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture) };
23 Возвращает Categories
```

<a id="sym-170380"></a>

## UAssetDefinition_World::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_World::GetAssetCategories() const
```

AST · строки 20–28

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Basic), FAssetCategoryPath(EAssetCategoryPaths::World, LOCTEXT("AssetDefinition_WorldSubMenu", "World"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-170381"></a>

## UAssetDefinition_World::PrepareToActivateAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 30 · function

```
TArray<FAssetData> UAssetDefinition_World::PrepareToActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 30–58

```
32 Объявляет — TArray<FAssetData> AssetsToOpen;
33 Если (ActivateArgs.Assets.Num())
35   Объявляет — const FAssetData& AssetData = ActivateArgs.Assets[0];
39   Объявляет — constexpr bool bPromptUserToSave = true;
40   Объявляет — constexpr bool bSaveMapPackages = true;
41   Объявляет — constexpr bool bSaveContentPackages = true;
42   Если (FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages))
45     Объявляет — const bool bLoad = false;
46     Если (UWorld* World = Cast<UWorld>(AssetData.FastGetAsset(bLoad)); !World || !World->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
48       Вызывает AssetsToOpen.Add(AssetData)
50     Иначе
52       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CannotOpenNewlyCreatedMapWithoutSaving", "The level you are trying to open needs to be saved first."))
57 Возвращает MoveTemp(AssetsToOpen)
```

<a id="sym-170382"></a>

## UAssetDefinition_World::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 60 · function

```
EAssetCommandResult UAssetDefinition_World::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 60–80

```
62 Перебор — for (const FAssetData& WorldAsset : OpenArgs.Assets)
64   Объявляет — UWorld* World = Cast<UWorld>(WorldAsset.GetAsset());
65   Если (World != nullptr && ensureMsgf(World->GetPackage(), TEXT("World(%s) is not in a package and cannot be opened"), *World->GetFullName()) && ensureMsgf(!World->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated), TEXT("World(%s) is unsaved and cannot be opened"), *World->GetFullName()))
69     Объявляет — const FString FileToOpen = FPackageName::LongPackageNameToFilename(World->GetOutermost()->GetName(), FPackageName::GetMapPackageExtension());
70     Объявляет — const bool bLoadAsTemplate = false;
71     Объявляет — const bool bShowProgress = true;
72     Вызывает FEditorFileUtils::LoadMap(FileToOpen, bLoadAsTemplate, bShowProgress)
75     Возвращает EAssetCommandResult::Handled
79 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-170383"></a>

## UAssetDefinition_World::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 82 · function

```
EAssetCommandResult UAssetDefinition_World::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 82–130

```
84 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
86   Возвращает EAssetCommandResult::Unhandled
90 Объявляет — const FUtf8String OldAssetJSON = DiffArgs.OldAsset ? UE::JsonObjectGraph::Stringify({DiffArgs.OldAsset->GetPackage()}) : FUtf8String();
91 Объявляет — const FUtf8String NewAssetJSON = DiffArgs.NewAsset ? UE::JsonObjectGraph::Stringify({DiffArgs.NewAsset->GetPackage()}) : FUtf8String();
94 Объявляет — const auto GetFilename = [](UObject* Asset, const FString& Revision) { static int32 ID = 0; // ensure subsequent diffs within a session don't stomp eachother, matching UAssetToolsImpl::DumpAssetToTempFile FString AssetName = Asset? Asset->GetName() : TEXT("empty"); FString RelTempFileName = FString::Printf(TEXT("%sJsonDiff%s-%s-%d.txt"), *FPaths::DiffDir(), *AssetName, *Revision, ID++); FString AbsoluteTempFileName = FPaths::ConvertRelativePathToFull(RelTempFileName); return AbsoluteTempFileName ; };
103 Объявляет — const FString OldFilename = GetFilename(DiffArgs.OldAsset, DiffArgs.OldRevision.Revision);
104 Объявляет — const FString NewFilename = GetFilename(DiffArgs.NewAsset, DiffArgs.NewRevision.Revision);
106 Объявляет — const auto WriteUtf8StringToFile = [](const FString& Filename, const FUtf8String& String) { TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*Filename)); if(FileArchive) { FileArchive->Serialize((void*)String.GetCharArray().GetData(), FMath::Max(String.GetCharArray().Num() - 1, 0)); // FileArchive closed by ~FArchiveFileWriterGeneric return true; } return false; };
117 Если ( !WriteUtf8StringToFile(OldFilename, OldAssetJSON) || !WriteUtf8StringToFile(NewFilename, NewAssetJSON) )
121   Возвращает EAssetCommandResult::Unhandled
125 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
126 Объявляет — const FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
127 Вызывает AssetTools.CreateDiffProcess(DiffCommand, OldFilename, NewFilename)
129 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170384"></a>

## UAssetDefinition_World::PerformAssetDiff::__anone0946fd80102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 95 · function

```
UAssetDefinition_World::PerformAssetDiff::__anone0946fd80102(UObject* Asset, const FString& Revision)
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — []
96 Объявляет — static int32 ID = 0;
97 Объявляет — FString AssetName = Asset? Asset->GetName() : TEXT("empty");
98 Объявляет — FString RelTempFileName = FString::Printf(TEXT("%sJsonDiff%s-%s-%d.txt"), *FPaths::DiffDir(), *AssetName, *Revision, ID++);
99 Объявляет — FString AbsoluteTempFileName = FPaths::ConvertRelativePathToFull(RelTempFileName);
100 Возвращает AbsoluteTempFileName
```

<a id="sym-170385"></a>

## UAssetDefinition_World::PerformAssetDiff::__anone0946fd80202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 107 · function

```
UAssetDefinition_World::PerformAssetDiff::__anone0946fd80202(const FString& Filename, const FUtf8String& String)
```

Лямбда AST · строки 107–116

```
106 Захват лямбды — []
108 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*Filename));
109 Если (FileArchive)
111   Вызывает FileArchive->Serialize((void*)String.GetCharArray().GetData(), FMath::Max(String.GetCharArray().Num() - 1, 0))
113   Возвращает true
115 Возвращает false
```

<a id="sym-170386"></a>

## UAssetDefinition_World::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 132 · function

```
UThumbnailInfo * UAssetDefinition_World::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 132–135

```
134 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), UWorldThumbnailInfo::StaticClass())
```

<a id="sym-170387"></a>

## UAssetDefinition_World::CanRename

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 137 · function

```
FAssetSupportResponse UAssetDefinition_World::CanRename(const FAssetData & InAsset) const
```

AST · строки 137–145

```
139 Если (IsPartitionWorldInUse(InAsset))
141   Возвращает FAssetSupportResponse::Error(LOCTEXT("CanNotRenameWorldInUse", "Cannot rename a partition world while it is used."))
144 Возвращает FAssetSupportResponse::Supported()
```

<a id="sym-170388"></a>

## UAssetDefinition_World::CanDuplicate

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 147 · function

```
FAssetSupportResponse UAssetDefinition_World::CanDuplicate(const FAssetData & InAsset) const
```

AST · строки 147–155

```
149 Если (IsPartitionWorldInUse(InAsset))
151   Возвращает FAssetSupportResponse::Error(LOCTEXT("CanNotDuplicateWorldInUse", "Cannot duplicate a partition world while it is used."))
154 Возвращает FAssetSupportResponse::Supported()
```

<a id="sym-170389"></a>

## UAssetDefinition_World::IsPartitionWorldInUse

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_World.cpp, строка 157 · function

```
bool UAssetDefinition_World::IsPartitionWorldInUse(const FAssetData & InAsset) const
```

AST · строки 157–171

```
159 Если (ULevel::GetIsLevelPartitionedFromAsset(InAsset))
161   Перебор — for (const FWorldContext& WorldContext : GEditor->GetWorldContexts())
163     Если (const UWorld* World = WorldContext.World(); WorldContext.World() && InAsset.PackageName == World->GetPackage()->GetFName())
165       Возвращает true
170 Возвращает false
```

<a id="sym-170390"></a>

## FEngineAssetDefinitionsModule::StartupModule

Plugins/Editor/EngineAssetDefinitions/Source/Private/EngineAssetDefinitionsModule.cpp, строка 12 · function

```
void FEngineAssetDefinitionsModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-170391"></a>

## FEngineAssetDefinitionsModule::ShutdownModule

Plugins/Editor/EngineAssetDefinitions/Source/Private/EngineAssetDefinitionsModule.cpp, строка 16 · function

```
void FEngineAssetDefinitionsModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-170392"></a>

## IMPLEMENT_MODULE

Plugins/Editor/EngineAssetDefinitions/Source/Private/EngineAssetDefinitionsModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FEngineAssetDefinitionsModule,EngineAssetDefinitions)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-170393"></a>

## UAssetDefinition_Material::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.cpp, строка 13 · function

```
EAssetCommandResult UAssetDefinition_Material::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 13–22

```
15 Перебор — for (UMaterial* Material : OpenArgs.LoadObjects<UMaterial>())
17   Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
18   Вызывает MaterialEditorModule->CreateMaterialEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Material)
21 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170394"></a>

## UAssetDefinition_Material::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.cpp, строка 24 · function

```
EAssetCommandResult UAssetDefinition_Material::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 24–48

```
26 Объявляет — UMaterial* OldMaterial = Cast<UMaterial>(DiffArgs.OldAsset);
27 Объявляет — UMaterial* NewMaterial = Cast<UMaterial>(DiffArgs.NewAsset);
29 Если (OldMaterial && NewMaterial)
32   Объявляет — UMaterialGraph* OldMaterialGraph = CastChecked<UMaterialGraph>(FBlueprintEditorUtils::CreateNewGraph(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMaterialGraph::StaticClass()), UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass()));
33   Объявляет — UMaterialGraph* NewMaterialGraph = CastChecked<UMaterialGraph>(FBlueprintEditorUtils::CreateNewGraph(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMaterialGraph::StaticClass()), UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass()));
34   Записывает в OldMaterialGraph->Material значение OldMaterial
35   Записывает в OldMaterialGraph->MaterialFunction значение nullptr
37   Записывает в NewMaterialGraph->Material значение NewMaterial
38   Записывает в NewMaterialGraph->MaterialFunction значение nullptr
40   Вызывает OldMaterialGraph->RebuildGraph()
41   Вызывает NewMaterialGraph->RebuildGraph()
43   Вызывает SMaterialDiff::CreateDiffWindow(OldMaterialGraph, NewMaterialGraph, DiffArgs.OldRevision, DiffArgs.NewRevision, GetAssetClass().Get())
44   Возвращает EAssetCommandResult::Handled
47 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-170395"></a>

## UAssetDefinition_Material::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.h, строка 19 · function

```
FText UAssetDefinition_Material::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Material", "Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Material", "Material")
```

<a id="sym-170396"></a>

## UAssetDefinition_Material::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Material::GetAssetClass() const
```

Возвращает результат UMaterial::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UMaterial::StaticClass()
```

<a id="sym-170397"></a>

## UAssetDefinition_Material::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Material::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { EAssetCategoryPaths::Material, EAssetCategoryPaths::Basic };
24 Возвращает Categories
```

<a id="sym-170398"></a>

## UAssetDefinition_Material::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_Material::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170393)

<a id="sym-170399"></a>

## UAssetDefinition_Material::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_Material.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_Material::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170394)

<a id="sym-170400"></a>

## UAssetDefinition_MaterialFunction::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 31 · function

```
EAssetCommandResult UAssetDefinition_MaterialFunction::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 31–40

```
33 Перебор — for (UMaterialFunction* Function : OpenArgs.LoadObjects<UMaterialFunction>())
35   Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
36   Вызывает MaterialEditorModule->CreateMaterialEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Function)
39 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170401"></a>

## UAssetDefinition_MaterialFunction::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 42 · function

```
UThumbnailInfo * UAssetDefinition_MaterialFunction::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 42–45

```
44 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfoWithPrimitive::StaticClass())
```

<a id="sym-170402"></a>

## UAssetDefinition_MaterialFunction::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 47 · function

```
EAssetCommandResult UAssetDefinition_MaterialFunction::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 47–86

```
49 Объявляет — UMaterialFunction* OldMaterialFunction = Cast<UMaterialFunction>(DiffArgs.OldAsset);
50 Объявляет — UMaterialFunction* NewMaterialFunction = Cast<UMaterialFunction>(DiffArgs.NewAsset);
52 Если (OldMaterialFunction && NewMaterialFunction)
55   Объявляет — UMaterialGraph* OldMaterialGraph = CastChecked<UMaterialGraph>(FBlueprintEditorUtils::CreateNewGraph(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMaterialGraph::StaticClass()), UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass()));
56   Объявляет — UMaterialGraph* NewMaterialGraph = CastChecked<UMaterialGraph>(FBlueprintEditorUtils::CreateNewGraph(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMaterialGraph::StaticClass()), UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass()));
58   Записывает в OldMaterialGraph->MaterialFunction значение OldMaterialFunction
59   Записывает в OldMaterialGraph->Material значение NewObject<UMaterial>()
61   Объявляет — FArchiveUObject DummyArchive;
63   Вызывает OldMaterialGraph->Material->Serialize(DummyArchive)
65   Вызывает OldMaterialGraph->Material->SetShadingModel(MSM_Unlit)
66   Вызывает OldMaterialGraph->Material->AssignExpressionCollection(OldMaterialGraph->MaterialFunction->GetExpressionCollection())
68   Записывает в NewMaterialGraph->MaterialFunction значение NewMaterialFunction
69   Записывает в NewMaterialGraph->Material значение NewObject<UMaterial>()
71   Объявляет — FArchiveUObject DummyArchive;
73   Вызывает NewMaterialGraph->Material->Serialize(DummyArchive)
75   Вызывает NewMaterialGraph->Material->SetShadingModel(MSM_Unlit)
76   Вызывает NewMaterialGraph->Material->AssignExpressionCollection(NewMaterialGraph->MaterialFunction->GetExpressionCollection())
78   Вызывает OldMaterialGraph->RebuildGraph()
79   Вызывает NewMaterialGraph->RebuildGraph()
81   Вызывает SMaterialDiff::CreateDiffWindow(OldMaterialGraph, NewMaterialGraph, DiffArgs.OldRevision, DiffArgs.NewRevision, GetAssetClass().Get())
82   Возвращает EAssetCommandResult::Handled
85 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-170403"></a>

## MenuExtension_MaterialFunction::ExecuteFindMaterials

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 93 · function

```
void MenuExtension_MaterialFunction::ExecuteFindMaterials(const FToolMenuContext & MenuContext)
```

AST · строки 93–118

```
95 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
97 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound())
100   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
103   Перебор — for (UMaterialFunctionInterface* MaterialFunction : CBContext->LoadSelectedObjects<UMaterialFunctionInterface>())
106     Объявляет — const FName AssetName(*FPackageName::ObjectPathToPackageName(GetPathNameSafe(MaterialFunction)));
107     Вызывает AssetIdentifiers.Add(FAssetIdentifier(AssetName))
111   Объявляет — FReferenceViewerParams ReferenceViewerParams;
112   Записывает в ReferenceViewerParams.bShowDependencies значение false
113   Записывает в ReferenceViewerParams.FixAndHideSearchDepthLimit значение 1
114   Записывает в ReferenceViewerParams.bShowShowReferencesOptions значение false
115   Записывает в ReferenceViewerParams.bShowShowSearchableNames значение false
116   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, ReferenceViewerParams)
```

<a id="sym-170404"></a>

## MenuExtension_MaterialFunction::ExecuteNewMFI

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 120 · function

```
void MenuExtension_MaterialFunction::ExecuteNewMFI(const FToolMenuContext & MenuContext)
```

AST · строки 120–132

```
122 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
124 Вызывает IAssetTools::Get().CreateAssetsFrom<UMaterialFunctionInterface>( CBContext->LoadSelectedObjects<UMaterialFunctionInterface>(), UMaterialFunctionInstance::StaticClass(), TEXT("_Inst"), [](UMaterialFunctionInterface* SourceObject) { UMaterialFunctionInstanceFactory* Factory = NewObject<UMaterialFunctionInstanceFactory>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-170405"></a>

## MenuExtension_MaterialFunction::ExecuteNewMFI::__anonb646bec30102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 126 · function

```
MenuExtension_MaterialFunction::ExecuteNewMFI::__anonb646bec30102(UMaterialFunctionInterface* SourceObject)
```

Лямбда AST · строки 126–130

```
125 Захват лямбды — []
127 Объявляет — UMaterialFunctionInstanceFactory* Factory = NewObject<UMaterialFunctionInstanceFactory>();
128 Записывает в Factory->InitialParent значение SourceObject
129 Возвращает Factory
```

<a id="sym-170406"></a>

## MenuExtension_MaterialFunction::__anonb646bec30202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 134 · function

```
MenuExtension_MaterialFunction::__anonb646bec30202
```

Лямбда AST · строки 134–166

```
134 Захват лямбды — []
135 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialFunction::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMFI", "Create Function Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI); InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction); } })); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (FEditorDelegates::OnOpenReferenceViewer.IsBound()) { const TAttribute<FText> Label = LOCTEXT("MaterialFunction_FindMaterials", "Find Materials Using This"); const TAttribute<FText> ToolTip = LOCTEXT("MaterialFunction_FindMaterialsTooltip", "Finds the materials that reference this material function and visually displays them with the light version of the Reference Viewer."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials); InSection.AddMenuEntry("MaterialFunction_FindMaterials", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170407"></a>

## MenuExtension_MaterialFunction::__anonb646bec30202::__anonb646bec30302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 136 · function

```
MenuExtension_MaterialFunction::__anonb646bec30202::__anonb646bec30302()
```

Лямбда AST · строки 136–165

```
135 Захват лямбды — []
137 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
138 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialFunction::StaticClass());
140 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
141 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMFI", "Create Function Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI); InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction); } }))
153 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (FEditorDelegates::OnOpenReferenceViewer.IsBound()) { const TAttribute<FText> Label = LOCTEXT("MaterialFunction_FindMaterials", "Find Materials Using This"); const TAttribute<FText> ToolTip = LOCTEXT("MaterialFunction_FindMaterialsTooltip", "Finds the materials that reference this material function and visually displays them with the light version of the Reference Viewer."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials); InSection.AddMenuEntry("MaterialFunction_FindMaterials", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170408"></a>

## MenuExtension_MaterialFunction::__anonb646bec30202::__anonb646bec30302::__anonb646bec30402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 142 · function

```
MenuExtension_MaterialFunction::__anonb646bec30202::__anonb646bec30302::__anonb646bec30402(FToolMenuSection& InSection)
```

Лямбда AST · строки 142–151

```
141 Захват лямбды — []
144 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMFI", "Create Function Instance");
145 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base.");
146 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor");
147 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI);
149 Вызывает InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170409"></a>

## MenuExtension_MaterialFunction::__anonb646bec30202::__anonb646bec30302::__anonb646bec30502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 154 · function

```
MenuExtension_MaterialFunction::__anonb646bec30202::__anonb646bec30302::__anonb646bec30502(FToolMenuSection& InSection)
```

Лямбда AST · строки 154–164

```
153 Захват лямбды — []
155 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound())
157   Объявляет — const TAttribute<FText> Label = LOCTEXT("MaterialFunction_FindMaterials", "Find Materials Using This");
158   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MaterialFunction_FindMaterialsTooltip", "Finds the materials that reference this material function and visually displays them with the light version of the Reference Viewer.");
159   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind");
160   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindMaterials);
162   Вызывает InSection.AddMenuEntry("MaterialFunction_FindMaterials", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170410"></a>

## MenuExtension_MaterialFunctionMaterialLayer::ExecuteNewMFI

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 171 · function

```
void MenuExtension_MaterialFunctionMaterialLayer::ExecuteNewMFI(const FToolMenuContext & MenuContext)
```

AST · строки 171–183

```
173 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
175 Вызывает IAssetTools::Get().CreateAssetsFrom<UMaterialFunctionInterface>( CBContext->LoadSelectedObjects<UMaterialFunctionInterface>(), UMaterialFunctionMaterialLayerInstance::StaticClass(), TEXT("_Inst"), [](UMaterialFunctionInterface* SourceObject) { UMaterialFunctionMaterialLayerInstanceFactory* Factory = NewObject<UMaterialFunctionMaterialLayerInstanceFactory>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-170411"></a>

## MenuExtension_MaterialFunctionMaterialLayer::ExecuteNewMFI::__anonb646bec30602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 177 · function

```
MenuExtension_MaterialFunctionMaterialLayer::ExecuteNewMFI::__anonb646bec30602(UMaterialFunctionInterface* SourceObject)
```

Лямбда AST · строки 177–181

```
176 Захват лямбды — []
178 Объявляет — UMaterialFunctionMaterialLayerInstanceFactory* Factory = NewObject<UMaterialFunctionMaterialLayerInstanceFactory>();
179 Записывает в Factory->InitialParent значение SourceObject
180 Возвращает Factory
```

<a id="sym-170412"></a>

## MenuExtension_MaterialFunctionMaterialLayer::__anonb646bec30702

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 185 · function

```
MenuExtension_MaterialFunctionMaterialLayer::__anonb646bec30702
```

Лямбда AST · строки 185–207

```
185 Захват лямбды — []
186 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); TArray<UToolMenu*> Menus = UE::ContentBrowser::ExtendToolMenu_AssetContextMenus({ UMaterialFunctionMaterialLayer::StaticClass(), UMaterialFunctionMaterialLayerInstance::StaticClass() }); for (UToolMenu* Menu : Menus) { FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMLI", "Create Layer Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI); InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction); } })); } }))
```

<a id="sym-170413"></a>

## MenuExtension_MaterialFunctionMaterialLayer::__anonb646bec30702::__anonb646bec30802

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 187 · function

```
MenuExtension_MaterialFunctionMaterialLayer::__anonb646bec30702::__anonb646bec30802()
```

Лямбда AST · строки 187–206

```
186 Захват лямбды — []
188 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
189 Объявляет — TArray<UToolMenu*> Menus = UE::ContentBrowser::ExtendToolMenu_AssetContextMenus({ UMaterialFunctionMaterialLayer::StaticClass(), UMaterialFunctionMaterialLayerInstance::StaticClass() });
191 Перебор — for (UToolMenu* Menu : Menus)
193   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
194   Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMLI", "Create Layer Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI); InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170414"></a>

## MenuExtension_MaterialFunctionMaterialLayer::__anonb646bec30702::__anonb646bec30802::__anonb646bec30902

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 195 · function

```
MenuExtension_MaterialFunctionMaterialLayer::__anonb646bec30702::__anonb646bec30802::__anonb646bec30902(FToolMenuSection& InSection)
```

Лямбда AST · строки 195–204

```
194 Захват лямбды — []
197 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMLI", "Create Layer Instance");
198 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base.");
199 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor");
200 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI);
202 Вызывает InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170415"></a>

## MenuExtension_MaterialFunctionMaterialLayerBlend::ExecuteNewMFI

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 212 · function

```
void MenuExtension_MaterialFunctionMaterialLayerBlend::ExecuteNewMFI(const FToolMenuContext & MenuContext)
```

AST · строки 212–224

```
214 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
216 Вызывает IAssetTools::Get().CreateAssetsFrom<UMaterialFunctionInterface>( CBContext->LoadSelectedObjects<UMaterialFunctionInterface>(), UMaterialFunctionMaterialLayerBlendInstance::StaticClass(), TEXT("_Inst"), [](UMaterialFunctionInterface* SourceObject) { UMaterialFunctionMaterialLayerBlendInstanceFactory* Factory = NewObject<UMaterialFunctionMaterialLayerBlendInstanceFactory>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-170416"></a>

## MenuExtension_MaterialFunctionMaterialLayerBlend::ExecuteNewMFI::__anonb646bec30a02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 218 · function

```
MenuExtension_MaterialFunctionMaterialLayerBlend::ExecuteNewMFI::__anonb646bec30a02(UMaterialFunctionInterface* SourceObject)
```

Лямбда AST · строки 218–222

```
217 Захват лямбды — []
219 Объявляет — UMaterialFunctionMaterialLayerBlendInstanceFactory* Factory = NewObject<UMaterialFunctionMaterialLayerBlendInstanceFactory>();
220 Записывает в Factory->InitialParent значение SourceObject
221 Возвращает Factory
```

<a id="sym-170417"></a>

## MenuExtension_MaterialFunctionMaterialLayerBlend::__anonb646bec30b02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 226 · function

```
MenuExtension_MaterialFunctionMaterialLayerBlend::__anonb646bec30b02
```

Лямбда AST · строки 226–248

```
226 Захват лямбды — []
227 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); TArray<UToolMenu*> Menus = UE::ContentBrowser::ExtendToolMenu_AssetContextMenus({ UMaterialFunctionMaterialLayerBlend::StaticClass(), UMaterialFunctionMaterialLayerBlendInstance::StaticClass() }); for (UToolMenu* Menu : Menus) { FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMBI", "Create Blend Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI); InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction); } })); } }))
```

<a id="sym-170418"></a>

## MenuExtension_MaterialFunctionMaterialLayerBlend::__anonb646bec30b02::__anonb646bec30c02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 228 · function

```
MenuExtension_MaterialFunctionMaterialLayerBlend::__anonb646bec30b02::__anonb646bec30c02()
```

Лямбда AST · строки 228–247

```
227 Захват лямбды — []
229 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
230 Объявляет — TArray<UToolMenu*> Menus = UE::ContentBrowser::ExtendToolMenu_AssetContextMenus({ UMaterialFunctionMaterialLayerBlend::StaticClass(), UMaterialFunctionMaterialLayerBlendInstance::StaticClass() });
232 Перебор — for (UToolMenu* Menu : Menus)
234   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
235   Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMBI", "Create Blend Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI); InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170419"></a>

## MenuExtension_MaterialFunctionMaterialLayerBlend::__anonb646bec30b02::__anonb646bec30c02::__anonb646bec30d02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.cpp, строка 236 · function

```
MenuExtension_MaterialFunctionMaterialLayerBlend::__anonb646bec30b02::__anonb646bec30c02::__anonb646bec30d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 236–245

```
235 Захват лямбды — []
238 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions", "Material_NewMBI", "Create Blend Instance");
239 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions", "Material_NewMFITooltip", "Creates a parameterized function using this function as a base.");
240 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor");
241 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMFI);
243 Вызывает InSection.AddMenuEntry("MaterialFunction_NewMFI", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170420"></a>

## UAssetDefinition_MaterialFunction::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 18 · function

```
FText UAssetDefinition_MaterialFunction::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialFunction", "Material Function". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialFunction", "Material Function")
```

<a id="sym-170421"></a>

## UAssetDefinition_MaterialFunction::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 19 · function

```
FLinearColor UAssetDefinition_MaterialFunction::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(0,175,175))
```

<a id="sym-170422"></a>

## UAssetDefinition_MaterialFunction::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialFunction::GetAssetClass() const
```

Возвращает результат UMaterialFunction::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UMaterialFunction::StaticClass()
```

<a id="sym-170423"></a>

## UAssetDefinition_MaterialFunction::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialFunction::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Advanced", "Advanced"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-170424"></a>

## UAssetDefinition_MaterialFunction::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 26 · prototype

```
UThumbnailInfo * UAssetDefinition_MaterialFunction::LoadThumbnailInfo(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170401)

<a id="sym-170425"></a>

## UAssetDefinition_MaterialFunction::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialFunction::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170402)

<a id="sym-170426"></a>

## UAssetDefinition_MaterialFunction::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialFunction::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170400)

<a id="sym-170427"></a>

## UAssetDefinition_MaterialFunctionMaterialLayer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 39 · function

```
FText UAssetDefinition_MaterialFunctionMaterialLayer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayer", "Material Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayer", "Material Layer")
```

<a id="sym-170428"></a>

## UAssetDefinition_MaterialFunctionMaterialLayer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 40 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialFunctionMaterialLayer::GetAssetClass() const
```

Возвращает результат UMaterialFunctionMaterialLayer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает UMaterialFunctionMaterialLayer::StaticClass()
```

<a id="sym-170429"></a>

## UAssetDefinition_MaterialFunctionMaterialLayer::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 41 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialFunctionMaterialLayer::GetAssetCategories() const
```

AST · строки 41–45

```
43 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Layers", "Layers"), ECategoryMenuType::Section) };
44 Возвращает Categories
```

<a id="sym-170430"></a>

## UAssetDefinition_MaterialFunctionLayerBlend::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 56 · function

```
FText UAssetDefinition_MaterialFunctionLayerBlend::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayerBlend", "Material Layer Blend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayerBlend", "Material Layer Blend")
```

<a id="sym-170431"></a>

## UAssetDefinition_MaterialFunctionLayerBlend::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 57 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialFunctionLayerBlend::GetAssetClass() const
```

Возвращает результат UMaterialFunctionMaterialLayerBlend::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает UMaterialFunctionMaterialLayerBlend::StaticClass()
```

<a id="sym-170432"></a>

## UAssetDefinition_MaterialFunctionLayerBlend::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunction.h, строка 58 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialFunctionLayerBlend::GetAssetCategories() const
```

AST · строки 58–62

```
60 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Layers", "Layers"), ECategoryMenuType::Section) };
61 Возвращает Categories
```

<a id="sym-170433"></a>

## UAssetDefinition_MaterialFunctionInstance::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.cpp, строка 17 · function

```
EAssetCommandResult UAssetDefinition_MaterialFunctionInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 17–26

```
19 Перебор — for (UMaterialFunctionInstance* MFI : OpenArgs.LoadObjects<UMaterialFunctionInstance>())
21   Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
22   Вызывает MaterialEditorModule->CreateMaterialInstanceEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, MFI)
25 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170434"></a>

## UAssetDefinition_MaterialFunctionInstance::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.cpp, строка 28 · function

```
UThumbnailInfo * UAssetDefinition_MaterialFunctionInstance::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 28–31

```
30 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfoWithPrimitive::StaticClass())
```

<a id="sym-170435"></a>

## MenuExtension_MaterialFunctionInstance::ExecuteFindParent

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.cpp, строка 38 · function

```
void MenuExtension_MaterialFunctionInstance::ExecuteFindParent(const FToolMenuContext & MenuContext)
```

AST · строки 38–56

```
40 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
42 Объявляет — TArray<UObject*> ObjectsToSyncTo;
43 Перебор — for (UMaterialFunctionInstance* MFI : CBContext->LoadSelectedObjects<UMaterialFunctionInstance>())
45   Если ( MFI->Parent )
47     Вызывает ObjectsToSyncTo.AddUnique( MFI->Parent )
52 Если ( ObjectsToSyncTo.Num() > 0 )
54   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSyncTo)
```

<a id="sym-170436"></a>

## MenuExtension_MaterialFunctionInstance::__anonfc4bfef80102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.cpp, строка 58 · function

```
MenuExtension_MaterialFunctionInstance::__anonfc4bfef80102
```

Лямбда AST · строки 58–77

```
58 Захват лямбды — []
59 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialFunctionInstance::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MaterialFunctionInstance_FindParent", "Find Parent"); const TAttribute<FText> ToolTip = LOCTEXT("MaterialFunctionInstance_FindParentTooltip", "Finds the function this instance is based on in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindParent); InSection.AddMenuEntry("MaterialFunctionInstance_FindParent", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170437"></a>

## MenuExtension_MaterialFunctionInstance::__anonfc4bfef80102::__anonfc4bfef80202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.cpp, строка 60 · function

```
MenuExtension_MaterialFunctionInstance::__anonfc4bfef80102::__anonfc4bfef80202()
```

Лямбда AST · строки 60–76

```
59 Захват лямбды — []
61 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
62 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialFunctionInstance::StaticClass());
64 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
65 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MaterialFunctionInstance_FindParent", "Find Parent"); const TAttribute<FText> ToolTip = LOCTEXT("MaterialFunctionInstance_FindParentTooltip", "Finds the function this instance is based on in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindParent); InSection.AddMenuEntry("MaterialFunctionInstance_FindParent", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170438"></a>

## MenuExtension_MaterialFunctionInstance::__anonfc4bfef80102::__anonfc4bfef80202::__anonfc4bfef80302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.cpp, строка 66 · function

```
MenuExtension_MaterialFunctionInstance::__anonfc4bfef80102::__anonfc4bfef80202::__anonfc4bfef80302(FToolMenuSection& InSection)
```

Лямбда AST · строки 66–75

```
65 Захват лямбды — []
68 Объявляет — const TAttribute<FText> Label = LOCTEXT("MaterialFunctionInstance_FindParent", "Find Parent");
69 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MaterialFunctionInstance_FindParentTooltip", "Finds the function this instance is based on in the content browser.");
70 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind");
71 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindParent);
73 Вызывает InSection.AddMenuEntry("MaterialFunctionInstance_FindParent", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170439"></a>

## UAssetDefinition_MaterialFunctionInstance::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 19 · function

```
FText UAssetDefinition_MaterialFunctionInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_MaterialFunctionInstance", "Material Function Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_MaterialFunctionInstance", "Material Function Instance")
```

<a id="sym-170440"></a>

## UAssetDefinition_MaterialFunctionInstance::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialFunctionInstance::GetAssetClass() const
```

Возвращает результат UMaterialFunctionInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UMaterialFunctionInstance::StaticClass()
```

<a id="sym-170441"></a>

## UAssetDefinition_MaterialFunctionInstance::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 21 · prototype

```
UThumbnailInfo * UAssetDefinition_MaterialFunctionInstance::LoadThumbnailInfo(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170434)

<a id="sym-170442"></a>

## UAssetDefinition_MaterialFunctionInstance::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialFunctionInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170433)

<a id="sym-170443"></a>

## UAssetDefinition_MaterialFunctionLayerInstance::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 33 · function

```
FText UAssetDefinition_MaterialFunctionLayerInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayerInstance", "Material Layer Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayerInstance", "Material Layer Instance")
```

<a id="sym-170444"></a>

## UAssetDefinition_MaterialFunctionLayerInstance::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 34 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialFunctionLayerInstance::GetAssetClass() const
```

Возвращает результат UMaterialFunctionMaterialLayerInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает UMaterialFunctionMaterialLayerInstance::StaticClass()
```

<a id="sym-170445"></a>

## UAssetDefinition_MaterialFunctionLayerInstance::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialFunctionLayerInstance::GetAssetCategories() const
```

AST · строки 35–39

```
37 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Layers", "Layers"), ECategoryMenuType::Section) };
38 Возвращает Categories
```

<a id="sym-170446"></a>

## UAssetDefinition_MaterialFunctionLayerBlendInstance::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 50 · function

```
FText UAssetDefinition_MaterialFunctionLayerBlendInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayerBlendInstance", "Material Layer Blend Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialFunctionMaterialLayerBlendInstance", "Material Layer Blend Instance")
```

<a id="sym-170447"></a>

## UAssetDefinition_MaterialFunctionLayerBlendInstance::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 51 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialFunctionLayerBlendInstance::GetAssetClass() const
```

Возвращает результат UMaterialFunctionMaterialLayerBlendInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает UMaterialFunctionMaterialLayerBlendInstance::StaticClass()
```

<a id="sym-170448"></a>

## UAssetDefinition_MaterialFunctionLayerBlendInstance::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialFunctionInstance.h, строка 52 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialFunctionLayerBlendInstance::GetAssetCategories() const
```

AST · строки 52–56

```
54 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material, NSLOCTEXT("Material", "MaterialAssetSubMenu_Layers", "Layers"), ECategoryMenuType::Section) };
55 Возвращает Categories
```

<a id="sym-170449"></a>

## UAssetDefinition_MaterialInstanceConstant::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.cpp, строка 17 · function

```
EAssetCommandResult UAssetDefinition_MaterialInstanceConstant::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 17–26

```
19 Перебор — for (UMaterialInstanceConstant* MIC : OpenArgs.LoadObjects<UMaterialInstanceConstant>())
21   Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
22   Вызывает MaterialEditorModule->CreateMaterialInstanceEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, MIC)
25 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170450"></a>

## UAssetDefinition_MaterialInstanceConstant::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.cpp, строка 28 · function

```
EAssetCommandResult UAssetDefinition_MaterialInstanceConstant::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 28–41

```
30 Объявляет — UMaterialInstance* OldMaterialInstance = Cast<UMaterialInstance>(DiffArgs.OldAsset);
31 Объявляет — UMaterialInstance* NewMaterialInstance = Cast<UMaterialInstance>(DiffArgs.NewAsset);
33 Если (OldMaterialInstance && NewMaterialInstance)
35   Вызывает SMaterialDiff::CreateDiffWindow(OldMaterialInstance, NewMaterialInstance, DiffArgs.OldRevision, DiffArgs.NewRevision, GetAssetClass().Get())
37   Возвращает EAssetCommandResult::Handled
40 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-170451"></a>

## __anon3aa5dabc0111::ExecuteFindParent

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.cpp, строка 48 · function

```
void __anon3aa5dabc0111::ExecuteFindParent(const FToolMenuContext & MenuContext)
```

AST · строки 48–66

```
50 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
52 Объявляет — TArray<UObject*> ObjectsToSyncTo;
53 Перебор — for (UMaterialInstanceConstant* MIC : CBContext->LoadSelectedObjects<UMaterialInstanceConstant>())
55   Если ( MIC->Parent )
57     Вызывает ObjectsToSyncTo.AddUnique( MIC->Parent )
62 Если ( ObjectsToSyncTo.Num() > 0 )
64   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSyncTo)
```

<a id="sym-170452"></a>

## __anon3aa5dabc0111::__anon3aa5dabc0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.cpp, строка 68 · function

```
__anon3aa5dabc0111::__anon3aa5dabc0202
```

Лямбда AST · строки 68–87

```
68 Захват лямбды — []
69 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialInstanceConstant::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MaterialInstanceConstant_FindParent", "Find Parent"); const TAttribute<FText> ToolTip = LOCTEXT("MaterialInstanceConstant_FindParentTooltip", "Finds the material this instance is based on in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindParent); InSection.AddMenuEntry("MaterialInstanceConstant_FindParent", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170453"></a>

## __anon3aa5dabc0111::__anon3aa5dabc0202::__anon3aa5dabc0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.cpp, строка 70 · function

```
__anon3aa5dabc0111::__anon3aa5dabc0202::__anon3aa5dabc0302()
```

Лямбда AST · строки 70–86

```
69 Захват лямбды — []
71 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
72 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialInstanceConstant::StaticClass());
74 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
75 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MaterialInstanceConstant_FindParent", "Find Parent"); const TAttribute<FText> ToolTip = LOCTEXT("MaterialInstanceConstant_FindParentTooltip", "Finds the material this instance is based on in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindParent); InSection.AddMenuEntry("MaterialInstanceConstant_FindParent", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170454"></a>

## __anon3aa5dabc0111::__anon3aa5dabc0202::__anon3aa5dabc0302::__anon3aa5dabc0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.cpp, строка 76 · function

```
__anon3aa5dabc0111::__anon3aa5dabc0202::__anon3aa5dabc0302::__anon3aa5dabc0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 76–85

```
75 Захват лямбды — []
78 Объявляет — const TAttribute<FText> Label = LOCTEXT("MaterialInstanceConstant_FindParent", "Find Parent");
79 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MaterialInstanceConstant_FindParentTooltip", "Finds the material this instance is based on in the content browser.");
80 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.GenericFind");
81 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindParent);
83 Вызывает InSection.AddMenuEntry("MaterialInstanceConstant_FindParent", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170455"></a>

## UAssetDefinition_MaterialInstanceConstant::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 22 · function

```
FText UAssetDefinition_MaterialInstanceConstant::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialInstanceConstant", "Material Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialInstanceConstant", "Material Instance")
```

<a id="sym-170456"></a>

## UAssetDefinition_MaterialInstanceConstant::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 23 · function

```
FLinearColor UAssetDefinition_MaterialInstanceConstant::GetAssetColor() const
```

AST · строки 23–23

```
23 Возвращает FLinearColor(FColor(0,128,0))
```

<a id="sym-170457"></a>

## UAssetDefinition_MaterialInstanceConstant::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialInstanceConstant::GetAssetClass() const
```

Возвращает результат UMaterialInstanceConstant::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает UMaterialInstanceConstant::StaticClass()
```

<a id="sym-170458"></a>

## UAssetDefinition_MaterialInstanceConstant::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialInstanceConstant::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material), FAssetCategoryPath(EAssetCategoryPaths::Basic) };
28 Возвращает Categories
```

<a id="sym-170459"></a>

## UAssetDefinition_MaterialInstanceConstant::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialInstanceConstant::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170449)

<a id="sym-170460"></a>

## UAssetDefinition_MaterialInstanceConstant::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialInstanceConstant::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170450)

<a id="sym-170461"></a>

## UAssetDefinition_MaterialInstanceConstant::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceConstant.h, строка 32 · function

```
bool UAssetDefinition_MaterialInstanceConstant::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-170462"></a>

## UAssetDefinition_MaterialInstanceDynamic::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceDynamic.cpp, строка 10 · function

```
EAssetCommandResult UAssetDefinition_MaterialInstanceDynamic::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 10–19

```
12 Объявляет — TSharedRef<FSimpleAssetEditor> Editor = FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, OpenArgs.LoadObjects<UObject>());
13 Вызывает Editor->SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([]() -> bool { return true; }))
18 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170463"></a>

## UAssetDefinition_MaterialInstanceDynamic::OpenAssets::__anona4f838570102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceDynamic.cpp, строка 14 · function

```
bool UAssetDefinition_MaterialInstanceDynamic::OpenAssets::__anona4f838570102()
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — []
15 Возвращает true
```

<a id="sym-170464"></a>

## UAssetDefinition_MaterialInstanceDynamic::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceDynamic.h, строка 22 · function

```
FText UAssetDefinition_MaterialInstanceDynamic::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialInstanceDynamic", "Material Instance Dynamic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialInstanceDynamic", "Material Instance Dynamic")
```

<a id="sym-170465"></a>

## UAssetDefinition_MaterialInstanceDynamic::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceDynamic.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialInstanceDynamic::GetAssetClass() const
```

Возвращает результат UMaterialInstanceDynamic::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает UMaterialInstanceDynamic::StaticClass()
```

<a id="sym-170466"></a>

## UAssetDefinition_MaterialInstanceDynamic::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInstanceDynamic.h, строка 24 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialInstanceDynamic::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170462)

<a id="sym-170467"></a>

## UAssetDefinition_MaterialInterface::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.cpp, строка 20 · function

```
UThumbnailInfo * UAssetDefinition_MaterialInterface::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 20–36

```
22 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(InAsset.GetAsset()))
24   Если (USceneThumbnailInfoWithPrimitive* ThumbnailInfo = UE::Editor::FindOrCreateThumbnailInfo<USceneThumbnailInfoWithPrimitive>(MaterialInterface))
26     Если (MaterialInterface->GetUsageByFlag(MATUSAGE_ParticleSprites))
28       Записывает в ThumbnailInfo->DefaultPrimitiveType значение TPT_Plane
31     Возвращает ThumbnailInfo
35 Возвращает nullptr
```

<a id="sym-170468"></a>

## MenuExtension_MaterialInterface::ExecuteNewMIC

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.cpp, строка 43 · function

```
void MenuExtension_MaterialInterface::ExecuteNewMIC(const FToolMenuContext & MenuContext)
```

AST · строки 43–55

```
45 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
47 Вызывает IAssetTools::Get().CreateAssetsFrom<UMaterialInterface>( CBContext->LoadSelectedObjects<UMaterialInterface>(), UMaterialInstanceConstant::StaticClass(), TEXT("_Inst"), [](UMaterialInterface* SourceObject) { UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>(); Factory->InitialParent = SourceObject; return Factory; } )
```

<a id="sym-170469"></a>

## MenuExtension_MaterialInterface::ExecuteNewMIC::__anon4585126e0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.cpp, строка 49 · function

```
MenuExtension_MaterialInterface::ExecuteNewMIC::__anon4585126e0102(UMaterialInterface* SourceObject)
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — []
50 Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
51 Записывает в Factory->InitialParent значение SourceObject
52 Возвращает Factory
```

<a id="sym-170470"></a>

## MenuExtension_MaterialInterface::__anon4585126e0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.cpp, строка 57 · function

```
MenuExtension_MaterialInterface::__anon4585126e0202
```

Лямбда AST · строки 57–76

```
57 Захват лямбды — []
58 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialInterface::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("Material_NewMIC", "Create Material Instance"); const TAttribute<FText> ToolTip = LOCTEXT("Material_NewMICTooltip", "Creates a parameterized material using this material as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMIC); InSection.AddMenuEntry("Material_NewMIC", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170471"></a>

## MenuExtension_MaterialInterface::__anon4585126e0202::__anon4585126e0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.cpp, строка 59 · function

```
MenuExtension_MaterialInterface::__anon4585126e0202::__anon4585126e0302()
```

Лямбда AST · строки 59–75

```
58 Захват лямбды — []
60 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
61 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMaterialInterface::StaticClass());
63 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
64 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("Material_NewMIC", "Create Material Instance"); const TAttribute<FText> ToolTip = LOCTEXT("Material_NewMICTooltip", "Creates a parameterized material using this material as a base."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMIC); InSection.AddMenuEntry("Material_NewMIC", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170472"></a>

## MenuExtension_MaterialInterface::__anon4585126e0202::__anon4585126e0302::__anon4585126e0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.cpp, строка 65 · function

```
MenuExtension_MaterialInterface::__anon4585126e0202::__anon4585126e0302::__anon4585126e0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 65–74

```
64 Захват лямбды — []
67 Объявляет — const TAttribute<FText> Label = LOCTEXT("Material_NewMIC", "Create Material Instance");
68 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Material_NewMICTooltip", "Creates a parameterized material using this material as a base.");
69 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MaterialInstanceActor");
70 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewMIC);
72 Вызывает InSection.AddMenuEntry("Material_NewMIC", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170473"></a>

## UAssetDefinition_MaterialInterface::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.h, строка 17 · function

```
FText UAssetDefinition_MaterialInterface::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialInterface", "Material Interface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialInterface", "Material Interface")
```

<a id="sym-170474"></a>

## UAssetDefinition_MaterialInterface::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.h, строка 18 · function

```
FLinearColor UAssetDefinition_MaterialInterface::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(64,192,64))
```

<a id="sym-170475"></a>

## UAssetDefinition_MaterialInterface::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialInterface::GetAssetClass() const
```

Возвращает результат UMaterialInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UMaterialInterface::StaticClass()
```

<a id="sym-170476"></a>

## UAssetDefinition_MaterialInterface::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialInterface::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Material / NSLOCTEXT("Material", "MaterialAssetSubMenu_Advanced", "Advanced") };
23 Возвращает Categories
```

<a id="sym-170477"></a>

## UAssetDefinition_MaterialInterface::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialInterface.h, строка 25 · prototype

```
UThumbnailInfo * UAssetDefinition_MaterialInterface::LoadThumbnailInfo(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170467)

<a id="sym-170478"></a>

## UAssetDefinition_MaterialParameterCollection::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialParameterCollection.h, строка 17 · function

```
FText UAssetDefinition_MaterialParameterCollection::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MaterialParameterCollection", "Material Parameter Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MaterialParameterCollection", "Material Parameter Collection")
```

<a id="sym-170479"></a>

## UAssetDefinition_MaterialParameterCollection::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialParameterCollection.h, строка 18 · function

```
FLinearColor UAssetDefinition_MaterialParameterCollection::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(0, 192, 0))
```

<a id="sym-170480"></a>

## UAssetDefinition_MaterialParameterCollection::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialParameterCollection.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialParameterCollection::GetAssetClass() const
```

Возвращает результат UMaterialParameterCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UMaterialParameterCollection::StaticClass()
```

<a id="sym-170481"></a>

## UAssetDefinition_MaterialParameterCollection::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Material/AssetDefinition_MaterialParameterCollection.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialParameterCollection::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Material) };
23 Возвращает Categories
```

<a id="sym-170482"></a>

## UAssetDefinition_Blueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 31 · function

```
FText UAssetDefinition_Blueprint::GetAssetDisplayName(const FAssetData & AssetData) const
```

AST · строки 31–51

```
33 Объявляет — FString OutBlueprintType;
34 Если (AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintType), OutBlueprintType))
36   Если (OutBlueprintType == TEXT("BPTYPE_Interface"))
38     Возвращает LOCTEXT("AssetTypeActions_BlueprintInterface", "Blueprint Interface")
40   Иначе
40     Если (OutBlueprintType == TEXT("BPTYPE_MacroLibrary"))
42       Возвращает LOCTEXT("AssetTypeActions_BlueprintMacroLibrary", "Blueprint Macro Library")
44     Иначе
44       Если (OutBlueprintType == TEXT("BPTYPE_FunctionLibrary"))
46         Возвращает LOCTEXT("AssetTypeActions_BlueprintFunctionLibrary", "Blueprint Function Library")
50 Возвращает Super::GetAssetDisplayName(AssetData)
```

<a id="sym-170483"></a>

## UAssetDefinition_Blueprint::GetAssetDescription

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 53 · function

```
FText UAssetDefinition_Blueprint::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 53–63

```
55 Объявляет — FString Description = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintDescription));
56 Если (!Description.IsEmpty())
58   Вызывает Description.ReplaceInline(TEXT("\\n"), TEXT("\n"))
59   Возвращает FText::FromString(MoveTemp(Description))
62 Возвращает FText::GetEmpty()
```

<a id="sym-170484"></a>

## UAssetDefinition_Blueprint::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 65 · function

```
EAssetCommandResult UAssetDefinition_Blueprint::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

AST · строки 65–85

```
67 Объявляет — UBlueprint* AsBlueprint = CastChecked<UBlueprint>(MergeArgs.LocalAsset);
69 Если (FBlueprintEditorUtils::IsDataOnlyBlueprint(AsBlueprint))
71   Возвращает MergeUtils::Merge(MergeArgs)
75 Объявляет — bool Success = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AsBlueprint);
76 Если (Success)
78   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
80   Объявляет — FBlueprintEditor* BlueprintEditor = static_cast<FBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AsBlueprint, false));
81   Вызывает BlueprintEditor->CreateMergeToolTab()
84 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170485"></a>

## UAssetDefinition_Blueprint::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 87 · function

```
EAssetCommandResult UAssetDefinition_Blueprint::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

AST · строки 87–135

```
89 Объявляет — UBlueprint* LocalBlueprint = Cast<UBlueprint>(MergeArgs.LocalAsset);
90 Если (!ensureMsgf(LocalBlueprint, TEXT("Merge LocalAsset is not a Blueprint")))
92   Возвращает Super::Merge(MergeArgs)
95 Объявляет — const UBlueprint* RemoteBlueprint = Cast<UBlueprint>(MergeArgs.RemoteAsset);
96 Если (!ensureMsgf(RemoteBlueprint, TEXT("Merge RemoteAsset is not a Blueprint")))
98   Возвращает Super::Merge(MergeArgs)
101 Объявляет — const UBlueprint* BaseBlueprint = Cast<UBlueprint>(MergeArgs.BaseAsset);
102 Если (!ensureMsgf(BaseBlueprint, TEXT("Merge BaseAsset is not a Blueprint")))
104   Возвращает Super::Merge(MergeArgs)
107 Если ( // all assets are data only FBlueprintEditorUtils::IsDataOnlyBlueprint(LocalBlueprint) && FBlueprintEditorUtils::IsDataOnlyBlueprint(RemoteBlueprint) && FBlueprintEditorUtils::IsDataOnlyBlueprint(BaseBlueprint) )
113   Возвращает MergeUtils::Merge(MergeArgs)
115 Вызывает check(MergeArgs.LocalAsset->GetClass() == MergeArgs.BaseAsset->GetClass())
116 Вызывает check(MergeArgs.LocalAsset->GetClass() == MergeArgs.RemoteAsset->GetClass())
118 Если (GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LocalBlueprint))
120   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
122   Объявляет — FBlueprintEditor* BlueprintEditor = static_cast<FBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LocalBlueprint, /*bFocusIfOpen =*/false));
123   Вызывает BlueprintEditor->CreateMergeToolTab(Cast<UBlueprint>(MergeArgs.BaseAsset), Cast<UBlueprint>(MergeArgs.RemoteAsset), FOnMergeResolved::CreateLambda([ResolutionCallback = MergeArgs.ResolutionCallback](UPackage* MergedPackage, EMergeResult::Type Result) { FAssetMergeResults Results; Results.MergedPackage = MergedPackage; Results.Result = static_cast<EAssetMergeResult>(Result); ResolutionCallback.Execute(Results); }) )
134 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170486"></a>

## UAssetDefinition_Blueprint::Merge::__anon562412c90102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 125 · function

```
UAssetDefinition_Blueprint::Merge::__anon562412c90102(UPackage* MergedPackage, EMergeResult::Type Result)
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [ResolutionCallback = MergeArgs.ResolutionCallback]
126 Объявляет — FAssetMergeResults Results;
127 Записывает в Results.MergedPackage значение MergedPackage
128 Записывает в Results.Result значение static_cast<EAssetMergeResult>(Result)
129 Вызывает ResolutionCallback.Execute(Results)
```

<a id="sym-170487"></a>

## UAssetDefinition_Blueprint::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 137 · function

```
EAssetCommandResult UAssetDefinition_Blueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 137–149

```
139 Объявляет — const UBlueprint* OldBlueprint = Cast<UBlueprint>(DiffArgs.OldAsset);
140 Объявляет — const UBlueprint* NewBlueprint = Cast<UBlueprint>(DiffArgs.NewAsset);
142 Если (NewBlueprint == nullptr && OldBlueprint == nullptr)
144   Возвращает EAssetCommandResult::Unhandled
147 Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, DiffArgs.OldRevision, DiffArgs.NewRevision, UBlueprint::StaticClass())
148 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170488"></a>

## UAssetDefinition_Blueprint::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 151 · function

```
UThumbnailInfo * UAssetDefinition_Blueprint::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 151–154

```
153 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-170489"></a>

## UAssetDefinition_Blueprint::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 156 · function

```
EAssetCommandResult UAssetDefinition_Blueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 156–184

```
158 Объявляет — TArray<FAssetData> OutAssetsThatFailedToLoad;
159 Перебор — for (UBlueprint* Blueprint : OpenArgs.LoadObjects<UBlueprint>({}, &OutAssetsThatFailedToLoad))
161   Объявляет — bool bLetOpen = true;
162   Если (!Blueprint->SkeletonGeneratedClass || !Blueprint->GeneratedClass)
164     Записывает в bLetOpen значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("FailedToLoadBlueprintWithContinue", "Blueprint could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed! Do you want to continue (it can crash the editor)?"))
166   Если (bLetOpen)
168     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
169     Объявляет — TSharedRef< IBlueprintEditor > NewKismetEditor = BlueprintEditorModule.CreateBlueprintEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Blueprint, FBlueprintEditorUtils::ShouldOpenWithDataOnlyEditor(Blueprint));
173 Перебор — for (const FAssetData& UnableToLoadAsset : OutAssetsThatFailedToLoad)
175   Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("FailedToLoadBlueprint", "Blueprint '{0}' could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed!"), FText::FromName(UnableToLoadAsset.PackagePath) ) )
183 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170490"></a>

## UAssetDefinition_Blueprint::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 186 · function

```
TWeakPtr<IClassTypeActions> UAssetDefinition_Blueprint::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 186–210

```
189 Объявляет — UClass* ParentClass = nullptr;
190 Объявляет — FString ParentClassName;
191 Если (!AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
193   Вызывает AssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
196 Если (!ParentClassName.IsEmpty())
198   Объявляет — UObject* Outer = nullptr;
199   Вызывает ResolveName(Outer, ParentClassName, false, false)
200   Записывает в ParentClass значение FindObject<UClass>(Outer, *ParentClassName)
203 Если (ParentClass)
205   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
206   Возвращает AssetToolsModule.Get().GetClassTypeActionsForClass(ParentClass)
209 Возвращает nullptr
```

<a id="sym-170491"></a>

## UAssetDefinition_Blueprint::GetFactoryForBlueprintType

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 212 · function

```
UFactory * UAssetDefinition_Blueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 212–217

```
214 Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
215 Записывает в BlueprintFactory->ParentClass значение InBlueprint->GeneratedClass
216 Возвращает BlueprintFactory
```

<a id="sym-170492"></a>

## MenuExtension_Blueprint::CanExecuteNewDerivedBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 224 · function

```
bool MenuExtension_Blueprint::CanExecuteNewDerivedBlueprint(const FToolMenuContext & MenuContext,const FAssetData * SelectedBlueprintPtr)
```

AST · строки 224–237

```
226 Объявляет — const uint32 BPFlags = SelectedBlueprintPtr->GetTagValueRef<uint32>(FBlueprintTags::ClassFlags);
227 Если ((BPFlags & (CLASS_Deprecated)) != 0)
229   Возвращает false
233 Объявляет — const FString& BPTypeStringView = SelectedBlueprintPtr->GetTagValueRef<FString>(FBlueprintTags::BlueprintType);
234 Объявляет — const bool bIsFuncLib = (BPTypeStringView == TEXT("BPTYPE_FunctionLibrary"));
236 Возвращает !bIsFuncLib
```

<a id="sym-170493"></a>

## MenuExtension_Blueprint::ExecuteNewDerivedBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 239 · function

```
void MenuExtension_Blueprint::ExecuteNewDerivedBlueprint(const FToolMenuContext & MenuContext,const FAssetData * SelectedBlueprintPtr)
```

AST · строки 239–266

```
241 Если (UBlueprint* ParentBlueprint = Cast<UBlueprint>(SelectedBlueprintPtr->GetAsset()))
243   Объявляет — UClass* TargetParentClass = ParentBlueprint->GeneratedClass;
245   Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetParentClass))
247     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("InvalidClassToMakeBlueprintFrom", "Invalid class with which to make a Blueprint."))
248     Завершает вызов без значения
251   Объявляет — FString Name;
252   Объявляет — FString PackageName;
253   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
254   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(ParentBlueprint->GetOutermost()->GetName(), TEXT("_Child"), PackageName, Name)
255   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
257   Объявляет — const UAssetDefinition_Blueprint* BlueprintAssetDefinition = Cast<UAssetDefinition_Blueprint>(UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(ParentBlueprint->GetClass()));
258   Если (BlueprintAssetDefinition)
260     Объявляет — UFactory* Factory = BlueprintAssetDefinition->GetFactoryForBlueprintType(ParentBlueprint);
262     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
263     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, PackagePath, ParentBlueprint->GetClass(), Factory)
```

<a id="sym-170494"></a>

## MenuExtension_Blueprint::ExecuteEditDefaults

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 268 · function

```
void MenuExtension_Blueprint::ExecuteEditDefaults(const FToolMenuContext & MenuContext,TArray<FAssetData> BlueprintAssets)
```

AST · строки 268–301

```
270 Объявляет — TArray<UBlueprint*> Blueprints;
272 Объявляет — FMessageLog EditorErrors("EditorErrors");
273 Вызывает EditorErrors.NewPage(LOCTEXT("ExecuteEditDefaultsNewLogPage", "Loading Blueprints"))
275 Перебор — for (const FAssetData& BlueprintAsset : BlueprintAssets)
277   Если (UBlueprint* Object = Cast<UBlueprint>(BlueprintAsset.GetAsset()))
280     Если ( Object->SkeletonGeneratedClass && Object->GeneratedClass )
282       Вызывает Blueprints.Add(Object)
284     Иначе
286       Объявляет — FFormatNamedArguments Arguments;
287       Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(Object->GetName()))
288       Вызывает EditorErrors.Error(FText::Format(LOCTEXT("LoadBlueprint_FailedLog", "{ObjectName} could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed!"), Arguments ) )
293 Если ( Blueprints.Num() > 0 )
295   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
296   Объявляет — TSharedRef< IBlueprintEditor > NewBlueprintEditor = BlueprintEditorModule.CreateBlueprintEditor( EToolkitMode::Standalone, TSharedPtr<IToolkitHost>(), Blueprints );
300 Вызывает EditorErrors.Notify(LOCTEXT("OpenDefaults_Failed", "Opening Class Defaults Failed!"))
```

<a id="sym-170495"></a>

## MenuExtension_Blueprint::__anon562412c90202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 303 · function

```
MenuExtension_Blueprint::__anon562412c90202
```

Лямбда AST · строки 303–369

```
303 Захват лямбды — []
304 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UBlueprint::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // TODO NDarnell re: EIncludeSubclasses::No, Temporary - Need to ensure we don't have duplicates for now, because no all subclasses of blueprint are of this class yet. if (const FAssetData* SelectedBlueprintPtr = Context->GetSingleSelectedAssetOfType(UBlueprint::StaticClass(), EIncludeSubclasses::No)) { const TAttribute<FText> Label = LOCTEXT("Blueprint_NewDerivedBlueprint", "Create Child Blueprint Class"); const TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([SelectedBlueprintPtr]() { const uint32 BPFlags = SelectedBlueprintPtr->GetTagValueRef<uint32>(FBlueprintTags::ClassFlags); const FString BPTypeStringView = SelectedBlueprintPtr->GetTagValueRef<FString>(FBlueprintTags::BlueprintType); const bool bIsFuncLib = (BPTypeStringView == TEXT("BPTYPE_FunctionLibrary")); if ((BPFlags & (CLASS_Deprecated)) != 0) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!"); } else if (bIsFuncLib) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!"); } else { return LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily."); } }); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"); FToolUIAction DeriveNewBlueprint; DeriveNewBlueprint.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewDerivedBlueprint, SelectedBlueprintPtr); DeriveNewBlueprint.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteNewDerivedBlueprint, SelectedBlueprintPtr); InSection.AddMenuEntry("CreateChildBlueprintClass", Label, ToolTip, Icon, DeriveNewBlueprint); } TArray<FAssetData> SelectedBlueprints = Context->GetSelectedAssetsOfType(UBlueprint::StaticClass(), EIncludeSubclasses::No); if (SelectedBlueprints.Num() > 1) { TArray<UClass*> SelectedBlueprintParentClasses; Algo::Transform(SelectedBlueprints, SelectedBlueprintParentClasses, [](const FAssetData& BlueprintAsset){ return UBlueprint::GetBlueprintParentClassFromAssetTags(BlueprintAsset); }); // Ensure that all the selected blueprints are actors const bool bAreAllSelectedBlueprintsActors = Algo::AllOf(SelectedBlueprintParentClasses, [](UClass* ParentClass){ return ParentClass && ParentClass->IsChildOf(AActor::StaticClass()); }); if (bAreAllSelectedBlueprintsActors) { const TAttribute<FText> Label = LOCTEXT("Blueprint_EditDefaults", "Edit Shared Defaults"); const TAttribute<FText> ToolTip = LOCTEXT("Blueprint_EditDefaultsTooltip", "Edit the shared default properties of the selected actor blueprints."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.BlueprintDefaults"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditDefaults, MoveTemp(SelectedBlueprints)); InSection.AddMenuEntry("Blueprint_EditDefaults", Label, ToolTip, Icon, UIAction); } } } })); }))
```

<a id="sym-170496"></a>

## MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 305 · function

```
MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302()
```

Лямбда AST · строки 305–368

```
304 Захват лямбды — []
306 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
307 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UBlueprint::StaticClass());
309 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
310 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // TODO NDarnell re: EIncludeSubclasses::No, Temporary - Need to ensure we don't have duplicates for now, because no all subclasses of blueprint are of this class yet. if (const FAssetData* SelectedBlueprintPtr = Context->GetSingleSelectedAssetOfType(UBlueprint::StaticClass(), EIncludeSubclasses::No)) { const TAttribute<FText> Label = LOCTEXT("Blueprint_NewDerivedBlueprint", "Create Child Blueprint Class"); const TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([SelectedBlueprintPtr]() { const uint32 BPFlags = SelectedBlueprintPtr->GetTagValueRef<uint32>(FBlueprintTags::ClassFlags); const FString BPTypeStringView = SelectedBlueprintPtr->GetTagValueRef<FString>(FBlueprintTags::BlueprintType); const bool bIsFuncLib = (BPTypeStringView == TEXT("BPTYPE_FunctionLibrary")); if ((BPFlags & (CLASS_Deprecated)) != 0) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!"); } else if (bIsFuncLib) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!"); } else { return LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily."); } }); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"); FToolUIAction DeriveNewBlueprint; DeriveNewBlueprint.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewDerivedBlueprint, SelectedBlueprintPtr); DeriveNewBlueprint.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteNewDerivedBlueprint, SelectedBlueprintPtr); InSection.AddMenuEntry("CreateChildBlueprintClass", Label, ToolTip, Icon, DeriveNewBlueprint); } TArray<FAssetData> SelectedBlueprints = Context->GetSelectedAssetsOfType(UBlueprint::StaticClass(), EIncludeSubclasses::No); if (SelectedBlueprints.Num() > 1) { TArray<UClass*> SelectedBlueprintParentClasses; Algo::Transform(SelectedBlueprints, SelectedBlueprintParentClasses, [](const FAssetData& BlueprintAsset){ return UBlueprint::GetBlueprintParentClassFromAssetTags(BlueprintAsset); }); // Ensure that all the selected blueprints are actors const bool bAreAllSelectedBlueprintsActors = Algo::AllOf(SelectedBlueprintParentClasses, [](UClass* ParentClass){ return ParentClass && ParentClass->IsChildOf(AActor::StaticClass()); }); if (bAreAllSelectedBlueprintsActors) { const TAttribute<FText> Label = LOCTEXT("Blueprint_EditDefaults", "Edit Shared Defaults"); const TAttribute<FText> ToolTip = LOCTEXT("Blueprint_EditDefaultsTooltip", "Edit the shared default properties of the selected actor blueprints."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.BlueprintDefaults"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditDefaults, MoveTemp(SelectedBlueprints)); InSection.AddMenuEntry("Blueprint_EditDefaults", Label, ToolTip, Icon, UIAction); } } } }))
```

<a id="sym-170497"></a>

## MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 311 · function

```
MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402(FToolMenuSection& InSection)
```

Лямбда AST · строки 311–367

```
310 Захват лямбды — []
312 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
315   Если (const FAssetData* SelectedBlueprintPtr = Context->GetSingleSelectedAssetOfType(UBlueprint::StaticClass(), EIncludeSubclasses::No))
317     Объявляет — const TAttribute<FText> Label = LOCTEXT("Blueprint_NewDerivedBlueprint", "Create Child Blueprint Class");
318     Объявляет — const TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([SelectedBlueprintPtr]() { const uint32 BPFlags = SelectedBlueprintPtr->GetTagValueRef<uint32>(FBlueprintTags::ClassFlags); const FString BPTypeStringView = SelectedBlueprintPtr->GetTagValueRef<FString>(FBlueprintTags::BlueprintType); const bool bIsFuncLib = (BPTypeStringView == TEXT("BPTYPE_FunctionLibrary")); if ((BPFlags & (CLASS_Deprecated)) != 0) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!"); } else if (bIsFuncLib) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!"); } else { return LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily."); } });
339     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint");
341     Объявляет — FToolUIAction DeriveNewBlueprint;
342     Записывает в DeriveNewBlueprint.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewDerivedBlueprint, SelectedBlueprintPtr)
343     Записывает в DeriveNewBlueprint.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteNewDerivedBlueprint, SelectedBlueprintPtr)
344     Вызывает InSection.AddMenuEntry("CreateChildBlueprintClass", Label, ToolTip, Icon, DeriveNewBlueprint)
347   Объявляет — TArray<FAssetData> SelectedBlueprints = Context->GetSelectedAssetsOfType(UBlueprint::StaticClass(), EIncludeSubclasses::No);
348   Если (SelectedBlueprints.Num() > 1)
350     Объявляет — TArray<UClass*> SelectedBlueprintParentClasses;
351     Вызывает Algo::Transform(SelectedBlueprints, SelectedBlueprintParentClasses, [](const FAssetData& BlueprintAsset){ return UBlueprint::GetBlueprintParentClassFromAssetTags(BlueprintAsset); })
354     Объявляет — const bool bAreAllSelectedBlueprintsActors = Algo::AllOf(SelectedBlueprintParentClasses, [](UClass* ParentClass){ return ParentClass && ParentClass->IsChildOf(AActor::StaticClass()); });
357     Если (bAreAllSelectedBlueprintsActors)
359       Объявляет — const TAttribute<FText> Label = LOCTEXT("Blueprint_EditDefaults", "Edit Shared Defaults");
360       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Blueprint_EditDefaultsTooltip", "Edit the shared default properties of the selected actor blueprints.");
361       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.BlueprintDefaults");
362       Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditDefaults, MoveTemp(SelectedBlueprints));
363       Вызывает InSection.AddMenuEntry("Blueprint_EditDefaults", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170498"></a>

## MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402::__anon562412c90502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 319 · function

```
MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402::__anon562412c90502()
```

Лямбда AST · строки 319–338

```
318 Захват лямбды — [SelectedBlueprintPtr]
320 Объявляет — const uint32 BPFlags = SelectedBlueprintPtr->GetTagValueRef<uint32>(FBlueprintTags::ClassFlags);
322 Объявляет — const FString BPTypeStringView = SelectedBlueprintPtr->GetTagValueRef<FString>(FBlueprintTags::BlueprintType);
323 Объявляет — const bool bIsFuncLib = (BPTypeStringView == TEXT("BPTYPE_FunctionLibrary"));
325 Если ((BPFlags & (CLASS_Deprecated)) != 0)
327   Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!")
329 Иначе
329   Если (bIsFuncLib)
331     Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!")
333   Иначе
335     Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily.")
```

<a id="sym-170499"></a>

## MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402::__anon562412c90602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 351 · function

```
MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402::__anon562412c90602(const FAssetData& BlueprintAsset)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — []
351 Возвращает UBlueprint::GetBlueprintParentClassFromAssetTags(BlueprintAsset)
```

<a id="sym-170500"></a>

## MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402::__anon562412c90702

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Blueprint.cpp, строка 355 · function

```
MenuExtension_Blueprint::__anon562412c90202::__anon562412c90302::__anon562412c90402::__anon562412c90702(UClass* ParentClass)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — []
355 Возвращает ParentClass && ParentClass->IsChildOf(AActor::StaticClass())
```

<a id="sym-170501"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 23 · function

```
TWeakPtr<IClassTypeActions> UAssetDefinition_BlueprintGeneratedClass::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 23–44

```
27 Объявляет — UClass* ParentClass = nullptr;
28 Объявляет — FString ParentClassName;
29 Если (!AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
31   Вызывает AssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
33 Если (!ParentClassName.IsEmpty())
35   Записывает в ParentClass значение UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(ParentClassName))
38 Если (ParentClass)
40   Возвращает IAssetTools::Get().GetClassTypeActionsForClass(ParentClass)
43 Возвращает nullptr
```

<a id="sym-170502"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetNewDerivedBlueprintClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 46 · function

```
UClass * UAssetDefinition_BlueprintGeneratedClass::GetNewDerivedBlueprintClass() const
```

Возвращает результат UBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает UBlueprint::StaticClass()
```

<a id="sym-170503"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetFactoryForNewDerivedBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 51 · function

```
UFactory * UAssetDefinition_BlueprintGeneratedClass::GetFactoryForNewDerivedBlueprint(UBlueprintGeneratedClass * GeneratedClass) const
```

AST · строки 51–56

```
53 Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
54 Записывает в BlueprintFactory->ParentClass значение GeneratedClass
55 Возвращает BlueprintFactory
```

<a id="sym-170504"></a>

## MenuExtension_BlueprintGeneratedClass::CanExecuteNewDerivedBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 63 · function

```
bool MenuExtension_BlueprintGeneratedClass::CanExecuteNewDerivedBlueprint(const FToolMenuContext & MenuContext,FAssetData GeneratedClassAsset)
```

AST · строки 63–72

```
65 Объявляет — const uint32 BPFlags = GeneratedClassAsset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags);
66 Если ((BPFlags & (CLASS_Deprecated)) == 0)
68   Возвращает true
71 Возвращает false
```

<a id="sym-170505"></a>

## MenuExtension_BlueprintGeneratedClass::ExecuteNewDerivedBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 74 · function

```
void MenuExtension_BlueprintGeneratedClass::ExecuteNewDerivedBlueprint(const FToolMenuContext & MenuContext,FAssetData GeneratedClassAsset)
```

AST · строки 74–99

```
76 Если (UBlueprintGeneratedClass* TargetParentClass = Cast<UBlueprintGeneratedClass>(GeneratedClassAsset.GetAsset()))
78   Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetParentClass))
80     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("InvalidClassToMakeBlueprintFrom", "Invalid class with which to make a Blueprint."))
81     Завершает вызов без значения
84   Объявляет — FString Name;
85   Объявляет — FString PackageName;
86   Вызывает IAssetTools::Get().CreateUniqueAssetName(TargetParentClass->GetOutermost()->GetName(), TEXT("_Child"), PackageName, Name)
87   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
89   Объявляет — const UAssetDefinition_BlueprintGeneratedClass* BPGC_AssetDefinition = Cast<UAssetDefinition_BlueprintGeneratedClass>(UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(TargetParentClass->GetClass()));
90   Если (BPGC_AssetDefinition)
92     Объявляет — UFactory* AssetFactory = BPGC_AssetDefinition->GetFactoryForNewDerivedBlueprint(TargetParentClass);
93     Объявляет — UClass* AssetClass = BPGC_AssetDefinition->GetNewDerivedBlueprintClass();
95     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
96     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, PackagePath, AssetClass, AssetFactory)
```

<a id="sym-170506"></a>

## MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 101 · function

```
MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102
```

Лямбда AST · строки 101–150

```
101 Захват лямбды — []
102 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UBlueprintGeneratedClass::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (const FAssetData* SelectedBPGCPtr = CBContext->GetSingleSelectedAssetOfType(UBlueprintGeneratedClass::StaticClass())) { const UAssetDefinition_BlueprintGeneratedClass* BPGC_AssetDefinition = Cast<UAssetDefinition_BlueprintGeneratedClass>(UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(SelectedBPGCPtr->GetClass())); if (BPGC_AssetDefinition && BPGC_AssetDefinition->GetNewDerivedBlueprintClass() != nullptr) { FAssetData GeneratedClassAsset = *SelectedBPGCPtr; const TAttribute<FText> Label = LOCTEXT("BlueprintGeneratedClass_NewDerivedBlueprint", "Create Child Blueprint Class"); const TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([GeneratedClassAsset]() { const uint32 BPFlags = GeneratedClassAsset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags); const EBlueprintType BPType = static_cast<EBlueprintType>(GeneratedClassAsset.GetTagValueRef<int32>(FBlueprintTags::BlueprintType)); if ((BPFlags & (CLASS_Deprecated)) != 0) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!"); } else if (BPType == BPTYPE_FunctionLibrary) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!"); } else { return LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily."); } }); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewDerivedBlueprint, GeneratedClassAsset); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteNewDerivedBlueprint, GeneratedClassAsset); InSection.AddMenuEntry("BlueprintGeneratedClass_NewDerivedBlueprint", Label, ToolTip, Icon, UIAction); } } } })); }))
```

<a id="sym-170507"></a>

## MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102::__anon048e32ce0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 103 · function

```
MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102::__anon048e32ce0202()
```

Лямбда AST · строки 103–149

```
102 Захват лямбды — []
104 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
105 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UBlueprintGeneratedClass::StaticClass());
107 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
108 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (const FAssetData* SelectedBPGCPtr = CBContext->GetSingleSelectedAssetOfType(UBlueprintGeneratedClass::StaticClass())) { const UAssetDefinition_BlueprintGeneratedClass* BPGC_AssetDefinition = Cast<UAssetDefinition_BlueprintGeneratedClass>(UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(SelectedBPGCPtr->GetClass())); if (BPGC_AssetDefinition && BPGC_AssetDefinition->GetNewDerivedBlueprintClass() != nullptr) { FAssetData GeneratedClassAsset = *SelectedBPGCPtr; const TAttribute<FText> Label = LOCTEXT("BlueprintGeneratedClass_NewDerivedBlueprint", "Create Child Blueprint Class"); const TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([GeneratedClassAsset]() { const uint32 BPFlags = GeneratedClassAsset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags); const EBlueprintType BPType = static_cast<EBlueprintType>(GeneratedClassAsset.GetTagValueRef<int32>(FBlueprintTags::BlueprintType)); if ((BPFlags & (CLASS_Deprecated)) != 0) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!"); } else if (BPType == BPTYPE_FunctionLibrary) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!"); } else { return LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily."); } }); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewDerivedBlueprint, GeneratedClassAsset); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteNewDerivedBlueprint, GeneratedClassAsset); InSection.AddMenuEntry("BlueprintGeneratedClass_NewDerivedBlueprint", Label, ToolTip, Icon, UIAction); } } } }))
```

<a id="sym-170508"></a>

## MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102::__anon048e32ce0202::__anon048e32ce0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 109 · function

```
MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102::__anon048e32ce0202::__anon048e32ce0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 109–148

```
108 Захват лямбды — []
110 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
112   Если (const FAssetData* SelectedBPGCPtr = CBContext->GetSingleSelectedAssetOfType(UBlueprintGeneratedClass::StaticClass()))
114     Объявляет — const UAssetDefinition_BlueprintGeneratedClass* BPGC_AssetDefinition = Cast<UAssetDefinition_BlueprintGeneratedClass>(UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(SelectedBPGCPtr->GetClass()));
115     Если (BPGC_AssetDefinition && BPGC_AssetDefinition->GetNewDerivedBlueprintClass() != nullptr)
117       Объявляет — FAssetData GeneratedClassAsset = *SelectedBPGCPtr;
119       Объявляет — const TAttribute<FText> Label = LOCTEXT("BlueprintGeneratedClass_NewDerivedBlueprint", "Create Child Blueprint Class");
120       Объявляет — const TAttribute<FText> ToolTip = TAttribute<FText>::CreateLambda([GeneratedClassAsset]() { const uint32 BPFlags = GeneratedClassAsset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags); const EBlueprintType BPType = static_cast<EBlueprintType>(GeneratedClassAsset.GetTagValueRef<int32>(FBlueprintTags::BlueprintType)); if ((BPFlags & (CLASS_Deprecated)) != 0) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!"); } else if (BPType == BPTYPE_FunctionLibrary) { return LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!"); } else { return LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily."); } });
139       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint");
141       Объявляет — FToolUIAction UIAction;
142       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewDerivedBlueprint, GeneratedClassAsset)
143       Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteNewDerivedBlueprint, GeneratedClassAsset)
144       Вызывает InSection.AddMenuEntry("BlueprintGeneratedClass_NewDerivedBlueprint", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170509"></a>

## MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102::__anon048e32ce0202::__anon048e32ce0302::__anon048e32ce0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.cpp, строка 121 · function

```
MenuExtension_BlueprintGeneratedClass::__anon048e32ce0102::__anon048e32ce0202::__anon048e32ce0302::__anon048e32ce0402()
```

Лямбда AST · строки 121–138

```
120 Захват лямбды — [GeneratedClassAsset]
122 Объявляет — const uint32 BPFlags = GeneratedClassAsset.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags);
123 Объявляет — const EBlueprintType BPType = static_cast<EBlueprintType>(GeneratedClassAsset.GetTagValueRef<int32>(FBlueprintTags::BlueprintType));
125 Если ((BPFlags & (CLASS_Deprecated)) != 0)
127   Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!")
129 Иначе
129   Если (BPType == BPTYPE_FunctionLibrary)
131     Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintIsFunctionLibraryTooltip", "Cannot derive from Blueprint Function Libraries!")
133   Иначе
135     Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily.")
```

<a id="sym-170510"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 19 · function

```
FText UAssetDefinition_BlueprintGeneratedClass::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_BlueprintGeneratedClass", "Compiled Blueprint Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_BlueprintGeneratedClass", "Compiled Blueprint Class")
```

<a id="sym-170511"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 20 · function

```
FLinearColor UAssetDefinition_BlueprintGeneratedClass::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(133, 173, 255))
```

<a id="sym-170512"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_BlueprintGeneratedClass::GetAssetClass() const
```

Возвращает результат UBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UBlueprintGeneratedClass::StaticClass()
```

<a id="sym-170513"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_BlueprintGeneratedClass::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const TArray<FAssetCategoryPath> Categories = { };
25 Возвращает Categories
```

<a id="sym-170514"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 30 · prototype

```
TWeakPtr<IClassTypeActions> UAssetDefinition_BlueprintGeneratedClass::GetClassTypeActions(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170501)

Комментарий исходника

```
UAssetDefinition_ClassTypeBase Implementation
```

<a id="sym-170515"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetNewDerivedBlueprintClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 33 · prototype

```
UClass * UAssetDefinition_BlueprintGeneratedClass::GetNewDerivedBlueprintClass() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170502)

<a id="sym-170516"></a>

## UAssetDefinition_BlueprintGeneratedClass::GetFactoryForNewDerivedBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_BlueprintGeneratedClass.h, строка 34 · prototype

```
UFactory * UAssetDefinition_BlueprintGeneratedClass::GetFactoryForNewDerivedBlueprint(UBlueprintGeneratedClass * GeneratedClass) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170503)

<a id="sym-170517"></a>

## UAssetDefinition_Class::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 25 · function

```
UThumbnailInfo * UAssetDefinition_Class::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–31

```
30 Возвращает nullptr
```

<a id="sym-170518"></a>

## UAssetDefinition_Class::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_Class::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–59

```
35 Объявляет — TArray<FString> FilesToOpen;
36 Перебор — for (UClass* Class : OpenArgs.LoadObjects<UClass>())
38   Объявляет — FString ClassHeaderPath;
39   Если (FSourceCodeNavigation::FindClassHeaderPath(Class, ClassHeaderPath))
41     Объявляет — const FString AbsoluteHeaderPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ClassHeaderPath);
42     Вызывает FilesToOpen.Add(AbsoluteHeaderPath)
45   Объявляет — FString ClassSourcePath;
46   Если (FSourceCodeNavigation::FindClassSourcePath(Class, ClassSourcePath))
48     Объявляет — const FString AbsoluteSourcePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ClassSourcePath);
49     Вызывает FilesToOpen.Add(AbsoluteSourcePath)
53 Если (FilesToOpen.Num() > 0)
55   Вызывает FSourceCodeNavigation::OpenSourceFiles(FilesToOpen)
58 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170519"></a>

## UAssetDefinition_Class::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 61 · function

```
TWeakPtr<IClassTypeActions> UAssetDefinition_Class::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 61–70

```
63 Объявляет — UClass* Class = FindObject<UClass>(nullptr, *AssetData.GetObjectPathString());
64 Если (Class)
66   Возвращает IAssetTools::Get().GetClassTypeActionsForClass(Class)
69 Возвращает nullptr
```

<a id="sym-170520"></a>

## MenuExtension_Class::__anon0c050a8a0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 78 · function

```
MenuExtension_Class::__anon0c050a8a0102
```

Лямбда AST · строки 78–170

```
78 Захват лямбды — []
79 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UClass::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.C++"); auto IsCPPAllowed = []() { return ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed(); }; if (CBContext->SelectedAssets.Num() == 1) { if (UClass* const BaseClass = Cast<UClass>(CBContext->SelectedAssets[0].GetAsset())) { const FText BaseClassName = FText::FromName(BaseClass->GetFName()); if (IsCPPAllowed()) { // Only allow the New class option if we have a base class that we can actually derive from in one of our project modules FGameProjectGenerationModule& GameProjectGenerationModule = FGameProjectGenerationModule::Get(); TArray<FModuleContextInfo> ProjectModules = GameProjectGenerationModule.GetCurrentProjectModules(); if (GameProjectGenerationModule.IsValidBaseClassForCreation(BaseClass, ProjectModules)) { const TAttribute<FText> Label = FText::Format(LOCTEXT("Class_NewDerivedCppClassLabel_CreateFrom", "Create C++ class derived from {0}"), BaseClassName); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("Class_NewDerivedCppClassTooltip_CreateFrom", "Create a new C++ class deriving from {0}."), BaseClassName); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [BaseClass](const FToolMenuContext& InContext) { // Work out where the header file for the current class is, as we'll use that path as the default for the new class FString BaseClassPath; if (FSourceCodeNavigation::FindClassHeaderPath(BaseClass, BaseClassPath)) { // Strip off the actual filename as we only need the path BaseClassPath = FPaths::GetPath(BaseClassPath); } FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .InitialPath(BaseClassPath) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow())); }); InSection.AddMenuEntry("NewDerivedCppClass", Label, ToolTip, Icon, UIAction); } } if (FKismetEditorUtilities::CanCreateBlueprintOfClass(BaseClass)) { const TAttribute<FText> Label = FText::Format(LOCTEXT("Class_NewDerivedBlueprintClassLabel_CreateFrom", "Create Blueprint class based on {0}"), BaseClassName); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("Class_NewDerivedBlueprintClassTooltip_CreateFrom", "Create a new Blueprint class based on {0}."), BaseClassName); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [BaseClass](const FToolMenuContext& InContext) { FGameProjectGenerationModule::Get().OpenAddBlueprintToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow())); }); InSection.AddMenuEntry("NewDerivedBlueprintClass", Label, ToolTip, Icon, UIAction); } } } else { FToolUIAction CannotExecuteAction; CannotExecuteAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; }); if (IsCPPAllowed()) { const TAttribute<FText> Label = LOCTEXT("Class_NewDerivedCppClassLabel_InvalidNumberOfBases", "New C++ class derived from..."); const TAttribute<FText> ToolTip = LOCTEXT("Class_NewDerivedCppClassTooltip_InvalidNumberOfBases", "Can only create a derived C++ class when there is a single base class selected."); InSection.AddMenuEntry("NewDerivedCppClass", Label, ToolTip, Icon, CannotExecuteAction); } { const TAttribute<FText> Label = LOCTEXT("Class_NewDerivedBlueprintClassLabel_InvalidNumberOfBases", "New Blueprint class based on...");; const TAttribute<FText> ToolTip = LOCTEXT("Class_NewDerivedBlueprintClassTooltip_InvalidNumberOfBases", "Can only create a Blueprint class when there is a single base class selected."); InSection.AddMenuEntry("NewDerivedBlueprintClass", Label, ToolTip, Icon, CannotExecuteAction); } } } })); }))
```

<a id="sym-170521"></a>

## MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 80 · function

```
MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202()
```

Лямбда AST · строки 80–169

```
79 Захват лямбды — []
81 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
82 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UClass::StaticClass());
84 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
85 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.C++"); auto IsCPPAllowed = []() { return ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed(); }; if (CBContext->SelectedAssets.Num() == 1) { if (UClass* const BaseClass = Cast<UClass>(CBContext->SelectedAssets[0].GetAsset())) { const FText BaseClassName = FText::FromName(BaseClass->GetFName()); if (IsCPPAllowed()) { // Only allow the New class option if we have a base class that we can actually derive from in one of our project modules FGameProjectGenerationModule& GameProjectGenerationModule = FGameProjectGenerationModule::Get(); TArray<FModuleContextInfo> ProjectModules = GameProjectGenerationModule.GetCurrentProjectModules(); if (GameProjectGenerationModule.IsValidBaseClassForCreation(BaseClass, ProjectModules)) { const TAttribute<FText> Label = FText::Format(LOCTEXT("Class_NewDerivedCppClassLabel_CreateFrom", "Create C++ class derived from {0}"), BaseClassName); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("Class_NewDerivedCppClassTooltip_CreateFrom", "Create a new C++ class deriving from {0}."), BaseClassName); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [BaseClass](const FToolMenuContext& InContext) { // Work out where the header file for the current class is, as we'll use that path as the default for the new class FString BaseClassPath; if (FSourceCodeNavigation::FindClassHeaderPath(BaseClass, BaseClassPath)) { // Strip off the actual filename as we only need the path BaseClassPath = FPaths::GetPath(BaseClassPath); } FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .InitialPath(BaseClassPath) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow())); }); InSection.AddMenuEntry("NewDerivedCppClass", Label, ToolTip, Icon, UIAction); } } if (FKismetEditorUtilities::CanCreateBlueprintOfClass(BaseClass)) { const TAttribute<FText> Label = FText::Format(LOCTEXT("Class_NewDerivedBlueprintClassLabel_CreateFrom", "Create Blueprint class based on {0}"), BaseClassName); const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("Class_NewDerivedBlueprintClassTooltip_CreateFrom", "Create a new Blueprint class based on {0}."), BaseClassName); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [BaseClass](const FToolMenuContext& InContext) { FGameProjectGenerationModule::Get().OpenAddBlueprintToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow())); }); InSection.AddMenuEntry("NewDerivedBlueprintClass", Label, ToolTip, Icon, UIAction); } } } else { FToolUIAction CannotExecuteAction; CannotExecuteAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; }); if (IsCPPAllowed()) { const TAttribute<FText> Label = LOCTEXT("Class_NewDerivedCppClassLabel_InvalidNumberOfBases", "New C++ class derived from..."); const TAttribute<FText> ToolTip = LOCTEXT("Class_NewDerivedCppClassTooltip_InvalidNumberOfBases", "Can only create a derived C++ class when there is a single base class selected."); InSection.AddMenuEntry("NewDerivedCppClass", Label, ToolTip, Icon, CannotExecuteAction); } { const TAttribute<FText> Label = LOCTEXT("Class_NewDerivedBlueprintClassLabel_InvalidNumberOfBases", "New Blueprint class based on...");; const TAttribute<FText> ToolTip = LOCTEXT("Class_NewDerivedBlueprintClassTooltip_InvalidNumberOfBases", "Can only create a Blueprint class when there is a single base class selected."); InSection.AddMenuEntry("NewDerivedBlueprintClass", Label, ToolTip, Icon, CannotExecuteAction); } } } }))
```

<a id="sym-170522"></a>

## MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 86 · function

```
MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 86–168

```
85 Захват лямбды — []
87 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
89   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.C++");
91   Объявляет — auto IsCPPAllowed = []() { return ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed(); };
96   Если (CBContext->SelectedAssets.Num() == 1)
98     Если (UClass* const BaseClass = Cast<UClass>(CBContext->SelectedAssets[0].GetAsset()))
100       Объявляет — const FText BaseClassName = FText::FromName(BaseClass->GetFName());
102       Если (IsCPPAllowed())
105         Объявляет — FGameProjectGenerationModule& GameProjectGenerationModule = FGameProjectGenerationModule::Get();
106         Объявляет — TArray<FModuleContextInfo> ProjectModules = GameProjectGenerationModule.GetCurrentProjectModules();
107         Если (GameProjectGenerationModule.IsValidBaseClassForCreation(BaseClass, ProjectModules))
109           Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("Class_NewDerivedCppClassLabel_CreateFrom", "Create C++ class derived from {0}"), BaseClassName);
110           Объявляет — const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("Class_NewDerivedCppClassTooltip_CreateFrom", "Create a new C++ class deriving from {0}."), BaseClassName);
111           Объявляет — FToolUIAction UIAction;
112           Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [BaseClass](const FToolMenuContext& InContext) { // Work out where the header file for the current class is, as we'll use that path as the default for the new class FString BaseClassPath; if (FSourceCodeNavigation::FindClassHeaderPath(BaseClass, BaseClassPath)) { // Strip off the actual filename as we only need the path BaseClassPath = FPaths::GetPath(BaseClassPath); } FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .InitialPath(BaseClassPath) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow())); })
129           Вызывает InSection.AddMenuEntry("NewDerivedCppClass", Label, ToolTip, Icon, UIAction)
133       Если (FKismetEditorUtilities::CanCreateBlueprintOfClass(BaseClass))
135         Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("Class_NewDerivedBlueprintClassLabel_CreateFrom", "Create Blueprint class based on {0}"), BaseClassName);
136         Объявляет — const TAttribute<FText> ToolTip = FText::Format(LOCTEXT("Class_NewDerivedBlueprintClassTooltip_CreateFrom", "Create a new Blueprint class based on {0}."), BaseClassName);
137         Объявляет — FToolUIAction UIAction;
138         Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [BaseClass](const FToolMenuContext& InContext) { FGameProjectGenerationModule::Get().OpenAddBlueprintToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow())); })
146         Вызывает InSection.AddMenuEntry("NewDerivedBlueprintClass", Label, ToolTip, Icon, UIAction)
150   Иначе
152     Объявляет — FToolUIAction CannotExecuteAction;
153     Записывает в CannotExecuteAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; })
155     Если (IsCPPAllowed())
157       Объявляет — const TAttribute<FText> Label = LOCTEXT("Class_NewDerivedCppClassLabel_InvalidNumberOfBases", "New C++ class derived from...");
158       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Class_NewDerivedCppClassTooltip_InvalidNumberOfBases", "Can only create a derived C++ class when there is a single base class selected.");
159       Вызывает InSection.AddMenuEntry("NewDerivedCppClass", Label, ToolTip, Icon, CannotExecuteAction)
162     Объявляет — const TAttribute<FText> Label = LOCTEXT("Class_NewDerivedBlueprintClassLabel_InvalidNumberOfBases", "New Blueprint class based on...");
162     Операция — ;
163     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Class_NewDerivedBlueprintClassTooltip_InvalidNumberOfBases", "Can only create a Blueprint class when there is a single base class selected.");
164     Вызывает InSection.AddMenuEntry("NewDerivedBlueprintClass", Label, ToolTip, Icon, CannotExecuteAction)
```

<a id="sym-170523"></a>

## MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 92 · function

```
MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0402()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — []
93 Возвращает ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed()
```

<a id="sym-170524"></a>

## MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 114 · function

```
MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0502(const FToolMenuContext& InContext)
```

Лямбда AST · строки 114–128

```
113 Захват лямбды — [BaseClass]
116 Объявляет — FString BaseClassPath;
117 Если (FSourceCodeNavigation::FindClassHeaderPath(BaseClass, BaseClassPath))
120   Записывает в BaseClassPath значение FPaths::GetPath(BaseClassPath)
123 Вызывает FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .InitialPath(BaseClassPath) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow()))
```

<a id="sym-170525"></a>

## MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 140 · function

```
MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — [BaseClass]
141 Вызывает FGameProjectGenerationModule::Get().OpenAddBlueprintToProjectDialog( FAddToProjectConfig() .ParentClass(BaseClass) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow()))
```

<a id="sym-170526"></a>

## MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0702

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.cpp, строка 153 · function

```
MenuExtension_Class::__anon0c050a8a0102::__anon0c050a8a0202::__anon0c050a8a0302::__anon0c050a8a0702(const FToolMenuContext&)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Возвращает false
```

<a id="sym-170527"></a>

## UAssetDefinition_Class::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 20 · function

```
FText UAssetDefinition_Class::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Class", "C++ Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Class", "C++ Class")
```

<a id="sym-170528"></a>

## UAssetDefinition_Class::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 21 · function

```
FLinearColor UAssetDefinition_Class::GetAssetColor() const
```

AST · строки 21–21

```
21 Возвращает FLinearColor(FColor(255, 255, 255))
```

<a id="sym-170529"></a>

## UAssetDefinition_Class::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Class::GetAssetClass() const
```

Возвращает результат UClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UClass::StaticClass()
```

<a id="sym-170530"></a>

## UAssetDefinition_Class::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Class::GetAssetCategories() const
```

AST · строки 23–27

```
25 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic };
26 Возвращает Categories
```

<a id="sym-170531"></a>

## UAssetDefinition_Class::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 29 · prototype

```
UThumbnailInfo * UAssetDefinition_Class::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170517)

<a id="sym-170532"></a>

## UAssetDefinition_Class::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_Class::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170518)

<a id="sym-170533"></a>

## UAssetDefinition_Class::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_Class.h, строка 34 · prototype

```
TWeakPtr<IClassTypeActions> UAssetDefinition_Class::GetClassTypeActions(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170519)

Комментарий исходника

```
UAssetDefinition_ClassTypeBase Implementation
```

<a id="sym-170534"></a>

## UAssetDefinition_ClassTypeBase::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/Script/AssetDefinition_ClassTypeBase.cpp, строка 10 · function

```
TSharedPtr<SWidget> UAssetDefinition_ClassTypeBase::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 10–19

```
12 Объявляет — TSharedPtr<IClassTypeActions> ClassTypeActions = GetClassTypeActions(AssetData).Pin();
13 Если (ClassTypeActions.IsValid())
15   Возвращает ClassTypeActions->GetThumbnailOverlay(AssetData)
18 Возвращает nullptr
```

<a id="sym-170535"></a>

## UAssetDefinition_CompositeCurveTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeCurveTable.h, строка 17 · function

```
FText UAssetDefinition_CompositeCurveTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CompositeCurveTable", "Composite Curve Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CompositeCurveTable", "Composite Curve Table")
```

<a id="sym-170536"></a>

## UAssetDefinition_CompositeCurveTable::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeCurveTable.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CompositeCurveTable::GetAssetClass() const
```

Возвращает результат UCompositeCurveTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UCompositeCurveTable::StaticClass()
```

<a id="sym-170537"></a>

## UAssetDefinition_CompositeCurveTable::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeCurveTable.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CompositeCurveTable::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "CompositeCurveTable", "Data Table"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170538"></a>

## UAssetDefinition_CompositeCurveTable::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeCurveTable.h, строка 24 · function

```
bool UAssetDefinition_CompositeCurveTable::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-170539"></a>

## UAssetDefinition_CompositeDataTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeDataTable.h, строка 17 · function

```
FText UAssetDefinition_CompositeDataTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_CompositeDataTable", "Composite Data Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_CompositeDataTable", "Composite Data Table")
```

<a id="sym-170540"></a>

## UAssetDefinition_CompositeDataTable::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeDataTable.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CompositeDataTable::GetAssetClass() const
```

Возвращает результат UCompositeDataTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UCompositeDataTable::StaticClass()
```

<a id="sym-170541"></a>

## UAssetDefinition_CompositeDataTable::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeDataTable.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CompositeDataTable::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "CompositeDataTable", "Data Table"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-170542"></a>

## UAssetDefinition_CompositeDataTable::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CompositeDataTable.h, строка 24 · function

```
bool UAssetDefinition_CompositeDataTable::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-170543"></a>

## UAssetDefinition_CurveTable::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 26 · function

```
EAssetCommandResult UAssetDefinition_CurveTable::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 26–76

```
28 Объявляет — const UCurveTable* OldCurveTable = Cast<UCurveTable>(DiffArgs.OldAsset);
29 Объявляет — const UCurveTable* NewCurveTable = Cast<UCurveTable>(DiffArgs.NewAsset);
31 Если (NewCurveTable == nullptr && OldCurveTable == nullptr)
33   Возвращает EAssetCommandResult::Unhandled
36 Объявляет — const auto AssetNameFallback = [OldCurveTable, NewCurveTable]() { if (OldCurveTable) { return OldCurveTable->GetName(); } if (NewCurveTable) { return NewCurveTable->GetName(); } return FString(); };
50 Объявляет — const FString OldAssetName = OldCurveTable ? OldCurveTable->GetName() : AssetNameFallback();
51 Объявляет — const FString NewAssetName = NewCurveTable ? NewCurveTable->GetName() : AssetNameFallback();
53 Объявляет — const FString RelOldTempFileName = FString::Printf(TEXT("%sTemp%s-%s.csv"), *FPaths::DiffDir(), *OldAssetName, *DiffArgs.OldRevision.Revision);
54 Объявляет — const FString AbsoluteOldTempFileName = FPaths::ConvertRelativePathToFull(RelOldTempFileName);
56 Объявляет — const FString RelNewTempFileName = FString::Printf(TEXT("%sTemp%s-%s.csv"), *FPaths::DiffDir(), *NewAssetName, *DiffArgs.NewRevision.Revision);
57 Объявляет — const FString AbsoluteNewTempFileName = FPaths::ConvertRelativePathToFull(RelNewTempFileName);
60 Объявляет — const FString OldCurveCSV = OldCurveTable? OldCurveTable->GetTableAsCSV() : TEXT("");
61 Объявляет — const bool OldResult = FFileHelper::SaveStringToFile(OldCurveCSV, *AbsoluteOldTempFileName);
62 Объявляет — const FString NewCurveCSV = NewCurveTable? NewCurveTable->GetTableAsCSV() : TEXT("");
63 Объявляет — const bool NewResult = FFileHelper::SaveStringToFile(NewCurveCSV, *AbsoluteNewTempFileName);
65 Если (OldResult && NewResult)
67   Объявляет — const FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
69   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
70   Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, AbsoluteOldTempFileName, AbsoluteNewTempFileName)
72   Возвращает EAssetCommandResult::Handled
75 Возвращает Super::PerformAssetDiff(DiffArgs)
```

<a id="sym-170544"></a>

## UAssetDefinition_CurveTable::PerformAssetDiff::__anon1800e7940102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 37 · function

```
UAssetDefinition_CurveTable::PerformAssetDiff::__anon1800e7940102()
```

Лямбда AST · строки 37–47

```
36 Захват лямбды — [OldCurveTable, NewCurveTable]
38 Если (OldCurveTable)
40   Возвращает OldCurveTable->GetName()
42 Если (NewCurveTable)
44   Возвращает NewCurveTable->GetName()
46 Возвращает FString()
```

<a id="sym-170545"></a>

## UAssetDefinition_CurveTable::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 78 · function

```
EAssetCommandResult UAssetDefinition_CurveTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 78–88

```
80 Объявляет — FCurveTableEditorModule& CurveTableEditorModule = FModuleManager::LoadModuleChecked<FCurveTableEditorModule>( "CurveTableEditor" );
82 Перебор — for (UCurveTable* Table : OpenArgs.LoadObjects<UCurveTable>())
84   Объявляет — TSharedRef<ICurveTableEditor> NewCurveTableEditor = CurveTableEditorModule.CreateCurveTableEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Table);
87 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170546"></a>

## MenuExtension_CurveTable::ExecuteExportAsCSV

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 95 · function

```
void MenuExtension_CurveTable::ExecuteExportAsCSV(const FToolMenuContext & InContext)
```

AST · строки 95–124

```
97 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
99 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
101 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
102 Перебор — for (UCurveTable* CurveTable : Context->LoadSelectedObjects<UCurveTable>())
104   Объявляет — const FText Title = FText::Format(LOCTEXT("CurveTable_ExportCSVDialogTitle", "Export '{0}' as CSV..."), FText::FromString(*CurveTable->GetName()));
105   Объявляет — const FString CurrentFilename = CurveTable->AssetImportData->GetFirstFilename();
106   Объявляет — const FString FileTypes = TEXT("Data Table CSV (*.csv)|*.csv");
108   Объявляет — TArray<FString> OutFilenames;
109   Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(CurrentFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetBaseFilename(CurrentFilename) + TEXT(".csv"), FileTypes, EFileDialogFlags::None, OutFilenames )
119   Если (OutFilenames.Num() > 0)
121     Вызывает FFileHelper::SaveStringToFile(CurveTable->GetTableAsCSV(), *OutFilenames[0])
```

<a id="sym-170547"></a>

## MenuExtension_CurveTable::ExecuteExportAsJSON

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 126 · function

```
void MenuExtension_CurveTable::ExecuteExportAsJSON(const FToolMenuContext & InContext)
```

AST · строки 126–155

```
128 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
130 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
132 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
133 Перебор — for (UCurveTable* CurveTable : Context->LoadSelectedObjects<UCurveTable>())
135   Объявляет — const FText Title = FText::Format(LOCTEXT("DataTable_ExportJSONDialogTitle", "Export '{0}' as JSON..."), FText::FromString(*CurveTable->GetName()));
136   Объявляет — const FString CurrentFilename = CurveTable->AssetImportData->GetFirstFilename();
137   Объявляет — const FString FileTypes = TEXT("Data Table JSON (*.json)|*.json");
139   Объявляет — TArray<FString> OutFilenames;
140   Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(CurrentFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetBaseFilename(CurrentFilename) + TEXT(".json"), FileTypes, EFileDialogFlags::None, OutFilenames )
150   Если (OutFilenames.Num() > 0)
152     Вызывает FFileHelper::SaveStringToFile(CurveTable->GetTableAsJSON(), *OutFilenames[0])
```

<a id="sym-170548"></a>

## MenuExtension_CurveTable::ExecuteFindSourceFileInExplorer

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 157 · function

```
void MenuExtension_CurveTable::ExecuteFindSourceFileInExplorer(const FToolMenuContext & InContext)
```

AST · строки 157–184

```
159 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
161 Объявляет — TArray<FString> ImportPaths;
163 Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
165   Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
166   Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&Asset, 1)
167   Если (const UAssetDefinition* AssetDefination = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Asset))
169     Вызывает AssetDefination->GetSourceFiles(GetSourceFilesArgs, [&ImportPaths](const FAssetSourceFilesResult& AssetImportInfo) { ImportPaths.Add(AssetImportInfo.FilePath); return true; })
177 Объявляет — TArray<FString> PotentialFileExtensions;
178 Вызывает PotentialFileExtensions.Add(TEXT(".xls"))
179 Вызывает PotentialFileExtensions.Add(TEXT(".xlsm"))
180 Вызывает PotentialFileExtensions.Add(TEXT(".csv"))
181 Вызывает PotentialFileExtensions.Add(TEXT(".json"))
183 Вызывает UE::AssetTools::ExecuteFindSourceFileInExplorer(ImportPaths, PotentialFileExtensions)
```

<a id="sym-170549"></a>

## MenuExtension_CurveTable::ExecuteFindSourceFileInExplorer::__anon1800e7940202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 170 · function

```
MenuExtension_CurveTable::ExecuteFindSourceFileInExplorer::__anon1800e7940202(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 170–173

```
169 Захват лямбды — [&ImportPaths]
171 Вызывает ImportPaths.Add(AssetImportInfo.FilePath)
172 Возвращает true
```

<a id="sym-170550"></a>

## MenuExtension_CurveTable::CanExecuteFindSourceFileInExplorer

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 186 · function

```
bool MenuExtension_CurveTable::CanExecuteFindSourceFileInExplorer(const FToolMenuContext & InContext)
```

AST · строки 186–212

```
188 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
190 Объявляет — TArray<FString> ImportPaths;
191 Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
193   Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
194   Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&Asset, 1)
195   Если (const UAssetDefinition* AssetDefination = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Asset))
197     Вызывает AssetDefination->GetSourceFiles(GetSourceFilesArgs, [&ImportPaths](const FAssetSourceFilesResult& AssetImportInfo) { ImportPaths.Add(AssetImportInfo.FilePath); return true; })
205 Объявляет — TArray<FString> PotentialFileExtensions;
206 Вызывает PotentialFileExtensions.Add(TEXT(".xls"))
207 Вызывает PotentialFileExtensions.Add(TEXT(".xlsm"))
208 Вызывает PotentialFileExtensions.Add(TEXT(".csv"))
209 Вызывает PotentialFileExtensions.Add(TEXT(".json"))
211 Возвращает UE::AssetTools::CanExecuteFindSourceFileInExplorer(ImportPaths, PotentialFileExtensions)
```

<a id="sym-170551"></a>

## MenuExtension_CurveTable::CanExecuteFindSourceFileInExplorer::__anon1800e7940302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 198 · function

```
MenuExtension_CurveTable::CanExecuteFindSourceFileInExplorer::__anon1800e7940302(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [&ImportPaths]
199 Вызывает ImportPaths.Add(AssetImportInfo.FilePath)
200 Возвращает true
```

<a id="sym-170552"></a>

## MenuExtension_CurveTable::__anon1800e7940402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 214 · function

```
MenuExtension_CurveTable::__anon1800e7940402
```

Лямбда AST · строки 214–255

```
214 Захват лямбды — []
215 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCurveTable::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("CurveTable_ExportAsCSV", "Export as CSV"); const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_ExportAsCSVTooltip", "Export the curve table as a file containing CSV data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsCSV); InSection.AddMenuEntry("CurveTable_ExportAsCSV", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CurveTable_ExportAsJSON", "Export as JSON"); const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_ExportAsJSONTooltip", "Export the curve table as a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON); InSection.AddMenuEntry("CurveTable_ExportAsJSON", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CurveTable_OpenSourceData", "Open Source Data"); const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_OpenSourceDataTooltip", "Opens the curve table's source data file in an external editor. It will search using the following extensions: .xls/.xlsm/.csv/.json"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda(&ExecuteFindSourceFileInExplorer); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteFindSourceFileInExplorer); InSection.AddMenuEntry("CurveTable_OpenSourceData", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170553"></a>

## MenuExtension_CurveTable::__anon1800e7940402::__anon1800e7940502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 216 · function

```
MenuExtension_CurveTable::__anon1800e7940402::__anon1800e7940502()
```

Лямбда AST · строки 216–254

```
215 Захват лямбды — []
217 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
218 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCurveTable::StaticClass());
220 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
221 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("CurveTable_ExportAsCSV", "Export as CSV"); const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_ExportAsCSVTooltip", "Export the curve table as a file containing CSV data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsCSV); InSection.AddMenuEntry("CurveTable_ExportAsCSV", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CurveTable_ExportAsJSON", "Export as JSON"); const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_ExportAsJSONTooltip", "Export the curve table as a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON); InSection.AddMenuEntry("CurveTable_ExportAsJSON", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("CurveTable_OpenSourceData", "Open Source Data"); const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_OpenSourceDataTooltip", "Opens the curve table's source data file in an external editor. It will search using the following extensions: .xls/.xlsm/.csv/.json"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda(&ExecuteFindSourceFileInExplorer); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteFindSourceFileInExplorer); InSection.AddMenuEntry("CurveTable_OpenSourceData", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170554"></a>

## MenuExtension_CurveTable::__anon1800e7940402::__anon1800e7940502::__anon1800e7940602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.cpp, строка 222 · function

```
MenuExtension_CurveTable::__anon1800e7940402::__anon1800e7940502::__anon1800e7940602(FToolMenuSection& InSection)
```

Лямбда AST · строки 222–253

```
221 Захват лямбды — []
224 Объявляет — const TAttribute<FText> Label = LOCTEXT("CurveTable_ExportAsCSV", "Export as CSV");
225 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_ExportAsCSVTooltip", "Export the curve table as a file containing CSV data.");
226 Объявляет — const FSlateIcon Icon = FSlateIcon();
228 Объявляет — FToolUIAction UIAction;
229 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsCSV)
230 Вызывает InSection.AddMenuEntry("CurveTable_ExportAsCSV", Label, ToolTip, Icon, UIAction)
234 Объявляет — const TAttribute<FText> Label = LOCTEXT("CurveTable_ExportAsJSON", "Export as JSON");
235 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_ExportAsJSONTooltip", "Export the curve table as a file containing JSON data.");
236 Объявляет — const FSlateIcon Icon = FSlateIcon();
238 Объявляет — FToolUIAction UIAction;
239 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON)
240 Вызывает InSection.AddMenuEntry("CurveTable_ExportAsJSON", Label, ToolTip, Icon, UIAction)
244 Объявляет — const TAttribute<FText> Label = LOCTEXT("CurveTable_OpenSourceData", "Open Source Data");
245 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CurveTable_OpenSourceDataTooltip", "Opens the curve table's source data file in an external editor. It will search using the following extensions: .xls/.xlsm/.csv/.json");
246 Объявляет — const FSlateIcon Icon = FSlateIcon();
248 Объявляет — FToolUIAction UIAction;
249 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda(&ExecuteFindSourceFileInExplorer)
250 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteFindSourceFileInExplorer)
251 Вызывает InSection.AddMenuEntry("CurveTable_OpenSourceData", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170555"></a>

## UAssetDefinition_CurveTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 17 · function

```
FText UAssetDefinition_CurveTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CurveTable", "Curve Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CurveTable", "Curve Table")
```

<a id="sym-170556"></a>

## UAssetDefinition_CurveTable::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 18 · function

```
FLinearColor UAssetDefinition_CurveTable::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(62, 140, 35))
```

<a id="sym-170557"></a>

## UAssetDefinition_CurveTable::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CurveTable::GetAssetClass() const
```

Возвращает результат UCurveTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UCurveTable::StaticClass()
```

<a id="sym-170558"></a>

## UAssetDefinition_CurveTable::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CurveTable::GetAssetCategories() const
```

AST · строки 20–27

```
22 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_CurveTableSubMenu", "Curve"), ECategoryMenuType::Section) };
26 Возвращает Categories
```

<a id="sym-170559"></a>

## UAssetDefinition_CurveTable::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 28 · function

```
bool UAssetDefinition_CurveTable::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-170560"></a>

## UAssetDefinition_CurveTable::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 29 · prototype

```
EAssetCommandResult UAssetDefinition_CurveTable::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170543)

<a id="sym-170561"></a>

## UAssetDefinition_CurveTable::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_CurveTable.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_CurveTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170545)

<a id="sym-170562"></a>

## UAssetDefinition_DataTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 31 · function

```
FText UAssetDefinition_DataTable::GetAssetDisplayName(const FAssetData & AssetData) const
```

AST · строки 31–49

```
33 Если (AssetData.IsValid())
35   Объявляет — const FAssetDataTagMapSharedView::FFindTagResult RowStructureTag = AssetData.TagsAndValues.FindTag(NAME_RowStructure);
36   Если (RowStructureTag.IsSet())
39     Объявляет — const FTopLevelAssetPath ClassPath = FAssetData::TryConvertShortClassNameToPathName(*RowStructureTag.GetValue(), ELogVerbosity::Log);
41     Если (const UScriptStruct* FoundStruct = UClass::TryFindTypeSlow<UScriptStruct>(ClassPath.ToString(), EFindFirstObjectOptions::ExactClass))
43       Возвращает FText::Format(LOCTEXT("DataTableWithRowType", "Data Table ({0})"), FoundStruct->GetDisplayNameText())
48 Возвращает FText::GetEmpty()
```

<a id="sym-170563"></a>

## UAssetDefinition_DataTable::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 52 · function

```
EAssetCommandResult UAssetDefinition_DataTable::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 52–102

```
54 Объявляет — const UDataTable* OldDataTable = Cast<UDataTable>(DiffArgs.OldAsset);
55 Объявляет — const UDataTable* NewDataTable = Cast<UDataTable>(DiffArgs.NewAsset);
57 Если (OldDataTable == nullptr && NewDataTable == nullptr)
59   Возвращает EAssetCommandResult::Unhandled
63 Объявляет — const auto AssetNameFallback = [NewDataTable, OldDataTable]() { if (OldDataTable) { return OldDataTable->GetName(); } if (NewDataTable) { return NewDataTable->GetName(); } return FString(); };
76 Объявляет — const FString OldAssetName = OldDataTable ? OldDataTable->GetName() : AssetNameFallback();
77 Объявляет — const FString NewAssetName = NewDataTable ? NewDataTable->GetName() : AssetNameFallback();
79 Объявляет — const FString RelOldTempFileName = FString::Printf(TEXT("%sTemp%s-%s.csv"), *FPaths::DiffDir(), *OldAssetName, *DiffArgs.OldRevision.Revision);
80 Объявляет — const FString AbsoluteOldTempFileName = FPaths::ConvertRelativePathToFull(RelOldTempFileName);
82 Объявляет — const FString RelNewTempFileName = FString::Printf(TEXT("%sTemp%s-%s.csv"), *FPaths::DiffDir(), *NewAssetName, *DiffArgs.NewRevision.Revision);
83 Объявляет — const FString AbsoluteNewTempFileName = FPaths::ConvertRelativePathToFull(RelNewTempFileName);
86 Объявляет — const FString OldTableCSV = OldDataTable? OldDataTable->GetTableAsCSV() : TEXT("");
87 Объявляет — const bool OldResult = FFileHelper::SaveStringToFile(OldTableCSV, *AbsoluteOldTempFileName);
88 Объявляет — const FString NewTableCSV = NewDataTable? NewDataTable->GetTableAsCSV() : TEXT("");
89 Объявляет — const bool NewResult = FFileHelper::SaveStringToFile(NewTableCSV, *AbsoluteNewTempFileName);
91 Если (OldResult && NewResult)
93   Объявляет — const FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
95   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
96   Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, AbsoluteOldTempFileName, AbsoluteNewTempFileName)
98   Возвращает EAssetCommandResult::Handled
101 Возвращает Super::PerformAssetDiff(DiffArgs)
```

<a id="sym-170564"></a>

## UAssetDefinition_DataTable::PerformAssetDiff::__anonab2c03890102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 64 · function

```
UAssetDefinition_DataTable::PerformAssetDiff::__anonab2c03890102()
```

Лямбда AST · строки 64–74

```
63 Захват лямбды — [NewDataTable, OldDataTable]
65 Если (OldDataTable)
67   Возвращает OldDataTable->GetName()
69 Если (NewDataTable)
71   Возвращает NewDataTable->GetName()
73 Возвращает FString()
```

<a id="sym-170565"></a>

## UAssetDefinition_DataTable::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 104 · function

```
EAssetCommandResult UAssetDefinition_DataTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 104–156

```
106 Объявляет — TArray<UDataTable*> DataTablesToOpen;
107 Объявляет — TArray<UDataTable*> InvalidDataTables;
109 Перебор — for (UDataTable* Table : OpenArgs.LoadObjects<UDataTable>())
111   Если (Table->GetRowStruct())
113     Вызывает DataTablesToOpen.Add(Table)
115   Иначе
117     Вызывает InvalidDataTables.Add(Table)
121 Если (InvalidDataTables.Num() > 0)
123   Объявляет — FTextBuilder DataTablesListText;
124   Вызывает DataTablesListText.Indent()
125   Перебор — for (UDataTable* Table : InvalidDataTables)
127     Объявляет — const FTopLevelAssetPath ResolvedRowStructName = Table->GetRowStructPathName();
128     Вызывает DataTablesListText.AppendLineFormat(LOCTEXT("DataTable_MissingRowStructListEntry", "* {0} (Row Structure: {1})"), FText::FromString(Table->GetName()), FText::FromString(ResolvedRowStructName.ToString()))
131   Объявляет — const EAppReturnType::Type DlgResult = FMessageDialog::Open( EAppMsgType::YesNoCancel, FText::Format(LOCTEXT("DataTable_MissingRowStructMsg", "The following Data Tables are missing their row structure and will not be editable.\n\n{0}\n\nDo you want to open these data tables?"), DataTablesListText.ToText()), LOCTEXT("DataTable_MissingRowStructTitle", "Continue?") );
137   Выбор ветви — switch(DlgResult)
139     Ветка EAppReturnType::Yes
140       Вызывает DataTablesToOpen.Append(InvalidDataTables)
141       Выходит из ближайшего цикла или switch — break;
142     Ветка EAppReturnType::Cancel
143       Возвращает EAssetCommandResult::Handled
144     Ветка default
145       Выходит из ближайшего цикла или switch — break;
149 Объявляет — FDataTableEditorModule& DataTableEditorModule = FModuleManager::LoadModuleChecked<FDataTableEditorModule>("DataTableEditor");
150 Перебор — for (UDataTable* Table : DataTablesToOpen)
152   Вызывает DataTableEditorModule.CreateDataTableEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Table)
155 Возвращает EAssetCommandResult::Handled
```

<a id="sym-170566"></a>

## MenuExtension_DataTable::ExecuteExportAsCSV

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 164 · function

```
void MenuExtension_DataTable::ExecuteExportAsCSV(const FToolMenuContext & InContext)
```

AST · строки 164–193

```
166 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
168 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
170 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
171 Перебор — for (UDataTable* DataTable : Context->LoadSelectedObjects<UDataTable>())
173   Объявляет — const FText Title = FText::Format(LOCTEXT("DataTable_ExportCSVDialogTitle", "Export '{0}' as CSV..."), FText::FromString(*DataTable->GetName()));
174   Объявляет — const FString CurrentFilename = DataTable->AssetImportData->GetFirstFilename();
175   Объявляет — const FString FileTypes = TEXT("Data Table CSV (*.csv)|*.csv");
177   Объявляет — TArray<FString> OutFilenames;
178   Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(CurrentFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetBaseFilename(CurrentFilename) + TEXT(".csv"), FileTypes, EFileDialogFlags::None, OutFilenames )
188   Если (OutFilenames.Num() > 0)
190     Вызывает FFileHelper::SaveStringToFile(DataTable->GetTableAsCSV(), *OutFilenames[0])
```

<a id="sym-170567"></a>

## MenuExtension_DataTable::ExecuteExportAsJSON

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 195 · function

```
void MenuExtension_DataTable::ExecuteExportAsJSON(const FToolMenuContext & InContext)
```

AST · строки 195–224

```
197 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
199 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
201 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
202 Перебор — for (UDataTable* DataTable : Context->LoadSelectedObjects<UDataTable>())
204   Объявляет — const FText Title = FText::Format(LOCTEXT("DataTable_ExportJSONDialogTitle", "Export '{0}' as JSON..."), FText::FromString(*DataTable->GetName()));
205   Объявляет — const FString CurrentFilename = DataTable->AssetImportData->GetFirstFilename();
206   Объявляет — const FString FileTypes = TEXT("Data Table JSON (*.json)|*.json");
208   Объявляет — TArray<FString> OutFilenames;
209   Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(CurrentFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetBaseFilename(CurrentFilename) + TEXT(".json"), FileTypes, EFileDialogFlags::None, OutFilenames )
219   Если (OutFilenames.Num() > 0)
221     Вызывает FFileHelper::SaveStringToFile(DataTable->GetTableAsJSON(EDataTableExportFlags::UseJsonObjectsForStructs), *OutFilenames[0])
```

<a id="sym-170568"></a>

## MenuExtension_DataTable::ExecuteFindSourceFileInExplorer

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 226 · function

```
void MenuExtension_DataTable::ExecuteFindSourceFileInExplorer(const FToolMenuContext & InContext)
```

AST · строки 226–252

```
228 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
230 Объявляет — TArray<FString> ImportPaths;
231 Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
233   Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
234   Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&Asset, 1)
235   Если (const UAssetDefinition* AssetDefination = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Asset))
237     Вызывает AssetDefination->GetSourceFiles(GetSourceFilesArgs, [&ImportPaths](const FAssetSourceFilesResult& AssetImportInfo) { ImportPaths.Add(AssetImportInfo.FilePath); return true; })
245 Объявляет — TArray<FString> PotentialFileExtensions;
246 Вызывает PotentialFileExtensions.Add(TEXT(".xls"))
247 Вызывает PotentialFileExtensions.Add(TEXT(".xlsm"))
248 Вызывает PotentialFileExtensions.Add(TEXT(".csv"))
249 Вызывает PotentialFileExtensions.Add(TEXT(".json"))
251 Вызывает UE::AssetTools::ExecuteFindSourceFileInExplorer(ImportPaths, PotentialFileExtensions)
```

<a id="sym-170569"></a>

## MenuExtension_DataTable::ExecuteFindSourceFileInExplorer::__anonab2c03890202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 238 · function

```
MenuExtension_DataTable::ExecuteFindSourceFileInExplorer::__anonab2c03890202(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 238–241

```
237 Захват лямбды — [&ImportPaths]
239 Вызывает ImportPaths.Add(AssetImportInfo.FilePath)
240 Возвращает true
```

<a id="sym-170570"></a>

## MenuExtension_DataTable::CanExecuteFindSourceFileInExplorer

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 254 · function

```
bool MenuExtension_DataTable::CanExecuteFindSourceFileInExplorer(const FToolMenuContext & InContext)
```

AST · строки 254–280

```
256 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
258 Объявляет — TArray<FString> ImportPaths;
259 Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
261   Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
262   Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&Asset, 1)
263   Если (const UAssetDefinition* AssetDefination = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Asset))
265     Вызывает AssetDefination->GetSourceFiles(GetSourceFilesArgs, [&ImportPaths](const FAssetSourceFilesResult& AssetImportInfo) { ImportPaths.Add(AssetImportInfo.FilePath); return true; })
273 Объявляет — TArray<FString> PotentialFileExtensions;
274 Вызывает PotentialFileExtensions.Add(TEXT(".xls"))
275 Вызывает PotentialFileExtensions.Add(TEXT(".xlsm"))
276 Вызывает PotentialFileExtensions.Add(TEXT(".csv"))
277 Вызывает PotentialFileExtensions.Add(TEXT(".json"))
279 Возвращает UE::AssetTools::CanExecuteFindSourceFileInExplorer(ImportPaths, PotentialFileExtensions)
```

<a id="sym-170571"></a>

## MenuExtension_DataTable::CanExecuteFindSourceFileInExplorer::__anonab2c03890302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 266 · function

```
MenuExtension_DataTable::CanExecuteFindSourceFileInExplorer::__anonab2c03890302(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 266–269

```
265 Захват лямбды — [&ImportPaths]
267 Вызывает ImportPaths.Add(AssetImportInfo.FilePath)
268 Возвращает true
```

<a id="sym-170572"></a>

## MenuExtension_DataTable::__anonab2c03890402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 282 · function

```
MenuExtension_DataTable::__anonab2c03890402
```

Лямбда AST · строки 282–322

```
282 Захват лямбды — []
283 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDataTable::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("DataTable_ExportAsCSV", "Export as CSV"); const TAttribute<FText> ToolTip = LOCTEXT("DataTable_ExportAsCSVTooltip", "Export the data table as a file containing CSV data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsCSV); InSection.AddMenuEntry("DataTable_ExportAsCSV", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("DataTable_ExportAsJSON", "Export as JSON"); const TAttribute<FText> ToolTip = LOCTEXT("DataTable_ExportAsJSONTooltip", "Export the data table as a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON); InSection.AddMenuEntry("DataTable_ExportAsJSON", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("DataTable_OpenSourceData", "Open Source Data"); const TAttribute<FText> ToolTip = LOCTEXT("DataTable_OpenSourceDataTooltip", "Opens the data table's source data file in an external editor. It will search using the following extensions: .xls/.xlsm/.csv/.json"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda(&ExecuteFindSourceFileInExplorer); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteFindSourceFileInExplorer); InSection.AddMenuEntry("DataTable_OpenSourceData", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170573"></a>

## MenuExtension_DataTable::__anonab2c03890402::__anonab2c03890502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 284 · function

```
MenuExtension_DataTable::__anonab2c03890402::__anonab2c03890502()
```

Лямбда AST · строки 284–321

```
283 Захват лямбды — []
285 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
286 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDataTable::StaticClass());
288 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
289 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("DataTable_ExportAsCSV", "Export as CSV"); const TAttribute<FText> ToolTip = LOCTEXT("DataTable_ExportAsCSVTooltip", "Export the data table as a file containing CSV data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsCSV); InSection.AddMenuEntry("DataTable_ExportAsCSV", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("DataTable_ExportAsJSON", "Export as JSON"); const TAttribute<FText> ToolTip = LOCTEXT("DataTable_ExportAsJSONTooltip", "Export the data table as a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON); InSection.AddMenuEntry("DataTable_ExportAsJSON", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("DataTable_OpenSourceData", "Open Source Data"); const TAttribute<FText> ToolTip = LOCTEXT("DataTable_OpenSourceDataTooltip", "Opens the data table's source data file in an external editor. It will search using the following extensions: .xls/.xlsm/.csv/.json"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda(&ExecuteFindSourceFileInExplorer); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteFindSourceFileInExplorer); InSection.AddMenuEntry("DataTable_OpenSourceData", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170574"></a>

## MenuExtension_DataTable::__anonab2c03890402::__anonab2c03890502::__anonab2c03890602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_DataTable.cpp, строка 290 · function

```
MenuExtension_DataTable::__anonab2c03890402::__anonab2c03890502::__anonab2c03890602(FToolMenuSection& InSection)
```

Лямбда AST · строки 290–320

```
289 Захват лямбды — []
292 Объявляет — const TAttribute<FText> Label = LOCTEXT("DataTable_ExportAsCSV", "Export as CSV");
293 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DataTable_ExportAsCSVTooltip", "Export the data table as a file containing CSV data.");
294 Объявляет — const FSlateIcon Icon = FSlateIcon();
296 Объявляет — FToolUIAction UIAction;
297 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsCSV)
298 Вызывает InSection.AddMenuEntry("DataTable_ExportAsCSV", Label, ToolTip, Icon, UIAction)
302 Объявляет — const TAttribute<FText> Label = LOCTEXT("DataTable_ExportAsJSON", "Export as JSON");
303 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DataTable_ExportAsJSONTooltip", "Export the data table as a file containing JSON data.");
304 Объявляет — const FSlateIcon Icon = FSlateIcon();
306 Объявляет — FToolUIAction UIAction;
307 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON)
308 Вызывает InSection.AddMenuEntry("DataTable_ExportAsJSON", Label, ToolTip, Icon, UIAction)
311 Объявляет — const TAttribute<FText> Label = LOCTEXT("DataTable_OpenSourceData", "Open Source Data");
312 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DataTable_OpenSourceDataTooltip", "Opens the data table's source data file in an external editor. It will search using the following extensions: .xls/.xlsm/.csv/.json");
313 Объявляет — const FSlateIcon Icon = FSlateIcon();
315 Объявляет — FToolUIAction UIAction;
316 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda(&ExecuteFindSourceFileInExplorer)
317 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteFindSourceFileInExplorer)
318 Вызывает InSection.AddMenuEntry("DataTable_OpenSourceData", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170575"></a>

## MenuExtension_MirrorDataTable::ExecuteFindReplace

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.cpp, строка 20 · function

```
void MenuExtension_MirrorDataTable::ExecuteFindReplace(const FToolMenuContext & InContext)
```

AST · строки 20–29

```
22 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
24 Объявляет — FScopedTransaction Transaction(LOCTEXT("MirrorDataTable_FindReplace", "Update using Find Replace"));
25 Перебор — for (UMirrorDataTable* MirrorDataTable : CBContext->LoadSelectedObjects<UMirrorDataTable>())
27   Вызывает MirrorDataTable->UpdateFromFindReplaceExpressions(UMirrorDataTable::FFindReplaceOptions::UpdateExisting().WithNotification())
```

<a id="sym-170576"></a>

## MenuExtension_MirrorDataTable::__anon501350240102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.cpp, строка 31 · function

```
MenuExtension_MirrorDataTable::__anon501350240102
```

Лямбда AST · строки 31–52

```
31 Захват лямбды — []
32 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMirrorDataTable::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); { const TAttribute<FText> Label = LOCTEXT("MirrorDataTable_FindReplace", "Update using Find Replace"); const TAttribute<FText> ToolTip = LOCTEXT("MirrorDataTable_FindReplaceTooltip", "Updates existing mirror pairs and disables stale ones. Missing entries are not added."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindReplace); InSection.AddMenuEntry("MirrorDataTable_FindReplace", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-170577"></a>

## MenuExtension_MirrorDataTable::__anon501350240102::__anon501350240202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.cpp, строка 33 · function

```
MenuExtension_MirrorDataTable::__anon501350240102::__anon501350240202()
```

Лямбда AST · строки 33–51

```
32 Захват лямбды — []
34 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
35 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMirrorDataTable::StaticClass());
37 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
38 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); { const TAttribute<FText> Label = LOCTEXT("MirrorDataTable_FindReplace", "Update using Find Replace"); const TAttribute<FText> ToolTip = LOCTEXT("MirrorDataTable_FindReplaceTooltip", "Updates existing mirror pairs and disables stale ones. Missing entries are not added."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindReplace); InSection.AddMenuEntry("MirrorDataTable_FindReplace", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-170578"></a>

## MenuExtension_MirrorDataTable::__anon501350240102::__anon501350240202::__anon501350240302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.cpp, строка 39 · function

```
MenuExtension_MirrorDataTable::__anon501350240102::__anon501350240202::__anon501350240302(FToolMenuSection& InSection)
```

Лямбда AST · строки 39–50

```
38 Захват лямбды — []
40 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection);
42 Объявляет — const TAttribute<FText> Label = LOCTEXT("MirrorDataTable_FindReplace", "Update using Find Replace");
43 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MirrorDataTable_FindReplaceTooltip", "Updates existing mirror pairs and disables stale ones. Missing entries are not added.");
44 Объявляет — const FSlateIcon Icon = FSlateIcon();
46 Объявляет — FToolUIAction UIAction;
47 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteFindReplace)
48 Вызывает InSection.AddMenuEntry("MirrorDataTable_FindReplace", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170579"></a>

## UAssetDefinition_MirrorDataTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.h, строка 17 · function

```
FText UAssetDefinition_MirrorDataTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UMirrorDataTable", "FAssetTypeActions_MirrorDataTable", "Mirror Data Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("UMirrorDataTable", "FAssetTypeActions_MirrorDataTable", "Mirror Data Table")
```

<a id="sym-170580"></a>

## UAssetDefinition_MirrorDataTable::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MirrorDataTable::GetAssetClass() const
```

Возвращает результат UMirrorDataTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UMirrorDataTable::StaticClass()
```

<a id="sym-170581"></a>

## UAssetDefinition_MirrorDataTable::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MirrorDataTable::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation };
22 Возвращает Categories
```

<a id="sym-170582"></a>

## UAssetDefinition_MirrorDataTable::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Table/AssetDefinition_MirrorDataTable.h, строка 24 · function

```
bool UAssetDefinition_MirrorDataTable::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-170583"></a>

## UAssetDefinition_DataAsset::UAssetDefinition_DataAsset

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 19 · function

```
UAssetDefinition_DataAsset::UAssetDefinition_DataAsset()
```

Выполняет присваивание IncludeClassInFilter из EIncludeClassInFilter::Always. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в IncludeClassInFilter значение EIncludeClassInFilter::Always
```

<a id="sym-170584"></a>

## UAssetDefinition_DataAsset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 23 · function

```
FText UAssetDefinition_DataAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "DataAsset", "Data Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("AssetDefinition", "DataAsset", "Data Asset")
```

<a id="sym-170585"></a>

## UAssetDefinition_DataAsset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 24 · prototype

```
UE_API FText UAssetDefinition_DataAsset::GetAssetDisplayName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169925)

<a id="sym-170586"></a>

## UAssetDefinition_DataAsset::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 25 · function

```
FLinearColor UAssetDefinition_DataAsset::GetAssetColor() const
```

AST · строки 25–25

```
25 Возвращает FLinearColor(FColor(201, 29, 85))
```

<a id="sym-170587"></a>

## UAssetDefinition_DataAsset::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataAsset::GetAssetCategories() const
```

AST · строки 26–33

```
28 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "DataAsset_SubMenuData", "Data Asset"), ECategoryMenuType::Section) };
32 Возвращает Categories
```

<a id="sym-170588"></a>

## UAssetDefinition_DataAsset::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 35 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataAsset::GetAssetClass() const
```

Возвращает результат UDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает UDataAsset::StaticClass()
```

<a id="sym-170589"></a>

## UAssetDefinition_DataAsset::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 37 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_DataAsset::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169926)

<a id="sym-170590"></a>

## UAssetDefinition_DataAsset::CanMerge

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 39 · prototype

```
UE_API bool UAssetDefinition_DataAsset::CanMerge() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169927)

<a id="sym-170591"></a>

## UAssetDefinition_DataAsset::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 40 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_DataAsset::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169928)

<a id="sym-170592"></a>

## UAssetDefinition_DataAsset::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_DataAsset.h, строка 41 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_DataAsset::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169929)

<a id="sym-170593"></a>

## UAssetDefinition_Redirector::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_Redirector.h, строка 21 · function

```
FText UAssetDefinition_Redirector::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "Redirector", "Redirector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("AssetDefinition", "Redirector", "Redirector")
```

<a id="sym-170594"></a>

## UAssetDefinition_Redirector::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_Redirector.h, строка 22 · function

```
FLinearColor UAssetDefinition_Redirector::GetAssetColor() const
```

AST · строки 22–22

```
22 Возвращает FLinearColor(FColor(128, 128, 128))
```

<a id="sym-170595"></a>

## UAssetDefinition_Redirector::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_Redirector.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Redirector::GetAssetClass() const
```

Возвращает результат UObjectRedirector::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает UObjectRedirector::StaticClass()
```

<a id="sym-170596"></a>

## UAssetDefinition_Redirector::ActivateAssets

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_Redirector.h, строка 24 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_Redirector::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170141)

<a id="sym-170597"></a>

## UAssetDefinition_World::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 26 · function

```
FText UAssetDefinition_World::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_World", "Level". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_World", "Level")
```

<a id="sym-170598"></a>

## UAssetDefinition_World::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 27 · function

```
FLinearColor UAssetDefinition_World::GetAssetColor() const
```

AST · строки 27–27

```
27 Возвращает FAppStyle::Get().GetColor("LevelEditor.AssetColor")
```

<a id="sym-170599"></a>

## UAssetDefinition_World::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 28 · function

```
TSoftClassPtr<UObject> UAssetDefinition_World::GetAssetClass() const
```

Возвращает результат UWorld::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает UWorld::StaticClass()
```

<a id="sym-170600"></a>

## UAssetDefinition_World::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 29 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition_World::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170380)

<a id="sym-170601"></a>

## UAssetDefinition_World::PrepareToActivateAssets

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 31 · prototype

```
UE_API TArray<FAssetData> UAssetDefinition_World::PrepareToActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170381)

<a id="sym-170602"></a>

## UAssetDefinition_World::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 32 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_World::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170382)

<a id="sym-170603"></a>

## UAssetDefinition_World::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 33 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_World::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170383)

<a id="sym-170604"></a>

## UAssetDefinition_World::CanRename

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 35 · prototype

```
UE_API FAssetSupportResponse UAssetDefinition_World::CanRename(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170387)

<a id="sym-170605"></a>

## UAssetDefinition_World::CanDuplicate

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 36 · prototype

```
UE_API FAssetSupportResponse UAssetDefinition_World::CanDuplicate(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170388)

<a id="sym-170606"></a>

## UAssetDefinition_World::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 38 · prototype

```
UE_API UThumbnailInfo * UAssetDefinition_World::LoadThumbnailInfo(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170386)

<a id="sym-170607"></a>

## UAssetDefinition_World::IsPartitionWorldInUse

Plugins/Editor/EngineAssetDefinitions/Source/Public/AssetDefinition_World.h, строка 42 · prototype

```
UE_API bool UAssetDefinition_World::IsPartitionWorldInUse(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170389)

<a id="sym-170608"></a>

## UAssetDefinition_Blueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 22 · function

```
FText UAssetDefinition_Blueprint::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Blueprint", "Blueprint Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Blueprint", "Blueprint Class")
```

<a id="sym-170609"></a>

## UAssetDefinition_Blueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 23 · prototype

```
FText UAssetDefinition_Blueprint::GetAssetDisplayName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170482)

<a id="sym-170610"></a>

## UAssetDefinition_Blueprint::GetAssetDescription

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 24 · prototype

```
FText UAssetDefinition_Blueprint::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170483)

<a id="sym-170611"></a>

## UAssetDefinition_Blueprint::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 25 · function

```
FLinearColor UAssetDefinition_Blueprint::GetAssetColor() const
```

AST · строки 25–25

```
25 Возвращает FLinearColor(FColor( 63, 126, 255 ))
```

<a id="sym-170612"></a>

## UAssetDefinition_Blueprint::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 26 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Blueprint::GetAssetClass() const
```

Возвращает результат UBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает UBlueprint::StaticClass()
```

<a id="sym-170613"></a>

## UAssetDefinition_Blueprint::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Blueprint::GetAssetCategories() const
```

AST · строки 27–31

```
29 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic, EAssetCategoryPaths::Blueprint };
30 Возвращает Categories
```

<a id="sym-170614"></a>

## UAssetDefinition_Blueprint::CanMerge

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 33 · function

```
bool UAssetDefinition_Blueprint::CanMerge() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-170615"></a>

## UAssetDefinition_Blueprint::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 34 · prototype

```
EAssetCommandResult UAssetDefinition_Blueprint::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170484)

<a id="sym-170616"></a>

## UAssetDefinition_Blueprint::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 35 · prototype

```
EAssetCommandResult UAssetDefinition_Blueprint::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170485)

<a id="sym-170617"></a>

## UAssetDefinition_Blueprint::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 37 · prototype

```
EAssetCommandResult UAssetDefinition_Blueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170487)

<a id="sym-170618"></a>

## UAssetDefinition_Blueprint::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 39 · prototype

```
UThumbnailInfo * UAssetDefinition_Blueprint::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170488)

<a id="sym-170619"></a>

## UAssetDefinition_Blueprint::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 40 · prototype

```
EAssetCommandResult UAssetDefinition_Blueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170489)

<a id="sym-170620"></a>

## UAssetDefinition_Blueprint::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 44 · prototype

```
TWeakPtr<IClassTypeActions> UAssetDefinition_Blueprint::GetClassTypeActions(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170490)

Комментарий исходника

```
UAssetDefinition_ClassTypeBase Implementation
```

<a id="sym-170621"></a>

## UAssetDefinition_Blueprint::GetFactoryForBlueprintType

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_Blueprint.h, строка 48 · prototype

```
UFactory * UAssetDefinition_Blueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170491)

<a id="sym-170622"></a>

## UAssetDefinition_ClassTypeBase::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_ClassTypeBase.h, строка 19 · function

```
FAssetSupportResponse UAssetDefinition_ClassTypeBase::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-170623"></a>

## UAssetDefinition_ClassTypeBase::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_ClassTypeBase.h, строка 23 · prototype

```
TSharedPtr<class SWidget> UAssetDefinition_ClassTypeBase::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170534)

<a id="sym-170624"></a>

## UAssetDefinition_ClassTypeBase::GetClassTypeActions

Plugins/Editor/EngineAssetDefinitions/Source/Public/Script/AssetDefinition_ClassTypeBase.h, строка 27 · function

```
TWeakPtr<IClassTypeActions> UAssetDefinition_ClassTypeBase::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 27–30

```
29 Возвращает TWeakPtr<IClassTypeActions>()
```

<a id="sym-170625"></a>

## UAssetDefinition_DataTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 19 · function

```
FText UAssetDefinition_DataTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DataTable", "Data Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DataTable", "Data Table")
```

<a id="sym-170626"></a>

## UAssetDefinition_DataTable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 20 · prototype

```
UE_API FText UAssetDefinition_DataTable::GetAssetDisplayName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170562)

<a id="sym-170627"></a>

## UAssetDefinition_DataTable::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 21 · function

```
FLinearColor UAssetDefinition_DataTable::GetAssetColor() const
```

AST · строки 21–21

```
21 Возвращает FLinearColor(FColor(62, 140, 35))
```

<a id="sym-170628"></a>

## UAssetDefinition_DataTable::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataTable::GetAssetClass() const
```

Возвращает результат UDataTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UDataTable::StaticClass()
```

<a id="sym-170629"></a>

## UAssetDefinition_DataTable::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataTable::GetAssetCategories() const
```

AST · строки 23–27

```
25 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "DataTable", "Data Table"), ECategoryMenuType::Section) };
26 Возвращает Categories
```

<a id="sym-170630"></a>

## UAssetDefinition_DataTable::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 28 · function

```
bool UAssetDefinition_DataTable::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-170631"></a>

## UAssetDefinition_DataTable::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 29 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_DataTable::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170563)

<a id="sym-170632"></a>

## UAssetDefinition_DataTable::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Public/Table/AssetDefinition_DataTable.h, строка 30 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_DataTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170565)

<a id="sym-170633"></a>

## UAudioCurveSourceComponent::UAudioCurveSourceComponent

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 9 · function

```
UAudioCurveSourceComponent::UAudioCurveSourceComponent()
```

AST · строки 9–31

```
11 Вызывает OnAudioPlaybackPercentNative.AddUObject(this, &UAudioCurveSourceComponent::HandlePlaybackPercent)
13 Записывает в PrimaryComponentTick.bCanEverTick значение true
14 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
16 Объявляет — static FName DefaultSourceBindingName(TEXT("Default"));
17 Записывает в CurveSourceBindingName значение DefaultSourceBindingName
19 Записывает в CachedCurveEvalTime значение 0.0f
20 Записывает в CachedSyncPreRoll значение 0.0f
21 Записывает в CachedStartTime значение 0.0f
22 Записывает в CachedFadeInDuration значение 0.0f
23 Записывает в CachedFadeVolumeLevel значение 1.0f
24 Записывает в CachedDuration значение 0.0f
25 Записывает в bCachedLooping значение false
26 Записывает в CachedFadeType значение EAudioFaderCurve::Linear
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Записывает в bVisualizeComponent значение false
```

<a id="sym-170634"></a>

## UAudioCurveSourceComponent::CacheCurveData

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 33 · function

```
void UAudioCurveSourceComponent::CacheCurveData()
```

AST · строки 33–58

```
35 Записывает в CachedCurveTable значение nullptr
36 Записывает в CachedCurveEvalTime значение 0.0f
37 Записывает в CachedSyncPreRoll значение 0.0f
38 Записывает в CachedDuration значение 0.0f
39 Записывает в bCachedLooping значение false
44 Если (UCurveTable* CurveData = Sound ? Sound->GetCurveData() : nullptr)
46   Записывает в CachedCurveTable значение CurveData
49   Объявляет — static const FName AudioSyncCurve(TEXT("Audio"));
50   Если (FRealCurve* Curve = CurveData->FindCurve(AudioSyncCurve, FString(), false))
52     Записывает в CachedSyncPreRoll значение Curve->GetKeyTime(Curve->GetFirstKeyHandle())
55   Записывает в CachedDuration значение Sound->Duration
56   Записывает в bCachedLooping значение Sound->IsLooping()
```

<a id="sym-170635"></a>

## UAudioCurveSourceComponent::FadeIn

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 60 · function

```
void UAudioCurveSourceComponent::FadeIn(float FadeInDuration,float FadeVolumeLevel,float StartTime,const EAudioFaderCurve FadeType)
```

AST · строки 60–82

```
62 Вызывает CacheCurveData()
64 Если (CachedSyncPreRoll <= 0.0f)
66   Объявляет — PlayInternalRequestData PlayData;
67   Записывает в PlayData.StartTime значение StartTime
68   Записывает в PlayData.FadeInDuration значение FadeInDuration
69   Записывает в PlayData.FadeVolumeLevel значение FadeVolumeLevel
70   Записывает в PlayData.FadeCurve значение FadeType
72   Вызывает PlayInternal(PlayData)
74 Иначе
76   Записывает в CachedFadeInDuration значение FadeInDuration
77   Записывает в CachedFadeVolumeLevel значение FadeVolumeLevel
78   Записывает в CachedStartTime значение StartTime
79   Записывает в CachedFadeType значение FadeType
80   Записывает в Delay значение 0.0f
```

<a id="sym-170636"></a>

## UAudioCurveSourceComponent::FadeOut

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 84 · function

```
void UAudioCurveSourceComponent::FadeOut(float FadeOutDuration,float FadeVolumeLevel,const EAudioFaderCurve FadeType)
```

AST · строки 84–97

```
86 Если (Delay < CachedSyncPreRoll)
88   Записывает в CachedCurveTable значение nullptr
89   Записывает в CachedCurveEvalTime значение 0.0f
90   Записывает в CachedSyncPreRoll значение 0.0f
91   Записывает в Delay значение 0.0f
93 Иначе
95   Вызывает Super::FadeOut(FadeOutDuration, FadeVolumeLevel, FadeType)
```

<a id="sym-170637"></a>

## UAudioCurveSourceComponent::Play

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 99 · function

```
void UAudioCurveSourceComponent::Play(float StartTime)
```

AST · строки 99–117

```
101 Вызывает CacheCurveData()
103 Если (CachedSyncPreRoll <= 0.0f)
105   Объявляет — PlayInternalRequestData PlayData;
106   Записывает в PlayData.StartTime значение StartTime
108   Вызывает PlayInternal(PlayData)
110 Иначе
112   Записывает в CachedFadeInDuration значение 0.0f
113   Записывает в CachedFadeVolumeLevel значение 1.0f
114   Записывает в CachedStartTime значение 0.0f
115   Записывает в Delay значение 0.0f
```

<a id="sym-170638"></a>

## UAudioCurveSourceComponent::Stop

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 119 · function

```
void UAudioCurveSourceComponent::Stop()
```

AST · строки 119–132

```
121 Если (Delay < CachedSyncPreRoll)
123   Записывает в CachedCurveTable значение nullptr
124   Записывает в CachedCurveEvalTime значение 0.0f
125   Записывает в CachedSyncPreRoll значение 0.0f
126   Записывает в Delay значение 0.0f
128 Иначе
130   Вызывает Super::Stop()
```

<a id="sym-170639"></a>

## UAudioCurveSourceComponent::IsPlaying

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 134 · function

```
bool UAudioCurveSourceComponent::IsPlaying() const
```

AST · строки 134–137

```
136 Возвращает Delay < CachedSyncPreRoll || Super::IsPlaying()
```

<a id="sym-170640"></a>

## UAudioCurveSourceComponent::TickComponent

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 139 · function

```
void UAudioCurveSourceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 139–157

```
141 Объявляет — const float OldDelay = Delay;
142 Записывает в Delay значение FMath::Min(Delay + DeltaTime, CachedSyncPreRoll)
143 Если (OldDelay < CachedSyncPreRoll && Delay >= CachedSyncPreRoll)
145   Объявляет — PlayInternalRequestData PlayData;
146   Записывает в PlayData.StartTime значение CachedStartTime
147   Записывает в PlayData.FadeInDuration значение CachedFadeInDuration
148   Записывает в PlayData.FadeVolumeLevel значение CachedFadeVolumeLevel
149   Записывает в PlayData.FadeCurve значение CachedFadeType
151   Вызывает PlayInternal(PlayData)
153 Иначе
153   Если (Delay < CachedSyncPreRoll)
155     Записывает в CachedCurveEvalTime значение Delay
```

<a id="sym-170641"></a>

## UAudioCurveSourceComponent::HandlePlaybackPercent

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 159 · function

```
void UAudioCurveSourceComponent::HandlePlaybackPercent(const UAudioComponent * InComponent,const USoundWave * InSoundWave,const float InPlaybackPercentage)
```

AST · строки 159–165

```
161 Записывает в CachedCurveTable значение InSoundWave->GetCurveData()
162 Записывает в CachedDuration значение InSoundWave->Duration
163 Записывает в CachedCurveEvalTime значение CurveSyncOffset + Delay + (InPlaybackPercentage * InSoundWave->Duration)
164 Записывает в bCachedLooping значение const_cast<USoundWave*>(InSoundWave)->IsLooping()
```

<a id="sym-170642"></a>

## UAudioCurveSourceComponent::GetBindingName_Implementation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 167 · function

```
FName UAudioCurveSourceComponent::GetBindingName_Implementation() const
```

AST · строки 167–170

```
169 Возвращает CurveSourceBindingName
```

<a id="sym-170643"></a>

## UAudioCurveSourceComponent::GetCurveValue_Implementation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 172 · function

```
float UAudioCurveSourceComponent::GetCurveValue_Implementation(FName CurveName) const
```

AST · строки 172–187

```
174 Если (IsPlaying())
176   Объявляет — UCurveTable* CurveTable = CachedCurveTable.Get();
177   Если (CurveTable)
179     Если (FRealCurve* Curve = CurveTable->FindCurve(CurveName, FString(), false))
181       Возвращает Curve->Eval(CachedCurveEvalTime)
186 Возвращает 0.0f
```

<a id="sym-170644"></a>

## UAudioCurveSourceComponent::GetCurves_Implementation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/AudioCurveSourceComponent.cpp, строка 189 · function

```
void UAudioCurveSourceComponent::GetCurves_Implementation(TArray<FNamedCurveValue> & OutCurve) const
```

AST · строки 189–221

```
191 Если (IsPlaying())
193   Объявляет — UCurveTable* CurveTable = CachedCurveTable.Get();
194   Если (CurveTable)
196     Вызывает OutCurve.Reset(CurveTable->GetRowMap().Num())
198     Если (bCachedLooping && CachedSyncPreRoll > 0.0f && Delay >= CachedSyncPreRoll && CachedCurveEvalTime >= CachedDuration - CachedSyncPreRoll)
202       Цикл — for (auto Iter = CurveTable->GetRowMap().CreateConstIterator(); Iter; ++Iter)
204         Объявляет — FRealCurve* Curve = Iter.Value();
206         Объявляет — float StandardValue = Curve->Eval(CachedCurveEvalTime);
207         Объявляет — float LoopedValue = Curve->Eval(FMath::Fmod(CachedCurveEvalTime, CachedDuration));
209         Вызывает OutCurve.Add({ Iter.Key(), FMath::Max(StandardValue, LoopedValue) })
212     Иначе
214       Цикл — for (auto Iter = CurveTable->GetRowMap().CreateConstIterator(); Iter; ++Iter)
216         Вызывает OutCurve.Add({ Iter.Key(), Iter.Value()->Eval(CachedCurveEvalTime) })
```

<a id="sym-170645"></a>

## IMPLEMENT_MODULE

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/FacialAnimationModule.cpp, строка 6 · function

```
IMPLEMENT_MODULE(FFacialAnimationModule,FacialAnimation)
```

Границы Ctags · строки 6–10

```
9 Пустое тело функции.
```

<a id="sym-170646"></a>

## FFacialAnimationModule::ShutdownModule

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/FacialAnimationModule.cpp, строка 12 · function

```
void FFacialAnimationModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-170647"></a>

## FFacialAnimationModule::StartupModule

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/FacialAnimationModule.h, строка 11 · prototype

```
void FFacialAnimationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-170648"></a>

## FFacialAnimationModule::ShutdownModule

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Private/FacialAnimationModule.h, строка 12 · prototype

```
void FFacialAnimationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0171.md#sym-170646)

<a id="sym-170649"></a>

## UAudioCurveSourceComponent::UAudioCurveSourceComponent

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 24 · prototype

```
UE_API UAudioCurveSourceComponent::UAudioCurveSourceComponent()
```

[Разбор связанной реализации](symbols-0171.md#sym-170633)

<a id="sym-170650"></a>

## UAudioCurveSourceComponent::TickComponent

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 39 · prototype

```
UE_API void UAudioCurveSourceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0171.md#sym-170640)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-170651"></a>

## UAudioCurveSourceComponent::FadeIn

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 42 · prototype

```
UE_API void UAudioCurveSourceComponent::FadeIn(float FadeInDuration,float FadeVolumeLevel=1.0f,float StartTime=0.0f,const EAudioFaderCurve FadeType=EAudioFaderCurve::Linear)
```

[Разбор связанной реализации](symbols-0171.md#sym-170635)

Комментарий исходника

```
UAudioComponent interface
```

<a id="sym-170652"></a>

## UAudioCurveSourceComponent::FadeOut

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 43 · prototype

```
UE_API void UAudioCurveSourceComponent::FadeOut(float FadeOutDuration,float FadeVolumeLevel,const EAudioFaderCurve FadeType=EAudioFaderCurve::Linear)
```

[Разбор связанной реализации](symbols-0171.md#sym-170636)

<a id="sym-170653"></a>

## UAudioCurveSourceComponent::Play

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 44 · prototype

```
UE_API void UAudioCurveSourceComponent::Play(float StartTime=0.0f)
```

[Разбор связанной реализации](symbols-0171.md#sym-170637)

<a id="sym-170654"></a>

## UAudioCurveSourceComponent::Stop

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 45 · prototype

```
UE_API void UAudioCurveSourceComponent::Stop()
```

[Разбор связанной реализации](symbols-0171.md#sym-170638)

<a id="sym-170655"></a>

## UAudioCurveSourceComponent::IsPlaying

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 46 · prototype

```
UE_API bool UAudioCurveSourceComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170639)

<a id="sym-170656"></a>

## UAudioCurveSourceComponent::GetBindingName_Implementation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 49 · prototype

```
UE_API FName UAudioCurveSourceComponent::GetBindingName_Implementation() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170642)

Комментарий исходника

```
ICurveSourceInterface interface
```

<a id="sym-170657"></a>

## UAudioCurveSourceComponent::GetCurveValue_Implementation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 50 · prototype

```
UE_API float UAudioCurveSourceComponent::GetCurveValue_Implementation(FName CurveName) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170643)

<a id="sym-170658"></a>

## UAudioCurveSourceComponent::GetCurves_Implementation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 51 · prototype

```
UE_API void UAudioCurveSourceComponent::GetCurves_Implementation(TArray<FNamedCurveValue> & OutCurve) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170644)

<a id="sym-170659"></a>

## UAudioCurveSourceComponent::CacheCurveData

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 55 · prototype

```
void UAudioCurveSourceComponent::CacheCurveData()
```

[Разбор связанной реализации](symbols-0171.md#sym-170634)

Комментарий исходника

```
Cache the curve parameters when playing back
```

<a id="sym-170660"></a>

## UAudioCurveSourceComponent::HandlePlaybackPercent

Plugins/Editor/FacialAnimation/Source/FacialAnimation/Public/AudioCurveSourceComponent.h, строка 58 · prototype

```
void UAudioCurveSourceComponent::HandlePlaybackPercent(const UAudioComponent * InComponent,const USoundWave * InSoundWave,const float InPlaybackPercentage)
```

[Разбор связанной реализации](symbols-0171.md#sym-170641)

Комментарий исходника

```
Internal handling of playback percentage
```

<a id="sym-170661"></a>

## UFacialAnimationBulkImporterSettings::PostEditChangeProperty

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationBulkImporterSettings.cpp, строка 7 · function

```
void UFacialAnimationBulkImporterSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает SaveConfig()
```

<a id="sym-170662"></a>

## UFacialAnimationBulkImporterSettings::PostEditChangeProperty

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationBulkImporterSettings.h, строка 14 · prototype

```
void UFacialAnimationBulkImporterSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0171.md#sym-170661)

Комментарий исходника

```
UObject interface
```

<a id="sym-170663"></a>

## IMPLEMENT_MODULE

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FFacialAnimationEditorModule,FacialAnimationEditor) const
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-170664"></a>

## CreatePersonaPreviewAudioComponent

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.cpp, строка 20 · function

```
void CreatePersonaPreviewAudioComponent(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 20–34

```
22 Если (AActor* Actor = InPreviewScene->GetActor())
25   Объявляет — UAudioCurveSourceComponent* AudioCurveSourceComponent = NewObject<UAudioCurveSourceComponent>(Actor);
26   Записывает в AudioCurveSourceComponent->bPreviewComponent значение true
27   Записывает в AudioCurveSourceComponent->bAlwaysPlay значение true
28   Записывает в AudioCurveSourceComponent->bIsPreviewSound значение true
29   Записывает в AudioCurveSourceComponent->bIsUISound значение true
30   Записывает в AudioCurveSourceComponent->CurveSourceBindingName значение ICurveSourceInterface::DefaultBinding
32   Вызывает InPreviewScene->AddComponent(AudioCurveSourceComponent, FTransform::Identity)
```

<a id="sym-170665"></a>

## FFacialAnimationEditorModule::HandleModulesChanged

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.cpp, строка 36 · function

```
void FFacialAnimationEditorModule::HandleModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

AST · строки 36–43

```
38 Если (InModuleName == TEXT("Persona") && InModuleChangeReason == EModuleChangeReason::ModuleLoaded)
40   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>(TEXT("Persona"));
41   Записывает в OnPreviewSceneCreatedDelegate значение PersonaModule.OnPreviewSceneCreated().AddStatic(&CreatePersonaPreviewAudioComponent)
```

<a id="sym-170666"></a>

## FFacialAnimationEditorModule::StartupModule

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.cpp, строка 45 · function

```
void FFacialAnimationEditorModule::StartupModule()
```

AST · строки 45–76

```
47 Вызывает GetMutableDefault<UFacialAnimationBulkImporterSettings>()->LoadConfig()
49 Операция — struct Local { static TSharedRef<SDockTab> SpawnFacialAnimationBulkImporterTab(const FSpawnTabArgs& SpawnTabArgs) { const TSharedRef<SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::NomadTab); Tab->SetContent(SNew(SFacialAnimationBulkImporter)); return Tab; } }
63 Если (GetDefault<UEditorExperimentalSettings>()->bFacialAnimationImporter)
66   Объявляет — FTabSpawnerEntry& TabSpawner = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FacialAnimationBulkImporterTabName, FOnSpawnTab::CreateStatic(&Local::SpawnFacialAnimationBulkImporterTab)) .SetDisplayName(LOCTEXT("FacialAnimationBulkImporterTabTitle", "Facial Anim Importer")) .SetTooltipText(LOCTEXT("FacialAnimationBulkImporterTooltipText", "Open the Facial Animation Bulk Importer tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons..Import"));
73   Записывает в OnModulesChangedDelegate значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FFacialAnimationEditorModule::HandleModulesChanged)
```

<a id="sym-170667"></a>

## FFacialAnimationEditorModule::StartupModule::Local::SpawnFacialAnimationBulkImporterTab

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.cpp, строка 51 · function

```
TSharedRef<SDockTab> FFacialAnimationEditorModule::StartupModule::Local::SpawnFacialAnimationBulkImporterTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 51–60

```
53 Объявляет — const TSharedRef<SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
57 Вызывает Tab->SetContent(SNew(SFacialAnimationBulkImporter))
59 Возвращает Tab
```

<a id="sym-170668"></a>

## FFacialAnimationEditorModule::ShutdownModule

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.cpp, строка 78 · function

```
void FFacialAnimationEditorModule::ShutdownModule()
```

AST · строки 78–92

```
80 Объявляет — FPersonaModule* PersonaModule = FModuleManager::GetModulePtr<FPersonaModule>(TEXT("Persona"));
81 Если (PersonaModule && OnPreviewSceneCreatedDelegate.IsValid())
83   Вызывает PersonaModule->OnPreviewSceneCreated().Remove(OnPreviewSceneCreatedDelegate)
86 Если (OnModulesChangedDelegate.IsValid())
88   Вызывает FModuleManager::Get().OnModulesChanged().Remove(OnModulesChangedDelegate)
91 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(FacialAnimationBulkImporterTabName)
```

<a id="sym-170669"></a>

## FFacialAnimationEditorModule::StartupModule

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.h, строка 12 · prototype

```
void FFacialAnimationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0171.md#sym-170666)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-170670"></a>

## FFacialAnimationEditorModule::ShutdownModule

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.h, строка 13 · prototype

```
void FFacialAnimationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0171.md#sym-170668)

<a id="sym-170671"></a>

## FFacialAnimationEditorModule::HandleModulesChanged

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationEditorModule.h, строка 17 · prototype

```
void FFacialAnimationEditorModule::HandleModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

[Разбор связанной реализации](symbols-0171.md#sym-170665)

Комментарий исходника

```
Handle modules being loaded/unloaded
```

<a id="sym-170672"></a>

## FFacialAnimationImportItem::Import

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationImportItem.cpp, строка 19 · function

```
bool FFacialAnimationImportItem::Import()
```

AST · строки 19–27

```
21 Если (!FbxFile.IsEmpty() && !WaveFile.IsEmpty())
23   Возвращает ImportCurvesEmbeddedInSoundWave()
26 Возвращает false
```

<a id="sym-170673"></a>

## FFacialAnimationImportItem::ImportSoundWave

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationImportItem.cpp, строка 29 · function

```
USoundWave * FFacialAnimationImportItem::ImportSoundWave(const FString & InSoundWavePackageName,const FString & InSoundWaveAssetName,const FString & InWavFilename) const
```

AST · строки 29–71

```
32 Объявляет — UPackage* const SoundWavePackage = CreatePackage(*InSoundWavePackageName);
33 Если (!SoundWavePackage)
35   Вызывает FMessageLog("Import").Error(FText::Format(LOCTEXT("SoundWavePackageError", "Failed to create a sound wave package '{0}'."), FText::FromString(InSoundWavePackageName)))
36   Возвращает nullptr
40 Вызывает SoundWavePackage->FullyLoad()
43 Объявляет — USoundFactory* SoundWaveFactory = NewObject<USoundFactory>();
44 Вызывает SoundWaveFactory->SuppressImportDialogs()
47 Объявляет — USoundWave* const SoundWave = ImportObject<USoundWave>(SoundWavePackage, *InSoundWaveAssetName, RF_Public | RF_Standalone, *InWavFilename, nullptr, SoundWaveFactory);
48 Если (!SoundWave)
50   Вызывает FMessageLog("Import").Error(FText::Format(LOCTEXT("SoundWaveImportError", "Failed to import the sound wave asset '{0}.{1}' from '{2}'"), FText::FromString(InSoundWavePackageName), FText::FromString(InSoundWaveAssetName), FText::FromString(InWavFilename)))
51   Возвращает nullptr
56 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
57 Если (TPM)
59   Объявляет — const TArray<ITargetPlatform*>& Platforms = TPM->GetActiveTargetPlatforms();
60   Перебор — for (ITargetPlatform* Platform : Platforms)
62     Вызывает SoundWave->GetCompressedData(Platform->GetWaveFormat(SoundWave))
67 Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
68 Вызывает AssetRegistry.AssetCreated(SoundWave)
70 Возвращает SoundWave
```

<a id="sym-170674"></a>

## FFacialAnimationImportItem::ImportCurvesEmbeddedInSoundWave

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/FacialAnimationImportItem.cpp, строка 73 · function

```
bool FFacialAnimationImportItem::ImportCurvesEmbeddedInSoundWave()
```

AST · строки 73–100

```
76 Объявляет — USoundWave* const SoundWave = ImportSoundWave(TargetPackageName, TargetAssetName, WaveFile);
77 Если (SoundWave)
80   Объявляет — static const FName InternalCurveTableName("InternalCurveTable");
81   Объявляет — UCurveTable* NewCurveTable = NewObject<UCurveTable>(SoundWave, InternalCurveTableName);
82   Вызывает NewCurveTable->ClearFlags(RF_Public | RF_Standalone)
83   Вызывает NewCurveTable->SetFlags(NewCurveTable->GetFlags() | RF_Transactional)
84   Вызывает SoundWave->SetCurveData(NewCurveTable)
85   Вызывает SoundWave->SetInternalCurveData(NewCurveTable)
88   Объявляет — float PreRollTime = 0.0f;
89   Если (FbxAnimUtils::ImportCurveTableFromNode(FbxFile, GetDefault<UFacialAnimationBulkImporterSettings>()->CurveNodeName, NewCurveTable, PreRollTime))
92     Объявляет — FRichCurve& AudioCurve = NewCurveTable->AddRichCurve(TEXT("Audio"));
93     Вызывает AudioCurve.AddKey(PreRollTime, 1.0f)
95     Возвращает true
99 Возвращает false
```

<a id="sym-170675"></a>

## SFacialAnimationBulkImporter::Construct

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.cpp, строка 20 · function

```
void SFacialAnimationBulkImporter::Construct(const FArguments & InArgs)
```

AST · строки 20–55

```
22 Объявляет — FDetailsViewArgs DetailsViewArgs;
23 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
25 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
26 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
27 Вызывает DetailsView->SetObject(GetMutableDefault<UFacialAnimationBulkImporterSettings>())
29 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(4.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) .IsEnabled(this, &SFacialAnimationBulkImporter::IsImportButtonEnabled) .OnClicked(this, &SFacialAnimationBulkImporter::HandleImportClicked) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Text(LOCTEXT("ImportAllButton", "Import All")) ] ] ]
```

<a id="sym-170676"></a>

## SFacialAnimationBulkImporter::IsImportButtonEnabled

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.cpp, строка 57 · function

```
bool SFacialAnimationBulkImporter::IsImportButtonEnabled() const
```

AST · строки 57–61

```
59 Объявляет — const UFacialAnimationBulkImporterSettings* FacialAnimationBulkImporterSettings = GetDefault<UFacialAnimationBulkImporterSettings>();
60 Возвращает !FacialAnimationBulkImporterSettings->SourceImportPath.Path.IsEmpty() && !FacialAnimationBulkImporterSettings->TargetImportPath.Path.IsEmpty()
```

<a id="sym-170677"></a>

## SFacialAnimationBulkImporter::HandleImportClicked

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.cpp, строка 63 · function

```
FReply SFacialAnimationBulkImporter::HandleImportClicked()
```

AST · строки 63–119

```
66 Операция — struct FFbxVisitor : public IPlatformFile::FDirectoryVisitor { virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (!bIsDirectory) { FString FbxFilename(FilenameOrDirectory); if (FPaths::GetExtension(FbxFilename).Equals(TEXT("FBX"), ESearchCase::IgnoreCase)) { // check for counterpart wave file FString WaveFilename = FPaths::ChangeExtension(FbxFilename, TEXT("WAV")); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); if (!PlatformFile.FileExists(*WaveFilename)) { // no wave file so clear it out, this will be a standalone animation WaveFilename.Empty(); } // build target package/asset name FString TargetAssetName = FPaths::GetBaseFilename(FbxFilename); const UFacialAnimationBulkImporterSettings* FacialAnimationBulkImporterSettings = GetDefault<UFacialAnimationBulkImporterSettings>(); FString CurrentDirectory = FPaths::GetPath(FbxFilename); FString PartialPath = CurrentDirectory.RightChop(FacialAnimationBulkImporterSettings->SourceImportPath.Path.Len()); FString TargetPackageName = FacialAnimationBulkImporterSettings->TargetImportPath.Path / PartialPath / TargetAssetName; FString Filename; if (FPackageName::TryConvertLongPackageNameToFilename(TargetPackageName, Filename)) { ItemsToImport.Add({ FbxFilename, WaveFilename, TargetPackageName, TargetAssetName }); } } } return true; } TArray<FFacialAnimationImportItem> ItemsToImport; }
106 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
108 Объявляет — FFbxVisitor Visitor;
109 Вызывает PlatformFile.IterateDirectoryRecursively(*GetDefault<UFacialAnimationBulkImporterSettings>()->SourceImportPath.Path, Visitor)
113 Перебор — for (FFacialAnimationImportItem& ImportItem : Visitor.ItemsToImport)
115   Вызывает ImportItem.Import()
118 Возвращает FReply::Handled()
```

<a id="sym-170678"></a>

## SFacialAnimationBulkImporter::HandleImportClicked::FFbxVisitor::Visit

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.cpp, строка 68 · function

```
bool SFacialAnimationBulkImporter::HandleImportClicked::FFbxVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 68–101

```
70 Если (!bIsDirectory)
72   Объявляет — FString FbxFilename(FilenameOrDirectory);
73   Если (FPaths::GetExtension(FbxFilename).Equals(TEXT("FBX"), ESearchCase::IgnoreCase))
76     Объявляет — FString WaveFilename = FPaths::ChangeExtension(FbxFilename, TEXT("WAV"));
78     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
79     Если (!PlatformFile.FileExists(*WaveFilename))
82       Вызывает WaveFilename.Empty()
86     Объявляет — FString TargetAssetName = FPaths::GetBaseFilename(FbxFilename);
88     Объявляет — const UFacialAnimationBulkImporterSettings* FacialAnimationBulkImporterSettings = GetDefault<UFacialAnimationBulkImporterSettings>();
89     Объявляет — FString CurrentDirectory = FPaths::GetPath(FbxFilename);
90     Объявляет — FString PartialPath = CurrentDirectory.RightChop(FacialAnimationBulkImporterSettings->SourceImportPath.Path.Len());
91     Объявляет — FString TargetPackageName = FacialAnimationBulkImporterSettings->TargetImportPath.Path / PartialPath / TargetAssetName;
93     Объявляет — FString Filename;
94     Если (FPackageName::TryConvertLongPackageNameToFilename(TargetPackageName, Filename))
96       Вызывает ItemsToImport.Add({ FbxFilename, WaveFilename, TargetPackageName, TargetAssetName })
100 Возвращает true
```

<a id="sym-170679"></a>

## SFacialAnimationBulkImporter::SLATE_BEGIN_ARGS

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.h, строка 10 · function

```
SFacialAnimationBulkImporter::SLATE_BEGIN_ARGS(SFacialAnimationBulkImporter)
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-170680"></a>

## SFacialAnimationBulkImporter::SLATE_END_ARGS

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.h, строка 13 · prototype

```
SFacialAnimationBulkImporter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-170681"></a>

## SFacialAnimationBulkImporter::IsImportButtonEnabled

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.h, строка 18 · prototype

```
bool SFacialAnimationBulkImporter::IsImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170676)

<a id="sym-170682"></a>

## SFacialAnimationBulkImporter::HandleImportClicked

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Private/SFacialAnimationBulkImporter.h, строка 20 · prototype

```
FReply SFacialAnimationBulkImporter::HandleImportClicked()
```

[Разбор связанной реализации](symbols-0171.md#sym-170677)

<a id="sym-170683"></a>

## FFacialAnimationImportItem::Import

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Public/FacialAnimationImportItem.h, строка 9 · prototype

```
bool FFacialAnimationImportItem::Import()
```

[Разбор связанной реализации](symbols-0171.md#sym-170672)

<a id="sym-170684"></a>

## FFacialAnimationImportItem::ImportSoundWave

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Public/FacialAnimationImportItem.h, строка 12 · prototype

```
class:USoundWave * FFacialAnimationImportItem::ImportSoundWave(const FString & InSoundWavePackageName,const FString & InSoundWaveAssetName,const FString & InWavFilename) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170673)

<a id="sym-170685"></a>

## FFacialAnimationImportItem::ImportCurvesEmbeddedInSoundWave

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/Public/FacialAnimationImportItem.h, строка 13 · prototype

```
bool FFacialAnimationImportItem::ImportCurvesEmbeddedInSoundWave()
```

[Разбор связанной реализации](symbols-0171.md#sym-170674)

<a id="sym-170686"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 23 · prototype

```
void UGameplayTagsK2Node_LiteralGameplayTag::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170923)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-170687"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitleColor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 24 · prototype

```
FLinearColor UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170924)

<a id="sym-170688"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 25 · prototype

```
FText UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170925)

<a id="sym-170689"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::CanDuplicateNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 26 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-170690"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::NodeCausesStructuralBlueprintChange

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 27 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-170691"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::CanCreateUnderSpecifiedSchema

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 28 · prototype

```
bool UGameplayTagsK2Node_LiteralGameplayTag::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170926)

<a id="sym-170692"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::ShouldShowNodeProperties

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 32 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-170693"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::IsNodeSafeToIgnore

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 33 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-170694"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 34 · prototype

```
void UGameplayTagsK2Node_LiteralGameplayTag::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0171.md#sym-170927)

<a id="sym-170695"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 35 · prototype

```
void UGameplayTagsK2Node_LiteralGameplayTag::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170928)

<a id="sym-170696"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetMenuCategory

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 36 · prototype

```
FText UGameplayTagsK2Node_LiteralGameplayTag::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170929)

<a id="sym-170697"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::IsNodePure

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 37 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-170698"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::IsDeprecated

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 38 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-170699"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::ConvertDeprecatedNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 39 · prototype

```
void UGameplayTagsK2Node_LiteralGameplayTag::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

[Разбор связанной реализации](symbols-0171.md#sym-170931)

<a id="sym-170700"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetDeprecationResponse

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_LiteralGameplayTag.h, строка 40 · prototype

```
FEdGraphNodeDeprecationResponse UGameplayTagsK2Node_LiteralGameplayTag::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170930)

<a id="sym-170701"></a>

## UGameplayTagsK2Node_MultiCompareBase::PostEditChangeProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 21 · prototype

```
void UGameplayTagsK2Node_MultiCompareBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0171.md#sym-170933)

Комментарий исходника

```
UObject interface
```

<a id="sym-170702"></a>

## UGameplayTagsK2Node_MultiCompareBase::GetTooltipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 25 · prototype

```
FText UGameplayTagsK2Node_MultiCompareBase::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170934)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170703"></a>

## UGameplayTagsK2Node_MultiCompareBase::CanDuplicateNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 26 · function

```
bool UGameplayTagsK2Node_MultiCompareBase::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-170704"></a>

## UGameplayTagsK2Node_MultiCompareBase::NodeCausesStructuralBlueprintChange

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 30 · function

```
bool UGameplayTagsK2Node_MultiCompareBase::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-170705"></a>

## UGameplayTagsK2Node_MultiCompareBase::ShouldShowNodeProperties

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 31 · function

```
bool UGameplayTagsK2Node_MultiCompareBase::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-170706"></a>

## UGameplayTagsK2Node_MultiCompareBase::GetMenuCategory

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 32 · prototype

```
FText UGameplayTagsK2Node_MultiCompareBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170935)

<a id="sym-170707"></a>

## UGameplayTagsK2Node_MultiCompareBase::IsNodePure

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 33 · function

```
bool UGameplayTagsK2Node_MultiCompareBase::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-170708"></a>

## UGameplayTagsK2Node_MultiCompareBase::AddPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 36 · prototype

```
void UGameplayTagsK2Node_MultiCompareBase::AddPin()
```

[Разбор связанной реализации](symbols-0171.md#sym-170937)

<a id="sym-170709"></a>

## UGameplayTagsK2Node_MultiCompareBase::RemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 37 · prototype

```
void UGameplayTagsK2Node_MultiCompareBase::RemovePin()
```

[Разбор связанной реализации](symbols-0171.md#sym-170938)

<a id="sym-170710"></a>

## UGameplayTagsK2Node_MultiCompareBase::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 41 · function

```
void UGameplayTagsK2Node_MultiCompareBase::AddPinToSwitchNode()
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-170711"></a>

## UGameplayTagsK2Node_MultiCompareBase::GetUniquePinName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareBase.h, строка 42 · prototype

```
FString UGameplayTagsK2Node_MultiCompareBase::GetUniquePinName()
```

[Разбор связанной реализации](symbols-0171.md#sym-170936)

<a id="sym-170712"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.h, строка 20 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170940)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170713"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.h, строка 21 · prototype

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170942)

<a id="sym-170714"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.h, строка 25 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170943)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-170715"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.h, строка 26 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0171.md#sym-170941)

<a id="sym-170716"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.h, строка 31 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-0171.md#sym-170944)

<a id="sym-170717"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.h, строка 19 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170946)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170718"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.h, строка 20 · prototype

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170948)

<a id="sym-170719"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.h, строка 24 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170949)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-170720"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.h, строка 25 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0171.md#sym-170947)

<a id="sym-170721"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.h, строка 30 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-0171.md#sym-170950)

<a id="sym-170722"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainer.h, строка 19 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170952)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170723"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainer.h, строка 20 · prototype

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170954)

<a id="sym-170724"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainer.h, строка 24 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170955)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-170725"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainer.h, строка 25 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0171.md#sym-170953)

<a id="sym-170726"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainer.h, строка 30 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-0171.md#sym-170956)

<a id="sym-170727"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.h, строка 19 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170958)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170728"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.h, строка 20 · prototype

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170960)

<a id="sym-170729"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.h, строка 24 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170961)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-170730"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.h, строка 25 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0171.md#sym-170959)

<a id="sym-170731"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.h, строка 30 · prototype

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-0171.md#sym-170962)

<a id="sym-170732"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::PostEditChangeProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 29 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0171.md#sym-170966)

Комментарий исходника

```
UObject interface
```

<a id="sym-170733"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::PostLoad

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 30 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::PostLoad()
```

[Разбор связанной реализации](symbols-0171.md#sym-170965)

<a id="sym-170734"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetTooltipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 34 · prototype

```
FText UGameplayTagsK2Node_SwitchGameplayTag::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170968)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170735"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 35 · prototype

```
FText UGameplayTagsK2Node_SwitchGameplayTag::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170967)

<a id="sym-170736"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::ShouldShowNodeProperties

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 36 · function

```
bool UGameplayTagsK2Node_SwitchGameplayTag::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-170737"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 40 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170969)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-170738"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 44 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-0171.md#sym-170976)

Комментарий исходника

```
UK2Node_Switch Interface
```

<a id="sym-170739"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetUniquePinName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 45 · prototype

```
FName UGameplayTagsK2Node_SwitchGameplayTag::GetUniquePinName()
```

[Разбор связанной реализации](symbols-0171.md#sym-170975)

<a id="sym-170740"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetPinType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 46 · prototype

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTag::GetPinType() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170971)

<a id="sym-170741"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetInnerCaseType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 47 · prototype

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTag::GetInnerCaseType() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170972)

<a id="sym-170742"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetPinNameGivenIndex

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 50 · prototype

```
FName UGameplayTagsK2Node_SwitchGameplayTag::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170973)

<a id="sym-170743"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::CreateFunctionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 53 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::CreateFunctionPin()
```

[Разбор связанной реализации](symbols-0171.md#sym-170964)

<a id="sym-170744"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::CreateSelectionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 54 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::CreateSelectionPin()
```

[Разбор связанной реализации](symbols-0171.md#sym-170970)

<a id="sym-170745"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::CreateCasePins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 55 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::CreateCasePins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170974)

<a id="sym-170746"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::RemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTag.h, строка 56 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTag::RemovePin(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-0171.md#sym-170977)

<a id="sym-170747"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::PostEditChangeProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 29 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0171.md#sym-170981)

Комментарий исходника

```
UObject interface
```

<a id="sym-170748"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::PostLoad

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 30 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::PostLoad()
```

[Разбор связанной реализации](symbols-0171.md#sym-170980)

<a id="sym-170749"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetTooltipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 34 · prototype

```
FText UGameplayTagsK2Node_SwitchGameplayTagContainer::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170983)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-170750"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 35 · prototype

```
FText UGameplayTagsK2Node_SwitchGameplayTagContainer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170982)

<a id="sym-170751"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::ShouldShowNodeProperties

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 36 · function

```
bool UGameplayTagsK2Node_SwitchGameplayTagContainer::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-170752"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 40 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170984)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-170753"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 44 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::AddPinToSwitchNode()
```

[Разбор связанной реализации](symbols-0171.md#sym-170991)

Комментарий исходника

```
UK2Node_Switch Interface
```

<a id="sym-170754"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetInnerCaseType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 45 · prototype

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTagContainer::GetInnerCaseType() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170989)

<a id="sym-170755"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetUniquePinName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 46 · prototype

```
FName UGameplayTagsK2Node_SwitchGameplayTagContainer::GetUniquePinName()
```

[Разбор связанной реализации](symbols-0171.md#sym-170990)

<a id="sym-170756"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 47 · prototype

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinType() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170986)

<a id="sym-170757"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinNameGivenIndex

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 50 · prototype

```
FName UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170987)

<a id="sym-170758"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateFunctionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 53 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateFunctionPin()
```

[Разбор связанной реализации](symbols-0171.md#sym-170979)

<a id="sym-170759"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateSelectionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 54 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateSelectionPin()
```

[Разбор связанной реализации](symbols-0171.md#sym-170985)

<a id="sym-170760"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateCasePins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 55 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateCasePins()
```

[Разбор связанной реализации](symbols-0171.md#sym-170988)

<a id="sym-170761"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::RemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Classes/GameplayTagsK2Node_SwitchGameplayTagContainer.h, строка 56 · prototype

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::RemovePin(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-0171.md#sym-170992)

<a id="sym-170762"></a>

## SAddNewGameplayTagWidget::DECLARE_DELEGATE_ThreeParams

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 24 · prototype

```
SAddNewGameplayTagWidget::DECLARE_DELEGATE_ThreeParams(FOnGameplayTagAdded,const FString &,const FString &,const FName &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayTagAdded,const FString &,const FString &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-170763"></a>

## SAddNewGameplayTagWidget::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 26 · function

```
SAddNewGameplayTagWidget::DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsValidTag,const FString &,FText *)
```

Границы Ctags · строки 26–33

```
33 Пустое тело функции.
```

<a id="sym-170764"></a>

## SAddNewGameplayTagWidget::SLATE_EVENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 34 · prototype

```
SAddNewGameplayTagWidget::SLATE_EVENT(FOnGameplayTagAdded,OnGameplayTagAdded)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-170765"></a>

## SAddNewGameplayTagWidget::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 44 · prototype

```
void SAddNewGameplayTagWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171030)

<a id="sym-170766"></a>

## SAddNewGameplayTagWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 46 · prototype

```
void SAddNewGameplayTagWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171026)

<a id="sym-170767"></a>

## SAddNewGameplayTagWidget::IsAddingNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 49 · function

```
bool SAddNewGameplayTagWidget::IsAddingNewTag() const
```

AST · строки 49–52

```
51 Возвращает bAddingNewTag
```

<a id="sym-170768"></a>

## SAddNewGameplayTagWidget::AddSubtagFromParent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 55 · prototype

```
void SAddNewGameplayTagWidget::AddSubtagFromParent(const FString & ParentTagName,const FName & ParentTagSource)
```

[Разбор связанной реализации](symbols-0172.md#sym-171038)

Комментарий исходника

```
Begins the process of adding a subtag to a parent tag
```

<a id="sym-170769"></a>

## SAddNewGameplayTagWidget::AddDuplicate

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 58 · prototype

```
void SAddNewGameplayTagWidget::AddDuplicate(const FString & ParentTagName,const FName & ParentTagSource)
```

[Разбор связанной реализации](symbols-0172.md#sym-171039)

Комментарий исходника

```
Begins the process of adding a duplicate of existing tag
```

<a id="sym-170770"></a>

## SAddNewGameplayTagWidget::Reset

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 61 · prototype

```
void SAddNewGameplayTagWidget::Reset(EResetType ResetType)
```

[Разбор связанной реализации](symbols-0172.md#sym-171032)

Комментарий исходника

```
Resets all input fields
```

<a id="sym-170771"></a>

## SAddNewGameplayTagWidget::SetTagName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 66 · prototype

```
void SAddNewGameplayTagWidget::SetTagName(const FText & InName=FText ())
```

[Разбор связанной реализации](symbols-0172.md#sym-171033)

Комментарий исходника

```
Sets the name of the tag. Uses the default if the name is not specified
```

<a id="sym-170772"></a>

## SAddNewGameplayTagWidget::SelectTagSource

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 69 · prototype

```
void SAddNewGameplayTagWidget::SelectTagSource(const FName & InSource=FName ())
```

[Разбор связанной реализации](symbols-0172.md#sym-171034)

Комментарий исходника

```
Selects tag file location. Uses the default if the location is not specified
```

<a id="sym-170773"></a>

## SAddNewGameplayTagWidget::GetSelectedTagSource

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 72 · prototype

```
FName SAddNewGameplayTagWidget::GetSelectedTagSource() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171035)

Комментарий исходника

```
Gets selected tag source as name
```

<a id="sym-170774"></a>

## SAddNewGameplayTagWidget::PopulateTagSources

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 75 · prototype

```
void SAddNewGameplayTagWidget::PopulateTagSources()
```

[Разбор связанной реализации](symbols-0172.md#sym-171031)

Комментарий исходника

```
Creates a list of all INIs that gameplay tags can be added to
```

<a id="sym-170775"></a>

## SAddNewGameplayTagWidget::OnCommitNewTagName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 78 · prototype

```
void SAddNewGameplayTagWidget::OnCommitNewTagName(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0172.md#sym-171036)

Комментарий исходника

```
Callback for when Enter is pressed when modifying a tag's name or comment
```

<a id="sym-170776"></a>

## SAddNewGameplayTagWidget::OnAddNewTagButtonPressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 81 · prototype

```
FReply SAddNewGameplayTagWidget::OnAddNewTagButtonPressed()
```

[Разбор связанной реализации](symbols-0172.md#sym-171037)

Комментарий исходника

```
Callback for when the Add New Tag button is pressed
```

<a id="sym-170777"></a>

## SAddNewGameplayTagWidget::CreateNewGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 84 · prototype

```
void SAddNewGameplayTagWidget::CreateNewGameplayTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171040)

Комментарий исходника

```
Creates a new gameplay tag and adds it to the INI files based on the widget's stored parameters
```

<a id="sym-170778"></a>

## SAddNewGameplayTagWidget::ValidateNewRestrictedTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 87 · prototype

```
void SAddNewGameplayTagWidget::ValidateNewRestrictedTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171041)

Комментарий исходника

```
Handle validation and creation of restricted tags
```

<a id="sym-170779"></a>

## SAddNewGameplayTagWidget::CreateNewRestrictedGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 88 · prototype

```
void SAddNewGameplayTagWidget::CreateNewRestrictedGameplayTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171042)

<a id="sym-170780"></a>

## SAddNewGameplayTagWidget::CancelNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 89 · prototype

```
void SAddNewGameplayTagWidget::CancelNewTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171043)

<a id="sym-170781"></a>

## SAddNewGameplayTagWidget::OnGenerateTagSourcesComboBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 92 · prototype

```
TSharedRef<SWidget> SAddNewGameplayTagWidget::OnGenerateTagSourcesComboBox(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0172.md#sym-171044)

Комментарий исходника

```
Populates the widget's combo box with all potential places where a gameplay tag can be stored
```

<a id="sym-170782"></a>

## SAddNewGameplayTagWidget::CreateTagSourcesComboBoxContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 95 · prototype

```
FText SAddNewGameplayTagWidget::CreateTagSourcesComboBoxContent() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171045)

Комментарий исходника

```
Creates the text displayed by the combo box when an option is selected
```

<a id="sym-170783"></a>

## SAddNewGameplayTagWidget::CreateTagSourcesComboBoxToolTip

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 98 · prototype

```
FText SAddNewGameplayTagWidget::CreateTagSourcesComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171046)

Комментарий исходника

```
Creates the text displayed by the combo box tooltip when an option is selected
```

<a id="sym-170784"></a>

## SAddNewGameplayTagWidget::OnGetTagSourceFavoritesVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 100 · prototype

```
EVisibility SAddNewGameplayTagWidget::OnGetTagSourceFavoritesVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171027)

<a id="sym-170785"></a>

## SAddNewGameplayTagWidget::OnToggleTagSourceFavoriteClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 101 · prototype

```
FReply SAddNewGameplayTagWidget::OnToggleTagSourceFavoriteClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171028)

<a id="sym-170786"></a>

## SAddNewGameplayTagWidget::OnGetTagSourceFavoriteImage

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Internal/SAddNewGameplayTagWidget.h, строка 102 · prototype

```
const FSlateBrush * SAddNewGameplayTagWidget::OnGetTagSourceFavoriteImage() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171029)

<a id="sym-170787"></a>

## UAssetDefinition_GameplayTagAssetBase::AddGameplayTagsEditMenuExtension

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/AssetDefinition_GameplayTagAssetBase.cpp, строка 14 · function

```
void UAssetDefinition_GameplayTagAssetBase::AddGameplayTagsEditMenuExtension(FToolMenuSection & InSection,TArray<UObject * > InObjects,const FName & OwnedGameplayTagPropertyName)
```

AST · строки 14–44

```
16 Объявляет — TArray<UObject*> Objects;
17 Объявляет — TArray<FGameplayTagContainer> Containers;
19 Цикл — for (int32 ObjIdx = 0; ObjIdx < InObjects.Num(); ++ObjIdx)
21   Если (UObject* CurObj = InObjects[ObjIdx])
23     Объявляет — const FStructProperty* Property = FindFProperty<FStructProperty>(CurObj->GetClass(), OwnedGameplayTagPropertyName);
24     Если (Property != nullptr)
26       Объявляет — const FGameplayTagContainer& Container = *Property->ContainerPtrToValuePtr<FGameplayTagContainer>(CurObj);
27       Вызывает Objects.Add(CurObj)
28       Вызывает Containers.Add(Container)
33 Если (Containers.Num() > 0)
35   Объявляет — const TAttribute<FText> Label = LOCTEXT("GameplayTags_Edit", "Edit Gameplay Tags...");
36   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("GameplayTags_EditToolTip", "Opens the Gameplay Tag Editor.");
37   Объявляет — const FSlateIcon Icon = FSlateIcon();
38   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateLambda([Objects, Containers, OwnedGameplayTagPropertyName](const FToolMenuContext& InContext) { OpenGameplayTagEditor(Objects, Containers, OwnedGameplayTagPropertyName); });
42   Вызывает InSection.AddMenuEntry("GameplayTags_Edit", Label, ToolTip, Icon, UIAction)
```

<a id="sym-170788"></a>

## UAssetDefinition_GameplayTagAssetBase::AddGameplayTagsEditMenuExtension::__anoncf8307000102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/AssetDefinition_GameplayTagAssetBase.cpp, строка 39 · function

```
UAssetDefinition_GameplayTagAssetBase::AddGameplayTagsEditMenuExtension::__anoncf8307000102(const FToolMenuContext& InContext)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [Objects, Containers, OwnedGameplayTagPropertyName]
40 Вызывает OpenGameplayTagEditor(Objects, Containers, OwnedGameplayTagPropertyName)
```

<a id="sym-170789"></a>

## UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/AssetDefinition_GameplayTagAssetBase.cpp, строка 46 · function

```
void UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor(TArray<UObject * > Objects,TArray<FGameplayTagContainer> Containers,const FName & OwnedGameplayTagPropertyName)
```

AST · строки 46–148

```
48 Если (!Objects.Num() || !Containers.Num())
50   Завершает вызов без значения
53 Вызывает check(Objects.Num() == Containers.Num())
55 Перебор — for (UObject* Object : Objects)
57   Вызывает check(IsValid(Object))
58   Вызывает Object->SetFlags(RF_Transactional)
61 Объявляет — FText Title;
62 Объявляет — FText AssetName;
64 Объявляет — const int32 NumAssets = Containers.Num();
65 Если (NumAssets > 1)
67   Записывает в AssetName значение FText::Format(LOCTEXT("AssetTypeActions_GameplayTagAssetBaseMultipleAssets", "{0} Assets"), FText::AsNumber(NumAssets))
68   Записывает в Title значение FText::Format(LOCTEXT("AssetTypeActions_GameplayTagAssetBaseEditorTitle", "Tag Editor: Owned Gameplay Tags: {0}"), AssetName)
70 Иначе
72   Записывает в AssetName значение FText::FromString(GetNameSafe(Objects[0]))
73   Записывает в Title значение FText::Format(LOCTEXT("AssetTypeActions_GameplayTagAssetBaseEditorTitle", "Tag Editor: Owned Gameplay Tags: {0}"), AssetName)
76 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(Title) .ClientSize(FVector2D(500, 600)) [ SNew(SGameplayTagPicker) .TagContainers(Containers) .MaxHeight(0) // unbounded .OnRefreshTagContainers_Lambda([Objects, OwnedGameplayTagPropertyName = OwnedGameplayTagPropertyName](SGameplayTagPicker& TagPicker) { // Refresh tags from objects, this is called e.g. on post undo/redo. TArray<FGameplayTagContainer> Containers; for (UObject* Object : Objects) { // Adding extra entry even if the object has gone invalid to keep the container count the same as object count. FGameplayTagContainer& NewContainer = Containers.AddDefaulted_GetRef(); if (IsValid(Object)) { const FStructProperty* Property = FindFProperty<FStructProperty>(Object->GetClass(), OwnedGameplayTagPropertyName); if (Property != nullptr) { NewContainer = *Property->ContainerPtrToValuePtr<FGameplayTagContainer>(Object); } } } TagPicker.SetTagContainers(Containers); }) .OnTagChanged_Lambda([Objects, OwnedGameplayTagPropertyName = OwnedGameplayTagPropertyName](const TArray<FGameplayTagContainer>& TagContainers) { // Sanity check that our arrays are in sync. if (Objects.Num() != TagContainers.Num()) { return; } for (int32 Index = 0; Index < Objects.Num(); Index++) { UObject* Object = Objects[Index]; if (!IsValid(Object)) { continue; } FStructProperty* Property = FindFProperty<FStructProperty>(Object->GetClass(), OwnedGameplayTagPropertyName); if (!Property) { continue; } Object->Modify(); FGameplayTagContainer& Container = *Property->ContainerPtrToValuePtr<FGameplayTagContainer>(Object); FEditPropertyChain PropertyChain; PropertyChain.AddHead(Property); Object->PreEditChange(PropertyChain); Container = TagContainers[Index]; FPropertyChangedEvent PropertyEvent(Property); Object->PostEditChangeProperty(PropertyEvent); } }) ];
139 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
140 Если (MainFrameModule.GetParentWindow().IsValid())
142   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), MainFrameModule.GetParentWindow().ToSharedRef())
144 Иначе
146   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
```

<a id="sym-170790"></a>

## UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor::__anoncf8307000202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/AssetDefinition_GameplayTagAssetBase.cpp, строка 84 · function

```
UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor::__anoncf8307000202(SGameplayTagPicker& TagPicker)
```

Лямбда AST · строки 84–101

```
83 Захват лямбды — [Objects, OwnedGameplayTagPropertyName = OwnedGameplayTagPropertyName]
86 Объявляет — TArray<FGameplayTagContainer> Containers;
87 Перебор — for (UObject* Object : Objects)
90   Объявляет — FGameplayTagContainer& NewContainer = Containers.AddDefaulted_GetRef();
91   Если (IsValid(Object))
93     Объявляет — const FStructProperty* Property = FindFProperty<FStructProperty>(Object->GetClass(), OwnedGameplayTagPropertyName);
94     Если (Property != nullptr)
96       Записывает в NewContainer значение *Property->ContainerPtrToValuePtr<FGameplayTagContainer>(Object)
100 Вызывает TagPicker.SetTagContainers(Containers)
```

<a id="sym-170791"></a>

## UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor::__anoncf8307000302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/AssetDefinition_GameplayTagAssetBase.cpp, строка 103 · function

```
UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor::__anoncf8307000302(const TArray<FGameplayTagContainer>& TagContainers)
```

Лямбда AST · строки 103–136

```
102 Захват лямбды — [Objects, OwnedGameplayTagPropertyName = OwnedGameplayTagPropertyName]
105 Если (Objects.Num() != TagContainers.Num())
107   Завершает вызов без значения
110 Цикл — for (int32 Index = 0; Index < Objects.Num(); Index++)
112   Объявляет — UObject* Object = Objects[Index];
113   Если (!IsValid(Object))
115     Переходит к следующей итерации — continue;
118   Объявляет — FStructProperty* Property = FindFProperty<FStructProperty>(Object->GetClass(), OwnedGameplayTagPropertyName);
119   Если (!Property)
121     Переходит к следующей итерации — continue;
124   Вызывает Object->Modify()
125   Объявляет — FGameplayTagContainer& Container = *Property->ContainerPtrToValuePtr<FGameplayTagContainer>(Object);
127   Объявляет — FEditPropertyChain PropertyChain;
128   Вызывает PropertyChain.AddHead(Property)
129   Вызывает Object->PreEditChange(PropertyChain)
131   Записывает в Container значение TagContainers[Index]
133   Объявляет — FPropertyChangedEvent PropertyEvent(Property);
134   Вызывает Object->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-170792"></a>

## FGameplayTagContainerCustomizationPublic::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagContainerCustomizationPublic::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FGameplayTagContainerCustomization())
```

<a id="sym-170793"></a>

## FGameplayTagContainerCustomization::FGameplayTagContainerCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 23 · function

```
FGameplayTagContainerCustomization::FGameplayTagContainerCustomization()
```

AST · строки 23–26

```
24 Инициализирует — : CreatorBP(nullptr)
25 Пустое тело функции.
```

<a id="sym-170794"></a>

## FGameplayTagContainerCustomization::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 28 · function

```
void FGameplayTagContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–81

```
30 Записывает в StructPropertyHandle значение InStructPropertyHandle
31 Объявляет — FString CurrentValue;
32 Вызывает StructPropertyHandle->GetValueAsFormattedString(CurrentValue)
34 Объявляет — const FString CategoriesString = UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(StructPropertyHandle);
35 Если (!CategoriesString.IsEmpty())
37   Объявляет — TArray<FString> CategoriesStringList;
39   Если (CategoriesString.ParseIntoArray(CategoriesStringList, TEXT(","), true) > 0)
41     Вызывает UGameplayTagsManager::Get().RequestGameplayTagContainer(CategoriesStringList, MetaDataCategories, false)
45 Объявляет — FGameplayTagContainer CurrentTagContainer;
46 Вызывает CurrentTagContainer.FromExportString(CurrentValue)
47 Объявляет — bool bHasValidCategories = CurrentTagContainer.IsEmpty() || MetaDataCategories.IsEmpty() || CurrentTagContainer.HasAll(MetaDataCategories);
49 Вызывает HeaderRow .FilterString(FText::AsCultureInvariant(CurrentTagContainer.ToStringSimple())) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0,2,0,1)) .AutoWidth() [ SNew(SImage) .Visibility(bHasValidCategories ? EVisibility::Collapsed : EVisibility::Visible) .Image(FAppStyle::GetBrush("Icons.WarningWithColor")) .ToolTipText(FText::FromString("Current tag values do not match the Gameplay Tag Roots filter.")) ] + SHorizontalBox::Slot() [ StructPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(0,2,0,1)) [ SNew(SGameplayTagContainerCombo) .PropertyHandle(StructPropertyHandle) ] ] .PasteAction(FUIAction( FExecuteAction::CreateSP(this, &FGameplayTagContainerCustomization::OnPasteTag), FCanExecuteAction::CreateSP(this, &FGameplayTagContainerCustomization::CanPasteTag)))
```

<a id="sym-170795"></a>

## FGameplayTagContainerCustomization::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 83 · function

```
void FGameplayTagContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 83–122

```
86 Если (StructPropertyHandle->GetProperty()->IsNative())
88   Завершает вызов без значения
91 Если (const UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(StructPropertyHandle->GetOuterBaseClass()))
93   Записывает в CreatorBP значение Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy)
94   Если (!CreatorBP.IsValid() || !FBlueprintEditorUtils::IsVariableCreatedByBlueprint(CreatorBP.Get(), StructPropertyHandle->GetProperty()))
96     Завершает вызов без значения
100 Операция — ChildBuilder.AddCustomRow(LOCTEXT("Gameplay Tag Roots", "Categories")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Gameplay Tag Roots")) .ToolTipText(FText::FromString("Selects the allowed root tags this variable can inherit from")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SGameplayTagContainerCombo) .TagContainer(this, &FGameplayTagContainerCustomization::GetMetaDataCategories) .ToolTipText(FText::FromString("Selects the allowed root tags this variable can inherit from")) .OnTagContainerChanged_Lambda([this](const FGameplayTagContainer& NewTagContainer) { MetaDataCategories = NewTagContainer; }) .OnTagCleared(this, &FGameplayTagContainerCustomization::OnTagCleared) .OnTagContainerComboClosed(this, &FGameplayTagContainerCustomization::OnGameplayTagContainerComboClosed) ]
```

<a id="sym-170796"></a>

## FGameplayTagContainerCustomization::CustomizeChildren::__anon6e8bfe790102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 115 · function

```
FGameplayTagContainerCustomization::CustomizeChildren::__anon6e8bfe790102(const FGameplayTagContainer& NewTagContainer)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Записывает в MetaDataCategories значение NewTagContainer
```

<a id="sym-170797"></a>

## FGameplayTagContainerCustomization::OnGameplayTagContainerComboClosed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 124 · function

```
void FGameplayTagContainerCustomization::OnGameplayTagContainerComboClosed(const FGameplayTagContainer & NewTagContainer)
```

AST · строки 124–152

```
126 Записывает в MetaDataCategories значение NewTagContainer
127 Объявляет — FString ContainerString = MetaDataCategories.ToStringSimple();
128 Вызывает ContainerString.ReplaceInline(TEXT(" "), TEXT(""))
130 Если (UBlueprint* CreatorBPPtr = CreatorBP.Get())
132   Если (!MetaDataCategories.IsEmpty())
134     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(CreatorBPPtr, StructPropertyHandle->GetProperty()->GetFName(), StructPropertyHandle->GetProperty()->GetOwner<UFunction>(), TEXT("Categories"), ContainerString)
136   Иначе
138     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(CreatorBPPtr, StructPropertyHandle->GetProperty()->GetFName(), StructPropertyHandle->GetProperty()->GetOwner<UFunction>(), TEXT("Categories"))
141 Иначе
143   Если (!MetaDataCategories.IsEmpty())
145     Вызывает StructPropertyHandle->GetProperty()->SetMetaData(TEXT("Categories"), *ContainerString)
147   Иначе
149     Вызывает StructPropertyHandle->GetProperty()->RemoveMetaData(TEXT("Categories"))
```

<a id="sym-170798"></a>

## FGameplayTagContainerCustomization::OnTagCleared

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 154 · function

```
void FGameplayTagContainerCustomization::OnTagCleared()
```

Передаёт управление OnGameplayTagContainerComboClosed с аргументами MetaDataCategories. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает OnGameplayTagContainerComboClosed(MetaDataCategories)
```

<a id="sym-170799"></a>

## FGameplayTagContainerCustomization::OnPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 159 · function

```
void FGameplayTagContainerCustomization::OnPasteTag() const
```

AST · строки 159–201

```
161 Если (!StructPropertyHandle.IsValid())
163   Завершает вызов без значения
166 Объявляет — FString PastedText;
167 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
168 Объявляет — bool bHandled = false;
171 Объявляет — const FGameplayTag PastedTag = UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(PastedText);
172 Если (PastedTag.IsValid())
174   Объявляет — TArray<FString> NewValues;
175   Вызывает SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle(StructPropertyHandle.ToSharedRef(), [&NewValues, PastedTag](const FGameplayTagContainer& EditableTagContainer) { FGameplayTagContainer TagContainerCopy = EditableTagContainer; TagContainerCopy.AddTag(PastedTag); NewValues.Add(TagContainerCopy.ToString()); return true; })
184   Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagContainerCustomization_PasteTag", "Paste Gameplay Tag"));
185   Вызывает StructPropertyHandle->SetPerObjectValues(NewValues)
186   Записывает в bHandled значение true
190 Если (!bHandled)
192   Объявляет — const FGameplayTagContainer PastedTagContainer = UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText(PastedText);
193   Если (PastedTagContainer.IsValid())
196     Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagContainerCustomization_PasteTagContainer", "Paste Gameplay Tag Container"));
197     Вызывает StructPropertyHandle->SetValueFromFormattedString(PastedText)
198     Записывает в bHandled значение true
```

<a id="sym-170800"></a>

## FGameplayTagContainerCustomization::OnPasteTag::__anon6e8bfe790202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 176 · function

```
FGameplayTagContainerCustomization::OnPasteTag::__anon6e8bfe790202(const FGameplayTagContainer& EditableTagContainer)
```

Лямбда AST · строки 176–182

```
175 Захват лямбды — [&NewValues, PastedTag]
177 Объявляет — FGameplayTagContainer TagContainerCopy = EditableTagContainer;
178 Вызывает TagContainerCopy.AddTag(PastedTag)
180 Вызывает NewValues.Add(TagContainerCopy.ToString())
181 Возвращает true
```

<a id="sym-170801"></a>

## FGameplayTagContainerCustomization::CanPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.cpp, строка 203 · function

```
bool FGameplayTagContainerCustomization::CanPasteTag() const
```

AST · строки 203–226

```
205 Если (!StructPropertyHandle.IsValid())
207   Возвращает false
210 Объявляет — FString PastedText;
211 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
213 Объявляет — const FGameplayTag PastedTag = UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(PastedText);
214 Если (PastedTag.IsValid())
216   Возвращает true
219 Объявляет — const FGameplayTagContainer PastedTagContainer = UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText(PastedText);
220 Если (PastedTagContainer.IsValid())
222   Возвращает true
225 Возвращает false
```

<a id="sym-170802"></a>

## FGameplayTagContainerCustomization::FGameplayTagContainerCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 18 · prototype

```
FGameplayTagContainerCustomization::FGameplayTagContainerCustomization()
```

[Разбор связанной реализации](symbols-0171.md#sym-170793)

<a id="sym-170803"></a>

## FGameplayTagContainerCustomization::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 21 · prototype

```
void FGameplayTagContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170794)

Комментарий исходника

```
Overridden to show an edit button to launch the gameplay tag editor
```

<a id="sym-170804"></a>

## FGameplayTagContainerCustomization::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 24 · prototype

```
void FGameplayTagContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170795)

Комментарий исходника

```
Overridden to do nothing
```

<a id="sym-170805"></a>

## FGameplayTagContainerCustomization::GetMetaDataCategories

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 28 · function

```
FGameplayTagContainer FGameplayTagContainerCustomization::GetMetaDataCategories() const
```

AST · строки 28–31

```
30 Возвращает MetaDataCategories
```

<a id="sym-170806"></a>

## FGameplayTagContainerCustomization::OnGameplayTagContainerComboClosed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 33 · prototype

```
void FGameplayTagContainerCustomization::OnGameplayTagContainerComboClosed(const FGameplayTagContainer & NewTagContainer)
```

[Разбор связанной реализации](symbols-0171.md#sym-170797)

<a id="sym-170807"></a>

## FGameplayTagContainerCustomization::OnTagCleared

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 34 · prototype

```
void FGameplayTagContainerCustomization::OnTagCleared()
```

[Разбор связанной реализации](symbols-0171.md#sym-170798)

<a id="sym-170808"></a>

## FGameplayTagContainerCustomization::OnPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 41 · prototype

```
void FGameplayTagContainerCustomization::OnPasteTag() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170799)

<a id="sym-170809"></a>

## FGameplayTagContainerCustomization::CanPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagContainerCustomization.h, строка 42 · prototype

```
bool FGameplayTagContainerCustomization::CanPasteTag() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170801)

<a id="sym-170810"></a>

## FGameplayTagCustomizationPublic::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagCustomizationPublic::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FGameplayTagCustomization())
```

<a id="sym-170811"></a>

## FGameplayTagCustomization::FGameplayTagCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 30 · function

```
FGameplayTagCustomization::FGameplayTagCustomization()
```

AST · строки 30–33

```
31 Инициализирует — : CreatorBP(nullptr)
32 Пустое тело функции.
```

<a id="sym-170812"></a>

## FGameplayTagCustomization::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 35 · function

```
void FGameplayTagCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 35–84

```
37 Записывает в StructPropertyHandle значение InStructPropertyHandle
38 Объявляет — FString CurrentValue;
39 Вызывает StructPropertyHandle->GetValueAsFormattedString(CurrentValue)
41 Объявляет — const FString CategoriesString = UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(StructPropertyHandle);
42 Если (!CategoriesString.IsEmpty())
44   Объявляет — TArray<FString> CategoriesStringList;
46   Если (CategoriesString.ParseIntoArray(CategoriesStringList, TEXT(","), true) > 0)
48     Вызывает UGameplayTagsManager::Get().RequestGameplayTagContainer(CategoriesStringList, MetaDataCategories, false)
52 Объявляет — FGameplayTag CurrentTag;
53 Вызывает CurrentTag.FromExportString(CurrentValue)
54 Объявляет — bool bHasValidCategories = CurrentTag == FGameplayTag::EmptyTag || MetaDataCategories.IsEmpty() || CurrentTag.MatchesAny(MetaDataCategories);
56 Операция — HeaderRow .FilterString(FText::AsCultureInvariant(CurrentTag.ToString())) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0,2,0,1)) .AutoWidth() [ SNew(SImage) .Visibility(bHasValidCategories ? EVisibility::Collapsed : EVisibility::Visible) .Image(FAppStyle::GetBrush("Icons.WarningWithColor")) .ToolTipText(FText::FromString("Current tag values do not match the Gameplay Tag Roots filter.")) ] + SHorizontalBox::Slot() [ StructPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0,2,0,1)) [ SNew(SGameplayTagCombo) .PropertyHandle(StructPropertyHandle) ] ]
```

<a id="sym-170813"></a>

## FGameplayTagCustomization::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 86 · function

```
void FGameplayTagCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 86–136

```
89 Если (StructPropertyHandle->GetProperty()->IsNative())
91   Завершает вызов без значения
94 Если (const UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(StructPropertyHandle->GetOuterBaseClass()))
96   Записывает в CreatorBP значение Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy)
97   Если (!CreatorBP.IsValid() || !FBlueprintEditorUtils::IsVariableCreatedByBlueprint(CreatorBP.Get(), StructPropertyHandle->GetProperty()))
99     Завершает вызов без значения
103 Объявляет — const FString CategoriesString = UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(StructPropertyHandle);
104 Если (!CategoriesString.IsEmpty())
106   Объявляет — TArray<FString> CategoriesStringList;
108   Если (CategoriesString.ParseIntoArray(CategoriesStringList, TEXT(","), true) > 0)
110     Вызывает UGameplayTagsManager::Get().RequestGameplayTagContainer(CategoriesStringList, MetaDataCategories)
114 Операция — ChildBuilder.AddCustomRow(LOCTEXT("Gameplay Tag Roots", "Categories")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Gameplay Tag Roots")) .ToolTipText(FText::FromString("Selects the allowed root tags this variable can inherit from")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SGameplayTagContainerCombo) .TagContainer(this, &FGameplayTagCustomization::GetMetaDataCategories) .ToolTipText(FText::FromString("Selects the allowed root tags this variable can inherit from")) .OnTagContainerChanged_Lambda([this](const FGameplayTagContainer& NewTagContainer) { MetaDataCategories = NewTagContainer; }) .OnTagCleared(this, &FGameplayTagCustomization::OnTagCleared) .OnTagContainerComboClosed(this, &FGameplayTagCustomization::OnGameplayTagContainerComboClosed) ]
```

<a id="sym-170814"></a>

## FGameplayTagCustomization::CustomizeChildren::__anon0101a7d60102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 129 · function

```
FGameplayTagCustomization::CustomizeChildren::__anon0101a7d60102(const FGameplayTagContainer& NewTagContainer)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Записывает в MetaDataCategories значение NewTagContainer
```

<a id="sym-170815"></a>

## FGameplayTagCustomization::OnGameplayTagContainerComboClosed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 138 · function

```
void FGameplayTagCustomization::OnGameplayTagContainerComboClosed(const FGameplayTagContainer & NewTagContainer)
```

AST · строки 138–166

```
140 Записывает в MetaDataCategories значение NewTagContainer
141 Объявляет — FString ContainerString = MetaDataCategories.ToStringSimple();
142 Вызывает ContainerString.ReplaceInline(TEXT(" "), TEXT(""))
144 Если (UBlueprint* CreatorBPPtr = CreatorBP.Get())
146   Если (!MetaDataCategories.IsEmpty())
148     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(CreatorBPPtr, StructPropertyHandle->GetProperty()->GetFName(), StructPropertyHandle->GetProperty()->GetOwner<UFunction>(), TEXT("Categories"), ContainerString)
150   Иначе
152     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(CreatorBPPtr, StructPropertyHandle->GetProperty()->GetFName(), StructPropertyHandle->GetProperty()->GetOwner<UFunction>(), TEXT("Categories"))
155 Иначе
157   Если (!MetaDataCategories.IsEmpty())
159     Вызывает StructPropertyHandle->GetProperty()->SetMetaData(TEXT("Categories"), *ContainerString)
161   Иначе
163     Вызывает StructPropertyHandle->GetProperty()->RemoveMetaData(TEXT("Categories"))
```

<a id="sym-170816"></a>

## FGameplayTagCustomization::OnTagCleared

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 168 · function

```
void FGameplayTagCustomization::OnTagCleared()
```

Передаёт управление OnGameplayTagContainerComboClosed с аргументами MetaDataCategories. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает OnGameplayTagContainerComboClosed(MetaDataCategories)
```

<a id="sym-170817"></a>

## FGameplayTagCreationWidgetHelperDetails::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 177 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagCreationWidgetHelperDetails::MakeInstance()
```

AST · строки 177–180

```
179 Возвращает MakeShareable(new FGameplayTagCreationWidgetHelperDetails())
```

<a id="sym-170818"></a>

## FGameplayTagCreationWidgetHelperDetails::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 182 · function

```
void FGameplayTagCreationWidgetHelperDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 182–185

```
184 Операция — HeaderRow.WholeRowContent()[ SNullWidget::NullWidget ]
```

<a id="sym-170819"></a>

## FGameplayTagCreationWidgetHelperDetails::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.cpp, строка 187 · function

```
void FGameplayTagCreationWidgetHelperDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 187–203

```
189 Объявляет — const FString FilterString = UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(StructPropertyHandle);
190 Объявляет — constexpr float MaxPropertyWidth = 480.0f;
191 Объявляет — constexpr float MaxPropertyHeight = 240.0f;
193 Операция — StructBuilder.AddCustomRow(NSLOCTEXT("GameplayTagReferenceHelperDetails", "NewTag", "NewTag")) .ValueContent() .MaxDesiredWidth(MaxPropertyWidth) [ SAssignNew(TagWidget, SGameplayTagPicker) .Filter(FilterString) .MultiSelect(false) .GameplayTagPickerMode (EGameplayTagPickerMode::ManagementMode) .MaxHeight(MaxPropertyHeight) ]
```

<a id="sym-170820"></a>

## FGameplayTagCustomization::FGameplayTagCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 20 · prototype

```
FGameplayTagCustomization::FGameplayTagCustomization()
```

[Разбор связанной реализации](symbols-0171.md#sym-170811)

<a id="sym-170821"></a>

## FGameplayTagCustomization::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 23 · prototype

```
void FGameplayTagCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170812)

Комментарий исходника

```
Overridden to show an edit button to launch the gameplay tag editor
```

<a id="sym-170822"></a>

## FGameplayTagCustomization::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 26 · prototype

```
void FGameplayTagCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170813)

Комментарий исходника

```
Overridden to display "Categories" metadata if created from BP
```

<a id="sym-170823"></a>

## FGameplayTagCustomization::ShouldInlineKey

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 29 · function

```
bool FGameplayTagCustomization::ShouldInlineKey() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-170824"></a>

## FGameplayTagCustomization::GetMetaDataCategories

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 36 · function

```
FGameplayTagContainer FGameplayTagCustomization::GetMetaDataCategories() const
```

AST · строки 36–39

```
38 Возвращает MetaDataCategories
```

<a id="sym-170825"></a>

## FGameplayTagCustomization::OnGameplayTagContainerComboClosed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 41 · prototype

```
void FGameplayTagCustomization::OnGameplayTagContainerComboClosed(const FGameplayTagContainer & NewTagContainer)
```

[Разбор связанной реализации](symbols-0171.md#sym-170815)

<a id="sym-170826"></a>

## FGameplayTagCustomization::OnTagCleared

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 42 · prototype

```
void FGameplayTagCustomization::OnTagCleared()
```

[Разбор связанной реализации](symbols-0171.md#sym-170816)

<a id="sym-170827"></a>

## FGameplayTagCreationWidgetHelperDetails::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 54 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagCreationWidgetHelperDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0171.md#sym-170817)

<a id="sym-170828"></a>

## FGameplayTagCreationWidgetHelperDetails::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 57 · prototype

```
void FGameplayTagCreationWidgetHelperDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170818)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-170829"></a>

## FGameplayTagCreationWidgetHelperDetails::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagCustomization.h, строка 58 · prototype

```
void FGameplayTagCreationWidgetHelperDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170819)

<a id="sym-170830"></a>

## UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 16 · function

```
FString UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin(UEdGraphPin * InTagPin)
```

AST · строки 16–66

```
18 Объявляет — FString FilterString;
20 Если (ensure(InTagPin))
22   Объявляет — const UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
23   Если (UScriptStruct* PinStructType = Cast<UScriptStruct>(InTagPin->PinType.PinSubCategoryObject.Get()))
25     Записывает в FilterString значение TagManager.GetCategoriesMetaFromField(PinStructType)
28   Объявляет — UEdGraphNode* OwningNode = InTagPin->GetOwningNode();
30   Если (FilterString.IsEmpty())
32     Записывает в FilterString значение OwningNode->GetPinMetaData(InTagPin->PinName, NAME_Categories)
34   Если (FilterString.IsEmpty())
36     Записывает в FilterString значение OwningNode->GetPinMetaData(InTagPin->PinName, NAME_GameplayTagFilter)
39   Если (FilterString.IsEmpty())
41     Если (const UK2Node_CallFunction* CallFuncNode = Cast<UK2Node_CallFunction>(OwningNode))
43       Если (const UFunction* TargetFunction = CallFuncNode->GetTargetFunction())
45         Записывает в FilterString значение TagManager.GetCategoriesMetaFromFunction(TargetFunction, InTagPin->PinName)
48     Иначе
48       Если (const UK2Node_VariableSet* VariableSetNode = Cast<UK2Node_VariableSet>(OwningNode))
50         Если (FProperty* SetVariable = VariableSetNode->GetPropertyForVariable())
52           Записывает в FilterString значение TagManager.GetCategoriesMetaFromField(SetVariable)
55       Иначе
55         Если (const UK2Node_FunctionTerminator* FuncTermNode = Cast<UK2Node_FunctionTerminator>(OwningNode))
57           Если (const UFunction* SignatureFunction = FuncTermNode->FindSignatureFunction())
59             Записывает в FilterString значение TagManager.GetCategoriesMetaFromFunction(SignatureFunction, InTagPin->PinName)
65 Возвращает FilterString
```

<a id="sym-170831"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagExportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 68 · function

```
FString UE::GameplayTags::EditorUtilities::GameplayTagExportText(const FGameplayTag Tag)
```

AST · строки 68–73

```
70 Объявляет — FString ExportString;
71 Вызывает FGameplayTag::StaticStruct()->ExportText(ExportString, &Tag, &Tag, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
72 Возвращает ExportString
```

<a id="sym-170832"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagTryImportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 75 · function

```
FGameplayTag UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(const FString & Text,const int32 PortFlags)
```

AST · строки 75–81

```
77 Объявляет — FOutputDeviceNull NullOut;
78 Объявляет — FGameplayTag Tag;
79 Вызывает FGameplayTag::StaticStruct()->ImportText(*Text, &Tag, /*OwnerObject*/nullptr, PortFlags, &NullOut, FGameplayTag::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
80 Возвращает Tag
```

<a id="sym-170833"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagContainerExportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 83 · function

```
FString UE::GameplayTags::EditorUtilities::GameplayTagContainerExportText(const FGameplayTagContainer & TagContainer)
```

AST · строки 83–88

```
85 Объявляет — FString ExportString;
86 Вызывает FGameplayTagContainer::StaticStruct()->ExportText(ExportString, &TagContainer, &TagContainer, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
87 Возвращает ExportString
```

<a id="sym-170834"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 90 · function

```
FGameplayTagContainer UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText(const FString & Text,const int32 PortFlags)
```

AST · строки 90–96

```
92 Объявляет — FOutputDeviceNull NullOut;
93 Объявляет — FGameplayTagContainer TagContainer;
94 Вызывает FGameplayTagContainer::StaticStruct()->ImportText(*Text, &TagContainer, /*OwnerObject*/nullptr, PortFlags, &NullOut, FGameplayTagContainer::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
95 Возвращает TagContainer
```

<a id="sym-170835"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagQueryExportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 98 · function

```
FString UE::GameplayTags::EditorUtilities::GameplayTagQueryExportText(const FGameplayTagQuery & TagQuery)
```

AST · строки 98–103

```
100 Объявляет — FString ExportString;
101 Вызывает FGameplayTagQuery::StaticStruct()->ExportText(ExportString, &TagQuery, &TagQuery, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
102 Возвращает ExportString
```

<a id="sym-170836"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagQueryTryImportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 105 · function

```
FGameplayTagQuery UE::GameplayTags::EditorUtilities::GameplayTagQueryTryImportText(const FString Text,int32 PortFlags)
```

AST · строки 105–111

```
107 Объявляет — FOutputDeviceNull NullOut;
108 Объявляет — FGameplayTagQuery TagQuery;
109 Вызывает FGameplayTagQuery::StaticStruct()->ImportText(*Text, &TagQuery, /*OwnerObject*/nullptr, PortFlags, &NullOut, FGameplayTagQuery::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
110 Возвращает TagQuery
```

<a id="sym-170837"></a>

## UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 113 · function

```
FString UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines(const FString & Desc)
```

AST · строки 113–165

```
116 Если (Desc.StartsWith(TEXT(" ALL(")) || Desc.StartsWith(TEXT(" ANY(")) || Desc.StartsWith(TEXT(" NONE(")))
120   Объявляет — TStringBuilder<1024> String;
122   Объявляет — auto OutputIndent = [](FStringBuilderBase& Out, const int32 Indent) { Out += TEXT("\n"); for (int32 Idx = 0; Idx < Indent; Idx++) { Out += TEXT("    "); } };
131   Объявляет — int32 Indent = 0;
132   Перебор — for (const TCHAR Char : Desc)
134     Если (Char == TEXT(' '))
138     Иначе
138       Если (Char == TEXT('('))
140         Обновляет String операцией += с Char
141         Операция — Indent++
142         Вызывает OutputIndent(String, Indent)
144       Иначе
144         Если (Char == TEXT(')'))
146           Операция — Indent--
147           Вызывает OutputIndent(String, Indent)
148           Обновляет String операцией += с Char
150         Иначе
150           Если (Char == TEXT(','))
152             Обновляет String операцией += с Char
153             Вызывает OutputIndent(String, Indent)
155           Иначе
157             Обновляет String операцией += с Char
161   Возвращает String.ToString()
164 Возвращает Desc
```

<a id="sym-170838"></a>

## UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines::__anon9524de400102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.cpp, строка 123 · function

```
UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines::__anon9524de400102(FStringBuilderBase& Out, const int32 Indent)
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — []
124 Обновляет Out операцией += с TEXT("\n")
125 Цикл — for (int32 Idx = 0; Idx < Indent; Idx++)
127   Обновляет Out операцией += с TEXT("    ")
```

<a id="sym-170839"></a>

## UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 23 · prototype

```
FString UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin(UEdGraphPin * InTagPin)
```

[Разбор связанной реализации](symbols-0171.md#sym-170830)

Комментарий исходника

```
Given a editor graph pin representing a tag or container, extract the appropriate filter
string from any associated metadata

@param InTagPin	Pin to extract from

@return Filter string, if any, to apply from the tag pin based on metadata
```

<a id="sym-170840"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagExportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 30 · prototype

```
FString UE::GameplayTags::EditorUtilities::GameplayTagExportText(const FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0171.md#sym-170831)

Комментарий исходника

```
Exports a gameplay tag to text compatible with Import/Export text.
@param Tag tag to export
@return tag as text.
```

<a id="sym-170841"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagTryImportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 38 · prototype

```
FGameplayTag UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(const FString & Text,const int32 PortFlags=0)
```

[Разбор связанной реализации](symbols-0171.md#sym-170832)

Комментарий исходника

```
Tries to import gameplay tag from text.
@param Text string to import from
@param PortFlags EPropertyPortFlags controlling import behavior. 
@return parsed gameplay tag, or None if import failed.
```

<a id="sym-170842"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagContainerExportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 45 · prototype

```
FString UE::GameplayTags::EditorUtilities::GameplayTagContainerExportText(const FGameplayTagContainer & TagContainer)
```

[Разбор связанной реализации](symbols-0171.md#sym-170833)

Комментарий исходника

```
Exports a gameplay tag container to text compatible with Import/Export text.
@param TagContainer tag container to export
@return tag container as text.
```

<a id="sym-170843"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 53 · prototype

```
FGameplayTagContainer UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText(const FString & Text,int32 PortFlags=0)
```

[Разбор связанной реализации](symbols-0171.md#sym-170834)

Комментарий исходника

```
Tries to import gameplay tag container from text.
@param Text string to import from
@param PortFlags EPropertyPortFlags controlling import behavior.
@return parsed gameplay tag container, or empty if import failed.
```

<a id="sym-170844"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagQueryExportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 60 · prototype

```
FString UE::GameplayTags::EditorUtilities::GameplayTagQueryExportText(const FGameplayTagQuery & TagQuery)
```

[Разбор связанной реализации](symbols-0171.md#sym-170835)

Комментарий исходника

```
Exports a gameplay tag query to text compatible with Import/Export text.
@param TagQuery tag query to export
@return tag query as text.
```

<a id="sym-170845"></a>

## UE::GameplayTags::EditorUtilities::GameplayTagQueryTryImportText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 68 · prototype

```
FGameplayTagQuery UE::GameplayTags::EditorUtilities::GameplayTagQueryTryImportText(const FString Text,int32 PortFlags=0)
```

[Разбор связанной реализации](symbols-0171.md#sym-170836)

Комментарий исходника

```
Tries to import gameplay tag query from text.
@param Text string to import from
@param PortFlags EPropertyPortFlags controlling import behavior.
@return parsed gameplay tag query, or empty if import failed.
```

<a id="sym-170846"></a>

## UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagEditorUtilities.h, строка 75 · prototype

```
FString UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines(const FString & Desc)
```

[Разбор связанной реализации](symbols-0171.md#sym-170837)

Комментарий исходника

```
Formats Gameplay Tag Query description to multiple lines.
@param Desc Description to format
@return Description in multiline format.
```

<a id="sym-170847"></a>

## FGameplayTagQueryCustomization::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagQueryCustomization.cpp, строка 9 · function

```
void FGameplayTagQueryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 9–23

```
11 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SGameplayTagQueryEntryBox) .DescriptionMaxWidth(400.0f) .PropertyHandle(InStructPropertyHandle) ]
```

<a id="sym-170848"></a>

## FGameplayTagQueryCustomization::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagQueryCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagQueryCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGameplayTagQueryCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FGameplayTagQueryCustomization)
```

<a id="sym-170849"></a>

## FGameplayTagQueryCustomization::CustomizeHeader

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagQueryCustomization.h, строка 23 · prototype

```
void FGameplayTagQueryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0171.md#sym-170847)

Комментарий исходника

```
Overridden to show an edit button to launch the gameplay tag editor
```

<a id="sym-170850"></a>

## FGameplayTagQueryCustomization::CustomizeChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagQueryCustomization.h, строка 25 · function

```
void FGameplayTagQueryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-170851"></a>

## FFrontendFilter_GameplayTags::FFrontendFilter_GameplayTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 25 · function

```
FFrontendFilter_GameplayTags::FFrontendFilter_GameplayTags(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 25–28

```
26 Инициализирует — : FFrontendFilter(InCategory)
27 Пустое тело функции.
```

<a id="sym-170852"></a>

## FFrontendFilter_GameplayTags::GetColor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 31 · function

```
FLinearColor FFrontendFilter_GameplayTags::GetColor() const
```

AST · строки 31–31

```
31 Возвращает FLinearColor::Red
```

<a id="sym-170853"></a>

## FFrontendFilter_GameplayTags::GetName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 32 · function

```
FString FFrontendFilter_GameplayTags::GetName() const
```

Возвращает результат TEXT с аргументами "GameplayTagFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("GameplayTagFilter")
```

<a id="sym-170854"></a>

## FFrontendFilter_GameplayTags::GetDisplayName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 33 · prototype

```
FText FFrontendFilter_GameplayTags::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170864)

<a id="sym-170855"></a>

## FFrontendFilter_GameplayTags::GetToolTipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 34 · prototype

```
FText FFrontendFilter_GameplayTags::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0171.md#sym-170865)

<a id="sym-170856"></a>

## FFrontendFilter_GameplayTags::ModifyContextMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 35 · prototype

```
void FFrontendFilter_GameplayTags::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0171.md#sym-170863)

<a id="sym-170857"></a>

## FFrontendFilter_GameplayTags::SaveSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 36 · prototype

```
void FFrontendFilter_GameplayTags::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170866)

<a id="sym-170858"></a>

## FFrontendFilter_GameplayTags::LoadSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 37 · prototype

```
void FFrontendFilter_GameplayTags::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-0171.md#sym-170867)

<a id="sym-170859"></a>

## FFrontendFilter_GameplayTags::PassesFilter

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 41 · prototype

```
bool FFrontendFilter_GameplayTags::PassesFilter(FAssetFilterType InItem) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170871)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-170860"></a>

## FFrontendFilter_GameplayTags::ProcessStruct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 48 · prototype

```
bool FFrontendFilter_GameplayTags::ProcessStruct(void * Data,UStruct * Struct) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170869)

<a id="sym-170861"></a>

## FFrontendFilter_GameplayTags::ProcessProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 50 · prototype

```
bool FFrontendFilter_GameplayTags::ProcessProperty(void * Data,FProperty * Prop) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170870)

<a id="sym-170862"></a>

## FFrontendFilter_GameplayTags::OnTagWidgetChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 52 · prototype

```
void FFrontendFilter_GameplayTags::OnTagWidgetChanged(const TArray<FGameplayTagContainer> & TagContainers)
```

[Разбор связанной реализации](symbols-0171.md#sym-170868)

<a id="sym-170863"></a>

## FFrontendFilter_GameplayTags::ModifyContextMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 55 · function

```
void FFrontendFilter_GameplayTags::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 55–76

```
57 Объявляет — FUIAction Action;
59 Вызывает MenuBuilder.BeginSection(TEXT("ComparsionSection"), LOCTEXT("ComparisonSectionHeading", "Gameplay Tag(s) to search for"))
61 Объявляет — TArray<FGameplayTagContainer> EditableContainers;
62 Вызывает EditableContainers.Add(TagContainer)
64 Объявляет — TSharedRef<SWidget> TagWidget = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(300) [ SNew(SGameplayTagPicker) .TagContainers(EditableContainers) .MultiSelect(true) .OnTagChanged_Raw(this, &FFrontendFilter_GameplayTags::OnTagWidgetChanged) ];
75 Вызывает MenuBuilder.AddWidget(TagWidget, FText::GetEmpty(), /*bNoIndent=*/ false)
```

<a id="sym-170864"></a>

## FFrontendFilter_GameplayTags::GetDisplayName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 78 · function

```
FText FFrontendFilter_GameplayTags::GetDisplayName() const
```

AST · строки 78–103

```
80 Если (TagContainer.Num() == 0)
82   Возвращает LOCTEXT("AnyGameplayTagDisplayName", "Gameplay Tags")
84 Иначе
86   Объявляет — FString QueryString;
88   Объявляет — int32 Count = 0;
89   Перебор — for (const FGameplayTag& Tag : TagContainer)
91     Если (Count > 0)
93       Обновляет QueryString операцией += с TEXT(" | ")
96     Обновляет QueryString операцией += с Tag.ToString()
97     Операция — ++Count
101   Возвращает FText::Format(LOCTEXT("GameplayTagListDisplayName", "Gameplay Tags ({0})"), FText::AsCultureInvariant(QueryString))
```

<a id="sym-170865"></a>

## FFrontendFilter_GameplayTags::GetToolTipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 105 · function

```
FText FFrontendFilter_GameplayTags::GetToolTipText() const
```

AST · строки 105–115

```
107 Если (TagContainer.Num() == 0)
109   Возвращает LOCTEXT("AnyGameplayTagFilterDisplayTooltip", "Search for any *loaded* Blueprint or asset that contains a gameplay tag (right-click to choose tags).")
111 Иначе
113   Возвращает LOCTEXT("GameplayTagFilterDisplayTooltip", "Search for any *loaded* Blueprint or asset that has a gameplay tag which matches any of the selected tags (right-click to choose tags).")
```

<a id="sym-170866"></a>

## FFrontendFilter_GameplayTags::SaveSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 117 · function

```
void FFrontendFilter_GameplayTags::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 117–127

```
119 Объявляет — TArray<FString> TagStrings;
120 Вызывает TagStrings.Reserve(TagContainer.Num())
121 Перебор — for (const FGameplayTag& Tag : TagContainer)
123   Вызывает TagStrings.Add(Tag.GetTagName().ToString())
126 Вызывает GConfig->SetArray(*IniSection, *(SettingsString + TEXT(".Tags")), TagStrings, IniFilename)
```

<a id="sym-170867"></a>

## FFrontendFilter_GameplayTags::LoadSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 129 · function

```
void FFrontendFilter_GameplayTags::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 129–145

```
131 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
133 Объявляет — TArray<FString> TagStrings;
134 Вызывает GConfig->GetArray(*IniSection, *(SettingsString + TEXT(".Tags")), /*out*/ TagStrings, IniFilename)
136 Вызывает TagContainer.Reset()
137 Перебор — for (const FString& TagString : TagStrings)
139   Объявляет — FGameplayTag NewTag = Manager.RequestGameplayTag(*TagString, /*bErrorIfNotFound=*/ false);
140   Если (NewTag.IsValid())
142     Вызывает TagContainer.AddTag(NewTag)
```

<a id="sym-170868"></a>

## FFrontendFilter_GameplayTags::OnTagWidgetChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 147 · function

```
void FFrontendFilter_GameplayTags::OnTagWidgetChanged(const TArray<FGameplayTagContainer> & TagContainers)
```

AST · строки 147–155

```
149 Если (TagContainers.Num() > 0)
151   Записывает в TagContainer значение TagContainers[0]
154 Вызывает BroadcastChangedEvent()
```

<a id="sym-170869"></a>

## FFrontendFilter_GameplayTags::ProcessStruct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 157 · function

```
bool FFrontendFilter_GameplayTags::ProcessStruct(void * Data,UStruct * Struct) const
```

AST · строки 157–170

```
159 Цикл — for (TFieldIterator<FProperty> PropIt(Struct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
161   Объявляет — FProperty* Prop = *PropIt;
163   Если (ProcessProperty(Data, Prop))
165     Возвращает true
169 Возвращает false
```

<a id="sym-170870"></a>

## FFrontendFilter_GameplayTags::ProcessProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 172 · function

```
bool FFrontendFilter_GameplayTags::ProcessProperty(void * Data,FProperty * Prop) const
```

AST · строки 172–207

```
174 Объявляет — void* InnerData = Prop->ContainerPtrToValuePtr<void>(Data);
176 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Prop))
178   Если (StructProperty->Struct == FGameplayTag::StaticStruct())
180     Объявляет — FGameplayTag& ThisTag = *static_cast<FGameplayTag*>(InnerData);
182     Объявляет — const bool bAnyTagIsOK = TagContainer.Num() == 0;
183     Объявляет — const bool bPassesTagSearch = bAnyTagIsOK || ThisTag.MatchesAny(TagContainer);
185     Возвращает bPassesTagSearch
187   Иначе
189     Возвращает ProcessStruct(InnerData, StructProperty->Struct)
192 Иначе
192   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Prop))
194     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, InnerData);
195     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayHelper.Num(); ++ArrayIndex)
197       Объявляет — void* ArrayData = ArrayHelper.GetRawPtr(ArrayIndex);
199       Если (ProcessProperty(ArrayData, ArrayProperty->Inner))
201         Возвращает true
206 Возвращает false
```

<a id="sym-170871"></a>

## FFrontendFilter_GameplayTags::PassesFilter

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 209 · function

```
bool FFrontendFilter_GameplayTags::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 209–233

```
211 Объявляет — FAssetData ItemAssetData;
212 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
214   Если (UObject* Object = ItemAssetData.FastGetAsset(false))
216     Если (UBlueprint* Blueprint = Cast<UBlueprint>(Object))
218       Возвращает ProcessStruct(Blueprint->GeneratedClass->GetDefaultObject(), Blueprint->GeneratedClass)
222     Иначе
222       Если (UClass* Class = Cast<UClass>(Object))
224         Возвращает ProcessStruct(Class->GetDefaultObject(), Class)
226       Иначе
228         Возвращает ProcessStruct(Object, Object->GetClass())
232 Возвращает false
```

<a id="sym-170872"></a>

## UGameplayTagSearchFilter::AddFrontEndFilterExtensions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.cpp, строка 238 · function

```
void UGameplayTagSearchFilter::AddFrontEndFilterExtensions(TSharedPtr<FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<class FFrontendFilter>> & InOutFilterList) const
```

AST · строки 238–241

```
240 Вызывает InOutFilterList.Add(MakeShareable(new FFrontendFilter_GameplayTags(DefaultCategory)))
```

<a id="sym-170873"></a>

## UGameplayTagSearchFilter::AddFrontEndFilterExtensions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagSearchFilter.h, строка 15 · prototype

```
void UGameplayTagSearchFilter::AddFrontEndFilterExtensions(TSharedPtr<class FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<class FFrontendFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0171.md#sym-170872)

Комментарий исходника

```
UContentBrowserFrontEndFilterExtension interface
```

<a id="sym-170874"></a>

## FGameplayTagStyleSet::InContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.cpp, строка 15 · function

```
FString FGameplayTagStyleSet::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 15–19

```
17 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MassEntity"))->GetContentDir() / TEXT("Slate");
18 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-170875"></a>

## FGameplayTagStyleSet::FGameplayTagStyleSet

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.cpp, строка 21 · function

```
FGameplayTagStyleSet::FGameplayTagStyleSet(const FName & InStyleSetName)
```

AST · строки 21–100

```
22 Инициализирует — : FSlateStyleSet(InStyleSetName)
24 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
30 Объявляет — const FLinearColor ChipColor = FStyleColors::Hover.GetSpecifiedColor();
31 Объявляет — const FLinearColor ChipColorHover = FStyleColors::Hover2.GetSpecifiedColor();
32 Объявляет — const FLinearColor ChipColorDisable = ChipColor.CopyWithNewOpacity(0.35f);
34 Объявляет — const FLinearColor HollowChipColor = ChipColor.CopyWithNewOpacity(0.0);
35 Объявляет — const FLinearColor HollowChipColorHover = ChipColorHover.CopyWithNewOpacity(0.15f);
36 Объявляет — const FLinearColor HollowChipColorDisable = HollowChipColor.CopyWithNewOpacity(0.0f);
38 Объявляет — FButtonStyle ChipButtonSelected = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
39 Вызывает ChipButtonSelected .SetNormal(FSlateRoundedBoxBrush(ChipColor, 3.0f)) .SetHovered(FSlateRoundedBoxBrush(ChipColorHover, 3.0f)) .SetPressed(FSlateRoundedBoxBrush(ChipColorHover, 3.0f)) .SetDisabled(FSlateRoundedBoxBrush(ChipColorDisable, 3.0f)) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::White) .SetPressedForeground(FStyleColors::White) .SetDisabledForeground(FStyleColors::ForegroundHover) .SetNormalPadding(FMargin(5,2,2,2)) .SetPressedPadding(FMargin(5,3,2,1))
50 Вызывает Set("GameplayTags.ChipButton.Selected", ChipButtonSelected)
52 Объявляет — FButtonStyle ChipButtonUnselected = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
53 Вызывает ChipButtonUnselected .SetNormal(FSlateRoundedBoxBrush(HollowChipColor, 3.0f, ChipColor, 1.0f)) .SetHovered(FSlateRoundedBoxBrush(HollowChipColorHover, 3.0f, ChipColorHover, 1.0f)) .SetPressed(FSlateRoundedBoxBrush(HollowChipColorHover, 3.0f, ChipColorHover, 1.0f)) .SetDisabled(FSlateRoundedBoxBrush(HollowChipColorDisable, 3.0f, ChipColorDisable, 1.0f)) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::White) .SetPressedForeground(FStyleColors::White) .SetDisabledForeground(FStyleColors::ForegroundHover) .SetNormalPadding(FMargin(5,2,5,2)) .SetPressedPadding(FMargin(5,3,5,1))
64 Вызывает Set("GameplayTags.ChipButton.Unselected", ChipButtonUnselected)
66 Объявляет — FButtonStyle ChipClearButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
67 Вызывает ChipClearButton.SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetNormalForeground(FStyleColors::ForegroundHeader) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2,0,2,0)) .SetPressedPadding(FMargin(2,0,2,0))
77 Вызывает Set("GameplayTags.ChipClearButton", ChipClearButton)
79 Вызывает Set("GameplayTags.Container", new FSlateRoundedBoxBrush(FStyleColors::Input, 4.0f, FStyleColors::InputOutline, 1.0f))
82 Объявляет — FButtonStyle TagButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
83 Вызывает TagButton.SetNormalPadding(FMargin(0,0,2,0)) .SetPressedPadding(FMargin(0,0,2,0))
85 Объявляет — FComboButtonStyle TagComboButton = FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
86 Вызывает TagComboButton.SetButtonStyle(TagButton) .SetDownArrowPadding(FMargin(0,2,0,0)) .SetDownArrowAlignment(VAlign_Top)
89 Вызывает Set("GameplayTags.ComboButton", TagComboButton)
92 Объявляет — FButtonStyle TagContainerButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
93 Вызывает TagContainerButton.SetNormalPadding(FMargin(0,0,2,0)) .SetPressedPadding(FMargin(0,0,2,0))
95 Объявляет — FComboButtonStyle TagContainerComboButton = FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
96 Вызывает TagContainerComboButton.SetButtonStyle(TagContainerButton) .SetDownArrowPadding(FMargin(0,5,0,0)) .SetDownArrowAlignment(VAlign_Top)
99 Вызывает Set("GameplayTagsContainer.ComboButton", TagContainerComboButton)
```

<a id="sym-170876"></a>

## FGameplayTagStyle::Initialize

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.cpp, строка 107 · function

```
void FGameplayTagStyle::Initialize()
```

AST · строки 107–117

```
109 Если (StyleSet.IsValid())
111   Завершает вызов без значения
114 Записывает в StyleSet значение MakeShared<FGameplayTagStyleSet>(GetStyleSetName())
116 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-170877"></a>

## FGameplayTagStyle::Shutdown

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.cpp, строка 119 · function

```
void FGameplayTagStyle::Shutdown()
```

AST · строки 119–127

```
121 Если (StyleSet.IsValid())
123   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
124   Вызывает ensure(StyleSet.IsUnique())
125   Вызывает StyleSet.Reset()
```

<a id="sym-170878"></a>

## FGameplayTagStyle::GetStyleSetName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.cpp, строка 129 · function

```
FName FGameplayTagStyle::GetStyleSetName()
```

AST · строки 129–133

```
131 Объявляет — static FName StyleName("GameplayTagStyle");
132 Возвращает StyleName
```

<a id="sym-170879"></a>

## FGameplayTagStyle::Initialize

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.h, строка 10 · prototype

```
void FGameplayTagStyle::Initialize()
```

[Разбор связанной реализации](symbols-0171.md#sym-170876)

<a id="sym-170880"></a>

## FGameplayTagStyle::Shutdown

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.h, строка 11 · prototype

```
void FGameplayTagStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0171.md#sym-170877)

<a id="sym-170881"></a>

## FGameplayTagStyle::Get

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.h, строка 12 · function

```
ISlateStyle & FGameplayTagStyle::Get()
```

Границы Ctags · строки 12–12

```
12 Возвращает *StyleSet.Get()
```

<a id="sym-170882"></a>

## FGameplayTagStyle::GetStyleSetName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.h, строка 13 · prototype

```
FName FGameplayTagStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0171.md#sym-170878)

<a id="sym-170883"></a>

## FGameplayTagStyle::GetBrush

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.h, строка 15 · function

```
const FSlateBrush * FGameplayTagStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-170884"></a>

## FGameplayTagStyle::GetColor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagStyle.h, строка 20 · function

```
const FLinearColor & FGameplayTagStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetColor с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
22 Возвращает StyleSet->GetColor(PropertyName, Specifier)
```

<a id="sym-170885"></a>

## FGameplayTagsEditorModule::StartupModule

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 53 · function

```
void FGameplayTagsEditorModule::StartupModule()
```

AST · строки 53–76

```
56 Объявляет — auto OnCreateLambda = [](const FSpawnTabArgs& Args) { TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(LOCTEXT("GameplayTagPicker_ManagerTitle", "Gameplay Tag Manager")); FGameplayTagManagerWindowArgs TagManagerWindowArgs; TagManagerWindowArgs.bRestrictedTags = false; DockTab->SetContent( UE::GameplayTags::Editor::Create(TagManagerWindowArgs) ); return DockTab; };
68 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(GameplayTagEditorModule::GameplayTagManagerApp, FOnSpawnTab::CreateLambda(OnCreateLambda)) .SetDisplayName(LOCTEXT("GameplayTagPicker_ManagerTitle", "Gameplay Tag Manager")) .SetTooltipText(LOCTEXT("GameplayTagPicker_ManagerTitle", "Gameplay Tag Manager")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct"))
74 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FGameplayTagsEditorModule::OnPostEngineInit)
75 Вызывает FGameplayTagStyle::Initialize()
```

<a id="sym-170886"></a>

## FGameplayTagsEditorModule::StartupModule::__anon3ae52efd0102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 57 · function

```
FGameplayTagsEditorModule::StartupModule::__anon3ae52efd0102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 57–66

```
56 Захват лямбды — []
58 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(LOCTEXT("GameplayTagPicker_ManagerTitle", "Gameplay Tag Manager"));
62 Объявляет — FGameplayTagManagerWindowArgs TagManagerWindowArgs;
63 Записывает в TagManagerWindowArgs.bRestrictedTags значение false
64 Вызывает DockTab->SetContent( UE::GameplayTags::Editor::Create(TagManagerWindowArgs) )
65 Возвращает DockTab
```

<a id="sym-170887"></a>

## FGameplayTagsEditorModule::OnPostEngineInit

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 78 · function

```
void FGameplayTagsEditorModule::OnPostEngineInit()
```

AST · строки 78–121

```
82 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
83 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GameplayTagContainer", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayTagContainerCustomizationPublic::MakeInstance))
84 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GameplayTag", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayTagCustomizationPublic::MakeInstance))
85 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GameplayTagQuery", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayTagQueryCustomization::MakeInstance))
86 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GameplayTagCreationWidgetHelper", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayTagCreationWidgetHelperDetails::MakeInstance))
88 Вызывает PropertyModule.RegisterCustomClassLayout(UGameplayTagsSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGameplayTagsSettingsCustomization::MakeInstance))
90 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
93 Объявляет — TSharedPtr<FGameplayTagsGraphPanelPinFactory> GameplayTagsGraphPanelPinFactory = MakeShareable(new FGameplayTagsGraphPanelPinFactory());
94 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GameplayTagsGraphPanelPinFactory)
96 Объявляет — TSharedPtr<FGameplayTagsGraphPanelNodeFactory> GameplayTagsGraphPanelNodeFactory = MakeShareable(new FGameplayTagsGraphPanelNodeFactory());
97 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GameplayTagsGraphPanelNodeFactory)
101 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
103   Вызывает SettingsModule->RegisterSettings("Project", "Project", "GameplayTags", LOCTEXT("GameplayTagSettingsName", "GameplayTags"), LOCTEXT("GameplayTagSettingsNameDesc", "GameplayTag Settings"), GetMutableDefault<UGameplayTagsSettings>() )
110 Записывает в GameplayTagPackageName значение FGameplayTag::StaticStruct()->GetOutermost()->GetFName()
111 Записывает в GameplayTagStructName значение FGameplayTag::StaticStruct()->GetFName()
114 Если (GIsEditor)
116   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FGameplayTagsEditorModule::OnObjectReimported)
117   Вызывает FEditorDelegates::OnEditAssetIdentifiers.AddRaw(this, &FGameplayTagsEditorModule::OnEditGameplayTag)
118   Вызывает IGameplayTagsModule::OnTagSettingsChanged.AddRaw(this, &FGameplayTagsEditorModule::OnEditorSettingsChanged)
119   Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FGameplayTagsEditorModule::OnPackageSaved)
```

<a id="sym-170888"></a>

## FGameplayTagsEditorModule::OnObjectReimported

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 123 · function

```
void FGameplayTagsEditorModule::OnObjectReimported(UFactory * ImportFactory,UObject * InObject)
```

AST · строки 123–132

```
125 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
128 Если (GIsEditor && !IsRunningCommandlet() && InObject && Manager.GameplayTagTables.Contains(Cast<UDataTable>(InObject)))
130   Вызывает Manager.EditorRefreshGameplayTagTree()
```

<a id="sym-170889"></a>

## FGameplayTagsEditorModule::ShutdownModule

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 134 · function

```
void FGameplayTagsEditorModule::ShutdownModule()
```

AST · строки 134–154

```
136 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
141 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
143   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "GameplayTags")
144   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "GameplayTags Developer")
147 Если (GEditor)
149   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
151 Вызывает FEditorDelegates::OnEditAssetIdentifiers.RemoveAll(this)
152 Вызывает IGameplayTagsModule::OnTagSettingsChanged.RemoveAll(this)
153 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
```

<a id="sym-170890"></a>

## FGameplayTagsEditorModule::OnEditorSettingsChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 156 · function

```
void FGameplayTagsEditorModule::OnEditorSettingsChanged()
```

AST · строки 156–163

```
159 Вызывает UGameplayTagsManager::Get().EditorRefreshGameplayTagTree()
162 Вызывает MigrateSettings()
```

<a id="sym-170891"></a>

## FGameplayTagsEditorModule::WarnAboutRestart

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 165 · function

```
void FGameplayTagsEditorModule::WarnAboutRestart()
```

AST · строки 165–172

```
167 Объявляет — ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>("SettingsEditor");
168 Если (SettingsEditorModule)
170   Вызывает SettingsEditorModule->OnApplicationRestartRequired()
```

<a id="sym-170892"></a>

## FGameplayTagsEditorModule::OnPackageSaved

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 174 · function

```
void FGameplayTagsEditorModule::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 174–202

```
176 Если (GIsEditor && !ObjectSaveContext.IsProceduralSave())
178   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
180   Объявляет — bool bRefreshGameplayTagTree = false;
182   Объявляет — TArray<UObject*> Objects;
183   Вызывает GetObjectsWithPackage(Package, Objects, EGetObjectsFlags::None)
184   Перебор — for (UObject* Entry : Objects)
186     Если (UDataTable* DataTable = Cast<UDataTable>(Entry))
188       Если (Manager.GameplayTagTables.Contains(DataTable))
190         Записывает в bRefreshGameplayTagTree значение true
191         Выходит из ближайшего цикла или switch — break;
197   Если (bRefreshGameplayTagTree)
199     Вызывает Manager.EditorRefreshGameplayTagTree()
```

<a id="sym-170893"></a>

## FGameplayTagsEditorModule::OnEditGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 204 · function

```
void FGameplayTagsEditorModule::OnEditGameplayTag(TArray<FAssetIdentifier> AssetIdentifierList)
```

AST · строки 204–219

```
207 Перебор — for (FAssetIdentifier Identifier : AssetIdentifierList)
209   Если (Identifier.IsValue() && Identifier.PackageName == GameplayTagPackageName && Identifier.ObjectName == GameplayTagStructName)
211     Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
214       Вызывает SettingsModule->ShowViewer("Project", "Project", "GameplayTags")
216     Завершает вызов без значения
```

<a id="sym-170894"></a>

## FGameplayTagsEditorModule::ShowNotification

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 221 · function

```
void FGameplayTagsEditorModule::ShowNotification(const FText & TextToDisplay,float TimeToDisplay,bool bLogError=false,bool bOnlyLog=false)
```

AST с фрагментами · строки 221–247

```
223 Если (bOnlyLog)
225   Если (bLogError)
227     Вызывает UE_LOGF(LogGameplayTags, Error, "%ls", *TextToDisplay.ToString())
229   Иначе
231     Вызывает UE_LOGF(LogGameplayTags, Display, "%ls", *TextToDisplay.ToString())
234 Иначе
236   Объявляет — FNotificationInfo Info(TextToDisplay);
237   Записывает в Info.ExpireDuration значение TimeToDisplay
239   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
242   Если (bLogError)
244     Вызывает UE_LOGF(LogGameplayTags, Error, "%ls", *TextToDisplay.ToString())
```

<a id="sym-170895"></a>

## FGameplayTagsEditorModule::MigrateSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 249 · function

```
void FGameplayTagsEditorModule::MigrateSettings()
```

AST · строки 249–305

```
251 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
253 Объявляет — FString DefaultEnginePath = FString::Printf(TEXT("%sDefaultEngine.ini"), *FPaths::SourceConfigDir());
255 Объявляет — UGameplayTagsSettings* Settings = GetMutableDefault<UGameplayTagsSettings>();
258 Если (!GConfig->GetSection(TEXT("GameplayTags"), false, DefaultEnginePath))
261   Завершает вызов без значения
265 Вызывает GameplayTagsUpdateSourceControl(DefaultEnginePath)
268 Вызывает GConfig->EmptySection(TEXT("GameplayTags"), DefaultEnginePath)
271 Вызывает GConfig->RemoveKeyFromSection(TEXT("/Script/Engine.Engine"), "+GameplayTagRedirects", DefaultEnginePath)
274 Вызывает GConfig->Flush(false, DefaultEnginePath)
277 Вызывает GameplayTagsUpdateSourceControl(Settings->GetDefaultConfigFilename())
278 Вызывает Settings->TryUpdateDefaultConfigFile()
280 Вызывает GConfig->LoadFile(Settings->GetDefaultConfigFilename())
283 Объявляет — TArray<const FGameplayTagSource*> Sources;
285 Вызывает Manager.FindTagSourcesWithType(EGameplayTagSourceType::TagList, Sources)
286 Вызывает Manager.FindTagSourcesWithType(EGameplayTagSourceType::RestrictedTagList, Sources)
288 Перебор — for (const FGameplayTagSource* Source : Sources)
290   Объявляет — UGameplayTagsList* TagList = Source->SourceTagList;
291   Если (TagList)
293     Вызывает GameplayTagsUpdateSourceControl(TagList->ConfigFileName)
294     Вызывает TagList->TryUpdateDefaultConfigFile(TagList->ConfigFileName)
297     Вызывает GConfig->LoadFile(TagList->ConfigFileName)
300     Вызывает GConfig->EmptySection(TEXT("UserTags"), TagList->ConfigFileName)
304 Вызывает ShowNotification(LOCTEXT("MigrationText", "Migrated Tag Settings, check DefaultEngine.ini before checking in!"), 10.0f)
```

<a id="sym-170896"></a>

## FGameplayTagsEditorModule::GameplayTagsUpdateSourceControl

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 307 · function

```
void FGameplayTagsEditorModule::GameplayTagsUpdateSourceControl(const FString & RelativeConfigFilePath,bool bOnlyLog=false)
```

AST · строки 307–311

```
309 Объявляет — TArray<FString> RelativeConfigFilePaths = { RelativeConfigFilePath };
310 Вызывает GameplayTagsUpdateSourceControl(RelativeConfigFilePaths, bOnlyLog)
```

<a id="sym-170897"></a>

## FGameplayTagsEditorModule::GameplayTagsUpdateSourceControl

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 313 · function

```
void FGameplayTagsEditorModule::GameplayTagsUpdateSourceControl(const TArray<FString> & RelativeConfigFilePaths,bool bOnlyLog=false)
```

AST · строки 313–353

```
315 Объявляет — TArray<FString> ExistingConfigPaths;
316 Перебор — for (const FString& RelativeConfigFilePath : RelativeConfigFilePaths)
318   Объявляет — FString ConfigPath = FPaths::ConvertRelativePathToFull(RelativeConfigFilePath);
320   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*ConfigPath))
322     Вызывает ExistingConfigPaths.Add(ConfigPath)
326 Если (ISourceControlModule::Get().IsEnabled())
328   Объявляет — FText ErrorMessage;
330   Если (ExistingConfigPaths.Num() == 1)
332     Объявляет — const FString& ConfigPath = ExistingConfigPaths[0];
333     Если (!SourceControlHelpers::CheckoutOrMarkForAdd(ConfigPath, FText::FromString(ConfigPath), NULL, ErrorMessage))
335       Вызывает ShowNotification(ErrorMessage, 3.0f, false, bOnlyLog)
338   Иначе
340     Вызывает SourceControlHelpers::CheckOutOrAddFiles(ExistingConfigPaths)
343 Иначе
345   Перебор — for (const FString& ConfigPath : ExistingConfigPaths)
347     Если (!FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ConfigPath, false))
349       Вызывает ShowNotification(FText::Format(LOCTEXT("FailedToMakeWritable", "Could not make {0} writable."), FText::FromString(ConfigPath)), 3.0f, false, bOnlyLog)
```

<a id="sym-170898"></a>

## FGameplayTagsEditorModule::DeleteTagRedirector

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 355 · function

```
bool FGameplayTagsEditorModule::DeleteTagRedirector(const FName & TagToDelete,bool bOnlyLog=false,bool bRefresh=true,TMap<UObject *,FString> * OutObjectsToUpdateConfig=nullptr)
```

AST · строки 355–398

```
357 Объявляет — UGameplayTagsSettings* Settings = GetMutableDefault<UGameplayTagsSettings>();
358 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
360 Цикл — for (int32 i = 0; i < Settings->GameplayTagRedirects.Num(); i++)
362   Если (Settings->GameplayTagRedirects[i].OldTagName == TagToDelete)
364     Вызывает Settings->GameplayTagRedirects.RemoveAt(i)
366     Если (bRefresh)
368       Вызывает GameplayTagsUpdateSourceControl(Settings->GetDefaultConfigFilename())
369       Вызывает Settings->TryUpdateDefaultConfigFile()
370       Вызывает GConfig->LoadFile(Settings->GetDefaultConfigFilename())
372       Вызывает Manager.EditorRefreshGameplayTagTree()
374     Иначе
376       Если (OutObjectsToUpdateConfig)
378         Вызывает OutObjectsToUpdateConfig->Add(Settings, Settings->GetDefaultConfigFilename())
382     Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagRedirect", "Deleted tag redirect {0}"), FText::FromName(TagToDelete)), 5.0f, false, bOnlyLog)
384     Вызывает WarnAboutRestart()
386     Если (bRefresh)
388       Объявляет — TSharedPtr<FGameplayTagNode> FoundNode = Manager.FindTagNode(TagToDelete);
390       Вызывает ensureMsgf(!FoundNode.IsValid() || FoundNode->GetCompleteTagName() == TagToDelete, TEXT("Failed to delete redirector %s!"), *TagToDelete.ToString())
393     Возвращает true
397 Возвращает false
```

<a id="sym-170899"></a>

## FGameplayTagsEditorModule::AddNewGameplayTagToINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 400 · function

```
bool FGameplayTagsEditorModule::AddNewGameplayTagToINI(const FString & NewTag,const FString & Comment,FName TagSourceName,bool bIsRestrictedTag,bool bAllowNonRestrictedChildren)
```

AST с фрагментами · строки 400–568

```
402 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
404 Если (NewTag.IsEmpty())
406   Возвращает false
409 Если (Manager.ShouldImportTagsFromINI() == false)
411   Возвращает false
414 Объявляет — UGameplayTagsSettings* Settings = GetMutableDefault<UGameplayTagsSettings>();
415 Объявляет — UGameplayTagsDeveloperSettings* DevSettings = GetMutableDefault<UGameplayTagsDeveloperSettings>();
417 Объявляет — FText ErrorText;
418 Объявляет — FString FixedString;
419 Если (!Manager.IsValidGameplayTagString(NewTag, &ErrorText, &FixedString))
421   Вызывает ShowNotification(FText::Format(LOCTEXT("AddTagFailure_BadString", "Failed to add gameplay tag {0}: {1}, try {2} instead!"), FText::FromString(NewTag), ErrorText, FText::FromString(FixedString)), 10.0f, true)
422   Возвращает false
425 Объявляет — FName NewTagName = FName(*NewTag);
428 Вызывает DeleteTagRedirector(NewTagName)
431 Если (Manager.IsDictionaryTag(NewTagName))
433   Вызывает ShowNotification(FText::Format(LOCTEXT("AddTagFailure_AlreadyExists", "Failed to add gameplay tag {0}, already exists!"), FText::FromString(NewTag)), 10.0f, true)
435   Возвращает false
438 Если (bIsRestrictedTag)
441   Объявляет — FString AncestorTag = NewTag;
442   Объявляет — bool bWasSplit = NewTag.Split(TEXT("."), &AncestorTag, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
443   Цикл с условием — while (bWasSplit)
445     Если (Manager.IsDictionaryTag(FName(*AncestorTag)))
447       Объявляет — FString TagComment;
448       Объявляет — FName Source;
449       Объявляет — bool bIsExplicit;
450       Объявляет — bool bIsRestricted;
451       Объявляет — bool bAllowsNonRestrictedChildren;
453       Вызывает Manager.GetTagEditorData(*AncestorTag, TagComment, Source, bIsExplicit, bIsRestricted, bAllowsNonRestrictedChildren)
454       Если (bIsRestricted)
456         Выходит из ближайшего цикла или switch — break;
458       Вызывает ShowNotification(FText::Format(LOCTEXT("AddRestrictedTagFailure", "Failed to add restricted gameplay tag {0}, {1} is not a restricted tag"), FText::FromString(NewTag), FText::FromString(AncestorTag)), 10.0f, true)
460       Возвращает false
463     Записывает в bWasSplit значение AncestorTag.Split(TEXT("."), &AncestorTag, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
466 Иначе
469   Объявляет — FString AncestorTag = NewTag;
470   Объявляет — bool bWasSplit = NewTag.Split(TEXT("."), &AncestorTag, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
471   Цикл с условием — while (bWasSplit)
473     Если (Manager.IsDictionaryTag(FName(*AncestorTag)))
475       Объявляет — FString TagComment;
476       Объявляет — FName Source;
477       Объявляет — bool bIsExplicit;
478       Объявляет — bool bIsRestricted;
479       Объявляет — bool bAllowsNonRestrictedChildren;
481       Вызывает Manager.GetTagEditorData(*AncestorTag, TagComment, Source, bIsExplicit, bIsRestricted, bAllowsNonRestrictedChildren)
482       Если (bIsRestricted)
484         Если (bAllowsNonRestrictedChildren)
486           Выходит из ближайшего цикла или switch — break;
489         Вызывает ShowNotification(FText::Format(LOCTEXT("AddTagFailure_RestrictedTag", "Failed to add gameplay tag {0}, {1} is a restricted tag and does not allow non-restricted children"), FText::FromString(NewTag), FText::FromString(AncestorTag)), 10.0f, true)
491         Возвращает false
495     Записывает в bWasSplit значение AncestorTag.Split(TEXT("."), &AncestorTag, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
499 Если ((TagSourceName == NAME_None || TagSourceName == FGameplayTagSource::GetDefaultName()) && DevSettings && !DevSettings->DeveloperConfigName.IsEmpty())
502   Записывает в TagSourceName значение FName(*FString::Printf(TEXT("%s.ini"), *DevSettings->DeveloperConfigName))
505 Если (TagSourceName == NAME_None)
508   Записывает в TagSourceName значение FGameplayTagSource::GetDefaultName()
511 Объявляет — const FGameplayTagSource* TagSource = Manager.FindTagSource(TagSourceName);
513 Если (!TagSource)
516   Записывает в TagSource значение Manager.FindOrAddTagSource(TagSourceName, EGameplayTagSourceType::TagList)
519 Объявляет — bool bSuccess = false;
520 Если (TagSource)
522   Объявляет — UObject* TagListObj = nullptr;
523   Объявляет — FString ConfigFileName;
525   Если (bIsRestrictedTag && TagSource->SourceRestrictedTagList)
527     Объявляет — URestrictedGameplayTagsList* RestrictedTagList = TagSource->SourceRestrictedTagList;
528     Записывает в TagListObj значение RestrictedTagList
529     Вызывает RestrictedTagList->RestrictedGameplayTagList.AddUnique(FRestrictedGameplayTagTableRow(FName(*NewTag), Comment, bAllowNonRestrictedChildren))
530     Вызывает RestrictedTagList->SortTags()
531     Записывает в ConfigFileName значение RestrictedTagList->ConfigFileName
532     Записывает в bSuccess значение true
534   Иначе
534     Если (TagSource->SourceTagList)
536       Объявляет — UGameplayTagsList* TagList = TagSource->SourceTagList;
537       Записывает в TagListObj значение TagList
538       Вызывает TagList->GameplayTagList.AddUnique(FGameplayTagTableRow(FName(*NewTag), Comment))
539       Вызывает TagList->SortTags()
540       Записывает в ConfigFileName значение TagList->ConfigFileName
541       Записывает в bSuccess значение true
544   Вызывает GameplayTagsUpdateSourceControl(ConfigFileName)
548   Вызывает TagListObj->TryUpdateDefaultConfigFile(ConfigFileName)
549   Вызывает GameplayTagsUpdateSourceControl(ConfigFileName)
550   Вызывает GConfig->LoadFile(ConfigFileName)
553 Если (!bSuccess)
555   Вызывает ShowNotification(FText::Format(LOCTEXT("AddTagFailure", "Failed to add gameplay tag {0} to dictionary {1}!"), FText::FromString(NewTag), FText::FromName(TagSourceName)), 10.0f, true)
557   Возвращает false
561 Объявляет — FString PerfMessage = FString::Printf(TEXT("ConstructGameplayTagTree GameplayTag tables after adding new tag"));
562 Вызывает SCOPE_LOG_TIME_IN_SECONDS(*PerfMessage, nullptr) Manager.EditorRefreshGameplayTagTree()
567 Возвращает true
```

<a id="sym-170900"></a>

## FGameplayTagsEditorModule::DeleteTagFromINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 570 · function

```
bool FGameplayTagsEditorModule::DeleteTagFromINI(TSharedPtr<FGameplayTagNode> TagNodeToDelete)
```

AST · строки 570–588

```
572 Если (!TagNodeToDelete.IsValid())
574   Возвращает false
577 Объявляет — TMap<UObject*, FString> ObjectsToUpdateConfig;
578 Объявляет — const bool bOnlyLog = false;
579 Объявляет — bool bReturnValue = DeleteTagFromINIInternal(TagNodeToDelete, bOnlyLog, ObjectsToUpdateConfig);
580 Если (ObjectsToUpdateConfig.Num() > 0)
582   Вызывает UpdateTagSourcesAfterDelete(bOnlyLog, ObjectsToUpdateConfig)
585   Вызывает UGameplayTagsManager::Get().EditorRefreshGameplayTagTree()
587 Возвращает bReturnValue
```

<a id="sym-170901"></a>

## FGameplayTagsEditorModule::DeleteTagsFromINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 590 · function

```
void FGameplayTagsEditorModule::DeleteTagsFromINI(const TArray<TSharedPtr<FGameplayTagNode>> & TagNodesToDelete)
```

AST · строки 590–618

```
592 Объявляет — TMap<UObject*, FString> ObjectsToUpdateConfig;
593 Объявляет — const bool bOnlyLog = true;
596 Объявляет — FScopedSlowTask SlowTask(TagNodesToDelete.Num(), LOCTEXT("RemovingTags", "Removing Tags"));
597 Перебор — for (const TSharedPtr<FGameplayTagNode>& TagNodeToDelete : TagNodesToDelete)
599   Если (ensure(!TagNodeToDelete->GetCompleteTagName().IsNone()))
601     Вызывает SlowTask.EnterProgressFrame()
602     Если (TagNodeToDelete.IsValid())
604       Вызывает DeleteTagFromINIInternal(TagNodeToDelete, bOnlyLog, ObjectsToUpdateConfig)
606     Вызывает ensureMsgf(!TagNodeToDelete->GetCompleteTagName().IsNone(), TEXT("A 'None' tag here implies somone may have added a EditorRefreshGameplayTagTree() call in DeleteTagFromINI. Do not do this, the refresh must happen after the bulk operation is done."))
611 Если (ObjectsToUpdateConfig.Num() > 0)
613   Вызывает UpdateTagSourcesAfterDelete(bOnlyLog, ObjectsToUpdateConfig)
615   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
616   Вызывает Manager.EditorRefreshGameplayTagTree()
```

<a id="sym-170902"></a>

## FGameplayTagsEditorModule::DeleteTagFromINIInternal

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 620 · function

```
bool FGameplayTagsEditorModule::DeleteTagFromINIInternal(const TSharedPtr<FGameplayTagNode> & TagNodeToDelete,bool bOnlyLog,TMap<UObject *,FString> & OutObjectsToUpdateConfig)
```

AST · строки 620–756

```
622 Объявляет — FName TagName = TagNodeToDelete->GetCompleteTagName();
624 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
625 Объявляет — UGameplayTagsSettings* Settings = GetMutableDefault<UGameplayTagsSettings>();
627 Объявляет — FString Comment;
628 Объявляет — TArray<FName> TagSourceNames;
629 Объявляет — bool bTagIsExplicit;
630 Объявляет — bool bTagIsRestricted;
631 Объявляет — bool bTagAllowsNonRestrictedChildren;
633 Если (DeleteTagRedirector(TagName, bOnlyLog, false, &OutObjectsToUpdateConfig))
635   Возвращает true
638 Если (!Manager.GetTagEditorData(TagName, Comment, TagSourceNames, bTagIsExplicit, bTagIsRestricted, bTagAllowsNonRestrictedChildren))
640   Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagFailureNoTag", "Cannot delete tag {0}, does not exist!"), FText::FromName(TagName)), 10.0f, true, bOnlyLog)
641   Возвращает false
644 Вызывает ensure(bTagIsRestricted == TagNodeToDelete->IsRestrictedGameplayTag())
647 Если (!bTagIsExplicit || TagSourceNames.Num() == 0)
649   Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagFailureNoSource", "Cannot delete tag {0} as it is implicit, remove children manually"), FText::FromName(TagName)), 10.0f, true, bOnlyLog)
650   Возвращает false
653 Объявляет — FGameplayTag ActualTag = Manager.RequestGameplayTag(TagName);
654 Объявляет — FGameplayTagContainer ChildTags = Manager.RequestGameplayTagChildrenInDictionary(ActualTag);
656 Объявляет — TArray<FName> TagsThatWillBeDeleted;
658 Вызывает TagsThatWillBeDeleted.Add(TagName)
660 Объявляет — FGameplayTag ParentTag = ActualTag.RequestDirectParent();
661 Цикл с условием — while (ParentTag.IsValid() && !Manager.FindTagNode(ParentTag)->IsExplicitTag())
664   Объявляет — FGameplayTagContainer ParentChildTags = Manager.RequestGameplayTagChildrenInDictionary(ParentTag);
666   Вызывает ensure(ParentChildTags.HasTagExact(ActualTag))
667   Если (ParentChildTags.Num() == 1)
670     Вызывает TagsThatWillBeDeleted.Add(ParentTag.GetTagName())
671     Записывает в ParentTag значение ParentTag.RequestDirectParent()
673   Иначе
675     Выходит из ближайшего цикла или switch — break;
679 Перебор — for (FName TagNameToDelete : TagsThatWillBeDeleted)
682   Объявляет — FAssetIdentifier TagId = FAssetIdentifier(FGameplayTag::StaticStruct(), TagNameToDelete);
683   Объявляет — TArray<FAssetIdentifier> Referencers;
685   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
686   Вызывает AssetRegistryModule.Get().GetReferencers(TagId, Referencers, UE::AssetRegistry::EDependencyCategory::SearchableName)
688   Если (Referencers.Num() > 0)
690     Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagFailureBadSource_Referenced", "Cannot delete tag {0}, still referenced by {1} and possibly others"), FText::FromName(TagNameToDelete), FText::FromString(Referencers[0].ToString())), 10.0f, true, bOnlyLog)
692     Возвращает false
696 Объявляет — bool bRemovedAny = false;
697 Перебор — for (const FName& TagSourceName : TagSourceNames)
699   Объявляет — const FGameplayTagSource* TagSource = Manager.FindTagSource(TagSourceName);
701   Если (bTagIsRestricted && !TagSource->SourceRestrictedTagList)
703     Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagFailureBadSource", "Cannot delete tag {0} from source {1}, remove manually"), FText::FromName(TagName), FText::FromName(TagSourceName)), 10.0f, true, bOnlyLog)
704     Переходит к следующей итерации — continue;
707   Если (!bTagIsRestricted && !TagSource->SourceTagList)
709     Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagFailureBadSource", "Cannot delete tag {0} from source {1}, remove manually"), FText::FromName(TagName), FText::FromName(TagSourceName)), 10.0f, true, bOnlyLog)
710     Переходит к следующей итерации — continue;
714   Объявляет — const FString& ConfigFileName = bTagIsRestricted ? TagSource->SourceRestrictedTagList->ConfigFileName : TagSource->SourceTagList->ConfigFileName;
716   Объявляет — int32 NumRemoved = 0;
717   Если (bTagIsRestricted)
719     Записывает в NumRemoved значение TagSource->SourceRestrictedTagList->RestrictedGameplayTagList.RemoveAll([&TagName](const FRestrictedGameplayTagTableRow& Row) { return Row.Tag == TagName; })
720     Если (NumRemoved > 0)
722       Вызывает OutObjectsToUpdateConfig.Add(TagSource->SourceRestrictedTagList, ConfigFileName)
725   Иначе
727     Записывает в NumRemoved значение TagSource->SourceTagList->GameplayTagList.RemoveAll([&TagName](const FGameplayTagTableRow& Row) { return Row.Tag == TagName; })
728     Если (NumRemoved > 0)
730       Вызывает OutObjectsToUpdateConfig.Add(TagSource->SourceTagList, ConfigFileName)
734   Если (NumRemoved > 0)
737     Если (ChildTags.Num() > 0)
739       Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagChildrenExist", "Deleted explicit tag {0}, still exists implicitly due to children"), FText::FromName(TagName)), 5.0f, false, bOnlyLog)
741     Иначе
743       Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTag", "Deleted tag {0}"), FText::FromName(TagName)), 5.0f, false, bOnlyLog)
746     Записывает в bRemovedAny значение true
750 Если (!bRemovedAny)
752   Вызывает ShowNotification(FText::Format(LOCTEXT("RemoveTagFailureNoTag", "Cannot delete tag {0}, does not exist!"), FText::FromName(TagName)), 10.0f, true, bOnlyLog)
755 Возвращает bRemovedAny
```

<a id="sym-170903"></a>

## FGameplayTagsEditorModule::DeleteTagFromINIInternal::__anon3ae52efd0202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 719 · function

```
FGameplayTagsEditorModule::DeleteTagFromINIInternal::__anon3ae52efd0202(const FRestrictedGameplayTagTableRow& Row)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — [&TagName]
719 Возвращает Row.Tag == TagName
```

<a id="sym-170904"></a>

## FGameplayTagsEditorModule::DeleteTagFromINIInternal::__anon3ae52efd0302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 727 · function

```
FGameplayTagsEditorModule::DeleteTagFromINIInternal::__anon3ae52efd0302(const FGameplayTagTableRow& Row)
```

Лямбда AST · строки 727–727

```
727 Захват лямбды — [&TagName]
727 Возвращает Row.Tag == TagName
```

<a id="sym-170905"></a>

## FGameplayTagsEditorModule::UpdateTagSourcesAfterDelete

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 758 · function

```
void FGameplayTagsEditorModule::UpdateTagSourcesAfterDelete(bool bOnlyLog,const TMap<UObject *,FString> & ObjectsToUpdateConfig)
```

AST · строки 758–782

```
760 Объявляет — TSet<FString> ConfigFileNames;
761 Цикл — for (auto ObjectToUpdateIt = ObjectsToUpdateConfig.CreateConstIterator(); ObjectToUpdateIt; ++ObjectToUpdateIt)
763   Вызывает ConfigFileNames.Add(ObjectToUpdateIt.Value())
766 Объявляет — FScopedSlowTask SlowTask(ObjectsToUpdateConfig.Num() + ConfigFileNames.Num(), LOCTEXT("UpdateTagSourcesAfterDelete", "Updating Tag Sources"));
768 Вызывает GameplayTagsUpdateSourceControl(ConfigFileNames.Array(), bOnlyLog)
770 Цикл — for (auto ObjectToUpdateIt = ObjectsToUpdateConfig.CreateConstIterator(); ObjectToUpdateIt; ++ObjectToUpdateIt)
772   Вызывает SlowTask.EnterProgressFrame()
773   Вызывает check(ObjectToUpdateIt.Key())
774   Вызывает ObjectToUpdateIt.Key()->TryUpdateDefaultConfigFile(ObjectToUpdateIt.Value())
777 Перебор — for (const FString& ConfigFileName : ConfigFileNames)
779   Вызывает SlowTask.EnterProgressFrame()
780   Вызывает GConfig->LoadFile(ConfigFileName)
```

<a id="sym-170906"></a>

## FGameplayTagsEditorModule::UpdateTagInINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 784 · function

```
bool FGameplayTagsEditorModule::UpdateTagInINI(const FString & TagToUpdate,const FString & Comment,bool bIsRestrictedTag,bool bAllowNonRestrictedChildren)
```

AST · строки 784–849

```
786 Объявляет — FName TagName = FName(*TagToUpdate);
788 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
789 Объявляет — UGameplayTagsSettings* Settings = GetMutableDefault<UGameplayTagsSettings>();
791 Объявляет — FString OldComment;
792 Объявляет — FName TagSourceName;
793 Объявляет — bool bTagIsExplicit;
794 Объявляет — bool bTagWasRestricted;
795 Объявляет — bool bTagDidAllowNonRestrictedChildren;
797 Объявляет — bool bSuccess = false;
799 Если (Manager.GetTagEditorData(TagName, OldComment, TagSourceName, bTagIsExplicit, bTagWasRestricted, bTagDidAllowNonRestrictedChildren))
801   Если (const FGameplayTagSource* TagSource = Manager.FindTagSource(TagSourceName))
804     Если (bTagDidAllowNonRestrictedChildren && !bAllowNonRestrictedChildren)
806       Объявляет — FGameplayTag ActualTag = Manager.RequestGameplayTag(TagName);
807       Объявляет — FGameplayTagContainer ChildTags = Manager.RequestGameplayTagDirectDescendantsInDictionary(ActualTag, EGameplayTagSelectionType::NonRestrictedOnly);
808       Если (!ChildTags.IsEmpty())
810         Вызывает ShowNotification(LOCTEXT("ToggleAllowNonRestrictedChildrenFailure", "Cannot prevent non-restricted children since some already exist! Delete them first."), 10.0f, true)
811         Возвращает false
815     Объявляет — UObject* TagListObj = nullptr;
816     Объявляет — FString ConfigFileName;
818     Если (bIsRestrictedTag && TagSource->SourceRestrictedTagList)
820       Объявляет — URestrictedGameplayTagsList* RestrictedTagList = TagSource->SourceRestrictedTagList;
821       Записывает в TagListObj значение RestrictedTagList
822       Записывает в ConfigFileName значение RestrictedTagList->ConfigFileName
824       Цикл — for (int32 i = 0; i < RestrictedTagList->RestrictedGameplayTagList.Num(); i++)
826         Если (RestrictedTagList->RestrictedGameplayTagList[i].Tag == TagName)
828           Записывает в RestrictedTagList->RestrictedGameplayTagList[i].bAllowNonRestrictedChildren значение bAllowNonRestrictedChildren
829           Записывает в bSuccess значение true
830           Выходит из ближайшего цикла или switch — break;
835     Если (bSuccess)
838       Вызывает GameplayTagsUpdateSourceControl(ConfigFileName)
839       Вызывает TagListObj->TryUpdateDefaultConfigFile(ConfigFileName)
840       Вызывает GameplayTagsUpdateSourceControl(ConfigFileName)
842       Вызывает GConfig->LoadFile(ConfigFileName)
848 Возвращает bSuccess
```

<a id="sym-170907"></a>

## FGameplayTagsEditorModule::RenameTagInINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 851 · function

```
bool FGameplayTagsEditorModule::RenameTagInINI(const FString & TagToRename,const FString & TagToRenameTo,bool bRenameChildren)
```

AST · строки 851–941

```
853 Объявляет — FName OldTagName = FName(*TagToRename);
854 Объявляет — FName NewTagName = FName(*TagToRenameTo);
856 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
858 Если (bRenameChildren)
860   Объявляет — FGameplayTag ActualTag = Manager.RequestGameplayTag(OldTagName);
861   Объявляет — const FGameplayTagContainer Children = Manager.RequestGameplayTagDirectDescendantsInDictionary(ActualTag, EGameplayTagSelectionType::All);
863   Перебор — for (const FGameplayTag& ChildTag : Children.GetGameplayTagArray())
865     Объявляет — FString NewTag = ChildTag.ToString().Replace(*(TagToRename + '.'), *(TagToRenameTo + '.'), ESearchCase::CaseSensitive);
866     Вызывает RenameTagInINI(ChildTag.ToString(), NewTag, true)
870 Объявляет — FString OldComment, NewComment;
871 Объявляет — FName OldTagSourceName, NewTagSourceName;
872 Объявляет — bool bTagIsExplicit;
873 Объявляет — bool bTagIsRestricted;
874 Объявляет — bool bTagAllowsNonRestrictedChildren;
877 Вызывает DeleteTagRedirector(NewTagName)
878 Вызывает DeleteTagRedirector(OldTagName)
880 Объявляет — const FGameplayTagSource* OldTagSource = nullptr;
881 Если (Manager.GetTagEditorData(OldTagName, OldComment, OldTagSourceName, bTagIsExplicit, bTagIsRestricted, bTagAllowsNonRestrictedChildren))
884   Если (!Manager.GetTagEditorData(NewTagName, NewComment, NewTagSourceName, bTagIsExplicit, bTagIsRestricted, bTagAllowsNonRestrictedChildren))
886     Если (!AddNewGameplayTagToINI(TagToRenameTo, OldComment, OldTagSourceName, bTagIsRestricted, bTagAllowsNonRestrictedChildren))
889       Возвращает false
894   Записывает в OldTagSource значение Manager.FindTagSource(OldTagSourceName)
896   Если (OldTagSource && OldTagSource->SourceTagList)
898     Объявляет — UGameplayTagsList* TagList = OldTagSource->SourceTagList;
900     Цикл — for (int32 i = 0; i < TagList->GameplayTagList.Num(); i++)
902       Если (TagList->GameplayTagList[i].Tag == OldTagName)
904         Вызывает TagList->GameplayTagList.RemoveAt(i)
906         Вызывает TagList->TryUpdateDefaultConfigFile(TagList->ConfigFileName)
907         Вызывает GameplayTagsUpdateSourceControl(TagList->ConfigFileName)
908         Вызывает GConfig->LoadFile(TagList->ConfigFileName)
910         Выходит из ближайшего цикла или switch — break;
914   Иначе
916     Вызывает ShowNotification(FText::Format(LOCTEXT("RenameFailure", "Tag {0} redirector was created but original tag was not destroyed as it has children"), FText::FromString(TagToRename)), 10.0f, true)
921 Объявляет — FGameplayTagRedirect Redirect;
922 Записывает в Redirect.OldTagName значение OldTagName
923 Записывает в Redirect.NewTagName значение NewTagName
925 Объявляет — UGameplayTagsList* ListToUpdate = (OldTagSource && OldTagSource->SourceTagList) ? OldTagSource->SourceTagList.Get() : GetMutableDefault<UGameplayTagsSettings>();
926 Вызывает check(ListToUpdate)
928 Вызывает ListToUpdate->GameplayTagRedirects.AddUnique(Redirect)
930 Вызывает GameplayTagsUpdateSourceControl(ListToUpdate->ConfigFileName)
931 Вызывает ListToUpdate->TryUpdateDefaultConfigFile(ListToUpdate->ConfigFileName)
932 Вызывает GConfig->LoadFile(ListToUpdate->ConfigFileName)
934 Вызывает ShowNotification(FText::Format(LOCTEXT("AddTagRedirect", "Renamed tag {0} to {1}"), FText::FromString(TagToRename), FText::FromString(TagToRenameTo)), 3.0f)
936 Вызывает Manager.EditorRefreshGameplayTagTree()
938 Вызывает WarnAboutRestart()
940 Возвращает true
```

<a id="sym-170908"></a>

## FGameplayTagsEditorModule::MoveTagsBetweenINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 943 · function

```
bool FGameplayTagsEditorModule::MoveTagsBetweenINI(const TArray<FString> & TagsToMove,const FName & TargetTagSource,TArray<FString> & OutTagsMoved,TArray<FString> & OutFailedToMoveTags)
```

AST · строки 943–1059

```
945 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
948 Объявляет — FGameplayTagSource* NewTagSource = Manager.FindTagSource(TargetTagSource);
949 Если (NewTagSource == nullptr)
951   Вызывает ShowNotification(FText::Format(LOCTEXT("MoveTagsFailure_UnknownTarget", "Failed to move tags as target {0} could not be found"), FText::FromName(TargetTagSource)), 10.0f, true)
952   Возвращает false
955 Если (NewTagSource->SourceType != EGameplayTagSourceType::DefaultTagList && NewTagSource->SourceType != EGameplayTagSourceType::TagList)
957   Вызывает ShowNotification(FText::Format(LOCTEXT("MoveTagsFailure_UnsupportedTarget", "Invalid target source `{0}`! Tags can only be moved to DefaultTagList and TagList target sources."), FText::FromName(TargetTagSource)), 10.0f, true)
958   Возвращает false
961 Вызывает ensure(NewTagSource->SourceTagList)
964 Объявляет — TSet<UGameplayTagsList*> ModifiedTagsList;
967 Перебор — for (const FString& TagToMove : TagsToMove)
969   Объявляет — FString Comment;
970   Объявляет — TArray<FName> TagSourceNames;
971   Объявляет — bool bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren;
972   Вызывает Manager.GetTagEditorData(FName(TagToMove), Comment, TagSourceNames, bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren)
974   Если (bIsRestrictedTag)
976     Вызывает ShowNotification(FText::Format(LOCTEXT("MoveTagsFailure_RestrictedTag", "Restriced Tag {0} cannot be moved"), FText::FromString(TagToMove)), 10.0f, true)
977     Вызывает OutFailedToMoveTags.Add(TagToMove)
978     Переходит к следующей итерации — continue;
981   Если (TagSourceNames.IsEmpty())
983     Вызывает ShowNotification(FText::Format(LOCTEXT("MoveTagsFailure_UnknownSource", "Tag {0} sources could not be found"), FText::FromString(TagToMove)), 10.0f, true)
984     Вызывает OutFailedToMoveTags.Add(TagToMove)
985     Переходит к следующей итерации — continue;
987   Иначе
987     Если (TagSourceNames.Num() > 1)
989       Вызывает UE_LOGF(LogGameplayTags, Display, "%d tag sources found for tag %ls. Moving first found ini source only! (DefaultTagList or TagList)", TagSourceNames.Num(), *TagToMove)
993   Объявляет — FGameplayTagSource* OldTagSource = nullptr;
994   Перебор — for (FName TagSourceName : TagSourceNames)
996     Объявляет — FGameplayTagSource* TagSource = Manager.FindTagSource(TagSourceName);
997     Если (TagSource != nullptr && (TagSource->SourceType == EGameplayTagSourceType::DefaultTagList || TagSource->SourceType == EGameplayTagSourceType::TagList))
999       Записывает в OldTagSource значение TagSource
1000       Выходит из ближайшего цикла или switch — break;
1004   Если (OldTagSource == nullptr)
1006     Вызывает ShowNotification(FText::Format(LOCTEXT("MoveTagsFailure_InvalidSource", "Invalid source for `{0}`! Tags can only be moved from DefaultTagList and TagList sources."), FText::FromString(TagToMove)), 10.0f, true)
1007     Вызывает OutFailedToMoveTags.Add(TagToMove)
1008     Переходит к следующей итерации — continue;
1011   Вызывает ensure(OldTagSource->SourceTagList)
1013   Объявляет — bool bFound = false;
1014   Объявляет — FName TagToMoveName(TagToMove);
1017   Объявляет — TArray<FGameplayTagTableRow>& GameplayTagList = OldTagSource->SourceTagList->GameplayTagList;
1018   Цикл — for (int32 Index = 0; Index < GameplayTagList.Num(); ++Index)
1020     Если (GameplayTagList[Index].Tag == TagToMoveName)
1022       Вызывает GameplayTagList.RemoveAt(Index)
1023       Вызывает ModifiedTagsList.Add(OldTagSource->SourceTagList)
1024       Записывает в bFound значение true
1025       Выходит из ближайшего цикла или switch — break;
1029   Если (bFound)
1032     Вызывает NewTagSource->SourceTagList->GameplayTagList.AddUnique(FGameplayTagTableRow(FName(TagToMove), Comment))
1033     Вызывает ModifiedTagsList.Add(NewTagSource->SourceTagList)
1035     Вызывает OutTagsMoved.Add(TagToMove)
1037   Иначе
1039     Вызывает ShowNotification(FText::Format(LOCTEXT("MoveTagsFailure_TagNotFound", "Tag {0} could not be found in the source tag list {0}"), FText::FromString(TagToMove), FText::FromString(OldTagSource->SourceTagList->ConfigFileName)), 10.0f, true)
1040     Вызывает OutFailedToMoveTags.Add(TagToMove)
1045 Перебор — for (UGameplayTagsList* TagsList : ModifiedTagsList)
1047   Вызывает GameplayTagsUpdateSourceControl(TagsList->ConfigFileName)
1049   Вызывает TagsList->SortTags()
1050   Вызывает TagsList->TryUpdateDefaultConfigFile(TagsList->ConfigFileName)
1052   Вызывает GConfig->LoadFile(TagsList->ConfigFileName)
1053 Операция — ;
1056 Вызывает Manager.EditorRefreshGameplayTagTree()
1058 Возвращает true
```

<a id="sym-170909"></a>

## FGameplayTagsEditorModule::AddTransientEditorGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1061 · function

```
bool FGameplayTagsEditorModule::AddTransientEditorGameplayTag(const FString & NewTransientTag)
```

AST с фрагментами · строки 1061–1080

```
1063 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1065 Если (NewTransientTag.IsEmpty())
1067   Возвращает false
1070 Вызывает Manager.TransientEditorTags.Add(*NewTransientTag)
1073 Объявляет — FString PerfMessage = FString::Printf(TEXT("ConstructGameplayTagTree GameplayTag tables after adding new transient tag"));
1074 Вызывает SCOPE_LOG_TIME_IN_SECONDS(*PerfMessage, nullptr) Manager.EditorRefreshGameplayTagTree()
1079 Возвращает true
```

<a id="sym-170910"></a>

## FGameplayTagsEditorModule::AddNewGameplayTagSource

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1082 · function

```
bool FGameplayTagsEditorModule::AddNewGameplayTagSource(const FString & NewTagSource,const FString & RootDirToUse=FString ())
```

AST · строки 1082–1109

```
1084 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1086 Если (NewTagSource.IsEmpty())
1088   Возвращает false
1092 Объявляет — FName TagSourceName;
1093 Если (NewTagSource.EndsWith(TEXT(".ini")))
1095   Записывает в TagSourceName значение FName(*NewTagSource)
1097 Иначе
1099   Записывает в TagSourceName значение FName(*(NewTagSource + TEXT(".ini")))
1102 Вызывает Manager.FindOrAddTagSource(TagSourceName, EGameplayTagSourceType::TagList, RootDirToUse)
1104 Вызывает ShowNotification(FText::Format(LOCTEXT("AddTagSource", "Added {0} as a source for saving new tags"), FText::FromName(TagSourceName)), 3.0f)
1106 Вызывает IGameplayTagsModule::OnTagSettingsChanged.Broadcast()
1108 Возвращает true
```

<a id="sym-170911"></a>

## FGameplayTagsEditorModule::MakeGameplayTagContainerWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1111 · function

```
TSharedRef<SWidget> FGameplayTagsEditorModule::MakeGameplayTagContainerWidget(FOnSetGameplayTagContainer OnSetTag,TSharedPtr<FGameplayTagContainer> GameplayTagContainer,const FString & FilterString)
```

AST · строки 1111–1136

```
1113 Если (!GameplayTagContainer.IsValid())
1115   Возвращает SNullWidget::NullWidget
1118 Объявляет — TArray<FGameplayTagContainer> EditableContainers;
1119 Вызывает EditableContainers.Emplace(*GameplayTagContainer)
1121 Объявляет — SGameplayTagPicker::FOnTagChanged OnChanged = SGameplayTagPicker::FOnTagChanged::CreateLambda([OnSetTag, GameplayTagContainer](const TArray<FGameplayTagContainer>& TagContainers) { if (TagContainers.Num() > 0) { *GameplayTagContainer.Get() = TagContainers[0]; OnSetTag.Execute(*GameplayTagContainer.Get()); } });
1130 Возвращает SNew(SGameplayTagPicker) .TagContainers(EditableContainers) .Filter(FilterString) .ReadOnly(false) .MultiSelect(true) .OnTagChanged(OnChanged)
```

<a id="sym-170912"></a>

## FGameplayTagsEditorModule::MakeGameplayTagContainerWidget::__anon3ae52efd0402

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1122 · function

```
FGameplayTagsEditorModule::MakeGameplayTagContainerWidget::__anon3ae52efd0402(const TArray<FGameplayTagContainer>& TagContainers)
```

Лямбда AST · строки 1122–1128

```
1121 Захват лямбды — [OnSetTag, GameplayTagContainer]
1123 Если (TagContainers.Num() > 0)
1125   Записывает в *GameplayTagContainer.Get() значение TagContainers[0]
1126   Вызывает OnSetTag.Execute(*GameplayTagContainer.Get())
```

<a id="sym-170913"></a>

## FGameplayTagsEditorModule::MakeGameplayTagWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1138 · function

```
TSharedRef<SWidget> FGameplayTagsEditorModule::MakeGameplayTagWidget(FOnSetGameplayTag OnSetTag,TSharedPtr<FGameplayTag> GameplayTag,const FString & FilterString)
```

AST · строки 1138–1163

```
1140 Если (!GameplayTag.IsValid())
1142   Возвращает SNullWidget::NullWidget
1145 Объявляет — TArray<FGameplayTagContainer> EditableContainers;
1146 Вызывает EditableContainers.Emplace(*GameplayTag)
1148 Объявляет — SGameplayTagPicker::FOnTagChanged OnChanged = SGameplayTagPicker::FOnTagChanged::CreateLambda([OnSetTag, GameplayTag](const TArray<FGameplayTagContainer>& TagContainers) { if (TagContainers.Num() > 0) { *GameplayTag.Get() = TagContainers[0].First(); OnSetTag.Execute(*GameplayTag.Get()); } });
1157 Возвращает SNew(SGameplayTagPicker) .TagContainers(EditableContainers) .Filter(FilterString) .ReadOnly(false) .MultiSelect(false) .OnTagChanged(OnChanged)
```

<a id="sym-170914"></a>

## FGameplayTagsEditorModule::MakeGameplayTagWidget::__anon3ae52efd0502

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1149 · function

```
FGameplayTagsEditorModule::MakeGameplayTagWidget::__anon3ae52efd0502(const TArray<FGameplayTagContainer>& TagContainers)
```

Лямбда AST · строки 1149–1155

```
1148 Захват лямбды — [OnSetTag, GameplayTag]
1150 Если (TagContainers.Num() > 0)
1152   Записывает в *GameplayTag.Get() значение TagContainers[0].First()
1153   Вызывает OnSetTag.Execute(*GameplayTag.Get())
```

<a id="sym-170915"></a>

## FGameplayTagsEditorModule::GetUnusedGameplayTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1165 · function

```
void FGameplayTagsEditorModule::GetUnusedGameplayTags(TArray<TSharedPtr<FGameplayTagNode>> & OutUnusedTags)
```

AST · строки 1165–1315

```
1167 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
1168 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1169 Объявляет — int32 NumUsedExplicitTags = 0;
1170 Объявляет — TSet<FString> AllConfigValues;
1171 Объявляет — TMultiMap<FName, FName> RerverseRedirectorMap;
1175 Объявляет — TArray<FString> AllConfigFilenames;
1176 Вызывает GConfig->GetConfigFilenames(AllConfigFilenames)
1178 Перебор — for (const FString& ConfigFilename : AllConfigFilenames)
1180   Если (FConfigFile* ConfigFile = GConfig->FindConfigFile(ConfigFilename))
1182     Перебор — for (const TPair<FString, FConfigSection>& FileIt : AsConst(*ConfigFile))
1184       Объявляет — const FString& SectionName = FileIt.Key;
1187       Если (SectionName != TEXT("/Script/GameplayTags.GameplayTagsSettings") && SectionName != TEXT("/Script/GameplayTags.GameplayTagsList"))
1189         Перебор — for (const TPair<FName, FConfigValue>& SectionIt : FileIt.Value)
1191           Объявляет — const FString& ConfigValue = SectionIt.Value.GetValue();
1194           Если (!ConfigValue.IsNumeric())
1196             Вызывает AllConfigValues.Add(ConfigValue)
1206 Объявляет — UGameplayTagsSettings* Settings = GetMutableDefault<UGameplayTagsSettings>();
1207 Перебор — for (const FGameplayTagRedirect& Redirect : Settings->GameplayTagRedirects)
1209   Вызывает RerverseRedirectorMap.Add(Redirect.NewTagName, Redirect.OldTagName)
1212 Объявляет — FScopedSlowTask SlowTask((float)Manager.GetNumGameplayTagNodes(), LOCTEXT("PopulatingUnusedTags", "Populating Unused Tags"));
1215 Объявляет — auto IsNodeUsed = [&AssetRegistry, &AllConfigValues, &RerverseRedirectorMap](const TSharedPtr<FGameplayTagNode>& Node) -> bool { // Look for references to the input tag or any of its old names if there were redirectors FName InitialTagName = Node->GetCompleteTagName(); TArray<FName> TagsToCheck = { InitialTagName }; RerverseRedirectorMap.MultiFind(InitialTagName, TagsToCheck); for (const FName& TagName : TagsToCheck) { // Look for asset references FAssetIdentifier TagId = FAssetIdentifier(FGameplayTag::StaticStruct(), TagName); TArray<FAssetIdentifier> Referencers; AssetRegistry.GetReferencers(TagId, Referencers, UE::AssetRegistry::EDependencyCategory::SearchableName); if (Referencers.Num() != 0) { return true; } // Look for config references FString TagString = TagName.ToString(); for (const FString& ConfigValue : AllConfigValues) { if (ConfigValue.Contains(TagString)) { return true; } } } return false; };
1248 Объявляет — TFunction<void(const TSharedPtr<FGameplayTagNode>&)> RecursiveProcessTagNode;
1249 Записывает в RecursiveProcessTagNode значение [&RecursiveProcessTagNode, &NumUsedExplicitTags, &Manager, &SlowTask, &IsNodeUsed, &OutUnusedTags](const TSharedPtr<FGameplayTagNode>& Node) { check(Node.IsValid()); SlowTask.EnterProgressFrame(); if (Node->IsExplicitTag()) { bool bSourcesDetectable = false; for (const FName& SourceName : Node->GetAllSourceNames()) { const FGameplayTagSource* TagSource = Manager.FindTagSource(SourceName); if (TagSource && (TagSource->SourceType == EGameplayTagSourceType::DefaultTagList || TagSource->SourceType == EGameplayTagSourceType::TagList || TagSource->SourceType == EGameplayTagSourceType::RestrictedTagList)) { bSourcesDetectable = true; } else { bSourcesDetectable = false; break; } } if (bSourcesDetectable && !IsNodeUsed(Node)) { OutUnusedTags.Add(Node); } else { NumUsedExplicitTags++; } } // Iterate children recursively const int32 NumUsedExplicitTagsBeforeChildren = NumUsedExplicitTags; const int32 NumUnusedExplicitTagsBeforeChildren = OutUnusedTags.Num(); const TArray<TSharedPtr<FGameplayTagNode>>& ChildNodes = Node->GetChildTagNodes(); for (const TSharedPtr<FGameplayTagNode>& ChildNode : ChildNodes) { RecursiveProcessTagNode(ChildNode); } // Implicit tags need at least one explicit child in order to exist. // If an implicit tag is referenced, treat the last explicit child as being referenced too const bool bAtLeastOneUsedExplicitChild = NumUsedExplicitTags > NumUsedExplicitTagsBeforeChildren; const bool bAtLeastOneUnusedExplicitChild = OutUnusedTags.Num() > NumUnusedExplicitTagsBeforeChildren; if (!Node->IsExplicitTag() && !bAtLeastOneUsedExplicitChild && bAtLeastOneUnusedExplicitChild) { // This is an implicit tag that has only unused explicit children. If this tag is referenced, then remove the last unused child from the list if (IsNodeUsed(Node)) { // This implicit tag is referenced. Remove the last unused child as this tag is using that child in order to exist. OutUnusedTags.RemoveAt(OutUnusedTags.Num() - 1, 1, EAllowShrinking::No); NumUsedExplicitTags++; } } }
1309 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> AllRoots;
1310 Вызывает Manager.GetFilteredGameplayRootTags(TEXT(""), AllRoots)
1311 Перебор — for (const TSharedPtr<FGameplayTagNode>& Root : AllRoots)
1313   Вызывает RecursiveProcessTagNode(Root)
```

<a id="sym-170916"></a>

## FGameplayTagsEditorModule::GetUnusedGameplayTags::__anon3ae52efd0602

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1216 · function

```
bool FGameplayTagsEditorModule::GetUnusedGameplayTags::__anon3ae52efd0602(const TSharedPtr<FGameplayTagNode>& Node)
```

Лямбда AST · строки 1216–1245

```
1215 Захват лямбды — [&AssetRegistry, &AllConfigValues, &RerverseRedirectorMap]
1218 Объявляет — FName InitialTagName = Node->GetCompleteTagName();
1219 Объявляет — TArray<FName> TagsToCheck = { InitialTagName };
1220 Вызывает RerverseRedirectorMap.MultiFind(InitialTagName, TagsToCheck)
1222 Перебор — for (const FName& TagName : TagsToCheck)
1225   Объявляет — FAssetIdentifier TagId = FAssetIdentifier(FGameplayTag::StaticStruct(), TagName);
1226   Объявляет — TArray<FAssetIdentifier> Referencers;
1227   Вызывает AssetRegistry.GetReferencers(TagId, Referencers, UE::AssetRegistry::EDependencyCategory::SearchableName)
1228   Если (Referencers.Num() != 0)
1230     Возвращает true
1234   Объявляет — FString TagString = TagName.ToString();
1235   Перебор — for (const FString& ConfigValue : AllConfigValues)
1237     Если (ConfigValue.Contains(TagString))
1239       Возвращает true
1244 Возвращает false
```

<a id="sym-170917"></a>

## FGameplayTagsEditorModule::GetUnusedGameplayTags::__anon3ae52efd0702

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1250 · function

```
FGameplayTagsEditorModule::GetUnusedGameplayTags::__anon3ae52efd0702(const TSharedPtr<FGameplayTagNode>& Node)
```

Лямбда AST · строки 1250–1306

```
1249 Захват лямбды — [&RecursiveProcessTagNode, &NumUsedExplicitTags, &Manager, &SlowTask, &IsNodeUsed, &OutUnusedTags]
1251 Вызывает check(Node.IsValid())
1253 Вызывает SlowTask.EnterProgressFrame()
1255 Если (Node->IsExplicitTag())
1257   Объявляет — bool bSourcesDetectable = false;
1258   Перебор — for (const FName& SourceName : Node->GetAllSourceNames())
1260     Объявляет — const FGameplayTagSource* TagSource = Manager.FindTagSource(SourceName);
1261     Если (TagSource && (TagSource->SourceType == EGameplayTagSourceType::DefaultTagList || TagSource->SourceType == EGameplayTagSourceType::TagList || TagSource->SourceType == EGameplayTagSourceType::RestrictedTagList))
1264       Записывает в bSourcesDetectable значение true
1266     Иначе
1268       Записывает в bSourcesDetectable значение false
1269       Выходит из ближайшего цикла или switch — break;
1273   Если (bSourcesDetectable && !IsNodeUsed(Node))
1275     Вызывает OutUnusedTags.Add(Node)
1277   Иначе
1279     Операция — NumUsedExplicitTags++
1284 Объявляет — const int32 NumUsedExplicitTagsBeforeChildren = NumUsedExplicitTags;
1285 Объявляет — const int32 NumUnusedExplicitTagsBeforeChildren = OutUnusedTags.Num();
1286 Объявляет — const TArray<TSharedPtr<FGameplayTagNode>>& ChildNodes = Node->GetChildTagNodes();
1287 Перебор — for (const TSharedPtr<FGameplayTagNode>& ChildNode : ChildNodes)
1289   Вызывает RecursiveProcessTagNode(ChildNode)
1294 Объявляет — const bool bAtLeastOneUsedExplicitChild = NumUsedExplicitTags > NumUsedExplicitTagsBeforeChildren;
1295 Объявляет — const bool bAtLeastOneUnusedExplicitChild = OutUnusedTags.Num() > NumUnusedExplicitTagsBeforeChildren;
1296 Если (!Node->IsExplicitTag() && !bAtLeastOneUsedExplicitChild && bAtLeastOneUnusedExplicitChild)
1299   Если (IsNodeUsed(Node))
1302     Вызывает OutUnusedTags.RemoveAt(OutUnusedTags.Num() - 1, 1, EAllowShrinking::No)
1303     Операция — NumUsedExplicitTags++
```

<a id="sym-170918"></a>

## FGameplayTagsEditorModule::WriteCustomReport

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1317 · function

```
bool FGameplayTagsEditorModule::WriteCustomReport(FString FileName,TArray<FString> & FileLines)
```

AST · строки 1317–1349

```
1320 Объявляет — bool ReportGenerated = false;
1323 Если (FileLines.Num())
1326   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() + TEXT("Reports/"));
1327   Объявляет — FString FullPath = FString::Printf(TEXT("%s%s"), *FileLocation, *FileName);
1330   Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter(*FullPath);
1332   Если (LogFile != NULL)
1334     Цикл — for (int32 Index = 0; Index < FileLines.Num(); ++Index)
1336       Объявляет — FString LogEntry = FString::Printf(TEXT("%s"), *FileLines[Index]) + LINE_TERMINATOR;
1337       Вызывает LogFile->Serialize(TCHAR_TO_ANSI(*LogEntry), LogEntry.Len())
1340     Вызывает LogFile->Close()
1341     Операция — delete LogFile
1344     Записывает в ReportGenerated значение true
1348 Возвращает ReportGenerated
```

<a id="sym-170919"></a>

## FGameplayTagsEditorModule::DumpTagList

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsEditorModule.cpp, строка 1351 · function

```
void FGameplayTagsEditorModule::DumpTagList()
```

AST · строки 1351–1413

```
1353 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1355 Объявляет — TArray<FString> ReportLines;
1356 Объявляет — TArray<FString> ReportReferencers;
1357 Объявляет — TArray<FString> ReportSources;
1359 Вызывает ReportLines.Add(TEXT("Tag,Explicit,HasNativeSource,HasConfigSource,Reference Count,Sources Count,Comment"))
1360 Вызывает ReportReferencers.Add(TEXT("Asset,Tag"))
1361 Вызывает ReportSources.Add(TEXT("Source,Tag"))
1363 Объявляет — FGameplayTagContainer AllTags;
1364 Вызывает Manager.RequestAllGameplayTags(AllTags, true)
1366 Объявляет — TArray<FGameplayTag> ExplicitList;
1367 Вызывает AllTags.GetGameplayTagArray(ExplicitList)
1369 Вызывает ExplicitList.Sort()
1371 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1373 Перебор — for (const FGameplayTag& Tag : ExplicitList)
1375   Объявляет — TArray<FAssetIdentifier> Referencers;
1376   Объявляет — FAssetIdentifier TagId = FAssetIdentifier(FGameplayTag::StaticStruct(), Tag.GetTagName());
1377   Вызывает AssetRegistryModule.Get().GetReferencers(TagId, Referencers, UE::AssetRegistry::EDependencyCategory::SearchableName)
1379   Объявляет — FString Comment;
1380   Объявляет — TArray<FName> TagSources;
1381   Объявляет — bool bExplicit, bRestricted, bAllowNonRestrictedChildren;
1383   Вызывает Manager.GetTagEditorData(Tag.GetTagName(), Comment, TagSources, bExplicit, bRestricted, bAllowNonRestrictedChildren)
1385   Объявляет — bool bHasNative = TagSources.Contains(FGameplayTagSource::GetNativeName());
1386   Объявляет — bool bHasConfigIni = TagSources.Contains(FGameplayTagSource::GetDefaultName());
1388   Объявляет — FString TagName = Tag.ToString();
1390   Вызывает ReportLines.Add(FString::Printf(TEXT("%s,%s,%s,%s,%d,%d,\"%s\""), *TagName, bExplicit ? TEXT("true") : TEXT("false"), bHasNative ? TEXT("true") : TEXT("false"), bHasConfigIni ? TEXT("true") : TEXT("false"), Referencers.Num(), TagSources.Num(), *Comment))
1399   Перебор — for (const FAssetIdentifier& Referencer : Referencers)
1401     Вызывает ReportReferencers.Add(FString::Printf(TEXT("%s,%s"), *Referencer.ToString(), *TagName))
1404   Перебор — for (const FName& TagSource : TagSources)
1406     Вызывает ReportSources.Add(FString::Printf(TEXT("%s,%s"), *TagSource.ToString(), *TagName))
1410 Вызывает WriteCustomReport(TEXT("TagList.csv"), ReportLines)
1411 Вызывает WriteCustomReport(TEXT("TagReferencesList.csv"), ReportReferencers)
1412 Вызывает WriteCustomReport(TEXT("TagSourcesList.csv"), ReportSources)
```

<a id="sym-170920"></a>

## FGameplayTagsGraphPanelNodeFactory::CreateNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsGraphPanelNodeFactory.h, строка 11 · function

```
TSharedPtr<class SGraphNode> FGameplayTagsGraphPanelNodeFactory::CreateNode(class UEdGraphNode * InNode) const
```

AST · строки 11–19

```
13 Если (UGameplayTagsK2Node_MultiCompareBase* CompareNode = Cast<UGameplayTagsK2Node_MultiCompareBase>(InNode))
15   Возвращает SNew(SGraphNode_MultiCompareGameplayTag, CompareNode)
18 Возвращает NULL
```

<a id="sym-170921"></a>

## FGameplayTagsGraphPanelPinFactory::CreatePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsGraphPanelPinFactory.h, строка 14 · function

```
TSharedPtr<class SGraphPin> FGameplayTagsGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 14–40

```
16 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
18   Если (UScriptStruct* PinStructType = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
20     Если (PinStructType->IsChildOf(FGameplayTag::StaticStruct()))
22       Возвращает SNew(SGameplayTagGraphPin, InPin)
24     Иначе
24       Если (PinStructType->IsChildOf(FGameplayTagContainer::StaticStruct()))
26         Возвращает SNew(SGameplayTagContainerGraphPin, InPin)
28       Иначе
28         Если (PinStructType->IsChildOf(FGameplayTagQuery::StaticStruct()))
30           Возвращает SNew(SGameplayTagQueryGraphPin, InPin)
34 Иначе
34   Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_String && InPin->PinType.PinSubCategory == TEXT("LiteralGameplayTagContainer"))
36     Возвращает SNew(SGameplayTagContainerGraphPin, InPin)
39 Возвращает nullptr
```

<a id="sym-170922"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::UGameplayTagsK2Node_LiteralGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 13 · function

```
UGameplayTagsK2Node_LiteralGameplayTag::UGameplayTagsK2Node_LiteralGameplayTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-170923"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 19 · function

```
void UGameplayTagsK2Node_LiteralGameplayTag::AllocateDefaultPins()
```

AST · строки 19–23

```
21 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, TEXT("LiteralGameplayTagContainer"), TEXT("TagIn"))
22 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FGameplayTagContainer::StaticStruct(), UEdGraphSchema_K2::PN_ReturnValue)
```

<a id="sym-170924"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitleColor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 25 · function

```
FLinearColor UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.51f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FLinearColor(1.0f, 0.51f, 0.0f)
```

<a id="sym-170925"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 30 · function

```
FText UGameplayTagsK2Node_LiteralGameplayTag::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "LiteralGameplayTag", "Make Literal GameplayTagContainer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает NSLOCTEXT("K2Node", "LiteralGameplayTag", "Make Literal GameplayTagContainer")
```

<a id="sym-170926"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::CanCreateUnderSpecifiedSchema

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 35 · function

```
bool UGameplayTagsK2Node_LiteralGameplayTag::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 35–38

```
37 Возвращает Schema->IsA(UEdGraphSchema_K2::StaticClass())
```

<a id="sym-170927"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 40 · function

```
void UGameplayTagsK2Node_LiteralGameplayTag::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 40–45

```
42 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
44 Вызывает ensureMsgf(0, TEXT("GameplayTagsK2Node_LiteralGameplayTag is deprecated and should never make it to compile time"))
```

<a id="sym-170928"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 47 · function

```
void UGameplayTagsK2Node_LiteralGameplayTag::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-170929"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetMenuCategory

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 52 · function

```
FText UGameplayTagsK2Node_LiteralGameplayTag::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "ActionMenuCategory", "Gameplay Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("ActionMenuCategory", "Gameplay Tags")
```

<a id="sym-170930"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::GetDeprecationResponse

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 57 · function

```
FEdGraphNodeDeprecationResponse UGameplayTagsK2Node_LiteralGameplayTag::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

AST · строки 57–63

```
59 Объявляет — FEdGraphNodeDeprecationResponse Response = Super::GetDeprecationResponse(DeprecationType);
60 Записывает в Response.MessageText значение LOCTEXT("NodeDeprecated_Warning", "@@ is deprecated, replace with Make Literal GameplayTagContainer function call")
62 Возвращает Response
```

<a id="sym-170931"></a>

## UGameplayTagsK2Node_LiteralGameplayTag::ConvertDeprecatedNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_LiteralGameplayTag.cpp, строка 65 · function

```
void UGameplayTagsK2Node_LiteralGameplayTag::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

AST · строки 65–75

```
67 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
69 Объявляет — TMap<FName, FName> OldPinToNewPinMap;
71 Объявляет — UFunction* MakeFunction = UBlueprintGameplayTagLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UBlueprintGameplayTagLibrary, MakeLiteralGameplayTagContainer));
72 Вызывает OldPinToNewPinMap.Add(TEXT("TagIn"), TEXT("Value"))
74 Вызывает ensure(Schema->ConvertDeprecatedNodeToFunctionCall(this, MakeFunction, OldPinToNewPinMap, Graph) != nullptr)
```

<a id="sym-170932"></a>

## UGameplayTagsK2Node_MultiCompareBase::UGameplayTagsK2Node_MultiCompareBase

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 8 · function

```
UGameplayTagsK2Node_MultiCompareBase::UGameplayTagsK2Node_MultiCompareBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NumberOfPins значение 1
12 Записывает в OrphanedPinSaveMode значение ESaveOrphanPinMode::SaveNone
```

<a id="sym-170933"></a>

## UGameplayTagsK2Node_MultiCompareBase::PostEditChangeProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 15 · function

```
void UGameplayTagsK2Node_MultiCompareBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 15–30

```
18 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
19 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGameplayTagsK2Node_MultiCompareBase, NumberOfPins))
21   Если (NumberOfPins < 0)
23     Записывает в NumberOfPins значение 1
26   Вызывает ReconstructNode()
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
29 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-170934"></a>

## UGameplayTagsK2Node_MultiCompareBase::GetTooltipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 32 · function

```
FText UGameplayTagsK2Node_MultiCompareBase::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "MultiCompareTagContainer_ToolTip", "Sets the an output for each input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("K2Node", "MultiCompareTagContainer_ToolTip", "Sets the an output for each input value")
```

<a id="sym-170935"></a>

## UGameplayTagsK2Node_MultiCompareBase::GetMenuCategory

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 37 · function

```
FText UGameplayTagsK2Node_MultiCompareBase::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "MultiCompareTagContainer_ActionMenuCategory", "Gameplay Tags|Tag Container". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает NSLOCTEXT("K2Node", "MultiCompareTagContainer_ActionMenuCategory", "Gameplay Tags|Tag Container")
```

<a id="sym-170936"></a>

## UGameplayTagsK2Node_MultiCompareBase::GetUniquePinName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 42 · function

```
FString UGameplayTagsK2Node_MultiCompareBase::GetUniquePinName()
```

AST · строки 42–65

```
44 Объявляет — FString NewPinName;
45 Объявляет — int32 Index = 0;
46 Цикл с условием — while (true)
48   Записывает в NewPinName значение FString::Printf(TEXT("Case_%d"), Index++)
49   Объявляет — bool bFound = false;
50   Цикл — for (int32 PinIdx = 0; PinIdx < PinNames.Num(); PinIdx++)
52     Объявляет — FString PinName = PinNames[PinIdx].ToString();
53     Если (PinName == NewPinName)
55       Записывает в bFound значение true
56       Выходит из ближайшего цикла или switch — break;
59   Если (!bFound)
61     Выходит из ближайшего цикла или switch — break;
64 Возвращает NewPinName
```

<a id="sym-170937"></a>

## UGameplayTagsK2Node_MultiCompareBase::AddPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 67 · function

```
void UGameplayTagsK2Node_MultiCompareBase::AddPin()
```

AST · строки 67–70

```
69 Операция — NumberOfPins++
```

<a id="sym-170938"></a>

## UGameplayTagsK2Node_MultiCompareBase::RemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareBase.cpp, строка 72 · function

```
void UGameplayTagsK2Node_MultiCompareBase::RemovePin()
```

AST · строки 72–78

```
74 Если (NumberOfPins > 1)
76   Операция — NumberOfPins--
```

<a id="sym-170939"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.cpp, строка 15 · function

```
UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-170940"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.cpp, строка 20 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AllocateDefaultPins()
```

AST · строки 20–29

```
22 Вызывает PinNames.Reset()
23 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
25   Вызывает AddPinToSwitchNode()
28 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Interface, UGameplayTagAssetInterface::StaticClass(), TEXT("Gameplay Tag Asset Interface"))
```

<a id="sym-170941"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.cpp, строка 31 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 31–69

```
33 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
36 Объявляет — UEdGraphPin* InPinSwitch = FindPin(TEXT("Gameplay Tag Asset Interface"));
39 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
41   Объявляет — const FString InPinName = TEXT("TagCase_") + FString::FormatAsNumber(Index);
42   Объявляет — const FString OutPinName = TEXT("Case_") + FString::FormatAsNumber(Index) + TEXT(" True");
43   Объявляет — UEdGraphPin* InPinCase = FindPin(InPinName);
44   Объявляет — UEdGraphPin* OutPinCase = FindPin(OutPinName);
47   Объявляет — UK2Node_CallFunction* PinCallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
48   Объявляет — const UFunction* Function = UBlueprintGameplayTagLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UBlueprintGameplayTagLibrary, HasAllMatchingGameplayTags));
49   Вызывает PinCallFunction->SetFromFunction(Function)
50   Вызывает PinCallFunction->AllocateDefaultPins()
52   Объявляет — UEdGraphPin *InterfacePin = PinCallFunction->FindPinChecked(TEXT("TagContainerInterface"));
53   Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *InterfacePin)
55   Объявляет — UEdGraphPin *OtherTagContainerPin = PinCallFunction->FindPinChecked(TEXT("OtherContainer"));
56   Вызывает CompilerContext.MovePinLinksToIntermediate(*InPinCase, *OtherTagContainerPin)
58   Объявляет — UEdGraphPin *OutPin = PinCallFunction->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
60   Если (OutPinCase && OutPin)
62     Записывает в OutPin->PinType значение OutPinCase->PinType
63     Вызывает CompilerContext.MovePinLinksToIntermediate(*OutPinCase, *OutPin)
68 Вызывает BreakAllNodeLinks()
```

<a id="sym-170942"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.cpp, строка 71 · function

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "MultiCompare_AssetInterface", "Compare Tag Asset Interface to Other Tag Containers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает NSLOCTEXT("K2Node", "MultiCompare_AssetInterface", "Compare Tag Asset Interface to Other Tag Containers")
```

<a id="sym-170943"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.cpp, строка 76 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 76–94

```
82 Объявляет — UClass* ActionKey = GetClass();
87 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
89   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
90   Вызывает check(NodeSpawner != nullptr)
92   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-170944"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterface.cpp, строка 96 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterface::AddPinToSwitchNode()
```

AST · строки 96–108

```
98 Объявляет — const FString PinName = GetUniquePinName();
99 Объявляет — const FName InPin = *(TEXT("Tag") + PinName);
100 Объявляет — const FName OutPin = *(PinName + TEXT(" True"));
101 Вызывает PinNames.Add(FName(*PinName))
103 Объявляет — UEdGraphNode::FCreatePinParams InPinParams;
104 Записывает в InPinParams.bIsReference значение true
106 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTagContainer::StaticStruct(), InPin, InPinParams)
107 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Boolean, OutPin)
```

<a id="sym-170945"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.cpp, строка 14 · function

```
UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-170946"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.cpp, строка 19 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AllocateDefaultPins()
```

AST · строки 19–28

```
21 Вызывает PinNames.Reset()
22 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
24   Вызывает AddPinToSwitchNode()
27 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Interface, UGameplayTagAssetInterface::StaticClass(), TEXT("Gameplay Tag Asset Interface"))
```

<a id="sym-170947"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.cpp, строка 30 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 30–70

```
32 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
35 Объявляет — UEdGraphPin* InPinSwitch = FindPin(TEXT("Gameplay Tag Asset Interface"));
36 Объявляет — UEdGraphPin* InPinContainerMatchType = FindPin(TEXT("Tag Container Match Type"));
37 Объявляет — UEdGraphPin* InPinTagsMatchType = FindPin(TEXT("Tags Match Type"));
40 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
42   Объявляет — const FString InPinName = TEXT("TagCase_") + FString::FormatAsNumber(Index);
43   Объявляет — const FString OutPinName = TEXT("Case_") + FString::FormatAsNumber(Index) + TEXT(" True");
44   Объявляет — UEdGraphPin* InPinCase = FindPin(InPinName);
45   Объявляет — UEdGraphPin* OutPinCase = FindPin(OutPinName);
48   Объявляет — UK2Node_CallFunction* PinCallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
49   Объявляет — const UFunction* Function = UBlueprintGameplayTagLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UBlueprintGameplayTagLibrary, DoesTagAssetInterfaceHaveTag));
50   Вызывает PinCallFunction->SetFromFunction(Function)
51   Вызывает PinCallFunction->AllocateDefaultPins()
53   Объявляет — UEdGraphPin *TagContainerPin = PinCallFunction->FindPinChecked(TEXT("TagContainerInterface"));
54   Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *TagContainerPin)
56   Объявляет — UEdGraphPin *TagPin = PinCallFunction->FindPinChecked(TEXT("Tag"));
57   Вызывает CompilerContext.MovePinLinksToIntermediate(*InPinCase, *TagPin)
59   Объявляет — UEdGraphPin *OutPin = PinCallFunction->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
61   Если (OutPinCase && OutPin)
63     Записывает в OutPin->PinType значение OutPinCase->PinType
64     Вызывает CompilerContext.MovePinLinksToIntermediate(*OutPinCase, *OutPin)
69 Вызывает BreakAllNodeLinks()
```

<a id="sym-170948"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.cpp, строка 72 · function

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "MultiCompare_TagAssetInterfaceSingleTags", "Compare Tag Asset Interface to Other Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает NSLOCTEXT("K2Node", "MultiCompare_TagAssetInterfaceSingleTags", "Compare Tag Asset Interface to Other Tags")
```

<a id="sym-170949"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.cpp, строка 77 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 77–95

```
83 Объявляет — UClass* ActionKey = GetClass();
88 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
90   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
91   Вызывает check(NodeSpawner != nullptr)
93   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-170950"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags.cpp, строка 97 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagAssetInterfaceSingleTags::AddPinToSwitchNode()
```

AST · строки 97–108

```
99 Объявляет — const FString PinName = GetUniquePinName();
100 Объявляет — const FName InPin = *(TEXT("Tag") + PinName);
101 Объявляет — const FName OutPin = *(PinName + TEXT(" True"));
102 Вызывает PinNames.Add(FName(*PinName))
104 Объявляет — UEdGraphNode::FCreatePinParams InPinParams;
105 Записывает в InPinParams.bIsReference значение true
106 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTag::StaticStruct(), InPin, InPinParams)
107 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Boolean, OutPin)
```

<a id="sym-170951"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::UGameplayTagsK2Node_MultiCompareGameplayTagContainer

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainer.cpp, строка 13 · function

```
UGameplayTagsK2Node_MultiCompareGameplayTagContainer::UGameplayTagsK2Node_MultiCompareGameplayTagContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-170952"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainer.cpp, строка 18 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AllocateDefaultPins()
```

AST · строки 18–29

```
20 Вызывает PinNames.Reset()
21 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
23   Вызывает AddPinToSwitchNode()
26 Объявляет — UEdGraphNode::FCreatePinParams PinParams;
27 Записывает в PinParams.bIsReference значение true
28 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTagContainer::StaticStruct(), TEXT("Gameplay Tag Container"))
```

<a id="sym-170953"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainer.cpp, строка 31 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 31–69

```
33 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
36 Объявляет — UEdGraphPin* InPinSwitch = FindPin(TEXT("Gameplay Tag Container"));
39 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
41   Объявляет — const FString InPinName = TEXT("TagCase_") + FString::FormatAsNumber(Index);
42   Объявляет — const FString OutPinName = TEXT("Case_") + FString::FormatAsNumber(Index) + TEXT(" True");
43   Объявляет — UEdGraphPin* InPinCase = FindPin(InPinName);
44   Объявляет — UEdGraphPin* OutPinCase = FindPin(OutPinName);
47   Объявляет — UK2Node_CallFunction* PinCallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
48   Объявляет — const UFunction* Function = UBlueprintGameplayTagLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UBlueprintGameplayTagLibrary, HasAllTags));
49   Вызывает PinCallFunction->SetFromFunction(Function)
50   Вызывает PinCallFunction->AllocateDefaultPins()
52   Объявляет — UEdGraphPin *TagContainerPin = PinCallFunction->FindPinChecked(TEXT("TagContainer"));
53   Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *TagContainerPin)
55   Объявляет — UEdGraphPin *OtherTagContainerPin = PinCallFunction->FindPinChecked(TEXT("OtherContainer"));
56   Вызывает CompilerContext.MovePinLinksToIntermediate(*InPinCase, *OtherTagContainerPin)
58   Объявляет — UEdGraphPin *OutPin = PinCallFunction->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
60   Если (OutPinCase && OutPin)
62     Записывает в OutPin->PinType значение OutPinCase->PinType
63     Вызывает CompilerContext.MovePinLinksToIntermediate(*OutPinCase, *OutPin)
68 Вызывает BreakAllNodeLinks()
```

<a id="sym-170954"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainer.cpp, строка 71 · function

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "MultiCompare_TagContainer", "Compare Tag Container to Other Tag Containers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает NSLOCTEXT("K2Node", "MultiCompare_TagContainer", "Compare Tag Container to Other Tag Containers")
```

<a id="sym-170955"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainer.cpp, строка 76 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 76–94

```
82 Объявляет — UClass* ActionKey = GetClass();
87 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
89   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
90   Вызывает check(NodeSpawner != nullptr)
92   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-170956"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainer.cpp, строка 96 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainer::AddPinToSwitchNode()
```

AST · строки 96–108

```
98 Объявляет — const FString PinName = GetUniquePinName();
99 Объявляет — const FName InPin = *(TEXT("Tag") + PinName);
100 Объявляет — const FName OutPin = *(PinName + TEXT(" True"));
101 Вызывает PinNames.Add(FName(*PinName))
103 Объявляет — UEdGraphNode::FCreatePinParams InPinParams;
104 Записывает в InPinParams.bIsReference значение true
106 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTagContainer::StaticStruct(), InPin, InPinParams)
107 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Boolean, OutPin)
```

<a id="sym-170957"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.cpp, строка 13 · function

```
UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-170958"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AllocateDefaultPins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.cpp, строка 18 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AllocateDefaultPins()
```

AST · строки 18–30

```
20 Вызывает PinNames.Reset()
21 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
23   Вызывает AddPinToSwitchNode()
26 Объявляет — UEdGraphNode::FCreatePinParams PinParams;
27 Записывает в PinParams.bIsReference значение true
29 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTagContainer::StaticStruct(), TEXT("Gameplay Tag Container"), PinParams)
```

<a id="sym-170959"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::ExpandNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.cpp, строка 32 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 32–70

```
34 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
37 Объявляет — UEdGraphPin* InPinSwitch = FindPin(TEXT("Gameplay Tag Container"));
40 Цикл — for (int32 Index = 0; Index < NumberOfPins; ++Index)
42   Объявляет — FString InPinName = TEXT("TagCase_") + FString::FormatAsNumber(Index);
43   Объявляет — FString OutPinName = TEXT("Case_") + FString::FormatAsNumber(Index) + TEXT(" True");
44   Объявляет — UEdGraphPin* InPinCase = FindPin(InPinName);
45   Объявляет — UEdGraphPin* OutPinCase = FindPin(OutPinName);
48   Объявляет — UK2Node_CallFunction* PinCallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
49   Объявляет — const UFunction* Function = UBlueprintGameplayTagLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UBlueprintGameplayTagLibrary, HasTag));
50   Вызывает PinCallFunction->SetFromFunction(Function)
51   Вызывает PinCallFunction->AllocateDefaultPins()
53   Объявляет — UEdGraphPin *TagContainerPin = PinCallFunction->FindPinChecked(TEXT("TagContainer"));
54   Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *TagContainerPin)
56   Объявляет — UEdGraphPin *TagPin = PinCallFunction->FindPinChecked(TEXT("Tag"));
57   Вызывает CompilerContext.MovePinLinksToIntermediate(*InPinCase, *TagPin)
59   Объявляет — UEdGraphPin *OutPin = PinCallFunction->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
61   Если (OutPinCase && OutPin)
63     Записывает в OutPin->PinType значение OutPinCase->PinType
64     Вызывает CompilerContext.MovePinLinksToIntermediate(*OutPinCase, *OutPin)
69 Вызывает BreakAllNodeLinks()
```

<a id="sym-170960"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.cpp, строка 72 · function

```
FText UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "MultiCompare_TagContainerSingleTags", "Compare Tag Container to Other Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает NSLOCTEXT("K2Node", "MultiCompare_TagContainerSingleTags", "Compare Tag Container to Other Tags")
```

<a id="sym-170961"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.cpp, строка 77 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 77–95

```
83 Объявляет — UClass* ActionKey = GetClass();
88 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
90   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
91   Вызывает check(NodeSpawner != nullptr)
93   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-170962"></a>

## UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags.cpp, строка 97 · function

```
void UGameplayTagsK2Node_MultiCompareGameplayTagContainerSingleTags::AddPinToSwitchNode()
```

AST · строки 97–109

```
99 Объявляет — const FString PinName = GetUniquePinName();
100 Объявляет — const FName InPin = *(TEXT("Tag") + PinName);
101 Объявляет — const FName OutPin = *(PinName + TEXT(" True"));
102 Вызывает PinNames.Add(FName(*PinName))
104 Объявляет — UEdGraphNode::FCreatePinParams InPinParams;
105 Записывает в InPinParams.bIsReference значение true
107 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTag::StaticStruct(), InPin, InPinParams)
108 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Boolean, OutPin)
```

<a id="sym-170963"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::UGameplayTagsK2Node_SwitchGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 13 · function

```
UGameplayTagsK2Node_SwitchGameplayTag::UGameplayTagsK2Node_SwitchGameplayTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в FunctionName значение TEXT("NotEqual_TagTag")
17 Записывает в FunctionClass значение UBlueprintGameplayTagLibrary::StaticClass()
18 Записывает в OrphanedPinSaveMode значение ESaveOrphanPinMode::SaveNone
```

<a id="sym-170964"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::CreateFunctionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 21 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::CreateFunctionPin()
```

AST · строки 21–43

```
24 Объявляет — UEdGraphPin* FunctionPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, FunctionClass, FunctionName);
25 Записывает в FunctionPin->bDefaultValueIsReadOnly значение true
26 Записывает в FunctionPin->bNotConnectable значение true
27 Записывает в FunctionPin->bHidden значение true
29 Объявляет — UFunction* Function = FindUField<UFunction>(FunctionClass, FunctionName);
30 Объявляет — const bool bIsStaticFunc = Function->HasAllFunctionFlags(FUNC_Static);
31 Если (bIsStaticFunc)
34   Если (UBlueprint* BP = GetBlueprint())
36     Объявляет — UClass* FunctionOwnerClass = Function->GetOuterUClass();
37     Если (!BP->SkeletonGeneratedClass->IsChildOf(FunctionOwnerClass))
39       Записывает в FunctionPin->DefaultObject значение FunctionOwnerClass->GetDefaultObject()
```

<a id="sym-170965"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::PostLoad

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 45 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::PostLoad()
```

AST · строки 45–52

```
47 Вызывает Super::PostLoad()
48 Если (UEdGraphPin* FunctionPin = FindPin(FunctionName))
50   Записывает в FunctionPin->DefaultObject значение FunctionClass->GetDefaultObject()
```

<a id="sym-170966"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::PostEditChangeProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 54 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 54–69

```
56 Объявляет — bool bIsDirty = false;
57 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
58 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGameplayTagsK2Node_SwitchGameplayTag, PinTags))
60   Записывает в bIsDirty значение true
63 Если (bIsDirty)
65   Вызывает ReconstructNode()
67 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
68 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-170967"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 71 · function

```
FText UGameplayTagsK2Node_SwitchGameplayTag::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "Switch_Tag", "Switch on Gameplay Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает NSLOCTEXT("K2Node", "Switch_Tag", "Switch on Gameplay Tag")
```

<a id="sym-170968"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetTooltipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 76 · function

```
FText UGameplayTagsK2Node_SwitchGameplayTag::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SwitchTag_ToolTip", "Selects an output that matches the input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает NSLOCTEXT("K2Node", "SwitchTag_ToolTip", "Selects an output that matches the input value")
```

<a id="sym-170969"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 81 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 81–99

```
87 Объявляет — UClass* ActionKey = GetClass();
92 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
94   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
95   Вызывает check(NodeSpawner != nullptr)
97   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-170970"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::CreateSelectionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 101 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::CreateSelectionPin()
```

AST · строки 101–106

```
103 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
104 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTag::StaticStruct(), TEXT("Selection"));
105 Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-170971"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetPinType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 108 · function

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTag::GetPinType() const
```

AST · строки 108–114

```
110 Объявляет — FEdGraphPinType PinType;
111 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
112 Записывает в PinType.PinSubCategoryObject значение FGameplayTag::StaticStruct()
113 Возвращает PinType
```

<a id="sym-170972"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetInnerCaseType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 116 · function

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTag::GetInnerCaseType() const
```

AST · строки 116–122

```
119 Объявляет — FEdGraphPinType PinType;
120 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
121 Возвращает PinType
```

<a id="sym-170973"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetPinNameGivenIndex

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 124 · function

```
FName UGameplayTagsK2Node_SwitchGameplayTag::GetPinNameGivenIndex(int32 Index) const
```

AST · строки 124–128

```
126 Вызывает check(Index)
127 Возвращает PinNames[Index]
```

<a id="sym-170974"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::CreateCasePins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 130 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::CreateCasePins()
```

AST · строки 130–156

```
132 Цикл с условием — while (PinTags.Num() > PinNames.Num())
134   Объявляет — const FName PinName = GetUniquePinName();
135   Вызывает PinNames.Add(PinName)
138 Если (PinNames.Num() > PinTags.Num())
140   Вызывает PinNames.SetNum(PinTags.Num())
143 Цикл — for (int32 Index = 0; Index < PinTags.Num(); ++Index)
145   Если (PinTags[Index].IsValid())
147     Записывает в PinNames[Index] значение PinTags[Index].GetTagName()
149   Иначе
151     Записывает в PinNames[Index] значение GetUniquePinName()
154   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinNames[Index])
```

<a id="sym-170975"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::GetUniquePinName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 158 · function

```
FName UGameplayTagsK2Node_SwitchGameplayTag::GetUniquePinName()
```

AST · строки 158–171

```
160 Объявляет — FName NewPinName;
161 Объявляет — int32 Index = 0;
162 Цикл с условием — while (true)
164   Записывает в NewPinName значение *FString::Printf(TEXT("Case_%d"), Index++)
165   Если (!FindPin(NewPinName))
167     Выходит из ближайшего цикла или switch — break;
170 Возвращает NewPinName
```

<a id="sym-170976"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 173 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::AddPinToSwitchNode()
```

AST · строки 173–183

```
175 Объявляет — FName PinName = GetUniquePinName();
176 Вызывает PinNames.Add(PinName)
178 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName)
179 Если (PinTags.Num() < PinNames.Num())
181   Вызывает PinTags.Add(FGameplayTag())
```

<a id="sym-170977"></a>

## UGameplayTagsK2Node_SwitchGameplayTag::RemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTag.cpp, строка 185 · function

```
void UGameplayTagsK2Node_SwitchGameplayTag::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 185–200

```
187 Вызывает checkSlow(TargetPin)
189 Объявляет — FName PinName = TargetPin->PinName;
191 Объявляет — int32 Index = PinNames.IndexOfByKey(PinName);
192 Если (Index >= 0)
194   Если (Index < PinTags.Num())
196     Вызывает PinTags.RemoveAt(Index)
198   Вызывает PinNames.RemoveAt(Index)
```

<a id="sym-170978"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::UGameplayTagsK2Node_SwitchGameplayTagContainer

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 14 · function

```
UGameplayTagsK2Node_SwitchGameplayTagContainer::UGameplayTagsK2Node_SwitchGameplayTagContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в FunctionName значение TEXT("NotEqual_TagContainerTagContainer")
18 Записывает в FunctionClass значение UBlueprintGameplayTagLibrary::StaticClass()
19 Записывает в OrphanedPinSaveMode значение ESaveOrphanPinMode::SaveNone
```

<a id="sym-170979"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateFunctionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 22 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateFunctionPin()
```

AST · строки 22–44

```
25 Объявляет — UEdGraphPin* FunctionPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, FunctionClass, FunctionName);
26 Записывает в FunctionPin->bDefaultValueIsReadOnly значение true
27 Записывает в FunctionPin->bNotConnectable значение true
28 Записывает в FunctionPin->bHidden значение true
30 Объявляет — UFunction* Function = FindUField<UFunction>(FunctionClass, FunctionName);
31 Объявляет — const bool bIsStaticFunc = Function->HasAllFunctionFlags(FUNC_Static);
32 Если (bIsStaticFunc)
35   Если (UBlueprint* BP = GetBlueprint())
37     Объявляет — UClass* FunctionOwnerClass = Function->GetOuterUClass();
38     Если (!BP->SkeletonGeneratedClass->IsChildOf(FunctionOwnerClass))
40       Записывает в FunctionPin->DefaultObject значение FunctionOwnerClass->GetDefaultObject()
```

<a id="sym-170980"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::PostLoad

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 46 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::PostLoad()
```

AST · строки 46–53

```
48 Вызывает Super::PostLoad()
49 Если (UEdGraphPin* FunctionPin = FindPin(FunctionName))
51   Записывает в FunctionPin->DefaultObject значение FunctionClass->GetDefaultObject()
```

<a id="sym-170981"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::PostEditChangeProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 55 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 55–70

```
57 Объявляет — bool bIsDirty = false;
58 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
59 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGameplayTagsK2Node_SwitchGameplayTagContainer, PinContainers))
61   Записывает в bIsDirty значение true
64 Если (bIsDirty)
66   Вызывает ReconstructNode()
68 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
69 Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-170982"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetNodeTitle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 72 · function

```
FText UGameplayTagsK2Node_SwitchGameplayTagContainer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "Switch_TagContainer", "Switch on Gameplay Tag Container". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает NSLOCTEXT("K2Node", "Switch_TagContainer", "Switch on Gameplay Tag Container")
```

<a id="sym-170983"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetTooltipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 77 · function

```
FText UGameplayTagsK2Node_SwitchGameplayTagContainer::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "SwitchTagContainer_ToolTip", "Selects an output that matches the input value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает NSLOCTEXT("K2Node", "SwitchTagContainer_ToolTip", "Selects an output that matches the input value")
```

<a id="sym-170984"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetMenuActions

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 82 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 82–100

```
88 Объявляет — UClass* ActionKey = GetClass();
93 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
95   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
96   Вызывает check(NodeSpawner != nullptr)
98   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-170985"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateSelectionPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 102 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateSelectionPin()
```

AST · строки 102–107

```
104 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
105 Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FGameplayTagContainer::StaticStruct(), TEXT("Selection"));
106 Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-170986"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 109 · function

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinType() const
```

AST · строки 109–115

```
111 Объявляет — FEdGraphPinType PinType;
112 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
113 Записывает в PinType.PinSubCategoryObject значение FGameplayTagContainer::StaticStruct()
114 Возвращает PinType
```

<a id="sym-170987"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinNameGivenIndex

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 117 · function

```
FName UGameplayTagsK2Node_SwitchGameplayTagContainer::GetPinNameGivenIndex(int32 Index) const
```

AST · строки 117–121

```
119 Вызывает check(Index)
120 Возвращает PinNames[Index]
```

<a id="sym-170988"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateCasePins

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 123 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::CreateCasePins()
```

AST · строки 123–158

```
125 Цикл с условием — while (PinContainers.Num() > PinNames.Num())
127   Объявляет — const FName PinName = GetUniquePinName();
128   Вызывает PinNames.Add(PinName)
131 Если (PinNames.Num() > PinContainers.Num())
133   Вызывает PinNames.SetNum(PinContainers.Num())
136 Цикл — for (int32 Index = 0; Index < PinContainers.Num(); ++Index)
138   Если (PinContainers[Index].IsValid())
140     Записывает в PinNames[Index] значение *PinContainers[Index].ToString()
142   Иначе
144     Записывает в PinNames[Index] значение GetUniquePinName()
147   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinNames[Index]);
149   Если (PinContainers[Index].IsValid())
151     Записывает в NewPin->PinFriendlyName значение FText::FromString(PinContainers[Index].ToStringSimple())
153   Иначе
155     Записывает в NewPin->PinFriendlyName значение FText::FromName(PinNames[Index])
```

<a id="sym-170989"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetInnerCaseType

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 160 · function

```
FEdGraphPinType UGameplayTagsK2Node_SwitchGameplayTagContainer::GetInnerCaseType() const
```

AST · строки 160–166

```
163 Объявляет — FEdGraphPinType PinType;
164 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
165 Возвращает PinType
```

<a id="sym-170990"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::GetUniquePinName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 168 · function

```
FName UGameplayTagsK2Node_SwitchGameplayTagContainer::GetUniquePinName()
```

AST · строки 168–181

```
170 Объявляет — FName NewPinName;
171 Объявляет — int32 Index = 0;
172 Цикл с условием — while (true)
174   Записывает в NewPinName значение *FString::Printf(TEXT("Case_%d"), Index++)
175   Если (!FindPin(NewPinName))
177     Выходит из ближайшего цикла или switch — break;
180 Возвращает NewPinName
```

<a id="sym-170991"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::AddPinToSwitchNode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 183 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::AddPinToSwitchNode()
```

AST · строки 183–195

```
185 Объявляет — FName PinName = GetUniquePinName();
186 Вызывает PinNames.Add(PinName)
188 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName);
189 Записывает в NewPin->PinFriendlyName значение FText::FromName(PinName)
191 Если (PinContainers.Num() < PinNames.Num())
193   Вызывает PinContainers.Add(FGameplayTagContainer())
```

<a id="sym-170992"></a>

## UGameplayTagsK2Node_SwitchGameplayTagContainer::RemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsK2Node_SwitchGameplayTagContainer.cpp, строка 197 · function

```
void UGameplayTagsK2Node_SwitchGameplayTagContainer::RemovePin(UEdGraphPin * TargetPin)
```

AST · строки 197–212

```
199 Вызывает checkSlow(TargetPin)
201 Объявляет — FName PinName = TargetPin->PinName;
203 Объявляет — int32 Index = PinNames.IndexOfByKey(PinName);
204 Если (Index >= 0)
206   Если (Index < PinContainers.Num())
208     Вызывает PinContainers.RemoveAt(Index)
210   Вызывает PinNames.RemoveAt(Index)
```

<a id="sym-170993"></a>

## FGameplayTagsSettingsCustomization::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FGameplayTagsSettingsCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable( new FGameplayTagsSettingsCustomization() )
```

<a id="sym-170994"></a>

## FGameplayTagsSettingsCustomization::FGameplayTagsSettingsCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 23 · function

```
FGameplayTagsSettingsCustomization::FGameplayTagsSettingsCustomization()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-170995"></a>

## FGameplayTagsSettingsCustomization::~FGameplayTagsSettingsCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 27 · function

```
FGameplayTagsSettingsCustomization::~FGameplayTagsSettingsCustomization()
```

Передаёт управление IGameplayTagsModule::OnTagSettingsChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает IGameplayTagsModule::OnTagSettingsChanged.RemoveAll(this)
```

<a id="sym-170996"></a>

## FGameplayTagsSettingsCustomization::CustomizeDetails

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 32 · function

```
void FGameplayTagsSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 32–264

```
34 Объявляет — IDetailCategoryBuilder& GameplayTagsCategory = DetailLayout.EditCategory("GameplayTags");
36 Объявляет — TArray<TSharedRef<IPropertyHandle>> GameplayTagsProperties;
37 Вызывает GameplayTagsCategory.GetDefaultProperties(GameplayTagsProperties, true, true)
39 Объявляет — TSharedPtr<IPropertyHandle> TagListProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayTagsList, GameplayTagList), UGameplayTagsList::StaticClass());
40 Вызывает TagListProperty->MarkHiddenByCustomization()
42 Объявляет — TSharedPtr<IPropertyHandle> NewTagSourceProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayTagsSettings, NewTagSource));
43 Вызывает NewTagSourceProperty->MarkHiddenByCustomization()
45 Объявляет — TSharedPtr<IPropertyHandle> CleanupUnusedTagsProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayTagsSettings, CleanupUnusedTags));
46 Вызывает CleanupUnusedTagsProperty->MarkHiddenByCustomization()
48 Перебор — for (TSharedPtr<IPropertyHandle> Property : GameplayTagsProperties)
50   Если (Property->GetProperty() == TagListProperty->GetProperty())
53     Операция — GameplayTagsCategory.AddCustomRow(TagListProperty->GetPropertyDisplayName(), /*bForAdvanced*/false) .NameContent() [ TagListProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { FGameplayTagManagerWindowArgs Args; Args.bRestrictedTags = false; UE::GameplayTags::Editor::OpenGameplayTagManager(Args); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ManageGameplayTags", "Manage Gameplay Tags...")) ] ] ]
89   Иначе
89     Если (Property->GetProperty() == NewTagSourceProperty->GetProperty())
92       Операция — GameplayTagsCategory.AddCustomRow(NewTagSourceProperty->GetPropertyDisplayName(), /*bForAdvanced*/false) .NameContent() [ NewTagSourceProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("AddNewGameplayTagSourceTitle", "Add new Gameplay Tag Source")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) .Content() [ SNew(SBox) .MinDesiredWidth(320.0f) [ SNew(SAddNewGameplayTagSourceWidget) ] ]; GEditor->EditorAddModalWindow(Window); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AddNewGameplayTagSource", "Add new Gameplay Tag source...")) ] ] ]
141     Иначе
141       Если (Property->GetProperty() == CleanupUnusedTagsProperty->GetProperty())
144         Операция — GameplayTagsCategory.AddCustomRow(CleanupUnusedTagsProperty->GetPropertyDisplayName(), /*bForAdvanced*/false) .NameContent() [ CleanupUnusedTagsProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CleanupUnusedTagsTitle", "Cleanup Unused Tags")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(700, 700)) .SupportsMinimize(false) .Content() [ SNew(SBox) .MinDesiredWidth(100.f) .MinDesiredHeight(100.f) [ SNew(SCleanupUnusedGameplayTagsWidget) ] ]; TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow(); if (RootWindow.IsValid()) { FSlateApplication::Get().AddWindowAsNativeChild(Window, RootWindow.ToSharedRef()); } else { FSlateApplication::Get().AddWindow(Window); } return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("CleanupUnusedTags", "Cleanup Unused Tags...")) ] ] ]
202       Иначе
204         Вызывает GameplayTagsCategory.AddProperty(Property)
209 Объявляет — IDetailCategoryBuilder& AdvancedGameplayTagsCategory = DetailLayout.EditCategory("Advanced Gameplay Tags");
211 Объявляет — TArray<TSharedRef<IPropertyHandle>> GameplayTagsProperties;
212 Вызывает AdvancedGameplayTagsCategory.GetDefaultProperties(GameplayTagsProperties, true, true)
214 Объявляет — TSharedPtr<IPropertyHandle> RestrictedTagListProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayTagsSettings, RestrictedTagList));
215 Вызывает RestrictedTagListProperty->MarkHiddenByCustomization()
217 Перебор — for (TSharedPtr<IPropertyHandle> Property : GameplayTagsProperties)
219   Если (Property->GetProperty() == RestrictedTagListProperty->GetProperty())
222     Операция — AdvancedGameplayTagsCategory.AddCustomRow(RestrictedTagListProperty->GetPropertyDisplayName(), true) .NameContent() [ RestrictedTagListProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { FGameplayTagManagerWindowArgs Args; Args.bRestrictedTags = true; UE::GameplayTags::Editor::OpenGameplayTagManager(Args); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ManageRestrictedGameplayTags", "Manage Restricted Gameplay Tags...")) ] ] ]
258   Иначе
260     Вызывает AdvancedGameplayTagsCategory.AddProperty(Property)
```

<a id="sym-170997"></a>

## FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 64 · function

```
FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0102()
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [this]
65 Объявляет — FGameplayTagManagerWindowArgs Args;
66 Записывает в Args.bRestrictedTags значение false
67 Вызывает UE::GameplayTags::Editor::OpenGameplayTagManager(Args)
68 Возвращает FReply::Handled()
```

<a id="sym-170998"></a>

## FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 103 · function

```
FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0202()
```

Лямбда AST · строки 103–121

```
102 Захват лямбды — [this]
104 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("AddNewGameplayTagSourceTitle", "Add new Gameplay Tag Source")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) .Content() [ SNew(SBox) .MinDesiredWidth(320.0f) [ SNew(SAddNewGameplayTagSourceWidget) ] ];
118 Вызывает GEditor->EditorAddModalWindow(Window)
120 Возвращает FReply::Handled()
```

<a id="sym-170999"></a>

## FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 155 · function

```
FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0302()
```

Лямбда AST · строки 155–182

```
154 Захват лямбды — [this]
156 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CleanupUnusedTagsTitle", "Cleanup Unused Tags")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(700, 700)) .SupportsMinimize(false) .Content() [ SNew(SBox) .MinDesiredWidth(100.f) .MinDesiredHeight(100.f) [ SNew(SCleanupUnusedGameplayTagsWidget) ] ];
171 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
172 Если (RootWindow.IsValid())
174   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window, RootWindow.ToSharedRef())
176 Иначе
178   Вызывает FSlateApplication::Get().AddWindow(Window)
181 Возвращает FReply::Handled()
```

<a id="sym-171000"></a>

## FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0402

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.cpp, строка 233 · function

```
FGameplayTagsSettingsCustomization::CustomizeDetails::__anonfec3cb3a0402()
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — [this]
234 Объявляет — FGameplayTagManagerWindowArgs Args;
235 Записывает в Args.bRestrictedTags значение true
236 Вызывает UE::GameplayTags::Editor::OpenGameplayTagManager(Args)
237 Возвращает FReply::Handled()
```

