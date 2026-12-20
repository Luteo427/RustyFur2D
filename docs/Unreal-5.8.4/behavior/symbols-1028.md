# Записи 1027001–1028000

[По модулям](README.md) · [Предыдущий том](symbols-1027.md) · [Следующий том](symbols-1029.md)

<a id="sym-1027001"></a>

## FCurveVectorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 268 · function

```
TArray<FRichCurveEditInfoConst> FCurveVectorCustomization::GetCurves() const
```

AST · строки 268–275

```
270 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
271 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->VectorCurves[0], XCurveName))
272 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->VectorCurves[1], YCurveName))
273 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->VectorCurves[2], ZCurveName))
274 Возвращает Curves
```

<a id="sym-1027002"></a>

## FCurveVectorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 277 · function

```
void FCurveVectorCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 277–282

```
279 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->VectorCurves[0], XCurveName))
280 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->VectorCurves[1], YCurveName))
281 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->VectorCurves[2], ZCurveName))
```

<a id="sym-1027003"></a>

## FCurveVectorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 284 · function

```
TArray<FRichCurveEditInfo> FCurveVectorCustomization::GetCurves()
```

AST · строки 284–291

```
286 Объявляет — TArray<FRichCurveEditInfo> Curves;
287 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->VectorCurves[0], XCurveName))
288 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->VectorCurves[1], YCurveName))
289 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->VectorCurves[2], ZCurveName))
290 Возвращает Curves
```

<a id="sym-1027004"></a>

## FCurveVectorCustomization::ModifyOwner

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 293 · function

```
void FCurveVectorCustomization::ModifyOwner()
```

AST · строки 293–299

```
295 Если (Owner)
297   Вызывает Owner->Modify(true)
```

<a id="sym-1027005"></a>

## FCurveVectorCustomization::GetOwners

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 301 · function

```
TArray<const UObject * > FCurveVectorCustomization::GetOwners() const
```

AST · строки 301–310

```
303 Объявляет — TArray<const UObject*> Owners;
304 Если (Owner)
306   Вызывает Owners.Add(Owner)
309 Возвращает Owners
```

<a id="sym-1027006"></a>

## FCurveVectorCustomization::MakeTransactional

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 312 · function

```
void FCurveVectorCustomization::MakeTransactional()
```

AST · строки 312–318

```
314 Если (Owner)
316   Вызывает Owner->SetFlags(Owner->GetFlags() | RF_Transactional)
```

<a id="sym-1027007"></a>

## FCurveVectorCustomization::OnCurveChanged

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 320 · function

```
void FCurveVectorCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

Передаёт управление StructPropertyHandle->NotifyPostChange с аргументами EPropertyChangeType::Unspecified. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
```

<a id="sym-1027008"></a>

## FCurveVectorCustomization::IsValidCurve

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 325 · function

```
bool FCurveVectorCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 325–330

```
327 Возвращает CurveInfo.CurveToEdit == &RuntimeCurve->VectorCurves[0] || CurveInfo.CurveToEdit == &RuntimeCurve->VectorCurves[1] || CurveInfo.CurveToEdit == &RuntimeCurve->VectorCurves[2]
```

<a id="sym-1027009"></a>

## FCurveVectorCustomization::GetTimelineLength

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 332 · function

```
float FCurveVectorCustomization::GetTimelineLength() const
```

AST · строки 332–335

```
334 Возвращает 0.f
```

<a id="sym-1027010"></a>

## FCurveVectorCustomization::SetInputViewRange

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 337 · function

```
void FCurveVectorCustomization::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 337–341

```
339 Записывает в ViewMaxInput значение InViewMaxInput
340 Записывает в ViewMinInput значение InViewMinInput
```

<a id="sym-1027011"></a>

## FCurveVectorCustomization::OnExternalCurveChanged

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 343 · function

```
void FCurveVectorCustomization::OnExternalCurveChanged(TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

AST · строки 343–358

```
345 Если (RuntimeCurve)
347   Если (RuntimeCurve->ExternalCurve)
349     Вызывает CurveWidget->SetCurveOwner(RuntimeCurve->ExternalCurve, false)
351   Иначе
353     Вызывает CurveWidget->SetCurveOwner(this, CurvePropertyHandle->IsEditable())
357 Вызывает CurvePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1027012"></a>

## FCurveVectorCustomization::OnCreateButtonClicked

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 360 · function

```
FReply FCurveVectorCustomization::OnCreateButtonClicked()
```

AST · строки 360–424

```
362 Если (CurveWidget.IsValid())
364   Объявляет — FString DefaultAsset = FPackageName::GetLongPackagePath(Owner->GetOutermost()->GetName()) + TEXT("/") + Owner->GetName() + TEXT("_ExternalCurve");
366   Объявляет — TSharedRef<SDlgPickAssetPath> NewCurveDlg = SNew(SDlgPickAssetPath) .Title(LOCTEXT("NewCurveDialogTitle", "Choose Location for External Curve Asset")) .DefaultAssetPath(FText::FromString(DefaultAsset));
371   Если (NewCurveDlg->ShowModal() != EAppReturnType::Cancel)
373     Объявляет — FString Package(NewCurveDlg->GetFullAssetPath().ToString());
374     Объявляет — FString Name(NewCurveDlg->GetAssetName().ToString());
377     Объявляет — UPackage* Pkg = CreatePackage( *Package);
378     Объявляет — UPackage* OutermostPkg = Pkg->GetOutermost();
380     Объявляет — TArray<UPackage*> TopLevelPackages;
381     Вызывает TopLevelPackages.Add( OutermostPkg )
382     Если (!UPackageTools::HandleFullyLoadingPackages(TopLevelPackages, LOCTEXT("CreateANewObject", "Create a new object")))
385       Возвращает FReply::Handled()
388     Если (!PromptUserIfExistingObject(Name, Package, Pkg))
390       Возвращает FReply::Handled()
394     Записывает в OutermostPkg значение Pkg->GetOutermost()
397     Объявляет — FName AssetName = *Name;
398     Объявляет — UCurveVector* NewCurve = Cast<UCurveVector>(CurveWidget->CreateCurveObject(UCurveVector::StaticClass(), Pkg, AssetName));
399     Если (NewCurve)
402       Цикл — for (int32 Index = 0; Index < 3; Index++)
404         Вызывает CopyCurveData(&RuntimeCurve->VectorCurves[Index], &NewCurve->FloatCurves[Index])
408       Объявляет — USelection* SelectionSet = GEditor->GetSelectedObjects();
409       Вызывает SelectionSet->DeselectAll()
410       Вызывает SelectionSet->Select( NewCurve )
413       Вызывает FAssetRegistryModule::AssetCreated(NewCurve)
416       Вызывает OutermostPkg->MarkPackageDirty()
419       Вызывает ExternalCurveHandle->SetValue(NewCurve)
423 Возвращает FReply::Handled()
```

<a id="sym-1027013"></a>

## FCurveVectorCustomization::IsCreateButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 426 · function

```
bool FCurveVectorCustomization::IsCreateButtonEnabled() const
```

AST · строки 426–429

```
428 Возвращает CurveWidget.IsValid() && RuntimeCurve != NULL && RuntimeCurve->ExternalCurve == NULL
```

<a id="sym-1027014"></a>

## FCurveVectorCustomization::OnConvertButtonClicked

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 431 · function

```
FReply FCurveVectorCustomization::OnConvertButtonClicked()
```

AST · строки 431–452

```
433 Если (RuntimeCurve && RuntimeCurve->ExternalCurve)
436   Цикл — for (int32 Index = 0; Index < 3; Index++)
438     Вызывает RuntimeCurve->VectorCurves[Index].Reset()
442   Цикл — for (int32 Index = 0; Index < 3; Index++)
444     Вызывает CopyCurveData(&RuntimeCurve->ExternalCurve->FloatCurves[Index], &RuntimeCurve->VectorCurves[Index])
448   Объявляет — const UObject* NullObject = NULL;
449   Вызывает ExternalCurveHandle->SetValue(NullObject)
451 Возвращает FReply::Handled()
```

<a id="sym-1027015"></a>

## FCurveVectorCustomization::IsConvertButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 454 · function

```
bool FCurveVectorCustomization::IsConvertButtonEnabled() const
```

AST · строки 454–457

```
456 Возвращает RuntimeCurve != NULL && RuntimeCurve->ExternalCurve != NULL
```

<a id="sym-1027016"></a>

## FCurveVectorCustomization::OnCurvePreviewDoubleClick

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 459 · function

```
FReply FCurveVectorCustomization::OnCurvePreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 459–505

```
461 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
463   Если (RuntimeCurve->ExternalCurve)
465     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RuntimeCurve->ExternalCurve)
467   Иначе
469     Вызывает DestroyPopOutWindow()
472     Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
473     Объявляет — FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
475     Объявляет — FVector2f AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition(Anchor, FCurveVectorCustomization::DEFAULT_WINDOW_SIZE, true, FVector2f::ZeroVector, Orient_Horizontal);
477     Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(FText::Format(LOCTEXT("WindowHeader", "{0} - Internal Vector Curve Editor"), StructPropertyHandle->GetPropertyDisplayName())) .ClientSize(FCurveVectorCustomization::DEFAULT_WINDOW_SIZE) .ScreenPosition(AdjustedSummonLocation) .AutoCenter(EAutoCenter::None) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule( ESizingRule::FixedSize );
487     Объявляет — TSharedRef<SMiniCurveEditor> MiniCurveEditor = SNew(SMiniCurveEditor) .CurveOwner(this) .OwnerObject(Owner) .ParentWindow(Window);
493     Вызывает Window->SetContent( MiniCurveEditor )
496     Объявляет — FWidgetPath WidgetPath;
497     Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked( CurveWidget.ToSharedRef(), WidgetPath )
498     Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild( Window.ToSharedRef(), WidgetPath.GetWindow() )
501     Записывает в CurveEditorWindow значение Window
504 Возвращает FReply::Handled()
```

<a id="sym-1027017"></a>

## FCurveVectorCustomization::CopyCurveData

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 507 · function

```
void FCurveVectorCustomization::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

AST · строки 507–518

```
509 Если ( SrcCurve && DestCurve )
511   Цикл — for (auto It(SrcCurve->GetKeyIterator()); It; ++It)
513     Объявляет — const FRichCurveKey& Key = *It;
514     Объявляет — FKeyHandle KeyHandle = DestCurve->AddKey(Key.Time, Key.Value);
515     Записывает в DestCurve->GetKey(KeyHandle) значение Key
```

<a id="sym-1027018"></a>

## FCurveVectorCustomization::DestroyPopOutWindow

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 520 · function

```
void FCurveVectorCustomization::DestroyPopOutWindow()
```

AST · строки 520–527

```
522 Если (CurveEditorWindow.IsValid())
524   Вызывает CurveEditorWindow.Pin()->RequestDestroyWindow()
525   Вызывает CurveEditorWindow.Reset()
```

<a id="sym-1027019"></a>

## FCurveVectorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCurveVectorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026996)

<a id="sym-1027020"></a>

## FCurveVectorCustomization::~FCurveVectorCustomization

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 31 · prototype

```
FCurveVectorCustomization::~FCurveVectorCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026997)

<a id="sym-1027021"></a>

## FCurveVectorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 34 · prototype

```
void FCurveVectorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026999)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027022"></a>

## FCurveVectorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 35 · prototype

```
void FCurveVectorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1027000)

<a id="sym-1027023"></a>

## FCurveVectorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 39 · prototype

```
TArray<FRichCurveEditInfoConst> FCurveVectorCustomization::GetCurves() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027001)

Комментарий исходника

```
FCurveOwnerInterface interface
```

<a id="sym-1027024"></a>

## FCurveVectorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 40 · prototype

```
void FCurveVectorCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027002)

<a id="sym-1027025"></a>

## FCurveVectorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 41 · prototype

```
TArray<FRichCurveEditInfo> FCurveVectorCustomization::GetCurves()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027003)

<a id="sym-1027026"></a>

## FCurveVectorCustomization::ModifyOwner

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 42 · prototype

```
void FCurveVectorCustomization::ModifyOwner()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027004)

<a id="sym-1027027"></a>

## FCurveVectorCustomization::GetOwners

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 43 · prototype

```
TArray<const UObject * > FCurveVectorCustomization::GetOwners() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027005)

<a id="sym-1027028"></a>

## FCurveVectorCustomization::MakeTransactional

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 44 · prototype

```
void FCurveVectorCustomization::MakeTransactional()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027006)

<a id="sym-1027029"></a>

## FCurveVectorCustomization::OnCurveChanged

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 45 · prototype

```
void FCurveVectorCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027007)

<a id="sym-1027030"></a>

## FCurveVectorCustomization::IsValidCurve

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 46 · prototype

```
bool FCurveVectorCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027008)

<a id="sym-1027031"></a>

## FCurveVectorCustomization::FCurveVectorCustomization

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 52 · prototype

```
FCurveVectorCustomization::FCurveVectorCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026998)

Комментарий исходника

```
Constructor
```

<a id="sym-1027032"></a>

## FCurveVectorCustomization::GetViewMinInput

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 57 · function

```
float FCurveVectorCustomization::GetViewMinInput() const
```

AST · строки 57–57

```
57 Возвращает ViewMinInput
```

<a id="sym-1027033"></a>

## FCurveVectorCustomization::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 62 · function

```
float FCurveVectorCustomization::GetViewMaxInput() const
```

AST · строки 62–62

```
62 Возвращает ViewMaxInput
```

<a id="sym-1027034"></a>

## FCurveVectorCustomization::GetTimelineLength

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 67 · prototype

```
float FCurveVectorCustomization::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027009)

Комментарий исходника

```
Get Timeline Length for the Curve Editor
```

<a id="sym-1027035"></a>

## FCurveVectorCustomization::SetInputViewRange

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 72 · prototype

```
void FCurveVectorCustomization::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027010)

Комментарий исходника

```
Set View Min and Max Inputs for the Curve Editor
```

<a id="sym-1027036"></a>

## FCurveVectorCustomization::OnExternalCurveChanged

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 77 · prototype

```
void FCurveVectorCustomization::OnExternalCurveChanged(TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027011)

Комментарий исходника

```
Called when RuntimeVectorCurve's External Curve is changed
```

<a id="sym-1027037"></a>

## FCurveVectorCustomization::OnCreateButtonClicked

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 82 · prototype

```
FReply FCurveVectorCustomization::OnCreateButtonClicked()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027012)

Комментарий исходника

```
Called when button clicked to create an External Vector Curve
```

<a id="sym-1027038"></a>

## FCurveVectorCustomization::IsCreateButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 87 · prototype

```
bool FCurveVectorCustomization::IsCreateButtonEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027013)

Комментарий исходника

```
Whether Create button is enabled
```

<a id="sym-1027039"></a>

## FCurveVectorCustomization::OnConvertButtonClicked

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 92 · prototype

```
FReply FCurveVectorCustomization::OnConvertButtonClicked()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027014)

Комментарий исходника

```
Called when button clicked to convert External Curve to internal curve
```

<a id="sym-1027040"></a>

## FCurveVectorCustomization::IsConvertButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 97 · prototype

```
bool FCurveVectorCustomization::IsConvertButtonEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027015)

Комментарий исходника

```
Whether Convert button is enabled
```

<a id="sym-1027041"></a>

## FCurveVectorCustomization::OnCurvePreviewDoubleClick

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 102 · prototype

```
FReply FCurveVectorCustomization::OnCurvePreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027016)

Комментарий исходника

```
Called when user double clicks on the curve preview to open a full size editor
```

<a id="sym-1027042"></a>

## FCurveVectorCustomization::CopyCurveData

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 107 · prototype

```
void FCurveVectorCustomization::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027017)

Комментарий исходника

```
Copies data from one Rich Curve to another
```

<a id="sym-1027043"></a>

## FCurveVectorCustomization::DestroyPopOutWindow

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.h, строка 112 · prototype

```
void FCurveVectorCustomization::DestroyPopOutWindow()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027018)

Комментарий исходника

```
Destroys the pop out window used for editing internal curves.
```

<a id="sym-1027044"></a>

## FCustomPrimitiveDataCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 66 · function

```
TSharedRef<IPropertyTypeCustomization> FCustomPrimitiveDataCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomPrimitiveDataCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает MakeShareable(new FCustomPrimitiveDataCustomization)
```

<a id="sym-1027045"></a>

## FCustomPrimitiveDataCustomization::FCustomPrimitiveDataCustomization

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 71 · function

```
FCustomPrimitiveDataCustomization::FCustomPrimitiveDataCustomization()
```

AST · строки 71–76

```
74 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FCustomPrimitiveDataCustomization::OnObjectPropertyChanged)
75 Вызывает UMaterial::OnMaterialCompilationFinished().AddRaw(this, &FCustomPrimitiveDataCustomization::OnMaterialCompiled)
```

<a id="sym-1027046"></a>

## FCustomPrimitiveDataCustomization::~FCustomPrimitiveDataCustomization

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 78 · function

```
FCustomPrimitiveDataCustomization::~FCustomPrimitiveDataCustomization()
```

AST · строки 78–84

```
80 Вызывает Cleanup()
82 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
83 Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
```

<a id="sym-1027047"></a>

## FCustomPrimitiveDataCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 86 · function

```
void FCustomPrimitiveDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 86–99

```
88 Объявляет — TSharedPtr<IPropertyHandle> DataProperty = PropertyHandle->GetChildHandle("Data");
91 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ DataProperty->CreatePropertyValueWidget() ]
```

<a id="sym-1027048"></a>

## FCustomPrimitiveDataCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 101 · function

```
void FCustomPrimitiveDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 101–205

```
103 Вызывает Cleanup()
105 Записывает в PropertyUtils значение CustomizationUtils.GetPropertyUtilities()
107 Записывает в DataHandle значение PropertyHandle->GetChildHandle("Data")
108 Записывает в DataArrayHandle значение DataHandle->AsArray()
110 Объявляет — int32 MaxPrimitiveDataIndex = INDEX_NONE;
112 Вызывает ForEachSelectedComponent([&](UPrimitiveComponent* Component) { PopulateParameterData(Component, MaxPrimitiveDataIndex); })
117 Объявляет — uint32 NumElements;
118 Объявляет — FPropertyAccess::Result AccessResult = GetNumElements(NumElements);
120 Объявляет — FSimpleDelegate OnElemsChanged = FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::RequestRefresh);
121 Вызывает DataArrayHandle->SetOnNumElementsChanged(OnElemsChanged)
122 Вызывает DataHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::OnElementsModified, AccessResult, NumElements))
124 Объявляет — const int32 NumPrimitiveIndices = FMath::Max(MaxPrimitiveDataIndex + 1, (int32)NumElements);
126 Если (NumPrimitiveIndices == 0)
128   Завершает вызов без значения
132 Объявляет — const bool bDataEditable = DataHandle.IsValid() && DataHandle->IsEditable() && AccessResult == FPropertyAccess::Success;
134 Объявляет — uint8 VectorGroupPrimIdx = 0;
135 Объявляет — IDetailGroup* VectorGroup = NULL;
137 Цикл — for (uint8 PrimIdx = 0; PrimIdx < NumPrimitiveIndices; ++PrimIdx)
139   Объявляет — TSharedPtr<IPropertyHandle> ElementHandle = PrimIdx < NumElements ? TSharedPtr<IPropertyHandle>(DataArrayHandle->GetElement(PrimIdx)) : NULL;
141   Если (VectorGroup && (PrimIdx - VectorGroupPrimIdx) > 3)
144     Записывает в VectorGroup значение NULL
148   Если (VectorGroup == NULL && VectorParameterData.Contains(PrimIdx))
150     Объявляет — bool bContainsFirstElementOfVector = false;
151     Перебор — for (const FCustomPrimitiveDataParameter& ParameterData : VectorParameterData[PrimIdx])
153       Если (ParameterData.IndexOffset == 0)
155         Записывает в bContainsFirstElementOfVector значение true
156         Выходит из ближайшего цикла или switch — break;
160     Если (bContainsFirstElementOfVector)
163       Записывает в VectorGroupPrimIdx значение PrimIdx
164       Записывает в VectorGroup значение CreateVectorGroup(ChildBuilder, PrimIdx, bDataEditable, NumElements, CustomizationUtils)
168   Если (ScalarParameterData.Contains(PrimIdx) || VectorParameterData.Contains(PrimIdx))
170     Вызывает CreateParameterRow(ChildBuilder, PrimIdx, ElementHandle, bDataEditable, VectorGroup, CustomizationUtils)
172   Иначе
175     Объявляет — TSharedRef<SWidget> UndeclaredWidget = GetUndeclaredParameterWidget(PrimIdx, CustomizationUtils);
176     Объявляет — TSharedRef<SWidget> NameWidget = CreateNameWidget(PrimIdx, UndeclaredWidget, CustomizationUtils);
178     Если (ElementHandle.IsValid())
180       Вызывает ChildBuilder.AddProperty(ElementHandle.ToSharedRef()) .CustomWidget() .NameContent() .HAlign(HAlign_Fill) [ NameWidget ] .ValueContent() [ ElementHandle->CreatePropertyValueWidget(false) ] .IsEnabled(bDataEditable)
191       Операция — ;
193     Иначе
195       Вызывает ChildBuilder.AddCustomRow(FText::AsNumber(PrimIdx)) .NameContent() .HAlign(HAlign_Fill) [ NameWidget ] .IsEnabled(bDataEditable)
```

<a id="sym-1027049"></a>

## FCustomPrimitiveDataCustomization::CustomizeChildren::__anone56c544b0102

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 113 · function

```
FCustomPrimitiveDataCustomization::CustomizeChildren::__anone56c544b0102(UPrimitiveComponent* Component)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&]
114 Вызывает PopulateParameterData(Component, MaxPrimitiveDataIndex)
```

<a id="sym-1027050"></a>

## FCustomPrimitiveDataCustomization::CreateVectorGroup

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 208 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION IDetailGroup * FCustomPrimitiveDataCustomization::CreateVectorGroup(IDetailChildrenBuilder & ChildBuilder,uint8 PrimIdx,bool bDataEditable,int32 NumElements,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 208–312

```
210 Объявляет — IDetailGroup* VectorGroup = &ChildBuilder.AddGroup(VectorParameterData[PrimIdx][0].Info.Name, FText::FromName(VectorParameterData[PrimIdx][0].Info.Name));
212 Объявляет — TSharedPtr<SColorBlock> ColorBlock;
213 Объявляет — TSharedPtr<SVerticalBox> VectorGroupNameBox = SNew(SVerticalBox);
216 Объявляет — TSet<FGuid> AddedParametersForThisGroup;
217 Объявляет — TSet<FName> ParameterNames;
218 Объявляет — TSet<TSoftObjectPtr<UMaterialInterface>> Materials;
220 Перебор — for (const FCustomPrimitiveDataParameter& ParameterData : VectorParameterData[PrimIdx])
222   Если (AddedParametersForThisGroup.Contains(ParameterData.ExpressionID))
224     Переходит к следующей итерации — continue;
227   Вызывает Materials.Add(ParameterData.Material->GetMaterial())
228   Вызывает AddedParametersForThisGroup.Add(ParameterData.ExpressionID)
229   Вызывает ParameterNames.Add(ParameterData.Info.Name)
231   Объявляет — TSharedRef<SHyperlink> Hyperlink = CreateHyperlink(FText::FromName(ParameterData.Info.Name), ParameterData.Material, ParameterData.ExpressionID);
232   Вызывает Hyperlink->SetToolTipText(LOCTEXT("VectorHyperlinkTooltip", "Jump to Vector Parameter"))
234   Операция — VectorGroupNameBox->AddSlot() .Padding(2.f) [ Hyperlink ]
241 Если (MaterialsToWatch.Num() != Materials.Num())
244   Операция — VectorGroupNameBox->AddSlot() .Padding(2.f) [ GetUndeclaredParameterWidget(PrimIdx, CustomizationUtils) ]
251 Объявляет — TSharedPtr<SWidget> NameContent;
252 Если (ParameterNames.Num() > 1)
254   Записывает в NameContent значение CreateWarningWidget(VectorGroupNameBox.ToSharedRef(), LOCTEXT("OverlappingVectorParameters", "Primitive index has overlapping parameter names declared, make sure vector names match to remove warning"))
256 Иначе
258   Записывает в NameContent значение VectorGroupNameBox
261 Операция — VectorGroup->HeaderRow() .NameContent() .HAlign(HAlign_Fill) [ NameContent.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(bDataEditable) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.f, 2.f) [ SAssignNew(ColorBlock, SColorBlock) .Color(this, &FCustomPrimitiveDataCustomization::GetVectorColor, PrimIdx) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Separate) .OnMouseButtonDown(this, &FCustomPrimitiveDataCustomization::OnMouseButtonDownColorBlock, PrimIdx) .Size(FVector2D(35.0f, 12.0f)) .Visibility(PrimIdx < NumElements ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::OnAddedDesiredPrimitiveData, (uint8)(PrimIdx + 3)), FText(), (int32)NumElements < PrimIdx + 4) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeEmptyButton(FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::OnRemovedPrimitiveData, PrimIdx), LOCTEXT("RemoveVector", "Removes this vector (and anything after)"), (int32)PrimIdx < NumElements) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeResetButton(FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::SetDefaultVectorValue, PrimIdx), FText(), (int32)PrimIdx < NumElements) ] ]
309 Вызывает ColorBlocks.Add(PrimIdx, ColorBlock)
311 Возвращает VectorGroup
```

<a id="sym-1027051"></a>

## FCustomPrimitiveDataCustomization::CreateParameterRow

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 316 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FCustomPrimitiveDataCustomization::CreateParameterRow(IDetailChildrenBuilder & ChildBuilder,uint8 PrimIdx,TSharedPtr<IPropertyHandle> ElementHandle,bool bDataEditable,IDetailGroup * VectorGroup,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 316–484

```
319 Объявляет — TSet<FGuid> AddedParametersForThisRow;
321 Объявляет — TArray<FText> SearchText;
322 Объявляет — TSharedPtr<SVerticalBox> VerticalBox = SNew(SVerticalBox);
324 Объявляет — TSet<UMaterial*> Materials;
325 Объявляет — TSet<FName> ParameterNames;
327 Если (VectorParameterData.Contains(PrimIdx))
329   Перебор — for (const FCustomPrimitiveDataParameter& ParameterData : VectorParameterData[PrimIdx])
331     Если (AddedParametersForThisRow.Contains(ParameterData.ExpressionID))
333       Переходит к следующей итерации — continue;
336     Вызывает Materials.Add(ParameterData.Material->GetMaterial())
337     Вызывает AddedParametersForThisRow.Add(ParameterData.ExpressionID)
339     Объявляет — FMaterialParameterMetadata ParameterMetadata;
340     Вызывает ParameterData.Material->GetParameterDefaultValue(EMaterialParameterType::Vector, ParameterData.Info, ParameterMetadata)
342     Объявляет — FText ChannelName;
343     Выбор ветви — switch (ParameterData.IndexOffset)
345       Ветка 0
346         Записывает в ChannelName значение ParameterMetadata.ChannelNames.R.IsEmpty() ? LOCTEXT("DefaultVectorChannelRed", "R") : ParameterMetadata.ChannelNames.R
347         Выходит из ближайшего цикла или switch — break;
348       Ветка 1
349         Записывает в ChannelName значение ParameterMetadata.ChannelNames.G.IsEmpty() ? LOCTEXT("DefaultVectorChannelGreen", "G") : ParameterMetadata.ChannelNames.G
350         Выходит из ближайшего цикла или switch — break;
351       Ветка 2
352         Записывает в ChannelName значение ParameterMetadata.ChannelNames.B.IsEmpty() ? LOCTEXT("DefaultVectorChannelBlue", "B") : ParameterMetadata.ChannelNames.B
353         Выходит из ближайшего цикла или switch — break;
354       Ветка 3
355         Записывает в ChannelName значение ParameterMetadata.ChannelNames.A.IsEmpty() ? LOCTEXT("DefaultVectorChannelAlpha", "A") : ParameterMetadata.ChannelNames.A
356         Выходит из ближайшего цикла или switch — break;
357       Ветка default
358         Вызывает checkNoEntry()
359         Выходит из ближайшего цикла или switch — break;
362     Вызывает ParameterNames.Add(*ChannelName.ToString())
364     Объявляет — const FText ParameterNameText = FText::FromName(ParameterData.Info.Name);
365     Объявляет — const FText ParameterName = FText::Format( LOCTEXT("VectorParameterName", "{0}.{1}"), ParameterNameText, ChannelName );
371     Объявляет — TSharedRef<SHyperlink> Hyperlink = CreateHyperlink(ParameterName, ParameterData.Material, ParameterData.ExpressionID);
373     Объявляет — const FText HyperlinkToolTipText = FText::Format( LOCTEXT("VectorChannelHyperlinkTooltip", "Jump to Vector Parameter\nNOTE: Vector channel name not used as parameter name for setters,\nuse vector parameter name \"{0}\" or primitive index {1} instead."), ParameterNameText, FText::AsNumber(PrimIdx));
377     Вызывает Hyperlink->SetToolTipText(HyperlinkToolTipText)
379     Операция — VerticalBox->AddSlot() .Padding(2.f) [ Hyperlink ]
385     Вызывает SearchText.Add(ParameterName)
389 Если (ScalarParameterData.Contains(PrimIdx))
391   Перебор — for (const FCustomPrimitiveDataParameter& ParameterData : ScalarParameterData[PrimIdx])
393     Если (AddedParametersForThisRow.Contains(ParameterData.ExpressionID))
395       Переходит к следующей итерации — continue;
398     Вызывает Materials.Add(ParameterData.Material->GetMaterial())
399     Вызывает AddedParametersForThisRow.Add(ParameterData.ExpressionID)
400     Вызывает ParameterNames.Add(ParameterData.Info.Name)
402     Объявляет — const FText ParameterName = FText::FromName(ParameterData.Info.Name);
404     Объявляет — TSharedRef<SHyperlink> Hyperlink = CreateHyperlink(ParameterName, ParameterData.Material, ParameterData.ExpressionID);
405     Вызывает Hyperlink->SetToolTipText(LOCTEXT("ScalarHyperlinkTooltip", "Jump to Scalar Parameter"))
407     Операция — VerticalBox->AddSlot() .Padding(2.f) [ Hyperlink ]
413     Вызывает SearchText.Add(ParameterName)
417 Если (MaterialsToWatch.Num() != Materials.Num())
420   Операция — VerticalBox->AddSlot() .Padding(2.f) [ GetUndeclaredParameterWidget(PrimIdx, CustomizationUtils) ]
427 Объявляет — TSharedPtr<SWidget> NameContent;
428 Если (ParameterNames.Num() > 1)
430   Записывает в NameContent значение CreateWarningWidget(VerticalBox.ToSharedRef(), LOCTEXT("OverlappingParameters", "Primitive index has overlapping parameter names declared, make sure scalar and/or vector channel names match to remove warning"))
432 Иначе
434   Записывает в NameContent значение VerticalBox
437 Записывает в NameContent значение CreateNameWidget(PrimIdx, NameContent.ToSharedRef(), CustomizationUtils)
439 Если (ElementHandle.IsValid())
442   Объявляет — TSharedRef<IPropertyHandle> ElementHandleRef = ElementHandle.ToSharedRef();
443   Объявляет — IDetailPropertyRow& Row = VectorGroup ? VectorGroup->AddPropertyRow(ElementHandleRef) : ChildBuilder.AddProperty(ElementHandleRef);
445   Объявляет — TSharedRef<SWidget> ValueWidget = ElementHandle->CreatePropertyValueWidget(false);
446   Вызывает ValueWidget->SetEnabled(bDataEditable)
447   Вызывает ElementHandleRef->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::SetDefaultValue, PrimIdx))
449   Операция — Row.CustomWidget() .NameContent() .HAlign(HAlign_Fill) [ NameContent.ToSharedRef() ] .ValueContent() [ ValueWidget ]
460 Иначе
463   Объявляет — FDetailWidgetRow& Row = VectorGroup ? VectorGroup->AddWidgetRow() : ChildBuilder.AddCustomRow(FText::Join(LOCTEXT("SearchTextDelimiter", " "), SearchText));
465   Операция — Row.NameContent() .HAlign(HAlign_Fill) [ NameContent.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(bDataEditable) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &FCustomPrimitiveDataCustomization::OnAddedDesiredPrimitiveData, PrimIdx)) ] ]
```

<a id="sym-1027052"></a>

## FCustomPrimitiveDataCustomization::ForEachSelectedComponent

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 488 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FCustomPrimitiveDataCustomization::ForEachSelectedComponent(Predicate Pred)
```

AST · строки 488–510

```
490 Если (PropertyUtils.IsValid())
492   Перебор — for (TWeakObjectPtr<UObject> Object : PropertyUtils->GetSelectedObjects())
494     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Object.Get()))
496       Вызывает Pred(Component)
498     Иначе
498       Если (AActor* Actor = Cast<AActor>(Object.Get()))
500         Перебор — for (UActorComponent* ActorComponent : Actor->GetComponents())
502           Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(ActorComponent))
504             Вызывает Pred(PrimitiveComponent)
```

<a id="sym-1027053"></a>

## FCustomPrimitiveDataCustomization::IsSelected

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 512 · function

```
bool FCustomPrimitiveDataCustomization::IsSelected(UPrimitiveComponent * Component) const
```

AST · строки 512–520

```
514 Возвращает Component && PropertyUtils.IsValid() && PropertyUtils->GetSelectedObjects().ContainsByPredicate( [WeakComp = TWeakObjectPtr<UObject>(Component), WeakActor = TWeakObjectPtr<UObject>(Component->GetOwner())](const TWeakObjectPtr<UObject>& SelectedObject) { // Selected objects could be components or actors return SelectedObject.IsValid() && (SelectedObject == WeakComp || SelectedObject == WeakActor); })
```

<a id="sym-1027054"></a>

## FCustomPrimitiveDataCustomization::IsSelected::__anone56c544b0202

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 516 · function

```
FCustomPrimitiveDataCustomization::IsSelected::__anone56c544b0202(const TWeakObjectPtr<UObject>& SelectedObject)
```

Лямбда AST · строки 516–519

```
515 Захват лямбды — [WeakComp = TWeakObjectPtr<UObject>(Component), WeakActor = TWeakObjectPtr<UObject>(Component->GetOwner())]
518 Возвращает SelectedObject.IsValid() && (SelectedObject == WeakComp || SelectedObject == WeakActor)
```

<a id="sym-1027055"></a>

## FCustomPrimitiveDataCustomization::Cleanup

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 522 · function

```
void FCustomPrimitiveDataCustomization::Cleanup()
```

AST · строки 522–534

```
524 Записывает в PropertyUtils значение NULL
525 Записывает в DataHandle значение NULL
526 Записывает в DataArrayHandle значение NULL
528 Вызывает ComponentsToWatch.Empty()
529 Вызывает ComponentMaterialCounts.Empty()
530 Вызывает MaterialsToWatch.Empty()
531 Вызывает VectorParameterData.Empty()
532 Вызывает ScalarParameterData.Empty()
533 Вызывает ColorBlocks.Empty()
```

<a id="sym-1027056"></a>

## FCustomPrimitiveDataCustomization::PopulateParameterData

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 536 · function

```
void FCustomPrimitiveDataCustomization::PopulateParameterData(UPrimitiveComponent * PrimitiveComponent,int32 & MaxPrimitiveDataIndex)
```

AST · строки 536–572

```
538 Вызывает check(PrimitiveComponent)
539 Объявляет — TArray<TPair<uint8, FCustomPrimitiveDataParameter>> Parameters;
540 Вызывает PrimitiveComponent->GatherDefaultCustomPrimitiveDataParametersFromMaterials(Parameters, MaxPrimitiveDataIndex)
542 Объявляет — const int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
544 Объявляет — TSet<TSoftObjectPtr<UMaterial>>& CachedComponentMaterials = ComponentsToWatch.FindOrAdd(PrimitiveComponent);
545 Записывает в ComponentMaterialCounts.FindOrAdd(PrimitiveComponent) значение NumMaterials
547 Перебор — for (auto& [PrimIdx, Parameter] : Parameters)
549   Объявляет — UMaterial* Material = Parameter.Material.IsValid() ? Parameter.Material->GetMaterial() : nullptr;
551   Если (!Material)
553     Переходит к следующей итерации — continue;
556   Вызывает MaterialsToWatch.Add(Material)
557   Вызывает CachedComponentMaterials.Add(Material)
559   Если (Parameter.Type == EMaterialParameterType::Scalar)
561     Вызывает ScalarParameterData.FindOrAdd(PrimIdx).Add(MoveTemp(Parameter))
563   Иначе
563     Если (Parameter.Type == EMaterialParameterType::Vector)
566       Записывает в VectorParameterData.FindOrAdd(PrimIdx).Emplace_GetRef(Parameter).IndexOffset значение 0
567       Записывает в VectorParameterData.FindOrAdd(PrimIdx + 1).Emplace_GetRef(Parameter).IndexOffset значение 1
568       Записывает в VectorParameterData.FindOrAdd(PrimIdx + 2).Emplace_GetRef(Parameter).IndexOffset значение 2
569       Записывает в VectorParameterData.FindOrAdd(PrimIdx + 3).Emplace_GetRef(MoveTemp(Parameter)).IndexOffset значение 3
```

<a id="sym-1027057"></a>

## FCustomPrimitiveDataCustomization::RequestRefresh

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 574 · function

```
void FCustomPrimitiveDataCustomization::RequestRefresh()
```

AST · строки 574–580

```
576 Если (PropertyUtils.IsValid())
578   Вызывает PropertyUtils->RequestForceRefresh()
```

<a id="sym-1027058"></a>

## FCustomPrimitiveDataCustomization::OnElementsModified

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 582 · function

```
void FCustomPrimitiveDataCustomization::OnElementsModified(const FPropertyAccess::Result OldAccessResult,const uint32 OldNumElements)
```

AST · строки 582–592

```
584 Объявляет — uint32 NumElements;
585 Объявляет — FPropertyAccess::Result AccessResult = GetNumElements(NumElements);
588 Если (AccessResult != OldAccessResult || NumElements != OldNumElements)
590   Вызывает RequestRefresh()
```

<a id="sym-1027059"></a>

## FCustomPrimitiveDataCustomization::OnObjectPropertyChanged

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 594 · function

```
void FCustomPrimitiveDataCustomization::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 594–650

```
596 Объявляет — UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Object);
597 Объявляет — const EPropertyChangeType::Type IgnoreFlags = EPropertyChangeType::Interactive | EPropertyChangeType::Redirected;
599 Если (!(PropertyChangedEvent.ChangeType & IgnoreFlags) && ComponentsToWatch.Contains(PrimComponent) && ComponentMaterialCounts.Contains(PrimComponent) && IsSelected(PrimComponent))
602   Объявляет — bool bMaterialChange = false;
604   Если (PrimComponent->IsA<UMeshComponent>())
606     Записывает в bMaterialChange значение PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials)
608   Иначе
608     Если (PrimComponent->IsA<UTextRenderComponent>())
610       Записывает в bMaterialChange значение PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTextRenderComponent, TextMaterial)
612     Иначе
617       Объявляет — TSet<TSoftObjectPtr<UMaterial>>& CachedComponentMaterials = ComponentsToWatch[PrimComponent];
618       Объявляет — int32 CachedComponentMaterialCount = ComponentMaterialCounts[PrimComponent];
619       Объявляет — const int32 NumMaterials = PrimComponent->GetNumMaterials();
621       Если (NumMaterials != CachedComponentMaterialCount)
623         Записывает в bMaterialChange значение true
625       Иначе
627         Объявляет — TSet<TSoftObjectPtr<UMaterial>> CurrentMaterials;
628         Вызывает CurrentMaterials.Reserve(NumMaterials)
630         Цикл — for (int32 i = 0; i < NumMaterials; ++i)
632           Объявляет — UMaterialInterface* MaterialInterface = PrimComponent->GetMaterial(i);
633           Объявляет — UMaterial* Material = MaterialInterface ? MaterialInterface->GetMaterial() : NULL;
635           Если (Material)
637             Вызывает CurrentMaterials.Add(Material)
641         Записывает в bMaterialChange значение CurrentMaterials.Difference(CachedComponentMaterials).Num() > 0
645   Если (bMaterialChange)
647     Вызывает RequestRefresh()
```

<a id="sym-1027060"></a>

## FCustomPrimitiveDataCustomization::OnMaterialCompiled

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 652 · function

```
void FCustomPrimitiveDataCustomization::OnMaterialCompiled(UMaterialInterface * Material)
```

AST · строки 652–659

```
655 Если (MaterialsToWatch.Contains(Material))
657   Вызывает RequestRefresh()
```

<a id="sym-1027061"></a>

## FCustomPrimitiveDataCustomization::OnNavigate

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 661 · function

```
void FCustomPrimitiveDataCustomization::OnNavigate(TWeakObjectPtr<UMaterialInterface> MaterialInterface,FGuid ExpressionID)
```

AST · строки 661–684

```
663 Объявляет — UMaterial* Material = MaterialInterface.IsValid() ? MaterialInterface->GetMaterial() : NULL;
665 Если (UMaterialExpression* Expression = Material ? Material->FindExpressionByGUID<UMaterialExpression>(ExpressionID) : NULL)
668   Объявляет — UObject* Asset = Expression->GetOutermostObject();
669   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
671   Объявляет — IAssetEditorInstance* AssetEditorInstance = AssetEditorSubsystem->OpenEditorForAsset(Asset) ? AssetEditorSubsystem->FindEditorForAsset(Asset, true) : NULL;
672   Если (AssetEditorInstance != NULL)
674     Если (AssetEditorInstance->GetEditorName() == "MaterialEditor")
676       Вызывает ((IMaterialEditor*)AssetEditorInstance)->JumpToExpression(Expression)
678     Иначе
680       Вызывает ensureMsgf(false, TEXT("Missing navigate to expression for editor '%s'"), *AssetEditorInstance->GetEditorName().ToString())
```

<a id="sym-1027062"></a>

## FCustomPrimitiveDataCustomization::OnAddedDesiredPrimitiveData

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 686 · function

```
void FCustomPrimitiveDataCustomization::OnAddedDesiredPrimitiveData(uint8 PrimIdx)
```

AST · строки 686–710

```
688 Объявляет — uint32 NumElements;
689 Если (GetNumElements(NumElements) == FPropertyAccess::Success && PrimIdx >= NumElements)
691   Вызывает GEditor->BeginTransaction(LOCTEXT("OnAddedDesiredPrimitiveData", "Added Items"))
693   Вызывает DataHandle->NotifyPreChange()
695   Объявляет — TArray<void*> RawArray;
696   Вызывает DataHandle->AccessRawData(RawArray)
698   Если (RawArray.Num() > 0)
700     Цикл — for (uint32 i = NumElements; i <= static_cast<uint32>(PrimIdx); ++i)
702       Вызывает SetDefaultValue(static_cast<uint8>(i))
706   Вызывает DataHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
708   Вызывает GEditor->EndTransaction()
```

<a id="sym-1027063"></a>

## FCustomPrimitiveDataCustomization::OnRemovedPrimitiveData

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 712 · function

```
void FCustomPrimitiveDataCustomization::OnRemovedPrimitiveData(uint8 PrimIdx)
```

AST · строки 712–726

```
714 Объявляет — uint32 NumElements;
715 Если (GetNumElements(NumElements) == FPropertyAccess::Success && PrimIdx < NumElements)
717   Вызывает GEditor->BeginTransaction(LOCTEXT("OnRemovedPrimitiveData", "Removed Items"))
719   Цикл — for (uint32 i = NumElements; i-- > static_cast<uint32>(PrimIdx); )
721     Вызывает DataArrayHandle->DeleteItem(i)
724   Вызывает GEditor->EndTransaction()
```

<a id="sym-1027064"></a>

## FCustomPrimitiveDataCustomization::GetVectorColor

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 728 · function

```
FLinearColor FCustomPrimitiveDataCustomization::GetVectorColor(uint8 PrimIdx) const
```

AST · строки 728–744

```
730 Объявляет — FVector4f Color(ForceInitToZero);
732 Объявляет — uint32 NumElems;
733 Если (GetNumElements(NumElems) == FPropertyAccess::Success)
735   Объявляет — const uint32 MaxElems = FMath::Min(NumElems, static_cast<uint32>(PrimIdx + 4));
737   Цикл — for (uint32 i = PrimIdx; i < MaxElems; ++i)
739     Вызывает DataArrayHandle->GetElement(i)->GetValue(Color[i - PrimIdx])
743 Возвращает FLinearColor(Color)
```

<a id="sym-1027065"></a>

## FCustomPrimitiveDataCustomization::SetVectorColor

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 746 · function

```
void FCustomPrimitiveDataCustomization::SetVectorColor(FLinearColor NewColor,uint8 PrimIdx)
```

AST · строки 746–772

```
748 Объявляет — FVector4f Color(NewColor);
750 Объявляет — uint32 NumElems;
751 Если (GetNumElements(NumElems) == FPropertyAccess::Success)
753   Вызывает DataHandle->NotifyPreChange()
754   Вызывает DataHandle->EnumerateRawData([&](void* Ptr, const int32 ObjectIndex, const int32 NumObjects) { const uint32 MaxElems = FMath::Min(NumElems, PrimIdx + 4u); if (TArray<float>* const DataArray = static_cast<TArray<float>*>(Ptr)) { for (uint32 i = PrimIdx; i < MaxElems; ++i) { (*DataArray)[i] = Color[i - PrimIdx]; } } return true; })
768   Вызывает DataHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
769   Вызывает DataHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1027066"></a>

## FCustomPrimitiveDataCustomization::SetVectorColor::__anone56c544b0302

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 755 · function

```
FCustomPrimitiveDataCustomization::SetVectorColor::__anone56c544b0302(void* Ptr, const int32 ObjectIndex, const int32 NumObjects)
```

Лямбда AST · строки 755–767

```
754 Захват лямбды — [&]
756 Объявляет — const uint32 MaxElems = FMath::Min(NumElems, PrimIdx + 4u);
758 Если (TArray<float>* const DataArray = static_cast<TArray<float>*>(Ptr))
760   Цикл — for (uint32 i = PrimIdx; i < MaxElems; ++i)
762     Записывает в (*DataArray)[i] значение Color[i - PrimIdx]
766 Возвращает true
```

<a id="sym-1027067"></a>

## FCustomPrimitiveDataCustomization::SetDefaultValue

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 774 · function

```
void FCustomPrimitiveDataCustomization::SetDefaultValue(uint8 PrimIdx)
```

AST · строки 774–813

```
776 Объявляет — TSet<TWeakObjectPtr<UPrimitiveComponent>> ChangedComponents;
779 Если (VectorParameterData.Contains(PrimIdx))
781   Перебор — for (const FCustomPrimitiveDataParameter& ParameterData : VectorParameterData[PrimIdx])
783     Если (ParameterData.Component.IsValid() && !ChangedComponents.Contains(ParameterData.Component))
785       Объявляет — FLinearColor Color(ForceInitToZero);
786       Если (!ParameterData.Material.IsValid() || ParameterData.Material->GetVectorParameterValue(ParameterData.Info, Color))
788         Объявляет — float* ColorPtr = reinterpret_cast<float*>(&Color);
789         Вызывает ParameterData.Component->SetDefaultCustomPrimitiveDataFloat(PrimIdx, ColorPtr[ParameterData.IndexOffset])
791         Вызывает ChangedComponents.Add(ParameterData.Component)
797 Если (ScalarParameterData.Contains(PrimIdx))
799   Перебор — for (const FCustomPrimitiveDataParameter& ParameterData : ScalarParameterData[PrimIdx])
801     Если (ParameterData.Component.IsValid() && !ChangedComponents.Contains(ParameterData.Component))
803       Объявляет — float Value = 0.f;
804       Если (!ParameterData.Material.IsValid() || ParameterData.Material->GetScalarParameterValue(ParameterData.Info, Value))
806         Вызывает ParameterData.Component->SetDefaultCustomPrimitiveDataFloat(PrimIdx, Value)
808         Вызывает ChangedComponents.Add(ParameterData.Component)
```

<a id="sym-1027068"></a>

## FCustomPrimitiveDataCustomization::SetDefaultVectorValue

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 815 · function

```
void FCustomPrimitiveDataCustomization::SetDefaultVectorValue(uint8 PrimIdx)
```

AST · строки 815–830

```
817 Объявляет — uint32 NumElems;
818 Если (GetNumElements(NumElems) == FPropertyAccess::Success)
820   Вызывает GEditor->BeginTransaction(LOCTEXT("SetDefaultVectorValue", "Reset Vector To Default"))
822   Объявляет — const uint32 MaxElems = FMath::Min(NumElems, static_cast<uint32>(PrimIdx + 4));
823   Цикл — for (uint32 i = PrimIdx; i < MaxElems; ++i)
825     Вызывает DataArrayHandle->GetElement(i)->ResetToDefault()
828   Вызывает GEditor->EndTransaction()
```

<a id="sym-1027069"></a>

## FCustomPrimitiveDataCustomization::OnMouseButtonDownColorBlock

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 832 · function

```
FReply FCustomPrimitiveDataCustomization::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,uint8 PrimIdx)
```

AST · строки 832–854

```
834 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
836   Возвращает FReply::Unhandled()
839 Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetVectorColor", "Edit Primitive Data Vector: {0}"), FText::AsNumber(PrimIdx)))
841 Объявляет — FColorPickerArgs PickerArgs;
842 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
843 Записывает в PickerArgs.bUseAlpha значение true
844 Записывает в PickerArgs.InitialColor значение GetVectorColor(PrimIdx)
845 Записывает в PickerArgs.ParentWidget значение ColorBlocks[PrimIdx]
846 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
847 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FCustomPrimitiveDataCustomization::SetVectorColor, PrimIdx)
848 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FCustomPrimitiveDataCustomization::OnColorPickerCancelled, PrimIdx)
849 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &FCustomPrimitiveDataCustomization::OnColorPickerWindowClosed)
851 Вызывает OpenColorPicker(PickerArgs)
853 Возвращает FReply::Handled()
```

<a id="sym-1027070"></a>

## FCustomPrimitiveDataCustomization::OnColorPickerCancelled

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 856 · function

```
void FCustomPrimitiveDataCustomization::OnColorPickerCancelled(FLinearColor OriginalColor,uint8 PrimIdx)
```

AST · строки 856–860

```
858 Вызывает SetVectorColor(OriginalColor, PrimIdx)
859 Вызывает GEditor->CancelTransaction(0)
```

<a id="sym-1027071"></a>

## FCustomPrimitiveDataCustomization::OnColorPickerWindowClosed

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 862 · function

```
void FCustomPrimitiveDataCustomization::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 862–865

```
864 Вызывает GEditor->EndTransaction()
```

<a id="sym-1027072"></a>

## FCustomPrimitiveDataCustomization::CreateNameWidget

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 868 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FCustomPrimitiveDataCustomization::CreateNameWidget(int32 PrimIdx,TSharedRef<SWidget> ParameterName,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

AST · строки 868–888

```
870 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f, 2.f, 16.0f, 2.f) [ SNew(STextBlock) .Text(FText::AsNumber(PrimIdx)) .Font(CustomizationUtils.GetRegularFont()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0.f, 2.0f) [ ParameterName ]
```

<a id="sym-1027073"></a>

## FCustomPrimitiveDataCustomization::CreateHyperlink

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 892 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SHyperlink> FCustomPrimitiveDataCustomization::CreateHyperlink(FText Text,TWeakObjectPtr<UMaterialInterface> Material,const FGuid & ExpressionID)
```

AST · строки 892–899

```
894 Возвращает SNew(SHyperlink) .Text(Text) .OnNavigate(this, &FCustomPrimitiveDataCustomization::OnNavigate, Material, ExpressionID) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .TextStyle(FAppStyle::Get(), "DetailsView.HyperlinkStyle")
```

<a id="sym-1027074"></a>

## FCustomPrimitiveDataCustomization::GetUndeclaredParameterWidget

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 903 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FCustomPrimitiveDataCustomization::GetUndeclaredParameterWidget(int32 PrimIdx,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

AST · строки 903–931

```
905 Объявляет — const FText ToolTipText = FText::Format( LOCTEXT("UndeclaredParameterTooltip", "An assigned material doesn't declare a parameter for primitive index {0}"), FText::AsNumber(PrimIdx));
908 Объявляет — const float FontSize = CustomizationUtils.GetRegularFont().GetClampSize();
910 Возвращает SNew(SHorizontalBox) .ToolTipText(ToolTipText) + SHorizontalBox::Slot() .Padding(4.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(FontSize)) .Image(FAppStyle::GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("UndeclaredParameter", "Undeclared")) .Font(CustomizationUtils.GetRegularFont()) ]
```

<a id="sym-1027075"></a>

## FCustomPrimitiveDataCustomization::CreateWarningWidget

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 935 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FCustomPrimitiveDataCustomization::CreateWarningWidget(TSharedRef<SWidget> Content,FText WarningText) const
```

AST · строки 935–961

```
938 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("RoundedWarning")) [ SNew(SHorizontalBox) .ToolTipText(WarningText) + SHorizontalBox::Slot() .Padding(16.f, 2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.WarningWithColor")) ] + SHorizontalBox::Slot() .Padding(0.f, 2.f, 16.f, 2.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() [ Content ] ]
```

<a id="sym-1027076"></a>

## FCustomPrimitiveDataCustomization::GetNumElements

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.cpp, строка 965 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FPropertyAccess::Result FCustomPrimitiveDataCustomization::GetNumElements(uint32 & NumElements) const
```

AST · строки 965–979

```
967 Если (DataHandle.IsValid() && DataArrayHandle.IsValid())
969   Вызывает DataArrayHandle->GetNumElements(NumElements)
973   Объявляет — void* Address;
974   Возвращает DataHandle->GetValueData(Address)
977 Записывает в NumElements значение 0
978 Возвращает FPropertyAccess::Fail
```

<a id="sym-1027077"></a>

## FCustomPrimitiveDataCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 41 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCustomPrimitiveDataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027044)

<a id="sym-1027078"></a>

## FCustomPrimitiveDataCustomization::FCustomPrimitiveDataCustomization

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 43 · prototype

```
FCustomPrimitiveDataCustomization::FCustomPrimitiveDataCustomization()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027045)

<a id="sym-1027079"></a>

## FCustomPrimitiveDataCustomization::~FCustomPrimitiveDataCustomization

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 44 · prototype

```
FCustomPrimitiveDataCustomization::~FCustomPrimitiveDataCustomization()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027046)

<a id="sym-1027080"></a>

## FCustomPrimitiveDataCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 47 · prototype

```
void FCustomPrimitiveDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027047)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027081"></a>

## FCustomPrimitiveDataCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 48 · prototype

```
void FCustomPrimitiveDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027048)

<a id="sym-1027082"></a>

## FCustomPrimitiveDataCustomization::CreateVectorGroup

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 71 · prototype

```
IDetailGroup * FCustomPrimitiveDataCustomization::CreateVectorGroup(IDetailChildrenBuilder & ChildBuilder,uint8 PrimIdx,bool bDataEditable,int32 NumElements,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Комментарий исходника

```
Creates a group for the specified vector parameter, with a header that contains the vector parameter name and
a color block that opens a color picker when clicked. Also contains add, delete and reset to default buttons to
quickly populate a vector parameter
```

<a id="sym-1027083"></a>

## FCustomPrimitiveDataCustomization::CreateParameterRow

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 80 · prototype

```
void FCustomPrimitiveDataCustomization::CreateParameterRow(IDetailChildrenBuilder & ChildBuilder,uint8 PrimIdx,TSharedPtr<IPropertyHandle> ElementHandle,bool bDataEditable,IDetailGroup * VectorGroup,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Комментарий исходника

```
Creates a row for the specified primitive index. Will create hyperlinks for each parameter, to take the user to the parameter's node.
If there are multiple unique parameters for the one row, it will fill the name content with each individual parameter name, or 
mention that the row is undefined for a component.

If the parameter doesn't have an element yet, provides an add button for the user to quickly add elements up until that parameter.
```

<a id="sym-1027084"></a>

## FCustomPrimitiveDataCustomization::ForEachSelectedComponent

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 83 · prototype

```
void FCustomPrimitiveDataCustomization::ForEachSelectedComponent(Predicate Pred)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 112](symbols-1028.md#sym-1027048)

<a id="sym-1027085"></a>

## FCustomPrimitiveDataCustomization::IsSelected

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 84 · prototype

```
bool FCustomPrimitiveDataCustomization::IsSelected(UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027053)

<a id="sym-1027086"></a>

## FCustomPrimitiveDataCustomization::Cleanup

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 86 · prototype

```
void FCustomPrimitiveDataCustomization::Cleanup()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027055)

<a id="sym-1027087"></a>

## FCustomPrimitiveDataCustomization::PopulateParameterData

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 89 · prototype

```
void FCustomPrimitiveDataCustomization::PopulateParameterData(UPrimitiveComponent * PrimitiveComponent,int32 & MaxPrimitiveDataIndex)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027056)

Комментарий исходника

```
Populates our parameter data for scalar and vector parameters. Updates the max primitive index if necessary.
```

<a id="sym-1027088"></a>

## FCustomPrimitiveDataCustomization::RequestRefresh

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 91 · prototype

```
void FCustomPrimitiveDataCustomization::RequestRefresh()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027057)

<a id="sym-1027089"></a>

## FCustomPrimitiveDataCustomization::OnElementsModified

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 92 · prototype

```
void FCustomPrimitiveDataCustomization::OnElementsModified(const enum FPropertyAccess::Result OldAccessResult,const uint32 OldNumElements)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027058)

<a id="sym-1027090"></a>

## FCustomPrimitiveDataCustomization::OnObjectPropertyChanged

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 93 · prototype

```
void FCustomPrimitiveDataCustomization::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027059)

<a id="sym-1027091"></a>

## FCustomPrimitiveDataCustomization::OnMaterialCompiled

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 94 · prototype

```
void FCustomPrimitiveDataCustomization::OnMaterialCompiled(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027060)

<a id="sym-1027092"></a>

## FCustomPrimitiveDataCustomization::OnNavigate

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 97 · prototype

```
void FCustomPrimitiveDataCustomization::OnNavigate(TWeakObjectPtr<UMaterialInterface> Material,FGuid ExpressionID)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027061)

Комментарий исходника

```
Will open the material editor to the specified parameter expression when a user clicks a hyperlink
```

<a id="sym-1027093"></a>

## FCustomPrimitiveDataCustomization::OnAddedDesiredPrimitiveData

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 100 · prototype

```
void FCustomPrimitiveDataCustomization::OnAddedDesiredPrimitiveData(uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027062)

Комментарий исходника

```
Adds elements to the primitive data array up until and including the specified PrimIdx. Also initializes elements with defaults from material interface
```

<a id="sym-1027094"></a>

## FCustomPrimitiveDataCustomization::OnRemovedPrimitiveData

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 103 · prototype

```
void FCustomPrimitiveDataCustomization::OnRemovedPrimitiveData(uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027063)

Комментарий исходника

```
Remove all elements up until and including this primitive index
```

<a id="sym-1027095"></a>

## FCustomPrimitiveDataCustomization::GetVectorColor

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 105 · prototype

```
FLinearColor FCustomPrimitiveDataCustomization::GetVectorColor(uint8 PrimIdx) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027064)

<a id="sym-1027096"></a>

## FCustomPrimitiveDataCustomization::SetVectorColor

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 106 · prototype

```
void FCustomPrimitiveDataCustomization::SetVectorColor(FLinearColor NewColor,uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027065)

<a id="sym-1027097"></a>

## FCustomPrimitiveDataCustomization::SetDefaultValue

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 109 · prototype

```
void FCustomPrimitiveDataCustomization::SetDefaultValue(uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027067)

Комментарий исходника

```
Iterates through each parameter, and sets their values to the material interface's defaults on a per-component basis
```

<a id="sym-1027098"></a>

## FCustomPrimitiveDataCustomization::SetDefaultVectorValue

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 112 · prototype

```
void FCustomPrimitiveDataCustomization::SetDefaultVectorValue(uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027068)

Комментарий исходника

```
Helper method to SetDefaultValue for vectors, but makes one transaction for all edits
```

<a id="sym-1027099"></a>

## FCustomPrimitiveDataCustomization::OnMouseButtonDownColorBlock

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 114 · prototype

```
FReply FCustomPrimitiveDataCustomization::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027069)

<a id="sym-1027100"></a>

## FCustomPrimitiveDataCustomization::OnColorPickerCancelled

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 115 · prototype

```
void FCustomPrimitiveDataCustomization::OnColorPickerCancelled(FLinearColor OriginalColor,uint8 PrimIdx)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027070)

<a id="sym-1027101"></a>

## FCustomPrimitiveDataCustomization::OnColorPickerWindowClosed

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 116 · prototype

```
void FCustomPrimitiveDataCustomization::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027071)

<a id="sym-1027102"></a>

## FCustomPrimitiveDataCustomization::CreateNameWidget

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 118 · prototype

```
TSharedRef<SWidget> FCustomPrimitiveDataCustomization::CreateNameWidget(int32 PrimIdx,TSharedRef<SWidget> ParameterName,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1027103"></a>

## FCustomPrimitiveDataCustomization::CreateHyperlink

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 121 · prototype

```
TSharedRef<class SHyperlink> FCustomPrimitiveDataCustomization::CreateHyperlink(FText Text,TWeakObjectPtr<UMaterialInterface> Material,const FGuid & ExpressionId)
```

Комментарий исходника

```
Hyperlink that's used for navigating to parameters
```

<a id="sym-1027104"></a>

## FCustomPrimitiveDataCustomization::GetUndeclaredParameterWidget

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 124 · prototype

```
TSharedRef<SWidget> FCustomPrimitiveDataCustomization::GetUndeclaredParameterWidget(int32 PrimIdx,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

Комментарий исходника

```
Default widget that's used when a component is missing declared parameters for the specified primitive index
```

<a id="sym-1027105"></a>

## FCustomPrimitiveDataCustomization::CreateWarningWidget

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 127 · prototype

```
TSharedRef<SWidget> FCustomPrimitiveDataCustomization::CreateWarningWidget(TSharedRef<SWidget> Content,FText WarningText) const
```

Комментарий исходника

```
Creates a widget wraps content with a warning icon, border and tooltip text
```

<a id="sym-1027106"></a>

## FCustomPrimitiveDataCustomization::GetNumElements

Source/Editor/DetailCustomizations/Private/CustomPrimitiveDataCustomization.h, строка 130 · prototype

```
enum:FPropertyAccess::Result FCustomPrimitiveDataCustomization::GetNumElements(uint32 & NumElements) const
```

Комментарий исходника

```
Get the number of elements and the access result of our primitive data array
```

<a id="sym-1027107"></a>

## FDataTableCategoryCustomizationLayout::MakeInstance

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FDataTableCategoryCustomizationLayout::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataTableCategoryCustomizationLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FDataTableCategoryCustomizationLayout)
```

<a id="sym-1027108"></a>

## FDataTableCategoryCustomizationLayout::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 30 · function

```
void FDataTableCategoryCustomizationLayout::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 30–46

```
32 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
34 Если (StructPropertyHandle->HasMetaData(TEXT("RowType")))
36   Объявляет — const FString& RowType = StructPropertyHandle->GetMetaData(TEXT("RowType"));
37   Записывает в RowTypeFilter значение FName(*RowType)
38   Записывает в RowFilterStruct значение UClass::TryFindTypeSlow<UScriptStruct>(RowType)
41 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1027109"></a>

## FDataTableCategoryCustomizationLayout::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 48 · function

```
void FDataTableCategoryCustomizationLayout::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 48–127

```
51 Записывает в DataTablePropertyHandle значение InStructPropertyHandle->GetChildHandle("DataTable")
52 Записывает в ColumnNamePropertyHandle значение InStructPropertyHandle->GetChildHandle("ColumnName")
53 Записывает в RowContentsPropertyHandle значение InStructPropertyHandle->GetChildHandle("RowContents")
55 Если (DataTablePropertyHandle->IsValidHandle() && ColumnNamePropertyHandle->IsValidHandle() && RowContentsPropertyHandle->IsValidHandle())
60   Операция — StructBuilder.AddCustomRow(LOCTEXT("DataTable_TableName", "Data Table")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DataTable_TableName", "Data Table")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .MaxDesiredWidth(0.0f) // don't constrain the combo button width [ SNew(SObjectPropertyEntryBox) .PropertyHandle(DataTablePropertyHandle) .AllowedClass(UDataTable::StaticClass()) .OnShouldFilterAsset(this, &FDataTableCategoryCustomizationLayout::ShouldFilterAsset) ]
76   Объявляет — FSimpleDelegate OnDataTableChangedDelegate = FSimpleDelegate::CreateSP(this, &FDataTableCategoryCustomizationLayout::OnDataTableChanged);
77   Вызывает DataTablePropertyHandle->SetOnPropertyValueChanged(OnDataTableChangedDelegate)
80   Объявляет — TSharedPtr<FString> InitialColumnValue = InitColumnWidgetContent();
83   Операция — StructBuilder.AddCustomRow(LOCTEXT("DataTable_ColumnName", "Column Name")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DataTable_ColumnName", "Column Name")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() [ SAssignNew(ColumnNameComboBox, SComboBox<TSharedPtr<FString> >) .OptionsSource(&ColumnNames) .OnGenerateWidget(this, &FDataTableCategoryCustomizationLayout::HandleColumnNameComboBoxGenarateWidget) .OnSelectionChanged(this, &FDataTableCategoryCustomizationLayout::OnColumnSelectionChanged) .InitiallySelectedItem(InitialColumnValue) [ SNew(STextBlock) .Text(this, &FDataTableCategoryCustomizationLayout::GetColumnNameComboBoxContentText) ] ]
104   Объявляет — TSharedPtr<FString> InitialRowValue = InitRowWidgetContent();
107   Операция — StructBuilder.AddCustomRow(LOCTEXT("DataTable_RowContains", "Row Contains")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DataTable_RowContains", "Row Contains")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() [ SAssignNew(RowContentsComboBox, SComboBox<TSharedPtr<FString> >) .OptionsSource(&RowContents) .OnGenerateWidget(this, &FDataTableCategoryCustomizationLayout::HandleRowContentsComboBoxGenarateWidget) .OnSelectionChanged(this, &FDataTableCategoryCustomizationLayout::OnRowSelectionChanged) .InitiallySelectedItem(InitialRowValue) [ SNew(STextBlock) .Text(this, &FDataTableCategoryCustomizationLayout::GetRowContentsComboBoxContentText) ] ]
```

<a id="sym-1027110"></a>

## FDataTableCategoryCustomizationLayout::InitRowWidgetContent

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 131 · function

```
TSharedPtr<FString> FDataTableCategoryCustomizationLayout::InitRowWidgetContent()
```

AST · строки 131–191

```
133 Объявляет — TSharedPtr<FString> InitialValue = MakeShareable(new FString(LOCTEXT("DataTable_None", "None").ToString()));
135 Объявляет — FName RowContains;
136 Объявляет — const FPropertyAccess::Result RowResult = RowContentsPropertyHandle->GetValue(RowContains);
137 Вызывает RowContents.Empty()
140 Объявляет — UDataTable* DataTable = NULL;
141 Вызывает DataTablePropertyHandle->GetValue((UObject*&)DataTable)
143 Объявляет — FName ColumnName = NAME_None;
144 Вызывает ColumnNamePropertyHandle->GetValue(ColumnName)
146 Если (DataTable != NULL && ColumnName != NAME_None)
148   Объявляет — TArray<TArray<FString> > RowData = DataTable->GetTableData();
149   Если (RowData.Num() > 0)
151     Объявляет — TArray<FString>& ColumnTitles = RowData[0];
154     Объявляет — int Column;
155     Цикл — for (Column = 0; Column < ColumnTitles.Num(); ++Column)
157       Если (ColumnName.ToString() == ColumnTitles[Column])
159         Выходит из ближайшего цикла или switch — break;
163     Объявляет — TSet<FString> Strings;
166     Цикл — for (int Row = 1; Row < RowData.Num(); ++Row)
168       Объявляет — TSharedRef<FString> RowContentsItem = MakeShareable(new FString(RowData[Row][Column]));
169       Если (!Strings.Contains(*RowContentsItem))
171         Вызывает RowContents.Add(RowContentsItem)
172         Вызывает Strings.Add(*RowContentsItem)
175       Если (RowData[Row][Column] == RowContains.ToString())
177         Записывает в InitialValue значение RowContentsItem
184 Если (RowResult != FPropertyAccess::MultipleValues)
186   Объявляет — FName NewValue = FName(**InitialValue);
187   Вызывает RowContentsPropertyHandle->SetValue(NewValue)
190 Возвращает InitialValue
```

<a id="sym-1027111"></a>

## FDataTableCategoryCustomizationLayout::InitColumnWidgetContent

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 194 · function

```
TSharedPtr<FString> FDataTableCategoryCustomizationLayout::InitColumnWidgetContent()
```

AST · строки 194–236

```
196 Объявляет — TSharedPtr<FString> InitialValue = MakeShareable(new FString(LOCTEXT("DataTable_None", "None").ToString()));
198 Объявляет — FName ColumnName;
199 Объявляет — const FPropertyAccess::Result ColumnResult = ColumnNamePropertyHandle->GetValue(ColumnName);
200 Вызывает ColumnNames.Empty()
203 Объявляет — UDataTable* DataTable = NULL;
204 Вызывает DataTablePropertyHandle->GetValue((UObject*&)DataTable)
206 Если (DataTable != NULL)
208   Объявляет — TArray<TArray<FString> > RowData = DataTable->GetTableData();
209   Если (RowData.Num() > 0)
211     Объявляет — TArray<FString>& ColumnTitles = RowData[0];
213     Цикл — for (int Column = 0; Column < ColumnTitles.Num(); ++Column)
216       Объявляет — TSharedRef<FString> ColumnNameItem = MakeShareable(new FString(ColumnTitles[Column]));
217       Вызывает ColumnNames.Add(ColumnNameItem)
220       Если (ColumnTitles[Column] == ColumnName.ToString())
222         Записывает в InitialValue значение ColumnNameItem
229 Если (ColumnResult != FPropertyAccess::MultipleValues)
231   Объявляет — FName NewValue = FName(**InitialValue);
232   Вызывает ColumnNamePropertyHandle->SetValue(NewValue)
235 Возвращает InitialValue
```

<a id="sym-1027112"></a>

## FDataTableCategoryCustomizationLayout::HandleColumnNameComboBoxGenarateWidget

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 239 · function

```
TSharedRef<SWidget> FDataTableCategoryCustomizationLayout::HandleColumnNameComboBoxGenarateWidget(TSharedPtr<FString> Item)
```

AST · строки 239–243

```
241 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
```

<a id="sym-1027113"></a>

## FDataTableCategoryCustomizationLayout::HandleRowContentsComboBoxGenarateWidget

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 246 · function

```
TSharedRef<SWidget> FDataTableCategoryCustomizationLayout::HandleRowContentsComboBoxGenarateWidget(TSharedPtr<FString> Item)
```

AST · строки 246–250

```
248 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
```

<a id="sym-1027114"></a>

## FDataTableCategoryCustomizationLayout::GetColumnNameComboBoxContentText

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 253 · function

```
FText FDataTableCategoryCustomizationLayout::GetColumnNameComboBoxContentText() const
```

AST · строки 253–270

```
255 Объявляет — FString ColumnNameValue;
256 Объявляет — const FPropertyAccess::Result ColumnResult = ColumnNamePropertyHandle->GetValue(ColumnNameValue);
257 Если (ColumnResult != FPropertyAccess::MultipleValues)
259   Объявляет — TSharedPtr<FString> SelectedColumnName = ColumnNameComboBox->GetSelectedItem();
260   Если (SelectedColumnName.IsValid())
262     Возвращает FText::FromString(*SelectedColumnName)
264   Иначе
266     Возвращает LOCTEXT("DataTable_None", "None")
269 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-1027115"></a>

## FDataTableCategoryCustomizationLayout::GetRowContentsComboBoxContentText

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 273 · function

```
FText FDataTableCategoryCustomizationLayout::GetRowContentsComboBoxContentText() const
```

AST · строки 273–290

```
275 Объявляет — FString RowContainsValue;
276 Объявляет — const FPropertyAccess::Result RowResult = RowContentsPropertyHandle->GetValue(RowContainsValue);
277 Если (RowResult != FPropertyAccess::MultipleValues)
279   Объявляет — TSharedPtr<FString> SelectedRowContents = RowContentsComboBox->GetSelectedItem();
280   Если (SelectedRowContents.IsValid())
282     Возвращает FText::FromString(*SelectedRowContents)
284   Иначе
286     Возвращает LOCTEXT("DataTable_None", "None")
289 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-1027116"></a>

## FDataTableCategoryCustomizationLayout::OnDataTableChanged

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 293 · function

```
void FDataTableCategoryCustomizationLayout::OnDataTableChanged()
```

AST · строки 293–302

```
295 Объявляет — TSharedPtr<FString> InitialColumnValue = InitColumnWidgetContent();
296 Вызывает ColumnNameComboBox->SetSelectedItem(InitialColumnValue)
297 Вызывает ColumnNameComboBox->RefreshOptions()
299 Объявляет — TSharedPtr<FString> InitialRowValue = InitRowWidgetContent();
300 Вызывает RowContentsComboBox->SetSelectedItem(InitialRowValue)
301 Вызывает RowContentsComboBox->RefreshOptions()
```

<a id="sym-1027117"></a>

## FDataTableCategoryCustomizationLayout::OnColumnSelectionChanged

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 305 · function

```
void FDataTableCategoryCustomizationLayout::OnColumnSelectionChanged(TSharedPtr<FString> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 305–316

```
307 Если (SelectedItem.IsValid())
309   Объявляет — FName NewValue = FName(**SelectedItem);
310   Вызывает ColumnNamePropertyHandle->SetValue(NewValue)
313 Объявляет — TSharedPtr<FString> InitialRowValue = InitRowWidgetContent();
314 Вызывает RowContentsComboBox->SetSelectedItem(InitialRowValue)
315 Вызывает RowContentsComboBox->RefreshOptions()
```

<a id="sym-1027118"></a>

## FDataTableCategoryCustomizationLayout::OnRowSelectionChanged

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 319 · function

```
void FDataTableCategoryCustomizationLayout::OnRowSelectionChanged(TSharedPtr<FString> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 319–326

```
321 Если (SelectedItem.IsValid())
323   Объявляет — FName NewValue = FName(**SelectedItem);
324   Вызывает RowContentsPropertyHandle->SetValue(NewValue)
```

<a id="sym-1027119"></a>

## FDataTableCategoryCustomizationLayout::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/DataTableCategoryCustomization.h, строка 329 · function

```
bool FDataTableCategoryCustomizationLayout::ShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 329–352

```
331 Если (!RowTypeFilter.IsNone())
333   Объявляет — static const FName RowStructureTagName("RowStructure");
334   Объявляет — FString RowStructure;
335   Если (AssetData.GetTagValue<FString>(RowStructureTagName, RowStructure))
337     Если (RowStructure == RowTypeFilter.ToString())
339       Возвращает false
343     Объявляет — UScriptStruct* RowStruct = UClass::TryFindTypeSlow<UScriptStruct>(RowStructure);
344     Если (RowStruct && RowFilterStruct && RowStruct->IsChildOf(RowFilterStruct))
346       Возвращает false
349   Возвращает true
351 Возвращает false
```

<a id="sym-1027120"></a>

## FDataTableCustomizationLayout::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 35 · function

```
void FDataTableCustomizationLayout::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 35–57

```
37 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
39 Если (StructPropertyHandle->HasMetaData(TEXT("RowType")))
41   Объявляет — const FString& RowType = StructPropertyHandle->GetMetaData(TEXT("RowType"));
42   Записывает в RowTypeFilter значение FName(*RowType)
43   Записывает в RowFilterStruct значение UClass::TryFindTypeSlow<UScriptStruct>(RowType)
46 Если (StructPropertyHandle->HasMetaData(TEXT("RowPreviewProperty")))
48   Записывает в RowPreviewPropertyName значение FName(*StructPropertyHandle->GetMetaData(TEXT("RowPreviewProperty")))
50 Иначе
52   Записывает в RowPreviewPropertyName значение NAME_None
55 Объявляет — FSimpleDelegate OnDataTableChangedDelegate = FSimpleDelegate::CreateSP(this, &FDataTableCustomizationLayout::OnDataTableChanged);
56 Вызывает StructPropertyHandle->SetOnPropertyValueChanged(OnDataTableChangedDelegate)
```

<a id="sym-1027121"></a>

## FDataTableCustomizationLayout::GetPreviewText

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 59 · function

```
FText FDataTableCustomizationLayout::GetPreviewText() const
```

AST · строки 59–86

```
61 Объявляет — UDataTable *CurrentDataTable = nullptr;
62 Объявляет — FName CurrentRowName;
63 Если (!RowPreviewPropertyName.IsNone() && GetCurrentValue(CurrentDataTable, CurrentRowName) && CurrentDataTable)
65   Объявляет — FProperty* DataTableRowProperty = PropertyAccessUtil::FindPropertyByName(RowPreviewPropertyName, CurrentDataTable->GetRowStruct());
66   Объявляет — uint8* DataTableRow = CurrentDataTable->FindRowUnchecked(CurrentRowName);
68   Если (DataTableRowProperty && DataTableRow)
70     Объявляет — uint8* RowData = DataTableRowProperty->ContainerPtrToValuePtr<uint8>(DataTableRow, 0);
72     Объявляет — FString PreviewValue;
73     Вызывает DataTableRowProperty->ExportText_Direct( PreviewValue, RowData, RowData, nullptr, PPF_PropertyWindow | PPF_Delimited | PPF_SimpleObjectText )
81     Возвращает FText::FromString(FString::Printf(TEXT("%s = %s"), *RowPreviewPropertyName.ToString(), *PreviewValue))
85 Возвращает FText::GetEmpty()
```

<a id="sym-1027122"></a>

## FDataTableCustomizationLayout::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 88 · function

```
void FDataTableCustomizationLayout::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 88–160

```
91 Записывает в DataTablePropertyHandle значение InStructPropertyHandle->GetChildHandle("DataTable")
92 Записывает в RowNamePropertyHandle значение InStructPropertyHandle->GetChildHandle("RowName")
93 Объявляет — const FName PropertyName = InStructPropertyHandle->GetProperty()->GetFName();
95 Если (DataTablePropertyHandle->IsValidHandle() && RowNamePropertyHandle->IsValidHandle())
98   Объявляет — FSimpleDelegate OnDataTableChangedDelegate = FSimpleDelegate::CreateSP(this, &FDataTableCustomizationLayout::OnDataTableChanged);
99   Вызывает DataTablePropertyHandle->SetOnPropertyValueChanged(OnDataTableChangedDelegate)
101   Объявляет — FPropertyComboBoxArgs ComboArgs(RowNamePropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this, &FDataTableCustomizationLayout::OnGetRowStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &FDataTableCustomizationLayout::OnGetRowValueString));
104   Записывает в ComboArgs.ShowSearchForItemCount значение 1
106   Объявляет — FUIAction CopyAction;
107   Объявляет — FUIAction PasteAction;
108   Вызывает InStructPropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
110   Объявляет — FDetailWidgetRow& InlineRow = StructBuilder.AddCustomRow(LOCTEXT("DataTableRowHandle", "Data Table Row Handle")) .CopyAction(CopyAction) .PasteAction(PasteAction) .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(800.f) [ SNew(SWrapBox) .UseAllottedSize(true) .Orientation(Orient_Horizontal) .HAlign(HAlign_Fill) + SWrapBox::Slot() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(DataTablePropertyHandle) .AllowedClass(UDataTable::StaticClass()) .OnShouldFilterAsset(this, &FDataTableCustomizationLayout::ShouldFilterAsset) ] + SWrapBox::Slot() [ PropertyCustomizationHelpers::MakePropertyComboBox(ComboArgs) ] + SWrapBox::Slot() .Padding(8, 0) [ SNew(STextBlock) .Visibility_Lambda([this]() { return RowPreviewPropertyName.IsNone() ? EVisibility::Hidden : EVisibility::Visible; }) .Text(this, &FDataTableCustomizationLayout::GetPreviewText) ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::CreateLambda([InStructPropertyHandle]() -> bool { return InStructPropertyHandle->IsValidHandle() && InStructPropertyHandle->DiffersFromDefault(); }), FSimpleDelegate::CreateLambda([InStructPropertyHandle]() { if (InStructPropertyHandle->IsValidHandle()) { InStructPropertyHandle->ResetToDefault(); } }) ) );
158   Вызывает FDataTableEditorUtils::AddSearchForReferencesContextMenu(InlineRow, FExecuteAction::CreateSP(this, &FDataTableCustomizationLayout::OnSearchForReferences))
```

<a id="sym-1027123"></a>

## FDataTableCustomizationLayout::CustomizeChildren::__anone427c0ff0102

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 139 · function

```
FDataTableCustomizationLayout::CustomizeChildren::__anone427c0ff0102()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает RowPreviewPropertyName.IsNone() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1027124"></a>

## FDataTableCustomizationLayout::CustomizeChildren::__anone427c0ff0202

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 145 · function

```
bool FDataTableCustomizationLayout::CustomizeChildren::__anone427c0ff0202()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [InStructPropertyHandle]
146 Возвращает InStructPropertyHandle->IsValidHandle() && InStructPropertyHandle->DiffersFromDefault()
```

<a id="sym-1027125"></a>

## FDataTableCustomizationLayout::CustomizeChildren::__anone427c0ff0302

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 149 · function

```
FDataTableCustomizationLayout::CustomizeChildren::__anone427c0ff0302()
```

Лямбда AST · строки 149–154

```
148 Захват лямбды — [InStructPropertyHandle]
150 Если (InStructPropertyHandle->IsValidHandle())
152   Вызывает InStructPropertyHandle->ResetToDefault()
```

<a id="sym-1027126"></a>

## FDataTableCustomizationLayout::GetCurrentValue

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 162 · function

```
bool FDataTableCustomizationLayout::GetCurrentValue(UDataTable * & OutDataTable,FName & OutName) const
```

AST · строки 162–179

```
164 Если (RowNamePropertyHandle.IsValid() && RowNamePropertyHandle->IsValidHandle() && DataTablePropertyHandle.IsValid() && DataTablePropertyHandle->IsValidHandle())
167   Объявляет — UObject* SourceDataTable = nullptr;
168   Если (DataTablePropertyHandle->GetValue(SourceDataTable) == FPropertyAccess::Success)
170     Записывает в OutDataTable значение Cast<UDataTable>(SourceDataTable)
172     Если (RowNamePropertyHandle->GetValue(OutName) == FPropertyAccess::Success)
174       Возвращает true
178 Возвращает false
```

<a id="sym-1027127"></a>

## FDataTableCustomizationLayout::OnSearchForReferences

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 181 · function

```
void FDataTableCustomizationLayout::OnSearchForReferences()
```

AST · строки 181–193

```
183 Объявляет — UDataTable* DataTable;
184 Объявляет — FName RowName;
186 Если (GetCurrentValue(DataTable, RowName) && DataTable)
188   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
189   Вызывает AssetIdentifiers.Add(FAssetIdentifier(DataTable, RowName))
191   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-1027128"></a>

## FDataTableCustomizationLayout::OnGetRowValueString

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 195 · function

```
FString FDataTableCustomizationLayout::OnGetRowValueString() const
```

AST · строки 195–220

```
197 Если (!RowNamePropertyHandle.IsValid() || !RowNamePropertyHandle->IsValidHandle())
199   Возвращает FString()
202 Объявляет — FName RowNameValue;
203 Объявляет — const FPropertyAccess::Result RowResult = RowNamePropertyHandle->GetValue(RowNameValue);
204 Если (RowResult == FPropertyAccess::Success)
206   Если (RowNameValue.IsNone())
208     Возвращает LOCTEXT("DataTable_None", "None").ToString()
210   Возвращает RowNameValue.ToString()
212 Иначе
212   Если (RowResult == FPropertyAccess::Fail)
214     Возвращает LOCTEXT("DataTable_None", "None").ToString()
216   Иначе
218     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
```

<a id="sym-1027129"></a>

## FDataTableCustomizationLayout::OnGetRowStrings

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 222 · function

```
void FDataTableCustomizationLayout::OnGetRowStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 222–247

```
224 Объявляет — UDataTable* DataTable = nullptr;
225 Объявляет — FName IgnoredRowName;
228 Вызывает GetCurrentValue(DataTable, IgnoredRowName)
230 Объявляет — TArray<FName> AllRowNames;
231 Если (DataTable != nullptr)
233   Цикл — for (TMap<FName, uint8*>::TConstIterator Iterator(DataTable->GetRowMap()); Iterator; ++Iterator)
235     Вызывает AllRowNames.Add(Iterator.Key())
239   Вызывает AllRowNames.Sort(FNameLexicalLess())
242 Перебор — for (const FName& RowName : AllRowNames)
244   Вызывает OutStrings.Add(MakeShared<FString>(RowName.ToString()))
245   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-1027130"></a>

## FDataTableCustomizationLayout::OnDataTableChanged

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 249 · function

```
void FDataTableCustomizationLayout::OnDataTableChanged()
```

AST · строки 249–262

```
251 Объявляет — UDataTable* CurrentTable;
252 Объявляет — FName OldName;
255 Если (GetCurrentValue(CurrentTable, OldName))
257   Если (!CurrentTable || !CurrentTable->FindRowUnchecked(OldName))
259     Вызывает RowNamePropertyHandle->SetValue(FName())
```

<a id="sym-1027131"></a>

## FDataTableCustomizationLayout::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/DataTableCustomization.cpp, строка 264 · function

```
bool FDataTableCustomizationLayout::ShouldFilterAsset(const struct FAssetData & AssetData)
```

AST · строки 264–287

```
266 Если (!RowTypeFilter.IsNone())
268   Объявляет — static const FName RowStructureTagName("RowStructure");
269   Объявляет — FString RowStructure;
270   Если (AssetData.GetTagValue<FString>(RowStructureTagName, RowStructure))
272     Если (RowStructure == RowTypeFilter.ToString())
274       Возвращает false
278     Объявляет — UScriptStruct* RowStruct = UClass::TryFindTypeSlow<UScriptStruct>(RowStructure);
279     Если (RowStruct && RowFilterStruct && RowStruct->IsChildOf(RowFilterStruct))
281       Возвращает false
284   Возвращает true
286 Возвращает false
```

<a id="sym-1027132"></a>

## FDataTableCustomizationLayout::MakeInstance

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 23 · function

```
TSharedRef<IPropertyTypeCustomization> FDataTableCustomizationLayout::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FDataTableCustomizationLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable( new FDataTableCustomizationLayout )
```

<a id="sym-1027133"></a>

## FDataTableCustomizationLayout::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 29 · prototype

```
void FDataTableCustomizationLayout::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027120)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027134"></a>

## FDataTableCustomizationLayout::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 31 · prototype

```
void FDataTableCustomizationLayout::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027122)

<a id="sym-1027135"></a>

## FDataTableCustomizationLayout::GetCurrentValue

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 35 · prototype

```
bool FDataTableCustomizationLayout::GetCurrentValue(UDataTable * & OutDataTable,FName & OutName) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027126)

Комментарий исходника

```
Reads current value of handles
```

<a id="sym-1027136"></a>

## FDataTableCustomizationLayout::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 38 · prototype

```
bool FDataTableCustomizationLayout::ShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027131)

Комментарий исходника

```
Returns true if we should hide asset due to wrong type
```

<a id="sym-1027137"></a>

## FDataTableCustomizationLayout::OnDataTableChanged

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 41 · prototype

```
void FDataTableCustomizationLayout::OnDataTableChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027130)

Комментарий исходника

```
Delegate to refresh the drop down when the datatable changes
```

<a id="sym-1027138"></a>

## FDataTableCustomizationLayout::OnSearchForReferences

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 44 · prototype

```
void FDataTableCustomizationLayout::OnSearchForReferences()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027127)

Комментарий исходника

```
Open reference viewer
```

<a id="sym-1027139"></a>

## FDataTableCustomizationLayout::OnGetRowStrings

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 47 · prototype

```
void FDataTableCustomizationLayout::OnGetRowStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027129)

Комментарий исходника

```
Get list of all rows
```

<a id="sym-1027140"></a>

## FDataTableCustomizationLayout::OnGetRowValueString

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 50 · prototype

```
FString FDataTableCustomizationLayout::OnGetRowValueString() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027128)

Комментарий исходника

```
Gets currently selected row display string
```

<a id="sym-1027141"></a>

## FDataTableCustomizationLayout::GetPreviewText

Source/Editor/DetailCustomizations/Private/DataTableCustomization.h, строка 53 · prototype

```
FText FDataTableCustomizationLayout::GetPreviewText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027121)

Комментарий исходника

```
Enables previewing of a selected row value *
```

<a id="sym-1027142"></a>

## FDateTimeStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 31 · function

```
void FDateTimeStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-1027143"></a>

## FDateTimeStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 37 · function

```
void FDateTimeStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 37–63

```
39 Записывает в PropertyHandle значение StructPropertyHandle
41 Объявляет — const FText DateTimeTooltipText = LOCTEXT("Tooltip", "A date-time string in the following format: YYYY.MM.DD-hh.mm.ss +hhmm \n\nThe time can be entered as UTC (timezone-agnostic) or with a timezone specific UTC offset (+hhmm). The value is displayed here with the local timezone's UTC offset.");
43 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SEditableTextBox) .ClearKeyboardFocusOnCommit(false) .IsEnabled(StructPropertyHandle, &IPropertyHandle::IsEditable) .ForegroundColor(this, &FDateTimeStructCustomization::HandleTextBoxForegroundColor) .OnTextChanged(this, &FDateTimeStructCustomization::HandleTextBoxTextChanged) .OnTextCommitted(this, &FDateTimeStructCustomization::HandleTextBoxTextCommited) .ToolTipText(DateTimeTooltipText) .SelectAllTextOnCommit(true) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(this, &FDateTimeStructCustomization::HandleTextBoxText) ]
```

<a id="sym-1027144"></a>

## FDateTimeStructCustomization::FDateTimeStructCustomization

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 65 · function

```
FDateTimeStructCustomization::FDateTimeStructCustomization()
```

AST · строки 65–68

```
66 Инициализирует — : InputValid(true)
67 Пустое тело функции.
```

<a id="sym-1027145"></a>

## FDateTimeStructCustomization::HandleTextBoxForegroundColor

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 75 · function

```
FSlateColor FDateTimeStructCustomization::HandleTextBoxForegroundColor() const
```

AST · строки 75–86

```
77 Если (InputValid)
79   Объявляет — static const FName DefaultForeground("Colors.Foreground");
80   Возвращает FAppStyle::Get().GetSlateColor(DefaultForeground)
83 Объявляет — static const FName Red("Colors.AccentRed");
85 Возвращает FAppStyle::Get().GetSlateColor(Red)
```

<a id="sym-1027146"></a>

## FDateTimeStructCustomization::HandleTextBoxText

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 89 · function

```
FText FDateTimeStructCustomization::HandleTextBoxText() const
```

AST · строки 89–106

```
91 Объявляет — TArray<void*> RawData;
92 Вызывает PropertyHandle->AccessRawData(RawData)
94 Если (RawData.Num() != 1)
96   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
99 Объявляет — auto DateTimePtr = static_cast<FDateTime*>(RawData[0]);
100 Если (!DateTimePtr)
102   Возвращает FText::GetEmpty()
105 Возвращает FText::FromString(ToDateTimeZoneString(*DateTimePtr))
```

<a id="sym-1027147"></a>

## FDateTimeStructCustomization::HandleTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 109 · function

```
void FDateTimeStructCustomization::HandleTextBoxTextChanged(const FText & NewText)
```

AST · строки 109–113

```
111 Объявляет — FDateTime DateTime;
112 Записывает в InputValid значение ParseDateTimeZone(NewText.ToString(), DateTime)
```

<a id="sym-1027148"></a>

## FDateTimeStructCustomization::HandleTextBoxTextCommited

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 116 · function

```
void FDateTimeStructCustomization::HandleTextBoxTextCommited(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 116–134

```
118 Объявляет — FDateTime ParsedDateTime;
120 Записывает в InputValid значение ParseDateTimeZone(NewText.ToString(), ParsedDateTime)
121 Если (InputValid && PropertyHandle.IsValid())
123   Объявляет — TArray<void*> RawData;
124   Вызывает PropertyHandle->AccessRawData(RawData)
126   Вызывает PropertyHandle->NotifyPreChange()
127   Перебор — for (auto RawDataInstance : RawData)
129     Записывает в *(FDateTime*)RawDataInstance значение ParsedDateTime
131   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
132   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1027149"></a>

## FDateTimeStructCustomization::GetLocalTimezone

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 137 · function

```
int32 FDateTimeStructCustomization::GetLocalTimezone()
```

AST · строки 137–146

```
139 Объявляет — const UInternationalizationSettingsModel* const InternationalizationSettingsModel = GetDefault<UInternationalizationSettingsModel>();
140 Если (!InternationalizationSettingsModel)
142   Возвращает TIMEZONE_UTC
145 Возвращает InternationalizationSettingsModel->GetTimezoneValue()
```

<a id="sym-1027150"></a>

## FDateTimeStructCustomization::ParseDateTimeZone

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 149 · function

```
bool FDateTimeStructCustomization::ParseDateTimeZone(const FString & DateTimeZoneString,FDateTime & OutDateTime)
```

AST · строки 149–202

```
151 Объявляет — static FString Delimiter = FString(TEXT(" "));
154 Объявляет — FString DateString;
155 Объявляет — FString TimezoneString;
156 Если (!DateTimeZoneString.Split(Delimiter, &DateString, &TimezoneString, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
158   Записывает в DateString значение DateTimeZoneString
162 Вызывает DateString.TrimStartAndEndInline()
163 Вызывает TimezoneString.TrimStartAndEndInline()
166 Объявляет — FDateTime LocalizedDate;
167 Если (DateString.IsEmpty() || !FDateTime::Parse(DateString, LocalizedDate))
169   Возвращает false
173 Если (TimezoneString.IsEmpty())
176   Записывает в OutDateTime значение ConvertTime(LocalizedDate, GetLocalTimezone(), TIMEZONE_UTC)
177   Возвращает true
181 Если (!TimezoneString.IsNumeric())
183   Возвращает false
187 Объявляет — int32 Timezone = FCString::Atoi(*TimezoneString);
188 Записывает в Timezone значение ConvertShortTimezone(Timezone)
191 Объявляет — const int32 TimezoneHour = Timezone / 100;
192 Объявляет — const bool bHasValidMinuteOffset = ((FMath::Abs(Timezone) % 100) % 15 == 0);
193 Объявляет — const bool bIsTimezoneHourValid = (TimezoneHour >= -12 && TimezoneHour <= 14);
194 Если (bHasValidMinuteOffset && bIsTimezoneHourValid)
196   Записывает в OutDateTime значение ConvertTime(LocalizedDate, Timezone, TIMEZONE_UTC)
197   Возвращает true
201 Возвращает false
```

<a id="sym-1027151"></a>

## FDateTimeStructCustomization::ConvertTime

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 205 · function

```
FDateTime FDateTimeStructCustomization::ConvertTime(const FDateTime & InDate,int32 InTimezone,int32 OutTimezone)
```

AST · строки 205–228

```
207 Если (InTimezone == OutTimezone)
209   Возвращает InDate
214 Записывает в InTimezone значение ConvertShortTimezone(InTimezone)
215 Записывает в OutTimezone значение ConvertShortTimezone(OutTimezone)
218 Объявляет — const int32 InTimezoneMinutes = (FMath::Abs(InTimezone) % 100);
219 Объявляет — const int32 OutTimezoneMinutes = (FMath::Abs(OutTimezone) % 100);
222 Объявляет — const int32 MinutesDifference = OutTimezoneMinutes - InTimezoneMinutes;
225 Объявляет — const int32 HoursDifference = (OutTimezone / 100) - (InTimezone / 100);
227 Возвращает FDateTime(InDate + FTimespan(HoursDifference, MinutesDifference, 0))
```

<a id="sym-1027152"></a>

## FDateTimeStructCustomization::ToDateTimeZoneString

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 231 · function

```
FString FDateTimeStructCustomization::ToDateTimeZoneString(const FDateTime & UTCDate)
```

AST · строки 231–237

```
233 Объявляет — const int32 DisplayTimezone = GetLocalTimezone();
234 Объявляет — const FDateTime LocalTime = ConvertTime(UTCDate, TIMEZONE_UTC, DisplayTimezone);
235 Возвращает FString::Printf(TEXT("%s %s%0.4d"), *LocalTime.ToString(), (DisplayTimezone >= 0 ? TEXT("+") : TEXT("")), DisplayTimezone)
```

<a id="sym-1027153"></a>

## FDateTimeStructCustomization::ConvertShortTimezone

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.cpp, строка 240 · function

```
int32 FDateTimeStructCustomization::ConvertShortTimezone(int32 ShortTimezone)
```

AST · строки 240–251

```
244 Если (ShortTimezone >= -12 && ShortTimezone <= 14)
246   Возвращает ShortTimezone * 100
250 Возвращает ShortTimezone
```

<a id="sym-1027154"></a>

## FDateTimeStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FDateTimeStructCustomization::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShareable(new FDateTimeStructCustomization())
```

<a id="sym-1027155"></a>

## FDateTimeStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 39 · prototype

```
void FDateTimeStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027142)

<a id="sym-1027156"></a>

## FDateTimeStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 40 · prototype

```
void FDateTimeStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027143)

<a id="sym-1027157"></a>

## FDateTimeStructCustomization::FDateTimeStructCustomization

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 43 · prototype

```
FDateTimeStructCustomization::FDateTimeStructCustomization()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027144)

<a id="sym-1027158"></a>

## FDateTimeStructCustomization::HandleTextBoxForegroundColor

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 48 · prototype

```
FSlateColor FDateTimeStructCustomization::HandleTextBoxForegroundColor() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027145)

Комментарий исходника

```
Handles getting the text color of the editable text box.
```

<a id="sym-1027159"></a>

## FDateTimeStructCustomization::HandleTextBoxText

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 51 · prototype

```
FText FDateTimeStructCustomization::HandleTextBoxText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027146)

Комментарий исходника

```
Handles getting the text to be displayed in the editable text box.
```

<a id="sym-1027160"></a>

## FDateTimeStructCustomization::HandleTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 54 · prototype

```
void FDateTimeStructCustomization::HandleTextBoxTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027147)

Комментарий исходника

```
Handles changing the value in the editable text box.
```

<a id="sym-1027161"></a>

## FDateTimeStructCustomization::HandleTextBoxTextCommited

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 57 · prototype

```
void FDateTimeStructCustomization::HandleTextBoxTextCommited(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027148)

Комментарий исходника

```
Handles committing the text in the editable text box.
```

<a id="sym-1027162"></a>

## FDateTimeStructCustomization::GetLocalTimezone

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 64 · prototype

```
int32 FDateTimeStructCustomization::GetLocalTimezone()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027149)

Комментарий исходника

```
Get our local timezone based on user settings
```

<a id="sym-1027163"></a>

## FDateTimeStructCustomization::ParseDateTimeZone

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 67 · prototype

```
bool FDateTimeStructCustomization::ParseDateTimeZone(const FString & DateTimeZoneString,FDateTime & OutDateTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027150)

Комментарий исходника

```
Parse a DateTime string for timezone information and then convert that time into UTC
```

<a id="sym-1027164"></a>

## FDateTimeStructCustomization::ConvertTime

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 70 · prototype

```
FDateTime FDateTimeStructCustomization::ConvertTime(const FDateTime & InDate,int32 InTimezone,int32 OutTimezone)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027151)

Комментарий исходника

```
Convert a time to another timezone
```

<a id="sym-1027165"></a>

## FDateTimeStructCustomization::ToDateTimeZoneString

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 73 · prototype

```
FString FDateTimeStructCustomization::ToDateTimeZoneString(const FDateTime & UTCDate)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027152)

Комментарий исходника

```
Convert a Date to a string with the users preferred local timezone
```

<a id="sym-1027166"></a>

## FDateTimeStructCustomization::ConvertShortTimezone

Source/Editor/DetailCustomizations/Private/DateTimeStructCustomization.h, строка 76 · prototype

```
int32 FDateTimeStructCustomization::ConvertShortTimezone(int32 ShortTimezone)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027153)

Комментарий исходника

```
Convert a short timezone to a longer timezone
```

<a id="sym-1027167"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FDebugCameraControllerSettingsViewModeIndexCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FDebugCameraControllerSettingsViewModeIndexCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable( new FDebugCameraControllerSettingsViewModeIndexCustomization)
```

<a id="sym-1027168"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::FDebugCameraControllerSettingsViewModeIndexCustomization

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.cpp, строка 21 · function

```
FDebugCameraControllerSettingsViewModeIndexCustomization::FDebugCameraControllerSettingsViewModeIndexCustomization()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1027169"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.cpp, строка 25 · function

```
void FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–74

```
27 Объявляет — uint32 NumChildren;
28 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
29 Объявляет — TSharedPtr<IPropertyHandle> ViewModeIndexHandle;
31 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
33   Объявляет — const TSharedRef< IPropertyHandle > ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
35   Если (ChildHandle->GetProperty()->GetName() == TEXT("ViewModeIndex"))
37     Записывает в ViewModeIndexHandle значение ChildHandle
41 Вызывает check(ViewModeIndexHandle.IsValid())
43 Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(NSLOCTEXT("DebugCycleViewModes", "DebugCycleViewModes", "Cycle view modes for debug camera controller")));
44 Объявляет — const UEnum* const ViewModeIndexEnum = StaticEnum<EViewModeIndex>();
45 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeBuffer))
46 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeNanite))
47 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeLumen))
48 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeMegaLights))
49 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeSubstrate))
50 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeGroom))
51 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeVirtualShadowMap))
52 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_VisualizeGPUSkinCache))
53 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_LWCComplexity))
54 Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_StationaryLightOverlap))
56 Если (!GRHISupportsRayTracing || !GRHISupportsRayTracingShaders)
58   Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_PathTracing))
59   Вызывает EnumRestriction->AddHiddenValue(ViewModeIndexEnum->GetNameStringByValue((uint8)EViewModeIndex::VMI_RayTracingDebug))
62 Вызывает ViewModeIndexHandle->AddRestriction(EnumRestriction.ToSharedRef())
64 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(500) [ ViewModeIndexHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1027170"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.cpp, строка 76 · function

```
void FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1027171"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::FDebugCameraControllerSettingsViewModeIndexCustomization

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.h, строка 14 · prototype

```
FDebugCameraControllerSettingsViewModeIndexCustomization::FDebugCameraControllerSettingsViewModeIndexCustomization()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027168)

<a id="sym-1027172"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDebugCameraControllerSettingsViewModeIndexCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027167)

<a id="sym-1027173"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.h, строка 19 · prototype

```
void FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027169)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1027174"></a>

## FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DebugCameraControllerSettingsCustomization.h, строка 20 · prototype

```
void FDebugCameraControllerSettingsViewModeIndexCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027170)

<a id="sym-1027175"></a>

## FDecalComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FDecalComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FDecalComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable( new FDecalComponentDetails)
```

<a id="sym-1027176"></a>

## FDecalComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.cpp, строка 26 · function

```
void FDecalComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–50

```
28 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
29 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
30 Если (ObjectsBeingCustomized.Num() > 1)
32   Завершает вызов без значения
36 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(TEXT("DecalMaterial"));
37 Операция — DetailBuilder.EditDefaultProperty(PropertyHandle)->CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(PropertyHandle) .AllowedClass(UMaterialInterface::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateStatic(&FDecalComponentDetails::ShouldFilterDecalMaterialAsset)) ]
```

<a id="sym-1027177"></a>

## FDecalComponentDetails::ShouldFilterDecalMaterialAsset

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.cpp, строка 52 · function

```
bool FDecalComponentDetails::ShouldFilterDecalMaterialAsset(FAssetData const & AssetData)
```

AST · строки 52–61

```
54 Если (!CVarDecalFilterMaterialList.GetValueOnAnyThread())
56   Возвращает false
59 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
60 Возвращает !IsDecalMaterialAssetRecursive(AssetData, AssetRegistryModule.Get())
```

<a id="sym-1027178"></a>

## FDecalComponentDetails::IsDecalMaterialAssetRecursive

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.cpp, строка 63 · function

```
bool FDecalComponentDetails::IsDecalMaterialAssetRecursive(FAssetData const & AssetData,IAssetRegistry const & AssetRegistry)
```

AST · строки 63–76

```
65 Объявляет — FString DataStr;
66 Если (AssetData.GetTagValue("Parent", DataStr))
68   Объявляет — FAssetData ParentAsset = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(*DataStr));
69   Возвращает IsDecalMaterialAssetRecursive(ParentAsset, AssetRegistry)
71 Иначе
71   Если (AssetData.GetTagValue("MaterialDomain", DataStr))
73     Возвращает DataStr.Equals(TEXT("MD_DeferredDecal"))
75 Возвращает false
```

<a id="sym-1027179"></a>

## FDecalComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FDecalComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027175)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027180"></a>

## FDecalComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.h, строка 17 · prototype

```
void FDecalComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027176)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027181"></a>

## FDecalComponentDetails::ShouldFilterDecalMaterialAsset

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.h, строка 21 · prototype

```
bool FDecalComponentDetails::ShouldFilterDecalMaterialAsset(FAssetData const & AssetData)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027177)

Комментарий исходника

```
Returns false if asset should appear in filtered list.
```

<a id="sym-1027182"></a>

## FDecalComponentDetails::IsDecalMaterialAssetRecursive

Source/Editor/DetailCustomizations/Private/DecalComponentDetails.h, строка 23 · prototype

```
bool FDecalComponentDetails::IsDecalMaterialAssetRecursive(FAssetData const & AssetData,IAssetRegistry const & AssetRegistry)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027178)

Комментарий исходника

```
Returns true if this asset is a decal material, or child of a decal material.
```

<a id="sym-1027183"></a>

## IMPLEMENT_MODULE

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 175 · prototype

```
IMPLEMENT_MODULE(FDetailCustomizationsModule,DetailCustomizations)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1027184"></a>

## FDetailCustomizationsModule::StartupModule

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 177 · function

```
void FDetailCustomizationsModule::StartupModule()
```

AST · строки 177–192

```
180 Вызывает FModuleManager::Get().LoadModuleChecked<FAdvancedWidgetsModule>("AdvancedWidgets")
182 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
184 Вызывает RegisterPropertyTypeCustomizations()
185 Вызывает RegisterObjectCustomizations()
186 Вызывает RegisterSectionMappings()
188 Объявляет — TSharedPtr<FMotionControllerPinFactory> MotionControllerPinFactory = MakeShareable(new FMotionControllerPinFactory());
189 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(MotionControllerPinFactory)
191 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1027185"></a>

## FDetailCustomizationsModule::ShutdownModule

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 195 · function

```
void FDetailCustomizationsModule::ShutdownModule()
```

AST · строки 195–221

```
197 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
199   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
202   Цикл — for (auto It = RegisteredClassNames.CreateConstIterator(); It; ++It)
204     Если (It->IsValid())
206       Вызывает PropertyModule.UnregisterCustomClassLayout(*It)
211   Цикл — for (auto It = RegisteredPropertyTypes.CreateConstIterator(); It; ++It)
213     Если (It->IsValid())
215       Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(*It)
219   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1027186"></a>

## FDetailCustomizationsModule::RegisterDevelopmentStatusWarningSuppression

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 223 · function

```
void FDetailCustomizationsModule::RegisterDevelopmentStatusWarningSuppression(FName ClassName)
```

Передаёт управление SuppressedDevelopmentStatusWarnings.Add с аргументами ClassName. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает SuppressedDevelopmentStatusWarnings.Add(ClassName)
```

<a id="sym-1027187"></a>

## FDetailCustomizationsModule::UnregisterDevelopmentStatusWarningSuppression

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 228 · function

```
void FDetailCustomizationsModule::UnregisterDevelopmentStatusWarningSuppression(FName ClassName)
```

Передаёт управление SuppressedDevelopmentStatusWarnings.Remove с аргументами ClassName. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает SuppressedDevelopmentStatusWarnings.Remove(ClassName)
```

<a id="sym-1027188"></a>

## FDetailCustomizationsModule::IsDevelopmentStatusWarningSuppressed

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 233 · function

```
bool FDetailCustomizationsModule::IsDevelopmentStatusWarningSuppressed(const UClass * Class) const
```

AST · строки 233–245

```
235 Объявляет — const UClass* ClassCursor = Class;
236 Цикл с условием — while(ClassCursor)
238   Если (SuppressedDevelopmentStatusWarnings.Contains(ClassCursor->GetFName()))
240     Возвращает true
242   Записывает в ClassCursor значение ClassCursor->GetSuperClass()
244 Возвращает false
```

<a id="sym-1027189"></a>

## FDetailCustomizationsModule::RegisterPropertyTypeCustomizations

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 252 · function

```
void FDetailCustomizationsModule::RegisterPropertyTypeCustomizations()
```

AST · строки 252–395

```
254 Вызывает RegisterCustomPropertyTypeLayout("SoftObjectPath", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoftObjectPathCustomization::MakeInstance))
255 Вызывает RegisterCustomPropertyTypeLayout("SoftClassPath", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoftClassPathCustomization::MakeInstance))
256 Вызывает RegisterCustomPropertyTypeLayout("SubScriptStructOf", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSubScriptStructOfCustomization::MakeInstance))
257 Вызывает RegisterCustomPropertyTypeLayout("DataTableRowHandle", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataTableCustomizationLayout::MakeInstance))
258 Вызывает RegisterCustomPropertyTypeLayout("DataTableCategoryHandle", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataTableCategoryCustomizationLayout::MakeInstance))
259 Вызывает RegisterCustomPropertyTypeLayout("CurveTableRowHandle", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCurveTableCustomizationLayout::MakeInstance))
260 Вызывает RegisterCustomPropertyTypeLayout("LinearColorRamp", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLinearColorRampCustomization::MakeInstance))
261 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector, &FVectorStructCustomization::MakeInstance)
262 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector3f, &FVectorStructCustomization::MakeInstance)
263 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector3d, &FVectorStructCustomization::MakeInstance)
264 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_IntVector, &FVectorStructCustomization::MakeInstance)
265 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int32Vector, &FVectorStructCustomization::MakeInstance)
266 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int64Vector, &FVectorStructCustomization::MakeInstance)
267 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_UintVector, &FVectorStructCustomization::MakeInstance)
268 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint32Vector, &FVectorStructCustomization::MakeInstance)
269 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint64Vector, &FVectorStructCustomization::MakeInstance)
270 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector4, &FVector4StructCustomization::MakeInstance)
271 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector4f, &FVector4StructCustomization::MakeInstance)
272 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector4d, &FVector4StructCustomization::MakeInstance)
273 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector2D, &FMathStructCustomization::MakeInstance)
274 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector2f, &FMathStructCustomization::MakeInstance)
275 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Vector2d, &FMathStructCustomization::MakeInstance)
276 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_IntPoint, &FMathStructCustomization::MakeInstance)
277 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int32Point, &FMathStructCustomization::MakeInstance)
278 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int64Point, &FMathStructCustomization::MakeInstance)
279 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_UintPoint, &FMathStructCustomization::MakeInstance)
280 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint32Point, &FMathStructCustomization::MakeInstance)
281 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint64Point, &FMathStructCustomization::MakeInstance)
282 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_IntVector2, &FVector4StructCustomization::MakeInstance)
283 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int32Vector2, &FVector4StructCustomization::MakeInstance)
284 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int64Vector2, &FVector4StructCustomization::MakeInstance)
285 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_UintVector2, &FVector4StructCustomization::MakeInstance)
286 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint32Vector2, &FVector4StructCustomization::MakeInstance)
287 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint64Vector2, &FVector4StructCustomization::MakeInstance)
288 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_IntVector4, &FVector4StructCustomization::MakeInstance)
289 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int32Vector4, &FVector4StructCustomization::MakeInstance)
290 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Int64Vector4, &FVector4StructCustomization::MakeInstance)
291 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_UintVector4, &FVector4StructCustomization::MakeInstance)
292 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint32Vector4, &FVector4StructCustomization::MakeInstance)
293 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Uint64Vector4, &FVector4StructCustomization::MakeInstance)
294 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Rotator, &FRotatorStructCustomization::MakeInstance)
295 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Rotator3f, &FRotatorStructCustomization::MakeInstance)
296 Вызывает REGISTER_UIMINMAX_CUSTOMIZATION(NAME_Rotator3d, &FRotatorStructCustomization::MakeInstance)
297 Вызывает RegisterCustomPropertyTypeLayout(NAME_LinearColor, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FColorStructCustomization::MakeInstance))
298 Вызывает RegisterCustomPropertyTypeLayout(NAME_Color, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FColorStructCustomization::MakeInstance))
299 Вызывает RegisterCustomPropertyTypeLayout(NAME_Matrix, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMatrixStructCustomization<FMatrix::FReal>::MakeInstance))
300 Вызывает RegisterCustomPropertyTypeLayout(NAME_Matrix44f, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMatrixStructCustomization<FMatrix44f::FReal>::MakeInstance))
301 Вызывает RegisterCustomPropertyTypeLayout(NAME_Matrix44d, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMatrixStructCustomization<FMatrix44d::FReal>::MakeInstance))
302 Вызывает RegisterCustomPropertyTypeLayout(NAME_Transform, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTransformStructCustomization<FTransform::FReal>::MakeInstance))
303 Вызывает RegisterCustomPropertyTypeLayout(NAME_Transform3f, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTransformStructCustomization<FTransform3f::FReal>::MakeInstance))
304 Вызывает RegisterCustomPropertyTypeLayout(NAME_Transform3d, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTransformStructCustomization<FTransform3d::FReal>::MakeInstance))
305 Вызывает RegisterCustomPropertyTypeLayout(NAME_Quat, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FQuatStructCustomization<FQuat::FReal>::MakeInstance))
306 Вызывает RegisterCustomPropertyTypeLayout(NAME_Quat4f, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FQuatStructCustomization<FQuat4f::FReal>::MakeInstance))
307 Вызывает RegisterCustomPropertyTypeLayout(NAME_Quat4d, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FQuatStructCustomization<FQuat4d::FReal>::MakeInstance))
308 Вызывает RegisterCustomPropertyTypeLayout("SlateColor", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateColorCustomization::MakeInstance))
309 Вызывает RegisterCustomPropertyTypeLayout("ForceFeedbackAttenuationSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FForceFeedbackAttenuationSettingsCustomization::MakeInstance))
310 Вызывает RegisterCustomPropertyTypeLayout("SoundAttenuationSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundAttenuationSettingsCustomization::MakeInstance))
311 Вызывает RegisterCustomPropertyTypeLayout("SoundSubmixSendInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundSubmixSendFilterCustomization::MakeInstance))
312 Вызывает RegisterCustomPropertyTypeLayout("SoundSourceBusSendInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundSubmixSendFilterCustomization::MakeInstance))
313 Вызывает RegisterCustomPropertyTypeLayout("AttenuationSubmixSendSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundSubmixSendFilterCustomization::MakeInstance))
314 Вызывает RegisterCustomPropertyTypeLayout("DialogueContext", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDialogueContextStructCustomization::MakeInstance))
315 Вызывает RegisterCustomPropertyTypeLayout("DialogueWaveParameter", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDialogueWaveParameterStructCustomization::MakeInstance))
316 Вызывает RegisterCustomPropertyTypeLayout("BodyInstance", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBodyInstanceCustomization::MakeInstance))
317 Вызывает RegisterCustomPropertyTypeLayout("SlateBrush", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateBrushStructCustomization::MakeInstance, true))
318 Вызывает RegisterCustomPropertyTypeLayout("SlateSound", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateSoundStructCustomization::MakeInstance))
319 Вызывает RegisterCustomPropertyTypeLayout("SlateFontInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateFontInfoStructCustomization::MakeInstance))
320 Вызывает RegisterCustomPropertyTypeLayout("Guid", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGuidStructCustomization::MakeInstance))
321 Вызывает RegisterCustomPropertyTypeLayout("Key", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FKeyStructCustomization::MakeInstance))
322 Вызывает RegisterCustomPropertyTypeLayout("FloatRange", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRangeStructCustomization<float>::MakeInstance))
323 Вызывает RegisterCustomPropertyTypeLayout("DoubleRange", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRangeStructCustomization<double>::MakeInstance))
324 Вызывает RegisterCustomPropertyTypeLayout("Int32Range", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRangeStructCustomization<int32>::MakeInstance))
325 Вызывает RegisterCustomPropertyTypeLayout("FloatInterval", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FIntervalStructCustomization<float>::MakeInstance))
326 Вызывает RegisterCustomPropertyTypeLayout("DoubleInterval", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FIntervalStructCustomization<double>::MakeInstance))
327 Вызывает RegisterCustomPropertyTypeLayout("Int32Interval", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FIntervalStructCustomization<int32>::MakeInstance))
328 Вызывает RegisterCustomPropertyTypeLayout("DateTime", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDateTimeStructCustomization::MakeInstance))
329 Вызывает RegisterCustomPropertyTypeLayout("Timespan", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTimespanStructCustomization::MakeInstance))
330 Вызывает RegisterCustomPropertyTypeLayout("BlackboardEntry", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlackboardEntryDetails::MakeInstance))
331 Вызывает RegisterCustomPropertyTypeLayout("AIDataProviderIntValue", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAIDataProviderValueDetails::MakeInstance))
332 Вызывает RegisterCustomPropertyTypeLayout("AIDataProviderFloatValue", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAIDataProviderValueDetails::MakeInstance))
333 Вызывает RegisterCustomPropertyTypeLayout("AIDataProviderBoolValue", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAIDataProviderValueDetails::MakeInstance))
334 Вызывает RegisterCustomPropertyTypeLayout("RuntimeFloatCurve", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCurveStructCustomization::MakeInstance))
335 Вызывает RegisterCustomPropertyTypeLayout("RuntimeVectorCurve", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCurveVectorCustomization::MakeInstance))
336 Вызывает RegisterCustomPropertyTypeLayout("EnvNamedValue", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FEnvQueryParamInstanceCustomization::MakeInstance))
337 Вызывает RegisterCustomPropertyTypeLayout("NavigationLink", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNavLinkStructCustomization::MakeInstance))
338 Вызывает RegisterCustomPropertyTypeLayout("NavigationSegmentLink", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNavLinkStructCustomization::MakeInstance))
339 Вызывает RegisterCustomPropertyTypeLayout("NavAgentSelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNavAgentSelectorCustomization::MakeInstance))
340 Вызывает RegisterCustomPropertyTypeLayout("Margin", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMarginStructCustomization::MakeInstance))
341 Вызывает RegisterCustomPropertyTypeLayout("TextProperty", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTextCustomization::MakeInstance))
342 Вызывает RegisterCustomPropertyTypeLayout("DirectoryPath", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDirectoryPathStructCustomization::MakeInstance))
343 Вызывает RegisterCustomPropertyTypeLayout("FilePath", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFilePathStructCustomization::MakeInstance))
344 Вызывает RegisterCustomPropertyTypeLayout("IOSBuildResourceDirectory", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDirectoryPathStructCustomization::MakeInstance))
345 Вызывает RegisterCustomPropertyTypeLayout("IOSBuildResourceFilePath", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFilePathStructCustomization::MakeInstance))
346 Вызывает RegisterCustomPropertyTypeLayout("InputAxisConfigEntry", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FInputAxisConfigCustomization::MakeInstance))
347 Вызывает RegisterCustomPropertyTypeLayout("InputActionKeyMapping", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FInputActionMappingCustomization::MakeInstance))
348 Вызывает RegisterCustomPropertyTypeLayout("InputAxisKeyMapping", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FInputAxisMappingCustomization::MakeInstance))
349 Вызывает RegisterCustomPropertyTypeLayout("RuntimeCurveLinearColor", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCurveColorCustomization::MakeInstance))
350 Вызывает RegisterCustomPropertyTypeLayout("ParticleSysParam", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FParticleSysParamStructCustomization::MakeInstance))
351 Вызывает RegisterCustomPropertyTypeLayout("RawDistributionVector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRawDistributionVectorStructCustomization::MakeInstance))
352 Вызывает RegisterCustomPropertyTypeLayout("CollisionProfileName", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCollisionProfileNameCustomization::MakeInstance))
353 Вызывает RegisterCustomPropertyTypeLayout("AutoReimportDirectoryConfig", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAutoReimportDirectoryCustomization::MakeInstance))
354 Вызывает RegisterCustomPropertyTypeLayout("AutoReimportWildcard", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAutoReimportWildcardCustomization::MakeInstance))
355 Вызывает RegisterCustomPropertyTypeLayout("DistanceDatum", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDistanceDatumStructCustomization::MakeInstance))
356 Вызывает RegisterCustomPropertyTypeLayout("HierarchicalSimplification", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FHierarchicalSimplificationCustomizations::MakeInstance))
357 Вызывает RegisterCustomPropertyTypeLayout("MeshMergingSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMeshMergingSettingsCustomization::MakeInstance))
358 Вызывает RegisterCustomPropertyTypeLayout("MeshProxySettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMeshProxySettingsCustomizations::MakeInstance))
359 Вызывает RegisterCustomPropertyTypeLayout("PostProcessSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPostProcessSettingsCustomization::MakeInstance))
360 Вызывает RegisterCustomPropertyTypeLayout("ColorGradingSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FColorGradingSettingsCustomization::MakeInstance))
361 Вызывает RegisterCustomPropertyTypeLayout("AssetImportInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAssetImportDataCustomization::MakeInstance))
362 Вызывает RegisterCustomPropertyTypeLayout("CaptureResolution", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCaptureResolutionCustomization::MakeInstance))
363 Вызывает RegisterCustomPropertyTypeLayout("CompositionGraphCapturePasses", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRenderPassesCustomization::MakeInstance))
364 Вызывает RegisterCustomPropertyTypeLayout("WeightedBlendable", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWeightedBlendableCustomization::MakeInstance))
365 Вызывает RegisterCustomPropertyTypeLayout("MaterialProxySettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMaterialProxySettingsCustomizations::MakeInstance))
366 Вызывает RegisterCustomPropertyTypeLayout("CompositeReroute", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCompositeRerouteCustomization::MakeInstance))
367 Вызывает RegisterCustomPropertyTypeLayout("CameraFilmbackSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCameraFilmbackSettingsCustomization::MakeInstance))
368 Вызывает RegisterCustomPropertyTypeLayout("CameraLensSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCameraLensSettingsCustomization::MakeInstance))
369 Вызывает RegisterCustomPropertyTypeLayout("PlateCropSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCameraCropSettingsCustomization::MakeInstance))
370 Вызывает RegisterCustomPropertyTypeLayout("CameraFocusSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCameraFocusSettingsCustomization::MakeInstance))
371 Вызывает RegisterCustomPropertyTypeLayout("MovieSceneSequenceLoopCount", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieSceneSequenceLoopCountCustomization::MakeInstance))
372 Вызывает RegisterCustomPropertyTypeLayout("MovieSceneBindingOverrideData", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieSceneBindingOverrideDataCustomization::MakeInstance))
373 Вызывает RegisterCustomPropertyTypeLayout("MovieSceneSectionEvalOptions", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieSceneSectionEvalOptionsCustomization::MakeInstance))
374 Вызывает RegisterCustomPropertyTypeLayout("MovieSceneEventParameters", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieSceneEventParametersCustomization::MakeInstance))
375 Вызывает RegisterCustomPropertyTypeLayout("FrameRate", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFrameRateCustomization::MakeInstance))
376 Вызывает RegisterCustomPropertyTypeLayout("Timecode", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTimecodeDetailsCustomization::MakeInstance))
377 Вызывает RegisterCustomPropertyTypeLayout("LevelSequenceBurnInOptions", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLevelSequenceBurnInOptionsCustomization::MakeInstance))
378 Вызывает RegisterCustomPropertyTypeLayout("LevelSequenceBurnInInitSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLevelSequenceBurnInInitSettingsCustomization::MakeInstance))
379 Вызывает RegisterCustomPropertyTypeLayout("CollectionReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCollectionReferenceStructCustomization::MakeInstance))
380 Вызывает RegisterCustomPropertyTypeLayout("PerPlatformInt", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformPropertyCustomization<FPerPlatformInt>::MakeInstance))
381 Вызывает RegisterCustomPropertyTypeLayout("PerPlatformFloat", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformPropertyCustomization<FPerPlatformFloat>::MakeInstance))
382 Вызывает RegisterCustomPropertyTypeLayout("PerPlatformBool", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformPropertyCustomization<FPerPlatformBool>::MakeInstance))
383 Вызывает RegisterCustomPropertyTypeLayout("PerPlatformFrameRate", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformPropertyCustomization<FPerPlatformFrameRate>::MakeInstance))
384 Вызывает RegisterCustomPropertyTypeLayout("PerQualityLevelInt", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerQualityLevelPropertyCustomization<FPerQualityLevelInt>::MakeInstance))
385 Вызывает RegisterCustomPropertyTypeLayout("PerQualityLevelFloat", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerQualityLevelPropertyCustomization<FPerQualityLevelFloat>::MakeInstance))
386 Вызывает RegisterCustomPropertyTypeLayout("SkeletalMeshOptimizationSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSkeletalMeshReductionSettingsDetails::MakeInstance))
387 Вызывает RegisterCustomPropertyTypeLayout("ComponentReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FComponentReferenceCustomization::MakeInstance))
388 Вызывает RegisterCustomPropertyTypeLayout("SoftComponentReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FComponentReferenceCustomization::MakeInstance))
389 Вызывает RegisterCustomPropertyTypeLayout("EMaterialShadingModel", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMaterialShadingModelCustomization::MakeInstance))
390 Вызывает RegisterCustomPropertyTypeLayout("DebugCameraControllerSettingsViewModeIndex", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDebugCameraControllerSettingsViewModeIndexCustomization::MakeInstance))
391 Вызывает RegisterCustomPropertyTypeLayout("CustomPrimitiveData", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCustomPrimitiveDataCustomization::MakeInstance))
392 Вызывает RegisterCustomPropertyTypeLayout("TemplateString", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTemplateStringStructCustomization::MakeInstance))
393 Вызывает RegisterCustomPropertyTypeLayout("LightingChannels", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLightingChannelsCustomization::MakeInstance))
394 Вызывает RegisterCustomPropertyTypeLayout("MeshDeformer", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMeshDeformerCustomization::MakeInstance))
```

<a id="sym-1027190"></a>

## FDetailCustomizationsModule::RegisterObjectCustomizations

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 399 · function

```
void FDetailCustomizationsModule::RegisterObjectCustomizations()
```

AST · строки 399–515

```
405 Вызывает RegisterCustomClassLayout("Object", FOnGetDetailCustomizationInstance::CreateStatic(&FObjectDetails::MakeInstance))
406 Вызывает RegisterCustomClassLayout("Actor", FOnGetDetailCustomizationInstance::CreateStatic(&FActorDetails::MakeInstance))
407 Вызывает RegisterCustomClassLayout("ActorComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FActorComponentDetails::MakeInstance))
408 Вызывает RegisterCustomClassLayout("SceneComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FSceneComponentDetails::MakeInstance))
409 Вызывает RegisterCustomClassLayout("PrimitiveComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FPrimitiveComponentDetails::MakeInstance))
410 Вызывает RegisterCustomClassLayout("StaticMeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FStaticMeshComponentDetails::MakeInstance))
411 Вызывает RegisterCustomClassLayout("InstancedStaticMeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FInstancedStaticMeshComponentDetails::MakeInstance))
412 Вызывает RegisterCustomClassLayout("SkeletalMeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalMeshComponentDetails::MakeInstance))
413 Вызывает RegisterCustomClassLayout("SkinnedMeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FSkinnedMeshComponentDetails::MakeInstance))
414 Вызывает RegisterCustomClassLayout("SplineComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FSplineComponentDetails::MakeInstance))
415 Вызывает RegisterCustomClassLayout("LightComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FLightComponentDetails::MakeInstance))
416 Вызывает RegisterCustomClassLayout("LocalLightComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FLocalLightComponentDetails::MakeInstance))
417 Вызывает RegisterCustomClassLayout("DirectionalLightComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FDirectionalLightComponentDetails::MakeInstance))
418 Вызывает RegisterCustomClassLayout("StaticMeshActor", FOnGetDetailCustomizationInstance::CreateStatic(&FStaticMeshActorDetails::MakeInstance))
419 Вызывает RegisterCustomClassLayout("MeshComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FMeshComponentDetails::MakeInstance))
420 Вызывает RegisterCustomClassLayout("LevelSequenceActor", FOnGetDetailCustomizationInstance::CreateStatic(&FLevelSequenceActorDetails::MakeInstance))
421 Вызывает RegisterCustomClassLayout("ReflectionCaptureComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FReflectionCaptureDetails::MakeInstance))
422 Вызывает RegisterCustomClassLayout("SceneCaptureComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FSceneCaptureDetails::MakeInstance))
423 Вызывает RegisterCustomClassLayout("SkyLight", FOnGetDetailCustomizationInstance::CreateStatic(&FSkyLightComponentDetails::MakeInstance))
424 Вызывает RegisterCustomClassLayout("Brush", FOnGetDetailCustomizationInstance::CreateStatic(&FBrushDetails::MakeInstance))
425 Вызывает RegisterCustomClassLayout("AmbientSound", FOnGetDetailCustomizationInstance::CreateStatic(&FAmbientSoundDetails::MakeInstance))
426 Вызывает RegisterCustomClassLayout("WorldSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldSettingsDetails::MakeInstance))
427 Вызывает RegisterCustomClassLayout("GeneralProjectSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FGeneralProjectSettingsDetails::MakeInstance))
428 Вызывает RegisterCustomClassLayout("HardwareTargetingSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FHardwareTargetingSettingsDetails::MakeInstance))
429 Вызывает RegisterCustomClassLayout("DocumentationActor", FOnGetDetailCustomizationInstance::CreateStatic(&FDocumentationActorDetails::MakeInstance))
432 Вызывает RegisterCustomClassLayout("K2Node_StructMemberGet", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalControlNodeDetails::MakeInstance))
433 Вызывает RegisterCustomClassLayout("K2Node_StructMemberSet", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalControlNodeDetails::MakeInstance))
434 Вызывает RegisterCustomClassLayout("K2Node_GetClassDefaults", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalControlNodeDetails::MakeInstance))
436 Вызывает RegisterCustomClassLayout("AnimSequence", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimSequenceDetails::MakeInstance))
438 Вызывает RegisterCustomClassLayout("EditorAnimSegment", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimMontageSegmentDetails::MakeInstance))
439 Вызывает RegisterCustomClassLayout("EditorAnimCompositeSegment", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimMontageSegmentDetails::MakeInstance))
440 Вызывает RegisterCustomClassLayout("AnimStateNode", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimStateNodeDetails::MakeInstance))
441 Вызывает RegisterCustomClassLayout("AnimStateAliasNode", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimStateAliasNodeDetails::MakeInstance))
442 Вызывает RegisterCustomClassLayout("AnimStateTransitionNode", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimTransitionNodeDetails::MakeInstance))
443 Вызывает RegisterCustomClassLayout("AnimGraphNode_Trail", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimTrailNodeDetails::MakeInstance))
444 Вызывает RegisterCustomClassLayout("PoseAsset", FOnGetDetailCustomizationInstance::CreateStatic(&FPoseAssetDetails::MakeInstance))
445 Вызывает RegisterCustomClassLayout("AnimationAsset", FOnGetDetailCustomizationInstance::CreateStatic(&FAnimationAssetDetails::MakeInstance))
447 Вызывает RegisterCustomClassLayout("SoundSourceBus", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundSourceBusDetails::MakeInstance))
448 Вызывает RegisterCustomClassLayout("DialogueWave", FOnGetDetailCustomizationInstance::CreateStatic(&FDialogueWaveDetails::MakeInstance))
449 Вызывает RegisterCustomClassLayout("SoundWave", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundWaveDetails::MakeInstance))
450 Вызывает RegisterCustomClassLayout("SoundCue", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundCueDetails::MakeInstance))
452 Вызывает RegisterCustomClassLayout("BodySetup", FOnGetDetailCustomizationInstance::CreateStatic(&FBodySetupDetails::MakeInstance))
453 Вызывает RegisterCustomClassLayout("SkeletalBodySetup", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalBodySetupDetails::MakeInstance))
454 Вызывает RegisterCustomClassLayout("PhysicsConstraintTemplate", FOnGetDetailCustomizationInstance::CreateStatic(&FPhysicsConstraintComponentDetails::MakeInstance))
455 Вызывает RegisterCustomClassLayout("PhysicsConstraintComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FPhysicsConstraintComponentDetails::MakeInstance))
456 Вызывает RegisterCustomClassLayout("CollisionProfile", FOnGetDetailCustomizationInstance::CreateStatic(&FCollisionProfileDetails::MakeInstance))
457 Вызывает RegisterCustomClassLayout("PhysicsSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FPhysicsSettingsDetails::MakeInstance))
458 Вызывает RegisterCustomClassLayout("AudioSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FAudioSettingsDetails::MakeInstance))
460 Вызывает RegisterCustomClassLayout("ParticleModuleRequired", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleRequiredDetails::MakeInstance))
461 Вызывает RegisterCustomClassLayout("ParticleModuleSubUV", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleSubUVDetails::MakeInstance))
462 Вызывает RegisterCustomClassLayout("ParticleModuleAccelerationDrag", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleAccelerationDragDetails::MakeInstance))
463 Вызывает RegisterCustomClassLayout("ParticleModuleAcceleration", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleAccelerationDetails::MakeInstance))
464 Вызывает RegisterCustomClassLayout("ParticleModuleAccelerationDragScaleOverLife", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleAccelerationDragScaleOverLifeDetails::MakeInstance))
465 Вызывает RegisterCustomClassLayout("ParticleModuleCollisionGPU", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleCollisionGPUDetails::MakeInstance))
466 Вызывает RegisterCustomClassLayout("ParticleModuleOrbit", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleOrbitDetails::MakeInstance))
467 Вызывает RegisterCustomClassLayout("ParticleModuleSizeMultiplyLife", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleSizeMultiplyLifeDetails::MakeInstance))
468 Вызывает RegisterCustomClassLayout("ParticleModuleSizeScale", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleSizeScaleDetails::MakeInstance))
469 Вызывает RegisterCustomClassLayout("ParticleModuleVectorFieldScale", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleVectorFieldScaleDetails::MakeInstance))
470 Вызывает RegisterCustomClassLayout("ParticleModuleVectorFieldScaleOverLife", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleModuleVectorFieldScaleOverLifeDetails::MakeInstance))
472 Вызывает RegisterCustomClassLayout("CameraComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FCameraDetails::MakeInstance))
473 Вызывает RegisterCustomClassLayout("DeviceProfile", FOnGetDetailCustomizationInstance::CreateStatic(&FDeviceProfileDetails::MakeInstance))
474 Вызывает RegisterCustomClassLayout("InputSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FInputSettingsDetails::MakeInstance))
475 Вызывает RegisterCustomClassLayout("WindowsTargetSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FWindowsTargetSettingsDetails::MakeInstance))
476 Вызывает RegisterCustomClassLayout("LinuxTargetSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FLinuxTargetSettingsDetails::MakeInstance))
477 Вызывает RegisterCustomClassLayout("MoviePlayerSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FMoviePlayerSettingsDetails::MakeInstance))
479 Вызывает RegisterCustomClassLayout("SourceCodeAccessSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FSourceCodeAccessSettingsDetails::MakeInstance))
480 Вызывает RegisterCustomClassLayout("ParticleSystemComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FParticleSystemComponentDetails::MakeInstance))
482 Вызывает RegisterCustomClassLayout("FbxImportUI", FOnGetDetailCustomizationInstance::CreateStatic(&FFbxImportUIDetails::MakeInstance))
483 Вызывает RegisterCustomClassLayout("FbxSceneImportData", FOnGetDetailCustomizationInstance::CreateStatic(&FFbxSceneImportDataDetails::MakeInstance))
485 Вызывает RegisterCustomClassLayout("ConfigHierarchyPropertyView", FOnGetDetailCustomizationInstance::CreateStatic(&FConfigPropertyHelperDetails::MakeInstance))
487 Вызывает RegisterCustomClassLayout("MovieSceneCapture", FOnGetDetailCustomizationInstance::CreateStatic(&FMovieSceneCaptureCustomization::MakeInstance))
489 Вызывает RegisterCustomClassLayout("AnalyticsPrivacySettings", FOnGetDetailCustomizationInstance::CreateStatic(&FImportantToggleSettingCustomization::MakeInstance))
490 Вызывает RegisterCustomClassLayout("CrashReportsPrivacySettings", FOnGetDetailCustomizationInstance::CreateStatic(&FImportantToggleSettingCustomization::MakeInstance))
492 Вызывает RegisterCustomClassLayout("AssetViewerSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FAssetViewerSettingsCustomization::MakeInstance))
494 Вызывает RegisterCustomClassLayout("MeshMergingSettingsObject", FOnGetDetailCustomizationInstance::CreateStatic(&FMeshMergingSettingsObjectCustomization::MakeInstance))
496 Вызывает RegisterCustomClassLayout("MaterialExpressionGetMaterialAttributes", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialAttributePropertyDetails::MakeInstance))
497 Вызывает RegisterCustomClassLayout("MaterialExpressionSetMaterialAttributes", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialAttributePropertyDetails::MakeInstance))
498 Вызывает RegisterCustomClassLayout("MaterialExpressionTextureBase", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialExpressionTextureBaseDetails::MakeInstance))
499 Вызывает RegisterCustomClassLayout("TextureCubeArray", FOnGetDetailCustomizationInstance::CreateStatic(&FTextureCubeArrayDetails::MakeInstance))
500 Вызывает RegisterCustomClassLayout("MaterialInstanceDynamic", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialInstanceDynamicDetails::MakeInstance))
501 Вызывает RegisterCustomClassLayout("MaterialParameterCollection", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialParameterCollectionDetails::MakeInstance))
502 Вызывает RegisterCustomClassLayout("SkeletalMeshLODSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalMeshLODSettingsDetails::MakeInstance))
503 Вызывает RegisterCustomClassLayout("SkeletalMesh", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletalMeshDetails::MakeInstance))
504 Вызывает RegisterCustomClassLayout("Skeleton", FOnGetDetailCustomizationInstance::CreateStatic(&FSkeletonDetails::MakeInstance))
506 Вызывает RegisterCustomClassLayout("MotionControllerComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FMotionControllerDetails::MakeInstance))
508 Вызывает RegisterCustomClassLayout("BoundsCopyComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FBoundsCopyComponentDetailsCustomization::MakeInstance))
510 Вызывает RegisterCustomClassLayout("SoundNodeDistanceCrossFade", FOnGetDetailCustomizationInstance::CreateStatic(&FCrossFadeCustomization::MakeInstance))
512 Вызывает RegisterCustomClassLayout("DecalComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FDecalComponentDetails::MakeInstance))
514 Вызывает RegisterCustomClassLayout("StereoLayerComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FStereoLayerComponentCustomization::MakeInstance))
```

<a id="sym-1027191"></a>

## FDetailCustomizationsModule::RegisterSectionMappings

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 519 · function

```
void FDetailCustomizationsModule::RegisterSectionMappings()
```

AST · строки 519–961

```
521 Объявляет — static const FName PropertyEditor("PropertyEditor");
522 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
527 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Object", "General", LOCTEXT("General", "General"));
528 Вызывает Section->AddCategory("Default")
535 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Actor", "Actor", LOCTEXT("Actor", "Actor"));
536 Вызывает Section->AddCategory("Actor")
540 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Actor", "Misc", LOCTEXT("Misc", "Misc"));
541 Вызывает Section->AddCategory("Cooking")
542 Вызывает Section->AddCategory("Input")
543 Вызывает Section->AddCategory("Replication")
547 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Actor", "Streaming", LOCTEXT("Streaming", "Streaming"));
548 Вызывает Section->AddCategory("World Partition")
549 Вызывает Section->AddCategory("Data Layers")
550 Вызывает Section->AddCategory("HLOD")
554 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Actor", "Audio", LOCTEXT("Audio", "Audio"));
555 Вызывает Section->AddCategory("Audio")
556 Вызывает Section->AddCategory("Sound")
557 Вызывает Section->AddCategory("Sounds")
558 Вызывает Section->AddCategory("MetaSound")
559 Вызывает Section->AddCategory("MetaSounds")
560 Вызывает Section->AddCategory("SFX")
561 Вызывает Section->AddCategory("Music")
562 Вызывает Section->AddCategory("VO")
569 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Pawn", "General", LOCTEXT("General", "General"));
570 Вызывает Section->AddCategory("Pawn")
571 Вызывает Section->AddCategory("Camera")
578 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("ActorComponent", "Misc", LOCTEXT("Misc", "Misc"));
579 Вызывает Section->AddCategory("Asset User Data")
580 Вызывает Section->AddCategory("Cooking")
581 Вызывает Section->AddCategory("Tags")
585 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("ActorComponent", "Audio", LOCTEXT("Audio", "Audio"));
586 Вызывает Section->AddCategory("Audio")
587 Вызывает Section->AddCategory("Sound")
588 Вызывает Section->AddCategory("Sounds")
589 Вызывает Section->AddCategory("MetaSound")
590 Вызывает Section->AddCategory("MetaSounds")
591 Вызывает Section->AddCategory("SFX")
592 Вызывает Section->AddCategory("Music")
593 Вызывает Section->AddCategory("VO")
600 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SceneComponent", "General", LOCTEXT("General", "General"));
601 Вызывает Section->AddCategory("Transform")
602 Вызывает Section->AddCategory("TransformCommon")
603 Вызывает Section->AddCategory("Mobility")
610 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PrimitiveComponent", "General", LOCTEXT("General", "General"));
611 Вызывает Section->AddCategory("Materials")
615 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PrimitiveComponent", "LOD", LOCTEXT("LOD", "LOD"));
616 Вызывает Section->AddCategory("HLOD")
617 Вызывает Section->AddCategory("LOD")
621 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PrimitiveComponent", "Misc", LOCTEXT("Misc", "Misc"));
622 Вызывает Section->AddCategory("Navigation")
626 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PrimitiveComponent", "Physics", LOCTEXT("Physics", "Physics"));
627 Вызывает Section->AddCategory("Collision")
628 Вызывает Section->AddCategory("Physics")
632 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PrimitiveComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
633 Вызывает Section->AddCategory("Lighting")
634 Вызывает Section->AddCategory("Lightmass")
635 Вызывает Section->AddCategory("Materials")
636 Вызывает Section->AddCategory("Mobile")
637 Вызывает Section->AddCategory("Ray Tracing")
638 Вызывает Section->AddCategory("Path Tracing")
639 Вызывает Section->AddCategory("Rendering")
640 Вызывает Section->AddCategory("Texture Streaming")
641 Вызывает Section->AddCategory("Virtual Texture")
648 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("MeshComponent", "General", LOCTEXT("General", "General"));
649 Вызывает Section->AddCategory("Mesh")
653 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("MeshComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
654 Вызывает Section->AddCategory("Material Parameters")
661 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("StaticMeshComponent", "General", LOCTEXT("General", "General"));
662 Вызывает Section->AddCategory("Static Mesh")
666 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("StaticMeshComponent", "Misc", LOCTEXT("Misc", "Misc"));
667 Вызывает Section->AddCategory("Navigation")
671 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("MeshComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
672 Вызывает Section->AddCategory("Mesh Painting")
679 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("LightComponentBase", "General", LOCTEXT("General", "General"));
680 Вызывает Section->AddCategory("Light")
684 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("LightComponentBase", "Rendering", LOCTEXT("Rendering", "Rendering"));
685 Вызывает Section->AddCategory("Light")
686 Вызывает Section->AddCategory("Light Function")
687 Вызывает Section->AddCategory("Light Profiles")
694 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("LightComponent", "Misc", LOCTEXT("Misc", "Misc"));
695 Вызывает Section->AddCategory("Performance")
699 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("LightComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
700 Вызывает Section->AddCategory("Distance Field Shadows")
701 Вызывает Section->AddCategory("Light Shafts")
708 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("DirectionalLightComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
709 Вызывает Section->AddCategory("Atmosphere and Cloud")
710 Вызывает Section->AddCategory("Cascaded Shadow Maps")
717 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkyLightComponent", "General", LOCTEXT("General", "General"));
718 Вызывает Section->AddCategory("Sky Light")
722 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkyLightComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
723 Вызывает Section->AddCategory("Atmosphere and Cloud")
724 Вызывает Section->AddCategory("Distance Field Ambient Occlusion")
731 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PlayerStart", "General", LOCTEXT("General", "General"));
732 Вызывает Section->AddCategory("Object")
739 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("ShapeComponent", "General", LOCTEXT("General", "General"));
740 Вызывает Section->AddCategory("Shape")
747 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("BillboardComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
748 Вызывает Section->AddCategory("Sprite")
755 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkinnedMeshComponent", "General", LOCTEXT("General", "General"));
756 Вызывает Section->AddCategory("Mesh")
760 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkinnedMeshComponent", "Animation", LOCTEXT("Animation", "Animation"));
761 Вызывает Section->AddCategory("Skeletal Mesh")
762 Вызывает Section->AddCategory("Deformer")
766 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkinnedMeshComponent", "Misc", LOCTEXT("Misc", "Misc"));
767 Вызывает Section->AddCategory("Optimization")
774 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkeletalMeshComponent", "Animation", LOCTEXT("Animation", "Animation"));
775 Вызывает Section->AddCategory("Animation")
776 Вызывает Section->AddCategory("Animation Rig")
777 Вызывает Section->AddCategory("Leader Pose Component")
781 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkeletalMeshComponent", "Physics", LOCTEXT("Physics", "Physics"));
782 Вызывает Section->AddCategory("Clothing")
788 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("SkeletalMesh", "Animation", LOCTEXT("Animation", "Animation"));
789 Вызывает Section->AddCategory("Skin Weights")
795 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("AnimInstance", "Movement", LOCTEXT("Movement", "Movement"));
796 Вызывает Section->AddCategory("Root Motion")
800 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("AnimInstance", "Physics", LOCTEXT("Physics", "Physics"));
801 Вызывает Section->AddCategory("Root Motion")
808 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Character", "Movement", LOCTEXT("Movement", "Movement"));
809 Вызывает Section->AddCategory("Camera")
810 Вызывает Section->AddCategory("Character")
811 Вызывает Section->AddCategory("Pawn")
818 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CharacterMovementComponent", "Movement", LOCTEXT("Movement", "Movement"));
819 Вызывает Section->AddCategory("Character Movement")
820 Вызывает Section->AddCategory("Character Movement (General Settings)")
821 Вызывает Section->AddCategory("Character Movement (Networking)")
822 Вызывает Section->AddCategory("Character Movement (Rotation Settings)")
823 Вызывает Section->AddCategory("Character Movement: Avoidance")
824 Вызывает Section->AddCategory("Character Movement: Custom Movement")
825 Вызывает Section->AddCategory("Character Movement: Flying")
826 Вызывает Section->AddCategory("Character Movement: Jumping / Falling")
827 Вызывает Section->AddCategory("Character Movement: MovementMode")
828 Вызывает Section->AddCategory("Character Movement: Physics Interaction")
829 Вызывает Section->AddCategory("Character Movement: Swimming")
830 Вызывает Section->AddCategory("Character Movement: Walking")
831 Вызывает Section->AddCategory("Root Motion")
835 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CharacterMovementComponent", "Physics", LOCTEXT("Physics", "Physics"));
836 Вызывает Section->AddCategory("Root Motion")
843 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CapsuleComponent", "Actor", LOCTEXT("Actor", "Actor"));
844 Вызывает Section->AddCategory("Shape")
851 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Brush", "General", LOCTEXT("General", "General"));
852 Вызывает Section->AddCategory("Brush Settings")
859 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("WorldPartition", "Streaming", LOCTEXT("Streaming", "Streaming"));
860 Вызывает Section->AddCategory("WorldPartition")
867 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("WorldSettings", "Streaming", LOCTEXT("Streaming", "Streaming"));
868 Вызывает Section->AddCategory("Foliage")
875 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("GeometryCollectionComponent", "GC", LOCTEXT("GC", "GC"));
876 Вызывает Section->AddCategory("ChaosPhysics")
883 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "General", LOCTEXT("General", "General"));
884 Вызывает Section->AddCategory("PostProcessVolumeSettings")
885 Вызывает Section->RemoveCategory("Brush Settings")
888 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "Rendering", LOCTEXT("Rendering", "Rendering"));
889 Вызывает Section->AddCategory("Rendering Features")
890 Вызывает Section->RemoveCategory("Path Tracing")
893 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "ColorGrading", LOCTEXT("ColorGrading", "Color Grading"));
894 Вызывает Section->AddCategory("Color Grading")
897 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "Film", LOCTEXT("Film", "Film"));
898 Вызывает Section->AddCategory("Film")
899 Вызывает Section->AddCategory("Film Grain")
902 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "GlobalIllumination", LOCTEXT("GlobalIllumination", "Global Illumination"));
903 Вызывает Section->AddCategory("Global Illumination")
906 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "Lens", LOCTEXT("Lens", "Lens"));
907 Вызывает Section->AddCategory("Lens")
910 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "PathTracing", LOCTEXT("PathTracing", "Path Tracing"));
911 Вызывает Section->AddCategory("Path Tracing")
914 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("PostProcessVolume", "Reflections", LOCTEXT("Reflections", "Reflections"));
915 Вызывает Section->AddCategory("Reflections")
922 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("RuntimeVirtualTextureComponent", "Rendering", LOCTEXT("Rendering", "Rendering"));
923 Вызывает Section->AddCategory("Rendering")
924 Вызывает Section->AddCategory("Runtime Virtual Texture")
925 Вызывает Section->AddCategory("Streaming Virtual Texture")
928 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("RuntimeVirtualTextureComponent", "General", LOCTEXT("General", "General"));
929 Вызывает Section->AddCategory("Volume Bounds")
936 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CameraComponent", "CameraOptions", LOCTEXT("CameraOptions", "Camera Options"));
937 Вызывает Section->AddCategory("Camera Options")
940 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CameraComponent", "Camera", LOCTEXT("Camera", "Camera"));
941 Вызывает Section->AddCategory("Camera Settings")
942 Вызывает Section->AddCategory("Camera")
945 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CameraComponent", "PostProcess", LOCTEXT("PostProcess", "Post Process"));
946 Вызывает Section->AddCategory("Post Process")
953 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CineCameraActor", "CurrentCameraSettings", LOCTEXT("CurrentCameraSettings", "Current Camera Settings"));
954 Вызывает Section->AddCategory("Current Camera Settings")
957 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("CineCameraComponent", "CurrentCameraSettings", LOCTEXT("CurrentCameraSettings", "Current Camera Settings"));
958 Вызывает Section->AddCategory("Current Camera Settings")
```

<a id="sym-1027192"></a>

## FDetailCustomizationsModule::RegisterCustomClassLayout

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 965 · function

```
void FDetailCustomizationsModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 965–974

```
967 Вызывает check(ClassName != NAME_None)
969 Вызывает RegisteredClassNames.Add(ClassName)
971 Объявляет — static FName PropertyEditor("PropertyEditor");
972 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
973 Вызывает PropertyModule.RegisterCustomClassLayout( ClassName, DetailLayoutDelegate )
```

<a id="sym-1027193"></a>

## FDetailCustomizationsModule::RegisterCustomPropertyTypeLayout

Source/Editor/DetailCustomizations/Private/DetailCustomizations.cpp, строка 977 · function

```
void FDetailCustomizationsModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate)
```

AST · строки 977–986

```
979 Вызывает check(PropertyTypeName != NAME_None)
981 Вызывает RegisteredPropertyTypes.Add(PropertyTypeName)
983 Объявляет — static FName PropertyEditor("PropertyEditor");
984 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
985 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(PropertyTypeName, PropertyTypeLayoutDelegate)
```

<a id="sym-1027194"></a>

## FDetailsViewCategoryHiderCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DetailsViewCategoryHiderCustomization.cpp, строка 6 · function

```
TSharedRef<IDetailCustomization> FDetailsViewCategoryHiderCustomization::MakeInstance(TArray<FName> && InCategoriesToHide)
```

AST · строки 6–9

```
8 Возвращает MakeShared<FDetailsViewCategoryHiderCustomization>(MoveTemp(InCategoriesToHide))
```

<a id="sym-1027195"></a>

## FDetailsViewCategoryHiderCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DetailsViewCategoryHiderCustomization.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FDetailsViewCategoryHiderCustomization::MakeInstance(const TArrayView<FName> & InCategoriesToHide)
```

AST · строки 11–14

```
13 Возвращает MakeShared<FDetailsViewCategoryHiderCustomization>(InCategoriesToHide)
```

<a id="sym-1027196"></a>

## FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization

Source/Editor/DetailCustomizations/Private/DetailsViewCategoryHiderCustomization.cpp, строка 16 · function

```
FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization(TArray<FName> && InCategoriesToHide)
```

AST · строки 16–19

```
17 Инициализирует — : CategoriesToHide(MoveTemp(InCategoriesToHide))
18 Пустое тело функции.
```

<a id="sym-1027197"></a>

## FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization

Source/Editor/DetailCustomizations/Private/DetailsViewCategoryHiderCustomization.cpp, строка 21 · function

```
FDetailsViewCategoryHiderCustomization::FDetailsViewCategoryHiderCustomization(const TArrayView<FName> & InCategoriesToHide)
```

AST · строки 21–24

```
22 Инициализирует — : CategoriesToHide(InCategoriesToHide)
23 Пустое тело функции.
```

<a id="sym-1027198"></a>

## FDetailsViewCategoryHiderCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DetailsViewCategoryHiderCustomization.cpp, строка 26 · function

```
void FDetailsViewCategoryHiderCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 26–32

```
28 Перебор — for (const FName& CategoryName : CategoriesToHide)
30   Вызывает DetailLayoutBuilder.HideCategory(CategoryName)
```

<a id="sym-1027199"></a>

## FDetailsViewWarningOrErrorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DetailsViewWarningOrErrorCustomization.cpp, строка 7 · function

```
TSharedRef<IDetailCustomization> FDetailsViewWarningOrErrorCustomization::MakeInstance(const FName & InCategoryForInsertion,const FName & InRowTag,const FText & InWarningOrErrorLabel,const EMessageStyle InMessageStyle,ECategoryPriority::Type InCategoryPriority)
```

AST · строки 7–15

```
14 Возвращает MakeShared<FDetailsViewWarningOrErrorCustomization>(InCategoryForInsertion, InRowTag, InWarningOrErrorLabel, InMessageStyle, InCategoryPriority)
```

<a id="sym-1027200"></a>

## FDetailsViewWarningOrErrorCustomization::FDetailsViewWarningOrErrorCustomization

Source/Editor/DetailCustomizations/Private/DetailsViewWarningOrErrorCustomization.cpp, строка 17 · function

```
FDetailsViewWarningOrErrorCustomization::FDetailsViewWarningOrErrorCustomization(const FName & InCategoryForInsertion,const FName & InRowTag,const FText & InWarningOrErrorLabel,const EMessageStyle InMessageStyle,const ECategoryPriority::Type InCategoryPriority)
```

AST · строки 17–29

```
22 Инициализирует — : CategoryForInsertion(InCategoryForInsertion), RowTag(InRowTag), WarningOrErrorLabel(InWarningOrErrorLabel), MessageStyle(InMessageStyle), CategoryPriority(InCategoryPriority)
28 Пустое тело функции.
```

<a id="sym-1027201"></a>

## FDetailsViewWarningOrErrorCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DetailsViewWarningOrErrorCustomization.cpp, строка 31 · function

```
void FDetailsViewWarningOrErrorCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 31–48

```
33 Объявляет — IDetailCategoryBuilder& TargetCategory = DetailLayoutBuilder.EditCategory(CategoryForInsertion, FText::GetEmpty(), CategoryPriority);
35 Объявляет — FDetailWidgetRow& WarningOrErrorRow = TargetCategory .AddCustomRow(FText::GetEmpty(), false) .RowTag(RowTag) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SWarningOrErrorBox) .MessageStyle(MessageStyle) .Message(WarningOrErrorLabel) ] ];
```

<a id="sym-1027202"></a>

## FDeviceProfileDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 68 · function

```
void FDeviceProfileDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 68–89

```
71 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("DeviceSettings");
73 Объявляет — TSharedPtr<IPropertyHandle> DeviceTypeHandle = DetailBuilder.GetProperty("DeviceType");
74 Вызывает DetailBuilder.HideProperty(DeviceTypeHandle)
76 Объявляет — TSharedPtr<IPropertyHandle> MeshLODSettingsHandle = DetailBuilder.GetProperty("MeshLODSettings");
77 Вызывает DetailBuilder.HideProperty(MeshLODSettingsHandle)
80 Записывает в ParentProfileDetails значение MakeShareable(new FDeviceProfileParentPropertyDetails(&DetailBuilder))
81 Вызывает ParentProfileDetails->CreateParentPropertyView()
84 Записывает в ConsoleVariablesDetails значение MakeShareable(new FDeviceProfileConsoleVariablesPropertyDetails(&DetailBuilder))
85 Вызывает ConsoleVariablesDetails->CreateConsoleVariablesPropertyView()
87 Записывает в TextureLODSettingsDetails значение MakeShareable(new FDeviceProfileTextureLODSettingsDetails(&DetailBuilder))
88 Вызывает TextureLODSettingsDetails->CreateTextureLODSettingsPropertyView()
```

<a id="sym-1027203"></a>

## DeviceProfileCVarFormatHelper::CategoryTextFromEnum

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 134 · function

```
FText DeviceProfileCVarFormatHelper::CategoryTextFromEnum(ECVarGroup CatEnum)
```

AST · строки 134–156

```
136 Выбор ветви — switch(CatEnum)
138   Ветка CVG_Rendering
139     Возвращает LOCTEXT("RenderingCVarGroupTitle", "Rendering")
140   Ветка CVG_Physics
141     Возвращает LOCTEXT("PhysicsCVarGroupTitle", "Physics")
142   Ветка CVG_Network
143     Возвращает LOCTEXT("NetworkCVarGroupTitle", "Network")
144   Ветка CVG_Console
145     Возвращает LOCTEXT("ConsoleCVarGroupTitle", "Console")
146   Ветка CVG_Compatibility
147     Возвращает LOCTEXT("CompatibilityCVarGroupTitle", "Compatibility")
148   Ветка CVG_UserInterface
149     Возвращает LOCTEXT("UICVarGroupTitle", "User Interface")
150   Ветка CVG_ScalabilityGroups
151     Возвращает LOCTEXT("ScalabilityGroupCVarGroupTitle", "Scalability Group")
152   Ветка default
153     Выходит из ближайшего цикла или switch — break;
155 Возвращает LOCTEXT("UncategorizedCVarGroupTitle", "Uncategorized")
```

<a id="sym-1027204"></a>

## DeviceProfileCVarFormatHelper::CategoryPrefixFromEnum

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 166 · function

```
FString DeviceProfileCVarFormatHelper::CategoryPrefixFromEnum(ECVarGroup CatEnum)
```

AST · строки 166–188

```
168 Выбор ветви — switch (CatEnum)
170   Ветка CVG_Rendering
171     Возвращает TEXT("r")
172   Ветка CVG_Physics
173     Возвращает TEXT("p")
174   Ветка CVG_Network
175     Возвращает TEXT("net")
176   Ветка CVG_Console
177     Возвращает TEXT("con")
178   Ветка CVG_Compatibility
179     Возвращает TEXT("compat")
180   Ветка CVG_UserInterface
181     Возвращает TEXT("ui")
182   Ветка CVG_ScalabilityGroups
183     Возвращает TEXT("sg")
184   Ветка default
185     Выходит из ближайшего цикла или switch — break;
187 Возвращает FString()
```

<a id="sym-1027205"></a>

## DeviceProfileCVarFormatHelper::CategoryEnumFromPrefix

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 198 · function

```
ECVarGroup DeviceProfileCVarFormatHelper::CategoryEnumFromPrefix(const FString & InPrefix)
```

AST · строки 198–229

```
200 Если (InPrefix == TEXT("r") || InPrefix == TEXT("r."))
202   Возвращает CVG_Rendering
204 Если (InPrefix == TEXT("p") || InPrefix == TEXT("p."))
206   Возвращает CVG_Physics
208 Если (InPrefix == TEXT("net") || InPrefix == TEXT("net."))
210   Возвращает CVG_Network
212 Если (InPrefix == TEXT("con") || InPrefix == TEXT("con."))
214   Возвращает CVG_Console
216 Если (InPrefix == TEXT("compat") || InPrefix == TEXT("compat."))
218   Возвращает CVG_Compatibility
220 Если (InPrefix == TEXT("ui") || InPrefix == TEXT("ui."))
222   Возвращает CVG_UserInterface
224 Если (InPrefix == TEXT("sg") || InPrefix == TEXT("sg."))
226   Возвращает CVG_ScalabilityGroups
228 Возвращает CVG_Uncategorized
```

<a id="sym-1027206"></a>

## ENUM_RANGE_BY_COUNT

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 232 · prototype

```
ENUM_RANGE_BY_COUNT(DeviceProfileCVarFormatHelper::ECVarGroup,DeviceProfileCVarFormatHelper::Max_CVarCategories)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1027207"></a>

## FConsoleVariablesAvailableVisitor::OnConsoleVariable

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 246 · function

```
void FConsoleVariablesAvailableVisitor::OnConsoleVariable(const TCHAR * Name,IConsoleObject * CVar,TArray<TSharedPtr<FString>> * Sink)
```

AST · строки 246–253

```
248 Если (CVar->AsVariable())
250   Вызывает Sink->Add(MakeShareable(new FString(Name)))
```

<a id="sym-1027208"></a>

## SCVarSelectionPanel::DECLARE_DELEGATE_OneParam

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 269 · prototype

```
SCVarSelectionPanel::DECLARE_DELEGATE_OneParam(FOnCVarAddedDelegate,const FString &)
```

Явное объявление · строки 269–269

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCVarAddedDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1027209"></a>

## SCVarSelectionPanel::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 273 · function

```
SCVarSelectionPanel::SLATE_BEGIN_ARGS(SCVarSelectionPanel)
```

AST · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-1027210"></a>

## SCVarSelectionPanel::SLATE_DEFAULT_SLOT

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 274 · prototype

```
SCVarSelectionPanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1027211"></a>

## SCVarSelectionPanel::HandleCVarSelected

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 287 · prototype

```
FReply SCVarSelectionPanel::HandleCVarSelected(const TSharedPtr<FString> CVar)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027216)

Комментарий исходника

```
Handle the cvar selection from this panel

@param CVar - The selected CVar
```

<a id="sym-1027212"></a>

## SCVarSelectionPanel::GenerateCVarItemRow

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 295 · prototype

```
TSharedRef<ITableRow> SCVarSelectionPanel::GenerateCVarItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027217)

Комментарий исходника

```
Row generation widget for the list of available CVars for add

@param InItem		- The CVar, as a string, we are creating a row for
@param OwnerTable	- The table widget that this row will be added to
```

<a id="sym-1027213"></a>

## SCVarSelectionPanel::OnFilterTextChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 302 · prototype

```
void SCVarSelectionPanel::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027218)

Комментарий исходника

```
Called by Slate when the filter box changes text.

@param InFilterText - The substring which we should use to filter CVars
```

<a id="sym-1027214"></a>

## SCVarSelectionPanel::Construct

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 328 · function

```
void SCVarSelectionPanel::Construct(const FArguments & InArgs,const FString & CVarPrefix)
```

AST · строки 328–414

```
330 Записывает в OnCVarSelected значение InArgs._OnCVarSelected
332 Объявляет — TArray<TSharedPtr<FString>> UnprocessedCVars;
334 Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith( FConsoleObjectVisitor::CreateStatic( &FConsoleVariablesAvailableVisitor::OnConsoleVariable, &UnprocessedCVars), *CVarPrefix)
339 Если (DeviceProfileCVarFormatHelper::CategoryEnumFromPrefix(CVarPrefix) == DeviceProfileCVarFormatHelper::CVG_Uncategorized)
342   Объявляет — TSet<FString> CategoryPrefixes;
343   Перебор — for (DeviceProfileCVarFormatHelper::ECVarGroup PrefixEnum : TEnumRange<DeviceProfileCVarFormatHelper::ECVarGroup>())
345     Объявляет — FString Prefix = DeviceProfileCVarFormatHelper::CategoryPrefixFromEnum(PrefixEnum);
346     Если (Prefix.Len() > 0)
348       Вызывает CategoryPrefixes.Add(Prefix + TEXT("."))
353   Перебор — for (const TSharedPtr<FString>& TestCVarPtr : UnprocessedCVars)
355     Объявляет — const FString& TestCVar = *TestCVarPtr.Get();
357     Объявляет — bool bBelongsInUncategorized = false;
360     Объявляет — int32 FirstPeriodIndex = INDEX_NONE;
361     Вызывает TestCVar.FindChar(TEXT('.'), /*out*/ FirstPeriodIndex)
363     Если (FirstPeriodIndex != INDEX_NONE)
365       Объявляет — const FString TestPrefix(TestCVar.Left(FirstPeriodIndex+1));
366       Записывает в bBelongsInUncategorized значение !CategoryPrefixes.Contains(TestPrefix)
368     Иначе
371       Записывает в bBelongsInUncategorized значение true
374     Если (bBelongsInUncategorized)
376       Вызывает AllAvailableCVars.Add(TestCVarPtr)
380 Иначе
382   Записывает в AllAvailableCVars значение UnprocessedCVars
386 Вызывает AllAvailableCVars.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { return *A < *B; })
389 Записывает в CVarsToDisplay значение AllAvailableCVars
391 Операция — ChildSlot [ SNew(SBox) .WidthOverride(300.f) .HeightOverride(512.f) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(4.0f)) .AutoHeight() [ SAssignNew(CVarFilterBox,SSearchBox) .OnTextChanged(this, &SCVarSelectionPanel::OnFilterTextChanged) ] + SVerticalBox::Slot() [ SAssignNew(CVarListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&CVarsToDisplay) .OnGenerateRow(this, &SCVarSelectionPanel::GenerateCVarItemRow) ] ] ]
```

<a id="sym-1027215"></a>

## SCVarSelectionPanel::Construct::__anon7d96a7cb0102

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 386 · function

```
SCVarSelectionPanel::Construct::__anon7d96a7cb0102(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает *A < *B
```

<a id="sym-1027216"></a>

## SCVarSelectionPanel::HandleCVarSelected

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 417 · function

```
FReply SCVarSelectionPanel::HandleCVarSelected(const TSharedPtr<FString> CVar)
```

AST · строки 417–422

```
419 Вызывает OnCVarSelected.ExecuteIfBound(*CVar.Get())
421 Возвращает FReply::Handled()
```

<a id="sym-1027217"></a>

## SCVarSelectionPanel::GenerateCVarItemRow

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 425 · function

```
TSharedRef<ITableRow> SCVarSelectionPanel::GenerateCVarItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 425–447

```
427 Объявляет — FText ComposedTooltip = LOCTEXT("CVarSelectionMenuTooltip", "Select a Console Variable to add to the device profile");
429 Если (IConsoleVariable* Var = IConsoleManager::Get().FindConsoleVariable(**InItem))
431   Записывает в ComposedTooltip значение FText::Format(LOCTEXT("CVarSelectionMenuTooltipWithHelp", "{0}\n\n{1}"), ComposedTooltip, FText::FromString(Var->GetHelp()))
434 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SCVarSelectionPanel::HandleCVarSelected, InItem) .ContentPadding(DeviceProfilePropertyConstants::CVarSelectionMenuPadding) .ToolTipText(ComposedTooltip) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) ] ]
```

<a id="sym-1027218"></a>

## SCVarSelectionPanel::OnFilterTextChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 450 · function

```
void SCVarSelectionPanel::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 450–465

```
452 Объявляет — const FString CurrentFilterText = InFilterText.ToString();
455 Вызывает CVarsToDisplay.Empty()
456 Перебор — for(auto& NextCVar : AllAvailableCVars)
458   Если (CurrentFilterText.Len() == 0 || NextCVar->Contains(CurrentFilterText))
460     Вызывает CVarsToDisplay.Add(NextCVar)
464 Вызывает CVarListView->RequestListRefresh()
```

<a id="sym-1027219"></a>

## FDeviceProfileParentPropertyDetails::FDeviceProfileParentPropertyDetails

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 472 · function

```
FDeviceProfileParentPropertyDetails::FDeviceProfileParentPropertyDetails(IDetailLayoutBuilder * InDetailBuilder)
```

AST · строки 472–484

```
473 Инициализирует — : DetailBuilder(InDetailBuilder) , ActiveDeviceProfile(nullptr)
476 Записывает в ParentPropertyNameHandle значение DetailBuilder->GetProperty("BaseProfileName")
478 Объявляет — TArray<UObject*> OuterObjects;
479 Вызывает ParentPropertyNameHandle->GetOuterObjects(OuterObjects)
480 Если (OuterObjects.Num() == 1)
482   Записывает в ActiveDeviceProfile значение CastChecked<UDeviceProfile>(OuterObjects[0])
```

<a id="sym-1027220"></a>

## FDeviceProfileParentPropertyDetails::CreateParentPropertyView

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 487 · function

```
void FDeviceProfileParentPropertyDetails::CreateParentPropertyView()
```

AST · строки 487–606

```
489 Объявляет — UDeviceProfile* ParentProfile = ActiveDeviceProfile ? Cast<UDeviceProfile>(ActiveDeviceProfile->Parent) : nullptr;
490 Цикл с условием — while(ParentProfile != nullptr)
492   Вызывает ParentProfile->OnCVarsUpdated().BindSP(this, &FDeviceProfileParentPropertyDetails::OnParentPropertyChanged)
493   Записывает в ParentProfile значение Cast<UDeviceProfile>(ParentProfile->Parent)
496 Вызывает DetailBuilder->HideProperty(ParentPropertyNameHandle)
498 Объявляет — FString CurrentParentName;
499 Вызывает ParentPropertyNameHandle->GetValue(CurrentParentName)
501 Объявляет — IDetailCategoryBuilder& ParentDetailCategory = DetailBuilder->EditCategory("ParentDeviceProfile");
502 Объявляет — IDetailGroup& ParentNameGroup = ParentDetailCategory.AddGroup(TEXT("ParentProfileName"), LOCTEXT("ParentProfileOptionsGroupTitle", "Parent Profile Name"));
504 Операция — ParentNameGroup.HeaderRow() [ SNew(SBox) .Padding(DeviceProfilePropertyConstants::PropertyPadding) [ SNew(STextBlock) .Text(LOCTEXT("DeviceProfileSelectParentPropertyTitle", "Selected Parent:")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
515 Вызывает AvailableParentProfiles.Add(MakeShareable(new FString(LOCTEXT("NoParentSelection", "None").ToString())))
516 Если (ActiveDeviceProfile != nullptr)
518   Объявляет — TArray<UDeviceProfile*> AllPossibleParents;
519   Вызывает UDeviceProfileManager::Get().GetAllPossibleParentProfiles(ActiveDeviceProfile, AllPossibleParents)
521   Перебор — for(auto& NextProfile : AllPossibleParents)
523     Вызывает AvailableParentProfiles.Add(MakeShareable(new FString(NextProfile->GetName())))
528 Объявляет — FText ParentNameText = CurrentParentName.Len() > 0 ? FText::FromString(CurrentParentName) : LOCTEXT("NoParentSelection", "None");
529 Операция — ParentNameGroup.AddWidgetRow() [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&AvailableParentProfiles) .OnGenerateWidget(this, &FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentComboBoxGenarateWidget) .OnSelectionChanged(this, &FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentSelectionChanged) .Content() [ SNew(STextBlock) .Text(ParentNameText) ] ]
543 Если (ActiveDeviceProfile != nullptr && ActiveDeviceProfile->BaseProfileName.Len() > 0)
546   Объявляет — TArray<FString> DeviceProfileCVarNames;
547   Перебор — for (auto& NextActiveProfileCVar : ActiveDeviceProfile->CVars)
549     Объявляет — FString CVarName;
550     Объявляет — FString CVarValue;
551     Вызывает NextActiveProfileCVar.Split(TEXT("="), &CVarName, &CVarValue)
553     Вызывает DeviceProfileCVarNames.Add(CVarName)
556   Объявляет — TMap<FString, FString> ParentCVarInformation;
557   Вызывает ActiveDeviceProfile->GatherParentCVarInformationRecursively(ParentCVarInformation)
559   Объявляет — IDetailGroup* ParentCVarsGroup = nullptr;
561   Вызывает ParentCVarInformation.KeySort(TLess<>())
562   Перебор — for(auto& ParentCVar : ParentCVarInformation)
564     Объявляет — FString ParentCVarName;
565     Объявляет — FString ParentCVarValue;
566     Вызывает ParentCVar.Value.Split(TEXT("="), &ParentCVarName, &ParentCVarValue)
569     Объявляет — bool bDisplayCVar = DeviceProfileCVarNames.Find(ParentCVarName) == INDEX_NONE;
570     Если (bDisplayCVar)
572       Если (ParentCVarsGroup == nullptr)
574         Записывает в ParentCVarsGroup значение &ParentDetailCategory.AddGroup(TEXT("ParentProfileOptions"), LOCTEXT("ParentConsoleOptionsGroupTitle", "Parent Console Variables"))
576         Операция — ParentCVarsGroup->HeaderRow() [ SNew(SBox) .Padding(DeviceProfilePropertyConstants::PropertyPadding) [ SNew(STextBlock) .Text(LOCTEXT("DeviceProfileParentCVarsTitle", "Inherited Console Variables")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
588       Операция — ParentCVarsGroup->AddWidgetRow() .IsEnabled(true) .Visibility(EVisibility::Visible) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(ParentCVarName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(FText::FromString(ParentCVarValue)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1027221"></a>

## FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentSelectionChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 609 · function

```
void FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 609–615

```
611 Записывает в ActiveDeviceProfile->BaseProfileName значение *NewSelection.Get() == LOCTEXT("NoParentSelection", "None").ToString() ? TEXT("") : *NewSelection.Get()
613 Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-1027222"></a>

## FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentComboBoxGenarateWidget

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 618 · function

```
TSharedRef<SWidget> FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentComboBoxGenarateWidget(TSharedPtr<FString> InItem)
```

AST · строки 618–626

```
620 Возвращает SNew(SBox) .Padding(DeviceProfilePropertyConstants::CVarSelectionMenuPadding) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) ]
```

<a id="sym-1027223"></a>

## FDeviceProfileParentPropertyDetails::OnParentPropertyChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 629 · function

```
void FDeviceProfileParentPropertyDetails::OnParentPropertyChanged()
```

Передаёт управление DetailBuilder->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-1027224"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::FDeviceProfileConsoleVariablesPropertyDetails

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 639 · function

```
FDeviceProfileConsoleVariablesPropertyDetails::FDeviceProfileConsoleVariablesPropertyDetails(IDetailLayoutBuilder * InDetailBuilder)
```

AST · строки 639–643

```
640 Инициализирует — : DetailBuilder(InDetailBuilder)
642 Записывает в CVarsHandle значение DetailBuilder->GetProperty("CVars")
```

<a id="sym-1027225"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::CreateConsoleVariablesPropertyView

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 646 · function

```
void FDeviceProfileConsoleVariablesPropertyDetails::CreateConsoleVariablesPropertyView()
```

AST · строки 646–767

```
648 Объявляет — FSimpleDelegate OnCVarPropertyChangedDelegate = FSimpleDelegate::CreateSP(this, &FDeviceProfileConsoleVariablesPropertyDetails::OnCVarPropertyChanged);
649 Вызывает CVarsHandle->SetOnPropertyValueChanged(OnCVarPropertyChangedDelegate)
651 Вызывает DetailBuilder->HideProperty(CVarsHandle)
652 Объявляет — TSharedPtr<IPropertyHandleArray> CVarsArrayHandle = CVarsHandle->AsArray();
654 Объявляет — IDetailCategoryBuilder& CVarDetailCategory = DetailBuilder->EditCategory("ConsoleVariables");
656 Объявляет — uint32 CVarCount = 0;
657 Вызывает ensure(CVarsArrayHandle->GetNumElements(CVarCount) == FPropertyAccess::Success)
660 Объявляет — TMap<DeviceProfileCVarFormatHelper::ECVarGroup, TArray<TSharedRef<IPropertyHandle>>> CategoryPropertyMap;
663 Цикл — for (int32 CategoryIdx = 0; CategoryIdx < (int32)DeviceProfileCVarFormatHelper::Max_CVarCategories; CategoryIdx++)
665   Вызывает CategoryPropertyMap.FindOrAdd((DeviceProfileCVarFormatHelper::ECVarGroup)CategoryIdx)
668 Цикл — for (uint32 CVarPropertyIdx = 0; CVarPropertyIdx < CVarCount; CVarPropertyIdx++)
671   Объявляет — FString CVarValue;
672   Объявляет — TSharedRef<IPropertyHandle> CVarElementHandle = CVarsArrayHandle->GetElement(CVarPropertyIdx);
673   Вызывает ensure(CVarElementHandle->GetValue(CVarValue) == FPropertyAccess::Success)
676   Объявляет — const FString CVarName = CVarValue.Left(CVarValue.Find(TEXT("=")));
677   Объявляет — int32 CategoryEndIndex = CVarName.Find(TEXT("."));
679   Объявляет — FString CVarAbrv = CVarName.Left(CategoryEndIndex);
680   Объявляет — DeviceProfileCVarFormatHelper::ECVarGroup CVarCategory = DeviceProfileCVarFormatHelper::CategoryEnumFromPrefix(CVarAbrv);
682   Объявляет — TArray<TSharedRef<IPropertyHandle>>* CurrentPropertyCategoryGroup = CategoryPropertyMap.Find(CVarCategory);
683   Вызывает CurrentPropertyCategoryGroup->Add(CVarElementHandle)
688 Перебор — for (auto& Current : CategoryPropertyMap)
690   Объявляет — TArray<TSharedRef<IPropertyHandle>>& CurrentGroupsProperties = Current.Value;
691   Вызывает CurrentGroupsProperties.Sort([](const TSharedRef<IPropertyHandle>& A, const TSharedRef<IPropertyHandle>& B) { FString AVal; A->GetValue(AVal); FString BVal; B->GetValue(BVal); return AVal < BVal; })
700   Объявляет — const FText GroupName = DeviceProfileCVarFormatHelper::CategoryTextFromEnum(Current.Key);
702   Объявляет — FString CVarPrefix = DeviceProfileCVarFormatHelper::CategoryPrefixFromEnum(Current.Key);
703   Если (CVarPrefix.Len() > 0)
705     Обновляет CVarPrefix операцией += с TEXT(".")
709   Объявляет — IDetailGroup& CVarGroup = CVarDetailCategory.AddGroup(*GroupName.ToString(), GroupName);
710   Вызывает CVarDetailGroups.Add(GroupName.ToString(), &CVarGroup)
711   Операция — CVarGroup.HeaderRow() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(DeviceProfilePropertyConstants::PropertyPadding) .AutoWidth() [ SNew(STextBlock) .Text(GroupName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .Padding(DeviceProfilePropertyConstants::PropertyPadding) .AutoWidth() [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] .MenuContent() [ SNew(SCVarSelectionPanel, CVarPrefix) .OnCVarSelected(this, &FDeviceProfileConsoleVariablesPropertyDetails::HandleCVarAdded) ] ] + SHorizontalBox::Slot() .Padding(DeviceProfilePropertyConstants::PropertyPadding) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveAllFromGroup, (int32)Current.Key) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ]
760   Перебор — for (auto& Property : CurrentGroupsProperties)
762     Вызывает CreateRowWidgetForCVarProperty(Property, CVarGroup)
765   Вызывает CVarDetailCategory.InitiallyCollapsed(true)
```

<a id="sym-1027226"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::CreateConsoleVariablesPropertyView::__anon7d96a7cb0202

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 692 · function

```
FDeviceProfileConsoleVariablesPropertyDetails::CreateConsoleVariablesPropertyView::__anon7d96a7cb0202(const TSharedRef<IPropertyHandle>& A, const TSharedRef<IPropertyHandle>& B)
```

Лямбда AST · строки 692–698

```
691 Захват лямбды — []
693 Объявляет — FString AVal;
694 Вызывает A->GetValue(AVal)
695 Объявляет — FString BVal;
696 Вызывает B->GetValue(BVal)
697 Возвращает AVal < BVal
```

<a id="sym-1027227"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::CreateRowWidgetForCVarProperty

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 770 · function

```
void FDeviceProfileConsoleVariablesPropertyDetails::CreateRowWidgetForCVarProperty(TSharedPtr<IPropertyHandle> InProperty,IDetailGroup & InGroup) const
```

AST · строки 770–822

```
772 Объявляет — FString UnformattedCVar;
773 Вызывает ensure(InProperty->GetValue(UnformattedCVar) == FPropertyAccess::Success)
775 Объявляет — const int32 CVarNameValueSplitIdx = UnformattedCVar.Find(TEXT("="));
776 Вызывает ensure(CVarNameValueSplitIdx != INDEX_NONE)
777 Объявляет — const FString CVarName = UnformattedCVar.Left(CVarNameValueSplitIdx);
778 Объявляет — const FString CVarValueAsString = UnformattedCVar.Right(UnformattedCVar.Len() - (CVarNameValueSplitIdx + 1));
780 Объявляет — FText CVarHelp;
781 Если (IConsoleVariable* Var = IConsoleManager::Get().FindConsoleVariable(*CVarName))
783   Записывает в CVarHelp значение FText::FromString(Var->GetHelp())
786 Операция — InGroup.AddWidgetRow() .IsEnabled(true) .Visibility(EVisibility::Visible) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(CVarName)) .ToolTipText(CVarHelp) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(FText::FromString(CVarValueAsString)) .SelectAllTextWhenFocused(true) .OnTextCommitted(const_cast<FDeviceProfileConsoleVariablesPropertyDetails*>(this), &FDeviceProfileConsoleVariablesPropertyDetails::OnCVarValueCommited, InProperty) ] + SHorizontalBox::Slot() .Padding(DeviceProfilePropertyConstants::PropertyPadding) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(const_cast<FDeviceProfileConsoleVariablesPropertyDetails*>(this), &FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveCVarProperty, InProperty) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) ] ] ]
```

<a id="sym-1027228"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::HandleCVarAdded

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 825 · function

```
void FDeviceProfileConsoleVariablesPropertyDetails::HandleCVarAdded(const FString & SelectedCVar)
```

AST · строки 825–850

```
827 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*SelectedCVar))
829   Объявляет — const FString CompleteCVarString = FString::Printf(TEXT("%s=%s"), *SelectedCVar, *CVar->GetString());
831   Объявляет — TArray<void*> RawPtrs;
832   Вызывает CVarsHandle->AccessRawData(RawPtrs)
836   Вызывает CVarsHandle->NotifyPreChange()
837   Перебор — for (void* RawPtr : RawPtrs)
839     Объявляет — TArray<FString>& Array = *(TArray<FString>*)RawPtr;
841     Вызывает Array.Add(CompleteCVarString)
843   Вызывает CVarsHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
848   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1027229"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnCVarValueCommited

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 853 · function

```
void FDeviceProfileConsoleVariablesPropertyDetails::OnCVarValueCommited(const FText & CommentText,ETextCommit::Type CommitInfo,TSharedPtr<IPropertyHandle> CVarPropertyHandle)
```

AST · строки 853–875

```
855 Если (CVarPropertyHandle->IsValidHandle())
857   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = CVarPropertyHandle->GetParentHandle();
858   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
861   Объявляет — FString OldCompleteCVarValue;
862   Вызывает ensure(CVarPropertyHandle->GetValue(OldCompleteCVarValue) == FPropertyAccess::Success)
865   Объявляет — const FString CVarLHS = OldCompleteCVarValue.Left(OldCompleteCVarValue.Find(TEXT("=")));
866   Объявляет — const FString CVarRHS = CommentText.ToString();
868   Объявляет — FString NewCompleteCVar = FString::Printf(TEXT("%s=%s"), *CVarLHS, *CVarRHS);
870   Если (OldCompleteCVarValue!=NewCompleteCVar)
872     Вызывает CVarPropertyHandle->SetValue(NewCompleteCVar)
```

<a id="sym-1027230"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveCVarProperty

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 878 · function

```
FReply FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveCVarProperty(TSharedPtr<IPropertyHandle> CVarPropertyHandle)
```

AST · строки 878–891

```
880 Если (CVarPropertyHandle->IsValidHandle())
882   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = CVarPropertyHandle->GetParentHandle();
883   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
885   Вызывает ParentArrayHandle->DeleteItem(CVarPropertyHandle->GetIndexInArray())
888 Вызывает OnCVarPropertyChanged()
890 Возвращает FReply::Handled()
```

<a id="sym-1027231"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveAllFromGroup

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 894 · function

```
FReply FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveAllFromGroup(int32 CVarCategory)
```

AST · строки 894–924

```
896 Объявляет — const TSharedPtr<IPropertyHandleArray> CVarsArrayHandle = CVarsHandle->AsArray();
898 Объявляет — uint32 CVarCount = 0;
899 Вызывает ensure(CVarsArrayHandle->GetNumElements(CVarCount) == FPropertyAccess::Success)
901 Объявляет — FString CVarPrefix = DeviceProfileCVarFormatHelper::CategoryPrefixFromEnum((DeviceProfileCVarFormatHelper::ECVarGroup)CVarCategory);
903 Цикл — for (int32 CVarPropertyIdx = CVarCount-1; CVarPropertyIdx >= 0; CVarPropertyIdx--)
906   Объявляет — FString CVarValue;
907   Объявляет — TSharedRef<IPropertyHandle> CVarElementHandle = CVarsArrayHandle->GetElement(CVarPropertyIdx);
908   Вызывает ensure(CVarElementHandle->GetValue(CVarValue) == FPropertyAccess::Success)
911   Объявляет — const FString CVarName = CVarValue.Left(CVarValue.Find(TEXT("=")));
912   Объявляет — int32 CategoryEndIndex = CVarName.Find(TEXT("."));
914   Объявляет — FString CurrentCVarPrefix = CVarName.Left(CategoryEndIndex);
915   Если (CVarPrefix == CurrentCVarPrefix)
917     Вызывает CVarsArrayHandle->DeleteItem(CVarElementHandle->GetIndexInArray())
921 Вызывает OnCVarPropertyChanged()
923 Возвращает FReply::Handled()
```

<a id="sym-1027232"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnCVarPropertyChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.cpp, строка 927 · function

```
void FDeviceProfileConsoleVariablesPropertyDetails::OnCVarPropertyChanged()
```

Передаёт управление DetailBuilder->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 927–930

```
929 Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-1027233"></a>

## FDeviceProfileParentPropertyDetails::FDeviceProfileParentPropertyDetails

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 39 · prototype

```
FDeviceProfileParentPropertyDetails::FDeviceProfileParentPropertyDetails(IDetailLayoutBuilder * InDetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027219)

Комментарий исходника

```
Constructor for the parent property details view

@param InDetailsBuilder Where we are adding our property view to
```

<a id="sym-1027234"></a>

## FDeviceProfileParentPropertyDetails::CreateParentPropertyView

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 45 · prototype

```
void FDeviceProfileParentPropertyDetails::CreateParentPropertyView()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027220)

Комментарий исходника

```
Create the parent property view for the device profile
```

<a id="sym-1027235"></a>

## FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentComboBoxGenarateWidget

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 55 · prototype

```
TSharedRef<SWidget> FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentComboBoxGenarateWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027222)

Комментарий исходника

```
Select a parent Combo-box listings

@param InItem The prospective parent profile name we are creating a listing for
@return The slate widget with the listed profile name
```

<a id="sym-1027236"></a>

## FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentSelectionChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 63 · prototype

```
void FDeviceProfileParentPropertyDetails::HandleDeviceProfileParentSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027221)

Комментарий исходника

```
Handle a new parent profile being selected for the active device profile

@param NewSelection The name of the selected parent profile
@param SelectionInfo	The selection type information
```

<a id="sym-1027237"></a>

## FDeviceProfileParentPropertyDetails::OnParentPropertyChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 68 · prototype

```
void FDeviceProfileParentPropertyDetails::OnParentPropertyChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027223)

Комментарий исходника

```
Delegate used when the device profiles parent is updated from any source.
```

<a id="sym-1027238"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::FDeviceProfileConsoleVariablesPropertyDetails

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 103 · prototype

```
FDeviceProfileConsoleVariablesPropertyDetails::FDeviceProfileConsoleVariablesPropertyDetails(IDetailLayoutBuilder * InDetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027224)

Комментарий исходника

```
Constructor for the active profiles' console variables property details view

@param InDetailsBuilder Where we are adding our property view to
```

<a id="sym-1027239"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::CreateConsoleVariablesPropertyView

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 109 · prototype

```
void FDeviceProfileConsoleVariablesPropertyDetails::CreateConsoleVariablesPropertyView()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027225)

Комментарий исходника

```
Create the Console Variables property view for the device profile
```

<a id="sym-1027240"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::HandleCVarAdded

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 118 · prototype

```
void FDeviceProfileConsoleVariablesPropertyDetails::HandleCVarAdded(const FString & SelectedCVar)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027228)

Комментарий исходника

```
Action when a CVar has been selected for add to the device profile

@param SelectedCVar The CVar added
```

<a id="sym-1027241"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::CreateRowWidgetForCVarProperty

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 127 · prototype

```
void FDeviceProfileConsoleVariablesPropertyDetails::CreateRowWidgetForCVarProperty(TSharedPtr<IPropertyHandle> InProperty,IDetailGroup & InGroup) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027227)

Комментарий исходника

```
Action when a CVar has been selected for add to the device profile

@param InProperty The property handle of which we are creating a row for.
@param InGroup The group the property is to be listed under.
```

<a id="sym-1027242"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnCVarValueCommited

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 137 · prototype

```
void FDeviceProfileConsoleVariablesPropertyDetails::OnCVarValueCommited(const FText & NewValue,ETextCommit::Type CommitInfo,TSharedPtr<IPropertyHandle> CVarPropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027229)

Комментарий исходника

```
Action when a CVar has been updated on the device profile

@param NewValue The New value for the given CVar
@param CommitInfo Details of how the action was committed
@param CVarPropertyHandle The CVar property which has been updated
```

<a id="sym-1027243"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveCVarProperty

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 146 · prototype

```
FReply FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveCVarProperty(TSharedPtr<IPropertyHandle> InProperty)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027230)

Комментарий исходника

```
Action when a CVar has removed from the device profile

@param InProperty The property which has been removed from the profile
@return Whether the event was handled
```

<a id="sym-1027244"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveAllFromGroup

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 155 · prototype

```
FReply FDeviceProfileConsoleVariablesPropertyDetails::OnRemoveAllFromGroup(int32 CVarCategory)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027231)

Комментарий исходника

```
Action when a group of CVars have been removed from the device profile

@param CVarCategory - The category of the group all CVars have been removed for (@see ECVarGroup).
@return Whether the event was handled
```

<a id="sym-1027245"></a>

## FDeviceProfileConsoleVariablesPropertyDetails::OnCVarPropertyChanged

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 161 · prototype

```
void FDeviceProfileConsoleVariablesPropertyDetails::OnCVarPropertyChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027232)

Комментарий исходника

```
Delegate used when the console variables are updated from any source.
```

<a id="sym-1027246"></a>

## FDeviceProfileDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 192 · function

```
TSharedRef<IDetailCustomization> FDeviceProfileDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDeviceProfileDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает MakeShareable(new FDeviceProfileDetails)
```

<a id="sym-1027247"></a>

## FDeviceProfileDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DeviceProfileDetails.h, строка 201 · prototype

```
void FDeviceProfileDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027202)

<a id="sym-1027248"></a>

## FDialogueContextStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 63 · function

```
TSharedRef<IPropertyTypeCustomization> FDialogueContextStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FDialogueContextStructCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MakeShareable( new FDialogueContextStructCustomization )
```

<a id="sym-1027249"></a>

## FDialogueContextStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 68 · function

```
void FDialogueContextStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 68–92

```
70 Если ( StructPropertyHandle->IsValidHandle() )
72   Операция — HeaderRow [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("DialogueWaveDetails.HeaderBorder") ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SDialogueContextHeaderWidget, StructPropertyHandle, StructCustomizationUtils.GetThumbnailPool().ToSharedRef() ) ] ] ]
```

<a id="sym-1027250"></a>

## FDialogueContextStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 94 · function

```
void FDialogueContextStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 94–104

```
96 Если ( StructPropertyHandle->IsValidHandle() )
98   Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = StructPropertyHandle->GetChildHandle("Speaker");
99   Вызывает ChildBuilder.AddProperty(SpeakerPropertyHandle.ToSharedRef())
101   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = StructPropertyHandle->GetChildHandle("Targets");
102   Вызывает ChildBuilder.AddProperty(TargetsPropertyHandle.ToSharedRef())
```

<a id="sym-1027251"></a>

## SSpeakerDropDown::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 109 · function

```
SSpeakerDropDown::SLATE_BEGIN_ARGS(SSpeakerDropDown)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1027252"></a>

## SSpeakerDropDown::SLATE_END_ARGS

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 110 · prototype

```
SSpeakerDropDown::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1027253"></a>

## SSpeakerDropDown::Tick

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 113 · prototype

```
void SSpeakerDropDown::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027257)

<a id="sym-1027254"></a>

## SSpeakerDropDown::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 116 · prototype

```
void SSpeakerDropDown::OnSelectionChanged(TSharedPtr<UDialogueVoice * > Speaker,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027259)

<a id="sym-1027255"></a>

## SSpeakerDropDown::MakeComboButtonItemWidget

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 117 · prototype

```
TSharedRef<SWidget> SSpeakerDropDown::MakeComboButtonItemWidget(TSharedPtr<UDialogueVoice * > Speaker)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027260)

<a id="sym-1027256"></a>

## SSpeakerDropDown::Construct

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 126 · function

```
void SSpeakerDropDown::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedRef<FAssetThumbnailPool> & InAssetThumbnailPool)
```

AST · строки 126–170

```
128 Записывает в DialogueWaveParameterPropertyHandle значение InPropertyHandle
129 Записывает в AssetThumbnailPool значение InAssetThumbnailPool
131 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
132 Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
134 Объявляет — TSharedRef<SDialogueVoicePropertyEditor> SpeakerPropertyEditor = SNew( SDialogueVoicePropertyEditor, SpeakerPropertyHandle.ToSharedRef(), InAssetThumbnailPool ) .IsEditable(false) .ShouldCenterThumbnail(true);
139 Объявляет — FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
141 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ SAssignNew( ComboBox, SComboBox< TSharedPtr<UDialogueVoice*> > ) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OptionsSource( &OptionsSource ) .OnGenerateWidget( this, &SSpeakerDropDown::MakeComboButtonItemWidget ) .OnSelectionChanged( this, &SSpeakerDropDown::OnSelectionChanged ) [ SpeakerPropertyEditor ] ] +SVerticalBox::Slot() .Padding( 2.0f ) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( SpeakerPropertyEditor, &SDialogueVoicePropertyEditor::GetDialogueVoiceDescription ) ] ]
```

<a id="sym-1027257"></a>

## SSpeakerDropDown::Tick

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 172 · function

```
void SSpeakerDropDown::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 172–253

```
175 Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
176 Объявляет — const UDialogueWave* DialogueWave = NULL;
177 Если ( DialogueWavePropertyHandle->IsValidHandle() )
179   Объявляет — UObject* Object = NULL;
180   Вызывает DialogueWavePropertyHandle->GetValue(Object)
181   Записывает в DialogueWave значение Cast<UDialogueWave>(Object)
185 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
188 Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
189 Объявляет — const UDialogueVoice* Speaker = NULL;
191 Объявляет — UObject* Object = NULL;
192 Вызывает SpeakerPropertyHandle->GetValue(Object)
193 Записывает в Speaker значение Cast<UDialogueVoice>(Object)
197 Объявляет — TArray<UDialogueVoice*> UniqueSpeakers;
198 Если (DialogueWave)
200   Цикл — for(int32 i = 0; i < DialogueWave->ContextMappings.Num(); ++i)
202     Объявляет — bool bIsValidSpeaker = ( DialogueWave->ContextMappings[i].Context.Speaker != NULL );
204     Объявляет — bool bIsValidTargetSet = true;
205     Цикл — for(int32 j = 0; j < DialogueWave->ContextMappings[i].Context.Targets.Num(); ++j)
207       Записывает в bIsValidTargetSet значение ( DialogueWave->ContextMappings[i].Context.Targets[j] != NULL )
208       Если ( !bIsValidTargetSet )
210         Выходит из ближайшего цикла или switch — break;
214     Если (bIsValidSpeaker && bIsValidTargetSet)
216       Вызывает UniqueSpeakers.AddUnique( DialogueWave->ContextMappings[i].Context.Speaker )
222 Объявляет — bool bNeedsRefresh = false;
223 Если ( OptionsSource.Num() == UniqueSpeakers.Num() )
225   Цикл — for(int32 i = 0; i < UniqueSpeakers.Num(); ++i)
227     Если ( *(OptionsSource[i]) != UniqueSpeakers[i] )
229       Записывает в bNeedsRefresh значение true
230       Выходит из ближайшего цикла или switch — break;
234 Иначе
236   Записывает в bNeedsRefresh значение true
240 Если (bNeedsRefresh)
242   Вызывает OptionsSource.Empty()
243   Если (DialogueWave)
245     Цикл — for(int32 i = 0; i < UniqueSpeakers.Num(); ++i)
247       Вызывает OptionsSource.Add( MakeShareable( new UDialogueVoice*(UniqueSpeakers[i]) ) )
250   Вызывает ComboBox->ClearSelection()
251   Вызывает ComboBox->RefreshOptions()
```

<a id="sym-1027258"></a>

## FSpeakerMatcher::operator ()

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 258 · function

```
bool FSpeakerMatcher::operator ()(const FDialogueContextMapping & Mapping) const
```

Результат определяет оператор == для левого операнда Mapping.Context.Speaker и правого операнда Speaker.

AST · строки 258–261

```
260 Возвращает Mapping.Context.Speaker == Speaker
```

<a id="sym-1027259"></a>

## SSpeakerDropDown::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 264 · function

```
void SSpeakerDropDown::OnSelectionChanged(TSharedPtr<UDialogueVoice * > Speaker,ESelectInfo::Type SelectInfo)
```

AST · строки 264–282

```
266 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
267 Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
269 Объявляет — UDialogueVoice** SpeakerToChange = NULL;
271 Объявляет — TArray<void*> RawData;
272 Вызывает SpeakerPropertyHandle->AccessRawData(RawData)
273 Записывает в SpeakerToChange значение reinterpret_cast<UDialogueVoice**>(RawData[0])
276 Если ( SpeakerToChange && Speaker.IsValid() )
278   Вызывает SpeakerPropertyHandle->NotifyPreChange()
279   Записывает в *SpeakerToChange значение *Speaker
280   Вызывает SpeakerPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1027260"></a>

## SSpeakerDropDown::MakeComboButtonItemWidget

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 284 · function

```
TSharedRef<SWidget> SSpeakerDropDown::MakeComboButtonItemWidget(TSharedPtr<UDialogueVoice * > Speaker)
```

AST · строки 284–320

```
286 Объявляет — const uint32 ThumbnailSizeX = 64;
287 Объявляет — const uint32 ThumbnailSizeY = 64;
289 Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable( new FAssetThumbnail( *Speaker, ThumbnailSizeX, ThumbnailSizeY, AssetThumbnailPool ) );
291 Возвращает SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ SNew( SBox ) .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( static_cast<float>(ThumbnailSizeX) ) .HeightOverride( static_cast<float>(ThumbnailSizeY) ) [ AssetThumbnail->MakeThumbnailWidget() ] ] ] +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Text( ( Speaker.IsValid() && *Speaker ) ? FText::FromString((*Speaker)->GetDesc()) : LOCTEXT("None", "None") ) ]
```

<a id="sym-1027261"></a>

## STargetSetDropDown::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 327 · function

```
STargetSetDropDown::SLATE_BEGIN_ARGS(STargetSetDropDown)
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1027262"></a>

## STargetSetDropDown::SLATE_END_ARGS

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 328 · prototype

```
STargetSetDropDown::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1027263"></a>

## STargetSetDropDown::Tick

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 331 · prototype

```
void STargetSetDropDown::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027268)

<a id="sym-1027264"></a>

## STargetSetDropDown::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 334 · prototype

```
void STargetSetDropDown::OnSelectionChanged(TSharedPtr<FTargetSet> TargetSet,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027269)

<a id="sym-1027265"></a>

## STargetSetDropDown::GetPreferredWidthForWrapping

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 335 · prototype

```
float STargetSetDropDown::GetPreferredWidthForWrapping() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027270)

<a id="sym-1027266"></a>

## STargetSetDropDown::MakeComboButtonItemWidget

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 336 · prototype

```
TSharedRef<SWidget> STargetSetDropDown::MakeComboButtonItemWidget(TSharedPtr<FTargetSet> TargetSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1027267"></a>

## STargetSetDropDown::Construct

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 346 · function

```
void STargetSetDropDown::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedRef<FAssetThumbnailPool> & InAssetThumbnailPool)
```

AST · строки 346–394

```
348 Записывает в DialogueWaveParameterPropertyHandle значение InPropertyHandle
349 Записывает в AssetThumbnailPool значение InAssetThumbnailPool
351 Записывает в AllottedWidth значение 0.0f
353 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context") ;
354 Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets") ;
356 Объявляет — TSharedRef<STargetsSummaryWidget> TargetsSummaryWidget = SNew( STargetsSummaryWidget, TargetsPropertyHandle.ToSharedRef(), AssetThumbnailPool.ToSharedRef() ) .IsEditable(false) .WrapWidth( this, &STargetSetDropDown::GetPreferredWidthForWrapping);
361 Объявляет — FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
363 Операция — ChildSlot .HAlign(HAlign_Center) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ SAssignNew( ComboBox, SComboBox< TSharedPtr<FTargetSet> > ) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OptionsSource( &OptionsSource ) .OnGenerateWidget( this, &STargetSetDropDown::MakeComboButtonItemWidget ) .OnSelectionChanged( this, &STargetSetDropDown::OnSelectionChanged ) [ TargetsSummaryWidget ] ] +SVerticalBox::Slot() .Padding( 2.0f ) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( TargetsSummaryWidget, &STargetsSummaryWidget::GetDialogueVoiceDescription ) ] ]
```

<a id="sym-1027268"></a>

## STargetSetDropDown::Tick

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 396 · function

```
void STargetSetDropDown::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 396–490

```
398 Записывает в AllottedWidth значение AllottedGeometry.Size.X
401 Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
402 Объявляет — const UDialogueWave* DialogueWave = NULL;
403 Если ( DialogueWavePropertyHandle->IsValidHandle() )
405   Объявляет — UObject* Object = NULL;
406   Вызывает DialogueWavePropertyHandle->GetValue(Object)
407   Записывает в DialogueWave значение Cast<UDialogueWave>(Object)
411 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
414 Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
415 Объявляет — const UDialogueVoice* Speaker = NULL;
417 Объявляет — UObject* Object = NULL;
418 Вызывает SpeakerPropertyHandle->GetValue(Object)
419 Записывает в Speaker значение Cast<UDialogueVoice>(Object)
423 Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
424 Объявляет — FTargetSet* TargetSet = NULL;
426 Объявляет — TArray<void*> RawData;
427 Вызывает TargetsPropertyHandle->AccessRawData(RawData)
428 Записывает в TargetSet значение reinterpret_cast<FTargetSet*>(RawData[0])
432 Объявляет — TArray<FTargetSet> UniqueTargetSets;
433 Если ( DialogueWave && Speaker )
435   Цикл — for(int32 i = 0; i < DialogueWave->ContextMappings.Num(); ++i)
437     Если ( DialogueWave->ContextMappings[i].Context.Speaker == Speaker )
439       Объявляет — bool bIsValidTargetSet = true;
441       Цикл — for(int32 j = 0; j < DialogueWave->ContextMappings[i].Context.Targets.Num(); ++j)
443         Записывает в bIsValidTargetSet значение ( DialogueWave->ContextMappings[i].Context.Targets[j] != NULL )
444         Если ( !bIsValidTargetSet )
446           Выходит из ближайшего цикла или switch — break;
450       Если ( bIsValidTargetSet )
452         Вызывает UniqueTargetSets.AddUnique( DialogueWave->ContextMappings[i].Context.Targets )
459 Объявляет — bool bNeedsRefresh = false;
460 Если ( OptionsSource.Num() == UniqueTargetSets.Num() )
462   Цикл — for(int32 i = 0; i < UniqueTargetSets.Num(); ++i)
464     Если ( *(OptionsSource[i]) != UniqueTargetSets[i] )
466       Записывает в bNeedsRefresh значение true
467       Выходит из ближайшего цикла или switch — break;
471 Иначе
473   Записывает в bNeedsRefresh значение true
477 Если (bNeedsRefresh)
479   Вызывает OptionsSource.Empty()
480   Если (DialogueWave)
482     Цикл — for(int32 i = 0; i < UniqueTargetSets.Num(); ++i)
484       Вызывает OptionsSource.Add( MakeShareable( new FTargetSet(UniqueTargetSets[i]) ) )
487   Вызывает ComboBox->ClearSelection()
488   Вызывает ComboBox->RefreshOptions()
```

<a id="sym-1027269"></a>

## STargetSetDropDown::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 492 · function

```
void STargetSetDropDown::OnSelectionChanged(TSharedPtr<FTargetSet> TargetSet,ESelectInfo::Type SelectInfo)
```

AST · строки 492–510

```
494 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
495 Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
497 Объявляет — FTargetSet* TargetSetToChange = NULL;
499 Объявляет — TArray<void*> RawData;
500 Вызывает TargetsPropertyHandle->AccessRawData(RawData)
501 Записывает в TargetSetToChange значение reinterpret_cast<FTargetSet*>(RawData[0])
504 Если ( TargetSet.IsValid() )
506   Вызывает TargetsPropertyHandle->NotifyPreChange()
507   Записывает в *TargetSetToChange значение *TargetSet
508   Вызывает TargetsPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1027270"></a>

## STargetSetDropDown::GetPreferredWidthForWrapping

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 512 · function

```
float STargetSetDropDown::GetPreferredWidthForWrapping() const
```

AST · строки 512–515

```
514 Возвращает AllottedWidth
```

<a id="sym-1027271"></a>

## STargetSetDropDown::MakeComboButtonItemWidget

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 518 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> STargetSetDropDown::MakeComboButtonItemWidget(TSharedPtr<FTargetSet> TargetSet)
```

AST · строки 518–638

```
520 Объявляет — TSharedPtr<SWidget> Result;
522 Объявляет — const uint32 ThumbnailSizeX = 64;
523 Объявляет — const uint32 ThumbnailSizeY = 64;
525 Объявляет — FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
527 Если ( TargetSet->Num() > 1 )
529   Объявляет — const TSharedRef<SWrapBox> WrapBox = SNew( SWrapBox ) .PreferredSize( this, &STargetSetDropDown::GetPreferredWidthForWrapping );
533   Цикл — for(int32 i = 0; i < TargetSet->Num(); ++i)
535     Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable( new FAssetThumbnail( (*TargetSet)[i], ThumbnailSizeX, ThumbnailSizeY, AssetThumbnailPool ) );
537     Операция — WrapBox->AddSlot() .Padding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew( SBox ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( static_cast<float>(ThumbnailSizeX) ) .HeightOverride( static_cast<float>(ThumbnailSizeY) ) [ AssetThumbnail->MakeThumbnailWidget() ] ] ]
556   Записывает в Result значение SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ WrapBox ] +SVerticalBox::Slot() .Padding( 2.0f ) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( LOCTEXT("Multiple", "Multiple") ) ]
576 Иначе
576   Если ( TargetSet->Num() == 1 )
578     Объявляет — UDialogueVoice* Target = (*TargetSet)[0];
579     Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable( new FAssetThumbnail( Target, ThumbnailSizeX, ThumbnailSizeY, AssetThumbnailPool ) );
581     Операция — SAssignNew( Result, SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ SNew( SBox ) .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( static_cast<float>(ThumbnailSizeX) ) .HeightOverride( static_cast<float>(ThumbnailSizeY) ) [ AssetThumbnail->MakeThumbnailWidget() ] ] ] +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( Target ? FText::FromString(Target->GetDesc()) : LOCTEXT("None", "None") ) ]
611   Иначе
613     Операция — SAssignNew( Result, SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ SNew( SBox ) .WidthOverride( static_cast<float>(ThumbnailSizeX) ) .HeightOverride( static_cast<float>(ThumbnailSizeY) ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) ] +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( LOCTEXT( "NoTargets", "No One" ) ) ]
637 Возвращает Result.ToSharedRef()
```

<a id="sym-1027272"></a>

## SValidatedDialogueContextHeaderWidget::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 644 · function

```
SValidatedDialogueContextHeaderWidget::SLATE_BEGIN_ARGS(SValidatedDialogueContextHeaderWidget)
```

AST · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-1027273"></a>

## SValidatedDialogueContextHeaderWidget::SLATE_END_ARGS

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 645 · prototype

```
SValidatedDialogueContextHeaderWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1027274"></a>

## SValidatedDialogueContextHeaderWidget::Tick

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 648 · prototype

```
void SValidatedDialogueContextHeaderWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1027275"></a>

## SValidatedDialogueContextHeaderWidget::IsDialogueWaveValid

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 651 · prototype

```
bool SValidatedDialogueContextHeaderWidget::IsDialogueWaveValid() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027284)

<a id="sym-1027276"></a>

## SValidatedDialogueContextHeaderWidget::IsSpeakerValid

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 652 · prototype

```
bool SValidatedDialogueContextHeaderWidget::IsSpeakerValid() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027285)

<a id="sym-1027277"></a>

## SValidatedDialogueContextHeaderWidget::IsTargetSetValid

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 653 · prototype

```
bool SValidatedDialogueContextHeaderWidget::IsTargetSetValid() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027286)

<a id="sym-1027278"></a>

## SValidatedDialogueContextHeaderWidget::ShouldSpeakerDropDownBeEnabled

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 655 · prototype

```
bool SValidatedDialogueContextHeaderWidget::ShouldSpeakerDropDownBeEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027287)

<a id="sym-1027279"></a>

## SValidatedDialogueContextHeaderWidget::GetSpeakerErrorVisibility

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 656 · prototype

```
EVisibility SValidatedDialogueContextHeaderWidget::GetSpeakerErrorVisibility() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027288)

<a id="sym-1027280"></a>

## SValidatedDialogueContextHeaderWidget::ShouldTargetsDropDownBeEnabled

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 658 · prototype

```
bool SValidatedDialogueContextHeaderWidget::ShouldTargetsDropDownBeEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027289)

<a id="sym-1027281"></a>

## SValidatedDialogueContextHeaderWidget::GetTargetsErrorVisibility

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 659 · prototype

```
EVisibility SValidatedDialogueContextHeaderWidget::GetTargetsErrorVisibility() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027290)

<a id="sym-1027282"></a>

## SValidatedDialogueContextHeaderWidget::Construct

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 672 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SValidatedDialogueContextHeaderWidget::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedRef<FAssetThumbnailPool> & InAssetThumbnailPool)
```

AST · строки 672–834

```
674 Записывает в DialogueWaveParameterPropertyHandle значение InPropertyHandle
676 Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
677 Записывает в CurrentDialogueWave значение NULL
679 Объявляет — UObject* Object = NULL;
680 Вызывает DialogueWavePropertyHandle->GetValue(Object)
681 Записывает в CurrentDialogueWave значение Cast<UDialogueWave>(Object)
684 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
685 Если ( ContextPropertyHandle->IsValidHandle() )
687   Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
688   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
690   Операция — ChildSlot [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("DialogueWaveDetails.HeaderBorder") ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SAssignNew( ContextErrorHint, SErrorHint ) ] +SHorizontalBox::Slot() .AutoWidth() [ ContextPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] ] +SVerticalBox::Slot() .Padding( FMargin( 4.0f, 2.0f, 4.0f, 4.0f ) ) .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SAssignNew( SpeakerErrorHint, SErrorHint ) ] +SHorizontalBox::Slot() .AutoWidth() [ SpeakerPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew( SOverlay ) +SOverlay::Slot() [ SNew( SSpeakerDropDown, DialogueWaveParameterPropertyHandle.ToSharedRef(), InAssetThumbnailPool ) .IsEnabled( this, &SValidatedDialogueContextHeaderWidget::ShouldSpeakerDropDownBeEnabled ) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .Visibility( this, &SValidatedDialogueContextHeaderWidget::GetSpeakerErrorVisibility ) [ SAssignNew( SpeakerErrorText, SErrorText ) ] ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew( SImage ) .Image( FAppStyle::GetBrush("DialogueWaveDetails.SpeakerToTarget") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SAssignNew( TargetsErrorHint, SErrorHint ) ] +SHorizontalBox::Slot() .AutoWidth() [ TargetsPropertyHandle->CreatePropertyNameWidget( LOCTEXT("DirectedAt", "Directed At") ) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .FillHeight(1.0f) [ SNew( SOverlay ) +SOverlay::Slot() [ SNew( STargetSetDropDown, DialogueWaveParameterPropertyHandle.ToSharedRef(), InAssetThumbnailPool ) .IsEnabled( this, &SValidatedDialogueContextHeaderWidget::ShouldTargetsDropDownBeEnabled ) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .Visibility( this, &SValidatedDialogueContextHeaderWidget::GetTargetsErrorVisibility ) [ SAssignNew( TargetsErrorText, SErrorText ) ] ] ] ] ] ] ]
```

<a id="sym-1027283"></a>

## SValidatedDialogueContextHeaderWidget::Tick

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 838 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SValidatedDialogueContextHeaderWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 838–964

```
840 Если ( DialogueWaveParameterPropertyHandle.IsValid() && DialogueWaveParameterPropertyHandle->IsValidHandle() )
843   Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
844   Объявляет — const UDialogueWave* DialogueWave = NULL;
845   Если ( DialogueWavePropertyHandle.IsValid() && DialogueWavePropertyHandle->IsValidHandle() )
847     Объявляет — UObject* Object = NULL;
848     Вызывает DialogueWavePropertyHandle->GetValue(Object)
849     Записывает в DialogueWave значение Cast<UDialogueWave>(Object)
853   Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
856   Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
857   Объявляет — UDialogueVoice* Speaker = NULL;
858   Если ( SpeakerPropertyHandle.IsValid() && SpeakerPropertyHandle->IsValidHandle())
860     Объявляет — UObject* Object = NULL;
861     Вызывает SpeakerPropertyHandle->GetValue(Object)
862     Записывает в Speaker значение Cast<UDialogueVoice>(Object)
866   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
867   Объявляет — STargetSetDropDown::FTargetSet* TargetSet = NULL;
868   Если ( TargetsPropertyHandle.IsValid() && TargetsPropertyHandle->IsValidHandle())
870     Объявляет — TArray<void*> RawData;
871     Вызывает TargetsPropertyHandle->AccessRawData(RawData)
872     Записывает в TargetSet значение reinterpret_cast<STargetSetDropDown::FTargetSet*>(RawData[0])
875   Объявляет — bool bDidDialogueWaveChange = (CurrentDialogueWave != DialogueWave);
876   Если ( bDidDialogueWaveChange )
878     Записывает в CurrentDialogueWave значение DialogueWave
881     Объявляет — bool bSpeakerNeedsReset = true;
882     Объявляет — bool bTargetSetNeedsReset = true;
883     Если ( DialogueWave )
885       Цикл — for(int32 i = 0; i < DialogueWave->ContextMappings.Num(); ++i)
887         Если ( bSpeakerNeedsReset )
889           Записывает в bSpeakerNeedsReset значение ( DialogueWave->ContextMappings[i].Context.Speaker != Speaker )
892         Если ( bTargetSetNeedsReset && TargetSet )
894           Записывает в bTargetSetNeedsReset значение ( ToRawPtrTArrayUnsafe(DialogueWave->ContextMappings[i].Context.Targets) != *TargetSet )
897         Если ( !bSpeakerNeedsReset && !bTargetSetNeedsReset)
899           Выходит из ближайшего цикла или switch — break;
905     Если ( DialogueWave && DialogueWave->ContextMappings.Num() > 0)
908       Если ( bSpeakerNeedsReset && SpeakerPropertyHandle.IsValid() && SpeakerPropertyHandle->IsValidHandle() )
910         Объявляет — const UObject* Object = DialogueWave->ContextMappings[0].Context.Speaker;
911         Вызывает SpeakerPropertyHandle->SetValue( Object )
914       Если (bTargetSetNeedsReset)
917         Если ( TargetSet && TargetsPropertyHandle.IsValid() && TargetsPropertyHandle->IsValidHandle() )
919           Вызывает TargetsPropertyHandle->NotifyPreChange()
920           Записывает в *TargetSet значение DialogueWave->ContextMappings[0].Context.Targets
921           Вызывает TargetsPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
928 Если ( !IsDialogueWaveValid() )
930   Если ( ContextErrorHint.IsValid() )
930     Вызывает ContextErrorHint->SetError( LOCTEXT("InvalidDialogueWaveError", "Invalid dialogue wave.") )
932   Если ( SpeakerErrorHint.IsValid() )
932     Вызывает SpeakerErrorHint->SetError( FText::GetEmpty() )
933   Если ( SpeakerErrorText.IsValid() )
933     Вызывает SpeakerErrorText->SetError( LOCTEXT("SelectDialogueWaveError", "Select a valid dialogue wave.") )
934   Если ( TargetsErrorHint.IsValid() )
934     Вызывает TargetsErrorHint->SetError( FText::GetEmpty() )
935   Если ( TargetsErrorText.IsValid() )
935     Вызывает TargetsErrorText->SetError( LOCTEXT("SelectDialogueWaveError", "Select a valid dialogue wave.") )
937 Иначе
937   Если ( !IsSpeakerValid() )
939     Если ( ContextErrorHint.IsValid() )
939       Вызывает ContextErrorHint->SetError( FText::GetEmpty() )
941     Если ( SpeakerErrorHint.IsValid() )
941       Вызывает SpeakerErrorHint->SetError( LOCTEXT("InvalidSpeakerError", "Invalid speaker for dialogue wave.") )
942     Если ( SpeakerErrorText.IsValid() )
942       Вызывает SpeakerErrorText->SetError( FText::GetEmpty() )
943     Если ( TargetsErrorHint.IsValid() )
943       Вызывает TargetsErrorHint->SetError( FText::GetEmpty() )
944     Если ( TargetsErrorText.IsValid() )
944       Вызывает TargetsErrorText->SetError( LOCTEXT("SelectSpeakerError", "Select a valid speaker.") )
946   Иначе
946     Если ( !IsTargetSetValid() )
948       Если ( ContextErrorHint.IsValid() )
948         Вызывает ContextErrorHint->SetError( FText::GetEmpty() )
950       Если ( SpeakerErrorHint.IsValid() )
950         Вызывает SpeakerErrorHint->SetError( FText::GetEmpty() )
951       Если ( SpeakerErrorText.IsValid() )
951         Вызывает SpeakerErrorText->SetError( FText::GetEmpty() )
952       Если ( TargetsErrorHint.IsValid() )
952         Вызывает TargetsErrorHint->SetError( LOCTEXT("SelectTargetsError", "Select a valid target set.") )
953       Если ( TargetsErrorText.IsValid() )
953         Вызывает TargetsErrorText->SetError( FText::GetEmpty() )
955     Иначе
957       Если ( ContextErrorHint.IsValid() )
957         Вызывает ContextErrorHint->SetError( FText::GetEmpty() )
959       Если ( SpeakerErrorHint.IsValid() )
959         Вызывает SpeakerErrorHint->SetError( FText::GetEmpty() )
960       Если ( SpeakerErrorText.IsValid() )
960         Вызывает SpeakerErrorText->SetError( FText::GetEmpty() )
961       Если ( TargetsErrorHint.IsValid() )
961         Вызывает TargetsErrorHint->SetError( FText::GetEmpty() )
962       Если ( TargetsErrorText.IsValid() )
962         Вызывает TargetsErrorText->SetError( FText::GetEmpty() )
```

<a id="sym-1027284"></a>

## SValidatedDialogueContextHeaderWidget::IsDialogueWaveValid

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 966 · function

```
bool SValidatedDialogueContextHeaderWidget::IsDialogueWaveValid() const
```

AST · строки 966–979

```
968 Объявляет — const UDialogueWave* DialogueWave = NULL;
970 Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
971 Если ( DialogueWavePropertyHandle->IsValidHandle() )
973   Объявляет — UObject* Object = NULL;
974   Вызывает DialogueWavePropertyHandle->GetValue(Object)
975   Записывает в DialogueWave значение Cast<UDialogueWave>(Object)
978 Возвращает DialogueWave != NULL && DialogueWave->ContextMappings.Num() > 0
```

<a id="sym-1027285"></a>

## SValidatedDialogueContextHeaderWidget::IsSpeakerValid

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 981 · function

```
bool SValidatedDialogueContextHeaderWidget::IsSpeakerValid() const
```

AST · строки 981–1011

```
983 Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
984 Объявляет — const UDialogueWave* DialogueWave = NULL;
986 Объявляет — UObject* Object = NULL;
987 Вызывает DialogueWavePropertyHandle->GetValue(Object)
988 Записывает в DialogueWave значение Cast<UDialogueWave>(Object)
991 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
992 Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
993 Объявляет — const UDialogueVoice* Speaker = NULL;
995 Объявляет — UObject* Object = NULL;
996 Вызывает SpeakerPropertyHandle->GetValue(Object)
997 Записывает в Speaker значение Cast<UDialogueVoice>(Object)
1000 Объявляет — bool bSpeakerIsValid = false;
1001 Если ( DialogueWave )
1003   Объявляет — FSpeakerMatcher SpeakerMatcher = { Speaker };
1004   Если (DialogueWave->ContextMappings.IndexOfByPredicate(SpeakerMatcher) != INDEX_NONE)
1006     Записывает в bSpeakerIsValid значение true
1010 Возвращает bSpeakerIsValid
```

<a id="sym-1027286"></a>

## SValidatedDialogueContextHeaderWidget::IsTargetSetValid

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1013 · function

```
bool SValidatedDialogueContextHeaderWidget::IsTargetSetValid() const
```

AST · строки 1013–1032

```
1015 Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("DialogueWave");
1016 Объявляет — const UDialogueWave* DialogueWave = NULL;
1018 Объявляет — UObject* Object = NULL;
1019 Вызывает DialogueWavePropertyHandle->GetValue(Object)
1020 Записывает в DialogueWave значение Cast<UDialogueWave>(Object)
1023 Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = DialogueWaveParameterPropertyHandle->GetChildHandle("Context");
1024 Объявляет — const FDialogueContext* DialogueContext = NULL;
1026 Объявляет — TArray<void*> RawData;
1027 Вызывает ContextPropertyHandle->AccessRawData(RawData)
1028 Записывает в DialogueContext значение reinterpret_cast<FDialogueContext*>(RawData[0])
1031 Возвращает DialogueWave && DialogueContext && DialogueWave->SupportsContext(*DialogueContext)
```

<a id="sym-1027287"></a>

## SValidatedDialogueContextHeaderWidget::ShouldSpeakerDropDownBeEnabled

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1034 · function

```
bool SValidatedDialogueContextHeaderWidget::ShouldSpeakerDropDownBeEnabled() const
```

Возвращает результат IsDialogueWaveValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1037

```
1036 Возвращает IsDialogueWaveValid()
```

<a id="sym-1027288"></a>

## SValidatedDialogueContextHeaderWidget::GetSpeakerErrorVisibility

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1039 · function

```
EVisibility SValidatedDialogueContextHeaderWidget::GetSpeakerErrorVisibility() const
```

AST · строки 1039–1042

```
1041 Возвращает SpeakerErrorText.IsValid() && SpeakerErrorText->HasError() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027289"></a>

## SValidatedDialogueContextHeaderWidget::ShouldTargetsDropDownBeEnabled

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1044 · function

```
bool SValidatedDialogueContextHeaderWidget::ShouldTargetsDropDownBeEnabled() const
```

Возвращает результат IsSpeakerValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1047

```
1046 Возвращает IsSpeakerValid()
```

<a id="sym-1027290"></a>

## SValidatedDialogueContextHeaderWidget::GetTargetsErrorVisibility

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1049 · function

```
EVisibility SValidatedDialogueContextHeaderWidget::GetTargetsErrorVisibility() const
```

AST · строки 1049–1052

```
1051 Возвращает TargetsErrorText.IsValid() && TargetsErrorText->HasError() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027291"></a>

## FDialogueWaveParameterStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1054 · function

```
TSharedRef<IPropertyTypeCustomization> FDialogueWaveParameterStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FDialogueWaveParameterStructCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает MakeShareable( new FDialogueWaveParameterStructCustomization )
```

<a id="sym-1027292"></a>

## FDialogueWaveParameterStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1059 · function

```
void FDialogueWaveParameterStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1059–1061

```
1060 Пустое тело функции.
```

<a id="sym-1027293"></a>

## FDialogueWaveParameterStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.cpp, строка 1063 · function

```
void FDialogueWaveParameterStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1063–1076

```
1065 Если ( StructPropertyHandle->IsValidHandle() )
1067   Объявляет — const TSharedPtr<IPropertyHandle> DialogueWavePropertyHandle = StructPropertyHandle->GetChildHandle("DialogueWave");
1068   Вызывает ChildBuilder.AddProperty(DialogueWavePropertyHandle.ToSharedRef())
1070   Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = StructPropertyHandle->GetChildHandle("Context");
1071   Операция — ChildBuilder.AddCustomRow( ContextPropertyHandle->GetPropertyDisplayName() ) [ SNew( SValidatedDialogueContextHeaderWidget, StructPropertyHandle, StructCustomizationUtils.GetThumbnailPool().ToSharedRef() ) ]
```

<a id="sym-1027294"></a>

## FDialogueContextStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDialogueContextStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027248)

Комментарий исходника

```
@return A new instance of this class
```

<a id="sym-1027295"></a>

## FDialogueContextStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.h, строка 17 · prototype

```
void FDialogueContextStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027249)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-1027296"></a>

## FDialogueContextStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.h, строка 18 · prototype

```
void FDialogueContextStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027250)

<a id="sym-1027297"></a>

## FDialogueWaveParameterStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.h, строка 26 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDialogueWaveParameterStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027291)

Комментарий исходника

```
@return A new instance of this class
```

<a id="sym-1027298"></a>

## FDialogueWaveParameterStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.h, строка 29 · prototype

```
void FDialogueWaveParameterStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027292)

Комментарий исходника

```
IPropertyTypeCustomization interface begin
```

<a id="sym-1027299"></a>

## FDialogueWaveParameterStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DialogueStructsCustomizations.h, строка 30 · prototype

```
void FDialogueWaveParameterStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027293)

<a id="sym-1027300"></a>

## FDialogueContextMappingNodeBuilder::FDialogueContextMappingNodeBuilder

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 47 · function

```
FDialogueContextMappingNodeBuilder::FDialogueContextMappingNodeBuilder(IDetailLayoutBuilder * InDetailLayoutBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 47–54

```
48 Инициализирует — : DetailLayoutBuilder(InDetailLayoutBuilder) , ContextMappingPropertyHandle(InPropertyHandle) , LocalizationKeyFormatPropertyHandle(ContextMappingPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDialogueContextMapping, LocalizationKeyFormat))) , LastLocalizationKeyErrorUpdateTimestamp(0.0)
53 Вызывает check(LocalizationKeyFormatPropertyHandle.IsValid())
```

<a id="sym-1027301"></a>

## FDialogueContextMappingNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 56 · function

```
void FDialogueContextMappingNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 56–99

```
58 Если (ContextMappingPropertyHandle->IsValidHandle())
60   Объявляет — const TSharedPtr<IPropertyHandle> ContextPropertyHandle = ContextMappingPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDialogueContextMapping, Context));
61   Если (ContextPropertyHandle->IsValidHandle())
63     Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDialogueContext, Speaker));
64     Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDialogueContext, Targets));
66     Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = ContextMappingPropertyHandle->GetParentHandle();
67     Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
69     Объявляет — uint32 ContextCount;
70     Вызывает ParentArrayHandle->GetNumElements(ContextCount)
72     Объявляет — TSharedRef<SWidget> ClearButton = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FDialogueContextMappingNodeBuilder::RemoveContextButton_OnClick), ContextCount > 1 ? LOCTEXT("RemoveContextToolTip", "Remove context.") : LOCTEXT("RemoveContextDisabledToolTip", "Cannot remove context - a dialogue wave must have at least one context."), ContextCount > 1);
76     Операция — NodeRow [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DialogueWaveDetails.HeaderBorder")) [ SNew(SDialogueContextHeaderWidget, ContextPropertyHandle.ToSharedRef(), DetailLayoutBuilder->GetThumbnailPool().ToSharedRef()) ] ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ClearButton ] ]
```

<a id="sym-1027302"></a>

## FDialogueContextMappingNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 101 · function

```
void FDialogueContextMappingNodeBuilder::Tick(float DeltaTime)
```

AST · строки 101–108

```
103 Объявляет — const double CurrentTime = FSlateApplication::Get().GetCurrentTime();
104 Если ((CurrentTime - LastLocalizationKeyErrorUpdateTimestamp) >= 1.0)
106   Вызывает LocalizationKeyFormatEditableText_UpdateErrorText()
```

<a id="sym-1027303"></a>

## FDialogueContextMappingNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 110 · function

```
void FDialogueContextMappingNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 110–153

```
112 Если (ContextMappingPropertyHandle->IsValidHandle())
114   Объявляет — const TSharedPtr<IPropertyHandle> SoundWavePropertyHandle = ContextMappingPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDialogueContextMapping, SoundWave));
115   Вызывает ChildrenBuilder.AddProperty(SoundWavePropertyHandle.ToSharedRef())
117   Операция — ChildrenBuilder.AddCustomRow(LocalizationKeyFormatPropertyHandle->GetPropertyDisplayName()) .NameContent() [ LocalizationKeyFormatPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(LocalizationKeyFormatEditableText, SEditableTextBox) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_GetText) .ToolTipText(LocalizationKeyFormatPropertyHandle->GetToolTipText()) .OnTextCommitted(this, &FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_OnTextCommitted) .IsReadOnly(this, &FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_IsReadyOnly) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 30.0f, 0.0f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &FDialogueContextMappingNodeBuilder::LocalizationKey_GetText) .ToolTipText(LOCTEXT("LocalizationKeyToolTipText", "The localization key used by this context.")) ] ]
151   Вызывает LocalizationKeyFormatEditableText_UpdateErrorText()
```

<a id="sym-1027304"></a>

## FDialogueContextMappingNodeBuilder::RemoveContextButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 155 · function

```
void FDialogueContextMappingNodeBuilder::RemoveContextButton_OnClick()
```

AST · строки 155–170

```
157 Если (ContextMappingPropertyHandle->IsValidHandle())
159   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = ContextMappingPropertyHandle->GetParentHandle();
160   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
162   Объявляет — uint32 ContextCount;
163   Вызывает ParentArrayHandle->GetNumElements(ContextCount)
164   Если (ContextCount != 1)
166     Вызывает ParentArrayHandle->DeleteItem(ContextMappingPropertyHandle->GetIndexInArray())
167     Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1027305"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_GetText

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 172 · function

```
FText FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_GetText() const
```

AST · строки 172–184

```
174 Если (LocalizationKeyFormatPropertyHandle->IsValidHandle())
176   Объявляет — FString ValueStr;
177   Если (LocalizationKeyFormatPropertyHandle->GetValue(ValueStr) == FPropertyAccess::Success)
179     Возвращает FText::FromString(MoveTemp(ValueStr))
183 Возвращает FText::GetEmpty()
```

<a id="sym-1027306"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_OnTextCommitted

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 186 · function

```
void FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_OnTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 186–192

```
188 Если (LocalizationKeyFormatPropertyHandle->IsValidHandle())
190   Вызывает LocalizationKeyFormatPropertyHandle->SetValue(InNewText.ToString())
```

<a id="sym-1027307"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_IsReadyOnly

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 194 · function

```
bool FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_IsReadyOnly() const
```

AST · строки 194–197

```
196 Возвращает !LocalizationKeyFormatPropertyHandle->IsValidHandle() || LocalizationKeyFormatPropertyHandle->IsEditConst()
```

<a id="sym-1027308"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_UpdateErrorText

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 199 · function

```
void FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_UpdateErrorText()
```

AST · строки 199–263

```
201 Если (LocalizationKeyFormatEditableText.IsValid())
203   Записывает в LastLocalizationKeyErrorUpdateTimestamp значение FSlateApplication::Get().GetCurrentTime()
205   Объявляет — FText NewLocalizationKeyErrorMsg;
208   Объявляет — const TArray<TWeakObjectPtr<UObject>>& RootObjects = DetailLayoutBuilder->GetSelectedObjects();
209   Если (RootObjects.Num() == 1)
211     Объявляет — auto DialogueWave = Cast<const UDialogueWave>(RootObjects[0].Get());
212     Если (DialogueWave && ContextMappingPropertyHandle->IsValidHandle())
214       Объявляет — TArray<const void*> RawData;
215       Вызывает ContextMappingPropertyHandle->AccessRawData(RawData)
216       Вызывает check(RawData.Num() == 1)
218       Объявляет — auto ContextMappingPtr = static_cast<const FDialogueContextMapping*>(RawData[0]);
219       Объявляет — const FString OurLocalizationKey = (ContextMappingPtr) ? DialogueWave->GetContextLocalizationKey(*ContextMappingPtr) : FString();
221       Объявляет — bool bIsDuplicate = false;
222       Если (ContextMappingPropertyHandle->IsValidHandle())
224         Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = ContextMappingPropertyHandle->GetParentHandle();
225         Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
227         Объявляет — uint32 ContextCount = 0;
228         Вызывает ParentArrayHandle->GetNumElements(ContextCount)
229         Цикл — for (uint32 j = 0; j < ContextCount && !bIsDuplicate; ++j)
231           Если (ContextMappingPropertyHandle->GetIndexInArray() == j)
233             Переходит к следующей итерации — continue;
236           Объявляет — const TSharedPtr<IPropertyHandle> OtherContextMappingPropertyHandle = ParentArrayHandle->GetElement(j);
238           Объявляет — TArray<const void*> OtherRawData;
239           Вызывает OtherContextMappingPropertyHandle->AccessRawData(OtherRawData)
240           Вызывает check(OtherRawData.Num() == 1)
242           Объявляет — auto OtherContextMappingPtr = static_cast<const FDialogueContextMapping*>(OtherRawData[0]);
243           Объявляет — const FString OtherLocalizationKey = (OtherContextMappingPtr) ? DialogueWave->GetContextLocalizationKey(*OtherContextMappingPtr) : FString();
245           Записывает в bIsDuplicate значение OurLocalizationKey.Equals(OtherLocalizationKey, ESearchCase::CaseSensitive)
249       Если (bIsDuplicate)
251         Записывает в NewLocalizationKeyErrorMsg значение LOCTEXT("LocKeyDuplicationError", "The localization key for this context is being used on more than one context. Please ensure that each context has a unique localization key.")
256   Если (!NewLocalizationKeyErrorMsg.ToString().Equals(LocalizationKeyErrorMsg.ToString(), ESearchCase::CaseSensitive))
259     Записывает в LocalizationKeyErrorMsg значение NewLocalizationKeyErrorMsg
260     Вызывает LocalizationKeyFormatEditableText->SetError(LocalizationKeyErrorMsg)
```

<a id="sym-1027309"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKey_GetText

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 265 · function

```
FText FDialogueContextMappingNodeBuilder::LocalizationKey_GetText() const
```

AST · строки 265–286

```
267 Объявляет — const TArray<TWeakObjectPtr<UObject>>& RootObjects = DetailLayoutBuilder->GetSelectedObjects();
268 Если (RootObjects.Num() == 1)
270   Объявляет — auto DialogueWave = Cast<const UDialogueWave>(RootObjects[0].Get());
271   Если (DialogueWave && ContextMappingPropertyHandle->IsValidHandle())
273     Объявляет — TArray<const void*> RawData;
274     Вызывает ContextMappingPropertyHandle->AccessRawData(RawData)
275     Вызывает check(RawData.Num() == 1)
277     Объявляет — auto ContextMappingPtr = static_cast<const FDialogueContextMapping*>(RawData[0]);
278     Если (ContextMappingPtr)
280       Возвращает FText::FromString(DialogueWave->GetContextLocalizationKey(*ContextMappingPtr))
285 Возвращает FText::GetEmpty()
```

<a id="sym-1027310"></a>

## FDialogueWaveDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 288 · function

```
TSharedRef<IDetailCustomization> FDialogueWaveDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDialogueWaveDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает MakeShareable(new FDialogueWaveDetails)
```

<a id="sym-1027311"></a>

## FDialogueWaveDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 293 · function

```
void FDialogueWaveDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 293–329

```
295 Записывает в DetailLayoutBuilder значение &DetailBuilder
297 Объявляет — IDetailCategoryBuilder& ContextMappingsDetailCategoryBuilder = DetailBuilder.EditCategory("DialogueContexts", FText::GetEmpty(), ECategoryPriority::Important);
300 Операция — ContextMappingsDetailCategoryBuilder.AddCustomRow(LOCTEXT("AddDialogueContext", "Add Dialogue Context")) [ SNew(SBox) .Padding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SButton) .Text(LOCTEXT("AddDialogueContext", "Add Dialogue Context")) .ToolTipText(LOCTEXT("AddDialogueContextToolTip", "Adds a new context for dialogue based on speakers, those spoken to, and the associated soundwave.")) .OnClicked(FOnClicked::CreateSP(this, &FDialogueWaveDetails::AddDialogueContextMapping_OnClicked)) ] ]
315 Объявляет — const TSharedPtr<IPropertyHandle> ContextMappingsPropertyHandle = DetailLayoutBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UDialogueWave, ContextMappings), UDialogueWave::StaticClass());
316 Вызывает ContextMappingsPropertyHandle->MarkHiddenByCustomization()
318 Объявляет — const TSharedPtr<IPropertyHandleArray> ContextMappingsPropertyArrayHandle = ContextMappingsPropertyHandle->AsArray();
320 Объявляет — uint32 DialogueContextMappingCount;
321 Вызывает ContextMappingsPropertyArrayHandle->GetNumElements(DialogueContextMappingCount)
322 Цикл — for (uint32 j = 0; j < DialogueContextMappingCount; ++j)
324   Объявляет — const TSharedPtr<IPropertyHandle> ChildContextMappingPropertyHandle = ContextMappingsPropertyArrayHandle->GetElement(j);
326   Объявляет — const TSharedRef<FDialogueContextMappingNodeBuilder> DialogueContextMapping = MakeShareable(new FDialogueContextMappingNodeBuilder(DetailLayoutBuilder, ChildContextMappingPropertyHandle));
327   Вызывает ContextMappingsDetailCategoryBuilder.AddCustomBuilder(DialogueContextMapping)
```

<a id="sym-1027312"></a>

## FDialogueWaveDetails::AddDialogueContextMapping_OnClicked

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.cpp, строка 331 · function

```
FReply FDialogueWaveDetails::AddDialogueContextMapping_OnClicked()
```

AST · строки 331–340

```
333 Объявляет — const TSharedPtr<IPropertyHandle> ContextMappingsPropertyHandle = DetailLayoutBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UDialogueWave, ContextMappings), UDialogueWave::StaticClass());
334 Объявляет — const TSharedPtr<IPropertyHandleArray> ContextMappingsPropertyArrayHandle = ContextMappingsPropertyHandle->AsArray();
335 Вызывает ContextMappingsPropertyArrayHandle->AddItem()
337 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
339 Возвращает FReply::Handled()
```

<a id="sym-1027313"></a>

## FDialogueContextMappingNodeBuilder::FDialogueContextMappingNodeBuilder

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 24 · prototype

```
FDialogueContextMappingNodeBuilder::FDialogueContextMappingNodeBuilder(IDetailLayoutBuilder * InDetailLayoutBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027300)

<a id="sym-1027314"></a>

## FDialogueContextMappingNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 27 · function

```
void FDialogueContextMappingNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1027315"></a>

## FDialogueContextMappingNodeBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 28 · function

```
bool FDialogueContextMappingNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1027316"></a>

## FDialogueContextMappingNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 29 · prototype

```
void FDialogueContextMappingNodeBuilder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027302)

<a id="sym-1027317"></a>

## FDialogueContextMappingNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 30 · prototype

```
void FDialogueContextMappingNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027301)

<a id="sym-1027318"></a>

## FDialogueContextMappingNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 31 · prototype

```
void FDialogueContextMappingNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027303)

<a id="sym-1027319"></a>

## FDialogueContextMappingNodeBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 32 · function

```
bool FDialogueContextMappingNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1027320"></a>

## FDialogueContextMappingNodeBuilder::GetName

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 33 · function

```
FName FDialogueContextMappingNodeBuilder::GetName() const
```

AST · строки 33–33

```
33 Возвращает NAME_None
```

<a id="sym-1027321"></a>

## FDialogueContextMappingNodeBuilder::RemoveContextButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 36 · prototype

```
void FDialogueContextMappingNodeBuilder::RemoveContextButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027304)

<a id="sym-1027322"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_GetText

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 38 · prototype

```
FText FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_GetText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027305)

<a id="sym-1027323"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_OnTextCommitted

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 39 · prototype

```
void FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_OnTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027306)

<a id="sym-1027324"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_IsReadyOnly

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 40 · prototype

```
bool FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_IsReadyOnly() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027307)

<a id="sym-1027325"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_UpdateErrorText

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 41 · prototype

```
void FDialogueContextMappingNodeBuilder::LocalizationKeyFormatEditableText_UpdateErrorText()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027308)

<a id="sym-1027326"></a>

## FDialogueContextMappingNodeBuilder::LocalizationKey_GetText

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 43 · prototype

```
FText FDialogueContextMappingNodeBuilder::LocalizationKey_GetText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027309)

<a id="sym-1027327"></a>

## FDialogueWaveDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 72 · prototype

```
TSharedRef<IDetailCustomization> FDialogueWaveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027310)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027328"></a>

## FDialogueWaveDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 75 · prototype

```
void FDialogueWaveDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027311)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-1027329"></a>

## FDialogueWaveDetails::AddDialogueContextMapping_OnClicked

Source/Editor/DetailCustomizations/Private/DialogueWaveDetails.h, строка 78 · prototype

```
FReply FDialogueWaveDetails::AddDialogueContextMapping_OnClicked()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027312)

<a id="sym-1027330"></a>

## SDialogueVoicePropertyEditor::Construct

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDialogueVoicePropertyEditor::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedRef<FAssetThumbnailPool> & InAssetThumbnailPool)
```

AST · строки 58–208

```
60 Записывает в DialogueVoicePropertyHandle значение InPropertyHandle
61 Записывает в AssetThumbnailPool значение InAssetThumbnailPool
62 Записывает в IsEditable значение InArgs._IsEditable
63 Записывает в OnShouldFilterAsset значение InArgs._OnShouldFilterAsset
65 Если ( DialogueVoicePropertyHandle->IsValidHandle() )
67   Объявляет — const UDialogueVoice* DialogueVoice = NULL;
68   Если ( DialogueVoicePropertyHandle->IsValidHandle() )
70     Объявляет — UObject* Object = NULL;
71     Вызывает DialogueVoicePropertyHandle->GetValue(Object)
72     Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
75   Объявляет — const uint32 ThumbnailSizeX = 64;
76   Объявляет — const uint32 ThumbnailSizeY = 64;
77   Записывает в AssetThumbnail значение MakeShareable( new FAssetThumbnail( DialogueVoice, ThumbnailSizeX, ThumbnailSizeY, AssetThumbnailPool ) )
79   Объявляет — TSharedRef<SWidget> AssetWidget = SNew( SAssetDropTarget ) .ToolTipText( this, &SDialogueVoicePropertyEditor::OnGetToolTip ) .OnAreAssetsAcceptableForDrop( this, &SDialogueVoicePropertyEditor::OnIsAssetAcceptableForDrop ) .OnAssetsDropped( this, &SDialogueVoicePropertyEditor::OnAssetDropped ) [ SNew( SBox ) .WidthOverride( static_cast<float>(ThumbnailSizeX) ) .HeightOverride( static_cast<float>(ThumbnailSizeY) ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ AssetThumbnail->MakeThumbnailWidget() ] ];
96   Если (IsEditable)
98     Объявляет — const TSharedRef<SWidget> UseButton = PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP( this, &SDialogueVoicePropertyEditor::OnUseSelectedDialogueVoice ) );
99     Вызывает UseButton->SetEnabled( TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateSP( this, &SDialogueVoicePropertyEditor::CanUseSelectedAsset) ) )
101     Объявляет — const TSharedRef<SWidget> BrowseButton = PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP( this, &SDialogueVoicePropertyEditor::OnBrowseToDialogueVoice ) );
102     Вызывает BrowseButton->SetEnabled( TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateSP( this, &SDialogueVoicePropertyEditor::CanBrowseToAsset) ) )
104     Объявляет — TSharedRef<SWidget> ButtonsColumnWidget = SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(1.0f) .AutoHeight() [ UseButton ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(1.0f) .AutoHeight() [ BrowseButton ];
123     Операция — struct Local { static FVector2D GetDesiredSize(TSharedRef<SWidget> Widget) { return Widget->GetDesiredSize(); } }
131     Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew( SHorizontalBox );
133     Если (InArgs._ShouldCenterThumbnail)
135       Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .FillWidth(1.0f) [ SNew( SSpacer ) .Size_Static( &Local::GetDesiredSize, ButtonsColumnWidget ) ]
146     Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew( ComboButton, SComboButton ) .ToolTipText( this, &SDialogueVoicePropertyEditor::OnGetToolTip ) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnGetMenuContent( this, &SDialogueVoicePropertyEditor::OnGetMenuContent ) .ContentPadding(2.0f) .ButtonContent() [ AssetWidget ] ]
164     Если (InArgs._ShouldCenterThumbnail)
166       Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) [ // Redundant Horizontal Box Slot exists to AutoWidth the contents here - avoids squishing nested button images. SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding(0.0f) // Don't influence positioning - we're only here to correct sizing. .AutoWidth() [ ButtonsColumnWidget ] ]
181     Иначе
183       Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ ButtonsColumnWidget ]
192     Операция — ChildSlot .VAlign(VAlign_Fill) [ HorizontalBox ]
198   Иначе
200     Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ AssetWidget ]
```

<a id="sym-1027331"></a>

## SDialogueVoicePropertyEditor::Construct::Local::GetDesiredSize

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 125 · function

```
FVector2D SDialogueVoicePropertyEditor::Construct::Local::GetDesiredSize(TSharedRef<SWidget> Widget)
```

Возвращает результат Widget->GetDesiredSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Widget->GetDesiredSize()
```

<a id="sym-1027332"></a>

## SDialogueVoicePropertyEditor::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 210 · function

```
void SDialogueVoicePropertyEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 210–224

```
212 Объявляет — UDialogueVoice* CurrentDialogueVoice = NULL;
213 Если ( DialogueVoicePropertyHandle->IsValidHandle() )
215   Объявляет — UObject* Object = NULL;
216   Вызывает DialogueVoicePropertyHandle->GetValue(Object)
217   Записывает в CurrentDialogueVoice значение Cast<UDialogueVoice>(Object)
220 Если ( AssetThumbnail->GetAsset() != CurrentDialogueVoice )
222   Вызывает AssetThumbnail->SetAsset( CurrentDialogueVoice )
```

<a id="sym-1027333"></a>

## SDialogueVoicePropertyEditor::OnGetToolTip

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 227 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SDialogueVoicePropertyEditor::OnGetToolTip() const
```

AST · строки 227–239

```
229 Объявляет — FText ToolTipText;
231 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
232 Если ( AssetData.IsValid() )
235   Записывает в ToolTipText значение FText::FromName(AssetData.PackageName)
238 Возвращает ToolTipText
```

<a id="sym-1027334"></a>

## SDialogueVoicePropertyEditor::OnGetMenuContent

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 241 · function

```
TSharedRef<SWidget> SDialogueVoicePropertyEditor::OnGetMenuContent()
```

AST · строки 241–261

```
243 Объявляет — TArray<const UClass*> AllowedClasses;
244 Вызывает AllowedClasses.Add(UDialogueVoice::StaticClass())
246 Объявляет — UDialogueVoice* DialogueVoice = NULL;
248 Объявляет — UObject* Object = NULL;
249 Вызывает DialogueVoicePropertyHandle->GetValue(Object)
250 Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
253 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu( DialogueVoice, false, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), OnShouldFilterAsset, FOnAssetSelected::CreateSP(this, &SDialogueVoicePropertyEditor::OnAssetSelectedFromPicker), FSimpleDelegate::CreateSP(this, &SDialogueVoicePropertyEditor::CloseMenu))
```

<a id="sym-1027335"></a>

## SDialogueVoicePropertyEditor::CloseMenu

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 263 · function

```
void SDialogueVoicePropertyEditor::CloseMenu()
```

Передаёт управление ComboButton->SetIsOpen с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-1027336"></a>

## SDialogueVoicePropertyEditor::OnIsAssetAcceptableForDrop

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 268 · function

```
bool SDialogueVoicePropertyEditor::OnIsAssetAcceptableForDrop(TArrayView<FAssetData> InAssets) const
```

AST · строки 268–272

```
271 Возвращает Cast<UDialogueVoice>( InAssets[0].GetAsset() ) != nullptr
```

<a id="sym-1027337"></a>

## SDialogueVoicePropertyEditor::OnAssetDropped

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 274 · function

```
void SDialogueVoicePropertyEditor::OnAssetDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets)
```

AST · строки 274–277

```
276 Вызывает ReplaceDialogueVoice( CastChecked<UDialogueVoice>(InAssets[0].GetAsset()) )
```

<a id="sym-1027338"></a>

## SDialogueVoicePropertyEditor::GetDialogueVoiceDescription

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 279 · function

```
FText SDialogueVoicePropertyEditor::GetDialogueVoiceDescription() const
```

AST · строки 279–289

```
281 Объявляет — UDialogueVoice* DialogueVoice = NULL;
283 Объявляет — UObject* Object = NULL;
284 Вызывает DialogueVoicePropertyHandle->GetValue(Object)
285 Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
288 Возвращает DialogueVoice ? FText::FromString(DialogueVoice->GetDesc()) : LOCTEXT("None", "None")
```

<a id="sym-1027339"></a>

## SDialogueVoicePropertyEditor::CanUseSelectedAsset

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 291 · function

```
bool SDialogueVoicePropertyEditor::CanUseSelectedAsset()
```

AST · строки 291–310

```
293 Объявляет — bool Result = false;
296 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
299 Объявляет — USelection* DialogueVoiceSelection = GEditor->GetSelectedObjects();
300 Если (DialogueVoiceSelection && DialogueVoiceSelection->Num() == 1)
302   Объявляет — UDialogueVoice* DialogueVoiceToAssign = DialogueVoiceSelection->GetTop<UDialogueVoice>();
303   Если ( DialogueVoiceToAssign && ( !OnShouldFilterAsset.IsBound() || !OnShouldFilterAsset.Execute(DialogueVoiceToAssign) ) )
305     Записывает в Result значение true
309 Возвращает Result
```

<a id="sym-1027340"></a>

## SDialogueVoicePropertyEditor::OnUseSelectedDialogueVoice

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 312 · function

```
void SDialogueVoicePropertyEditor::OnUseSelectedDialogueVoice()
```

AST · строки 312–327

```
315 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
318 Объявляет — USelection* DialogueVoiceSelection = GEditor->GetSelectedObjects();
319 Если (DialogueVoiceSelection && DialogueVoiceSelection->Num() == 1)
321   Объявляет — UDialogueVoice* DialogueVoiceToAssign = DialogueVoiceSelection->GetTop<UDialogueVoice>();
322   Если ( DialogueVoiceToAssign )
324     Вызывает ReplaceDialogueVoice( DialogueVoiceToAssign )
```

<a id="sym-1027341"></a>

## SDialogueVoicePropertyEditor::ReplaceDialogueVoice

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 329 · function

```
void SDialogueVoicePropertyEditor::ReplaceDialogueVoice(const UDialogueVoice * const NewDialogueVoice)
```

AST · строки 329–353

```
331 Если ( !OnShouldFilterAsset.IsBound() || !OnShouldFilterAsset.Execute(NewDialogueVoice) )
333   Объявляет — const UDialogueVoice* PrevDialogueVoice = NULL;
335   Объявляет — const UDialogueVoice* DialogueVoice = NULL;
337   Объявляет — UObject* Object = NULL;
338   Вызывает DialogueVoicePropertyHandle->GetValue(Object)
339   Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
342   Если ( DialogueVoice )
344     Записывает в PrevDialogueVoice значение DialogueVoice
347   Если ( NewDialogueVoice != PrevDialogueVoice )
350     Вызывает DialogueVoicePropertyHandle->SetValue( NewDialogueVoice )
```

<a id="sym-1027342"></a>

## SDialogueVoicePropertyEditor::CanBrowseToAsset

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 355 · function

```
bool SDialogueVoicePropertyEditor::CanBrowseToAsset()
```

AST · строки 355–365

```
357 Объявляет — const UDialogueVoice* DialogueVoice = NULL;
359 Объявляет — UObject* Object = NULL;
360 Вызывает DialogueVoicePropertyHandle->GetValue(Object)
361 Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
364 Возвращает DialogueVoice != NULL
```

<a id="sym-1027343"></a>

## SDialogueVoicePropertyEditor::OnBrowseToDialogueVoice

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 367 · function

```
void SDialogueVoicePropertyEditor::OnBrowseToDialogueVoice()
```

AST · строки 367–381

```
369 Объявляет — UDialogueVoice* DialogueVoice = NULL;
371 Объявляет — UObject* Object = NULL;
372 Вызывает DialogueVoicePropertyHandle->GetValue(Object)
373 Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
376 Если ( DialogueVoice )
379   Вызывает GoToAssetInContentBrowser(MakeWeakObjectPtr(DialogueVoice))
```

<a id="sym-1027344"></a>

## SDialogueVoicePropertyEditor::OnAssetSelectedFromPicker

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 383 · function

```
void SDialogueVoicePropertyEditor::OnAssetSelectedFromPicker(const FAssetData & InAssetData)
```

AST · строки 383–390

```
385 Объявляет — UDialogueVoice* NewDialogueVoice = Cast<UDialogueVoice>(InAssetData.GetAsset());
386 Если ( NewDialogueVoice )
388   Вызывает ReplaceDialogueVoice( NewDialogueVoice )
```

<a id="sym-1027345"></a>

## SDialogueVoicePropertyEditor::GetDialogueVoicePath

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 395 · function

```
FText SDialogueVoicePropertyEditor::GetDialogueVoicePath() const
```

AST · строки 395–412

```
397 Объявляет — const UDialogueVoice* EdittingDialogueVoice = NULL;
399 Объявляет — UObject* Object = NULL;
400 Вызывает DialogueVoicePropertyHandle->GetValue(Object)
401 Записывает в EdittingDialogueVoice значение Cast<UDialogueVoice>(Object)
404 Если ( EdittingDialogueVoice )
406   Возвращает FText::FromString( EdittingDialogueVoice->GetOuter()->GetPathName() )
408 Иначе
410   Возвращает FText::GetEmpty()
```

<a id="sym-1027346"></a>

## SDialogueVoicePropertyEditor::OnDialogueVoicePathChanged

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 417 · function

```
void SDialogueVoicePropertyEditor::OnDialogueVoicePathChanged(const FText & NewText,ETextCommit::Type TextCommitType)
```

AST · строки 417–479

```
419 Объявляет — const FString& NewString = NewText.ToString();
421 Если ( !NewText.EqualTo( GetDialogueVoicePath() ) && NewString.Len() < NAME_SIZE )
423   Объявляет — const UDialogueVoice* PrevDialogueVoice = NULL;
425   Объявляет — const UDialogueVoice* DialogueVoice = NULL;
427   Объявляет — UObject* Object = NULL;
428   Вызывает DialogueVoicePropertyHandle->GetValue(Object)
429   Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
432   Если ( DialogueVoice )
434     Записывает в PrevDialogueVoice значение DialogueVoice
437   Объявляет — const UDialogueVoice* DialogueVoiceToAssign = NULL;
439   Если ( !NewString.IsEmpty() )
441     Если ( NewString.Contains( TEXT(".") ) )
444       Записывает в DialogueVoiceToAssign значение FindObject<UDialogueVoice>(nullptr, *NewString)
446     Иначе
448       Записывает в DialogueVoiceToAssign значение FindFirstObject<UDialogueVoice>(*NewString, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous)
451     Если ( !DialogueVoiceToAssign )
453       Записывает в DialogueVoiceToAssign значение Cast<UDialogueVoice>( StaticLoadObject( UDialogueVoice::StaticClass(), NULL, *NewString ) )
456     Если ( !DialogueVoiceToAssign )
459       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>( "AssetRegistry" );
462       Объявляет — TArray<FAssetData> AssetData;
464       Вызывает AssetRegistryModule.Get().GetAssetsByPackageName( FName(*NewString), AssetData )
466       Если ( AssetData.Num() > 0 )
469         Записывает в DialogueVoiceToAssign значение Cast<UDialogueVoice>( AssetData[0].GetAsset() )
474   Если ( NewString.IsEmpty() || DialogueVoiceToAssign )
476     Вызывает ReplaceDialogueVoice( DialogueVoiceToAssign )
```

<a id="sym-1027347"></a>

## SDialogueVoicePropertyEditor::GoToAssetInContentBrowser

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 481 · function

```
void SDialogueVoicePropertyEditor::GoToAssetInContentBrowser(TWeakObjectPtr<UObject> Object)
```

AST · строки 481–489

```
483 Если ( Object.IsValid() )
485   Объявляет — TArray< UObject* > Objects;
486   Вызывает Objects.Add( Object.Get() )
487   Вызывает GEditor->SyncBrowserToObjects( Objects )
```

<a id="sym-1027348"></a>

## STargetsSummaryWidget::Construct

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 491 · function

```
void STargetsSummaryWidget::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedRef<FAssetThumbnailPool> & InAssetThumbnailPool)
```

AST · строки 491–501

```
493 Записывает в TargetsPropertyHandle значение InPropertyHandle
494 Записывает в AssetThumbnailPool значение InAssetThumbnailPool
495 Записывает в IsEditable значение InArgs._IsEditable
496 Записывает в WrapWidth значение InArgs._WrapWidth
498 Записывает в AllottedWidth значение 0.0f
500 Вызывает GenerateContent()
```

<a id="sym-1027349"></a>

## STargetsSummaryWidget::GetPreferredWidthForWrapping

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 503 · function

```
float STargetsSummaryWidget::GetPreferredWidthForWrapping() const
```

AST · строки 503–506

```
505 Возвращает WrapWidth.IsBound() ? WrapWidth.Get() : AllottedWidth
```

<a id="sym-1027350"></a>

## STargetsSummaryWidget::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 508 · function

```
void STargetsSummaryWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 508–523

```
510 Записывает в AllottedWidth значение AllottedGeometry.Size.X
512 Если ( TargetsPropertyHandle->IsValidHandle() )
514   Объявляет — uint32 TargetCount;
515   Вызывает TargetsPropertyHandle->GetNumChildren(TargetCount)
517   Если ( TargetCount != DisplayedTargets.Num() )
520     Вызывает GenerateContent()
```

<a id="sym-1027351"></a>

## STargetsSummaryWidget::GetDialogueVoiceDescription

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 525 · function

```
FText STargetsSummaryWidget::GetDialogueVoiceDescription() const
```

AST · строки 525–555

```
527 Объявляет — FText Result = LOCTEXT( "NoTargets", "No One" );
529 Если ( TargetsPropertyHandle->IsValidHandle() )
531   Объявляет — uint32 TargetCount;
532   Вызывает TargetsPropertyHandle->GetNumChildren(TargetCount)
534   Если ( TargetCount > 1 )
536     Записывает в Result значение LOCTEXT("Multiple", "Multiple")
538   Иначе
538     Если ( TargetCount == 1 )
540       Объявляет — const TSharedPtr<IPropertyHandle> SingleTargetPropertyHandle = TargetsPropertyHandle->GetChildHandle(0);
542       Объявляет — UDialogueVoice* DialogueVoice = NULL;
543       Если ( SingleTargetPropertyHandle->IsValidHandle() )
545         Объявляет — UObject* Object = NULL;
546         Вызывает SingleTargetPropertyHandle->GetValue(Object)
547         Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
550       Записывает в Result значение DialogueVoice ? FText::FromString(DialogueVoice->GetDesc()) : LOCTEXT("None", "None")
554 Возвращает Result
```

<a id="sym-1027352"></a>

## STargetsSummaryWidget::FilterTargets

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 557 · function

```
bool STargetsSummaryWidget::FilterTargets(const struct FAssetData & InAssetData)
```

AST · строки 557–588

```
559 Объявляет — bool ShouldAssetBeFilteredOut = false;
561 Если ( TargetsPropertyHandle->IsValidHandle() )
563   Объявляет — uint32 TargetCount;
564   Вызывает TargetsPropertyHandle->GetNumChildren(TargetCount)
567   Цикл — for(uint32 i = 0; i < TargetCount; ++i)
569     Объявляет — const TSharedPtr<IPropertyHandle> TargetPropertyHandle = TargetsPropertyHandle->GetChildHandle(i);
571     Объявляет — const UDialogueVoice* DialogueVoice = NULL;
572     Если ( TargetPropertyHandle->IsValidHandle() )
574       Объявляет — UObject* Object = NULL;
575       Вызывает TargetPropertyHandle->GetValue(Object)
576       Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
579     Если ( DialogueVoice == InAssetData.GetAsset() )
581       Записывает в ShouldAssetBeFilteredOut значение true
582       Выходит из ближайшего цикла или switch — break;
587 Возвращает ShouldAssetBeFilteredOut
```

<a id="sym-1027353"></a>

## SRemovableDialogueVoicePropertyEditor::SRemovableDialogueVoicePropertyEditor

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 593 · function

```
SRemovableDialogueVoicePropertyEditor::SRemovableDialogueVoicePropertyEditor()
```

AST · строки 593–597

```
594 Инициализирует — : bIsPressed(false)
595 Пустое тело функции.
```

<a id="sym-1027354"></a>

## SRemovableDialogueVoicePropertyEditor::OnMouseButtonDown

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 599 · prototype

```
FReply SRemovableDialogueVoicePropertyEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027358)

<a id="sym-1027355"></a>

## SRemovableDialogueVoicePropertyEditor::OnMouseButtonDoubleClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 601 · prototype

```
FReply SRemovableDialogueVoicePropertyEditor::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027359)

<a id="sym-1027356"></a>

## SRemovableDialogueVoicePropertyEditor::OnMouseButtonUp

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 603 · prototype

```
FReply SRemovableDialogueVoicePropertyEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027360)

<a id="sym-1027357"></a>

## SRemovableDialogueVoicePropertyEditor::DoRemove

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 606 · prototype

```
void SRemovableDialogueVoicePropertyEditor::DoRemove()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027361)

<a id="sym-1027358"></a>

## SRemovableDialogueVoicePropertyEditor::OnMouseButtonDown

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 612 · function

```
FReply SRemovableDialogueVoicePropertyEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 612–626

```
614 Объявляет — FReply Reply = FReply::Unhandled();
616 Если ( MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
618   Записывает в bIsPressed значение true
621   Записывает в Reply значение FReply::Handled().CaptureMouse(AsShared()).SetUserFocus(AsShared(), EFocusCause::Mouse)
625 Возвращает Reply
```

<a id="sym-1027359"></a>

## SRemovableDialogueVoicePropertyEditor::OnMouseButtonDoubleClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 628 · function

```
FReply SRemovableDialogueVoicePropertyEditor::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами  InMyGeometry, InMouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает OnMouseButtonDown( InMyGeometry, InMouseEvent )
```

<a id="sym-1027360"></a>

## SRemovableDialogueVoicePropertyEditor::OnMouseButtonUp

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 633 · function

```
FReply SRemovableDialogueVoicePropertyEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 633–668

```
635 Объявляет — FReply Reply = FReply::Unhandled();
636 Если ( MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
638   Записывает в bIsPressed значение false
640   Объявляет — const bool bIsUnderMouse = MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition());
641   Если ( bIsUnderMouse )
645     Если ( HasMouseCapture() )
647       Вызывает DoRemove()
648       Записывает в Reply значение FReply::Handled()
654   Если (Reply.IsEventHandled() == false)
656     Записывает в Reply значение FReply::Handled()
661   Если (Reply.GetMouseCaptor().IsValid() == false)
663     Вызывает Reply.ReleaseMouseCapture()
667 Возвращает Reply
```

<a id="sym-1027361"></a>

## SRemovableDialogueVoicePropertyEditor::DoRemove

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 670 · function

```
void SRemovableDialogueVoicePropertyEditor::DoRemove()
```

AST · строки 670–678

```
672 Если ( IsEditable )
674   Объявляет — const TSharedPtr<IPropertyHandle> ParentPropertyHandle = DialogueVoicePropertyHandle->GetParentHandle();
675   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentPropertyArrayHandle = ParentPropertyHandle->AsArray();
676   Вызывает ParentPropertyArrayHandle->DeleteItem( DialogueVoicePropertyHandle->GetIndexInArray() )
```

<a id="sym-1027362"></a>

## STargetsSummaryWidget::GenerateContent

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 681 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STargetsSummaryWidget::GenerateContent()
```

AST · строки 681–780

```
683 Если ( TargetsPropertyHandle->IsValidHandle() )
685   Вызывает DisplayedTargets.Empty()
687   Объявляет — uint32 TargetCount;
688   Вызывает TargetsPropertyHandle->GetNumChildren(TargetCount)
690   Объявляет — FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
692   Если ( TargetCount > 1 )
694     Объявляет — const TSharedRef<SWrapBox> WrapBox = SNew( SWrapBox ) .PreferredSize(this, &STargetsSummaryWidget::GetPreferredWidthForWrapping);
699     Цикл — for(uint32 i = 0; i < TargetCount; ++i)
701       Объявляет — const TSharedPtr<IPropertyHandle> TargetPropertyHandle = TargetsPropertyHandle->GetChildHandle(i);
703       Объявляет — const UDialogueVoice* DialogueVoice = NULL;
704       Если ( TargetPropertyHandle->IsValidHandle() )
706         Объявляет — UObject* Object = NULL;
707         Вызывает TargetPropertyHandle->GetValue(Object)
708         Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
711       Вызывает DisplayedTargets.Add(DialogueVoice)
714       Операция — WrapBox->AddSlot() .Padding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew( SRemovableDialogueVoicePropertyEditor, TargetPropertyHandle.ToSharedRef(), AssetThumbnailPool.ToSharedRef() ) .IsEditable( IsEditable ) .OnShouldFilterAsset( this, &STargetsSummaryWidget::FilterTargets) ]
725     Операция — ChildSlot .HAlign(HAlign_Center) [ WrapBox ]
731   Иначе
731     Если ( TargetCount == 1 )
733       Объявляет — const TSharedPtr<IPropertyHandle> SingleTargetPropertyHandle = TargetsPropertyHandle->GetChildHandle(0);
735       Объявляет — const UDialogueVoice* DialogueVoice = NULL;
736       Если ( SingleTargetPropertyHandle->IsValidHandle() )
738         Объявляет — UObject* Object = NULL;
739         Вызывает SingleTargetPropertyHandle->GetValue(Object)
740         Записывает в DialogueVoice значение Cast<UDialogueVoice>(Object)
743       Вызывает DisplayedTargets.Add(DialogueVoice)
745       Объявляет — TSharedRef<SWidget> TargetPropertyEditor = SNew( SRemovableDialogueVoicePropertyEditor, SingleTargetPropertyHandle.ToSharedRef(), AssetThumbnailPool.ToSharedRef() ) .IsEditable( IsEditable ) .OnShouldFilterAsset( this, &STargetsSummaryWidget::FilterTargets) .ShouldCenterThumbnail(true);
751       Операция — ChildSlot .HAlign(HAlign_Center) [ SNew( SBox ) .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ TargetPropertyEditor ] ]
763     Иначе
765       Объявляет — const float ThumbnailSizeX = 64.0f;
766       Объявляет — const float ThumbnailSizeY = 64.0f;
768       Операция — ChildSlot .HAlign(HAlign_Center) [ SNew( SBox ) .Padding(2.0f) .WidthOverride( ThumbnailSizeX ) .HeightOverride( ThumbnailSizeY ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) ]
```

<a id="sym-1027363"></a>

## SDialogueContextHeaderWidget::Construct

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 784 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDialogueContextHeaderWidget::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TSharedRef<FAssetThumbnailPool> & InAssetThumbnailPool)
```

AST · строки 784–952

```
786 Записывает в ContextPropertyHandle значение InPropertyHandle
787 Если ( ContextPropertyHandle->IsValidHandle() )
789   Объявляет — FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
791   Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
792   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
794   Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP( this, &SDialogueContextHeaderWidget::AddTargetButton_OnClick ) );
795   Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeRemoveButton( FSimpleDelegate::CreateSP( this, &SDialogueContextHeaderWidget::RemoveTargetButton_OnClick ) );
796   Объявляет — TSharedRef<SWidget> EmptyButton = PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateSP( this, &SDialogueContextHeaderWidget::EmptyTargetsButton_OnClick ) );
798   Объявляет — TSharedRef<SDialogueVoicePropertyEditor> SpeakerPropertyEditor = SNew( SDialogueVoicePropertyEditor, SpeakerPropertyHandle.ToSharedRef(), InAssetThumbnailPool ) .IsEditable(true) .ShouldCenterThumbnail(true);
803   Объявляет — TSharedRef<STargetsSummaryWidget> TargetsSummaryWidget = SNew( STargetsSummaryWidget, TargetsPropertyHandle.ToSharedRef(), InAssetThumbnailPool );
806   Операция — ChildSlot [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SAssignNew( SpeakerErrorHint, SErrorHint ) ] +SHorizontalBox::Slot() .AutoWidth() [ SpeakerPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] ] +SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Fill) .AutoHeight() [ SpeakerPropertyEditor ] +SVerticalBox::Slot() .Padding( 2.0f ) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( SpeakerPropertyEditor, &SDialogueVoicePropertyEditor::GetDialogueVoiceDescription ) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew( SImage ) .Image( FAppStyle::GetBrush("DialogueWaveDetails.SpeakerToTarget") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SAssignNew( TargetsErrorHint, SErrorHint ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ TargetsPropertyHandle->CreatePropertyNameWidget( LOCTEXT("DirectedAt", "Directed At") ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding(1.0f) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] +SHorizontalBox::Slot() .Padding(1.0f) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] +SHorizontalBox::Slot() .Padding(1.0f) .VAlign(VAlign_Center) .AutoWidth() [ EmptyButton ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Fill) .AutoHeight() [ TargetsSummaryWidget ] +SVerticalBox::Slot() .Padding( 2.0f ) .HAlign(HAlign_Center) .AutoHeight() [ // Voice Description SNew( STextBlock ) .Font( Font ) .Text( TargetsSummaryWidget, &STargetsSummaryWidget::GetDialogueVoiceDescription ) ] ] ] ]
```

<a id="sym-1027364"></a>

## SDialogueContextHeaderWidget::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 956 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDialogueContextHeaderWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 956–975

```
958 Если ( !IsSpeakerValid() )
960   Если ( SpeakerErrorHint.IsValid() )
960     Вызывает SpeakerErrorHint->SetError( LOCTEXT("NullSpeakerError", "Speaker can not be \"None\".") )
962 Иначе
964   Если ( SpeakerErrorHint.IsValid() )
964     Вызывает SpeakerErrorHint->SetError( FText::GetEmpty() )
967 Если ( !IsTargetSetValid() )
969   Если ( TargetsErrorHint.IsValid() )
969     Вызывает TargetsErrorHint->SetError( LOCTEXT("NullTargetError", "Target set can not contain \"None\".") )
971 Иначе
973   Если ( TargetsErrorHint.IsValid() )
973     Вызывает TargetsErrorHint->SetError( FText::GetEmpty() )
```

<a id="sym-1027365"></a>

## SDialogueContextHeaderWidget::IsSpeakerValid

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 977 · function

```
bool SDialogueContextHeaderWidget::IsSpeakerValid() const
```

AST · строки 977–997

```
979 Объявляет — bool Result = false;
981 Если ( ContextPropertyHandle.IsValid() && ContextPropertyHandle->IsValidHandle() )
983   Объявляет — const TSharedPtr<IPropertyHandle> SpeakerPropertyHandle = ContextPropertyHandle->GetChildHandle("Speaker");
985   Объявляет — const UDialogueVoice* Speaker = nullptr;
986   Если ( SpeakerPropertyHandle.IsValid() && SpeakerPropertyHandle->IsValidHandle() )
988     Объявляет — UObject* Object = nullptr;
989     Вызывает SpeakerPropertyHandle->GetValue(Object)
990     Записывает в Speaker значение Cast<UDialogueVoice>(Object)
993   Записывает в Result значение ( Speaker != nullptr )
996 Возвращает Result
```

<a id="sym-1027366"></a>

## SDialogueContextHeaderWidget::IsTargetSetValid

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 999 · function

```
bool SDialogueContextHeaderWidget::IsTargetSetValid() const
```

AST · строки 999–1034

```
1001 Объявляет — bool Result = false;
1003 Если ( ContextPropertyHandle.IsValid() && ContextPropertyHandle->IsValidHandle() )
1005   Записывает в Result значение true
1007   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
1008   Объявляет — const TSharedPtr<IPropertyHandleArray> TargetsArrayPropertyHandle = TargetsPropertyHandle->AsArray();
1010   Объявляет — uint32 TargetCount;
1011   Вызывает TargetsArrayPropertyHandle->GetNumElements(TargetCount)
1013   Цикл — for(uint32 i = 0; i < TargetCount; ++i)
1015     Объявляет — TSharedPtr<IPropertyHandle> TargetPropertyHandle = TargetsArrayPropertyHandle->GetElement(i);
1017     Объявляет — const UDialogueVoice* Target = nullptr;
1018     Если ( TargetPropertyHandle.IsValid() && TargetPropertyHandle->IsValidHandle() )
1020       Объявляет — UObject* Object = nullptr;
1021       Вызывает TargetPropertyHandle->GetValue(Object)
1022       Записывает в Target значение Cast<UDialogueVoice>(Object)
1025     Если ( Target == nullptr )
1027       Записывает в Result значение false
1028       Выходит из ближайшего цикла или switch — break;
1033 Возвращает Result
```

<a id="sym-1027367"></a>

## SDialogueContextHeaderWidget::AddTargetButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 1036 · function

```
void SDialogueContextHeaderWidget::AddTargetButton_OnClick()
```

AST · строки 1036–1045

```
1038 Если ( ContextPropertyHandle->IsValidHandle() )
1040   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
1041   Объявляет — const TSharedPtr<IPropertyHandleArray> TargetsArrayPropertyHandle = TargetsPropertyHandle->AsArray();
1043   Вызывает TargetsArrayPropertyHandle->AddItem()
```

<a id="sym-1027368"></a>

## SDialogueContextHeaderWidget::RemoveTargetButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 1047 · function

```
void SDialogueContextHeaderWidget::RemoveTargetButton_OnClick()
```

AST · строки 1047–1061

```
1049 Если ( ContextPropertyHandle->IsValidHandle() )
1051   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
1052   Объявляет — const TSharedPtr<IPropertyHandleArray> TargetsArrayPropertyHandle = TargetsPropertyHandle->AsArray();
1054   Объявляет — uint32 TargetCount;
1055   Вызывает TargetsArrayPropertyHandle->GetNumElements(TargetCount)
1056   Если ( TargetCount > 0 )
1058     Вызывает TargetsArrayPropertyHandle->DeleteItem( TargetCount - 1 )
```

<a id="sym-1027369"></a>

## SDialogueContextHeaderWidget::EmptyTargetsButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.cpp, строка 1063 · function

```
void SDialogueContextHeaderWidget::EmptyTargetsButton_OnClick()
```

AST · строки 1063–1072

```
1065 Если ( ContextPropertyHandle->IsValidHandle() )
1067   Объявляет — const TSharedPtr<IPropertyHandle> TargetsPropertyHandle = ContextPropertyHandle->GetChildHandle("Targets");
1068   Объявляет — const TSharedPtr<IPropertyHandleArray> TargetsArrayPropertyHandle = TargetsPropertyHandle->AsArray();
1070   Вызывает TargetsArrayPropertyHandle->EmptyArray()
```

<a id="sym-1027370"></a>

## SDialogueVoicePropertyEditor::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 32 · function

```
SDialogueVoicePropertyEditor::SLATE_BEGIN_ARGS(SDialogueVoicePropertyEditor)
```

AST · строки 32–35

```
33 Инициализирует — : _IsEditable(true) , _ShouldCenterThumbnail(false)
35 Пустое тело функции.
```

<a id="sym-1027371"></a>

## SDialogueVoicePropertyEditor::SLATE_ARGUMENT

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 36 · prototype

```
SDialogueVoicePropertyEditor::SLATE_ARGUMENT(bool,IsEditable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1027372"></a>

## SDialogueVoicePropertyEditor::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 43 · prototype

```
void SDialogueVoicePropertyEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027332)

<a id="sym-1027373"></a>

## SDialogueVoicePropertyEditor::GetDialogueVoiceDescription

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 45 · prototype

```
FText SDialogueVoicePropertyEditor::GetDialogueVoiceDescription() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027338)

<a id="sym-1027374"></a>

## SDialogueVoicePropertyEditor::OnGetToolTip

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 48 · prototype

```
FText SDialogueVoicePropertyEditor::OnGetToolTip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1027375"></a>

## SDialogueVoicePropertyEditor::OnGetMenuContent

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 49 · prototype

```
TSharedRef<SWidget> SDialogueVoicePropertyEditor::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027334)

<a id="sym-1027376"></a>

## SDialogueVoicePropertyEditor::CloseMenu

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 50 · prototype

```
void SDialogueVoicePropertyEditor::CloseMenu()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027335)

<a id="sym-1027377"></a>

## SDialogueVoicePropertyEditor::OnIsAssetAcceptableForDrop

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 57 · prototype

```
bool SDialogueVoicePropertyEditor::OnIsAssetAcceptableForDrop(TArrayView<FAssetData> InAssets) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027336)

Комментарий исходника

```
Called when an asset is being dragged over this item

@param InObject	The asset being dragged over
```

<a id="sym-1027378"></a>

## SDialogueVoicePropertyEditor::OnAssetDropped

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 64 · prototype

```
void SDialogueVoicePropertyEditor::OnAssetDropped(const FDragDropEvent &,TArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027337)

Комментарий исходника

```
Called when an asset dropped onto the list item

@param InObject	The asset being dropped
```

<a id="sym-1027379"></a>

## SDialogueVoicePropertyEditor::CanUseSelectedAsset

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 66 · prototype

```
bool SDialogueVoicePropertyEditor::CanUseSelectedAsset()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027339)

<a id="sym-1027380"></a>

## SDialogueVoicePropertyEditor::OnUseSelectedDialogueVoice

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 67 · prototype

```
void SDialogueVoicePropertyEditor::OnUseSelectedDialogueVoice()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027340)

<a id="sym-1027381"></a>

## SDialogueVoicePropertyEditor::ReplaceDialogueVoice

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 69 · prototype

```
void SDialogueVoicePropertyEditor::ReplaceDialogueVoice(const UDialogueVoice * const NewDialogueVoice)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027341)

<a id="sym-1027382"></a>

## SDialogueVoicePropertyEditor::CanBrowseToAsset

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 71 · prototype

```
bool SDialogueVoicePropertyEditor::CanBrowseToAsset()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027342)

<a id="sym-1027383"></a>

## SDialogueVoicePropertyEditor::OnBrowseToDialogueVoice

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 72 · prototype

```
void SDialogueVoicePropertyEditor::OnBrowseToDialogueVoice()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027343)

<a id="sym-1027384"></a>

## SDialogueVoicePropertyEditor::OnGetAllowedClassesForAssetPicker

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 74 · prototype

```
void SDialogueVoicePropertyEditor::OnGetAllowedClassesForAssetPicker(TArray<const UClass * > & OutClasses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1027385"></a>

## SDialogueVoicePropertyEditor::OnAssetSelectedFromPicker

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 76 · prototype

```
void SDialogueVoicePropertyEditor::OnAssetSelectedFromPicker(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027344)

<a id="sym-1027386"></a>

## SDialogueVoicePropertyEditor::GetDialogueVoicePath

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 81 · prototype

```
FText SDialogueVoicePropertyEditor::GetDialogueVoicePath() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027345)

Комментарий исходника

```
Called to get the dialogue voice path that should be displayed
```

<a id="sym-1027387"></a>

## SDialogueVoicePropertyEditor::OnDialogueVoicePathChanged

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 86 · prototype

```
void SDialogueVoicePropertyEditor::OnDialogueVoicePathChanged(const FText & NewText,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027346)

Комментарий исходника

```
Called when the dialogue voice path is changed by a user
```

<a id="sym-1027388"></a>

## SDialogueVoicePropertyEditor::GoToAssetInContentBrowser

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 91 · prototype

```
void SDialogueVoicePropertyEditor::GoToAssetInContentBrowser(TWeakObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027347)

Комментарий исходника

```
Finds the asset in the content browser
```

<a id="sym-1027389"></a>

## STargetsSummaryWidget::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 105 · function

```
STargetsSummaryWidget::SLATE_BEGIN_ARGS(STargetsSummaryWidget)
```

AST · строки 105–108

```
106 Инициализирует — : _IsEditable(true) , _WrapWidth(0.0f)
108 Пустое тело функции.
```

<a id="sym-1027390"></a>

## STargetsSummaryWidget::SLATE_ARGUMENT

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 109 · prototype

```
STargetsSummaryWidget::SLATE_ARGUMENT(bool,IsEditable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1027391"></a>

## STargetsSummaryWidget::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 114 · prototype

```
void STargetsSummaryWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027350)

<a id="sym-1027392"></a>

## STargetsSummaryWidget::GetDialogueVoiceDescription

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 116 · prototype

```
FText STargetsSummaryWidget::GetDialogueVoiceDescription() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027351)

<a id="sym-1027393"></a>

## STargetsSummaryWidget::GetPreferredWidthForWrapping

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 119 · prototype

```
float STargetsSummaryWidget::GetPreferredWidthForWrapping() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027349)

<a id="sym-1027394"></a>

## STargetsSummaryWidget::FilterTargets

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 120 · prototype

```
bool STargetsSummaryWidget::FilterTargets(const struct FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027352)

<a id="sym-1027395"></a>

## STargetsSummaryWidget::GenerateContent

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 121 · prototype

```
void STargetsSummaryWidget::GenerateContent()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 500](symbols-1028.md#sym-1027348) · [строка 520](symbols-1028.md#sym-1027350)

<a id="sym-1027396"></a>

## SDialogueContextHeaderWidget::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 135 · function

```
SDialogueContextHeaderWidget::SLATE_BEGIN_ARGS(SDialogueContextHeaderWidget)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1027397"></a>

## SDialogueContextHeaderWidget::SLATE_END_ARGS

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 136 · prototype

```
SDialogueContextHeaderWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1027398"></a>

## SDialogueContextHeaderWidget::Tick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 139 · prototype

```
void SDialogueContextHeaderWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1027399"></a>

## SDialogueContextHeaderWidget::IsSpeakerValid

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 142 · prototype

```
bool SDialogueContextHeaderWidget::IsSpeakerValid() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027365)

<a id="sym-1027400"></a>

## SDialogueContextHeaderWidget::IsTargetSetValid

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 143 · prototype

```
bool SDialogueContextHeaderWidget::IsTargetSetValid() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027366)

<a id="sym-1027401"></a>

## SDialogueContextHeaderWidget::AddTargetButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 144 · prototype

```
void SDialogueContextHeaderWidget::AddTargetButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027367)

<a id="sym-1027402"></a>

## SDialogueContextHeaderWidget::RemoveTargetButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 145 · prototype

```
void SDialogueContextHeaderWidget::RemoveTargetButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027368)

<a id="sym-1027403"></a>

## SDialogueContextHeaderWidget::EmptyTargetsButton_OnClick

Source/Editor/DetailCustomizations/Private/DialogueWaveWidgets.h, строка 146 · prototype

```
void SDialogueContextHeaderWidget::EmptyTargetsButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027369)

<a id="sym-1027404"></a>

## FDirectionalLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DirectionalLightComponentDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FDirectionalLightComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FDirectionalLightComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable( new FDirectionalLightComponentDetails )
```

<a id="sym-1027405"></a>

## FDirectionalLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DirectionalLightComponentDetails.cpp, строка 29 · function

```
void FDirectionalLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–49

```
31 Объявляет — TSharedPtr<IPropertyHandle> MovableShadowRadiusPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDirectionalLightComponent, DynamicShadowDistanceMovableLight));
32 Объявляет — TSharedPtr<IPropertyHandle> StationaryShadowRadiusPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDirectionalLightComponent, DynamicShadowDistanceStationaryLight));
34 Если (!IsStaticLightingAllowed())
37   Вызывает MovableShadowRadiusPropertyHandle->SetPropertyDisplayName(LOCTEXT("DynamicShadowDistanceDisplayName", "Dynamic Shadow Distance"))
38   Вызывает StationaryShadowRadiusPropertyHandle->MarkHiddenByCustomization()
41 Объявляет — TSharedPtr<IPropertyHandle> LightIntensityProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponentBase, Intensity), ULightComponentBase::StaticClass());
43 Вызывает LightIntensityProperty->SetInstanceMetaData("UIMin",TEXT("0.0f"))
44 Вызывает LightIntensityProperty->SetInstanceMetaData("UIMax",TEXT("150.0f"))
45 Вызывает LightIntensityProperty->SetInstanceMetaData("SliderExponent", TEXT("2.0f"))
46 Вызывает LightIntensityProperty->SetInstanceMetaData("Units", TEXT("lux"))
47 Вызывает LightIntensityProperty->SetToolTipText(LOCTEXT("DirectionalLightIntensityToolTipText", "Maximum illumination from the light in lux"))
```

<a id="sym-1027406"></a>

## FDirectionalLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DirectionalLightComponentDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FDirectionalLightComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027404)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027407"></a>

## FDirectionalLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DirectionalLightComponentDetails.h, строка 18 · prototype

```
void FDirectionalLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027405)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027408"></a>

## FDirectoryPathStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 47 · function

```
TSharedRef<IPropertyTypeCustomization> FDirectoryPathStructCustomization::MakeInstance()
```

AST · строки 47–50

```
49 Возвращает MakeShareable(new FDirectoryPathStructCustomization())
```

<a id="sym-1027409"></a>

## FDirectoryPathStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 52 · function

```
void FDirectoryPathStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 52–126

```
54 Объявляет — TSharedPtr<IPropertyHandle> PathProperty = StructPropertyHandle->GetChildHandle("Path");
56 Объявляет — const bool bRelativeToGameContentDir = StructPropertyHandle->HasMetaData( TEXT("RelativeToGameContentDir") );
57 Объявляет — const bool bUseRelativePath = StructPropertyHandle->HasMetaData( TEXT("RelativePath") );
58 Объявляет — const bool bContentDir = StructPropertyHandle->HasMetaData( TEXT("ContentDir") ) || StructPropertyHandle->HasMetaData(TEXT("LongPackageName"));
59 Объявляет — const bool bForceShowPluginContent = StructPropertyHandle->HasMetaData(TEXT("ForceShowPluginContent"));
60 Объявляет — const bool bForceShowEngineContent = StructPropertyHandle->HasMetaData(TEXT("ForceShowEngineContent"));
62 Записывает в AbsoluteGameContentDir значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())
64 Если (PathProperty.IsValid())
66   Объявляет — TSharedPtr<SWidget> PickerWidget = nullptr;
68   Если (bContentDir)
70     Записывает в PickerWidget значение SAssignNew(PickerButton, SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText( LOCTEXT("FolderComboToolTipText", "Choose a content directory") ) .OnClicked( this, &FDirectoryPathStructCustomization::OnPickContent, PathProperty.ToSharedRef(), bForceShowPluginContent, bForceShowEngineContent ) .ContentPadding(2.0f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) .IsEnabled(this, &FDirectoryPathStructCustomization::IsBrowseEnabled, StructPropertyHandle) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
85   Иначе
87     Записывает в PickerWidget значение SAssignNew(BrowseButton, SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText( LOCTEXT( "FolderButtonToolTipText", "Choose a directory from this computer") ) .OnClicked( this, &FDirectoryPathStructCustomization::OnPickDirectory, PathProperty.ToSharedRef(), bRelativeToGameContentDir, bUseRelativePath ) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) .IsEnabled( this, &FDirectoryPathStructCustomization::IsBrowseEnabled, StructPropertyHandle ) [ SNew( SImage ) .Image( FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ]
102   Операция — HeaderRow.ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(600.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ PathProperty->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ PickerWidget.ToSharedRef() ] ] .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1027410"></a>

## FDirectoryPathStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 128 · function

```
void FDirectoryPathStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1027411"></a>

## FDirectoryPathStructCustomization::OnPickContent

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 132 · function

```
FReply FDirectoryPathStructCustomization::OnPickContent(TSharedRef<IPropertyHandle> PropertyHandle,const bool bForceShowPluginContent,const bool bForceShowEngineContent)
```

AST · строки 132–159

```
134 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
135 Объявляет — FPathPickerConfig PathPickerConfig;
136 Вызывает PropertyHandle->GetValue(PathPickerConfig.DefaultPath)
137 Записывает в PathPickerConfig.bAllowContextMenu значение false
138 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &FDirectoryPathStructCustomization::OnPathPicked, PropertyHandle)
139 Записывает в PathPickerConfig.bForceShowEngineContent значение bForceShowEngineContent
140 Записывает в PathPickerConfig.bForceShowPluginContent значение bForceShowPluginContent
142 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
143 Вызывает MenuBuilder.AddWidget(SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ], FText())
151 Записывает в PickerMenu значение FSlateApplication::Get().PushMenu(PickerButton.ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
158 Возвращает FReply::Handled()
```

<a id="sym-1027412"></a>

## FDirectoryPathStructCustomization::OnPickDirectory

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 161 · function

```
FReply FDirectoryPathStructCustomization::OnPickDirectory(TSharedRef<IPropertyHandle> PropertyHandle,const bool bRelativeToGameContentDir,const bool bUseRelativePath) const
```

AST · строки 161–210

```
163 Объявляет — FString Directory;
164 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
165 Если (DesktopPlatform)
168   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(BrowseButton.ToSharedRef());
169   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
171   Объявляет — FString StartDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT);
172   Если (bRelativeToGameContentDir && !IsValidPath(StartDirectory, bRelativeToGameContentDir))
174     Записывает в StartDirectory значение AbsoluteGameContentDir
178   Цикл — for (;;)
180     Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowHandle, LOCTEXT("FolderDialogTitle", "Choose a directory").ToString(), StartDirectory, Directory))
182       Объявляет — FText FailureReason;
183       Если (IsValidPath(Directory, bRelativeToGameContentDir, &FailureReason))
185         Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, Directory)
187         Если (bRelativeToGameContentDir)
189           Вызывает Directory.RightChopInline(AbsoluteGameContentDir.Len(), EAllowShrinking::No)
191         Иначе
191           Если (bUseRelativePath)
193             Записывает в Directory значение IFileManager::Get().ConvertToRelativePath(*Directory)
196         Вызывает PropertyHandle->SetValue(Directory)
198       Иначе
200         Записывает в StartDirectory значение Directory
201         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureReason)
202         Переходит к следующей итерации — continue;
205     Выходит из ближайшего цикла или switch — break;
209 Возвращает FReply::Handled()
```

<a id="sym-1027413"></a>

## FDirectoryPathStructCustomization::IsValidPath

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 212 · function

```
bool FDirectoryPathStructCustomization::IsValidPath(const FString & AbsolutePath,const bool bRelativeToGameContentDir,FText * const OutReason) const
```

AST · строки 212–227

```
214 Если (bRelativeToGameContentDir)
216   Если (!AbsolutePath.StartsWith(AbsoluteGameContentDir))
218     Если (OutReason)
220       Записывает в *OutReason значение FText::Format(LOCTEXT("Error_InvalidRootPath", "The chosen directory must be within {0}"), FText::FromString(AbsoluteGameContentDir))
222     Возвращает false
226 Возвращает true
```

<a id="sym-1027414"></a>

## FDirectoryPathStructCustomization::OnPathPicked

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 229 · function

```
void FDirectoryPathStructCustomization::OnPathPicked(const FString & Path,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 229–238

```
231 Если (PickerMenu.IsValid())
233   Вызывает PickerMenu->Dismiss()
234   Вызывает PickerMenu.Reset()
237 Вызывает PropertyHandle->SetValue(Path)
```

<a id="sym-1027415"></a>

## FDirectoryPathStructCustomization::IsBrowseEnabled

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.cpp, строка 240 · function

```
bool FDirectoryPathStructCustomization::IsBrowseEnabled(TSharedRef<IPropertyHandle> PropertyHandle) const
```

Возвращает результат PropertyHandle->IsEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает PropertyHandle->IsEditable()
```

<a id="sym-1027416"></a>

## FDirectoryPathStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDirectoryPathStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027408)

<a id="sym-1027417"></a>

## FDirectoryPathStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 21 · prototype

```
void FDirectoryPathStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027409)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027418"></a>

## FDirectoryPathStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 23 · prototype

```
void FDirectoryPathStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027410)

<a id="sym-1027419"></a>

## FDirectoryPathStructCustomization::OnPickContent

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 28 · prototype

```
FReply FDirectoryPathStructCustomization::OnPickContent(TSharedRef<IPropertyHandle> PropertyHandle,const bool bForceShowPluginContent,const bool bForceShowEngineContent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027411)

Комментарий исходника

```
Delegate used to display a directory picker
```

<a id="sym-1027420"></a>

## FDirectoryPathStructCustomization::OnPickDirectory

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 31 · prototype

```
FReply FDirectoryPathStructCustomization::OnPickDirectory(TSharedRef<IPropertyHandle> PropertyHandle,const bool bRelativeToGameContentDir,const bool bUseRelativePaths) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027412)

Комментарий исходника

```
Delegate used to display a directory picker
```

<a id="sym-1027421"></a>

## FDirectoryPathStructCustomization::IsValidPath

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 34 · prototype

```
bool FDirectoryPathStructCustomization::IsValidPath(const FString & AbsolutePath,const bool bRelativeToGameContentDir,FText * const OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027413)

Комментарий исходника

```
Check whether that the chosen path is valid
```

<a id="sym-1027422"></a>

## FDirectoryPathStructCustomization::OnPathPicked

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 37 · prototype

```
void FDirectoryPathStructCustomization::OnPathPicked(const FString & Path,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027414)

Комментарий исходника

```
Called when a path is picked from the path picker
```

<a id="sym-1027423"></a>

## FDirectoryPathStructCustomization::IsBrowseEnabled

Source/Editor/DetailCustomizations/Private/DirectoryPathStructCustomization.h, строка 40 · prototype

```
bool FDirectoryPathStructCustomization::IsBrowseEnabled(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027415)

Комментарий исходника

```
Delegate to determine whether the browse button should be enabled
```

<a id="sym-1027424"></a>

## FDistanceDatumStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FDistanceDatumStructCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FDistanceDatumStructCustomization>(FDistanceDatumStructCustomization::FPrivateToken())
```

<a id="sym-1027425"></a>

## FDistanceDatumStructCustomization::~FDistanceDatumStructCustomization

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 30 · function

```
FDistanceDatumStructCustomization::~FDistanceDatumStructCustomization()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1027426"></a>

## FDistanceDatumStructCustomization::FDistanceDatumStructCustomization

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 34 · function

```
FDistanceDatumStructCustomization::FDistanceDatumStructCustomization(FPrivateToken)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1027427"></a>

## FDistanceDatumStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 38 · function

```
void FDistanceDatumStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–49

```
40 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InStructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1027428"></a>

## FDistanceDatumStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 51 · function

```
void FDistanceDatumStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 51–112

```
53 Объявляет — uint32 NumChildren;
54 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
56 Объявляет — TArray<UObject*> OuterObjects;
57 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
60 Объявляет — bool bAllParamNodes = true;
61 Перебор — for (UObject* OuterObject : OuterObjects)
63   Если (!OuterObject->IsA(USoundNodeParamCrossFade::StaticClass()))
65     Записывает в bAllParamNodes значение false
70 Объявляет — FText ParamDesc = LOCTEXT("Param", "Param");
71 Если (bAllParamNodes)
73   Если (OuterObjects.Num() == 1)
75     Объявляет — FName ParamName = CastChecked<USoundNodeParamCrossFade>(OuterObjects[0])->ParamName;
76     Если (ParamName != NAME_None)
78       Записывает в ParamDesc значение FText::FromName(ParamName)
83 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
85   Объявляет — TSharedRef<IPropertyHandle> Child = InStructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
86   Объявляет — IDetailPropertyRow& ChildRow = StructBuilder.AddProperty(Child);
88   Если (bAllParamNodes)
90     Если (Child->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FDistanceDatum, FadeInDistanceStart))
92       Вызывает ChildRow.DisplayName(FText::Format(LOCTEXT("FadeInStart", "Fade In {0} Start"), ParamDesc))
93       Вызывает ChildRow.ToolTip(LOCTEXT("FadeInStartText", "The param value at which to start hearing this sound."))
95     Иначе
95       Если (Child->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FDistanceDatum, FadeInDistanceEnd))
97         Вызывает ChildRow.DisplayName(FText::Format(LOCTEXT("FadeInEnd", "Fade In {0} End"), ParamDesc))
98         Вызывает ChildRow.ToolTip(LOCTEXT("FadeInEndText", "The param value at which this sound has faded in completely."))
100       Иначе
100         Если (Child->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FDistanceDatum, FadeOutDistanceStart))
102           Вызывает ChildRow.DisplayName(FText::Format(LOCTEXT("FadeOutStart", "Fade Out {0} Start"), ParamDesc))
103           Вызывает ChildRow.ToolTip(LOCTEXT("FadeOutStartText", "The param value at which this sound starts fading out"))
105         Иначе
105           Если (Child->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FDistanceDatum, FadeOutDistanceEnd))
107             Вызывает ChildRow.DisplayName(FText::Format(LOCTEXT("FadeOutEnd", "Fade Out {0} End"), ParamDesc))
108             Вызывает ChildRow.ToolTip(LOCTEXT("FadeOutEndText", "The param value at which this sound is no longer audible."))
```

<a id="sym-1027429"></a>

## FCrossFadeCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 114 · function

```
void FCrossFadeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 114–135

```
117 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
118 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
121 Если (Objects.Num() != 1)
123   Завершает вызов без значения
127 Если (Objects[0]->IsA(USoundNodeParamCrossFade::StaticClass()))
129   Объявляет — TSharedRef< IPropertyHandle > CrossFadeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USoundNodeDistanceCrossFade, CrossFadeInput));
130   Вызывает ensure(CrossFadeHandle->IsValidHandle())
132   Вызывает CrossFadeHandle->SetToolTipText(LOCTEXT("CrossFadeInputText", "Each input needs to have the correct data filled in so the SoundNodeParamCrossFade is able to determine which sounds to play"))
```

<a id="sym-1027430"></a>

## FCrossFadeCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.cpp, строка 137 · function

```
TSharedRef<IDetailCustomization> FCrossFadeCustomization::MakeInstance()
```

AST · строки 137–140

```
139 Возвращает MakeShared<FCrossFadeCustomization>()
```

<a id="sym-1027431"></a>

## FDistanceDatumStructCustomization::FPrivateToken::FPrivateToken

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 19 · prototype

```
FDistanceDatumStructCustomization::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1027432"></a>

## FDistanceDatumStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDistanceDatumStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027424)

<a id="sym-1027433"></a>

## FDistanceDatumStructCustomization::~FDistanceDatumStructCustomization

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 27 · prototype

```
FDistanceDatumStructCustomization::~FDistanceDatumStructCustomization()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027425)

Комментарий исходника

```
Destructor
```

<a id="sym-1027434"></a>

## FDistanceDatumStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 30 · prototype

```
void FDistanceDatumStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027427)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027435"></a>

## FDistanceDatumStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 31 · prototype

```
void FDistanceDatumStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027428)

<a id="sym-1027436"></a>

## FDistanceDatumStructCustomization::FDistanceDatumStructCustomization

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 36 · prototype

```
FDistanceDatumStructCustomization::FDistanceDatumStructCustomization(FPrivateToken)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027426)

Комментарий исходника

```
Constructor
```

<a id="sym-1027437"></a>

## FCrossFadeCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 43 · prototype

```
void FCrossFadeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027429)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027438"></a>

## FCrossFadeCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/DistanceDatumStructCustomization.h, строка 46 · prototype

```
TSharedRef<IDetailCustomization> FCrossFadeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027430)

<a id="sym-1027439"></a>

## FDocumentationActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FDocumentationActorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDocumentationActorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FDocumentationActorDetails)
```

<a id="sym-1027440"></a>

## FDocumentationActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.cpp, строка 30 · function

```
void FDocumentationActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 30–53

```
32 Объявляет — EDocumentationActorType::Type SelectedType = EDocumentationActorType::None;
33 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
34 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
35 Если (Objects.Num() > 0)
37   Записывает в SelectedDocumentationActor значение Cast<ADocumentationActor>(Objects[0].Get())
39 Записывает в PropertyHandle значение DetailBuilder.GetProperty("DocumentLink")
42 Объявляет — IDetailCategoryBuilder& HelpCategory = DetailBuilder.EditCategory("Help Data");
43 Операция — HelpCategory.AddCustomRow(LOCTEXT("HelpDocumentation_Filter", "Help Documentation")) [ SNew(SButton) .Text(this, &FDocumentationActorDetails::OnGetButtonText) .ToolTipText(this, &FDocumentationActorDetails::OnGetButtonTooltipText) .HAlign(HAlign_Center) .OnClicked(this, &FDocumentationActorDetails::OnHelpButtonClicked) .IsEnabled(this, &FDocumentationActorDetails::IsButtonEnabled) ]
```

<a id="sym-1027441"></a>

## FDocumentationActorDetails::OnHelpButtonClicked

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.cpp, строка 55 · function

```
FReply FDocumentationActorDetails::OnHelpButtonClicked()
```

AST · строки 55–69

```
57 Объявляет — FReply Handled = FReply::Unhandled();
59 Объявляет — FString DocumentLink;
60 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValue(DocumentLink);
61 Если (Result == FPropertyAccess::Success)
63   Если (SelectedDocumentationActor.IsValid() == true)
65     Записывает в Handled значение SelectedDocumentationActor->OpenDocumentLink() == true ? FReply::Handled() : FReply::Unhandled()
68 Возвращает Handled
```

<a id="sym-1027442"></a>

## FDocumentationActorDetails::OnGetButtonText

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.cpp, строка 71 · function

```
FText FDocumentationActorDetails::OnGetButtonText() const
```

AST · строки 71–87

```
73 Объявляет — FText ButtonText;
74 Если (IsButtonEnabled() == true)
76   Объявляет — EDocumentationActorType::Type LinkType = SelectedDocumentationActor->GetLinkType();
77   Если (LinkType == EDocumentationActorType::UDNLink)
79     Записывает в ButtonText значение LOCTEXT("HelpDocumentation", "Open Help Documentation")
81   Иначе
81     Если (LinkType == EDocumentationActorType::URLLink)
83       Записывает в ButtonText значение LOCTEXT("HelpDocumentationURL", "Open Help URL")
86 Возвращает ButtonText
```

<a id="sym-1027443"></a>

## FDocumentationActorDetails::OnGetButtonTooltipText

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.cpp, строка 89 · function

```
FText FDocumentationActorDetails::OnGetButtonTooltipText() const
```

AST · строки 89–109

```
91 Объявляет — FText Tooltip;
92 Объявляет — EDocumentationActorType::Type LinkType = SelectedDocumentationActor->GetLinkType();
93 Выбор ветви — switch (LinkType)
95   Ветка EDocumentationActorType::UDNLink
96     Записывает в Tooltip значение FText::Format(LOCTEXT("OpenUDNLink", "Opens the help link:{0}"), FText::FromString(SelectedDocumentationActor->DocumentLink))
97     Выходит из ближайшего цикла или switch — break;
98   Ветка EDocumentationActorType::URLLink
99     Записывает в Tooltip значение FText::Format(LOCTEXT("OpenURLLink", "Opens the Web page:{0}"), FText::FromString(SelectedDocumentationActor->DocumentLink))
100     Выходит из ближайшего цикла или switch — break;
101   Ветка EDocumentationActorType::None
102     Записывает в Tooltip значение LOCTEXT("OpenNoString", "Enter a string in the link field to have this button open it")
103     Выходит из ближайшего цикла или switch — break;
104   Ветка EDocumentationActorType::InvalidLink
105     Записывает в Tooltip значение LOCTEXT("OpenInvalid", "The link field contains invalid data")
106     Выходит из ближайшего цикла или switch — break;
108 Возвращает Tooltip
```

<a id="sym-1027444"></a>

## FDocumentationActorDetails::IsButtonEnabled

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.cpp, строка 111 · function

```
bool FDocumentationActorDetails::IsButtonEnabled() const
```

AST · строки 111–121

```
113 Объявляет — bool bResult = false;
114 Если ((SelectedDocumentationActor.IsValid() == true) && (SelectedDocumentationActor->HasValidDocumentLink() == true))
116   Объявляет — EDocumentationActorType::Type LinkType = SelectedDocumentationActor->GetLinkType();
117   Записывает в bResult значение ((LinkType == EDocumentationActorType::UDNLink) || (LinkType == EDocumentationActorType::URLLink)) ? true : false
120 Возвращает bResult
```

<a id="sym-1027445"></a>

## FDocumentationActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FDocumentationActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027439)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027446"></a>

## FDocumentationActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.h, строка 23 · prototype

```
void FDocumentationActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027440)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027447"></a>

## FDocumentationActorDetails::OnHelpButtonClicked

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.h, строка 26 · prototype

```
FReply FDocumentationActorDetails::OnHelpButtonClicked()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027441)

Комментарий исходника

```
Handler for clicking the help button
```

<a id="sym-1027448"></a>

## FDocumentationActorDetails::OnGetButtonText

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.h, строка 29 · prototype

```
FText FDocumentationActorDetails::OnGetButtonText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027442)

Комментарий исходника

```
Handler to get the text for the button
```

<a id="sym-1027449"></a>

## FDocumentationActorDetails::OnGetButtonTooltipText

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.h, строка 32 · prototype

```
FText FDocumentationActorDetails::OnGetButtonTooltipText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027443)

Комментарий исходника

```
Handler to get the text for the button tooltip
```

<a id="sym-1027450"></a>

## FDocumentationActorDetails::IsButtonEnabled

Source/Editor/DetailCustomizations/Private/DocumentationActorDetails.h, строка 35 · prototype

```
bool FDocumentationActorDetails::IsButtonEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027444)

Комментарий исходника

```
Handler to determine if the button is enabled (link is valid)
```

<a id="sym-1027451"></a>

## FEnvQueryParamInstanceCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FEnvQueryParamInstanceCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FEnvQueryParamInstanceCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable(new FEnvQueryParamInstanceCustomization)
```

<a id="sym-1027452"></a>

## FEnvQueryParamInstanceCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 34 · function

```
void FEnvQueryParamInstanceCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–56

```
36 Записывает в NameProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvNamedValue,ParamName))
37 Записывает в TypeProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvNamedValue,ParamType))
38 Записывает в ValueProp значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnvNamedValue,Value))
40 Объявляет — FSimpleDelegate OnTypeChangedDelegate = FSimpleDelegate::CreateSP( this, &FEnvQueryParamInstanceCustomization::OnTypeChanged );
41 Вызывает TypeProp->SetOnPropertyValueChanged(OnTypeChangedDelegate)
42 Вызывает InitCachedTypes()
43 Вызывает OnTypeChanged()
46 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(STextBlock) .Text(this, &FEnvQueryParamInstanceCustomization::GetHeaderDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1027453"></a>

## FEnvQueryParamInstanceCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 58 · function

```
void FEnvQueryParamInstanceCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 58–89

```
60 Вызывает StructBuilder.AddProperty(NameProp.ToSharedRef())
61 Вызывает StructBuilder.AddProperty(TypeProp.ToSharedRef())
63 Операция — StructBuilder.AddCustomRow(LOCTEXT("ValueLabel", "Value")) .NameContent() [ ValueProp->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 5.0f, 2.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(false) .Visibility(this, &FEnvQueryParamInstanceCustomization::GetParamNumValueVisibility) .Value(this, &FEnvQueryParamInstanceCustomization::GetParamNumValue) .OnValueChanged(this, &FEnvQueryParamInstanceCustomization::OnParamNumValueChanged) ] +SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 5.0f, 2.0f) [ SNew(SCheckBox) .Visibility(this, &FEnvQueryParamInstanceCustomization::GetParamBoolValueVisibility) .IsChecked(this, &FEnvQueryParamInstanceCustomization::GetParamBoolValue ) .OnCheckStateChanged(this, &FEnvQueryParamInstanceCustomization::OnParamBoolValueChanged ) ] ]
```

<a id="sym-1027454"></a>

## FEnvQueryParamInstanceCustomization::GetParamNumValue

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 91 · function

```
TOptional<float> FEnvQueryParamInstanceCustomization::GetParamNumValue() const
```

AST · строки 91–115

```
94 Если (ParamType == EAIParamType::Float)
96   Объявляет — float FloatValue = 0.0f;
97   Объявляет — FPropertyAccess::Result PropResult = ValueProp->GetValue(FloatValue);
98   Если (PropResult == FPropertyAccess::Success)
100     Возвращает FloatValue
103 Иначе
103   Если (ParamType == EAIParamType::Int)
105     Объявляет — float StoreValue = 0.0f;
106     Объявляет — FPropertyAccess::Result PropResult = ValueProp->GetValue(StoreValue);
107     Если (PropResult == FPropertyAccess::Success)
109       Объявляет — const int32 IntValue = *((int32*)&StoreValue);
110       Возвращает static_cast<float>(IntValue)
114 Возвращает TOptional<float>()
```

<a id="sym-1027455"></a>

## FEnvQueryParamInstanceCustomization::OnParamNumValueChanged

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 117 · function

```
void FEnvQueryParamInstanceCustomization::OnParamNumValueChanged(float FloatValue) const
```

AST · строки 117–131

```
119 Если (ParamType == EAIParamType::Float)
121   Вызывает ValueProp->SetValue(FloatValue)
122   Записывает в CachedFloat значение FloatValue
124 Иначе
124   Если (ParamType == EAIParamType::Int)
126     Объявляет — const int32 IntValue = FMath::TruncToInt(FloatValue);
127     Объявляет — const float StoreValue = *((float*)&IntValue);
128     Вызывает ValueProp->SetValue(StoreValue)
129     Записывает в CachedInt значение IntValue
```

<a id="sym-1027456"></a>

## FEnvQueryParamInstanceCustomization::GetParamBoolValue

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 133 · function

```
ECheckBoxState FEnvQueryParamInstanceCustomization::GetParamBoolValue() const
```

AST · строки 133–146

```
135 Если (ParamType == EAIParamType::Bool)
137   Объявляет — float StoreValue = 0.0f;
138   Объявляет — FPropertyAccess::Result PropResult = ValueProp->GetValue(StoreValue);
139   Если (PropResult == FPropertyAccess::Success)
141     Возвращает (StoreValue > 0.0f) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
145 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1027457"></a>

## FEnvQueryParamInstanceCustomization::OnParamBoolValueChanged

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 148 · function

```
void FEnvQueryParamInstanceCustomization::OnParamBoolValueChanged(ECheckBoxState BoolValue) const
```

AST · строки 148–156

```
150 Если (ParamType == EAIParamType::Bool)
152   Объявляет — const float StoreValue = (BoolValue == ECheckBoxState::Checked) ? 1.0f : -1.0f;
153   Вызывает ValueProp->SetValue(StoreValue)
154   Записывает в CachedBool значение (BoolValue == ECheckBoxState::Checked)
```

<a id="sym-1027458"></a>

## FEnvQueryParamInstanceCustomization::GetParamNumValueVisibility

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 158 · function

```
EVisibility FEnvQueryParamInstanceCustomization::GetParamNumValueVisibility() const
```

AST · строки 158–161

```
160 Возвращает (ParamType == EAIParamType::Int || ParamType == EAIParamType::Float) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027459"></a>

## FEnvQueryParamInstanceCustomization::GetParamBoolValueVisibility

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 163 · function

```
EVisibility FEnvQueryParamInstanceCustomization::GetParamBoolValueVisibility() const
```

AST · строки 163–166

```
165 Возвращает (ParamType == EAIParamType::Bool) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027460"></a>

## FEnvQueryParamInstanceCustomization::GetHeaderDesc

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 168 · function

```
FText FEnvQueryParamInstanceCustomization::GetHeaderDesc() const
```

AST · строки 168–182

```
170 Объявляет — FString ParamName;
171 Если (NameProp->GetValue(ParamName) == FPropertyAccess::Success)
173   Выбор ветви — switch (ParamType)
175     Ветка EAIParamType::Float
175       Возвращает FText::FromString(FString::Printf(TEXT("%s = %s"), *ParamName, *FString::SanitizeFloat(CachedFloat)))
176     Ветка EAIParamType::Int
176       Возвращает FText::FromString(FString::Printf(TEXT("%s = %d"), *ParamName, CachedInt))
177     Ветка EAIParamType::Bool
177       Возвращает FText::FromString(FString::Printf(TEXT("%s = %s"), *ParamName, CachedBool ? TEXT("true") : TEXT("false")))
181 Возвращает FText::GetEmpty()
```

<a id="sym-1027461"></a>

## FEnvQueryParamInstanceCustomization::InitCachedTypes

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 184 · function

```
void FEnvQueryParamInstanceCustomization::InitCachedTypes()
```

AST · строки 184–202

```
186 Записывает в CachedBool значение false
187 Записывает в CachedFloat значение 0.0f
188 Записывает в CachedInt значение 0
190 Объявляет — uint8 EnumValue = 0;
191 Объявляет — FPropertyAccess::Result PropResult = TypeProp->GetValue(EnumValue);
192 Если (PropResult == FPropertyAccess::Success)
194   Записывает в ParamType значение (EAIParamType)EnumValue
195   Выбор ветви — switch (ParamType)
197     Ветка EAIParamType::Float
197       Записывает в CachedFloat значение GetParamNumValue().GetValue()
197       Выходит из ближайшего цикла или switch — break;
198     Ветка EAIParamType::Int
198       Записывает в CachedInt значение FMath::TruncToInt(GetParamNumValue().GetValue())
198       Выходит из ближайшего цикла или switch — break;
199     Ветка EAIParamType::Bool
199       Записывает в CachedBool значение (GetParamBoolValue() == ECheckBoxState::Checked)
199       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1027462"></a>

## FEnvQueryParamInstanceCustomization::OnTypeChanged

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.cpp, строка 204 · function

```
void FEnvQueryParamInstanceCustomization::OnTypeChanged()
```

AST · строки 204–218

```
206 Объявляет — uint8 EnumValue = 0;
207 Объявляет — FPropertyAccess::Result PropResult = TypeProp->GetValue(EnumValue);
208 Если (PropResult == FPropertyAccess::Success)
210   Записывает в ParamType значение (EAIParamType)EnumValue
211   Выбор ветви — switch (ParamType)
213     Ветка EAIParamType::Float
213       Вызывает OnParamNumValueChanged(CachedFloat)
213       Выходит из ближайшего цикла или switch — break;
214     Ветка EAIParamType::Int
214       Вызывает OnParamNumValueChanged(static_cast<float>(CachedInt))
214       Выходит из ближайшего цикла или switch — break;
215     Ветка EAIParamType::Bool
215       Вызывает OnParamBoolValueChanged(CachedBool ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
215       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1027463"></a>

## FEnvQueryParamInstanceCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FEnvQueryParamInstanceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027451)

<a id="sym-1027464"></a>

## FEnvQueryParamInstanceCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 27 · prototype

```
void FEnvQueryParamInstanceCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027452)

<a id="sym-1027465"></a>

## FEnvQueryParamInstanceCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 28 · prototype

```
void FEnvQueryParamInstanceCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027453)

<a id="sym-1027466"></a>

## FEnvQueryParamInstanceCustomization::GetParamNumValue

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 36 · prototype

```
TOptional<float> FEnvQueryParamInstanceCustomization::GetParamNumValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027454)

<a id="sym-1027467"></a>

## FEnvQueryParamInstanceCustomization::OnParamNumValueChanged

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 37 · prototype

```
void FEnvQueryParamInstanceCustomization::OnParamNumValueChanged(float FloatValue) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027455)

<a id="sym-1027468"></a>

## FEnvQueryParamInstanceCustomization::GetParamNumValueVisibility

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 38 · prototype

```
EVisibility FEnvQueryParamInstanceCustomization::GetParamNumValueVisibility() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027458)

<a id="sym-1027469"></a>

## FEnvQueryParamInstanceCustomization::GetParamBoolValue

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 40 · prototype

```
ECheckBoxState FEnvQueryParamInstanceCustomization::GetParamBoolValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027456)

<a id="sym-1027470"></a>

## FEnvQueryParamInstanceCustomization::OnParamBoolValueChanged

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 41 · prototype

```
void FEnvQueryParamInstanceCustomization::OnParamBoolValueChanged(ECheckBoxState BoolValue) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027457)

<a id="sym-1027471"></a>

## FEnvQueryParamInstanceCustomization::GetParamBoolValueVisibility

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 42 · prototype

```
EVisibility FEnvQueryParamInstanceCustomization::GetParamBoolValueVisibility() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027459)

<a id="sym-1027472"></a>

## FEnvQueryParamInstanceCustomization::GetHeaderDesc

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 44 · prototype

```
FText FEnvQueryParamInstanceCustomization::GetHeaderDesc() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027460)

<a id="sym-1027473"></a>

## FEnvQueryParamInstanceCustomization::OnTypeChanged

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 45 · prototype

```
void FEnvQueryParamInstanceCustomization::OnTypeChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027462)

<a id="sym-1027474"></a>

## FEnvQueryParamInstanceCustomization::InitCachedTypes

Source/Editor/DetailCustomizations/Private/EnvQueryParamInstanceCustomization.h, строка 46 · prototype

```
void FEnvQueryParamInstanceCustomization::InitCachedTypes()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027461)

<a id="sym-1027475"></a>

## FindString

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 77 · function

```
int FindString(const TArray<TSharedPtr<FString>> & StringArray,const FString & String)
```

AST · строки 77–86

```
78 Цикл — for (int i = 0; i < StringArray.Num(); i++)
80   Если (String.Equals(*StringArray[i].Get()))
82     Возвращает i
85 Возвращает INDEX_NONE
```

<a id="sym-1027476"></a>

## FFbxImportUIDetails::FFbxImportUIDetails

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 88 · function

```
FFbxImportUIDetails::FFbxImportUIDetails()
```

AST · строки 88–104

```
90 Записывает в CachedDetailBuilder значение nullptr
92 Вызывает LODGroupNames.Reset()
93 Вызывает UStaticMesh::GetLODGroups(LODGroupNames)
94 Цикл — for (int32 GroupIndex = 0; GroupIndex < LODGroupNames.Num(); ++GroupIndex)
96   Вызывает LODGroupOptions.Add(MakeShareable(new FString(LODGroupNames[GroupIndex].GetPlainNameString())))
99 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
100 Если (Editor != nullptr)
102   Вызывает Editor->RegisterForUndo(this)
```

<a id="sym-1027477"></a>

## FFbxImportUIDetails::~FFbxImportUIDetails

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 106 · function

```
FFbxImportUIDetails::~FFbxImportUIDetails()
```

AST · строки 106–113

```
108 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
109 Если (Editor != nullptr)
111   Вызывает Editor->UnregisterForUndo(this)
```

<a id="sym-1027478"></a>

## FFbxImportUIDetails::RefreshCustomDetail

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 115 · function

```
void FFbxImportUIDetails::RefreshCustomDetail()
```

AST · строки 115–121

```
117 Если (CachedDetailBuilder)
119   Вызывает CachedDetailBuilder->ForceRefreshDetails()
```

<a id="sym-1027479"></a>

## FFbxImportUIDetails::PostUndo

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 123 · function

```
void FFbxImportUIDetails::PostUndo(bool bSuccess)
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–127

```
126 Вызывает RefreshCustomDetail()
```

<a id="sym-1027480"></a>

## FFbxImportUIDetails::PostRedo

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 129 · function

```
void FFbxImportUIDetails::PostRedo(bool bSuccess)
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–133

```
132 Вызывает RefreshCustomDetail()
```

<a id="sym-1027481"></a>

## FFbxImportUIDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 136 · function

```
TSharedRef<IDetailCustomization> FFbxImportUIDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FFbxImportUIDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает MakeShareable( new FFbxImportUIDetails )
```

<a id="sym-1027482"></a>

## SkipImportProperty

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 141 · function

```
bool SkipImportProperty(TSharedPtr<IPropertyHandle> Handle,const FString & MetaData,const bool bImportGeoOnly,const bool bImportRigOnly)
```

AST · строки 141–158

```
143 Объявляет — TArray<FString> Types;
144 Вызывает MetaData.ParseIntoArray(Types, TEXT("|"), 1)
145 Если (bImportRigOnly && Types.Contains(TEXT("GeoOnly")))
147   Возвращает true
149 Если (bImportGeoOnly && Types.Contains(TEXT("RigOnly")))
151   Возвращает true
153 Если ((bImportGeoOnly || bImportRigOnly) && Types.Contains(TEXT("RigAndGeo")))
155   Возвращает true
157 Возвращает false
```

<a id="sym-1027483"></a>

## FFbxImportUIDetails::ShowCompareResult

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 160 · function

```
bool FFbxImportUIDetails::ShowCompareResult()
```

AST · строки 160–258

```
162 Объявляет — bool bHasMaterialConflict = false;
163 Объявляет — ImportCompareHelper::ECompareResult SkeletonCompareResult = ImportCompareHelper::ECompareResult::SCR_None;
164 Объявляет — bool bShowCompareResult = ImportUI->bIsReimport && ImportUI->ReimportMesh != nullptr && ImportUI->OnUpdateCompareFbx.IsBound();
165 Если (bShowCompareResult)
168   Вызывает ImportUI->OnUpdateCompareFbx.Execute()
169   Записывает в bHasMaterialConflict значение ImportUI->MaterialCompareData.HasConflict()
170   Записывает в SkeletonCompareResult значение ImportUI->SkeletonCompareData.CompareResult
171   Если (bHasMaterialConflict || SkeletonCompareResult != ImportCompareHelper::ECompareResult::SCR_None)
173     Объявляет — FName ConflictCategoryName = TEXT("Conflicts");
174     Объявляет — IDetailCategoryBuilder& CategoryBuilder = CachedDetailBuilder->EditCategory(ConflictCategoryName, LOCTEXT("CategoryConflictsName", "Conflicts"), ECategoryPriority::Important);
175     Объявляет — auto BuildConflictRow = [this, &CategoryBuilder](const FText& CategoryName, const FText& Conflict_NameContent, const FText& Conflict_ButtonTooltip, const FText& Conflict_ButtonText, EConflictDialogType DialogType, const FSlateBrush* Brush, const FText& Conflict_IconTooltip) { CategoryBuilder.AddCustomRow(CategoryName).WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(2.0f, 2.0f, 5.0f, 2.0f) [ SNew(SImage) .ToolTipText(Conflict_IconTooltip) .Image(Brush) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Conflict_NameContent) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(Conflict_ButtonTooltip) .OnClicked(this, &FFbxImportUIDetails::ShowConflictDialog, DialogType) .Content() [ SNew(STextBlock) .Text(Conflict_ButtonText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]; };
215     Если (bHasMaterialConflict)
217       Вызывает BuildConflictRow(LOCTEXT("MaterialConflict_RowFilter", "Material conflict"), LOCTEXT("MaterialConflict_NameContent", "Unmatched Materials"), LOCTEXT("MaterialConflict_ButtonShowTooltip", "Show a detailed view of the materials conflict."), LOCTEXT("MaterialConflict_ButtonShow", "Show Conflict"), EConflictDialogType::Conflict_Material, FAppStyle::GetBrush("Icons.Error"), LOCTEXT("MaterialConflict_IconTooltip", "There is one or more material(s) that do not match.") )
227     Если (SkeletonCompareResult != ImportCompareHelper::ECompareResult::SCR_None)
229       Объявляет — FText IconTooltip;
230       Если ((SkeletonCompareResult & ImportCompareHelper::ECompareResult::SCR_SkeletonBadRoot) > ImportCompareHelper::ECompareResult::SCR_None)
232         Записывает в IconTooltip значение (LOCTEXT("SkeletonConflictBadRoot_IconTooltip", "(Error) Root bone: The root bone of the incoming fbx do not match the root bone of the current skeletalmesh asset. Import will probably fail!"))
234       Иначе
234         Если ((SkeletonCompareResult & ImportCompareHelper::ECompareResult::SCR_SkeletonMissingBone) > ImportCompareHelper::ECompareResult::SCR_None)
236           Записывает в IconTooltip значение (LOCTEXT("SkeletonConflictDeletedBones_IconTooltip", "(Warning) Deleted bones: Some bones of the of the current skeletalmesh asset are not use by the incoming fbx."))
238         Иначе
240           Записывает в IconTooltip значение (LOCTEXT("SkeletonConflictAddedBones_IconTooltip", "(Info) Added bones: Some bones in the incoming fbx do not exist in the current skeletalmesh asset."))
243       Объявляет — const FSlateBrush* Brush = (SkeletonCompareResult & ImportCompareHelper::ECompareResult::SCR_SkeletonBadRoot) > ImportCompareHelper::ECompareResult::SCR_None ? FAppStyle::GetBrush("Icons.Error") : (SkeletonCompareResult & ImportCompareHelper::ECompareResult::SCR_SkeletonMissingBone) > ImportCompareHelper::ECompareResult::SCR_None ? FAppStyle::GetBrush("Icons.Warning") : FAppStyle::GetBrush("Icons.Info");
247       Вызывает BuildConflictRow(LOCTEXT("SkeletonConflict_RowFilter", "Skeleton conflict"), LOCTEXT("SkeletonConflict_NameContent", "Unmatched Skeleton joints"), LOCTEXT("SkeletonConflict_ButtonShowTooltip", "Show a detailed view of the skeleton joints conflict."), LOCTEXT("SkeletonConflict_ButtonShow", "Show Conflict"), EConflictDialogType::Conflict_Skeleton, Brush, IconTooltip)
257 Возвращает bShowCompareResult
```

<a id="sym-1027484"></a>

## FFbxImportUIDetails::ShowCompareResult::__anon606477c30102

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 176 · function

```
FFbxImportUIDetails::ShowCompareResult::__anon606477c30102(const FText& CategoryName, const FText& Conflict_NameContent, const FText& Conflict_ButtonTooltip, const FText& Conflict_ButtonText, EConflictDialogType DialogType, const FSlateBrush* Brush, const FText& Conflict_IconTooltip)
```

Лямбда AST · строки 176–213

```
175 Захват лямбды — [this, &CategoryBuilder]
177 Операция — CategoryBuilder.AddCustomRow(CategoryName).WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(2.0f, 2.0f, 5.0f, 2.0f) [ SNew(SImage) .ToolTipText(Conflict_IconTooltip) .Image(Brush) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Conflict_NameContent) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(Conflict_ButtonTooltip) .OnClicked(this, &FFbxImportUIDetails::ShowConflictDialog, DialogType) .Content() [ SNew(STextBlock) .Text(Conflict_ButtonText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-1027485"></a>

## FFbxImportUIDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 260 · function

```
void FFbxImportUIDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 260–721

```
262 Записывает в CachedDetailBuilder значение &DetailBuilder
263 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
264 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditingObjects)
265 Вызывает check(EditingObjects.Num() == 1)
267 Записывает в ImportUI значение Cast<UFbxImportUI>(EditingObjects[0].Get())
269 Объявляет — auto GetClassPermission = [](UClass* Class, EAssetClassAction ClassAction) { IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get(); TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(ClassAction); if (Class && AssetClassPermissionList && AssetClassPermissionList->HasFiltering()) { return AssetClassPermissionList->PassesFilter(Class->GetPathName()); } return true; };
279 Объявляет — bool bShowPhysicsAssetOptions = GetClassPermission(UPhysicsAsset::StaticClass(), EAssetClassAction::ImportAsset);
281 Объявляет — bool bShowCompareResult = ShowCompareResult();
283 Объявляет — auto AddRefreshCustomDetailEvent = [this](TSharedPtr<IPropertyHandle> Handle) { Handle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::RefreshCustomDetail)); };
288 Объявляет — auto SetupRefreshForHandle = [this, &bShowCompareResult, &AddRefreshCustomDetailEvent](TSharedPtr<IPropertyHandle> Handle) { if (bShowCompareResult && Handle->GetProperty() != nullptr) { FProperty* Property = Handle->GetProperty(); if (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxImportUI, Skeleton) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportRigidMesh) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, bImportMeshesInBoneHierarchy) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, bCombineMeshes) ) { AddRefreshCustomDetailEvent(Handle); } } };
304 Объявляет — bool bImportGeoOnly = false;
305 Объявляет — bool bImportRigOnly = false;
308 Объявляет — IDetailCategoryBuilder& MeshCategory = DetailBuilder.EditCategory("Mesh", FText::GetEmpty(), ECategoryPriority::Important);
309 Объявляет — IDetailCategoryBuilder& TransformCategory = DetailBuilder.EditCategory("Transform");
310 Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryDefaultProperties;
311 Объявляет — TArray<TSharedPtr<IPropertyHandle>> ExtraProperties;
314 Объявляет — TSharedRef<IPropertyHandle> StaticMeshDataProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, StaticMeshImportData));
315 Объявляет — TSharedRef<IPropertyHandle> SkeletalMeshDataProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, SkeletalMeshImportData));
316 Объявляет — TSharedRef<IPropertyHandle> AnimSequenceDataProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, AnimSequenceImportData));
317 Вызывает DetailBuilder.HideProperty(StaticMeshDataProp)
318 Вызывает DetailBuilder.HideProperty(SkeletalMeshDataProp)
319 Вызывает DetailBuilder.HideProperty(AnimSequenceDataProp)
321 Объявляет — TSharedPtr<IPropertyHandle> SK_ImportContent_DataProp = SkeletalMeshDataProp->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, ImportContentType));
322 Вызывает AddRefreshCustomDetailEvent(SK_ImportContent_DataProp)
324 Объявляет — TSharedRef<IPropertyHandle> ImportMaterialsProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportMaterials));
325 Вызывает ImportMaterialsProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::ImportMaterialsChanged))
327 Объявляет — TSharedRef<IPropertyHandle> ImportAutoComputeLodDistancesProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bAutoComputeLodDistances));
328 Вызывает ImportAutoComputeLodDistancesProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::ImportAutoComputeLodDistancesChanged))
330 Объявляет — TSharedPtr<IPropertyHandle> ImportMeshLODsProp = StaticMeshDataProp->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, bImportMeshLODs));
331 Вызывает ImportMeshLODsProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::RefreshCustomDetail))
333 Вызывает MeshCategory.GetDefaultProperties(CategoryDefaultProperties)
336 Выбор ветви — switch(ImportUI->MeshTypeToImport)
338   Ветка FBXIT_StaticMesh
341     Объявляет — TSharedRef<IPropertyHandle> MinimumLodNumberProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, MinimumLodNumber));
342     Вызывает MinimumLodNumberProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::ValidateLodSettingsChanged, MinimumLodNumberID))
344     Объявляет — TSharedRef<IPropertyHandle> LodNumberProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, LodNumber));
345     Вызывает LodNumberProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::ValidateLodSettingsChanged, LodNumberID))
347     Вызывает CollectChildPropertiesRecursive(StaticMeshDataProp, ExtraProperties)
349     Выходит из ближайшего цикла или switch — break;
350   Ветка FBXIT_SkeletalMesh
352     Записывает в bImportGeoOnly значение ImportUI->SkeletalMeshImportData->ImportContentType == EFBXImportContentType::FBXICT_Geometry
353     Записывает в bImportRigOnly значение ImportUI->SkeletalMeshImportData->ImportContentType == EFBXImportContentType::FBXICT_SkinningWeights
354     Если (ImportUI->bImportMesh)
356       Вызывает CollectChildPropertiesRecursive(SkeletalMeshDataProp, ExtraProperties)
358     Иначе
360       Записывает в ImportUI->MeshTypeToImport значение FBXIT_Animation
363     Выходит из ближайшего цикла или switch — break;
364   Ветка default
365     Выходит из ближайшего цикла или switch — break;
367 Объявляет — EFBXImportType ImportType = ImportUI->MeshTypeToImport;
370 Если (ImportUI->bIsReimport || ImportType != FBXIT_StaticMesh || !ImportUI->StaticMeshImportData->bImportMeshLODs)
372   Вызывает DetailBuilder.HideCategory(FName(TEXT("LodSettings")))
374 Иначе
376   Объявляет — int32 ShowMaxLodIndex = (ImportUI->bAutoComputeLodDistances ? 0 : ImportUI->LodNumber > 0 ? ImportUI->LodNumber : MAX_STATIC_MESH_LODS) - 1;
377   Цикл — for (int32 LodIndex = 0; LodIndex < MAX_STATIC_MESH_LODS; ++LodIndex)
379     Если (LodIndex <= ShowMaxLodIndex)
381       Переходит к следующей итерации — continue;
383     Объявляет — TArray<FStringFormatArg> Args;
384     Вызывает Args.Add(TEXT("LodDistance"))
385     Вызывает Args.Add(FString::FromInt(LodIndex))
386     Объявляет — FString LodDistancePropertyName = FString::Format(TEXT("{0}{1}"), Args);
387     Объявляет — TSharedRef<IPropertyHandle> Handle = DetailBuilder.GetProperty(FName(*LodDistancePropertyName));
388     Объявляет — FProperty* Property = Handle->GetProperty();
389     Если (Property != nullptr && Property->GetName().Compare(LodDistancePropertyName) == 0)
391       Вызывает DetailBuilder.HideProperty(Handle)
396 Если (ImportType != FBXIT_Animation)
399   Объявляет — TSharedRef<IPropertyHandle> Prop = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportAsSkeletal));
400   Если (!ImportUI->bIsReimport)
402     Вызывает Prop->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::MeshImportModeChanged))
403     Вызывает MeshCategory.AddProperty(Prop)
405   Иначе
407     Вызывает DetailBuilder.HideProperty(Prop)
412 Объявляет — TSharedRef<IPropertyHandle> ImportMeshProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportMesh));
413 Если (ImportUI->OriginalImportType == FBXIT_SkeletalMesh && ImportType != FBXIT_StaticMesh && !ImportUI->bIsReimport)
415   Вызывает ImportMeshProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::ImportMeshToggleChanged))
416   Вызывает MeshCategory.AddProperty(ImportMeshProp)
418 Иначе
420   Вызывает DetailBuilder.HideProperty(ImportMeshProp)
423 Перебор — for(TSharedRef<IPropertyHandle> Handle : CategoryDefaultProperties)
425   Объявляет — FString MetaData = Handle->GetMetaData(TEXT("ImportType"));
426   Если (!IsImportTypeMetaDataValid(ImportType, MetaData))
428     Вызывает DetailBuilder.HideProperty(Handle)
430   Иначе
430     Если (ImportUI->bIsReimport && Handle->GetBoolMetaData(TEXT("ReimportRestrict")))
432       Вызывает DetailBuilder.HideProperty(Handle)
434     Иначе
436       Вызывает SetupRefreshForHandle(Handle)
440 Если (!bShowPhysicsAssetOptions)
442   Объявляет — TSharedRef<IPropertyHandle> CreatePhysicsAssetProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bCreatePhysicsAsset));
443   Вызывает DetailBuilder.HideProperty(CreatePhysicsAssetProperty)
444   Записывает в ImportUI->bCreatePhysicsAsset значение false
447 Объявляет — TMap<FString, TArray<TSharedPtr<IPropertyHandle>>> SubCategoriesProperties;
448 Объявляет — TMap<FString, bool > SubCategoriesAdvanced;
449 Объявляет — TMap<FString, FText > SubCategoriesTooltip;
451 Перебор — for(TSharedPtr<IPropertyHandle> Handle : ExtraProperties)
453   Объявляет — FProperty* Property = Handle->GetProperty();
454   Объявляет — FString ImportTypeMetaData = Handle->GetMetaData(TEXT("ImportType"));
455   Объявляет — const FString& CategoryMetaData = Handle->GetMetaData(TEXT("ImportCategory"));
456   Объявляет — const FString& SubCategoryData = Handle->GetMetaData(TEXT("SubCategory"));
457   Объявляет — bool bSkip = (bImportGeoOnly || bImportRigOnly) && SkipImportProperty(Handle, ImportTypeMetaData, bImportGeoOnly, bImportRigOnly);
458   Если (!ImportUI->bAllowContentTypeImport && Property != nullptr && Property == SK_ImportContent_DataProp->GetProperty())
460     Записывает в bSkip значение true
464   Обновляет bSkip операцией |= с ImportUI->bIsReimport && Handle->GetBoolMetaData(TEXT("ReimportRestrict"))
466   Если (!bSkip && IsImportTypeMetaDataValid(ImportType, ImportTypeMetaData))
469     Если (!CategoryMetaData.IsEmpty())
472       Объявляет — IDetailCategoryBuilder& CustomCategory = DetailBuilder.EditCategory(*CategoryMetaData);
473       Вызывает CustomCategory.AddProperty(Handle)
475     Иначе
475       Если (!SubCategoryData.IsEmpty())
478         Объявляет — FString SubCategoryLocalizeName = SubCategoryData;
479         Если (SubCategoryData.Equals(TEXT("Thresholds")))
481           Записывает в SubCategoryLocalizeName значение LOCTEXT("Thresholds_subcategory_name", "Thresholds").ToString()
483         Объявляет — TArray<TSharedPtr<IPropertyHandle> >& SubCategoryProperties = SubCategoriesProperties.FindOrAdd(SubCategoryLocalizeName);
484         Вызывает SubCategoryProperties.Add(Handle)
485         Объявляет — bool& SubCategoryAdvanced = SubCategoriesAdvanced.FindOrAdd(SubCategoryLocalizeName);
486         Объявляет — FText& SubCategoryTooltip = SubCategoriesTooltip.FindOrAdd(SubCategoryLocalizeName);
487         Если (SubCategoryData.Equals(TEXT("Thresholds")))
489           Записывает в SubCategoryAdvanced значение true
490           Записывает в SubCategoryTooltip значение LOCTEXT("Thresholds_subcategory_tooltip", "Thresholds for when a vertex is considered the same as another vertex")
493       Иначе
496         Объявляет — IDetailPropertyRow& PropertyRow = MeshCategory.AddProperty(Handle);
498         Если (Property != nullptr)
500           Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, StaticMeshLODGroup))
503             Если (ImportUI->bIsReimport)
505               Вызывает PropertyRow.Visibility(EVisibility::Collapsed)
507             Иначе
509               Вызывает SetStaticMeshLODGroupWidget(PropertyRow, Handle)
513           Если (ImportType == FBXIT_StaticMesh)
515             Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, VertexOverrideColor))
518               Записывает в VertexColorImportOptionHandle значение StaticMeshDataProp->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, VertexColorImportOption))
520               Вызывает PropertyRow.IsEnabled(TAttribute<bool>(this, &FFbxImportUIDetails::GetVertexOverrideColorEnabledState))
523           Иначе
525             Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, VertexOverrideColor))
528               Записывает в SkeletalMeshVertexColorImportOptionHandle значение SkeletalMeshDataProp->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, VertexColorImportOption))
530               Вызывает PropertyRow.IsEnabled(TAttribute<bool>(this, &FFbxImportUIDetails::GetSkeletalMeshVertexOverrideColorEnabledState))
537     Вызывает SetupRefreshForHandle(Handle)
542 Вызывает AddSubCategory(DetailBuilder, "Mesh", SubCategoriesProperties, SubCategoriesAdvanced, SubCategoriesTooltip)
545 Объявляет — IDetailCategoryBuilder& AnimCategory = DetailBuilder.EditCategory("Animation", FText::GetEmpty(), ECategoryPriority::Important);
547 Вызывает CategoryDefaultProperties.Empty()
548 Вызывает AnimCategory.GetDefaultProperties(CategoryDefaultProperties)
549 Перебор — for(TSharedRef<IPropertyHandle> Handle : CategoryDefaultProperties)
551   Объявляет — FString MetaData = Handle->GetMetaData(TEXT("ImportType"));
552   Объявляет — bool bSkip = (bImportGeoOnly || bImportRigOnly) && SkipImportProperty(Handle, MetaData, bImportGeoOnly, bImportRigOnly);
553   Если (!IsImportTypeMetaDataValid(ImportType, MetaData))
555     Вызывает DetailBuilder.HideProperty(Handle)
559 Если (ImportType == FBXIT_Animation || (ImportType == FBXIT_SkeletalMesh && !bImportGeoOnly && !ImportUI->bIsReimport))
561   Вызывает ExtraProperties.Empty()
562   Вызывает CollectChildPropertiesRecursive(AnimSequenceDataProp, ExtraProperties)
565   Объявляет — TSharedRef<IPropertyHandle> ImportAnimProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportAnimations));
567   Вызывает DetailBuilder.HideProperty(ImportAnimProp)
568   Если (ImportType == FBXIT_Animation)
570     Записывает в ImportUI->bImportAnimations значение true
572   Иначе
574     Вызывает AnimCategory.AddProperty(ImportAnimProp)
577   Перебор — for(TSharedPtr<IPropertyHandle> Handle : ExtraProperties)
579     Объявляет — const FString& CategoryMetaData = Handle->GetMetaData(TEXT("ImportCategory"));
580     Если (Handle->GetProperty()->GetOwner<UObject>() == UFbxAnimSequenceImportData::StaticClass() && CategoryMetaData.IsEmpty())
584       Объявляет — IDetailPropertyRow& PropertyRow = AnimCategory.AddProperty(Handle);
586     Иначе
586       Если (ImportType == FBXIT_Animation && !CategoryMetaData.IsEmpty())
589         Объявляет — IDetailCategoryBuilder& CustomCategory = DetailBuilder.EditCategory(*CategoryMetaData);
590         Вызывает CustomCategory.AddProperty(Handle)
594 Иначе
597   Вызывает CategoryDefaultProperties.Empty()
598   Вызывает AnimCategory.GetDefaultProperties(CategoryDefaultProperties)
600   Перебор — for(TSharedRef<IPropertyHandle> Handle : CategoryDefaultProperties)
602     Вызывает DetailBuilder.HideProperty(Handle)
607 Объявляет — IDetailCategoryBuilder& MaterialCategory = DetailBuilder.EditCategory("Material");
608 Если (ImportUI->bIsReimport || ImportType == FBXIT_Animation || bImportRigOnly)
611   Вызывает DetailBuilder.HideCategory("Material")
613 Иначе
615   Объявляет — TSharedRef<IPropertyHandle> ImportMaterialPropHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportMaterials));
617   Объявляет — TSharedRef<IPropertyHandle> TextureDataProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxImportUI, TextureImportData));
618   Вызывает DetailBuilder.HideProperty(TextureDataProp)
620   Вызывает ExtraProperties.Empty()
621   Вызывает CollectChildPropertiesRecursive(TextureDataProp, ExtraProperties)
624   Объявляет — TSharedPtr<IPropertyHandle> MaterialLocationPropHandle;
625   Перебор — for (TSharedPtr<IPropertyHandle> Handle : ExtraProperties)
628     Если (Handle->GetProperty()->GetOwner<UObject>() == UFbxTextureImportData::StaticClass())
630       Если (Handle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxTextureImportData, MaterialSearchLocation))
632         Записывает в MaterialLocationPropHandle значение Handle
643   Вызывает DetailBuilder.HideProperty(MaterialLocationPropHandle)
644   Вызывает MaterialCategory.AddProperty(MaterialLocationPropHandle)
645   Вызывает DetailBuilder.HideProperty(ImportMaterialPropHandle)
646   Вызывает ConstructMaterialImportMethod(ImportMaterialPropHandle, MaterialCategory)
648   Перебор — for(TSharedPtr<IPropertyHandle> Handle : ExtraProperties)
651     Если (Handle->GetProperty()->GetOwner<UObject>() == UFbxTextureImportData::StaticClass())
653       Если (Handle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxTextureImportData, BaseMaterialName))
655         Если (ImportUI->bImportMaterials && ImportUI->TextureImportData->bUseBaseMaterial)
657           Вызывает ConstructBaseMaterialUI(Handle, MaterialCategory)
660       Иначе
660         Если (Handle != MaterialLocationPropHandle)
662           Вызывает MaterialCategory.AddProperty(Handle)
667   Объявляет — TSharedPtr<IPropertyHandle> ReorderMaterialToFbxOrderProp = nullptr;
668   Если (ImportUI->MeshTypeToImport == FBXIT_StaticMesh)
670     Записывает в ReorderMaterialToFbxOrderProp значение StaticMeshDataProp->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, bReorderMaterialToFbxOrder))
672   Иначе
672     Если (ImportUI->MeshTypeToImport == FBXIT_SkeletalMesh)
674       Записывает в ReorderMaterialToFbxOrderProp значение SkeletalMeshDataProp->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, bReorderMaterialToFbxOrder))
677   Вызывает MaterialCategory.AddProperty(ReorderMaterialToFbxOrderProp)
681 Объявляет — IDetailCategoryBuilder& InformationCategory = DetailBuilder.EditCategory("FbxFileInformation", FText::GetEmpty());
682 Вызывает CategoryDefaultProperties.Empty()
683 Вызывает InformationCategory.GetDefaultProperties(CategoryDefaultProperties)
684 Перебор — for (TSharedRef<IPropertyHandle> Handle : CategoryDefaultProperties)
686   Объявляет — FString MetaData = Handle->GetMetaData(TEXT("ImportType"));
687   Вызывает DetailBuilder.HideProperty(Handle)
688   Если (IsImportTypeMetaDataValid(ImportType, MetaData))
690     Объявляет — FDetailWidgetRow& WidgetRow = DetailBuilder.AddCustomRowToCategory(Handle, Handle->GetPropertyDisplayName());
691     Объявляет — FText PropertyValue;
692     Вызывает Handle->GetValueAsDisplayText(PropertyValue)
693     Операция — WidgetRow.NameContent() .HAlign(HAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Margin(FMargin(2.0f, 2.0f)) .Text(Handle->GetPropertyDisplayName()) .ToolTipText(Handle->GetToolTipText()) ] ]
706     Операция — WidgetRow.ValueContent() .HAlign(HAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Margin(FMargin(2.0f, 2.0f)) .Text(PropertyValue) .ToolTipText(PropertyValue) ] ]
```

<a id="sym-1027486"></a>

## FFbxImportUIDetails::CustomizeDetails::__anon606477c30202

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 270 · function

```
FFbxImportUIDetails::CustomizeDetails::__anon606477c30202(UClass* Class, EAssetClassAction ClassAction)
```

Лямбда AST · строки 270–278

```
269 Захват лямбды — []
271 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
272 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(ClassAction);
273 Если (Class && AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
275   Возвращает AssetClassPermissionList->PassesFilter(Class->GetPathName())
277 Возвращает true
```

<a id="sym-1027487"></a>

## FFbxImportUIDetails::CustomizeDetails::__anon606477c30302

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 284 · function

```
FFbxImportUIDetails::CustomizeDetails::__anon606477c30302(TSharedPtr<IPropertyHandle> Handle)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [this]
285 Вызывает Handle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::RefreshCustomDetail))
```

<a id="sym-1027488"></a>

## FFbxImportUIDetails::CustomizeDetails::__anon606477c30402

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 289 · function

```
FFbxImportUIDetails::CustomizeDetails::__anon606477c30402(TSharedPtr<IPropertyHandle> Handle)
```

Лямбда AST · строки 289–302

```
288 Захват лямбды — [this, &bShowCompareResult, &AddRefreshCustomDetailEvent]
290 Если (bShowCompareResult && Handle->GetProperty() != nullptr)
292   Объявляет — FProperty* Property = Handle->GetProperty();
293   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxImportUI, Skeleton) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxImportUI, bImportRigidMesh) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, bImportMeshesInBoneHierarchy) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, bCombineMeshes) )
299     Вызывает AddRefreshCustomDetailEvent(Handle)
```

<a id="sym-1027489"></a>

## FFbxImportUIDetails::AddSubCategory

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 723 · function

```
void FFbxImportUIDetails::AddSubCategory(IDetailLayoutBuilder & DetailBuilder,FName MainCategoryName,TMap<FString,TArray<TSharedPtr<IPropertyHandle>>> & SubCategoriesProperties,TMap<FString,bool> & SubCategoriesAdvanced,TMap<FString,FText> & SubCategoriesTooltip)
```

AST · строки 723–751

```
725 Объявляет — IDetailCategoryBuilder& MainCategory = DetailBuilder.EditCategory(MainCategoryName);
727 Перебор — for (auto Kvp : SubCategoriesProperties)
729   Объявляет — FString& SubCategoryName = Kvp.Key;
730   Объявляет — TArray<TSharedPtr<IPropertyHandle>>& SubCategoryProperties = Kvp.Value;
731   Объявляет — bool SubCategoryAdvanced = SubCategoriesAdvanced[Kvp.Key];
732   Объявляет — IDetailGroup& Group = MainCategory.AddGroup(FName(*SubCategoryName), FText::FromString(SubCategoryName), SubCategoryAdvanced);
733   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < SubCategoryProperties.Num(); ++PropertyIndex)
735     Объявляет — TSharedPtr<IPropertyHandle>& PropertyHandle = SubCategoryProperties[PropertyIndex];
736     Вызывает DetailBuilder.HideProperty(PropertyHandle)
737     Вызывает Group.AddPropertyRow(PropertyHandle.ToSharedRef())
739   Объявляет — const FText& SubCategoryTooltip = SubCategoriesTooltip[Kvp.Key];
740   Если (!SubCategoryTooltip.IsEmpty())
742     Объявляет — FDetailWidgetRow& GroupHeaderRow = Group.HeaderRow();
743     Записывает в GroupHeaderRow.NameContent().Widget значение SNew(SBox) [ SNew(STextBlock) .Text(FText::FromString(SubCategoryName)) .ToolTipText(SubCategoryTooltip) ]
```

<a id="sym-1027490"></a>

## FFbxImportUIDetails::ConstructMaterialImportMethod

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 753 · function

```
void FFbxImportUIDetails::ConstructMaterialImportMethod(TSharedPtr<IPropertyHandle> ImportMaterialPropHandle,IDetailCategoryBuilder & MaterialCategory)
```

AST · строки 753–789

```
755 Если (ImportUI->TextureImportData->BaseMaterialName.IsValid())
758   Записывает в ImportUI->TextureImportData->bUseBaseMaterial значение true
761 Объявляет — const UEnum* MaterialImportMethodEnum = StaticEnum< EMaterialImportMethod >();
762 Записывает в SelectedMaterialImportMethod значение ImportUI->bImportMaterials ? (ImportUI->TextureImportData->bUseBaseMaterial ? EMaterialImportMethod::CreateNewInstancedMaterials : EMaterialImportMethod::CreateNewMaterials) : EMaterialImportMethod::DoNotCreateMaterialString
766 Операция — MaterialCategory.AddCustomRow(LOCTEXT("MaterialImportMethod", "Material Import Method")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("MaterialImportMethod", "Material Import Method")) .ToolTipText(LOCTEXT("MaterialImportMethodToolTip", "How materials are created when the importer cannot found it using the search location.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) [ SNew(SEnumComboBox, MaterialImportMethodEnum) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &FFbxImportUIDetails::OnMaterialImportMethodChanged)) .CurrentValue(this, &FFbxImportUIDetails::GetMaterialImportMethodValue) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-1027491"></a>

## FFbxImportUIDetails::ConstructBaseMaterialUI

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 791 · function

```
void FFbxImportUIDetails::ConstructBaseMaterialUI(TSharedPtr<IPropertyHandle> Handle,IDetailCategoryBuilder & MaterialCategory)
```

AST · строки 791–1055

```
793 Объявляет — IDetailPropertyRow &MaterialPropertyRow = MaterialCategory.AddProperty(Handle);
794 Вызывает Handle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FFbxImportUIDetails::BaseMaterialChanged))
795 Объявляет — UMaterialInterface *MaterialInstanceProperty = Cast<UMaterialInterface>(ImportUI->TextureImportData->BaseMaterialName.TryLoad());
796 Если (MaterialInstanceProperty == nullptr)
798   Завершает вызов без значения
800 Объявляет — UMaterial *Material = MaterialInstanceProperty->GetMaterial();
801 Если (Material == nullptr)
803   Завершает вызов без значения
806 Вызывает BaseColorNames.Empty()
807 Вызывает BaseTextureNames.Empty()
808 Вызывает BaseColorNames.Add(MakeShareable(new FString(DoNotOverrideString)))
809 Вызывает BaseTextureNames.Add(MakeShareable(new FString(DoNotOverrideString)))
810 Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
811 Объявляет — TArray<FGuid> Guids;
812 Объявляет — float MinDesiredWidth = 150.0f;
813 Объявляет — TSharedPtr<SWidget> NameWidget;
814 Объявляет — TSharedPtr<SWidget> ValueWidget;
815 Объявляет — FDetailWidgetRow Row;
816 Вызывает MaterialPropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
817 Объявляет — int InitialSelect = INDEX_NONE;
820 Вызывает Material->GetAllVectorParameterInfo(OutParameterInfo, Guids)
821 Если (OutParameterInfo.Num() > 0)
823   Перебор — for (FMaterialParameterInfo &ParameterInfo : OutParameterInfo)
825     Вызывает BaseColorNames.Add(MakeShareable(new FString(ParameterInfo.Name.ToString())))
828 Вызывает OutParameterInfo.Empty()
829 Вызывает Material->GetAllTextureParameterInfo(OutParameterInfo, Guids)
830 Если (OutParameterInfo.Num() > 0)
832   Перебор — for (FMaterialParameterInfo &ParameterInfo : OutParameterInfo)
834     Вызывает BaseTextureNames.Add(MakeShareable(new FString(ParameterInfo.Name.ToString())))
837 Если (BaseColorNames.Num() > 1)
839   Записывает в InitialSelect значение FindString(BaseColorNames, ImportUI->TextureImportData->BaseColorName)
840   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
841   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseColorProperty", "Base Color Property")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseColorProperty", "Base Color Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseColorNames) .ToolTip(SNew(SToolTip).Text(LOCTEXT("BaseColorFBXImportToolTip", "When there is no diffuse texture in the imported material this color property will be used to fill a contant color value instead."))) .OnSelectionChanged(this, &FFbxImportUIDetails::OnBaseColor) .InitiallySelectedItem(BaseColorNames[InitialSelect]) ] ] ]
868 Если (BaseTextureNames.Num() > 1)
870   Записывает в InitialSelect значение FindString(BaseTextureNames, ImportUI->TextureImportData->BaseDiffuseTextureName)
871   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
872   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseTextureProperty", "Base Texture Property")).NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseTextureProperty", "Base Texture Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseTextureNames) .OnSelectionChanged(this, &FFbxImportUIDetails::OnDiffuseTextureColor) .InitiallySelectedItem(BaseTextureNames[InitialSelect]) ] ] ]
897   Записывает в InitialSelect значение FindString(BaseTextureNames, ImportUI->TextureImportData->BaseNormalTextureName)
898   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
899   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseNormalTextureProperty", "Base Normal Texture Property")).NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseNormalTextureProperty", "Base Normal Texture Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseTextureNames) .OnSelectionChanged(this, &FFbxImportUIDetails::OnNormalTextureColor) .InitiallySelectedItem(BaseTextureNames[InitialSelect]) ] ] ]
924 Если (BaseColorNames.Num() > 1)
927   Записывает в InitialSelect значение FindString(BaseColorNames, ImportUI->TextureImportData->BaseEmissiveColorName)
928   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
929   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseEmissiveColorProperty", "Base Emissive Color Property")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseEmissiveColorProperty", "Base Emissive Color Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseColorNames) .ToolTip(SNew(SToolTip).Text(LOCTEXT("BaseEmissiveColorFBXImportToolTip", "When there is no emissive texture in the imported material this emissive color property will be used to fill a contant color value instead."))) .OnSelectionChanged(this, &FFbxImportUIDetails::OnEmissiveColor) .InitiallySelectedItem(BaseColorNames[InitialSelect]) ] ] ]
956 Если (BaseTextureNames.Num() > 1)
959   Записывает в InitialSelect значение FindString(BaseTextureNames, ImportUI->TextureImportData->BaseEmmisiveTextureName)
960   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
961   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseEmissiveTextureProperty", "Base Emissive Texture Property")).NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseEmissiveTextureProperty", "Base Emissive Texture Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseTextureNames) .OnSelectionChanged(this, &FFbxImportUIDetails::OnEmmisiveTextureColor) .InitiallySelectedItem(BaseTextureNames[InitialSelect]) ] ] ]
986   Записывает в InitialSelect значение FindString(BaseTextureNames, ImportUI->TextureImportData->BaseSpecularTextureName)
987   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
988   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseSpecularTextureProperty", "Base Specular Texture Property")).NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseSpecularTextureProperty", "Base Specular Texture Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseTextureNames) .OnSelectionChanged(this, &FFbxImportUIDetails::OnSpecularTextureColor) .InitiallySelectedItem(BaseTextureNames[InitialSelect]) ] ] ]
1013   Записывает в InitialSelect значение FindString(BaseTextureNames, ImportUI->TextureImportData->BaseOpacityTextureName)
1014   Записывает в InitialSelect значение InitialSelect == INDEX_NONE ? 0 : InitialSelect
1015   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseOpacityTextureProperty", "Base Opacity Texture Property")).NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BaseOpacityTextureProperty", "Base Opacity Texture Property")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SNew(STextComboBox) .OptionsSource(&BaseTextureNames) .OnSelectionChanged(this, &FFbxImportUIDetails::OnOpacityTextureColor) .InitiallySelectedItem(BaseTextureNames[InitialSelect]) ] ] ]
1040 Если (BaseTextureNames.Num() > 1 || BaseColorNames.Num() > 1)
1042   Операция — MaterialCategory.AddCustomRow(LOCTEXT("BaseParamPropertyClearAll", "Clear All Properties")) .ValueContent() [ SNew(SButton) .OnClicked(this, &FFbxImportUIDetails::MaterialBaseParamClearAllProperties) .Content() [ SNew(STextBlock) .Text(LOCTEXT("BaseParamPropertyClearAll", "Clear All Properties")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1027492"></a>

## FFbxImportUIDetails::SetStaticMeshLODGroupWidget

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1057 · function

```
void FFbxImportUIDetails::SetStaticMeshLODGroupWidget(IDetailPropertyRow & PropertyRow,const TSharedPtr<IPropertyHandle> & Handle)
```

AST · строки 1057–1094

```
1059 Объявляет — TSharedPtr<SWidget> NameWidget;
1060 Объявляет — TSharedPtr<SWidget> ValueWidget;
1061 Объявляет — FDetailWidgetRow Row;
1062 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
1064 Объявляет — FName InitialValue;
1065 Вызывает ensure(Handle->GetValue(InitialValue) == FPropertyAccess::Success)
1066 Объявляет — int32 GroupIndex = LODGroupNames.Find(InitialValue);
1067 Если (GroupIndex == INDEX_NONE && LODGroupNames.Num() > 0)
1069   Записывает в GroupIndex значение 0
1071 Вызывает check(GroupIndex != INDEX_NONE)
1072 Записывает в StaticMeshLODGroupPropertyHandle значение Handle
1073 Объявляет — TWeakPtr<IPropertyHandle> HandlePtr = Handle;
1075 Объявляет — const bool bShowChildren = true;
1076 Операция — PropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) .VAlign(VAlign_Center) [ SNew(STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&LODGroupOptions) .InitiallySelectedItem(LODGroupOptions[GroupIndex]) .OnSelectionChanged(this, &FFbxImportUIDetails::OnLODGroupChanged, HandlePtr) ]
```

<a id="sym-1027493"></a>

## FFbxImportUIDetails::OnLODGroupChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1096 · function

```
void FFbxImportUIDetails::OnLODGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,TWeakPtr<IPropertyHandle> HandlePtr)
```

AST · строки 1096–1105

```
1098 Объявляет — TSharedPtr<IPropertyHandle> Handle = HandlePtr.Pin();
1099 Если (Handle.IsValid())
1101   Объявляет — int32 GroupIndex = LODGroupOptions.Find(NewValue);
1102   Вызывает check(GroupIndex != INDEX_NONE)
1103   Вызывает ensure(Handle->SetValue(LODGroupNames[GroupIndex]) == FPropertyAccess::Success)
```

<a id="sym-1027494"></a>

## FFbxImportUIDetails::GetVertexOverrideColorEnabledState

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1107 · function

```
bool FFbxImportUIDetails::GetVertexOverrideColorEnabledState() const
```

AST · строки 1107–1114

```
1109 Объявляет — uint8 VertexColorImportOption;
1110 Вызывает check(VertexColorImportOptionHandle.IsValid())
1111 Вызывает ensure(VertexColorImportOptionHandle->GetValue(VertexColorImportOption) == FPropertyAccess::Success)
1113 Возвращает (VertexColorImportOption == EVertexColorImportOption::Override)
```

<a id="sym-1027495"></a>

## FFbxImportUIDetails::GetSkeletalMeshVertexOverrideColorEnabledState

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1117 · function

```
bool FFbxImportUIDetails::GetSkeletalMeshVertexOverrideColorEnabledState() const
```

AST · строки 1117–1124

```
1119 Объявляет — uint8 VertexColorImportOption;
1120 Вызывает check(SkeletalMeshVertexColorImportOptionHandle.IsValid())
1121 Вызывает ensure(SkeletalMeshVertexColorImportOptionHandle->GetValue(VertexColorImportOption) == FPropertyAccess::Success)
1123 Возвращает (VertexColorImportOption == EVertexColorImportOption::Override)
```

<a id="sym-1027496"></a>

## FFbxImportUIDetails::CollectChildPropertiesRecursive

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1126 · function

```
void FFbxImportUIDetails::CollectChildPropertiesRecursive(TSharedPtr<IPropertyHandle> Node,TArray<TSharedPtr<IPropertyHandle>> & OutProperties)
```

AST · строки 1126–1141

```
1128 Объявляет — uint32 NodeNumChildren = 0;
1129 Вызывает Node->GetNumChildren(NodeNumChildren)
1131 Цикл — for(uint32 ChildIdx = 0 ; ChildIdx < NodeNumChildren ; ++ChildIdx)
1133   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = Node->GetChildHandle(ChildIdx);
1134   Вызывает CollectChildPropertiesRecursive(ChildHandle, OutProperties)
1136   Если (ChildHandle->GetProperty())
1138     Вызывает OutProperties.AddUnique(ChildHandle)
```

<a id="sym-1027497"></a>

## FFbxImportUIDetails::IsImportTypeMetaDataValid

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1143 · function

```
bool FFbxImportUIDetails::IsImportTypeMetaDataValid(EFBXImportType & ImportType,FString & MetaData)
```

AST · строки 1143–1158

```
1145 Объявляет — TArray<FString> Types;
1146 Вызывает MetaData.ParseIntoArray(Types, TEXT("|"), 1)
1147 Выбор ветви — switch(ImportType)
1149   Ветка FBXIT_StaticMesh
1150     Возвращает Types.Contains(TEXT("StaticMesh")) || Types.Contains(TEXT("Mesh"))
1151   Ветка FBXIT_SkeletalMesh
1152     Возвращает Types.Contains(TEXT("SkeletalMesh")) || Types.Contains(TEXT("Mesh"))
1153   Ветка FBXIT_Animation
1154     Возвращает Types.Contains(TEXT("Animation"))
1155   Ветка default
1156     Возвращает false
```

<a id="sym-1027498"></a>

## FFbxImportUIDetails::ImportAutoComputeLodDistancesChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1160 · function

```
void FFbxImportUIDetails::ImportAutoComputeLodDistancesChanged()
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1164

```
1163 Вызывает RefreshCustomDetail()
```

<a id="sym-1027499"></a>

## FFbxImportUIDetails::ValidateLodSettingsChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1166 · function

```
void FFbxImportUIDetails::ValidateLodSettingsChanged(int32 MemberID)
```

AST · строки 1166–1192

```
1169 Если (ImportUI->MeshTypeToImport != FBXIT_StaticMesh)
1171   Завершает вызов без значения
1174 Если (ImportUI->MinimumLodNumber < 0 || ImportUI->MinimumLodNumber >= MAX_STATIC_MESH_LODS)
1176   Записывает в ImportUI->MinimumLodNumber значение FMath::Clamp<int32>(ImportUI->MinimumLodNumber, 0, MAX_STATIC_MESH_LODS -1)
1178 Если (ImportUI->LodNumber < 0 || ImportUI->LodNumber >= MAX_STATIC_MESH_LODS)
1180   Записывает в ImportUI->LodNumber значение FMath::Clamp<int32>(ImportUI->LodNumber, 0, MAX_STATIC_MESH_LODS)
1183 Если (ImportUI->LodNumber > 0 && ImportUI->MinimumLodNumber >= ImportUI->LodNumber)
1185   Записывает в ImportUI->MinimumLodNumber значение FMath::Clamp<int32>(ImportUI->MinimumLodNumber, 0, ImportUI->LodNumber - 1)
1188 Если (!ImportUI->bAutoComputeLodDistances && MemberID == LodNumberID)
1190   Вызывает RefreshCustomDetail()
```

<a id="sym-1027500"></a>

## FFbxImportUIDetails::ImportMaterialsChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1194 · function

```
void FFbxImportUIDetails::ImportMaterialsChanged()
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1194–1198

```
1197 Вызывает RefreshCustomDetail()
```

<a id="sym-1027501"></a>

## FFbxImportUIDetails::MeshImportModeChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1200 · function

```
void FFbxImportUIDetails::MeshImportModeChanged()
```

AST · строки 1200–1204

```
1202 Вызывает ImportUI->SetMeshTypeToImport()
1203 Вызывает RefreshCustomDetail()
```

<a id="sym-1027502"></a>

## FFbxImportUIDetails::ImportMeshToggleChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1206 · function

```
void FFbxImportUIDetails::ImportMeshToggleChanged()
```

AST · строки 1206–1217

```
1208 Если (ImportUI->bImportMesh)
1210   Вызывает ImportUI->SetMeshTypeToImport()
1212 Иначе
1214   Записывает в ImportUI->MeshTypeToImport значение FBXIT_Animation
1216 Вызывает RefreshCustomDetail()
```

<a id="sym-1027503"></a>

## FFbxImportUIDetails::BaseMaterialChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1219 · function

```
void FFbxImportUIDetails::BaseMaterialChanged()
```

Передаёт управление RefreshCustomDetail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1219–1222

```
1221 Вызывает RefreshCustomDetail()
```

<a id="sym-1027504"></a>

## GetSelectionParameterString

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1224 · function

```
void GetSelectionParameterString(TSharedPtr<FString> Selection,FString & OutParameterName)
```

AST · строки 1224–1231

```
1226 Записывает в OutParameterName значение *Selection.Get()
1227 Если (OutParameterName.Equals(DoNotOverrideString))
1229   Вызывает OutParameterName.Empty()
```

<a id="sym-1027505"></a>

## FFbxImportUIDetails::OnBaseColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1233 · function

```
void FFbxImportUIDetails::OnBaseColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseColorName. Сам вызов записан как отдельная инструкция.

AST · строки 1233–1236

```
1235 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseColorName)
```

<a id="sym-1027506"></a>

## FFbxImportUIDetails::OnDiffuseTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1238 · function

```
void FFbxImportUIDetails::OnDiffuseTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseDiffuseTextureName. Сам вызов записан как отдельная инструкция.

AST · строки 1238–1241

```
1240 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseDiffuseTextureName)
```

<a id="sym-1027507"></a>

## FFbxImportUIDetails::OnNormalTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1243 · function

```
void FFbxImportUIDetails::OnNormalTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseNormalTextureName. Сам вызов записан как отдельная инструкция.

AST · строки 1243–1246

```
1245 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseNormalTextureName)
```

<a id="sym-1027508"></a>

## FFbxImportUIDetails::OnEmmisiveTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1248 · function

```
void FFbxImportUIDetails::OnEmmisiveTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseEmmisiveTextureName. Сам вызов записан как отдельная инструкция.

AST · строки 1248–1251

```
1250 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseEmmisiveTextureName)
```

<a id="sym-1027509"></a>

## FFbxImportUIDetails::OnEmissiveColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1253 · function

```
void FFbxImportUIDetails::OnEmissiveColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseEmissiveColorName. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1256

```
1255 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseEmissiveColorName)
```

<a id="sym-1027510"></a>

## FFbxImportUIDetails::OnSpecularTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1258 · function

```
void FFbxImportUIDetails::OnSpecularTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseSpecularTextureName. Сам вызов записан как отдельная инструкция.

AST · строки 1258–1261

```
1260 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseSpecularTextureName)
```

<a id="sym-1027511"></a>

## FFbxImportUIDetails::OnOpacityTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1263 · function

```
void FFbxImportUIDetails::OnOpacityTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

Передаёт управление GetSelectionParameterString с аргументами Selection, ImportUI->TextureImportData->BaseOpacityTextureName. Сам вызов записан как отдельная инструкция.

AST · строки 1263–1266

```
1265 Вызывает GetSelectionParameterString(Selection, ImportUI->TextureImportData->BaseOpacityTextureName)
```

<a id="sym-1027512"></a>

## FFbxImportUIDetails::MaterialBaseParamClearAllProperties

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1268 · function

```
FReply FFbxImportUIDetails::MaterialBaseParamClearAllProperties()
```

AST · строки 1268–1280

```
1270 Вызывает ImportUI->TextureImportData->BaseColorName.Empty()
1271 Вызывает ImportUI->TextureImportData->BaseDiffuseTextureName.Empty()
1272 Вызывает ImportUI->TextureImportData->BaseNormalTextureName.Empty()
1273 Вызывает ImportUI->TextureImportData->BaseEmmisiveTextureName.Empty()
1274 Вызывает ImportUI->TextureImportData->BaseEmissiveColorName.Empty()
1275 Вызывает ImportUI->TextureImportData->BaseSpecularTextureName.Empty()
1276 Вызывает ImportUI->TextureImportData->BaseOpacityTextureName.Empty()
1278 Вызывает RefreshCustomDetail()
1279 Возвращает FReply::Handled()
```

<a id="sym-1027513"></a>

## FFbxImportUIDetails::GetMaterialImportMethodValue

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1282 · function

```
int32 FFbxImportUIDetails::GetMaterialImportMethodValue() const
```

AST · строки 1282–1285

```
1284 Возвращает static_cast<int32>(SelectedMaterialImportMethod)
```

<a id="sym-1027514"></a>

## FFbxImportUIDetails::OnMaterialImportMethodChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1287 · function

```
void FFbxImportUIDetails::OnMaterialImportMethodChanged(int32 Value,ESelectInfo::Type SelectInfo)
```

AST · строки 1287–1313

```
1289 Записывает в SelectedMaterialImportMethod значение static_cast<EMaterialImportMethod>(Value)
1291 Выбор ветви — switch (SelectedMaterialImportMethod)
1293   Ветка EMaterialImportMethod::CreateNewMaterials
1294     Записывает в ImportUI->bImportMaterials значение true
1296     Записывает в ImportUI->TextureImportData->bUseBaseMaterial значение false
1297     Вызывает ImportUI->TextureImportData->BaseMaterialName.Reset()
1298     Выходит из ближайшего цикла или switch — break;
1299   Ветка EMaterialImportMethod::CreateNewInstancedMaterials
1300     Записывает в ImportUI->bImportMaterials значение true
1301     Записывает в ImportUI->TextureImportData->bUseBaseMaterial значение true
1302     Выходит из ближайшего цикла или switch — break;
1303   Ветка EMaterialImportMethod::DoNotCreateMaterialString
1304     Записывает в ImportUI->bImportMaterials значение false
1306     Записывает в ImportUI->TextureImportData->bUseBaseMaterial значение false
1307     Вызывает ImportUI->TextureImportData->BaseMaterialName.Reset()
1308     Выходит из ближайшего цикла или switch — break;
1309   Ветка default
1310     Выходит из ближайшего цикла или switch — break;
1312 Вызывает RefreshCustomDetail()
```

<a id="sym-1027515"></a>

## FFbxImportUIDetails::ShowConflictDialog

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.cpp, строка 1315 · function

```
FReply FFbxImportUIDetails::ShowConflictDialog(EConflictDialogType DialogType)
```

AST · строки 1315–1326

```
1317 Если (DialogType == Conflict_Material)
1319   Вызывает ImportUI->OnShowMaterialConflictDialog.ExecuteIfBound()
1321 Иначе
1321   Если (DialogType == Conflict_Skeleton)
1323     Вызывает ImportUI->OnShowSkeletonConflictDialog.ExecuteIfBound()
1325 Возвращает FReply::Handled()
```

<a id="sym-1027516"></a>

## FFbxImportUIDetails::~FFbxImportUIDetails

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 43 · prototype

```
FFbxImportUIDetails::~FFbxImportUIDetails()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027477)

<a id="sym-1027517"></a>

## FFbxImportUIDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 46 · prototype

```
TSharedRef<IDetailCustomization> FFbxImportUIDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027481)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027518"></a>

## FFbxImportUIDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 49 · prototype

```
void FFbxImportUIDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027485)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027519"></a>

## FFbxImportUIDetails::AddSubCategory

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 52 · prototype

```
void FFbxImportUIDetails::AddSubCategory(IDetailLayoutBuilder & DetailBuilder,FName MainCategoryName,TMap<FString,TArray<TSharedPtr<IPropertyHandle>>> & SubCategoriesProperties,TMap<FString,bool> & SubCategoriesAdvanced,TMap<FString,FText> & SubCategoriesTooltip)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027489)

<a id="sym-1027520"></a>

## FFbxImportUIDetails::RefreshCustomDetail

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 54 · prototype

```
void FFbxImportUIDetails::RefreshCustomDetail()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027478)

<a id="sym-1027521"></a>

## FFbxImportUIDetails::PostUndo

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 57 · prototype

```
void FFbxImportUIDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027479)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1027522"></a>

## FFbxImportUIDetails::PostRedo

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 58 · prototype

```
void FFbxImportUIDetails::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027480)

<a id="sym-1027523"></a>

## FFbxImportUIDetails::CollectChildPropertiesRecursive

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 61 · prototype

```
void FFbxImportUIDetails::CollectChildPropertiesRecursive(TSharedPtr<IPropertyHandle> Node,TArray<TSharedPtr<IPropertyHandle>> & OutProperties)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027496)

<a id="sym-1027524"></a>

## FFbxImportUIDetails::ConstructMaterialImportMethod

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 63 · prototype

```
void FFbxImportUIDetails::ConstructMaterialImportMethod(TSharedPtr<IPropertyHandle> ImportMaterialPropHandle,class IDetailCategoryBuilder & MaterialCategory)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027490)

<a id="sym-1027525"></a>

## FFbxImportUIDetails::ConstructBaseMaterialUI

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 65 · prototype

```
void FFbxImportUIDetails::ConstructBaseMaterialUI(TSharedPtr<IPropertyHandle> Handle,class IDetailCategoryBuilder & MaterialCategory)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027491)

<a id="sym-1027526"></a>

## FFbxImportUIDetails::IsImportTypeMetaDataValid

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 71 · prototype

```
bool FFbxImportUIDetails::IsImportTypeMetaDataValid(EFBXImportType & ImportType,FString & MetaData)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027497)

Комментарий исходника

```
Checks whether a metadata string is valid for a given import type 
@param ImportType the type of mesh being imported
@param MetaData the metadata string to validate
```

<a id="sym-1027527"></a>

## FFbxImportUIDetails::ImportAutoComputeLodDistancesChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 74 · prototype

```
void FFbxImportUIDetails::ImportAutoComputeLodDistancesChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027498)

Комментарий исходника

```
Called if the bAutoComputeLodDistances changes
```

<a id="sym-1027528"></a>

## FFbxImportUIDetails::ValidateLodSettingsChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 77 · prototype

```
void FFbxImportUIDetails::ValidateLodSettingsChanged(int32 MemberID)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027499)

Комментарий исходника

```
Called when the LODSettings changes
```

<a id="sym-1027529"></a>

## FFbxImportUIDetails::ImportMaterialsChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 80 · prototype

```
void FFbxImportUIDetails::ImportMaterialsChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027500)

Комментарий исходника

```
Called if the bImportMaterials changes
```

<a id="sym-1027530"></a>

## FFbxImportUIDetails::MeshImportModeChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 83 · prototype

```
void FFbxImportUIDetails::MeshImportModeChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027501)

Комментарий исходника

```
Called if the mesh mode (static / skeletal) changes
```

<a id="sym-1027531"></a>

## FFbxImportUIDetails::ImportMeshToggleChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 86 · prototype

```
void FFbxImportUIDetails::ImportMeshToggleChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027502)

Комментарий исходника

```
Called if the import mesh option for skeletal meshes is changed
```

<a id="sym-1027532"></a>

## FFbxImportUIDetails::BaseMaterialChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 89 · prototype

```
void FFbxImportUIDetails::BaseMaterialChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027503)

Комментарий исходника

```
Called when the base material is changed
```

<a id="sym-1027533"></a>

## FFbxImportUIDetails::OnBaseColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 92 · prototype

```
void FFbxImportUIDetails::OnBaseColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027505)

Комментарий исходника

```
Called user chooses base material properties
```

<a id="sym-1027534"></a>

## FFbxImportUIDetails::OnDiffuseTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 93 · prototype

```
void FFbxImportUIDetails::OnDiffuseTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027506)

<a id="sym-1027535"></a>

## FFbxImportUIDetails::OnNormalTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 94 · prototype

```
void FFbxImportUIDetails::OnNormalTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027507)

<a id="sym-1027536"></a>

## FFbxImportUIDetails::OnEmmisiveTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 95 · prototype

```
void FFbxImportUIDetails::OnEmmisiveTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027508)

<a id="sym-1027537"></a>

## FFbxImportUIDetails::OnEmissiveColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 96 · prototype

```
void FFbxImportUIDetails::OnEmissiveColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027509)

<a id="sym-1027538"></a>

## FFbxImportUIDetails::OnSpecularTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 97 · prototype

```
void FFbxImportUIDetails::OnSpecularTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027510)

<a id="sym-1027539"></a>

## FFbxImportUIDetails::OnOpacityTextureColor

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 98 · prototype

```
void FFbxImportUIDetails::OnOpacityTextureColor(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027511)

<a id="sym-1027540"></a>

## FFbxImportUIDetails::MaterialBaseParamClearAllProperties

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 99 · prototype

```
FReply FFbxImportUIDetails::MaterialBaseParamClearAllProperties()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027512)

<a id="sym-1027541"></a>

## FFbxImportUIDetails::GetMaterialImportMethodValue

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 101 · prototype

```
int32 FFbxImportUIDetails::GetMaterialImportMethodValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027513)

<a id="sym-1027542"></a>

## FFbxImportUIDetails::OnMaterialImportMethodChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 102 · prototype

```
void FFbxImportUIDetails::OnMaterialImportMethodChanged(int32 Value,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027514)

<a id="sym-1027543"></a>

## FFbxImportUIDetails::FFbxImportUIDetails

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 110 · prototype

```
FFbxImportUIDetails::FFbxImportUIDetails()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027476)

Комментарий исходника

```
Use MakeInstance to create an instance of this class
```

<a id="sym-1027544"></a>

## FFbxImportUIDetails::SetStaticMeshLODGroupWidget

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 113 · prototype

```
void FFbxImportUIDetails::SetStaticMeshLODGroupWidget(IDetailPropertyRow & PropertyRow,const TSharedPtr<IPropertyHandle> & Handle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027492)

Комментарий исходника

```
Sets a custom widget for the StaticMeshLODGroup property
```

<a id="sym-1027545"></a>

## FFbxImportUIDetails::OnLODGroupChanged

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 116 · prototype

```
void FFbxImportUIDetails::OnLODGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,TWeakPtr<IPropertyHandle> HandlePtr)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027493)

Комментарий исходника

```
Called when the StaticMeshLODGroup spinbox is changed
```

<a id="sym-1027546"></a>

## FFbxImportUIDetails::GetVertexOverrideColorEnabledState

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 119 · prototype

```
bool FFbxImportUIDetails::GetVertexOverrideColorEnabledState() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027494)

Комментарий исходника

```
Called to determine the visibility of the VertexOverrideColor property
```

<a id="sym-1027547"></a>

## FFbxImportUIDetails::GetSkeletalMeshVertexOverrideColorEnabledState

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 120 · prototype

```
bool FFbxImportUIDetails::GetSkeletalMeshVertexOverrideColorEnabledState() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027495)

<a id="sym-1027548"></a>

## FFbxImportUIDetails::ShowConflictDialog

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 122 · prototype

```
FReply FFbxImportUIDetails::ShowConflictDialog(EConflictDialogType DialogType)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027515)

<a id="sym-1027549"></a>

## FFbxImportUIDetails::ShowCompareResult

Source/Editor/DetailCustomizations/Private/FbxImportUIDetails.h, строка 123 · prototype

```
bool FFbxImportUIDetails::ShowCompareResult()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027483)

<a id="sym-1027550"></a>

## FFbxSceneImportDataDetails::FFbxSceneImportDataDetails

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.cpp, строка 36 · function

```
FFbxSceneImportDataDetails::FFbxSceneImportDataDetails()
```

Выполняет присваивание ImportData из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в ImportData значение nullptr
```

<a id="sym-1027551"></a>

## FFbxSceneImportDataDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.cpp, строка 41 · function

```
TSharedRef<IDetailCustomization> FFbxSceneImportDataDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FFbxSceneImportDataDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает MakeShareable( new FFbxSceneImportDataDetails)
```

<a id="sym-1027552"></a>

## FFbxSceneImportDataDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.cpp, строка 46 · function

```
void FFbxSceneImportDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 46–93

```
48 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
49 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditingObjects)
50 Вызывает check(EditingObjects.Num() == 1)
52 Объявляет — IDetailCategoryBuilder &ImportSettingsCategory = DetailBuilder.EditCategory("ImportSettings");
54 Записывает в ImportData значение Cast<UFbxSceneImportData>(EditingObjects[0].Get())
57 Записывает в SourceFileFbxHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFbxSceneImportData, SourceFbxFile))
58 Вызывает SourceFileFbxHandle->MarkHiddenByCustomization()
60 Объявляет — IDetailPropertyRow &SourceFileFbxRow = ImportSettingsCategory.AddProperty(SourceFileFbxHandle);
62 Объявляет — TSharedPtr<SWidget> NameWidget;
63 Объявляет — TSharedPtr<SWidget> ValueWidget;
64 Объявляет — FDetailWidgetRow Row;
65 Вызывает SourceFileFbxRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
67 Записывает в SourceFileValueWidget значение ValueWidget
68 Объявляет — FDetailWidgetRow &DetailWidgetRow = SourceFileFbxRow.CustomWidget();
69 Операция — DetailWidgetRow.NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueContent().MaxWidth) .MaxDesiredWidth(Row.ValueContent().MaxWidth) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SourceFbxFile_Browse", "Browse...")) .OnClicked(this, &FFbxSceneImportDataDetails::OnBrowseClicked) ] ]
```

<a id="sym-1027553"></a>

## FFbxSceneImportDataDetails::OnBrowseClicked

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.cpp, строка 95 · function

```
FReply FFbxSceneImportDataDetails::OnBrowseClicked()
```

AST · строки 95–144

```
97 Если (!SourceFileValueWidget.IsValid() || !SourceFileFbxHandle.IsValid())
99   Возвращает FReply::Handled()
102 Объявляет — TArray<FString> OpenFilenames;
103 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
104 Объявляет — bool bOpened = false;
105 Если (DesktopPlatform != NULL)
107   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(SourceFileValueWidget.ToSharedRef());
108   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
110   Объявляет — FString DefaultFile = TEXT("");
111   Объявляет — FString DefaultPath = TEXT("");
112   Если (SourceFileFbxHandle->GetValue(DefaultFile) == FPropertyAccess::Success)
114     Записывает в DefaultPath значение FPaths::GetPath(DefaultFile)
115     Если (!FPaths::FileExists(DefaultFile))
117       Записывает в DefaultFile значение TEXT("")
120   Иначе
122     Записывает в DefaultFile значение TEXT("")
123     Записывает в DefaultPath значение FPaths::GetPath(FPaths::GetProjectFilePath())
125   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowHandle, TEXT("Select FBX|OBJ file.."), DefaultPath, DefaultFile, TEXT("FBX file (*.fbx)|*.fbx|OBJ file (*.obj)|*.obj"), EFileDialogFlags::None, OpenFilenames)
135 Если (bOpened == true)
137   Если (OpenFilenames.Num() > 0)
139     Вызывает SourceFileFbxHandle->SetValue(OpenFilenames[0])
143 Возвращает FReply::Handled()
```

<a id="sym-1027554"></a>

## FFbxSceneImportDataDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FFbxSceneImportDataDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027551)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027555"></a>

## FFbxSceneImportDataDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.h, строка 22 · prototype

```
void FFbxSceneImportDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027552)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027556"></a>

## FFbxSceneImportDataDetails::OnBrowseClicked

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.h, строка 30 · prototype

```
FReply FFbxSceneImportDataDetails::OnBrowseClicked()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027553)

<a id="sym-1027557"></a>

## FFbxSceneImportDataDetails::FFbxSceneImportDataDetails

Source/Editor/DetailCustomizations/Private/FbxSceneImportDataDetails.h, строка 33 · prototype

```
FFbxSceneImportDataDetails::FFbxSceneImportDataDetails()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027550)

Комментарий исходника

```
Use MakeInstance to create an instance of this class
```

<a id="sym-1027558"></a>

## FFilePathStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.cpp, строка 28 · function

```
void FFilePathStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-1027559"></a>

## FFilePathStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.cpp, строка 34 · function

```
void FFilePathStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–83

```
36 Записывает в PathStringProperty значение StructPropertyHandle->GetChildHandle("FilePath")
38 Объявляет — FString FileTypeFilter;
41 Объявляет — const FString& MetaData = StructPropertyHandle->GetMetaData(TEXT("FilePathFilter"));
44 Записывает в bLongPackageName значение StructPropertyHandle->HasMetaData(TEXT("LongPackageName"))
45 Записывает в bRelativeToGameDir значение StructPropertyHandle->HasMetaData(TEXT("RelativeToGameDir"))
47 Если (MetaData.IsEmpty())
49   Записывает в FileTypeFilter значение TEXT("All files (*.*)|*.*")
51 Иначе
53   Если (MetaData.Contains(TEXT("|")))
55     Записывает в FileTypeFilter значение MetaData
57   Иначе
59     Записывает в FileTypeFilter значение FString::Printf(TEXT("%s files (*.%s)|*.%s"), *MetaData, *MetaData, *MetaData)
64 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &FFilePathStructCustomization::HandleFilePathPickerFilePath) .FileTypeFilter(FileTypeFilter) .OnPathPicked(this, &FFilePathStructCustomization::HandleFilePathPickerPathPicked) ]
```

<a id="sym-1027560"></a>

## FFilePathStructCustomization::HandleFilePathPickerFilePath

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.cpp, строка 89 · function

```
FString FFilePathStructCustomization::HandleFilePathPickerFilePath() const
```

AST · строки 89–95

```
91 Объявляет — FString FilePath;
92 Вызывает PathStringProperty->GetValue(FilePath)
94 Возвращает FilePath
```

<a id="sym-1027561"></a>

## FFilePathStructCustomization::HandleFilePathPickerPathPicked

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.cpp, строка 98 · function

```
void FFilePathStructCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

AST · строки 98–151

```
100 Объявляет — FString FinalPath = PickedPath;
101 Если (bLongPackageName)
103   Объявляет — FString LongPackageName;
104   Объявляет — FString StringFailureReason;
107   Если (PickedPath.Len() > 0)
109     Если (FPackageName::TryConvertFilenameToLongPackageName(PickedPath, LongPackageName, &StringFailureReason) == false)
111       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(StringFailureReason))
114   Записывает в FinalPath значение LongPackageName
116 Иначе
116   Если (bRelativeToGameDir && !PickedPath.IsEmpty())
122     Объявляет — const FString ProjectDir = FPaths::ProjectDir();
123     Объявляет — const FString AbsoluteProjectDir = FPaths::ConvertRelativePathToFull(ProjectDir);
124     Объявляет — const FString AbsolutePickedPath = FPaths::ConvertRelativePathToFull(PickedPath);
128     Если (FPaths::FileExists(AbsolutePickedPath))
132       Если (AbsolutePickedPath.StartsWith(AbsoluteProjectDir))
134         Записывает в FinalPath значение AbsolutePickedPath.RightChop(AbsoluteProjectDir.Len())
136       Иначе
138         Записывает в FinalPath значение AbsolutePickedPath
141     Иначе
145       Записывает в FinalPath значение PickedPath
149 Вызывает PathStringProperty->SetValue(FinalPath)
150 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(PickedPath))
```

<a id="sym-1027562"></a>

## FFilePathStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.h, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FFilePathStructCustomization::MakeInstance()
```

AST · строки 24–27

```
26 Возвращает MakeShareable(new FFilePathStructCustomization())
```

<a id="sym-1027563"></a>

## FFilePathStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.h, строка 33 · prototype

```
void FFilePathStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027558)

<a id="sym-1027564"></a>

## FFilePathStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.h, строка 34 · prototype

```
void FFilePathStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027559)

<a id="sym-1027565"></a>

## FFilePathStructCustomization::HandleFilePathPickerFilePath

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.h, строка 39 · prototype

```
FString FFilePathStructCustomization::HandleFilePathPickerFilePath() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027560)

Комментарий исходника

```
Callback for getting the selected path in the picker widget.
```

<a id="sym-1027566"></a>

## FFilePathStructCustomization::HandleFilePathPickerPathPicked

Source/Editor/DetailCustomizations/Private/FilePathStructCustomization.h, строка 42 · prototype

```
void FFilePathStructCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027561)

Комментарий исходника

```
Callback for picking a file in the file path picker.
```

<a id="sym-1027567"></a>

## FFrameRateCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 32 · function

```
TSharedRef<IPropertyTypeCustomization> FFrameRateCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFrameRateCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MakeShareable(new FFrameRateCustomization)
```

<a id="sym-1027568"></a>

## FFrameRateCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 38 · function

```
void FFrameRateCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 38–57

```
40 Записывает в StructPropertyHandle значение InPropertyHandle
42 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
44 Вызывает HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SFrameRatePicker) .Font(CustomizationUtils.GetRegularFont()) .HasMultipleValues(this, &FFrameRateCustomization::HasMultipleValues) .Value(this, &FFrameRateCustomization::GetFirstFrameRate) .OnValueChanged(this, &FFrameRateCustomization::SetFrameRate) ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-1027569"></a>

## FFrameRateCustomization::CustomizeHeader::__anon4f9493740102

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 56 · function

```
FFrameRateCustomization::CustomizeHeader::__anon4f9493740102
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [=]
56 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-1027570"></a>

## FFrameRateCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 60 · function

```
void FFrameRateCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1027571"></a>

## FFrameRateCustomization::GetFirstFrameRate

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 65 · function

```
FFrameRate FFrameRateCustomization::GetFirstFrameRate() const
```

AST · строки 65–79

```
67 Объявляет — TArray<const void*> RawData;
68 Вызывает StructPropertyHandle->AccessRawData(RawData)
70 Перебор — for (const void* RawPtr : RawData)
72   Если (RawPtr)
74     Возвращает *reinterpret_cast<const FFrameRate*>(RawPtr)
78 Возвращает FFrameRate()
```

<a id="sym-1027572"></a>

## FFrameRateCustomization::SetFrameRate

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 81 · function

```
void FFrameRateCustomization::SetFrameRate(FFrameRate NewFrameRate)
```

AST · строки 81–95

```
83 Если (FStructProperty* StructProperty = CastField<FStructProperty>(StructPropertyHandle->GetProperty()))
85   Объявляет — static FFrameRate DefaultRate(24,1);
87   Объявляет — TArray<void*> RawData;
88   Вызывает StructPropertyHandle->AccessRawData(RawData)
89   Объявляет — FFrameRate* PreviousFrameRate = RawData.Num() == 1 ? reinterpret_cast<FFrameRate*>(RawData[0]) : &DefaultRate;
91   Объявляет — FString TextValue;
92   Вызывает StructProperty->Struct->ExportText(TextValue, &NewFrameRate, PreviousFrameRate, nullptr, EPropertyPortFlags::PPF_None, nullptr)
93   Вызывает ensure(StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-1027573"></a>

## FFrameRateCustomization::HasMultipleValues

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.cpp, строка 97 · function

```
bool FFrameRateCustomization::HasMultipleValues() const
```

AST · строки 97–128

```
99 Объявляет — TArray<const void*> RawData;
100 Вызывает StructPropertyHandle->AccessRawData(RawData)
102 Объявляет — TOptional<FFrameRate> CompareAgainst;
103 Перебор — for (const void* RawPtr : RawData)
105   Если (RawPtr == nullptr)
107     Если (CompareAgainst.IsSet())
109       Возвращает false
112   Иначе
114     Объявляет — FFrameRate ThisRate = *reinterpret_cast<const FFrameRate*>(RawPtr);
116     Если (!CompareAgainst.IsSet())
118       Записывает в CompareAgainst значение ThisRate
120     Иначе
120       Если (ThisRate != CompareAgainst.GetValue())
122         Возвращает true
127 Возвращает false
```

<a id="sym-1027574"></a>

## FFrameRateCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FFrameRateCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027567)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-1027575"></a>

## FFrameRateCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.h, строка 24 · prototype

```
void FFrameRateCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027568)

<a id="sym-1027576"></a>

## FFrameRateCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.h, строка 25 · prototype

```
void FFrameRateCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027570)

<a id="sym-1027577"></a>

## FFrameRateCustomization::GetFirstFrameRate

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.h, строка 30 · prototype

```
FFrameRate FFrameRateCustomization::GetFirstFrameRate() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027571)

<a id="sym-1027578"></a>

## FFrameRateCustomization::SetFrameRate

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.h, строка 31 · prototype

```
void FFrameRateCustomization::SetFrameRate(FFrameRate NewFrameRate)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027572)

<a id="sym-1027579"></a>

## FFrameRateCustomization::HasMultipleValues

Source/Editor/DetailCustomizations/Private/FrameRateCustomization.h, строка 32 · prototype

```
bool FFrameRateCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027573)

<a id="sym-1027580"></a>

## FGeneralProjectSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/GeneralProjectSettingsDetails.cpp, строка 30 · function

```
TSharedRef<IDetailCustomization> FGeneralProjectSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGeneralProjectSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable(new FGeneralProjectSettingsDetails)
```

<a id="sym-1027581"></a>

## FGeneralProjectSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/GeneralProjectSettingsDetails.cpp, строка 35 · function

```
void FGeneralProjectSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 35–76

```
37 Объявляет — IDetailCategoryBuilder& ImageCategory = DetailBuilder.EditCategory(TEXT("About"));
39 Объявляет — const FText ProjectThumbnailDesc(LOCTEXT("ProjectThumbnailLabel", "Project Thumbnail"));
41 Объявляет — const FString ProjectThumbnail_TargetImagePath = FPaths::GetPath(FPaths::GetProjectFilePath()) / FString::Printf(TEXT("%s.png"), FApp::GetProjectName());
42 Объявляет — FString ProjectThumbnail_AutomaticImagePath = FPaths::ProjectSavedDir() / TEXT("AutoScreenshot.png");
43 Если (!FPaths::FileExists(ProjectThumbnail_AutomaticImagePath))
45   Записывает в ProjectThumbnail_AutomaticImagePath значение FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate") / TEXT("GameProjectDialog") / TEXT("default_game_thumbnail.png")
48 Операция — ImageCategory.AddCustomRow(ProjectThumbnailDesc) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(ProjectThumbnailDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, ProjectThumbnail_AutomaticImagePath, ProjectThumbnail_TargetImagePath) .FileDescription(ProjectThumbnailDesc) .RequiredSize(FIntPoint(192, 192)) ] ]
```

<a id="sym-1027582"></a>

## FGeneralProjectSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/GeneralProjectSettingsDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FGeneralProjectSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027580)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027583"></a>

## FGeneralProjectSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/GeneralProjectSettingsDetails.h, строка 17 · prototype

```
void FGeneralProjectSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027581)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027584"></a>

## FGuidStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 39 · function

```
void FGuidStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 39–111

```
41 Записывает в PropertyHandle значение StructPropertyHandle
42 Записывает в InputValid значение true
44 Объявляет — TSharedPtr<SWidget> QuickSetSlotContent;
47 Если (PropertyHandle->IsEditConst())
49   Записывает в QuickSetSlotContent значение SNullWidget::NullWidget
51 Иначе
53   Записывает в QuickSetSlotContent значение SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent_Lambda([this]() { FMenuBuilder QuickSetMenuBuilder(true, nullptr); { FUIAction GenerateAction(FExecuteAction::CreateSP(this, &FGuidStructCustomization::HandleGuidActionClicked, EPropertyEditorGuidActions::Generate)); QuickSetMenuBuilder.AddMenuEntry(LOCTEXT("GenerateAction", "Generate"), LOCTEXT("GenerateActionHint", "Generate a new random globally unique identifier (GUID)."), FSlateIcon(), GenerateAction); FUIAction InvalidateAction(FExecuteAction::CreateSP(this, &FGuidStructCustomization::HandleGuidActionClicked, EPropertyEditorGuidActions::Invalidate)); QuickSetMenuBuilder.AddMenuEntry(LOCTEXT("InvalidateAction", "Invalidate"), LOCTEXT("InvalidateActionHint", "Set an invalid globally unique identifier (GUID)."), FSlateIcon(), InvalidateAction); } return QuickSetMenuBuilder.MakeWidget(); })
71 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(325.0f) .MaxDesiredWidth(325.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ // text box SAssignNew(TextBox, SEditableTextBox) .ClearKeyboardFocusOnCommit(false) .IsEnabled_Lambda([PropertyHandleWeak = PropertyHandle->AsWeak()]()->bool { if (TSharedPtr<IPropertyHandle> PropertyHandleLocal = PropertyHandleWeak.Pin()) { return !PropertyHandleLocal->IsEditConst(); } return false; }) .ForegroundColor(this, &FGuidStructCustomization::HandleTextBoxForegroundColor) .OnTextChanged(this, &FGuidStructCustomization::HandleTextBoxTextChanged) .OnTextCommitted(this, &FGuidStructCustomization::HandleTextBoxTextCommited) .SelectAllTextOnCommit(true) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(this, &FGuidStructCustomization::HandleTextBoxText) ] + SHorizontalBox::Slot() .AutoWidth() [ // quick set menu QuickSetSlotContent.ToSharedRef() ] ]
```

<a id="sym-1027585"></a>

## FGuidStructCustomization::CustomizeHeader::__anon18f7c6ab0102

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 57 · function

```
FGuidStructCustomization::CustomizeHeader::__anon18f7c6ab0102()
```

Лямбда AST · строки 57–67

```
56 Захват лямбды — [this]
58 Объявляет — FMenuBuilder QuickSetMenuBuilder(true, nullptr);
60 Объявляет — FUIAction GenerateAction(FExecuteAction::CreateSP(this, &FGuidStructCustomization::HandleGuidActionClicked, EPropertyEditorGuidActions::Generate));
61 Вызывает QuickSetMenuBuilder.AddMenuEntry(LOCTEXT("GenerateAction", "Generate"), LOCTEXT("GenerateActionHint", "Generate a new random globally unique identifier (GUID)."), FSlateIcon(), GenerateAction)
63 Объявляет — FUIAction InvalidateAction(FExecuteAction::CreateSP(this, &FGuidStructCustomization::HandleGuidActionClicked, EPropertyEditorGuidActions::Invalidate));
64 Вызывает QuickSetMenuBuilder.AddMenuEntry(LOCTEXT("InvalidateAction", "Invalidate"), LOCTEXT("InvalidateActionHint", "Set an invalid globally unique identifier (GUID)."), FSlateIcon(), InvalidateAction)
66 Возвращает QuickSetMenuBuilder.MakeWidget()
```

<a id="sym-1027586"></a>

## FGuidStructCustomization::CustomizeHeader::__anon18f7c6ab0202

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 89 · function

```
bool FGuidStructCustomization::CustomizeHeader::__anon18f7c6ab0202()
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [PropertyHandleWeak = PropertyHandle->AsWeak()]
90 Если (TSharedPtr<IPropertyHandle> PropertyHandleLocal = PropertyHandleWeak.Pin())
92   Возвращает !PropertyHandleLocal->IsEditConst()
94 Возвращает false
```

<a id="sym-1027587"></a>

## FGuidStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 114 · function

```
void FGuidStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 114–117

```
115 Пустое тело функции.
```

<a id="sym-1027588"></a>

## FGuidStructCustomization::SetGuidValue

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 123 · function

```
void FGuidStructCustomization::SetGuidValue(const FGuid & Guid)
```

Передаёт управление WriteGuidToProperty с аргументами PropertyHandle, Guid. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает WriteGuidToProperty(PropertyHandle, Guid)
```

<a id="sym-1027589"></a>

## FGuidStructCustomization::HandleGuidActionClicked

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 132 · function

```
void FGuidStructCustomization::HandleGuidActionClicked(EPropertyEditorGuidActions::Type Action)
```

AST · строки 132–147

```
135 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
137 Если (Action == EPropertyEditorGuidActions::Generate)
139   Вызывает SetGuidValue(FGuid::NewGuid())
140   Записывает в InputValid значение true
142 Иначе
142   Если (Action == EPropertyEditorGuidActions::Invalidate)
144     Вызывает SetGuidValue(FGuid())
145     Записывает в InputValid значение true
```

<a id="sym-1027590"></a>

## FGuidStructCustomization::HandleTextBoxForegroundColor

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 150 · function

```
FSlateColor FGuidStructCustomization::HandleTextBoxForegroundColor() const
```

AST · строки 150–161

```
152 Если (InputValid)
154   Объявляет — static const FName DefaultForeground("Colors.Foreground");
155   Возвращает FAppStyle::Get().GetSlateColor(DefaultForeground)
158 Объявляет — static const FName Red("Colors.AccentRed");
160 Возвращает FAppStyle::Get().GetSlateColor(Red)
```

<a id="sym-1027591"></a>

## FGuidStructCustomization::HandleTextBoxText

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 164 · function

```
FText FGuidStructCustomization::HandleTextBoxText() const
```

AST · строки 164–180

```
166 Объявляет — TArray<void*> RawData;
167 Вызывает PropertyHandle->AccessRawData(RawData)
169 Если (RawData.Num() != 1)
171   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
174 Если (RawData[0] == nullptr)
176   Возвращает FText::GetEmpty()
179 Возвращает FText::FromString(((FGuid*)RawData[0])->ToString(EGuidFormats::DigitsWithHyphensInBraces))
```

<a id="sym-1027592"></a>

## FGuidStructCustomization::HandleTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 183 · function

```
void FGuidStructCustomization::HandleTextBoxTextChanged(const FText & NewText)
```

AST · строки 183–187

```
185 Объявляет — FGuid Guid;
186 Записывает в InputValid значение FGuid::Parse(NewText.ToString(), Guid)
```

<a id="sym-1027593"></a>

## FGuidStructCustomization::HandleTextBoxTextCommited

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 190 · function

```
void FGuidStructCustomization::HandleTextBoxTextCommited(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 190–198

```
192 Объявляет — FGuid ParsedGuid;
194 Если (FGuid::Parse(NewText.ToString(), ParsedGuid))
196   Вызывает SetGuidValue(ParsedGuid)
```

<a id="sym-1027594"></a>

## WriteGuidToProperty

Source/Editor/DetailCustomizations/Private/GuidStructCustomization.cpp, строка 200 · function

```
void WriteGuidToProperty(TSharedPtr<IPropertyHandle> GuidPropertyHandle,const FGuid & Guid)
```

AST · строки 200–212

```
202 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("EditGuidPropertyTransaction", "Edit {0}"), GuidPropertyHandle->GetPropertyDisplayName()));
204 Цикл — for (uint32 ChildIndex = 0; ChildIndex < 4; ++ChildIndex)
208   Объявляет — EPropertyValueSetFlags::Type GuidComponentFlags = EPropertyValueSetFlags::NotTransactable;
209   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = GuidPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
210   Вызывает ChildHandle->SetValue((int32)Guid[ChildIndex], ChildIndex != 3 ? GuidComponentFlags | EPropertyValueSetFlags::InteractiveChange : GuidComponentFlags)
```

<a id="sym-1027595"></a>

## FHardwareTargetingSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 52 · function

```
TSharedRef<IDetailCustomization> FHardwareTargetingSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FHardwareTargetingSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает MakeShareable(new FHardwareTargetingSettingsDetails)
```

<a id="sym-1027596"></a>

## SRequiredDefaultConfig::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 61 · function

```
SRequiredDefaultConfig::SLATE_BEGIN_ARGS(SRequiredDefaultConfig)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1027597"></a>

## SRequiredDefaultConfig::~SRequiredDefaultConfig

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 65 · function

```
SLATE_END_ARGS () SRequiredDefaultConfig::~SRequiredDefaultConfig()
```

AST · строки 65–68

```
67 Вызывает GetMutableDefault<UHardwareTargetingSettings>()->OnSettingChanged().RemoveAll(this)
```

<a id="sym-1027598"></a>

## SRequiredDefaultConfig::Apply

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 72 · function

```
FReply SRequiredDefaultConfig::Apply()
```

AST · строки 72–77

```
74 Объявляет — IHardwareTargetingModule& Module = IHardwareTargetingModule::Get();
75 Вызывает Module.ApplyHardwareTargetingSettings()
76 Возвращает FReply::Handled()
```

<a id="sym-1027599"></a>

## SRequiredDefaultConfig::Construct

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 83 · function

```
void SRequiredDefaultConfig::Construct(const FArguments & InArgs)
```

AST · строки 83–138

```
85 Записывает в LastStatusUpdate значение 0
86 Вызывает GetMutableDefault<UHardwareTargetingSettings>()->OnSettingChanged().AddRaw(this, &SRequiredDefaultConfig::Update)
88 Объявляет — auto ApplyNow = []{ Apply(); FUnrealEdMisc::Get().RestartEditor(false); return FReply::Handled(); };
94 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RestartMessage", "The following changes will be applied when this project is reopened.")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f) [ SNew(SButton) .Text(LOCTEXT("RestartEditor", "Restart Editor")) .IsEnabled(this, &SRequiredDefaultConfig::CanApply) .OnClicked_Static(ApplyNow) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f) [ SNew(SButton) .Text(LOCTEXT("ApplyLater", "Apply Later")) .IsEnabled(this, &SRequiredDefaultConfig::CanApply) .OnClicked_Static(&SRequiredDefaultConfig::Apply) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CheckoutNotices, SVerticalBox) ] ]
```

<a id="sym-1027600"></a>

## SRequiredDefaultConfig::Construct::__anonab59750e0102

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 88 · function

```
SRequiredDefaultConfig::Construct::__anonab59750e0102
```

Лямбда AST · строки 88–92

```
88 Захват лямбды — []
89 Вызывает Apply()
90 Вызывает FUnrealEdMisc::Get().RestartEditor(false)
91 Возвращает FReply::Handled()
```

<a id="sym-1027601"></a>

## SRequiredDefaultConfig::GetAnyPendingChangesVisibility

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 140 · function

```
EVisibility SRequiredDefaultConfig::GetAnyPendingChangesVisibility()
```

AST · строки 140–143

```
142 Возвращает GetMutableDefault<UHardwareTargetingSettings>()->HasPendingChanges() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027602"></a>

## SRequiredDefaultConfig::Initialize

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 145 · function

```
void SRequiredDefaultConfig::Initialize(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & PendingChangesCategory)
```

AST · строки 145–183

```
147 Объявляет — auto IsVisible = []()->EVisibility{ auto* Settings = GetMutableDefault<UHardwareTargetingSettings>(); return Settings->HasPendingChanges() ? EVisibility::Visible : EVisibility::Collapsed; };
152 Объявляет — FText CategoryHeaderTooltip = LOCTEXT("CategoryHeaderTooltip", "List of properties modified in this project setting category");
154 Объявляет — IHardwareTargetingModule& Module = IHardwareTargetingModule::Get();
155 Перебор — for (const FModifiedDefaultConfig& Settings : Module.GetPendingSettingsChanges())
157   Объявляет — TSharedRef<SRichTextBlock> EditPropertiesBlock = SNew(SRichTextBlock) .AutoWrapText(false) .Justification(ETextJustify::Left) .TextStyle(FAppStyle::Get(), "HardwareTargets.Normal") .DecoratorStyleSet(&FAppStyle::Get());
164   Вызывает SettingRegions.Add(Settings.SettingsObject, EditPropertiesBlock)
166   Объявляет — FDetailWidgetRow& CategoryRow = PendingChangesCategory.AddCustomRow(Settings.CategoryHeading) .Visibility(TAttribute<EVisibility>::Create(&SRequiredDefaultConfig::GetAnyPendingChangesVisibility)) .NameContent() [ SNew(STextBlock) .Text(Settings.CategoryHeading) .ToolTipText(CategoryHeaderTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(300.0f) [ EditPropertiesBlock ];
182 Вызывает Update()
```

<a id="sym-1027603"></a>

## SRequiredDefaultConfig::Initialize::__anonab59750e0202

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 147 · function

```
EVisibility SRequiredDefaultConfig::Initialize::__anonab59750e0202()
```

Лямбда AST · строки 147–150

```
147 Захват лямбды — []
148 Объявляет — auto* Settings = GetMutableDefault<UHardwareTargetingSettings>();
149 Возвращает Settings->HasPendingChanges() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027604"></a>

## SRequiredDefaultConfig::CanApply

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 185 · function

```
bool SRequiredDefaultConfig::CanApply() const
```

AST · строки 185–196

```
187 Перебор — for (const auto& Watcher : FileWatcherWidgets)
189   Если (!Watcher->IsUnlocked())
191     Возвращает false
195 Возвращает true
```

<a id="sym-1027605"></a>

## SRequiredDefaultConfig::Update

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 198 · function

```
void SRequiredDefaultConfig::Update()
```

AST · строки 198–243

```
200 Вызывает FileWatcherWidgets.Reset()
201 Вызывает CheckoutNotices->ClearChildren()
203 Объявляет — IHardwareTargetingModule& Module = IHardwareTargetingModule::Get();
204 Объявляет — int32 SlotIndex = 0;
207 Объявляет — TSet<FString> SeenConfigFiles;
208 Перебор — for (const FModifiedDefaultConfig& Settings : Module.GetPendingSettingsChanges())
210   Если (!Settings.SettingsObject.IsValid())
212     Переходит к следующей итерации — continue;
215   Вызывает SettingRegions.FindChecked(Settings.SettingsObject)->SetText(Settings.Description)
218   Если (!Settings.SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config | CLASS_DefaultConfig /*| CLASS_GlobalUserConfig | CLASS_ProjectUserConfig*/))
220     Переходит к следующей итерации — continue;
224   Объявляет — FString ConfigFile = FPaths::ConvertRelativePathToFull(Settings.SettingsObject->GetDefaultConfigFilename());
226   Если (!SeenConfigFiles.Contains(ConfigFile))
228     Вызывает SeenConfigFiles.Add(ConfigFile)
230     Объявляет — TSharedRef<SSettingsEditorCheckoutNotice> FileWatcherWidget = SNew(SSettingsEditorCheckoutNotice) .ConfigFilePath(ConfigFile);
233     Вызывает FileWatcherWidgets.Add(FileWatcherWidget)
235     Операция — CheckoutNotices->AddSlot() .Padding(FMargin(0.f, 0.f, 12.f, 5.f)) [ FileWatcherWidget ]
240     Операция — SlotIndex++
```

<a id="sym-1027606"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 252 · function

```
void FHardwareTargetingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 252–362

```
254 Объявляет — IDetailCategoryBuilder& HardwareTargetingCategory = DetailBuilder.EditCategory(TEXT("Target Hardware"));
255 Объявляет — IDetailCategoryBuilder& PendingChangesCategory = DetailBuilder.EditCategory(TEXT("Pending Changes"));
257 Объявляет — auto AnyPendingChangesVisible = []()->EVisibility{ auto* Settings = GetMutableDefault<UHardwareTargetingSettings>(); return Settings->HasPendingChanges() ? EVisibility::Visible : EVisibility::Collapsed; };
261 Объявляет — auto NoPendingChangesVisible = []()->EVisibility{ auto* Settings = GetMutableDefault<UHardwareTargetingSettings>(); return Settings->HasPendingChanges() ? EVisibility::Collapsed : EVisibility::Visible; };
266 Объявляет — TSharedRef<SRequiredDefaultConfig> ConfigWidget = SNew(SRequiredDefaultConfig);
267 Объявляет — IHardwareTargetingModule& HardwareTargeting = IHardwareTargetingModule::Get();
268 Операция — PendingChangesCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBox) .Visibility_Static(AnyPendingChangesVisible) [ ConfigWidget ] ] +SVerticalBox::Slot() [ SNew(SBox) .Visibility_Static(NoPendingChangesVisible) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("NoPendingChangesMessage", "There are no pending settings changes.")) ] ] ]
291 Вызывает ConfigWidget->Initialize(DetailBuilder, PendingChangesCategory)
293 Объявляет — TSharedPtr<SWidget> HardwareClassCombo, GraphicsPresetCombo;
297 Объявляет — auto PropertyName = GET_MEMBER_NAME_CHECKED(UHardwareTargetingSettings, TargetedHardwareClass);
298 Вызывает DetailBuilder.HideProperty(PropertyName)
300 Объявляет — TSharedRef<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyName);
301 Объявляет — auto SetPropertyValue = [](EHardwareClass NewValue, TSharedRef<IPropertyHandle> InProperty){ InProperty->SetValue(uint8(NewValue)); };
304 Объявляет — auto GetPropertyValue = [](TSharedRef<IPropertyHandle> InProperty){ uint8 Value = 0; InProperty->GetValue(Value); return EHardwareClass(Value); };
310 Записывает в HardwareClassCombo значение HardwareTargeting.MakeHardwareClassTargetCombo( FOnHardwareClassChanged::CreateStatic(SetPropertyValue, Property), TAttribute<EHardwareClass>::Create(TAttribute<EHardwareClass>::FGetter::CreateStatic(GetPropertyValue, Property)) )
318 Объявляет — auto PropertyName = GET_MEMBER_NAME_CHECKED(UHardwareTargetingSettings, DefaultGraphicsPerformance);
319 Вызывает DetailBuilder.HideProperty(PropertyName)
321 Объявляет — TSharedRef<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyName);
322 Объявляет — auto SetPropertyValue = [](EGraphicsPreset NewValue, TSharedRef<IPropertyHandle> InProperty){ InProperty->SetValue(uint8(NewValue)); };
325 Объявляет — auto GetPropertyValue = [](TSharedRef<IPropertyHandle> InProperty){ uint8 Value = 0; InProperty->GetValue(Value); return EGraphicsPreset(Value); };
330 Записывает в GraphicsPresetCombo значение HardwareTargeting.MakeGraphicsPresetTargetCombo( FOnGraphicsPresetChanged::CreateStatic(SetPropertyValue, Property), TAttribute<EGraphicsPreset>::Create(TAttribute<EGraphicsPreset>::FGetter::CreateStatic(GetPropertyValue, Property)) )
336 Операция — HardwareTargetingCategory.AddCustomRow(LOCTEXT("HardwareTargetingOption", "Targeted Hardware")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("OptimizeProjectFor", "Optimize project settings for")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(10.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ HardwareClassCombo.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 10.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ GraphicsPresetCombo.ToSharedRef() ] ]
```

<a id="sym-1027607"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0302

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 257 · function

```
EVisibility FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0302()
```

Лямбда AST · строки 257–260

```
257 Захват лямбды — []
258 Объявляет — auto* Settings = GetMutableDefault<UHardwareTargetingSettings>();
259 Возвращает Settings->HasPendingChanges() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027608"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0402

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 261 · function

```
EVisibility FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0402()
```

Лямбда AST · строки 261–264

```
261 Захват лямбды — []
262 Объявляет — auto* Settings = GetMutableDefault<UHardwareTargetingSettings>();
263 Возвращает Settings->HasPendingChanges() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1027609"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0502

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 301 · function

```
FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0502(EHardwareClass NewValue, TSharedRef<IPropertyHandle> InProperty)
```

Лямбда AST · строки 301–303

```
301 Захват лямбды — []
302 Вызывает InProperty->SetValue(uint8(NewValue))
```

<a id="sym-1027610"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0602

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 304 · function

```
FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0602(TSharedRef<IPropertyHandle> InProperty)
```

Лямбда AST · строки 304–308

```
304 Захват лямбды — []
305 Объявляет — uint8 Value = 0;
306 Вызывает InProperty->GetValue(Value)
307 Возвращает EHardwareClass(Value)
```

<a id="sym-1027611"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0702

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 322 · function

```
FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0702(EGraphicsPreset NewValue, TSharedRef<IPropertyHandle> InProperty)
```

Лямбда AST · строки 322–324

```
322 Захват лямбды — []
323 Вызывает InProperty->SetValue(uint8(NewValue))
```

<a id="sym-1027612"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0802

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.cpp, строка 325 · function

```
FHardwareTargetingSettingsDetails::CustomizeDetails::__anonab59750e0802(TSharedRef<IPropertyHandle> InProperty)
```

Лямбда AST · строки 325–329

```
325 Захват лямбды — []
326 Объявляет — uint8 Value = 0;
327 Вызывает InProperty->GetValue(Value)
328 Возвращает EGraphicsPreset(Value)
```

<a id="sym-1027613"></a>

## FHardwareTargetingSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FHardwareTargetingSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027595)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027614"></a>

## FHardwareTargetingSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/HardwareTargetingSettingsDetails.h, строка 17 · prototype

```
void FHardwareTargetingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027606)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027615"></a>

## FHierarchicalSimplificationCustomizations::MakeInstance

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FHierarchicalSimplificationCustomizations::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FHierarchicalSimplificationCustomizations . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable( new FHierarchicalSimplificationCustomizations )
```

<a id="sym-1027616"></a>

## FHierarchicalSimplificationCustomizations::CustomizeHeader

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 34 · function

```
void FHierarchicalSimplificationCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–49

```
36 Объявляет — FFormatOrderedArguments Args;
37 Вызывает Args.Add(StructPropertyHandle->GetPropertyDisplayName())
38 Объявляет — FText Name = FText::Format(LOCTEXT("HLODLevelName", "HLOD Level {0}"), Args);
40 Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(Name) ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget(false) ]
```

<a id="sym-1027617"></a>

## FHierarchicalSimplificationCustomizations::CustomizeChildren

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 51 · function

```
void FHierarchicalSimplificationCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 51–156

```
54 Объявляет — uint32 NumChildren;
55 Вызывает StructPropertyHandle->GetNumChildren( NumChildren )
56 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
57 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
59   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle( ChildIndex ).ToSharedRef();
60   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
62   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
66 Объявляет — IDetailGroup& ClusterGroup = ChildBuilder.AddGroup(NAME_None, FText::FromString("Cluster generation settings"));
67 Объявляет — IDetailGroup& MergeGroup = ChildBuilder.AddGroup(NAME_None, FText::FromString("Mesh generation settings"));
70 Записывает в SimplificationMethodPropertyHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, SimplificationMethod))
71 Объявляет — TSharedPtr< IPropertyHandle > ProxyMeshSettingPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, ProxySetting));
72 Объявляет — TSharedPtr< IPropertyHandle > MergeMeshSettingPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, MergeSetting));
73 Объявляет — TSharedPtr< IPropertyHandle > ApproximateMeshSettingsPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, ApproximateSettings));
74 Объявляет — TSharedPtr< IPropertyHandle > TransitionScreenSizePropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, TransitionScreenSize));
75 Объявляет — TSharedPtr< IPropertyHandle > OverrideDrawDistancePropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, OverrideDrawDistance));
76 Объявляет — TSharedPtr< IPropertyHandle > ReusePreviousLevelClustersPropertyHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, bReusePreviousLevelClusters));
78 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
81   Если (Iter.Value() == SimplificationMethodPropertyHandle)
83     Объявляет — IDetailPropertyRow& SimplifyMeshRow = MergeGroup.AddPropertyRow(SimplificationMethodPropertyHandle.ToSharedRef());
84     Вызывает AddResetToDefaultOverrides(SimplifyMeshRow)
86     Объявляет — static const UEnum* HLODSimplificationMethodEnum = StaticEnum<EHierarchicalSimplificationMethod>();
89     Объявляет — IMeshReductionModule* ReductionModule = FModuleManager::Get().LoadModulePtr<IMeshReductionModule>("MeshReductionInterface");
90     Если (ReductionModule == nullptr || ReductionModule->GetMeshMergingInterface() == nullptr)
92       Объявляет — static FText RestrictReason = LOCTEXT("SimplifySimplificationMethodUnavailable", "Simplify method is not available, MeshReductionInterface module is missing");
93       Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShared<FPropertyRestriction>(RestrictReason);
94       Вызывает EnumRestriction->AddHiddenValue(HLODSimplificationMethodEnum->GetNameStringByValue((int64)EHierarchicalSimplificationMethod::Simplify))
95       Вызывает SimplificationMethodPropertyHandle->AddRestriction(EnumRestriction.ToSharedRef())
98     Объявляет — IGeometryProcessingInterfacesModule* GeometryProcessingInterfacesModule = FModuleManager::Get().LoadModulePtr<IGeometryProcessingInterfacesModule>("GeometryProcessingInterfaces");
99     Если (GeometryProcessingInterfacesModule == nullptr || GeometryProcessingInterfacesModule->GetApproximateActorsImplementation() == nullptr)
101       Объявляет — static FText RestrictReason = LOCTEXT("ApproximateSimplificationMethodUnavailable", "Approximate method is not available, GeometryProcessingInterfaces module is missing");
102       Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShared<FPropertyRestriction>(RestrictReason);
103       Вызывает EnumRestriction->AddHiddenValue(HLODSimplificationMethodEnum->GetNameStringByValue((int64)EHierarchicalSimplificationMethod::Approximate))
104       Вызывает SimplificationMethodPropertyHandle->AddRestriction(EnumRestriction.ToSharedRef())
107   Иначе
107     Если (Iter.Value() == ProxyMeshSettingPropertyHandle)
109       Объявляет — IDetailPropertyRow& SettingsRow = MergeGroup.AddPropertyRow(Iter.Value().ToSharedRef());
110       Вызывает AddResetToDefaultOverrides(SettingsRow)
112       Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FHierarchicalSimplificationCustomizations::IsProxyMeshSettingVisible))
114     Иначе
114       Если (Iter.Value() == MergeMeshSettingPropertyHandle)
116         Объявляет — IDetailPropertyRow& SettingsRow = MergeGroup.AddPropertyRow(Iter.Value().ToSharedRef());
117         Вызывает AddResetToDefaultOverrides(SettingsRow)
119         Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FHierarchicalSimplificationCustomizations::IsMergeMeshSettingVisible))
121       Иначе
121         Если (Iter.Value() == ApproximateMeshSettingsPropertyHandle)
123           Объявляет — IDetailPropertyRow& SettingsRow = MergeGroup.AddPropertyRow(Iter.Value().ToSharedRef());
124           Вызывает AddResetToDefaultOverrides(SettingsRow)
126           Вызывает SettingsRow.Visibility(TAttribute<EVisibility>(this, &FHierarchicalSimplificationCustomizations::IsApproximateMeshSettingVisible))
128         Иначе
128           Если (Iter.Value() == TransitionScreenSizePropertyHandle)
130             Объявляет — IDetailPropertyRow& SettingsRow = MergeGroup.AddPropertyRow(Iter.Value().ToSharedRef());
131             Вызывает AddResetToDefaultOverrides(SettingsRow)
133           Иначе
133             Если (Iter.Value() == OverrideDrawDistancePropertyHandle)
135               Объявляет — IDetailPropertyRow& SettingsRow = MergeGroup.AddPropertyRow(Iter.Value().ToSharedRef());
136               Вызывает AddResetToDefaultOverrides(SettingsRow)
138             Иначе
138               Если (Iter.Value() == ReusePreviousLevelClustersPropertyHandle)
140                 Объявляет — IDetailPropertyRow& SettingsRow = ClusterGroup.AddPropertyRow(Iter.Value().ToSharedRef());
141                 Вызывает AddResetToDefaultOverrides(SettingsRow)
143                 Объявляет — uint32 Index = StructPropertyHandle->GetIndexInArray();
145                 Вызывает SettingsRow.Visibility(TAttribute<EVisibility>::Create([Index]() { return (Index == INDEX_NONE || Index > 0) ? EVisibility::Visible : EVisibility::Collapsed; }))
150               Иначе
152                 Объявляет — IDetailPropertyRow& SettingsRow = ClusterGroup.AddPropertyRow(Iter.Value().ToSharedRef());
153                 Вызывает AddResetToDefaultOverrides(SettingsRow)
```

<a id="sym-1027618"></a>

## FHierarchicalSimplificationCustomizations::CustomizeChildren::__anon37b534aa0102

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 146 · function

```
FHierarchicalSimplificationCustomizations::CustomizeChildren::__anon37b534aa0102()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [Index]
147 Возвращает (Index == INDEX_NONE || Index > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027619"></a>

## FHierarchicalSimplificationCustomizations::GetSelectedSimplificationMethod

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 158 · function

```
EHierarchicalSimplificationMethod FHierarchicalSimplificationCustomizations::GetSelectedSimplificationMethod() const
```

AST · строки 158–166

```
160 Объявляет — uint8 SimplificationMethod = 0;
161 Если (SimplificationMethodPropertyHandle)
163   Вызывает SimplificationMethodPropertyHandle->GetValue(SimplificationMethod)
165 Возвращает (EHierarchicalSimplificationMethod)SimplificationMethod
```

<a id="sym-1027620"></a>

## FHierarchicalSimplificationCustomizations::IsProxyMeshSettingVisible

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 168 · function

```
EVisibility FHierarchicalSimplificationCustomizations::IsProxyMeshSettingVisible() const
```

AST · строки 168–171

```
170 Возвращает GetSelectedSimplificationMethod() == EHierarchicalSimplificationMethod::Simplify ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1027621"></a>

## FHierarchicalSimplificationCustomizations::IsMergeMeshSettingVisible

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 173 · function

```
EVisibility FHierarchicalSimplificationCustomizations::IsMergeMeshSettingVisible() const
```

AST · строки 173–176

```
175 Возвращает GetSelectedSimplificationMethod() == EHierarchicalSimplificationMethod::Merge ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1027622"></a>

## FHierarchicalSimplificationCustomizations::IsApproximateMeshSettingVisible

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.cpp, строка 178 · function

```
EVisibility FHierarchicalSimplificationCustomizations::IsApproximateMeshSettingVisible() const
```

AST · строки 178–181

```
180 Возвращает GetSelectedSimplificationMethod() == EHierarchicalSimplificationMethod::Approximate ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1027623"></a>

## FHierarchicalSimplificationCustomizations::MakeInstance

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FHierarchicalSimplificationCustomizations::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027615)

<a id="sym-1027624"></a>

## FHierarchicalSimplificationCustomizations::CustomizeHeader

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 20 · prototype

```
void FHierarchicalSimplificationCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027616)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1027625"></a>

## FHierarchicalSimplificationCustomizations::CustomizeChildren

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 21 · prototype

```
void FHierarchicalSimplificationCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027617)

<a id="sym-1027626"></a>

## FHierarchicalSimplificationCustomizations::GetSelectedSimplificationMethod

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 24 · prototype

```
EHierarchicalSimplificationMethod FHierarchicalSimplificationCustomizations::GetSelectedSimplificationMethod() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027619)

<a id="sym-1027627"></a>

## FHierarchicalSimplificationCustomizations::IsProxyMeshSettingVisible

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 26 · prototype

```
EVisibility FHierarchicalSimplificationCustomizations::IsProxyMeshSettingVisible() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027620)

<a id="sym-1027628"></a>

## FHierarchicalSimplificationCustomizations::IsMergeMeshSettingVisible

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 27 · prototype

```
EVisibility FHierarchicalSimplificationCustomizations::IsMergeMeshSettingVisible() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027621)

<a id="sym-1027629"></a>

## FHierarchicalSimplificationCustomizations::IsApproximateMeshSettingVisible

Source/Editor/DetailCustomizations/Private/HierarchicalSimplificationCustomizations.h, строка 28 · prototype

```
EVisibility FHierarchicalSimplificationCustomizations::IsApproximateMeshSettingVisible() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027622)

<a id="sym-1027630"></a>

## SImportantToggleButton::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 39 · function

```
SImportantToggleButton::SLATE_BEGIN_ARGS(SImportantToggleButton)
```

AST · строки 39–41

```
40 Инициализирует — : _Text()
41 Пустое тело функции.
```

<a id="sym-1027631"></a>

## SImportantToggleButton::SLATE_STYLE_ARGUMENT

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 43 · function

```
SImportantToggleButton::SLATE_STYLE_ARGUMENT(FCheckBoxStyle,CheckBoxStyle)
```

Границы Ctags · строки 43–75

```
53 Записывает в OnToggled значение InArgs._OnToggled
54 Записывает в IsSetAttribute значение InArgs._IsSet
56 Объявляет — FSlateFontInfo LargeDetailsFont = IDetailLayoutBuilder::GetDetailFontBold();
57 Обновляет LargeDetailsFont.Size операцией += с 4
59 Операция — ChildSlot [ SNew(SCheckBox) .Style(InArgs._CheckBoxStyle) .IsChecked(this, &SImportantToggleButton::GetCheckedState) .OnCheckStateChanged(this, &SImportantToggleButton::OnClick) .ToolTipText(InArgs._ToolTipText) .Padding(FMargin(16.0f, 12.0f)) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(true) [ SNew(STextBlock) .Text(InArgs._Text) .Font(LargeDetailsFont) ] ]
```

<a id="sym-1027632"></a>

## SImportantToggleButton::OnClick

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 78 · function

```
void SImportantToggleButton::OnClick(ECheckBoxState State)
```

Передаёт управление OnToggled.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает OnToggled.ExecuteIfBound()
```

<a id="sym-1027633"></a>

## SImportantToggleButton::GetCheckedState

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 83 · function

```
ECheckBoxState SImportantToggleButton::GetCheckedState() const
```

AST · строки 83–86

```
85 Возвращает IsSetAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1027634"></a>

## FImportantToggleSettingCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 97 · function

```
TSharedRef<IDetailCustomization> FImportantToggleSettingCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FImportantToggleSettingCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает MakeShareable(new FImportantToggleSettingCustomization)
```

<a id="sym-1027635"></a>

## FImportantToggleSettingCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 102 · function

```
void FImportantToggleSettingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 102–184

```
104 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
105 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
107 Если (Objects.Num() == 1)
109   Записывает в ToggleSettingObject значение Objects[0]
110   Объявляет — IImportantToggleSettingInterface* ToggleSettingInterface = Cast<IImportantToggleSettingInterface>(ToggleSettingObject.Get());
112   Если (ToggleSettingInterface != nullptr)
114     Объявляет — FName CategoryName;
115     Объявляет — FName PropertyName;
116     Вызывает ToggleSettingInterface->GetToggleCategoryAndPropertyNames(CategoryName, PropertyName)
118     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName);
119     Записывает в TogglePropertyHandle значение DetailBuilder.GetProperty(PropertyName)
121     Объявляет — FSlateFontInfo StateDescriptionFont = IDetailLayoutBuilder::GetDetailFont();
122     Обновляет StateDescriptionFont.Size операцией += с 4
125     Операция — Category.InitiallyCollapsed(false) .AddProperty(TogglePropertyHandle) .ShouldAutoExpand(true) .CustomWidget() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 12.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImportantToggleButton) .CheckBoxStyle(FAppStyle::Get(), "Property.ToggleButton.Start") .Text(ToggleSettingInterface->GetFalseStateLabel()) .ToolTipText(ToggleSettingInterface->GetFalseStateTooltip()) .IsSet(this, &FImportantToggleSettingCustomization::IsToggleValue, false) .OnToggled(this, &FImportantToggleSettingCustomization::OnToggledTo, false) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImportantToggleButton) .CheckBoxStyle(FAppStyle::Get(), "Property.ToggleButton.End") .Text(ToggleSettingInterface->GetTrueStateLabel()) .ToolTipText(ToggleSettingInterface->GetTrueStateTooltip()) .IsSet(this, &FImportantToggleSettingCustomization::IsToggleValue, true) .OnToggled(this, &FImportantToggleSettingCustomization::OnToggledTo, true) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(0.0f, 12.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(ToggleSettingInterface->GetAdditionalInfoUrlLabel()) .OnNavigate(this, &FImportantToggleSettingCustomization::OnNavigateHyperlink, ToggleSettingInterface->GetAdditionalInfoUrl()) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 12.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &FImportantToggleSettingCustomization::GetDescriptionText) .Font(StateDescriptionFont) ] ]
```

<a id="sym-1027636"></a>

## FImportantToggleSettingCustomization::IsToggleValue

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 186 · function

```
bool FImportantToggleSettingCustomization::IsToggleValue(bool bValue) const
```

AST · строки 186–191

```
188 Объявляет — bool bPropertyValue = false;
189 Вызывает TogglePropertyHandle->GetValue(bPropertyValue)
190 Возвращает bPropertyValue == bValue
```

<a id="sym-1027637"></a>

## FImportantToggleSettingCustomization::OnToggledTo

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 193 · function

```
void FImportantToggleSettingCustomization::OnToggledTo(bool bSetTo)
```

Передаёт управление TogglePropertyHandle->SetValue с аргументами bSetTo. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает TogglePropertyHandle->SetValue(bSetTo)
```

<a id="sym-1027638"></a>

## FImportantToggleSettingCustomization::OnNavigateHyperlink

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 198 · function

```
void FImportantToggleSettingCustomization::OnNavigateHyperlink(FString Url)
```

Передаёт управление FPlatformProcess::LaunchURL с аргументами *Url, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
```

<a id="sym-1027639"></a>

## FImportantToggleSettingCustomization::GetDescriptionText

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.cpp, строка 203 · function

```
FText FImportantToggleSettingCustomization::GetDescriptionText() const
```

AST · строки 203–222

```
205 Объявляет — IImportantToggleSettingInterface* ToogleSettingInterface = Cast<IImportantToggleSettingInterface>(ToggleSettingObject.Get());
207 Если (ToogleSettingInterface != nullptr)
209   Объявляет — bool bPropertyValue = false;
210   Вызывает TogglePropertyHandle->GetValue(bPropertyValue)
212   Если (bPropertyValue)
214     Возвращает ToogleSettingInterface->GetTrueStateDescription()
216   Иначе
218     Возвращает ToogleSettingInterface->GetFalseStateDescription()
221 Возвращает FText::GetEmpty()
```

<a id="sym-1027640"></a>

## FImportantToggleSettingCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.h, строка 33 · prototype

```
TSharedRef<IDetailCustomization> FImportantToggleSettingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027634)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027641"></a>

## FImportantToggleSettingCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.h, строка 36 · prototype

```
void FImportantToggleSettingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027635)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027642"></a>

## FImportantToggleSettingCustomization::IsToggleValue

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.h, строка 43 · prototype

```
bool FImportantToggleSettingCustomization::IsToggleValue(bool bValue) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027636)

<a id="sym-1027643"></a>

## FImportantToggleSettingCustomization::OnToggledTo

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.h, строка 44 · prototype

```
void FImportantToggleSettingCustomization::OnToggledTo(bool bSetTo)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027637)

<a id="sym-1027644"></a>

## FImportantToggleSettingCustomization::OnNavigateHyperlink

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.h, строка 45 · prototype

```
void FImportantToggleSettingCustomization::OnNavigateHyperlink(FString Url)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027638)

<a id="sym-1027645"></a>

## FImportantToggleSettingCustomization::GetDescriptionText

Source/Editor/DetailCustomizations/Private/ImportantToggleSettingCustomization.h, строка 46 · prototype

```
FText FImportantToggleSettingCustomization::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027639)

<a id="sym-1027646"></a>

## UE::HandleInputDeprecationStatusChanged

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 48 · function

```
void UE::HandleInputDeprecationStatusChanged(UInputSettings * InputSettings,ECheckBoxState NewState,const FName MappingName)
```

AST · строки 48–65

```
50 Если (!InputSettings)
52   Завершает вызов без значения
55 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeprecateActionMappingGroup_Transaction", "Deprecate action mapping group"));
57 Вызывает InputSettings->Modify()
59 Объявляет — const bool bShouldBeDeprecated = NewState == ECheckBoxState::Checked;
60 Вызывает InputSettings->SetActionMappingDeprecated(MappingName, bShouldBeDeprecated)
63 Вызывает InputSettings->SaveKeyMappings()
64 Вызывает InputSettings->TryUpdateDefaultConfigFile()
```

<a id="sym-1027647"></a>

## UE::GetInputDeprecationCheckBoxState

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 67 · function

```
ECheckBoxState UE::GetInputDeprecationCheckBoxState(UInputSettings * InputSettings,const FName MappingName)
```

AST · строки 67–76

```
69 Если (InputSettings)
71   Объявляет — const bool bIsDeprecated = InputSettings->IsActionMappingDeprecated(MappingName);
72   Возвращает bIsDeprecated ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
75 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1027648"></a>

## InputSettingsDetails::FMappingSet::GetActionMappingName

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 83 · function

```
FName InputSettingsDetails::FMappingSet::GetActionMappingName() const
```

Границы Ctags · строки 83–93

```
86 Объявляет — FName MappingName = NAME_None;
87 Если (Mappings.Num() > 0)
89   Вызывает Mappings[0]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, ActionName))->GetValue(MappingName)
92 Возвращает MappingName
```

<a id="sym-1027649"></a>

## InputSettingsDetails::FMappingSet::GetAxisMappingName

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 95 · function

```
FName InputSettingsDetails::FMappingSet::GetAxisMappingName() const
```

Границы Ctags · строки 95–103

```
97 Объявляет — FName MappingName = NAME_None;
98 Если (Mappings.Num() > 0)
100   Вызывает Mappings[0]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, AxisName))->GetValue(MappingName)
102 Возвращает MappingName
```

<a id="sym-1027650"></a>

## FActionMappingsNodeBuilder::FActionMappingsNodeBuilder

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 106 · function

```
FActionMappingsNodeBuilder::FActionMappingsNodeBuilder(IDetailLayoutBuilder * InDetailLayoutBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 106–114

```
107 Инициализирует — : DetailLayoutBuilder( InDetailLayoutBuilder ) , ActionMappingsPropertyHandle( InPropertyHandle )
111 Объявляет — FSimpleDelegate RebuildChildrenDelegate = FSimpleDelegate::CreateRaw( this, &FActionMappingsNodeBuilder::RebuildChildren );
112 Вызывает ActionMappingsPropertyHandle->SetOnPropertyValueChanged( RebuildChildrenDelegate )
113 Вызывает ActionMappingsPropertyHandle->AsArray()->SetOnNumElementsChanged( RebuildChildrenDelegate )
```

<a id="sym-1027651"></a>

## FActionMappingsNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 116 · function

```
void FActionMappingsNodeBuilder::Tick(float DeltaTime)
```

AST · строки 116–123

```
118 Если (GroupsRequireRebuild())
120   Вызывает RebuildChildren()
122 Вызывает HandleDelayedGroupExpansion()
```

<a id="sym-1027652"></a>

## FActionMappingsNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 125 · function

```
void FActionMappingsNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 125–159

```
127 Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP( this, &FActionMappingsNodeBuilder::AddActionMappingButton_OnClick), LOCTEXT("AddActionMappingToolTip", "Adds Action Mapping") );
130 Объявляет — TSharedRef<SWidget> ClearButton = PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateSP( this, &FActionMappingsNodeBuilder::ClearActionMappingButton_OnClick), LOCTEXT("ClearActionMappingToolTip", "Removes all Action Mappings") );
133 Операция — NodeRow .FilterString(ActionMappingsPropertyHandle->GetPropertyDisplayName()) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ ActionMappingsPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ClearButton ] ]
```

<a id="sym-1027653"></a>

## FActionMappingsNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 161 · function

```
void FActionMappingsNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 161–240

```
163 Вызывает RebuildGroupedMappings()
165 Цикл — for (int32 Index = 0; Index < GroupedMappings.Num(); ++Index)
167   Объявляет — InputSettingsDetails::FMappingSet& MappingSet = GroupedMappings[Index];
169   Объявляет — FString GroupNameString(TEXT("ActionMappings."));
170   Вызывает MappingSet.SharedName.AppendString(GroupNameString)
171   Объявляет — FName GroupName(*GroupNameString);
172   Объявляет — IDetailGroup& ActionMappingGroup = ChildrenBuilder.AddGroup(GroupName, FText::FromName(MappingSet.SharedName));
173   Записывает в MappingSet.DetailGroup значение &ActionMappingGroup
175   Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilder::AddActionMappingToGroupButton_OnClick, MappingSet), LOCTEXT("AddActionMappingToGroupToolTip", "Adds Action Mapping to Group"));
178   Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilder::RemoveActionMappingGroupButton_OnClick, MappingSet), LOCTEXT("RemoveActionMappingGroupToolTip", "Removes Action Mapping Group"));
181   Операция — ActionMappingGroup.HeaderRow() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(InputSettingsDetails::InputConstants::TextBoxWidth) [ SNew(SEditableTextBox) .Padding(2.0f) .Text(FText::FromName(MappingSet.SharedName)) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FActionMappingsNodeBuilder::OnActionMappingNameCommitted, MappingSet)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DeprecationLabel_Checkbox", "Is Deprecated")) ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FActionMappingsNodeBuilder::GetActionMappingCheckBoxState, MappingSet.GetActionMappingName()) .OnCheckStateChanged(this, &FActionMappingsNodeBuilder::OnDeprecationCheckboxChanged, MappingSet.GetActionMappingName()) .ToolTipText(LOCTEXT("DeprecateActionGroup", "If true, then this action mapping will be considered deprecated.")) ] ]
235   Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingSet.Mappings.Num(); ++MappingIndex)
237     Вызывает ActionMappingGroup.AddPropertyRow(MappingSet.Mappings[MappingIndex]).ShowPropertyButtons(false)
```

<a id="sym-1027654"></a>

## FActionMappingsNodeBuilder::AddActionMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 242 · function

```
void FActionMappingsNodeBuilder::AddActionMappingButton_OnClick()
```

AST · строки 242–264

```
244 Объявляет — static const FName BaseActionMappingName(*LOCTEXT("NewActionMappingName", "NewActionMapping").ToString());
245 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActionMapping_Transaction", "Add Action Mapping"));
247 Объявляет — TArray<UObject*> OuterObjects;
248 Вызывает ActionMappingsPropertyHandle->GetOuterObjects(OuterObjects)
250 Если (OuterObjects.Num() == 1)
252   Объявляет — UInputSettings* InputSettings = CastChecked<UInputSettings>(OuterObjects[0]);
253   Вызывает InputSettings->Modify()
254   Вызывает ActionMappingsPropertyHandle->NotifyPreChange()
256   Объявляет — FName NewActionMappingName = InputSettings->GetUniqueActionName(BaseActionMappingName);
258   Вызывает DelayedGroupExpansionStates.Emplace(NewActionMappingName, true)
259   Объявляет — FInputActionKeyMapping NewMapping(NewActionMappingName);
260   Вызывает InputSettings->AddActionMapping(NewMapping)
262   Вызывает ActionMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-1027655"></a>

## FActionMappingsNodeBuilder::ClearActionMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 266 · function

```
void FActionMappingsNodeBuilder::ClearActionMappingButton_OnClick()
```

AST · строки 266–269

```
268 Вызывает ActionMappingsPropertyHandle->AsArray()->EmptyArray()
```

<a id="sym-1027656"></a>

## FActionMappingsNodeBuilder::OnActionMappingNameCommitted

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 271 · function

```
void FActionMappingsNodeBuilder::OnActionMappingNameCommitted(const FText & InName,ETextCommit::Type CommitInfo,const InputSettingsDetails::FMappingSet MappingSet)
```

AST · строки 271–298

```
273 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameActionMapping_Transaction", "Rename Action Mapping"));
275 Объявляет — FName NewName = FName(*InName.ToString());
276 Объявляет — FName CurrentName = NewName;
278 Если (MappingSet.Mappings.Num() > 0)
280   Вызывает MappingSet.Mappings[0]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, ActionName))->GetValue(CurrentName)
283 Если (NewName != CurrentName)
285   Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
287     Вызывает MappingSet.Mappings[Index]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, ActionName))->SetValue(NewName)
290   Если (MappingSet.DetailGroup)
292     Вызывает DelayedGroupExpansionStates.Emplace(NewName, MappingSet.DetailGroup->GetExpansionState())
295     Вызывает MappingSet.DetailGroup->ToggleExpansion(false)
```

<a id="sym-1027657"></a>

## FActionMappingsNodeBuilder::AddActionMappingToGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 300 · function

```
void FActionMappingsNodeBuilder::AddActionMappingToGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

AST · строки 300–319

```
302 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActionMappingToGroup_Transaction", "Add Action Mapping To Group"));
304 Объявляет — TArray<UObject*> OuterObjects;
305 Вызывает ActionMappingsPropertyHandle->GetOuterObjects(OuterObjects)
307 Если (OuterObjects.Num() == 1)
309   Объявляет — UInputSettings* InputSettings = CastChecked<UInputSettings>(OuterObjects[0]);
310   Вызывает InputSettings->Modify()
311   Вызывает ActionMappingsPropertyHandle->NotifyPreChange()
313   Вызывает DelayedGroupExpansionStates.Emplace(MappingSet.SharedName, true)
314   Объявляет — FInputActionKeyMapping NewMapping(MappingSet.SharedName);
315   Вызывает InputSettings->AddActionMapping(NewMapping)
317   Вызывает ActionMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-1027658"></a>

## FActionMappingsNodeBuilder::RemoveActionMappingGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 321 · function

```
void FActionMappingsNodeBuilder::RemoveActionMappingGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

AST · строки 321–341

```
323 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActionMappingGroup_Transaction", "Remove Action Mapping Group"));
326 Вызывает UE::HandleInputDeprecationStatusChanged(GetInputSettings(), ECheckBoxState::Unchecked, MappingSet.GetActionMappingName())
328 Объявляет — TSharedPtr<IPropertyHandleArray> ActionMappingsArrayHandle = ActionMappingsPropertyHandle->AsArray();
330 Объявляет — TArray<int32> SortedIndices;
331 Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
333   Вызывает SortedIndices.AddUnique(MappingSet.Mappings[Index]->GetIndexInArray())
335 Вызывает SortedIndices.Sort()
337 Цикл — for (int32 Index = SortedIndices.Num() - 1; Index >= 0; --Index)
339   Вызывает ActionMappingsArrayHandle->DeleteItem(SortedIndices[Index])
```

<a id="sym-1027659"></a>

## FActionMappingsNodeBuilder::OnDeprecationCheckboxChanged

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 343 · function

```
void FActionMappingsNodeBuilder::OnDeprecationCheckboxChanged(ECheckBoxState NewState,const FName MappingName)
```

AST · строки 343–346

```
345 Вызывает UE::HandleInputDeprecationStatusChanged(GetInputSettings(), NewState, MappingName)
```

<a id="sym-1027660"></a>

## FActionMappingsNodeBuilder::GetActionMappingCheckBoxState

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 348 · function

```
ECheckBoxState FActionMappingsNodeBuilder::GetActionMappingCheckBoxState(const FName MappingName) const
```

AST · строки 348–351

```
350 Возвращает UE::GetInputDeprecationCheckBoxState(GetInputSettings(), MappingName)
```

<a id="sym-1027661"></a>

## FActionMappingsNodeBuilder::GetInputSettings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 353 · function

```
UInputSettings * FActionMappingsNodeBuilder::GetInputSettings() const
```

AST · строки 353–363

```
355 Объявляет — TArray<UObject*> OuterObjects;
356 Вызывает ActionMappingsPropertyHandle->GetOuterObjects(OuterObjects)
358 Если (OuterObjects.Num() == 1)
360   Возвращает CastChecked<UInputSettings>(OuterObjects[0])
362 Возвращает nullptr
```

<a id="sym-1027662"></a>

## FActionMappingsNodeBuilder::GroupsRequireRebuild

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 365 · function

```
bool FActionMappingsNodeBuilder::GroupsRequireRebuild() const
```

AST · строки 365–381

```
367 Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupedMappings.Num(); ++GroupIndex)
369   Объявляет — const InputSettingsDetails::FMappingSet& MappingSet = GroupedMappings[GroupIndex];
370   Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingSet.Mappings.Num(); ++MappingIndex)
372     Объявляет — FName ActionName;
373     Вызывает MappingSet.Mappings[MappingIndex]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, ActionName))->GetValue(ActionName)
374     Если (MappingSet.SharedName != ActionName)
376       Возвращает true
380 Возвращает false
```

<a id="sym-1027663"></a>

## FActionMappingsNodeBuilder::RebuildGroupedMappings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 383 · function

```
void FActionMappingsNodeBuilder::RebuildGroupedMappings()
```

AST · строки 383–417

```
385 Вызывает GroupedMappings.Empty()
387 Объявляет — TSharedPtr<IPropertyHandleArray> ActionMappingsArrayHandle = ActionMappingsPropertyHandle->AsArray();
389 Объявляет — uint32 NumMappings;
390 Вызывает ActionMappingsArrayHandle->GetNumElements(NumMappings)
391 Цикл — for (uint32 Index = 0; Index < NumMappings; ++Index)
393   Объявляет — TSharedRef<IPropertyHandle> ActionMapping = ActionMappingsArrayHandle->GetElement(Index);
394   Объявляет — FName ActionName;
395   Объявляет — FPropertyAccess::Result Result = ActionMapping->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, ActionName))->GetValue(ActionName);
397   Если (Result == FPropertyAccess::Success)
399     Объявляет — int32 FoundIndex = INDEX_NONE;
400     Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupedMappings.Num(); ++GroupIndex)
402       Если (GroupedMappings[GroupIndex].SharedName == ActionName)
404         Записывает в FoundIndex значение GroupIndex
405         Выходит из ближайшего цикла или switch — break;
408     Если (FoundIndex == INDEX_NONE)
410       Записывает в FoundIndex значение GroupedMappings.Num()
411       Вызывает GroupedMappings.AddZeroed()
412       Записывает в GroupedMappings[FoundIndex].SharedName значение ActionName
414     Вызывает GroupedMappings[FoundIndex].Mappings.Add(ActionMapping)
```

<a id="sym-1027664"></a>

## FActionMappingsNodeBuilder::HandleDelayedGroupExpansion

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 419 · function

```
void FActionMappingsNodeBuilder::HandleDelayedGroupExpansion()
```

AST · строки 419–436

```
421 Если (DelayedGroupExpansionStates.Num() > 0)
423   Перебор — for (auto GroupState : DelayedGroupExpansionStates)
425     Перебор — for (auto& MappingSet : GroupedMappings)
427       Если (MappingSet.SharedName == GroupState.Key)
429         Вызывает MappingSet.DetailGroup->ToggleExpansion(GroupState.Value)
430         Выходит из ближайшего цикла или switch — break;
434   Вызывает DelayedGroupExpansionStates.Empty()
```

<a id="sym-1027665"></a>

## FAxisMappingsNodeBuilder::FAxisMappingsNodeBuilder

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 442 · function

```
FAxisMappingsNodeBuilder::FAxisMappingsNodeBuilder(IDetailLayoutBuilder * InDetailLayoutBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 442–450

```
443 Инициализирует — : DetailLayoutBuilder( InDetailLayoutBuilder ) , AxisMappingsPropertyHandle( InPropertyHandle )
447 Объявляет — FSimpleDelegate RebuildChildrenDelegate = FSimpleDelegate::CreateRaw( this, &FAxisMappingsNodeBuilder::RebuildChildren );
448 Вызывает AxisMappingsPropertyHandle->SetOnPropertyValueChanged( RebuildChildrenDelegate )
449 Вызывает AxisMappingsPropertyHandle->AsArray()->SetOnNumElementsChanged( RebuildChildrenDelegate )
```

<a id="sym-1027666"></a>

## FAxisMappingsNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 452 · function

```
void FAxisMappingsNodeBuilder::Tick(float DeltaTime)
```

AST · строки 452–459

```
454 Если (GroupsRequireRebuild())
456   Вызывает RebuildChildren()
458 Вызывает HandleDelayedGroupExpansion()
```

<a id="sym-1027667"></a>

## FAxisMappingsNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 461 · function

```
void FAxisMappingsNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 461–494

```
463 Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP( this, &FAxisMappingsNodeBuilder::AddAxisMappingButton_OnClick), LOCTEXT("AddAxisMappingToolTip", "Adds Axis Mapping") );
466 Объявляет — TSharedRef<SWidget> ClearButton = PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateSP( this, &FAxisMappingsNodeBuilder::ClearAxisMappingButton_OnClick), LOCTEXT("ClearAxisMappingToolTip", "Removes all Axis Mappings") );
469 Операция — NodeRow [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ AxisMappingsPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ClearButton ] ]
```

<a id="sym-1027668"></a>

## FAxisMappingsNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 496 · function

```
void FAxisMappingsNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 496–575

```
498 Вызывает RebuildGroupedMappings()
500 Цикл — for (int32 Index = 0; Index < GroupedMappings.Num(); ++Index)
502   Объявляет — InputSettingsDetails::FMappingSet& MappingSet = GroupedMappings[Index];
504   Объявляет — FString GroupNameString(TEXT("AxisMappings."));
505   Вызывает MappingSet.SharedName.AppendString(GroupNameString)
506   Объявляет — FName GroupName(*GroupNameString);
507   Объявляет — IDetailGroup& AxisMappingGroup = ChildrenBuilder.AddGroup(GroupName, FText::FromName(MappingSet.SharedName));
508   Записывает в MappingSet.DetailGroup значение &AxisMappingGroup
510   Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &FAxisMappingsNodeBuilder::AddAxisMappingToGroupButton_OnClick, MappingSet), LOCTEXT("AddAxisMappingToGroupToolTip", "Adds Axis Mapping to Group"));
513   Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FAxisMappingsNodeBuilder::RemoveAxisMappingGroupButton_OnClick, MappingSet), LOCTEXT("RemoveAxisMappingGroupToolTip", "Removes Axis Mapping Group"));
516   Операция — AxisMappingGroup.HeaderRow() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SBox ) .WidthOverride(InputSettingsDetails::InputConstants::TextBoxWidth) [ SNew(SEditableTextBox) .Padding(2.0f) .Text(FText::FromName(MappingSet.SharedName)) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FAxisMappingsNodeBuilder::OnAxisMappingNameCommitted, MappingSet)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DeprecationLabel_Checkbox", "Is Deprecated")) ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FAxisMappingsNodeBuilder::GetAxisMappingCheckBoxState, MappingSet.GetAxisMappingName()) .OnCheckStateChanged(this, &FAxisMappingsNodeBuilder::OnDeprecationCheckboxChanged, MappingSet.GetAxisMappingName()) .ToolTipText(LOCTEXT("DeprecateAxisGroup", "If true, then this axis mapping will be considered deprecated.")) ] ]
570   Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingSet.Mappings.Num(); ++MappingIndex)
572     Вызывает AxisMappingGroup.AddPropertyRow(MappingSet.Mappings[MappingIndex]).ShowPropertyButtons(false)
```

<a id="sym-1027669"></a>

## FAxisMappingsNodeBuilder::AddAxisMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 577 · function

```
void FAxisMappingsNodeBuilder::AddAxisMappingButton_OnClick()
```

AST · строки 577–600

```
579 Объявляет — static const FName BaseAxisMappingName(*LOCTEXT("NewAxisMappingName", "NewAxisMapping").ToString());
580 Объявляет — static int32 NewMappingCount = 0;
581 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAxisMapping_Transaction", "Add Axis Mapping"));
583 Объявляет — TArray<UObject*> OuterObjects;
584 Вызывает AxisMappingsPropertyHandle->GetOuterObjects(OuterObjects)
586 Если (OuterObjects.Num() == 1)
588   Объявляет — UInputSettings* InputSettings = CastChecked<UInputSettings>(OuterObjects[0]);
589   Вызывает InputSettings->Modify()
590   Вызывает AxisMappingsPropertyHandle->NotifyPreChange()
592   Объявляет — FName NewAxisMappingName = InputSettings->GetUniqueAxisName(BaseAxisMappingName);
594   Вызывает DelayedGroupExpansionStates.Emplace(NewAxisMappingName, true)
595   Объявляет — FInputAxisKeyMapping NewMapping(NewAxisMappingName);
596   Вызывает InputSettings->AddAxisMapping(NewMapping)
598   Вызывает AxisMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-1027670"></a>

## FAxisMappingsNodeBuilder::ClearAxisMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 602 · function

```
void FAxisMappingsNodeBuilder::ClearAxisMappingButton_OnClick()
```

AST · строки 602–605

```
604 Вызывает AxisMappingsPropertyHandle->AsArray()->EmptyArray()
```

<a id="sym-1027671"></a>

## FAxisMappingsNodeBuilder::OnAxisMappingNameCommitted

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 607 · function

```
void FAxisMappingsNodeBuilder::OnAxisMappingNameCommitted(const FText & InName,ETextCommit::Type CommitInfo,const InputSettingsDetails::FMappingSet MappingSet)
```

AST · строки 607–634

```
609 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameAxisMapping_Transaction", "Rename Axis Mapping"));
611 Объявляет — FName NewName = FName(*InName.ToString());
612 Объявляет — FName CurrentName = NewName;
614 Если (MappingSet.Mappings.Num() > 0)
616   Вызывает MappingSet.Mappings[0]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, AxisName))->GetValue(CurrentName)
619 Если (NewName != CurrentName)
621   Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
623     Вызывает MappingSet.Mappings[Index]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, AxisName))->SetValue(NewName)
626   Если (MappingSet.DetailGroup)
628     Вызывает DelayedGroupExpansionStates.Emplace(NewName, MappingSet.DetailGroup->GetExpansionState())
631     Вызывает MappingSet.DetailGroup->ToggleExpansion(false)
```

<a id="sym-1027672"></a>

## FAxisMappingsNodeBuilder::AddAxisMappingToGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 636 · function

```
void FAxisMappingsNodeBuilder::AddAxisMappingToGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

AST · строки 636–655

```
638 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAxisMappingToGroup_Transaction", "Add Axis Mapping To Group"));
640 Объявляет — TArray<UObject*> OuterObjects;
641 Вызывает AxisMappingsPropertyHandle->GetOuterObjects(OuterObjects)
643 Если (OuterObjects.Num() == 1)
645   Объявляет — UInputSettings* InputSettings = CastChecked<UInputSettings>(OuterObjects[0]);
646   Вызывает InputSettings->Modify()
647   Вызывает AxisMappingsPropertyHandle->NotifyPreChange()
649   Вызывает DelayedGroupExpansionStates.Emplace(MappingSet.SharedName, true)
650   Объявляет — FInputAxisKeyMapping NewMapping(MappingSet.SharedName);
651   Вызывает InputSettings->AddAxisMapping(NewMapping)
653   Вызывает AxisMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-1027673"></a>

## FAxisMappingsNodeBuilder::RemoveAxisMappingGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 657 · function

```
void FAxisMappingsNodeBuilder::RemoveAxisMappingGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

AST · строки 657–677

```
659 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveAxisMappingGroup_Transaction", "Remove Axis Mapping Group"));
662 Вызывает UE::HandleInputDeprecationStatusChanged(GetInputSettings(), ECheckBoxState::Unchecked, MappingSet.GetAxisMappingName())
664 Объявляет — TSharedPtr<IPropertyHandleArray> AxisMappingsArrayHandle = AxisMappingsPropertyHandle->AsArray();
666 Объявляет — TArray<int32> SortedIndices;
667 Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
669   Вызывает SortedIndices.AddUnique(MappingSet.Mappings[Index]->GetIndexInArray())
671 Вызывает SortedIndices.Sort()
673 Цикл — for (int32 Index = SortedIndices.Num() - 1; Index >= 0; --Index)
675   Вызывает AxisMappingsArrayHandle->DeleteItem(SortedIndices[Index])
```

<a id="sym-1027674"></a>

## FAxisMappingsNodeBuilder::OnDeprecationCheckboxChanged

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 679 · function

```
void FAxisMappingsNodeBuilder::OnDeprecationCheckboxChanged(ECheckBoxState NewState,const FName MappingName)
```

AST · строки 679–682

```
681 Вызывает UE::HandleInputDeprecationStatusChanged(GetInputSettings(), NewState, MappingName)
```

<a id="sym-1027675"></a>

## FAxisMappingsNodeBuilder::GetAxisMappingCheckBoxState

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 684 · function

```
ECheckBoxState FAxisMappingsNodeBuilder::GetAxisMappingCheckBoxState(const FName MappingName) const
```

AST · строки 684–687

```
686 Возвращает UE::GetInputDeprecationCheckBoxState(GetInputSettings(), MappingName)
```

<a id="sym-1027676"></a>

## FAxisMappingsNodeBuilder::GetInputSettings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 689 · function

```
UInputSettings * FAxisMappingsNodeBuilder::GetInputSettings() const
```

AST · строки 689–699

```
691 Объявляет — TArray<UObject*> OuterObjects;
692 Вызывает AxisMappingsPropertyHandle->GetOuterObjects(OuterObjects)
694 Если (OuterObjects.Num() == 1)
696   Возвращает CastChecked<UInputSettings>(OuterObjects[0])
698 Возвращает nullptr
```

<a id="sym-1027677"></a>

## FAxisMappingsNodeBuilder::GroupsRequireRebuild

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 701 · function

```
bool FAxisMappingsNodeBuilder::GroupsRequireRebuild() const
```

AST · строки 701–717

```
703 Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupedMappings.Num(); ++GroupIndex)
705   Объявляет — const InputSettingsDetails::FMappingSet& MappingSet = GroupedMappings[GroupIndex];
706   Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingSet.Mappings.Num(); ++MappingIndex)
708     Объявляет — FName AxisName;
709     Вызывает MappingSet.Mappings[MappingIndex]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, AxisName))->GetValue(AxisName)
710     Если (MappingSet.SharedName != AxisName)
712       Возвращает true
716 Возвращает false
```

<a id="sym-1027678"></a>

## FAxisMappingsNodeBuilder::RebuildGroupedMappings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 719 · function

```
void FAxisMappingsNodeBuilder::RebuildGroupedMappings()
```

AST · строки 719–753

```
721 Вызывает GroupedMappings.Empty()
723 Объявляет — TSharedPtr<IPropertyHandleArray> AxisMappingsArrayHandle = AxisMappingsPropertyHandle->AsArray();
725 Объявляет — uint32 NumMappings;
726 Вызывает AxisMappingsArrayHandle->GetNumElements(NumMappings)
727 Цикл — for (uint32 Index = 0; Index < NumMappings; ++Index)
729   Объявляет — TSharedRef<IPropertyHandle> AxisMapping = AxisMappingsArrayHandle->GetElement(Index);
730   Объявляет — FName AxisName;
731   Объявляет — FPropertyAccess::Result Result = AxisMapping->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, AxisName))->GetValue(AxisName);
733   Если (Result == FPropertyAccess::Success)
735     Объявляет — int32 FoundIndex = INDEX_NONE;
736     Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupedMappings.Num(); ++GroupIndex)
738       Если (GroupedMappings[GroupIndex].SharedName == AxisName)
740         Записывает в FoundIndex значение GroupIndex
741         Выходит из ближайшего цикла или switch — break;
744     Если (FoundIndex == INDEX_NONE)
746       Записывает в FoundIndex значение GroupedMappings.Num()
747       Вызывает GroupedMappings.AddZeroed()
748       Записывает в GroupedMappings[FoundIndex].SharedName значение AxisName
750     Вызывает GroupedMappings[FoundIndex].Mappings.Add(AxisMapping)
```

<a id="sym-1027679"></a>

## FAxisMappingsNodeBuilder::HandleDelayedGroupExpansion

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 755 · function

```
void FAxisMappingsNodeBuilder::HandleDelayedGroupExpansion()
```

AST · строки 755–772

```
757 Если (DelayedGroupExpansionStates.Num() > 0)
759   Перебор — for (auto GroupState : DelayedGroupExpansionStates)
761     Перебор — for (auto& MappingSet : GroupedMappings)
763       Если (MappingSet.SharedName == GroupState.Key)
765         Вызывает MappingSet.DetailGroup->ToggleExpansion(GroupState.Value)
766         Выходит из ближайшего цикла или switch — break;
770   Вызывает DelayedGroupExpansionStates.Empty()
```

<a id="sym-1027680"></a>

## FInputSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 778 · function

```
TSharedRef<IDetailCustomization> FInputSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FInputSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает MakeShareable(new FInputSettingsDetails)
```

<a id="sym-1027681"></a>

## FInputSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 783 · function

```
void FInputSettingsDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 783–862

```
785 Объявляет — static const FName BindingsCategory = TEXT("Bindings");
786 Объявляет — static const FName ActionMappings = UInputSettings::GetActionMappingsPropertyName();
787 Объявляет — static const FName AxisMappings = UInputSettings::GetAxisMappingsPropertyName();
789 Объявляет — IDetailCategoryBuilder& MappingsDetailCategoryBuilder = DetailBuilder.EditCategory(BindingsCategory);
793 Объявляет — static const FName ForegroundColorStyle("Colors.Foreground");
794 Объявляет — static const FName WarningColorStyle("Colors.AccentYellow");
795 Объявляет — static const FSlateBrush* WarningBrush = FAppStyle::Get().GetBrush("Icons.AlertCircle");
797 Операция — MappingsDetailCategoryBuilder.AddCustomRow(LOCTEXT("Mappings_Title", "Action Axis Mappings")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 10.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f) .VAlign(VAlign_Bottom) [ SNew(SImage) .Image(WarningBrush) .Visibility(this, &FInputSettingsDetails::GetLegacyWarningVisibility) .ColorAndOpacity(FAppStyle::Get().GetSlateColor(ForegroundColorStyle)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .AutoWrapText(true) .Visibility(this, &FInputSettingsDetails::GetLegacyWarningVisibility) .Text(LOCTEXT("Mappings_DeprecationWarning", "Axis and Action mappings are now deprecated, please use Enhanced Input Actions and Input Mapping Contexts instead.")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor(WarningColorStyle)) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .AutoWrapText(true) .Text(LOCTEXT("Mappings_Description", "Action and Axis Mappings provide a mechanism to conveniently map keys and axes to input behaviors by inserting a layer of indirection between the input behavior and the keys that invoke it. Action Mappings are for key presses and releases, while Axis Mappings allow for inputs that have a continuous range.")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ IDocumentation::Get()->CreateAnchor(FString("Gameplay/Input")) ] ]
850 Объявляет — const TSharedPtr<IPropertyHandle> ActionMappingsPropertyHandle = DetailBuilder.GetProperty(ActionMappings, UInputSettings::StaticClass());
851 Вызывает ActionMappingsPropertyHandle->MarkHiddenByCustomization()
853 Объявляет — const TSharedRef<FActionMappingsNodeBuilder> ActionMappingsBuilder = MakeShareable( new FActionMappingsNodeBuilder( &DetailBuilder, ActionMappingsPropertyHandle ) );
854 Вызывает MappingsDetailCategoryBuilder.AddCustomBuilder(ActionMappingsBuilder)
857 Объявляет — const TSharedPtr<IPropertyHandle> AxisMappingsPropertyHandle = DetailBuilder.GetProperty(AxisMappings, UInputSettings::StaticClass());
858 Вызывает AxisMappingsPropertyHandle->MarkHiddenByCustomization()
860 Объявляет — const TSharedRef<FAxisMappingsNodeBuilder> AxisMappingsBuilder = MakeShareable( new FAxisMappingsNodeBuilder( &DetailBuilder, AxisMappingsPropertyHandle ) );
861 Вызывает MappingsDetailCategoryBuilder.AddCustomBuilder(AxisMappingsBuilder)
```

<a id="sym-1027682"></a>

## FInputSettingsDetails::GetLegacyWarningVisibility

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.cpp, строка 864 · function

```
EVisibility FInputSettingsDetails::GetLegacyWarningVisibility() const
```

AST · строки 864–867

```
866 Возвращает FModuleManager::Get().IsModuleLoaded("EnhancedInput") ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1027683"></a>

## InputSettingsDetails::FMappingSet::GetActionMappingName

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 39 · prototype

```
FName InputSettingsDetails::FMappingSet::GetActionMappingName() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027648)

<a id="sym-1027684"></a>

## InputSettingsDetails::FMappingSet::GetAxisMappingName

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 40 · prototype

```
FName InputSettingsDetails::FMappingSet::GetAxisMappingName() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027649)

<a id="sym-1027685"></a>

## FActionMappingsNodeBuilder::FActionMappingsNodeBuilder

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 47 · prototype

```
FActionMappingsNodeBuilder::FActionMappingsNodeBuilder(IDetailLayoutBuilder * InDetailLayoutBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027650)

<a id="sym-1027686"></a>

## FActionMappingsNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 50 · function

```
void FActionMappingsNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1027687"></a>

## FActionMappingsNodeBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 51 · function

```
bool FActionMappingsNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1027688"></a>

## FActionMappingsNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 52 · prototype

```
void FActionMappingsNodeBuilder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027651)

<a id="sym-1027689"></a>

## FActionMappingsNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 53 · prototype

```
void FActionMappingsNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027652)

<a id="sym-1027690"></a>

## FActionMappingsNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 54 · prototype

```
void FActionMappingsNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027653)

<a id="sym-1027691"></a>

## FActionMappingsNodeBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 55 · function

```
bool FActionMappingsNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1027692"></a>

## FActionMappingsNodeBuilder::GetName

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 56 · function

```
FName FActionMappingsNodeBuilder::GetName() const
```

AST · строки 56–56

```
56 Возвращает FName(TEXT("ActionMappings"))
```

<a id="sym-1027693"></a>

## FActionMappingsNodeBuilder::AddActionMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 59 · prototype

```
void FActionMappingsNodeBuilder::AddActionMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027654)

<a id="sym-1027694"></a>

## FActionMappingsNodeBuilder::ClearActionMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 60 · prototype

```
void FActionMappingsNodeBuilder::ClearActionMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027655)

<a id="sym-1027695"></a>

## FActionMappingsNodeBuilder::OnActionMappingNameCommitted

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 61 · prototype

```
void FActionMappingsNodeBuilder::OnActionMappingNameCommitted(const FText & InName,ETextCommit::Type CommitInfo,const InputSettingsDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027656)

<a id="sym-1027696"></a>

## FActionMappingsNodeBuilder::AddActionMappingToGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 62 · prototype

```
void FActionMappingsNodeBuilder::AddActionMappingToGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027657)

<a id="sym-1027697"></a>

## FActionMappingsNodeBuilder::RemoveActionMappingGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 63 · prototype

```
void FActionMappingsNodeBuilder::RemoveActionMappingGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027658)

<a id="sym-1027698"></a>

## FActionMappingsNodeBuilder::OnDeprecationCheckboxChanged

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 65 · prototype

```
void FActionMappingsNodeBuilder::OnDeprecationCheckboxChanged(ECheckBoxState NewState,const FName MappingName)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027659)

<a id="sym-1027699"></a>

## FActionMappingsNodeBuilder::GetActionMappingCheckBoxState

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 66 · prototype

```
ECheckBoxState FActionMappingsNodeBuilder::GetActionMappingCheckBoxState(const FName MappingName) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027660)

<a id="sym-1027700"></a>

## FActionMappingsNodeBuilder::GetInputSettings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 67 · prototype

```
class:UInputSettings * FActionMappingsNodeBuilder::GetInputSettings() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027661)

<a id="sym-1027701"></a>

## FActionMappingsNodeBuilder::GroupsRequireRebuild

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 70 · prototype

```
bool FActionMappingsNodeBuilder::GroupsRequireRebuild() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027662)

<a id="sym-1027702"></a>

## FActionMappingsNodeBuilder::RebuildGroupedMappings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 71 · prototype

```
void FActionMappingsNodeBuilder::RebuildGroupedMappings()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027663)

<a id="sym-1027703"></a>

## FActionMappingsNodeBuilder::RebuildChildren

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 72 · function

```
void FActionMappingsNodeBuilder::RebuildChildren()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1027704"></a>

## FActionMappingsNodeBuilder::HandleDelayedGroupExpansion

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 77 · prototype

```
void FActionMappingsNodeBuilder::HandleDelayedGroupExpansion()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027664)

Комментарий исходника

```
Makes sure that groups have their expansion set after any rebuilding
```

<a id="sym-1027705"></a>

## FAxisMappingsNodeBuilder::FAxisMappingsNodeBuilder

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 97 · prototype

```
FAxisMappingsNodeBuilder::FAxisMappingsNodeBuilder(IDetailLayoutBuilder * InDetailLayoutBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027665)

<a id="sym-1027706"></a>

## FAxisMappingsNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 100 · function

```
void FAxisMappingsNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1027707"></a>

## FAxisMappingsNodeBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 101 · function

```
bool FAxisMappingsNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-1027708"></a>

## FAxisMappingsNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 102 · prototype

```
void FAxisMappingsNodeBuilder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027666)

<a id="sym-1027709"></a>

## FAxisMappingsNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 103 · prototype

```
void FAxisMappingsNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027667)

<a id="sym-1027710"></a>

## FAxisMappingsNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 104 · prototype

```
void FAxisMappingsNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027668)

<a id="sym-1027711"></a>

## FAxisMappingsNodeBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 105 · function

```
bool FAxisMappingsNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-1027712"></a>

## FAxisMappingsNodeBuilder::GetName

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 106 · function

```
FName FAxisMappingsNodeBuilder::GetName() const
```

AST · строки 106–106

```
106 Возвращает FName(TEXT("AxisMappings"))
```

<a id="sym-1027713"></a>

## FAxisMappingsNodeBuilder::AddAxisMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 109 · prototype

```
void FAxisMappingsNodeBuilder::AddAxisMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027669)

<a id="sym-1027714"></a>

## FAxisMappingsNodeBuilder::ClearAxisMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 110 · prototype

```
void FAxisMappingsNodeBuilder::ClearAxisMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027670)

<a id="sym-1027715"></a>

## FAxisMappingsNodeBuilder::OnAxisMappingNameCommitted

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 111 · prototype

```
void FAxisMappingsNodeBuilder::OnAxisMappingNameCommitted(const FText & InName,ETextCommit::Type CommitInfo,const InputSettingsDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027671)

<a id="sym-1027716"></a>

## FAxisMappingsNodeBuilder::AddAxisMappingToGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 112 · prototype

```
void FAxisMappingsNodeBuilder::AddAxisMappingToGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027672)

<a id="sym-1027717"></a>

## FAxisMappingsNodeBuilder::RemoveAxisMappingGroupButton_OnClick

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 113 · prototype

```
void FAxisMappingsNodeBuilder::RemoveAxisMappingGroupButton_OnClick(const InputSettingsDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027673)

<a id="sym-1027718"></a>

## FAxisMappingsNodeBuilder::OnDeprecationCheckboxChanged

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 115 · prototype

```
void FAxisMappingsNodeBuilder::OnDeprecationCheckboxChanged(ECheckBoxState NewState,const FName MappingName)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027674)

<a id="sym-1027719"></a>

## FAxisMappingsNodeBuilder::GetAxisMappingCheckBoxState

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 116 · prototype

```
ECheckBoxState FAxisMappingsNodeBuilder::GetAxisMappingCheckBoxState(const FName MappingName) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027675)

<a id="sym-1027720"></a>

## FAxisMappingsNodeBuilder::GetInputSettings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 117 · prototype

```
class:UInputSettings * FAxisMappingsNodeBuilder::GetInputSettings() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027676)

<a id="sym-1027721"></a>

## FAxisMappingsNodeBuilder::GroupsRequireRebuild

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 119 · prototype

```
bool FAxisMappingsNodeBuilder::GroupsRequireRebuild() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027677)

<a id="sym-1027722"></a>

## FAxisMappingsNodeBuilder::RebuildGroupedMappings

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 120 · prototype

```
void FAxisMappingsNodeBuilder::RebuildGroupedMappings()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027678)

<a id="sym-1027723"></a>

## FAxisMappingsNodeBuilder::RebuildChildren

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 121 · function

```
void FAxisMappingsNodeBuilder::RebuildChildren()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1027724"></a>

## FAxisMappingsNodeBuilder::HandleDelayedGroupExpansion

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 126 · prototype

```
void FAxisMappingsNodeBuilder::HandleDelayedGroupExpansion()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027679)

Комментарий исходника

```
Makes sure that groups have their expansion set after any rebuilding
```

<a id="sym-1027725"></a>

## FInputSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 147 · prototype

```
TSharedRef<IDetailCustomization> FInputSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027680)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027726"></a>

## FInputSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 150 · prototype

```
void FInputSettingsDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027681)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-1027727"></a>

## FInputSettingsDetails::GetLegacyWarningVisibility

Source/Editor/DetailCustomizations/Private/InputSettingsDetails.h, строка 158 · prototype

```
EVisibility FInputSettingsDetails::GetLegacyWarningVisibility() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027682)

Комментарий исходника

```
If true, then we should display some warning text about the Axis/Action mappings being legacy
in favor of Enhanced Input
```

<a id="sym-1027728"></a>

## FInputAxisConfigCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FInputAxisConfigCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FInputAxisConfigCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable( new FInputAxisConfigCustomization )
```

<a id="sym-1027729"></a>

## FInputAxisConfigCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 40 · function

```
void FInputAxisConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 40–49

```
42 Объявляет — FString AxisKeyName;
43 Вызывает InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisConfigEntry, AxisKeyName))->GetValue(AxisKeyName)
45 Операция — HeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget(FText::FromString(AxisKeyName)) ]
```

<a id="sym-1027730"></a>

## FInputAxisConfigCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 51 · function

```
void FInputAxisConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 51–62

```
53 Объявляет — TSharedPtr<IPropertyHandle> AxisProperties = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisConfigEntry, AxisProperties));
55 Объявляет — uint32 NumChildren;
56 Вызывает AxisProperties->GetNumChildren( NumChildren )
58 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
60   Вызывает StructBuilder.AddProperty( AxisProperties->GetChildHandle(ChildIndex).ToSharedRef() )
```

<a id="sym-1027731"></a>

## FInputActionMappingCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 68 · function

```
TSharedRef<IPropertyTypeCustomization> FInputActionMappingCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FInputActionMappingCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает MakeShareable( new FInputActionMappingCustomization )
```

<a id="sym-1027732"></a>

## FInputActionMappingCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 73 · function

```
void FInputActionMappingCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Выполняет присваивание ActionMappingHandle из InStructPropertyHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в ActionMappingHandle значение InStructPropertyHandle
```

<a id="sym-1027733"></a>

## FInputActionMappingCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 78 · function

```
void FInputActionMappingCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 78–177

```
80 Объявляет — TSharedPtr<IPropertyHandle> KeyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, Key));
81 Объявляет — TSharedPtr<IPropertyHandle> ShiftHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, bShift));
82 Объявляет — TSharedPtr<IPropertyHandle> CtrlHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, bCtrl));
83 Объявляет — TSharedPtr<IPropertyHandle> AltHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, bAlt));
84 Объявляет — TSharedPtr<IPropertyHandle> CmdHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputActionKeyMapping, bCmd));
86 Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = InStructPropertyHandle->GetParentHandle()->AsArray();
88 Объявляет — TSharedRef<SWidget> RemoveButton = (ParentArrayHandle.IsValid() ? PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FInputActionMappingCustomization::RemoveActionMappingButton_OnClick), LOCTEXT("RemoveActionMappingToolTip", "Removes Action Mapping")) : SNullWidget::NullWidget);
91 Операция — StructBuilder.AddCustomRow( LOCTEXT("KeySearchStr", "Key") ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .AutoWidth() [ SNew( SBox ) .WidthOverride(InputSettingsDetails::InputConstants::TextBoxWidth) [ StructBuilder.GenerateStructValueWidget( KeyHandle.ToSharedRef() ) ] ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ShiftHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ShiftHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CtrlHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CtrlHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AltHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AltHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CmdHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CmdHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] ]
```

<a id="sym-1027734"></a>

## FInputActionMappingCustomization::RemoveActionMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 179 · function

```
void FInputActionMappingCustomization::RemoveActionMappingButton_OnClick()
```

AST · строки 179–188

```
181 Если ( ActionMappingHandle->IsValidHandle() )
183   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = ActionMappingHandle->GetParentHandle();
184   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
186   Вызывает ParentArrayHandle->DeleteItem( ActionMappingHandle->GetIndexInArray() )
```

<a id="sym-1027735"></a>

## FInputAxisMappingCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 194 · function

```
TSharedRef<IPropertyTypeCustomization> FInputAxisMappingCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FInputAxisMappingCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает MakeShareable( new FInputAxisMappingCustomization )
```

<a id="sym-1027736"></a>

## FInputAxisMappingCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 199 · function

```
void FInputAxisMappingCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Выполняет присваивание AxisMappingHandle из InStructPropertyHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в AxisMappingHandle значение InStructPropertyHandle
```

<a id="sym-1027737"></a>

## FInputAxisMappingCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 204 · function

```
void FInputAxisMappingCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 204–256

```
206 Объявляет — TSharedPtr<IPropertyHandle> KeyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, Key));
207 Объявляет — TSharedPtr<IPropertyHandle> ScaleHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputAxisKeyMapping, Scale));
209 Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = InStructPropertyHandle->GetParentHandle()->AsArray();
211 Объявляет — TSharedRef<SWidget> RemoveButton = (ParentArrayHandle.IsValid() ? PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FInputAxisMappingCustomization::RemoveAxisMappingButton_OnClick), LOCTEXT("RemoveAxisMappingToolTip", "Removes Axis Mapping")) : SNullWidget::NullWidget);
214 Операция — StructBuilder.AddCustomRow( LOCTEXT("KeySearchStr", "Key") ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .AutoWidth() [ SNew( SBox ) .WidthOverride(InputSettingsDetails::InputConstants::TextBoxWidth) [ StructBuilder.GenerateStructValueWidget( KeyHandle.ToSharedRef() ) ] ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ScaleHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(InputSettingsDetails::InputConstants::ScaleBoxWidth) [ ScaleHandle->CreatePropertyValueWidget() ] ] +SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] ]
```

<a id="sym-1027738"></a>

## FInputAxisMappingCustomization::RemoveAxisMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputStructCustomization.cpp, строка 258 · function

```
void FInputAxisMappingCustomization::RemoveAxisMappingButton_OnClick()
```

AST · строки 258–267

```
260 Если ( AxisMappingHandle->IsValidHandle() )
262   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = AxisMappingHandle->GetParentHandle();
263   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
265   Вызывает ParentArrayHandle->DeleteItem( AxisMappingHandle->GetIndexInArray() )
```

<a id="sym-1027739"></a>

## FInputAxisConfigCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FInputAxisConfigCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027728)

<a id="sym-1027740"></a>

## FInputAxisConfigCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 17 · prototype

```
void FInputAxisConfigCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027729)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027741"></a>

## FInputAxisConfigCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 18 · prototype

```
void FInputAxisConfigCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027730)

<a id="sym-1027742"></a>

## FInputActionMappingCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 27 · prototype

```
TSharedRef<IPropertyTypeCustomization> FInputActionMappingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027731)

<a id="sym-1027743"></a>

## FInputActionMappingCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 30 · prototype

```
void FInputActionMappingCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027732)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027744"></a>

## FInputActionMappingCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 31 · prototype

```
void FInputActionMappingCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027733)

<a id="sym-1027745"></a>

## FInputActionMappingCustomization::RemoveActionMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 34 · prototype

```
void FInputActionMappingCustomization::RemoveActionMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027734)

<a id="sym-1027746"></a>

## FInputAxisMappingCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 46 · prototype

```
TSharedRef<IPropertyTypeCustomization> FInputAxisMappingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027735)

<a id="sym-1027747"></a>

## FInputAxisMappingCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 49 · prototype

```
void FInputAxisMappingCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027736)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027748"></a>

## FInputAxisMappingCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 50 · prototype

```
void FInputAxisMappingCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027737)

<a id="sym-1027749"></a>

## FInputAxisMappingCustomization::RemoveAxisMappingButton_OnClick

Source/Editor/DetailCustomizations/Private/InputStructCustomization.h, строка 53 · prototype

```
void FInputAxisMappingCustomization::RemoveAxisMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027738)

<a id="sym-1027750"></a>

## FInstancedStaticMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.cpp, строка 41 · function

```
TSharedRef<IDetailCustomization> FInstancedStaticMeshComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FInstancedStaticMeshComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает MakeShareable(new FInstancedStaticMeshComponentDetails)
```

<a id="sym-1027751"></a>

## FInstancedStaticMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.cpp, строка 46 · function

```
void FInstancedStaticMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 46–128

```
48 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
49 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
51 Объявляет — TSharedPtr<IPropertyHandle> PerInstanceSMDataProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMData));
52 Объявляет — TSharedPtr<IPropertyHandle> PerInstanceSMCustomDataProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMCustomData));
56 Если (ObjectsBeingCustomized.Num() != 1)
58   Вызывает PerInstanceSMDataProperty->MarkHiddenByCustomization()
59   Вызывает PerInstanceSMCustomDataProperty->MarkHiddenByCustomization()
61 Иначе
63   Записывает в ComponentBeingCustomized значение Cast<UInstancedStaticMeshComponent>(ObjectsBeingCustomized[0])
64   Если (ensure(ComponentBeingCustomized.IsValid()))
66     Объявляет — const FName InstancesCategoryName("Instances");
67     Объявляет — IDetailCategoryBuilder& InstancesCategory = DetailBuilder.EditCategory(InstancesCategoryName);
69     Записывает в NumInstances значение ComponentBeingCustomized->PerInstanceSMData.Num()
70     Записывает в bForceShowAllInstances значение ComponentBeingCustomized->bForceShowAllInstancesDetails
72     Объявляет — int32 MaxNumInstances = CVarMaxNumInstancesDetails.GetValueOnGameThread();
73     Объявляет — bool bTooManyInstances = (MaxNumInstances >= 0) && (NumInstances > MaxNumInstances);
75     Если (bTooManyInstances && !bForceShowAllInstances)
77       Вызывает PerInstanceSMDataProperty->MarkHiddenByCustomization()
78       Вызывает PerInstanceSMCustomDataProperty->MarkHiddenByCustomization()
82     Если (bTooManyInstances)
84       Объявляет — const FText ShowHideAllInstancesText = LOCTEXT("ShowHideAllInstancesText", "Show/Hide All Instances");
85       Объявляет — const FText SlatePerformanceWarningText = LOCTEXT("SlatePerformanceWarningText", "Slate Performance Warning");
86       Объявляет — const FText TooltipText = LOCTEXT("ShowHideAllInstancesTooltip", "Displays per-instance data in the details. Can be very slow when there are lots of instances.");
87       Объявляет — FDetailWidgetRow& CustomRow = InstancesCategory.AddCustomRow(ShowHideAllInstancesText) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(TooltipText) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) .Text(SlatePerformanceWarningText) .ToolTipText(TooltipText) ] ] .ValueContent() .MaxDesiredWidth(120.f) [ SNew(SButton) .OnClicked(this, &FInstancedStaticMeshComponentDetails::OnShowHideAllInstancesClicked) .ToolTipText(TooltipText) .IsEnabled(this, &FInstancedStaticMeshComponentDetails::IsShowHideAllInstancesEnabled) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) .Text(this, &FInstancedStaticMeshComponentDetails::GetShowHideAllInstancesText) ] ];
```

<a id="sym-1027752"></a>

## FInstancedStaticMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.cpp, строка 130 · function

```
void FInstancedStaticMeshComponentDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 130–134

```
132 Записывает в CachedDetailBuilder значение DetailBuilder
133 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-1027753"></a>

## FInstancedStaticMeshComponentDetails::OnShowHideAllInstancesClicked

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.cpp, строка 136 · function

```
FReply FInstancedStaticMeshComponentDetails::OnShowHideAllInstancesClicked()
```

AST · строки 136–152

```
138 Записывает в bForceShowAllInstances значение !bForceShowAllInstances
141 Если (ComponentBeingCustomized.IsValid())
143   Записывает в ComponentBeingCustomized->bForceShowAllInstancesDetails значение bForceShowAllInstances
147 Если (IDetailLayoutBuilder* DetailBuilder = CachedDetailBuilder.Pin().Get())
149   Вызывает DetailBuilder->ForceRefreshDetails()
151 Возвращает FReply::Handled()
```

<a id="sym-1027754"></a>

## FInstancedStaticMeshComponentDetails::IsShowHideAllInstancesEnabled

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.cpp, строка 154 · function

```
bool FInstancedStaticMeshComponentDetails::IsShowHideAllInstancesEnabled() const
```

AST · строки 154–157

```
156 Возвращает (NumInstances > 0)
```

<a id="sym-1027755"></a>

## FInstancedStaticMeshComponentDetails::GetShowHideAllInstancesText

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.cpp, строка 159 · function

```
FText FInstancedStaticMeshComponentDetails::GetShowHideAllInstancesText() const
```

AST · строки 159–164

```
161 Возвращает bForceShowAllInstances ? FText::Format(LOCTEXT("HideAllInstances", "Hide All {0} Instances"), NumInstances) : FText::Format(LOCTEXT("ShowAllInstances", "Show All {0} Instances"), NumInstances)
```

<a id="sym-1027756"></a>

## FInstancedStaticMeshComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FInstancedStaticMeshComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027750)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027757"></a>

## FInstancedStaticMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.h, строка 23 · prototype

```
void FInstancedStaticMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027751)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027758"></a>

## FInstancedStaticMeshComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.h, строка 24 · prototype

```
void FInstancedStaticMeshComponentDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027752)

<a id="sym-1027759"></a>

## FInstancedStaticMeshComponentDetails::OnShowHideAllInstancesClicked

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.h, строка 27 · prototype

```
FReply FInstancedStaticMeshComponentDetails::OnShowHideAllInstancesClicked()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027753)

<a id="sym-1027760"></a>

## FInstancedStaticMeshComponentDetails::IsShowHideAllInstancesEnabled

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.h, строка 28 · prototype

```
bool FInstancedStaticMeshComponentDetails::IsShowHideAllInstancesEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027754)

<a id="sym-1027761"></a>

## FInstancedStaticMeshComponentDetails::GetShowHideAllInstancesText

Source/Editor/DetailCustomizations/Private/InstancedStaticMeshComponentDetails.h, строка 29 · prototype

```
FText FInstancedStaticMeshComponentDetails::GetShowHideAllInstancesText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027755)

<a id="sym-1027762"></a>

## IntervalMetadata::FGetHelper::GetMetaData

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 44 · function

```
float IntervalMetadata::FGetHelper::GetMetaData(const FProperty * Property,const TCHAR * Key)
```

Возвращает результат Property->GetFloatMetaData с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Property->GetFloatMetaData(Key)
```

<a id="sym-1027763"></a>

## IntervalMetadata::FGetHelper::GetMetaData

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 53 · function

```
int32 IntervalMetadata::FGetHelper::GetMetaData(const FProperty * Property,const TCHAR * Key)
```

Возвращает результат Property->GetIntMetaData с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Property->GetIntMetaData(Key)
```

<a id="sym-1027764"></a>

## FIntervalStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 65 · function

```
TSharedRef<IPropertyTypeCustomization> FIntervalStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FIntervalStructCustomization<NumericType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает MakeShareable(new FIntervalStructCustomization<NumericType>)
```

<a id="sym-1027765"></a>

## FIntervalStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 75 · function

```
void FIntervalStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 75–183

```
78 Записывает в MinValueHandle значение StructPropertyHandle->GetChildHandle(TEXT("Min"))
79 Записывает в MaxValueHandle значение StructPropertyHandle->GetChildHandle(TEXT("Max"))
80 Вызывает check(MinValueHandle.IsValid())
81 Вызывает check(MaxValueHandle.IsValid())
84 Объявляет — auto Property = StructPropertyHandle->GetProperty();
85 Вызывает check(Property != nullptr)
87 Объявляет — const FString& MetaUIMinString = Property->GetMetaData(TEXT("UIMin"));
88 Объявляет — const FString& MetaUIMaxString = Property->GetMetaData(TEXT("UIMax"));
89 Объявляет — const FString& MetaClampMinString = Property->GetMetaData(TEXT("ClampMin"));
90 Объявляет — const FString& MetaClampMaxString = Property->GetMetaData(TEXT("ClampMax"));
91 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : MetaClampMinString;
92 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : MetaClampMaxString;
94 Объявляет — NumericType ClampMin = std::numeric_limits<NumericType>::lowest();
95 Объявляет — NumericType ClampMax = std::numeric_limits<NumericType>::max();
96 Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *MetaClampMinString)
97 Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *MetaClampMaxString)
99 Объявляет — NumericType UIMin = std::numeric_limits<NumericType>::lowest();
100 Объявляет — NumericType UIMax = std::numeric_limits<NumericType>::max();
101 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *UIMinString)
102 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *UIMaxString)
104 Объявляет — const NumericType ActualUIMin = FMath::Max(UIMin, ClampMin);
105 Объявляет — const NumericType ActualUIMax = FMath::Min(UIMax, ClampMax);
107 Записывает в MinAllowedValue значение MetaClampMinString.Len() ? ClampMin : TOptional<NumericType>()
108 Записывает в MaxAllowedValue значение MetaClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
109 Записывает в MinAllowedSliderValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
110 Записывает в MaxAllowedSliderValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
112 Записывает в bAllowInvertedInterval значение Property->HasMetaData(TEXT("AllowInvertedInterval"))
113 Записывает в bClampToMinMaxLimits значение Property->HasMetaData(TEXT("ClampToMinMaxLimits"))
116 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(251.0f) .MaxDesiredWidth(251.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MinLabel", "Min")) ] +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<NumericType>) .Value(this, &FIntervalStructCustomization<NumericType>::OnGetValue, EIntervalField::Min) .MinValue(MinAllowedValue) .MinSliderValue(MinAllowedSliderValue) .MaxValue(this, &FIntervalStructCustomization<NumericType>::OnGetMaxValue) .MaxSliderValue(this, &FIntervalStructCustomization<NumericType>::OnGetMaxSliderValue) .OnValueCommitted(this, &FIntervalStructCustomization<NumericType>::OnValueCommitted, EIntervalField::Min) .OnValueChanged(this, &FIntervalStructCustomization<NumericType>::OnValueChanged, EIntervalField::Min) .OnBeginSliderMovement(this, &FIntervalStructCustomization<NumericType>::OnBeginSliderMovement) .OnEndSliderMovement(this, &FIntervalStructCustomization<NumericType>::OnEndSliderMovement) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) .IsEnabled(this, &FIntervalStructCustomization::IsPropertyEnabled, EIntervalField::Min) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxLabel", "Max")) ] +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<NumericType>) .Value(this, &FIntervalStructCustomization<NumericType>::OnGetValue, EIntervalField::Max) .MinValue(this, &FIntervalStructCustomization<NumericType>::OnGetMinValue) .MinSliderValue(this, &FIntervalStructCustomization<NumericType>::OnGetMinSliderValue) .MaxValue(MaxAllowedValue) .MaxSliderValue(MaxAllowedSliderValue) .OnValueCommitted(this, &FIntervalStructCustomization<NumericType>::OnValueCommitted, EIntervalField::Max) .OnValueChanged(this, &FIntervalStructCustomization<NumericType>::OnValueChanged, EIntervalField::Max) .OnBeginSliderMovement(this, &FIntervalStructCustomization<NumericType>::OnBeginSliderMovement) .OnEndSliderMovement(this, &FIntervalStructCustomization<NumericType>::OnEndSliderMovement) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) .IsEnabled(this, &FIntervalStructCustomization::IsPropertyEnabled, EIntervalField::Max) ] ]
```

<a id="sym-1027766"></a>

## FIntervalStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 186 · function

```
void FIntervalStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 186–189

```
187 Пустое тело функции.
```

<a id="sym-1027767"></a>

## GetValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 196 · function

```
TOptional<NumericType> GetValue(IPropertyHandle * Handle)
```

AST · строки 196–205

```
198 Объявляет — NumericType Value;
199 Если (Handle->GetValue(Value) == FPropertyAccess::Success)
201   Возвращает TOptional<NumericType>(Value)
204 Возвращает TOptional<NumericType>()
```

<a id="sym-1027768"></a>

## FIntervalStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 208 · function

```
TOptional<NumericType> FIntervalStructCustomization::OnGetValue(EIntervalField Field) const
```

AST · строки 208–211

```
210 Возвращает GetValue<NumericType>((Field == EIntervalField::Min) ? MinValueHandle.Get() : MaxValueHandle.Get())
```

<a id="sym-1027769"></a>

## FIntervalStructCustomization::OnGetMinValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 214 · function

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMinValue() const
```

AST · строки 214–222

```
216 Если (bClampToMinMaxLimits)
218   Возвращает GetValue<NumericType>(MinValueHandle.Get())
221 Возвращает MinAllowedValue
```

<a id="sym-1027770"></a>

## FIntervalStructCustomization::OnGetMinSliderValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 225 · function

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMinSliderValue() const
```

AST · строки 225–233

```
227 Если (bClampToMinMaxLimits)
229   Возвращает GetValue<NumericType>(MinValueHandle.Get())
232 Возвращает MinAllowedSliderValue
```

<a id="sym-1027771"></a>

## FIntervalStructCustomization::OnGetMaxValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 236 · function

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMaxValue() const
```

AST · строки 236–244

```
238 Если (bClampToMinMaxLimits)
240   Возвращает GetValue<NumericType>(MaxValueHandle.Get())
243 Возвращает MaxAllowedValue
```

<a id="sym-1027772"></a>

## FIntervalStructCustomization::OnGetMaxSliderValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 247 · function

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMaxSliderValue() const
```

AST · строки 247–255

```
249 Если (bClampToMinMaxLimits)
251   Возвращает GetValue<NumericType>(MaxValueHandle.Get())
254 Возвращает MaxAllowedSliderValue
```

<a id="sym-1027773"></a>

## FIntervalStructCustomization::SetValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 258 · function

```
void FIntervalStructCustomization::SetValue(NumericType NewValue,EIntervalField Field,EPropertyValueSetFlags::Type Flags)
```

AST · строки 258–317

```
260 Объявляет — IPropertyHandle* Handle = (Field == EIntervalField::Min) ? MinValueHandle.Get() : MaxValueHandle.Get();
261 Объявляет — IPropertyHandle* OtherHandle = (Field == EIntervalField::Min) ? MaxValueHandle.Get() : MinValueHandle.Get();
266 Если (Handle->GetNumOuterObjects() == 0)
268   Объявляет — TArray<TSharedPtr<FStructOnScope>> OuterStructs;
269   Вызывает Handle->GetOuterStructs(OuterStructs)
271   Если (OuterStructs.Num() == 0)
273     Завершает вызов без значения
277 Объявляет — const TOptional<NumericType> OtherValue = GetValue<NumericType>(OtherHandle);
278 Объявляет — const bool bOutOfRange = OtherValue.IsSet() && ((Field == EIntervalField::Min && NewValue > OtherValue.GetValue()) || (Field == EIntervalField::Max && NewValue < OtherValue.GetValue()));
283 Если (!bOutOfRange || bAllowInvertedInterval)
285   Если (Flags == EPropertyValueSetFlags::InteractiveChange)
287     Вызывает ensure(Handle->SetValue(NewValue, Flags) == FPropertyAccess::Success)
289     Если (OtherValue.IsSet())
291       Вызывает ensure(OtherHandle->SetValue(OtherValue.GetValue(), Flags) == FPropertyAccess::Success)
294   Иначе
296     Если (OtherValue.IsSet())
298       Вызывает ensure(OtherHandle->SetValue(OtherValue.GetValue(), Flags) == FPropertyAccess::Success)
301     Вызывает ensure(Handle->SetValue(NewValue, Flags) == FPropertyAccess::Success)
304 Иначе
304   Если (!bClampToMinMaxLimits)
306     Если (Flags == EPropertyValueSetFlags::InteractiveChange)
308       Вызывает ensure(Handle->SetValue(NewValue, Flags) == FPropertyAccess::Success)
309       Вызывает ensure(OtherHandle->SetValue(NewValue, Flags) == FPropertyAccess::Success)
311     Иначе
313       Вызывает ensure(OtherHandle->SetValue(NewValue, Flags) == FPropertyAccess::Success)
314       Вызывает ensure(Handle->SetValue(NewValue, Flags) == FPropertyAccess::Success)
```

<a id="sym-1027774"></a>

## FIntervalStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 320 · function

```
void FIntervalStructCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,EIntervalField Field)
```

AST · строки 320–326

```
322 Если (!bIsUsingSlider || (bIsUsingSlider && ShouldAllowSpin()))
324   Вызывает SetValue(NewValue, Field)
```

<a id="sym-1027775"></a>

## FIntervalStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 329 · function

```
void FIntervalStructCustomization::OnValueChanged(NumericType NewValue,EIntervalField Field)
```

AST · строки 329–335

```
331 Если (bIsUsingSlider && ShouldAllowSpin())
333   Вызывает SetValue(NewValue, Field, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1027776"></a>

## FIntervalStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 339 · function

```
void FIntervalStructCustomization::OnBeginSliderMovement()
```

AST · строки 339–347

```
341 Записывает в bIsUsingSlider значение true
343 Если (ShouldAllowSpin())
345   Вызывает GEditor->BeginTransaction(LOCTEXT("SetIntervalProperty", "Set Interval Property"))
```

<a id="sym-1027777"></a>

## FIntervalStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 351 · function

```
void FIntervalStructCustomization::OnEndSliderMovement(NumericType)
```

AST · строки 351–359

```
353 Записывает в bIsUsingSlider значение false
355 Если (ShouldAllowSpin())
357   Вызывает GEditor->EndTransaction()
```

<a id="sym-1027778"></a>

## FIntervalStructCustomization::ShouldAllowSpin

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 362 · function

```
bool FIntervalStructCustomization::ShouldAllowSpin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 362–365

```
364 Возвращает true
```

<a id="sym-1027779"></a>

## FIntervalStructCustomization::IsPropertyEnabled

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.cpp, строка 368 · function

```
bool FIntervalStructCustomization::IsPropertyEnabled(EIntervalField Field) const
```

AST · строки 368–376

```
370 Объявляет — IPropertyHandle* Handle = (Field == EIntervalField::Min) ? MinValueHandle.Get() : MaxValueHandle.Get();
371 Если (Handle == nullptr)
373   Возвращает false
375 Возвращает !Handle->IsEditConst()
```

<a id="sym-1027780"></a>

## FIntervalStructCustomization::FIntervalStructCustomization

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 28 · function

```
FIntervalStructCustomization::FIntervalStructCustomization()
```

AST · строки 28–29

```
29 Инициализирует — : bIsUsingSlider(false)
29 Пустое тело функции.
```

<a id="sym-1027781"></a>

## FIntervalStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 35 · prototype

```
void FIntervalStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027765)

<a id="sym-1027782"></a>

## FIntervalStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 36 · prototype

```
void FIntervalStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027766)

<a id="sym-1027783"></a>

## FIntervalStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 45 · prototype

```
TSharedRef<IPropertyTypeCustomization> FIntervalStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027764)

Комментарий исходника

```
Creates a new instance.

@return A new struct customization for Guids.
```

<a id="sym-1027784"></a>

## FIntervalStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 55 · prototype

```
TOptional<NumericType> FIntervalStructCustomization::OnGetValue(EIntervalField Field) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027768)

Комментарий исходника

```
Gets the value for the provided interval field

@param	Field	Which FInterval field to get
@return	The value or unset if it could not be accessed
```

<a id="sym-1027785"></a>

## FIntervalStructCustomization::OnGetMinValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 62 · prototype

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMinValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027769)

Комментарий исходника

```
Gets the minimum allowed value

@return	The value or unset if it could not be accessed
```

<a id="sym-1027786"></a>

## FIntervalStructCustomization::OnGetMinSliderValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 69 · prototype

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMinSliderValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027770)

Комментарий исходника

```
Gets the minimum slider allowed value

@return	The value or unset if it could not be accessed
```

<a id="sym-1027787"></a>

## FIntervalStructCustomization::OnGetMaxValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 76 · prototype

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMaxValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027771)

Комментарий исходника

```
Gets the maximum allowed value

@return	The value or unset if it could not be accessed
```

<a id="sym-1027788"></a>

## FIntervalStructCustomization::OnGetMaxSliderValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 83 · prototype

```
TOptional<NumericType> FIntervalStructCustomization::OnGetMaxSliderValue() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027772)

Комментарий исходника

```
Gets the maximum slider allowed value

@return	The value or unset if it could not be accessed
```

<a id="sym-1027789"></a>

## FIntervalStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 92 · prototype

```
void FIntervalStructCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,EIntervalField Field)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027774)

Комментарий исходника

```
Called when the value is committed from the property editor

@param	NewValue		The new value of the property
@param	CommitType		How the value was committed (unused)
@param	Field			Which TInterval field is being committed to
```

<a id="sym-1027790"></a>

## FIntervalStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 100 · prototype

```
void FIntervalStructCustomization::OnValueChanged(NumericType NewValue,EIntervalField Field)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027775)

Комментарий исходника

```
Called when the value is changed in the property editor

@param	NewValue		The new value of the property
@param	Field			Which TInterval field is being committed to
```

<a id="sym-1027791"></a>

## FIntervalStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 105 · prototype

```
void FIntervalStructCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027776)

Комментарий исходника

```
Called when a value starts to be changed by a slider
```

<a id="sym-1027792"></a>

## FIntervalStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 112 · prototype

```
void FIntervalStructCustomization::OnEndSliderMovement(NumericType NewValue)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027777)

Комментарий исходника

```
Called when a value stops being changed by a slider

@param	NewValue		The new value of the property
```

<a id="sym-1027793"></a>

## FIntervalStructCustomization::SetValue

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 121 · prototype

```
void FIntervalStructCustomization::SetValue(NumericType NewValue,EIntervalField Field,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027773)

Комментарий исходника

```
Sets the interval field specified to a new value

@param	NewValue		The new value of the property
@param	Field			Which TInterval field is being set
@param	Flags			Flags specifying how the property should be set
```

<a id="sym-1027794"></a>

## FIntervalStructCustomization::ShouldAllowSpin

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 128 · prototype

```
bool FIntervalStructCustomization::ShouldAllowSpin() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027778)

Комментарий исходника

```
Determines if the spin box is enabled on a numeric value widget

@return Whether the spin box should be enabled.
```

<a id="sym-1027795"></a>

## FIntervalStructCustomization::IsPropertyEnabled

Source/Editor/DetailCustomizations/Private/IntervalStructCustomization.h, строка 131 · prototype

```
bool FIntervalStructCustomization::IsPropertyEnabled(EIntervalField Field) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027779)

Комментарий исходника

```
If the property is disable we must disable the editing
```

<a id="sym-1027796"></a>

## FKeyStructCustomization::FKeyStructCustomization

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 26 · prototype

```
FKeyStructCustomization::FKeyStructCustomization()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1027797"></a>

## FKeyStructCustomization::SetEnableKeySelector

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 31 · function

```
void FKeyStructCustomization::SetEnableKeySelector(bool bKeySelectorEnabled)
```

AST · строки 31–38

```
33 Записывает в bEnableKeySelector значение bKeySelectorEnabled
34 Если (KeySelector)
36   Вызывает KeySelector->SetEnabledFromKeyStructCustomization(bEnableKeySelector)
```

<a id="sym-1027798"></a>

## FKeyStructCustomization::SetKey

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 40 · function

```
void FKeyStructCustomization::SetKey(const FString & KeyName)
```

Передаёт управление PropertyHandle->SetValueFromFormattedString с аргументами KeyName. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает PropertyHandle->SetValueFromFormattedString(KeyName)
```

<a id="sym-1027799"></a>

## FKeyStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 45 · function

```
TSharedRef<IPropertyTypeCustomization> FKeyStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FKeyStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MakeShareable(new FKeyStructCustomization)
```

<a id="sym-1027800"></a>

## FKeyStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 53 · function

```
void FKeyStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 53–77

```
55 Записывает в PropertyHandle значение StructPropertyHandle
58 Объявляет — const bool bCanChangeKey = !StructPropertyHandle->GetProperty()->HasAnyPropertyFlags(CPF_EditConst);
61 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(325.0f) [ SNew(SKeySelector) .CurrentKey(this, &FKeyStructCustomization::GetCurrentKey) .OnKeyChanged(this, &FKeyStructCustomization::OnKeyChanged) .Font(StructCustomizationUtils.GetRegularFont()) .AllowClear(!StructPropertyHandle->GetProperty()->HasAnyPropertyFlags(CPF_NoClear)) .FilterBlueprintBindable(false) .AllowKeyChange(bCanChangeKey) ]
```

<a id="sym-1027801"></a>

## FKeyStructCustomization::CustomizeHeaderOnlyWithButton

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 79 · function

```
void FKeyStructCustomization::CustomizeHeaderOnlyWithButton(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils,TSharedRef<SWidget> Button)
```

AST · строки 79–118

```
81 Записывает в PropertyHandle значение StructPropertyHandle
83 Записывает в KeySelector значение SNew(SKeySelector) .CurrentKey(this, &FKeyStructCustomization::GetCurrentKey) .OnKeyChanged(this, &FKeyStructCustomization::OnKeyChanged) .Font(StructCustomizationUtils.GetRegularFont()) .AllowClear(!StructPropertyHandle->GetProperty()->HasAnyPropertyFlags(CPF_NoClear)) .FilterBlueprintBindable(false) .IsEnabled_Lambda([this]() -> bool { return bEnableKeySelector; })
94 Вызывает KeySelector->SetEnabledFromKeyStructCustomization(bEnableKeySelector)
95 Вызывает KeySelector->SetDisabledKeySelectorToolTip(DisabledKeySelectorToolTip)
98 Операция — HeaderRow.NameContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(325.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) //.AutoWidth() [ KeySelector.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(InputSettingsDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ Button ] ]
```

<a id="sym-1027802"></a>

## FKeyStructCustomization::CustomizeHeaderOnlyWithButton::__anon9009664b0102

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 90 · function

```
bool FKeyStructCustomization::CustomizeHeaderOnlyWithButton::__anon9009664b0102()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Возвращает bEnableKeySelector
```

<a id="sym-1027803"></a>

## FKeyStructCustomization::GetCurrentKey

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 120 · function

```
TOptional<FKey> FKeyStructCustomization::GetCurrentKey() const
```

AST · строки 120–149

```
122 Если (!bEnableKeySelector)
124   Вызывает PropertyHandle->SetValueFromFormattedString(DefaultKeyName)
127 Объявляет — TArray<void*> StructPtrs;
128 Вызывает PropertyHandle->AccessRawData(StructPtrs)
130 Если (StructPtrs.Num() > 0)
132   Объявляет — FKey* SelectedKey = (FKey*)StructPtrs[0];
134   Если (SelectedKey)
136     Цикл — for(int32 StructPtrIndex = 1; StructPtrIndex < StructPtrs.Num(); ++StructPtrIndex)
138       Если (*(FKey*)StructPtrs[StructPtrIndex] != *SelectedKey)
140         Возвращает TOptional<FKey>()
144     Возвращает *SelectedKey
148 Возвращает FKey()
```

<a id="sym-1027804"></a>

## FKeyStructCustomization::OnKeyChanged

Source/Editor/DetailCustomizations/Private/KeyStructCustomization.cpp, строка 151 · function

```
void FKeyStructCustomization::OnKeyChanged(TSharedPtr<FKey> SelectedKey)
```

AST · строки 151–154

```
153 Вызывает PropertyHandle->SetValueFromFormattedString(SelectedKey->ToString())
```

<a id="sym-1027805"></a>

## FLevelSequenceActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.cpp, строка 40 · function

```
TSharedRef<IDetailCustomization> FLevelSequenceActorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FLevelSequenceActorDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable( new FLevelSequenceActorDetails )
```

<a id="sym-1027806"></a>

## AddAllSubObjectProperties

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.cpp, строка 45 · function

```
void AddAllSubObjectProperties(TArray<UObject * > & SubObjects,IDetailCategoryBuilder & Category,TAttribute<EVisibility> Visibility=TAttribute<EVisibility> (EVisibility::Visible))
```

AST · строки 45–67

```
47 Вызывает SubObjects.Remove(nullptr)
48 Если (!SubObjects.Num())
50   Завершает вызов без значения
53 Перебор — for (const FProperty* TestProperty : TFieldRange<FProperty>(SubObjects[0]->GetClass()))
55   Если (TestProperty->HasAnyPropertyFlags(CPF_Edit))
57     Объявляет — const bool bAdvancedDisplay = TestProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay);
58     Объявляет — const EPropertyLocation::Type PropertyLocation = bAdvancedDisplay ? EPropertyLocation::Advanced : EPropertyLocation::Common;
60     Объявляет — IDetailPropertyRow* NewRow = Category.AddExternalObjectProperty(SubObjects, TestProperty->GetFName(), PropertyLocation);
61     Если (NewRow)
63       Вызывает NewRow->Visibility(Visibility)
```

<a id="sym-1027807"></a>

## FLevelSequenceActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.cpp, строка 69 · function

```
void FLevelSequenceActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 69–158

```
71 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout.GetSelectedObjects();
73 Цикл — for( int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex )
75   Объявляет — const TWeakObjectPtr<UObject>& CurrentObject = SelectedObjects[ObjectIndex];
76   Если ( CurrentObject.IsValid() )
78     Объявляет — ALevelSequenceActor* CurrentLevelSequenceActor = Cast<ALevelSequenceActor>(CurrentObject.Get());
79     Если (CurrentLevelSequenceActor != NULL)
81       Записывает в LevelSequenceActor значение CurrentLevelSequenceActor
82       Выходит из ближайшего цикла или switch — break;
87 Объявляет — TArray<ALevelSequenceActor*> LevelSequenceActors;
89 Объявляет — TArray<TWeakObjectPtr<>> ObjectPtrs;
90 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectPtrs)
92 Перебор — for (TWeakObjectPtr<> WeakObj : ObjectPtrs)
94   Если (auto* Actor = Cast<ALevelSequenceActor>(WeakObj.Get()))
96     Вызывает LevelSequenceActors.Add(Actor)
102 Объявляет — IDetailCategoryBuilder& GeneralCategory = DetailLayout.EditCategory( "General", NSLOCTEXT("GeneralDetails", "General", "General"), ECategoryPriority::Important );
104 Операция — GeneralCategory.AddCustomRow( NSLOCTEXT("LevelSequenceActorDetails", "OpenLevelSequence", "Open Level Sequence") ) .RowTag("OpenLevelSequence") [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0.f, 5.f, 10.f, 5.f) [ SNew(SButton) .ContentPadding(3.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled( this, &FLevelSequenceActorDetails::CanOpenLevelSequenceForActor ) .OnClicked( this, &FLevelSequenceActorDetails::OnOpenLevelSequenceForActor ) .Text( NSLOCTEXT("LevelSequenceActorDetails", "OpenLevelSequence", "Open Level Sequence") ) ] ]
122 Объявляет — TArray<UObject*> SubObjects;
124 Объявляет — IDetailCategoryBuilder& BurnInOptionsCategory = DetailLayout.EditCategory( "BurnInOptions", LOCTEXT("BurnInOptions", "Burn In Options") ).InitiallyCollapsed(false);
126 Вызывает SubObjects.Reset()
127 Вызывает Algo::Transform(LevelSequenceActors, SubObjects, &ALevelSequenceActor::BurnInOptions)
129 Вызывает AddAllSubObjectProperties(SubObjects, BurnInOptionsCategory)
132 Объявляет — IDetailCategoryBuilder& BindingOverridesCategory = DetailLayout.EditCategory( "BindingOverrides", LOCTEXT("BindingOverrides", "Binding Overrides") ).InitiallyCollapsed(false);
134 Вызывает SubObjects.Reset()
135 Вызывает Algo::Transform(LevelSequenceActors, SubObjects, &ALevelSequenceActor::BindingOverrides)
136 Вызывает AddAllSubObjectProperties(SubObjects, BindingOverridesCategory)
139 Объявляет — IDetailCategoryBuilder& InstanceDataCategory = DetailLayout.EditCategory( "InstanceData", LOCTEXT("InstanceData", "Instance Data") ).InitiallyCollapsed(false);
141 Объявляет — TSharedRef<IPropertyHandle> UseInstanceData = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(ALevelSequenceActor, bOverrideInstanceData));
143 Вызывает DetailLayout.HideProperty(UseInstanceData)
144 Вызывает InstanceDataCategory.AddProperty(UseInstanceData)
146 Вызывает SubObjects.Reset()
147 Вызывает Algo::Transform(LevelSequenceActors, SubObjects, &ALevelSequenceActor::DefaultInstanceData)
149 Объявляет — auto IsVisible = [UseInstanceData]() -> EVisibility { bool bValue = false; return UseInstanceData->GetValue(bValue) == FPropertyAccess::Success && bValue ? EVisibility::Visible : EVisibility::Collapsed; };
155 Объявляет — TAttribute<EVisibility> Visibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda(IsVisible));
156 Вызывает AddAllSubObjectProperties(SubObjects, InstanceDataCategory, Visibility)
```

<a id="sym-1027808"></a>

## FLevelSequenceActorDetails::CustomizeDetails::__anoneb95b3d40102

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.cpp, строка 150 · function

```
EVisibility FLevelSequenceActorDetails::CustomizeDetails::__anoneb95b3d40102()
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [UseInstanceData]
151 Объявляет — bool bValue = false;
152 Возвращает UseInstanceData->GetValue(bValue) == FPropertyAccess::Success && bValue ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027809"></a>

## FLevelSequenceActorDetails::CanOpenLevelSequenceForActor

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.cpp, строка 161 · function

```
bool FLevelSequenceActorDetails::CanOpenLevelSequenceForActor() const
```

AST · строки 161–168

```
163 Если ( LevelSequenceActor.IsValid() )
165   Возвращает LevelSequenceActor.Get()->GetSequence() != nullptr
167 Возвращает false
```

<a id="sym-1027810"></a>

## FLevelSequenceActorDetails::OnOpenLevelSequenceForActor

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.cpp, строка 170 · function

```
FReply FLevelSequenceActorDetails::OnOpenLevelSequenceForActor()
```

AST · строки 170–182

```
172 Если ( LevelSequenceActor.IsValid() )
174   Объявляет — UObject* LoadedObject = LevelSequenceActor.Get()->GetSequence();
175   Если (LoadedObject != nullptr)
177     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LoadedObject)
181 Возвращает FReply::Handled()
```

<a id="sym-1027811"></a>

## FLevelSequenceActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FLevelSequenceActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027805)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027812"></a>

## FLevelSequenceActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.h, строка 21 · prototype

```
void FLevelSequenceActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027807)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027813"></a>

## FLevelSequenceActorDetails::CanOpenLevelSequenceForActor

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.h, строка 23 · prototype

```
bool FLevelSequenceActorDetails::CanOpenLevelSequenceForActor() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027809)

<a id="sym-1027814"></a>

## FLevelSequenceActorDetails::OnOpenLevelSequenceForActor

Source/Editor/DetailCustomizations/Private/LevelSequenceActorDetails.h, строка 24 · prototype

```
FReply FLevelSequenceActorDetails::OnOpenLevelSequenceForActor()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027810)

<a id="sym-1027815"></a>

## AddPropertiesRecursive

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.cpp, строка 18 · function

```
void AddPropertiesRecursive(TSharedRef<IPropertyHandle> Property,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 18–35

```
20 Объявляет — uint32 NumChildren = 0;
21 Вызывает Property->GetNumChildren(NumChildren)
23 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
25   Объявляет — TSharedRef<IPropertyHandle> Child = Property->GetChildHandle(Index).ToSharedRef();
26   Если (Child->GetProperty())
28     Вызывает ChildBuilder.AddProperty(Child)
30   Иначе
32     Вызывает AddPropertiesRecursive(Child, ChildBuilder)
```

<a id="sym-1027816"></a>

## FLevelSequenceBurnInOptionsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.cpp, строка 37 · function

```
void FLevelSequenceBurnInOptionsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 37–43

```
39 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1027817"></a>

## FLevelSequenceBurnInOptionsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.cpp, строка 45 · function

```
void FLevelSequenceBurnInOptionsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 45–64

```
47 Объявляет — TSharedPtr<IPropertyUtilities> Utils = StructCustomizationUtils.GetPropertyUtilities();
49 Объявляет — FSimpleDelegate Refresh = FSimpleDelegate::CreateRaw(Utils.Get(), &IPropertyUtilities::RequestRefresh);
52 Объявляет — TSharedRef<IPropertyHandle> Property = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(ULevelSequenceBurnInOptions, bUseBurnIn)).ToSharedRef();
53 Вызывает Property->SetOnPropertyValueChanged(Refresh)
54 Вызывает Property->SetOnChildPropertyValueChanged(Refresh)
58 Объявляет — TSharedRef<IPropertyHandle> Property = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(ULevelSequenceBurnInOptions, BurnInClass)).ToSharedRef();
59 Вызывает Property->SetOnPropertyValueChanged(Refresh)
60 Вызывает Property->SetOnChildPropertyValueChanged(Refresh)
63 Вызывает AddPropertiesRecursive(StructPropertyHandle, ChildBuilder)
```

<a id="sym-1027818"></a>

## FLevelSequenceBurnInInitSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.cpp, строка 66 · function

```
void FLevelSequenceBurnInInitSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 66–81

```
68 Вызывает HeaderRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda( [PropertyHandle] { UObject* ObjectValue = nullptr; PropertyHandle->GetValue(ObjectValue); return ObjectValue ? EVisibility::Visible : EVisibility::Collapsed; } )))
77 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1027819"></a>

## FLevelSequenceBurnInInitSettingsCustomization::CustomizeHeader::__anon7ea0bb080102

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.cpp, строка 70 · function

```
FLevelSequenceBurnInInitSettingsCustomization::CustomizeHeader::__anon7ea0bb080102
```

Лямбда AST · строки 70–74

```
69 Захват лямбды — [PropertyHandle]
71 Объявляет — UObject* ObjectValue = nullptr;
72 Вызывает PropertyHandle->GetValue(ObjectValue)
73 Возвращает ObjectValue ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1027820"></a>

## FLevelSequenceBurnInInitSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.cpp, строка 83 · function

```
void FLevelSequenceBurnInInitSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Передаёт управление AddPropertiesRecursive с аргументами StructPropertyHandle, ChildBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает AddPropertiesRecursive(StructPropertyHandle, ChildBuilder)
```

<a id="sym-1027821"></a>

## FLevelSequenceBurnInOptionsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FLevelSequenceBurnInOptionsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLevelSequenceBurnInOptionsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает MakeShareable(new FLevelSequenceBurnInOptionsCustomization)
```

<a id="sym-1027822"></a>

## FLevelSequenceBurnInOptionsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.h, строка 16 · prototype

```
void FLevelSequenceBurnInOptionsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027816)

<a id="sym-1027823"></a>

## FLevelSequenceBurnInOptionsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.h, строка 17 · prototype

```
void FLevelSequenceBurnInOptionsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027817)

<a id="sym-1027824"></a>

## FLevelSequenceBurnInInitSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.h, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FLevelSequenceBurnInInitSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLevelSequenceBurnInInitSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает MakeShareable(new FLevelSequenceBurnInInitSettingsCustomization)
```

<a id="sym-1027825"></a>

## FLevelSequenceBurnInInitSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.h, строка 26 · prototype

```
void FLevelSequenceBurnInInitSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027818)

<a id="sym-1027826"></a>

## FLevelSequenceBurnInInitSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/LevelSequenceBurnInOptionsCustomization.h, строка 27 · prototype

```
void FLevelSequenceBurnInInitSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027820)

<a id="sym-1027827"></a>

## FLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> FLightComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FLightComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает MakeShareable( new FLightComponentDetails )
```

<a id="sym-1027828"></a>

## FLightComponentDetails::AddLocalLightIntensityWithUnit

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 36 · function

```
void FLightComponentDetails::AddLocalLightIntensityWithUnit(IDetailLayoutBuilder & DetailBuilder,ULocalLightComponent * Component)
```

AST · строки 36–139

```
38 Объявляет — float ConversionFactor = 1.f;
39 Объявляет — uint8 Value = 0;
40 Если (IntensityUnitsProperty->GetValue(Value) == FPropertyAccess::Success)
42   Записывает в ConversionFactor значение ULocalLightComponent::GetUnitsConversionFactor((ELightUnits)0, (ELightUnits)Value)
44 Вызывает IntensityUnitsProperty->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FLightComponentDetails::OnIntensityUnitsPreChange, Component))
45 Вызывает IntensityUnitsProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLightComponentDetails::OnIntensityUnitsChanged, Component))
48 Если (Component->IntensityUnits == ELightUnits::EV)
51   Вызывает LightIntensityProperty->SetInstanceMetaData("UIMin",TEXT("-32.0f"))
52   Вызывает LightIntensityProperty->SetInstanceMetaData("UIMax",TEXT("32.0f"))
54 Иначе
56   Вызывает LightIntensityProperty->SetInstanceMetaData("UIMin",TEXT("0.0f"))
57   Вызывает LightIntensityProperty->SetInstanceMetaData("UIMax", *FString::SanitizeFloat(100000.0f * ConversionFactor))
58   Вызывает LightIntensityProperty->SetInstanceMetaData("SliderExponent", TEXT("2.0f"))
60 Если (Component->IntensityUnits == ELightUnits::Lumens)
62   Вызывает LightIntensityProperty->SetInstanceMetaData("Units", TEXT("lm"))
63   Вызывает LightIntensityProperty->SetToolTipText(LOCTEXT("LightIntensityInLumensToolTipText", "Luminous power or flux in lumens"))
65 Иначе
65   Если (Component->IntensityUnits == ELightUnits::Candelas)
67     Вызывает LightIntensityProperty->SetInstanceMetaData("Units", TEXT("cd"))
68     Вызывает LightIntensityProperty->SetToolTipText(LOCTEXT("LightIntensityInCandelasToolTipText", "Luminous intensity in candelas"))
70   Иначе
70     Если (Component->IntensityUnits == ELightUnits::EV)
72       Вызывает LightIntensityProperty->SetInstanceMetaData("Units", TEXT("ev"))
73       Вызывает LightIntensityProperty->SetToolTipText(LOCTEXT("LightIntensityInEVToolTipText", "Luminous intensity in EV100"))
75     Иначе
75       Если (Component->IntensityUnits == ELightUnits::Nits)
77         Вызывает LightIntensityProperty->SetInstanceMetaData("Units", TEXT("nt"))
78         Вызывает LightIntensityProperty->SetToolTipText(LOCTEXT("LightIntensityInNitsToolTipText", "Luminance in nits"))
82 Объявляет — IDetailCategoryBuilder& LightCategory = DetailBuilder.EditCategory( "Light", FText::GetEmpty(), ECategoryPriority::TypeSpecific );
87 Ветка препроцессора — #if 0
89   Объявляет — FDetailWidgetRow& IntensityAndUnitRow = DetailBuilder.AddCustomRowToCategory(LightIntensityProperty, LightIntensityProperty->GetPropertyDisplayName()) .NameContent() [ LightIntensityProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 2.f, 10.f, 2.f) [ LightIntensityProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ IntensityUnitsProperty->CreatePropertyValueWidget() ] ];
111   Если (!IESBrightnessEnabledProperty->IsValidHandle())
113     Объявляет — TWeakObjectPtr<ULightComponent> BaseComponent = Component;
114     Вызывает IntensityAndUnitRow .OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateSP(this, &FLightComponentDetails::IsIntensityResetToDefaultVisible, BaseComponent), FResetToDefaultHandler::CreateSP(this, &FLightComponentDetails::ResetIntensityToDefault, BaseComponent)))
117   Иначе
119     Объявляет — TWeakObjectPtr<ULightComponent> BaseComponent = Component;
120     Вызывает IntensityAndUnitRow .IsEnabled(TAttribute<bool>(this, &FLightComponentDetails::IsLightBrightnessEnabled)) .OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateSP(this, &FLightComponentDetails::IsIntensityResetToDefaultVisible, BaseComponent), FResetToDefaultHandler::CreateSP(this, &FLightComponentDetails::ResetIntensityToDefault, BaseComponent)))
124   Ветка препроцессора — #else
126     Если ( !IESBrightnessEnabledProperty->IsValidHandle() )
128       Вызывает LightCategory.AddProperty( LightIntensityProperty )
130     Иначе
132       Объявляет — TWeakObjectPtr<ULightComponent> BaseComponent = Component;
133       Вызывает LightCategory.AddProperty( LightIntensityProperty ) .IsEnabled( TAttribute<bool>( this, &FLightComponentDetails::IsLightBrightnessEnabled ) ) .OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateSP(this, &FLightComponentDetails::IsIntensityResetToDefaultVisible, BaseComponent), FResetToDefaultHandler::CreateSP(this, &FLightComponentDetails::ResetIntensityToDefault, BaseComponent)))
137     Вызывает LightCategory.AddProperty(IntensityUnitsProperty).OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateSP(this, &FLightComponentDetails::IsIntensityUnitsResetToDefaultVisible, Component), FResetToDefaultHandler::CreateSP(this, &FLightComponentDetails::ResetIntensityUnitsToDefault, Component)))
```

<a id="sym-1027829"></a>

## FLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 141 · function

```
void FLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 141–201

```
143 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
144 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
145 Объявляет — TWeakObjectPtr<ULightComponent> Component(Cast<ULightComponent>(Objects[0].Get()));
148 Объявляет — TSharedRef<IPropertyHandle> MobilityHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponent, Mobility), USceneComponent::StaticClass());
150 Вызывает MobilityHandle->SetToolTipText(LOCTEXT("LightMobilityTooltip", "Mobility for lights controls what the light is allowed to do at runtime and therefore what rendering methods are used.\n* A movable light uses fully dynamic lighting and anything can change in game, however it has a large performance cost, typically proportional to the light's influence size.\n* A stationary light will only have its shadowing and bounced lighting from static geometry baked by Lightmass, all other lighting will be dynamic.  It can change color and intensity in game. \n* A static light is fully baked into lightmaps and therefore has no performance cost, but also can't change in game."))
152 Объявляет — IDetailCategoryBuilder& LightCategory = DetailBuilder.EditCategory( "Light", FText::GetEmpty(), ECategoryPriority::TypeSpecific );
156 Вызывает DetailBuilder.EditCategory("Rendering", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
158 Записывает в LightIntensityProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponent, Intensity), ULightComponentBase::StaticClass())
159 Записывает в IntensityUnitsProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULocalLightComponent, IntensityUnits), ULocalLightComponent::StaticClass())
160 Записывает в IESBrightnessTextureProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponent, IESTexture))
161 Записывает в IESBrightnessEnabledProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponent, bUseIESBrightness))
162 Записывает в IESBrightnessScaleProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponent, IESBrightnessScale))
164 Если ( !IESBrightnessEnabledProperty->IsValidHandle() )
167   Если (ULocalLightComponent* LocalComponent = Cast<ULocalLightComponent>(Objects[0].Get()))
169     Вызывает AddLocalLightIntensityWithUnit(DetailBuilder, LocalComponent)
171   Иначе
173     Вызывает LightCategory.AddProperty( LightIntensityProperty )
175   Вызывает LightCategory.AddProperty( DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULightComponent, LightColor), ULightComponentBase::StaticClass() ) )
177 Иначе
179   Если (ULocalLightComponent* LocalComponent = Cast<ULocalLightComponent>(Objects[0].Get()))
181     Вызывает AddLocalLightIntensityWithUnit(DetailBuilder, LocalComponent)
183   Иначе
185     Вызывает LightCategory.AddProperty( LightIntensityProperty ) .IsEnabled( TAttribute<bool>( this, &FLightComponentDetails::IsLightBrightnessEnabled ) ) .OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateSP(this, &FLightComponentDetails::IsIntensityResetToDefaultVisible, Component), FResetToDefaultHandler::CreateSP(this, &FLightComponentDetails::ResetIntensityToDefault, Component)))
190   Вызывает LightCategory.AddProperty( DetailBuilder.GetProperty("LightColor", ULightComponentBase::StaticClass() ) )
192   Объявляет — IDetailCategoryBuilder& LightProfilesCategory = DetailBuilder.EditCategory( "Light Profiles", LOCTEXT("LightProfiles", "Light Profiles"), ECategoryPriority::Default );
193   Вызывает LightProfilesCategory.AddProperty( IESBrightnessTextureProperty )
195   Вызывает LightProfilesCategory.AddProperty( IESBrightnessEnabledProperty ) .IsEnabled( TAttribute<bool>( this, &FLightComponentDetails::IsUseIESBrightnessEnabled ) )
198   Вызывает LightProfilesCategory.AddProperty( IESBrightnessScaleProperty) .IsEnabled( TAttribute<bool>( this, &FLightComponentDetails::IsIESBrightnessScaleEnabled ) )
```

<a id="sym-1027830"></a>

## FLightComponentDetails::IsLightBrightnessEnabled

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 203 · function

```
bool FLightComponentDetails::IsLightBrightnessEnabled() const
```

AST · строки 203–206

```
205 Возвращает !IsIESBrightnessScaleEnabled()
```

<a id="sym-1027831"></a>

## FLightComponentDetails::IsUseIESBrightnessEnabled

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 208 · function

```
bool FLightComponentDetails::IsUseIESBrightnessEnabled() const
```

AST · строки 208–213

```
210 Объявляет — UObject* IESTexture;
211 Вызывает IESBrightnessTextureProperty->GetValue(IESTexture)
212 Возвращает (IESTexture != NULL)
```

<a id="sym-1027832"></a>

## FLightComponentDetails::IsIESBrightnessScaleEnabled

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 215 · function

```
bool FLightComponentDetails::IsIESBrightnessScaleEnabled() const
```

AST · строки 215–220

```
217 Объявляет — bool Enabled;
218 Вызывает IESBrightnessEnabledProperty->GetValue(Enabled)
219 Возвращает IsUseIESBrightnessEnabled() && Enabled
```

<a id="sym-1027833"></a>

## FLightComponentDetails::SetComponentIntensity

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 222 · function

```
void FLightComponentDetails::SetComponentIntensity(ULightComponent * Component,float InIntensity)
```

AST · строки 222–247

```
224 Вызывает check(Component)
226 Объявляет — FProperty* IntensityProperty = FindFieldChecked<FProperty>(ULightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULightComponent, Intensity));
227 Объявляет — FPropertyChangedEvent PropertyChangedEvent(IntensityProperty);
229 Объявляет — const float PreviousIntensity = Component->Intensity;
230 Вызывает Component->SetLightBrightness(InIntensity)
231 Вызывает Component->PostEditChangeProperty(PropertyChangedEvent)
232 Вызывает Component->MarkRenderStateDirty()
235 Объявляет — TArray<UObject*> Instances;
236 Вызывает Component->GetArchetypeInstances(Instances)
237 Перебор — for (UObject* Instance : Instances)
239   Объявляет — ULocalLightComponent* InstanceComponent = Cast<ULocalLightComponent>(Instance);
240   Если (InstanceComponent && InstanceComponent->Intensity == PreviousIntensity)
242     Записывает в InstanceComponent->Intensity значение Component->Intensity
243     Вызывает InstanceComponent->PostEditChangeProperty(PropertyChangedEvent)
244     Вызывает InstanceComponent->MarkRenderStateDirty()
```

<a id="sym-1027834"></a>

## FLightComponentDetails::ResetIntensityToDefault

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 249 · function

```
void FLightComponentDetails::ResetIntensityToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,TWeakObjectPtr<ULightComponent> Component)
```

AST · строки 249–261

```
251 Объявляет — ULightComponent* ArchetypeComponent = Component.IsValid() ? Cast<ULocalLightComponent>(PropertyEditorPolicy::GetArchetype(Component.Get())) : nullptr;
252 Если (ArchetypeComponent)
254   Вызывает SetComponentIntensity(Component.Get(), ArchetypeComponent->ComputeLightBrightness())
256 Иначе
259   Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1027835"></a>

## FLightComponentDetails::IsIntensityResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 263 · function

```
bool FLightComponentDetails::IsIntensityResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle,TWeakObjectPtr<ULightComponent> Component) const
```

AST · строки 263–275

```
265 Объявляет — ULightComponent* ArchetypeComponent = Component.IsValid() ? Cast<ULocalLightComponent>(PropertyEditorPolicy::GetArchetype(Component.Get())) : nullptr;
266 Если (ArchetypeComponent)
268   Возвращает !FMath::IsNearlyEqual(Component->ComputeLightBrightness(), ArchetypeComponent->ComputeLightBrightness())
270 Иначе
273   Возвращает PropertyHandle->DiffersFromDefault()
```

<a id="sym-1027836"></a>

## FLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 277 · function

```
void FLightComponentDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 277–281

```
279 Записывает в CachedDetailBuilder значение DetailBuilder
280 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-1027837"></a>

## FLightComponentDetails::OnIntensityUnitsPreChange

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 283 · function

```
void FLightComponentDetails::OnIntensityUnitsPreChange(ULocalLightComponent * Component)
```

AST · строки 283–289

```
285 Если (Component)
287   Записывает в LastLightBrigtness значение Component->ComputeLightBrightness()
```

<a id="sym-1027838"></a>

## FLightComponentDetails::OnIntensityUnitsChanged

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 291 · function

```
void FLightComponentDetails::OnIntensityUnitsChanged(ULocalLightComponent * Component)
```

AST · строки 291–305

```
294 Если (Component)
296   Вызывает FLightComponentDetails::SetComponentIntensity(Component, LastLightBrigtness)
300 Объявляет — IDetailLayoutBuilder* DetailBuilder = CachedDetailBuilder.Pin().Get();
301 Если (DetailBuilder)
303   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-1027839"></a>

## __anon1520ac950111::SetComponentIntensityUnits

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 309 · function

```
void __anon1520ac950111::SetComponentIntensityUnits(ULocalLightComponent * Component,ELightUnits InUnits)
```

AST · строки 309–334

```
311 Вызывает check(Component)
313 Объявляет — FProperty* IntensityUnitsProperty = FindFieldChecked<FProperty>(ULocalLightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULocalLightComponent, IntensityUnits));
314 Объявляет — FPropertyChangedEvent PropertyChangedEvent(IntensityUnitsProperty);
316 Объявляет — const ELightUnits PreviousUnits = Component->IntensityUnits;
317 Записывает в Component->IntensityUnits значение InUnits
318 Вызывает Component->PostEditChangeProperty(PropertyChangedEvent)
319 Вызывает Component->MarkRenderStateDirty()
322 Объявляет — TArray<UObject*> Instances;
323 Вызывает Component->GetArchetypeInstances(Instances)
324 Перебор — for (UObject* Instance : Instances)
326   Объявляет — ULocalLightComponent* InstanceComponent = Cast<ULocalLightComponent>(Instance);
327   Если (InstanceComponent && InstanceComponent->IntensityUnits == PreviousUnits)
329     Записывает в InstanceComponent->IntensityUnits значение Component->IntensityUnits
330     Вызывает InstanceComponent->PostEditChangeProperty(PropertyChangedEvent)
331     Вызывает InstanceComponent->MarkRenderStateDirty()
```

<a id="sym-1027840"></a>

## FLightComponentDetails::ResetIntensityUnitsToDefault

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 337 · function

```
void FLightComponentDetails::ResetIntensityUnitsToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,ULocalLightComponent * Component)
```

AST · строки 337–355

```
340 Если (Component && PropertyEditorPolicy::GetArchetype(Component) && !PropertyEditorPolicy::GetArchetype(Component)->IsInBlueprint())
342   Объявляет — static const auto CVarDefaultLightUnits = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.LightUnits"));
343   Объявляет — const ELightUnits DefaultUnits = (ELightUnits)CVarDefaultLightUnits->GetValueOnGameThread();
345   Если (DefaultUnits != Component->IntensityUnits)
347     Вызывает SetComponentIntensityUnits(Component, DefaultUnits)
350 Иначе
353   Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-1027841"></a>

## FLightComponentDetails::IsIntensityUnitsResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/LightComponentDetails.cpp, строка 357 · function

```
bool FLightComponentDetails::IsIntensityUnitsResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle,ULocalLightComponent * Component) const
```

AST · строки 357–371

```
360 Если (Component && PropertyEditorPolicy::GetArchetype(Component) && !PropertyEditorPolicy::GetArchetype(Component)->IsInBlueprint())
362   Объявляет — static const auto CVarDefaultLightUnits = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.LightUnits"));
363   Объявляет — const ELightUnits DefaultUnits = (ELightUnits)CVarDefaultLightUnits->GetValueOnGameThread();
364   Возвращает DefaultUnits != Component->IntensityUnits
366 Иначе
369   Возвращает PropertyHandle->DiffersFromDefault()
```

<a id="sym-1027842"></a>

## FLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FLightComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027827)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027843"></a>

## FLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 21 · prototype

```
void FLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027829)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027844"></a>

## FLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 22 · prototype

```
void FLightComponentDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027836)

<a id="sym-1027845"></a>

## FLightComponentDetails::SetComponentIntensity

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 24 · prototype

```
void FLightComponentDetails::SetComponentIntensity(ULightComponent * Component,float InIntensity)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027833)

<a id="sym-1027846"></a>

## FLightComponentDetails::IsLightBrightnessEnabled

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 29 · prototype

```
bool FLightComponentDetails::IsLightBrightnessEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027830)

Комментарий исходника

```
Helper functions which tell whether the various custom controls are enabled or not
```

<a id="sym-1027847"></a>

## FLightComponentDetails::IsUseIESBrightnessEnabled

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 30 · prototype

```
bool FLightComponentDetails::IsUseIESBrightnessEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027831)

<a id="sym-1027848"></a>

## FLightComponentDetails::IsIESBrightnessScaleEnabled

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 31 · prototype

```
bool FLightComponentDetails::IsIESBrightnessScaleEnabled() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027832)

<a id="sym-1027849"></a>

## FLightComponentDetails::ResetIntensityToDefault

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 33 · prototype

```
void FLightComponentDetails::ResetIntensityToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,TWeakObjectPtr<ULightComponent> Component)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027834)

<a id="sym-1027850"></a>

## FLightComponentDetails::IsIntensityResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 34 · prototype

```
bool FLightComponentDetails::IsIntensityResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle,TWeakObjectPtr<ULightComponent> Component) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027835)

<a id="sym-1027851"></a>

## FLightComponentDetails::ResetIntensityUnitsToDefault

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 44 · prototype

```
void FLightComponentDetails::ResetIntensityUnitsToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,ULocalLightComponent * Component)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027840)

<a id="sym-1027852"></a>

## FLightComponentDetails::IsIntensityUnitsResetToDefaultVisible

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 45 · prototype

```
bool FLightComponentDetails::IsIntensityUnitsResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle,ULocalLightComponent * Component) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027841)

<a id="sym-1027853"></a>

## FLightComponentDetails::OnIntensityUnitsPreChange

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 48 · prototype

```
void FLightComponentDetails::OnIntensityUnitsPreChange(ULocalLightComponent * Component)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027837)

Комментарий исходника

```
Called when the intensity units are changed
```

<a id="sym-1027854"></a>

## FLightComponentDetails::OnIntensityUnitsChanged

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 49 · prototype

```
void FLightComponentDetails::OnIntensityUnitsChanged(ULocalLightComponent * Component)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027838)

<a id="sym-1027855"></a>

## FLightComponentDetails::AddLocalLightIntensityWithUnit

Source/Editor/DetailCustomizations/Private/LightComponentDetails.h, строка 52 · prototype

```
void FLightComponentDetails::AddLocalLightIntensityWithUnit(IDetailLayoutBuilder & DetailBuilder,ULocalLightComponent * Component)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027828)

Комментарий исходника

```
Add local light intensity with unit
```

<a id="sym-1027856"></a>

## FLightingChannelsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FLightingChannelsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FLightingChannelsCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable( new FLightingChannelsCustomization )
```

<a id="sym-1027857"></a>

## FLightingChannelsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 23 · function

```
void FLightingChannelsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–85

```
26 Записывает в LightingChannelsHandle значение StructPropertyHandle
28 Объявляет — TSharedRef<SHorizontalBox> ButtonOptionsPanel = SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) ;
33 Операция — HeaderRow .NameContent() [ SNew(STextBlock) .Text(this, &FLightingChannelsCustomization::GetStructPropertyNameText) .ToolTipText(this, &FLightingChannelsCustomization::GetStructPropertyTooltipText) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(EVisibility::SelfHitTestInvisible) ] .ValueContent() [ ButtonOptionsPanel ]
47 Объявляет — uint32 ChildCount;
48 Вызывает LightingChannelsHandle->GetNumChildren(ChildCount)
50 Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildCount; ChildIndex++)
52   Объявляет — const FText NumericText = FText::AsNumber(ChildIndex);
53   Объявляет — const FText SlotTooltipText = FText::Format(LOCTEXT("LightingChannelToggleFormat", "Toggle Lighting Channel {0}"), NumericText);
55   Объявляет — const bool bIsLastChild = ChildIndex == ChildCount - 1;
57   Операция — ButtonOptionsPanel->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, bIsLastChild ? 0.f : 8.f, 0.f) [ SNew(SBox) .WidthOverride(20.f) .HAlign(HAlign_Fill) .IsEnabled(this, &FLightingChannelsCustomization::IsLightingChannelButtonEditable, ChildIndex) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.ChannelToggleButton")) .ToolTipText(SlotTooltipText) .OnCheckStateChanged(this, &FLightingChannelsCustomization::OnButtonCheckedStateChanged, ChildIndex) .IsChecked(this, &FLightingChannelsCustomization::GetButtonCheckedState, ChildIndex) .HAlign(HAlign_Center) .Padding(FMargin(0.f, 2.f)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallText")) .Visibility(EVisibility::HitTestInvisible) .Text(NumericText) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1027858"></a>

## FLightingChannelsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 87 · function

```
void FLightingChannelsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 87–101

```
91 Объявляет — uint32 ChildCount;
92 Вызывает PropertyHandle->GetNumChildren(ChildCount)
94 Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildCount; ChildIndex++)
96   Если (TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex))
98     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-1027859"></a>

## FLightingChannelsCustomization::GetStructPropertyNameText

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 103 · function

```
FText FLightingChannelsCustomization::GetStructPropertyNameText() const
```

AST · строки 103–111

```
105 Если (LightingChannelsHandle.IsValid())
107   Возвращает LightingChannelsHandle->GetPropertyDisplayName()
110 Возвращает FText::GetEmpty()
```

<a id="sym-1027860"></a>

## FLightingChannelsCustomization::GetStructPropertyTooltipText

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 113 · function

```
FText FLightingChannelsCustomization::GetStructPropertyTooltipText() const
```

AST · строки 113–121

```
115 Если (LightingChannelsHandle.IsValid())
117   Возвращает LightingChannelsHandle->GetToolTipText()
120 Возвращает FText::GetEmpty()
```

<a id="sym-1027861"></a>

## FLightingChannelsCustomization::IsLightingChannelButtonEditable

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 123 · function

```
bool FLightingChannelsCustomization::IsLightingChannelButtonEditable(uint32 ChildIndex) const
```

AST · строки 123–133

```
125 Если (LightingChannelsHandle.IsValid())
127   Если (TSharedPtr<IPropertyHandle> ChildHandle = LightingChannelsHandle->GetChildHandle(ChildIndex))
129     Возвращает ChildHandle->IsEditable() && !ChildHandle->IsEditConst()
132 Возвращает false
```

<a id="sym-1027862"></a>

## FLightingChannelsCustomization::OnButtonCheckedStateChanged

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 135 · function

```
void FLightingChannelsCustomization::OnButtonCheckedStateChanged(ECheckBoxState NewState,uint32 ChildIndex) const
```

AST · строки 135–149

```
137 Если (LightingChannelsHandle.IsValid())
139   Объявляет — uint32 OutNumChildren = 0;
140   Вызывает LightingChannelsHandle->GetNumChildren(OutNumChildren)
142   Если (ChildIndex < OutNumChildren)
144     Вызывает LightingChannelsHandle->GetChildHandle(ChildIndex)->SetValue(NewState == ECheckBoxState::Checked)
145     Вызывает LightingChannelsHandle->GetChildHandle(ChildIndex)->NotifyFinishedChangingProperties()
146     Вызывает LightingChannelsHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1027863"></a>

## FLightingChannelsCustomization::GetButtonCheckedState

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.cpp, строка 151 · function

```
ECheckBoxState FLightingChannelsCustomization::GetButtonCheckedState(uint32 ChildIndex) const
```

AST · строки 151–167

```
153 Если (LightingChannelsHandle.IsValid())
155   Объявляет — uint32 OutNumChildren = 0;
156   Вызывает LightingChannelsHandle->GetNumChildren(OutNumChildren)
158   Если (ChildIndex < OutNumChildren)
160     Объявляет — bool Value;
161     Вызывает LightingChannelsHandle->GetChildHandle(ChildIndex)->GetValue(Value)
162     Возвращает Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
166 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1027864"></a>

## FLightingChannelsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 17 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FLightingChannelsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027856)

<a id="sym-1027865"></a>

## FLightingChannelsCustomization::FLightingChannelsCustomization

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 19 · function

```
FLightingChannelsCustomization::FLightingChannelsCustomization()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1027866"></a>

## FLightingChannelsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 21 · prototype

```
UE_API void FLightingChannelsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027857)

<a id="sym-1027867"></a>

## FLightingChannelsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 22 · prototype

```
UE_API void FLightingChannelsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027858)

<a id="sym-1027868"></a>

## FLightingChannelsCustomization::GetStructPropertyNameText

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 26 · prototype

```
UE_API FText FLightingChannelsCustomization::GetStructPropertyNameText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027859)

<a id="sym-1027869"></a>

## FLightingChannelsCustomization::GetStructPropertyTooltipText

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 27 · prototype

```
UE_API FText FLightingChannelsCustomization::GetStructPropertyTooltipText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027860)

<a id="sym-1027870"></a>

## FLightingChannelsCustomization::IsLightingChannelButtonEditable

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 29 · prototype

```
UE_API bool FLightingChannelsCustomization::IsLightingChannelButtonEditable(uint32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027861)

<a id="sym-1027871"></a>

## FLightingChannelsCustomization::OnButtonCheckedStateChanged

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 30 · prototype

```
UE_API void FLightingChannelsCustomization::OnButtonCheckedStateChanged(ECheckBoxState NewState,uint32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027862)

<a id="sym-1027872"></a>

## FLightingChannelsCustomization::GetButtonCheckedState

Source/Editor/DetailCustomizations/Private/LightingChannelsCustomization.h, строка 31 · prototype

```
UE_API ECheckBoxState FLightingChannelsCustomization::GetButtonCheckedState(uint32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027863)

<a id="sym-1027873"></a>

## FLinearColorRampCustomization::FLinearColorRampCustomization

Source/Editor/DetailCustomizations/Private/LinearColorRampCustomization.cpp, строка 10 · function

```
FLinearColorRampCustomization::FLinearColorRampCustomization(const FLinearColorRampCustomizationArgs InArgs)
```

AST · строки 10–13

```
11 Инициализирует — : Args(InArgs)
12 Пустое тело функции.
```

<a id="sym-1027874"></a>

## FLinearColorRampCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/LinearColorRampCustomization.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FLinearColorRampCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FLinearColorRampCustomization>()
```

<a id="sym-1027875"></a>

## FLinearColorRampCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/LinearColorRampCustomization.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FLinearColorRampCustomization::MakeInstance(const FLinearColorRampCustomizationArgs InArgs)
```

AST · строки 20–23

```
22 Возвращает MakeShared<FLinearColorRampCustomization>(InArgs)
```

<a id="sym-1027876"></a>

## FLinearColorRampCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/LinearColorRampCustomization.cpp, строка 25 · function

```
void FLinearColorRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–52

```
27 Если (const FStructProperty* const StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
29   Если (StructProperty->Struct == FLinearColorRamp::StaticStruct())
31     Объявляет — void* Data = nullptr;
33     Если (PropertyHandle->GetValueData(Data) == FPropertyAccess::Success)
35       Объявляет — FLinearColorRamp* ColorRamp = reinterpret_cast<FLinearColorRamp*>(Data);
37       Объявляет — TSharedPtr<SColorGradientEditor> GradientEditor;
39       Операция — HeaderRow [ SAssignNew(GradientEditor, SColorGradientEditor) .ViewMinInput(0.0f) .ViewMaxInput(1.0f) .ClampStopsToViewRange(true) .WithAlphaChannel(Args.bWithAlphaChannel) ]
48       Вызывает GradientEditor->SetCurveOwner(ColorRamp)
```

<a id="sym-1027877"></a>

## GetFriendlyNameFromLinuxShaderFormat

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 54 · function

```
FText GetFriendlyNameFromLinuxShaderFormat(const FName InShaderFormat)
```

AST · строки 54–85

```
56 Объявляет — FText FriendlyRHIName;
58 Если (InShaderFormat == NAME_GLSL_150_ES31)
60   Записывает в FriendlyRHIName значение LOCTEXT("OpenGL3ES31", "OpenGL 3 (Mobile, Experimental)")
62 Иначе
62   Если (InShaderFormat == NAME_VULKAN_ES3_1_ANDROID || InShaderFormat == NAME_VULKAN_ES3_1)
64     Записывает в FriendlyRHIName значение LOCTEXT("Vulkan ES31", "Vulkan Mobile (ES3.1)")
66   Иначе
66     Если (InShaderFormat == NAME_VULKAN_SM5)
68       Записывает в FriendlyRHIName значение LOCTEXT("VulkanSM5", "Vulkan Desktop (SM5)")
70     Иначе
70       Если (InShaderFormat == NAME_VULKAN_SM6)
72         Записывает в FriendlyRHIName значение LOCTEXT("VulkanSM6", "Vulkan Desktop (SM6)")
74       Иначе
74         Если (InShaderFormat == TEXT("GLSL_430"))
77           Записывает в FriendlyRHIName значение FText::GetEmpty()
79         Иначе
81           Записывает в FriendlyRHIName значение LOCTEXT("UnknownRHI", "UnknownRHI")
84 Возвращает FriendlyRHIName
```

<a id="sym-1027878"></a>

## FLinuxTargetSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 88 · function

```
TSharedRef<IDetailCustomization> FLinuxTargetSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLinuxTargetSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает MakeShareable(new FLinuxTargetSettingsDetails)
```

<a id="sym-1027879"></a>

## GetLinuxSplashFilename

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 103 · function

```
FString GetLinuxSplashFilename(ELinuxImageScope::Type Scope,bool bIsEditorSplash)
```

AST · строки 103–128

```
105 Объявляет — FString Filename;
107 Если (Scope == ELinuxImageScope::Engine)
109   Записывает в Filename значение FPaths::EngineContentDir()
111 Иначе
113   Записывает в Filename значение FPaths::ProjectContentDir()
116 Если (bIsEditorSplash)
118   Обновляет Filename операцией /= с LinuxTargetSettingsDetailsConstants::EditorSplashFileName
120 Иначе
122   Обновляет Filename операцией /= с LinuxTargetSettingsDetailsConstants::GameSplashFileName
125 Записывает в Filename значение FPaths::ConvertRelativePathToFull(Filename)
127 Возвращает Filename
```

<a id="sym-1027880"></a>

## GetLinuxIconFilename

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 131 · function

```
FString GetLinuxIconFilename(ELinuxImageScope::Type Scope)
```

AST · строки 131–151

```
133 Если (Scope == ELinuxImageScope::Engine)
135   Объявляет — FString Filename = FPaths::EngineDir() / FString(TEXT("Source/Runtime/Launch/Resources/Linux/UnrealEngine.png"));
136   Возвращает FPaths::ConvertRelativePathToFull(Filename)
138 Иначе
140   Объявляет — FString Filename = FPaths::ProjectDir() / TEXT("Build/Linux/Application.png");
141   Если (!FPaths::FileExists(Filename))
143     Объявляет — FString LegacyFilename = FPaths::GameSourceDir() / FString(FApp::GetProjectName()) / FString(TEXT("Resources/Linux")) / FString(FApp::GetProjectName()) + TEXT(".icns");
144     Если (FPaths::FileExists(LegacyFilename))
146       Записывает в Filename значение LegacyFilename
149   Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-1027881"></a>

## FLinuxTargetSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 153 · function

```
void FLinuxTargetSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 153–275

```
156 Объявляет — ITargetPlatformSettings* TargetPlatformSettings = FModuleManager::GetModuleChecked<ITargetPlatformSettingsModule>("LinuxTargetPlatformSettings").GetTargetPlatformSettings()[0];
157 Записывает в TargetShaderFormatsDetails значение MakeShareable(new FShaderFormatsPropertyDetails(&DetailBuilder))
158 Вызывает TargetShaderFormatsDetails->CreateTargetShaderFormatsPropertyView(TargetPlatformSettings, &GetFriendlyNameFromLinuxShaderFormat)
161 Объявляет — const FText EditorSplashDesc(LOCTEXT("EditorSplashLabel", "Editor Splash"));
162 Объявляет — IDetailCategoryBuilder& SplashCategoryBuilder = DetailBuilder.EditCategory(TEXT("Splash"));
163 Объявляет — FDetailWidgetRow& EditorSplashWidgetRow = SplashCategoryBuilder.AddCustomRow(EditorSplashDesc);
165 Объявляет — const FString EditorSplash_TargetImagePath = GetLinuxSplashFilename(ELinuxImageScope::GameOverride, true);
166 Объявляет — const FString EditorSplash_DefaultImagePath = GetLinuxSplashFilename(ELinuxImageScope::Engine, true);
168 Объявляет — TArray<FString> ImageExtensions;
169 Вызывает ImageExtensions.Add(TEXT("png"))
170 Вызывает ImageExtensions.Add(TEXT("jpg"))
171 Вызывает ImageExtensions.Add(TEXT("bmp"))
173 Операция — EditorSplashWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(EditorSplashDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, EditorSplash_DefaultImagePath, EditorSplash_TargetImagePath) .FileDescription(EditorSplashDesc) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FLinuxTargetSettingsDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FLinuxTargetSettingsDetails::HandlePostExternalIconCopy)) .DeleteTargetWhenDefaultChosen(true) .FileExtensions(ImageExtensions) .DeletePreviousTargetWhenExtensionChanges(true) ] ]
205 Объявляет — const FText GameSplashDesc(LOCTEXT("GameSplashLabel", "Game Splash"));
206 Объявляет — FDetailWidgetRow& GameSplashWidgetRow = SplashCategoryBuilder.AddCustomRow(GameSplashDesc);
207 Объявляет — const FString GameSplash_TargetImagePath = GetLinuxSplashFilename(ELinuxImageScope::GameOverride, false);
208 Объявляет — const FString GameSplash_DefaultImagePath = GetLinuxSplashFilename(ELinuxImageScope::Engine, false);
210 Операция — GameSplashWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(GameSplashDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, GameSplash_DefaultImagePath, GameSplash_TargetImagePath) .FileDescription(GameSplashDesc) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FLinuxTargetSettingsDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FLinuxTargetSettingsDetails::HandlePostExternalIconCopy)) .DeleteTargetWhenDefaultChosen(true) .FileExtensions(ImageExtensions) .DeletePreviousTargetWhenExtensionChanges(true) ] ]
242 Объявляет — IDetailCategoryBuilder& IconsCategoryBuilder = DetailBuilder.EditCategory(TEXT("Icon"));
243 Объявляет — FDetailWidgetRow& GameIconWidgetRow = IconsCategoryBuilder.AddCustomRow(LOCTEXT("GameIconLabel", "Game Icon"));
244 Операция — GameIconWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("GameIconLabel", "Game Icon")) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, GetLinuxIconFilename(ELinuxImageScope::Engine), GetLinuxIconFilename(ELinuxImageScope::GameOverride)) .FileDescription(GameSplashDesc) .OnPreExternalImageCopy(FOnPreExternalImageCopy::CreateSP(this, &FLinuxTargetSettingsDetails::HandlePreExternalIconCopy)) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FLinuxTargetSettingsDetails::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FLinuxTargetSettingsDetails::HandlePostExternalIconCopy)) ] ]
274 Вызывает AudioPluginWidgetManager.BuildAudioCategory(DetailBuilder, FString(TEXT("Linux")))
```

<a id="sym-1027882"></a>

## FLinuxTargetSettingsDetails::HandlePreExternalIconCopy

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 278 · function

```
bool FLinuxTargetSettingsDetails::HandlePreExternalIconCopy(const FString & InChosenImage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 278–281

```
280 Возвращает true
```

<a id="sym-1027883"></a>

## FLinuxTargetSettingsDetails::GetPickerPath

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 284 · function

```
FString FLinuxTargetSettingsDetails::GetPickerPath()
```

AST · строки 284–287

```
286 Возвращает FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)
```

<a id="sym-1027884"></a>

## FLinuxTargetSettingsDetails::HandlePostExternalIconCopy

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 290 · function

```
bool FLinuxTargetSettingsDetails::HandlePostExternalIconCopy(const FString & InChosenImage)
```

AST · строки 290–294

```
292 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InChosenImage))
293 Возвращает true
```

<a id="sym-1027885"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceSelected

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 296 · function

```
void FLinuxTargetSettingsDetails::HandleAudioDeviceSelected(FString AudioDeviceName,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Передаёт управление PropertyHandle->SetValue с аргументами AudioDeviceName. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает PropertyHandle->SetValue(AudioDeviceName)
```

<a id="sym-1027886"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceBoxForegroundColor

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 301 · function

```
FSlateColor FLinuxTargetSettingsDetails::HandleAudioDeviceBoxForegroundColor(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 301–318

```
303 Объявляет — FString Value;
305 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
307   Если (Value.IsEmpty() || IsValidAudioDeviceName(Value))
309     Объявляет — static const FName InvertedForegroundName("InvertedForeground");
312     Возвращает FAppStyle::GetSlateColor(InvertedForegroundName)
317 Возвращает FLinearColor::Red
```

<a id="sym-1027887"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxText

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 320 · function

```
FText FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 320–332

```
322 Объявляет — FString Value;
324 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
326   Объявляет — FString LinuxAudioDeviceName;
327   Вызывает GConfig->GetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("AudioDevice"), LinuxAudioDeviceName, GEngineIni)
328   Возвращает FText::FromString(LinuxAudioDeviceName)
331 Возвращает FText::GetEmpty()
```

<a id="sym-1027888"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 334 · function

```
void FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextChanged(const FText & InText,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 334–337

```
336 Вызывает PropertyHandle->SetValue(InText.ToString())
```

<a id="sym-1027889"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextComitted

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 339 · function

```
void FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextComitted(const FText & InText,ETextCommit::Type CommitType,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 339–348

```
341 Объявляет — FString Value;
344 Если ((PropertyHandle->GetValue(Value) != FPropertyAccess::Success) || !IsValidAudioDeviceName(Value))
346   Вызывает PropertyHandle->SetValue(FString())
```

<a id="sym-1027890"></a>

## FLinuxTargetSettingsDetails::IsValidAudioDeviceName

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 350 · function

```
bool FLinuxTargetSettingsDetails::IsValidAudioDeviceName(const FString & InDeviceName) const
```

AST · строки 350–373

```
352 Объявляет — bool bIsValid = false;
354 Ветка препроцессора — #if WITH_ENGINE
355   Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
356   Если (AudioDevice)
358     Объявляет — TArray<FString> DeviceNames;
359     Вызывает AudioDevice->GetAudioDeviceList(DeviceNames)
361     Перебор — for (FString& DeviceName : DeviceNames)
363       Если (InDeviceName == DeviceName)
365         Записывает в bIsValid значение true
366         Выходит из ближайшего цикла или switch — break;
372 Возвращает bIsValid
```

<a id="sym-1027891"></a>

## FLinuxTargetSettingsDetails::MakeAudioDeviceMenu

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.cpp, строка 375 · function

```
TSharedRef<SWidget> FLinuxTargetSettingsDetails::MakeAudioDeviceMenu(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 375–405

```
377 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
379 Ветка препроцессора — #if WITH_ENGINE
380   Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
381   Если (AudioDevice)
383     Объявляет — TArray<FString> AudioDeviceNames;
384     Вызывает AudioDevice->GetAudioDeviceList(AudioDeviceNames)
387     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AudioDevicesSectionHeader", "Audio Devices"))
389     Цикл — for (int32 i = 0; i < AudioDeviceNames.Num(); i++)
391       Объявляет — FUIAction Action(FExecuteAction::CreateRaw(this, &FLinuxTargetSettingsDetails::HandleAudioDeviceSelected, AudioDeviceNames[i], PropertyHandle));
392       Вызывает MenuBuilder.AddMenuEntry( FText::FromString(AudioDeviceNames[i]), FText::FromString(TEXT("")), FSlateIcon(), Action )
400     Вызывает MenuBuilder.EndSection()
404 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1027892"></a>

## FLinuxTargetSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FLinuxTargetSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027878)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027893"></a>

## FLinuxTargetSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 31 · prototype

```
void FLinuxTargetSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027881)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027894"></a>

## FLinuxTargetSettingsDetails::HandlePreExternalIconCopy

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 35 · prototype

```
bool FLinuxTargetSettingsDetails::HandlePreExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027882)

Комментарий исходника

```
Delegate handler for before an icon is copied
```

<a id="sym-1027895"></a>

## FLinuxTargetSettingsDetails::GetPickerPath

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 38 · prototype

```
FString FLinuxTargetSettingsDetails::GetPickerPath()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027883)

Комментарий исходника

```
Delegate handler to get the path to start picking from
```

<a id="sym-1027896"></a>

## FLinuxTargetSettingsDetails::HandlePostExternalIconCopy

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 41 · prototype

```
bool FLinuxTargetSettingsDetails::HandlePostExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027884)

Комментарий исходника

```
Delegate handler to set the path to start picking from
```

<a id="sym-1027897"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceSelected

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 44 · prototype

```
void FLinuxTargetSettingsDetails::HandleAudioDeviceSelected(FString AudioDeviceName,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027885)

Комментарий исходника

```
Handles when a new audio device is selected from list of available audio devices.
```

<a id="sym-1027898"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceBoxForegroundColor

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 47 · prototype

```
FSlateColor FLinuxTargetSettingsDetails::HandleAudioDeviceBoxForegroundColor(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027886)

Комментарий исходника

```
Handles changing the foreground color of the audio device box.
```

<a id="sym-1027899"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxText

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 50 · prototype

```
FText FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxText(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027887)

Комментарий исходника

```
Handles getting text of the audio device list text block.
```

<a id="sym-1027900"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextChanged

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 53 · prototype

```
void FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextChanged(const FText & InText,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027888)

Комментарий исходника

```
Handles text changes in the audio device list text block.
```

<a id="sym-1027901"></a>

## FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextComitted

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 56 · prototype

```
void FLinuxTargetSettingsDetails::HandleAudioDeviceTextBoxTextComitted(const FText & InText,ETextCommit::Type CommitType,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027889)

Комментарий исходника

```
Handles committing changes in the audio list text block.
```

<a id="sym-1027902"></a>

## FLinuxTargetSettingsDetails::IsValidAudioDeviceName

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 61 · prototype

```
bool FLinuxTargetSettingsDetails::IsValidAudioDeviceName(const FString & InDeviceName) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027890)

Комментарий исходника

```
Checks if the device name is valid.
```

<a id="sym-1027903"></a>

## FLinuxTargetSettingsDetails::MakeAudioDeviceMenu

Source/Editor/DetailCustomizations/Private/LinuxTargetSettingsDetails.h, строка 64 · prototype

```
TSharedRef<SWidget> FLinuxTargetSettingsDetails::MakeAudioDeviceMenu(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027891)

Комментарий исходника

```
Creates a widget for the audio device picker.
```

<a id="sym-1027904"></a>

## FLocalLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LocalLightComponentDetails.cpp, строка 30 · function

```
TSharedRef<IDetailCustomization> FLocalLightComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FLocalLightComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable( new FLocalLightComponentDetails )
```

<a id="sym-1027905"></a>

## FLocalLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LocalLightComponentDetails.cpp, строка 35 · function

```
void FLocalLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 35–44

```
37 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
38 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
39 Объявляет — ULocalLightComponent* Component = Cast<ULocalLightComponent>(Objects[0].Get());
41 Объявляет — IDetailCategoryBuilder& LightCategory = DetailBuilder.EditCategory("Light", FText::GetEmpty(), ECategoryPriority::TypeSpecific);
42 Вызывает LightCategory.AddProperty( DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(ULocalLightComponent, AttenuationRadius), ULocalLightComponent::StaticClass() ) )
```

<a id="sym-1027906"></a>

## FLocalLightComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/LocalLightComponentDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FLocalLightComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027904)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027907"></a>

## FLocalLightComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/LocalLightComponentDetails.h, строка 19 · prototype

```
void FLocalLightComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027905)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027908"></a>

## FMarginStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FMarginStructCustomization::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShareable( new FMarginStructCustomization() )
```

<a id="sym-1027909"></a>

## FMarginStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 35 · function

```
void FMarginStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST с фрагментами · строки 35–70

```
37 Записывает в StructPropertyHandle значение InStructPropertyHandle
39 Объявляет — const FString& UVSpaceString( StructPropertyHandle->GetProperty()->GetMetaData( TEXT( "UVSpace" ) ) );
40 Записывает в bIsMarginUsingUVSpace значение UVSpaceString.Len() > 0 && UVSpaceString == TEXT( "true" )
42 Записывает в NumericInterface значение MakeShareable(new TDefaultNumericTypeInterface<float>)
44 Объявляет — uint32 NumChildren;
45 Вызывает StructPropertyHandle->GetNumChildren( NumChildren )
47 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
49   Вызывает ChildPropertyHandles.Add( StructPropertyHandle->GetChildHandle( ChildIndex ).ToSharedRef() )
52 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
54 Вызывает HeaderRow.IsEnabled(TAttribute<bool>(InStructPropertyHandle, &IPropertyHandle::IsEditable))
55 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth( 250.0f ) .MaxDesiredWidth( 250.0f ) [ SAssignNew( HorizontalBox, SHorizontalBox ) ]
66 Операция — HorizontalBox->AddSlot() [ MakePropertyWidget() ]
```

<a id="sym-1027910"></a>

## FMarginStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 72 · function

```
void FMarginStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 72–92

```
74 Объявляет — const uint32 NumChildren = ChildPropertyHandles.Num();
76 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
78   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = ChildPropertyHandles[ ChildIndex ];
79   Объявляет — IDetailPropertyRow& PropertyRow = StructBuilder.AddProperty( ChildHandle );
80   Операция — PropertyRow .IsEnabled(TAttribute<bool>(ChildHandle, &IPropertyHandle::IsEditable)) .CustomWidget() .NameContent() [ ChildHandle->CreatePropertyNameWidget( ChildHandle->GetPropertyDisplayName() ) ] .ValueContent() [ MakeChildPropertyWidget( ChildIndex ) ]
```

<a id="sym-1027911"></a>

## FMarginStructCustomization::MakePropertyWidget

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 94 · function

```
TSharedRef<SEditableTextBox> FMarginStructCustomization::MakePropertyWidget()
```

AST · строки 94–106

```
96 Возвращает SAssignNew( MarginEditableTextBox,SEditableTextBox ) .Text( this, &FMarginStructCustomization::GetMarginText ) .ToolTipText( NSLOCTEXT( "UnrealEd", "MarginPropertyToolTip", "Margin values" ) ) .OnTextCommitted( this, &FMarginStructCustomization::OnMarginTextCommitted ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .SelectAllTextWhenFocused( true ) .SelectAllTextOnCommit( true ) .ClearKeyboardFocusOnCommit( false )
```

<a id="sym-1027912"></a>

## FMarginStructCustomization::MakeChildPropertyWidget

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 108 · function

```
TSharedRef<SWidget> FMarginStructCustomization::MakeChildPropertyWidget(int32 PropertyIndex) const
```

AST · строки 108–126

```
110 Возвращает SNew(SNumericEntryBox<float>) .Value(this, &FMarginStructCustomization::OnGetValue, PropertyIndex) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(const_cast<FMarginStructCustomization*>(this), &FMarginStructCustomization::OnValueCommitted, PropertyIndex) .OnValueChanged(const_cast<FMarginStructCustomization*>(this), &FMarginStructCustomization::OnValueChanged, PropertyIndex) .OnBeginSliderMovement(const_cast<FMarginStructCustomization*>(this), &FMarginStructCustomization::OnBeginSliderMovement) .OnEndSliderMovement(const_cast<FMarginStructCustomization*>(this), &FMarginStructCustomization::OnEndSliderMovement) .LabelVAlign(VAlign_Center) .AllowSpin(bIsMarginUsingUVSpace ? true : false) .MinValue(bIsMarginUsingUVSpace ? 0.0f : TNumericLimits<float>::Lowest()) .MaxValue(bIsMarginUsingUVSpace ? 1.0f : TNumericLimits<float>::Max()) .MinSliderValue(bIsMarginUsingUVSpace ? 0.0f : TNumericLimits<float>::Lowest()) .MaxSliderValue(bIsMarginUsingUVSpace ? 1.0f : TNumericLimits<float>::Max()) .TypeInterface(NumericInterface)
```

<a id="sym-1027913"></a>

## FMarginStructCustomization::GetMarginText

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 128 · function

```
FText FMarginStructCustomization::GetMarginText() const
```

AST · строки 128–131

```
130 Возвращает FText::FromString( GetMarginTextFromProperties() )
```

<a id="sym-1027914"></a>

## FMarginStructCustomization::OnMarginTextCommitted

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 133 · function

```
void FMarginStructCustomization::OnMarginTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 133–236

```
135 Объявляет — FString InString( InText.ToString() );
137 Объявляет — bool bError = false;
139 Если ( InCommitType != ETextCommit::OnCleared )
141   Объявляет — TArray<float> PropertyValues;
143   Цикл с условием — while( InString.Len() > 0 && !bError )
145     Объявляет — FString LeftString;
146     Объявляет — const bool bSuccess = InString.Split( TEXT( "," ), &LeftString, &InString );
148     Если ( !InString.IsEmpty() && ((bSuccess && !LeftString.IsEmpty()) || !bSuccess) )
150       Если ( !bSuccess )
152         Записывает в LeftString значение InString
153         Вызывает InString.Empty()
156       Вызывает LeftString.TrimStartAndEndInline()
158       Объявляет — float Value = 0.f;
159       Объявляет — TOptional<float> NumericValue = NumericInterface->FromString(LeftString, Value);
160       Если (NumericValue.IsSet())
162         Записывает в Value значение NumericValue.GetValue()
163         Вызывает PropertyValues.Add( bIsMarginUsingUVSpace ? FMath::Clamp( Value, 0.0f, 1.0f ) : FMath::Max( Value, 0.0f ) )
165       Иначе
167         Записывает в bError значение true
170     Иначе
172       Записывает в bError значение true
177   Если ( !bError )
180     Объявляет — FMargin NewMargin;
182     Если ( PropertyValues.Num() == 1 )
185       Записывает в NewMargin значение FMargin( PropertyValues[0] )
187     Иначе
187       Если ( PropertyValues.Num() == 2 )
190         Записывает в NewMargin значение FMargin( PropertyValues[0], PropertyValues[1] )
192       Иначе
192         Если ( PropertyValues.Num() == 4 )
194           Записывает в NewMargin.Left значение PropertyValues[0]
195           Записывает в NewMargin.Top значение PropertyValues[1]
196           Записывает в NewMargin.Right значение PropertyValues[2]
197           Записывает в NewMargin.Bottom значение PropertyValues[3]
199         Иначе
201           Записывает в bError значение true
205     Если (!bError)
207       Если (bIsMarginUsingUVSpace)
209         Если (NewMargin.Left + NewMargin.Right > 1.0f)
211           Записывает в NewMargin.Left значение 1.0f - NewMargin.Right
214         Если (NewMargin.Top + NewMargin.Bottom > 1.0f)
216           Записывает в NewMargin.Top значение 1.0f - NewMargin.Bottom
220       Объявляет — FScopedTransaction Transaction(FText::Format(NSLOCTEXT("FMarginStructCustomization", "SetMarginProperty", "Edit {0}"), StructPropertyHandle->GetPropertyDisplayName()));
222       Вызывает ChildPropertyHandles[0]->SetValue(NewMargin.Left)
223       Вызывает ChildPropertyHandles[1]->SetValue(NewMargin.Top)
224       Вызывает ChildPropertyHandles[2]->SetValue(NewMargin.Right)
225       Вызывает ChildPropertyHandles[3]->SetValue(NewMargin.Bottom)
227       Вызывает MarginEditableTextBox->SetError( FString() )
231   Если ( bError )
233     Вызывает MarginEditableTextBox->SetError( NSLOCTEXT( "UnrealEd", "InvalidMarginText", "Valid Margin formats are:\nUniform Margin; eg. 0.5\nHorizontal / Vertical Margins; eg. 2, 3\nLeft / Top / Right / Bottom Margins; eg. 0.2, 1, 1.5, 3" ) )
```

<a id="sym-1027915"></a>

## FMarginStructCustomization::GetMarginTextFromProperties

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 238 · function

```
FString FMarginStructCustomization::GetMarginTextFromProperties() const
```

AST · строки 238–278

```
240 Объявляет — FString MarginText;
241 Объявляет — float PropertyValues[ 4 ];
242 Объявляет — bool bMultipleValues = false;
244 Цикл — for( int32 PropertyIndex = 0; PropertyIndex < 4 && !bMultipleValues; ++PropertyIndex )
246   Объявляет — const FPropertyAccess::Result Result = ChildPropertyHandles[ PropertyIndex ]->GetValue( PropertyValues[ PropertyIndex ] );
247   Если ( Result == FPropertyAccess::MultipleValues )
249     Записывает в bMultipleValues значение true
253 Если ( bMultipleValues )
255   Записывает в MarginText значение NSLOCTEXT( "PropertyEditor", "MultipleValues", "Multiple Values" ).ToString()
257 Иначе
259   Если ( PropertyValues[ 0 ] == PropertyValues[ 1 ] && PropertyValues[ 1 ] == PropertyValues[ 2 ] && PropertyValues[ 2 ] == PropertyValues[ 3 ] )
262     Записывает в MarginText значение FString::SanitizeFloat( PropertyValues[ 0 ] )
264   Иначе
264     Если ( PropertyValues[ 0 ] == PropertyValues[ 2 ] && PropertyValues[ 1 ] == PropertyValues[ 3 ] )
267       Записывает в MarginText значение FString::SanitizeFloat( PropertyValues[ 0 ] ) + FString( ", " ) + FString::SanitizeFloat( PropertyValues[ 1 ] )
269     Иначе
272       Записывает в MarginText значение FString::SanitizeFloat( PropertyValues[ 0 ] ) + FString( ", " ) + FString::SanitizeFloat( PropertyValues[ 1 ] ) + FString( ", " ) + FString::SanitizeFloat( PropertyValues[ 2 ] ) + FString( ", " ) + FString::SanitizeFloat( PropertyValues[ 3 ] )
277 Возвращает MarginText
```

<a id="sym-1027916"></a>

## FMarginStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 281 · function

```
TOptional<float> FMarginStructCustomization::OnGetValue(int32 PropertyIndex) const
```

AST · строки 281–291

```
283 Объявляет — TSharedRef<IPropertyHandle> ChildHandle = ChildPropertyHandles[ PropertyIndex ];
284 Объявляет — float FloatVal = 0.0f;
285 Если ( ChildHandle->GetValue( FloatVal ) == FPropertyAccess::Success )
287   Возвращает TOptional<float>( FloatVal )
290 Возвращает TOptional<float>()
```

<a id="sym-1027917"></a>

## FMarginStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 293 · function

```
void FMarginStructCustomization::OnBeginSliderMovement()
```

AST · строки 293–298

```
295 Записывает в bIsUsingSlider значение true
297 Вызывает GEditor->BeginTransaction( FText::Format( NSLOCTEXT("FMarginStructCustomization", "SetMarginProperty", "Edit {0}"), StructPropertyHandle->GetPropertyDisplayName() ) )
```

<a id="sym-1027918"></a>

## FMarginStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 300 · function

```
void FMarginStructCustomization::OnEndSliderMovement(float NewValue)
```

AST · строки 300–305

```
302 Записывает в bIsUsingSlider значение false
304 Вызывает GEditor->EndTransaction()
```

<a id="sym-1027919"></a>

## FMarginStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 307 · function

```
void FMarginStructCustomization::OnValueCommitted(float NewValue,ETextCommit::Type CommitType,int32 PropertyIndex)
```

AST · строки 307–311

```
309 Объявляет — TSharedRef<IPropertyHandle> ChildHandle = ChildPropertyHandles[ PropertyIndex ];
310 Вызывает ChildHandle->SetValue( NewValue )
```

<a id="sym-1027920"></a>

## FMarginStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/MarginCustomization.cpp, строка 313 · function

```
void FMarginStructCustomization::OnValueChanged(float NewValue,int32 PropertyIndex)
```

AST · строки 313–321

```
315 Если ( bIsUsingSlider )
317   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = ChildPropertyHandles[ PropertyIndex ];
318   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::InteractiveChange;
319   Вызывает ChildHandle->SetValue( NewValue, Flags )
```

<a id="sym-1027921"></a>

## FMarginStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMarginStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027908)

<a id="sym-1027922"></a>

## FMarginStructCustomization::FMarginStructCustomization

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 24 · function

```
FMarginStructCustomization::FMarginStructCustomization()
```

AST · строки 24–26

```
25 Инициализирует — : bIsUsingSlider( false )
26 Пустое тело функции.
```

<a id="sym-1027923"></a>

## FMarginStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 29 · prototype

```
void FMarginStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027909)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1027924"></a>

## FMarginStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 31 · prototype

```
void FMarginStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027910)

<a id="sym-1027925"></a>

## FMarginStructCustomization::MakePropertyWidget

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 38 · prototype

```
TSharedRef<SEditableTextBox> FMarginStructCustomization::MakePropertyWidget()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027911)

Комментарий исходника

```
Make the margin property widget
```

<a id="sym-1027926"></a>

## FMarginStructCustomization::MakeChildPropertyWidget

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 45 · prototype

```
TSharedRef<SWidget> FMarginStructCustomization::MakeChildPropertyWidget(int32 PropertyIndex) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027912)

Комментарий исходника

```
Make the widget for the specified property

@param PropertyIndex	The index of the child property to the make the widget for
```

<a id="sym-1027927"></a>

## FMarginStructCustomization::GetMarginText

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 50 · prototype

```
FText FMarginStructCustomization::GetMarginText() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027913)

Комментарий исходника

```
Get the margin property value as text
```

<a id="sym-1027928"></a>

## FMarginStructCustomization::OnMarginTextCommitted

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 55 · prototype

```
void FMarginStructCustomization::OnMarginTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027914)

Комментарий исходника

```
Delegate to commit margin text
```

<a id="sym-1027929"></a>

## FMarginStructCustomization::GetMarginTextFromProperties

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 60 · prototype

```
FString FMarginStructCustomization::GetMarginTextFromProperties() const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027915)

Комментарий исходника

```
Update the margin text from the margin property values
```

<a id="sym-1027930"></a>

## FMarginStructCustomization::OnGetValue

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 68 · prototype

```
TOptional<float> FMarginStructCustomization::OnGetValue(int32 PropertyIndex) const
```

[Разбор связанной реализации](symbols-1028.md#sym-1027916)

Комментарий исходника

```
Gets the value as a float for the provided property handle

@param PropertyIndex	The index of the child property to get the value from
@return The value or unset if it could not be accessed
```

<a id="sym-1027931"></a>

## FMarginStructCustomization::OnValueCommitted

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 77 · prototype

```
void FMarginStructCustomization::OnValueCommitted(float NewValue,ETextCommit::Type CommitType,int32 PropertyIndex)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027919)

Комментарий исходника

```
Called when the value is committed from the property editor

@param NewValue		The new value of the property as a float
@param CommitType	How the value was committed (unused)
@param PropertyIndex	The index of the child property that the new value is for
```

<a id="sym-1027932"></a>

## FMarginStructCustomization::OnValueChanged

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 85 · prototype

```
void FMarginStructCustomization::OnValueChanged(float NewValue,int32 PropertyIndex)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027920)

Комментарий исходника

```
Called when the value is changed in the property editor

@param NewValue		The new value of the property as a float
@param PropertyIndex	The index of the child property that the new value is for
```

<a id="sym-1027933"></a>

## FMarginStructCustomization::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 90 · prototype

```
void FMarginStructCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027917)

Комментарий исходника

```
Called when a value starts to be changed by a slider
```

<a id="sym-1027934"></a>

## FMarginStructCustomization::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/MarginCustomization.h, строка 95 · prototype

```
void FMarginStructCustomization::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027918)

Комментарий исходника

```
Called when a value stops being changed by a slider
```

<a id="sym-1027935"></a>

## FMaterialAttributePropertyDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FMaterialAttributePropertyDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialAttributePropertyDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeShareable(new FMaterialAttributePropertyDetails)
```

<a id="sym-1027936"></a>

## FMaterialAttributePropertyDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.cpp, строка 32 · function

```
void FMaterialAttributePropertyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 32–72

```
35 Вызывает FMaterialAttributeDefinitionMap::GetAttributeNameToIDList(AttributeNameToIDList)
37 Объявляет — static const FString ExcludedFrontMaterialName = FString("FrontMaterial");
39 Вызывает AttributeDisplayNameList.Empty(AttributeNameToIDList.Num())
40 Перебор — for (const TPair<FString, FGuid>& NameGUIDPair : AttributeNameToIDList)
44   Если (NameGUIDPair.Key != ExcludedFrontMaterialName)
46     Вызывает AttributeDisplayNameList.Add(MakeShareable(new FString(NameGUIDPair.Key)))
51 Объявляет — TSharedPtr<IPropertyHandle> PropertyGetArray = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialExpressionGetMaterialAttributes, AttributeGetTypes));
52 Объявляет — TSharedPtr<IPropertyHandle> PropertySetArray = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialExpressionSetMaterialAttributes, AttributeSetTypes));
53 Объявляет — TSharedPtr<IPropertyHandle> PropertyArray;
55 Если (PropertyGetArray->IsValidHandle())
57   Записывает в PropertyArray значение PropertyGetArray
59 Иначе
59   Если (PropertySetArray->IsValidHandle())
61     Записывает в PropertyArray значение PropertySetArray
64 Вызывает check(PropertyArray->IsValidHandle())
67 Объявляет — TSharedRef<FDetailArrayBuilder> ArrayChildBuilder = MakeShareable(new FDetailArrayBuilder(PropertyArray.ToSharedRef()));
68 Вызывает ArrayChildBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FMaterialAttributePropertyDetails::OnBuildChild))
70 Объявляет — IDetailCategoryBuilder& AttributesCategory = DetailLayout.EditCategory("MaterialAttributes", FText::GetEmpty(), ECategoryPriority::Important);
71 Вызывает AttributesCategory.AddCustomBuilder(ArrayChildBuilder)
```

<a id="sym-1027937"></a>

## FMaterialAttributePropertyDetails::OnBuildChild

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.cpp, строка 74 · function

```
void FMaterialAttributePropertyDetails::OnBuildChild(TSharedRef<IPropertyHandle> ChildHandle,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 74–127

```
77 Объявляет — IDetailPropertyRow& PropertyArrayRow = ChildrenBuilder.AddProperty(ChildHandle);
79 Объявляет — FPropertyComboBoxArgs ComboArgs( ChildHandle, FOnGetPropertyComboBoxStrings::CreateLambda([this](TArray<TSharedPtr<FString>>& OutComboBoxStrings, TArray<TSharedPtr<SToolTip>>& OutToolTips, TArray<bool>& OutRestrictedItems) -> void { OutComboBoxStrings = AttributeDisplayNameList; }), FOnGetPropertyComboBoxValue::CreateLambda( [this, ChildHandle]() -> FString { FString AttributeName; if (ChildHandle->IsValidHandle()) { // Convert attribute ID string to display name FString IDString; FGuid IDValue; ChildHandle->GetValueAsFormattedString(IDString); FGuid::ParseExact(IDString, EGuidFormats::Digits, IDValue); AttributeName = FMaterialAttributeDefinitionMap::GetAttributeName(IDValue); } return AttributeName; }), FOnPropertyComboBoxValueSelected::CreateLambda( [this, ChildHandle] (const FString& Selection) { if (ChildHandle->IsValidHandle()) { // Convert display name to attribute ID for (const auto& NameIDPair : AttributeNameToIDList) { if (NameIDPair.Key == Selection) { ChildHandle->SetValueFromFormattedString(NameIDPair.Value.ToString(EGuidFormats::Digits)); break; } } } }) );
115 Записывает в ComboArgs.ShowSearchForItemCount значение 1
118 Операция — PropertyArrayRow.CustomWidget() .NameContent() [ ChildHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyCustomizationHelpers::MakePropertyComboBox(ComboArgs) ]
```

<a id="sym-1027938"></a>

## FMaterialAttributePropertyDetails::OnBuildChild::__anon36fe98120102

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.cpp, строка 82 · function

```
void FMaterialAttributePropertyDetails::OnBuildChild::__anon36fe98120102(TArray<TSharedPtr<FString>>& OutComboBoxStrings, TArray<TSharedPtr<SToolTip>>& OutToolTips, TArray<bool>& OutRestrictedItems)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Записывает в OutComboBoxStrings значение AttributeDisplayNameList
```

<a id="sym-1027939"></a>

## FMaterialAttributePropertyDetails::OnBuildChild::__anon36fe98120202

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.cpp, строка 86 · function

```
FString FMaterialAttributePropertyDetails::OnBuildChild::__anon36fe98120202()
```

Лямбда AST · строки 86–98

```
85 Захват лямбды — [this, ChildHandle]
87 Объявляет — FString AttributeName;
88 Если (ChildHandle->IsValidHandle())
91   Объявляет — FString IDString;
91   Объявляет — FGuid IDValue;
92   Вызывает ChildHandle->GetValueAsFormattedString(IDString)
93   Вызывает FGuid::ParseExact(IDString, EGuidFormats::Digits, IDValue)
95   Записывает в AttributeName значение FMaterialAttributeDefinitionMap::GetAttributeName(IDValue)
97 Возвращает AttributeName
```

<a id="sym-1027940"></a>

## FMaterialAttributePropertyDetails::OnBuildChild::__anon36fe98120302

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.cpp, строка 100 · function

```
FMaterialAttributePropertyDetails::OnBuildChild::__anon36fe98120302(const FString& Selection)
```

Лямбда AST · строки 100–113

```
99 Захват лямбды — [this, ChildHandle]
101 Если (ChildHandle->IsValidHandle())
104   Перебор — for (const auto& NameIDPair : AttributeNameToIDList)
106     Если (NameIDPair.Key == Selection)
108       Вызывает ChildHandle->SetValueFromFormattedString(NameIDPair.Value.ToString(EGuidFormats::Digits))
109       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1027941"></a>

## FMaterialAttributePropertyDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FMaterialAttributePropertyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027935)

<a id="sym-1027942"></a>

## FMaterialAttributePropertyDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.h, строка 24 · prototype

```
void FMaterialAttributePropertyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027936)

<a id="sym-1027943"></a>

## FMaterialAttributePropertyDetails::OnBuildChild

Source/Editor/DetailCustomizations/Private/MaterialAttributePropertyDetails.h, строка 25 · prototype

```
void FMaterialAttributePropertyDetails::OnBuildChild(TSharedRef<IPropertyHandle> ChildHandle,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027937)

<a id="sym-1027944"></a>

## FMaterialExpressionTextureBaseDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FMaterialExpressionTextureBaseDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialExpressionTextureBaseDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeShareable(new FMaterialExpressionTextureBaseDetails)
```

<a id="sym-1027945"></a>

## FMaterialExpressionTextureBaseDetails::~FMaterialExpressionTextureBaseDetails

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.cpp, строка 32 · function

```
FMaterialExpressionTextureBaseDetails::~FMaterialExpressionTextureBaseDetails()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(DelegateHandle)
```

<a id="sym-1027946"></a>

## FMaterialExpressionTextureBaseDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.cpp, строка 37 · function

```
void FMaterialExpressionTextureBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 37–60

```
39 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
40 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
42 Если (Objects.Num() > 0)
44   Записывает в Expression значение CastChecked<UMaterialExpressionTextureBase>(Objects[0])
47 Записывает в EnumRestriction значение MakeShareable(new FPropertyRestriction(LOCTEXT("VirtualTextureSamplerMatch", "Sampler type must match VirtualTexture usage")))
48 Объявляет — TSharedPtr<IPropertyHandle> SamplerTypeHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureBase, SamplerType));
49 Вызывает SamplerTypeHandle->AddRestriction(EnumRestriction.ToSharedRef())
52 Объявляет — TSharedPtr<IPropertyHandle> TextureHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureBase, Texture));
53 Вызывает TextureHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FMaterialExpressionTextureBaseDetails::OnTextureChanged))
57 Записывает в DelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FMaterialExpressionTextureBaseDetails::OnPropertyChanged)
59 Вызывает OnTextureChanged()
```

<a id="sym-1027947"></a>

## FMaterialExpressionTextureBaseDetails::OnTextureChanged

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.cpp, строка 62 · function

```
void FMaterialExpressionTextureBaseDetails::OnTextureChanged()
```

AST · строки 62–83

```
64 Объявляет — bool bAllowVirtualTexture = true;
65 Объявляет — bool bAllowNonVirtualTexture = true;
66 Если (Expression.IsValid() && Expression->Texture)
68   Записывает в bAllowVirtualTexture значение Expression->Texture->VirtualTextureStreaming
69   Записывает в bAllowNonVirtualTexture значение !bAllowVirtualTexture
72 Вызывает EnumRestriction->RemoveAll()
74 Объявляет — const UEnum* MaterialSamplerTypeEnum = StaticEnum<EMaterialSamplerType>();
75 Цикл — for (int SamplerTypeIndex = 0; SamplerTypeIndex < SAMPLERTYPE_MAX; ++SamplerTypeIndex)
77   Объявляет — const bool bIsVirtualTexture = IsVirtualSamplerType((EMaterialSamplerType)SamplerTypeIndex);
78   Если ((bIsVirtualTexture && !bAllowVirtualTexture) || (!bIsVirtualTexture && !bAllowNonVirtualTexture))
80     Вызывает EnumRestriction->AddHiddenValue(MaterialSamplerTypeEnum->GetNameStringByValue(SamplerTypeIndex))
```

<a id="sym-1027948"></a>

## FMaterialExpressionTextureBaseDetails::OnPropertyChanged

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.cpp, строка 85 · function

```
void FMaterialExpressionTextureBaseDetails::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 85–97

```
87 Если (ObjectBeingModified == Expression && PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureBase, Texture))
90   Вызывает OnTextureChanged()
92 Иначе
92   Если (Expression.IsValid() && Expression->Texture == ObjectBeingModified && PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTexture, VirtualTextureStreaming))
95     Вызывает OnTextureChanged()
```

<a id="sym-1027949"></a>

## FMaterialExpressionTextureBaseDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FMaterialExpressionTextureBaseDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027944)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027950"></a>

## FMaterialExpressionTextureBaseDetails::~FMaterialExpressionTextureBaseDetails

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.h, строка 23 · prototype

```
FMaterialExpressionTextureBaseDetails::~FMaterialExpressionTextureBaseDetails()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027945)

<a id="sym-1027951"></a>

## FMaterialExpressionTextureBaseDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.h, строка 26 · prototype

```
void FMaterialExpressionTextureBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027946)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027952"></a>

## FMaterialExpressionTextureBaseDetails::OnTextureChanged

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.h, строка 32 · prototype

```
void FMaterialExpressionTextureBaseDetails::OnTextureChanged()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027947)

<a id="sym-1027953"></a>

## FMaterialExpressionTextureBaseDetails::OnPropertyChanged

Source/Editor/DetailCustomizations/Private/MaterialExpressionTextureBaseDetails.h, строка 33 · prototype

```
void FMaterialExpressionTextureBaseDetails::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027948)

<a id="sym-1027954"></a>

## FMaterialInstanceDynamicDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialInstanceDynamicDetails.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FMaterialInstanceDynamicDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialInstanceDynamicDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FMaterialInstanceDynamicDetails)
```

<a id="sym-1027955"></a>

## FMaterialInstanceDynamicDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialInstanceDynamicDetails.cpp, строка 26 · function

```
void FMaterialInstanceDynamicDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 26–83

```
28 Вызывает DetailLayout.HideCategory(TEXT("PhysicalMaterialMask"))
29 Вызывает DetailLayout.HideCategory(TEXT("Material"))
30 Вызывает DetailLayout.HideCategory(TEXT("Lightmass"))
31 Вызывает DetailLayout.HideCategory(TEXT("Previewing"))
32 Вызывает DetailLayout.HideCategory(TEXT("ImportSettings"))
34 Объявляет — IDetailCategoryBuilder& MaterialInstanceCategory = DetailLayout.EditCategory(TEXT("MaterialInstance"));
36 Объявляет — TSharedRef<IPropertyHandle> PhysMatHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialInstance, PhysMaterial), UMaterialInstance::StaticClass());
37 Вызывает PhysMatHandle->MarkHiddenByCustomization()
38 Объявляет — TSharedRef<IPropertyHandle> OverrideSubSurfaceHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialInstance, bOverrideSubsurfaceProfile), UMaterialInstance::StaticClass());
39 Вызывает OverrideSubSurfaceHandle->MarkHiddenByCustomization()
40 Объявляет — TSharedRef<IPropertyHandle> OverrideSpecularProfileHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialInstance, bOverrideSpecularProfile), UMaterialInstance::StaticClass());
41 Вызывает OverrideSpecularProfileHandle->MarkHiddenByCustomization()
42 Объявляет — TSharedRef<IPropertyHandle> OverrideToonProfileHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialInstance, bOverrideToonProfile), UMaterialInstance::StaticClass());
43 Вызывает OverrideToonProfileHandle->MarkHiddenByCustomization()
44 Объявляет — TSharedRef<IPropertyHandle> BasePropertiesHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialInstance, BasePropertyOverrides), UMaterialInstance::StaticClass());
45 Вызывает BasePropertiesHandle->MarkHiddenByCustomization()
48 Объявляет — TSharedRef<IPropertyHandle> ParentPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialInstance, Parent), UMaterialInstance::StaticClass());
49 Вызывает ParentPropertyHandle->MarkHiddenByCustomization()
50 Объявляет — IDetailPropertyRow& ParentPropertyRow = MaterialInstanceCategory.AddProperty(ParentPropertyHandle);
52 Вызывает ParentPropertyHandle->MarkResetToDefaultCustomized()
54 Объявляет — TSharedPtr<SWidget> NameWidget;
55 Объявляет — TSharedPtr<SWidget> ValueWidget;
56 Объявляет — FDetailWidgetRow Row;
58 Вызывает ParentPropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
60 Объявляет — const bool bShowChildren = true;
61 Операция — ParentPropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(ParentPropertyHandle) .AllowedClass(UMaterialInterface::StaticClass()) .ThumbnailPool(DetailLayout.GetThumbnailPool()) .AllowClear(false) .DisplayUseSelected(false) .EnableContentPicker(false) ]
81 Вызывает ValueWidget.Reset()
```

<a id="sym-1027956"></a>

## FMaterialInstanceDynamicDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialInstanceDynamicDetails.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FMaterialInstanceDynamicDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027954)

<a id="sym-1027957"></a>

## FMaterialInstanceDynamicDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialInstanceDynamicDetails.h, строка 14 · prototype

```
void FMaterialInstanceDynamicDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027955)

<a id="sym-1027958"></a>

## FMaterialParameterCollectionDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FMaterialParameterCollectionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialParameterCollectionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FMaterialParameterCollectionDetails)
```

<a id="sym-1027959"></a>

## FMaterialParameterCollectionDetails::~FMaterialParameterCollectionDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 20 · function

```
FMaterialParameterCollectionDetails::~FMaterialParameterCollectionDetails()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает UnbindDelegates()
```

<a id="sym-1027960"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::FBaseOverridesSelectorConst

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 28 · function

```
FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::FBaseOverridesSelectorConst(const UMaterialParameterCollection * OverrideCollection)
```

AST · строки 28–31

```
28 Инициализирует — : Collection(const_cast<UMaterialParameterCollection*>(OverrideCollection))
30 Пустое тело функции.
```

<a id="sym-1027961"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::Contains

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 34 · function

```
decltype(auto) FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::Contains(const FCollectionParameterType & CollectionParameter,FArgs &&...Args) const
```

AST · строки 34–37

```
36 Возвращает SelectBaseOverridesMap(CollectionParameter).Contains(CollectionParameter.Id, Forward<FArgs>(Args)...)
```

<a id="sym-1027962"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::Find

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 40 · function

```
decltype(auto) FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::Find(const FCollectionParameterType & CollectionParameter,FArgs &&...Args) const
```

AST · строки 40–43

```
42 Возвращает SelectBaseOverridesMap(CollectionParameter).Find(CollectionParameter.Id, Forward<FArgs>(Args)...)
```

<a id="sym-1027963"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::SelectBaseOverridesMap

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 46 · function

```
TMap<FGuid,float> & FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::SelectBaseOverridesMap(const FCollectionScalarParameter &) const
```

Границы Ctags · строки 46–49

```
48 Возвращает Collection->ScalarParameterBaseOverrides
```

<a id="sym-1027964"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::SelectBaseOverridesMap

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 51 · function

```
TMap<FGuid,FLinearColor> & FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst::SelectBaseOverridesMap(const FCollectionVectorParameter &) const
```

Границы Ctags · строки 51–54

```
53 Возвращает Collection->VectorParameterBaseOverrides
```

<a id="sym-1027965"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelector::FBaseOverridesSelector

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 63 · function

```
FMaterialParameterCollectionDetails::FBaseOverridesSelector::FBaseOverridesSelector(UMaterialParameterCollection * OverrideCollection)
```

AST · строки 63–66

```
63 Инициализирует — : FBaseOverridesSelectorConst(OverrideCollection)
65 Пустое тело функции.
```

<a id="sym-1027966"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelector::Add

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 69 · function

```
decltype(auto) FMaterialParameterCollectionDetails::FBaseOverridesSelector::Add(const FCollectionParameterType & CollectionParameter,FArgs &&...Args) const
```

AST · строки 69–72

```
71 Возвращает SelectBaseOverridesMap(CollectionParameter).Add(CollectionParameter.Id, Forward<FArgs>(Args)...)
```

<a id="sym-1027967"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelector::FindOrAdd

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 75 · function

```
decltype(auto) FMaterialParameterCollectionDetails::FBaseOverridesSelector::FindOrAdd(const FCollectionParameterType & CollectionParameter,FArgs &&...Args) const
```

AST · строки 75–78

```
77 Возвращает SelectBaseOverridesMap(CollectionParameter).FindOrAdd(CollectionParameter.Id, Forward<FArgs>(Args)...)
```

<a id="sym-1027968"></a>

## FMaterialParameterCollectionDetails::FBaseOverridesSelector::Remove

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 81 · function

```
decltype(auto) FMaterialParameterCollectionDetails::FBaseOverridesSelector::Remove(const FCollectionParameterType & CollectionParameter,FArgs &&...Args) const
```

AST · строки 81–84

```
83 Возвращает SelectBaseOverridesMap(CollectionParameter).Remove(CollectionParameter.Id, Forward<FArgs>(Args)...)
```

<a id="sym-1027969"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMap

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 87 · function

```
FMaterialParameterCollectionDetails::FBaseOverridesSelector FMaterialParameterCollectionDetails::GetBaseOverridesMap(UMaterialParameterCollection * OverrideCollection)
```

Возвращает результат FBaseOverridesSelector с аргументами OverrideCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FBaseOverridesSelector(OverrideCollection)
```

<a id="sym-1027970"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMap

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 92 · function

```
FMaterialParameterCollectionDetails::FBaseOverridesSelectorConst FMaterialParameterCollectionDetails::GetBaseOverridesMap(const UMaterialParameterCollection * OverrideCollection)
```

Возвращает результат FBaseOverridesSelectorConst с аргументами OverrideCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FBaseOverridesSelectorConst(OverrideCollection)
```

<a id="sym-1027971"></a>

## FMaterialParameterCollectionDetails::GetParameterValue

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 98 · function

```
auto FMaterialParameterCollectionDetails::GetParameterValue(const UMaterialParameterCollection * OverrideCollection,const FCollectionParameterType & CollectionParameter,const UMaterialParameterCollection * BaseCollection)
```

AST · строки 98–109

```
100 Цикл — for (; OverrideCollection != BaseCollection; OverrideCollection = OverrideCollection->Base)
102   Если (auto OverrideValue = GetBaseOverridesMap(OverrideCollection).Find(CollectionParameter))
104     Возвращает *OverrideValue
108 Возвращает CollectionParameter.DefaultValue
```

<a id="sym-1027972"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 111 · function

```
FProperty * FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty(const FCollectionScalarParameter &)
```

AST · строки 111–114

```
113 Возвращает FindFProperty<FProperty>(UMaterialParameterCollection::StaticClass(), GET_MEMBER_NAME_CHECKED(UMaterialParameterCollection, ScalarParameterBaseOverrides))
```

<a id="sym-1027973"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 116 · function

```
FProperty * FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty(const FCollectionVectorParameter &)
```

AST · строки 116–119

```
118 Возвращает FindFProperty<FProperty>(UMaterialParameterCollection::StaticClass(), GET_MEMBER_NAME_CHECKED(UMaterialParameterCollection, VectorParameterBaseOverrides))
```

<a id="sym-1027974"></a>

## FMaterialParameterCollectionDetails::AddParameter

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 122 · function

```
void FMaterialParameterCollectionDetails::AddParameter(IDetailGroup & DetailGroup,TSharedPtr<IPropertyHandle> PropertyHandle,UMaterialParameterCollection * Collection,const FCollectionParameterType & CollectionParameter,const UMaterialParameterCollection * BaseCollection)
```

AST · строки 122–212

```
124 Операция — using FValueType = decltype(CollectionParameter.DefaultValue);
127 Вызывает PropertyHandle->SetPropertyDisplayName(FText::FromName(CollectionParameter.ParameterName))
130 Объявляет — void* ValueData = nullptr;
131 Если (PropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success && ValueData)
133   Объявляет — FValueType& Value = *static_cast<FValueType*>(ValueData);
134   Записывает в Value значение GetParameterValue(Collection, CollectionParameter, BaseCollection)
138 Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnPropertyValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateWeakLambda(Collection, [Collection = Collection, CollectionParameter, PropertyHandle](const FPropertyChangedEvent& PropertyChangedEvent) { // Determine if this is the final setting of the property value. if (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet) { return; } // Update the collection's parameter value with the new property value. void* ValueData = nullptr; if (PropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success && ValueData) { FProperty* CollectionPropertyToChange = GetBaseOverridesMapProperty(CollectionParameter); Collection->PreEditChange(CollectionPropertyToChange); FValueType& Value = *static_cast<FValueType*>(ValueData); FValueType& ParameterValue = GetBaseOverridesMap(Collection).FindOrAdd(CollectionParameter); ParameterValue = Value; FPropertyChangedEvent CollectionChangedEvent(CollectionPropertyToChange, EPropertyChangeType::ValueSet); Collection->PostEditChangeProperty(CollectionChangedEvent); } });
164 Вызывает PropertyHandle->SetOnPropertyValueChangedWithData(OnPropertyValueChangedDelegate)
165 Вызывает PropertyHandle->SetOnChildPropertyValueChangedWithData(OnPropertyValueChangedDelegate)
168 Объявляет — auto IsOverridden = [Collection = Collection, CollectionParameter]() { return GetBaseOverridesMap(Collection).Contains(CollectionParameter); };
173 Объявляет — auto OnOverride = [Collection = Collection, BaseCollection, CollectionParameter, PropertyHandle](bool bOverride) { void* ValueData = nullptr; if (PropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success && ValueData) { // Create a new transaction for undo/redo support - normally handled by IPropertyHandle FScopedTransaction EditConditionChangedTransaction(NSLOCTEXT("PropertyEditor", "UpdatedEditConditionFmt", "Edit Condition Changed")); FProperty* CollectionPropertyToChange = GetBaseOverridesMapProperty(CollectionParameter); Collection->PreEditChange(CollectionPropertyToChange); FValueType& Value = *static_cast<FValueType*>(ValueData); // Remove the parameter from the collection instance. auto&& BaseOverridesMap = GetBaseOverridesMap(Collection); BaseOverridesMap.Remove(CollectionParameter); // Update the property value with the parameter value from the collection instance's parent. Value = GetParameterValue(Collection, CollectionParameter, BaseCollection); if (bOverride) { // Add the parameter to the collection instance, with the value specified by its parent. BaseOverridesMap.Add(CollectionParameter, Value); } FPropertyChangedEvent CollectionChangedEvent(CollectionPropertyToChange, (bOverride ? EPropertyChangeType::ArrayAdd : EPropertyChangeType::ArrayRemove)); Collection->PostEditChangeProperty(CollectionChangedEvent); // Update all viewports after we modify the collection - normally handled by IPropertyHandle FEditorSupportDelegates::RedrawAllViewports.Broadcast(); } };
208 Вызывает DetailGroup.AddPropertyRow(PropertyHandle.ToSharedRef()). EditCondition( TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateWeakLambda(Collection, IsOverridden)), FOnBooleanValueChanged::CreateWeakLambda(Collection, OnOverride))
```

<a id="sym-1027975"></a>

## FMaterialParameterCollectionDetails::AddParameter::__anon94b3bd860102

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 139 · function

```
FMaterialParameterCollectionDetails::AddParameter::__anon94b3bd860102(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 139–161

```
138 Захват лямбды — [Collection = Collection, CollectionParameter, PropertyHandle]
141 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet)
143   Завершает вызов без значения
147 Объявляет — void* ValueData = nullptr;
148 Если (PropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success && ValueData)
150   Объявляет — FProperty* CollectionPropertyToChange = GetBaseOverridesMapProperty(CollectionParameter);
151   Вызывает Collection->PreEditChange(CollectionPropertyToChange)
153   Объявляет — FValueType& Value = *static_cast<FValueType*>(ValueData);
154   Объявляет — FValueType& ParameterValue = GetBaseOverridesMap(Collection).FindOrAdd(CollectionParameter);
155   Записывает в ParameterValue значение Value
157   Объявляет — FPropertyChangedEvent CollectionChangedEvent(CollectionPropertyToChange, EPropertyChangeType::ValueSet);
158   Вызывает Collection->PostEditChangeProperty(CollectionChangedEvent)
```

<a id="sym-1027976"></a>

## FMaterialParameterCollectionDetails::AddParameter::__anon94b3bd860202

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 169 · function

```
FMaterialParameterCollectionDetails::AddParameter::__anon94b3bd860202()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [Collection = Collection, CollectionParameter]
170 Возвращает GetBaseOverridesMap(Collection).Contains(CollectionParameter)
```

<a id="sym-1027977"></a>

## FMaterialParameterCollectionDetails::AddParameter::__anon94b3bd860302

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 174 · function

```
FMaterialParameterCollectionDetails::AddParameter::__anon94b3bd860302(bool bOverride)
```

Лямбда AST · строки 174–205

```
173 Захват лямбды — [Collection = Collection, BaseCollection, CollectionParameter, PropertyHandle]
175 Объявляет — void* ValueData = nullptr;
176 Если (PropertyHandle->GetValueData(ValueData) == FPropertyAccess::Success && ValueData)
179   Объявляет — FScopedTransaction EditConditionChangedTransaction(NSLOCTEXT("PropertyEditor", "UpdatedEditConditionFmt", "Edit Condition Changed"));
181   Объявляет — FProperty* CollectionPropertyToChange = GetBaseOverridesMapProperty(CollectionParameter);
182   Вызывает Collection->PreEditChange(CollectionPropertyToChange)
184   Объявляет — FValueType& Value = *static_cast<FValueType*>(ValueData);
187   Объявляет — auto&& BaseOverridesMap = GetBaseOverridesMap(Collection);
188   Вызывает BaseOverridesMap.Remove(CollectionParameter)
191   Записывает в Value значение GetParameterValue(Collection, CollectionParameter, BaseCollection)
193   Если (bOverride)
196     Вызывает BaseOverridesMap.Add(CollectionParameter, Value)
199   Объявляет — FPropertyChangedEvent CollectionChangedEvent(CollectionPropertyToChange, (bOverride ? EPropertyChangeType::ArrayAdd : EPropertyChangeType::ArrayRemove));
200   Вызывает Collection->PostEditChangeProperty(CollectionChangedEvent)
203   Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1027978"></a>

## FMaterialParameterCollectionDetails::AddParameters

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 215 · function

```
void FMaterialParameterCollectionDetails::AddParameters(IDetailCategoryBuilder & DetailCategory,FName PropertyName,UMaterialParameterCollection * Collection,const TArray<FCollectionParameterType> & CollectionParameters,UMaterialParameterCollection * BaseCollection)
```

AST · строки 215–244

```
217 Объявляет — IDetailGroup& DetailGroup = DetailCategory.AddGroup(PropertyName, FText::FromName(PropertyName), false, false);
219 Если (CollectionParameters.IsEmpty())
221   Завершает вызов без значения
224 Если (UScriptStruct* CollectionParameterStruct = FCollectionParameterType::StaticStruct())
226   Перебор — for (auto& CollectionParameter : CollectionParameters)
228     Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(CollectionParameterStruct);
230     Если (IDetailPropertyRow* DetailPropertyRow = DetailCategory.AddExternalStructure(StructOnScope))
232       Вызывает DetailPropertyRow->Visibility(EVisibility::Collapsed)
234       Если (TSharedPtr<IPropertyHandle> ParentHandle = DetailPropertyRow->GetPropertyHandle())
236         Если (TSharedPtr<IPropertyHandle> PropertyHandle = ParentHandle->GetChildHandle("DefaultValue"))
238           Вызывает AddParameter(DetailGroup, PropertyHandle, Collection, CollectionParameter, BaseCollection)
```

<a id="sym-1027979"></a>

## FMaterialParameterCollectionDetails::CustomizeCollectionDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 246 · function

```
void FMaterialParameterCollectionDetails::CustomizeCollectionDetails(UMaterialParameterCollection * Collection)
```

AST · строки 246–290

```
248 Объявляет — FName ScalarParametersName = "ScalarParameters";
249 Объявляет — FName VectorParametersName = "VectorParameters";
251 Объявляет — TSharedRef<IPropertyHandle> ScalarParametersHandle = DetailLayout->GetProperty(ScalarParametersName, UMaterialParameterCollection::StaticClass());
252 Объявляет — TSharedRef<IPropertyHandle> VectorParametersHandle = DetailLayout->GetProperty(VectorParametersName, UMaterialParameterCollection::StaticClass());
253 Объявляет — TSharedRef<IPropertyHandle> BaseHandle = DetailLayout->GetProperty("Base", UMaterialParameterCollection::StaticClass());
255 Вызывает DetailLayout->HideProperty(ScalarParametersHandle)
256 Вызывает DetailLayout->HideProperty(VectorParametersHandle)
257 Вызывает DetailLayout->HideProperty(BaseHandle)
259 Объявляет — IDetailCategoryBuilder& MaterialCategory = DetailLayout->EditCategory("Material");
260 Вызывает MaterialCategory.AddProperty(ScalarParametersHandle)
261 Вызывает MaterialCategory.AddProperty(VectorParametersHandle)
262 Вызывает MaterialCategory.AddProperty(BaseHandle)
265 Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnPropertyValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateWeakLambda(Collection, [Collection, DetailLayout = DetailLayout, BaseHandle, BaseCollectionWeak = TWeakObjectPtr<UMaterialParameterCollection>(Collection->Base)](const FPropertyChangedEvent& PropertyChangedEvent) { // Determine if this is the final setting of the property value. if (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet) { return; } // Update all properties to account for the new Base. DetailLayout->ForceRefreshDetails(); });
278 Вызывает BaseHandle->SetOnPropertyValueChangedWithData(OnPropertyValueChangedDelegate)
279 Вызывает BaseHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda([DetailLayout = DetailLayout]() { DetailLayout->ForceRefreshDetails(); }))
284 Цикл — for (UMaterialParameterCollection* BaseCollection = Collection->Base; BaseCollection; BaseCollection = BaseCollection->Base)
286   Объявляет — IDetailCategoryBuilder& BaseCategory = DetailLayout->EditCategory(BaseCollection->GetFName());
287   Вызывает AddParameters(BaseCategory, ScalarParametersName, Collection, BaseCollection->ScalarParameters, BaseCollection)
288   Вызывает AddParameters(BaseCategory, VectorParametersName, Collection, BaseCollection->VectorParameters, BaseCollection)
```

<a id="sym-1027980"></a>

## FMaterialParameterCollectionDetails::CustomizeCollectionDetails::__anon94b3bd860402

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 267 · function

```
FMaterialParameterCollectionDetails::CustomizeCollectionDetails::__anon94b3bd860402(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 267–276

```
266 Захват лямбды — [Collection, DetailLayout = DetailLayout, BaseHandle, BaseCollectionWeak = TWeakObjectPtr<UMaterialParameterCollection>(Collection->Base)]
269 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet)
271   Завершает вызов без значения
275 Вызывает DetailLayout->ForceRefreshDetails()
```

<a id="sym-1027981"></a>

## FMaterialParameterCollectionDetails::CustomizeCollectionDetails::__anon94b3bd860502

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 280 · function

```
FMaterialParameterCollectionDetails::CustomizeCollectionDetails::__anon94b3bd860502()
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [DetailLayout = DetailLayout]
281 Вызывает DetailLayout->ForceRefreshDetails()
```

<a id="sym-1027982"></a>

## FMaterialParameterCollectionDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 292 · function

```
void FMaterialParameterCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 292–311

```
294 Вызывает UnbindDelegates()
296 Записывает в DetailLayout значение &InDetailLayout
299 Вызывает FEditorDelegates::PostUndoRedo.AddRaw(DetailLayout, &IDetailLayoutBuilder::ForceRefreshDetails)
300 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FMaterialParameterCollectionDetails::OnObjectPropertyChanged)
303 Объявляет — TArray<TWeakObjectPtr<UMaterialParameterCollection>> Collections = DetailLayout->GetObjectsOfTypeBeingCustomized<UMaterialParameterCollection>();
304 Перебор — for (TWeakObjectPtr<UMaterialParameterCollection>& CollectionWeak : Collections)
306   Если (UMaterialParameterCollection* Collection = CollectionWeak.Get())
308     Вызывает CustomizeCollectionDetails(Collection)
```

<a id="sym-1027983"></a>

## FMaterialParameterCollectionDetails::OnObjectPropertyChanged

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 313 · function

```
void FMaterialParameterCollectionDetails::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 313–336

```
315 Если (!DetailLayout || !Object->IsA<UMaterialParameterCollection>())
317   Завершает вызов без значения
321 Объявляет — TArray<TWeakObjectPtr<UMaterialParameterCollection>> Collections = DetailLayout->GetObjectsOfTypeBeingCustomized<UMaterialParameterCollection>();
322 Перебор — for (TWeakObjectPtr<UMaterialParameterCollection>& CollectionWeak : Collections)
324   Если (UMaterialParameterCollection* Collection = CollectionWeak.Get())
326     Цикл — for (UMaterialParameterCollection* BaseCollection = Collection->Base; BaseCollection; BaseCollection = BaseCollection->Base)
328       Если (BaseCollection == Object)
330         Вызывает DetailLayout->ForceRefreshDetails()
331         Завершает вызов без значения
```

<a id="sym-1027984"></a>

## FMaterialParameterCollectionDetails::UnbindDelegates

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.cpp, строка 338 · function

```
void FMaterialParameterCollectionDetails::UnbindDelegates()
```

AST · строки 338–346

```
340 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
342 Если (DetailLayout)
344   Вызывает FEditorDelegates::PostUndoRedo.RemoveAll(DetailLayout)
```

<a id="sym-1027985"></a>

## FMaterialParameterCollectionDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FMaterialParameterCollectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027958)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1027986"></a>

## FMaterialParameterCollectionDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 33 · prototype

```
void FMaterialParameterCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027982)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1027987"></a>

## FMaterialParameterCollectionDetails::FMaterialParameterCollectionDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 36 · prototype

```
FMaterialParameterCollectionDetails::FMaterialParameterCollectionDetails()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1027988"></a>

## FMaterialParameterCollectionDetails::FMaterialParameterCollectionDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 38 · prototype

```
FMaterialParameterCollectionDetails::FMaterialParameterCollectionDetails(const FMaterialParameterCollectionDetails &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1027989"></a>

## FMaterialParameterCollectionDetails::operator =

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 39 · prototype

```
FMaterialParameterCollectionDetails & FMaterialParameterCollectionDetails::operator =(const FMaterialParameterCollectionDetails &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1027990"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMap

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 44 · prototype

```
FBaseOverridesSelector FMaterialParameterCollectionDetails::GetBaseOverridesMap(UMaterialParameterCollection * OverrideCollection)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027969)

<a id="sym-1027991"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMap

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 45 · prototype

```
FBaseOverridesSelectorConst FMaterialParameterCollectionDetails::GetBaseOverridesMap(const UMaterialParameterCollection * OverrideCollection)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027970)

<a id="sym-1027992"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 47 · prototype

```
FProperty * FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty(const FCollectionScalarParameter &)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027972)

<a id="sym-1027993"></a>

## FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 48 · prototype

```
FProperty * FMaterialParameterCollectionDetails::GetBaseOverridesMapProperty(const FCollectionVectorParameter &)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027973)

<a id="sym-1027994"></a>

## FMaterialParameterCollectionDetails::GetParameterValue

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 51 · prototype

```
auto FMaterialParameterCollectionDetails::GetParameterValue(const UMaterialParameterCollection * Collection,const FCollectionParameterType & CollectionParameter,const UMaterialParameterCollection * BaseCollection=nullptr)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027971)

<a id="sym-1027995"></a>

## FMaterialParameterCollectionDetails::AddParameter

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 54 · prototype

```
void FMaterialParameterCollectionDetails::AddParameter(IDetailGroup & DetailGroup,TSharedPtr<IPropertyHandle> PropertyHandle,UMaterialParameterCollection * Collection,const FCollectionParameterType & CollectionParameter,const UMaterialParameterCollection * BaseCollection)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027974)

<a id="sym-1027996"></a>

## FMaterialParameterCollectionDetails::AddParameters

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 57 · prototype

```
void FMaterialParameterCollectionDetails::AddParameters(IDetailCategoryBuilder & DetailCategory,FName PropertyName,UMaterialParameterCollection * Collection,const TArray<FCollectionParameterType> & CollectionParameters,UMaterialParameterCollection * BaseCollection)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027978)

<a id="sym-1027997"></a>

## FMaterialParameterCollectionDetails::CustomizeCollectionDetails

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 59 · prototype

```
void FMaterialParameterCollectionDetails::CustomizeCollectionDetails(UMaterialParameterCollection * Collection)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027979)

<a id="sym-1027998"></a>

## FMaterialParameterCollectionDetails::OnObjectPropertyChanged

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 61 · prototype

```
void FMaterialParameterCollectionDetails::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1028.md#sym-1027983)

<a id="sym-1027999"></a>

## FMaterialParameterCollectionDetails::UnbindDelegates

Source/Editor/DetailCustomizations/Private/MaterialParameterCollectionDetails.h, строка 63 · prototype

```
void FMaterialParameterCollectionDetails::UnbindDelegates()
```

[Разбор связанной реализации](symbols-1028.md#sym-1027984)

<a id="sym-1028000"></a>

## FMaterialProxySettingsCustomizations::MakeInstance

Source/Editor/DetailCustomizations/Private/MaterialProxySettingsCustomizations.cpp, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FMaterialProxySettingsCustomizations::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialProxySettingsCustomizations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable(new FMaterialProxySettingsCustomizations)
```

