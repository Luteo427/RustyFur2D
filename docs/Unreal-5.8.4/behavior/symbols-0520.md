# Записи 519001–520000

[По модулям](README.md) · [Предыдущий том](symbols-0519.md) · [Следующий том](symbols-0521.md)

<a id="sym-519001"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1338 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateTransformWidget(const FString & ParamName)
```

AST · строки 1338–1621

```
1340 Объявляет — auto OnLocationChanged = [WeakThis = SharedThis(this).ToWeakPtr(), ParamName](double Value, EAxis::Type Axis) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { FTransform Transform = SharedThis->GetTransformParameterValue(ParamName); FVector Location = Transform.GetLocation(); if (!FMath::IsNearlyEqualByULP(Value, Location.GetComponentForAxis(Axis))) { Location.SetComponentForAxis(Axis, Value); Transform.SetLocation(Location); SharedThis->OnTransformParameterChanged(Transform, ParamName); } } };
1354 Объявляет — auto OnLocationCommitted = [WeakThis = SharedThis(this).ToWeakPtr(), ParamName](double Value, ETextCommit::Type Type, EAxis::Type Axis) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { FTransform Transform = SharedThis->GetTransformParameterValue(ParamName); FVector Location = Transform.GetLocation(); if (!FMath::IsNearlyEqualByULP(Value, Location.GetComponentForAxis(Axis))) { Location.SetComponentForAxis(Axis, Value); Transform.SetLocation(Location); SharedThis->OnTransformParameterCommitted(Transform, Type, ParamName); } } };
1369 Объявляет — auto OnRotationChanged = [WeakThis = SharedThis(this).ToWeakPtr(), ParamName](double Value, EAxis::Type Axis) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { FTransform Transform = SharedThis->GetTransformParameterValue(ParamName); FRotator Rotation = Transform.Rotator(); Rotation.SetComponentForAxis(Axis, Value); if (!Transform.Rotator().Equals(Rotation)) { Transform.SetRotation(Rotation.Quaternion()); SharedThis->OnTransformParameterChanged(Transform, ParamName); } } };
1384 Объявляет — auto OnRotationCommitted = [WeakThis = SharedThis(this).ToWeakPtr(), ParamName](double Value, ETextCommit::Type Type, EAxis::Type Axis) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { FTransform Transform = SharedThis->GetTransformParameterValue(ParamName); FRotator Rotation = Transform.Rotator(); Rotation.SetComponentForAxis(Axis, Value); if (!Transform.Rotator().Equals(Rotation)) { Transform.SetRotation(Rotation.Quaternion()); SharedThis->OnTransformParameterCommitted(Transform, Type, ParamName); } } };
1400 Объявляет — auto OnScaleChanged = [WeakThis = SharedThis(this).ToWeakPtr(), ParamName](double Value, EAxis::Type Axis) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { FTransform Transform = SharedThis->GetTransformParameterValue(ParamName); FVector Scale = Transform.GetScale3D(); if (!FMath::IsNearlyEqualByULP(Value, Scale.GetComponentForAxis(Axis))) { Scale.SetComponentForAxis(Axis, Value); Transform.SetScale3D(Scale); SharedThis->OnTransformParameterChanged(Transform, ParamName); } } };
1414 Объявляет — auto OnScaleCommitted = [WeakThis = SharedThis(this).ToWeakPtr(), ParamName](double Value, ETextCommit::Type Type, EAxis::Type Axis) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { FTransform Transform = SharedThis->GetTransformParameterValue(ParamName); FVector Scale = Transform.GetScale3D(); if (!FMath::IsNearlyEqualByULP(Value, Scale.GetComponentForAxis(Axis))) { Scale.SetComponentForAxis(Axis, Value); Transform.SetScale3D(Scale); SharedThis->OnTransformParameterCommitted(Transform, Type, ParamName); } } };
1429 Объявляет — auto BeginSliderMovement = [WeakThis = SharedThis(this).ToWeakPtr()]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { SharedThis->bUpdatingSlider = true; } };
1437 Объявляет — auto EndSliderMovement = [WeakThis = SharedThis(this).ToWeakPtr()](float NewValue) { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { SharedThis->bUpdatingSlider = false; } };
1445 Возвращает SNew(SGridPanel) .FillColumn(1, 1) + SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Transform_Location", "Location")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SGridPanel::Slot(1, 0) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Fill) [ SNew(SNumericVectorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .X_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).GetLocation().X; } return 0.0; }) .Y_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).GetLocation().Y; } return 0.0; }) .Z_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).GetLocation().Z; } return 0.0; }) .OnXChanged_Lambda([OnLocationChanged](float Value) { OnLocationChanged(Value, EAxis::X); }) .OnYChanged_Lambda([OnLocationChanged](float Value) { OnLocationChanged(Value, EAxis::Y); }) .OnZChanged_Lambda([OnLocationChanged](float Value) { OnLocationChanged(Value, EAxis::Z); }) .OnXCommitted_Lambda([OnLocationCommitted](float Value, ETextCommit::Type Type) { OnLocationCommitted(Value, Type, EAxis::X); }) .OnYCommitted_Lambda([OnLocationCommitted](float Value, ETextCommit::Type Type) { OnLocationCommitted(Value, Type, EAxis::Y); }) .OnZCommitted_Lambda([OnLocationCommitted](float Value, ETextCommit::Type Type) { OnLocationCommitted(Value, Type, EAxis::Z); }) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnXBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnXEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) .OnYBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnYEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) .OnZBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnZEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) ] + SGridPanel::Slot(0, 1) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Transform_Rotation", "Rotation")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SGridPanel::Slot(1, 1) .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SNumericRotatorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(true) .Roll_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).Rotator().Roll; } return 0.0; }) .Pitch_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).Rotator().Pitch; } return 0.0; }) .Yaw_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).Rotator().Yaw; } return 0.0; }) .OnRollChanged_Lambda([OnRotationChanged](float Value) { OnRotationChanged(Value, EAxis::X); }) .OnPitchChanged_Lambda([OnRotationChanged](float Value) { OnRotationChanged(Value, EAxis::Y); }) .OnYawChanged_Lambda([OnRotationChanged](float Value) { OnRotationChanged(Value, EAxis::Z); }) .OnRollCommitted_Lambda([OnRotationCommitted](float Value, ETextCommit::Type Type) { OnRotationCommitted(Value, Type, EAxis::X); }) .OnPitchCommitted_Lambda([OnRotationCommitted](float Value, ETextCommit::Type Type) { OnRotationCommitted(Value, Type, EAxis::Y); }) .OnYawCommitted_Lambda([OnRotationCommitted](float Value, ETextCommit::Type Type) { OnRotationCommitted(Value, Type, EAxis::Z); }) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnRollBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnRollEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) .OnPitchBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnPitchEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) .OnYawBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnYawEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) ] + SGridPanel::Slot(0, 2) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Transform_Scale", "Scale")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SGridPanel::Slot(1, 2) .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SNumericVectorInputBox<double>) .bColorAxisLabels(true) .AllowSpin(false) .X_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).GetScale3D().X; } return 0.0; }) .Y_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).GetScale3D().Y; } return 0.0; }) .Z_Lambda([WeakThis = SharedThis(this).ToWeakPtr(), ParamName]() { if (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin()) { return SharedThis->GetTransformParameterValue(ParamName).GetScale3D().Z; } return 0.0; }) .OnXChanged_Lambda([OnScaleChanged](float Value) { OnScaleChanged(Value, EAxis::X); }) .OnYChanged_Lambda([OnScaleChanged](float Value) { OnScaleChanged(Value, EAxis::Y); }) .OnZChanged_Lambda([OnScaleChanged](float Value) { OnScaleChanged(Value, EAxis::Z); }) .OnXCommitted_Lambda([OnScaleCommitted](float Value, ETextCommit::Type Type) { OnScaleCommitted(Value, Type, EAxis::X); }) .OnYCommitted_Lambda([OnScaleCommitted](float Value, ETextCommit::Type Type) { OnScaleCommitted(Value, Type, EAxis::Y); }) .OnZCommitted_Lambda([OnScaleCommitted](float Value, ETextCommit::Type Type) { OnScaleCommitted(Value, Type, EAxis::Z); }) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnXBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnXEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) .OnYBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnYEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) .OnZBeginSliderMovement_Lambda([BeginSliderMovement]() { BeginSliderMovement(); }) .OnZEndSliderMovement_Lambda([EndSliderMovement](float NewValue) { EndSliderMovement(NewValue); }) ]
```

<a id="sym-519002"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1341 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0302(double Value, EAxis::Type Axis)
```

Лямбда AST · строки 1341–1353

```
1340 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1342 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1344   Объявляет — FTransform Transform = SharedThis->GetTransformParameterValue(ParamName);
1345   Объявляет — FVector Location = Transform.GetLocation();
1346   Если (!FMath::IsNearlyEqualByULP(Value, Location.GetComponentForAxis(Axis)))
1348     Вызывает Location.SetComponentForAxis(Axis, Value)
1349     Вызывает Transform.SetLocation(Location)
1350     Вызывает SharedThis->OnTransformParameterChanged(Transform, ParamName)
```

<a id="sym-519003"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1355 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0402(double Value, ETextCommit::Type Type, EAxis::Type Axis)
```

Лямбда AST · строки 1355–1367

```
1354 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1356 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1358   Объявляет — FTransform Transform = SharedThis->GetTransformParameterValue(ParamName);
1359   Объявляет — FVector Location = Transform.GetLocation();
1360   Если (!FMath::IsNearlyEqualByULP(Value, Location.GetComponentForAxis(Axis)))
1362     Вызывает Location.SetComponentForAxis(Axis, Value)
1363     Вызывает Transform.SetLocation(Location)
1364     Вызывает SharedThis->OnTransformParameterCommitted(Transform, Type, ParamName)
```

<a id="sym-519004"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1370 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0502(double Value, EAxis::Type Axis)
```

Лямбда AST · строки 1370–1383

```
1369 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1371 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1373   Объявляет — FTransform Transform = SharedThis->GetTransformParameterValue(ParamName);
1374   Объявляет — FRotator Rotation = Transform.Rotator();
1375   Вызывает Rotation.SetComponentForAxis(Axis, Value)
1377   Если (!Transform.Rotator().Equals(Rotation))
1379     Вызывает Transform.SetRotation(Rotation.Quaternion())
1380     Вызывает SharedThis->OnTransformParameterChanged(Transform, ParamName)
```

<a id="sym-519005"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1385 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0602(double Value, ETextCommit::Type Type, EAxis::Type Axis)
```

Лямбда AST · строки 1385–1398

```
1384 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1386 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1388   Объявляет — FTransform Transform = SharedThis->GetTransformParameterValue(ParamName);
1389   Объявляет — FRotator Rotation = Transform.Rotator();
1390   Вызывает Rotation.SetComponentForAxis(Axis, Value)
1392   Если (!Transform.Rotator().Equals(Rotation))
1394     Вызывает Transform.SetRotation(Rotation.Quaternion())
1395     Вызывает SharedThis->OnTransformParameterCommitted(Transform, Type, ParamName)
```

<a id="sym-519006"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1401 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0702(double Value, EAxis::Type Axis)
```

Лямбда AST · строки 1401–1413

```
1400 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1402 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1404   Объявляет — FTransform Transform = SharedThis->GetTransformParameterValue(ParamName);
1405   Объявляет — FVector Scale = Transform.GetScale3D();
1406   Если (!FMath::IsNearlyEqualByULP(Value, Scale.GetComponentForAxis(Axis)))
1408     Вызывает Scale.SetComponentForAxis(Axis, Value)
1409     Вызывает Transform.SetScale3D(Scale)
1410     Вызывает SharedThis->OnTransformParameterChanged(Transform, ParamName)
```

<a id="sym-519007"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1415 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0802(double Value, ETextCommit::Type Type, EAxis::Type Axis)
```

Лямбда AST · строки 1415–1427

```
1414 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1416 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1418   Объявляет — FTransform Transform = SharedThis->GetTransformParameterValue(ParamName);
1419   Объявляет — FVector Scale = Transform.GetScale3D();
1420   Если (!FMath::IsNearlyEqualByULP(Value, Scale.GetComponentForAxis(Axis)))
1422     Вызывает Scale.SetComponentForAxis(Axis, Value)
1423     Вызывает Transform.SetScale3D(Scale)
1424     Вызывает SharedThis->OnTransformParameterCommitted(Transform, Type, ParamName)
```

<a id="sym-519008"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1430 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0902()
```

Лямбда AST · строки 1430–1435

```
1429 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
1431 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1433   Записывает в SharedThis->bUpdatingSlider значение true
```

<a id="sym-519009"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0a02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1438 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0a02(float NewValue)
```

Лямбда AST · строки 1438–1443

```
1437 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
1439 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1441   Записывает в SharedThis->bUpdatingSlider значение false
```

<a id="sym-519010"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0b02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1463 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0b02()
```

Лямбда AST · строки 1463–1470

```
1462 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1464 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1466   Возвращает SharedThis->GetTransformParameterValue(ParamName).GetLocation().X
1469 Возвращает 0.0
```

<a id="sym-519011"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0c02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1472 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0c02()
```

Лямбда AST · строки 1472–1479

```
1471 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1473 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1475   Возвращает SharedThis->GetTransformParameterValue(ParamName).GetLocation().Y
1478 Возвращает 0.0
```

<a id="sym-519012"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0d02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1481 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0d02()
```

Лямбда AST · строки 1481–1488

```
1480 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1482 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1484   Возвращает SharedThis->GetTransformParameterValue(ParamName).GetLocation().Z
1487 Возвращает 0.0
```

<a id="sym-519013"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0e02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1489 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0e02(float Value)
```

Лямбда AST · строки 1489–1489

```
1489 Захват лямбды — [OnLocationChanged]
1489 Вызывает OnLocationChanged(Value, EAxis::X)
```

<a id="sym-519014"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0f02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1490 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e0f02(float Value)
```

Лямбда AST · строки 1490–1490

```
1490 Захват лямбды — [OnLocationChanged]
1490 Вызывает OnLocationChanged(Value, EAxis::Y)
```

<a id="sym-519015"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1002

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1491 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1002(float Value)
```

Лямбда AST · строки 1491–1491

```
1491 Захват лямбды — [OnLocationChanged]
1491 Вызывает OnLocationChanged(Value, EAxis::Z)
```

<a id="sym-519016"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1492 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1102(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1492–1492

```
1492 Захват лямбды — [OnLocationCommitted]
1492 Вызывает OnLocationCommitted(Value, Type, EAxis::X)
```

<a id="sym-519017"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1493 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1202(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1493–1493

```
1493 Захват лямбды — [OnLocationCommitted]
1493 Вызывает OnLocationCommitted(Value, Type, EAxis::Y)
```

<a id="sym-519018"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1494 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1302(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1494–1494

```
1494 Захват лямбды — [OnLocationCommitted]
1494 Вызывает OnLocationCommitted(Value, Type, EAxis::Z)
```

<a id="sym-519019"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1497 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1402()
```

Лямбда AST · строки 1497–1497

```
1497 Захват лямбды — [BeginSliderMovement]
1497 Вызывает BeginSliderMovement()
```

<a id="sym-519020"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1498 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1502(float NewValue)
```

Лямбда AST · строки 1498–1498

```
1498 Захват лямбды — [EndSliderMovement]
1498 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519021"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1499 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1602()
```

Лямбда AST · строки 1499–1499

```
1499 Захват лямбды — [BeginSliderMovement]
1499 Вызывает BeginSliderMovement()
```

<a id="sym-519022"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1500 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1702(float NewValue)
```

Лямбда AST · строки 1500–1500

```
1500 Захват лямбды — [EndSliderMovement]
1500 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519023"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1501 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1802()
```

Лямбда AST · строки 1501–1501

```
1501 Захват лямбды — [BeginSliderMovement]
1501 Вызывает BeginSliderMovement()
```

<a id="sym-519024"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1502 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1902(float NewValue)
```

Лямбда AST · строки 1502–1502

```
1502 Захват лямбды — [EndSliderMovement]
1502 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519025"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1a02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1521 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1a02()
```

Лямбда AST · строки 1521–1528

```
1520 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1522 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1524   Возвращает SharedThis->GetTransformParameterValue(ParamName).Rotator().Roll
1527 Возвращает 0.0
```

<a id="sym-519026"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1b02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1530 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1b02()
```

Лямбда AST · строки 1530–1537

```
1529 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1531 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1533   Возвращает SharedThis->GetTransformParameterValue(ParamName).Rotator().Pitch
1536 Возвращает 0.0
```

<a id="sym-519027"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1c02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1539 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1c02()
```

Лямбда AST · строки 1539–1546

```
1538 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1540 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1542   Возвращает SharedThis->GetTransformParameterValue(ParamName).Rotator().Yaw
1545 Возвращает 0.0
```

<a id="sym-519028"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1d02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1547 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1d02(float Value)
```

Лямбда AST · строки 1547–1547

```
1547 Захват лямбды — [OnRotationChanged]
1547 Вызывает OnRotationChanged(Value, EAxis::X)
```

<a id="sym-519029"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1e02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1548 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1e02(float Value)
```

Лямбда AST · строки 1548–1548

```
1548 Захват лямбды — [OnRotationChanged]
1548 Вызывает OnRotationChanged(Value, EAxis::Y)
```

<a id="sym-519030"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1f02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1549 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e1f02(float Value)
```

Лямбда AST · строки 1549–1549

```
1549 Захват лямбды — [OnRotationChanged]
1549 Вызывает OnRotationChanged(Value, EAxis::Z)
```

<a id="sym-519031"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2002

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1550 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2002(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1550–1550

```
1550 Захват лямбды — [OnRotationCommitted]
1550 Вызывает OnRotationCommitted(Value, Type, EAxis::X)
```

<a id="sym-519032"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1551 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2102(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1551–1551

```
1551 Захват лямбды — [OnRotationCommitted]
1551 Вызывает OnRotationCommitted(Value, Type, EAxis::Y)
```

<a id="sym-519033"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1552 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2202(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1552–1552

```
1552 Захват лямбды — [OnRotationCommitted]
1552 Вызывает OnRotationCommitted(Value, Type, EAxis::Z)
```

<a id="sym-519034"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1555 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2302()
```

Лямбда AST · строки 1555–1555

```
1555 Захват лямбды — [BeginSliderMovement]
1555 Вызывает BeginSliderMovement()
```

<a id="sym-519035"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1556 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2402(float NewValue)
```

Лямбда AST · строки 1556–1556

```
1556 Захват лямбды — [EndSliderMovement]
1556 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519036"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1557 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2502()
```

Лямбда AST · строки 1557–1557

```
1557 Захват лямбды — [BeginSliderMovement]
1557 Вызывает BeginSliderMovement()
```

<a id="sym-519037"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1558 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2602(float NewValue)
```

Лямбда AST · строки 1558–1558

```
1558 Захват лямбды — [EndSliderMovement]
1558 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519038"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1559 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2702()
```

Лямбда AST · строки 1559–1559

```
1559 Захват лямбды — [BeginSliderMovement]
1559 Вызывает BeginSliderMovement()
```

<a id="sym-519039"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1560 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2802(float NewValue)
```

Лямбда AST · строки 1560–1560

```
1560 Захват лямбды — [EndSliderMovement]
1560 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519040"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1579 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2902()
```

Лямбда AST · строки 1579–1586

```
1578 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1580 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1582   Возвращает SharedThis->GetTransformParameterValue(ParamName).GetScale3D().X
1585 Возвращает 0.0
```

<a id="sym-519041"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2a02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1588 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2a02()
```

Лямбда AST · строки 1588–1595

```
1587 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1589 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1591   Возвращает SharedThis->GetTransformParameterValue(ParamName).GetScale3D().Y
1594 Возвращает 0.0
```

<a id="sym-519042"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2b02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1597 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2b02()
```

Лямбда AST · строки 1597–1604

```
1596 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), ParamName]
1598 Если (TSharedPtr<FCustomizableInstanceDetails> SharedThis = WeakThis.Pin())
1600   Возвращает SharedThis->GetTransformParameterValue(ParamName).GetScale3D().Z
1603 Возвращает 0.0
```

<a id="sym-519043"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2c02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1606 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2c02(float Value)
```

Лямбда AST · строки 1606–1606

```
1606 Захват лямбды — [OnScaleChanged]
1606 Вызывает OnScaleChanged(Value, EAxis::X)
```

<a id="sym-519044"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2d02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1607 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2d02(float Value)
```

Лямбда AST · строки 1607–1607

```
1607 Захват лямбды — [OnScaleChanged]
1607 Вызывает OnScaleChanged(Value, EAxis::Y)
```

<a id="sym-519045"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2e02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1608 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2e02(float Value)
```

Лямбда AST · строки 1608–1608

```
1608 Захват лямбды — [OnScaleChanged]
1608 Вызывает OnScaleChanged(Value, EAxis::Z)
```

<a id="sym-519046"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2f02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1609 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e2f02(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1609–1609

```
1609 Захват лямбды — [OnScaleCommitted]
1609 Вызывает OnScaleCommitted(Value, Type, EAxis::X)
```

<a id="sym-519047"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3002

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1610 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3002(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1610–1610

```
1610 Захват лямбды — [OnScaleCommitted]
1610 Вызывает OnScaleCommitted(Value, Type, EAxis::Y)
```

<a id="sym-519048"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1611 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3102(float Value, ETextCommit::Type Type)
```

Лямбда AST · строки 1611–1611

```
1611 Захват лямбды — [OnScaleCommitted]
1611 Вызывает OnScaleCommitted(Value, Type, EAxis::Z)
```

<a id="sym-519049"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1614 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3202()
```

Лямбда AST · строки 1614–1614

```
1614 Захват лямбды — [BeginSliderMovement]
1614 Вызывает BeginSliderMovement()
```

<a id="sym-519050"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1615 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3302(float NewValue)
```

Лямбда AST · строки 1615–1615

```
1615 Захват лямбды — [EndSliderMovement]
1615 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519051"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1616 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3402()
```

Лямбда AST · строки 1616–1616

```
1616 Захват лямбды — [BeginSliderMovement]
1616 Вызывает BeginSliderMovement()
```

<a id="sym-519052"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1617 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3502(float NewValue)
```

Лямбда AST · строки 1617–1617

```
1617 Захват лямбды — [EndSliderMovement]
1617 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519053"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1618 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3602()
```

Лямбда AST · строки 1618–1618

```
1618 Захват лямбды — [BeginSliderMovement]
1618 Вызывает BeginSliderMovement()
```

<a id="sym-519054"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1619 · function

```
FCustomizableInstanceDetails::GenerateTransformWidget::__anoneb4e199e3702(float NewValue)
```

Лямбда AST · строки 1619–1619

```
1619 Захват лямбды — [EndSliderMovement]
1619 Вызывает EndSliderMovement(NewValue)
```

<a id="sym-519055"></a>

## FCustomizableInstanceDetails::GetTransformParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1623 · function

```
FTransform FCustomizableInstanceDetails::GetTransformParameterValue(const FString ParamName) const
```

Возвращает результат CustomInstance->GetTransformParameterSelectedOption с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1623–1626

```
1625 Возвращает CustomInstance->GetTransformParameterSelectedOption(ParamName)
```

<a id="sym-519056"></a>

## FCustomizableInstanceDetails::OnTransformParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1628 · function

```
void FCustomizableInstanceDetails::OnTransformParameterChanged(FTransform NewValue,const FString ParamName)
```

AST · строки 1628–1637

```
1630 Объявляет — FTransform OldValue = CustomInstance->GetTransformParameterSelectedOption(ParamName);
1632 Если (!OldValue.Equals(NewValue))
1634   Вызывает CustomInstance->SetTransformParameterSelectedOption(ParamName, NewValue)
1635   Вызывает UpdateInstance()
```

<a id="sym-519057"></a>

## FCustomizableInstanceDetails::OnTransformParameterCommitted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1639 · function

```
void FCustomizableInstanceDetails::OnTransformParameterCommitted(FTransform NewTransform,ETextCommit::Type Type,const FString ParamName)
```

AST · строки 1639–1659

```
1641 Если (Type != ETextCommit::OnEnter)
1643   Завершает вызов без значения
1646 Объявляет — const FTransform OldValue = CustomInstance->GetTransformParameterSelectedOption(ParamName);
1647 Если (OldValue.Equals(NewTransform))
1649   Завершает вызов без значения
1653 Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("OnTransformParameterCommited", "Set Transform Parameter: {0}"), FText::FromString(ParamName)));
1654 Вызывает CustomInstance->Modify()
1655 Вызывает CustomInstance->SetTransformParameterSelectedOption(ParamName, NewTransform)
1658 Вызывает UpdateInstance()
```

<a id="sym-519058"></a>

## FCustomizableInstanceDetails::GenerateSimpleProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1664 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateSimpleProjector(const FString & ParamName)
```

AST · строки 1664–1737

```
1666 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
1667 Объявляет — const UProjectorParameter* ProjectorParameter = Editor->GetProjectorParameter();
1668 Объявляет — const bool bSelectedProjector = ProjectorParameter->IsProjectorSelected(ParamName);
1670 Объявляет — TSharedPtr<SButton> Button;
1671 Объявляет — TSharedPtr<SHorizontalBox> SimpleProjectorBox;
1673 Операция — SAssignNew(SimpleProjectorBox,SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.25f) [ SAssignNew(Button, SButton) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorSelectChanged, ParamName, -1) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .Text(bSelectedProjector ? LOCTEXT("Unselect Projector", "Unselect Projector") : LOCTEXT("Select Projector", "Select Projector")) .ToolTipText(bSelectedProjector ? LOCTEXT("Unselect Projector", "Unselect Projector") : LOCTEXT("Select Projector", "Select Projector")) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] + SHorizontalBox::Slot() .FillWidth(0.25f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorCopyTransform, ParamName, -1) .Content() [ SNew(STextBlock) .Text(LOCTEXT("CopyTransform_Text", "Copy Transform")) .ToolTipText(LOCTEXT("CopyTransform_Tooltip", "Copy Transform")) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] + SHorizontalBox::Slot() .FillWidth(0.25f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorPasteTransform, ParamName, -1) .Content() [ SNew(STextBlock) .Text(LOCTEXT("PasteTransform_Text", "Paste Transform")) .ToolTipText(LOCTEXT("PasteTransform_Tooltip", "Paste Transform")) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] + SHorizontalBox::Slot() .FillWidth(0.25f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorResetTransform, ParamName, -1) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ResetTransform_Text", "Reset Transform")) .ToolTipText(LOCTEXT("ResetTransform_Tooltip", "Reset Transform")) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ]
1734 Вызывает Button->SetBorderBackgroundColor(bSelectedProjector ? FLinearColor::Green : FLinearColor::White)
1736 Возвращает SimpleProjectorBox.ToSharedRef()
```

<a id="sym-519059"></a>

## FCustomizableInstanceDetails::OnProjectorSelectChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1740 · function

```
FReply FCustomizableInstanceDetails::OnProjectorSelectChanged(const FString ParamName,const int32 RangeIndex) const
```

AST · строки 1740–1755

```
1742 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
1744 Объявляет — const UProjectorParameter* ProjectorParameter = Editor->GetProjectorParameter();
1745 Если (ProjectorParameter->IsProjectorSelected(ParamName, RangeIndex))
1747   Вызывает Editor->HideGizmo()
1749 Иначе
1751   Вызывает Editor->ShowGizmoProjectorParameter(ParamName, RangeIndex)
1754 Возвращает FReply::Handled()
```

<a id="sym-519060"></a>

## FCustomizableInstanceDetails::OnProjectorCopyTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1758 · function

```
FReply FCustomizableInstanceDetails::OnProjectorCopyTransform(const FString ParamName,const int32 RangeIndex) const
```

AST · строки 1758–1789

```
1760 Объявляет — const int32 ParameterIndexInObject = CustomInstance->GetCustomizableObject()->GetPrivate()->FindParameter(ParamName);
1761 Объявляет — const int32 ProjectorParamIndex = CustomInstance->GetPrivate()->FindProjectorParameterNameIndex(ParamName);
1763 Если ((ParameterIndexInObject >= 0) && (ProjectorParamIndex >= 0))
1765   Объявляет — const TArray<FCustomizableObjectProjectorParameterValue>& ProjectorParameters = CustomInstance->GetPrivate()->GetDescriptor().ProjectorParameters;
1766   Объявляет — FCustomizableObjectProjector Value;
1768   Если (RangeIndex == -1)
1770     Записывает в Value значение ProjectorParameters[ProjectorParamIndex].Value
1772   Иначе
1772     Если (ProjectorParameters[ProjectorParamIndex].RangeValues.IsValidIndex(RangeIndex))
1774       Записывает в Value значение ProjectorParameters[ProjectorParamIndex].RangeValues[RangeIndex]
1776     Иначе
1778       Вызывает check(false)
1781   Объявляет — const UScriptStruct* Struct = Value.StaticStruct();
1782   Объявляет — FString Output = TEXT("");
1783   Вызывает Struct->ExportText(Output, &Value, nullptr, nullptr, (PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited | PPF_IncludeTransient), nullptr)
1785   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Output)
1788 Возвращает FReply::Handled()
```

<a id="sym-519061"></a>

## FCustomizableInstanceDetails::OnProjectorPasteTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1792 · function

```
FReply FCustomizableInstanceDetails::OnProjectorPasteTransform(const FString ParamName,const int32 RangeIndex)
```

AST · строки 1792–1812

```
1794 Объявляет — FString ClipboardText;
1795 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1796 Объявляет — FCustomizableObjectProjector DefaultValue;
1797 Объявляет — UScriptStruct* Struct = DefaultValue.StaticStruct();
1798 Вызывает Struct->ImportText(*ClipboardText, &DefaultValue, nullptr, 0, GLog, GetPathNameSafe(Struct))
1801 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("PasteTransform", "Paste Projector Transform"));
1802 Вызывает CustomInstance->Modify()
1803 Вызывает CustomInstance->SetProjectorParameterSelectedOption(ParamName, DefaultValue, RangeIndex)
1806 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
1808 Вызывает Editor->ShowGizmoProjectorParameter(ParamName, RangeIndex)
1809 Вызывает UpdateInstance()
1811 Возвращает FReply::Handled()
```

<a id="sym-519062"></a>

## FCustomizableInstanceDetails::OnProjectorResetTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1815 · function

```
FReply FCustomizableInstanceDetails::OnProjectorResetTransform(const FString ParamName,const int32 RangeIndex)
```

AST · строки 1815–1831

```
1817 Объявляет — const FCustomizableObjectProjector DefaultValue = CustomInstance->GetCustomizableObject()->GetProjectorParameterDefaultValue(ParamName);
1820 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("ResetTransform", "Reset Projector Transform"));
1821 Вызывает CustomInstance->Modify()
1822 Вызывает CustomInstance->SetProjectorParameterSelectedOption(ParamName, DefaultValue, RangeIndex)
1825 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
1827 Вызывает Editor->ShowGizmoProjectorParameter(ParamName, RangeIndex)
1828 Вызывает UpdateInstance()
1830 Возвращает FReply::Handled()
```

<a id="sym-519063"></a>

## FCustomizableInstanceDetails::GenerateMultidimensionalProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1834 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateMultidimensionalProjector(const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

AST · строки 1834–2150

```
1836 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
1837 Объявляет — const TArray<FCustomizableObjectProjectorParameterValue>& ProjectorParameters = CustomInstance->GetPrivate()->GetDescriptor().ProjectorParameters;
1838 Объявляет — const int32 ProjectorParamIndex = CustomInstance->GetPrivate()->FindProjectorParameterNameIndex(ParamName);
1840 Вызывает check(ProjectorParamIndex < ProjectorParameters.Num())
1843 Объявляет — const FString PoseSwitchEnumParamName = ParamName + POSE_PARAMETER_POSTFIX;
1844 Объявляет — const int32 PoseSwitchEnumParamIndexInObject = CustomizableObject.GetPrivate()->FindParameter(PoseSwitchEnumParamName);
1845 Объявляет — TSharedPtr<SVerticalBox> ProjectorBox = SNew(SVerticalBox);
1847 Если (PoseSwitchEnumParamIndexInObject != INDEX_NONE)
1849   Объявляет — const int32 NumPoseValues = CustomizableObject.GetPrivate()->GetEnumParameterNumValues(PoseSwitchEnumParamIndexInObject);
1851   Объявляет — TSharedPtr<TArray<TSharedPtr<FString>>>* FoundOptions = ProjectorParameterPoseOptions.Find(PoseSwitchEnumParamIndexInObject);
1852   Объявляет — TArray<TSharedPtr<FString>>& PoseOptionNamesAttribute = FoundOptions && FoundOptions->IsValid() ? *FoundOptions->Get() : *(ProjectorParameterPoseOptions.Add(PoseSwitchEnumParamIndexInObject, MakeShared<TArray<TSharedPtr<FString>>>()).Get());
1856   Вызывает PoseOptionNamesAttribute.Empty()
1858   Объявляет — FString PoseValue = CustomInstance->GetIntParameterSelectedOption(PoseSwitchEnumParamName, -1);
1859   Объявляет — int32 PoseValueIndex = 0;
1861   Цикл — for (int32 j = 0; j < NumPoseValues; ++j)
1863     Объявляет — const FString PossibleValue = CustomizableObject.GetPrivate()->GetIntParameterAvailableOption(PoseSwitchEnumParamIndexInObject, j);
1864     Если (PossibleValue == PoseValue)
1866       Записывает в PoseValueIndex значение j
1869     Вызывает PoseOptionNamesAttribute.Add(MakeShared<FString>(PossibleValue))
1872   Операция — ProjectorBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .FillHeight(10.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(0.45f) [ SNew(SSearchableComboBox) .ToolTipText(LOCTEXT("Pose selector tooltip", "Select the skeletal mesh pose used for projection. This does not control the actual visual mesh pose in the viewport (or during gameplay for that matter). It has to be manually set. You can drag&drop a pose onto the preview viewport.")) .OptionsSource(&PoseOptionNamesAttribute) .InitiallySelectedItem(PoseOptionNamesAttribute[PoseValueIndex]) .Method(EPopupMethod::UseCurrentWindow) .OnSelectionChanged(this, &FCustomizableInstanceDetails::OnProjectorTextureParameterComboBoxChanged, PoseSwitchEnumParamName, -1) .OnGenerateWidget(this, &FCustomizableInstanceDetails::OnGenerateWidgetProjectorParameter) .Content() [ SNew(STextBlock) .Text(FText::FromString(*PoseOptionNamesAttribute[PoseValueIndex])) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(0.3f) [ SNew(SButton) .ToolTipText(LOCTEXT("Add Layer", "Add Layer")) .Text(LOCTEXT("Add Layer", "Add Layer")) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorLayerAdded, ParamName) .HAlign(HAlign_Fill) ] ]
1910 Иначе
1912   Операция — ProjectorBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) //.FillHeight(10.f) [ SNew(SButton) .ToolTipText(LOCTEXT("Add Layer", "Add Layer")) .Text(LOCTEXT("Add Layer", "Add Layer")) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorLayerAdded, ParamName) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) ]
1926 Объявляет — const FString TextureSwitchEnumParamName = ParamName + IMAGE_PARAMETER_POSTFIX;
1927 Объявляет — const FString OpacitySliderParamName = ParamName + OPACITY_PARAMETER_POSTFIX;
1929 Объявляет — IDetailGroup* ProjectorGroup = *ParentsGroups.Find(ParamName);
1931 Цикл — for (int32 RangeIndex = 0; RangeIndex < ProjectorParameters[ProjectorParamIndex].RangeValues.Num(); ++RangeIndex)
1933   Объявляет — const int32 TextureSwitchEnumParamIndexInObject = CustomizableObject.GetPrivate()->FindParameter(TextureSwitchEnumParamName);
1934   Вызывает check(TextureSwitchEnumParamIndexInObject >= 0)
1934   Объявляет — TSharedPtr<FString> CurrentStateName = nullptr;
1936   Объявляет — const UProjectorParameter* ProjectorParameter = Editor->GetProjectorParameter();
1937   Объявляет — const bool bSelectedProjector = ProjectorParameter->IsProjectorSelected(ParamName, RangeIndex);
1940   Объявляет — TSharedPtr<SVerticalBox> LayerProperties = SNew(SVerticalBox);
1942   Объявляет — TSharedPtr<SHorizontalBox> ProjectorProperties;
1944   Объявляет — TSharedPtr<SHorizontalBox> OpacityRemoveWidget = SNew(SHorizontalBox);
1946   Объявляет — TSharedPtr<SButton> Button;
1948   Операция — SAssignNew(ProjectorProperties, SHorizontalBox) + SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SBox) .MinDesiredWidth(115.f) .MaxDesiredWidth(115.f) [ SAssignNew(Button, SButton) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorSelectChanged, ParamName, RangeIndex) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .Text(bSelectedProjector ? LOCTEXT("Unselect Projector", "Unselect Projector") : LOCTEXT("Select Projector", "Select Projector")) .ToolTipText(bSelectedProjector ? LOCTEXT("Unselect Projector", "Unselect Projector") : LOCTEXT("Select Projector", "Select Projector")) .Justification(ETextJustify::Center) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] ] + SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SButton) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorCopyTransform, ParamName, RangeIndex) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .ToolTipText(LOCTEXT("Copy Transform", "Copy Transform")) .Text(LOCTEXT("Copy Transform", "Copy Transform")) .AutoWrapText(true) .Justification(ETextJustify::Center) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] + SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SButton) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorPasteTransform, ParamName, RangeIndex) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .ToolTipText(LOCTEXT("Paste Transform", "Paste Transform")) .Text(LOCTEXT("Paste Transform", "Paste Transform")) .Justification(ETextJustify::Center) .AutoWrapText(true) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] + SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SButton) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorResetTransform, ParamName, RangeIndex) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .ToolTipText(LOCTEXT("Reset Transform", "Reset Transform")) .Text(LOCTEXT("Reset Transform", "Reset Transform")) .Justification(ETextJustify::Center) .AutoWrapText(true) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ]
2025   Вызывает Button->SetBorderBackgroundColor(bSelectedProjector ? FLinearColor::Green : FLinearColor::White)
2028   Объявляет — int32 NumValues = CustomizableObject.GetPrivate()->GetEnumParameterNumValues(TextureSwitchEnumParamIndexInObject);
2029   Объявляет — FString Value = CustomizableObject.IsParameterMultidimensional(TextureSwitchEnumParamName) ? CustomInstance->GetIntParameterSelectedOption(TextureSwitchEnumParamName, RangeIndex) : CustomInstance->GetIntParameterSelectedOption(TextureSwitchEnumParamName);
2032   Объявляет — TArray<TSharedPtr<FString>> OptionNamesAttribute;
2033   Объявляет — int32 ValueIndex = 0;
2035   Цикл — for (int32 CandidateIndex = 0; CandidateIndex < NumValues; ++CandidateIndex)
2037     Объявляет — FString PossibleValue = CustomizableObject.GetPrivate()->GetIntParameterAvailableOption(TextureSwitchEnumParamIndexInObject, CandidateIndex);
2038     Если (PossibleValue == Value)
2040       Записывает в ValueIndex значение CandidateIndex
2043     Вызывает OptionNamesAttribute.Add(MakeShared<FString>(CustomizableObject.GetPrivate()->GetIntParameterAvailableOption(TextureSwitchEnumParamIndexInObject, CandidateIndex)))
2047   Если (RangeIndex == 0)
2049     Вызывает ProjectorTextureOptions.Add(MakeShared<TArray<TSharedPtr<FString>>>(OptionNamesAttribute))
2052   Если (NumValues > 1)
2054     Операция — OpacityRemoveWidget->AddSlot() .Padding(1, 0) .FillWidth(0.3f) [ SNew(SBox) [ SNew(SSearchableComboBox) .OptionsSource(ProjectorTextureOptions.Last().Get()) .InitiallySelectedItem((*ProjectorTextureOptions.Last())[ValueIndex]) .OnGenerateWidget(this, &FCustomizableInstanceDetails::MakeTextureComboEntryWidget) .OnSelectionChanged(this, &FCustomizableInstanceDetails::OnProjectorTextureParameterComboBoxChanged, TextureSwitchEnumParamName, RangeIndex) .Content() [ SNew(STextBlock) .Text(FText::FromString(*(*ProjectorTextureOptions.Last())[ValueIndex])) ] ] ]
2074   Операция — OpacityRemoveWidget->AddSlot() .HAlign(HAlign_Fill) .Padding(1, 0) .FillWidth(0.7f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1, 0) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(1.0f) .Value(this, &FCustomizableInstanceDetails::GetFloatParameterValue, OpacitySliderParamName, RangeIndex) .OnValueChanged(this, &FCustomizableInstanceDetails::OnFloatParameterChanged, OpacitySliderParamName, RangeIndex) .OnValueCommitted(this, &FCustomizableInstanceDetails::OnFloatParameterCommited, OpacitySliderParamName, RangeIndex) .OnBeginSliderMovement(this, &FCustomizableInstanceDetails::OnFloatParameterSliderBegin, OpacitySliderParamName, RangeIndex) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] + SHorizontalBox::Slot() .Padding(1, 0) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FCustomizableInstanceDetails::OnProjectorLayerRemoved, ParamName, RangeIndex) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .ToolTipText(LOCTEXT("LayerProjectorRemoveLayer_ToolTip", "Remove Layer")) .Text(LOCTEXT("LayerProjectorRemoveLayer_Text", "X")) .Justification(ETextJustify::Center) .AutoWrapText(true) .Font(LayoutBuilder.Pin()->GetDetailFont()) ] ] ]
2114   Операция — LayerProperties->AddSlot() .AutoHeight() [ OpacityRemoveWidget.ToSharedRef() ]
2119   Операция — LayerProperties->AddSlot() .AutoHeight() .Padding(0.0f,5.0f,0.0f,0.0f) [ ProjectorProperties.ToSharedRef() ]
2127   Операция — ProjectorGroup->AddWidgetRow() .NameContent() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString("Layer " + FString::FromInt(RangeIndex))) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ LayerProperties.ToSharedRef() ] ]
2149 Возвращает ProjectorBox.ToSharedRef()
```

<a id="sym-519064"></a>

## FCustomizableInstanceDetails::OnGenerateWidgetProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2153 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::OnGenerateWidgetProjectorParameter(TSharedPtr<FString> InItem) const
```

AST · строки 2153–2156

```
2155 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem.Get()))
```

<a id="sym-519065"></a>

## FCustomizableInstanceDetails::OnExternalTypeParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2159 · function

```
void FCustomizableInstanceDetails::OnExternalTypeParameterChanged(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FStructOnScope> StructOnScope,FString ParamName,const int32 RangeIndex)
```

AST · строки 2159–2173

```
2161 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(StructOnScope->GetStructPtr()))
2163   Вызывает CustomInstance->Modify()
2165   Объявляет — FInstancedStruct InstancedStruct;
2166   Вызывает InstancedStruct.InitializeAs(ScriptStruct)
2167   Вызывает ScriptStruct->CopyScriptStruct(InstancedStruct.GetMutableMemory(), StructOnScope->GetStructMemory())
2169   Вызывает CustomInstance->SetExternalTypeParameterSelectedOption(ParamName, InstancedStruct, RangeIndex)
2171   Вызывает UpdateInstance()
```

<a id="sym-519066"></a>

## FCustomizableInstanceDetails::OnProjectorLayerAdded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2176 · function

```
FReply FCustomizableInstanceDetails::OnProjectorLayerAdded(FString ParamName)
```

AST · строки 2176–2191

```
2179 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("AddProjectorLayer", "Add Projector Layer"));
2180 Вызывает CustomInstance->Modify()
2182 Объявляет — const int32 NumLayers = CustomInstance->MultilayerProjectorNumLayers(*ParamName);
2183 Вызывает CustomInstance->MultilayerProjectorCreateLayer(*ParamName, NumLayers)
2186 Вызывает UpdateInstance()
2188 Вызывает FCoreUObjectDelegates::BroadcastOnObjectModified(CustomInstance.Get())
2190 Возвращает FReply::Handled()
```

<a id="sym-519067"></a>

## FCustomizableInstanceDetails::OnProjectorLayerRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2194 · function

```
FReply FCustomizableInstanceDetails::OnProjectorLayerRemoved(const FString ParamName,const int32 RangeIndex)
```

AST · строки 2194–2214

```
2197 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("RemoveProjectorLayer", "Remove Projector Layer"));
2198 Вызывает CustomInstance->Modify()
2201 Если (GetEditorChecked()->GetProjectorParameter()->IsProjectorSelected(ParamName, RangeIndex))
2203   Вызывает GetEditorChecked()->HideGizmo()
2206 Вызывает CustomInstance->MultilayerProjectorRemoveLayerAt(*ParamName, RangeIndex)
2209 Вызывает UpdateInstance()
2211 Вызывает FCoreUObjectDelegates::BroadcastOnObjectModified(CustomInstance.Get())
2213 Возвращает FReply::Handled()
```

<a id="sym-519068"></a>

## FCustomizableInstanceDetails::OnProjectorTextureParameterComboBoxChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2217 · function

```
void FCustomizableInstanceDetails::OnProjectorTextureParameterComboBoxChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,FString ParamName,int32 RangeIndex)
```

AST · строки 2217–2229

```
2219 Если (Selection.IsValid())
2222   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("SelectProjectorImage", "Select Projector Image"));
2223   Вызывает CustomInstance->Modify()
2224   Вызывает CustomInstance->SetIntParameterSelectedOption(ParamName, *Selection, RangeIndex)
2227   Вызывает UpdateInstance()
```

<a id="sym-519069"></a>

## FCustomizableInstanceDetails::GetEditorChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2232 · function

```
TSharedPtr<ICustomizableObjectInstanceEditor> FCustomizableInstanceDetails::GetEditorChecked() const
```

AST · строки 2232–2238

```
2234 Объявляет — TSharedPtr<ICustomizableObjectInstanceEditor> Editor = WeakEditor.Pin();
2235 Вызывает check(Editor)
2237 Возвращает Editor
```

<a id="sym-519070"></a>

## FCustomizableInstanceDetails::MakeTextureComboEntryWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2241 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::MakeTextureComboEntryWidget(TSharedPtr<FString> InItem) const
```

AST · строки 2241–2244

```
2243 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem.Get()))
```

<a id="sym-519071"></a>

## FCustomizableInstanceDetails::GenerateBoolWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2249 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateBoolWidget(const FString & ParamName)
```

AST · строки 2249–2260

```
2251 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SCheckBox) .HAlign(HAlign_Left) .IsChecked(this, &FCustomizableInstanceDetails::GetBoolParameterValue, ParamName) .OnCheckStateChanged(this, &FCustomizableInstanceDetails::OnBoolParameterChanged, ParamName) ]
```

<a id="sym-519072"></a>

## FCustomizableInstanceDetails::GetBoolParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2263 · function

```
ECheckBoxState FCustomizableInstanceDetails::GetBoolParameterValue(FString ParamName) const
```

AST · строки 2263–2267

```
2265 Объявляет — const bool bResult = CustomInstance->GetBoolParameterSelectedOption(ParamName);
2266 Возвращает bResult ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-519073"></a>

## FCustomizableInstanceDetails::OnBoolParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2270 · function

```
void FCustomizableInstanceDetails::OnBoolParameterChanged(ECheckBoxState InCheckboxState,FString ParamName)
```

AST · строки 2270–2279

```
2273 Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("SetParameterBool", "Set Bool Parameter: {0}"), FText::FromString(ParamName)));
2274 Вызывает CustomInstance->Modify()
2275 Вызывает CustomInstance->SetBoolParameterSelectedOption(ParamName, InCheckboxState == ECheckBoxState::Checked)
2278 Вызывает UpdateInstance()
```

<a id="sym-519074"></a>

## FCustomizableInstanceDetails::OnCopyAllParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2284 · function

```
FReply FCustomizableInstanceDetails::OnCopyAllParameters()
```

AST · строки 2284–2290

```
2286 Объявляет — const FString ExportedText = CustomInstance->GetPrivate()->GetDescriptor().ToString();
2287 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
2289 Возвращает FReply::Handled()
```

<a id="sym-519075"></a>

## FCustomizableInstanceDetails::OnPasteAllParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2293 · function

```
FReply FCustomizableInstanceDetails::OnPasteAllParameters()
```

AST · строки 2293–2319

```
2295 Объявляет — FString ClipText;
2296 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipText)
2298 Объявляет — FCustomizableObjectInstanceDescriptor& Descriptor = CustomInstance->GetPrivate()->GetDescriptor();
2299 Объявляет — const UScriptStruct* Struct = Descriptor.StaticStruct();
2301 Объявляет — bool bImported = false;
2303 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("OnPasteAllParameters", "Paste All Parameters"));
2304 Вызывает CustomInstance->Modify()
2306 Если (Struct->ImportText(*ClipText, &Descriptor, nullptr, 0, GLog, GetPathNameSafe(Struct)))
2308   Вызывает Descriptor.SetCustomizableObject(Descriptor.GetCustomizableObject())
2309   Записывает в bImported значение true
2313 Если (bImported)
2315   Вызывает UpdateInstance()
2318 Возвращает FReply::Handled()
```

<a id="sym-519076"></a>

## FCustomizableInstanceDetails::OnResetAllParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2322 · function

```
FReply FCustomizableInstanceDetails::OnResetAllParameters()
```

AST · строки 2322–2334

```
2325 Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("OnResetAllParameters", "Reset All Parameters"));
2326 Вызывает CustomInstance->Modify()
2328 Вызывает CustomInstance->SetDefaultValues()
2331 Вызывает UpdateInstance()
2333 Возвращает FReply::Handled()
```

<a id="sym-519077"></a>

## FCustomizableInstanceDetails::OnResetParameterButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2337 · function

```
void FCustomizableInstanceDetails::OnResetParameterButtonClicked(int32 ParameterIndex)
```

AST · строки 2337–2348

```
2339 Объявляет — FString ParameterName = CustomInstance->GetCustomizableObject()->GetParameterName(ParameterIndex);
2342 Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("OnResetParameter", "Reset Parameter: {0}"), FText::FromString(ParameterName)));
2343 Вызывает CustomInstance->Modify()
2344 Вызывает CustomInstance->SetDefaultValue(ParameterName)
2347 Вызывает UpdateInstance()
```

<a id="sym-519078"></a>

## FCustomizableInstanceDetails::OnInstanceTransacted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 2352 · function

```
void FCustomizableInstanceDetails::OnInstanceTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 2352–2359

```
2354 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
2357   Вызывает GetEditorChecked()->HideGizmo()
```

<a id="sym-519079"></a>

## FCustomizableInstanceDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 36 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableInstanceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0519.md#sym-518959)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-519080"></a>

## FCustomizableInstanceDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 40 · function

```
void FCustomizableInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-519081"></a>

## FCustomizableInstanceDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 43 · prototype

```
void FCustomizableInstanceDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0519.md#sym-518960)

Комментарий исходника

```
Customize details here.
```

<a id="sym-519082"></a>

## FCustomizableInstanceDetails::Refresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 47 · prototype

```
void FCustomizableInstanceDetails::Refresh() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518961)

Комментарий исходника

```
Refresh the custom details.
```

<a id="sym-519083"></a>

## FCustomizableInstanceDetails::UpdateInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 53 · prototype

```
void FCustomizableInstanceDetails::UpdateInstance()
```

[Разбор связанной реализации](symbols-0519.md#sym-518962)

Комментарий исходника

```
Updat the Instance if a parameter has been modified. Also creates a Delegate to refresh the UI if the
Instance has been updated successfully.
```

<a id="sym-519084"></a>

## FCustomizableInstanceDetails::InstanceUpdated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 56 · prototype

```
void FCustomizableInstanceDetails::InstanceUpdated(UCustomizableObjectInstance * Instance) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518963)

Комментарий исходника

```
Callback to regenerate the details when the instance has finished an update
```

<a id="sym-519085"></a>

## FCustomizableInstanceDetails::ObjectCompiled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 58 · prototype

```
void FCustomizableInstanceDetails::ObjectCompiled()
```

[Разбор связанной реализации](symbols-0519.md#sym-518964)

<a id="sym-519086"></a>

## FCustomizableInstanceDetails::GenerateStateSelector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 62 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateStateSelector()
```

[Разбор связанной реализации](symbols-0519.md#sym-518965)

Комментарий исходника

```
State Selector
Generates The StateSelector Widget
```

<a id="sym-519087"></a>

## FCustomizableInstanceDetails::OnStateComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 63 · prototype

```
void FCustomizableInstanceDetails::OnStateComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0519.md#sym-518967)

<a id="sym-519088"></a>

## FCustomizableInstanceDetails::OnShowOnlyRuntimeSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 66 · prototype

```
void FCustomizableInstanceDetails::OnShowOnlyRuntimeSelectionChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0519.md#sym-518968)

Комментарий исходника

```
Function to change the parameters view
```

<a id="sym-519089"></a>

## FCustomizableInstanceDetails::OnShowOnlyRelevantSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 67 · prototype

```
void FCustomizableInstanceDetails::OnShowOnlyRelevantSelectionChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0519.md#sym-518969)

<a id="sym-519090"></a>

## FCustomizableInstanceDetails::OnUseUISectionsSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 68 · prototype

```
void FCustomizableInstanceDetails::OnUseUISectionsSelectionChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0519.md#sym-518970)

<a id="sym-519091"></a>

## FCustomizableInstanceDetails::OnUseUIThumbnailsSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 69 · prototype

```
void FCustomizableInstanceDetails::OnUseUIThumbnailsSelectionChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0519.md#sym-518971)

<a id="sym-519092"></a>

## FCustomizableInstanceDetails::GenerateParametersView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 73 · prototype

```
bool FCustomizableInstanceDetails::GenerateParametersView(IDetailCategoryBuilder & MainCategory)
```

[Разбор связанной реализации](symbols-0519.md#sym-518976)

Комментарий исходника

```
Main parameter generation functions
Returns true if parameters have been hidden due to runtime type
```

<a id="sym-519093"></a>

## FCustomizableInstanceDetails::SortParametersAndUISections

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 83 · prototype

```
void FCustomizableInstanceDetails::SortParametersAndUISections(const UCustomizableObject & CustomizableObject,TArray<FParameterInfo> & ParametersToSort) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518974)

Комментарий исходника

```
Sort the contents of a Parameters Info array taking in consideration that the array should get sorted first by UI Section and then by
parameter UI order or Param name.
@note The result will be an array where the sections are in sequential order following an alphabetical ordering (A-Z)
where each section contains its parameters in an incremental numerical order (ParamUIOrder int) or incremental lexical order (ParamName)
@param CustomizableObject The customizable object the parameters are linked to.
@param ParametersToSort The array of parameters we want to get sorted out.
```

<a id="sym-519094"></a>

## FCustomizableInstanceDetails::RecursivelyAddParamAndChildren

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 85 · prototype

```
void FCustomizableInstanceDetails::RecursivelyAddParamAndChildren(const UCustomizableObject & CustomizableObject,const int32 ParamIndexInObject,const FString ParentName,IDetailCategoryBuilder & DetailsCategory)
```

[Разбор связанной реализации](symbols-0519.md#sym-518977)

<a id="sym-519095"></a>

## FCustomizableInstanceDetails::FillChildrenMap

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 86 · prototype

```
void FCustomizableInstanceDetails::FillChildrenMap(int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518978)

<a id="sym-519096"></a>

## FCustomizableInstanceDetails::IsVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 89 · prototype

```
bool FCustomizableInstanceDetails::IsVisible(int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518979)

Комментарий исходника

```
Function to determine if a parameter widget should be generated
```

<a id="sym-519097"></a>

## FCustomizableInstanceDetails::IsMultidimensionalProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 90 · prototype

```
bool FCustomizableInstanceDetails::IsMultidimensionalProjector(int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518981)

<a id="sym-519098"></a>

## FCustomizableInstanceDetails::IsIntParameterFilteredOut

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 93 · prototype

```
bool FCustomizableInstanceDetails::IsIntParameterFilteredOut(const UCustomizableObject & CustomizableObject,const FString & ParamName,const FString & ParamOption) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518980)

Комментарий исходника

```
@return true if the parameter doesn't match the current filter.
```

<a id="sym-519099"></a>

## FCustomizableInstanceDetails::GenerateParameterSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 96 · prototype

```
IDetailGroup * FCustomizableInstanceDetails::GenerateParameterSection(IDetailCategoryBuilder & DetailsCategory,const UCustomizableObject & CustomizableObject,const FString & ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518982)

Комментарий исходника

```
Main widget generation functions
```

<a id="sym-519100"></a>

## FCustomizableInstanceDetails::GenerateWidgetRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 97 · prototype

```
void FCustomizableInstanceDetails::GenerateWidgetRow(FDetailWidgetRow & WidgetRow,const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518983)

<a id="sym-519101"></a>

## FCustomizableInstanceDetails::GenerateParameterWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 98 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateParameterWidget(const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518984)

<a id="sym-519102"></a>

## FCustomizableInstanceDetails::GenerateIntWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 101 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateIntWidget(const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518985)

Комментарий исходника

```
Int FParameters Functions
```

<a id="sym-519103"></a>

## FCustomizableInstanceDetails::OnIntParameterComboBoxChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 102 · prototype

```
void FCustomizableInstanceDetails::OnIntParameterComboBoxChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,const FString ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518987)

<a id="sym-519104"></a>

## FCustomizableInstanceDetails::OnGenerateWidgetIntParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 103 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::OnGenerateWidgetIntParameter(TSharedPtr<FString> OptionName,const FString ParameterName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518986)

<a id="sym-519105"></a>

## FCustomizableInstanceDetails::GenerateFloatWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 106 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateFloatWidget(const UCustomizableObject & CustomizableObject,const FString & ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518988)

Комментарий исходника

```
Float FParameters Functions
```

<a id="sym-519106"></a>

## FCustomizableInstanceDetails::GetFloatParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 107 · prototype

```
float FCustomizableInstanceDetails::GetFloatParameterValue(const FString ParamName,int32 RangeIndex) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518989)

<a id="sym-519107"></a>

## FCustomizableInstanceDetails::OnFloatParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 108 · prototype

```
void FCustomizableInstanceDetails::OnFloatParameterChanged(float Value,const FString ParamName,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0519.md#sym-518990)

<a id="sym-519108"></a>

## FCustomizableInstanceDetails::OnFloatParameterSliderBegin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 109 · prototype

```
void FCustomizableInstanceDetails::OnFloatParameterSliderBegin(const FString ParamName,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0519.md#sym-518991)

<a id="sym-519109"></a>

## FCustomizableInstanceDetails::OnFloatParameterSliderEnd

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 110 · prototype

```
void FCustomizableInstanceDetails::OnFloatParameterSliderEnd(const FString ParamName,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0519.md#sym-518992)

<a id="sym-519110"></a>

## FCustomizableInstanceDetails::OnFloatParameterCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 111 · prototype

```
void FCustomizableInstanceDetails::OnFloatParameterCommited(float Value,ETextCommit::Type Type,const FString ParamName,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0519.md#sym-518993)

<a id="sym-519111"></a>

## FCustomizableInstanceDetails::OnTextureParameterSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 114 · prototype

```
void FCustomizableInstanceDetails::OnTextureParameterSelected(const FAssetData & AssetData,const FString ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518994)

Комментарий исходника

```
Texture FParameters Functions
```

<a id="sym-519112"></a>

## FCustomizableInstanceDetails::OnSkeletalMeshParameterSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 117 · prototype

```
void FCustomizableInstanceDetails::OnSkeletalMeshParameterSelected(const FAssetData & AssetData,const FString ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518995)

Комментарий исходника

```
Skeletal Mesh FParameters Functions
```

<a id="sym-519113"></a>

## FCustomizableInstanceDetails::OnMaterialParameterSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 120 · prototype

```
void FCustomizableInstanceDetails::OnMaterialParameterSelected(const FAssetData & AssetData,const FString ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518996)

Комментарий исходника

```
Material FParameters Functions
```

<a id="sym-519114"></a>

## FCustomizableInstanceDetails::GenerateColorWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 123 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateColorWidget(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518997)

Комментарий исходника

```
Color FParameters Functions
```

<a id="sym-519115"></a>

## FCustomizableInstanceDetails::GetColorParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 124 · prototype

```
FLinearColor FCustomizableInstanceDetails::GetColorParameterValue(const FString ParamName) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518998)

<a id="sym-519116"></a>

## FCustomizableInstanceDetails::OnColorBlockMouseButtonDown

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 125 · prototype

```
FReply FCustomizableInstanceDetails::OnColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FString ParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518999)

<a id="sym-519117"></a>

## FCustomizableInstanceDetails::OnSetColorFromColorPicker

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 126 · prototype

```
void FCustomizableInstanceDetails::OnSetColorFromColorPicker(FLinearColor NewColor,const FString PickerParamName)
```

[Разбор связанной реализации](symbols-0519.md#sym-519000)

<a id="sym-519118"></a>

## FCustomizableInstanceDetails::GenerateTransformWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 129 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateTransformWidget(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519001)

Комментарий исходника

```
Transform FParameters Functions
```

<a id="sym-519119"></a>

## FCustomizableInstanceDetails::GetTransformParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 130 · prototype

```
FTransform FCustomizableInstanceDetails::GetTransformParameterValue(const FString ParamName) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519055)

<a id="sym-519120"></a>

## FCustomizableInstanceDetails::OnTransformParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 131 · prototype

```
void FCustomizableInstanceDetails::OnTransformParameterChanged(FTransform NewTransform,const FString ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519056)

<a id="sym-519121"></a>

## FCustomizableInstanceDetails::OnTransformParameterCommitted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 132 · prototype

```
void FCustomizableInstanceDetails::OnTransformParameterCommitted(FTransform NewTransform,ETextCommit::Type Type,const FString ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519057)

<a id="sym-519122"></a>

## FCustomizableInstanceDetails::GenerateBoolWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 135 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateBoolWidget(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519071)

Комментарий исходника

```
Bool FParameters Functions
```

<a id="sym-519123"></a>

## FCustomizableInstanceDetails::GetBoolParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 136 · prototype

```
ECheckBoxState FCustomizableInstanceDetails::GetBoolParameterValue(const FString ParamName) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519072)

<a id="sym-519124"></a>

## FCustomizableInstanceDetails::OnBoolParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 137 · prototype

```
void FCustomizableInstanceDetails::OnBoolParameterChanged(ECheckBoxState InCheckboxState,const FString ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519073)

<a id="sym-519125"></a>

## FCustomizableInstanceDetails::GenerateSimpleProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 140 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateSimpleProjector(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519058)

Комментарий исходника

```
Projector FParameters Functions
```

<a id="sym-519126"></a>

## FCustomizableInstanceDetails::GenerateMultidimensionalProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 141 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateMultidimensionalProjector(const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

[Разбор связанной реализации](symbols-0520.md#sym-519063)

<a id="sym-519127"></a>

## FCustomizableInstanceDetails::GetEditorChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 142 · prototype

```
TSharedPtr<ICustomizableObjectInstanceEditor> FCustomizableInstanceDetails::GetEditorChecked() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519069)

<a id="sym-519128"></a>

## FCustomizableInstanceDetails::OnProjectorSelectChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 143 · prototype

```
FReply FCustomizableInstanceDetails::OnProjectorSelectChanged(const FString ParamName,const int32 RangeIndex) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519059)

<a id="sym-519129"></a>

## FCustomizableInstanceDetails::OnProjectorCopyTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 144 · prototype

```
FReply FCustomizableInstanceDetails::OnProjectorCopyTransform(const FString ParamName,const int32 RangeIndex) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519060)

<a id="sym-519130"></a>

## FCustomizableInstanceDetails::OnProjectorPasteTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 145 · prototype

```
FReply FCustomizableInstanceDetails::OnProjectorPasteTransform(const FString ParamName,const int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519061)

<a id="sym-519131"></a>

## FCustomizableInstanceDetails::OnProjectorResetTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 146 · prototype

```
FReply FCustomizableInstanceDetails::OnProjectorResetTransform(const FString ParamName,const int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519062)

<a id="sym-519132"></a>

## FCustomizableInstanceDetails::OnProjectorLayerAdded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 147 · prototype

```
FReply FCustomizableInstanceDetails::OnProjectorLayerAdded(const FString ParamName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519066)

<a id="sym-519133"></a>

## FCustomizableInstanceDetails::OnProjectorLayerRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 148 · prototype

```
FReply FCustomizableInstanceDetails::OnProjectorLayerRemoved(const FString ParamName,const int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519067)

<a id="sym-519134"></a>

## FCustomizableInstanceDetails::OnProjectorTextureParameterComboBoxChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 149 · prototype

```
void FCustomizableInstanceDetails::OnProjectorTextureParameterComboBoxChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,const FString ParamName,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519068)

<a id="sym-519135"></a>

## FCustomizableInstanceDetails::MakeTextureComboEntryWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 150 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::MakeTextureComboEntryWidget(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519070)

<a id="sym-519136"></a>

## FCustomizableInstanceDetails::OnGenerateWidgetProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 151 · prototype

```
TSharedRef<SWidget> FCustomizableInstanceDetails::OnGenerateWidgetProjectorParameter(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519064)

<a id="sym-519137"></a>

## FCustomizableInstanceDetails::OnExternalTypeParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 154 · prototype

```
void FCustomizableInstanceDetails::OnExternalTypeParameterChanged(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FStructOnScope> StructOnScope,FString ParamName,const int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519065)

Комментарий исходника

```
External Type FParmeter Functions
```

<a id="sym-519138"></a>

## FCustomizableInstanceDetails::OnCopyAllParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 157 · prototype

```
FReply FCustomizableInstanceDetails::OnCopyAllParameters()
```

[Разбор связанной реализации](symbols-0520.md#sym-519074)

Комментарий исходника

```
Parameter Functions
```

<a id="sym-519139"></a>

## FCustomizableInstanceDetails::OnPasteAllParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 158 · prototype

```
FReply FCustomizableInstanceDetails::OnPasteAllParameters()
```

[Разбор связанной реализации](symbols-0520.md#sym-519075)

<a id="sym-519140"></a>

## FCustomizableInstanceDetails::OnResetAllParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 159 · prototype

```
FReply FCustomizableInstanceDetails::OnResetAllParameters()
```

[Разбор связанной реализации](symbols-0520.md#sym-519076)

<a id="sym-519141"></a>

## FCustomizableInstanceDetails::OnResetParameterButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 160 · prototype

```
void FCustomizableInstanceDetails::OnResetParameterButtonClicked(int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519077)

<a id="sym-519142"></a>

## FCustomizableInstanceDetails::OnInstanceTransacted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.h, строка 163 · prototype

```
void FCustomizableInstanceDetails::OnInstanceTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0520.md#sym-519078)

Комментарий исходника

```
Transaction System
```

<a id="sym-519143"></a>

## CustomizableObjectBenchmarkingUtils::GenerateDeterministicSetOfInstances

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectBenchmarkingUtils.cpp, строка 8 · function

```
bool CustomizableObjectBenchmarkingUtils::GenerateDeterministicSetOfInstances(UCustomizableObject & TargetCustomizableObject,const uint16 InstancesPerState,TSpscQueue<TStrongObjectPtr<UCustomizableObjectInstance>> & OutGeneratedInstances,uint32 & OutSuccesfullyGeneratedInstanceCount)
```

AST · строки 8–59

```
10 Если (!TargetCustomizableObject.IsCompiled())
12   Возвращает false
15 Объявляет — const UModelResources* ModelResources = TargetCustomizableObject.GetPrivate()->GetModelResources();
16 Если (!ModelResources)
18   Возвращает false
22 Объявляет — const uint32 StateCount = TargetCustomizableObject.GetStateCount();
23 Вызывает check(StateCount >= 1)
25 Вызывает UE_LOGF(LogMutable, Display, "Requested Instances Count : %i", InstancesPerState)
26 Вызывает UE_LOGF(LogMutable, Display, "State Count = %i", StateCount)
29 Объявляет — const uint32 TotalInstancesToTestCount = InstancesPerState * StateCount;
30 Вызывает UE_LOGF(LogMutable,Display, "Generating %i instances (states * requested instances)...", TotalInstancesToTestCount)
33 Объявляет — FRandomStream RandomizationStream = FRandomStream(0);
36 Цикл — for (uint32 CustomizableObjectInstanceIndex = 0; CustomizableObjectInstanceIndex < InstancesPerState; CustomizableObjectInstanceIndex++)
38   Если (UCustomizableObjectInstance* GeneratedInstance = TargetCustomizableObject.CreateInstance())
41     Вызывает GeneratedInstance->SetRandomValuesFromStream(RandomizationStream)
43     Цикл — for (uint32 State = 0; State < StateCount; State++)
46       Вызывает GeneratedInstance->GetPrivate()->SetState(State)
47       Вызывает OutGeneratedInstances.Enqueue(GeneratedInstance->Clone())
48       Операция — OutSuccesfullyGeneratedInstanceCount++
51   Иначе
53     Вызывает UE_LOGF(LogMutable,Error, "Failed to generate COI for the %ls CO.",*TargetCustomizableObject.GetName())
54     Возвращает false
58 Возвращает true
```

<a id="sym-519144"></a>

## CustomizableObjectBenchmarkingUtils::GetOptimizationLevelForBenchmarking

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectBenchmarkingUtils.cpp, строка 62 · function

```
int32 CustomizableObjectBenchmarkingUtils::GetOptimizationLevelForBenchmarking()
```

AST · строки 62–65

```
64 Возвращает UE_MUTABLE_MAX_OPTIMIZATION
```

<a id="sym-519145"></a>

## FCustomizableObjectCompileRunnable::FCustomizableObjectCompileRunnable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 44 · function

```
FCustomizableObjectCompileRunnable::FCustomizableObjectCompileRunnable(UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> Root,const TSharedRef<FCustomizableObjectCompiler> & InCompiler)
```

AST · строки 44–50

```
45 Инициализирует — : MutableRoot(Root) , WeakCompiler(InCompiler) , bThreadCompleted(false)
49 Вызывает PrepareUnrealCompression()
```

<a id="sym-519146"></a>

## FCustomizableObjectCompileRunnable::LoadImageResourceReferenced

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 53 · function

```
UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> FCustomizableObjectCompileRunnable::LoadImageResourceReferenced(int32 ID)
```

AST · строки 53–82

```
55 Вызывает MUTABLE_CPUPROFILER_SCOPE(LoadResourceReferenced)
57 Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Image;
58 Если (!ReferencedTextures.IsValidIndex(ID))
61   Вызывает check(false)
62   Возвращает Image
66 Объявляет — FMutableSourceTextureData& TextureData = ReferencedTextures[ID];
69 Записывает в Image значение UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>()
70 Объявляет — constexpr int32 MipmapsToSkip = 0;
71 Объявляет — constexpr bool bLoadMipTail = false;
72 Объявляет — EUnrealToMutableConversionError Error = ConvertTextureUnrealSourceToMutable(Image.Get(), TextureData, MipmapsToSkip, bLoadMipTail);
74 Если (Error != EUnrealToMutableConversionError::Success)
78   Вызывает UE_LOGF(LogMutable, Warning, "Failed to load some source texture data for texture ID [%d]. Some textures may be corrupted.", ID)
81 Возвращает Image
```

<a id="sym-519147"></a>

## FCustomizableObjectCompileRunnable::Run

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 85 · function

```
uint32 FCustomizableObjectCompileRunnable::Run()
```

AST · строки 85–393

```
87 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_CORE_REGION)
89 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] FCustomizableObjectCompileRunnable::Run start.", FPlatformTime::Seconds())
91 Объявляет — uint32 Result = 1;
92 Записывает в ErrorMsg значение FString()
95 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::CompilerOptions> CompilerOptions = new UE::Mutable::Private::CompilerOptions();
97 Если (Options.OptimizationLevel > UE_MUTABLE_MAX_OPTIMIZATION)
99   Вызывает UE_LOGF(LogMutable, Log, "Mutable compile optimization level out of range. Clamping to maximum.")
100   Записывает в Options.OptimizationLevel значение UE_MUTABLE_MAX_OPTIMIZATION
103 Выбор ветви — switch (Options.OptimizationLevel)
105   Ветка 0
106     Вызывает CompilerOptions->SetOptimisationEnabled(false)
107     Вызывает CompilerOptions->SetConstReductionEnabled(false)
108     Вызывает CompilerOptions->SetOptimisationMaxIteration(1)
109     Выходит из ближайшего цикла или switch — break;
111   Ветка 1
112     Вызывает CompilerOptions->SetOptimisationEnabled(false)
113     Вызывает CompilerOptions->SetConstReductionEnabled(true)
114     Вызывает CompilerOptions->SetOptimisationMaxIteration(1)
115     Выходит из ближайшего цикла или switch — break;
117   Ветка 2
118     Вызывает CompilerOptions->SetOptimisationEnabled(true)
119     Вызывает CompilerOptions->SetConstReductionEnabled(true)
120     Вызывает CompilerOptions->SetOptimisationMaxIteration(0)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка default
124     Вызывает CompilerOptions->SetOptimisationEnabled(true)
125     Вызывает CompilerOptions->SetConstReductionEnabled(true)
126     Вызывает CompilerOptions->SetOptimisationMaxIteration(0)
127     Выходит из ближайшего цикла или switch — break;
131 Объявляет — bool bUseHighQualityCompression = (Options.TextureCompression == ECustomizableObjectTextureCompression::HighQuality);
132 Если (CVarMutableCompilerFastCompression->GetBool())
134   Записывает в bUseHighQualityCompression значение false
137 Если (bUseHighQualityCompression)
139   Вызывает CompilerOptions->SetImagePixelFormatOverride( UnrealPixelFormatFunc )
142 Вызывает CompilerOptions->SetReferencedResourceCallback( [this](int32 ID, TSharedPtr<UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage>> ResolvedImage, bool bRunImmediatlyIfPossible) { UE::Tasks::FTask LaunchTask = UE::Tasks::Launch(TEXT("LoadImageReferenceTasks"), [ID,ResolvedImage,this]() { UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Result = LoadImageResourceReferenced(ID); *ResolvedImage = Result; }, LowLevelTasks::ETaskPriority::BackgroundLow ); return LaunchTask; }, [this](int32 ID, const FString& MorphNameRef, TSharedPtr<UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh>> ResolvedMesh, bool bRunImmediatlyIfPossible) -> UE::Tasks::FTask { MUTABLE_CPUPROFILER_SCOPE(LoadMeshReferenceTasks); ResolvedMesh->Reset(); if (!ReferencedMeshes.IsValidIndex(ID)) { // The id is not valid for this CO check(false); return UE::Tasks::MakeCompletedTask<void>(); } UE::Tasks::FTaskEvent CompletionEvent(UE_SOURCE_LOCATION); // Find the mesh conversion data FMutableSourceMeshData& MeshData = ReferencedMeshes[ID]; FString MorphName = MorphNameRef; // It would be great to be able to do this conversion in a worker thread, but the engine doesn't support it yet. auto ConvertMeshFunc = [MeshData, MorphName, ResolvedMesh, CompletionEvent, WeakCompiler = WeakCompiler, bRunImmediatlyIfPossible]() mutable { MUTABLE_CPUPROFILER_SCOPE(LoadMeshFunc); check(IsInGameThread()); // If we are shutting down, we are not allowed to try to load anything. if (IsEngineExitRequested()) { *ResolvedMesh = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>(); CompletionEvent.Trigger(); return; } TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin(); if (!Compiler) { *ResolvedMesh = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>(); CompletionEvent.Trigger(); return; } TSharedRef<FMeshConversionContext> MeshConversionContext = MakeShared<FMeshConversionContext>(); MeshConversionContext->Source = MeshData; MeshConversionContext->MorphName = MorphName; MeshConversionContext->CompilationContext = Compiler->CompilationContext; // Convert Synchronously if (bRunImmediatlyIfPossible) { MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadObject(MeshData.Mesh))); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadObject(MeshData.TableReferenceSkeletalMesh))); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadClass(MeshData.AnimInstance))); UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext); ConvertTask.Wait(); *ResolvedMesh = MeshConversionContext->Result; CompletionEvent.Trigger(); return; } auto ConvertSkeletalMesh = [ResolvedMesh, MeshConversionContext, CompletionEvent]() { UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext); UE::Tasks::FTask LaunchTask = UE::Tasks::Launch(TEXT("ConvertSkeletalMeshToMutable Callback"), [ResolvedMesh, MeshConversionContext, CompletionEvent]() mutable { *ResolvedMesh = MeshConversionContext->Result; CompletionEvent.Trigger(); }, ConvertTask, UE::Tasks::ETaskPriority::Inherit); }; // Find assets to stream TArray<FSoftObjectPath> AssetsToStream; auto AddReferencedStreamableRenderAsset = [MeshConversionContext, &AssetsToStream](TSoftObjectPtr<UStreamableRenderAsset>& SoftObject) { if (UObject* Object = SoftObject.Get()) { MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object)); } else if (!SoftObject.IsNull()) { AssetsToStream.Add(SoftObject.ToSoftObjectPath()); } }; AddReferencedStreamableRenderAsset(MeshData.Mesh); AddReferencedStreamableRenderAsset(MeshData.TableReferenceSkeletalMesh); if (UObject* Object = MeshData.AnimInstance.Get()) { MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object)); } else if (!MeshData.AnimInstance.IsNull()) { AssetsToStream.Add(MeshData.AnimInstance.ToSoftObjectPath()); } if (AssetsToStream.IsEmpty()) { ConvertSkeletalMesh(); } else { UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked(); const TSharedRef<FMutableStreamableManager>& Streamable = System->GetPrivate()->StreamableManager; auto OnAssetLoadCallback = [MeshConversionContext, ConvertSkeletalMesh]() { MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.Mesh.Get())); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.TableReferenceSkeletalMesh.Get())); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.AnimInstance.Get())); ConvertSkeletalMesh(); }; if (IsRunningCookCommandlet()) { Streamable->RequestSyncLoad(AssetsToStream); OnAssetLoadCallback(); } else { Streamable->RequestAsyncLoad(AssetsToStream, OnAssetLoadCallback, FStreamableManager::AsyncLoadHighPriority - 1); } } }; if (IsInGameThread()) { ConvertMeshFunc(); } else { check(!bRunImmediatlyIfPossible); if (TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin()) { Compiler->AddGameThreadCompileTask(MoveTemp(ConvertMeshFunc)); } else { *ResolvedMesh = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>(); CompletionEvent.Trigger(); } } return CompletionEvent; } )
311 Объявляет — const int32 MinResidentMips = UTexture::GetStaticMinTextureResidentMipCount();
312 Вызывает CompilerOptions->SetDataPackingStrategy( MinResidentMips, Options.EmbeddedDataBytesLimit )
315 Вызывает CompilerOptions->SetEnableProgressiveImages(true)
318 Если (Options.TargetPlatform && Options.TargetPlatform->IsServerOnly())
320   Вызывает CompilerOptions->SetDisableMaterialGeneration(true)
323 Объявляет — TFunction<void()> WaitCallback = [WeakCompiler = WeakCompiler]() { TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin(); if (Compiler) { Compiler->Tick(true); } UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance(); if (System) { System->GetPrivate()->StreamableManager->Tick(true); } };
338 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::Compiler> Compiler = new UE::Mutable::Private::Compiler(CompilerOptions, WaitCallback);
340 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] FCustomizableObjectCompileRunnable Compile start.", FPlatformTime::Seconds())
341 Записывает в Model значение Compiler->Compile(MutableRoot, ExternalOperations)
344 Объявляет — TSharedPtr<const UE::Mutable::Private::FErrorLog> pLog = Compiler->GetLog();
345 Цикл — for (int32 i = 0; i < pLog->GetMessageCount(); ++i)
347   Объявляет — const FString& Message = pLog->GetMessageText(i);
348   Объявляет — const UE::Mutable::Private::ErrorLogMessageType MessageType = pLog->GetMessageType(i);
349   Объявляет — const UE::Mutable::Private::ErrorLogMessageAttachedDataView MessageAttachedData = pLog->GetMessageAttachedData(i);
351   Если (MessageType == UE::Mutable::Private::ELMT_WARNING || MessageType == UE::Mutable::Private::ELMT_ERROR)
353     Объявляет — const EMessageSeverity::Type Severity = MessageType == UE::Mutable::Private::ELMT_WARNING ? EMessageSeverity::Warning : EMessageSeverity::Error;
354     Объявляет — const ELoggerSpamBin SpamBin = [&] { switch (pLog->GetMessageSpamBin(i)) { case UE::Mutable::Private::ErrorLogMessageSpamBin::ELMSB_UNKNOWN_TAG: return ELoggerSpamBin::TagsNotFound; case UE::Mutable::Private::ErrorLogMessageSpamBin::ELMSB_ALL: default: return ELoggerSpamBin::ShowAll; } }();
364     Объявляет — const TArray<const void*, TInlineAllocator<4>>* MessageContexts = pLog->GetMessageContexts(i);
365     Если (ensure(MessageContexts))
367       Если (MessageAttachedData.UnassignedUVs && MessageAttachedData.UnassignedUVsSize > 0)
369         Объявляет — TSharedPtr<FErrorAttachedData> ErrorAttachedData = MakeShared<FErrorAttachedData>();
370         Вызывает ErrorAttachedData->UnassignedUVs.Reset()
371         Вызывает ErrorAttachedData->UnassignedUVs.Append(MessageAttachedData.UnassignedUVs, MessageAttachedData.UnassignedUVsSize)
373         Объявляет — const void* Context = MessageContexts->IsValidIndex(0) ? (*MessageContexts)[0] : nullptr;
374         Вызывает ArrayErrors.Add(FError(Severity, FText::AsCultureInvariant(Message), Context, ErrorAttachedData, SpamBin))
376       Иначе
378         Вызывает ArrayErrors.Add(FError(Severity, FText::AsCultureInvariant(Message), *MessageContexts, SpamBin))
384 Записывает в Compiler значение nullptr
386 Записывает в bThreadCompleted значение true
388 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] FCustomizableObjectCompileRunnable::Run end.", FPlatformTime::Seconds())
390 Вызывает TRACE_END_REGION(UE_MUTABLE_CORE_REGION)
392 Возвращает Result
```

<a id="sym-519148"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 144 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0102(int32 ID, TSharedPtr<UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage>> ResolvedImage, bool bRunImmediatlyIfPossible)
```

Лямбда AST · строки 144–155

```
143 Захват лямбды — [this]
145 Объявляет — UE::Tasks::FTask LaunchTask = UE::Tasks::Launch(TEXT("LoadImageReferenceTasks"), [ID,ResolvedImage,this]() { UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Result = LoadImageResourceReferenced(ID); *ResolvedImage = Result; }, LowLevelTasks::ETaskPriority::BackgroundLow );
154 Возвращает LaunchTask
```

<a id="sym-519149"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0102::__anon316bcdba0202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 147 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0102::__anon316bcdba0202()
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [ID,ResolvedImage,this]
148 Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Result = LoadImageResourceReferenced(ID);
149 Записывает в *ResolvedImage значение Result
```

<a id="sym-519150"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 158 · function

```
UE::Tasks::FTask FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302(int32 ID, const FString& MorphNameRef, TSharedPtr<UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh>> ResolvedMesh, bool bRunImmediatlyIfPossible)
```

Лямбда AST · строки 158–307

```
157 Захват лямбды — [this]
159 Вызывает MUTABLE_CPUPROFILER_SCOPE(LoadMeshReferenceTasks)
161 Вызывает ResolvedMesh->Reset()
163 Если (!ReferencedMeshes.IsValidIndex(ID))
166   Вызывает check(false)
167   Возвращает UE::Tasks::MakeCompletedTask<void>()
170 Объявляет — UE::Tasks::FTaskEvent CompletionEvent(UE_SOURCE_LOCATION);
173 Объявляет — FMutableSourceMeshData& MeshData = ReferencedMeshes[ID];
174 Объявляет — FString MorphName = MorphNameRef;
177 Объявляет — auto ConvertMeshFunc = [MeshData, MorphName, ResolvedMesh, CompletionEvent, WeakCompiler = WeakCompiler, bRunImmediatlyIfPossible]() mutable { MUTABLE_CPUPROFILER_SCOPE(LoadMeshFunc); check(IsInGameThread()); // If we are shutting down, we are not allowed to try to load anything. if (IsEngineExitRequested()) { *ResolvedMesh = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>(); CompletionEvent.Trigger(); return; } TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin(); if (!Compiler) { *ResolvedMesh = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>(); CompletionEvent.Trigger(); return; } TSharedRef<FMeshConversionContext> MeshConversionContext = MakeShared<FMeshConversionContext>(); MeshConversionContext->Source = MeshData; MeshConversionContext->MorphName = MorphName; MeshConversionContext->CompilationContext = Compiler->CompilationContext; // Convert Synchronously if (bRunImmediatlyIfPossible) { MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadObject(MeshData.Mesh))); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadObject(MeshData.TableReferenceSkeletalMesh))); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadClass(MeshData.AnimInstance))); UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext); ConvertTask.Wait(); *ResolvedMesh = MeshConversionContext->Result; CompletionEvent.Trigger(); return; } auto ConvertSkeletalMesh = [ResolvedMesh, MeshConversionContext, CompletionEvent]() { UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext); UE::Tasks::FTask LaunchTask = UE::Tasks::Launch(TEXT("ConvertSkeletalMeshToMutable Callback"), [ResolvedMesh, MeshConversionContext, CompletionEvent]() mutable { *ResolvedMesh = MeshConversionContext->Result; CompletionEvent.Trigger(); }, ConvertTask, UE::Tasks::ETaskPriority::Inherit); }; // Find assets to stream TArray<FSoftObjectPath> AssetsToStream; auto AddReferencedStreamableRenderAsset = [MeshConversionContext, &AssetsToStream](TSoftObjectPtr<UStreamableRenderAsset>& SoftObject) { if (UObject* Object = SoftObject.Get()) { MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object)); } else if (!SoftObject.IsNull()) { AssetsToStream.Add(SoftObject.ToSoftObjectPath()); } }; AddReferencedStreamableRenderAsset(MeshData.Mesh); AddReferencedStreamableRenderAsset(MeshData.TableReferenceSkeletalMesh); if (UObject* Object = MeshData.AnimInstance.Get()) { MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object)); } else if (!MeshData.AnimInstance.IsNull()) { AssetsToStream.Add(MeshData.AnimInstance.ToSoftObjectPath()); } if (AssetsToStream.IsEmpty()) { ConvertSkeletalMesh(); } else { UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked(); const TSharedRef<FMutableStreamableManager>& Streamable = System->GetPrivate()->StreamableManager; auto OnAssetLoadCallback = [MeshConversionContext, ConvertSkeletalMesh]() { MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.Mesh.Get())); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.TableReferenceSkeletalMesh.Get())); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.AnimInstance.Get())); ConvertSkeletalMesh(); }; if (IsRunningCookCommandlet()) { Streamable->RequestSyncLoad(AssetsToStream); OnAssetLoadCallback(); } else { Streamable->RequestAsyncLoad(AssetsToStream, OnAssetLoadCallback, FStreamableManager::AsyncLoadHighPriority - 1); } } };
288 Если (IsInGameThread())
290   Вызывает ConvertMeshFunc()
292 Иначе
294   Вызывает check(!bRunImmediatlyIfPossible)
295   Если (TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin())
297     Вызывает Compiler->AddGameThreadCompileTask(MoveTemp(ConvertMeshFunc))
299   Иначе
301     Записывает в *ResolvedMesh значение UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>()
302     Вызывает CompletionEvent.Trigger()
306 Возвращает CompletionEvent
```

<a id="sym-519151"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 178 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402()
```

Лямбда AST · строки 178–286

```
177 Захват лямбды — [MeshData, MorphName, ResolvedMesh, CompletionEvent, WeakCompiler = WeakCompiler, bRunImmediatlyIfPossible]
179 Вызывает MUTABLE_CPUPROFILER_SCOPE(LoadMeshFunc)
180 Вызывает check(IsInGameThread())
183 Если (IsEngineExitRequested())
185   Записывает в *ResolvedMesh значение UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>()
186   Вызывает CompletionEvent.Trigger()
187   Завершает вызов без значения
190 Объявляет — TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin();
191 Если (!Compiler)
193   Записывает в *ResolvedMesh значение UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>()
194   Вызывает CompletionEvent.Trigger()
195   Завершает вызов без значения
198 Объявляет — TSharedRef<FMeshConversionContext> MeshConversionContext = MakeShared<FMeshConversionContext>();
199 Записывает в MeshConversionContext->Source значение MeshData
200 Записывает в MeshConversionContext->MorphName значение MorphName
201 Записывает в MeshConversionContext->CompilationContext значение Compiler->CompilationContext
204 Если (bRunImmediatlyIfPossible)
206   Вызывает MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadObject(MeshData.Mesh)))
207   Вызывает MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadObject(MeshData.TableReferenceSkeletalMesh)))
208   Вызывает MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(UE::Mutable::Private::LoadClass(MeshData.AnimInstance)))
210   Объявляет — UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext);
211   Вызывает ConvertTask.Wait()
213   Записывает в *ResolvedMesh значение MeshConversionContext->Result
214   Вызывает CompletionEvent.Trigger()
215   Завершает вызов без значения
218 Объявляет — auto ConvertSkeletalMesh = [ResolvedMesh, MeshConversionContext, CompletionEvent]() { UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext); UE::Tasks::FTask LaunchTask = UE::Tasks::Launch(TEXT("ConvertSkeletalMeshToMutable Callback"), [ResolvedMesh, MeshConversionContext, CompletionEvent]() mutable { *ResolvedMesh = MeshConversionContext->Result; CompletionEvent.Trigger(); }, ConvertTask, UE::Tasks::ETaskPriority::Inherit); };
233 Объявляет — TArray<FSoftObjectPath> AssetsToStream;
234 Объявляет — auto AddReferencedStreamableRenderAsset = [MeshConversionContext, &AssetsToStream](TSoftObjectPtr<UStreamableRenderAsset>& SoftObject) { if (UObject* Object = SoftObject.Get()) { MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object)); } else if (!SoftObject.IsNull()) { AssetsToStream.Add(SoftObject.ToSoftObjectPath()); } };
246 Вызывает AddReferencedStreamableRenderAsset(MeshData.Mesh)
247 Вызывает AddReferencedStreamableRenderAsset(MeshData.TableReferenceSkeletalMesh)
249 Если (UObject* Object = MeshData.AnimInstance.Get())
251   Вызывает MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object))
253 Иначе
253   Если (!MeshData.AnimInstance.IsNull())
255     Вызывает AssetsToStream.Add(MeshData.AnimInstance.ToSoftObjectPath())
258 Если (AssetsToStream.IsEmpty())
260   Вызывает ConvertSkeletalMesh()
262 Иначе
264   Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
265   Объявляет — const TSharedRef<FMutableStreamableManager>& Streamable = System->GetPrivate()->StreamableManager;
267   Объявляет — auto OnAssetLoadCallback = [MeshConversionContext, ConvertSkeletalMesh]() { MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.Mesh.Get())); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.TableReferenceSkeletalMesh.Get())); MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.AnimInstance.Get())); ConvertSkeletalMesh(); };
276   Если (IsRunningCookCommandlet())
278     Вызывает Streamable->RequestSyncLoad(AssetsToStream)
279     Вызывает OnAssetLoadCallback()
281   Иначе
283     Вызывает Streamable->RequestAsyncLoad(AssetsToStream, OnAssetLoadCallback, FStreamableManager::AsyncLoadHighPriority - 1)
```

<a id="sym-519152"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 219 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0502()
```

Лямбда AST · строки 219–230

```
218 Захват лямбды — [ResolvedMesh, MeshConversionContext, CompletionEvent]
220 Объявляет — UE::Tasks::FTask ConvertTask = ConvertSkeletalMeshToMutable(MeshConversionContext);
222 Объявляет — UE::Tasks::FTask LaunchTask = UE::Tasks::Launch(TEXT("ConvertSkeletalMeshToMutable Callback"), [ResolvedMesh, MeshConversionContext, CompletionEvent]() mutable { *ResolvedMesh = MeshConversionContext->Result; CompletionEvent.Trigger(); }, ConvertTask, UE::Tasks::ETaskPriority::Inherit);
```

<a id="sym-519153"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0502::__anon316bcdba0602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 224 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0502::__anon316bcdba0602()
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — [ResolvedMesh, MeshConversionContext, CompletionEvent]
225 Записывает в *ResolvedMesh значение MeshConversionContext->Result
226 Вызывает CompletionEvent.Trigger()
```

<a id="sym-519154"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 235 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0702(TSoftObjectPtr<UStreamableRenderAsset>& SoftObject)
```

Лямбда AST · строки 235–244

```
234 Захват лямбды — [MeshConversionContext, &AssetsToStream]
236 Если (UObject* Object = SoftObject.Get())
238   Вызывает MeshConversionContext->ReferencedObjects.Add(TStrongObjectPtr<UObject>(Object))
240 Иначе
240   Если (!SoftObject.IsNull())
242     Вызывает AssetsToStream.Add(SoftObject.ToSoftObjectPath())
```

<a id="sym-519155"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 268 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0302::__anon316bcdba0402::__anon316bcdba0802()
```

Лямбда AST · строки 268–274

```
267 Захват лямбды — [MeshConversionContext, ConvertSkeletalMesh]
269 Вызывает MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.Mesh.Get()))
270 Вызывает MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.TableReferenceSkeletalMesh.Get()))
271 Вызывает MeshConversionContext->ReferencedObjects.Emplace(TStrongObjectPtr<UObject>(MeshConversionContext->Source.AnimInstance.Get()))
273 Вызывает ConvertSkeletalMesh()
```

<a id="sym-519156"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 324 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0902()
```

Лямбда AST · строки 324–336

```
323 Захват лямбды — [WeakCompiler = WeakCompiler]
325 Объявляет — TSharedPtr<FCustomizableObjectCompiler> Compiler = WeakCompiler.Pin();
326 Если (Compiler)
328   Вызывает Compiler->Tick(true)
331 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
332 Если (System)
334   Вызывает System->GetPrivate()->StreamableManager->Tick(true)
```

<a id="sym-519157"></a>

## FCustomizableObjectCompileRunnable::Run::__anon316bcdba0a02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 354 · function

```
FCustomizableObjectCompileRunnable::Run::__anon316bcdba0a02
```

Лямбда AST · строки 354–362

```
354 Захват лямбды — [&]
355 Выбор ветви — switch (pLog->GetMessageSpamBin(i))
356   Ветка UE::Mutable::Private::ErrorLogMessageSpamBin::ELMSB_UNKNOWN_TAG
357     Возвращает ELoggerSpamBin::TagsNotFound
358   Ветка UE::Mutable::Private::ErrorLogMessageSpamBin::ELMSB_ALL
359   Ветка default
360     Возвращает ELoggerSpamBin::ShowAll
```

<a id="sym-519158"></a>

## FCustomizableObjectCompileRunnable::IsCompleted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 396 · function

```
bool FCustomizableObjectCompileRunnable::IsCompleted() const
```

AST · строки 396–399

```
398 Возвращает bThreadCompleted
```

<a id="sym-519159"></a>

## FCustomizableObjectCompileRunnable::GetArrayErrors

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 402 · function

```
const TArray<FCustomizableObjectCompileRunnable::FError> & FCustomizableObjectCompileRunnable::GetArrayErrors() const
```

Границы Ctags · строки 402–405

```
404 Возвращает ArrayErrors
```

<a id="sym-519160"></a>

## FCustomizableObjectSaveDDRunnable::FCustomizableObjectSaveDDRunnable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 408 · function

```
FCustomizableObjectSaveDDRunnable::FCustomizableObjectSaveDDRunnable(const TSharedPtr<FCompilationRequest> & InRequest,TSharedPtr<UE::Mutable::Private::FMutableCachedPlatformData> & InPlatformData)
```

AST · строки 408–440

```
411 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectSaveDDRunnable::FCustomizableObjectSaveDDRunnable)
413 Записывает в PlatformData значение InPlatformData
415 Записывает в Options значение InRequest->Options
417 Записывает в DDCKey значение InRequest->GetDerivedDataCacheKey()
418 Записывает в DefaultDDCPolicy значение InRequest->GetDerivedDataCachePolicy()
420 Объявляет — UCustomizableObject* CustomizableObject = InRequest->GetCustomizableObject();
421 Записывает в CustomizableObjectName значение GetNameSafe(CustomizableObject)
422 Записывает в CustomizableObjectId значение GenerateDataDistributionIdentifier(*CustomizableObject)
424 Записывает в CustomizableObjectHeader.InternalVersion значение GetECustomizableObjectVersionEnumHash()
425 Записывает в CustomizableObjectHeader.VersionId значение CustomizableObject->GetPrivate()->GetVersionId()
429 Объявляет — FMemoryWriter64 MemoryWriter(ModelResourcesData);
430 Объявляет — FObjectAndNameAsStringProxyArchive ObjectWriter(MemoryWriter, true);
431 Вызывает PlatformData->ModelResources->Serialize(ObjectWriter)
434 Если (!Options.bIsCooking)
437   Записывает в FullFileName значение CustomizableObject->GetPrivate()->GetCompiledDataFileName(Options.TargetPlatform)
438   Записывает в PlatformData->ModelStreamableBulkData->FullFilePath значение FullFileName
```

<a id="sym-519161"></a>

## FCustomizableObjectSaveDDRunnable::Run

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 442 · function

```
uint32 FCustomizableObjectSaveDDRunnable::Run()
```

AST с фрагментами · строки 442–467

```
444 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectSaveDDRunnable::Run)
446 Если (PlatformData->Model)
448   Вызывает CachePlatformData()
450   Объявляет — bool bStoredSuccessfully = false;
453   Если (Options.bStoreCompiledDataInDDC && !DDCKey.Hash.IsZero())
455     Вызывает StoreCachedPlatformDataInDDC(bStoredSuccessfully)
458   Если (!Options.bIsCooking && !bStoredSuccessfully)
460     Вызывает StoreCachedPlatformDataToDisk()
464 Записывает в bThreadCompleted значение true
466 Возвращает 1
```

<a id="sym-519162"></a>

## FCustomizableObjectSaveDDRunnable::IsCompleted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 470 · function

```
bool FCustomizableObjectSaveDDRunnable::IsCompleted() const
```

AST · строки 470–473

```
472 Возвращает bThreadCompleted
```

<a id="sym-519163"></a>

## FCustomizableObjectSaveDDRunnable::GetTargetPlatform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 476 · function

```
const ITargetPlatform * FCustomizableObjectSaveDDRunnable::GetTargetPlatform() const
```

AST · строки 476–479

```
478 Возвращает Options.TargetPlatform
```

<a id="sym-519164"></a>

## FCustomizableObjectSaveDDRunnable::CachePlatformData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 482 · function

```
void FCustomizableObjectSaveDDRunnable::CachePlatformData()
```

AST · строки 482–515

```
484 Вызывает MUTABLE_CPUPROFILER_SCOPE(CachePlatformData)
486 Если (!PlatformData->Model || !PlatformData->ModelStreamableBulkData)
488   Вызывает check(false)
489   Завершает вызов без значения
495 Если (Options.bIsCooking)
497   Вызывает UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit(CustomizableObjectId, PlatformData->Model, *PlatformData->ModelStreamableBulkData.Get(), MAX_uint8, Options.bIsCooking, false, *Options.TargetPlatform, PlatformData->BulkDataFiles)
500 Иначе
502   Вызывает UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit(PlatformData->Model, *PlatformData->ModelStreamableBulkData.Get(), Options.TargetPlatform, MAX_uint64, PlatformData->BulkDataFiles)
508 Объявляет — FMemoryWriter64 ModelMemoryWriter(ModelData);
509 Объявляет — FUnrealMutableModelBulkWriterCook Streamer(&ModelMemoryWriter, &PlatformData->ModelStreamableData);
512 Объявляет — constexpr bool bDropData = true;
513 Вызывает UE::Mutable::Private::FModel::Serialise(PlatformData->Model.Get(), Streamer, bDropData)
```

<a id="sym-519165"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 518 · function

```
void FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC(bool & bStoredSuccessfully)
```

AST · строки 518–665

```
520 Вызывает MUTABLE_CPUPROFILER_SCOPE(StoreCachedPlatformDataInDDC)
522 Объявляет — using namespace UE::DerivedData;
524 Вызывает check(PlatformData->Model.Get() != nullptr)
525 Вызывает check(DDCKey.Hash.IsZero() == false)
527 Объявляет — UE::FSharedString SharedName = UE::FSharedString(CustomizableObjectName);
529 Записывает в bStoredSuccessfully значение true
532 Объявляет — FCacheRecordBuilder RecordBuilder(DDCKey);
535 Объявляет — FModelStreamableBulkData ModelStreamablesDDC = *PlatformData->ModelStreamableBulkData.Get();
539 Вызывает MUTABLE_CPUPROFILER_SCOPE(SerializeBulkDataForDDC)
542 Объявляет — const int32 MaxDDCFiles = Options.bIsCooking ? MAX_uint8 : 1 << 13;
543 Вызывает UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit(CustomizableObjectId, PlatformData->Model, ModelStreamablesDDC, MaxDDCFiles, Options.bIsCooking, !Options.bIsCooking, *Options.TargetPlatform, BulkDataFilesDDC)
546 Если (!Options.bIsCooking)
548   Объявляет — TArray<FCachePutValueRequest> PutValueRequests;
549   Вызывает PutValueRequests.Reserve(BulkDataFilesDDC.Num())
551   Объявляет — const auto WriteBulkDataDDC = [&PutValueRequests, &ModelStreamablesDDC, SharedName, DefaultDDCPolicy = DefaultDDCPolicy, DDCKey = DDCKey] (UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex) { FCachePutValueRequest& ValueRequest = PutValueRequests.AddDefaulted_GetRef(); ValueRequest.Name = SharedName; ValueRequest.Policy = DefaultDDCPolicy; ValueRequest.Value = FValue::Compress(FSharedBuffer::MakeView(FileBulkData.GetData(), FileBulkData.Num())); ValueRequest.Key = DDCKey; ValueRequest.Key.Hash = ValueRequest.Value.GetRawHash(); ModelStreamablesDDC.DDCValues.Add(ValueRequest.Value.GetRawHash()); };
563   Объявляет — constexpr bool bDropData = false;
564   Вызывает UE::Mutable::Private::SerializeBulkDataFiles(*PlatformData.Get(), BulkDataFilesDDC, WriteBulkDataDDC, bDropData)
566   Объявляет — FRequestOwner RequestOwner(UE::DerivedData::EPriority::Blocking);
567   Вызывает GetCache().PutValue(PutValueRequests, RequestOwner, [&bStoredSuccessfully](FCachePutValueResponse&& Response) { if (Response.Status != EStatus::Ok) { bStoredSuccessfully = false; } })
575   Вызывает RequestOwner.Wait()
577 Иначе
579   Объявляет — const auto WriteBulkDataDDC = [&RecordBuilder](UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex) { const FValueId ValueId = GetDerivedDataValueIdForResource(File.DataType, FileIndex, File.ResourceType, File.Flags); const FValue Value = FValue::Compress(FSharedBuffer::MakeView(FileBulkData.GetData(), FileBulkData.Num())); RecordBuilder.AddValue(ValueId, Value); };
587   Объявляет — constexpr bool bDropData = false;
588   Вызывает UE::Mutable::Private::SerializeBulkDataFiles(*PlatformData.Get(), BulkDataFilesDDC, WriteBulkDataDDC, bDropData)
594 Вызывает MUTABLE_CPUPROFILER_SCOPE(SerializeModelStreamables)
596 Объявляет — TArray64<uint8> ModelStreamablesBytesDDC;
597 Объявляет — FMemoryWriter64 MemoryWriterDDC(ModelStreamablesBytesDDC);
598 Операция — MemoryWriterDDC << ModelStreamablesDDC
600 Объявляет — const FValue ModelStreamablesValue = FValue::Compress(FSharedBuffer::MakeView(ModelStreamablesBytesDDC.GetData(), ModelStreamablesBytesDDC.Num()));
601 Вызывает RecordBuilder.AddValue(UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId(), ModelStreamablesValue)
607 Вызывает MUTABLE_CPUPROFILER_SCOPE(SerializeBulkDataFilesForDDC)
609 Объявляет — TArray<uint8> BulkDataFilesBytes;
610 Объявляет — FMemoryWriter MemoryWriter(BulkDataFilesBytes);
612 Операция — MemoryWriter << BulkDataFilesDDC
614 Объявляет — const FValue BulkDataFilesValue = FValue::Compress(FSharedBuffer::MakeView(BulkDataFilesBytes.GetData(), BulkDataFilesBytes.Num()));
615 Вызывает RecordBuilder.AddValue(UE::Mutable::Private::GetDerivedDataBulkDataFilesId(), BulkDataFilesValue)
620 Вызывает MUTABLE_CPUPROFILER_SCOPE(SerializeModelResourcesForDDC)
622 Объявляет — const FValue ModelResourcesValue = FValue::Compress(FSharedBuffer::MakeView(ModelResourcesData.GetData(), ModelResourcesData.Num()));
623 Вызывает RecordBuilder.AddValue(UE::Mutable::Private::GetDerivedDataModelResourcesId(), ModelResourcesValue)
628 Вызывает MUTABLE_CPUPROFILER_SCOPE(SerializeModelForDDC)
630 Объявляет — const FValue ModelValue = FValue::Compress(FSharedBuffer::MakeView(ModelData.GetData(), ModelData.Num()));
631 Вызывает RecordBuilder.AddValue(UE::Mutable::Private::GetDerivedDataModelId(), ModelValue)
636 Вызывает MUTABLE_CPUPROFILER_SCOPE(PushRecordToDDC)
637 Если (bStoredSuccessfully)
639   Объявляет — FRequestOwner RequestOwner(UE::DerivedData::EPriority::Blocking);
640   Объявляет — const FCachePutRequest PutRequest = { UE::FSharedString(CustomizableObjectName), RecordBuilder.Build(), DefaultDDCPolicy };
641   Вызывает GetCache().Put(MakeArrayView(&PutRequest, 1), RequestOwner, [&bStoredSuccessfully](FCachePutResponse&& Response) { if (Response.Status != EStatus::Ok) { bStoredSuccessfully = false; } })
650   Вызывает RequestOwner.Wait()
653 Если (bStoredSuccessfully)
655   Если (!Options.bIsCooking)
657     Записывает в *PlatformData->ModelStreamableBulkData.Get() значение ModelStreamablesDDC
660   Записывает в PlatformData->ModelStreamableBulkData->bIsStoredInDDC значение true
661   Записывает в PlatformData->ModelStreamableBulkData->DDCKey значение DDCKey
662   Записывает в PlatformData->ModelStreamableBulkData->DDCDefaultPolicy значение DefaultDDCPolicy
```

<a id="sym-519166"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0b02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 553 · function

```
FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0b02(UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex)
```

Лямбда AST · строки 553–561

```
551 Захват лямбды — [&PutValueRequests, &ModelStreamablesDDC, SharedName, DefaultDDCPolicy = DefaultDDCPolicy, DDCKey = DDCKey]
554 Объявляет — FCachePutValueRequest& ValueRequest = PutValueRequests.AddDefaulted_GetRef();
555 Записывает в ValueRequest.Name значение SharedName
556 Записывает в ValueRequest.Policy значение DefaultDDCPolicy
557 Записывает в ValueRequest.Value значение FValue::Compress(FSharedBuffer::MakeView(FileBulkData.GetData(), FileBulkData.Num()))
558 Записывает в ValueRequest.Key значение DDCKey
559 Записывает в ValueRequest.Key.Hash значение ValueRequest.Value.GetRawHash()
560 Вызывает ModelStreamablesDDC.DDCValues.Add(ValueRequest.Value.GetRawHash())
```

<a id="sym-519167"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0c02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 569 · function

```
FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0c02(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 569–574

```
568 Захват лямбды — [&bStoredSuccessfully]
570 Если (Response.Status != EStatus::Ok)
572   Записывает в bStoredSuccessfully значение false
```

<a id="sym-519168"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0d02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 580 · function

```
FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0d02(UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex)
```

Лямбда AST · строки 580–585

```
579 Захват лямбды — [&RecordBuilder]
581 Объявляет — const FValueId ValueId = GetDerivedDataValueIdForResource(File.DataType, FileIndex, File.ResourceType, File.Flags);
582 Объявляет — const FValue Value = FValue::Compress(FSharedBuffer::MakeView(FileBulkData.GetData(), FileBulkData.Num()));
584 Вызывает RecordBuilder.AddValue(ValueId, Value)
```

<a id="sym-519169"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0e02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 643 · function

```
FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC::__anon316bcdba0e02(FCachePutResponse&& Response)
```

Лямбда AST · строки 643–648

```
642 Захват лямбды — [&bStoredSuccessfully]
644 Если (Response.Status != EStatus::Ok)
646   Записывает в bStoredSuccessfully значение false
```

<a id="sym-519170"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataToDisk

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 668 · function

```
void FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataToDisk()
```

AST · строки 668–756

```
670 Вызывает MUTABLE_CPUPROFILER_SCOPE(StoreCachedPlatformDataToDisk)
672 Вызывает check(PlatformData->Model.Get() != nullptr)
673 Вызывает check(!Options.bIsCooking)
676 Объявляет — IFileManager& FileManager = IFileManager::Get();
677 Вызывает FileManager.MakeDirectory(*GetCompiledDataFolderPath(), true)
680 Объявляет — bool bSuccess = true;
681 Объявляет — TArray<TUniquePtr<FArchive>> MemoryWriters;
683 Объявляет — const int32 NumDataTypes = static_cast<int32>(UE::Mutable::Private::EStreamableDataType::DataTypeCount);
684 Цикл — for (int32 DataType = 0; DataType < NumDataTypes; ++DataType)
686   Объявляет — const FString FilePath = FullFileName + GetDataTypeExtension(static_cast<UE::Mutable::Private::EStreamableDataType>(DataType));
687   Если (FileManager.FileExists(*FilePath) && !FileManager.Delete(*FilePath, true, false, true))
690     Вызывает UE_LOGF(LogMutable, Error, "Failed to delete file for data type [%d].", DataType)
691     Записывает в bSuccess значение false
692     Выходит из ближайшего цикла или switch — break;
695   Если (FArchive* MemoryWriter = FileManager.CreateFileWriter(*FilePath))
697     Операция — *MemoryWriter << CustomizableObjectHeader
699     Вызывает MemoryWriters.Emplace(MemoryWriter)
703 Если (bSuccess)
706   Объявляет — const auto WriteBulkDataToDisk = [&MemoryWriters](UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex) { const int32 DataTypeIndex = static_cast<int32>(File.DataType); if (ensure(MemoryWriters.IsValidIndex(DataTypeIndex))) { MemoryWriters[DataTypeIndex]->Serialize(FileBulkData.GetData(), FileBulkData.Num() * sizeof(uint8)); } };
716   Объявляет — constexpr bool bDropData = true;
717   Вызывает UE::Mutable::Private::SerializeBulkDataFiles(*PlatformData.Get(), PlatformData->BulkDataFiles, WriteBulkDataToDisk, bDropData)
721   Если (ensure(MemoryWriters.IsValidIndex(0)))
723     Вызывает MemoryWriters[0]->Serialize(ModelResourcesData.GetData(), ModelResourcesData.Num() * sizeof(uint8))
726     Объявляет — TArray64<uint8> ModelStreamablesBytes;
727     Объявляет — FMemoryWriter64 ModelStreamablesMemoryWriter(ModelStreamablesBytes);
728     Операция — ModelStreamablesMemoryWriter << *PlatformData->ModelStreamableBulkData.Get()
730     Вызывает MemoryWriters[0]->Serialize(ModelStreamablesBytes.GetData(), ModelStreamablesBytes.Num() * sizeof(uint8))
731     Вызывает MemoryWriters[0]->Serialize(ModelData.GetData(), ModelData.Num() * sizeof(uint8))
735   Перебор — for (TUniquePtr<FArchive>& MemoryWriter : MemoryWriters)
737     Если (MemoryWriter)
739       Вызывает MemoryWriter->Flush()
741       Если (!MemoryWriter->Close())
743         Вызывает UE_LOGF(LogMutable, Error, "Failed to write file to disk. File [%ls].", *MemoryWriter->GetArchiveName())
744         Записывает в bSuccess значение false
745         Выходит из ближайшего цикла или switch — break;
751 Если (!bSuccess)
754   Вызывает PlatformData->Model.Reset()
```

<a id="sym-519171"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataToDisk::__anon316bcdba0f02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.cpp, строка 707 · function

```
FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataToDisk::__anon316bcdba0f02(UE::Mutable::Private::FFile& File, TArray64<uint8>& FileBulkData, uint32 FileIndex)
```

Лямбда AST · строки 707–713

```
706 Захват лямбды — [&MemoryWriters]
708 Объявляет — const int32 DataTypeIndex = static_cast<int32>(File.DataType);
709 Если (ensure(MemoryWriters.IsValidIndex(DataTypeIndex)))
711   Вызывает MemoryWriters[DataTypeIndex]->Serialize(FileBulkData.GetData(), FileBulkData.Num() * sizeof(uint8))
```

<a id="sym-519172"></a>

## FCustomizableObjectCompileRunnable::FError::FError

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 42 · function

```
FCustomizableObjectCompileRunnable::FError::FError(const EMessageSeverity::Type InSeverity,const FText & InMessage,const TArray<const void *,TInlineAllocator<4>> & InContexts,const ELoggerSpamBin InSpamBin=ELoggerSpamBin::ShowAll)
```

AST · строки 42–43

```
43 Инициализирует — : Severity(InSeverity), SpamBin(InSpamBin), Message(InMessage), Contexts(InContexts)
43 Пустое тело функции.
```

<a id="sym-519173"></a>

## FCustomizableObjectCompileRunnable::FError::FError

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 44 · function

```
FCustomizableObjectCompileRunnable::FError::FError(const EMessageSeverity::Type InSeverity,const FText & InMessage,const void * InContext,const TSharedPtr<FErrorAttachedData> & InAttachedData,const ELoggerSpamBin InSpamBin=ELoggerSpamBin::ShowAll)
```

AST · строки 44–45

```
45 Инициализирует — : Severity(InSeverity), SpamBin(InSpamBin), Message(InMessage), AttachedData(InAttachedData), Contexts{InContext}
45 Пустое тело функции.
```

<a id="sym-519174"></a>

## FCustomizableObjectCompileRunnable::LoadImageResourceReferenced

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 53 · prototype

```
UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> FCustomizableObjectCompileRunnable::LoadImageResourceReferenced(int32 ID)
```

[Разбор связанной реализации](symbols-0520.md#sym-519146)

<a id="sym-519175"></a>

## FCustomizableObjectCompileRunnable::FCustomizableObjectCompileRunnable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 57 · prototype

```
FCustomizableObjectCompileRunnable::FCustomizableObjectCompileRunnable(UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> Root,const TSharedRef<FCustomizableObjectCompiler> & InCompiler)
```

[Разбор связанной реализации](symbols-0520.md#sym-519145)

<a id="sym-519176"></a>

## FCustomizableObjectCompileRunnable::Run

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 60 · prototype

```
uint32 FCustomizableObjectCompileRunnable::Run()
```

[Разбор связанной реализации](symbols-0520.md#sym-519147)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-519177"></a>

## FCustomizableObjectCompileRunnable::IsCompleted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 65 · prototype

```
bool FCustomizableObjectCompileRunnable::IsCompleted() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519158)

<a id="sym-519178"></a>

## FCustomizableObjectCompileRunnable::GetArrayErrors

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 68 · prototype

```
const TArray<FError> & FCustomizableObjectCompileRunnable::GetArrayErrors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-519179"></a>

## FCustomizableObjectSaveDDRunnable::FCustomizableObjectSaveDDRunnable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 92 · prototype

```
FCustomizableObjectSaveDDRunnable::FCustomizableObjectSaveDDRunnable(const TSharedPtr<FCompilationRequest> & InRequest,TSharedPtr<UE::Mutable::Private::FMutableCachedPlatformData> & InPlatformData)
```

[Разбор связанной реализации](symbols-0520.md#sym-519160)

<a id="sym-519180"></a>

## FCustomizableObjectSaveDDRunnable::Run

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 95 · prototype

```
uint32 FCustomizableObjectSaveDDRunnable::Run()
```

[Разбор связанной реализации](symbols-0520.md#sym-519161)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-519181"></a>

## FCustomizableObjectSaveDDRunnable::IsCompleted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 98 · prototype

```
bool FCustomizableObjectSaveDDRunnable::IsCompleted() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519162)

<a id="sym-519182"></a>

## FCustomizableObjectSaveDDRunnable::GetTargetPlatform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 101 · prototype

```
const ITargetPlatform * FCustomizableObjectSaveDDRunnable::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519163)

<a id="sym-519183"></a>

## FCustomizableObjectSaveDDRunnable::CachePlatformData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 105 · prototype

```
void FCustomizableObjectSaveDDRunnable::CachePlatformData()
```

[Разбор связанной реализации](symbols-0520.md#sym-519164)

<a id="sym-519184"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 107 · prototype

```
void FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataInDDC(bool & bStoredSuccessfully)
```

[Разбор связанной реализации](symbols-0520.md#sym-519165)

<a id="sym-519185"></a>

## FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataToDisk

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompileRunnable.h, строка 109 · prototype

```
void FCustomizableObjectSaveDDRunnable::StoreCachedPlatformDataToDisk()
```

[Разбор связанной реализации](symbols-0520.md#sym-519170)

<a id="sym-519186"></a>

## FCustomizableObjectCompiler::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 50 · function

```
void FCustomizableObjectCompiler::Tick(bool bBlocking)
```

AST · строки 50–137

```
52 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectCompiler::Tick)
54 Если (bBlocking)
58   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
59   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
61   Если (AssetRegistry.IsGathering())
63     Вызывает AssetRegistry.SearchAllAssets(true)
67 Вызывает ProcessCompileTasks()
69 Объявляет — bool bFinished = true;
71 Если (TryPopCompileRequest())
73   Записывает в bFinished значение false
75 Объявляет — FName CurrentPackageName = CurrentObject ? CurrentObject->GetPackage()->GetFName() : NAME_None;
76 Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(CurrentPackageName, PackageAccessTrackingOps::NAME_PostLoad)
78 Если (LoadModelDataFromDDCEvent.IsValid())
80   Записывает в bFinished значение false
82   Если (LoadModelDataFromDDCEvent->IsCompleted())
84     Вызывает FinishLoadingModelDataFromDDC()
88 Если (LoadStreamableDataFromDDCEvent.IsValid())
90   Записывает в bFinished значение false
92   Если (LoadStreamableDataFromDDCEvent->IsCompleted())
94     Вызывает FinishLoadingStreamableDataFromDDC()
98 Если (AsynchronousStreamableHandlePtr && AsynchronousStreamableHandlePtr->IsActive())
100   Записывает в bFinished значение false
103 Если (CompileTask)
105   Записывает в bFinished значение false
106   Если (CompileTask->IsCompleted())
108     Вызывает FinishCompilationTask()
110     Если (SaveDDTask.IsValid())
112       Вызывает SaveCODerivedData()
117 Если (SaveDDTask)
119   Записывает в bFinished значение false
121   Если (SaveDDTask->IsCompleted())
123     Вызывает FinishSavingDerivedDataTask()
127 Если (bFinished && CurrentRequest.IsValid())
129   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, GetCompilationResult())
132 Если (CompileNotificationHandle.IsValid())
134   Объявляет — const int32 NumCompletedRequests = NumCompilationRequests - GetRemainingWork();
135   Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(CompileNotificationHandle, NumCompletedRequests, NumCompilationRequests)
```

<a id="sym-519187"></a>

## FCustomizableObjectCompiler::GetRemainingWork

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 140 · function

```
int32 FCustomizableObjectCompiler::GetRemainingWork() const
```

Возвращает результат GetNumCompileRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает GetNumCompileRequests()
```

<a id="sym-519188"></a>

## FCustomizableObjectCompiler::GetNumCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 146 · function

```
int32 FCustomizableObjectCompiler::GetNumCompileRequests() const
```

AST · строки 146–149

```
148 Возвращает static_cast<int32>(CurrentRequest.IsValid()) + CompileRequests.Num()
```

<a id="sym-519189"></a>

## FCustomizableObjectCompiler::PreloadReferencerAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 152 · function

```
void FCustomizableObjectCompiler::PreloadReferencerAssets()
```

AST · строки 152–194

```
154 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_PRELOAD_REGION)
155 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Preload asynchronously assets start.", FPlatformTime::Seconds())
157 Объявляет — TArray<FAssetData> ReferencingAssets;
158 Вызывает GetReferencingPackages(*CurrentObject, ReferencingAssets)
160 Объявляет — TArray<FSoftObjectPath> ArrayAssetToStream;
161 Перебор — for (FAssetData& Element : ReferencingAssets)
163   Вызывает ArrayAssetToStream.Add(Element.GetSoftObjectPath())
166 Объявляет — bool bAssetsLoaded = true;
168 Объявляет — const bool bAsync = CurrentRequest->bAsync;
169 Если (ArrayAssetToStream.Num() > 0)
174   Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
175   Объявляет — const TSharedRef<FMutableStreamableManager>& Streamable = System->GetPrivate()->StreamableManager;
177   Если (bAsync && !CurrentOptions.bIsCooking)
179     Вызывает AddCompileNotification(LOCTEXT("LoadingReferencerAssets", "Loading assets"))
181     Записывает в AsynchronousStreamableHandlePtr значение Streamable->RequestAsyncLoad(ArrayAssetToStream, FStreamableDelegate::CreateRaw(this, &FCustomizableObjectCompiler::PreloadingReferencerAssetsCallback, bAsync))
182     Записывает в bAssetsLoaded значение false
184   Иначе
186     Вызывает Streamable->RequestSyncLoad(ArrayAssetToStream)
190 Если (bAssetsLoaded)
192   Вызывает PreloadingReferencerAssetsCallback(bAsync)
```

<a id="sym-519190"></a>

## FCustomizableObjectCompiler::PreloadingReferencerAssetsCallback

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 197 · function

```
void FCustomizableObjectCompiler::PreloadingReferencerAssetsCallback(bool bAsync)
```

AST · строки 197–220

```
199 Вызывает check(IsInGameThread())
201 Вызывает check(ArrayGCProtect.IsEmpty())
203 Если (AsynchronousStreamableHandlePtr)
205   Объявляет — TArray<FSoftObjectPath> AssetsToStream;
206   Вызывает AsynchronousStreamableHandlePtr->GetRequestedAssets(AssetsToStream)
208   Перебор — for (FSoftObjectPath AssetToStream : AssetsToStream)
210     Вызывает ArrayGCProtect.Add(UE::Mutable::Private::LoadObject(AssetToStream))
213   Записывает в AsynchronousStreamableHandlePtr значение nullptr
216 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Preload asynchronously assets end.", FPlatformTime::Seconds())
217 Вызывает TRACE_END_REGION(UE_MUTABLE_PRELOAD_REGION)
219 Вызывает CompileInternal(bAsync)
```

<a id="sym-519191"></a>

## FCustomizableObjectCompiler::Compile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 223 · function

```
void FCustomizableObjectCompiler::Compile(const TSharedRef<FCompilationRequest> & InCompileRequest)
```

AST с фрагментами · строки 223–437

```
225 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectCompiler::Compile)
227 Вызывает check(IsInGameThread())
230 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
231 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
232 Вызывает check (AssetRegistry.IsSearchAllAssets())
233 Вызывает check (!AssetRegistry.IsGathering())
236 Объявляет — UCustomizableObject* Object = InCompileRequest->GetCustomizableObject();
237 Если (!Object)
239   Вызывает UE_LOGF(LogMutable, Warning, "Failed to compile Customizable Object. Object is missing.")
241   Объявляет — FCompileCallbackParams Params;
242   Записывает в Params.bRequestFailed значение true
244   Вызывает InCompileRequest->Callback.ExecuteIfBound(Params)
245   Вызывает InCompileRequest->CallbackNative.ExecuteIfBound(Params)
246   Завершает вызов без значения
249 Если (InCompileRequest->bSkipIfCompiled && Object->IsCompiled())
252   Объявляет — FCompileCallbackParams Params;
253   Записывает в Params.bSkipped значение true
255   Вызывает InCompileRequest->Callback.ExecuteIfBound(Params)
256   Вызывает InCompileRequest->CallbackNative.ExecuteIfBound(Params)
257   Завершает вызов без значения
260 Если (InCompileRequest->bSkipIfNotOutOfDate)
262   Объявляет — TArray<FName> OutOfDatePackages;
263   Объявляет — TArray<FName> AddedPackages;
264   Объявляет — TArray<FName> RemovedPackages;
265   Объявляет — bool bReleaseVersion;
266   Если (!Object->GetPrivate()->IsCompilationOutOfDate(false, OutOfDatePackages, AddedPackages, RemovedPackages, bReleaseVersion))
268     Объявляет — FCompileCallbackParams Params;
269     Записывает в Params.bSkipped значение true
270     Записывает в Params.bCompiled значение Object->IsCompiled()
272     Вызывает InCompileRequest->Callback.ExecuteIfBound(Params)
273     Вызывает InCompileRequest->CallbackNative.ExecuteIfBound(Params)
274     Завершает вызов без значения
278 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_COMPILE_REGION)
279 Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(Object, PackageAccessTrackingOps::NAME_PostLoad)
281 Вызывает check(!CurrentRequest)
283 Записывает в CurrentRequest значение InCompileRequest.ToSharedPtr()
284 Записывает в CurrentObject значение Object
285 Записывает в CurrentOptions значение InCompileRequest->Options
288 Если (CurrentObject->GetPrivate()->CompilationLogger)
290   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info, FText::FromString("=================== Object Compilation ==================="));
291   Вызывает CurrentObject->GetPrivate()->CompilationLogger->LogMessage(Message)
294 Если (!UCustomizableObjectSystem::IsActive())
296   Вызывает CompilerLog( LOCTEXT("CompilationFailure_MutableIsDisabled","Failed to compile Customizable Object. Mutable is disabled. To enable it set the CVar Mutable.Enabled to true."), CurrentObject, EMessageSeverity::Warning)
297   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
298   Завершает вызов без значения
301 Объявляет — TArray<const UObject*> VisitedCustomizableObjects;
302 Объявляет — const UCustomizableObject* RootObject = GraphTraversal::GetRootObject(CurrentObject, &VisitedCustomizableObjects);
305 Если (!RootObject)
307   Вызывает CompilerLog(LOCTEXT("CompilationFailure_COCircularReferenceFound", "Failed to compile Customizable Object. Customizable Object circular reference found."), CurrentObject, EMessageSeverity::Warning)
310   Вызывает check(VisitedCustomizableObjects.Num() >= 2)
311   Если (VisitedCustomizableObjects.Num() >= 2)
313     Объявляет — const FString InvalidObjectName = "Unknown";
315     Объявляет — const FText CycleStartObjectName = FText::FromString( ensure(VisitedCustomizableObjects[0]) ? VisitedCustomizableObjects[0]->GetName() : InvalidObjectName );
316     Объявляет — const FText CycleClosureObjectName = FText::FromString( ensure(VisitedCustomizableObjects[VisitedCustomizableObjects.Num() - 1]) ? VisitedCustomizableObjects[VisitedCustomizableObjects.Num() - 1]->GetName() : InvalidObjectName );
317     Объявляет — const FText WarningText = FText::Format(LOCTEXT("CompilationFailure_COCircularReferenceFoundDetails", "Circular reference found starting at '{0}' CO and finishing at '{1}' CO. COs part of the cycle :"), CycleStartObjectName, CycleClosureObjectName);
319     Вызывает CompilerLog( WarningText , VisitedCustomizableObjects, EMessageSeverity::Warning)
322   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
323   Завершает вызов без значения
326 Если (RootObject->VersionBridge && !RootObject->VersionBridge->GetClass()->ImplementsInterface(UCustomizableObjectVersionBridgeInterface::StaticClass()))
328   Объявляет — const FText WarningText = FText::Format(LOCTEXT("CompilationFailure_RootNotImplementingVersionBridgeInterface", "Failed to compile Customizable Object. The VersionBridge asset {0} does not implement the required UCustomizableObjectVersionBridgeInterface"), FText::FromString(RootObject->VersionBridge.GetName()));
329   Вызывает CompilerLog( WarningText, {RootObject, RootObject->VersionBridge}, EMessageSeverity::Warning)
330   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
331   Завершает вызов без значения
334 Если (!CurrentOptions.bIsCooking && IsRunningCookCommandlet())
336   Вызывает CompilerLog( LOCTEXT("CompilationSuspended_CookInProgress", "Editor compilation suspended. Can not compile COs when the cook commandlet is running."), CurrentObject, EMessageSeverity::Info)
337   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
338   Завершает вызов без значения
341 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
343 Если (!CurrentRequest->bAsync)
346   Вызывает System->GetPrivate()->BlockTillAllRequestsFinished()
349 Вызывает check(!CurrentObject->GetPrivate()->IsLocked())
352 Если (!System->LockObject(CurrentObject))
354   Объявляет — FString Message = FString::Printf(TEXT("Customizable Object %s is already being compiled or updated. Please wait a few seconds and try again."), *CurrentObject->GetName());
355   Вызывает UE_LOGF(LogMutable, Warning, "%ls", *Message)
357   Объявляет — FNotificationInfo Info(LOCTEXT("CustomizableObjectBeingCompilerOrUpdated", "Customizable Object compile and/or update still in process. Please wait a few seconds and try again."));
358   Записывает в Info.bFireAndForget значение true
359   Записывает в Info.bUseThrobber значение true
360   Записывает в Info.FadeOutDuration значение 1.0f
361   Записывает в Info.ExpireDuration значение 1.0f
362   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
364   Записывает в CurrentObject значение nullptr
365   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
366   Завершает вызов без значения
369 Вызывает SetCompilationState(ECompilationStatePrivate::InProgress, ECompilationResultPrivate::Unknown)
371 Записывает в CompilationStartTime значение FPlatformTime::Seconds()
374 Записывает в PlatformData значение MakeShared<UE::Mutable::Private::FMutableCachedPlatformData>()
378 Цикл — for (TObjectIterator<UCustomizableObjectInstance> It; It; ++It)
380   Объявляет — UCustomizableObjectInstance* Instance = *It;
381   Если (IsValid(Instance) && Instance->GetCustomizableObject() == CurrentObject)
384     Вызывает Instance->DestroyLiveUpdateInstance()
389 Объявляет — const UEnum* OptimizationLevelEnum = StaticEnum<ECustomizableObjectOptimizationLevel>();
390 Вызывает check(OptimizationLevelEnum)
392 Объявляет — const FString CurrentOptimizationLevelName = OptimizationLevelEnum->GetNameStringByIndex(CurrentOptions.OptimizationLevel);
393 Объявляет — const FString MutableCompilationStartMessage = FString::Printf(TEXT("Compiling Customizable Object %s for platform %s and optimization level \"%s\"."), *CurrentObject->GetName(), *CurrentOptions.TargetPlatform->PlatformName(), *CurrentOptimizationLevelName);
395 Если (IsRunningCommandlet())
397   Вызывает UE_LOGF(LogMutable, Display, "%ls", *MutableCompilationStartMessage)
399 Иначе
401   Объявляет — const int32 MaxOptimizationLevelValue = ConvertOptimizationLevel(ECustomizableObjectOptimizationLevel::Maximum);
402   Если (CurrentOptions.OptimizationLevel == MaxOptimizationLevelValue)
404     Вызывает UE_LOGF(LogMutable, Display, "%ls The Compilation will take more time to run due to the chosen optimization level.", *MutableCompilationStartMessage)
406   Иначе
408     Вызывает UE_LOGF(LogMutable, Display, "%ls", *MutableCompilationStartMessage)
414 Если (CurrentOptions.bForceLargeLODBias)
416   Вызывает UE_LOGF(LogMutable, Display, "Compiling Customizable Object with %d LODBias.", CurrentOptions.DebugBias)
420 Объявляет — const FText UpdateMsg = FText::FromString(FString::Printf(TEXT("Compiling Customizable Objects:\n%s"), *CurrentObject->GetName()));
421 Если (!CompileNotificationHandle.IsValid())
423   Записывает в CompileNotificationHandle значение FSlateNotificationManager::Get().StartProgressNotification(UpdateMsg, NumCompilationRequests)
425 Иначе
427   Объявляет — const int32 NumCompletedRequests = NumCompilationRequests - GetRemainingWork();
428   Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(CompileNotificationHandle, NumCompletedRequests, NumCompilationRequests, UpdateMsg)
432 Если (!TryLoadCompiledDataFromDDC(*CurrentObject))
435   Вызывает PreloadReferencerAssets()
```

<a id="sym-519192"></a>

## FCustomizableObjectCompiler::EnqueueCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 440 · function

```
void FCustomizableObjectCompiler::EnqueueCompileRequest(const TSharedRef<FCompilationRequest> & CompileRequest,bool bForceRequests)
```

AST с фрагментами · строки 440–515

```
442 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectCompiler::EnqueueCompileRequest)
444 Вызывает check(IsInGameThread())
446 Объявляет — const UCustomizableObject* CustomizableObject = CompileRequest->GetCustomizableObject();
447 Если (!CustomizableObject)
449   Объявляет — FCompileCallbackParams Params;
450   Записывает в Params.bRequestFailed значение true
452   Вызывает CompileRequest->Callback.ExecuteIfBound(Params)
453   Вызывает CompileRequest->CallbackNative.ExecuteIfBound(Params)
454   Завершает вызов без значения
458 Если (TSharedPtr<class IMutableEditorLogger> Logger = CustomizableObject->GetPrivate()->CompilationLogger)
460   Вызывает Logger->ClearLogMessageList()
464 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
465 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
467 Если (AssetRegistry.IsSearchAllAssets())
472   Если (AssetRegistry.IsGathering() && !CompileRequest->bAsync)
474     Вызывает UE_LOGF(LogMutable, Log, "Waiting for the AR scan to be completed before enqueueing the compilation of the %ls CO.", *CustomizableObject->GetName())
475     Вызывает AssetRegistry.WaitForCompletion()
478 Иначе
482   Объявляет — const bool bShouldSearchAssetsSync = (IsRunningCommandlet() && !IsRunningCookCommandlet()) ? true : !CompileRequest->bAsync;
484   Вызывает UE_LOGF(LogMutable, Display, "Performing full %s Asset Registry search as required by the CO compilation process.", "ASYNC")
487   Вызывает AssetRegistry.SearchAllAssets(bShouldSearchAssetsSync)
492 Если (!CompileRequest->bAsync)
494   Вызывает MUTABLE_CPUPROFILER_SCOPE(SyncCompile)
496   Объявляет — TSharedRef<FCustomizableObjectCompiler> SyncCompiler = MakeShared<FCustomizableObjectCompiler>();
497   Вызывает SyncCompiler->Compile(CompileRequest)
499 Иначе
501   Если (!bForceRequests && (CustomizableObject->GetPrivate()->IsLocked() || IsRequestQueued(CompileRequest)))
503     Объявляет — FCompileCallbackParams Params;
504     Записывает в Params.bRequestFailed значение true
505     Записывает в Params.bCompiled значение CompileRequest->GetCustomizableObject()->IsCompiled()
507     Вызывает CompileRequest->Callback.ExecuteIfBound(Params)
508     Вызывает CompileRequest->CallbackNative.ExecuteIfBound(Params)
509     Завершает вызов без значения
512   Операция — ++NumCompilationRequests
513   Вызывает CompileRequests.Add(CompileRequest)
```

<a id="sym-519193"></a>

## FCustomizableObjectCompiler::IsRequestQueued

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 518 · function

```
bool FCustomizableObjectCompiler::IsRequestQueued(const TSharedRef<FCompilationRequest> & InCompileRequest) const
```

AST · строки 518–525

```
520 Возвращает CurrentRequest == InCompileRequest || CompileRequests.ContainsByPredicate([&InCompileRequest](const TSharedRef<FCompilationRequest>& Other) { return InCompileRequest.Get() == Other.Get(); // Compare the content of the request not the ref })
```

<a id="sym-519194"></a>

## FCustomizableObjectCompiler::IsRequestQueued::__anon4750bf150102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 522 · function

```
FCustomizableObjectCompiler::IsRequestQueued::__anon4750bf150102(const TSharedRef<FCompilationRequest>& Other)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [&InCompileRequest]
523 Возвращает InCompileRequest.Get() == Other.Get()
```

<a id="sym-519195"></a>

## FCustomizableObjectCompiler::IsRequestQueued

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 528 · function

```
bool FCustomizableObjectCompiler::IsRequestQueued(const UCustomizableObject & Object) const
```

AST · строки 528–535

```
530 Возвращает (CurrentRequest && CurrentRequest->GetCustomizableObject() == &Object) || CompileRequests.ContainsByPredicate([ObjectPtr = &Object](const TSharedRef<FCompilationRequest>& Other) { return ObjectPtr == Other->GetCustomizableObject(); })
```

<a id="sym-519196"></a>

## FCustomizableObjectCompiler::IsRequestQueued::__anon4750bf150202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 532 · function

```
FCustomizableObjectCompiler::IsRequestQueued::__anon4750bf150202(const TSharedRef<FCompilationRequest>& Other)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [ObjectPtr = &Object]
533 Возвращает ObjectPtr == Other->GetCustomizableObject()
```

<a id="sym-519197"></a>

## FCustomizableObjectCompiler::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 538 · function

```
void FCustomizableObjectCompiler::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 538–542

```
540 Вызывает Collector.AddReferencedObjects(ArrayGCProtect)
541 Вызывает Collector.AddReferencedObject(CurrentObject)
```

<a id="sym-519198"></a>

## FCustomizableObjectCompiler::AddGameThreadCompileTask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 545 · function

```
void FCustomizableObjectCompiler::AddGameThreadCompileTask(TFunction<void ()> && Task)
```

Передаёт управление PendingGameThreadCompileTasks.Enqueue с аргументами Task. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает PendingGameThreadCompileTasks.Enqueue(Task)
```

<a id="sym-519199"></a>

## ProcessChildObjectsRecursively

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 551 · function

```
void ProcessChildObjectsRecursively(const UCustomizableObject * ParentObject,FMutableGraphGenerationContext & GenerationContext)
```

AST · строки 551–643

```
553 Объявляет — TArray<FName> ReferencedObjectNames;
555 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
556 Вызывает AssetRegistryModule.Get().GetReferencers(*ParentObject->GetOuter()->GetPathName(), ReferencedObjectNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
558 Если (ReferencedObjectNames.IsEmpty())
560   Завершает вызов без значения
563 Объявляет — TArray<FAssetData> AssetDataArray;
565 Объявляет — FARFilter Filter;
566 Записывает в Filter.PackageNames значение MoveTemp(ReferencedObjectNames)
567 Записывает в Filter.ClassPaths значение { UCustomizableObject::StaticClass()->GetClassPathName() }
568 Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
570 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetDataArray)
573 Вызывает AssetDataArray.Sort([](const FAssetData& A, const FAssetData& B) { return A.PackageName.LexicalLess(B.PackageName); })
578 Перебор — for (FAssetData AssetData : AssetDataArray)
580   Объявляет — FSoftObjectPath SoftObjectPath = AssetData.GetSoftObjectPath();
582   Объявляет — UCustomizableObject* ChildObject = Cast<UCustomizableObject>(UE::Mutable::Private::LoadObject(SoftObjectPath));
583   Если (!ChildObject || ChildObject->HasAnyFlags(RF_Transient))
585     Переходит к следующей итерации — continue;
588   Объявляет — UCustomizableObjectNodeObject* Root = GetRootNode(ChildObject);
589   Если (!Root)
591     Переходит к следующей итерации — continue;
594   Если (Root->ParentObject != ParentObject)
596     Переходит к следующей итерации — continue;
599   Если (ChildObject->VersionStruct.IsValid())
601     Если (!GenerationContext.RootVersionBridge)
603       Вызывает UE_LOGF(LogMutable, Warning, "The child Customizable Object [%ls] defines its VersionStruct Property but its root CustomizableObject doesn't define the VersionBridge property. There's no way to verify the VersionStruct has to be included in this compilation, so the child CustomizableObject will be omitted.", *ChildObject->GetName())
605       Переходит к следующей итерации — continue;
608     Объявляет — ICustomizableObjectVersionBridgeInterface* CustomizableObjectVersionBridgeInterface = Cast<ICustomizableObjectVersionBridgeInterface>(GenerationContext.RootVersionBridge);
609     Если (ensure(CustomizableObjectVersionBridgeInterface))
611       Если (!CustomizableObjectVersionBridgeInterface->IsVersionStructIncludedInCurrentRelease(ChildObject->VersionStruct))
613         Переходит к следующей итерации — continue;
618   Если (const FGroupNodeIdsTempData* GroupGuid = GenerationContext.DuplicatedGroupNodeIds.FindPair(ParentObject, FGroupNodeIdsTempData(Root->ParentObjectGroupId)))
620     Записывает в Root->ParentObjectGroupId значение GroupGuid->NewGroupNodeId
623   Вызывает GenerationContext.GroupIdToExternalNodeMap.Add(Root->ParentObjectGroupId, Root)
625   Объявляет — TArray<UCustomizableObjectNodeObjectGroup*> GroupNodes;
626   Вызывает ChildObject->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeObjectGroup>(GroupNodes)
628   Если (GroupNodes.Num() > 0)
630     Цикл — for (int32 i = 0; i < GroupNodes.Num(); ++i)
632       Объявляет — const FGuid NodeId = GenerationContext.GetNodeIdUnique(GroupNodes[i]);
633       Если (NodeId != GroupNodes[i]->NodeGuid)
635         Вызывает GenerationContext.DuplicatedGroupNodeIds.Add(ChildObject, FGroupNodeIdsTempData(GroupNodes[i]->NodeGuid, NodeId))
636         Записывает в GroupNodes[i]->NodeGuid значение NodeId
640     Вызывает ProcessChildObjectsRecursively(ChildObject, GenerationContext)
```

<a id="sym-519200"></a>

## ProcessChildObjectsRecursively::__anon4750bf150302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 574 · function

```
ProcessChildObjectsRecursively::__anon4750bf150302(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — []
575 Возвращает A.PackageName.LexicalLess(B.PackageName)
```

<a id="sym-519201"></a>

## GenerateMutableRoot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 646 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeObject> GenerateMutableRoot(const UCustomizableObject * Object,FMutableGraphGenerationContext & GenerationContext)
```

AST с фрагментами · строки 646–833

```
650 Вызывает MUTABLE_CPUPROFILER_SCOPE(GenerateMutableRoot)
652 Вызывает check(Object)
654 Если (!Object->GetPrivate()->GetSource())
656   Вызывает GenerationContext.Log(LOCTEXT("NoSource", "Object with no valid graph found. Object not build."))
658   Если (IsRunningCookCommandlet() || IsRunningCookOnTheFly())
660     Вызывает UE_LOGF(LogMutable, Warning, "Compilation failed! Missing EDITORONLY data for Customizable Object [%ls]. The object might have been loaded outside the Cooking context.", *Object->GetName())
663   Возвращает nullptr
666 Объявляет — UCustomizableObjectNodeObject* LocalRootNodeObject = GetRootNode(Object);
667 Если (!LocalRootNodeObject)
669   Вызывает GenerationContext.Log(LOCTEXT("NoRootBase","No base object node found. Object not built."))
670   Возвращает nullptr
673 Объявляет — const UCustomizableObject* RootObject = GenerationContext.CompilationContext->RootObject.Get();
675 Записывает в GenerationContext.RootVersionBridge значение RootObject->VersionBridge
677 Объявляет — UCustomizableObjectNodeObject* RootNodeObject = GetRootNode(RootObject);
678 Записывает в GenerationContext.Root значение RootNodeObject
680 Если (!RootNodeObject)
682   Вызывает GenerationContext.Log(LOCTEXT("NoActualRootBase", "No base object node found in root Customizable Object. Object not built."))
683   Возвращает nullptr
686 Если (LocalRootNodeObject->GetObjectName(&GenerationContext.MacroNodesStack).IsEmpty())
688   Вызывает GenerationContext.NoNameNodeObjectArray.AddUnique(LocalRootNodeObject)
691 Если ((Object->GetPrivate()->GetMeshCompileType() == EMutableCompileMeshType::Full) || GenerationContext.CompilationContext->Options.bIsCooking)
693   Если (LocalRootNodeObject->ParentObject!=nullptr && GenerationContext.CompilationContext->Options.bIsCooking)
696     Возвращает nullptr
700   Если (!UE::IsSavingPackage())
702     Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Begin search for children.", FPlatformTime::Seconds())
705     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
706     Вызывает ProcessChildObjectsRecursively(RootObject, GenerationContext)
707     Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] End search for children.", FPlatformTime::Seconds())
710 Иначе
713   Объявляет — TArray<UCustomizableObjectNodeObject*> ArrayNodeObject;
714   Объявляет — TArray<const UCustomizableObject*> ArrayCustomizableObject;
716   Если (!GetParentsUntilRoot(Object, ArrayNodeObject, ArrayCustomizableObject))
718     Вызывает GenerationContext.Log(LOCTEXT("SkeletalMeshCycleFound", "Error! Cycle detected in the Customizable Object hierarchy."), LocalRootNodeObject)
719     Возвращает nullptr
722   Если ((Object->GetPrivate()->GetMeshCompileType() == EMutableCompileMeshType::AddWorkingSetNoChildren) || (Object->GetPrivate()->GetMeshCompileType() == EMutableCompileMeshType::AddWorkingSetAndChildren))
725     Объявляет — const int32 MaxIndex = Object->GetPrivate()->GetWorkingSet().Num();
726     Цикл — for (int32 i = 0; i < MaxIndex; ++i)
728       Если (UCustomizableObject* WorkingSetObject = GenerationContext.LoadObject(Object->GetPrivate()->GetWorkingSet()[i]))
730         Вызывает ArrayCustomizableObject.Reset()
732         Если (!GetParentsUntilRoot(WorkingSetObject, ArrayNodeObject, ArrayCustomizableObject))
734           Вызывает GenerationContext.Log(LOCTEXT("NoReferenceMesh", "Error! Cycle detected in the Customizable Object hierarchy."), LocalRootNodeObject)
735           Возвращает nullptr
741   Если ((Object->GetPrivate()->GetMeshCompileType() == EMutableCompileMeshType::LocalAndChildren) || (Object->GetPrivate()->GetMeshCompileType() == EMutableCompileMeshType::AddWorkingSetAndChildren))
744     Объявляет — TArray<UCustomizableObjectNodeObjectGroup*> GroupNodes;
745     Вызывает Object->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeObjectGroup>(GroupNodes)
747     Если (GroupNodes.Num() > 0)
749       Вызывает ProcessChildObjectsRecursively(Object, GenerationContext)
753   Цикл — for (int32 i = 0; i < ArrayNodeObject.Num(); ++i)
755     Если (GenerationContext.GroupIdToExternalNodeMap.FindKey(ArrayNodeObject[i]) == nullptr)
757       Вызывает GenerationContext.GroupIdToExternalNodeMap.Add(ArrayNodeObject[i]->ParentObjectGroupId, ArrayNodeObject[i])
766 Вызывает GraphTraversal::VisitNodes(*RootNodeObject, [&GenerationContext](UCustomizableObjectNode& Node) { if (UCONodeComponentSkeletalMesh* NodeComponentMesh = Cast<UCONodeComponentSkeletalMesh>(&Node)) { FirstPass(*NodeComponentMesh, GenerationContext); } }, &GenerationContext.GroupIdToExternalNodeMap, &GenerationContext.MacroNodesStack)
774 Записывает в GenerationContext.CompilationContext->RealTimeMorphTargetsOverrides значение RootNodeObject->RealTimeMorphSelectionOverrides
776 Если (!GenerationContext.CompilationContext->Options.ParamNamesToSelectedOptions.IsEmpty())
778   Если (const UModelResources* ModelResources = Object->GetPrivate()->GetModelResources())
780     Записывает в GenerationContext.TableToParamNames значение ModelResources->TableToParamNames
784 Записывает в GenerationContext.bPartialCompilation значение LocalRootNodeObject->ParentObject != nullptr
787 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] GenerateMutableSource start.", FPlatformTime::Seconds())
788 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeObject> MutableRoot = GenerateMutableSource(RootNodeObject->OutputPin(), GenerationContext);
789 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] GenerateMutableSource end.", FPlatformTime::Seconds())
792 Вызывает PopulateReferenceSkeletalMeshesData(GenerationContext)
795 Объявляет — FText Message = LOCTEXT("Unnamed Node Object", "Unnamed Node Object");
796 Перебор — for (const UCustomizableObjectNode* It : GenerationContext.NoNameNodeObjectArray)
798   Вызывает GenerationContext.Log(Message, It, EMessageSeverity::Warning, true)
803 Перебор — for (const TPair<FGuid, TArray<const UObject*>>& It : GenerationContext.NodeIdsMap)
805   Если (It.Value.Num() > 1)
807     Объявляет — FText MessageWarning = LOCTEXT("NodeWithRepeatedIds", "Several nodes have repeated NodeIds, reconstruct the nodes.");
808     Вызывает GenerationContext.Log(MessageWarning, It.Value, EMessageSeverity::Warning, true)
813 Перебор — for (const TPair<FGeneratedKey, FGeneratedData>& It : GenerationContext.Generated)
815   Если (const UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(It.Value.Source))
817     Если (Node->GetAllOrphanPins().Num() > 0)
819       Вызывает GenerationContext.Log(LOCTEXT("OrphanPinsWarningCompiler", "Node contains deprecated pins"), Node, EMessageSeverity::Warning, false)
824 Если (GenerationContext.CustomizableObjectWithCycle)
826   Вызывает GenerationContext.Log(FText::Format(LOCTEXT("CycleDetected","Cycle detected in graph of CustomizableObject {0}. Object not built."), FText::FromString(GenerationContext.CustomizableObjectWithCycle->GetPathName())))
829   Возвращает nullptr
832 Возвращает MutableRoot
```

<a id="sym-519202"></a>

## GenerateMutableRoot::__anon4750bf150402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 767 · function

```
GenerateMutableRoot::__anon4750bf150402(UCustomizableObjectNode& Node)
```

Лямбда AST · строки 767–772

```
766 Захват лямбды — [&GenerationContext]
768 Если (UCONodeComponentSkeletalMesh* NodeComponentMesh = Cast<UCONodeComponentSkeletalMesh>(&Node))
770   Вызывает FirstPass(*NodeComponentMesh, GenerationContext)
```

<a id="sym-519203"></a>

## FCustomizableObjectCompiler::SaveCODerivedData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 836 · function

```
void FCustomizableObjectCompiler::SaveCODerivedData()
```

AST · строки 836–849

```
838 Если (!SaveDDTask.IsValid())
840   Завершает вызов без значения
843 Вызывает AddCompileNotification(LOCTEXT("SavingCustomizableObjectDerivedData", "Saving Data"))
846 Объявляет — static int SDDThreadCount = 0;
847 Объявляет — FString ThreadName = FString::Printf(TEXT("MutableSDD-%03d"), ++SDDThreadCount);
848 Записывает в SaveDDThread значение MakeShareable(FRunnableThread::Create(SaveDDTask.Get(), *ThreadName))
```

<a id="sym-519204"></a>

## FCustomizableObjectCompiler::GetCompilationResult

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 852 · function

```
ECompilationResultPrivate FCustomizableObjectCompiler::GetCompilationResult() const
```

AST · строки 852–866

```
854 Если (CompilationLogsContainer.GetErrorCount())
856   Возвращает ECompilationResultPrivate::Errors
858 Иначе
858   Если (CompilationLogsContainer.GetWarningCount(true))
860     Возвращает ECompilationResultPrivate::Warnings
862   Иначе
864     Возвращает ECompilationResultPrivate::Success
```

<a id="sym-519205"></a>

## FCustomizableObjectCompiler::ProcessCompileTasks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 869 · function

```
void FCustomizableObjectCompiler::ProcessCompileTasks()
```

AST · строки 869–891

```
871 Вызывает MUTABLE_CPUPROFILER_SCOPE(CompileTasks)
873 Вызывает check(IsInGameThread())
876 Объявляет — constexpr double MaxSecondsPerFrame = 0.1;
877 Объявляет — double MaxTime = FPlatformTime::Seconds() + MaxSecondsPerFrame;
879 Объявляет — TFunction<void()> Task;
880 Цикл с условием — while (PendingGameThreadCompileTasks.Dequeue(Task))
882   Вызывает Task()
885   Объявляет — double CurrentTime = FPlatformTime::Seconds();
886   Если (CurrentTime >= MaxTime)
888     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-519206"></a>

## FCustomizableObjectCompiler::SetCompilationState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 894 · function

```
void FCustomizableObjectCompiler::SetCompilationState(ECompilationStatePrivate State,ECompilationResultPrivate Result) const
```

AST · строки 894–903

```
896 Вызывает check(CurrentRequest)
897 Вызывает CurrentRequest->SetCompilationState(State, Result)
899 Если (CurrentObject)
901   Записывает в CurrentObject->GetPrivate()->CompilationResult значение Result
```

<a id="sym-519207"></a>

## FCustomizableObjectCompiler::CompileInternal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 906 · function

```
void FCustomizableObjectCompiler::CompileInternal(bool bAsync)
```

AST с фрагментами · строки 906–1091

```
908 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectCompiler::CompileInternal)
910 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] FCustomizableObjectCompiler::Compile start.", FPlatformTime::Seconds())
913 Если (!CurrentObject)
915   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
916   Завершает вызов без значения
919 Объявляет — const UCustomizableObject* RootObject = GraphTraversal::GetRootObject(CurrentObject);
920 Вызывает check(RootObject)
922 Записывает в CompilationContext значение MakeShared<FMutableCompilationContext>(RootObject, SharedThis(this), CurrentOptions)
923 Объявляет — FMutableGraphGenerationContext GenerationContext(CompilationContext);
926 Объявляет — TMap<FName, FGuid> ParticipatingObjects = ICustomizableObjectEditorModule::GetChecked().GetParticipatingObjects(CurrentObject, &CurrentOptions);
929 Вызывает CompilationLogsContainer.ClearMessageCounters()
930 Вызывает CompilationLogsContainer.ClearMessagesArray()
932 Вызывает AddCompileNotification(LOCTEXT("GraphCompilationMessage", "Compiling Graph"))
935 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeObject> MutableRoot = GenerateMutableRoot(CurrentObject, GenerationContext);
936 Если (!MutableRoot)
938   Вызывает CompilerLog(FText(LOCTEXT("FailedToGenerateRoot", "Failed to generate the mutable node graph. Object not built.")))
939   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
941 Иначе
943   Объявляет — TArray<FMutableSourceTextureData> NewCompileTimeReferencedTextures;
945   Перебор — for (const TPair<TSoftObjectPtr<UTexture2D>, FMutableGraphGenerationContext::FGeneratedReferencedTexture>& Pair : GenerationContext.CompileTimeTextureMap)
947     Вызывает check(Pair.Value.ID == NewCompileTimeReferencedTextures.Num())
949     Объявляет — FMutableSourceTextureData Tex(*UE::Mutable::Private::LoadObject(Pair.Key));
950     Вызывает NewCompileTimeReferencedTextures.Add(Tex)
954   Объявляет — TArray<FMutableSourceMeshData> NewCompileTimeReferencedMeshes;
955   Перебор — for (const TPair<FMutableSourceMeshData, FMutableGraphGenerationContext::FGeneratedReferencedMesh>& Pair : GenerationContext.CompileTimeMeshMap)
957     Вызывает check(Pair.Value.ID == NewCompileTimeReferencedMeshes.Num())
958     Вызывает NewCompileTimeReferencedMeshes.Add(Pair.Key)
963   Объявляет — TObjectPtr<UModelResources> ModelResources = NewObject<UModelResources>(GetTransientPackage(), NAME_None, RF_Public);
964   Записывает в PlatformData->ModelResources значение TStrongObjectPtr<UModelResources>(ModelResources)
966   Записывает в PlatformData->ModelStreamableBulkData значение MakeShared<FModelStreamableBulkData>()
968   Записывает в ModelResources->CodeVersion значение GetECustomizableObjectVersionEnumHash()
970   Записывает в ModelResources->ReferenceSkeletalMeshesData значение MoveTemp(GenerationContext.ReferenceSkeletalMeshesData)
972   Перебор — for (const TPair<TSoftObjectPtr<UTexture2D>, FMutableGraphGenerationContext::FGeneratedReferencedTexture>& Pair : GenerationContext.RuntimeReferencedTextureMap)
974     Вызывает check(Pair.Value.ID == ModelResources->RuntimeReferencedTextures.Num())
975     Вызывает ModelResources->RuntimeReferencedTextures.Add(Pair.Key)
978   Записывает в ModelResources->TextureParameterDefaultValues значение MoveTemp(GenerationContext.TextureParameterDefaultValues)
979   Записывает в ModelResources->SkeletalMeshParameterDefaultValues значение MoveTemp(GenerationContext.SkeletalMeshParameterDefaultValues)
980   Записывает в ModelResources->MaterialParameterDefaultValues значение MoveTemp(GenerationContext.MaterialParameterDefaultValues)
981   Записывает в ModelResources->ExternalTypeParameterDefaultValues значение MoveTemp(GenerationContext.ExternalTypeParameterDefaultValues)
983   Записывает в ModelResources->ExternalTypeParameterTypes значение MoveTemp(GenerationContext.ExternalTypeParameterTypes)
985   Записывает в ModelResources->AnimBPs значение MoveTemp(GenerationContext.AnimBPAssets)
987   Объявляет — TArray<FGeneratedImageProperties> ImageProperties;
988   Вызывает GenerationContext.ImageProperties.GenerateValueArray(ImageProperties)
991   Вызывает ImageProperties.Sort([](const FGeneratedImageProperties& PropsA, const FGeneratedImageProperties& PropsB) { return PropsA.ImagePropertiesIndex < PropsB.ImagePropertiesIndex; })
994   Вызывает ModelResources->ImageProperties.Empty(ImageProperties.Num())
996   Перебор — for (const FGeneratedImageProperties& ImageProp : ImageProperties)
998     Вызывает ModelResources->ImageProperties.Add({ ImageProp.TextureParameterName, ImageProp.Filter, ImageProp.SRGB, ImageProp.bFlipGreenChannel, ImageProp.bIsPassThrough, ImageProp.LODBias, ImageProp.MipGenSettings, ImageProp.LODGroup, ImageProp.AddressX, ImageProp.AddressY })
1009   Записывает в ModelResources->ParameterUIDataMap значение MoveTemp(GenerationContext.ParameterUIDataMap)
1010   Записывает в ModelResources->StateUIDataMap значение MoveTemp(GenerationContext.StateUIDataMap)
1011   Записывает в ModelResources->IntParameterOptionDataTable значение MoveTemp(GenerationContext.IntParameterOptionDataTable)
1013   Записывает в ModelResources->GroupNodeMap значение GenerationContext.GroupNodeMap
1017   Записывает в ModelResources->bIsTextureStreamingDisabled значение CurrentOptions.OptimizationLevel == 0
1019   Записывает в ModelResources->bIsCompiledWithOptimization значение CurrentOptions.OptimizationLevel == UE_MUTABLE_MAX_OPTIMIZATION
1021   Записывает в ModelResources->bCompiledWithHDTextureCompression значение CurrentOptions.TextureCompression == ECustomizableObjectTextureCompression::HighQuality
1023   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1025     Записывает в ModelResources->TableToParamNames значение MoveTemp(GenerationContext.TableToParamNames)
1026     Записывает в ModelResources->CustomizableObjectPathMap значение MoveTemp(GenerationContext.CustomizableObjectPathMap)
1029   Записывает в ModelResources->ComponentNamesPerObjectComponent значение MoveTemp(GenerationContext.ComponentNames)
1031   Если (ICustomizableObjectVersionBridgeInterface* VersionBridge = Cast<ICustomizableObjectVersionBridgeInterface>(GraphTraversal::GetRootObject(CurrentObject)->VersionBridge))
1033     Записывает в ModelResources->ReleaseVersion значение VersionBridge->GetCurrentVersionAsString()
1036   Записывает в ModelResources->ParticipatingObjects значение MoveTemp(ParticipatingObjects)
1038   Если (CurrentOptions.bGatherReferences)
1040     Записывает в CurrentObject->GetPrivate()->ReferencedObjects значение Cast<UModelResources>(StaticDuplicateObject(ModelResources, CurrentObject))
1041     Вызывает CurrentObject->GetPrivate()->ReferencedObjects->RuntimeReferencedTextures.Empty()
1042     Вызывает CurrentObject->Modify()
1045   Записывает в CompileTask значение MakeShareable(new FCustomizableObjectCompileRunnable(MutableRoot, SharedThis(this)))
1046   Записывает в CompileTask->Options значение CurrentOptions
1047   Записывает в CompileTask->ReferencedTextures значение NewCompileTimeReferencedTextures
1048   Записывает в CompileTask->ReferencedMeshes значение NewCompileTimeReferencedMeshes
1050   Если (!bAsync)
1052     Вызывает CompileTask->Init()
1053     Вызывает CompileTask->Run()
1054     Вызывает FinishCompilationTask()
1056     Если (SaveDDTask.IsValid())
1058       Вызывает SaveDDTask->Init()
1059       Вызывает SaveDDTask->Run()
1060       Вызывает FinishSavingDerivedDataTask()
1063     Вызывает CompleteRequest(ECompilationStatePrivate::Completed, GetCompilationResult())
1065   Иначе
1067     Вызывает AddCompileNotification(LOCTEXT("CustomizableObjectCompileInProgress", "Compiling Object"))
1071     Объявляет — static int32 ThreadCount = 0;
1072     Объявляет — FString ThreadName = FString::Printf(TEXT("MutableCompile-%03d"), ++ThreadCount);
1073     Записывает в CompileThread значение MakeShareable(FRunnableThread::Create(CompileTask.Get(), *ThreadName, 16 * 1024 * 1024, TPri_Normal))
1077 Перебор — for (UCustomizableObjectNode* Node : GenerationContext.GeneratedNodes)
1079   Вызывает Node->ResetAttachedErrorData()
1083 Если (MutableRoot)
1086   Если (FModuleManager::Get().IsModuleLoaded("CustomizableObjectPopulation"))
1088     Вызывает ICustomizableObjectPopulationModule::Get().RecompilePopulations(CurrentObject)
```

<a id="sym-519208"></a>

## FCustomizableObjectCompiler::CompileInternal::__anon4750bf150502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 992 · function

```
FCustomizableObjectCompiler::CompileInternal::__anon4750bf150502(const FGeneratedImageProperties& PropsA, const FGeneratedImageProperties& PropsB)
```

Лямбда AST · строки 992–992

```
991 Захват лямбды — []
992 Возвращает PropsA.ImagePropertiesIndex < PropsB.ImagePropertiesIndex
```

<a id="sym-519209"></a>

## FCustomizableObjectCompiler::CompleteRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1094 · function

```
void FCustomizableObjectCompiler::CompleteRequest(ECompilationStatePrivate State,ECompilationResultPrivate Result)
```

AST · строки 1094–1200

```
1096 Вызывает check(IsInGameThread())
1097 Вызывает check(CurrentRequest)
1099 Объявляет — ECompilationStatePrivate CurrentState = CurrentRequest->GetCompilationState();
1100 Вызывает SetCompilationState(State, Result)
1102 Если (CurrentState == ECompilationStatePrivate::InProgress && CurrentObject)
1105   Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::IsCreated() ? UCustomizableObjectSystem::GetInstance() : nullptr;
1106   Если (System && !System->HasAnyFlags(EObjectFlags::RF_BeginDestroyed))
1108     Вызывает System->UnlockObject(CurrentObject)
1111   Если (PlatformData->Model)
1113     Вызывает PlatformData->Model->RomManager.UnloadRoms()
1116   Если (!CurrentOptions.bIsCooking)
1118     Если (Result == ECompilationResultPrivate::Success || Result == ECompilationResultPrivate::Warnings)
1120       Вызывает CurrentObject->GetPrivate()->SetModelResources(PlatformData->ModelResources.Get(), CurrentOptions.bIsCooking)
1121       Вызывает CurrentObject->GetPrivate()->SetModelStreamableBulkData(PlatformData->ModelStreamableBulkData, CurrentOptions.bIsCooking)
1122       Вызывает CurrentObject->GetPrivate()->SetModel(PlatformData->Model, GenerateIdentifier(*CurrentObject), CurrentOptions.bIsCooking)
1124     Иначе
1126       Вызывает CurrentObject->GetPrivate()->SetModelResources(nullptr, CurrentOptions.bIsCooking)
1127       Вызывает CurrentObject->GetPrivate()->SetModelStreamableBulkData(nullptr, CurrentOptions.bIsCooking)
1128       Вызывает CurrentObject->GetPrivate()->SetModel(nullptr, {}, CurrentOptions.bIsCooking)
1131     Вызывает CurrentObject->GetPrivate()->PostCompile()
1134   Вызывает UE_LOGF(LogMutable, Display, "Finished compiling Customizable Object %ls. Compilation took %5.3f seconds to complete.", *CurrentObject->GetName(), FPlatformTime::Seconds() - CompilationStartTime)
1139 Вызывает ArrayGCProtect.Empty()
1142 Вызывает RemoveCompileNotification()
1143 Вызывает NotifyCompilationErrors()
1145 Если (CurrentObject && CurrentObject->GetPrivate()->CompilationLogger)
1147   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info, FText::FromString("=========================================================="));
1148   Вызывает CurrentObject->GetPrivate()->CompilationLogger->LogMessage(Message)
1152 Если (CompileNotificationHandle.IsValid())
1154   Объявляет — const int32 NumCompletedRequests = NumCompilationRequests - CompileRequests.Num();
1155   Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(CompileNotificationHandle, NumCompletedRequests, NumCompilationRequests)
1157   Если (NumCompletedRequests == NumCompilationRequests)
1160     Вызывает FSlateNotificationManager::Get().CancelProgressNotification(CompileNotificationHandle)
1161     Вызывает CompileNotificationHandle.Reset()
1162     Записывает в NumCompilationRequests значение 0
1167 Вызывает CompilationLogsContainer.GetMessages(CurrentRequest->Warnings, CurrentRequest->Errors)
1170 Вызывает CompilationLogsContainer.ClearMessageCounters()
1171 Вызывает CompilationLogsContainer.ClearMessagesArray()
1173 Если (GEngine)
1175   Вызывает GEngine->ForceGarbageCollection()
1178 Объявляет — FCompileCallbackParams Params;
1179 Записывает в Params.bErrors значение Result == ECompilationResultPrivate::Errors
1180 Записывает в Params.bWarnings значение Result == ECompilationResultPrivate::Warnings
1182 Если (CurrentObject)
1184   Записывает в Params.bCompiled значение CurrentObject->IsCompiled()
1185   Обновляет Params.bErrors операцией |= с !CurrentRequest->Errors.IsEmpty()
1186   Обновляет Params.bWarnings операцией |= с !CurrentRequest->Warnings.IsEmpty()
1189 Вызывает CurrentRequest->Callback.ExecuteIfBound(Params)
1190 Вызывает CurrentRequest->CallbackNative.ExecuteIfBound(Params)
1193 Записывает в CurrentObject значение nullptr
1194 Вызывает CurrentRequest.Reset()
1195 Вызывает PlatformData.Reset()
1198 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Completed compile request.", FPlatformTime::Seconds())
1199 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: -----------------------------------------------------------")
```

<a id="sym-519210"></a>

## FCustomizableObjectCompiler::TryPopCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1203 · function

```
bool FCustomizableObjectCompiler::TryPopCompileRequest()
```

AST · строки 1203–1274

```
1205 Если (CurrentRequest.IsValid() || CompileRequests.IsEmpty())
1207   Возвращает false
1210 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1211 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1212 Вызывает check(AssetRegistry.IsSearchAllAssets())
1213 Если (AssetRegistry.IsGathering())
1216   Возвращает false
1219 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = UCustomizableObjectSystem::GetInstance()->GetPrivate();
1220 Если (SystemPrivate->CurrentMutableOperation)
1222   Возвращает false
1225 Цикл — for (TArray<TSharedRef<FCompilationRequest>>::TIterator It = CompileRequests.CreateIterator(); It; ++It)
1227   Объявляет — TSharedRef<FCompilationRequest>& CompileRequest = *It;
1229   Объявляет — UCustomizableObject* Object = CompileRequest->GetCustomizableObject();
1230   Если (!Object)
1232     Объявляет — TSharedRef<FCompilationRequest> SelectedCompileRequest = CompileRequest;
1233     Вызывает It.RemoveCurrent()
1235     Объявляет — FCompileCallbackParams Params;
1236     Записывает в Params.bRequestFailed значение true
1238     Вызывает SelectedCompileRequest->Callback.ExecuteIfBound(Params)
1239     Вызывает SelectedCompileRequest->CallbackNative.ExecuteIfBound(Params)
1240     Переходит к следующей итерации — continue;
1243   Если (CompileRequest->Options.bIsCooking)
1245     Объявляет — TSharedRef<FCompilationRequest> SelectedCompileRequest = CompileRequest;
1246     Вызывает It.RemoveCurrent()
1248     Вызывает Compile(SelectedCompileRequest)
1249     Возвращает true
1252   Выбор ветви — switch (Object->GetPrivate()->Status.Get())
1254     Ветка FCustomizableObjectStatusTypes::EState::Loading
1256       Выходит из ближайшего цикла или switch — break;
1258     Ветка FCustomizableObjectStatusTypes::EState::NoModel
1259     Ветка FCustomizableObjectStatusTypes::EState::ModelLoaded
1261       Объявляет — TSharedRef<FCompilationRequest> SelectedCompileRequest = CompileRequest;
1262       Вызывает It.RemoveCurrent()
1264       Вызывает Compile(SelectedCompileRequest)
1265       Возвращает true
1268     Ветка default
1269       Вызывает unimplemented()
1273 Возвращает false
```

<a id="sym-519211"></a>

## FCustomizableObjectCompiler::TryLoadCompiledDataFromDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1277 · function

```
bool FCustomizableObjectCompiler::TryLoadCompiledDataFromDDC(UCustomizableObject & CustomizableObject)
```

AST · строки 1277–1364

```
1279 Если (!CurrentRequest.IsValid())
1281   Возвращает false
1284 Объявляет — using namespace UE::DerivedData;
1286 Объявляет — ECachePolicy DefaultPolicy = CurrentRequest->GetDerivedDataCachePolicy();
1287 Если (!CurrentOptions.bQueryCompiledDatafromDDC)
1290   Возвращает false
1293 Вызывает MUTABLE_CPUPROFILER_SCOPE(TryLoadCompiledDataFromDDC)
1295 Вызывает CurrentRequest->BuildDerivedDataCacheKey()
1297 Объявляет — FCacheKey CacheKey = CurrentRequest->GetDerivedDataCacheKey();
1298 Вызывает check(CacheKey.Hash.IsZero() == false)
1300 Объявляет — using namespace UE::DerivedData;
1302 Записывает в DDCHeapMemory значение MakeShared<FDDCHeapMemory>()
1311 Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(DefaultPolicy | ECachePolicy::SkipData);
1314 Вызывает PolicyBuilder.AddValuePolicy(UE::Mutable::Private::GetDerivedDataModelResourcesId(), DefaultPolicy)
1315 Вызывает PolicyBuilder.AddValuePolicy(UE::Mutable::Private::GetDerivedDataModelId(), DefaultPolicy)
1316 Вызывает PolicyBuilder.AddValuePolicy(UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId(), DefaultPolicy)
1317 Вызывает PolicyBuilder.AddValuePolicy(UE::Mutable::Private::GetDerivedDataBulkDataFilesId(), DefaultPolicy)
1319 Объявляет — FCacheGetRequest Request;
1320 Записывает в Request.Name значение GetPathNameSafe(CurrentObject)
1321 Записывает в Request.Key значение CacheKey
1322 Записывает в Request.Policy значение PolicyBuilder.Build()
1324 Записывает в LoadModelDataFromDDCEvent значение MakeShared<UE::Tasks::FTaskEvent>(TEXT("TryGetBaseDataFromDDC"))
1327 Объявляет — FRequestOwner RequestOwner(!CurrentRequest->bAsync ? EPriority::Blocking : EPriority::Highest);
1328 Вызывает GetCache().Get(MakeArrayView(&Request, 1), RequestOwner, [DDCHeapMemory = DDCHeapMemory, CompletionEvent = LoadModelDataFromDDCEvent](FCacheGetResponse&& Response) mutable { MUTABLE_CPUPROFILER_SCOPE(RetrieveModelDataFromDDC); if (Response.Status == EStatus::Ok) { const FCompressedBuffer& ModelCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataModelId()).GetData(); DDCHeapMemory->ModelBytesDDC = ModelCompressedBuffer.Decompress(); const FCompressedBuffer& ModelResourcesCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataModelResourcesId()).GetData(); DDCHeapMemory->ModelResourcesBytesDDC = ModelResourcesCompressedBuffer.Decompress(); const FCompressedBuffer& ModelStreamablesCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId()).GetData(); DDCHeapMemory->ModelStreamablesBytesDDC = ModelStreamablesCompressedBuffer.Decompress(); const FCompressedBuffer& BulkDataFilesCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataBulkDataFilesId()).GetData(); DDCHeapMemory->BulkDataFilesBytesDDC = BulkDataFilesCompressedBuffer.Decompress(); } CompletionEvent->Trigger(); })
1351 Если (!CurrentRequest->bAsync)
1354   Вызывает RequestOwner.Wait()
1355   Вызывает FinishLoadingModelDataFromDDC()
1356   Вызывает FinishLoadingStreamableDataFromDDC()
1358 Иначе
1360   Вызывает RequestOwner.KeepAlive()
1363 Возвращает true
```

<a id="sym-519212"></a>

## FCustomizableObjectCompiler::TryLoadCompiledDataFromDDC::__anon4750bf150602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1330 · function

```
FCustomizableObjectCompiler::TryLoadCompiledDataFromDDC::__anon4750bf150602(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1330–1349

```
1329 Захват лямбды — [DDCHeapMemory = DDCHeapMemory, CompletionEvent = LoadModelDataFromDDCEvent]
1331 Вызывает MUTABLE_CPUPROFILER_SCOPE(RetrieveModelDataFromDDC)
1333 Если (Response.Status == EStatus::Ok)
1335   Объявляет — const FCompressedBuffer& ModelCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataModelId()).GetData();
1336   Записывает в DDCHeapMemory->ModelBytesDDC значение ModelCompressedBuffer.Decompress()
1338   Объявляет — const FCompressedBuffer& ModelResourcesCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataModelResourcesId()).GetData();
1339   Записывает в DDCHeapMemory->ModelResourcesBytesDDC значение ModelResourcesCompressedBuffer.Decompress()
1341   Объявляет — const FCompressedBuffer& ModelStreamablesCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataModelStreamableBulkDataId()).GetData();
1342   Записывает в DDCHeapMemory->ModelStreamablesBytesDDC значение ModelStreamablesCompressedBuffer.Decompress()
1344   Объявляет — const FCompressedBuffer& BulkDataFilesCompressedBuffer = Response.Record.GetValue(UE::Mutable::Private::GetDerivedDataBulkDataFilesId()).GetData();
1345   Записывает в DDCHeapMemory->BulkDataFilesBytesDDC значение BulkDataFilesCompressedBuffer.Decompress()
1348 Вызывает CompletionEvent->Trigger()
```

<a id="sym-519213"></a>

## FCustomizableObjectCompiler::FinishLoadingModelDataFromDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1367 · function

```
void FCustomizableObjectCompiler::FinishLoadingModelDataFromDDC()
```

AST · строки 1367–1523

```
1369 Вызывает MUTABLE_CPUPROFILER_SCOPE(FinishLoadingModelDataFromDDC)
1371 Вызывает LoadModelDataFromDDCEvent.Reset()
1373 Объявляет — using namespace UE::DerivedData;
1375 Объявляет — bool bHasValidData = false;
1378 Если (!DDCHeapMemory->ModelBytesDDC.IsNull() && !DDCHeapMemory->ModelResourcesBytesDDC.IsNull() && !DDCHeapMemory->ModelStreamablesBytesDDC.IsNull() && !DDCHeapMemory->BulkDataFilesBytesDDC.IsNull())
1381   Вызывает MUTABLE_CPUPROFILER_SCOPE(LoadModelDataFromDDC)
1384   Объявляет — FMemoryReaderView ModelResourcesReader(DDCHeapMemory->ModelResourcesBytesDDC.GetView());
1386   Если (TObjectPtr<UModelResources> LocalModelResources = LoadModelResources_Internal(ModelResourcesReader, CurrentObject, CurrentOptions.TargetPlatform, CurrentOptions.bIsCooking))
1388     Записывает в PlatformData->ModelResources значение TStrongObjectPtr<UModelResources>(LocalModelResources)
1390     Объявляет — FMemoryReaderView ModelStreamablesReader(DDCHeapMemory->ModelStreamablesBytesDDC.GetView());
1391     Записывает в PlatformData->ModelStreamableBulkData значение LoadModelStreamableBulk_Internal(ModelStreamablesReader)
1392     Записывает в PlatformData->ModelStreamableBulkData->bIsStoredInDDC значение true
1393     Записывает в PlatformData->ModelStreamableBulkData->DDCKey значение CurrentRequest->GetDerivedDataCacheKey()
1394     Записывает в PlatformData->ModelStreamableBulkData->DDCDefaultPolicy значение ECachePolicy::Default
1396     Объявляет — FMemoryReaderView ModelReader(DDCHeapMemory->ModelBytesDDC.GetView());
1397     Записывает в PlatformData->Model значение LoadModel_Internal(ModelReader)
1399     Записывает в bHasValidData значение true
1403 Записывает в LoadStreamableDataFromDDCEvent значение MakeShared<UE::Tasks::FTaskEvent>(TEXT("LoadFromDDCCompletionEvent"))
1406 Если (bHasValidData && CurrentOptions.bIsCooking)
1409   Объявляет — FCacheGetRequest Request;
1410   Записывает в Request.Name значение GetPathNameSafe(CurrentObject)
1411   Записывает в Request.Key значение CurrentRequest->GetDerivedDataCacheKey()
1412   Записывает в Request.Policy значение ECachePolicy::Default
1414   Объявляет — FRequestOwner RequestOwner(!CurrentRequest->bAsync ? EPriority::Blocking : EPriority::Highest);
1415   Вызывает GetCache().Get(MakeArrayView(&Request, 1), RequestOwner, [DDCHeapMemory = DDCHeapMemory, PlatformData = PlatformData, CompletionEvent = LoadStreamableDataFromDDCEvent, CurrentRequest = CurrentRequest](FCacheGetResponse&& Response) mutable { MUTABLE_CPUPROFILER_SCOPE(GetStreamableDataFromDDC); if (Response.Status == EStatus::Ok) { UCustomizableObject* CustomizableObject = CurrentRequest->GetCustomizableObject(); const FCompilationOptions& Options = CurrentRequest->Options; // Value Id to file mapping to reconstruct the cached data TMap<FValueId, UE::Mutable::Private::FFile> ValueIdToFile; { MUTABLE_CPUPROFILER_SCOPE(BuildValueIdToFile); TArray<UE::Mutable::Private::FFile> BulkDataFiles; FMemoryReaderView FilesReader(DDCHeapMemory->BulkDataFilesBytesDDC.GetView()); FilesReader << BulkDataFiles; ValueIdToFile.Reserve(BulkDataFiles.Num()); uint32 FileIndex = 0; for (UE::Mutable::Private::FFile& File : BulkDataFiles) { FValueId ValueId = GetDerivedDataValueIdForResource(File.DataType, FileIndex, File.ResourceType, File.Flags); ValueIdToFile.Add(ValueId, MoveTemp(File)); ++FileIndex; } BulkDataFiles.Empty(); } // Get all values and convert them to FMutableCachedPlatformData's format TConstArrayView<FValueWithId> Values = Response.Record.GetValues(); TArray64<uint8> TempData; for (const FValueWithId& Value : Values) { check(Value.IsValid()); const UE::Mutable::Private::FFile* File = ValueIdToFile.Find(Value.GetId()); if (!File) // Skip value. It is not a streamable binary blob. { continue; } const uint64 RawSize = Value.GetRawSize(); TempData.SetNumUninitialized(RawSize, EAllowShrinking::No); // Decompress streamable binary blobs const bool bDecompressedSuccessfully = Value.GetData().TryDecompressTo(MakeMemoryView(TempData.GetData(), RawSize)); check(bDecompressedSuccessfully); // Filter and cache the data by DataType switch (File->DataType) { case UE::Mutable::Private::EStreamableDataType::Model: { for (const UE::Mutable::Private::FBlock& Block : File->Blocks) { PlatformData->ModelStreamableData.Set(Block.Id, TempData.GetData() + Block.Offset, Block.Size); } break; } default: unimplemented(); break; } } // Generate list of files and update streamable blocks ids and offsets if (Options.bIsCooking) { const uint32 NumBulkDataFilesPerBucket = MAX_uint8; UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit(GenerateDataDistributionIdentifier(*CustomizableObject), PlatformData->Model, *PlatformData->ModelStreamableBulkData.Get(), NumBulkDataFilesPerBucket, Options.bIsCooking, false, *Options.TargetPlatform, PlatformData->BulkDataFiles); } else { UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit(PlatformData->Model, *PlatformData->ModelStreamableBulkData.Get(), Options.TargetPlatform, 0 /* unused */, PlatformData->BulkDataFiles); } } else { PlatformData->Model.Reset(); PlatformData->ModelResources.Reset(); PlatformData->ModelStreamableBulkData.Reset(); } CompletionEvent->Trigger(); })
1509   Если (!CurrentRequest->bAsync)
1512     Вызывает RequestOwner.Wait()
1514   Иначе
1516     Вызывает RequestOwner.KeepAlive()
1519 Иначе
1521   Вызывает LoadStreamableDataFromDDCEvent->Trigger()
```

<a id="sym-519214"></a>

## FCustomizableObjectCompiler::FinishLoadingModelDataFromDDC::__anon4750bf150702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1417 · function

```
FCustomizableObjectCompiler::FinishLoadingModelDataFromDDC::__anon4750bf150702(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1417–1507

```
1416 Захват лямбды — [DDCHeapMemory = DDCHeapMemory, PlatformData = PlatformData, CompletionEvent = LoadStreamableDataFromDDCEvent, CurrentRequest = CurrentRequest]
1418 Вызывает MUTABLE_CPUPROFILER_SCOPE(GetStreamableDataFromDDC)
1420 Если (Response.Status == EStatus::Ok)
1422   Объявляет — UCustomizableObject* CustomizableObject = CurrentRequest->GetCustomizableObject();
1423   Объявляет — const FCompilationOptions& Options = CurrentRequest->Options;
1426   Объявляет — TMap<FValueId, UE::Mutable::Private::FFile> ValueIdToFile;
1429   Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildValueIdToFile)
1430   Объявляет — TArray<UE::Mutable::Private::FFile> BulkDataFiles;
1431   Объявляет — FMemoryReaderView FilesReader(DDCHeapMemory->BulkDataFilesBytesDDC.GetView());
1432   Операция — FilesReader << BulkDataFiles
1434   Вызывает ValueIdToFile.Reserve(BulkDataFiles.Num())
1436   Объявляет — uint32 FileIndex = 0;
1437   Перебор — for (UE::Mutable::Private::FFile& File : BulkDataFiles)
1439     Объявляет — FValueId ValueId = GetDerivedDataValueIdForResource(File.DataType, FileIndex, File.ResourceType, File.Flags);
1440     Вызывает ValueIdToFile.Add(ValueId, MoveTemp(File))
1442     Операция — ++FileIndex
1444   Вызывает BulkDataFiles.Empty()
1448   Объявляет — TConstArrayView<FValueWithId> Values = Response.Record.GetValues();
1450   Объявляет — TArray64<uint8> TempData;
1451   Перебор — for (const FValueWithId& Value : Values)
1453     Вызывает check(Value.IsValid())
1455     Объявляет — const UE::Mutable::Private::FFile* File = ValueIdToFile.Find(Value.GetId());
1456     Если (!File)
1458       Переходит к следующей итерации — continue;
1461     Объявляет — const uint64 RawSize = Value.GetRawSize();
1462     Вызывает TempData.SetNumUninitialized(RawSize, EAllowShrinking::No)
1465     Объявляет — const bool bDecompressedSuccessfully = Value.GetData().TryDecompressTo(MakeMemoryView(TempData.GetData(), RawSize));
1466     Вызывает check(bDecompressedSuccessfully)
1469     Выбор ветви — switch (File->DataType)
1471       Ветка UE::Mutable::Private::EStreamableDataType::Model
1473         Перебор — for (const UE::Mutable::Private::FBlock& Block : File->Blocks)
1475           Вызывает PlatformData->ModelStreamableData.Set(Block.Id, TempData.GetData() + Block.Offset, Block.Size)
1477         Выходит из ближайшего цикла или switch — break;
1480       Ветка default
1481         Вызывает unimplemented()
1482         Выходит из ближайшего цикла или switch — break;
1487   Если (Options.bIsCooking)
1489     Объявляет — const uint32 NumBulkDataFilesPerBucket = MAX_uint8;
1490     Вызывает UE::Mutable::Private::GenerateBulkDataFilesListWithFileLimit(GenerateDataDistributionIdentifier(*CustomizableObject), PlatformData->Model, *PlatformData->ModelStreamableBulkData.Get(), NumBulkDataFilesPerBucket, Options.bIsCooking, false, *Options.TargetPlatform, PlatformData->BulkDataFiles)
1493   Иначе
1495     Вызывает UE::Mutable::Private::GenerateBulkDataFilesListWithSizeLimit(PlatformData->Model, *PlatformData->ModelStreamableBulkData.Get(), Options.TargetPlatform, 0 /* unused */, PlatformData->BulkDataFiles)
1499 Иначе
1501   Вызывает PlatformData->Model.Reset()
1502   Вызывает PlatformData->ModelResources.Reset()
1503   Вызывает PlatformData->ModelStreamableBulkData.Reset()
1506 Вызывает CompletionEvent->Trigger()
```

<a id="sym-519215"></a>

## FCustomizableObjectCompiler::FinishLoadingStreamableDataFromDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1525 · function

```
void FCustomizableObjectCompiler::FinishLoadingStreamableDataFromDDC()
```

AST · строки 1525–1548

```
1527 Вызывает DDCHeapMemory.Reset()
1528 Вызывает LoadStreamableDataFromDDCEvent.Reset()
1530 Если (PlatformData->Model && PlatformData->ModelResources && PlatformData->ModelStreamableBulkData)
1532   Если (CurrentOptions.bIsCooking)
1534     Объявляет — UE::Mutable::Private::FMutableCachedPlatformData& CachedPlatformData = CurrentObject->GetPrivate()->CachedPlatformsData.Add(CurrentOptions.TargetPlatform->PlatformName(), {});
1535     Записывает в CachedPlatformData значение MoveTemp(*PlatformData.Get())
1538   Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Finishing Compilation task for CO [%ls].", FPlatformTime::Seconds(), *CurrentObject->GetName())
1539   Вызывает TRACE_END_REGION(UE_MUTABLE_COMPILE_REGION)
1541   Вызывает UE_LOGF(LogMutable, Display, "Compiled data loaded from DDC")
1542   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Success)
1544 Иначе
1546   Вызывает PreloadReferencerAssets()
```

<a id="sym-519216"></a>

## FCustomizableObjectCompiler::Export

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1551 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> FCustomizableObjectCompiler::Export(UCustomizableObject * Object,const FCompilationOptions & InCompilerOptions,TArray<TSoftObjectPtr<const UTexture>> & OutRuntimeReferencedTextures,TArray<FMutableSourceTextureData> & OutCompilerReferencedTextures,TArray<TSoftObjectPtr<const UStreamableRenderAsset>> & OutRuntimeReferencedMeshes,TArray<FMutableSourceMeshData> & OutCompilerReferencedMeshes)
```

AST · строки 1551–1605

```
1557 Вызывает UE_LOGF(LogMutable, Log, "Started Customizable Object Export %ls.", *Object->GetName())
1559 Объявляет — FCompilationOptions CompilerOptions = InCompilerOptions;
1560 Записывает в CompilerOptions.bRealTimeMorphTargetsEnabled значение Object->GetPrivate()->IsRealTimeMorphTargetsEnabled()
1561 Записывает в CompilerOptions.b16BitBoneWeightsEnabled значение Object->GetPrivate()->Is16BitBoneWeightsEnabled()
1562 Записывает в CompilerOptions.bSkinWeightProfilesEnabled значение Object->GetPrivate()->IsAltSkinWeightProfilesEnabled()
1563 Записывает в CompilerOptions.bPhysicsAssetMergeEnabled значение Object->GetPrivate()->IsPhysicsAssetMergeEnabled()
1564 Записывает в CompilerOptions.bAnimBpPhysicsManipulationEnabled значение Object->GetPrivate()->IsEnabledAnimBpPhysicsAssetsManipulation()
1565 Записывает в CompilerOptions.bUseLegacyLayouts значение Object->GetPrivate()->ShouldUseLegacyLayouts()
1567 Записывает в CompilationContext значение MakeShared<FMutableCompilationContext>(Object, SharedThis(this), CompilerOptions)
1568 Объявляет — FMutableGraphGenerationContext GenerationContext(CompilationContext);
1571 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeObject> MutableRoot = GenerateMutableRoot(Object, GenerationContext);
1572 Если (!MutableRoot)
1574   Вызывает CompilerLog(LOCTEXT("FailedToExport", "Failed to generate the mutable node graph. Object not built."), nullptr)
1575   Возвращает nullptr
1579 Вызывает OutRuntimeReferencedTextures.Empty()
1580 Перебор — for (const TPair<TSoftObjectPtr<UTexture2D>, FMutableGraphGenerationContext::FGeneratedReferencedTexture>& Pair : GenerationContext.RuntimeReferencedTextureMap)
1582   Вызывает check(Pair.Value.ID == OutRuntimeReferencedTextures.Num())
1583   Вызывает OutRuntimeReferencedTextures.Add(Pair.Key)
1586 Вызывает OutCompilerReferencedTextures.Empty()
1587 Перебор — for (const TPair<TSoftObjectPtr<UTexture2D>, FMutableGraphGenerationContext::FGeneratedReferencedTexture>& Pair : GenerationContext.CompileTimeTextureMap)
1589   Вызывает check(Pair.Value.ID == OutCompilerReferencedTextures.Num())
1591   Объявляет — FMutableSourceTextureData Tex(*UE::Mutable::Private::LoadObject(Pair.Key));
1592   Вызывает OutCompilerReferencedTextures.Add(Tex)
1595 Вызывает OutCompilerReferencedMeshes.Empty()
1596 Перебор — for (const TPair<FMutableSourceMeshData, FMutableGraphGenerationContext::FGeneratedReferencedMesh>& Pair : GenerationContext.CompileTimeMeshMap)
1598   Вызывает check(Pair.Value.ID == OutCompilerReferencedMeshes.Num())
1600   Объявляет — FMutableSourceMeshData Data(Pair.Key);
1601   Вызывает OutCompilerReferencedMeshes.Add(Data)
1604 Возвращает MutableRoot
```

<a id="sym-519217"></a>

## FCustomizableObjectCompiler::FinishCompilationTask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1608 · function

```
void FCustomizableObjectCompiler::FinishCompilationTask()
```

AST · строки 1608–1670

```
1610 Вызывает check(CompileTask.IsValid())
1612 Вызывает UpdateCompilerLogData()
1613 Объявляет — TSharedPtr<UE::Mutable::Private::FModel, ESPMode::ThreadSafe> Model = CompileTask->Model;
1614 Записывает в PlatformData->Model значение Model
1618 Если (Model)
1620   Объявляет — const int32 NumStreamingFiles = Model->GetProgram().GetRomCount();
1622   Объявляет — TMap<uint32, FMutableStreamableBlock>& ModelStreamables = PlatformData->ModelStreamableBulkData->ModelStreamables;
1623   Вызывает ModelStreamables.Empty(NumStreamingFiles)
1625   Объявляет — uint64 Offset = 0;
1626   Цикл — for (int32 FileIndex = 0; FileIndex < NumStreamingFiles; ++FileIndex)
1628     Объявляет — const uint32 ResourceSize = Model->GetProgram().GetRomSize(FileIndex);
1629     Объявляет — EMutableFileFlags Flags = Model->GetProgram().IsRomHighRes(FileIndex) ? EMutableFileFlags::HighRes : EMutableFileFlags::None;
1630     Вызывает ModelStreamables.Add(FileIndex, FMutableStreamableBlock{ .FileId = 0, .Flags = uint16(Flags), .Offset = Offset })
1631     Обновляет Offset операцией += с ResourceSize
1634 Иначе
1636   Вызывает CompilerLog(LOCTEXT("NoModel", "Unable to generate Model"), nullptr, EMessageSeverity::Error)
1641 Объявляет — TObjectPtr<UModelResources> ModelResources = PlatformData->ModelResources.Get();
1643 Записывает в ModelResources->PassthroughObjects значение MoveTemp(CompilationContext->PassthroughObjectFactory.GetAll())
1644 Записывает в ModelResources->DuplicateObjects значение MoveTemp(CompilationContext->PassthroughObjectFactory.GetDuplicate())
1646 Записывает в ModelResources->ExternalOperations значение MoveTemp(CompileTask->ExternalOperations)
1648 Перебор — for (TPair<UE::Mutable::Private::FOperation::ADDRESS, FInstancedStruct> ExternalOperation : ModelResources->ExternalOperations)
1650   Объявляет — const uint32 Version = ExternalOperation.Value.GetPtr<UE::Mutable::FExternalOperation>()->GetVersion();
1651   Вызывает ModelResources->ExternalOperationVersions.Add(ExternalOperation.Value.GetScriptStruct(), Version)
1654 Записывает в ModelResources->AnimBpOverridePhysiscAssetsInfo значение MoveTemp(CompilationContext->AnimBpOverridePhysicsAssetsInfo)
1656 Объявляет — TSharedPtr<FModelStreamableBulkData> ModelStreamableBulkData = PlatformData->ModelStreamableBulkData;
1660 Вызывает CompileThread.Reset()
1661 Вызывает CompileTask.Reset()
1663 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Finishing Compilation task for CO [%ls].", FPlatformTime::Seconds(), *CurrentObject->GetName())
1664 Вызывает TRACE_END_REGION(UE_MUTABLE_COMPILE_REGION)
1667 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_SAVEDD_REGION)
1669 Записывает в SaveDDTask значение MakeShareable(new FCustomizableObjectSaveDDRunnable(CurrentRequest, PlatformData))
```

<a id="sym-519218"></a>

## FCustomizableObjectCompiler::FinishSavingDerivedDataTask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1673 · function

```
void FCustomizableObjectCompiler::FinishSavingDerivedDataTask()
```

AST с фрагментами · строки 1673–1699

```
1675 Вызывает MUTABLE_CPUPROFILER_SCOPE(FinishSavingDerivedDataTask)
1677 Вызывает check(SaveDDTask.IsValid())
1679 Если (CurrentOptions.bIsCooking)
1681   Вызывает MUTABLE_CPUPROFILER_SCOPE(CachePlatformData)
1682   Объявляет — const ITargetPlatform* TargetPlatform = CurrentOptions.TargetPlatform;
1684   Объявляет — FString PlatformName = TargetPlatform ? TargetPlatform->PlatformName() : FPlatformProperties::PlatformName();
1686   Вызывает check(!CurrentObject->GetPrivate()->CachedPlatformsData.Find(PlatformName))
1688   Объявляет — UE::Mutable::Private::FMutableCachedPlatformData& Data = CurrentObject->GetPrivate()->CachedPlatformsData.Add(PlatformName);
1689   Записывает в Data значение MoveTemp(*PlatformData.Get())
1693 Вызывает SaveDDThread.Reset()
1694 Вызывает SaveDDTask.Reset()
1696 Вызывает UE_LOGF(LogMutable, Verbose, "PROFILE: [ %16.8f ] Finished Saving Derived Data task for CO [%ls].", FPlatformTime::Seconds(), *CurrentObject->GetName())
1698 Вызывает TRACE_END_REGION(UE_MUTABLE_SAVEDD_REGION)
```

<a id="sym-519219"></a>

## FCustomizableObjectCompiler::ForceFinishCompilation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1702 · function

```
void FCustomizableObjectCompiler::ForceFinishCompilation()
```

AST · строки 1702–1743

```
1704 Если (AsynchronousStreamableHandlePtr)
1706   Вызывает AsynchronousStreamableHandlePtr->CancelHandle()
1707   Записывает в AsynchronousStreamableHandlePtr значение nullptr
1710 Иначе
1710   Если (CompileTask.IsValid())
1714     Цикл с условием — while (!CompileTask->IsCompleted())
1716       Вызывает ProcessCompileTasks()
1720     Вызывает CompileThread.Reset()
1721     Вызывает CompileTask.Reset()
1723     Вызывает UE_LOGF(LogMutable, Verbose, "Force Finish Compilation task for Object.")
1724     Вызывает TRACE_END_REGION(UE_MUTABLE_COMPILE_REGION)
1727   Иначе
1727     Если (SaveDDTask.IsValid())
1729       Вызывает SaveDDThread->WaitForCompletion()
1732       Вызывает SaveDDThread.Reset()
1733       Вызывает SaveDDTask.Reset()
1735       Вызывает UE_LOGF(LogMutable, Verbose, "Forced Finish Saving Derived Data task.")
1736       Вызывает TRACE_END_REGION(UE_MUTABLE_SAVEDD_REGION)
1739 Если (CurrentRequest)
1741   Вызывает CompleteRequest(ECompilationStatePrivate::Completed, ECompilationResultPrivate::Errors)
```

<a id="sym-519220"></a>

## FCustomizableObjectCompiler::ClearCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1745 · function

```
void FCustomizableObjectCompiler::ClearCompileRequests()
```

Передаёт управление CompileRequests.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1745–1748

```
1747 Вызывает CompileRequests.Empty()
```

<a id="sym-519221"></a>

## FCustomizableObjectCompiler::AddCompileNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1751 · function

```
void FCustomizableObjectCompiler::AddCompileNotification(const FText & CompilationStep) const
```

AST · строки 1751–1763

```
1753 Объявляет — const FText Text = CurrentObject ? FText::FromString(FString::Printf(TEXT("Compiling %s"), *CurrentObject->GetName())) : LOCTEXT("CustomizableObjectCompileInProgressNotification", "Compiling Customizable Object");
1755 Вызывает FCustomizableObjectEditorLogger::CreateLog(Text) .SubText(CompilationStep) .Category(ELoggerCategory::Compilation) .Notification(!CurrentRequest->bSilentCompilation) .CustomNotification() .FixNotification() .CustomizableObject(CurrentObject) .Log()
```

<a id="sym-519222"></a>

## FCustomizableObjectCompiler::RemoveCompileNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1766 · function

```
void FCustomizableObjectCompiler::RemoveCompileNotification()
```

Передаёт управление FCustomizableObjectEditorLogger::DismissNotification с аргументами ELoggerCategory::Compilation. Сам вызов записан как отдельная инструкция.

AST · строки 1766–1769

```
1768 Вызывает FCustomizableObjectEditorLogger::DismissNotification(ELoggerCategory::Compilation)
```

<a id="sym-519223"></a>

## FCustomizableObjectCompiler::NotifyCompilationErrors

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1772 · function

```
void FCustomizableObjectCompiler::NotifyCompilationErrors() const
```

AST · строки 1772–1811

```
1774 Объявляет — const uint32 NumWarnings = CompilationLogsContainer.GetWarningCount(false);
1775 Объявляет — const uint32 NumErrors = CompilationLogsContainer.GetErrorCount();
1776 Объявляет — const uint32 NumIgnoreds = CompilationLogsContainer.GetIgnoredCount();
1777 Объявляет — const bool NoWarningsOrErrors = !(NumWarnings || NumErrors);
1779 Объявляет — const EMessageSeverity::Type Severity = [&] { if (NumErrors) { return EMessageSeverity::Error; } else if (NumWarnings) { return EMessageSeverity::Warning; } else { return EMessageSeverity::Info; } }();
1795 Объявляет — const FText Prefix = FText::FromString(CurrentObject ? CurrentObject->GetName() : "Customizable Object");
1797 Объявляет — const FText Message = NoWarningsOrErrors ? FText::Format(LOCTEXT("CompilationFinishedSuccessfully", "{0} finished compiling."), Prefix) : NumIgnoreds > 0 ? FText::Format(LOCTEXT("CompilationFinished_WithIgnoreds", "{0} finished compiling with {1} {1}|plural(one=warning,other=warnings), {2} {2}|plural(one=error,other=errors) and {3} more similar warnings."), Prefix, NumWarnings, NumErrors, NumIgnoreds) : FText::Format(LOCTEXT("CompilationFinished_WithoutIgnoreds", "{0} finished compiling with {1} {1}|plural(one=warning,other=warnings) and {2} {2}|plural(one=error,other=errors)."), Prefix, NumWarnings, NumErrors);
1804 Вызывает FCustomizableObjectEditorLogger::CreateLog(Message) .Category(ELoggerCategory::Compilation) .Severity(Severity) .Notification(!CurrentRequest->bSilentCompilation || !NoWarningsOrErrors) .CustomNotification() .CustomizableObject(CurrentObject) .Log()
```

<a id="sym-519224"></a>

## FCustomizableObjectCompiler::NotifyCompilationErrors::__anon4750bf150802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1780 · function

```
FCustomizableObjectCompiler::NotifyCompilationErrors::__anon4750bf150802
```

Лямбда AST · строки 1780–1793

```
1779 Захват лямбды — [&]
1781 Если (NumErrors)
1783   Возвращает EMessageSeverity::Error
1785 Иначе
1785   Если (NumWarnings)
1787     Возвращает EMessageSeverity::Warning
1789   Иначе
1791     Возвращает EMessageSeverity::Info
```

<a id="sym-519225"></a>

## FCustomizableObjectCompiler::CompilerLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1814 · function

```
void FCustomizableObjectCompiler::CompilerLog(const FText & Message,const TArray<const UObject * > & Context,const EMessageSeverity::Type MessageSeverity,const bool bAddBaseObjectInfo,const ELoggerSpamBin SpamBin)
```

AST · строки 1814–1826

```
1816 Если (CompilationLogsContainer.AddMessage(Message, Context, MessageSeverity, SpamBin))
1818   Вызывает FCustomizableObjectEditorLogger::CreateLog(Message) .Severity(MessageSeverity) .Context(Context) .BaseObject(bAddBaseObjectInfo) .SpamBin(SpamBin) .CustomizableObject(CurrentRequest ? CurrentRequest->GetCustomizableObject() : nullptr) .Log()
```

<a id="sym-519226"></a>

## FCustomizableObjectCompiler::CompilerLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1829 · function

```
void FCustomizableObjectCompiler::CompilerLog(const FText & Message,const UObject * Context,const EMessageSeverity::Type MessageSeverity,const bool bAddBaseObjectInfo,const ELoggerSpamBin SpamBin)
```

AST · строки 1829–1837

```
1831 Объявляет — TArray<const UObject*> ContextArray;
1832 Если (Context)
1834   Вызывает ContextArray.Add(Context)
1836 Вызывает CompilerLog(Message, ContextArray, MessageSeverity, bAddBaseObjectInfo, SpamBin)
```

<a id="sym-519227"></a>

## FCustomizableObjectCompiler::UpdateCompilerLogData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.cpp, строка 1840 · function

```
void FCustomizableObjectCompiler::UpdateCompilerLogData()
```

AST · строки 1840–1874

```
1842 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1843 Вызывает MessageLogModule.RegisterLogListing(FName("Mutable"), LOCTEXT("MutableLog", "Mutable"))
1845 Объявляет — const FText ObjectName = CurrentObject ? FText::FromString(CurrentObject->GetName()) : LOCTEXT("Unknown Object", "Unknown Object");
1847 Объявляет — const TArray<FCustomizableObjectCompileRunnable::FError>& ArrayCompileErrors = CompileTask->GetArrayErrors();
1848 Перебор — for (const FCustomizableObjectCompileRunnable::FError& CompileError : ArrayCompileErrors)
1850   Объявляет — TArray<const UObject*> ObjectArray;
1851   Вызывает ObjectArray.Reserve(CompileError.Contexts.Num())
1852   Перебор — for (const void* Context : CompileError.Contexts)
1854     Вызывает ObjectArray.Add(static_cast<const UObject*>(Context))
1857   Объявляет — const UObject* CompileErrorContext = ObjectArray.IsValidIndex(0) ? ObjectArray[0] : nullptr;
1859   Если (CompileErrorContext && CompileError.AttachedData)
1861     Если (const UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(CompileErrorContext))
1863       Объявляет — UCustomizableObjectNode::FAttachedErrorDataView ErrorDataView;
1864       Записывает в ErrorDataView.UnassignedUVs значение { CompileError.AttachedData->UnassignedUVs.GetData(), CompileError.AttachedData->UnassignedUVs.Num() }
1867       Вызывает const_cast<UCustomizableObjectNode*>(Node)->AddAttachedErrorData(ErrorDataView)
1871   Объявляет — FText FullMsg = FText::Format(LOCTEXT("MutableMessage", "{0} : {1}"), ObjectName, CompileError.Message);
1872   Вызывает CompilerLog(FullMsg, ObjectArray, CompileError.Severity, true, CompileError.SpamBin)
```

<a id="sym-519228"></a>

## GenerateMutableRoot

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 36 · prototype

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeObject> GenerateMutableRoot(const UCustomizableObject * Object,FMutableGraphGenerationContext & GenerationContext)
```

[Разбор связанной реализации](symbols-0520.md#sym-519201)

<a id="sym-519229"></a>

## FCustomizableObjectCompiler::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 43 · prototype

```
void FCustomizableObjectCompiler::Tick(bool bBlocking)
```

[Разбор связанной реализации](symbols-0520.md#sym-519186)

Комментарий исходника

```
Check for pending compilation process. Returns true if an object has been updated.
```

<a id="sym-519230"></a>

## FCustomizableObjectCompiler::GetRemainingWork

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 45 · prototype

```
int32 FCustomizableObjectCompiler::GetRemainingWork() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519187)

<a id="sym-519231"></a>

## FCustomizableObjectCompiler::GetNumCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 47 · prototype

```
int32 FCustomizableObjectCompiler::GetNumCompileRequests() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519188)

<a id="sym-519232"></a>

## FCustomizableObjectCompiler::Export

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 50 · prototype

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> FCustomizableObjectCompiler::Export(UCustomizableObject * Object,const FCompilationOptions & Options,TArray<TSoftObjectPtr<const UTexture>> & OutRuntimeReferencedTextures,TArray<FMutableSourceTextureData> & OutCompilerReferencedTextures,TArray<TSoftObjectPtr<const UStreamableRenderAsset>> & OutRuntimeReferencedMeshes,TArray<FMutableSourceMeshData> & OutCompilerReferencedMeshes)
```

[Разбор связанной реализации](symbols-0520.md#sym-519216)

Комментарий исходника

```
Generate the Mutable Graph from the Unreal Graph.
```

<a id="sym-519233"></a>

## FCustomizableObjectCompiler::CompilerLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 56 · prototype

```
void FCustomizableObjectCompiler::CompilerLog(const FText & Message,const TArray<const UObject * > & UObject,const EMessageSeverity::Type MessageSeverity=EMessageSeverity::Warning,const bool bAddBaseObjectInfo=true,const ELoggerSpamBin SpamBin=ELoggerSpamBin::ShowAll)
```

[Разбор связанной реализации](symbols-0520.md#sym-519225)

<a id="sym-519234"></a>

## FCustomizableObjectCompiler::CompilerLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 57 · prototype

```
void FCustomizableObjectCompiler::CompilerLog(const FText & Message,const UObject * Context=nullptr,const EMessageSeverity::Type MessageSeverity=EMessageSeverity::Warning,const bool bAddBaseObjectInfo=true,const ELoggerSpamBin SpamBin=ELoggerSpamBin::ShowAll)
```

[Разбор связанной реализации](symbols-0520.md#sym-519226)

<a id="sym-519235"></a>

## FCustomizableObjectCompiler::NotifyCompilationErrors

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 58 · prototype

```
void FCustomizableObjectCompiler::NotifyCompilationErrors() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519223)

<a id="sym-519236"></a>

## FCustomizableObjectCompiler::FinishLoadingModelDataFromDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 60 · prototype

```
void FCustomizableObjectCompiler::FinishLoadingModelDataFromDDC()
```

[Разбор связанной реализации](symbols-0520.md#sym-519213)

<a id="sym-519237"></a>

## FCustomizableObjectCompiler::FinishLoadingStreamableDataFromDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 61 · prototype

```
void FCustomizableObjectCompiler::FinishLoadingStreamableDataFromDDC()
```

[Разбор связанной реализации](symbols-0520.md#sym-519215)

<a id="sym-519238"></a>

## FCustomizableObjectCompiler::FinishCompilationTask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 63 · prototype

```
void FCustomizableObjectCompiler::FinishCompilationTask()
```

[Разбор связанной реализации](symbols-0520.md#sym-519217)

<a id="sym-519239"></a>

## FCustomizableObjectCompiler::FinishSavingDerivedDataTask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 64 · prototype

```
void FCustomizableObjectCompiler::FinishSavingDerivedDataTask()
```

[Разбор связанной реализации](symbols-0520.md#sym-519218)

<a id="sym-519240"></a>

## FCustomizableObjectCompiler::ForceFinishCompilation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 66 · prototype

```
void FCustomizableObjectCompiler::ForceFinishCompilation()
```

[Разбор связанной реализации](symbols-0520.md#sym-519219)

<a id="sym-519241"></a>

## FCustomizableObjectCompiler::ClearCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 67 · prototype

```
void FCustomizableObjectCompiler::ClearCompileRequests()
```

[Разбор связанной реализации](symbols-0520.md#sym-519220)

<a id="sym-519242"></a>

## FCustomizableObjectCompiler::AddCompileNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 69 · prototype

```
void FCustomizableObjectCompiler::AddCompileNotification(const FText & CompilationStep) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519221)

<a id="sym-519243"></a>

## FCustomizableObjectCompiler::RemoveCompileNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 70 · prototype

```
void FCustomizableObjectCompiler::RemoveCompileNotification()
```

[Разбор связанной реализации](symbols-0520.md#sym-519222)

<a id="sym-519244"></a>

## FCustomizableObjectCompiler::EnqueueCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 74 · prototype

```
void FCustomizableObjectCompiler::EnqueueCompileRequest(const TSharedRef<FCompilationRequest> & CompileRequest,bool bForceRequests)
```

[Разбор связанной реализации](symbols-0520.md#sym-519192)

Комментарий исходника

```
Enqueue a new compile request.
@param bForceRequests enqueue even if the request is already in the queue. See FCompilationRequest::operator==(...).
```

<a id="sym-519245"></a>

## FCustomizableObjectCompiler::IsRequestQueued

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 77 · prototype

```
bool FCustomizableObjectCompiler::IsRequestQueued(const TSharedRef<FCompilationRequest> & InCompileRequest) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519193)

Комментарий исходника

```
Queued or in progress.
```

<a id="sym-519246"></a>

## FCustomizableObjectCompiler::IsRequestQueued

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 80 · prototype

```
bool FCustomizableObjectCompiler::IsRequestQueued(const UCustomizableObject & Object) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519195)

Комментарий исходника

```
Queued or in progress.
```

<a id="sym-519247"></a>

## FCustomizableObjectCompiler::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 83 · prototype

```
void FCustomizableObjectCompiler::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0520.md#sym-519197)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-519248"></a>

## FCustomizableObjectCompiler::GetReferencerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 84 · function

```
FString FCustomizableObjectCompiler::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCustomizableObjectCompiler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает TEXT("FCustomizableObjectCompiler")
```

<a id="sym-519249"></a>

## FCustomizableObjectCompiler::AddGameThreadCompileTask

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 89 · prototype

```
void FCustomizableObjectCompiler::AddGameThreadCompileTask(TFunction<void ()> && Task)
```

[Разбор связанной реализации](symbols-0520.md#sym-519198)

<a id="sym-519250"></a>

## FCustomizableObjectCompiler::SetCompilationState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 99 · prototype

```
void FCustomizableObjectCompiler::SetCompilationState(ECompilationStatePrivate State,ECompilationResultPrivate Result) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519206)

<a id="sym-519251"></a>

## FCustomizableObjectCompiler::Compile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 104 · prototype

```
void FCustomizableObjectCompiler::Compile(const TSharedRef<FCompilationRequest> & InCompileRequest)
```

[Разбор связанной реализации](symbols-0520.md#sym-519191)

Комментарий исходника

```
Load required assets and compile.

Loads assets which reference Object's package asynchronously before calling ProcessChildObjectsRecursively.
```

<a id="sym-519252"></a>

## FCustomizableObjectCompiler::CompileInternal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 106 · prototype

```
void FCustomizableObjectCompiler::CompileInternal(bool bAsync=false)
```

[Разбор связанной реализации](symbols-0520.md#sym-519207)

<a id="sym-519253"></a>

## FCustomizableObjectCompiler::CompleteRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 108 · prototype

```
void FCustomizableObjectCompiler::CompleteRequest(ECompilationStatePrivate State,ECompilationResultPrivate Result)
```

[Разбор связанной реализации](symbols-0520.md#sym-519209)

<a id="sym-519254"></a>

## FCustomizableObjectCompiler::TryPopCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 109 · prototype

```
bool FCustomizableObjectCompiler::TryPopCompileRequest()
```

[Разбор связанной реализации](symbols-0520.md#sym-519210)

<a id="sym-519255"></a>

## FCustomizableObjectCompiler::TryLoadCompiledDataFromDDC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 112 · prototype

```
bool FCustomizableObjectCompiler::TryLoadCompiledDataFromDDC(UCustomizableObject & CustomizableObject)
```

[Разбор связанной реализации](symbols-0520.md#sym-519211)

Комментарий исходника

```
Attempts to load the compiled data from DDC.
```

<a id="sym-519256"></a>

## FCustomizableObjectCompiler::PreloadReferencerAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 114 · prototype

```
void FCustomizableObjectCompiler::PreloadReferencerAssets()
```

[Разбор связанной реализации](symbols-0520.md#sym-519189)

<a id="sym-519257"></a>

## FCustomizableObjectCompiler::PreloadingReferencerAssetsCallback

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 115 · prototype

```
void FCustomizableObjectCompiler::PreloadingReferencerAssetsCallback(bool bAsync)
```

[Разбор связанной реализации](symbols-0520.md#sym-519190)

<a id="sym-519258"></a>

## FCustomizableObjectCompiler::UpdateCompilerLogData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 119 · prototype

```
void FCustomizableObjectCompiler::UpdateCompilerLogData()
```

[Разбор связанной реализации](symbols-0520.md#sym-519227)

Комментарий исходника

```
Will output to Mutable Log the warning and error messages generated during the CO compilation
and update the values of NumWarnings and NumErrors
```

<a id="sym-519259"></a>

## FCustomizableObjectCompiler::SaveCODerivedData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 125 · prototype

```
void FCustomizableObjectCompiler::SaveCODerivedData()
```

[Разбор связанной реализации](symbols-0520.md#sym-519203)

Комментарий исходника

```
Launches the save derived data task in another thread after compiling a CO in the
editor
@param bShowNotification [in] whether to show the saving DD notification or not
@return nothing
```

<a id="sym-519260"></a>

## FCustomizableObjectCompiler::GetCompilationResult

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 127 · prototype

```
ECompilationResultPrivate FCustomizableObjectCompiler::GetCompilationResult() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519204)

<a id="sym-519261"></a>

## FCustomizableObjectCompiler::ProcessCompileTasks

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCompiler.h, строка 129 · prototype

```
void FCustomizableObjectCompiler::ProcessCompileTasks()
```

[Разбор связанной реализации](symbols-0520.md#sym-519205)

<a id="sym-519262"></a>

## FCustomizableObjectConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectConnectionDrawingPolicy.cpp, строка 8 · function

```
void FCustomizableObjectConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 8–18

```
10 Вызывает FConnectionDrawingPolicy::DetermineWiringStyle(OutputPin, InputPin, Params)
12 Записывает в Params.WireColor значение UEdGraphSchema_CustomizableObject::GetPinTypeColor(OutputPin->PinType.PinCategory)
14 Если (HoveredPins.Num() > 0)
16   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin,Params.WireThickness, Params.WireColor)
```

<a id="sym-519263"></a>

## FCustomizableObjectConnectionDrawingPolicy::FCustomizableObjectConnectionDrawingPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectConnectionDrawingPolicy.h, строка 11 · function

```
FCustomizableObjectConnectionDrawingPolicy::FCustomizableObjectConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 11–12

```
12 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements)
12 Пустое тело функции.
```

<a id="sym-519264"></a>

## FCustomizableObjectConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectConnectionDrawingPolicy.h, строка 15 · prototype

```
void FCustomizableObjectConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0520.md#sym-519262)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-519265"></a>

## REGISTER_COOKPACKAGE_SPLITTER

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 13 · prototype

```
REGISTER_COOKPACKAGE_SPLITTER(FCustomizableObjectCookPackageSplitter,UCustomizableObject)
```

[Одноимённые определения макроса](macros.md#macro-1718)

<a id="sym-519266"></a>

## FindModelResources

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 16 · function

```
UModelResources * FindModelResources(UCustomizableObject & Object)
```

AST · строки 16–29

```
19 Объявляет — const TMap<FString, UE::Mutable::Private::FMutableCachedPlatformData>& CachePlatforms = Object.GetPrivate()->CachedPlatformsData;
20 Перебор — for (const TPair<FString, UE::Mutable::Private::FMutableCachedPlatformData>& PlatformData : CachePlatforms)
22   Если (PlatformData.Value.ModelResources)
24     Возвращает PlatformData.Value.ModelResources.Get()
28 Возвращает nullptr
```

<a id="sym-519267"></a>

## FindModelResources

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 32 · function

```
const UModelResources * FindModelResources(const UCustomizableObject & Object)
```

AST · строки 32–35

```
34 Возвращает FindModelResources(*const_cast<UCustomizableObject*>(&Object))
```

<a id="sym-519268"></a>

## FCustomizableObjectCookPackageSplitter::ShouldSplit

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 38 · function

```
bool FCustomizableObjectCookPackageSplitter::ShouldSplit(UObject * SplitData)
```

AST · строки 38–54

```
40 Объявляет — UCustomizableObject* Object = CastChecked<UCustomizableObject>(SplitData);
42 Если (Object->IsChildObject())
44   Возвращает false
47 Объявляет — const UModelResources* ModelResources = FindModelResources(*Object);
48 Если (!ModelResources)
50   Возвращает false
53 Возвращает !ModelResources->DuplicateObjects.IsEmpty()
```

<a id="sym-519269"></a>

## FCustomizableObjectCookPackageSplitter::GetSplitterDebugName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 57 · function

```
FString FCustomizableObjectCookPackageSplitter::GetSplitterDebugName()
```

Возвращает результат TEXT с аргументами "FCustomizableObjectCookPackageSplitter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает TEXT("FCustomizableObjectCookPackageSplitter")
```

<a id="sym-519270"></a>

## FCustomizableObjectCookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 63 · function

```
bool FCustomizableObjectCookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-519271"></a>

## GenerateRelativePath

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 69 · function

```
FString GenerateRelativePath(const UCustomizableObject & Object,UE::Mutable::Private::PASSTHROUGH_ID Id)
```

AST · строки 69–72

```
71 Возвращает FString::Printf(TEXT("%s-%u"), *Object.GetName(), static_cast<uint32>(Id))
```

<a id="sym-519272"></a>

## FCustomizableObjectCookPackageSplitter::Initialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 75 · function

```
void FCustomizableObjectCookPackageSplitter::Initialize(UPackage *,UObject * OwnerObject)
```

AST · строки 75–86

```
77 Объявляет — const UCustomizableObject* Object = CastChecked<UCustomizableObject>(OwnerObject);
83 Объявляет — const UModelResources* ModelResources = FindModelResources(*Object);
84 Вызывает check(ModelResources)
85 Записывает в StrongObject значение TStrongObjectPtr(Object)
```

<a id="sym-519273"></a>

## FCustomizableObjectCookPackageSplitter::ReportGenerationManifest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 88 · function

```
ICookPackageSplitter::FGenerationManifest FCustomizableObjectCookPackageSplitter::ReportGenerationManifest(const UPackage * OwnerPackage,const UObject * OwnerObject)
```

AST · строки 88–124

```
91 Объявляет — const UCustomizableObject* Object = CastChecked<UCustomizableObject>(OwnerObject);
93 Объявляет — const UModelResources* ModelResources = FindModelResources(*Object);
94 Вызывает check(ModelResources)
96 Объявляет — FGenerationManifest Result;
99 Перебор — for (const UE::Mutable::Private::PASSTHROUGH_ID Id : ModelResources->DuplicateObjects)
101   Объявляет — FGeneratedPackage& GeneratedPackage = Result.GeneratedPackages.AddDefaulted_GetRef();
104   Записывает в GeneratedPackage.RelativePath значение GenerateRelativePath(*Object, Id)
105   Вызывает GeneratedPackage.SetCreateAsMap(false)
113   Вызывает GeneratedPackage.GenerationHash.Reset()
115   Объявляет — FIoHash OwnerSavedHash = OwnerPackage->GetSavedHash();
116   Операция — static_assert(sizeof(GeneratedPackage.GenerationHash.GetBytes()) >= sizeof(OwnerSavedHash.GetBytes()));
117   Операция — static_assert(sizeof(GeneratedPackage.GenerationHash.GetBytes()) > 8);
118   Операция — static_assert(sizeof(OwnerSavedHash.GetBytes()) > 8);
119   Вызывает FMemory::Memcpy(GeneratedPackage.GenerationHash.GetBytes(), OwnerSavedHash.GetBytes(), sizeof(OwnerSavedHash.GetBytes()))
123 Возвращает Result
```

<a id="sym-519274"></a>

## FCustomizableObjectCookPackageSplitter::PopulateGeneratorPackage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 127 · function

```
bool FCustomizableObjectCookPackageSplitter::PopulateGeneratorPackage(FPopulateContext & PopulateContext)
```

AST · строки 127–169

```
129 Объявляет — UCustomizableObject* Object = CastChecked<UCustomizableObject>(PopulateContext.GetOwnerObject());
130 Объявляет — UModelResources* ModelResources = FindModelResources(*Object);
131 Вызывает check(ModelResources)
133 Перебор — for (const UE::Mutable::Private::PASSTHROUGH_ID Id : ModelResources->DuplicateObjects)
135   Объявляет — TSoftObjectPtr<UObject>& SoftPassthroughObject = ModelResources->PassthroughObjects[Id];
137   Объявляет — UObject* PassthroughObject = UE::Mutable::Private::LoadObject(SoftPassthroughObject);
138   Если (PassthroughObject)
140     Объявляет — const FGeneratedPackageForPopulate* GeneratedPackage = PopulateContext.GetGeneratedPackages().FindByPredicate( [&](const FGeneratedPackageForPopulate& Element) { return Element.RelativePath == GenerateRelativePath(*Object, Id); });
146     Вызывает check(GeneratedPackage)
148     Объявляет — UObject* DuplicatedObject = DuplicateObject(PassthroughObject, GeneratedPackage->Package, *PassthroughObject->GetName());
149     Вызывает DuplicatedObject->SetFlags(RF_Public)
150     Вызывает PopulateContext.ReportObjectToMove(DuplicatedObject)
152     Записывает в SoftPassthroughObject значение DuplicatedObject
154     Если (UClothingAssetCommon* ClothingAsset = Cast<UClothingAssetCommon>(DuplicatedObject))
156       Цикл — for (TMap<FName, TObjectPtr<UClothConfigBase>>::TIterator ConfigIt = ClothingAsset->ClothConfigs.CreateIterator(); ConfigIt; ++ConfigIt)
158         Объявляет — TObjectPtr<UClothConfigBase>& ClothConfig = ConfigIt->Value;
160         Объявляет — UClothConfigBase* DuplicatedClothConfig = DuplicateObject<UClothConfigBase>(ClothConfig, DuplicatedObject);
162         Записывает в ClothConfig значение DuplicatedClothConfig
168 Возвращает true
```

<a id="sym-519275"></a>

## FCustomizableObjectCookPackageSplitter::PopulateGeneratorPackage::__anon8c7757290102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 142 · function

```
FCustomizableObjectCookPackageSplitter::PopulateGeneratorPackage::__anon8c7757290102(const FGeneratedPackageForPopulate& Element)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&]
143 Возвращает Element.RelativePath == GenerateRelativePath(*Object, Id)
```

<a id="sym-519276"></a>

## FCustomizableObjectCookPackageSplitter::DoesGeneratedRequireGenerator

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 172 · function

```
ICookPackageSplitter::EGeneratedRequiresGenerator FCustomizableObjectCookPackageSplitter::DoesGeneratedRequireGenerator()
```

AST · строки 172–175

```
174 Возвращает EGeneratedRequiresGenerator::Save
```

<a id="sym-519277"></a>

## FCustomizableObjectCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 178 · function

```
bool FCustomizableObjectCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–181

```
180 Возвращает true
```

<a id="sym-519278"></a>

## FCustomizableObjectCookPackageSplitter::RequiresEmptyPackageBeforePopulate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.cpp, строка 183 · function

```
bool FCustomizableObjectCookPackageSplitter::RequiresEmptyPackageBeforePopulate(const UPackage * Package)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–186

```
185 Возвращает false
```

<a id="sym-519279"></a>

## FCustomizableObjectCookPackageSplitter::ShouldSplit

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 13 · prototype

```
bool FCustomizableObjectCookPackageSplitter::ShouldSplit(UObject * SplitData)
```

[Разбор связанной реализации](symbols-0520.md#sym-519268)

Комментарий исходника

```
REGISTER_COOKPACKAGE_SPLITTER interface
```

<a id="sym-519280"></a>

## FCustomizableObjectCookPackageSplitter::GetSplitterDebugName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 14 · prototype

```
FString FCustomizableObjectCookPackageSplitter::GetSplitterDebugName()
```

[Разбор связанной реализации](symbols-0520.md#sym-519269)

<a id="sym-519281"></a>

## FCustomizableObjectCookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 15 · prototype

```
bool FCustomizableObjectCookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit()
```

[Разбор связанной реализации](symbols-0520.md#sym-519270)

<a id="sym-519282"></a>

## FCustomizableObjectCookPackageSplitter::Initialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 18 · prototype

```
void FCustomizableObjectCookPackageSplitter::Initialize(UPackage * OwnerPackage,UObject * OwnerObject)
```

[Разбор связанной реализации](symbols-0520.md#sym-519272)

Комментарий исходника

```
ICookPackageSplitter interface
```

<a id="sym-519283"></a>

## FCustomizableObjectCookPackageSplitter::ReportGenerationManifest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 19 · prototype

```
FGenerationManifest FCustomizableObjectCookPackageSplitter::ReportGenerationManifest(const UPackage * OwnerPackage,const UObject * OwnerObject)
```

[Разбор связанной реализации](symbols-0520.md#sym-519273)

<a id="sym-519284"></a>

## FCustomizableObjectCookPackageSplitter::PopulateGeneratorPackage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 20 · prototype

```
bool FCustomizableObjectCookPackageSplitter::PopulateGeneratorPackage(FPopulateContext & PopulateContext)
```

[Разбор связанной реализации](symbols-0520.md#sym-519274)

<a id="sym-519285"></a>

## FCustomizableObjectCookPackageSplitter::DoesGeneratedRequireGenerator

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 21 · prototype

```
EGeneratedRequiresGenerator FCustomizableObjectCookPackageSplitter::DoesGeneratedRequireGenerator()
```

[Разбор связанной реализации](symbols-0520.md#sym-519276)

<a id="sym-519286"></a>

## FCustomizableObjectCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 22 · prototype

```
bool FCustomizableObjectCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect()
```

[Разбор связанной реализации](symbols-0520.md#sym-519277)

<a id="sym-519287"></a>

## FCustomizableObjectCookPackageSplitter::RequiresEmptyPackageBeforePopulate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCookPackageSplitter.h, строка 23 · prototype

```
bool FCustomizableObjectCookPackageSplitter::RequiresEmptyPackageBeforePopulate(const UPackage * Package)
```

[Разбор связанной реализации](symbols-0520.md#sym-519278)

<a id="sym-519288"></a>

## SCustomizableObjectCustomSettings::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 40 · function

```
void SCustomizableObjectCustomSettings::Construct(const FArguments & InArgs)
```

AST · строки 40–444

```
42 Записывает в WeakEditor значение InArgs._PreviewSettings->GetEditor()
44 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
46 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewpot = Editor->GetViewport();
47 Записывает в WeakViewport значение Editor->GetViewport()
49 Объявляет — TSharedPtr<FString> SelectedLight;
50 Перебор — for (ULightComponent* Light : Viewpot->GetViewportClient()->GetLightComponents())
52   Объявляет — TSharedPtr<FString> LightName = MakeShareable(new FString(Light->GetName()));
53   Вызывает LightNames.Add(LightName)
55   Если (Light == Editor->GetCustomSettings()->GetSelectedLight())
57     Записывает в SelectedLight значение LightName
61 Объявляет — TSharedPtr<STextBlock> LightAssetText;
64 Операция — AddSlot() .AutoHeight() .Padding(FMargin(0.f, 4.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(STextBlock) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 10, "Bold")) .Text(FText::FromString("Lighting")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.2) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Name: ")) ] + SHorizontalBox::Slot() .FillWidth(0.5) [ SAssignNew(LightsAssetNameInputText, SEditableTextBox) ] + SHorizontalBox::Slot() .FillWidth(.15) [ SNew(SButton) .Text(FText::FromString("Save")) .HAlign(EHorizontalAlignment::HAlign_Center) .OnClicked(this, &SCustomizableObjectCustomSettings::OnSaveViewportLightsAsset) ] + SHorizontalBox::Slot() .FillWidth(.15) [ SNew(SButton) .Text(FText::FromString("New")) .HAlign(EHorizontalAlignment::HAlign_Center) .OnClicked(this, &SCustomizableObjectCustomSettings::OnNewViewportLightsAsset) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.3f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Viewport Lights")) ] + SHorizontalBox::Slot() .FillWidth(0.7f) .Padding(0.f, 0.3f, 0.6f, 0.3f) [ SAssignNew(LightComboButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(UE_MUTABLE_GET_COLOR("PropertyEditor.AssetName.ColorAndOpacity")) .OnGetMenuContent(this, &SCustomizableObjectCustomSettings::GetLightComboButtonContent) .ContentPadding(2.0f) .ButtonContent() [ SAssignNew(LightAssetText, STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.f, 4.f) .FillWidth(0.2f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Create:")) ] + SHorizontalBox::Slot() .Padding(1.f, 4.f) .FillWidth(0.4f) [ SNew(SButton) .Text(FText::FromString("Point Light")) .HAlign(EHorizontalAlignment::HAlign_Center) .OnClicked(this, &SCustomizableObjectCustomSettings::OnPointLightAdded) ] + SHorizontalBox::Slot() .Padding(1.f, 4.f) .FillWidth(0.4f) [ SNew(SButton) .Text(FText::FromString("Spot Light")) .HAlign(EHorizontalAlignment::HAlign_Center) .OnClicked(this, &SCustomizableObjectCustomSettings::OnSpotLightAdded) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f) [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("ToolPanel.GroupBorder")) .Padding(6.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SAssignNew(LightsListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&LightNames) .OnGenerateRow(this, &SCustomizableObjectCustomSettings::OnGenerateWidgetForList) .OnSelectionChanged(this, &SCustomizableObjectCustomSettings::OnListSelectionChanged) .SelectionMode(ESelectionMode::Single) ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SButton) .Text(FText::FromString("Unselect")) .OnClicked(this, &SCustomizableObjectCustomSettings::OnLightUnselected) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(FText::FromString("Remove Selected")) .OnClicked(this, &SCustomizableObjectCustomSettings::OnLightRemoved) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 2.f)) [ SNew(SExpandableArea) .AreaTitle(FText::FromString("Light Properties")) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Brightness")) ] + SHorizontalBox::Slot() .FillWidth(.35f) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value(this, &SCustomizableObjectCustomSettings::GetIntensityValue) .MinValue(0.f) .OnValueCommitted(this, &SCustomizableObjectCustomSettings::OnIntensityValueCommited) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Color")) ] + SHorizontalBox::Slot() .FillWidth(.35) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SColorBlock) //.IgnoreAlpha(true) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Color(this, &SCustomizableObjectCustomSettings::GetLightColorValue) .OnMouseButtonDown(this, &SCustomizableObjectCustomSettings::OnLightColorBlockMouseButtonDown) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Attenuation Radius")) ] + SHorizontalBox::Slot() .FillWidth(.35f) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value(this, &SCustomizableObjectCustomSettings::GetAttenuationRadius) .MinValue(0.f) .OnValueCommitted(this, &SCustomizableObjectCustomSettings::OnAttenuationRadiusValueCommited) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f) [ SAssignNew(PointLightProperties, SExpandableArea) .AreaTitle(FText::FromString("Point Light Properties")) .Visibility(EVisibility::HitTestInvisible) .InitiallyCollapsed(true) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Source Radius")) ] + SHorizontalBox::Slot() .FillWidth(.35f) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value(this, &SCustomizableObjectCustomSettings::GetLightSourceRadius) .MinValue(0.f) .OnValueCommitted(this, &SCustomizableObjectCustomSettings::OnLightSourceRadiusValueCommited) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Source Length")) ] + SHorizontalBox::Slot() .FillWidth(.35f) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value(this, &SCustomizableObjectCustomSettings::GetLightSourceLength) .MinValue(0.f) .OnValueCommitted(this, &SCustomizableObjectCustomSettings::OnLightSourceLengthValueCommited) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f) [ SAssignNew(SpotLightProperties, SExpandableArea) .AreaTitle(FText::FromString("Spot Light Properties")) .Visibility(EVisibility::HitTestInvisible) .InitiallyCollapsed(true) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Inner Cone Angle")) ] + SHorizontalBox::Slot() .FillWidth(.35f) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value(this, &SCustomizableObjectCustomSettings::GetLightInnerConeAngle) .MinValue(0.f) .OnValueCommitted(this, &SCustomizableObjectCustomSettings::OnLightInnerConeAngleValueCommited) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.65f) .Padding(6.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Outer Cone Angle")) ] + SHorizontalBox::Slot() .FillWidth(.35f) .Padding(0.0f, 2.0f, 6.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value(this, &SCustomizableObjectCustomSettings::GetLightOuterConeAngle) .MinValue(0.f) .OnValueCommitted(this, &SCustomizableObjectCustomSettings::OnLightOuterConeAngleValueCommited) ] ] ] ] ]
428 Если (const UCustomizableObjectEditorViewportLights* LightPreset = Editor->GetCustomSettings()->GetLightsPreset())
430   Объявляет — const FText Name = FText::FromString(LightPreset->GetName());
431   Вызывает LightAssetText->SetText(Name)
432   Вызывает LightsAssetNameInputText->SetText(Name)
434 Иначе
436   Вызывает LightAssetText->SetText(FText::FromString("No Asset Selected"))
437   Вызывает LightsAssetNameInputText->SetText(FText::FromString("Default Viewport Lights"))
440 Если (SelectedLight)
442   Вызывает LightsListView->SetSelection(SelectedLight)
```

<a id="sym-519289"></a>

## SCustomizableObjectCustomSettings::SetViewportLightsByAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 447 · function

```
void SCustomizableObjectCustomSettings::SetViewportLightsByAsset(const FAssetData & InAsset)
```

AST · строки 447–496

```
449 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
451 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
452 Если (!Viewport)
454   Завершает вызов без значения
457 Объявляет — UCustomizableObjectEditorViewportLights* InLights = Cast<UCustomizableObjectEditorViewportLights>(UE::Mutable::Private::LoadObject(InAsset));
458 Если (!InLights)
460   Завершает вызов без значения
463 Вызывает Editor->GetCustomSettings()->SetLightsPreset(*InLights)
465 Вызывает OnNewViewportLightsAsset()
467 Перебор — for (FViewportLightData& LightData : InLights->LightsData)
469   Объявляет — UPointLightComponent* NewLight = nullptr;
471   Если (LightData.bIsSpotLight)
473     Объявляет — USpotLightComponent* SpotLight = NewObject<USpotLightComponent>();
474     Вызывает SpotLight->SetInnerConeAngle(LightData.InnerConeAngle)
475     Вызывает SpotLight->SetOuterConeAngle(LightData.OuterConeAngle)
476     Записывает в NewLight значение SpotLight
478   Иначе
480     Записывает в NewLight значение NewObject<UPointLightComponent>()
483   Вызывает NewLight->SetWorldTransform(LightData.Transform)
484   Вызывает NewLight->SetIntensity(LightData.Intensity)
485   Вызывает NewLight->SetLightColor(LightData.Color)
486   Вызывает NewLight->SetAttenuationRadius(LightData.AttenuationRadius)
487   Вызывает NewLight->SetSourceLength(LightData.SourceLength)
488   Вызывает NewLight->SetSourceRadius(LightData.SourceRadius)
490   Вызывает Viewport->GetViewportClient()->AddLightToScene(NewLight)
492   Вызывает LightNames.Add(MakeShareable(new FString(NewLight->GetName())))
495 Вызывает Editor->HideGizmoLight()
```

<a id="sym-519290"></a>

## SCustomizableObjectCustomSettings::GetLightComboButtonContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 499 · function

```
TSharedRef<SWidget> SCustomizableObjectCustomSettings::GetLightComboButtonContent()
```

AST · строки 499–513

```
501 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
503 Объявляет — TArray<const UClass*> filterClasses;
504 Вызывает filterClasses.Add(UCustomizableObjectEditorViewportLights::StaticClass())
505 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(Editor->GetCustomSettings()->GetLightsPreset()), true, filterClasses, TArray<UFactory*>(), FOnShouldFilterAsset(), FOnAssetSelected::CreateSP(this, &SCustomizableObjectCustomSettings::SetViewportLightsByAsset), FSimpleDelegate::CreateSP(this, &SCustomizableObjectCustomSettings::CloseLightComboButtonContent))
```

<a id="sym-519291"></a>

## SCustomizableObjectCustomSettings::CloseLightComboButtonContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 515 · function

```
void SCustomizableObjectCustomSettings::CloseLightComboButtonContent()
```

AST · строки 515–523

```
517 Если (!LightComboButton.IsValid())
519   Завершает вызов без значения
522 Вызывает LightComboButton->SetIsOpen(false)
```

<a id="sym-519292"></a>

## SCustomizableObjectCustomSettings::OnSaveViewportLightsAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 526 · function

```
FReply SCustomizableObjectCustomSettings::OnSaveViewportLightsAsset() const
```

AST · строки 526–600

```
528 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
530 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
531 Если (!Viewport)
533   Возвращает FReply::Handled()
536 Объявляет — FString ObjName = LightsAssetNameInputText->GetText().ToString();
538 Если (ObjName.IsEmpty() || ObjName == "None")
540   Возвращает FReply::Unhandled()
543 Записывает в ObjName значение ObjectTools::SanitizeObjectName(ObjName)
544 Объявляет — FString PackageName = LightPackagePath + ObjName;
547 Объявляет — UCustomizableObjectEditorViewportLights* ViewportLights = nullptr;
549 Объявляет — bool bExistingAsset = false;
550 Если (UPackage* ExistingPackage = FindPackage(NULL, *PackageName))
552   Объявляет — UObject* ExistingObject = ExistingPackage ? StaticFindObject(UCustomizableObjectEditorViewportLights::StaticClass(), ExistingPackage, *ObjName) : nullptr;
553   Записывает в ViewportLights значение ExistingObject ? Cast<UCustomizableObjectEditorViewportLights>(ExistingObject) : nullptr
555   Если (ViewportLights)
557     Вызывает ViewportLights->LightsData.Empty()
558     Записывает в bExistingAsset значение true
562 Если (!ViewportLights)
564   Записывает в ViewportLights значение NewObject<UCustomizableObjectEditorViewportLights>(CreatePackage(*PackageName), *ObjName, RF_Standalone | RF_Public)
567 Если (ViewportLights)
569   Перебор — for (ULightComponent* Light : Viewport->GetViewportClient()->GetLightComponents())
571     Объявляет — FViewportLightData& NewData = ViewportLights->LightsData.AddDefaulted_GetRef();
573     Если (const UPointLightComponent* PointLight = Cast<UPointLightComponent>(Light))
575       Записывает в NewData.Intensity значение PointLight->Intensity
576       Записывает в NewData.Color значение PointLight->LightColor
577       Записывает в NewData.AttenuationRadius значение PointLight->AttenuationRadius
578       Записывает в NewData.Transform значение PointLight->GetComponentTransform()
579       Записывает в NewData.SourceLength значение PointLight->SourceLength
580       Записывает в NewData.SourceRadius значение PointLight->SourceRadius
583     Если (const USpotLightComponent* SpotLight = Cast<USpotLightComponent>(Light))
585       Записывает в NewData.bIsSpotLight значение true
586       Записывает в NewData.InnerConeAngle значение SpotLight->InnerConeAngle
587       Записывает в NewData.OuterConeAngle значение SpotLight->OuterConeAngle
591   Вызывает ViewportLights->MarkPackageDirty()
593   Если (!bExistingAsset)
595     Вызывает FAssetRegistryModule::AssetCreated(ViewportLights)
599 Возвращает FReply::Handled()
```

<a id="sym-519293"></a>

## SCustomizableObjectCustomSettings::OnNewViewportLightsAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 602 · function

```
FReply SCustomizableObjectCustomSettings::OnNewViewportLightsAsset() const
```

AST · строки 602–617

```
604 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
606 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
607 Если (!Viewport)
609   Возвращает FReply::Handled()
612 Вызывает Viewport->GetViewportClient()->RemoveAllLightsFromScene()
614 Вызывает Editor->HideGizmoLight()
616 Возвращает FReply::Handled()
```

<a id="sym-519294"></a>

## SCustomizableObjectCustomSettings::OnPointLightAdded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 619 · function

```
FReply SCustomizableObjectCustomSettings::OnPointLightAdded() const
```

AST · строки 619–634

```
621 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
623 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
624 Если (!Viewport)
626   Возвращает FReply::Handled()
629 Объявляет — UPointLightComponent* Component = NewObject<UPointLightComponent>(GetTransientPackage(), NAME_None, RF_Transactional);
630 Вызывает Viewport->GetViewportClient()->AddLightToScene(Component)
631 Вызывает Editor->ShowGizmoLight(*Component)
633 Возвращает FReply::Handled()
```

<a id="sym-519295"></a>

## SCustomizableObjectCustomSettings::OnSpotLightAdded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 637 · function

```
FReply SCustomizableObjectCustomSettings::OnSpotLightAdded() const
```

AST · строки 637–653

```
639 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
641 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
642 Если (!Viewport)
644   Возвращает FReply::Handled()
647 Объявляет — USpotLightComponent* Component = NewObject<USpotLightComponent>();
649 Вызывает Viewport->GetViewportClient()->AddLightToScene(Component)
650 Вызывает Editor->ShowGizmoLight(*Component)
652 Возвращает FReply::Handled()
```

<a id="sym-519296"></a>

## SCustomizableObjectCustomSettings::OnLightRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 656 · function

```
FReply SCustomizableObjectCustomSettings::OnLightRemoved() const
```

AST · строки 656–684

```
658 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
660 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
661 Если (!Viewport)
663   Возвращает FReply::Handled()
666 Объявляет — const TArray<TSharedPtr<FString>> SelectedItems = LightsListView->GetSelectedItems();
667 Если (!SelectedItems.Num())
669   Возвращает FReply::Handled()
672 Объявляет — const int32 LightIndex = LightNames.Find(SelectedItems[0]);
675 Если (ULightComponent* LightToRemove = Viewport->GetViewportClient()->GetLightComponents()[LightIndex])
677   Вызывает Viewport->GetViewportClient()->RemoveLightFromScene(LightToRemove)
678   Вызывает LightToRemove->DestroyComponent()
681 Вызывает Editor->HideGizmoLight()
683 Возвращает FReply::Handled()
```

<a id="sym-519297"></a>

## SCustomizableObjectCustomSettings::OnLightUnselected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 686 · function

```
FReply SCustomizableObjectCustomSettings::OnLightUnselected()
```

AST · строки 686–699

```
688 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
690 Объявляет — const TArray<TSharedPtr<FString>> SelectedItems = LightsListView->GetSelectedItems();
691 Если (!SelectedItems.Num())
693   Возвращает FReply::Handled()
696 Вызывает Editor->HideGizmoLight()
698 Возвращает FReply::Handled()
```

<a id="sym-519298"></a>

## SCustomizableObjectCustomSettings::OnGenerateWidgetForList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 702 · function

```
TSharedRef<ITableRow> SCustomizableObjectCustomSettings::OnGenerateWidgetForList(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 702–710

```
704 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(FMargin(0.2f, 0.1f, 0.2f, 0.1f)) [ SNew(STextBlock) .Text(FText::FromString(*Item.Get())) ]
```

<a id="sym-519299"></a>

## SCustomizableObjectCustomSettings::OnListSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 713 · function

```
void SCustomizableObjectCustomSettings::OnListSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 713–752

```
715 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
717 Вызывает SpotLightProperties->SetVisibility(EVisibility::HitTestInvisible)
718 Вызывает SpotLightProperties->SetExpanded(false)
719 Вызывает PointLightProperties->SetVisibility(EVisibility::HitTestInvisible)
720 Вызывает PointLightProperties->SetExpanded(false)
722 Объявляет — TArray<TSharedPtr<FString>> SelectedItems = LightsListView->GetSelectedItems();
723 Если (SelectedItems.Num() != 1)
725   Завершает вызов без значения
728 Объявляет — const TSharedPtr<SCustomizableObjectEditorViewportTabBody> Viewport = WeakViewport.Pin();
729 Если (!Viewport)
731   Завершает вызов без значения
734 Объявляет — const int32 LightIndex = LightNames.Find(SelectedItems[0]);
736 Объявляет — ULightComponent* SelectedLight = Viewport->GetViewportClient()->GetLightComponents()[LightIndex];
737 Вызывает Editor->ShowGizmoLight(*SelectedLight)
739 Если (Cast<USpotLightComponent>(SelectedLight))
741   Вызывает SpotLightProperties->SetVisibility(EVisibility::Visible)
742   Вызывает SpotLightProperties->SetExpanded(true)
744 Иначе
746   Вызывает SpotLightProperties->SetExpanded(false)
747   Вызывает SpotLightProperties->SetVisibility(EVisibility::HitTestInvisible)
750 Вызывает PointLightProperties->SetVisibility(EVisibility::Visible)
751 Вызывает PointLightProperties->SetExpanded(true)
```

<a id="sym-519300"></a>

## SCustomizableObjectCustomSettings::GetIntensityValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 755 · function

```
TOptional<float> SCustomizableObjectCustomSettings::GetIntensityValue() const
```

AST · строки 755–762

```
757 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
759 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
761 Возвращает (SelectedLight) ? SelectedLight->Intensity : 1.0f
```

<a id="sym-519301"></a>

## SCustomizableObjectCustomSettings::OnIntensityValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 765 · function

```
void SCustomizableObjectCustomSettings::OnIntensityValueCommited(float Value,ETextCommit::Type CommitType)
```

AST · строки 765–775

```
767 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
769 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
771 Если (SelectedLight && CommitType != ETextCommit::OnCleared)
773   Вызывает SelectedLight->SetIntensity(Value)
```

<a id="sym-519302"></a>

## SCustomizableObjectCustomSettings::GetLightColorValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 778 · function

```
FLinearColor SCustomizableObjectCustomSettings::GetLightColorValue() const
```

AST · строки 778–785

```
780 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
782 Объявляет — const ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
784 Возвращает (SelectedLight) ? SelectedLight->LightColor : FLinearColor::White
```

<a id="sym-519303"></a>

## SCustomizableObjectCustomSettings::OnLightColorBlockMouseButtonDown

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 788 · function

```
FReply SCustomizableObjectCustomSettings::OnLightColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 788–805

```
790 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
792   Возвращает FReply::Unhandled()
795 Объявляет — FColorPickerArgs args;
796 Записывает в args.bIsModal значение true
797 Записывает в args.bUseAlpha значение false
798 Записывает в args.bOnlyRefreshOnMouseUp значение false
799 Записывает в args.InitialColor значение GetLightColorValue()
800 Записывает в args.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SCustomizableObjectCustomSettings::OnSetLightColorFromColorPicker)
802 Вызывает OpenColorPicker(args)
804 Возвращает FReply::Handled()
```

<a id="sym-519304"></a>

## SCustomizableObjectCustomSettings::OnSetLightColorFromColorPicker

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 808 · function

```
void SCustomizableObjectCustomSettings::OnSetLightColorFromColorPicker(FLinearColor InColor)
```

AST · строки 808–816

```
810 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
812 Если (ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight())
814   Вызывает SelectedLight->SetLightColor(InColor)
```

<a id="sym-519305"></a>

## SCustomizableObjectCustomSettings::GetAttenuationRadius

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 819 · function

```
TOptional<float> SCustomizableObjectCustomSettings::GetAttenuationRadius() const
```

AST · строки 819–831

```
821 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
823 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
825 Если (const UPointLightComponent* PointLight = Cast<const UPointLightComponent>(SelectedLight))
827   Возвращает PointLight->AttenuationRadius
830 Возвращает 0.f
```

<a id="sym-519306"></a>

## SCustomizableObjectCustomSettings::OnAttenuationRadiusValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 833 · function

```
void SCustomizableObjectCustomSettings::OnAttenuationRadiusValueCommited(float Value,ETextCommit::Type CommitType)
```

AST · строки 833–843

```
835 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
837 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
839 Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(SelectedLight))
841   Вызывает PointLight->SetAttenuationRadius(Value)
```

<a id="sym-519307"></a>

## SCustomizableObjectCustomSettings::GetLightSourceRadius

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 845 · function

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightSourceRadius() const
```

AST · строки 845–857

```
847 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
849 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
851 Если (const UPointLightComponent* PointLight = Cast<const UPointLightComponent>(SelectedLight))
853   Возвращает PointLight->SourceRadius
856 Возвращает 0.f
```

<a id="sym-519308"></a>

## SCustomizableObjectCustomSettings::OnLightSourceRadiusValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 859 · function

```
void SCustomizableObjectCustomSettings::OnLightSourceRadiusValueCommited(float Value,ETextCommit::Type CommitType)
```

AST · строки 859–869

```
861 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
863 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
865 Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(SelectedLight))
867   Вызывает PointLight->SetSourceRadius(Value)
```

<a id="sym-519309"></a>

## SCustomizableObjectCustomSettings::GetLightSourceLength

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 871 · function

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightSourceLength() const
```

AST · строки 871–883

```
873 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
875 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
877 Если (const UPointLightComponent* PointLight = Cast<const UPointLightComponent>(SelectedLight))
879   Возвращает PointLight->SourceLength
882 Возвращает 0.f
```

<a id="sym-519310"></a>

## SCustomizableObjectCustomSettings::OnLightSourceLengthValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 885 · function

```
void SCustomizableObjectCustomSettings::OnLightSourceLengthValueCommited(float Value,ETextCommit::Type CommitType)
```

AST · строки 885–895

```
887 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
889 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
891 Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(SelectedLight))
893   Вызывает PointLight->SetSourceLength(Value)
```

<a id="sym-519311"></a>

## SCustomizableObjectCustomSettings::GetLightInnerConeAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 897 · function

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightInnerConeAngle() const
```

AST · строки 897–909

```
899 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
901 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
903 Если (const USpotLightComponent* SpotLight = Cast<const USpotLightComponent>(SelectedLight))
905   Возвращает SpotLight->InnerConeAngle
908 Возвращает 0.f
```

<a id="sym-519312"></a>

## SCustomizableObjectCustomSettings::OnLightInnerConeAngleValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 911 · function

```
void SCustomizableObjectCustomSettings::OnLightInnerConeAngleValueCommited(float Value,ETextCommit::Type CommitType)
```

AST · строки 911–921

```
913 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
915 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
917 Если (USpotLightComponent* SpotLight = Cast<USpotLightComponent>(SelectedLight))
919   Вызывает SpotLight->SetInnerConeAngle(Value)
```

<a id="sym-519313"></a>

## SCustomizableObjectCustomSettings::GetLightOuterConeAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 923 · function

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightOuterConeAngle() const
```

AST · строки 923–935

```
925 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
927 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
929 Если (const USpotLightComponent* SpotLight = Cast<const USpotLightComponent>(SelectedLight))
931   Возвращает SpotLight->OuterConeAngle
934 Возвращает 0.f
```

<a id="sym-519314"></a>

## SCustomizableObjectCustomSettings::OnLightOuterConeAngleValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 937 · function

```
void SCustomizableObjectCustomSettings::OnLightOuterConeAngleValueCommited(float Value,ETextCommit::Type CommitType)
```

AST · строки 937–947

```
939 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
941 Объявляет — ULightComponent* SelectedLight = Editor->GetCustomSettings()->GetSelectedLight();
943 Если (USpotLightComponent* SpotLight = Cast<USpotLightComponent>(SelectedLight))
945   Вызывает SpotLight->SetOuterConeAngle(Value)
```

<a id="sym-519315"></a>

## SCustomizableObjectCustomSettings::GetEditorChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.cpp, строка 950 · function

```
TSharedPtr<ICustomizableObjectInstanceEditor> SCustomizableObjectCustomSettings::GetEditorChecked() const
```

AST · строки 950–956

```
952 Объявляет — const TSharedPtr<ICustomizableObjectInstanceEditor> Editor = WeakEditor.Pin();
953 Вызывает check(Editor)
955 Возвращает Editor
```

<a id="sym-519316"></a>

## SCustomizableObjectCustomSettings::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 31 · function

```
SCustomizableObjectCustomSettings::SLATE_BEGIN_ARGS(SCustomizableObjectCustomSettings)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-519317"></a>

## SCustomizableObjectCustomSettings::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 32 · prototype

```
SCustomizableObjectCustomSettings::SLATE_ARGUMENT(UCustomSettings *,PreviewSettings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-519318"></a>

## SCustomizableObjectCustomSettings::SetViewportLightsByAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 37 · prototype

```
void SCustomizableObjectCustomSettings::SetViewportLightsByAsset(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0520.md#sym-519289)

<a id="sym-519319"></a>

## SCustomizableObjectCustomSettings::GetLightComboButtonContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 40 · prototype

```
TSharedRef<SWidget> SCustomizableObjectCustomSettings::GetLightComboButtonContent()
```

[Разбор связанной реализации](symbols-0520.md#sym-519290)

<a id="sym-519320"></a>

## SCustomizableObjectCustomSettings::CloseLightComboButtonContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 41 · prototype

```
void SCustomizableObjectCustomSettings::CloseLightComboButtonContent()
```

[Разбор связанной реализации](symbols-0520.md#sym-519291)

<a id="sym-519321"></a>

## SCustomizableObjectCustomSettings::OnSaveViewportLightsAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 42 · prototype

```
FReply SCustomizableObjectCustomSettings::OnSaveViewportLightsAsset() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519292)

<a id="sym-519322"></a>

## SCustomizableObjectCustomSettings::OnNewViewportLightsAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 43 · prototype

```
FReply SCustomizableObjectCustomSettings::OnNewViewportLightsAsset() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519293)

<a id="sym-519323"></a>

## SCustomizableObjectCustomSettings::OnPointLightAdded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 45 · prototype

```
FReply SCustomizableObjectCustomSettings::OnPointLightAdded() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519294)

<a id="sym-519324"></a>

## SCustomizableObjectCustomSettings::OnSpotLightAdded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 46 · prototype

```
FReply SCustomizableObjectCustomSettings::OnSpotLightAdded() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519295)

<a id="sym-519325"></a>

## SCustomizableObjectCustomSettings::OnLightRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 47 · prototype

```
FReply SCustomizableObjectCustomSettings::OnLightRemoved() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519296)

<a id="sym-519326"></a>

## SCustomizableObjectCustomSettings::OnLightUnselected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 48 · prototype

```
FReply SCustomizableObjectCustomSettings::OnLightUnselected()
```

[Разбор связанной реализации](symbols-0520.md#sym-519297)

<a id="sym-519327"></a>

## SCustomizableObjectCustomSettings::OnGenerateWidgetForList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 49 · prototype

```
TSharedRef<ITableRow> SCustomizableObjectCustomSettings::OnGenerateWidgetForList(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0520.md#sym-519298)

<a id="sym-519328"></a>

## SCustomizableObjectCustomSettings::OnListSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 50 · prototype

```
void SCustomizableObjectCustomSettings::OnListSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519299)

<a id="sym-519329"></a>

## SCustomizableObjectCustomSettings::GetIntensityValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 53 · prototype

```
TOptional<float> SCustomizableObjectCustomSettings::GetIntensityValue() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519300)

Комментарий исходника

```
LightProperties
```

<a id="sym-519330"></a>

## SCustomizableObjectCustomSettings::OnIntensityValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 54 · prototype

```
void SCustomizableObjectCustomSettings::OnIntensityValueCommited(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519301)

<a id="sym-519331"></a>

## SCustomizableObjectCustomSettings::GetLightColorValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 56 · prototype

```
FLinearColor SCustomizableObjectCustomSettings::GetLightColorValue() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519302)

<a id="sym-519332"></a>

## SCustomizableObjectCustomSettings::OnLightColorBlockMouseButtonDown

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 57 · prototype

```
FReply SCustomizableObjectCustomSettings::OnLightColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0520.md#sym-519303)

<a id="sym-519333"></a>

## SCustomizableObjectCustomSettings::OnSetLightColorFromColorPicker

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 58 · prototype

```
void SCustomizableObjectCustomSettings::OnSetLightColorFromColorPicker(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0520.md#sym-519304)

<a id="sym-519334"></a>

## SCustomizableObjectCustomSettings::GetAttenuationRadius

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 60 · prototype

```
TOptional<float> SCustomizableObjectCustomSettings::GetAttenuationRadius() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519305)

<a id="sym-519335"></a>

## SCustomizableObjectCustomSettings::OnAttenuationRadiusValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 61 · prototype

```
void SCustomizableObjectCustomSettings::OnAttenuationRadiusValueCommited(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519306)

<a id="sym-519336"></a>

## SCustomizableObjectCustomSettings::GetLightSourceRadius

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 63 · prototype

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightSourceRadius() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519307)

<a id="sym-519337"></a>

## SCustomizableObjectCustomSettings::OnLightSourceRadiusValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 64 · prototype

```
void SCustomizableObjectCustomSettings::OnLightSourceRadiusValueCommited(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519308)

<a id="sym-519338"></a>

## SCustomizableObjectCustomSettings::GetLightSourceLength

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 66 · prototype

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightSourceLength() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519309)

<a id="sym-519339"></a>

## SCustomizableObjectCustomSettings::OnLightSourceLengthValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 67 · prototype

```
void SCustomizableObjectCustomSettings::OnLightSourceLengthValueCommited(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519310)

<a id="sym-519340"></a>

## SCustomizableObjectCustomSettings::GetLightInnerConeAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 69 · prototype

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightInnerConeAngle() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519311)

<a id="sym-519341"></a>

## SCustomizableObjectCustomSettings::OnLightInnerConeAngleValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 70 · prototype

```
void SCustomizableObjectCustomSettings::OnLightInnerConeAngleValueCommited(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519312)

<a id="sym-519342"></a>

## SCustomizableObjectCustomSettings::GetLightOuterConeAngle

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 72 · prototype

```
TOptional<float> SCustomizableObjectCustomSettings::GetLightOuterConeAngle() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519313)

<a id="sym-519343"></a>

## SCustomizableObjectCustomSettings::OnLightOuterConeAngleValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 73 · prototype

```
void SCustomizableObjectCustomSettings::OnLightOuterConeAngleValueCommited(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519314)

<a id="sym-519344"></a>

## SCustomizableObjectCustomSettings::GetEditorChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettings.h, строка 75 · prototype

```
TSharedPtr<ICustomizableObjectInstanceEditor> SCustomizableObjectCustomSettings::GetEditorChecked() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519315)

<a id="sym-519345"></a>

## FCustomizableObjectCustomSettingsDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettingsDetails.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectCustomSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectCustomSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FCustomizableObjectCustomSettingsDetails)
```

<a id="sym-519346"></a>

## FCustomizableObjectCustomSettingsDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettingsDetails.cpp, строка 25 · function

```
void FCustomizableObjectCustomSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–95

```
27 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
28 Если (DetailsView && DetailsView->GetSelectedObjects().Num() > 0 && DetailsView->GetSelectedObjects()[0].IsValid())
30   Объявляет — UCustomSettings* CustomSettings = Cast<UCustomSettings>(DetailsView->GetSelectedObjects()[0]);
32   Объявляет — TWeakPtr<ICustomizableObjectInstanceEditor> WeakEditor = CustomSettings->GetEditor();
33   Объявляет — TSharedPtr<ICustomizableObjectInstanceEditor> Editor = WeakEditor.Pin();
35   Если (Editor->ShowLightingSettings())
37     Объявляет — IDetailCategoryBuilder& MainCategory = DetailBuilder.EditCategory("Custom Settings");
38     Операция — MainCategory.AddCustomRow(FText::FromString("Custom Settings")) [ SNew(SCustomizableObjectCustomSettings) .PreviewSettings(CustomSettings) ]
45   Объявляет — TSharedPtr<FCustomizableObjectEditorViewportClient> ViewportClient = Editor->GetViewport()->GetViewportClient();
47   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_STRING_CHECKED(UCustomSettings, Animation));
48   Объявляет — IDetailPropertyRow* DetailPropertyRow = DetailBuilder.EditDefaultProperty(PropertyHandle);
50   Операция — DetailPropertyRow->CustomWidget() .NameContent() [ DetailPropertyRow->GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(250.0f) .MinDesiredWidth(250.0f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAnimationAsset::StaticClass()) .PropertyHandle(DetailPropertyRow->GetPropertyHandle()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateLambda([WeakEditor](const FAssetData& InAssetData) { TSharedPtr<ICustomizableObjectInstanceEditor> Editor = WeakEditor.Pin(); if (!Editor) { return true; } for (TPair<FName,TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : Editor->GetViewport()->GetViewportClient()->GetPreviewMeshComponents()) { UDebugSkelMeshComponent* PreviewMeshComponent = Entry.Value.Get(); if (!PreviewMeshComponent) { continue; } USkeletalMesh* SkeletalMeshAsset = PreviewMeshComponent->GetSkeletalMeshAsset(); if (!SkeletalMeshAsset) { continue; } if (USkeleton* Skeleton = SkeletalMeshAsset->GetSkeleton()) { return !Skeleton->IsCompatibleForEditor(InAssetData); } } return true; })) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) ]
```

<a id="sym-519347"></a>

## FCustomizableObjectCustomSettingsDetails::CustomizeDetails::__anond11c8c4c0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettingsDetails.cpp, строка 63 · function

```
FCustomizableObjectCustomSettingsDetails::CustomizeDetails::__anond11c8c4c0102(const FAssetData& InAssetData)
```

Лямбда AST · строки 63–91

```
62 Захват лямбды — [WeakEditor]
64 Объявляет — TSharedPtr<ICustomizableObjectInstanceEditor> Editor = WeakEditor.Pin();
65 Если (!Editor)
67   Возвращает true
70 Перебор — for (TPair<FName,TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : Editor->GetViewport()->GetViewportClient()->GetPreviewMeshComponents())
72   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = Entry.Value.Get();
73   Если (!PreviewMeshComponent)
75     Переходит к следующей итерации — continue;
78   Объявляет — USkeletalMesh* SkeletalMeshAsset = PreviewMeshComponent->GetSkeletalMeshAsset();
79   Если (!SkeletalMeshAsset)
81     Переходит к следующей итерации — continue;
84   Если (USkeleton* Skeleton = SkeletalMeshAsset->GetSkeleton())
86     Возвращает !Skeleton->IsCompatibleForEditor(InAssetData)
90 Возвращает true
```

<a id="sym-519348"></a>

## FCustomizableObjectCustomSettingsDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettingsDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectCustomSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0520.md#sym-519345)

<a id="sym-519349"></a>

## FCustomizableObjectCustomSettingsDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectCustomSettingsDetails.h, строка 13 · prototype

```
void FCustomizableObjectCustomSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0520.md#sym-519346)

<a id="sym-519350"></a>

## FCustomizableObjectDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectDetails.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCustomizableObjectDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable( new FCustomizableObjectDetails )
```

<a id="sym-519351"></a>

## FCustomizableObjectDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectDetails.cpp, строка 27 · function

```
void FCustomizableObjectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–78

```
29 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
30 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
32   Записывает в CustomizableObject значение Cast<UCustomizableObject>(DetailsView->GetSelectedObjects()[0].Get())
35 Вызывает DetailBuilder.HideProperty("CustomizableObjectClassTags")
36 Вызывает DetailBuilder.HideProperty("PopulationClassTags")
38 Если (CustomizableObject && CustomizableObject->IsChildObject())
40   Вызывает DetailBuilder.HideProperty("bEnableRealTimeMorphTargets")
41   Вызывает DetailBuilder.HideProperty("bEnable16BitBoneWeights")
42   Вызывает DetailBuilder.HideProperty("bEnableAltSkinWeightProfiles")
43   Вызывает DetailBuilder.HideProperty("bEnablePhysicsAssetMerge")
44   Вызывает DetailBuilder.HideProperty("bEnableAnimBpPhysicsAssetsManipulation")
45   Вызывает DetailBuilder.HideProperty("bDisableTableMaterialsParentCheck")
46   Вызывает DetailBuilder.HideProperty("bEnableMeshCache")
47   Вызывает DetailBuilder.HideProperty("bEnableUseRefSkeletalMeshAsPlaceholder")
48   Вызывает DetailBuilder.HideProperty("bUseLegacyLayouts")
51 Объявляет — TSharedRef<IPropertyHandle> VersionBridgeProperty = DetailBuilder.GetProperty("VersionBridge");
53 Если (VersionBridgeProperty->IsValidHandle() && CustomizableObject)
55   Если (CustomizableObject->IsChildObject())
57     Вызывает VersionBridgeProperty->MarkHiddenByCustomization()
59   Иначе
61     Вызывает VersionBridgeProperty->MarkResetToDefaultCustomized()
65 Объявляет — TSharedRef<IPropertyHandle> VersionStructProperty = DetailBuilder.GetProperty("VersionStruct");
67 Если (VersionStructProperty->IsValidHandle() && CustomizableObject)
69   Если (CustomizableObject->IsChildObject())
71     Вызывает VersionStructProperty->MarkResetToDefaultCustomized()
73   Иначе
75     Вызывает VersionStructProperty->MarkHiddenByCustomization()
```

<a id="sym-519352"></a>

## FCustomizableObjectDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0520.md#sym-519350)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-519353"></a>

## FCustomizableObjectDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectDetails.h, строка 19 · prototype

```
void FCustomizableObjectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0520.md#sym-519351)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-519354"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 79 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCustomizableObjectEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-519355"></a>

## UUpdateClassWrapper::DelegatedCallback

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 94 · function

```
void UUpdateClassWrapper::DelegatedCallback(UCustomizableObjectInstance * Instance)
```

Передаёт управление Delegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-519356"></a>

## FCustomizableObjectEditor::RegisterTabSpawners

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 100 · function

```
void FCustomizableObjectEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 100–142

```
102 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_CustomizableObjectEditor", "Customizable Object Editor"))
103 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
105 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
107 Вызывает InTabManager->RegisterTabSpawner(ViewportTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef)
111 Вызывает InTabManager->RegisterTabSpawner(DetailsTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_Details)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef)
115 Вызывает InTabManager->RegisterTabSpawner(InstancePropertiesTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_InstanceProperties)) .SetDisplayName(LOCTEXT("InstancePropertiesTab", "Instance Properties")) .SetGroup(WorkspaceMenuCategoryRef)
119 Вызывает InTabManager->RegisterTabSpawner(GraphTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_Graph)) .SetDisplayName(LOCTEXT("GraphTab", "Object Graph")) .SetGroup(WorkspaceMenuCategoryRef)
123 Вызывает InTabManager->RegisterTabSpawner(AdvancedPreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_AdvancedPreviewSettings)) .SetDisplayName(LOCTEXT("AdvancedPreviewSettingsTab", "Advanced Preview Settings")) .SetGroup(WorkspaceMenuCategoryRef)
127 Вызывает InTabManager->RegisterTabSpawner(TextureAnalyzerTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_TextureAnalyzer)) .SetDisplayName(LOCTEXT("TextureAnalyzer", "Texture Analyzer")) .SetGroup(WorkspaceMenuCategoryRef)
131 Вызывает InTabManager->RegisterTabSpawner(PerformanceAnalyzerTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_PerformanceAnalyzer)) .SetDisplayName(LOCTEXT("PerformanceAnalyzer", "Performance Analyzer")) .SetGroup(WorkspaceMenuCategoryRef)
135 Вызывает InTabManager->RegisterTabSpawner(TagExplorerTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_TagExplorer)) .SetDisplayName(LOCTEXT("TagExplorerTab", "Tag Explorer")) .SetGroup(WorkspaceMenuCategoryRef)
139 Вызывает InTabManager->RegisterTabSpawner(StatsTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectEditor::SpawnTab_Stats)) .SetDisplayName(LOCTEXT("StatsTab", "Mutable Log")) .SetGroup(WorkspaceMenuCategoryRef)
```

<a id="sym-519357"></a>

## FCustomizableObjectEditor::UnregisterTabSpawners

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 145 · function

```
void FCustomizableObjectEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 145–155

```
147 Вызывает InTabManager->UnregisterTabSpawner( ViewportTabId )
148 Вызывает InTabManager->UnregisterTabSpawner( DetailsTabId )
149 Вызывает InTabManager->UnregisterTabSpawner( InstancePropertiesTabId )
150 Вызывает InTabManager->UnregisterTabSpawner( GraphTabId )
151 Вызывает InTabManager->UnregisterTabSpawner( AdvancedPreviewSettingsTabId )
152 Вызывает InTabManager->UnregisterTabSpawner( TextureAnalyzerTabId )
153 Вызывает InTabManager->UnregisterTabSpawner( PerformanceAnalyzerTabId )
154 Вызывает InTabManager->UnregisterTabSpawner( StatsTabId )
```

<a id="sym-519358"></a>

## FCustomizableObjectEditor::~FCustomizableObjectEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 159 · function

```
FCustomizableObjectEditor::~FCustomizableObjectEditor()
```

AST · строки 159–188

```
161 Если (PreviewInstance)
164   Если (PreviewInstance->GetPrivate()->UpdateLogger)
166     Вызывает PreviewInstance->GetPrivate()->UpdateLogger.Reset()
170 Вызывает ObjectDetailsView.Reset()
172 Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
174 Вызывает CustomizableObject->GetPrivate()->Status.GetOnStateChangedDelegate().RemoveAll(this)
177 Если (CustomizableObject->GetPrivate()->CompilationLogger)
179   Вызывает CustomizableObject->GetPrivate()->CompilationLogger.Reset()
182 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
183 Вызывает AssetRegistryModule.Get().OnFilesLoaded().RemoveAll(this)
185 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
187 Вызывает GEngine->ForceGarbageCollection(true)
```

<a id="sym-519359"></a>

## FCustomizableObjectEditor::InitCustomizableObjectEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 191 · function

```
void FCustomizableObjectEditor::InitCustomizableObjectEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

AST · строки 191–350

```
193 Записывает в ProjectorParameter значение NewObject<UProjectorParameter>()
195 Записывает в CustomSettings значение NewObject<UCustomSettings>()
196 Вызывает CustomSettings->SetEditor(SharedThis(this))
198 Записывает в EditorProperties значение NewObject<UCustomizableObjectEditorProperties>()
201 Вызывает FGraphEditorCommands::Register()
202 Вызывает FCustomizableObjectEditorCommands::Register()
203 Вызывает FCustomizableObjectEditorViewportCommands::Register()
204 Вызывает FCustomizableObjectEditorNodeContextCommands::Register()
206 Вызывает BindCommands()
207 Вызывает BindGraphCommands()
209 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
211 Объявляет — FDetailsViewArgs DetailsViewArgs;
212 Записывает в DetailsViewArgs.NotifyHook значение this
213 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
214 Записывает в DetailsViewArgs.bAllowSearch значение true
215 Записывает в DetailsViewArgs.bShowObjectLabel значение false
216 Записывает в DetailsViewArgs.bShowScrollBar значение false
219 Записывает в ObjectDetailsView значение PropPlugin.CreateDetailView( DetailsViewArgs )
220 Записывает в CustomizableInstanceDetailsView значение PropPlugin.CreateDetailView( DetailsViewArgs )
224 Вызывает CreateEditorModeManager()
227 Записывает в Viewport значение SNew(SCustomizableObjectEditorViewportTabBody).CustomizableObjectEditor(SharedThis(this))
228 Вызывает Viewport->SetCustomizableObject(CustomizableObject)
229 Записывает в ViewportClient значение Viewport->GetViewportClient()
231 Если (ViewportClient)
233   Если (FEditorModeTools* const ModeTools = ViewportClient->GetModeTools())
236     Вызывает ModeTools->SetSupportsViewportITF(false)
241 Записывает в TextureAnalyzer значение SNew(SCustomizableObjecEditorTextureAnalyzer).CustomizableObjectEditor(this).CustomizableObjectInstanceEditor(nullptr)
244 Записывает в TagExplorer значение SNew(SCustomizableObjectEditorTagExplorer).CustomizableObjectEditor(this)
246 Объявляет — TSharedPtr<FAdvancedPreviewScene> AdvancedPreviewScene = StaticCastSharedPtr<FAdvancedPreviewScene>(Viewport->GetPreviewScene());
248 Записывает в CustomizableObjectEditorAdvancedPreviewSettings значение SNew(SCustomizableObjectEditorAdvancedPreviewSettings, AdvancedPreviewScene.ToSharedRef()) .CustomSettings(CustomSettings) .CustomizableObjectEditor(SharedThis(this).ToWeakPtr())
252 Вызывает CustomizableObjectEditorAdvancedPreviewSettings->LoadProfileEnvironment()
253 Записывает в AdvancedPreviewSettingsWidget значение CustomizableObjectEditorAdvancedPreviewSettings
256 Вызывает InitLogList()
258 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_CustomizableObjectEditor_Layout_v1.5" ) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.6f) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.8f) ->AddTab(GraphTabId, ETabState::OpenedTab) ->SetForegroundTab(GraphTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(StatsTabId, ETabState::OpenedTab) ->SetForegroundTab(StatsTabId) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.4f) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.5f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(DetailsTabId, ETabState::OpenedTab) ->AddTab(TagExplorerTabId, ETabState::OpenedTab) ->SetForegroundTab(DetailsTabId) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.5f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(InstancePropertiesTabId, ETabState::OpenedTab) ->AddTab(AdvancedPreviewSettingsTabId, ETabState::OpenedTab) ->SetForegroundTab(InstancePropertiesTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ViewportTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ) );
322 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
323 Объявляет — const bool bCreateDefaultToolbar = true;
324 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, CustomizableObjectEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, CustomizableObject)
326 Вызывает ObjectDetailsView->SetObject(CustomizableObject)
328 Вызывает ExtendToolbar()
329 Вызывает RegenerateMenusAndToolbars()
332 Вызывает OnObjectPropertySelectionChanged(NULL)
333 Вызывает OnInstancePropertySelectionChanged(NULL)
334 Вызывает FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FCustomizableObjectEditor::OnObjectModified)
336 Объявляет — UCustomizableObjectPrivate* CustomizableObjectPrivate = CustomizableObject->GetPrivate();
338 Записывает в PreviewInstance значение CustomizableObject->CreateInstance()
339 Вызывает PreviewInstance->UpdatedNativeDelegate.AddSP(SharedThis(this), &FCustomizableObjectEditor::OnUpdatePreviewInstance)
340 Вызывает PreviewInstance->SetBuildParameterRelevancy(true)
342 Записывает в PreviewInstance->GetPrivate()->UpdateLogger значение CustomizableObjectPrivate->CompilationLogger
344 Вызывает CustomizableInstanceDetailsView->SetObject(PreviewInstance, true)
346 Вызывает CustomizableObjectPrivate->Status.GetOnStateChangedDelegate().AddRaw(this, &FCustomizableObjectEditor::OnCustomizableObjectStatusChanged)
347 Вызывает OnCustomizableObjectStatusChanged(FCustomizableObjectStatusTypes::EState::Loading, CustomizableObjectPrivate->Status.Get())
349 Вызывает CustomizableObject->GetPostCompileDelegate().AddSP(this, &FCustomizableObjectEditor::OnPostCompile)
```

<a id="sym-519360"></a>

## FCustomizableObjectEditor::GetToolkitFName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 353 · function

```
FName FCustomizableObjectEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CustomizableObjectEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает FName("CustomizableObjectEditor")
```

<a id="sym-519361"></a>

## FCustomizableObjectEditor::GetBaseToolkitName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 359 · function

```
FText FCustomizableObjectEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Customizable Object Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает LOCTEXT("ToolkitName", "Customizable Object Editor")
```

<a id="sym-519362"></a>

## FCustomizableObjectEditor::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 365 · function

```
void FCustomizableObjectEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 365–372

```
367 Вызывает Collector.AddReferencedObject( CustomizableObject )
368 Вызывает Collector.AddReferencedObject( PreviewInstance )
369 Вызывает Collector.AddReferencedObject( ProjectorParameter )
370 Вызывает Collector.AddReferencedObject( CustomSettings )
371 Вызывает Collector.AddReferencedObject( EditorProperties )
```

<a id="sym-519363"></a>

## FCustomizableObjectEditor::FCustomizableObjectEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 375 · function

```
FCustomizableObjectEditor::FCustomizableObjectEditor(UCustomizableObject & ObjectToEdit)
```

AST · строки 375–376

```
375 Инициализирует — : CustomizableObject(&ObjectToEdit)
376 Пустое тело функции.
```

<a id="sym-519364"></a>

## FCustomizableObjectEditor::SpawnTab_Viewport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 379 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 379–399

```
381 Вызывает check( Args.GetTabId() == ViewportTabId )
383 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label( FText::FromString( GetTabPrefix() + LOCTEXT("CustomizableObjectViewport_TabTitle", "Viewport").ToString() ) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .Padding( 2.0f ) .FillHeight(1.0f) [ Viewport.ToSharedRef() ] ];
396 Вызывает DockTab->SetTabIcon(FCustomizableObjectEditorStyle::Get().GetBrush("CustomizableObjectEditor.Tabs.Preview"))
398 Возвращает DockTab
```

<a id="sym-519365"></a>

## FCustomizableObjectEditor::SpawnTab_Details

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 401 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 401–421

```
403 Вызывает check(Args.GetTabId() == DetailsTabId)
405 Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox) +SScrollBox::Slot() [ ObjectDetailsView.ToSharedRef() ];
411 Вызывает ScrollBox->SetScrollBarRightClickDragAllowed(true)
413 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab).Label(FText::FromString(GetTabPrefix() + LOCTEXT("Details_TabTitle", "Details").ToString())) [ ScrollBox ];
418 Вызывает DockTab->SetTabIcon(FCustomizableObjectEditorStyle::Get().GetBrush("CustomizableObjectEditor.Tabs.CustomizableObjectProperties"))
420 Возвращает DockTab
```

<a id="sym-519366"></a>

## FCustomizableObjectEditor::SpawnTab_InstanceProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 424 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_InstanceProperties(const FSpawnTabArgs & Args)
```

AST · строки 424–445

```
426 Вызывает check( Args.GetTabId() == InstancePropertiesTabId )
428 Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox) + SScrollBox::Slot() [ CustomizableInstanceDetailsView.ToSharedRef() ];
434 Вызывает ScrollBox->SetScrollBarRightClickDragAllowed(true)
436 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label( FText::FromString( GetTabPrefix() + LOCTEXT( "CustomizableInstanceProperties_TabTitle", "Preview Instance" ).ToString() ) ) [ ScrollBox ];
442 Вызывает DockTab->SetTabIcon(FCustomizableObjectEditorStyle::Get().GetBrush("CustomizableObjectEditor.Tabs.CustomizableInstanceProperties"))
444 Возвращает DockTab
```

<a id="sym-519367"></a>

## FCustomizableObjectEditor::SpawnTab_Graph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 448 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Graph(const FSpawnTabArgs & Args)
```

AST · строки 448–467

```
450 Вызывает check( Args.GetTabId().TabType == GraphTabId )
452 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
453 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FCustomizableObjectEditor::OnSelectedGraphNodesChanged)
455 Вызывает CreateGraphEditorWidget(CustomizableObject->GetPrivate()->GetSource(), InEvents)
457 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label( FText::FromString( GetTabPrefix() + LOCTEXT( "SourceGraph", "Source Graph" ).ToString() ) ) .TabColorScale( GetTabColorScale() ) [ GraphEditor.ToSharedRef() ];
464 Вызывает DockTab->SetTabIcon(FCustomizableObjectEditorStyle::Get().GetBrush("CustomizableObjectEditor.Tabs.NodeGraph"))
466 Возвращает DockTab
```

<a id="sym-519368"></a>

## FCustomizableObjectEditor::SpawnTab_AdvancedPreviewSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 470 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_AdvancedPreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 470–482

```
472 Вызывает check(Args.GetTabId() == AdvancedPreviewSettingsTabId)
473 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("StaticMeshPreviewScene_TabTitle", "Preview Scene Settings")) [ AdvancedPreviewSettingsWidget.ToSharedRef() ];
479 Вызывает DockTab->SetTabIcon(FCustomizableObjectEditorStyle::Get().GetBrush("CustomizableObjectEditor.Tabs.PreviewSettings"))
481 Возвращает DockTab
```

<a id="sym-519369"></a>

## FCustomizableObjectEditor::GetPreviewInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 485 · function

```
UCustomizableObjectInstance * FCustomizableObjectEditor::GetPreviewInstance()
```

AST · строки 485–488

```
487 Возвращает PreviewInstance
```

<a id="sym-519370"></a>

## FCustomizableObjectEditor::BindCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 491 · function

```
void FCustomizableObjectEditor::BindCommands()
```

AST · строки 491–561

```
493 Объявляет — const FCustomizableObjectEditorCommands& Commands = FCustomizableObjectEditorCommands::Get();
497 Вызывает ToolkitCommands->MapAction( Commands.Compile, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::CompileObject, false, false), FCanExecuteAction::CreateStatic(&UCustomizableObjectSystem::IsActive), FIsActionChecked())
503 Вызывает ToolkitCommands->MapAction( Commands.CompileOnlySelected, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::CompileObject, true, false), FCanExecuteAction::CreateStatic(&UCustomizableObjectSystem::IsActive), FIsActionChecked())
510 Вызывает ToolkitCommands->MapAction( Commands.ResetCompileOptions, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::ResetCompileOptions), FCanExecuteAction(), FIsActionChecked())
517 Вызывает ToolkitCommands->MapAction( Commands.GraphViewer, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::GraphViewer), FCanExecuteAction(), FIsActionChecked())
523 Вызывает ToolkitCommands->MapAction( Commands.CodeViewer, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::CodeViewer), FCanExecuteAction(), FIsActionChecked())
529 Вызывает ToolkitCommands->MapAction( Commands.UpdateCookDataDistributionId, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::UpdateCookDataDistributionId), FCanExecuteAction(), FIsActionChecked())
536 Вызывает ToolkitCommands->MapAction( Commands.CompileGatherReferences, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::CompileObject, false, true), FCanExecuteAction(), FIsActionChecked())
542 Вызывает ToolkitCommands->MapAction( Commands.ClearGatheredReferences, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::ClearGatheredReferences), FCanExecuteAction(), FIsActionChecked())
549 Вызывает ToolkitCommands->MapAction( Commands.TextureAnalyzer, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::OpenTextureAnalyzerTab), FCanExecuteAction(), FIsActionChecked())
556 Вызывает ToolkitCommands->MapAction( Commands.PerformanceAnalyzer, FExecuteAction::CreateSP(this, &FCustomizableObjectEditor::OpenPerformanceAnalyzerTab), FCanExecuteAction(), FIsActionChecked())
```

<a id="sym-519371"></a>

## FCustomizableObjectEditor::GroupNodeIsLinkedToParentByName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 564 · function

```
bool FCustomizableObjectEditor::GroupNodeIsLinkedToParentByName(UCustomizableObjectNodeObject * Node,UCustomizableObject * Test,const FString & ParentGroupName)
```

AST · строки 564–578

```
566 Объявляет — TArray<UCustomizableObjectNodeObjectGroup*> GroupNodes;
567 Вызывает Test->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeObjectGroup>(GroupNodes)
569 Перебор — for (UCustomizableObjectNodeObjectGroup* GroupNode : GroupNodes)
571   Если ((Node->ParentObjectGroupId == GroupNode->NodeGuid) && (ParentGroupName == GroupNode->GetGroupName()))
573     Возвращает true
577 Возвращает false
```

<a id="sym-519372"></a>

## FCustomizableObjectEditor::ReconstructAllChildNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 582 · function

```
void FCustomizableObjectEditor::ReconstructAllChildNodes(UCustomizableObjectNode & StartNode,const UClass & NodeType)
```

AST · строки 582–626

```
584 Объявляет — UCustomizableObject* Object = CastChecked<UCustomizableObject>(StartNode.GetCustomizableObjectGraph()->GetOuter());
585 Объявляет — const TMultiMap<FGuid, UCustomizableObjectNodeObject*> Mapping = GetNodeGroupObjectNodeMapping(Object);
587 Объявляет — TArray<UCustomizableObjectNode*> NodesToVisit;
588 Вызывает NodesToVisit.Add(&StartNode)
590 Цикл с условием — while (!NodesToVisit.IsEmpty())
592   Объявляет — UCustomizableObjectNode* Node = NodesToVisit.Pop();
594   Если (&NodeType == Node->GetClass())
596     Вызывает Node->UCustomizableObjectNode::ReconstructNode()
599   Если (const UCustomizableObjectNodeObjectGroup* GroupNode = Cast<UCustomizableObjectNodeObjectGroup>(Node))
601     Объявляет — TArray<UCustomizableObjectNodeObject*> ObjectNodes;
602     Вызывает Mapping.MultiFind(GroupNode->NodeGuid, ObjectNodes)
604     Перебор — for (UCustomizableObjectNodeObject* ObjectNode : ObjectNodes)
606       Вызывает NodesToVisit.Add(ObjectNode)
610   Перебор — for (const UEdGraphPin* Pin : Node->GetAllPins()) // Not using GetAllNonOrphanPins on purpose since we want want to be able to reconstruct nodes that have non-orphan pins.
612     Если (Pin->Direction != EGPD_Input)
614       Переходит к следующей итерации — continue;
617     Перебор — for (const UEdGraphPin* ConnectedPin : FollowInputPinArray(*Pin))
619       Если (UCustomizableObjectNode* TypedNode = Cast<UCustomizableObjectNode>(ConnectedPin->GetOwningNode()))
621         Вызывает NodesToVisit.Add(TypedNode)
```

<a id="sym-519373"></a>

## FCustomizableObjectEditor::GetProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 629 · function

```
UProjectorParameter * FCustomizableObjectEditor::GetProjectorParameter()
```

AST · строки 629–632

```
631 Возвращает ProjectorParameter
```

<a id="sym-519374"></a>

## FCustomizableObjectEditor::GetCustomSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 635 · function

```
UCustomSettings * FCustomizableObjectEditor::GetCustomSettings()
```

AST · строки 635–638

```
637 Возвращает CustomSettings
```

<a id="sym-519375"></a>

## FCustomizableObjectEditor::HideGizmo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 641 · function

```
void FCustomizableObjectEditor::HideGizmo()
```

AST · строки 641–649

```
643 Вызывает HideGizmoProjectorNodeProjectorConstant()
644 Вызывает HideGizmoProjectorNodeProjectorParameter()
645 Вызывает HideGizmoProjectorParameter()
646 Вызывает HideGizmoClipMorph()
647 Вызывает HideGizmoClipMesh()
648 Вызывает HideGizmoLight()
```

<a id="sym-519376"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 652 · function

```
void FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant(UCustomizableObjectNodeProjectorConstant & Node)
```

AST · строки 652–713

```
654 Если (GizmoType != EGizmoType::NodeProjectorConstant)
656   Вызывает HideGizmo()
659 Записывает в GizmoType значение EGizmoType::NodeProjectorConstant
661 Вызывает SelectSingleNode(Node)
663 Объявляет — FProjectorTypeDelegate ProjectorTypeDelegate;
664 Вызывает ProjectorTypeDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::GetProjectorType)
666 Объявляет — FWidgetColorDelegate WidgetColorDelegate;
667 Вызывает WidgetColorDelegate.BindLambda([]() { return FColor::Red; })
669 Объявляет — FWidgetLocationDelegate WidgetLocationDelegate;
670 Вызывает WidgetLocationDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::GetProjectorPosition)
672 Объявляет — FOnWidgetLocationChangedDelegate OnWidgetLocationChangedDelegate;
673 Вызывает OnWidgetLocationChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::SetProjectorPosition)
675 Объявляет — FWidgetDirectionDelegate WidgetDirectionDelegate;
676 Вызывает WidgetDirectionDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::GetProjectorDirection)
678 Объявляет — FOnWidgetDirectionChangedDelegate OnWidgetDirectionChangedDelegate;
679 Вызывает OnWidgetDirectionChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::SetProjectorDirection)
681 Объявляет — FWidgetUpDelegate WidgetUpDelegate;
682 Вызывает WidgetUpDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::GetProjectorUp)
684 Объявляет — FOnWidgetUpChangedDelegate OnWidgetUpChangedDelegate;
685 Вызывает OnWidgetUpChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::SetProjectorUp)
687 Объявляет — FWidgetScaleDelegate WidgetScaleDelegate;
688 Вызывает WidgetScaleDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::GetProjectorScale)
690 Объявляет — FOnWidgetScaleChangedDelegate OnWidgetScaleChangedDelegate;
691 Вызывает OnWidgetScaleChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::SetProjectorScale)
693 Объявляет — FWidgetAngleDelegate WidgetAngleDelegate;
694 Вызывает WidgetAngleDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorConstant::GetProjectorAngle)
696 Объявляет — FWidgetTrackingStartedDelegate WidgetTrackingStartedDelegate;
697 Вызывает WidgetTrackingStartedDelegate.BindLambda([WeakNode = MakeWeakObjectPtr(&Node)]() { if (UCustomizableObjectNodeProjectorConstant* Node = WeakNode.Get()) { Node->Modify(); } })
705 Вызывает Viewport->ShowGizmoProjector(WidgetLocationDelegate, OnWidgetLocationChangedDelegate, WidgetDirectionDelegate, OnWidgetDirectionChangedDelegate, WidgetUpDelegate, OnWidgetUpChangedDelegate, WidgetScaleDelegate, OnWidgetScaleChangedDelegate, WidgetAngleDelegate, ProjectorTypeDelegate, WidgetColorDelegate, WidgetTrackingStartedDelegate)
```

<a id="sym-519377"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant::__anonc7782c610102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 667 · function

```
FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant::__anonc7782c610102()
```

Лямбда AST · строки 667–667

```
667 Захват лямбды — []
667 Возвращает FColor::Red
```

<a id="sym-519378"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant::__anonc7782c610202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 698 · function

```
FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant::__anonc7782c610202()
```

Лямбда AST · строки 698–703

```
697 Захват лямбды — [WeakNode = MakeWeakObjectPtr(&Node)]
699 Если (UCustomizableObjectNodeProjectorConstant* Node = WeakNode.Get())
701   Вызывает Node->Modify()
```

<a id="sym-519379"></a>

## FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 716 · function

```
void FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorConstant()
```

AST · строки 716–737

```
718 Если (GizmoType != EGizmoType::NodeProjectorConstant)
720   Завершает вызов без значения
723 Записывает в GizmoType значение EGizmoType::Hidden
725 Вызывает Viewport->HideGizmoProjector()
727 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
728 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( SelectedNodes ); NodeIt; ++NodeIt)
730   Объявляет — const UObject* Node = *NodeIt;
731   Если (Node->IsA<UCustomizableObjectNodeProjectorConstant>())
733     Вызывает GraphEditor->ClearSelectionSet()
734     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-519380"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 740 · function

```
void FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter(UCustomizableObjectNodeProjectorParameter & Node)
```

AST · строки 740–800

```
742 Если (GizmoType != EGizmoType::NodeProjectorParameter)
744   Вызывает HideGizmo()
745   Записывает в GizmoType значение EGizmoType::NodeProjectorParameter
748 Вызывает SelectSingleNode(Node)
750 Объявляет — FProjectorTypeDelegate ProjectorTypeDelegate;
751 Вызывает ProjectorTypeDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::GetProjectorType)
753 Объявляет — FWidgetColorDelegate WidgetColorDelegate;
754 Вызывает WidgetColorDelegate.BindLambda([]() { return FColor::Red; })
756 Объявляет — FWidgetLocationDelegate WidgetLocationDelegate;
757 Вызывает WidgetLocationDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultPosition)
759 Объявляет — FOnWidgetLocationChangedDelegate OnWidgetLocationChangedDelegate;
760 Вызывает OnWidgetLocationChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultPosition)
762 Объявляет — FWidgetDirectionDelegate WidgetDirectionDelegate;
763 Вызывает WidgetDirectionDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultDirection)
765 Объявляет — FOnWidgetDirectionChangedDelegate OnWidgetDirectionChangedDelegate;
766 Вызывает OnWidgetDirectionChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultDirection)
768 Объявляет — FWidgetUpDelegate WidgetUpDelegate;
769 Вызывает WidgetUpDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultUp)
771 Объявляет — FOnWidgetUpChangedDelegate OnWidgetUpChangedDelegate;
772 Вызывает OnWidgetUpChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultUp)
774 Объявляет — FWidgetScaleDelegate WidgetScaleDelegate;
775 Вызывает WidgetScaleDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultScale)
777 Объявляет — FOnWidgetScaleChangedDelegate OnWidgetScaleChangedDelegate;
778 Вызывает OnWidgetScaleChangedDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::SetProjectorDefaultScale)
780 Объявляет — FWidgetAngleDelegate WidgetAngleDelegate;
781 Вызывает WidgetAngleDelegate.BindUObject(&Node, &UCustomizableObjectNodeProjectorParameter::GetProjectorDefaultAngle)
783 Объявляет — FWidgetTrackingStartedDelegate WidgetTrackingStartedDelegate;
784 Вызывает WidgetTrackingStartedDelegate.BindLambda([WeakNode = MakeWeakObjectPtr(&Node)]() { if (UCustomizableObjectNodeProjectorParameter* Node = WeakNode.Get()) { Node->Modify(); } })
792 Вызывает Viewport->ShowGizmoProjector(WidgetLocationDelegate, OnWidgetLocationChangedDelegate, WidgetDirectionDelegate, OnWidgetDirectionChangedDelegate, WidgetUpDelegate, OnWidgetUpChangedDelegate, WidgetScaleDelegate, OnWidgetScaleChangedDelegate, WidgetAngleDelegate, ProjectorTypeDelegate, WidgetColorDelegate, WidgetTrackingStartedDelegate)
```

<a id="sym-519381"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter::__anonc7782c610302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 754 · function

```
FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter::__anonc7782c610302()
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — []
754 Возвращает FColor::Red
```

<a id="sym-519382"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter::__anonc7782c610402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 785 · function

```
FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter::__anonc7782c610402()
```

Лямбда AST · строки 785–790

```
784 Захват лямбды — [WeakNode = MakeWeakObjectPtr(&Node)]
786 Если (UCustomizableObjectNodeProjectorParameter* Node = WeakNode.Get())
788   Вызывает Node->Modify()
```

<a id="sym-519383"></a>

## FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 803 · function

```
void FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorParameter()
```

AST · строки 803–824

```
805 Если (GizmoType != EGizmoType::NodeProjectorParameter)
807   Завершает вызов без значения
810 Записывает в GizmoType значение EGizmoType::Hidden
812 Вызывает Viewport->HideGizmoProjector()
814 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
815 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( SelectedNodes ); NodeIt; ++NodeIt)
817   Объявляет — const UObject* Node = *NodeIt;
818   Если (Node->IsA<UCustomizableObjectNodeProjectorParameter>())
820     Вызывает GraphEditor->ClearSelectionSet()
821     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-519384"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 827 · function

```
void FCustomizableObjectEditor::ShowGizmoProjectorParameter(const FString & ParamName,int32 RangeIndex)
```

AST · строки 827–836

```
829 Если (GizmoType != EGizmoType::ProjectorParameter)
831   Вызывает HideGizmo()
832   Записывает в GizmoType значение EGizmoType::ProjectorParameter
835 Вызывает FCustomizableObjectInstanceEditor::ShowGizmoProjectorParameter(ParamName, RangeIndex, SharedThis(this), Viewport, CustomizableInstanceDetailsView, ProjectorParameter, PreviewInstance)
```

<a id="sym-519385"></a>

## FCustomizableObjectEditor::HideGizmoProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 839 · function

```
void FCustomizableObjectEditor::HideGizmoProjectorParameter()
```

AST · строки 839–849

```
841 Если (GizmoType != EGizmoType::ProjectorParameter)
843   Завершает вызов без значения
846 Записывает в GizmoType значение EGizmoType::Hidden
848 Вызывает FCustomizableObjectInstanceEditor::HideGizmoProjectorParameter(SharedThis(this), Viewport, CustomizableInstanceDetailsView)
```

<a id="sym-519386"></a>

## FCustomizableObjectEditor::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 852 · function

```
void FCustomizableObjectEditor::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & Node)
```

AST · строки 852–868

```
854 Если (Node.BoneName == FName())
856   Завершает вызов без значения
859 Если (GizmoType != EGizmoType::ClipMorph)
861   Вызывает HideGizmo()
862   Записывает в GizmoType значение EGizmoType::ClipMorph
865 Вызывает SelectSingleNode(Node)
867 Вызывает Viewport->ShowGizmoClipMorph(Node)
```

<a id="sym-519387"></a>

## FCustomizableObjectEditor::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 871 · function

```
void FCustomizableObjectEditor::HideGizmoClipMorph(bool bClearGraphSelectionSet)
```

AST · строки 871–895

```
873 Если (GizmoType != EGizmoType::ClipMorph)
875   Завершает вызов без значения
878 Записывает в GizmoType значение EGizmoType::Hidden
880 Вызывает Viewport->HideGizmoClipMorph()
882 Если (bClearGraphSelectionSet)
884   Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
885   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( SelectedNodes ); NodeIt; ++NodeIt)
887     Объявляет — const UObject* Node = *NodeIt;
888     Если (Node->IsA<UCustomizableObjectNodeModifierClipMorph>())
890       Вызывает GraphEditor->ClearSelectionSet()
891       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-519388"></a>

## FCustomizableObjectEditor::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 898 · function

```
void FCustomizableObjectEditor::ShowGizmoClipMesh(UCustomizableObjectNode & Node,FTransform * Transform,const UEdGraphPin & MeshPin)
```

AST · строки 898–966

```
900 Объявляет — UObject* ClipMesh = nullptr;
901 Объявляет — int32 LODIndex = 0;
902 Объявляет — int32 SectionIndex = 0;
903 Объявляет — int32 MaterialSlotIndex = 0;
906 Если (const UCONodeClipSkeletalMeshWithSkeletalMesh* ClipSkeletalMeshWithSkeletalMeshNode = Cast<UCONodeClipSkeletalMeshWithSkeletalMesh>(&Node))
908   Записывает в ClipMesh значение ClipSkeletalMeshWithSkeletalMeshNode->PreviewMesh
909   Записывает в LODIndex значение ClipSkeletalMeshWithSkeletalMeshNode->PreviewMeshLOD
910   Записывает в SectionIndex значение ClipSkeletalMeshWithSkeletalMeshNode->PreviewMeshSection
911   Записывает в MaterialSlotIndex значение ClipSkeletalMeshWithSkeletalMeshNode->PreviewMeshSection
915 Если (!ClipMesh)
917   Если (const UEdGraphPin* ConnectedPin = FollowInputPin(MeshPin))
919     Если (const UEdGraphNode* ConnectedNode = ConnectedPin->GetOwningNode())
921       Если (const UCustomizableObjectNodeStaticMesh* StaticMeshNode = Cast<UCustomizableObjectNodeStaticMesh>(ConnectedNode))
923         Записывает в ClipMesh значение UE::Mutable::Private::LoadObject(StaticMeshNode->GetMesh())
924         Вызывает StaticMeshNode->GetPinSection(*ConnectedPin, LODIndex, SectionIndex)
925         Записывает в MaterialSlotIndex значение SectionIndex
927       Иначе
927         Если (const UCustomizableObjectNodeSkeletalMesh* SkeletalMeshNode = Cast<UCustomizableObjectNodeSkeletalMesh>(ConnectedNode))
929           Записывает в ClipMesh значение UE::Mutable::Private::LoadObject(SkeletalMeshNode->GetMesh())
930           Вызывает SkeletalMeshNode->GetPinSection(*ConnectedPin, LODIndex, SectionIndex)
931           Записывает в MaterialSlotIndex значение SkeletalMeshNode->GetSkeletalMaterialIndexFor(*ConnectedPin)
933         Иначе
933           Если (const UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(ConnectedNode))
935             Записывает в ClipMesh значение TableNode->GetColumnDefaultAssetByType<UObject>(ConnectedPin)
937             Вызывает TableNode->GetPinLODAndSection(ConnectedPin, LODIndex, SectionIndex)
938             Записывает в MaterialSlotIndex значение SectionIndex
940             Если (TableNode->GetPinMeshType(ConnectedPin) == ETableMeshPinType::SKELETAL_MESH)
942               Записывает в MaterialSlotIndex значение TableNode->GetDefaultSkeletalMaterialIndexFor(*ConnectedPin)
949 Если (ClipMesh && LODIndex >= 0)
951   Если (GizmoType != EGizmoType::ClipMesh)
953     Вызывает HideGizmo()
954     Записывает в GizmoType значение EGizmoType::ClipMesh
957   Вызывает SelectSingleNode(Node)
959   Вызывает Viewport->ShowGizmoClipMesh(Node, Transform, *ClipMesh, LODIndex, SectionIndex, MaterialSlotIndex)
961 Иначе
964   Вызывает Viewport->HideGizmoClipMesh()
```

<a id="sym-519389"></a>

## FCustomizableObjectEditor::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 969 · function

```
void FCustomizableObjectEditor::HideGizmoClipMesh()
```

AST · строки 969–994

```
971 Если (GizmoType != EGizmoType::ClipMesh)
973   Завершает вызов без значения
976 Записывает в GizmoType значение EGizmoType::Hidden
978 Вызывает Viewport->HideGizmoClipMesh()
980 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
981 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt( SelectedNodes ); NodeIt; ++NodeIt)
983   Объявляет — const UObject* Node = *NodeIt;
984   Если (Node->IsA<UCustomizableObjectNodeModifierClipWithMesh>() || Node->IsA<UCustomizableObjectNodeModifierTransformInMesh>() || Node->IsA<UCONodeTransformInMesh>() || Node->IsA<UCONodeClipMeshWithMesh>() || Node->IsA<UCONodeClipSkeletalMeshWithSkeletalMesh>())
990     Вызывает GraphEditor->ClearSelectionSet()
991     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-519390"></a>

## FCustomizableObjectEditor::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 997 · function

```
void FCustomizableObjectEditor::ShowGizmoLight(ULightComponent & InSelectedLight)
```

AST · строки 997–1010

```
999 Если (GizmoType != EGizmoType::Light)
1001   Вызывает HideGizmo()
1002   Записывает в GizmoType значение EGizmoType::Light
1005 Вызывает CustomSettings->SetSelectedLight(&InSelectedLight)
1007 Вызывает Viewport->ShowGizmoLight(InSelectedLight)
1009 Вызывает CustomizableObjectEditorAdvancedPreviewSettings->Refresh()
```

<a id="sym-519391"></a>

## FCustomizableObjectEditor::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1013 · function

```
void FCustomizableObjectEditor::HideGizmoLight()
```

AST · строки 1013–1027

```
1015 Если (GizmoType != EGizmoType::Light)
1017   Завершает вызов без значения
1020 Записывает в GizmoType значение EGizmoType::Hidden
1022 Вызывает CustomSettings->SetSelectedLight(nullptr)
1024 Вызывает Viewport->HideGizmoLight()
1026 Вызывает CustomizableObjectEditorAdvancedPreviewSettings->Refresh()
```

<a id="sym-519392"></a>

## FCustomizableObjectEditor::GetEditorProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1030 · function

```
UCustomizableObjectEditorProperties * FCustomizableObjectEditor::GetEditorProperties()
```

AST · строки 1030–1033

```
1032 Возвращает EditorProperties
```

<a id="sym-519393"></a>

## FCustomizableObjectEditor::PostUndo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1036 · function

```
void FCustomizableObjectEditor::PostUndo(bool bSuccess)
```

AST · строки 1036–1056

```
1038 Вызывает FCustomizableObjectGraphEditorToolkit::PostUndo(bSuccess)
1040 Если (bSuccess)
1042   Если (ObjectDetailsView.IsValid())
1044     Вызывает ObjectDetailsView->RemoveInvalidObjects()
1047   Если (CustomizableInstanceDetailsView.IsValid())
1049     Вызывает CustomizableInstanceDetailsView->RemoveInvalidObjects()
1052   Вызывает CustomizableObject->MarkPackageDirty()
1054   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-519394"></a>

## FCustomizableObjectEditor::GetDocumentationLink

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1059 · function

```
FString FCustomizableObjectEditor::GetDocumentationLink() const
```

AST · строки 1059–1062

```
1061 Возвращает DocumentationURL
```

<a id="sym-519395"></a>

## FCustomizableObjectEditor::ExtendToolbar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1065 · function

```
void FCustomizableObjectEditor::ExtendToolbar()
```

AST · строки 1065–1104

```
1067 Объявляет — TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
1069 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FCustomizableObjectEditor* Editor, TSharedPtr<FUICommandList> CommandList) { ToolbarBuilder.BeginSection("Compilation"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().Compile); ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().CompileOnlySelected); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectEditor::GenerateCompileOptionsMenuContent, CommandList.ToSharedRef()), LOCTEXT("Compile_Options_Label", "Compile Options"), LOCTEXT("Compile_Options_Tooltip", "Change Compile Options"), TAttribute<FSlateIcon>(), true); ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Information"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().TextureAnalyzer); ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().PerformanceAnalyzer); ToolbarBuilder.EndSection(); } }
1092 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
1094 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this, CommandList))
1100 Вызывает AddToolbarExtender(ToolbarExtender)
1102 Объявляет — ICustomizableObjectEditorModule* CustomizableObjectEditorModule = &FModuleManager::LoadModuleChecked<ICustomizableObjectEditorModule>("CustomizableObjectEditor");
1103 Вызывает AddToolbarExtender(CustomizableObjectEditorModule->GetCustomizableObjectEditorToolBarExtensibilityManager()->GetAllExtenders())
```

<a id="sym-519396"></a>

## FCustomizableObjectEditor::ExtendToolbar::Local::FillToolbar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1071 · function

```
void FCustomizableObjectEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FCustomizableObjectEditor * Editor,TSharedPtr<FUICommandList> CommandList)
```

AST · строки 1071–1089

```
1073 Вызывает ToolbarBuilder.BeginSection("Compilation")
1074 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().Compile)
1075 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().CompileOnlySelected)
1076 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectEditor::GenerateCompileOptionsMenuContent, CommandList.ToSharedRef()), LOCTEXT("Compile_Options_Label", "Compile Options"), LOCTEXT("Compile_Options_Tooltip", "Change Compile Options"), TAttribute<FSlateIcon>(), true)
1083 Вызывает ToolbarBuilder.EndSection()
1085 Вызывает ToolbarBuilder.BeginSection("Information")
1086 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().TextureAnalyzer)
1087 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectEditorCommands::Get().PerformanceAnalyzer)
1088 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-519397"></a>

## FCustomizableObjectEditor::GenerateCompileOptionsMenuContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1107 · function

```
TSharedRef<SWidget> FCustomizableObjectEditor::GenerateCompileOptionsMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 1107–1251

```
1109 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
1110 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
1113 Вызывает MenuBuilder.BeginSection("ResetCompileOptions")
1115 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorCommands::Get().ResetCompileOptions)
1117 Вызывает MenuBuilder.EndSection()
1119 Если (!CustomizableObject)
1121   Возвращает MenuBuilder.MakeWidget()
1124 Вызывает MenuBuilder.BeginSection("Optimization", LOCTEXT("MutableCompileOptimizationHeading", "Optimization"))
1127 Вызывает CompileOptimizationStrings.Empty()
1128 Вызывает CompileOptimizationStrings.Add(MakeShareable(new FString(LOCTEXT("OptimizationNone", "None (Disable texture streaming)").ToString())))
1129 Вызывает CompileOptimizationStrings.Add(MakeShareable(new FString(LOCTEXT("OptimizationMin", "Minimal").ToString())))
1130 Вызывает CompileOptimizationStrings.Add(MakeShareable(new FString(LOCTEXT("OptimizationMax", "Maximum").ToString())))
1131 Вызывает check(CompileOptimizationStrings.Num() == UE_MUTABLE_MAX_OPTIMIZATION + 1)
1133 Если (CustomizableObject)
1135   Объявляет — int32 SelectedOptimization = FMath::Clamp(CustomizableObject->GetPrivate()->OptimizationLevel, 0, CompileOptimizationStrings.Num() - 1);
1136   Записывает в CompileOptimizationCombo значение SNew(STextComboBox) .OptionsSource(&CompileOptimizationStrings) .InitiallySelectedItem(CompileOptimizationStrings[SelectedOptimization]) .OnSelectionChanged(this, &FCustomizableObjectEditor::OnChangeCompileOptimizationLevel)
1143   Вызывает MenuBuilder.AddWidget(CompileOptimizationCombo.ToSharedRef(), LOCTEXT("MutableCompileOptimizationLevel", "Optimization Level"))
1147 Вызывает CompileTextureCompressionStrings.Empty()
1148 Вызывает CompileTextureCompressionStrings.Add(MakeShareable(new FString(LOCTEXT("MutableTextureCompressionNone", "None").ToString())))
1149 Вызывает CompileTextureCompressionStrings.Add(MakeShareable(new FString(LOCTEXT("MutableTextureCompressionFast", "Fast").ToString())))
1150 Вызывает CompileTextureCompressionStrings.Add(MakeShareable(new FString(LOCTEXT("MutableTextureCompressionHighQuality", "High Quality").ToString())))
1152 Объявляет — int32 SelectedCompression = FMath::Clamp(int32(CustomizableObject->GetPrivate()->TextureCompression), 0, CompileTextureCompressionStrings.Num() - 1);
1153 Записывает в CompileTextureCompressionCombo значение SNew(STextComboBox) .OptionsSource(&CompileTextureCompressionStrings) .InitiallySelectedItem(CompileTextureCompressionStrings[SelectedCompression]) .OnSelectionChanged(this, &FCustomizableObjectEditor::OnChangeCompileTextureCompressionType)
1160 Вызывает MenuBuilder.AddWidget(CompileTextureCompressionCombo.ToSharedRef(), LOCTEXT("MutableCompileTextureCompressionType", "Texture Compression"))
1164 Вызывает MenuBuilder.EndSection()
1166 Вызывает MenuBuilder.BeginSection("Packaging", LOCTEXT("MutableCompilePackagingHeading", "Packaging"))
1168 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorCommands::Get().UpdateCookDataDistributionId)
1171 Объявляет — TArray<SNumericDropDown<float>::FNamedValue> EmbeddedOptions;
1172 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(0, FText::FromString(TEXT("0")), FText::FromString(TEXT("Disabled"))))
1173 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(16, FText::FromString(TEXT("16")), FText::FromString(TEXT("16"))))
1174 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(64, FText::FromString(TEXT("64")), FText::FromString(TEXT("64"))))
1175 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(256, FText::FromString(TEXT("256")), FText::FromString(TEXT("256"))))
1176 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(512, FText::FromString(TEXT("512")), FText::FromString(TEXT("512"))))
1177 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(1024, FText::FromString(TEXT("1024")), FText::FromString(TEXT("1024"))))
1178 Вызывает EmbeddedOptions.Add(SNumericDropDown<float>::FNamedValue(4096, FText::FromString(TEXT("4096")), FText::FromString(TEXT("4096"))))
1180 Записывает в EmbeddedDataLimitCombo значение SNew(SNumericDropDown<float>) .DropDownValues(EmbeddedOptions) .Value_Lambda([this]() { return CustomizableObject ? float(CustomizableObject->GetPrivate()->EmbeddedDataBytesLimit) : 0.0f; }) .OnValueChanged_Lambda([this](float Value) { if (CustomizableObject) { CustomizableObject->GetPrivate()->EmbeddedDataBytesLimit = uint64(Value); CustomizableObject->Modify(); } })
1194 Вызывает MenuBuilder.AddWidget(EmbeddedDataLimitCombo.ToSharedRef(), LOCTEXT("MutableCompileEmbeddedLimit", "Embedded Data Limit (Bytes)"))
1196 Вызывает MenuBuilder.EndSection()
1199 Вызывает MenuBuilder.BeginSection("Debugger", LOCTEXT("MutableDebugger", "Debugger"))
1202 Вызывает TargetPlatformNames.Empty()
1204 Если (ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager())
1206   Объявляет — const ITargetPlatform* CurrentPlatform = TargetPlatformManager->GetRunningTargetPlatform();
1207   Перебор — for (const ITargetPlatform* Platform : TargetPlatformManager->GetTargetPlatforms())
1209     Объявляет — const TSharedPtr<FString> ThisPlatform = MakeShareable(new FString(Platform->PlatformName()));
1210     Вызывает TargetPlatformNames.Add(ThisPlatform)
1212     Если (Platform == CurrentPlatform)
1214       Записывает в DebugTargetPlatformName значение ThisPlatform
1219 Объявляет — TSharedRef<STextComboBox> DebugPlatformCombo = SNew(STextComboBox) .OptionsSource(&TargetPlatformNames) .InitiallySelectedItem(DebugTargetPlatformName) .OnSelectionChanged(this, &FCustomizableObjectEditor::OnChangeDebugPlatform);
1224 Вызывает MenuBuilder.AddWidget(DebugPlatformCombo, LOCTEXT("MutableDebugPlatform", "Target Platform"))
1226 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ForceLargeLODBias", "Force a large texture LODBias."), LOCTEXT("ForceLargeLODBiasTooltip", "This is useful to test compilation of special cook modes."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { bDebugForceLargeLODBias = !bDebugForceLargeLODBias; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bDebugForceLargeLODBias; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1238 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorCommands::Get().GraphViewer)
1239 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorCommands::Get().CodeViewer)
1241 Вызывает MenuBuilder.EndSection()
1243 Вызывает MenuBuilder.BeginSection("References", LOCTEXT("References", "References"))
1245 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorCommands::Get().CompileGatherReferences)
1246 Вызывает MenuBuilder.AddMenuEntry(FCustomizableObjectEditorCommands::Get().ClearGatheredReferences)
1248 Вызывает MenuBuilder.EndSection()
1250 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-519398"></a>

## FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1183 · function

```
FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610502()
```

Лямбда AST · строки 1183–1185

```
1182 Захват лямбды — [this]
1184 Возвращает CustomizableObject ? float(CustomizableObject->GetPrivate()->EmbeddedDataBytesLimit) : 0.0f
```

<a id="sym-519399"></a>

## FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1187 · function

```
FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610602(float Value)
```

Лямбда AST · строки 1187–1193

```
1186 Захват лямбды — [this]
1188 Если (CustomizableObject)
1190   Записывает в CustomizableObject->GetPrivate()->EmbeddedDataBytesLimit значение uint64(Value)
1191   Вызывает CustomizableObject->Modify()
```

<a id="sym-519400"></a>

## FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1231 · function

```
FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610702()
```

Лямбда AST · строки 1231–1231

```
1231 Захват лямбды — [this]
1231 Записывает в bDebugForceLargeLODBias значение !bDebugForceLargeLODBias
```

<a id="sym-519401"></a>

## FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1233 · function

```
FCustomizableObjectEditor::GenerateCompileOptionsMenuContent::__anonc7782c610802()
```

Лямбда AST · строки 1233–1233

```
1233 Захват лямбды — [this]
1233 Возвращает bDebugForceLargeLODBias
```

<a id="sym-519402"></a>

## FCustomizableObjectEditor::GetToolkitName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1254 · function

```
FText FCustomizableObjectEditor::GetToolkitName() const
```

AST · строки 1254–1257

```
1256 Возвращает FText::FromString(GetEditingObject()->GetName())
```

<a id="sym-519403"></a>

## FCustomizableObjectEditor::GetWorldCentricTabPrefix

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1260 · function

```
FString FCustomizableObjectEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1260–1263

```
1262 Возвращает LOCTEXT( "WorldCentricTabPrefix", "CustomizableObject " ).ToString()
```

<a id="sym-519404"></a>

## FCustomizableObjectEditor::GetWorldCentricTabColorScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1266 · function

```
FLinearColor FCustomizableObjectEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.3f, 0.2f, 0.5f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1266–1269

```
1268 Возвращает FLinearColor( 0.3f, 0.2f, 0.5f, 0.5f )
```

<a id="sym-519405"></a>

## FCustomizableObjectEditor::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1272 · function

```
UCustomizableObject * FCustomizableObjectEditor::GetCustomizableObject()
```

AST · строки 1272–1275

```
1274 Возвращает CustomizableObject
```

<a id="sym-519406"></a>

## FCustomizableObjectEditor::RefreshTool

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1278 · function

```
void FCustomizableObjectEditor::RefreshTool()
```

AST · строки 1278–1284

```
1280 Если (ViewportClient)
1282   Вызывает ViewportClient->Invalidate()
```

<a id="sym-519407"></a>

## FCustomizableObjectEditor::GetViewport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1287 · function

```
TSharedPtr<SCustomizableObjectEditorViewportTabBody> FCustomizableObjectEditor::GetViewport()
```

AST · строки 1287–1290

```
1289 Возвращает Viewport
```

<a id="sym-519408"></a>

## FCustomizableObjectEditor::OnObjectPropertySelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1293 · function

```
void FCustomizableObjectEditor::OnObjectPropertySelectionChanged(FProperty * InProperty)
```

AST · строки 1293–1301

```
1295 Вызывает CustomizableObject->PostEditChange()
1297 Если (ViewportClient)
1299   Вызывает ViewportClient->Invalidate()
```

<a id="sym-519409"></a>

## FCustomizableObjectEditor::OnInstancePropertySelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1304 · function

```
void FCustomizableObjectEditor::OnInstancePropertySelectionChanged(FProperty * InProperty)
```

AST · строки 1304–1310

```
1306 Если (ViewportClient)
1308   Вызывает ViewportClient->Invalidate()
```

<a id="sym-519410"></a>

## FCustomizableObjectEditor::OnObjectModified

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1313 · function

```
void FCustomizableObjectEditor::OnObjectModified(UObject * Object)
```

AST · строки 1313–1340

```
1315 Если (const UCustomizableObjectInstance* Instance = Cast<UCustomizableObjectInstance>(Object); !Instance)
1318   Если (UCustomizableObject* AuxCustomizableObject = Cast<UCustomizableObject>(Object))
1320     Вызывает AuxCustomizableObject->GetPrivate()->UpdateVersionId()
1322   Иначе
1322     Если (UCustomizableObjectNode* Node = Cast<UCustomizableObjectNode>(Object))
1324       Если (UCustomizableObjectGraph* Graph = Cast<UCustomizableObjectGraph>(Node->GetOuter()))
1326         Если (UCustomizableObject* AuxOuterCustomizableObject = Cast<UCustomizableObject>(Graph->GetOuter()))
1328           Вызывает AuxOuterCustomizableObject->GetPrivate()->UpdateVersionId()
1332     Иначе
1332       Если (UCustomizableObjectGraph* Graph = Cast<UCustomizableObjectGraph>(Object))
1334         Если (UCustomizableObject* AuxOuterCustomizableObject = Cast<UCustomizableObject>(Graph->GetOuter()))
1336           Вызывает AuxOuterCustomizableObject->GetPrivate()->UpdateVersionId()
```

<a id="sym-519411"></a>

## FCustomizableObjectEditor::CompileObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1343 · function

```
void FCustomizableObjectEditor::CompileObject(bool bOnlySelectedParameters,bool bGatherReferences)
```

AST · строки 1343–1377

```
1346 Вызывает Viewport->SetDrawDefaultUVMaterial()
1348 Если (CustomizableObject->GetPrivate()->Status.Get() == FCustomizableObjectStatus::EState::Loading)
1350   Объявляет — FNotificationInfo Info(LOCTEXT("CustomizableObjectCompileTryLater", "Please wait until Customizable Object is loaded"));
1351   Записывает в Info.bFireAndForget значение true
1352   Записывает в Info.bUseThrobber значение true
1353   Записывает в Info.FadeOutDuration значение 1.0f
1354   Записывает в Info.ExpireDuration значение 2.0f
1355   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1356   Завершает вызов без значения
1359 Если (!CustomizableObject->GetPrivate()->GetSource())
1361   Завершает вызов без значения
1364 Объявляет — TSharedRef<FCompilationRequest> CompileRequest = MakeShared<FCompilationRequest>(*CustomizableObject);
1365 Записывает в CompileRequest->bSilentCompilation значение false
1366 Записывает в CompileRequest->Options.bGatherReferences значение bGatherReferences
1368 Если (bOnlySelectedParameters)
1370   Записывает в CompileRequest->Options.ParamNamesToSelectedOptions значение GetCompileOnlySelectedParameters(*GetPreviewInstance())
1374 Вызывает GetTabManager()->TryInvokeTab(FCustomizableObjectEditor::StatsTabId)
1376 Вызывает ICustomizableObjectEditorModulePrivate::GetChecked().EnqueueCompileRequest(CompileRequest)
```

<a id="sym-519412"></a>

## GetTargetPlatform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1380 · function

```
const ITargetPlatform * GetTargetPlatform(const TSharedPtr<FString> & TargetPlatformName)
```

AST · строки 1380–1397

```
1382 Объявляет — ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager();
1383 Если (!TargetPlatformManager)
1385   Возвращает nullptr
1388 Перебор — for (const ITargetPlatform* Platform : TargetPlatformManager->GetTargetPlatforms())
1390   Если (*TargetPlatformName.Get() == Platform->PlatformName())
1392     Возвращает Platform
1396 Возвращает nullptr
```

<a id="sym-519413"></a>

## FCustomizableObjectEditor::DebuggerCompile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1400 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> FCustomizableObjectEditor::DebuggerCompile(TSharedPtr<UE::Mutable::Private::FModel> & Model,TArray<TSoftObjectPtr<const UTexture>> & RuntimeTextures,TArray<FMutableSourceTextureData> & CompilerTextures,TArray<TSoftObjectPtr<const UStreamableRenderAsset>> & RuntimeMeshes,TArray<FMutableSourceMeshData> & CompilerMeshes) const
```

AST · строки 1400–1466

```
1406 Объявляет — FCompilationOptions CompileOptions = GetCompilationOptions(*CustomizableObject);
1407 Записывает в CompileOptions.TargetPlatform значение GetTargetPlatform(DebugTargetPlatformName)
1408 Записывает в CompileOptions.bForceLargeLODBias значение bDebugForceLargeLODBias
1410 Если (CompileOptions.bForceLargeLODBias)
1413   Объявляет — constexpr int32 MaxBias = 15;
1414   Цикл — for (int32 Bias = 0; Bias < MaxBias; ++Bias)
1416     Записывает в CompileOptions.DebugBias значение Bias
1418     Объявляет — TSharedRef<FCustomizableObjectCompiler> Compiler = MakeShared<FCustomizableObjectCompiler>();
1419     Вызывает RuntimeTextures.Empty()
1420     Вызывает CompilerTextures.Empty()
1421     Вызывает RuntimeMeshes.Empty()
1422     Вызывает CompilerMeshes.Empty()
1423     Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> RootNode = Compiler->Export(CustomizableObject, CompileOptions, RuntimeTextures, CompilerTextures, RuntimeMeshes, CompilerMeshes);
1424     Если (!RootNode)
1427       Вызывает ensure(false)
1428       Возвращает nullptr
1432     Объявляет — TSharedPtr<FCustomizableObjectCompileRunnable> CompileTask = MakeShareable(new FCustomizableObjectCompileRunnable(RootNode, Compiler));
1433     Записывает в CompileTask->Options значение CompileOptions
1434     Записывает в CompileTask->ReferencedTextures значение CompilerTextures
1435     Записывает в CompileTask->ReferencedMeshes значение CompilerMeshes
1436     Вызывает CompileTask->Init()
1437     Вызывает CompileTask->Run()
1442 Объявляет — TSharedRef<FCustomizableObjectCompiler> Compiler = MakeShared<FCustomizableObjectCompiler>();
1443 Вызывает RuntimeTextures.Empty()
1444 Вызывает CompilerTextures.Empty()
1445 Вызывает RuntimeMeshes.Empty()
1446 Вызывает CompilerMeshes.Empty()
1447 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> RootNode = Compiler->Export(CustomizableObject, CompileOptions, RuntimeTextures, CompilerTextures, RuntimeMeshes, CompilerMeshes);
1448 Если (!RootNode)
1451   Вызывает ensure(false)
1452   Возвращает nullptr
1456 Объявляет — TSharedPtr<FCustomizableObjectCompileRunnable> CompileTask = MakeShareable(new FCustomizableObjectCompileRunnable(RootNode, Compiler));
1457 Записывает в CompileTask->Options значение CompileOptions
1458 Записывает в CompileTask->ReferencedTextures значение CompilerTextures
1459 Записывает в CompileTask->ReferencedMeshes значение CompilerMeshes
1460 Вызывает CompileTask->Init()
1461 Вызывает CompileTask->Run()
1463 Записывает в Model значение CompileTask->Model
1465 Возвращает RootNode
```

<a id="sym-519414"></a>

## FCustomizableObjectEditor::GraphViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1469 · function

```
void FCustomizableObjectEditor::GraphViewer() const
```

AST · строки 1469–1499

```
1471 Объявляет — TSharedPtr<UE::Mutable::Private::FModel> Model;
1472 Объявляет — TArray<TSoftObjectPtr<const UTexture>> RuntimeTextures;
1473 Объявляет — TArray<FMutableSourceTextureData> CompilerTextures;
1474 Объявляет — TArray<TSoftObjectPtr<const UStreamableRenderAsset>> RuntimeMeshes;
1475 Объявляет — TArray<FMutableSourceMeshData> CompilerMeshes;
1477 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> RootNode = DebuggerCompile(Model, RuntimeTextures, CompilerTextures, RuntimeMeshes, CompilerMeshes);
1479 Если (!RootNode)
1481   Объявляет — FNotificationInfo Info(LOCTEXT("GraphViewerError", "Unable to open Graph Viewer: No root node"));
1482   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1484   Завершает вызов без значения
1487 Объявляет — const TSharedPtr<SDockTab> NewMutableObjectTab = SNew(SDockTab) .Label(LOCTEXT("GraphViewer", "Graph Viewer")) [ SNew(SMutableGraphViewer, RootNode) .ReferencedRuntimeTextures(RuntimeTextures) .ReferencedCompileTextures(CompilerTextures) .ReferencedRuntimeMeshes(RuntimeMeshes) .ReferencedCompileMeshes(CompilerMeshes) ];
1498 Вызывает TabManager->InsertNewDocumentTab(GraphTabId, FTabManager::ESearchPreference::PreferLiveTab, NewMutableObjectTab.ToSharedRef())
```

<a id="sym-519415"></a>

## FCustomizableObjectEditor::CodeViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1502 · function

```
void FCustomizableObjectEditor::CodeViewer() const
```

AST · строки 1502–1531

```
1504 Объявляет — TSharedPtr<UE::Mutable::Private::FModel> Model;
1505 Объявляет — TArray<TSoftObjectPtr<const UTexture>> RuntimeTextures;
1506 Объявляет — TArray<FMutableSourceTextureData> CompilerTextures;
1507 Объявляет — TArray<TSoftObjectPtr<const UStreamableRenderAsset>> RuntimeMeshes;
1508 Объявляет — TArray<FMutableSourceMeshData> CompilerMeshes;
1510 Вызывает DebuggerCompile(Model, RuntimeTextures, CompilerTextures, RuntimeMeshes, CompilerMeshes)
1512 Если (!Model)
1514   Объявляет — FNotificationInfo Info(LOCTEXT("CodeViewerError", "Unable to open Code Viewer: No model"));
1515   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1517   Завершает вызов без значения
1520 Объявляет — TSharedPtr<FUnrealMutableResourceProvider> ExternalResourceProvider = MakeShared<FUnrealMutableResourceProvider>();
1522 Объявляет — const TSharedPtr<SDockTab> NewMutableObjectTab = SNew(SDockTab) .Label(LOCTEXT("CodeViewer", "Code Viewer")) [ SNew(SMutableCodeViewer, *CustomizableObject, *PreviewInstance, Model) .ExternalResourceProvider(ExternalResourceProvider) ];
1530 Вызывает TabManager->InsertNewDocumentTab(GraphTabId, FTabManager::ESearchPreference::PreferLiveTab, NewMutableObjectTab.ToSharedRef())
```

<a id="sym-519416"></a>

## FCustomizableObjectEditor::UpdateCookDataDistributionId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1534 · function

```
void FCustomizableObjectEditor::UpdateCookDataDistributionId()
```

AST · строки 1534–1538

```
1536 Вызывает CustomizableObject->GetPrivate()->UpdateDataDistributionId()
1537 Вызывает CustomizableObject->Modify()
```

<a id="sym-519417"></a>

## FCustomizableObjectEditor::ClearGatheredReferences

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1541 · function

```
void FCustomizableObjectEditor::ClearGatheredReferences()
```

AST · строки 1541–1545

```
1543 Записывает в CustomizableObject->GetPrivate()->ReferencedObjects значение {}
1544 Вызывает CustomizableObject->Modify()
```

<a id="sym-519418"></a>

## FCustomizableObjectEditor::ResetCompileOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1548 · function

```
void FCustomizableObjectEditor::ResetCompileOptions()
```

AST · строки 1548–1557

```
1550 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetCompilationOptionsTransaction", "Reset Compilation Options"));
1551 Вызывает CustomizableObject->Modify()
1553 Объявляет — UCustomizableObjectPrivate* DefaultObject = Cast<UCustomizableObjectPrivate>(CustomizableObject->GetPrivate()->StaticClass()->GetDefaultObject());
1554 Записывает в CustomizableObject->GetPrivate()->OptimizationLevel значение DefaultObject->OptimizationLevel
1555 Записывает в CustomizableObject->GetPrivate()->TextureCompression значение DefaultObject->TextureCompression
1556 Записывает в CustomizableObject->GetPrivate()->EmbeddedDataBytesLimit значение DefaultObject->EmbeddedDataBytesLimit
```

<a id="sym-519419"></a>

## FCustomizableObjectEditor::OnChangeCompileOptimizationLevel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1559 · function

```
void FCustomizableObjectEditor::OnChangeCompileOptimizationLevel(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 1559–1564

```
1561 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangedOptimizationLevelTransaction", "Changed Optimization Level"));
1562 Вызывает CustomizableObject->Modify()
1563 Записывает в CustomizableObject->GetPrivate()->OptimizationLevel значение CompileOptimizationStrings.Find(NewSelection)
```

<a id="sym-519420"></a>

## FCustomizableObjectEditor::OnChangeCompileTextureCompressionType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1567 · function

```
void FCustomizableObjectEditor::OnChangeCompileTextureCompressionType(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

AST · строки 1567–1572

```
1569 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangedTextureCompressionTransaction", "Changed Texture Compression Type"));
1570 Вызывает CustomizableObject->Modify()
1571 Записывает в CustomizableObject->GetPrivate()->TextureCompression значение ECustomizableObjectTextureCompression(CompileTextureCompressionStrings.Find(NewSelection))
```

<a id="sym-519421"></a>

## FCustomizableObjectEditor::SaveAsset_Execute

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1575 · function

```
void FCustomizableObjectEditor::SaveAsset_Execute()
```

AST · строки 1575–1586

```
1577 Объявляет — UPackage* Package = CustomizableObject->GetOutermost();
1579 Если (Package)
1581   Объявляет — TArray<UPackage*> PackagesToSave;
1582   Вызывает PackagesToSave.Add(Package)
1584   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
```

<a id="sym-519422"></a>

## FCustomizableObjectEditor::OnSelectedGraphNodesChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1589 · function

```
void FCustomizableObjectEditor::OnSelectedGraphNodesChanged(const FGraphPanelSelectionSet & NewSelection)
```

AST · строки 1589–1701

```
1591 Объявляет — TArray<UObject*> Objects;
1592 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(NewSelection); It; ++It)
1594   Вызывает Objects.Add(*It)
1598 Если (PreviouslySelectedNodeWithPreview)
1600   Вызывает check(PreviewMeshChangedDelegateHandle.IsValid())
1601   Вызывает PreviouslySelectedNodeWithPreview->PreviewMeshChangedDelegate.Remove(PreviewMeshChangedDelegateHandle)
1603   Записывает в PreviouslySelectedNodeWithPreview значение nullptr
1607 Если (ObjectDetailsView.IsValid())
1609   Если (Objects.Num())
1611     Вызывает ObjectDetailsView->SetObjects(Objects)
1613   Иначе
1615     Вызывает ObjectDetailsView->SetObject(CustomizableObject)
1619 Если (!bRecursionGuard)
1621   Объявляет — TGuardValue<bool> RecursionGuard(bRecursionGuard, true);
1623   Если (Objects.Num() != 1)
1625     Вызывает HideGizmoClipMorph()
1626     Вызывает HideGizmoClipMesh()
1627     Вызывает HideGizmoProjectorNodeProjectorConstant()
1628     Вызывает HideGizmoProjectorNodeProjectorParameter()
1630     Перебор — for (UObject* Object : Objects) // Reselect the multiple selection. Clearly showing gizmos when selecting a node is a really bad idea. Remove on MTBL-1684
1632       Вызывает GraphEditor->SetNodeSelection(Cast<UEdGraphNode>(Object), true)
1635     Завершает вызов без значения
1638   Если (UCustomizableObjectNodeModifierClipMorph* NodeModifierClipMorph = Cast<UCustomizableObjectNodeModifierClipMorph>(Objects[0]))
1640     Вызывает ShowGizmoClipMorph(*NodeModifierClipMorph)
1642   Иначе
1642     Если (UCustomizableObjectNodeModifierClipWithMesh* NodeModifierClipWithMesh = Cast<UCustomizableObjectNodeModifierClipWithMesh>(Objects[0]))
1644       Если (const UEdGraphPin* Pin = NodeModifierClipWithMesh->GetClipMeshPin())
1646         Вызывает ShowGizmoClipMesh(*NodeModifierClipWithMesh, &NodeModifierClipWithMesh->Transform, *Pin)
1649     Иначе
1649       Если (UCONodeClipMeshWithMesh* NodeClipMeshWithMesh = Cast<UCONodeClipMeshWithMesh>(Objects[0]))
1651         Если (const UEdGraphPin* CLipMeshPin = NodeClipMeshWithMesh->ClipMeshPin.Get())
1653           Вызывает ShowGizmoClipMesh(*NodeClipMeshWithMesh, &NodeClipMeshWithMesh->Transform, *CLipMeshPin)
1656       Иначе
1656         Если (UCONodeClipSkeletalMeshWithSkeletalMesh* NodeClipSkeletalMeshWithSkeletalMesh = Cast<UCONodeClipSkeletalMeshWithSkeletalMesh>(Objects[0]))
1658           Если (const UEdGraphPin* CLipSkeletalMeshPin = NodeClipSkeletalMeshWithSkeletalMesh->ClipSkeletalMeshPin.Get())
1660             Вызывает ShowGizmoClipMesh(*NodeClipSkeletalMeshWithSkeletalMesh, &NodeClipSkeletalMeshWithSkeletalMesh->Transform, *CLipSkeletalMeshPin)
1663             Записывает в PreviewMeshChangedDelegateHandle значение NodeClipSkeletalMeshWithSkeletalMesh->PreviewMeshChangedDelegate.AddSP(this, &FCustomizableObjectEditor::ShowGizmoClipMesh)
1668             Записывает в PreviouslySelectedNodeWithPreview значение TStrongObjectPtr<UCONodeClipSkeletalMeshWithSkeletalMesh>(NodeClipSkeletalMeshWithSkeletalMesh)
1671         Иначе
1671           Если (UCustomizableObjectNodeModifierTransformInMesh* NodeModifierTransformInMesh = Cast<UCustomizableObjectNodeModifierTransformInMesh>(Objects[0]))
1673             Если (const UEdGraphPin* Pin = NodeModifierTransformInMesh->BoundingMeshPin.Get())
1675               Вызывает ShowGizmoClipMesh(*NodeModifierTransformInMesh, &NodeModifierTransformInMesh->BoundingMeshTransform, *Pin)
1678           Иначе
1678             Если (UCONodeTransformInMesh* NodeTransformInMesh = Cast<UCONodeTransformInMesh>(Objects[0]))
1680               Если (const UEdGraphPin* Pin = NodeTransformInMesh->BoundingMeshPin.Get())
1682                 Вызывает ShowGizmoClipMesh(*NodeTransformInMesh, &NodeTransformInMesh->BoundingMeshTransform, *Pin)
1685             Иначе
1685               Если (UCustomizableObjectNodeProjectorConstant* NodeProjectorConstant = Cast<UCustomizableObjectNodeProjectorConstant>(Objects[0]))
1687                 Вызывает ShowGizmoProjectorNodeProjectorConstant(*NodeProjectorConstant)
1689               Иначе
1689                 Если (UCustomizableObjectNodeProjectorParameter* NodeProjectorParameter = Cast<UCustomizableObjectNodeProjectorParameter>(Objects[0]))
1691                   Вызывает ShowGizmoProjectorNodeProjectorParameter(*NodeProjectorParameter)
1693                 Иначе
1695                   Вызывает HideGizmoClipMorph()
1696                   Вызывает HideGizmoClipMesh()
1697                   Вызывает HideGizmoProjectorNodeProjectorParameter()
1698                   Вызывает HideGizmoProjectorNodeProjectorConstant()
```

<a id="sym-519423"></a>

## FCustomizableObjectEditor::NotifyPostChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1704 · function

```
void FCustomizableObjectEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 1704–1720

```
1707 Объявляет — const UObject* OuterObject = PropertyThatChanged->GetOwner<UObject>();
1708 Объявляет — const UClass* OuterClass = Cast<UClass>(OuterObject);
1709 Если (OuterClass && OuterClass->IsChildOf(UCustomizableObjectNode::StaticClass()))
1711   Объявляет — FPropertyChangedEvent Event(PropertyThatChanged);
1712   Вызывает CustomizableObject->GetPrivate()->GetSource()->PostEditChangeProperty(Event)
1713   Вызывает CustomizableObject->PostEditChangeProperty(Event)
1715   Если (GraphEditor.IsValid())
1717     Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-519424"></a>

## FCustomizableObjectEditor::GetAdvancedPreviewSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1723 · function

```
TSharedPtr<SCustomizableObjectEditorAdvancedPreviewSettings> FCustomizableObjectEditor::GetAdvancedPreviewSettings()
```

AST · строки 1723–1726

```
1725 Возвращает CustomizableObjectEditorAdvancedPreviewSettings
```

<a id="sym-519425"></a>

## FCustomizableObjectEditor::ShowLightingSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1729 · function

```
bool FCustomizableObjectEditor::ShowLightingSettings()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1729–1732

```
1731 Возвращает false
```

<a id="sym-519426"></a>

## FCustomizableObjectEditor::ShowProfileManagementOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1735 · function

```
bool FCustomizableObjectEditor::ShowProfileManagementOptions()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1735–1738

```
1737 Возвращает true
```

<a id="sym-519427"></a>

## FCustomizableObjectEditor::GetObjectBeingEdited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1741 · function

```
const UObject * FCustomizableObjectEditor::GetObjectBeingEdited()
```

AST · строки 1741–1746

```
1743 Вызывает check(GetObjectsCurrentlyBeingEdited()->Num())
1745 Возвращает (*GetObjectsCurrentlyBeingEdited())[0]
```

<a id="sym-519428"></a>

## FCustomizableObjectEditor::GetEditorModeTools

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1748 · function

```
FEditorModeTools * FCustomizableObjectEditor::GetEditorModeTools()
```

AST · строки 1748–1753

```
1752 Возвращает EditorModeManager.IsValid() ? EditorModeManager.Get() : nullptr
```

<a id="sym-519429"></a>

## FCustomizableObjectEditor::OnPostCompile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1755 · function

```
void FCustomizableObjectEditor::OnPostCompile()
```

AST · строки 1755–1759

```
1757 Вызывает Viewport->CreatePreviewActor(PreviewInstance)
1758 Вызывает PreviewInstance->UpdateSkeletalMeshAsync(true, true)
```

<a id="sym-519430"></a>

## FCustomizableObjectEditor::OnUpdatePreviewInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1762 · function

```
void FCustomizableObjectEditor::OnUpdatePreviewInstance(UCustomizableObjectInstance * Instance)
```

AST · строки 1762–1768

```
1764 Если (TextureAnalyzer.IsValid())
1766   Вызывает TextureAnalyzer->RefreshTextureAnalyzerTable(PreviewInstance)
```

<a id="sym-519431"></a>

## FCustomizableObjectEditor::OpenTextureAnalyzerTab

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1771 · function

```
void FCustomizableObjectEditor::OpenTextureAnalyzerTab()
```

Передаёт управление TabManager->TryInvokeTab с аргументами TextureAnalyzerTabId. Сам вызов записан как отдельная инструкция.

AST · строки 1771–1774

```
1773 Вызывает TabManager->TryInvokeTab(TextureAnalyzerTabId)
```

<a id="sym-519432"></a>

## FCustomizableObjectEditor::OpenPerformanceAnalyzerTab

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1777 · function

```
void FCustomizableObjectEditor::OpenPerformanceAnalyzerTab()
```

Передаёт управление TabManager->TryInvokeTab с аргументами PerformanceAnalyzerTabId. Сам вызов записан как отдельная инструкция.

AST · строки 1777–1780

```
1779 Вызывает TabManager->TryInvokeTab(PerformanceAnalyzerTabId)
```

<a id="sym-519433"></a>

## FCustomizableObjectEditor::SpawnTab_TextureAnalyzer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1783 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_TextureAnalyzer(const FSpawnTabArgs & Args)
```

AST · строки 1783–1792

```
1785 Вызывает check(Args.GetTabId() == TextureAnalyzerTabId)
1787 Возвращает SNew(SDockTab) .Label(LOCTEXT("Texture Analyzer", "Texture Analyzer")) [ TextureAnalyzer.ToSharedRef() ]
```

<a id="sym-519434"></a>

## FCustomizableObjectEditor::SpawnTab_PerformanceAnalyzer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1795 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_PerformanceAnalyzer(const FSpawnTabArgs & Args)
```

AST · строки 1795–1810

```
1797 Вызывает check(Args.GetTabId() == PerformanceAnalyzerTabId)
1798 Вызывает check(CustomizableObject)
1800 Если (!PerformanceAnalyzer.IsValid())
1802   Записывает в PerformanceAnalyzer значение SNew(SCustomizableObjectEditorPerformanceAnalyzer).CustomizableObject(CustomizableObject)
1805 Возвращает SNew(SDockTab) .Label(LOCTEXT("Performance Analyzer", "Performance Analyzer")) [ PerformanceAnalyzer.ToSharedRef() ]
```

<a id="sym-519435"></a>

## FCustomizableObjectEditor::SpawnTab_TagExplorer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1813 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_TagExplorer(const FSpawnTabArgs & Args)
```

AST · строки 1813–1822

```
1815 Вызывает check(Args.GetTabId() == TagExplorerTabId)
1817 Возвращает SNew(SDockTab) .Label(LOCTEXT("Tag_Explorer", "Tag Explorer")) [ TagExplorer.ToSharedRef() ]
```

<a id="sym-519436"></a>

## FCustomizableObjectEditor::SpawnTab_Stats

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1825 · function

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Stats(const FSpawnTabArgs & Args)
```

AST · строки 1825–1834

```
1827 Вызывает check(Args.GetTabId() == StatsTabId)
1829 Возвращает SNew(SDockTab) .Label(LOCTEXT("StatsTabLabel", "Stats")) [ StatsWidget.ToSharedRef() ]
```

<a id="sym-519437"></a>

## FCustomizableObjectEditor::GetAbsoluteCOParent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1837 · function

```
UCustomizableObject * FCustomizableObjectEditor::GetAbsoluteCOParent(const UCustomizableObjectNodeObject * const Root)
```

AST · строки 1837–1858

```
1839 Если (Root->ParentObject != nullptr)
1842   Объявляет — TArray<UCustomizableObjectNodeObject*> ObjectNodes;
1843   Вызывает Root->ParentObject->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeObject>(ObjectNodes)
1844   Если (!ObjectNodes.IsEmpty())
1847     Объявляет — UCustomizableObjectNodeObject* FirstObjectNode = ObjectNodes[0];
1848     Если (FirstObjectNode->ParentObject == nullptr)
1850       Возвращает Root->ParentObject
1853     Возвращает GetAbsoluteCOParent(FirstObjectNode)
1857 Возвращает nullptr
```

<a id="sym-519438"></a>

## FCustomizableObjectEditor::OnCustomizableObjectStatusChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1861 · function

```
void FCustomizableObjectEditor::OnCustomizableObjectStatusChanged(FCustomizableObjectStatus::EState PreviousState,const FCustomizableObjectStatus::EState CurrentState)
```

AST · строки 1861–1880

```
1863 Если (PreviousState == FCustomizableObjectStatusTypes::EState::Loading)
1865   Если (CurrentState == FCustomizableObjectStatusTypes::EState::ModelLoaded)
1867     Вызывает Viewport->CreatePreviewActor(PreviewInstance)
1868     Вызывает PreviewInstance->UpdateSkeletalMeshAsync(true, true)
1870   Иначе
1870     Если (CurrentState == FCustomizableObjectStatusTypes::EState::NoModel)
1872       Объявляет — TSharedRef<FCompilationRequest> CompileRequest = MakeShared<FCompilationRequest>(*CustomizableObject);
1873       Записывает в CompileRequest->bSkipIfNotOutOfDate значение true
1874       Записывает в CompileRequest->bSilentCompilation значение false
1875       Вызывает CompileRequest->SetDerivedDataCachePolicy(GetDerivedDataCachePolicyForEditor())
1877       Вызывает ICustomizableObjectEditorModulePrivate::GetChecked().EnqueueCompileRequest(CompileRequest)
```

<a id="sym-519439"></a>

## FCustomizableObjectEditor::OnChangeDebugPlatform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1883 · function

```
void FCustomizableObjectEditor::OnChangeDebugPlatform(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание DebugTargetPlatformName из NewSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1883–1886

```
1885 Записывает в DebugTargetPlatformName значение NewSelection
```

<a id="sym-519440"></a>

## FCustomizableObjectEditor::InitLogList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1889 · function

```
void FCustomizableObjectEditor::InitLogList()
```

AST · строки 1889–1919

```
1891 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1892 Объявляет — TSharedPtr<FEditorLogger> EditorLogger;
1894 Если (!CustomizableObject)
1896   Завершает вызов без значения
1899 Если (!CustomizableObject->GetPrivate()->CompilationLogger)
1901   Объявляет — FMessageLogInitializationOptions LogOptions;
1902   Записывает в LogOptions.bShowPages значение false
1903   Записывает в LogOptions.bShowFilters значение false
1904   Записывает в LogOptions.bAllowClear значение false
1905   Записывает в LogOptions.MaxPageCount значение 1
1907   Записывает в EditorLogger значение MakeShared<FEditorLogger>()
1908   Записывает в EditorLogger->MessageLogListing значение MessageLogModule.CreateLogListing("MutableEditor", LogOptions)
1910   Записывает в CustomizableObject->GetPrivate()->CompilationLogger значение EditorLogger
1912 Иначе
1914   Записывает в EditorLogger значение StaticCastSharedPtr<FEditorLogger>(CustomizableObject->GetPrivate()->CompilationLogger)
1918 Записывает в StatsWidget значение MessageLogModule.CreateLogListingWidget(EditorLogger->MessageLogListing.ToSharedRef())
```

<a id="sym-519441"></a>

## FEditorLogger::LogMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1924 · function

```
bool FEditorLogger::LogMessage(TSharedRef<FTokenizedMessage> Message)
```

AST · строки 1924–1934

```
1926 Если (MessageLogListing)
1928   Вызывает MessageLogListing->AddMessage(Message)
1930   Возвращает true
1933 Возвращает false
```

<a id="sym-519442"></a>

## FEditorLogger::ClearLogMessageList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.cpp, строка 1937 · function

```
void FEditorLogger::ClearLogMessageList()
```

AST · строки 1937–1943

```
1939 Если (MessageLogListing)
1941   Вызывает MessageLogListing->ClearMessages()
```

<a id="sym-519443"></a>

## DECLARE_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 51 · prototype

```
DECLARE_DELEGATE(FCreatePreviewInstanceFlagDelegate)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreatePreviewInstanceFlagDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-519444"></a>

## FEditorLogger::LogMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 59 · prototype

```
bool FEditorLogger::LogMessage(TSharedRef<FTokenizedMessage> Message)
```

[Разбор связанной реализации](symbols-0520.md#sym-519441)

Комментарий исходника

```
Logs message into the Message Log Listing
```

<a id="sym-519445"></a>

## FEditorLogger::ClearLogMessageList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 62 · prototype

```
void FEditorLogger::ClearLogMessageList()
```

[Разбор связанной реализации](symbols-0520.md#sym-519442)

Комментарий исходника

```
Claer all the messages of the Message Log Listing
```

<a id="sym-519446"></a>

## UUpdateClassWrapper::DelegatedCallback

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 93 · prototype

```
void UUpdateClassWrapper::DelegatedCallback(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0520.md#sym-519355)

Комментарий исходника

```
Method to assign for the callback
```

<a id="sym-519447"></a>

## FCustomizableObjectEditor::FCustomizableObjectEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 108 · prototype

```
FCustomizableObjectEditor::FCustomizableObjectEditor(UCustomizableObject & ObjectToEdit)
```

[Разбор связанной реализации](symbols-0520.md#sym-519363)

<a id="sym-519448"></a>

## FCustomizableObjectEditor::RegisterTabSpawners

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 112 · prototype

```
void FCustomizableObjectEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0520.md#sym-519356)

<a id="sym-519449"></a>

## FCustomizableObjectEditor::UnregisterTabSpawners

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 113 · prototype

```
void FCustomizableObjectEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0520.md#sym-519357)

<a id="sym-519450"></a>

## FCustomizableObjectEditor::InitCustomizableObjectEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 121 · prototype

```
void FCustomizableObjectEditor::InitCustomizableObjectEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-0520.md#sym-519359)

Комментарий исходника

```
Initialize a new Customizable Object editor. Called immediately after construction.
Required due to being unable to use SharedThis in the constructor.

See static Create(...) function.
```

<a id="sym-519451"></a>

## FCustomizableObjectEditor::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 124 · prototype

```
void FCustomizableObjectEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0520.md#sym-519362)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-519452"></a>

## FCustomizableObjectEditor::GetReferencerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 125 · function

```
FString FCustomizableObjectEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCustomizableObjectEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TEXT("FCustomizableObjectEditor")
```

<a id="sym-519453"></a>

## FCustomizableObjectEditor::GetToolkitFName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 131 · prototype

```
FName FCustomizableObjectEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519360)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-519454"></a>

## FCustomizableObjectEditor::GetBaseToolkitName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 132 · prototype

```
FText FCustomizableObjectEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519361)

<a id="sym-519455"></a>

## FCustomizableObjectEditor::GetToolkitName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 133 · prototype

```
FText FCustomizableObjectEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519402)

<a id="sym-519456"></a>

## FCustomizableObjectEditor::GetWorldCentricTabPrefix

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 134 · prototype

```
FString FCustomizableObjectEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519403)

<a id="sym-519457"></a>

## FCustomizableObjectEditor::GetWorldCentricTabColorScale

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 135 · prototype

```
FLinearColor FCustomizableObjectEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519404)

<a id="sym-519458"></a>

## FCustomizableObjectEditor::RefreshTool

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 138 · prototype

```
void FCustomizableObjectEditor::RefreshTool()
```

[Разбор связанной реализации](symbols-0520.md#sym-519406)

Комментарий исходника

```
ICustomizableObjectInstanceEditor interface
```

<a id="sym-519459"></a>

## FCustomizableObjectEditor::GetViewport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 139 · prototype

```
TSharedPtr<SCustomizableObjectEditorViewportTabBody> FCustomizableObjectEditor::GetViewport()
```

[Разбор связанной реализации](symbols-0520.md#sym-519407)

<a id="sym-519460"></a>

## FCustomizableObjectEditor::GetPreviewInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 140 · prototype

```
UCustomizableObjectInstance * FCustomizableObjectEditor::GetPreviewInstance()
```

[Разбор связанной реализации](symbols-0520.md#sym-519369)

<a id="sym-519461"></a>

## FCustomizableObjectEditor::GetProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 141 · prototype

```
UProjectorParameter * FCustomizableObjectEditor::GetProjectorParameter()
```

[Разбор связанной реализации](symbols-0520.md#sym-519373)

<a id="sym-519462"></a>

## FCustomizableObjectEditor::GetCustomSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 142 · prototype

```
UCustomSettings * FCustomizableObjectEditor::GetCustomSettings()
```

[Разбор связанной реализации](symbols-0520.md#sym-519374)

<a id="sym-519463"></a>

## FCustomizableObjectEditor::HideGizmo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 143 · prototype

```
void FCustomizableObjectEditor::HideGizmo()
```

[Разбор связанной реализации](symbols-0520.md#sym-519375)

<a id="sym-519464"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 144 · prototype

```
void FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorConstant(UCustomizableObjectNodeProjectorConstant & Node)
```

[Разбор связанной реализации](symbols-0520.md#sym-519376)

<a id="sym-519465"></a>

## FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 145 · prototype

```
void FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorConstant()
```

[Разбор связанной реализации](symbols-0520.md#sym-519379)

<a id="sym-519466"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 146 · prototype

```
void FCustomizableObjectEditor::ShowGizmoProjectorNodeProjectorParameter(UCustomizableObjectNodeProjectorParameter & Node)
```

[Разбор связанной реализации](symbols-0520.md#sym-519380)

<a id="sym-519467"></a>

## FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 147 · prototype

```
void FCustomizableObjectEditor::HideGizmoProjectorNodeProjectorParameter()
```

[Разбор связанной реализации](symbols-0520.md#sym-519383)

<a id="sym-519468"></a>

## FCustomizableObjectEditor::ShowGizmoProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 148 · prototype

```
void FCustomizableObjectEditor::ShowGizmoProjectorParameter(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0520.md#sym-519384)

<a id="sym-519469"></a>

## FCustomizableObjectEditor::HideGizmoProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 149 · prototype

```
void FCustomizableObjectEditor::HideGizmoProjectorParameter()
```

[Разбор связанной реализации](symbols-0520.md#sym-519385)

<a id="sym-519470"></a>

## FCustomizableObjectEditor::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 150 · prototype

```
void FCustomizableObjectEditor::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & Node)
```

[Разбор связанной реализации](symbols-0520.md#sym-519386)

<a id="sym-519471"></a>

## FCustomizableObjectEditor::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 151 · prototype

```
void FCustomizableObjectEditor::HideGizmoClipMorph(bool bClearGraphSelectionSet=true)
```

[Разбор связанной реализации](symbols-0520.md#sym-519387)

<a id="sym-519472"></a>

## FCustomizableObjectEditor::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 152 · prototype

```
void FCustomizableObjectEditor::ShowGizmoClipMesh(UCustomizableObjectNode & Node,FTransform * Transform,const UEdGraphPin & MeshPin)
```

[Разбор связанной реализации](symbols-0520.md#sym-519388)

<a id="sym-519473"></a>

## FCustomizableObjectEditor::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 153 · prototype

```
void FCustomizableObjectEditor::HideGizmoClipMesh()
```

[Разбор связанной реализации](symbols-0520.md#sym-519389)

<a id="sym-519474"></a>

## FCustomizableObjectEditor::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 154 · prototype

```
void FCustomizableObjectEditor::ShowGizmoLight(ULightComponent & SelectedLight)
```

[Разбор связанной реализации](symbols-0520.md#sym-519390)

<a id="sym-519475"></a>

## FCustomizableObjectEditor::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 155 · prototype

```
void FCustomizableObjectEditor::HideGizmoLight()
```

[Разбор связанной реализации](symbols-0520.md#sym-519391)

<a id="sym-519476"></a>

## FCustomizableObjectEditor::GetEditorProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 156 · prototype

```
UCustomizableObjectEditorProperties * FCustomizableObjectEditor::GetEditorProperties()
```

[Разбор связанной реализации](symbols-0520.md#sym-519392)

<a id="sym-519477"></a>

## FCustomizableObjectEditor::GetAdvancedPreviewSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 157 · prototype

```
TSharedPtr<SCustomizableObjectEditorAdvancedPreviewSettings> FCustomizableObjectEditor::GetAdvancedPreviewSettings()
```

[Разбор связанной реализации](symbols-0520.md#sym-519424)

<a id="sym-519478"></a>

## FCustomizableObjectEditor::ShowLightingSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 158 · prototype

```
bool FCustomizableObjectEditor::ShowLightingSettings()
```

[Разбор связанной реализации](symbols-0520.md#sym-519425)

<a id="sym-519479"></a>

## FCustomizableObjectEditor::ShowProfileManagementOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 159 · prototype

```
bool FCustomizableObjectEditor::ShowProfileManagementOptions()
```

[Разбор связанной реализации](symbols-0520.md#sym-519426)

<a id="sym-519480"></a>

## FCustomizableObjectEditor::GetObjectBeingEdited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 160 · prototype

```
const UObject * FCustomizableObjectEditor::GetObjectBeingEdited()
```

[Разбор связанной реализации](symbols-0520.md#sym-519427)

<a id="sym-519481"></a>

## FCustomizableObjectEditor::GetEditorModeTools

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 161 · prototype

```
FEditorModeTools * FCustomizableObjectEditor::GetEditorModeTools()
```

[Разбор связанной реализации](symbols-0520.md#sym-519428)

<a id="sym-519482"></a>

## FCustomizableObjectEditor::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 164 · prototype

```
UCustomizableObject * FCustomizableObjectEditor::GetCustomizableObject()
```

[Разбор связанной реализации](symbols-0520.md#sym-519405)

Комментарий исходника

```
Returns the CO being edited in this editor
```

<a id="sym-519483"></a>

## FCustomizableObjectEditor::GroupNodeIsLinkedToParentByName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 168 · prototype

```
bool FCustomizableObjectEditor::GroupNodeIsLinkedToParentByName(UCustomizableObjectNodeObject * Node,UCustomizableObject * Test,const FString & ParentGroupName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519371)

Комментарий исходника

```
Utility method: Test whether the CO Node Object given as parameter is linked to any of the CO Node Object Group nodes
in the Test CO given as parameter
```

<a id="sym-519484"></a>

## FCustomizableObjectEditor::PostUndo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 171 · prototype

```
void FCustomizableObjectEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0520.md#sym-519393)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-519485"></a>

## FCustomizableObjectEditor::NotifyPostChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 174 · prototype

```
void FCustomizableObjectEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0520.md#sym-519423)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-519486"></a>

## FCustomizableObjectEditor::DeleteSelectedNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 177 · prototype

```
void FCustomizableObjectEditor::DeleteSelectedNodes()
```

Комментарий исходника

```
Delegates
```

<a id="sym-519487"></a>

## FCustomizableObjectEditor::CanDeleteNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 178 · prototype

```
bool FCustomizableObjectEditor::CanDeleteNodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-519488"></a>

## FCustomizableObjectEditor::DuplicateSelectedNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 179 · prototype

```
void FCustomizableObjectEditor::DuplicateSelectedNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-519489"></a>

## FCustomizableObjectEditor::CanDuplicateSelectedNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 180 · prototype

```
bool FCustomizableObjectEditor::CanDuplicateSelectedNodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-519490"></a>

## FCustomizableObjectEditor::OnSelectedGraphNodesChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 183 · prototype

```
void FCustomizableObjectEditor::OnSelectedGraphNodesChanged(const FGraphPanelSelectionSet & NewSelection)
```

[Разбор связанной реализации](symbols-0520.md#sym-519422)

Комментарий исходника

```
FCustomizableObjectGraphEditorToolkit interface
```

<a id="sym-519491"></a>

## FCustomizableObjectEditor::ReconstructAllChildNodes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 184 · prototype

```
void FCustomizableObjectEditor::ReconstructAllChildNodes(UCustomizableObjectNode & StartNode,const UClass & NodeType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519372)

<a id="sym-519492"></a>

## FCustomizableObjectEditor::OnUpdatePreviewInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 187 · prototype

```
void FCustomizableObjectEditor::OnUpdatePreviewInstance(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0520.md#sym-519430)

Комментарий исходника

```
Callback to notify the editor when the PreviewInstance has been updated
```

<a id="sym-519493"></a>

## FCustomizableObjectEditor::DebuggerCompile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 189 · prototype

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::Node> FCustomizableObjectEditor::DebuggerCompile(TSharedPtr<UE::Mutable::Private::FModel> & Model,TArray<TSoftObjectPtr<const UTexture>> & RuntimeTextures,TArray<FMutableSourceTextureData> & CompilerTextures,TArray<TSoftObjectPtr<const UStreamableRenderAsset>> & RuntimeMeshes,TArray<FMutableSourceMeshData> & CompilerMeshes) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519413)

<a id="sym-519494"></a>

## FCustomizableObjectEditor::GraphViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 195 · prototype

```
void FCustomizableObjectEditor::GraphViewer() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519414)

<a id="sym-519495"></a>

## FCustomizableObjectEditor::CodeViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 196 · prototype

```
void FCustomizableObjectEditor::CodeViewer() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519415)

<a id="sym-519496"></a>

## FCustomizableObjectEditor::UpdateCookDataDistributionId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 199 · prototype

```
void FCustomizableObjectEditor::UpdateCookDataDistributionId()
```

[Разбор связанной реализации](symbols-0520.md#sym-519416)

Комментарий исходника

```
Regenerate CookDataDistributionId to generate a new entry of cooked data distribution in the DDC next time the object is cooked.
```

<a id="sym-519497"></a>

## FCustomizableObjectEditor::ClearGatheredReferences

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 202 · prototype

```
void FCustomizableObjectEditor::ClearGatheredReferences()
```

[Разбор связанной реализации](symbols-0520.md#sym-519417)

Комментарий исходника

```
Clear game asset references saved in the Customizable Object.
```

<a id="sym-519498"></a>

## FCustomizableObjectEditor::InitLogList

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 204 · prototype

```
void FCustomizableObjectEditor::InitLogList()
```

[Разбор связанной реализации](symbols-0520.md#sym-519440)

<a id="sym-519499"></a>

## FCustomizableObjectEditor::SpawnTab_Viewport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 207 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519364)

<a id="sym-519500"></a>

## FCustomizableObjectEditor::SpawnTab_Details

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 208 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519365)

<a id="sym-519501"></a>

## FCustomizableObjectEditor::SpawnTab_InstanceProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 209 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_InstanceProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519366)

<a id="sym-519502"></a>

## FCustomizableObjectEditor::SpawnTab_Graph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 210 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Graph(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519367)

<a id="sym-519503"></a>

## FCustomizableObjectEditor::SpawnTab_AdvancedPreviewSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 211 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_AdvancedPreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519368)

<a id="sym-519504"></a>

## FCustomizableObjectEditor::SpawnTab_TextureAnalyzer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 212 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_TextureAnalyzer(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519433)

<a id="sym-519505"></a>

## FCustomizableObjectEditor::SpawnTab_PerformanceAnalyzer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 213 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_PerformanceAnalyzer(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519434)

<a id="sym-519506"></a>

## FCustomizableObjectEditor::SpawnTab_TagExplorer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 214 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_TagExplorer(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519435)

<a id="sym-519507"></a>

## FCustomizableObjectEditor::SpawnTab_Stats

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 215 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectEditor::SpawnTab_Stats(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0520.md#sym-519436)

<a id="sym-519508"></a>

## FCustomizableObjectEditor::BindCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 218 · prototype

```
void FCustomizableObjectEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0520.md#sym-519370)

Комментарий исходника

```
Binds commands associated with the Static Mesh Editor.
```

<a id="sym-519509"></a>

## FCustomizableObjectEditor::CompileObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 227 · prototype

```
void FCustomizableObjectEditor::CompileObject(bool bOnlySelectedParameters,bool bGatherReferences)
```

[Разбор связанной реализации](symbols-0520.md#sym-519411)

Комментарий исходника

```
Compile the Customizable Object.

@param bOnlySelectedParameters If true, compile only selected int parameters.
@param bGatherReferences If true, also gather asset references and save them in the Customizable Object. Marks the objects as modified.
```

<a id="sym-519510"></a>

## FCustomizableObjectEditor::GenerateCompileOptionsMenuContent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 230 · prototype

```
TSharedRef<SWidget> FCustomizableObjectEditor::GenerateCompileOptionsMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0520.md#sym-519397)

Комментарий исходника

```
Compile options menu callbacks
```

<a id="sym-519511"></a>

## FCustomizableObjectEditor::ResetCompileOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 231 · prototype

```
void FCustomizableObjectEditor::ResetCompileOptions()
```

[Разбор связанной реализации](symbols-0520.md#sym-519418)

<a id="sym-519512"></a>

## FCustomizableObjectEditor::OnChangeCompileOptimizationLevel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 238 · prototype

```
void FCustomizableObjectEditor::OnChangeCompileOptimizationLevel(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0520.md#sym-519419)

<a id="sym-519513"></a>

## FCustomizableObjectEditor::OnChangeCompileTextureCompressionType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 239 · prototype

```
void FCustomizableObjectEditor::OnChangeCompileTextureCompressionType(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0520.md#sym-519420)

<a id="sym-519514"></a>

## FCustomizableObjectEditor::SaveAsset_Execute

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 242 · prototype

```
void FCustomizableObjectEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0520.md#sym-519421)

Комментарий исходника

```
Save Customizable Object open in editor
```

<a id="sym-519515"></a>

## FCustomizableObjectEditor::OnObjectPropertySelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 245 · prototype

```
void FCustomizableObjectEditor::OnObjectPropertySelectionChanged(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0520.md#sym-519408)

Комментарий исходника

```
Callback when selection changes in the Property Tree.
```

<a id="sym-519516"></a>

## FCustomizableObjectEditor::OnInstancePropertySelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 248 · prototype

```
void FCustomizableObjectEditor::OnInstancePropertySelectionChanged(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0520.md#sym-519409)

Комментарий исходника

```
Callback when selection changes in the Property Tree.
```

<a id="sym-519517"></a>

## FCustomizableObjectEditor::OnObjectModified

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 251 · prototype

```
void FCustomizableObjectEditor::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0520.md#sym-519410)

Комментарий исходника

```
Callback for the object modified event
```

<a id="sym-519518"></a>

## FCustomizableObjectEditor::OpenTextureAnalyzerTab

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 254 · prototype

```
void FCustomizableObjectEditor::OpenTextureAnalyzerTab()
```

[Разбор связанной реализации](symbols-0520.md#sym-519431)

Комментарий исходника

```
Open the Texture Analyzer tab
```

<a id="sym-519519"></a>

## FCustomizableObjectEditor::OpenPerformanceAnalyzerTab

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 257 · prototype

```
void FCustomizableObjectEditor::OpenPerformanceAnalyzerTab()
```

[Разбор связанной реализации](symbols-0520.md#sym-519432)

Комментарий исходника

```
Open the Performance Analyzer tab
```

<a id="sym-519520"></a>

## FCustomizableObjectEditor::OnPostCompile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 259 · prototype

```
void FCustomizableObjectEditor::OnPostCompile()
```

[Разбор связанной реализации](symbols-0520.md#sym-519429)

<a id="sym-519521"></a>

## FCustomizableObjectEditor::OnChangeDebugPlatform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 261 · prototype

```
void FCustomizableObjectEditor::OnChangeDebugPlatform(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519439)

<a id="sym-519522"></a>

## FCustomizableObjectEditor::OnCustomizableObjectStatusChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 264 · prototype

```
void FCustomizableObjectEditor::OnCustomizableObjectStatusChanged(FCustomizableObjectStatus::EState PreviousState,FCustomizableObjectStatus::EState CurrentState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519438)

<a id="sym-519523"></a>

## FCustomizableObjectEditor::GetAbsoluteCOParent

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 267 · prototype

```
UCustomizableObject * FCustomizableObjectEditor::GetAbsoluteCOParent(const UCustomizableObjectNodeObject * const Root)
```

[Разбор связанной реализации](symbols-0520.md#sym-519437)

Комментарий исходника

```
Helpers to get the absolute parent of a Customizable Object
```

<a id="sym-519524"></a>

## FCustomizableObjectEditor::ExtendToolbar

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 324 · prototype

```
void FCustomizableObjectEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0520.md#sym-519395)

Комментарий исходника

```
Adds the customizable Object Editor commands to the default toolbar
```

<a id="sym-519525"></a>

## FCustomizableObjectEditor::GetDocumentationLink

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditor.h, строка 354 · prototype

```
FString FCustomizableObjectEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519394)

Комментарий исходника

```
@return the documentation location for this editor
```

<a id="sym-519526"></a>

## FCustomizableObjectEditorCommands::FCustomizableObjectEditorCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.cpp, строка 11 · function

```
FCustomizableObjectEditorCommands::FCustomizableObjectEditorCommands()
```

AST · строки 11–20

```
12 Инициализирует — : TCommands<FCustomizableObjectEditorCommands> ( "CustomizableObjectEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "CustomizableObjectEditor", "CustomizableObject Editor"), // Localized context name for displaying NAME_None, // Parent FCustomizableObjectEditorStyle::GetStyleSetName() )
19 Пустое тело функции.
```

<a id="sym-519527"></a>

## FCustomizableObjectEditorCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.cpp, строка 23 · function

```
void FCustomizableObjectEditorCommands::RegisterCommands()
```

AST · строки 23–37

```
25 Вызывает UI_COMMAND(Compile, "Compile", "Compile the source graph of the customizable object and update the previews. \nActive if the CVar Mutable.Enabled is set to true.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(CompileOnlySelected, "Compile Only Selected", "Compile the source graph of the customizable object and update the previews, only for the selected options in the preview. The rest of options are discarded. If they are selected, press again this button to see their effect in the preview. \nActive if the CVar Mutable.Enabled is set to true.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ResetCompileOptions, "Reset Compilation Options", "Set reasonable defaults for the compilation options.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(GraphViewer, "Graph Viewer", "Open the Customizable Object Graph Viewer.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(CodeViewer, "Code Viewer", "Open the Customizable Object Code Viewer.", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(UpdateCookDataDistributionId, "Regenerate Cooked Data Distribution", "Optimize cooked data distribution based on current graph and generated data. Data distribution is stored in the DDC. \n\nWarning! Changing the data distribution may result in big patch sizes.", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(PerformanceAnalyzer, "Performance Analyzer", "Open the Performance Analyzer window to set up and perform all tests relevant to Customizable Objects.", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(TextureAnalyzer, "Texture Memory Analyzer", "Open the Texture Analyzer window to check all the information of the textures created by Mutable.", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(CompileGatherReferences, "Compile and Gather References", "Compile and gather all asset references used in this Customizable Object. Marks the object as modified.", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(ClearGatheredReferences, "Clear References", "Clear gathered asset references. Marks the object as modified.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-519528"></a>

## FCustomizableObjectEditorViewportCommands::FCustomizableObjectEditorViewportCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.cpp, строка 40 · function

```
FCustomizableObjectEditorViewportCommands::FCustomizableObjectEditorViewportCommands()
```

AST · строки 40–50

```
41 Инициализирует — : TCommands<FCustomizableObjectEditorViewportCommands> ( "CustomizableObjectEditorViewport", // Context name for fast lookup NSLOCTEXT("Contexts", "CustomizableObjectEditorViewport", "CustomizableObject Editor Viewport"), // Localized context name for displaying NAME_None, // Parent FCustomizableObjectEditorStyle::GetStyleSetName() )
49 Вызывает PlaybackSpeedCommands.AddZeroed(EMutableAnimationPlaybackSpeeds::NumPlaybackSpeeds)
```

<a id="sym-519529"></a>

## FCustomizableObjectEditorViewportCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.cpp, строка 53 · function

```
void FCustomizableObjectEditorViewportCommands::RegisterCommands()
```

AST · строки 53–83

```
55 Вызывает UI_COMMAND( SetDrawUVs, "UV", "Toggles display of the static mesh's UVs for the specified channel.", EUserInterfaceActionType::ToggleButton, FInputChord() )
56 Вызывает UI_COMMAND( SetShowGrid, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
57 Вызывает UI_COMMAND( SetShowSky, "Sky", "Displays the viewport sky.", EUserInterfaceActionType::ToggleButton, FInputChord() )
58 Вызывает UI_COMMAND( SetShowBounds, "Bounds", "Toggles display of the bounds of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord() )
59 Вызывает UI_COMMAND( SetShowCollision, "Collision", "Toggles display of the simplified collision mesh of the static mesh, if one has been assigned.", EUserInterfaceActionType::ToggleButton, FInputChord() )
60 Вызывает UI_COMMAND( SetCameraLock, "Camera Lock", "Toggles viewport navigation between orbit and freely moving about.", EUserInterfaceActionType::ToggleButton, FInputChord() )
61 Вызывает UI_COMMAND( SaveThumbnail, "Save Thumbnail", "Saves the viewpoint position and orientation in the Preview Pane for use as the thumbnail preview in the Content Browser.", EUserInterfaceActionType::Button, FInputChord() )
63 Вызывает UI_COMMAND(BakeInstance, "Bake Instance", "Create baked unreal resources for the current preview instance.", EUserInterfaceActionType::Button, FInputChord())
64 Вызывает UI_COMMAND(StateChangeShowData, "Show or hide test results", "Show or hide test results", EUserInterfaceActionType::ToggleButton, FInputChord())
65 Вызывает UI_COMMAND(StateChangeShowGeometryData, "Show instance geometry data", "Show instance geometry data", EUserInterfaceActionType::ToggleButton, FInputChord())
67 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::OneTenth], "x0.1", "Set the animation playback speed to a tenth of normal", EUserInterfaceActionType::RadioButton, FInputChord() )
68 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::Quarter], "x0.25", "Set the animation playback speed to a quarter of normal", EUserInterfaceActionType::RadioButton, FInputChord() )
69 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::Half], "x0.5", "Set the animation playback speed to a half of normal", EUserInterfaceActionType::RadioButton, FInputChord() )
70 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::ThreeQuarters], "x0.75", "Set the animation playback speed to three quarters of normal", EUserInterfaceActionType::RadioButton, FInputChord() )
71 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::Normal], "x1.0", "Set the animation playback speed to normal", EUserInterfaceActionType::RadioButton, FInputChord() )
72 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::Double], "x2.0", "Set the animation playback speed to double the speed of normal", EUserInterfaceActionType::RadioButton, FInputChord() )
73 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::FiveTimes], "x5.0", "Set the animation playback speed to five times the normal speed", EUserInterfaceActionType::RadioButton, FInputChord() )
74 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::TenTimes], "x10.0", "Set the animation playback speed to ten times the normal speed", EUserInterfaceActionType::RadioButton, FInputChord() )
75 Вызывает UI_COMMAND( PlaybackSpeedCommands[EMutableAnimationPlaybackSpeeds::Custom], "xCustom", "Set the animation playback speed to assigned custom speed", EUserInterfaceActionType::RadioButton, FInputChord() )
77 Вызывает UI_COMMAND(ShowDisplayInfo, "Mesh Info", "Display mesh info in the viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
78 Вызывает UI_COMMAND(EnableClothSimulation, "Enable Cloth Simulation", "Show simulated cloth mesh", EUserInterfaceActionType::ToggleButton, FInputChord())
79 Вызывает UI_COMMAND(DebugDrawPhysMeshWired, "Physical Mesh (Wireframe)", "Draws the current physical mesh result in wireframe", EUserInterfaceActionType::ToggleButton, FInputChord())
80 Вызывает UI_COMMAND(SetShowNormals, "Normals", "Toggles display of vertex normals in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
81 Вызывает UI_COMMAND(SetShowTangents, "Tangents", "Toggles display of vertex tangents in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
82 Вызывает UI_COMMAND(SetShowBinormals, "Binormals", "Toggles display of vertex binormals (orthogonal vector to normal and tangent) in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-519530"></a>

## FCustomizableObjectEditorCommands::FCustomizableObjectEditorCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.h, строка 15 · prototype

```
FCustomizableObjectEditorCommands::FCustomizableObjectEditorCommands()
```

[Разбор связанной реализации](symbols-0520.md#sym-519526)

<a id="sym-519531"></a>

## FCustomizableObjectEditorCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.h, строка 34 · prototype

```
void FCustomizableObjectEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0520.md#sym-519527)

Комментарий исходника

```
Initialize commands
```

<a id="sym-519532"></a>

## FCustomizableObjectEditorViewportCommands::FCustomizableObjectEditorViewportCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.h, строка 45 · prototype

```
FCustomizableObjectEditorViewportCommands::FCustomizableObjectEditorViewportCommands()
```

[Разбор связанной реализации](symbols-0520.md#sym-519528)

<a id="sym-519533"></a>

## FCustomizableObjectEditorViewportCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorActions.h, строка 70 · prototype

```
void FCustomizableObjectEditorViewportCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0520.md#sym-519529)

Комментарий исходника

```
Initialize commands
```

<a id="sym-519534"></a>

## UCustomizableObjectEditorFunctionLibrary::CompileCustomizableObjectSynchronously

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorFunctionLibrary.cpp, строка 20 · function

```
ECustomizableObjectCompilationState UCustomizableObjectEditorFunctionLibrary::CompileCustomizableObjectSynchronously(UCustomizableObject * CustomizableObject,ECustomizableObjectOptimizationLevel InOptimizationLevel,ECustomizableObjectTextureCompression InTextureCompression,bool bGatherReferences)
```

AST · строки 20–62

```
26 Если (!CustomizableObject)
28   Вызывает UE_LOGF(LogMutable, Warning, "Compilation Failed: Trying to compile a null CO!")
29   Возвращает ECustomizableObjectCompilationState::Failed
32 Объявляет — const double StartTime = FPlatformTime::Seconds();
34 Объявляет — FCompileParams Params;
35 Записывает в Params.bAsync значение false
36 Записывает в Params.OptimizationLevel значение InOptimizationLevel
37 Записывает в Params.TextureCompression значение InTextureCompression
38 Записывает в Params.bGatherReferences значение bGatherReferences
40 Объявляет — bool bCompilationSuccess = false;
41 Вызывает Params.CallbackNative.BindLambda([&bCompilationSuccess](const FCompileCallbackParams& Params) { bCompilationSuccess = Params.bCompiled; })
46 Вызывает CustomizableObject->Compile(Params)
48 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
49 Вызывает UE_LOGF( LogMutable, Display, "Synchronously Compiled %ls %ls in %f seconds", *GetPathNameSafe(CustomizableObject), bCompilationSuccess ? TEXT("successfully") : TEXT("unsuccessfully"), CurrentTime - StartTime )
56 Если (!CustomizableObject->IsCompiled())
58   Вызывает UE_LOGF(LogMutable, Warning, "CO not marked as compiled")
61 Возвращает bCompilationSuccess ? ECustomizableObjectCompilationState::Completed : ECustomizableObjectCompilationState::Failed
```

<a id="sym-519535"></a>

## UCustomizableObjectEditorFunctionLibrary::CompileCustomizableObjectSynchronously::__anonff70f2fc0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorFunctionLibrary.cpp, строка 42 · function

```
UCustomizableObjectEditorFunctionLibrary::CompileCustomizableObjectSynchronously::__anonff70f2fc0102(const FCompileCallbackParams& Params)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&bCompilationSuccess]
43 Записывает в bCompilationSuccess значение Params.bCompiled
```

<a id="sym-519536"></a>

## UCustomizableObjectEditorFunctionLibrary::NewCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorFunctionLibrary.cpp, строка 65 · function

```
UCustomizableObject * UCustomizableObjectEditorFunctionLibrary::NewCustomizableObject(const FNewCustomizableObjectParameters & Parameters)
```

AST · строки 65–123

```
67 Объявляет — const FString PackageName = Parameters.PackagePath + "/" + Parameters.AssetName;
68 Если (FindPackage(nullptr, *PackageName))
70   Вызывает UE_LOGF(LogMutable, Error, "Package [%ls] already exists.", *PackageName)
71   Возвращает nullptr
74 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
76 Объявляет — FString OutAssetName;
77 Объявляет — FString OutPackageName;
78 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), OutPackageName, OutAssetName)
80 Если (OutPackageName != PackageName)
82   Вызывает UE_LOGF(LogMutable, Error, "Invalid package name [%ls]. Possible valid package name: [%ls]", *PackageName, *OutPackageName)
83   Возвращает nullptr
86 Если (OutAssetName != Parameters.AssetName)
88   Вызывает UE_LOGF(LogMutable, Error, "Invalid asset name [%ls]. Possible valid asset name: [%ls]", *Parameters.AssetName, *OutAssetName)
89   Возвращает nullptr
92 Объявляет — UPackage* Package = CreatePackage(*PackageName);
93 Если (!Package)
95   Вызывает UE_LOGF(LogMutable, Error, "Could not create package [%ls].", *PackageName)
96   Возвращает nullptr
99 Объявляет — UCustomizableObjectFactory* Factory = NewObject<UCustomizableObjectFactory>();
101 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
103 Объявляет — UObject* Object = AssetToolsModule.Get().CreateAsset(Parameters.AssetName, PackagePath, UCustomizableObject::StaticClass(), Factory);
104 Если (!Object)
106   Вызывает UE_LOGF(LogMutable, Error, "Could not create Asset [%ls].", *Parameters.AssetName)
107   Возвращает nullptr
110 Объявляет — FSavePackageArgs SavePackageArgs;
111 Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
112 Вызывает UPackage::Save(Package, Object, *FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension()), SavePackageArgs)
114 Вызывает FAssetRegistryModule::AssetCreated(Object)
116 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
118 Объявляет — TArray<UObject*> Objects;
119 Вызывает Objects.Add(Object)
120 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Objects)
122 Возвращает CastChecked<UCustomizableObject>(Object)
```

<a id="sym-519537"></a>

## LevelProfileManage::ProfileNameExist

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.cpp, строка 22 · function

```
bool LevelProfileManage::ProfileNameExist(const TArray<FPreviewSceneProfile> & ArrayProfile,const FString & Name)
```

AST · строки 22–33

```
24 Цикл — for (int32 i = 0; i < ArrayProfile.Num(); ++i)
26   Если (Name == ArrayProfile[i].ProfileName)
28     Возвращает true
32 Возвращает false
```

<a id="sym-519538"></a>

## LevelProfileManage::LoadProfileUObjectNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.cpp, строка 36 · function

```
bool LevelProfileManage::LoadProfileUObjectNames(const FString & AssetPath,TArray<FString> & ArrayDirectionalLight,TArray<FString> & ArrayPostProcess,TArray<FString> & ArraySkyLight)
```

AST · строки 36–92

```
41 Объявляет — UWorld* World = UE::Mutable::Private::LoadObject<UWorld>(nullptr, *AssetPath);
43 Если (World == nullptr)
45   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoValidLevelAsset", "Level Aset not found"))
46   Возвращает false
49 Вызывает ArrayDirectionalLight.Reset()
50 Вызывает ArrayPostProcess.Reset()
51 Вызывает ArraySkyLight.Reset()
53 Цикл — for (TActorIterator<AActor> AActorItr(World); AActorItr; ++AActorItr)
55   Объявляет — UClass* ClassType = AActorItr->GetClass();
57   Если (ClassType == ADirectionalLight::StaticClass())
59     Вызывает ArrayDirectionalLight.Add(AActorItr->GetName())
62   Если (ClassType == APostProcessVolume::StaticClass())
64     Вызывает ArrayPostProcess.Add(AActorItr->GetName())
67   Если (ClassType == ASkyLight::StaticClass())
69     Вызывает ArraySkyLight.Add(AActorItr->GetName())
73 Если (ArrayDirectionalLight.Num() == 0)
75   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoEnoughDirectionaLight", "Level has zero Directional Light Actors"))
76   Возвращает false
79 Если (ArrayPostProcess.Num() == 0)
81   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoEnoughPostProcessVolumeLight", "Level has zero Post Process Volume Actors"))
82   Возвращает false
85 Если (ArraySkyLight.Num() == 0)
87   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoEnoughSkyLight", "Level has zero Sky Light Actors"))
88   Возвращает false
91 Возвращает true
```

<a id="sym-519539"></a>

## LevelProfileManage::LoadProfileUObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.cpp, строка 95 · function

```
bool LevelProfileManage::LoadProfileUObjects(const FString & AssetPath,const FString DirectionalLightName,const FString PostProcessVolumeName,const FString SkyLightName,ADirectionalLight * & DirectionalLight,APostProcessVolume * & PostProcessVolume,ASkyLight * & SkyLight)
```

AST · строки 95–136

```
103 Объявляет — UWorld* World = UE::Mutable::Private::LoadObject<UWorld>(nullptr, *AssetPath);
105 Записывает в DirectionalLight значение nullptr
106 Записывает в PostProcessVolume значение nullptr
107 Записывает в SkyLight значение nullptr
109 Если (World == nullptr)
111   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoValidLevelAsset", "Level Aset not found"))
112   Возвращает false
115 Цикл — for (TActorIterator<AActor> AActorItr(World); AActorItr; ++AActorItr)
117   Объявляет — UClass* ClassType = AActorItr->GetClass();
119   Если ((ClassType == ADirectionalLight::StaticClass()) && (AActorItr->GetName() == DirectionalLightName))
121     Записывает в DirectionalLight значение Cast<ADirectionalLight>(*AActorItr)
124   Если ((ClassType == APostProcessVolume::StaticClass()) && (AActorItr->GetName() == PostProcessVolumeName))
126     Записывает в PostProcessVolume значение Cast<APostProcessVolume>(*AActorItr)
129   Если ((ClassType == ASkyLight::StaticClass()) && (AActorItr->GetName() == SkyLightName))
131     Записывает в SkyLight значение Cast<ASkyLight>(*AActorItr)
135 Возвращает ((DirectionalLight != nullptr) && (PostProcessVolume != nullptr) && (SkyLight != nullptr))
```

<a id="sym-519540"></a>

## LevelProfileManage::FillPreviewSceneProfile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.cpp, строка 139 · function

```
bool LevelProfileManage::FillPreviewSceneProfile(const FString & ProfileName,const FString & ProfilePath,const FString & DirectionalLightName,const FString & PostProcessVolumeName,const FString & SkyLightName,FPreviewSceneProfile & PreviewSceneProfile)
```

AST · строки 139–175

```
146 Объявляет — ADirectionalLight* DirectionalLight = nullptr;
147 Объявляет — APostProcessVolume* PostProcessVolume = nullptr;
148 Объявляет — ASkyLight* SkyLight = nullptr;
150 Объявляет — bool Result = LevelProfileManage::LoadProfileUObjects(ProfilePath, DirectionalLightName, PostProcessVolumeName, SkyLightName, DirectionalLight, PostProcessVolume, SkyLight);
158 Записывает в PreviewSceneProfile.bSharedProfile значение false
159 Записывает в PreviewSceneProfile.bShowFloor значение true
160 Записывает в PreviewSceneProfile.bShowEnvironment значение true
161 Записывает в PreviewSceneProfile.bRotateLightingRig значение false
162 Записывает в PreviewSceneProfile.DirectionalLightIntensity значение DirectionalLight->GetBrightness()
163 Записывает в PreviewSceneProfile.DirectionalLightColor значение DirectionalLight->GetLightColor()
164 Записывает в PreviewSceneProfile.SkyLightIntensity значение SkyLight ? SkyLight->GetLightComponent()->Intensity : 0.0f
165 Записывает в PreviewSceneProfile.LightingRigRotation значение 0.0f
166 Записывает в PreviewSceneProfile.RotationSpeed значение 0.0f
167 Записывает в PreviewSceneProfile.EnvironmentCubeMap значение SkyLight ? SkyLight->GetLightComponent()->Cubemap : nullptr
168 Записывает в PreviewSceneProfile.EnvironmentCubeMapPath значение SkyLight ? SkyLight->GetLightComponent()->Cubemap->GetPathName() : ""
169 Записывает в PreviewSceneProfile.bPostProcessingEnabled значение true
170 Записывает в PreviewSceneProfile.DirectionalLightRotation значение DirectionalLight->GetLightComponent()->GetDirection().Rotation()
171 Записывает в PreviewSceneProfile.PostProcessingSettings значение PostProcessVolume->Settings
172 Записывает в PreviewSceneProfile.ProfileName значение ProfileName
174 Возвращает Result
```

<a id="sym-519541"></a>

## LevelProfileManage::ProfileNameExist

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.h, строка 14 · prototype

```
bool LevelProfileManage::ProfileNameExist(const TArray<FPreviewSceneProfile> & ArrayProfile,const FString & Name)
```

[Разбор связанной реализации](symbols-0520.md#sym-519537)

Комментарий исходника

```
Verify if given profile name alreday exists
```

<a id="sym-519542"></a>

## LevelProfileManage::LoadProfileUObjectNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.h, строка 17 · prototype

```
bool LevelProfileManage::LoadProfileUObjectNames(const FString & AssetPath,TArray<FString> & ArrayDirectionalLight,TArray<FString> & ArrayPostProcess,TArray<FString> & ArraySkyLight)
```

[Разбор связанной реализации](symbols-0520.md#sym-519538)

Комментарий исходника

```
Once selected a ULevel asset, load all possible elements from this level so the user selects which ones to use for the profile
```

<a id="sym-519543"></a>

## LevelProfileManage::LoadProfileUObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.h, строка 23 · prototype

```
bool LevelProfileManage::LoadProfileUObjects(const FString & AssetPath,const FString DirectionalLightName,const FString PostProcessVolumeName,const FString SkyLightName,class ADirectionalLight * & DirectionalLight,class APostProcessVolume * & PostProcessVolume,class ASkyLight * & SkyLight)
```

[Разбор связанной реализации](symbols-0520.md#sym-519539)

Комментарий исходника

```
Once selected a ULevel asset, load all elements needed (directional light, post process volume and sky light AActors
```

<a id="sym-519544"></a>

## LevelProfileManage::FillPreviewSceneProfile

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLevelProfile.h, строка 32 · prototype

```
bool LevelProfileManage::FillPreviewSceneProfile(const FString & ProfileName,const FString & ProfilePath,const FString & DirectionalLightName,const FString & PostProcessVolumeName,const FString & SkyLightName,FPreviewSceneProfile & PreviewSceneProfile)
```

[Разбор связанной реализации](symbols-0520.md#sym-519540)

Комментарий исходника

```
Fill the struct parameter PreviewSceneProfile with the information from the profile with name given
```

<a id="sym-519545"></a>

## FCustomizableObjectToken::Create

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 31 · function

```
TSharedRef<IMessageToken> FCustomizableObjectToken::Create(const UEdGraphNode * Node)
```

AST · строки 31–34

```
33 Возвращает MakeShareable(new FCustomizableObjectToken(Node))
```

<a id="sym-519546"></a>

## FCustomizableObjectToken::GetType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 37 · function

```
EMessageToken::Type FCustomizableObjectToken::GetType() const
```

AST · строки 37–40

```
39 Возвращает EMessageToken::Text
```

<a id="sym-519547"></a>

## FCustomizableObjectToken::GetNode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 43 · function

```
const UEdGraphNode * FCustomizableObjectToken::GetNode() const
```

AST · строки 43–46

```
45 Возвращает Cast<UEdGraphNode>(NodeBeingReferenced.Get())
```

<a id="sym-519548"></a>

## FCustomizableObjectToken::FCustomizableObjectToken

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 50 · function

```
FCustomizableObjectToken::FCustomizableObjectToken(const UEdGraphNode * Node)
```

AST · строки 50–55

```
50 Инициализирует — : NodeBeingReferenced(Node)
52 Записывает в CachedText значение Node ? FText::FromString(Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString().Replace(TEXT("\n"), TEXT(" "))) : LOCTEXT("TokenNoNode", "<None>")
```

<a id="sym-519549"></a>

## OnMessageLogLinkActivated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 62 · function

```
void OnMessageLogLinkActivated(const TSharedRef<IMessageToken> & Token)
```

AST · строки 62–137

```
65 Если (Token->GetType() == EMessageToken::Object)
67   Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(Token);
69   Если (UObjectToken->GetObject().IsValid())
71     Если (UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(UObjectToken->GetObject().Get()))
73       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CustomizableObject)
75     Иначе
75       Если (UCustomizableObjectMacro* CustomizableObjectMacro = Cast<UCustomizableObjectMacro>(UObjectToken->GetObject().Get()))
77         Если (UCustomizableObjectMacroLibrary* ParentMacroLibrary = Cast<UCustomizableObjectMacroLibrary>(CustomizableObjectMacro->GetOuter()))
80           Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ParentMacroLibrary)
83           Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(ParentMacroLibrary, false);
86           Если (FCustomizableObjectMacroLibraryEditor* Editor = static_cast<FCustomizableObjectMacroLibraryEditor*>(AssetEditor))
88             Вызывает Editor->SetSelectedMacro(CustomizableObjectMacro, true)
96 Иначе
96   Если (Token->GetType() == EMessageToken::Text)
98     Объявляет — const TSharedRef<FCustomizableObjectToken> UObjectToken = StaticCastSharedRef<FCustomizableObjectToken>(Token);
100     Если (UObjectToken->GetNode())
102       Объявляет — const UEdGraphNode* Node = UObjectToken->GetNode();
103       Объявляет — UObject* Object = Node->GetOuter()->GetOuter();
106       Если (const UCustomizableObject* CustomizableObject = Cast<UCustomizableObject>(Object))
109         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CustomizableObject)
111         Если (const TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(CustomizableObject))
113           Вызывает StaticCastSharedPtr<FCustomizableObjectGraphEditorToolkit>(FoundAssetEditor)->SelectNode(Node)
117       Иначе
117         Если (UCustomizableObjectMacro* CustomizableObjectMacro = Cast<UCustomizableObjectMacro>(Object))
119           Если (UCustomizableObjectMacroLibrary* ParentMacroLibrary = Cast<UCustomizableObjectMacroLibrary>(CustomizableObjectMacro->GetOuter()))
122             Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ParentMacroLibrary)
125             Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(ParentMacroLibrary, false);
128             Если (FCustomizableObjectMacroLibraryEditor* Editor = static_cast<FCustomizableObjectMacroLibraryEditor*>(AssetEditor))
130               Вызывает Editor->SetSelectedMacro(CustomizableObjectMacro, true)
131               Вызывает Editor->SelectNode(Node)
```

<a id="sym-519550"></a>

## FLogParameters::FLogParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 140 · function

```
FLogParameters::FLogParameters(FCustomizableObjectEditorLogger & Logger,const FText & Text)
```

AST · строки 140–144

```
140 Инициализирует — : Logger(Logger), ParamText(Text)
143 Пустое тело функции.
```

<a id="sym-519551"></a>

## FLogParameters::FLogParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 147 · function

```
FLogParameters::FLogParameters(FCustomizableObjectEditorLogger & Logger,FText && Text)
```

AST · строки 147–151

```
147 Инициализирует — : Logger(Logger), ParamText(MoveTemp(Text))
150 Пустое тело функции.
```

<a id="sym-519552"></a>

## FLogParameters::SubText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 154 · function

```
FLogParameters & FLogParameters::SubText(const FText & SubText)
```

Границы Ctags · строки 154–158

```
156 Записывает в ParamSubText значение SubText
157 Возвращает *this
```

<a id="sym-519553"></a>

## FLogParameters::SubText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 161 · function

```
FLogParameters & FLogParameters::SubText(FText && SubText)
```

Границы Ctags · строки 161–165

```
163 Записывает в ParamSubText значение MoveTemp(SubText)
164 Возвращает *this
```

<a id="sym-519554"></a>

## FLogParameters::Category

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 168 · function

```
FLogParameters & FLogParameters::Category(const ELoggerCategory Category)
```

Границы Ctags · строки 168–172

```
170 Записывает в ParamCategory значение Category
171 Возвращает *this
```

<a id="sym-519555"></a>

## FLogParameters::Severity

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 175 · function

```
FLogParameters & FLogParameters::Severity(const EMessageSeverity::Type Severity)
```

Границы Ctags · строки 175–179

```
177 Записывает в ParamSeverity значение Severity
178 Возвращает *this
```

<a id="sym-519556"></a>

## FLogParameters::Context

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 182 · function

```
FLogParameters & FLogParameters::Context(const TArray<const UObject * > & Context)
```

Границы Ctags · строки 182–186

```
184 Записывает в ParamContext значение Context
185 Возвращает *this
```

<a id="sym-519557"></a>

## FLogParameters::Context

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 189 · function

```
FLogParameters & FLogParameters::Context(const UObject & Context)
```

Границы Ctags · строки 189–193

```
191 Вызывает ParamContext.Add(&Context)
192 Возвращает *this
```

<a id="sym-519558"></a>

## FLogParameters::BaseObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 196 · function

```
FLogParameters & FLogParameters::BaseObject(const bool BaseObject)
```

Границы Ctags · строки 196–200

```
198 Записывает в bParamBaseObject значение BaseObject
199 Возвращает *this
```

<a id="sym-519559"></a>

## FLogParameters::CustomNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 203 · function

```
FLogParameters & FLogParameters::CustomNotification(const bool CustomNotification)
```

Границы Ctags · строки 203–207

```
205 Записывает в bParamCustomNotification значение CustomNotification
206 Возвращает *this
```

<a id="sym-519560"></a>

## FLogParameters::Notification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 210 · function

```
FLogParameters & FLogParameters::Notification(const bool Notification)
```

Границы Ctags · строки 210–214

```
212 Записывает в bParamNotification значение Notification
213 Возвращает *this
```

<a id="sym-519561"></a>

## FLogParameters::FixNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 217 · function

```
FLogParameters & FLogParameters::FixNotification(const bool FixNotification)
```

Границы Ctags · строки 217–221

```
219 Записывает в bParamFixNotification значение FixNotification
220 Возвращает *this
```

<a id="sym-519562"></a>

## FLogParameters::SpamBin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 224 · function

```
FLogParameters & FLogParameters::SpamBin(const ELoggerSpamBin SpamBin)
```

Границы Ctags · строки 224–228

```
226 Записывает в ParamSpamBin значение SpamBin
227 Возвращает *this
```

<a id="sym-519563"></a>

## FLogParameters::CustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 231 · function

```
FLogParameters & FLogParameters::CustomizableObject(UCustomizableObject * Object)
```

Границы Ctags · строки 231–235

```
233 Записывает в ParamCustomizableObject значение Object
234 Возвращает *this
```

<a id="sym-519564"></a>

## FLogParameters::Log

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 238 · function

```
void FLogParameters::Log()
```

Передаёт управление Logger.Log с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Logger.Log(*this)
```

<a id="sym-519565"></a>

## FCustomizableObjectEditorLogger::CreateLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 244 · function

```
FLogParameters FCustomizableObjectEditorLogger::CreateLog(const FText & Text)
```

AST · строки 244–248

```
246 Объявляет — FCustomizableObjectEditorLogger& Logger = ICustomizableObjectEditorModule::GetChecked().GetLogger();
247 Возвращает FLogParameters(Logger, Text)
```

<a id="sym-519566"></a>

## FCustomizableObjectEditorLogger::CreateLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 250 · function

```
FLogParameters FCustomizableObjectEditorLogger::CreateLog(FText && Text)
```

AST · строки 250–254

```
252 Объявляет — FCustomizableObjectEditorLogger& Logger = ICustomizableObjectEditorModule::GetChecked().GetLogger();
253 Возвращает FLogParameters(Logger, MoveTemp(Text))
```

<a id="sym-519567"></a>

## FCustomizableObjectEditorLogger::Log

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 257 · function

```
void FCustomizableObjectEditorLogger::Log(FLogParameters & LogParameters)
```

AST · строки 257–345

```
259 Объявляет — FMessageLog MessageLog(LOG_NAME);
260 Объявляет — const TSharedRef<FTokenizedMessage> Message = MessageLog.Message(LogParameters.ParamSeverity);
262 Объявляет — const FText MessageText = LogParameters.ParamSubText.IsSet() ? FText::Format(LOCTEXT("EditorLoggerSubText", "{0}. {1}"), LogParameters.ParamText, LogParameters.ParamSubText.Get()) : LogParameters.ParamText;
266 Вызывает Message->AddToken(FTextToken::Create(MessageText))
268 Перебор — for (const UObject* Context : LogParameters.ParamContext)
270   Если (const UEdGraphNode* Node = Cast<const UEdGraphNode>(Context))
272     Если (LogParameters.bParamBaseObject)
274       Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(" "))))
275       Объявляет — const UObject* Asset = Node->GetOuter()->GetOuter();
276       Вызывает Message->AddToken(FUObjectToken::Create(Asset)->OnMessageTokenActivated(FOnMessageTokenActivated::CreateStatic(&OnMessageLogLinkActivated)))
279     Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(" (Node "))))
280     Вызывает Message->AddToken(FCustomizableObjectToken::Create(Node)->OnMessageTokenActivated(FOnMessageTokenActivated::CreateStatic(&OnMessageLogLinkActivated)))
281     Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(")"))))
283   Иначе
285     Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(" "))))
286     Вызывает Message->AddToken(FUObjectToken::Create(Context)->OnMessageTokenActivated(FOnMessageTokenActivated::CreateStatic(&OnMessageLogLinkActivated)))
290 Вызывает Message->SetIndentationLevel(LogParameters.ParamSeverity == EMessageSeverity::Info ? 0 : 1)
292 Если (UCustomizableObject* CustomizableObject = LogParameters.ParamCustomizableObject.Get())
294   Если (CustomizableObject->GetPrivate()->CompilationLogger && CustomizableObject->GetPrivate()->CompilationLogger->LogMessage(Message))
297     Завершает вызов без значения
301 Если (LogParameters.bParamNotification)
303   Объявляет — FCategoryData& CategoryData = CategoriesData.FindOrAdd(LogParameters.ParamCategory);
306   Если (CategoryData.Notification.IsValid())
308     Операция — CategoryData.NumMessages++
310   Иначе
312     Записывает в CategoryData.NumMessages значение 1
315   Объявляет — const FText NotificationText = LogParameters.bParamCustomNotification ? LogParameters.ParamText : FText::Format(LOCTEXT("ThereAreMessages", "There {0}|plural(one=is,other=are) {0} new {0}|plural(one=message,other=messages)"), FText::AsNumber(CategoryData.NumMessages));
319   Объявляет — const FSimpleDelegate HyperLinkDelegate = FSimpleDelegate::CreateRaw(this, &FCustomizableObjectEditorLogger::OpenMessageLog);
322   Если (const TSharedPtr<SNotificationItem> LastNotificationItem = CategoryData.Notification.Pin())
324     Если (!LogParameters.bParamFixNotification)
326       Вызывает LastNotificationItem->ExpireAndFadeout()
329     Вызывает LastNotificationItem->SetText(NotificationText)
330     Вызывает LastNotificationItem->SetSubText(LogParameters.ParamSubText)
332   Иначе
334     Объявляет — FNotificationInfo NotificationInfo(NotificationText);
335     Записывает в NotificationInfo.bFireAndForget значение !LogParameters.bParamFixNotification
336     Записывает в NotificationInfo.ExpireDuration значение NOTIFICATION_DURATION
337     Записывает в NotificationInfo.bUseThrobber значение true
338     Записывает в NotificationInfo.Hyperlink значение HyperLinkDelegate
339     Записывает в NotificationInfo.HyperlinkText значение LOCTEXT("ShowOutputLogHyperlink", "Show Output Log")
340     Записывает в NotificationInfo.SubText значение LogParameters.ParamSubText
342     Записывает в CategoryData.Notification значение FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-519568"></a>

## FCustomizableObjectEditorLogger::DismissNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 348 · function

```
void FCustomizableObjectEditorLogger::DismissNotification(ELoggerCategory Category)
```

AST · строки 348–358

```
350 Объявляет — FCustomizableObjectEditorLogger& Logger = ICustomizableObjectEditorModule::GetChecked().GetLogger();
351 Если (const FCategoryData* Result = Logger.CategoriesData.Find(Category))
353   Если (const TSharedPtr<SNotificationItem> LastNotification = Result->Notification.Pin())
355     Вызывает LastNotification->ExpireAndFadeout()
```

<a id="sym-519569"></a>

## FCustomizableObjectEditorLogger::OpenMessageLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.cpp, строка 361 · function

```
void FCustomizableObjectEditorLogger::OpenMessageLog() const
```

AST · строки 361–365

```
363 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
364 Вызывает MessageLogModule.OpenMessageLog(LOG_NAME)
```

<a id="sym-519570"></a>

## FLogParameters::SubText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 40 · prototype

```
FLogParameters & FLogParameters::SubText(const FText & SubText)
```

[Разбор связанной реализации](symbols-0520.md#sym-519552)

Комментарий исходника

```
Optional parameters setters
```

<a id="sym-519571"></a>

## FLogParameters::SubText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 41 · prototype

```
FLogParameters & FLogParameters::SubText(FText && SubText)
```

[Разбор связанной реализации](symbols-0520.md#sym-519553)

<a id="sym-519572"></a>

## FLogParameters::Category

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 43 · prototype

```
FLogParameters & FLogParameters::Category(ELoggerCategory Category)
```

[Разбор связанной реализации](symbols-0520.md#sym-519554)

<a id="sym-519573"></a>

## FLogParameters::Severity

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 45 · prototype

```
FLogParameters & FLogParameters::Severity(EMessageSeverity::Type MessageSeverity)
```

[Разбор связанной реализации](symbols-0520.md#sym-519555)

<a id="sym-519574"></a>

## FLogParameters::Context

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 47 · prototype

```
FLogParameters & FLogParameters::Context(const TArray<const UObject * > & Context)
```

[Разбор связанной реализации](symbols-0520.md#sym-519556)

<a id="sym-519575"></a>

## FLogParameters::Context

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 49 · prototype

```
FLogParameters & FLogParameters::Context(const UObject & Context)
```

[Разбор связанной реализации](symbols-0520.md#sym-519557)

<a id="sym-519576"></a>

## FLogParameters::BaseObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 51 · prototype

```
FLogParameters & FLogParameters::BaseObject(bool BaseObject=true)
```

[Разбор связанной реализации](symbols-0520.md#sym-519558)

<a id="sym-519577"></a>

## FLogParameters::CustomNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 53 · prototype

```
FLogParameters & FLogParameters::CustomNotification(bool CustomNotification=true)
```

[Разбор связанной реализации](symbols-0520.md#sym-519559)

<a id="sym-519578"></a>

## FLogParameters::Notification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 55 · prototype

```
FLogParameters & FLogParameters::Notification(bool Notification=true)
```

[Разбор связанной реализации](symbols-0520.md#sym-519560)

<a id="sym-519579"></a>

## FLogParameters::FixNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 57 · prototype

```
FLogParameters & FLogParameters::FixNotification(bool FixNotification=true)
```

[Разбор связанной реализации](symbols-0520.md#sym-519561)

<a id="sym-519580"></a>

## FLogParameters::SpamBin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 59 · prototype

```
FLogParameters & FLogParameters::SpamBin(ELoggerSpamBin SpamBin)
```

[Разбор связанной реализации](symbols-0520.md#sym-519562)

<a id="sym-519581"></a>

## FLogParameters::CustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 61 · prototype

```
FLogParameters & FLogParameters::CustomizableObject(UCustomizableObject * Object=nullptr)
```

[Разбор связанной реализации](symbols-0520.md#sym-519563)

<a id="sym-519582"></a>

## FLogParameters::Log

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 64 · prototype

```
void FLogParameters::Log()
```

[Разбор связанной реализации](symbols-0520.md#sym-519564)

Комментарий исходника

```
Actually display the log.
```

<a id="sym-519583"></a>

## FLogParameters::FLogParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 68 · prototype

```
FLogParameters::FLogParameters(FCustomizableObjectEditorLogger & Logger,const FText & Text)
```

[Разбор связанной реализации](symbols-0520.md#sym-519550)

Комментарий исходника

```
Constructor. Contains all required parameters.
```

<a id="sym-519584"></a>

## FLogParameters::FLogParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 69 · prototype

```
FLogParameters::FLogParameters(FCustomizableObjectEditorLogger & Logger,FText && Text)
```

[Разбор связанной реализации](symbols-0520.md#sym-519551)

<a id="sym-519585"></a>

## FCustomizableObjectEditorLogger::CreateLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 107 · prototype

```
FLogParameters FCustomizableObjectEditorLogger::CreateLog(const FText & Text)
```

[Разбор связанной реализации](symbols-0520.md#sym-519565)

Комментарий исходника

```
Create a new log.
```

<a id="sym-519586"></a>

## FCustomizableObjectEditorLogger::CreateLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 108 · prototype

```
FLogParameters FCustomizableObjectEditorLogger::CreateLog(FText && Text)
```

[Разбор связанной реализации](symbols-0520.md#sym-519566)

<a id="sym-519587"></a>

## FCustomizableObjectEditorLogger::Log

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 111 · prototype

```
void FCustomizableObjectEditorLogger::Log(FLogParameters & LogParameters)
```

[Разбор связанной реализации](symbols-0520.md#sym-519567)

Комментарий исходника

```
Display the log. Equivalent to FLogParameters::Log().
```

<a id="sym-519588"></a>

## FCustomizableObjectEditorLogger::DismissNotification

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 114 · prototype

```
void FCustomizableObjectEditorLogger::DismissNotification(ELoggerCategory Category)
```

[Разбор связанной реализации](symbols-0520.md#sym-519568)

Комментарий исходника

```
Dismiss a fixed notification.
```

<a id="sym-519589"></a>

## FCustomizableObjectEditorLogger::OpenMessageLog

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorLogger.h, строка 135 · prototype

```
void FCustomizableObjectEditorLogger::OpenMessageLog() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519569)

Комментарий исходника

```
Callback. Open the message log window.
```

<a id="sym-519590"></a>

## IMPLEMENT_MODULE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 143 · prototype

```
IMPLEMENT_MODULE(FCustomizableObjectEditorModule,CustomizableObjectEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-519591"></a>

## TruncatePackageSavedHash

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 149 · function

```
FGuid TruncatePackageSavedHash(const FIoHash & PackageSavedHash)
```

AST · строки 149–155

```
151 Объявляет — FGuid Result;
152 Операция — static_assert(sizeof(Result) < sizeof(PackageSavedHash.GetBytes()), "We copy sizeof(FGuid) bytes from FIoHash.GetBytes");
153 Вызывает FMemory::Memcpy(&Result, PackageSavedHash.GetBytes(), sizeof(Result))
154 Возвращает Result
```

<a id="sym-519592"></a>

## DeleteUnusedMutableStreamedDataEditorFiles

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 157 · function

```
void DeleteUnusedMutableStreamedDataEditorFiles()
```

AST · строки 157–184

```
159 Объявляет — const FDateTime CurrentTime = FDateTime::Now();
161 Объявляет — const FString CompiledDataFolder = GetCompiledDataFolderPath();
162 Объявляет — const FString FileExtension = TEXT(".mut");
164 Объявляет — TArray<FString> Files;
165 Объявляет — IFileManager& FileManager = IFileManager::Get();
166 Вызывает FileManager.FindFiles(Files, *CompiledDataFolder, *FileExtension)
168 Перебор — for (const FString& File : Files)
170   Объявляет — const FString FullFilePath = CompiledDataFolder + File;
171   Объявляет — const FDateTime AccessTimeStamp = FileManager.GetAccessTimeStamp(*(FullFilePath));
172   Если (AccessTimeStamp == FDateTime::MinValue())
174     Переходит к следующей итерации — continue;
178   Объявляет — const FTimespan TimeSpan = CurrentTime - AccessTimeStamp;
179   Если (TimeSpan.GetDays() > MaxAccessTimespan)
181     Вызывает FileManager.Delete(*FullFilePath)
```

<a id="sym-519593"></a>

## ConvertOptimizationLevel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 186 · function

```
int32 ConvertOptimizationLevel(ECustomizableObjectOptimizationLevel OptimizationLevel)
```

AST с фрагментами · строки 186–203

```
188 Выбор ветви — switch (OptimizationLevel)
190   Ветка ECustomizableObjectOptimizationLevel::None
191     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case ECustomizableObjectOptimizationLevel::Minimal: PRAGMA_ENABLE_DEPRECATION_WARNINGS return 0;
196   Ветка ECustomizableObjectOptimizationLevel::Maximum
197     Возвращает UE_MUTABLE_MAX_OPTIMIZATION
199   Ветка default
200     Вызывает unimplemented()
201     Возвращает 0
```

<a id="sym-519594"></a>

## GetCompileOnlySelectedParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 206 · function

```
TMap<FString,FString> GetCompileOnlySelectedParameters(const UCustomizableObjectInstance & Instance)
```

AST · строки 206–219

```
208 Объявляет — TMap<FString, FString> Parameters;
210 Объявляет — const TArray<FCustomizableObjectIntParameterValue>& IntParameters = Instance.GetPrivate()->GetDescriptor().IntParameters;
211 Вызывает Parameters.Reserve(IntParameters.Num())
213 Перебор — for (const FCustomizableObjectIntParameterValue& IntParam : IntParameters)
215   Вызывает Parameters.Add(IntParam.ParameterName, IntParam.ParameterValueName)
218 Возвращает Parameters
```

<a id="sym-519595"></a>

## ConvertDerivedDataCachePolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 222 · function

```
UE::DerivedData::ECachePolicy ConvertDerivedDataCachePolicy(ECustomizableObjectDDCPolicy InPolicy)
```

AST · строки 222–230

```
224 Выбор ветви — switch (InPolicy)
226   Ветка ECustomizableObjectDDCPolicy::Default
226     Возвращает UE::DerivedData::ECachePolicy::Default
227   Ветка ECustomizableObjectDDCPolicy::Local
227     Возвращает UE::DerivedData::ECachePolicy::Local
228   Ветка default
228     Возвращает UE::DerivedData::ECachePolicy::None
```

<a id="sym-519596"></a>

## GetDerivedDataCachePolicyForEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 233 · function

```
UE::DerivedData::ECachePolicy GetDerivedDataCachePolicyForEditor()
```

AST · строки 233–242

```
235 Если (UCustomizableObjectSystem::IsCreated() && CVarMutableDerivedDataCacheUsage.GetValueOnAnyThread())
237   Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
238   Возвращает ConvertDerivedDataCachePolicy(System->GetPrivate()->EditorSettings.EditorDerivedDataCachePolicy)
241 Возвращает UE::DerivedData::ECachePolicy::None
```

<a id="sym-519597"></a>

## FCustomizableObjectEditorModule::StartupModule

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 245 · function

```
void FCustomizableObjectEditorModule::StartupModule()
```

AST · строки 245–326

```
248 Вызывает DeleteUnusedMutableStreamedDataEditorFiles()
252 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
253 Вызывает RegisterCustomDetails(PropertyModule, UCONodeModifierEditSkeletalMeshSection::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierEditMeshSectionDetails::MakeInstance))
254 Вызывает RegisterCustomDetails(PropertyModule, UCONodeModifierExtendSkeletalMeshSection::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierExtendMeshSectionDetails::MakeInstance))
255 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierRemoveMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierRemoveMeshDetails::MakeInstance))
256 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierRemoveMeshBlocks::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierRemoveMeshBlocksDetails::MakeInstance))
257 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierMorphMeshSection::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierMorphMeshSectionDetails::MakeInstance))
258 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierClipMorph::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierClipMorphDetails::MakeInstance))
259 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierClipWithMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierBaseDetails::MakeInstance))
260 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierClipWithUVMask::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierBaseDetails::MakeInstance))
261 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierClipDeform::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierBaseDetails::MakeInstance))
262 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeModifierTransformInMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierBaseDetails::MakeInstance))
263 Вызывает RegisterCustomDetails(PropertyModule, UCONodeModifierTransformWithBone::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeModifierBaseDetails::MakeInstance))
264 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeObject::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeObjectDetails::MakeInstance))
265 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeObjectGroup::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeObjectGroupDetails::MakeInstance))
266 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeProjectorConstant::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeProjectorParameterDetails::MakeInstance))
267 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeExternalPin::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeExternalPinDetails::MakeInstance))
268 Вызывает RegisterCustomDetails(PropertyModule, UCONodeSkeletalMeshSection::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeMeshSectionDetails::MakeInstance))
269 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeSkeletalMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeSkeletalMeshDetails::MakeInstance))
270 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeStaticMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeDetails::MakeInstance))
271 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeTable::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeTableDetails::MakeInstance))
272 Вызывает RegisterCustomDetails(PropertyModule, UCONodeSkeletalMeshMake_V2::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeDetails::MakeInstance))
273 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeMacroInstance::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeMacroInstanceDetails::MakeInstance))
274 Вызывает RegisterCustomDetails(PropertyModule, UCONodeMaterialBreak::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeDetails::MakeInstance))
275 Вызывает RegisterCustomDetails(PropertyModule, UCONodeExternalOperation::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCONodeExternalOperationDetails::MakeInstance))
276 Вызывает RegisterCustomDetails(PropertyModule, UCONodeSkeletalMeshBreak_V2::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeDetails::MakeInstance))
277 Вызывает RegisterCustomDetails(PropertyModule, UCONodeSkeletalMeshModify::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeDetails::MakeInstance))
278 Вызывает RegisterCustomDetails(PropertyModule, UCONodeComponentSkeletalMesh::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeDetails::MakeInstance))
279 Вызывает RegisterCustomDetails(PropertyModule, UCONodeExternalTypeParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
280 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeColorParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
281 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeEnumParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
282 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeFloatParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
283 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeMaterialParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
284 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeProjectorParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeProjectorParameterDetails::MakeInstance))
285 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeSkeletalMeshParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeSkeletalMeshParameterDetails::MakeInstance))
286 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeTextureParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
287 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectNodeTransformParameter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectNodeParameterDetails::MakeInstance))
290 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObject::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectDetails::MakeInstance))
291 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectInstance::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableInstanceDetails::MakeInstance))
292 Вызывает RegisterCustomDetails(PropertyModule, UCustomSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectCustomSettingsDetails::MakeInstance))
293 Вызывает RegisterCustomDetails(PropertyModule, UCustomizableObjectMacro::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectMacroDetails::MakeInstance))
296 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("CustomizableObjectIdentifier", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCustomizableObjectIdentifierCustomization::MakeInstance))
297 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(NAME_StrProperty, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCustomizableObjectStateParameterSelector::MakeInstance), MakeShared<FStatePropertyTypeIdentifier>())
298 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FCustomizableObjectVariation::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCustomizableObjectVariationCustomization::MakeInstance))
299 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FCustomizableObjectTextureVariation::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCustomizableObjectVariationCustomization::MakeInstance))
300 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FTableNodeCompilationFilter::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCustomizableObjectNodeTableCompilationFilterEditor::MakeInstance))
301 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("InstancedStruct", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FExternalTypeCustomization::MakeInstance), MakeShared<FExternalTypeTypeIdentifier>())
303 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
305 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UCustomizableObjectSkeletalMesh::StaticClass(), UCustomizableObjectSkeletalMeshThumbnailRenderer::StaticClass())
308 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this,&FCustomizableObjectEditorModule::RegisterFactory)
311 Вызывает FCustomizableObjectEditorStyle::Initialize()
313 Вызывает RegisterSettings()
316 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
317 Вызывает MessageLogModule.RegisterLogListing(FName("Mutable"), LOCTEXT("MutableLog", "Mutable"))
319 Записывает в CustomizableObjectEditor_ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
320 Записывает в CustomizableObjectEditor_MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
322 Записывает в LaunchCOIECommand значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("mutable.OpenCOIE"), TEXT("Looks for a Customizable Object Instance within the player pawn and opens its Customizable Object Instance Editor. Specify slot ID to control which component is edited."), FConsoleCommandWithArgsDelegate::CreateStatic(&FCustomizableObjectEditorModule::OpenCOIE))
```

<a id="sym-519598"></a>

## FCustomizableObjectEditorModule::ShutdownModule

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 329 · function

```
void FCustomizableObjectEditorModule::ShutdownModule()
```

AST · строки 329–356

```
331 Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
333 Если ( FModuleManager::Get().IsModuleLoaded( "PropertyEditor" ) )
335   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
338   Перебор — for (const auto& ClassName : RegisteredCustomDetails)
340     Вызывает PropertyModule.UnregisterCustomClassLayout(ClassName)
344   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("CustomizableObjectIdentifier")
345   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(NAME_StrProperty)
347   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
350 Вызывает CustomizableObjectEditor_ToolBarExtensibilityManager.Reset()
351 Вызывает CustomizableObjectEditor_MenuExtensibilityManager.Reset()
353 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
355 Вызывает FCustomizableObjectEditorStyle::Shutdown()
```

<a id="sym-519599"></a>

## FCustomizableObjectEditorModule::GetLogger

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 359 · function

```
FCustomizableObjectEditorLogger & FCustomizableObjectEditorModule::GetLogger()
```

Границы Ctags · строки 359–362

```
361 Возвращает Logger
```

<a id="sym-519600"></a>

## FCustomizableObjectEditorModule::HandleSettingsSaved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 365 · function

```
bool FCustomizableObjectEditorModule::HandleSettingsSaved()
```

AST · строки 365–384

```
367 Объявляет — UCustomizableObjectEditorSettings* CustomizableObjectSettings = GetMutableDefault<UCustomizableObjectEditorSettings>();
369 Если (CustomizableObjectSettings != nullptr)
371   Вызывает CustomizableObjectSettings->SaveConfig()
373   Объявляет — FEditorCompileSettings CompileSettings;
374   Записывает в CompileSettings.bIsMutableEnabled значение !CustomizableObjectSettings->bDisableMutableCompileInEditor
375   Записывает в CompileSettings.bEnableAutomaticCompilation значение CustomizableObjectSettings->bEnableAutomaticCompilation
376   Записывает в CompileSettings.bCompileObjectsSynchronously значение CustomizableObjectSettings->bCompileObjectsSynchronously
377   Записывает в CompileSettings.EditorDerivedDataCachePolicy значение CustomizableObjectSettings->EditorDerivedDataCachePolicy
378   Записывает в CompileSettings.CookDerivedDataCachePolicy значение CustomizableObjectSettings->CookDerivedDataCachePolicy
380   Вызывает UCustomizableObjectSystem::GetInstance()->EditorSettingsChanged(CompileSettings)
383 Возвращает true
```

<a id="sym-519601"></a>

## FCustomizableObjectEditorModule::RegisterSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 387 · function

```
void FCustomizableObjectEditorModule::RegisterSettings()
```

AST · строки 387–425

```
389 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
391 Если (SettingsModule != nullptr)
393   Объявляет — UCustomizableObjectEditorSettings* EditorSettings = GetMutableDefault<UCustomizableObjectEditorSettings>();
395   Объявляет — ISettingsSectionPtr SettingsSectionPtr = SettingsModule->RegisterSettings("Editor", "Plugins", "CustomizableObjectSettings", LOCTEXT("MutableEditorSettings_Setting", "Mutable"), LOCTEXT("MutableEditorSettings_Setting_Desc", "Mutable Settings"), EditorSettings);
400   Если (SettingsSectionPtr.IsValid())
402     Вызывает SettingsSectionPtr->OnModified().BindRaw(this, &FCustomizableObjectEditorModule::HandleSettingsSaved)
405   Если (UCustomizableObjectSystem::GetInstance() != nullptr)
407     Если (EditorSettings != nullptr)
409       Объявляет — FEditorCompileSettings CompileSettings;
410       Записывает в CompileSettings.bIsMutableEnabled значение !EditorSettings->bDisableMutableCompileInEditor
411       Записывает в CompileSettings.bEnableAutomaticCompilation значение EditorSettings->bEnableAutomaticCompilation
412       Записывает в CompileSettings.bCompileObjectsSynchronously значение EditorSettings->bCompileObjectsSynchronously
413       Записывает в CompileSettings.EditorDerivedDataCachePolicy значение EditorSettings->EditorDerivedDataCachePolicy
414       Записывает в CompileSettings.CookDerivedDataCachePolicy значение EditorSettings->CookDerivedDataCachePolicy
416       Вызывает UCustomizableObjectSystem::GetInstance()->EditorSettingsChanged(CompileSettings)
420   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "CustomizableObjectSettings", LOCTEXT("MutableProjectSettings_Setting", "Mutable"), LOCTEXT("MutableProjectSettings_Setting_Desc", "Mutable Settings"), GetMutableDefault<UCustomizableObjectProjectSettings>())
```

<a id="sym-519602"></a>

## FCustomizableObjectEditorModule::RegisterCustomDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 428 · function

```
void FCustomizableObjectEditorModule::RegisterCustomDetails(FPropertyEditorModule & PropertyModule,const UClass * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 428–434

```
430 Объявляет — const FName ClassName = FName(Class->GetName());
431 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, DetailLayoutDelegate)
433 Вызывает RegisteredCustomDetails.Add(ClassName)
```

<a id="sym-519603"></a>

## FCustomizableObjectEditorModule::OpenCOIE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 437 · function

```
void FCustomizableObjectEditorModule::OpenCOIE(const TArray<FString> & Arguments)
```

AST · строки 437–481

```
439 Объявляет — int32 SlotID = INDEX_NONE;
440 Если (Arguments.Num() >= 1)
442   Записывает в SlotID значение FCString::Atoi(*Arguments[0])
445 Объявляет — const UWorld* CurrentWorld = []() -> const UWorld* { UWorld* WorldForCurrentCOI = nullptr; const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts(); for (const FWorldContext& Context : WorldContexts) { if ((Context.WorldType == EWorldType::Game) && (Context.World() != NULL)) { WorldForCurrentCOI = Context.World(); } } // Fall back to GWorld if we don't actually have a world. if (WorldForCurrentCOI == nullptr) { WorldForCurrentCOI = GWorld; } return WorldForCurrentCOI; }();
463 Объявляет — const int32 PlayerIndex = 0;
466 Если (UCustomizableObjectInstanceUsage* SelectedCustomizableObjectInstanceUsage = GetPlayerCustomizableObjectInstanceUsage(SlotID, CurrentWorld, PlayerIndex))
468   Если (UCustomizableObjectInstance* COInstance = SelectedCustomizableObjectInstanceUsage->GetCustomizableObjectInstance())
470     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
471     Объявляет — TWeakPtr<IAssetTypeActions> WeakAssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(UCustomizableObjectInstance::StaticClass());
473     Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = WeakAssetTypeActions.Pin())
475       Объявляет — TArray<UObject*> AssetsToEdit;
476       Вызывает AssetsToEdit.Add(COInstance)
477       Вызывает AssetTypeActions->OpenAssetEditor(AssetsToEdit)
```

<a id="sym-519604"></a>

## FCustomizableObjectEditorModule::OpenCOIE::__anon12d001a70102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 446 · function

```
const UWorld * FCustomizableObjectEditorModule::OpenCOIE::__anon12d001a70102()
```

Лямбда AST · строки 446–462

```
445 Захват лямбды — []
447 Объявляет — UWorld* WorldForCurrentCOI = nullptr;
448 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
449 Перебор — for (const FWorldContext& Context : WorldContexts)
451   Если ((Context.WorldType == EWorldType::Game) && (Context.World() != NULL))
453     Записывает в WorldForCurrentCOI значение Context.World()
457 Если (WorldForCurrentCOI == nullptr)
459   Записывает в WorldForCurrentCOI значение GWorld
461 Возвращает WorldForCurrentCOI
```

<a id="sym-519605"></a>

## FCustomizableObjectEditorModule::RegisterFactory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 484 · function

```
void FCustomizableObjectEditorModule::RegisterFactory()
```

AST · строки 484–494

```
486 Если (GEditor)
488   Вызывает GEditor->ActorFactories.Add(NewObject<UCustomizableObjectInstanceFactory>())
489   Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
491     Вызывает PlacementSubsystem->RegisterAssetFactory(NewObject<UCustomizableObjectInstanceFactory>())
```

<a id="sym-519606"></a>

## GetReferencingCustomizableObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 498 · function

```
void GetReferencingCustomizableObjects(FName CustomizableObjectName,TArray<FName> & VisitedObjectNames,TArray<FAssetData> & ReferencingAssets)
```

AST · строки 498–543

```
500 Если (VisitedObjectNames.Contains(CustomizableObjectName))
502   Завершает вызов без значения
505 Вызывает VisitedObjectNames.Add(CustomizableObjectName)
507 Объявляет — TArray<FName> ReferencedObjectNames;
509 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
510 Вызывает AssetRegistryModule.Get().GetReferencers(CustomizableObjectName, ReferencedObjectNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
513 Вызывает ReferencedObjectNames.Sort([](const FName& A, const FName& B) { return A.LexicalLess(B); })
518 Объявляет — TArray<FAssetData> AssetDataArray;
520 Объявляет — FARFilter Filter;
521 Записывает в Filter.PackageNames значение MoveTemp(ReferencedObjectNames)
522 Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
524 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetDataArray)
527 Вызывает AssetDataArray.Sort([](const FAssetData& A, const FAssetData& B) { return A.PackageName.LexicalLess(B.PackageName); })
532 Перебор — for (FAssetData AssetData : AssetDataArray)
534   Если (AssetData.GetClass() == UCustomizableObject::StaticClass())
536     Объявляет — FName ReferencedObjectName = AssetData.GetPackage()->GetFName();
538     Вызывает ReferencingAssets.Add(AssetData)
540     Вызывает GetReferencingCustomizableObjects(ReferencedObjectName, VisitedObjectNames, ReferencingAssets)
```

<a id="sym-519607"></a>

## GetReferencingCustomizableObjects::__anon12d001a70202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 514 · function

```
GetReferencingCustomizableObjects::__anon12d001a70202(const FName& A, const FName& B)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — []
515 Возвращает A.LexicalLess(B)
```

<a id="sym-519608"></a>

## GetReferencingCustomizableObjects::__anon12d001a70302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 528 · function

```
GetReferencingCustomizableObjects::__anon12d001a70302(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — []
529 Возвращает A.PackageName.LexicalLess(B.PackageName)
```

<a id="sym-519609"></a>

## GetReferencingPackages

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 546 · function

```
void GetReferencingPackages(const UCustomizableObject & Object,TArray<FAssetData> & ReferencingAssets)
```

AST · строки 546–580

```
549 Объявляет — TArray<FName> VisitedObjectNames;
550 Вызывает GetReferencingCustomizableObjects(Object.GetPackage()->GetFName(), VisitedObjectNames, ReferencingAssets)
553 Объявляет — TArray<FAssetData> ReferencingCustomizableObjects = ReferencingAssets;
554 Перебор — for (const FAssetData& ReferencingCustomizableObject : ReferencingCustomizableObjects)
556   Объявляет — const TSoftObjectPtr SoftObjectPtr(ReferencingCustomizableObject.ToSoftObjectPath());
558   Объявляет — const UCustomizableObject* ChildCustomizableObject = Cast<UCustomizableObject>(UE::Mutable::Private::LoadObject(SoftObjectPtr));
559   Если (!ChildCustomizableObject)
561     Переходит к следующей итерации — continue;
564   Объявляет — TArray<UCustomizableObjectNodeTable*> TableNodes;
565   Вызывает ChildCustomizableObject->GetPrivate()->GetSource()->GetNodesOfClass(TableNodes)
567   Перебор — for (const UCustomizableObjectNodeTable* TableNode : TableNodes)
569     Объявляет — TArray<FAssetData> DataTableAssets = TableNode->GetParentTables();
571     Перебор — for (const FAssetData& DataTableAsset : DataTableAssets)
573       Если (DataTableAsset.IsValid())
575         Вызывает ReferencingAssets.AddUnique(DataTableAsset)
```

<a id="sym-519610"></a>

## FCustomizableObjectEditorModule::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 583 · function

```
bool FCustomizableObjectEditorModule::IsCompilationOutOfDate(const UCustomizableObject & Object,bool bSkipIndirectReferences,TArray<FName> & OutOfDatePackages,TArray<FName> & OutAddedPackages,TArray<FName> & OutRemovedPackages,bool & bOutReleaseVersion) const
```

AST · строки 583–599

```
585 Объявляет — bool Result;
587 Объявляет — auto Callback = [&](bool bOutOfDate, bool bVersionDiff, TArray<FName> OfDatePackages, TArray<FName> AddedPackages, TArray<FName> RemovedPackages) { Result = bOutOfDate; OutOfDatePackages = OfDatePackages; OutAddedPackages = AddedPackages; OutRemovedPackages = RemovedPackages; bOutReleaseVersion = bVersionDiff; };
596 Вызывает IsCompilationOutOfDate(Object, bSkipIndirectReferences, TNumericLimits<float>::Max(), Callback)
598 Возвращает Result
```

<a id="sym-519611"></a>

## FCustomizableObjectEditorModule::IsCompilationOutOfDate::__anon12d001a70402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 588 · function

```
FCustomizableObjectEditorModule::IsCompilationOutOfDate::__anon12d001a70402(bool bOutOfDate, bool bVersionDiff, TArray<FName> OfDatePackages, TArray<FName> AddedPackages, TArray<FName> RemovedPackages)
```

Лямбда AST · строки 588–594

```
587 Захват лямбды — [&]
589 Записывает в Result значение bOutOfDate
590 Записывает в OutOfDatePackages значение OfDatePackages
591 Записывает в OutAddedPackages значение AddedPackages
592 Записывает в OutRemovedPackages значение RemovedPackages
593 Записывает в bOutReleaseVersion значение bVersionDiff
```

<a id="sym-519612"></a>

## IsCompilationOutOfDate_Async

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 622 · function

```
void IsCompilationOutOfDate_Async(const TSharedRef<FCompilationOutOfDateContext> & Context)
```

AST с фрагментами · строки 622–678

```
624 Вызывает MUTABLE_EDITOR_CPUPROFILER_SCOPE(IsCompilationOutOfDate_Async)
626 Вызывает check(IsInGameThread())
628 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
630 Объявляет — const double StartTime = FPlatformTime::Seconds();
632 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Context->MaxTime && Context->IndexParticipatingObject < Context->ParticipatingObjects.Num())
635   Объявляет — const TPair<FName, FGuid>& ParticipatingObject = Context->ParticipatingObjects[Context->IndexParticipatingObject];
637   Объявляет — TSoftObjectPtr SoftObjectPtr(FSoftObjectPath(ParticipatingObject.Key.ToString()));
638   Если (SoftObjectPtr)
640     Объявляет — const FGuid PackageGuid = TruncatePackageSavedHash(SoftObjectPtr->GetPackage()->GetSavedHash());
641     Если (PackageGuid != ParticipatingObject.Value)
643       Вызывает Context->OutOfDatePackages.Add(ParticipatingObject.Key)
646   Иначе
648     Объявляет — FAssetPackageData AssetPackageData;
649     Объявляет — const UE::AssetRegistry::EExists Result = AssetRegistry.TryGetAssetPackageData(ParticipatingObject.Key, AssetPackageData);
651     Если (Result != UE::AssetRegistry::EExists::Exists)
653       Вызывает Context->RemovedPackages.Add(ParticipatingObject.Key)
656     Объявляет — const FGuid PackageGuid = TruncatePackageSavedHash(AssetPackageData.GetPackageSavedHash());
657     Если (PackageGuid != ParticipatingObject.Value)
659       Вызывает Context->OutOfDatePackages.Add(ParticipatingObject.Key)
663   Операция — ++Context->IndexParticipatingObject
666 Если (Context->IndexParticipatingObject == Context->ParticipatingObjects.Num())
668   Объявляет — const bool bOutOfDate = Context->bVersionDiff || !Context->OutOfDatePackages.IsEmpty() || !Context->AddedPackages.IsEmpty() || !Context->RemovedPackages.IsEmpty();
669   Вызывает Context->Callback(bOutOfDate, Context->bVersionDiff, Context->OutOfDatePackages, Context->AddedPackages, Context->RemovedPackages)
671 Иначе
671   Если (GEditor)
673     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([=]() { IsCompilationOutOfDate_Async(Context); })
```

<a id="sym-519613"></a>

## IsCompilationOutOfDate_Async::__anon12d001a70502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 674 · function

```
IsCompilationOutOfDate_Async::__anon12d001a70502()
```

Лямбда AST · строки 674–676

```
673 Захват лямбды — [=]
675 Вызывает IsCompilationOutOfDate_Async(Context)
```

<a id="sym-519614"></a>

## FCustomizableObjectEditorModule::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 681 · function

```
void FCustomizableObjectEditorModule::IsCompilationOutOfDate(const UCustomizableObject & Object,bool bSkipIndirectReferences,float MaxTime,const IsCompilationOutOfDateCallback & Callback) const
```

AST с фрагментами · строки 681–770

```
683 Вызывает MUTABLE_EDITOR_CPUPROFILER_SCOPE(FCustomizableObjectEditorModule::IsCompilationOutOfDate)
685 Вызывает check(IsInGameThread())
691 Объявляет — const UModelResources* ModelResources = Object.GetPrivate()->GetModelResources();
692 Если (!ModelResources)
694   Вызывает Callback(true, false, {}, {}, {})
695   Завершает вызов без значения
698 Объявляет — TSharedRef<FCompilationOutOfDateContext> Context = MakeShared<FCompilationOutOfDateContext>();
699 Записывает в Context->ParticipatingObjects значение ModelResources->ParticipatingObjects.Array()
700 Записывает в Context->MaxTime значение MaxTime
701 Записывает в Context->Callback значение Callback
703 Записывает в Context->bVersionDiff значение false
704 Если (ICustomizableObjectVersionBridgeInterface* VersionBridge = Cast<ICustomizableObjectVersionBridgeInterface>(Object.VersionBridge))
706   Записывает в Context->bVersionDiff значение ModelResources->ReleaseVersion != VersionBridge->GetCurrentVersionAsString()
709 Перебор — for (TPair<TObjectPtr<const UScriptStruct>, unsigned> Pair : Object.GetPrivate()->GetModelResources()->ExternalOperationVersions)
711   Объявляет — FInstancedStruct OperationInstancedStruct;
712   Вызывает OperationInstancedStruct.InitializeAs(Pair.Key)
714   Объявляет — const UE::Mutable::FExternalOperation* Operation = OperationInstancedStruct.GetPtr<UE::Mutable::FExternalOperation>();
715   Если (!Operation)
717     Записывает в Context->bExternalOperationVersionDiff значение true
718     Выходит из ближайшего цикла или switch — break;
721   Если (Operation->GetVersion() != Pair.Value)
723     Записывает в Context->bExternalOperationVersionDiff значение true
724     Выходит из ближайшего цикла или switch — break;
728 Вызывает check(MaxTime == TNumericLimits<float>::Max() || bSkipIndirectReferences)
731 Если (!bSkipIndirectReferences)
733   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
735   Объявляет — const TMap<FName, FGuid>& OldParticipatingObjects = ModelResources->ParticipatingObjects;
737   Объявляет — const int32 Num = OldParticipatingObjects.Num();
739   Вызывает Context->AddedPackages.Reserve(Num)
743   Объявляет — TMap<FName, FGuid> ParticipatingObjects = GetParticipatingObjects(&Object);
745   Перебор — for (const TTuple<FName, FGuid>& ParticipatingObject : ParticipatingObjects)
749     Если (!OldParticipatingObjects.Contains(ParticipatingObject.Key))
751       Вызывает Context->AddedPackages.AddUnique(ParticipatingObject.Key)
755   Перебор — for (const TTuple<FName, FGuid>& OldParticipatingObject : OldParticipatingObjects)
757     Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(OldParticipatingObject.Key.ToString()));
758     Если (AssetData.AssetClassPath == UCustomizableObject::StaticClass()->GetClassPathName() || AssetData.AssetClassPath == UDataTable::StaticClass()->GetClassPathName())
761       Если (!ParticipatingObjects.Contains(OldParticipatingObject.Key))
763         Вызывает Context->RemovedPackages.AddUnique(OldParticipatingObject.Key)
769 Вызывает IsCompilationOutOfDate_Async(Context)
```

<a id="sym-519615"></a>

## FCustomizableObjectEditorModule::IsRootObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 773 · function

```
bool FCustomizableObjectEditorModule::IsRootObject(const UCustomizableObject & Object) const
```

Возвращает результат GraphTraversal::IsRootObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает GraphTraversal::IsRootObject(Object)
```

<a id="sym-519616"></a>

## FCustomizableObjectEditorModule::GetCurrentReleaseVersionForObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 778 · function

```
FString FCustomizableObjectEditorModule::GetCurrentReleaseVersionForObject(const UCustomizableObject & Object) const
```

AST · строки 778–791

```
780 Если (Object.VersionBridge && Object.VersionBridge->GetClass()->ImplementsInterface(UCustomizableObjectVersionBridgeInterface::StaticClass()))
782   Объявляет — ICustomizableObjectVersionBridgeInterface* CustomizableObjectVersionBridgeInterface = Cast<ICustomizableObjectVersionBridgeInterface>(Object.VersionBridge);
784   Если (CustomizableObjectVersionBridgeInterface)
786     Возвращает CustomizableObjectVersionBridgeInterface->GetCurrentVersionAsString()
790 Возвращает FString()
```

<a id="sym-519617"></a>

## FCustomizableObjectEditorModule::GetRootObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 794 · function

```
UCustomizableObject * FCustomizableObjectEditorModule::GetRootObject(UCustomizableObject * ChildObject) const
```

Возвращает результат GraphTraversal::GetRootObject с аргументами ChildObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает GraphTraversal::GetRootObject(ChildObject)
```

<a id="sym-519618"></a>

## FCustomizableObjectEditorModule::GetRootObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 800 · function

```
const UCustomizableObject * FCustomizableObjectEditorModule::GetRootObject(const UCustomizableObject * ChildObject) const
```

Возвращает результат GraphTraversal::GetRootObject с аргументами ChildObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает GraphTraversal::GetRootObject(ChildObject)
```

<a id="sym-519619"></a>

## FCustomizableObjectEditorModule::GetAllObjectsInGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 806 · function

```
void FCustomizableObjectEditorModule::GetAllObjectsInGraph(UCustomizableObject * Object,TSet<UCustomizableObject * > & OutRelated) const
```

Передаёт управление GraphTraversal::GetAllObjectsInGraph с аргументами Object, OutRelated. Сам вызов записан как отдельная инструкция.

AST · строки 806–809

```
808 Вызывает GraphTraversal::GetAllObjectsInGraph(Object, OutRelated)
```

<a id="sym-519620"></a>

## FCustomizableObjectEditorModule::OnUpstreamCOsLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 812 · function

```
void FCustomizableObjectEditorModule::OnUpstreamCOsLoaded(UCustomizableObject * Object) const
```

AST с фрагментами · строки 812–820

```
814 Фрагмент с неоднозначным синтаксисом — check(Object) const
815 Объявляет — int32 CustomVersion = Object->GetLinkerCustomVersion(FCustomizableObjectCustomVersion::GUID);
816 Цикл — for (int32 Version = CustomVersion + 1; Version <= FCustomizableObjectCustomVersion::LatestVersion; ++Version)
818   Вызывает OnUpstreamCOsLoadedFixup(Object, Version)
```

<a id="sym-519621"></a>

## FCustomizableObjectEditorModule::OnUpstreamCOsLoadedFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 823 · function

```
void FCustomizableObjectEditorModule::OnUpstreamCOsLoadedFixup(UCustomizableObject * Object,int32 CustomizableObjectCustomVersion) const
```

AST с фрагментами · строки 823–846

```
825 Если (CustomizableObjectCustomVersion == FCustomizableObjectCustomVersion::MovedLODSettingsToMeshComponentNode)
827   Фрагмент с неоднозначным синтаксисом — check(Object) const
828   Объявляет — UCustomizableObject* RootObject = GetRootObject(Object);
829   Вызывает check(RootObject)
831   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FMutableLODSettings RootObjectLODSettings = RootObject->LODSettings;
833   Записывает в Object->LODSettings значение RootObjectLODSettings
834   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Override the LOD Settings found in the UCustomizableObjectNodeComponentMesh of this CO using the LODSettings of the parent CO { TArray<UCustomizableObjectNodeComponentMesh*> ComponentMeshNodes; Object->GetPrivate()->GetSource()->GetNodesOfClass<UCustomizableObjectNodeComponentMesh>(ComponentMeshNodes)
840   Перебор — for (UCustomizableObjectNodeComponentMesh* ComponentNode : ComponentMeshNodes)
842     Записывает в ComponentNode->LODSettings_DEPRECATED значение RootObjectLODSettings
```

<a id="sym-519622"></a>

## FCustomizableObjectEditorModule::BakeCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 850 · function

```
void FCustomizableObjectEditorModule::BakeCustomizableObjectInstance(UCustomizableObjectInstance * InTargetInstance,const FBakingConfiguration & InBakingConfig)
```

AST · строки 850–866

```
852 Объявляет — UCustomizableObjectInstanceBaker* InstanceBaker = NewObject<UCustomizableObjectInstanceBaker>();
855 Вызывает InstanceBaker->AddToRoot()
858 Объявляет — const TSharedPtr<FOnBakerFinishedWork> OnBakerFinishedWorkCallback = MakeShared<FOnBakerFinishedWork>();
859 Вызывает OnBakerFinishedWorkCallback->BindLambda([InstanceBaker] { InstanceBaker->RemoveFromRoot(); })
865 Вызывает InstanceBaker->BakeInstance(InTargetInstance, InBakingConfig, OnBakerFinishedWorkCallback)
```

<a id="sym-519623"></a>

## FCustomizableObjectEditorModule::BakeCustomizableObjectInstance::__anon12d001a70602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 860 · function

```
FCustomizableObjectEditorModule::BakeCustomizableObjectInstance::__anon12d001a70602
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [InstanceBaker]
861 Вызывает InstanceBaker->RemoveFromRoot()
```

<a id="sym-519624"></a>

## FCustomizableObjectEditorModule::EvictSkeletalMeshThumbnailScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 869 · function

```
void FCustomizableObjectEditorModule::EvictSkeletalMeshThumbnailScene(USkeletalMesh * SkeletalMesh) const
```

AST · строки 869–888

```
871 Если (!SkeletalMesh)
873   Завершает вызов без значения
876 Объявляет — FThumbnailRenderingInfo* RenderingInfo = UThumbnailManager::Get().GetRenderingInfo(SkeletalMesh);
878 Если (!RenderingInfo)
880   Завершает вызов без значения
883 Если (UCustomizableObjectSkeletalMeshThumbnailRenderer* ThumbnailRenderer = Cast<UCustomizableObjectSkeletalMeshThumbnailRenderer>(RenderingInfo->Renderer))
886   Вызывает ThumbnailRenderer->EvictThumbnailScene(SkeletalMesh)
```

<a id="sym-519625"></a>

## FCustomizableObjectEditorModule::GetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 891 · function

```
USkeletalMesh * FCustomizableObjectEditorModule::GetReferenceSkeletalMesh(const UCustomizableObject & Object,const FName & ComponentName) const
```

AST с фрагментами · строки 891–914

```
893 Объявляет — TSet<UCustomizableObject*> Objects;
894 Вызывает GetAllObjectsInGraph(const_cast<UCustomizableObject*>(&Object), Objects)
896 Перебор — for (const UCustomizableObject* CurrentObject : Objects)
898   Объявляет — TObjectPtr<UEdGraph> Source = CurrentObject->GetPrivate()->GetSource();
899   Вызывает check(Source)
901   Перебор — for (TObjectPtr<UEdGraphNode> Node : CurrentObject->GetPrivate()->GetSource()->Nodes)
903     Если (const UCONodeComponentSkeletalMesh* NodeComponentMesh = Cast<UCONodeComponentSkeletalMesh>(Node))
905       Если (NodeComponentMesh->GetComponentName() == ComponentName)
907         Возвращает NodeComponentMesh->ReferenceSkeletalMesh
913 Возвращает {}
```

<a id="sym-519626"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 917 · function

```
TMap<FName,FGuid> FCustomizableObjectEditorModule::GetParticipatingObjects(const UCustomizableObject * Object,const FCompilationOptions * InOptions) const
```

AST · строки 917–1170

```
919 Вызывает MUTABLE_EDITOR_CPUPROFILER_SCOPE(FCustomizableObjectEditorModule::GetParticipatingObjects)
921 Объявляет — FCompilationOptions Options = InOptions ? *InOptions : GetCompilationOptions(*Object);
922 Объявляет — TSharedPtr<FMutableCompilationContext> CompilationContext = MakeShared<FMutableCompilationContext>(Object, nullptr, Options);
923 Объявляет — FMutableGraphGenerationContext Context(CompilationContext);
925 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
928 Объявляет — TMap<FName, FGuid> Result;
930 Объявляет — auto VisitDependencies = [&AssetRegistry](const FSoftObjectPath& RootAsset, const TArray<UClass*>& FilterClasses, bool bRecursively, const TFunction<void(const FSoftObjectPath&)>& VisitFunc) { TArray<FSoftObjectPath> References; TArray<FName> PackageDependencies; AssetRegistry.GetDependencies(RootAsset.GetLongPackageFName(), PackageDependencies); FARFilter Filter; Filter.bRecursivePaths = bRecursively; Filter.bIncludeOnlyOnDiskAssets = IsRunningCookCommandlet(); // When cooking, only enumerate on-disk assets- avoids indeterministic results for (const FName& PackageName : PackageDependencies) { if (!PackageName.ToString().StartsWith(TEXT("/TempAutosave"))) { Filter.PackageNames.Add(PackageName); } } TArray<FAssetData> AssetDataArray; AssetRegistry.GetAssets(Filter, AssetDataArray); // Required to be deterministic. AssetDataArray.Sort([](const FAssetData& A, const FAssetData& B) { return A.PackageName.LexicalLess(B.PackageName); }); for (const FAssetData& Asset : AssetDataArray) { if (!FilterClasses.Contains(Asset.GetClass(EResolveClass::Yes))) { VisitFunc(Asset.GetSoftObjectPath()); } } };
968 Объявляет — auto AddObject = [&Result](UObject* Candidate) { if (Candidate) { // TODO UE-226453 const FGuid PackageGuid = TruncatePackageSavedHash(Candidate->GetPackage()->GetSavedHash()); FName PackageName = Candidate->GetPackage()->GetFName(); Result.Emplace(PackageName, PackageGuid); } };
979 Объявляет — auto AddObjectSoft = [&Result, &AssetRegistry](const FSoftObjectPath& SoftPath) { FAssetPackageData AssetPackageData; const UE::AssetRegistry::EExists Query = AssetRegistry.TryGetAssetPackageData(SoftPath.GetLongPackageFName(), AssetPackageData); if (Query != UE::AssetRegistry::EExists::Exists) { return; } const FGuid PackageGuid = TruncatePackageSavedHash(AssetPackageData.GetPackageSavedHash()); Result.Emplace(SoftPath.GetLongPackageFName(), PackageGuid); };
992 Объявляет — auto Visit = [&](UCustomizableObjectNode& Node) { if (UCustomizableObjectNodeObject* NodeObject = Cast<UCustomizableObjectNodeObject>(&Node)) { AddObject(GraphTraversal::GetObject(*NodeObject)); } if (UCustomizableObjectNodeSkeletalMesh* SkeletalNode = Cast<UCustomizableObjectNodeSkeletalMesh>(&Node)) { { const FSoftObjectPath SoftObjectPath = SkeletalNode->AnimInstance.ToSoftObjectPath(); AddObjectSoft(SoftObjectPath); VisitDependencies(SoftObjectPath, { UAnimBlueprint::StaticClass() }, false, AddObjectSoft); } { const FSoftObjectPath SoftObjectPath = SkeletalNode->SkeletalMesh.ToSoftObjectPath(); AddObjectSoft(SoftObjectPath); VisitDependencies(SoftObjectPath, { UPhysicsAsset::StaticClass(), USkeleton::StaticClass() }, false, AddObjectSoft); VisitDependencies(SoftObjectPath, { UTexture::StaticClass() }, true, AddObjectSoft); } } else if (UCustomizableObjectNodeStaticMesh* StaticMeshNode = Cast<UCustomizableObjectNodeStaticMesh>(&Node)) { const FSoftObjectPath SoftObjectPath = StaticMeshNode->StaticMesh.ToSoftObjectPath(); AddObjectSoft(SoftObjectPath); } else if (UCustomizableObjectNodeAnimationPose* PoseNode = Cast<UCustomizableObjectNodeAnimationPose>(&Node)) { AddObjectSoft(PoseNode->PoseAsset); } else if (UCustomizableObjectNodeCurve* CurveNode = Cast<UCustomizableObjectNodeCurve>(&Node)) { AddObjectSoft(CurveNode->CurveAsset); } else if (UCONodeComponentSkeletalMesh* CompNode = Cast<UCONodeComponentSkeletalMesh>(&Node)) { AddObjectSoft(CompNode->ReferenceSkeletalMesh); } else if (UCustomizableObjectNodeTexture* TexNode = Cast<UCustomizableObjectNodeTexture>(&Node)) { AddObjectSoft(TexNode->Texture); } else if (UCustomizableObjectNodeTextureProject* ProjectNode = Cast<UCustomizableObjectNodeTextureProject>(&Node)) { AddObjectSoft(ProjectNode->ReferenceTexture); } else if (UCustomizableObjectNodeTextureTransform* TransformNode = Cast<UCustomizableObjectNodeTextureTransform>(&Node)) { AddObjectSoft(TransformNode->ReferenceTexture); } else if (UCustomizableObjectNodeSkeletalMeshParameter* MeshParamNode = Cast<UCustomizableObjectNodeSkeletalMeshParameter>(&Node)) { AddObjectSoft(MeshParamNode->DefaultValue.ToSoftObjectPath()); AddObjectSoft(MeshParamNode->ReferenceValue.ToSoftObjectPath()); } else if (UCustomizableObjectNodeTextureParameter* TextureParameterNode = Cast<UCustomizableObjectNodeTextureParameter>(&Node)) { AddObjectSoft(TextureParameterNode->DefaultValue); AddObjectSoft(TextureParameterNode->ReferenceValue); } else if (UCustomizableObjectNodeMaterialParameter* MaterialParamNode = Cast<UCustomizableObjectNodeMaterialParameter>(&Node)) { AddObjectSoft(MaterialParamNode->DefaultValue.ToSoftObjectPath()); AddObjectSoft(MaterialParamNode->ReferenceValue.ToSoftObjectPath()); } else if (UCONodeSkeletalMeshSection* MeshSectionNode = Cast<UCONodeSkeletalMeshSection>(&Node)) { AddObjectSoft(MeshSectionNode->GetMaterial()); int32 NumImages = MeshSectionNode->GetNumParameters(EMaterialParameterType::Texture); for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex) { AddObject(MeshSectionNode->GetImageReferenceTexture(ImageIndex)); } } else if (UCONodeMaterialModify* MaterialModifyNode = Cast<UCONodeMaterialModify>(&Node)) { TArray<FEdGraphPinReference> MaterialTextureParameterPins; MaterialModifyNode->GetMaterialTextureParameterPins(MaterialTextureParameterPins); for (FEdGraphPinReference MaterialTextureParameterPin : MaterialTextureParameterPins) { AddObjectSoft(MaterialModifyNode->GetTexturePinParameterReferenceTexture(*MaterialTextureParameterPin.Get()).ToSoftObjectPath()); } } else if (UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(&Node)) { UDataTable* DataTable = nullptr; if (TableNode->TableDataGatheringMode == ETableDataGatheringSource::ETDGM_AssetRegistry) { DataTable = GenerateDataTableFromStruct(TableNode, Context); } else { DataTable = UE::Mutable::Private::LoadObject(TableNode->Table); } if (DataTable) { AddObject(DataTable); TArray<FName> RowNames = TableNode->GetEnabledRows(*DataTable); TArray<FName> ExpectedPropNames = DataTableUtils::GetStructPropertyNames(DataTable->RowStruct); for (const FName& ColumnName : ExpectedPropNames) { FProperty* ColumnProperty = DataTable->FindTableProperty(ColumnName); if (!ColumnProperty) { continue; } const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty); if (!SoftObjectProperty) { continue; } for (const FName& RowName : RowNames ) { uint8* RowData = DataTable->FindRowUnchecked(RowName); if (RowData) { uint8* CellData = ColumnProperty->ContainerPtrToValuePtr<uint8>(RowData, 0); if (CellData) { const FSoftObjectPtr& Path = SoftObjectProperty->GetPropertyValue(CellData); AddObjectSoft(Path.ToSoftObjectPath()); } } } } if (UCompositeDataTable* CompositeDataTable = Cast<UCompositeDataTable>(DataTable)) { const TArray<UDataTable*>& ParentTables = CompositeDataTable->GetParentTables(); for (UDataTable* ParentTable : ParentTables) { if (ParentTable) { AddObject(ParentTable); } } } } } else if (UCustomizableObjectNodeMacroInstance* MacroInstanceNode = Cast<UCustomizableObjectNodeMacroInstance>(&Node)) { AddObject(MacroInstanceNode->ParentMacroLibrary); } };
1160 Объявляет — TArray<const UCustomizableObject*> VisitedObjects;
1161 Объявляет — UCustomizableObjectNodeObject* RootNode = GraphTraversal::GetFullGraphRootNode(Object, VisitedObjects);
1163 Если (RootNode)
1165   Вызывает GraphTraversal::VisitNodes(*RootNode, Visit)
1169 Возвращает Result
```

<a id="sym-519627"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 931 · function

```
FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70702(const FSoftObjectPath& RootAsset, const TArray<UClass*>& FilterClasses, bool bRecursively, const TFunction<void(const FSoftObjectPath&)>& VisitFunc)
```

Лямбда AST · строки 931–965

```
930 Захват лямбды — [&AssetRegistry]
932 Объявляет — TArray<FSoftObjectPath> References;
934 Объявляет — TArray<FName> PackageDependencies;
935 Вызывает AssetRegistry.GetDependencies(RootAsset.GetLongPackageFName(), PackageDependencies)
937 Объявляет — FARFilter Filter;
938 Записывает в Filter.bRecursivePaths значение bRecursively
939 Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
941 Перебор — for (const FName& PackageName : PackageDependencies)
943   Если (!PackageName.ToString().StartsWith(TEXT("/TempAutosave")))
945     Вызывает Filter.PackageNames.Add(PackageName)
949 Объявляет — TArray<FAssetData> AssetDataArray;
950 Вызывает AssetRegistry.GetAssets(Filter, AssetDataArray)
953 Вызывает AssetDataArray.Sort([](const FAssetData& A, const FAssetData& B) { return A.PackageName.LexicalLess(B.PackageName); })
958 Перебор — for (const FAssetData& Asset : AssetDataArray)
960   Если (!FilterClasses.Contains(Asset.GetClass(EResolveClass::Yes)))
962     Вызывает VisitFunc(Asset.GetSoftObjectPath())
```

<a id="sym-519628"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70702::__anon12d001a70802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 954 · function

```
FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70702::__anon12d001a70802(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 954–956

```
953 Захват лямбды — []
955 Возвращает A.PackageName.LexicalLess(B.PackageName)
```

<a id="sym-519629"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 969 · function

```
FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70902(UObject* Candidate)
```

Лямбда AST · строки 969–977

```
968 Захват лямбды — [&Result]
970 Если (Candidate)
973   Объявляет — const FGuid PackageGuid = TruncatePackageSavedHash(Candidate->GetPackage()->GetSavedHash());
974   Объявляет — FName PackageName = Candidate->GetPackage()->GetFName();
975   Вызывает Result.Emplace(PackageName, PackageGuid)
```

<a id="sym-519630"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70a02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 980 · function

```
FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70a02(const FSoftObjectPath& SoftPath)
```

Лямбда AST · строки 980–990

```
979 Захват лямбды — [&Result, &AssetRegistry]
981 Объявляет — FAssetPackageData AssetPackageData;
982 Объявляет — const UE::AssetRegistry::EExists Query = AssetRegistry.TryGetAssetPackageData(SoftPath.GetLongPackageFName(), AssetPackageData);
983 Если (Query != UE::AssetRegistry::EExists::Exists)
985   Завершает вызов без значения
988 Объявляет — const FGuid PackageGuid = TruncatePackageSavedHash(AssetPackageData.GetPackageSavedHash());
989 Вызывает Result.Emplace(SoftPath.GetLongPackageFName(), PackageGuid)
```

<a id="sym-519631"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70b02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 993 · function

```
FCustomizableObjectEditorModule::GetParticipatingObjects::__anon12d001a70b02(UCustomizableObjectNode& Node)
```

Лямбда AST · строки 993–1158

```
992 Захват лямбды — [&]
994 Если (UCustomizableObjectNodeObject* NodeObject = Cast<UCustomizableObjectNodeObject>(&Node))
996   Вызывает AddObject(GraphTraversal::GetObject(*NodeObject))
999 Если (UCustomizableObjectNodeSkeletalMesh* SkeletalNode = Cast<UCustomizableObjectNodeSkeletalMesh>(&Node))
1002   Объявляет — const FSoftObjectPath SoftObjectPath = SkeletalNode->AnimInstance.ToSoftObjectPath();
1003   Вызывает AddObjectSoft(SoftObjectPath)
1004   Вызывает VisitDependencies(SoftObjectPath, { UAnimBlueprint::StaticClass() }, false, AddObjectSoft)
1008   Объявляет — const FSoftObjectPath SoftObjectPath = SkeletalNode->SkeletalMesh.ToSoftObjectPath();
1009   Вызывает AddObjectSoft(SoftObjectPath)
1010   Вызывает VisitDependencies(SoftObjectPath, { UPhysicsAsset::StaticClass(), USkeleton::StaticClass() }, false, AddObjectSoft)
1011   Вызывает VisitDependencies(SoftObjectPath, { UTexture::StaticClass() }, true, AddObjectSoft)
1015 Иначе
1015   Если (UCustomizableObjectNodeStaticMesh* StaticMeshNode = Cast<UCustomizableObjectNodeStaticMesh>(&Node))
1017     Объявляет — const FSoftObjectPath SoftObjectPath = StaticMeshNode->StaticMesh.ToSoftObjectPath();
1019     Вызывает AddObjectSoft(SoftObjectPath)
1022   Иначе
1022     Если (UCustomizableObjectNodeAnimationPose* PoseNode = Cast<UCustomizableObjectNodeAnimationPose>(&Node))
1024       Вызывает AddObjectSoft(PoseNode->PoseAsset)
1027     Иначе
1027       Если (UCustomizableObjectNodeCurve* CurveNode = Cast<UCustomizableObjectNodeCurve>(&Node))
1029         Вызывает AddObjectSoft(CurveNode->CurveAsset)
1032       Иначе
1032         Если (UCONodeComponentSkeletalMesh* CompNode = Cast<UCONodeComponentSkeletalMesh>(&Node))
1034           Вызывает AddObjectSoft(CompNode->ReferenceSkeletalMesh)
1037         Иначе
1037           Если (UCustomizableObjectNodeTexture* TexNode = Cast<UCustomizableObjectNodeTexture>(&Node))
1039             Вызывает AddObjectSoft(TexNode->Texture)
1042           Иначе
1042             Если (UCustomizableObjectNodeTextureProject* ProjectNode = Cast<UCustomizableObjectNodeTextureProject>(&Node))
1044               Вызывает AddObjectSoft(ProjectNode->ReferenceTexture)
1047             Иначе
1047               Если (UCustomizableObjectNodeTextureTransform* TransformNode = Cast<UCustomizableObjectNodeTextureTransform>(&Node))
1049                 Вызывает AddObjectSoft(TransformNode->ReferenceTexture)
1052               Иначе
1052                 Если (UCustomizableObjectNodeSkeletalMeshParameter* MeshParamNode = Cast<UCustomizableObjectNodeSkeletalMeshParameter>(&Node))
1054                   Вызывает AddObjectSoft(MeshParamNode->DefaultValue.ToSoftObjectPath())
1055                   Вызывает AddObjectSoft(MeshParamNode->ReferenceValue.ToSoftObjectPath())
1058                 Иначе
1058                   Если (UCustomizableObjectNodeTextureParameter* TextureParameterNode = Cast<UCustomizableObjectNodeTextureParameter>(&Node))
1060                     Вызывает AddObjectSoft(TextureParameterNode->DefaultValue)
1061                     Вызывает AddObjectSoft(TextureParameterNode->ReferenceValue)
1064                   Иначе
1064                     Если (UCustomizableObjectNodeMaterialParameter* MaterialParamNode = Cast<UCustomizableObjectNodeMaterialParameter>(&Node))
1066                       Вызывает AddObjectSoft(MaterialParamNode->DefaultValue.ToSoftObjectPath())
1067                       Вызывает AddObjectSoft(MaterialParamNode->ReferenceValue.ToSoftObjectPath())
1070                     Иначе
1070                       Если (UCONodeSkeletalMeshSection* MeshSectionNode = Cast<UCONodeSkeletalMeshSection>(&Node))
1072                         Вызывает AddObjectSoft(MeshSectionNode->GetMaterial())
1073                         Объявляет — int32 NumImages = MeshSectionNode->GetNumParameters(EMaterialParameterType::Texture);
1074                         Цикл — for (int32 ImageIndex = 0; ImageIndex < NumImages; ++ImageIndex)
1076                           Вызывает AddObject(MeshSectionNode->GetImageReferenceTexture(ImageIndex))
1080                       Иначе
1080                         Если (UCONodeMaterialModify* MaterialModifyNode = Cast<UCONodeMaterialModify>(&Node))
1082                           Объявляет — TArray<FEdGraphPinReference> MaterialTextureParameterPins;
1083                           Вызывает MaterialModifyNode->GetMaterialTextureParameterPins(MaterialTextureParameterPins)
1085                           Перебор — for (FEdGraphPinReference MaterialTextureParameterPin : MaterialTextureParameterPins)
1087                             Вызывает AddObjectSoft(MaterialModifyNode->GetTexturePinParameterReferenceTexture(*MaterialTextureParameterPin.Get()).ToSoftObjectPath())
1091                         Иначе
1091                           Если (UCustomizableObjectNodeTable* TableNode = Cast<UCustomizableObjectNodeTable>(&Node))
1093                             Объявляет — UDataTable* DataTable = nullptr;
1095                             Если (TableNode->TableDataGatheringMode == ETableDataGatheringSource::ETDGM_AssetRegistry)
1097                               Записывает в DataTable значение GenerateDataTableFromStruct(TableNode, Context)
1099                             Иначе
1101                               Записывает в DataTable значение UE::Mutable::Private::LoadObject(TableNode->Table)
1104                             Если (DataTable)
1106                               Вызывает AddObject(DataTable)
1108                               Объявляет — TArray<FName> RowNames = TableNode->GetEnabledRows(*DataTable);
1110                               Объявляет — TArray<FName> ExpectedPropNames = DataTableUtils::GetStructPropertyNames(DataTable->RowStruct);
1111                               Перебор — for (const FName& ColumnName : ExpectedPropNames)
1113                                 Объявляет — FProperty* ColumnProperty = DataTable->FindTableProperty(ColumnName);
1114                                 Если (!ColumnProperty)
1116                                   Переходит к следующей итерации — continue;
1119                                 Объявляет — const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(ColumnProperty);
1120                                 Если (!SoftObjectProperty)
1122                                   Переходит к следующей итерации — continue;
1125                                 Перебор — for (const FName& RowName : RowNames )
1127                                   Объявляет — uint8* RowData = DataTable->FindRowUnchecked(RowName);
1128                                   Если (RowData)
1130                                     Объявляет — uint8* CellData = ColumnProperty->ContainerPtrToValuePtr<uint8>(RowData, 0);
1131                                     Если (CellData)
1133                                       Объявляет — const FSoftObjectPtr& Path = SoftObjectProperty->GetPropertyValue(CellData);
1134                                       Вызывает AddObjectSoft(Path.ToSoftObjectPath())
1140                               Если (UCompositeDataTable* CompositeDataTable = Cast<UCompositeDataTable>(DataTable))
1142                                 Объявляет — const TArray<UDataTable*>& ParentTables = CompositeDataTable->GetParentTables();
1143                                 Перебор — for (UDataTable* ParentTable : ParentTables)
1145                                   Если (ParentTable)
1147                                     Вызывает AddObject(ParentTable)
1154                           Иначе
1154                             Если (UCustomizableObjectNodeMacroInstance* MacroInstanceNode = Cast<UCustomizableObjectNodeMacroInstance>(&Node))
1156                               Вызывает AddObject(MacroInstanceNode->ParentMacroLibrary)
```

<a id="sym-519632"></a>

## FCustomizableObjectEditorModule::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1173 · function

```
void FCustomizableObjectEditorModule::BackwardsCompatibleFixup(UEdGraph & Graph,int32 CustomizableObjectCustomVersion)
```

AST · строки 1173–1179

```
1175 Если (UCustomizableObjectGraph* COGraph = Cast<UCustomizableObjectGraph>(&Graph))
1177   Вызывает COGraph->BackwardsCompatibleFixup(CustomizableObjectCustomVersion)
```

<a id="sym-519633"></a>

## FCustomizableObjectEditorModule::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1182 · function

```
void FCustomizableObjectEditorModule::PostBackwardsCompatibleFixup(UEdGraph & Graph)
```

AST · строки 1182–1188

```
1184 Если (UCustomizableObjectGraph* COGraph = Cast<UCustomizableObjectGraph>(&Graph))
1186   Вызывает COGraph->PostBackwardsCompatibleFixup()
```

<a id="sym-519634"></a>

## FCustomizableObjectEditorModule::AddPendingLoad

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1191 · function

```
void FCustomizableObjectEditorModule::AddPendingLoad(UCustomizableObject * Object)
```

AST · строки 1191–1195

```
1193 Вызывает check(IsInGameThread())
1194 Вызывает ObjectsPendingLoad.Add(TStrongObjectPtr(Object))
```

<a id="sym-519635"></a>

## FCustomizableObjectEditorModule::EnqueueCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1198 · function

```
void FCustomizableObjectEditorModule::EnqueueCompileRequest(const TSharedRef<FCompilationRequest> & InCompilationRequest,bool bForceRequest)
```

Передаёт управление Compiler->EnqueueCompileRequest с аргументами InCompilationRequest, bForceRequest. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1201

```
1200 Вызывает Compiler->EnqueueCompileRequest(InCompilationRequest, bForceRequest)
```

<a id="sym-519636"></a>

## FCustomizableObjectEditorModule::GetExternalPinTypeColors

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1204 · function

```
const TMap<FName,FLinearColor> & FCustomizableObjectEditorModule::GetExternalPinTypeColors() const
```

Границы Ctags · строки 1204–1207

```
1206 Возвращает ExternalTypeTypePinColors
```

<a id="sym-519637"></a>

## FCustomizableObjectEditorModule::RegisterExternalOperation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1210 · function

```
void FCustomizableObjectEditorModule::RegisterExternalOperation(const UScriptStruct * Operation)
```

AST · строки 1210–1274

```
1212 Если (!Operation)
1214   Завершает вызов без значения
1217 Если (!Operation->IsChildOf(UE::Mutable::FExternalOperation::StaticStruct()))
1219   Завершает вызов без значения
1222 Объявляет — auto Register = [&](const UScriptStruct* ExternalPinType) { if (ExternalPinType->GetCppStructOps()->GetCapabilities().IsAbstract) { return; } FName PinType = UEdGraphSchema_CustomizableObject::GetPinCategoryName(ExternalPinType); FLinearColor Color; const FString Hex = ExternalPinType->GetMetaData("PinColor"); // e.g. "#FF00AAFF" if (!Hex.IsEmpty()) { Color = FColor::FromHex(Hex); } else { const uint32 Hash = GetTypeHash(PinType.ToString()); Color = FLinearColor::MakeRandomSeededColor(Hash); } TStrongObjectPtr<const UScriptStruct> StrongExternalPinType = TStrongObjectPtr(ExternalPinType); TStrongObjectPtr<const UScriptStruct>* Result = ExternalTypeCategories.Find(PinType); if (Result && *Result != StrongExternalPinType) { UE_LOGF(LogMutable, Error, "External Pin Type already registered: %ls", *PinType.ToString()); return; } ExternalTypeTypePinColors.Add(PinType, Color); ExternalTypeFriendlyName.Add(PinType, ExternalPinType->GetDisplayNameText()); ExternalTypeCategories.Add(PinType, StrongExternalPinType); ++RegisteredExternalType.FindOrAdd(PinType, 0); check(RegisteredExternalType.Num() == ExternalTypeTypePinColors.Num()); check(RegisteredExternalType.Num() == ExternalTypeFriendlyName.Num()); check(RegisteredExternalType.Num() == ExternalTypeCategories.Num()); };
1263 Объявляет — FInstancedStruct InstancedStruct;
1264 Вызывает InstancedStruct.InitializeAs(Operation)
1266 Объявляет — const UE::Mutable::FExternalOperation& ExternalOperation = InstancedStruct.Get<UE::Mutable::FExternalOperation>();
1268 Вызывает Register(ExternalOperation.GetOutput().Value)
1270 Перебор — for (const TPair<FText, const UScriptStruct*>& Input : ExternalOperation.GetInputs())
1272   Вызывает Register(Input.Value)
```

<a id="sym-519638"></a>

## FCustomizableObjectEditorModule::RegisterExternalOperation::__anon12d001a70c02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1223 · function

```
FCustomizableObjectEditorModule::RegisterExternalOperation::__anon12d001a70c02(const UScriptStruct* ExternalPinType)
```

Лямбда AST · строки 1223–1261

```
1222 Захват лямбды — [&]
1224 Если (ExternalPinType->GetCppStructOps()->GetCapabilities().IsAbstract)
1226   Завершает вызов без значения
1229 Объявляет — FName PinType = UEdGraphSchema_CustomizableObject::GetPinCategoryName(ExternalPinType);
1230 Объявляет — FLinearColor Color;
1232 Объявляет — const FString Hex = ExternalPinType->GetMetaData("PinColor");
1233 Если (!Hex.IsEmpty())
1235   Записывает в Color значение FColor::FromHex(Hex)
1237 Иначе
1239   Объявляет — const uint32 Hash = GetTypeHash(PinType.ToString());
1240   Записывает в Color значение FLinearColor::MakeRandomSeededColor(Hash)
1243 Объявляет — TStrongObjectPtr<const UScriptStruct> StrongExternalPinType = TStrongObjectPtr(ExternalPinType);
1245 Объявляет — TStrongObjectPtr<const UScriptStruct>* Result = ExternalTypeCategories.Find(PinType);
1246 Если (Result && *Result != StrongExternalPinType)
1248   Вызывает UE_LOGF(LogMutable, Error, "External Pin Type already registered: %ls", *PinType.ToString())
1249   Завершает вызов без значения
1252 Вызывает ExternalTypeTypePinColors.Add(PinType, Color)
1253 Вызывает ExternalTypeFriendlyName.Add(PinType, ExternalPinType->GetDisplayNameText())
1254 Вызывает ExternalTypeCategories.Add(PinType, StrongExternalPinType)
1256 Операция — ++RegisteredExternalType.FindOrAdd(PinType, 0)
1258 Вызывает check(RegisteredExternalType.Num() == ExternalTypeTypePinColors.Num())
1259 Вызывает check(RegisteredExternalType.Num() == ExternalTypeFriendlyName.Num())
1260 Вызывает check(RegisteredExternalType.Num() == ExternalTypeCategories.Num())
```

<a id="sym-519639"></a>

## FCustomizableObjectEditorModule::UnregisterExternalOperation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1277 · function

```
void FCustomizableObjectEditorModule::UnregisterExternalOperation(const UScriptStruct * Operation)
```

AST · строки 1277–1335

```
1279 Если (IsEngineExitRequested())
1281   Завершает вызов без значения
1284 Если (!Operation)
1286   Завершает вызов без значения
1289 Если (!Operation->IsChildOf(UE::Mutable::FExternalOperation::StaticStruct()))
1291   Завершает вызов без значения
1294 Объявляет — auto Unregister = [&](const UScriptStruct* ExternalPinType) { if (ExternalPinType->GetCppStructOps()->GetCapabilities().IsAbstract) { return; } FName PinType = UEdGraphSchema_CustomizableObject::GetPinCategoryName(ExternalPinType); uint32* Count = RegisteredExternalType.Find(PinType); if (!Count) { return; } --*Count; if (*Count == 0) { ExternalTypeTypePinColors.Remove(PinType); ExternalTypeFriendlyName.Remove(PinType); ExternalTypeCategories.Remove(PinType); RegisteredExternalType.Remove(PinType); check(RegisteredExternalType.Num() == ExternalTypeTypePinColors.Num()); check(RegisteredExternalType.Num() == ExternalTypeFriendlyName.Num()); check(RegisteredExternalType.Num() == ExternalTypeCategories.Num()); } };
1324 Объявляет — FInstancedStruct InstancedStruct;
1325 Вызывает InstancedStruct.InitializeAs(Operation)
1327 Объявляет — const UE::Mutable::FExternalOperation& ExternalOperation = InstancedStruct.Get<UE::Mutable::FExternalOperation>();
1329 Вызывает Unregister(ExternalOperation.GetOutput().Value)
1331 Перебор — for (const TPair<FText, const UScriptStruct*>& Input : ExternalOperation.GetInputs())
1333   Вызывает Unregister(Input.Value)
```

<a id="sym-519640"></a>

## FCustomizableObjectEditorModule::UnregisterExternalOperation::__anon12d001a70d02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1295 · function

```
FCustomizableObjectEditorModule::UnregisterExternalOperation::__anon12d001a70d02(const UScriptStruct* ExternalPinType)
```

Лямбда AST · строки 1295–1322

```
1294 Захват лямбды — [&]
1296 Если (ExternalPinType->GetCppStructOps()->GetCapabilities().IsAbstract)
1298   Завершает вызов без значения
1301 Объявляет — FName PinType = UEdGraphSchema_CustomizableObject::GetPinCategoryName(ExternalPinType);
1303 Объявляет — uint32* Count = RegisteredExternalType.Find(PinType);
1304 Если (!Count)
1306   Завершает вызов без значения
1309 Операция — --*Count
1310 Если (*Count == 0)
1312   Вызывает ExternalTypeTypePinColors.Remove(PinType)
1313   Вызывает ExternalTypeFriendlyName.Remove(PinType)
1314   Вызывает ExternalTypeCategories.Remove(PinType)
1316   Вызывает RegisteredExternalType.Remove(PinType)
1318   Вызывает check(RegisteredExternalType.Num() == ExternalTypeTypePinColors.Num())
1319   Вызывает check(RegisteredExternalType.Num() == ExternalTypeFriendlyName.Num())
1320   Вызывает check(RegisteredExternalType.Num() == ExternalTypeCategories.Num())
```

<a id="sym-519641"></a>

## FCustomizableObjectEditorModule::GetExternalPinTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1338 · function

```
const TMap<FName,TStrongObjectPtr<const UScriptStruct>> & FCustomizableObjectEditorModule::GetExternalPinTypes() const
```

Границы Ctags · строки 1338–1341

```
1340 Возвращает ExternalTypeCategories
```

<a id="sym-519642"></a>

## FCustomizableObjectEditorModule::GetExternalPinFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1344 · function

```
const TMap<FName,FText> & FCustomizableObjectEditorModule::GetExternalPinFriendlyName() const
```

Границы Ctags · строки 1344–1347

```
1346 Возвращает ExternalTypeFriendlyName
```

<a id="sym-519643"></a>

## FCustomizableObjectEditorModule::CompileCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1350 · function

```
void FCustomizableObjectEditorModule::CompileCustomizableObject(UCustomizableObject & Object,const FCompileParams * Params,bool bSilent,bool bForce)
```

AST · строки 1350–1401

```
1352 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
1353 Если (!System)
1355   Если (Params)
1357     Объявляет — FCompileCallbackParams CallbackParams;
1358     Записывает в CallbackParams.bRequestFailed значение true
1359     Записывает в CallbackParams.bCompiled значение Object.IsCompiled()
1361     Вызывает Params->Callback.ExecuteIfBound(CallbackParams)
1362     Вызывает Params->CallbackNative.ExecuteIfBound(CallbackParams)
1365   Завершает вызов без значения
1368 Объявляет — TSharedRef<FCompilationRequest> CompileRequest = MakeShared<FCompilationRequest>(Object);
1370 Если (Params)
1372   Записывает в CompileRequest->bAsync значение Params->bAsync
1373   Записывает в CompileRequest->bSkipIfCompiled значение Params->bSkipIfCompiled
1374   Записывает в CompileRequest->bSkipIfNotOutOfDate значение Params->bSkipIfNotOutOfDate
1375   Записывает в CompileRequest->Options.TextureCompression значение Params->TextureCompression
1376   Записывает в CompileRequest->Options.bGatherReferences значение Params->bGatherReferences
1377   Записывает в CompileRequest->Callback значение Params->Callback
1378   Записывает в CompileRequest->CallbackNative значение Params->CallbackNative
1381   Если (Params->OptimizationLevel == ECustomizableObjectOptimizationLevel::FromCustomizableObject)
1383     Записывает в CompileRequest->Options.OptimizationLevel значение Object.GetPrivate()->OptimizationLevel
1385   Иначе
1387     Записывает в CompileRequest->Options.OptimizationLevel значение ConvertOptimizationLevel(Params->OptimizationLevel)
1390   Если (Params->CompileOnlySelectedInstance)
1392     Записывает в CompileRequest->Options.ParamNamesToSelectedOptions значение GetCompileOnlySelectedParameters(*Params->CompileOnlySelectedInstance)
1397 Вызывает CompileRequest->SetDerivedDataCachePolicy(GetDerivedDataCachePolicyForEditor())
1398 Записывает в CompileRequest->bSilentCompilation значение bSilent
1400 Вызывает EnqueueCompileRequest(CompileRequest, bForce)
```

<a id="sym-519644"></a>

## FCustomizableObjectEditorModule::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1404 · function

```
void FCustomizableObjectEditorModule::Tick(bool bBlocking)
```

AST · строки 1404–1450

```
1406 Если (TSet<TStrongObjectPtr<UCustomizableObject>>::TIterator It = ObjectsPendingLoad.CreateIterator())
1408   Объявляет — UCustomizableObject* Object = It->Get();
1409   Если (IsValid(Object))
1411     Объявляет — TSet<UCustomizableObject*> RelatedObjects;
1412     Объявляет — const bool bPendingLoad = GraphTraversal::GetAllObjectsInGraphIncremental(Object, RelatedObjects);
1414     Если (!bPendingLoad)
1416       Объявляет — bool bHierarchyLoaded = true;
1417       Перебор — for (const UCustomizableObject* RelatedObject : RelatedObjects)
1419         Если (RelatedObject && !RelatedObject->HasAnyFlags(EObjectFlags::RF_LoadCompleted))
1421           Записывает в bHierarchyLoaded значение false
1422           Выходит из ближайшего цикла или switch — break;
1426       Если (bHierarchyLoaded)
1430         Вызывает RelatedObjects.Add(Object)
1432         Перебор — for (UCustomizableObject* RelatedObject : RelatedObjects)
1434           Если (ObjectsPendingLoad.Remove(TStrongObjectPtr(RelatedObject)))
1436             Вызывает OnUpstreamCOsLoaded(RelatedObject)
1437             Вызывает RelatedObject->GetPrivate()->LoadCompiledDataFromDisk()
1443   Иначе
1445     Вызывает It.RemoveCurrent()
1449 Вызывает Compiler->Tick(bBlocking)
```

<a id="sym-519645"></a>

## FCustomizableObjectEditorModule::GetRemainingWork

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1453 · function

```
int32 FCustomizableObjectEditorModule::GetRemainingWork() const
```

AST · строки 1453–1456

```
1455 Возвращает Compiler->GetRemainingWork() + static_cast<int32>(!ObjectsPendingLoad.IsEmpty())
```

<a id="sym-519646"></a>

## FCustomizableObjectEditorModule::BeginCacheForCookedPlatformData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1459 · function

```
void FCustomizableObjectEditorModule::BeginCacheForCookedPlatformData(UCustomizableObject & Object,const ITargetPlatform * TargetPlatform)
```

AST · строки 1459–1502

```
1461 Если (!TargetPlatform)
1463   Завершает вызов без значения
1466 Объявляет — TArray<TSharedRef<FCompilationRequest>>& ObjectCompileRequests = CookCompileRequests.FindOrAdd(&Object);
1468 Объявляет — const bool Exists = ObjectCompileRequests.ContainsByPredicate([&TargetPlatform](const TSharedPtr<FCompilationRequest>& Request) { return Request->Options.TargetPlatform == TargetPlatform; });
1473 Если (Exists)
1475   Завершает вызов без значения
1478 Если (!IsRootObject(Object))
1480   Вызывает Object.GetPrivate()->SetIsChildObject(true)
1481   Завершает вызов без значения
1484 Объявляет — const bool bAsync = CVarMutableAsyncCook.GetValueOnAnyThread();
1486 Объявляет — TSharedRef<FCompilationRequest> CompileRequest = MakeShared<FCompilationRequest>(Object);
1487 Записывает в CompileRequest->bAsync значение bAsync
1488 Записывает в CompileRequest->Options.OptimizationLevel значение UE_MUTABLE_MAX_OPTIMIZATION
1489 Записывает в CompileRequest->Options.TextureCompression значение ECustomizableObjectTextureCompression::HighQuality
1490 Записывает в CompileRequest->Options.bIsCooking значение true
1491 Записывает в CompileRequest->Options.TargetPlatform значение TargetPlatform
1493 Если (CVarMutableDerivedDataCacheUsage.GetValueOnAnyThread())
1495   Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
1496   Вызывает CompileRequest->SetDerivedDataCachePolicy(ConvertDerivedDataCachePolicy(System->GetPrivate()->EditorSettings.CookDerivedDataCachePolicy))
1499 Вызывает ObjectCompileRequests.Add(CompileRequest)
1501 Вызывает EnqueueCompileRequest(CompileRequest, true)
```

<a id="sym-519647"></a>

## FCustomizableObjectEditorModule::BeginCacheForCookedPlatformData::__anon12d001a70e02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1469 · function

```
FCustomizableObjectEditorModule::BeginCacheForCookedPlatformData::__anon12d001a70e02(const TSharedPtr<FCompilationRequest>& Request)
```

Лямбда AST · строки 1469–1471

```
1468 Захват лямбды — [&TargetPlatform]
1470 Возвращает Request->Options.TargetPlatform == TargetPlatform
```

<a id="sym-519648"></a>

## FCustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1505 · function

```
bool FCustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded(UCustomizableObject & Object,const ITargetPlatform * TargetPlatform)
```

AST · строки 1505–1529

```
1507 Если (!TargetPlatform)
1509   Возвращает true
1512 Объявляет — TArray<TSharedRef<FCompilationRequest>>* ObjectCompileRequests = CookCompileRequests.Find(&Object);
1513 Если (!ObjectCompileRequests)
1515   Возвращает true
1518 Объявляет — const TSharedRef<FCompilationRequest>* CompileRequest = ObjectCompileRequests->FindByPredicate([&TargetPlatform](const TSharedRef<FCompilationRequest>& Request) { return Request->Options.TargetPlatform == TargetPlatform; });
1523 Если (CompileRequest)
1525   Возвращает CompileRequest->Get().GetCompilationState() == ECompilationStatePrivate::Completed
1528 Возвращает true
```

<a id="sym-519649"></a>

## FCustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded::__anon12d001a70f02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1519 · function

```
FCustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded::__anon12d001a70f02(const TSharedRef<FCompilationRequest>& Request)
```

Лямбда AST · строки 1519–1521

```
1518 Захват лямбды — [&TargetPlatform]
1520 Возвращает Request->Options.TargetPlatform == TargetPlatform
```

<a id="sym-519650"></a>

## FCustomizableObjectEditorModule::CancelCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1532 · function

```
void FCustomizableObjectEditorModule::CancelCompileRequests()
```

AST · строки 1532–1536

```
1534 Вызывает Compiler->ForceFinishCompilation()
1535 Вызывает Compiler->ClearCompileRequests()
```

<a id="sym-519651"></a>

## FCustomizableObjectEditorModule::GetNumCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1539 · function

```
int32 FCustomizableObjectEditorModule::GetNumCompileRequests()
```

Возвращает результат Compiler->GetNumCompileRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1539–1542

```
1541 Возвращает Compiler->GetNumCompileRequests()
```

<a id="sym-519652"></a>

## FCustomizableObjectEditorModule::IsCompiling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1545 · function

```
bool FCustomizableObjectEditorModule::IsCompiling(const UCustomizableObject & Object) const
```

AST · строки 1545–1548

```
1547 Возвращает Object.GetPrivate()->IsLocked() || Compiler->IsRequestQueued(Object)
```

<a id="sym-519653"></a>

## FCustomizableObjectEditorModule::IsTickable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1551 · function

```
bool FCustomizableObjectEditorModule::IsTickable() const
```

AST · строки 1551–1554

```
1553 Возвращает UCustomizableObjectSystem::GetInstance()->GetPrivate()->GetRemainingWork() > 0
```

<a id="sym-519654"></a>

## FCustomizableObjectEditorModule::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1557 · function

```
void FCustomizableObjectEditorModule::Tick(float InDeltaTime)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1557–1560

```
1559 Вызывает check(false)
```

<a id="sym-519655"></a>

## FCustomizableObjectEditorModule::GetStatId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1563 · function

```
TStatId FCustomizableObjectEditorModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCustomizableObjectEditorModule, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1563–1566

```
1565 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCustomizableObjectEditorModule, STATGROUP_Tickables)
```

<a id="sym-519656"></a>

## FCustomizableObjectEditorModule::TickCook

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.cpp, строка 1569 · function

```
void FCustomizableObjectEditorModule::TickCook(float DeltaTime,bool bCookCompete)
```

AST · строки 1569–1573

```
1571 Вызывает MUTABLE_EDITOR_CPUPROFILER_SCOPE(FCustomizableObjectEditorModule::TickCook)
1572 Вызывает UCustomizableObjectSystem::GetInstance()->GetPrivate()->MainTick(false)
```

<a id="sym-519657"></a>

## GetReferencingPackages

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 32 · prototype

```
void GetReferencingPackages(const UCustomizableObject & Object,TArray<FAssetData> & ObjectNames)
```

[Разбор связанной реализации](symbols-0520.md#sym-519609)

Комментарий исходника

```
Get a list of packages that are used by the compilation but are not directly referenced.
List includes:
- Child UCustomizableObjects: Have inverted references.
- UDataTable: Data Tables used by Composite Data Tables are indirectly referenced by the UStruct and filtered by path.
```

<a id="sym-519658"></a>

## ConvertOptimizationLevel

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 35 · prototype

```
int32 ConvertOptimizationLevel(ECustomizableObjectOptimizationLevel OptimizationLevel)
```

[Разбор связанной реализации](symbols-0520.md#sym-519593)

Комментарий исходника

```
Convert the Optimization Level enum to the int32 internal format.
```

<a id="sym-519659"></a>

## GetCompileOnlySelectedParameters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 37 · prototype

```
TMap<FString,FString> GetCompileOnlySelectedParameters(const UCustomizableObjectInstance & Instance)
```

[Разбор связанной реализации](symbols-0520.md#sym-519594)

<a id="sym-519660"></a>

## GetDerivedDataCachePolicyForEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 39 · prototype

```
UE::DerivedData::ECachePolicy GetDerivedDataCachePolicyForEditor()
```

[Разбор связанной реализации](symbols-0520.md#sym-519596)

<a id="sym-519661"></a>

## FCustomizableObjectEditorModule::StartupModule

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 48 · prototype

```
void FCustomizableObjectEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0520.md#sym-519597)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-519662"></a>

## FCustomizableObjectEditorModule::ShutdownModule

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 49 · prototype

```
void FCustomizableObjectEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0520.md#sym-519598)

<a id="sym-519663"></a>

## FCustomizableObjectEditorModule::GetLogger

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 52 · prototype

```
FCustomizableObjectEditorLogger & FCustomizableObjectEditorModule::GetLogger()
```

[Разбор связанной реализации](symbols-0520.md#sym-519599)

Комментарий исходника

```
ICustomizableObjectEditorModule interface
```

<a id="sym-519664"></a>

## FCustomizableObjectEditorModule::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 53 · prototype

```
bool FCustomizableObjectEditorModule::IsCompilationOutOfDate(const UCustomizableObject & Object,bool bSkipIndirectReferences,TArray<FName> & OutOfDatePackages,TArray<FName> & OutAddedPackages,TArray<FName> & OutRemovedPackages,bool & bOutVersionDiff) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519610)

<a id="sym-519665"></a>

## FCustomizableObjectEditorModule::IsCompilationOutOfDate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 54 · prototype

```
void FCustomizableObjectEditorModule::IsCompilationOutOfDate(const UCustomizableObject & Object,bool bSkipIndirectReferences,float MaxTime,const IsCompilationOutOfDateCallback & Callback) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519614)

<a id="sym-519666"></a>

## FCustomizableObjectEditorModule::IsRootObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 55 · prototype

```
bool FCustomizableObjectEditorModule::IsRootObject(const UCustomizableObject & Object) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519615)

<a id="sym-519667"></a>

## FCustomizableObjectEditorModule::GetCurrentReleaseVersionForObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 56 · prototype

```
FString FCustomizableObjectEditorModule::GetCurrentReleaseVersionForObject(const UCustomizableObject & Object) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519616)

<a id="sym-519668"></a>

## FCustomizableObjectEditorModule::GetRootObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 57 · prototype

```
UCustomizableObject * FCustomizableObjectEditorModule::GetRootObject(UCustomizableObject * ChildObject) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519617)

<a id="sym-519669"></a>

## FCustomizableObjectEditorModule::GetRootObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 58 · prototype

```
const UCustomizableObject * FCustomizableObjectEditorModule::GetRootObject(const UCustomizableObject * ChildObject) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519618)

<a id="sym-519670"></a>

## FCustomizableObjectEditorModule::GetAllObjectsInGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 59 · prototype

```
void FCustomizableObjectEditorModule::GetAllObjectsInGraph(UCustomizableObject *,TSet<UCustomizableObject * > & OutRelated) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519619)

<a id="sym-519671"></a>

## FCustomizableObjectEditorModule::OnUpstreamCOsLoadedFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 60 · prototype

```
void FCustomizableObjectEditorModule::OnUpstreamCOsLoadedFixup(UCustomizableObject * Object,int32 CustomizableObjectCustomVersion) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519621)

<a id="sym-519672"></a>

## FCustomizableObjectEditorModule::BakeCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 61 · prototype

```
void FCustomizableObjectEditorModule::BakeCustomizableObjectInstance(UCustomizableObjectInstance * InTargetInstance,const FBakingConfiguration & InBakingConfig)
```

[Разбор связанной реализации](symbols-0520.md#sym-519622)

<a id="sym-519673"></a>

## FCustomizableObjectEditorModule::EvictSkeletalMeshThumbnailScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 62 · prototype

```
void FCustomizableObjectEditorModule::EvictSkeletalMeshThumbnailScene(USkeletalMesh * SkeletalMesh) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519624)

<a id="sym-519674"></a>

## FCustomizableObjectEditorModule::GetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 63 · prototype

```
USkeletalMesh * FCustomizableObjectEditorModule::GetReferenceSkeletalMesh(const UCustomizableObject & Object,const FName & ComponentName) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519625)

<a id="sym-519675"></a>

## FCustomizableObjectEditorModule::GetParticipatingObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 64 · prototype

```
TMap<FName,FGuid> FCustomizableObjectEditorModule::GetParticipatingObjects(const UCustomizableObject * Object,const FCompilationOptions * Options=nullptr) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519626)

<a id="sym-519676"></a>

## FCustomizableObjectEditorModule::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 65 · prototype

```
void FCustomizableObjectEditorModule::BackwardsCompatibleFixup(UEdGraph & Graph,int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0520.md#sym-519632)

<a id="sym-519677"></a>

## FCustomizableObjectEditorModule::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 66 · prototype

```
void FCustomizableObjectEditorModule::PostBackwardsCompatibleFixup(UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-0520.md#sym-519633)

<a id="sym-519678"></a>

## FCustomizableObjectEditorModule::CancelCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 67 · prototype

```
void FCustomizableObjectEditorModule::CancelCompileRequests()
```

[Разбор связанной реализации](symbols-0520.md#sym-519650)

<a id="sym-519679"></a>

## FCustomizableObjectEditorModule::GetNumCompileRequests

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 68 · prototype

```
int32 FCustomizableObjectEditorModule::GetNumCompileRequests()
```

[Разбор связанной реализации](symbols-0520.md#sym-519651)

<a id="sym-519680"></a>

## FCustomizableObjectEditorModule::IsCompiling

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 69 · prototype

```
bool FCustomizableObjectEditorModule::IsCompiling(const UCustomizableObject & Object) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519652)

<a id="sym-519681"></a>

## FCustomizableObjectEditorModule::CompileCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 70 · prototype

```
void FCustomizableObjectEditorModule::CompileCustomizableObject(UCustomizableObject & Object,const FCompileParams * Params,bool bSilent,bool bForce)
```

[Разбор связанной реализации](symbols-0520.md#sym-519643)

<a id="sym-519682"></a>

## FCustomizableObjectEditorModule::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 71 · prototype

```
void FCustomizableObjectEditorModule::Tick(bool bBlocking)
```

[Разбор связанной реализации](symbols-0520.md#sym-519644)

<a id="sym-519683"></a>

## FCustomizableObjectEditorModule::GetRemainingWork

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 72 · prototype

```
int32 FCustomizableObjectEditorModule::GetRemainingWork() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519645)

<a id="sym-519684"></a>

## FCustomizableObjectEditorModule::BeginCacheForCookedPlatformData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 73 · prototype

```
void FCustomizableObjectEditorModule::BeginCacheForCookedPlatformData(UCustomizableObject & Object,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0520.md#sym-519646)

<a id="sym-519685"></a>

## FCustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 74 · prototype

```
bool FCustomizableObjectEditorModule::IsCachedCookedPlatformDataLoaded(UCustomizableObject & Object,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0520.md#sym-519648)

<a id="sym-519686"></a>

## FCustomizableObjectEditorModule::GetCustomizableObjectEditorToolBarExtensibilityManager

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 75 · function

```
TSharedPtr<FExtensibilityManager> FCustomizableObjectEditorModule::GetCustomizableObjectEditorToolBarExtensibilityManager()
```

AST · строки 75–75

```
75 Возвращает CustomizableObjectEditor_ToolBarExtensibilityManager
```

<a id="sym-519687"></a>

## FCustomizableObjectEditorModule::GetCustomizableObjectEditorMenuExtensibilityManager

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 76 · function

```
TSharedPtr<FExtensibilityManager> FCustomizableObjectEditorModule::GetCustomizableObjectEditorMenuExtensibilityManager()
```

AST · строки 76–76

```
76 Возвращает CustomizableObjectEditor_MenuExtensibilityManager
```

<a id="sym-519688"></a>

## FCustomizableObjectEditorModule::AddPendingLoad

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 77 · prototype

```
void FCustomizableObjectEditorModule::AddPendingLoad(UCustomizableObject * Object)
```

[Разбор связанной реализации](symbols-0520.md#sym-519634)

<a id="sym-519689"></a>

## FCustomizableObjectEditorModule::EnqueueCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 80 · prototype

```
void FCustomizableObjectEditorModule::EnqueueCompileRequest(const TSharedRef<FCompilationRequest> & InCompilationRequest,bool bForceRequest=false)
```

[Разбор связанной реализации](symbols-0520.md#sym-519635)

Комментарий исходника

```
ICustomizableObjectEditorModulePrivate interface
```

<a id="sym-519690"></a>

## FCustomizableObjectEditorModule::GetExternalPinTypeColors

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 81 · prototype

```
const TMap<FName,FLinearColor> & FCustomizableObjectEditorModule::GetExternalPinTypeColors() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519636)

<a id="sym-519691"></a>

## FCustomizableObjectEditorModule::RegisterExternalOperation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 82 · prototype

```
void FCustomizableObjectEditorModule::RegisterExternalOperation(const UScriptStruct * Operation)
```

[Разбор связанной реализации](symbols-0520.md#sym-519637)

<a id="sym-519692"></a>

## FCustomizableObjectEditorModule::UnregisterExternalOperation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 83 · prototype

```
void FCustomizableObjectEditorModule::UnregisterExternalOperation(const UScriptStruct * Operation)
```

[Разбор связанной реализации](symbols-0520.md#sym-519639)

<a id="sym-519693"></a>

## FCustomizableObjectEditorModule::GetExternalPinTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 84 · prototype

```
const TMap<FName,TStrongObjectPtr<const UScriptStruct>> & FCustomizableObjectEditorModule::GetExternalPinTypes() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519641)

<a id="sym-519694"></a>

## FCustomizableObjectEditorModule::GetExternalPinFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 85 · prototype

```
const TMap<FName,FText> & FCustomizableObjectEditorModule::GetExternalPinFriendlyName() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519642)

<a id="sym-519695"></a>

## FCustomizableObjectEditorModule::GetTickableTickType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 88 · function

```
ETickableTickType FCustomizableObjectEditorModule::GetTickableTickType() const
```

AST · строки 88–88

```
88 Возвращает ETickableTickType::Conditional
```

<a id="sym-519696"></a>

## FCustomizableObjectEditorModule::IsTickable

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 89 · prototype

```
bool FCustomizableObjectEditorModule::IsTickable() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519653)

<a id="sym-519697"></a>

## FCustomizableObjectEditorModule::Tick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 90 · prototype

```
void FCustomizableObjectEditorModule::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0520.md#sym-519654)

<a id="sym-519698"></a>

## FCustomizableObjectEditorModule::GetStatId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 91 · prototype

```
TStatId FCustomizableObjectEditorModule::GetStatId() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519655)

<a id="sym-519699"></a>

## FCustomizableObjectEditorModule::TickCook

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 94 · prototype

```
void FCustomizableObjectEditorModule::TickCook(float DeltaTime,bool bCookCompete)
```

[Разбор связанной реализации](symbols-0520.md#sym-519656)

Комментарий исходника

```
FTickableCookObject interface
```

<a id="sym-519700"></a>

## FCustomizableObjectEditorModule::OnUpstreamCOsLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 112 · prototype

```
void FCustomizableObjectEditorModule::OnUpstreamCOsLoaded(UCustomizableObject * Object) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519620)

<a id="sym-519701"></a>

## FCustomizableObjectEditorModule::RegisterCustomDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 115 · prototype

```
void FCustomizableObjectEditorModule::RegisterCustomDetails(FPropertyEditorModule & PropertyModule,const UClass * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-0520.md#sym-519602)

Комментарий исходника

```
Register Custom details. Also adds them to RegisteredCustomDetails list.
```

<a id="sym-519702"></a>

## FCustomizableObjectEditorModule::OpenCOIE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 124 · prototype

```
void FCustomizableObjectEditorModule::OpenCOIE(const TArray<FString> & Arguments)
```

[Разбор связанной реализации](symbols-0520.md#sym-519603)

<a id="sym-519703"></a>

## FCustomizableObjectEditorModule::RegisterFactory

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 127 · prototype

```
void FCustomizableObjectEditorModule::RegisterFactory()
```

[Разбор связанной реализации](symbols-0520.md#sym-519605)

Комментарий исходника

```
Register the COI factory
```

<a id="sym-519704"></a>

## FCustomizableObjectEditorModule::HandleSettingsSaved

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 129 · prototype

```
bool FCustomizableObjectEditorModule::HandleSettingsSaved()
```

[Разбор связанной реализации](symbols-0520.md#sym-519600)

<a id="sym-519705"></a>

## FCustomizableObjectEditorModule::RegisterSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorModule.h, строка 130 · prototype

```
void FCustomizableObjectEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0520.md#sym-519601)

<a id="sym-519706"></a>

## FCustomizableObjectEditorNodeContextCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorNodeContextCommands.cpp, строка 8 · function

```
void FCustomizableObjectEditorNodeContextCommands::RegisterCommands()
```

AST · строки 8–12

```
10 Объявляет — FKey CommentSpawnKey = FKey(TEXT("C"));
11 Вызывает UI_COMMAND(CreateComment, "Create a Comment node", "Create a Comment node", EUserInterfaceActionType::Button, FInputChord(CommentSpawnKey))
```

<a id="sym-519707"></a>

## FCustomizableObjectEditorNodeContextCommands::FCustomizableObjectEditorNodeContextCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorNodeContextCommands.h, строка 16 · function

```
FCustomizableObjectEditorNodeContextCommands::FCustomizableObjectEditorNodeContextCommands()
```

AST · строки 16–25

```
17 Инициализирует — : TCommands<FCustomizableObjectEditorNodeContextCommands> ( TEXT("CustomizableObjectEditorNodeContext"), // Context name for fast lookup NSLOCTEXT("Contexts", "CustomizableObjectEditorNodeContext", "CustomizableObject Editor Node Context"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
24 Пустое тело функции.
```

<a id="sym-519708"></a>

## FCustomizableObjectEditorNodeContextCommands::RegisterCommands

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorNodeContextCommands.h, строка 32 · prototype

```
void FCustomizableObjectEditorNodeContextCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0520.md#sym-519706)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-519709"></a>

## SInstanceUpdateDataRow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 56 · function

```
void SInstanceUpdateDataRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<FInstanceUpdateDataElement> & Element,const TSharedPtr<FInstanceUpdateStatistics> & Statistics)
```

AST · строки 56–66

```
58 Записывает в InstanceUpdateElement значение Element
59 Записывает в InstanceUpdateStatistics значение Statistics
61 Вызывает SMultiColumnTableRow<TSharedPtr<FInstanceUpdateDataElement>>::Construct( STableRow::FArguments() .ShowSelection(true) , InOwnerTableView )
```

<a id="sym-519710"></a>

## SInstanceUpdateDataRow::OnInstanceNameNavigation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 69 · function

```
void SInstanceUpdateDataRow::OnInstanceNameNavigation() const
```

AST · строки 69–75

```
71 Если (InstanceUpdateElement && InstanceUpdateElement->Instance)
73   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InstanceUpdateElement->Instance.Get())
```

<a id="sym-519711"></a>

## TextColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 78 · function

```
FSlateColor TextColor(double Value,const FStatistic & Statistic)
```

AST · строки 78–108

```
80 Если (Value < Statistic.LowerBound)
82   Если (Statistic.Min >= Statistic.LowerBound)
84     Возвращает FLinearColor::Green
86   Иначе
88     Объявляет — const float Normalized = (Value - Statistic.Min) / (Statistic.LowerBound - Statistic.Min);
89     Возвращает FLinearColor::LerpUsingHSV(FLinearColor::Green, FLinearColor::Red, 1.0 - Normalized)
92 Иначе
92   Если (Value > Statistic.UpperBound)
94     Если (Statistic.Max <= Statistic.UpperBound)
96       Возвращает FLinearColor::Green
98     Иначе
100       Объявляет — const float Normalized = (Value - Statistic.UpperBound) / (Statistic.Max - Statistic.UpperBound);
101       Возвращает FLinearColor::LerpUsingHSV(FLinearColor::Green, FLinearColor::Red, Normalized)
104   Иначе
106     Возвращает FLinearColor::Green
```

<a id="sym-519712"></a>

## SInstanceUpdateDataRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 111 · function

```
TSharedRef<SWidget> SInstanceUpdateDataRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 111–218

```
113 Если (!InstanceUpdateElement)
115   Возвращает SNullWidget::NullWidget
118 Если (InColumnName == InstanceUpdatesMainDataColumns::InstanceNameColumnID)
120   Возвращает SNew(SHyperlink) .Style(FAppStyle::Get(), TEXT("NavigationHyperlink")) .Text(FText::FromString(InstanceUpdateElement->Instance->GetName())) .OnNavigate(this, &SInstanceUpdateDataRow::OnInstanceNameNavigation)
125 Иначе
125   Если (InColumnName == InstanceUpdatesMainDataColumns::InstanceUpdateTypeID)
127     Возвращает SNew(STextBlock) .Text(FText::FromString(InstanceUpdateElement->UpdateStats.UpdateType))
130   Иначе
130     Если (InColumnName == InstanceUpdatesMainDataColumns::InstanceTriangleCount)
132       Возвращает SNew(STextBlock) .Text( FText::AsNumber(InstanceUpdateElement->UpdateStats.TriangleCount)) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.TriangleCount, InstanceUpdateStatistics->TriangleCount))
136     Иначе
136       Если (InColumnName == InstanceUpdatesMainDataColumns::InstanceDescriptorColumnID)
138         Возвращает SNew(STextBlock) .Text(FText::FromString(InstanceUpdateElement->UpdateStats.Descriptor))
141       Иначе
141         Если (InColumnName == InstanceUpdatesMainDataColumns::InstanceUpdateResultColumnID)
143           Объявляет — FSlateColor TextColor;
144           Выбор ветви — switch (InstanceUpdateElement->UpdateStats.UpdateResult)
146             Ветка EUpdateResult::Success
147               Записывает в TextColor значение FSlateColor(FLinearColor::Green)
148               Выходит из ближайшего цикла или switch — break;
149             Ветка EUpdateResult::Warning
150               Записывает в TextColor значение FSlateColor(FLinearColor::Yellow)
151               Выходит из ближайшего цикла или switch — break;
152             Ветка EUpdateResult::Error
153             Ветка EUpdateResult::ErrorOptimized
154             Ветка EUpdateResult::ErrorReplaced
155             Ветка EUpdateResult::ErrorDiscarded
156             Ветка EUpdateResult::Error16BitBoneIndex
157               Записывает в TextColor значение FSlateColor(FLinearColor::Red)
158               Выходит из ближайшего цикла или switch — break;
161           Возвращает SNew(STextBlock) .Text(UEnum::GetDisplayValueAsText( InstanceUpdateElement->UpdateStats.UpdateResult)) .ColorAndOpacity(TextColor)
165         Иначе
165           Если (InColumnName == InstanceUpdatesMainDataColumns::QueueTimeColumnID)
167             Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.QueueTime))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.QueueTime, InstanceUpdateStatistics->QueueTime))
172           Иначе
172             Если (InColumnName == InstanceUpdatesMainDataColumns::UpdateTimeColumnID)
174               Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.UpdateTime))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.UpdateTime, InstanceUpdateStatistics->UpdateTime))
178             Иначе
178               Если (InColumnName == InstanceUpdatesMainDataColumns::GetMeshTimeColumnID)
180                 Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.TaskGetMeshesTime))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.TaskGetMeshesTime, InstanceUpdateStatistics->TaskGetMeshTime))
184               Иначе
184                 Если (InColumnName == InstanceUpdatesMainDataColumns::GetImagesTimeColumnID)
186                   Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.4f"),InstanceUpdateElement->UpdateStats.TaskGetImagesTime))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.TaskGetImagesTime, InstanceUpdateStatistics->TaskGetImagesTime))
190                 Иначе
190                   Если (InColumnName == InstanceUpdatesMainDataColumns::ConvertResourcesTimeColumnID)
192                     Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.TaskConvertResourcesTime))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.TaskConvertResourcesTime, InstanceUpdateStatistics->TaskConvertResourcesTime))
196                   Иначе
196                     Если (InColumnName == InstanceUpdatesMainDataColumns::CallbacksTimeColumnID)
198                       Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.TaskCallbacksTime))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.TaskCallbacksTime, InstanceUpdateStatistics->TaskCallbacksTime))
202                     Иначе
202                       Если (InColumnName == InstanceUpdatesMainDataColumns::UpdatePeakMemoryColumnID)
204                         Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.UpdatePeakMemory))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.UpdatePeakMemory, InstanceUpdateStatistics->UpdatePeakMemory))
208                       Иначе
208                         Если (InColumnName == InstanceUpdatesMainDataColumns::UpdateRealPeakMemoryColumnID)
210                           Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.2f"),InstanceUpdateElement->UpdateStats.UpdateRealPeakMemory))) .ColorAndOpacity(TextColor(InstanceUpdateElement->UpdateStats.UpdateRealPeakMemory, InstanceUpdateStatistics->UpdateRealPeakMemory))
217 Возвращает SNullWidget::NullWidget
```

<a id="sym-519713"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 224 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::Construct(const FArguments & InArgs)
```

AST · строки 224–438

```
226 Записывает в CustomizableObject значение TStrongObjectPtr(InArgs._CustomizableObject)
227 Записывает в System значение UCustomizableObjectSystem::GetInstance()
230 Объявляет — FPostCompileDelegate& PostCompilationDelegate = CustomizableObject->GetPostCompileDelegate();
231 Вызывает PostCompilationDelegate.AddSP(this,&SCustomizableObjectEditorPerformanceAnalyzer::OnCustomizableObjectCompilationFinished)
233 Если (CustomizableObject->IsCompiled())
235   Вызывает CacheCustomizableObjectModelData()
238 Объявляет — const FSlateColor StopUpdatesButtonColor = FSlateColor(FLinearColor(1,0,0));
241 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) // Show compiled model information + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(5,2) .Visibility(this,&SCustomizableObjectEditorPerformanceAnalyzer::GetVisibilityForBenchmarkingSettingsMessage) [ SNew(SWarningOrErrorBox) .Message(LOCTEXT("SCustomizableObjectEditorPerformanceAnalyzerBenchmarkSettingsLabel","For a Benchmark run it is recomended to use as \"Optimization Level\" the value of \"MAXIMUM\"")) .MessageStyle(EMessageStyle::Warning) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Visibility(this,&SCustomizableObjectEditorPerformanceAnalyzer::GetVisibilityForBenchmarkingSettingsMessage) ] // Instance generation controls + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) .Padding(5,10) [ SNew(SVerticalBox) // Set the amount of instances to generate per state + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().HAlign(HAlign_Left) .FillWidth(1) [ SNew(STextBlock) .Text(LOCTEXT("SCustomizableObjectEditorPerformanceAnalyzerAmountOfInstancesLabel", "Instances per State : ")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<uint32>) .OnValueChanged(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueChange) .OnValueCommitted(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueCommited) .Value(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueRequested) .AllowSpin(false) .Delta(1) ] ] // Button to generate the instances + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked(this,&SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateButtonClicked) .IsEnabled(this, &SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateButtonEnabled) .Text(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetGenerateInstancesButtonText) .HAlign(HAlign_Center) ] // Button to stop the generation of instances + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked(this,&SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateAbortButtonClicked) .IsEnabled(this, &SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateAbortButtonEnabled) .Visibility(this, &SCustomizableObjectEditorPerformanceAnalyzer::ShouldInstanceUpdateAbortButtonBeVisible) .Text(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetStopUpdatesButtonText) .ButtonColorAndOpacity(StopUpdatesButtonColor) .HAlign(HAlign_Center) ] ] ] // Listview space + SHorizontalBox::Slot() .FillWidth(6) .Padding(5,10) [ SAssignNew(InstanceUpdatesListView,SListView<TSharedPtr<FInstanceUpdateDataElement>>) .ListItemsSource(&InstanceUpdateElements) .OnGenerateRow(this,&SCustomizableObjectEditorPerformanceAnalyzer::OnGenerateInstanceUpdateRow) .SelectionMode(ESelectionMode::Single) .IsFocusable(true) .Orientation(Orient_Vertical) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::InstanceNameColumnID) .DefaultLabel(FText(LOCTEXT("InstanceNameColumnLabel","Name"))) .DefaultTooltip(FText(LOCTEXT("InstanceNameColumnToolTip","Customizable Object Instance name"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::InstanceNameColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .FillWidth(2) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::InstanceUpdateResultColumnID) .DefaultLabel(FText(LOCTEXT("InstanceUpdateResultColumnLabel", "Result"))) .DefaultTooltip(FText(LOCTEXT("InstanceUpdateResultColumnToolTip", "Instance generation result"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::InstanceUpdateResultColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::InstanceTriangleCount) .DefaultLabel(FText(LOCTEXT("InstanceTriangleCountColumnLabel","Triangle Count"))) .DefaultTooltip(FText(LOCTEXT("InstanceTriangleCountColumnToolTip","Customizable Object Instance amount of triangles generated for all Components and all Lods"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::InstanceTriangleCount) .HAlignCell(EHorizontalAlignment::HAlign_Right) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::QueueTimeColumnID) .DefaultLabel(FText(LOCTEXT("QueueTimeColumnLabel", "Queue (ms)"))) .DefaultTooltip(FText(LOCTEXT("QueueTimeColumnToolTip", "Time spent before starting the update"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::QueueTimeColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::UpdateTimeColumnID) .DefaultLabel(FText(LOCTEXT("UpdateTimeColumnLabel", "Initial Generation (ms)"))) .DefaultTooltip(FText(LOCTEXT("UpdateTimeColumnToolTip", "Initial generation - Total time"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::UpdateTimeColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::GetMeshTimeColumnID) .DefaultLabel(FText(LOCTEXT("GetMeshTimeColumnLabel", "GetMesh (ms)"))) .DefaultTooltip( FText(LOCTEXT("GetMeshTimeColumnToolTip", "Initial generation - Mesh generation time"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::GetMeshTimeColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::GetImagesTimeColumnID) .DefaultLabel(FText(LOCTEXT("GetImagesTimeColumnLabel", "GetImages (ms)"))) .DefaultTooltip(FText(LOCTEXT("GetImagesTimeColumnToolTip", "Initial generation - Image generation time"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::GetImagesTimeColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::ConvertResourcesTimeColumnID) .DefaultLabel( FText(LOCTEXT("ConvertResourcesTimeColumnLabel", "ConvertResources (ms)"))) .DefaultTooltip(FText(LOCTEXT("ConvertResourcesTimeColumnToolTip", "Initial generation - Time converting resources from Mutable format to target format"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::ConvertResourcesTimeColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::CallbacksTimeColumnID) .DefaultLabel(FText(LOCTEXT("CallbacksTimeColumnLabel", "Callbacks (ms)"))) .DefaultTooltip(FText(LOCTEXT("CallbacksTimeColumnToolTip", "Initial generation - User attached callbacks"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::CallbacksTimeColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::UpdatePeakMemoryColumnID) .DefaultLabel(FText(LOCTEXT("UpdatePeakMemoryColumnLabel", "Update Peak (MB)"))) .DefaultTooltip(FText(LOCTEXT("UpdatePeakMemoryColumnToolTip", "Maximum memory used by Mutable by the Update"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::UpdatePeakMemoryColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) + SHeaderRow::Column(InstanceUpdatesMainDataColumns::UpdateRealPeakMemoryColumnID) .DefaultLabel(FText(LOCTEXT("UpdateRealPeakMemoryColumnLabel", "Update Real Peak (MB)"))) .DefaultTooltip(FText(LOCTEXT("UpdateRealPeakMemoryColumnToolTip", "Maximum memory used by Mutable during the Update (Update Peak + Previously used Mutable memory)"))) .OnSort(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort) .SortMode(this, &SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode, InstanceUpdatesMainDataColumns::UpdateRealPeakMemoryColumnID) .HAlignCell(EHorizontalAlignment::HAlign_Right) .FillWidth(1) ) ] ]
```

<a id="sym-519714"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::~SCustomizableObjectEditorPerformanceAnalyzer

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 441 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::~SCustomizableObjectEditorPerformanceAnalyzer()
```

AST · строки 441–451

```
444 Если (AreUpdatesPending())
446   Вызывает ClearPendingUpdatesQueue()
447   Записывает в bIsPerformanceAnalyzerRunning значение false
450 Вызывает SetMutableBenchmarkingSystemState(false)
```

<a id="sym-519715"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetVisibilityForBenchmarkingSettingsMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 454 · function

```
EVisibility SCustomizableObjectEditorPerformanceAnalyzer::GetVisibilityForBenchmarkingSettingsMessage() const
```

AST · строки 454–469

```
456 Если (LastCompilationOptions)
458   Если (LastCompilationOptions->OptimizationLevel == CustomizableObjectBenchmarkingUtils::GetOptimizationLevelForBenchmarking())
460     Возвращает EVisibility::Collapsed
462   Иначе
464     Возвращает EVisibility::Visible
468 Возвращает EVisibility::Collapsed
```

<a id="sym-519716"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 472 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueChange(uint32 NewValue)
```

AST · строки 472–478

```
474 Если (NewValue > 0)
476   Записывает в InstancesToGeneratePerState значение NewValue
```

<a id="sym-519717"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 481 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueCommited(uint32 NewValue,ETextCommit::Type CommitType)
```

AST · строки 481–491

```
483 Если (NewValue > 0)
485   Записывает в InstancesToGeneratePerState значение NewValue
487 Иначе
489   Записывает в InstancesToGeneratePerState значение 24
```

<a id="sym-519718"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueRequested

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 494 · function

```
TOptional<uint32> SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueRequested() const
```

AST · строки 494–497

```
496 Возвращает InstancesToGeneratePerState
```

<a id="sym-519719"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateButtonEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 500 · function

```
bool SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateButtonEnabled() const
```

AST · строки 500–503

```
502 Возвращает !bIsPerformanceAnalyzerRunning && CustomizableObject && CustomizableObject->IsCompiled() && !AreUpdatesPending()
```

<a id="sym-519720"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 506 · function

```
FReply SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateButtonClicked()
```

AST с фрагментами · строки 506–534

```
508 Вызывает check(CustomizableObject)
511 Вызывает check(!AreUpdatesPending())
513 Вызывает InstanceUpdateElements.Reset()
514 Вызывает InstanceUpdatesListView->RequestListRefresh()
516 Записывает в UpdatedInstancesCount значение 0
517 Записывает в TotalScheduledUpdates значение 0
522 Если (!CustomizableObjectBenchmarkingUtils::GenerateDeterministicSetOfInstances(*CustomizableObject ,InstancesToGeneratePerState,InstancesToUpdate,TotalScheduledUpdates))
524   Вызывает UE_LOGF(LogMutable,Error, "Mutable Customizable Object Instance generation failed. Aborting perf test.")
525   Возвращает FReply::Handled()
527 Вызывает check (!InstancesToUpdate.IsEmpty())
530 Записывает в bIsPerformanceAnalyzerRunning значение true
531 Вызывает ScheduleNextInstanceUpdate()
533 Возвращает FReply::Handled()
```

<a id="sym-519721"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetGenerateInstancesButtonText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 537 · function

```
FText SCustomizableObjectEditorPerformanceAnalyzer::GetGenerateInstancesButtonText() const
```

AST · строки 537–557

```
539 Если (CustomizableObject && !CustomizableObject->IsCompiled())
541   Возвращает FText::FromString(TEXT("CO is not compiled"))
544 Если (bIsPerformanceAnalyzerRunning && !AreUpdatesPending())
546   Возвращает FText::FromString(TEXT("Another instance is running"))
549 Если (!AreUpdatesPending())
551   Возвращает FText::FromString(TEXT("Generate Random Instances"))
553 Иначе
555   Возвращает FText::FromString(FString::Printf(TEXT("Updated %u / %u instances"),UpdatedInstancesCount, TotalScheduledUpdates))
555   Операция — ;
```

<a id="sym-519722"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ShouldInstanceUpdateAbortButtonBeVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 560 · function

```
EVisibility SCustomizableObjectEditorPerformanceAnalyzer::ShouldInstanceUpdateAbortButtonBeVisible() const
```

AST · строки 560–563

```
562 Возвращает AreUpdatesPending() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-519723"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetStopUpdatesButtonText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 566 · function

```
FText SCustomizableObjectEditorPerformanceAnalyzer::GetStopUpdatesButtonText() const
```

AST · строки 566–578

```
569 Если (InstancesToUpdate.IsEmpty() && CurrentInstance)
572   Возвращает FText::FromString(TEXT("STOPPING..."))
574 Иначе
576   Возвращает FText::FromString(TEXT("STOP"))
```

<a id="sym-519724"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateAbortButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 581 · function

```
FReply SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateAbortButtonClicked()
```

AST · строки 581–588

```
583 Вызывает ClearPendingUpdatesQueue()
584 Записывает в bIsPerformanceAnalyzerRunning значение false
587 Возвращает FReply::Handled()
```

<a id="sym-519725"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateAbortButtonEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 591 · function

```
bool SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateAbortButtonEnabled() const
```

AST · строки 591–595

```
594 Возвращает !InstancesToUpdate.IsEmpty()
```

<a id="sym-519726"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ClearPendingUpdatesQueue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 598 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::ClearPendingUpdatesQueue()
```

AST · строки 598–601

```
600 Цикл с условием — while(InstancesToUpdate.Dequeue())
```

<a id="sym-519727"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::CacheCustomizableObjectModelData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 604 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::CacheCustomizableObjectModelData()
```

AST · строки 604–614

```
606 Если (!CustomizableObject)
608   Завершает вызов без значения
613 Записывает в LastCompilationOptions значение MakeShared<FCompilationOptions>(GetCompilationOptions(*CustomizableObject))
```

<a id="sym-519728"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnCustomizableObjectCompilationFinished

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 617 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnCustomizableObjectCompilationFinished()
```

AST · строки 617–643

```
619 Вызывает check(CustomizableObject)
623 Если (AreUpdatesPending())
625   Записывает в bIsPerformanceAnalyzerRunning значение false
632 Вызывает ClearPendingUpdatesQueue()
633 Записывает в CurrentInstance значение nullptr
634 Если (!InstanceUpdateElements.IsEmpty())
637   Вызывает InstanceUpdateElements.Empty()
638   Вызывает InstanceUpdatesListView->RequestListRefresh()
642 Вызывает CacheCustomizableObjectModelData()
```

<a id="sym-519729"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::SetMutableBenchmarkingSystemState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 646 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::SetMutableBenchmarkingSystemState(const bool bNewState)
```

AST · строки 646–653

```
649 Вызывает FLogBenchmarkUtil::SetBenchmarkReportingStateOverride(bNewState)
652 Вызывает UCustomizableObjectSystemPrivate::SetUsageOfBenchmarkingSettings(bNewState)
```

<a id="sym-519730"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 656 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами System. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает Collector.AddReferencedObject(System)
```

<a id="sym-519731"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetReferencerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 662 · function

```
FString SCustomizableObjectEditorPerformanceAnalyzer::GetReferencerName() const
```

AST · строки 662–665

```
664 Возвращает FString(TEXT("SCustomizableObjectEditorPerformanceAnalyzer"))
```

<a id="sym-519732"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 668 · function

```
EColumnSortMode::Type SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode(FName ColumnName) const
```

AST · строки 668–676

```
670 Если (CurrentSortColumn != ColumnName)
672   Возвращает EColumnSortMode::None
675 Возвращает SortMode
```

<a id="sym-519733"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnGenerateInstanceUpdateRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 679 · function

```
TSharedRef<ITableRow> SCustomizableObjectEditorPerformanceAnalyzer::OnGenerateInstanceUpdateRow(TSharedPtr<FInstanceUpdateDataElement> InstanceUpdateDataElement,const TSharedRef<STableViewBase> & TableViewBase)
```

AST · строки 679–683

```
681 Объявляет — TSharedRef<SInstanceUpdateDataRow> Row = SNew(SInstanceUpdateDataRow, TableViewBase, InstanceUpdateDataElement, InstanceUpdateStatistics);
682 Возвращает Row
```

<a id="sym-519734"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 686 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort(EColumnSortPriority::Type ColumnPriority,const FName & ColumnId,EColumnSortMode::Type NewSortMode)
```

AST · строки 686–874

```
688 Записывает в CurrentSortColumn значение ColumnId
689 Записывает в SortMode значение NewSortMode
691 Если (ColumnId == InstanceUpdatesMainDataColumns::InstanceNameColumnID)
693   Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { return NewSortMode == EColumnSortMode::Ascending ? ElementA->UpdateIndex < ElementB->UpdateIndex : ElementA->UpdateIndex > ElementB->UpdateIndex; } return ElementA.IsValid(); })
703 Иначе
703   Если (ColumnId == InstanceUpdatesMainDataColumns::InstanceUpdateResultColumnID)
705     Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const FString NameA = UEnum::GetValueAsString(ElementA->UpdateStats.UpdateResult); const FString NameB = UEnum::GetValueAsString(ElementB->UpdateStats.UpdateResult); return NewSortMode == EColumnSortMode::Ascending ? NameA < NameB : NameA > NameB; } return ElementA.IsValid(); })
718   Иначе
718     Если (ColumnId == InstanceUpdatesMainDataColumns::QueueTimeColumnID)
720       Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.QueueTime; const double ValB = ElementB->UpdateStats.QueueTime; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
733     Иначе
733       Если (ColumnId == InstanceUpdatesMainDataColumns::InstanceTriangleCount)
735         Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const uint32 ValA = ElementA->UpdateStats.TriangleCount; const uint32 ValB = ElementB->UpdateStats.TriangleCount; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
748       Иначе
748         Если (ColumnId == InstanceUpdatesMainDataColumns::UpdateTimeColumnID)
750           Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.UpdateTime; const double ValB = ElementB->UpdateStats.UpdateTime; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
763         Иначе
763           Если (ColumnId == InstanceUpdatesMainDataColumns::GetMeshTimeColumnID)
765             Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.TaskGetMeshesTime; const double ValB = ElementB->UpdateStats.TaskGetMeshesTime; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
778           Иначе
778             Если (ColumnId == InstanceUpdatesMainDataColumns::GetImagesTimeColumnID)
780               Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.TaskGetImagesTime; const double ValB = ElementB->UpdateStats.TaskGetImagesTime; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
793             Иначе
793               Если (ColumnId == InstanceUpdatesMainDataColumns::ConvertResourcesTimeColumnID)
795                 Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.TaskConvertResourcesTime; const double ValB = ElementB->UpdateStats.TaskConvertResourcesTime; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
808               Иначе
808                 Если (ColumnId == InstanceUpdatesMainDataColumns::CallbacksTimeColumnID)
810                   Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.TaskCallbacksTime; const double ValB = ElementB->UpdateStats.TaskCallbacksTime; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
823                 Иначе
823                   Если (ColumnId == InstanceUpdatesMainDataColumns::UpdatePeakMemoryColumnID)
825                     Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.UpdatePeakMemory; const double ValB = ElementB->UpdateStats.UpdatePeakMemory; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
838                   Иначе
838                     Если (ColumnId == InstanceUpdatesMainDataColumns::UpdateRealPeakMemoryColumnID)
840                       Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const double ValA = ElementA->UpdateStats.UpdateRealPeakMemory; const double ValB = ElementB->UpdateStats.UpdateRealPeakMemory; return NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB; } return ElementA.IsValid(); })
853                     Иначе
853                       Если (ColumnId == InstanceUpdatesMainDataColumns::InstanceUpdateTypeID)
855                         Вызывает InstanceUpdateElements.StableSort([&](const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB) { if (ElementA.IsValid() && ElementB.IsValid()) { const FString NameA = ElementA->UpdateStats.UpdateType; const FString NameB = ElementB->UpdateStats.UpdateType; return NewSortMode == EColumnSortMode::Ascending ? NameA < NameB : NameA > NameB; } return ElementA.IsValid(); })
868                       Иначе
870                         Вызывает check(false)
873 Вызывает InstanceUpdatesListView->RequestListRefresh()
```

<a id="sym-519735"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 694 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90102(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 694–701

```
693 Захват лямбды — [&]
695 Если (ElementA.IsValid() && ElementB.IsValid())
697   Возвращает NewSortMode == EColumnSortMode::Ascending ? ElementA->UpdateIndex < ElementB->UpdateIndex : ElementA->UpdateIndex > ElementB->UpdateIndex
700 Возвращает ElementA.IsValid()
```

<a id="sym-519736"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 706 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90202(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 706–716

```
705 Захват лямбды — [&]
707 Если (ElementA.IsValid() && ElementB.IsValid())
709   Объявляет — const FString NameA = UEnum::GetValueAsString(ElementA->UpdateStats.UpdateResult);
710   Объявляет — const FString NameB = UEnum::GetValueAsString(ElementB->UpdateStats.UpdateResult);
712   Возвращает NewSortMode == EColumnSortMode::Ascending ? NameA < NameB : NameA > NameB
715 Возвращает ElementA.IsValid()
```

<a id="sym-519737"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 721 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90302(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 721–731

```
720 Захват лямбды — [&]
722 Если (ElementA.IsValid() && ElementB.IsValid())
724   Объявляет — const double ValA = ElementA->UpdateStats.QueueTime;
725   Объявляет — const double ValB = ElementB->UpdateStats.QueueTime;
727   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
730 Возвращает ElementA.IsValid()
```

<a id="sym-519738"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 736 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90402(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 736–746

```
735 Захват лямбды — [&]
737 Если (ElementA.IsValid() && ElementB.IsValid())
739   Объявляет — const uint32 ValA = ElementA->UpdateStats.TriangleCount;
740   Объявляет — const uint32 ValB = ElementB->UpdateStats.TriangleCount;
742   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
745 Возвращает ElementA.IsValid()
```

<a id="sym-519739"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 751 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90502(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 751–761

```
750 Захват лямбды — [&]
752 Если (ElementA.IsValid() && ElementB.IsValid())
754   Объявляет — const double ValA = ElementA->UpdateStats.UpdateTime;
755   Объявляет — const double ValB = ElementB->UpdateStats.UpdateTime;
757   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
760 Возвращает ElementA.IsValid()
```

<a id="sym-519740"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 766 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90602(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 766–776

```
765 Захват лямбды — [&]
767 Если (ElementA.IsValid() && ElementB.IsValid())
769   Объявляет — const double ValA = ElementA->UpdateStats.TaskGetMeshesTime;
770   Объявляет — const double ValB = ElementB->UpdateStats.TaskGetMeshesTime;
772   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
775 Возвращает ElementA.IsValid()
```

<a id="sym-519741"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 781 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90702(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 781–791

```
780 Захват лямбды — [&]
782 Если (ElementA.IsValid() && ElementB.IsValid())
784   Объявляет — const double ValA = ElementA->UpdateStats.TaskGetImagesTime;
785   Объявляет — const double ValB = ElementB->UpdateStats.TaskGetImagesTime;
787   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
790 Возвращает ElementA.IsValid()
```

<a id="sym-519742"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 796 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90802(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 796–806

```
795 Захват лямбды — [&]
797 Если (ElementA.IsValid() && ElementB.IsValid())
799   Объявляет — const double ValA = ElementA->UpdateStats.TaskConvertResourcesTime;
800   Объявляет — const double ValB = ElementB->UpdateStats.TaskConvertResourcesTime;
802   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
805 Возвращает ElementA.IsValid()
```

<a id="sym-519743"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 811 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90902(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 811–821

```
810 Захват лямбды — [&]
812 Если (ElementA.IsValid() && ElementB.IsValid())
814   Объявляет — const double ValA = ElementA->UpdateStats.TaskCallbacksTime;
815   Объявляет — const double ValB = ElementB->UpdateStats.TaskCallbacksTime;
817   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
820 Возвращает ElementA.IsValid()
```

<a id="sym-519744"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90a02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 826 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90a02(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 826–836

```
825 Захват лямбды — [&]
827 Если (ElementA.IsValid() && ElementB.IsValid())
829   Объявляет — const double ValA = ElementA->UpdateStats.UpdatePeakMemory;
830   Объявляет — const double ValB = ElementB->UpdateStats.UpdatePeakMemory;
832   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
835 Возвращает ElementA.IsValid()
```

<a id="sym-519745"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90b02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 841 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90b02(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 841–851

```
840 Захват лямбды — [&]
842 Если (ElementA.IsValid() && ElementB.IsValid())
844   Объявляет — const double ValA = ElementA->UpdateStats.UpdateRealPeakMemory;
845   Объявляет — const double ValB = ElementB->UpdateStats.UpdateRealPeakMemory;
847   Возвращает NewSortMode == EColumnSortMode::Ascending ? ValA < ValB : ValA > ValB
850 Возвращает ElementA.IsValid()
```

<a id="sym-519746"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90c02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 856 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort::__anon551210b90c02(const TSharedPtr<FInstanceUpdateDataElement>& ElementA, const TSharedPtr<FInstanceUpdateDataElement>& ElementB)
```

Лямбда AST · строки 856–866

```
855 Захват лямбды — [&]
857 Если (ElementA.IsValid() && ElementB.IsValid())
859   Объявляет — const FString NameA = ElementA->UpdateStats.UpdateType;
860   Объявляет — const FString NameB = ElementB->UpdateStats.UpdateType;
862   Возвращает NewSortMode == EColumnSortMode::Ascending ? NameA < NameB : NameA > NameB
865 Возвращает ElementA.IsValid()
```

<a id="sym-519747"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnBenchmarkMeshUpdated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 877 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnBenchmarkMeshUpdated(TSharedRef<FUpdateContextPrivate> UpdateContextPrivate,FInstanceUpdateStats UpdateStats)
```

AST · строки 877–916

```
879 Если (CurrentInstance.Get() != UpdateContextPrivate->Instance)
881   Завершает вызов без значения
885 Объявляет — TSharedPtr<FInstanceUpdateDataElement> InstanceElement = MakeShared<FInstanceUpdateDataElement>();
886 Записывает в InstanceElement->Instance значение CurrentInstance
887 Записывает в InstanceElement->UpdateStats значение UpdateStats
888 Записывает в InstanceElement->UpdateIndex значение UpdatedInstancesCount++
891 Вызывает check(InstanceElement)
892 Вызывает InstanceUpdateElements.Push(InstanceElement)
894 Вызывает ComputeStatistics()
897 Записывает в CurrentInstance значение nullptr
900 Вызывает check(InstanceUpdatesListView)
901 Вызывает InstanceUpdatesListView->RebuildList()
904 Вызывает System->GetPrivate()->LogBenchmarkUtil.OnMeshUpdateReported.Remove(OnMeshUpdatePerfReportDelegateHandle)
907 Если (!InstancesToUpdate.IsEmpty())
909   Вызывает ScheduleNextInstanceUpdate()
911 Иначе
913   Вызывает SetMutableBenchmarkingSystemState(false)
914   Записывает в bIsPerformanceAnalyzerRunning значение false
```

<a id="sym-519748"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ScheduleNextInstanceUpdate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 919 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::ScheduleNextInstanceUpdate()
```

AST с фрагментами · строки 919–934

```
922 Вызывает InstancesToUpdate.Dequeue(CurrentInstance)
923 Вызывает check(CurrentInstance)
926 Вызывает SetMutableBenchmarkingSystemState(true)
929 Объявляет — FInstanceUpdateNativeDelegate InstanceUpdateNativeDelegate;
930 Вызывает CurrentInstance->UpdateSkeletalMeshAsyncResult(InstanceUpdateNativeDelegate, true, true)
933 Записывает в OnMeshUpdatePerfReportDelegateHandle значение System->GetPrivate()->LogBenchmarkUtil.OnMeshUpdateReported.AddSP(this, &SCustomizableObjectEditorPerformanceAnalyzer::OnBenchmarkMeshUpdated)
```

<a id="sym-519749"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::AreUpdatesPending

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 937 · function

```
bool SCustomizableObjectEditorPerformanceAnalyzer::AreUpdatesPending() const
```

AST · строки 937–940

```
939 Возвращает CurrentInstance || !InstancesToUpdate.IsEmpty()
```

<a id="sym-519750"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 943 · function

```
void SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics()
```

AST · строки 943–988

```
945 Объявляет — const int32 Num = InstanceUpdateElements.Num();
947 Объявляет — auto Compute = [this, Num](FStatistic& Statistic, const TFunction<double(int32)>& GetValue) { Statistic = {}; if (!Num) { return; } TArray<double> Values; Values.Reserve(Num); for (int32 Index = 0; Index < Num; ++Index) { Values.Add(GetValue(Index)); } Values.Sort(); Statistic.Min = Values[0]; Statistic.Max = Values.Last(); const double Q1 = Values[static_cast<int32>(Num * 0.25)]; const double Q3 = Values[static_cast<int32>(Num * 0.75)]; const double IQR = Q3 - Q1; Statistic.LowerBound = Q1 - 1.5 * IQR; Statistic.UpperBound = Q3 + 1.5 * IQR; };
976 Вызывает Compute(InstanceUpdateStatistics->TriangleCount, [&](int32 Index){ return InstanceUpdateElements[Index]->UpdateStats.TriangleCount; })
977 Вызывает Compute(InstanceUpdateStatistics->QueueTime, [&](int32 Index){ return InstanceUpdateElements[Index]->UpdateStats.QueueTime; })
978 Вызывает Compute(InstanceUpdateStatistics->UpdateTime, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.UpdateTime; })
979 Вызывает Compute(InstanceUpdateStatistics->TaskGetMeshTime, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskGetMeshesTime; })
980 Вызывает Compute(InstanceUpdateStatistics->TaskGetImagesTime, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskGetImagesTime; })
981 Вызывает Compute(InstanceUpdateStatistics->TaskConvertResourcesTime, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskConvertResourcesTime; })
982 Вызывает Compute(InstanceUpdateStatistics->TaskCallbacksTime, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskCallbacksTime; })
983 Вызывает Compute(InstanceUpdateStatistics->UpdatePeakMemory, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.UpdatePeakMemory; })
984 Вызывает Compute(InstanceUpdateStatistics->UpdateRealPeakMemory, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.UpdateRealPeakMemory; })
985 Вызывает Compute(InstanceUpdateStatistics->TaskUpdateImageTime, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskUpdateImageTime; })
986 Вызывает Compute(InstanceUpdateStatistics->TaskUpdateImagePeakMemory, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskUpdateImagePeakMemory; })
987 Вызывает Compute(InstanceUpdateStatistics->TaskUpdateImageRealPeakMemory, [&](int32 Index) { return InstanceUpdateElements[Index]->UpdateStats.TaskUpdateImageRealPeakMemory; })
```

<a id="sym-519751"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b90d02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 948 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b90d02(FStatistic& Statistic, const TFunction<double(int32)>& GetValue)
```

Лямбда AST · строки 948–974

```
947 Захват лямбды — [this, Num]
949 Записывает в Statistic значение {}
951 Если (!Num)
953   Завершает вызов без значения
956 Объявляет — TArray<double> Values;
957 Вызывает Values.Reserve(Num)
958 Цикл — for (int32 Index = 0; Index < Num; ++Index)
960   Вызывает Values.Add(GetValue(Index))
963 Вызывает Values.Sort()
965 Записывает в Statistic.Min значение Values[0]
966 Записывает в Statistic.Max значение Values.Last()
968 Объявляет — const double Q1 = Values[static_cast<int32>(Num * 0.25)];
969 Объявляет — const double Q3 = Values[static_cast<int32>(Num * 0.75)];
970 Объявляет — const double IQR = Q3 - Q1;
972 Записывает в Statistic.LowerBound значение Q1 - 1.5 * IQR
973 Записывает в Statistic.UpperBound значение Q3 + 1.5 * IQR
```

<a id="sym-519752"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b90e02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 976 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b90e02(int32 Index)
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [&]
976 Возвращает InstanceUpdateElements[Index]->UpdateStats.TriangleCount
```

<a id="sym-519753"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b90f02

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 977 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b90f02(int32 Index)
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — [&]
977 Возвращает InstanceUpdateElements[Index]->UpdateStats.QueueTime
```

<a id="sym-519754"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91002

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 978 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91002(int32 Index)
```

Лямбда AST · строки 978–978

```
978 Захват лямбды — [&]
978 Возвращает InstanceUpdateElements[Index]->UpdateStats.UpdateTime
```

<a id="sym-519755"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 979 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91102(int32 Index)
```

Лямбда AST · строки 979–979

```
979 Захват лямбды — [&]
979 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskGetMeshesTime
```

<a id="sym-519756"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 980 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91202(int32 Index)
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — [&]
980 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskGetImagesTime
```

<a id="sym-519757"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 981 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91302(int32 Index)
```

Лямбда AST · строки 981–981

```
981 Захват лямбды — [&]
981 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskConvertResourcesTime
```

<a id="sym-519758"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91402

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 982 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91402(int32 Index)
```

Лямбда AST · строки 982–982

```
982 Захват лямбды — [&]
982 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskCallbacksTime
```

<a id="sym-519759"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91502

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 983 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91502(int32 Index)
```

Лямбда AST · строки 983–983

```
983 Захват лямбды — [&]
983 Возвращает InstanceUpdateElements[Index]->UpdateStats.UpdatePeakMemory
```

<a id="sym-519760"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91602

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 984 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91602(int32 Index)
```

Лямбда AST · строки 984–984

```
984 Захват лямбды — [&]
984 Возвращает InstanceUpdateElements[Index]->UpdateStats.UpdateRealPeakMemory
```

<a id="sym-519761"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91702

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 985 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91702(int32 Index)
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — [&]
985 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskUpdateImageTime
```

<a id="sym-519762"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91802

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 986 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91802(int32 Index)
```

Лямбда AST · строки 986–986

```
986 Захват лямбды — [&]
986 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskUpdateImagePeakMemory
```

<a id="sym-519763"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91902

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.cpp, строка 987 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics::__anon551210b91902(int32 Index)
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — [&]
987 Возвращает InstanceUpdateElements[Index]->UpdateStats.TaskUpdateImageRealPeakMemory
```

<a id="sym-519764"></a>

## SInstanceUpdateDataRow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 48 · prototype

```
void SInstanceUpdateDataRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<FInstanceUpdateDataElement> & Element,const TSharedPtr<FInstanceUpdateStatistics> & Statistics)
```

[Разбор связанной реализации](symbols-0520.md#sym-519709)

<a id="sym-519765"></a>

## SInstanceUpdateDataRow::OnInstanceNameNavigation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 56 · prototype

```
void SInstanceUpdateDataRow::OnInstanceNameNavigation() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519710)

Комментарий исходника

```
Method invoked when the hyperlink showing the name of the instance is clicked
```

<a id="sym-519766"></a>

## SInstanceUpdateDataRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 58 · prototype

```
TSharedRef<SWidget> SInstanceUpdateDataRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519712)

<a id="sym-519767"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 69 · function

```
SCustomizableObjectEditorPerformanceAnalyzer::SLATE_BEGIN_ARGS(SCustomizableObjectEditorPerformanceAnalyzer)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-519768"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 70 · prototype

```
SCustomizableObjectEditorPerformanceAnalyzer::SLATE_ARGUMENT(UCustomizableObject *,CustomizableObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-519769"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 79 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0520.md#sym-519730)

Комментарий исходника

```
FGCObject
```

<a id="sym-519770"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetReferencerName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 80 · prototype

```
FString SCustomizableObjectEditorPerformanceAnalyzer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519731)

<a id="sym-519771"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetVisibilityForBenchmarkingSettingsMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 83 · prototype

```
EVisibility SCustomizableObjectEditorPerformanceAnalyzer::GetVisibilityForBenchmarkingSettingsMessage() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519715)

<a id="sym-519772"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 86 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueChange(uint32 NewValue)
```

[Разбор связанной реализации](symbols-0520.md#sym-519716)

Комментарий исходника

```
Instance amount to generate and update controls
```

<a id="sym-519773"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 87 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueCommited(uint32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519717)

<a id="sym-519774"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueRequested

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 88 · prototype

```
TOptional<uint32> SCustomizableObjectEditorPerformanceAnalyzer::OnTargetAmountOfInstancesValueRequested() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519718)

<a id="sym-519775"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 91 · prototype

```
FReply SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateButtonClicked()
```

[Разбор связанной реализации](symbols-0520.md#sym-519720)

Комментарий исходника

```
Random Instances generation and Update button
```

<a id="sym-519776"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateButtonEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 92 · prototype

```
bool SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateButtonEnabled() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519719)

<a id="sym-519777"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetGenerateInstancesButtonText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 93 · prototype

```
FText SCustomizableObjectEditorPerformanceAnalyzer::GetGenerateInstancesButtonText() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519721)

<a id="sym-519778"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateAbortButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 96 · prototype

```
FReply SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateAbortButtonClicked()
```

[Разбор связанной реализации](symbols-0520.md#sym-519724)

Комментарий исходника

```
Methods for the button that allows the user to cancel the execution of the test
```

<a id="sym-519779"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ShouldInstanceUpdateAbortButtonBeVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 97 · prototype

```
EVisibility SCustomizableObjectEditorPerformanceAnalyzer::ShouldInstanceUpdateAbortButtonBeVisible() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519722)

<a id="sym-519780"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateAbortButtonEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 98 · prototype

```
bool SCustomizableObjectEditorPerformanceAnalyzer::IsInstanceUpdateAbortButtonEnabled() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519725)

<a id="sym-519781"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetStopUpdatesButtonText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 99 · prototype

```
FText SCustomizableObjectEditorPerformanceAnalyzer::GetStopUpdatesButtonText() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519723)

<a id="sym-519782"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ClearPendingUpdatesQueue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 102 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::ClearPendingUpdatesQueue()
```

[Разбор связанной реализации](symbols-0520.md#sym-519726)

Комментарий исходника

```
Utility methods
```

<a id="sym-519783"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnCustomizableObjectCompilationFinished

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 105 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnCustomizableObjectCompilationFinished()
```

[Разбор связанной реализации](symbols-0520.md#sym-519728)

Комментарий исходника

```
Compilation handling
```

<a id="sym-519784"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::CacheCustomizableObjectModelData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 106 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::CacheCustomizableObjectModelData()
```

[Разбор связанной реализации](symbols-0520.md#sym-519727)

<a id="sym-519785"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::SetMutableBenchmarkingSystemState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 112 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::SetMutableBenchmarkingSystemState(const bool bNewState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519729)

Комментарий исходника

```
Enable or disable the mutable benchmarking settings.
@param bNewState Set it to true to enable the benchmarking configurations and false to disable them.
```

<a id="sym-519786"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnGenerateInstanceUpdateRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 115 · prototype

```
TSharedRef<ITableRow> SCustomizableObjectEditorPerformanceAnalyzer::OnGenerateInstanceUpdateRow(TSharedPtr<FInstanceUpdateDataElement> InstanceUpdateDataElement,const TSharedRef<STableViewBase> & TableViewBase)
```

[Разбор связанной реализации](symbols-0520.md#sym-519733)

Комментарий исходника

```
ListView methods
```

<a id="sym-519787"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 116 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnInstanceUpdateListViewSort(EColumnSortPriority::Type ColumnPriority,const FName & ColumnId,EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0520.md#sym-519734)

<a id="sym-519788"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 117 · prototype

```
EColumnSortMode::Type SCustomizableObjectEditorPerformanceAnalyzer::GetColumnSortMode(FName ColumnName) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519732)

<a id="sym-519789"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::OnBenchmarkMeshUpdated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 124 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::OnBenchmarkMeshUpdated(TSharedRef<FUpdateContextPrivate> UpdateContextPrivate,FInstanceUpdateStats UpdateStats)
```

[Разбор связанной реализации](symbols-0520.md#sym-519747)

Комментарий исходника

```
Callback invoked each time the LogBenchmarkUtil notifies us that an initial generation update (mesh Update) has been produced
@param UpdateContextPrivate The context of the instance that got updated
@param UpdateStats The Perf data of the instance that was updated.
```

<a id="sym-519790"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ScheduleNextInstanceUpdate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 127 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::ScheduleNextInstanceUpdate()
```

[Разбор связанной реализации](symbols-0520.md#sym-519748)

Комментарий исходника

```
Grab the next available instance to be updated
```

<a id="sym-519791"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::AreUpdatesPending

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 130 · prototype

```
bool SCustomizableObjectEditorPerformanceAnalyzer::AreUpdatesPending() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519749)

Комментарий исходника

```
Determines if there are updates to wait for. Checks not only the queue but also the current instnace being udpated
```

<a id="sym-519792"></a>

## SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorPerformanceAnalyzer.h, строка 132 · prototype

```
void SCustomizableObjectEditorPerformanceAnalyzer::ComputeStatistics()
```

[Разбор связанной реализации](symbols-0520.md#sym-519750)

<a id="sym-519793"></a>

## FCustomizableObjectEditorStyle::Initialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.cpp, строка 17 · function

```
void FCustomizableObjectEditorStyle::Initialize()
```

AST · строки 17–25

```
20 Если (!CustomizableObjectEditorStyleInstance.IsValid())
22   Записывает в CustomizableObjectEditorStyleInstance значение Create()
23   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*CustomizableObjectEditorStyleInstance)
```

<a id="sym-519794"></a>

## FCustomizableObjectEditorStyle::Shutdown

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.cpp, строка 28 · function

```
void FCustomizableObjectEditorStyle::Shutdown()
```

AST · строки 28–36

```
30 Если (CustomizableObjectEditorStyleInstance.IsValid())
32   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*CustomizableObjectEditorStyleInstance.Get())
33   Вызывает ensure(CustomizableObjectEditorStyleInstance.IsUnique())
34   Вызывает CustomizableObjectEditorStyleInstance.Reset()
```

<a id="sym-519795"></a>

## FCustomizableObjectEditorStyle::Get

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.cpp, строка 39 · function

```
const ISlateStyle & FCustomizableObjectEditorStyle::Get()
```

Границы Ctags · строки 39–42

```
41 Возвращает *CustomizableObjectEditorStyleInstance
```

<a id="sym-519796"></a>

## FCustomizableObjectEditorStyle::GetStyleSetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.cpp, строка 45 · function

```
FName FCustomizableObjectEditorStyle::GetStyleSetName()
```

AST · строки 45–49

```
47 Объявляет — static FName StyleSetName(TEXT("CustomizableObjectEditorStyle"));
48 Возвращает StyleSetName
```

<a id="sym-519797"></a>

## FCustomizableObjectEditorStyle::RelativePathToPluginPath

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.cpp, строка 52 · function

```
FString FCustomizableObjectEditorStyle::RelativePathToPluginPath(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 52–56

```
54 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("Mutable"))->GetContentDir();
55 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-519798"></a>

## FCustomizableObjectEditorStyle::Create

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.cpp, строка 65 · function

```
TSharedRef<FSlateStyleSet> FCustomizableObjectEditorStyle::Create()
```

AST · строки 65–184

```
67 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
68 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
69 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
70 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
71 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
73 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("CustomizableObjectEditorStyle"));
74 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir())
75 Вызывает Style->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Mutable/Content"))
77 Вызывает Style->Set("CustomizableObjectEditor.Save", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/SaveCurrent", Icon40x40))
78 Вызывает Style->Set("CustomizableObjectEditor.Save.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/SaveCurrent", Icon20x20))
79 Вызывает Style->Set("CustomizableObjectEditor.Compile", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon40x40))
80 Вызывает Style->Set("CustomizableObjectEditor.Compile.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon20x20))
81 Вызывает Style->Set("CustomizableObjectEditor.CompileOnlySelected", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon40x40))
82 Вызывает Style->Set("CustomizableObjectEditor.CompileOnlySelected.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon20x20))
83 Вызывает Style->Set("CustomizableObjectEditor.ResetCompileOptions", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon40x40))
84 Вызывает Style->Set("CustomizableObjectEditor.ResetCompileOptions.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon20x20))
85 Вызывает Style->Set("CustomizableObjectEditor.GraphViewer", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/BlueprintDebugger", Icon40x40))
86 Вызывает Style->Set("CustomizableObjectEditor.GraphViewer.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/BlueprintDebugger", Icon20x20))
87 Вызывает Style->Set("CustomizableObjectEditor.CodeViewer", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Debug", Icon40x40))
88 Вызывает Style->Set("CustomizableObjectEditor.CodeViewer.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Debug", Icon20x20))
89 Вызывает Style->Set("CustomizableObjectEditor.TextureAnalyzer", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/IssueTracker", Icon40x40))
90 Вызывает Style->Set("CustomizableObjectEditor.TextureAnalyzer.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/IssueTracker", Icon20x20))
91 Вызывает Style->Set("CustomizableObjectEditor.PerformanceReport", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/simulate", Icon40x40))
92 Вызывает Style->Set("CustomizableObjectEditor.PerformanceReport.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/simulate", Icon20x20))
93 Вызывает Style->Set("CustomizableObjectEditor.PerformanceAnalyzer", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/simulate", Icon40x40))
94 Вызывает Style->Set("CustomizableObjectEditor.PerformanceAnalyzer.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/simulate", Icon20x20))
96 Вызывает Style->Set("CustomizableObjectEditor.CompileGatherReferences", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon40x40))
97 Вызывает Style->Set("CustomizableObjectEditor.CompileGatherReferences.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/compile", Icon20x20))
98 Вызывает Style->Set("CustomizableObjectEditor.ClearGatheredReferences", new IMAGE_BRUSH_SVG(Style, "Slate/Starship/Common/Delete", Icon40x40))
99 Вызывает Style->Set("CustomizableObjectEditor.ClearGatheredReferences.Small", new IMAGE_BRUSH_SVG(Style, "Slate/Starship/Common/Delete", Icon20x20))
101 Вызывает Style->Set("CustomizableObjectEditor.Tabs.Preview", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Persona/PersonaPreviewAnimation", Icon20x20))
102 Вызывает Style->Set("CustomizableObjectEditor.Tabs.PreviewSettings", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/AssetIcons/CameraActor_64", Icon20x20))
103 Вызывает Style->Set("CustomizableObjectEditor.Tabs.CustomizableObjectProperties", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Persona/SectionSelection", Icon20x20))
104 Вызывает Style->Set("CustomizableObjectEditor.Tabs.CustomizableInstanceProperties", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Details", Icon20x20))
105 Вызывает Style->Set("CustomizableObjectEditor.Tabs.NodeGraph", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/blueprint", Icon20x20))
106 Вызывает Style->Set("CustomizableObjectEditor.Tabs.NodeProperties", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Blueprints/icon_BlueprintEditor_EventGraph", Icon20x20))
108 Вызывает Style->Set("CustomizableObjectInstanceEditor.SetShowWireframe", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Wireframe_40x", Icon40x40))
109 Вызывает Style->Set("CustomizableObjectInstanceEditor.SetShowWireframe.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Wireframe_40x", Icon20x20))
111 Вызывает Style->Set("CustomizableObjectInstanceEditor.Save", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/SaveCurrent", Icon40x40))
112 Вызывает Style->Set("CustomizableObjectInstanceEditor.Save.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/SaveCurrent", Icon20x20))
113 Вызывает Style->Set("CustomizableObjectInstanceEditor.ShowParentCO", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/eject", Icon40x40))
114 Вызывает Style->Set("CustomizableObjectInstanceEditor.ShowParentCO.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/eject", Icon20x20))
115 Вызывает Style->Set("CustomizableObjectInstanceEditor.EditParentCO", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/EditorModes", Icon40x40))
116 Вызывает Style->Set("CustomizableObjectInstanceEditor.EditParentCO.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/EditorModes", Icon20x20))
117 Вызывает Style->Set("CustomizableObjectInstanceEditor.TextureAnalyzer", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/IssueTracker", Icon40x40))
118 Вызывает Style->Set("CustomizableObjectInstanceEditor.TextureAnalyzer.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/IssueTracker", Icon20x20))
120 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowWireframe", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Wireframe_40x", Icon40x40))
121 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowWireframe.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Wireframe_40x", Icon20x20))
122 Вызывает Style->Set("CustomizableObjectEditorViewport.SetRealtimePreview", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_MatEd_Realtime_40x", Icon40x40))
123 Вызывает Style->Set("CustomizableObjectEditorViewport.SetRealtimePreview.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_MatEd_Realtime_40x", Icon20x20))
124 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowBounds", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Bounds_40x", Icon40x40))
125 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowBounds.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Bounds_40x", Icon20x20))
126 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowNormals", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Normals_40x", Icon40x40))
127 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowNormals.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Normals_40x", Icon20x20))
128 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowTangents", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Tangents_40x", Icon40x40))
129 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowTangents.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Tangents_40x", Icon20x20))
130 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowBinormals", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Binormals_40x", Icon40x40))
131 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowBinormals.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_Binormals_40x", Icon20x20))
132 Вызывает Style->Set("CustomizableObjectEditorViewport.SaveThumbnail", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_SaveThumbnail_40x", Icon40x40))
133 Вызывает Style->Set("CustomizableObjectEditorViewport.SaveThumbnail.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_SaveThumbnail_40x", Icon20x20))
134 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowPivot", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_ShowPivot_40x", Icon40x40))
135 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowPivot.Small", new IMAGE_BRUSH(Style, "Editor/Slate/Icons/icon_StaticMeshEd_ShowPivot_40x", Icon20x20))
137 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowGrid", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Grid", Icon20x20))
138 Вызывает Style->Set("CustomizableObjectEditorViewport.SetShowSky", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Reflections", Icon20x20))
139 Вызывает Style->Set("CustomizableObjectEditorViewport.SetDrawUVs", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/SetDrawUVs", Icon20x20))
140 Вызывает Style->Set("CustomizableObjectEditorViewport.BakeInstance", new IMAGE_PLUGIN_BRUSH(Style, "Icons/BakerIcon", Icon40x40))
142 Вызывает Style->Set("COEditorViewportLODCommands.TranslateMode", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/EditorViewport/translate", Icon20x20))
143 Вызывает Style->Set("COEditorViewportLODCommands.RotateMode", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/EditorViewport/rotate", Icon20x20))
144 Вызывает Style->Set("COEditorViewportLODCommands.ScaleMode", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/EditorViewport/scale", Icon20x20))
145 Вызывает Style->Set("COEditorViewportLODCommands.RotationGridSnap", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/EditorViewport/angle", Icon20x20))
147 Вызывает Style->Set("LayoutEditorCommands.AddBlock", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Layout", Icon40x40))
148 Вызывает Style->Set("LayoutEditorCommands.AddBlock.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/Layout", Icon20x20))
149 Вызывает Style->Set("LayoutEditorCommands.RemoveBlock", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/LayoutRemove", Icon40x40))
150 Вызывает Style->Set("LayoutEditorCommands.RemoveBlock.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/LayoutRemove", Icon20x20))
151 Вызывает Style->Set("LayoutEditorCommands.GenerateBlocks", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Persona/AnimationPreviewMesh", Icon40x40))
152 Вызывает Style->Set("LayoutEditorCommands.GenerateBlocks.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Persona/AnimationPreviewMesh", Icon20x20))
154 Вызывает Style->Set("LayoutBlockSelector.SelectAll", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/LayoutLoad", Icon40x40))
155 Вызывает Style->Set("LayoutBlockSelector.SelectAll.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/LayoutLoad", Icon20x20))
156 Вызывает Style->Set("LayoutBlockSelector.SelectNone", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/LayoutSave", Icon40x40))
157 Вызывает Style->Set("LayoutBlockSelector.SelectNone.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/LayoutSave", Icon20x20))
159 Вызывает Style->Set("Nodes.ArrowUp", new IMAGE_BRUSH(Style, "Editor/Slate/Old/ArrowUp", Icon16x16))
160 Вызывает Style->Set("Nodes.ArrowDown", new IMAGE_BRUSH(Style, "Editor/Slate/Old/ArrowDown", Icon16x16))
162 Вызывает Style->Set("CustomizableObjectDebugger.GenerateMutableGraph", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/blueprint", Icon40x40))
163 Вызывает Style->Set("CustomizableObjectDebugger.GenerateMutableGraph.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/Common/blueprint", Icon20x20))
164 Вызывает Style->Set("CustomizableObjectDebugger.CompileMutableCode", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/Compile", Icon40x40))
165 Вызывает Style->Set("CustomizableObjectDebugger.CompileMutableCode.Small", new IMAGE_BRUSH_SVG(Style, "Editor/Slate/Starship/MainToolbar/Compile", Icon20x20))
167 Объявляет — FTableRowStyle PerformanceReportRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
168 Вызывает PerformanceReportRowStyle.SetEvenRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.AccentBrown"))
169 Вызывает PerformanceReportRowStyle.SetOddRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.AccentGray"))
171 Вызывает Style->Set("CustomizableObjectPerformanceReport.Row", PerformanceReportRowStyle)
173 Объявляет — FTableRowStyle PerformanceReportAllEvenRowStyle = PerformanceReportRowStyle;
174 Вызывает PerformanceReportAllEvenRowStyle.SetOddRowBackgroundBrush(PerformanceReportRowStyle.EvenRowBackgroundBrush)
176 Вызывает Style->Set("CustomizableObjectPerformanceReportAllEven.Row", PerformanceReportAllEvenRowStyle)
178 Объявляет — FTableRowStyle PerformanceReportAllOddRowStyle = PerformanceReportRowStyle;
179 Вызывает PerformanceReportAllOddRowStyle.SetEvenRowBackgroundBrush(PerformanceReportRowStyle.OddRowBackgroundBrush)
181 Вызывает Style->Set("CustomizableObjectPerformanceReportAllOdd.Row", PerformanceReportAllOddRowStyle)
183 Возвращает Style
```

<a id="sym-519799"></a>

## FCustomizableObjectEditorStyle::Initialize

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.h, строка 15 · prototype

```
void FCustomizableObjectEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0520.md#sym-519793)

Комментарий исходника

```
Creates and Registers the plugin SlateStyle
```

<a id="sym-519800"></a>

## FCustomizableObjectEditorStyle::Shutdown

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.h, строка 18 · prototype

```
void FCustomizableObjectEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0520.md#sym-519794)

Комментарий исходника

```
Unregisters the plugin SlateStyle
```

<a id="sym-519801"></a>

## FCustomizableObjectEditorStyle::Get

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FCustomizableObjectEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0520.md#sym-519795)

Комментарий исходника

```
@return The Slate style set for niagara editor widgets
```

<a id="sym-519802"></a>

## FCustomizableObjectEditorStyle::GetStyleSetName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.h, строка 23 · prototype

```
FName FCustomizableObjectEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0520.md#sym-519796)

<a id="sym-519803"></a>

## FCustomizableObjectEditorStyle::RelativePathToPluginPath

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.h, строка 24 · prototype

```
FString FCustomizableObjectEditorStyle::RelativePathToPluginPath(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0520.md#sym-519797)

<a id="sym-519804"></a>

## FCustomizableObjectEditorStyle::Create

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorStyle.h, строка 30 · prototype

```
TSharedRef<class FSlateStyleSet> FCustomizableObjectEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0520.md#sym-519798)

Комментарий исходника

```
Creates the plugin style
```

<a id="sym-519805"></a>

## CompareNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorUtilities.cpp, строка 9 · function

```
bool CompareNames(const TSharedPtr<FString> & sp1,const TSharedPtr<FString> & sp2)
```

AST · строки 9–26

```
11 Если (const FString* s1 = sp1.Get())
13   Если (const FString* s2 = sp2.Get())
15     Возвращает (s1->Compare(*s2, ESearchCase::IgnoreCase) < 0)
17   Иначе
19     Возвращает false
22 Иначе
24   Возвращает true
```

<a id="sym-519806"></a>

## ConditionalPostLoadReference

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorUtilities.cpp, строка 29 · function

```
void ConditionalPostLoadReference(UObject & Object)
```

AST · строки 29–33

```
31 Вызывает Object.ConditionalPreload()
32 Вызывает Object.ConditionalPostLoad()
```

<a id="sym-519807"></a>

## CompareNames

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorUtilities.h, строка 10 · prototype

```
bool CompareNames(const TSharedPtr<FString> & sp1,const TSharedPtr<FString> & sp2)
```

[Разбор связанной реализации](symbols-0520.md#sym-519805)

<a id="sym-519808"></a>

## ConditionalPostLoadReference

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorUtilities.h, строка 12 · prototype

```
void ConditionalPostLoadReference(UObject & Object)
```

[Разбор связанной реализации](symbols-0520.md#sym-519806)

<a id="sym-519809"></a>

## FCustomizableObjectEditorViewportClient::FCustomizableObjectEditorViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 71 · function

```
FCustomizableObjectEditorViewportClient::FCustomizableObjectEditorViewportClient(TWeakPtr<ICustomizableObjectInstanceEditor> InCustomizableObjectEditor,FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene,const TSharedPtr<SEditorViewport> & EditorViewportWidget)
```

AST · строки 71–192

```
72 Инициализирует — : FEditorViewportClient(InModeTools, InPreviewScene, EditorViewportWidget) , CustomizableObjectEditorPtr(InCustomizableObjectEditor) , CustomizableObject(nullptr)
77 Записывает в ConfigOption значение UPersonaOptions::StaticClass()->GetDefaultObject<UPersonaOptions>()
78 Вызывает check (ConfigOption)
80 Записывает в bUsingOrbitCamera значение true
82 Записывает в bDrawUVs значение false
83 Вызывает Widget->SetDefaultVisibility(false)
84 Записывает в bCameraLock значение true
85 Записывает в bDrawSky значение true
87 Записывает в bSetOrbitalOnPerspectiveMode значение bCameraLock
89 Вызывает SetCameraSpeedSettings(FEditorViewportCameraSpeedSettings(1.0f))
91 Записывает в bShowBones значение false
93 Записывает в DrawHelper.bDrawPivot значение false
94 Записывает в DrawHelper.bDrawWorldBox значение false
95 Записывает в DrawHelper.bDrawKillZ значение false
96 Записывает в DrawHelper.bDrawGrid значение false
97 Записывает в DrawHelper.GridColorAxis значение FColor(160, 160, 160)
98 Записывает в DrawHelper.GridColorMajor значение FColor(144, 144, 144)
99 Записывает в DrawHelper.GridColorMinor значение FColor(128, 128, 128)
100 Записывает в DrawHelper.PerspectiveGridSize значение 2048.0f
101 Записывает в DrawHelper.NumCells значение DrawHelper.PerspectiveGridSize / (32)
102 Вызывает UpdateShowGrid(true)
103 Вызывает UpdateShowSky(true)
105 Вызывает SetViewMode(VMI_Lit)
107 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
108 Вызывает EngineShowFlags.SetSnap(0)
109 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
111 Записывает в EngineShowFlags.ScreenSpaceReflections значение 1
112 Записывает в EngineShowFlags.AmbientOcclusion значение 1
113 Записывает в EngineShowFlags.Grid значение ConfigOption->bShowGrid
115 Вызывает OverrideNearClipPlane(1.0f)
118 Записывает в ClipMorphNode значение nullptr
119 Записывает в bClipMorphLocalStartOffset значение true
122 Записывает в ClipMeshStaticMeshComp значение NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transactional)
123 Вызывает PreviewScene->AddComponent(ClipMeshStaticMeshComp, FTransform())
124 Вызывает ClipMeshStaticMeshComp->SetVisibility(false)
127 Записывает в ClipMeshSkeletalMeshComp значение NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transactional)
128 Вызывает PreviewScene->AddComponent(ClipMeshSkeletalMeshComp, FTransform())
129 Вызывает ClipMeshStaticMeshComp->SetVisibility(false)
132 Объявляет — FConfigFile* PluginConfig = GConfig->FindConfigFileWithBaseName("Mutable");
133 Если (PluginConfig)
135   Объявляет — FString ClipMorphMaterialName;
136   Вызывает PluginConfig->GetString(TEXT("EditorDefaults"), TEXT("ClipMorphMaterialName"), ClipMorphMaterialName)
137   Если (!ClipMorphMaterialName.IsEmpty())
139     Записывает в ClipMorphMaterial значение TStrongObjectPtr<UMaterial>(UE::Mutable::Private::LoadObject<UMaterial>(nullptr, *ClipMorphMaterialName))
140     Вызывает ensure(ClipMorphMaterial)
144   Объявляет — FString ClipMeshMaterialName;
145   Вызывает PluginConfig->GetString(TEXT("EditorDefaults"), TEXT("ClipMeshMaterialName"), ClipMeshMaterialName)
146   Если (!ClipMeshMaterialName.IsEmpty())
148     Записывает в ClipMeshMaterial значение TStrongObjectPtr<UMaterial>(UE::Mutable::Private::LoadObject<UMaterial>(nullptr, *ClipMeshMaterialName))
149     Вызывает ensure(ClipMeshMaterial)
153 Если (!ClipMorphMaterial)
155   Записывает в ClipMorphMaterial значение TStrongObjectPtr<UMaterial>(UMaterial::GetDefaultMaterial(MD_Surface))
158 Если (!ClipMeshMaterial)
160   Записывает в ClipMeshMaterial значение TStrongObjectPtr<UMaterial>(UMaterial::GetDefaultMaterial(MD_Surface))
163 Объявляет — constexpr float FOVMin = 5.f;
164 Объявляет — constexpr float FOVMax = 170.f;
165 Записывает в ViewFOV значение FMath::Clamp<float>(53.43f, FOVMin, FOVMax)
167 Вызывает SetRealtime(true)
168 Если (GEditor->PlayWorld)
170   Вызывает AddRealtimeOverride(false, LOCTEXT("RealtimeOverrideMessage_InstanceViewport", "Instance Viewport"))
174 Записывает в SelectedLightComponent значение nullptr
176 Записывает в StateChangeShowGeometryDataFlag значение false
179 Вызывает UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().AddRaw(this, &FCustomizableObjectEditorViewportClient::OnAssetViewerSettingsChanged)
181 Вызывает SetAdvancedShowFlagsForScene(UAssetViewerSettings::Get()->Profiles[GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex].bPostProcessingEnabled)
184 Объявляет — UEditorPerProjectUserSettings* PerProjectSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
185 Объявляет — UAssetViewerSettings* DefaultSettings = UAssetViewerSettings::Get();
186 Записывает в PerProjectSettings->AssetViewerProfileIndex значение DefaultSettings->Profiles.IsValidIndex(PerProjectSettings->AssetViewerProfileIndex) ? PerProjectSettings->AssetViewerProfileIndex : 0
187 Объявляет — int32 ProfileIndex = PerProjectSettings->AssetViewerProfileIndex;
188 Объявляет — FAdvancedPreviewScene* PreviewSceneCasted = static_cast<FAdvancedPreviewScene*>(PreviewScene);
189 Вызывает PreviewSceneCasted->SetProfileIndex(ProfileIndex)
191 Записывает в TransparentPlaneMaterialXY значение TStrongObjectPtr<UMaterial>((UMaterial*)StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/WidgetVertexColorMaterial.WidgetVertexColorMaterial"), NULL, LOAD_None, NULL))
```

<a id="sym-519810"></a>

## FCustomizableObjectEditorViewportClient::~FCustomizableObjectEditorViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 195 · function

```
FCustomizableObjectEditorViewportClient::~FCustomizableObjectEditorViewportClient()
```

AST · строки 195–198

```
197 Вызывает UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().RemoveAll(this)
```

<a id="sym-519811"></a>

## DrawEllipse

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 201 · function

```
void DrawEllipse(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,float Radius1,float Radius2,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 201–212

```
203 Объявляет — const float AngleDelta = 2.0f * PI / NumSides;
204 Объявляет — FVector LastVertex = Base + X * Radius1;
206 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
208   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) * Radius1 + Y * FMath::Sin(AngleDelta * (SideIndex + 1)) * Radius2);
209   Вызывает PDI->DrawLine(LastVertex, Vertex, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
210   Записывает в LastVertex значение Vertex
```

<a id="sym-519812"></a>

## FCustomizableObjectEditorViewportClient::Draw

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 215 · function

```
void FCustomizableObjectEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 215–413

```
217 Вызывает FEditorViewportClient::Draw(View, PDI)
219 Выбор ветви — switch (WidgetType)
221   Ветка EWidgetType::Light
223     Вызывает check(SelectedLightComponent)
225     Если (USpotLightComponent* SpotLightComp = Cast<USpotLightComponent>(SelectedLightComponent))
227       Объявляет — FTransform TransformNoScale = SpotLightComp->GetComponentToWorld();
228       Вызывает TransformNoScale.RemoveScaling()
231       Вызывает DrawWireCapsule(PDI, TransformNoScale.GetTranslation(), -TransformNoScale.GetUnitAxis(EAxis::Z), TransformNoScale.GetUnitAxis(EAxis::Y), TransformNoScale.GetUnitAxis(EAxis::X), FColor(231, 239, 0, 255), SpotLightComp->SourceRadius, 0.5f * SpotLightComp->SourceLength + SpotLightComp->SourceRadius, 25, SDPG_World)
235       Вызывает DrawWireSphereCappedCone(PDI, TransformNoScale, SpotLightComp->AttenuationRadius, SpotLightComp->OuterConeAngle, 32, 8, 10, FColor(200, 255, 255), SDPG_World)
238       Если (SpotLightComp->InnerConeAngle > UE_KINDA_SMALL_NUMBER)
240         Вызывает DrawWireSphereCappedCone(PDI, TransformNoScale, SpotLightComp->AttenuationRadius, SpotLightComp->InnerConeAngle, 32, 8, 10, FColor(150, 200, 255), SDPG_World)
243     Иначе
243       Если (UPointLightComponent* PointLightComp = Cast<UPointLightComponent>(SelectedLightComponent))
245         Объявляет — FTransform LightTM = PointLightComp->GetComponentToWorld();
248         Вызывает DrawWireSphereAutoSides(PDI, FTransform(LightTM.GetTranslation()), FColor(200, 255, 255), PointLightComp->AttenuationRadius, SDPG_World)
251         Вызывает DrawWireCapsule(PDI, LightTM.GetTranslation(), -LightTM.GetUnitAxis(EAxis::Z), LightTM.GetUnitAxis(EAxis::Y), LightTM.GetUnitAxis(EAxis::X), FColor(231, 239, 0, 255), PointLightComp->SourceRadius, 0.5f * PointLightComp->SourceLength + PointLightComp->SourceRadius, 25, SDPG_World)
255     Выходит из ближайшего цикла или switch — break;
257   Ветка EWidgetType::ClipMorph
259     Объявляет — float MaxSphereRadius = 0.f;
261     Перебор — for (const TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Key : SkeletalMeshComponents)
263       Объявляет — const UDebugSkelMeshComponent* Component = Key.Value.Get();
264       Если (Component)
266         Записывает в MaxSphereRadius значение FMath::Max(MaxSphereRadius, Component->Bounds.SphereRadius)
270     Если (MaxSphereRadius <= 0.f)
272       Записывает в MaxSphereRadius значение 1.f
275     Объявляет — float PlaneRadius1 = MaxSphereRadius * 0.1f;
276     Объявляет — float PlaneRadius2 = PlaneRadius1 * 0.5f;
278     Объявляет — FMatrix PlaneMatrix = FMatrix(ClipMorphNormal, ClipMorphYAxis, ClipMorphXAxis, ClipMorphOrigin + ClipMorphOffset);
281     Вызывает DrawDirectionalArrow(PDI, PlaneMatrix, FColor::Red, MorphLength, MorphLength * 0.1f, 0, 0.1f)
282     Вызывает DrawBox(PDI, PlaneMatrix, FVector(0.01f, PlaneRadius1, PlaneRadius1), ClipMorphMaterial->GetRenderProxy(), 0)
285     Вызывает PlaneMatrix.SetOrigin(ClipMorphOrigin + ClipMorphOffset + ClipMorphNormal * MorphLength)
286     Вызывает DrawBox(PDI, PlaneMatrix, FVector(0.01f, PlaneRadius2, PlaneRadius2), ClipMorphMaterial->GetRenderProxy(), 0)
287     Вызывает DrawEllipse(PDI, ClipMorphOrigin + ClipMorphOffset + ClipMorphNormal * MorphLength, ClipMorphXAxis, ClipMorphYAxis, FColor::Red, Radius1, Radius2, 15, 1, 0.f, 0, false)
289     Выходит из ближайшего цикла или switch — break;
292   Ветка EWidgetType::Projector
294     Объявляет — const FColor Color = WidgetColorDelegate.IsBound() ? WidgetColorDelegate.Execute() : FColor::Green;
298     Объявляет — const ECustomizableObjectProjectorType ProjectorType = ProjectorTypeDelegate.IsBound() ? ProjectorTypeDelegate.Execute() : ECustomizableObjectProjectorType::Planar;
302     Объявляет — const FVector WidgetScale = WidgetScaleDelegate.IsBound() ? WidgetScaleDelegate.Execute() : FVector::OneVector;
306     Объявляет — const float CylindricalAngle = WidgetAngleDelegate.IsBound() ? FMath::DegreesToRadians<float>(WidgetAngleDelegate.Execute()) : 0.0f;
310     Объявляет — const FVector CorrectedWidgetScale = FVector(WidgetScale.Z, WidgetScale.X, WidgetScale.Y);
312     Выбор ветви — switch (ProjectorType)
314       Ветка ECustomizableObjectProjectorType::Planar
316         Объявляет — FVector Min = FVector(0.f, -0.5f, -0.5f);
317         Объявляет — FVector Max = FVector(1.0f, 0.5f, 0.5f);
318         Объявляет — FBox Box = FBox(Min * CorrectedWidgetScale, Max * CorrectedWidgetScale);
319         Объявляет — FMatrix Mat = GetWidgetCoordSystem();
320         Вызывает Mat.SetOrigin(GetWidgetLocation())
321         Вызывает DrawWireBox(PDI, Mat, Box, Color, 1, 0.f)
322         Выходит из ближайшего цикла или switch — break;
324       Ветка ECustomizableObjectProjectorType::Cylindrical
327         Объявляет — FMatrix Mat = GetWidgetCoordSystem();
328         Объявляет — FVector Location = GetWidgetLocation();
329         Вызывает Mat.SetOrigin(Location)
330         Объявляет — FVector TransformedX = Mat.TransformVector(FVector(1, 0, 0));
331         Объявляет — FVector TransformedY = Mat.TransformVector(FVector(0, 1, 0));
332         Объявляет — FVector TransformedZ = Mat.TransformVector(FVector(0, 0, 1));
334         Объявляет — FVector Min = FVector(0.f, -0.5f, -0.5f);
335         Объявляет — FVector Max = FVector(1.0f, 0.5f, 0.5f);
336         Объявляет — FBox Box = FBox(Min * CorrectedWidgetScale, Max * CorrectedWidgetScale);
337         Объявляет — FVector BoxExtent = Box.GetExtent();
338         Объявляет — float CylinderHalfHeight = BoxExtent.X;
340         Объявляет — float CylinderRadius = FMath::Abs(BoxExtent.Y);
342         Вызывает DrawWireCylinder(PDI, Location + TransformedX * CylinderHalfHeight, TransformedY, TransformedZ, TransformedX, Color, CylinderRadius, CylinderHalfHeight, 16, SDPG_World, 0.1f, 0, false)
345         Объявляет — FVector Location0 = Location - TransformedX * CylinderHalfHeight * 0.8f + TransformedX * CylinderHalfHeight;
346         Объявляет — FVector Location1 = Location + TransformedX * CylinderHalfHeight * 0.8f + TransformedX * CylinderHalfHeight;
347         Объявляет — FMatrix Mat0 = Mat;
348         Объявляет — FMatrix Mat1 = Mat;
349         Вызывает Mat0.SetOrigin(Location0)
350         Вызывает Mat1.SetOrigin(Location1)
351         Вызывает DrawCylinderArc(PDI, Mat0, FVector(0.0f, 0.0f, 0.0f), FVector(0, 1, 0), FVector(0, 0, 1), FVector(1, 0, 0), CylinderRadius, CylinderHalfHeight * 0.1f, 16, TransparentPlaneMaterialXY->GetRenderProxy(), SDPG_World, FColor(255, 85, 0, 192), CylindricalAngle)
352         Вызывает DrawCylinderArc(PDI, Mat1, FVector(0.0f, 0.0f, 0.0f), FVector(0, 1, 0), FVector(0, 0, 1), FVector(1, 0, 0), CylinderRadius, CylinderHalfHeight * 0.1f, 16, TransparentPlaneMaterialXY->GetRenderProxy(), SDPG_World, FColor(255, 85, 0, 192), CylindricalAngle)
353         Выходит из ближайшего цикла или switch — break;
355       Ветка ECustomizableObjectProjectorType::Wrapping
357         Объявляет — FVector Min = FVector(0.f, -0.5f, -0.5f);
358         Объявляет — FVector Max = FVector(1.0f, 0.5f, 0.5f);
359         Объявляет — FBox Box = FBox(Min * CorrectedWidgetScale, Max * CorrectedWidgetScale);
360         Объявляет — FMatrix Mat = GetWidgetCoordSystem();
361         Вызывает Mat.SetOrigin(GetWidgetLocation())
362         Вызывает DrawWireBox(PDI, Mat, Box, Color, 1, 0.f)
363         Выходит из ближайшего цикла или switch — break;
365       Ветка default
367         Вызывает check(false)
368         Выходит из ближайшего цикла или switch — break;
371     Выходит из ближайшего цикла или switch — break;
374   Ветка EWidgetType::ClipMesh
375   Ветка EWidgetType::Hidden
376     Выходит из ближайшего цикла или switch — break;
378   Ветка default
379     Вызывает unimplemented()
383 Если (bShowBones)
385   Перебор — for (const TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Key : SkeletalMeshComponents)
387     Объявляет — const UDebugSkelMeshComponent* Component = Key.Value.Get();
388     Если (Component)
390       Вызывает DrawMeshBones(Component, PDI)
395 Если (bShowDebugClothing)
397   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ChaosClothEditor.DebugDrawPhysMeshWired"));
398   Вызывает check(CVar)
399   Объявляет — const bool bPreviousValue = CVar->GetBool();
400   Вызывает CVar->Set(true)
402   Перебор — for (const TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Key : SkeletalMeshComponents)
404     Объявляет — UDebugSkelMeshComponent* Component = Key.Value.Get();
405     Если (Component)
407       Вызывает Component->DebugDrawClothing(PDI)
411   Вызывает CVar->Set(bPreviousValue)
```

<a id="sym-519813"></a>

## FCustomizableObjectEditorViewportClient::Draw

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 416 · function

```
void FCustomizableObjectEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 416–465

```
419 Перебор — for (const TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Key : SkeletalMeshComponents)
421   Объявляет — UDebugSkelMeshComponent* Component = Key.Value.Get();
423   Если (Component && Component->GetSkinnedAsset() && Component->GetSkinnedAsset()->GetLODNum() == 0)
425     Вызывает Component->SetSkeletalMesh(nullptr)
430 Если (!bIsCameraSetup)
432   Если (!Actor.IsValid())
434     Завершает вызов без значения
437   Объявляет — FVector Center;
438   Объявляет — FVector Extents;
439   Вызывает Actor.Get()->GetActorBounds(false, Center, Extents, true)
441   Записывает в bIsCameraSetup значение Extents.X * Extents.Y * Extents.Z > 0.0
443   Объявляет — static FRotator CustomOrbitRotation(-33.75, -135, 0);
444   Объявляет — FVector CustomOrbitZoom(0, Extents.GetMax() * 2.5 / (75.0 * PI / 360.0), 0);
446   Вызывает SetCameraSetup(Center, CustomOrbitRotation, CustomOrbitZoom, Center, FVector::Zero(), {} /** Not used since orbital is enable just after. */)
447   Вызывает EnableCameraLock(true)
451 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
453 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags ));
455 Если (bDrawUVs)
457   Объявляет — constexpr int32 YPos = 24;
458   Вызывает DrawUVs(InViewport, Canvas, YPos)
461 Если (StateChangeShowGeometryDataFlag)
463   Вызывает ShowInstanceGeometryInformation(Canvas)
```

<a id="sym-519814"></a>

## __anon46353c800111::ClampUVRange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 470 · function

```
FVector2D __anon46353c800111::ClampUVRange(Real U,Real V)
```

AST · строки 470–473

```
472 Возвращает FVector2D( FMath::Wrap(U, Real(0), Real(1)), FMath::Wrap(V, Real(0), Real(1)) )
```

<a id="sym-519815"></a>

## FCustomizableObjectEditorViewportClient::DrawUVs

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 476 · function

```
void FCustomizableObjectEditorViewportClient::DrawUVs(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos)
```

AST · строки 476–588

```
478 Объявляет — const FName ComponentName = UVDrawComponentName;
479 Объявляет — const uint32 LODLevel = UVDrawLODIndex;
480 Объявляет — const int32 SectionIndex = UVDrawSectionIndex;
481 Объявляет — const int32 UVChannel = UVDrawUVIndex;
484 Вызывает InCanvas->DrawShadowedString( 6, InTextYPos, *FText::Format( NSLOCTEXT("CustomizableObjectEditor", "UVOverlay_F", "Showing UV channel {0} for LOD {1}"), FText::AsNumber(UVChannel), FText::AsNumber(LODLevel) ).ToString(), GEngine->GetSmallFont(), FLinearColor::White )
491 Обновляет InTextYPos операцией += с 18
494 Объявляет — const uint32 BorderWidth = 5;
495 Объявляет — const uint32 MinY = InTextYPos + BorderWidth;
496 Объявляет — const uint32 MinX = BorderWidth;
497 Объявляет — const FVector2D UVBoxOrigin(MinX, MinY);
498 Объявляет — const FVector2D BoxOrigin( MinX - 1, MinY - 1 );
499 Объявляет — const FVector2D ViewportSize = FVector2D(InViewport->GetSizeXY())/InCanvas->GetDPIScale();
500 Объявляет — const uint32 UVBoxScale = FMath::Min(ViewportSize.X - MinX, ViewportSize.Y - MinY) - BorderWidth;
501 Объявляет — const uint32 BoxSize = UVBoxScale + 2;
502 Объявляет — const FVector2D Box[ 4 ] = { BoxOrigin, // topleft BoxOrigin + FVector2D( BoxSize, 0 ), // topright BoxOrigin + FVector2D( BoxSize, BoxSize ), // bottomright BoxOrigin + FVector2D( 0, BoxSize ), // bottomleft };
510 Объявляет — FLinearColor BorderColor = FLinearColor::White;
511 Объявляет — FBatchedElements* BatchedElements = InCanvas->GetBatchedElements(FCanvas::ET_Line);
512 Объявляет — FHitProxyId HitProxyId = InCanvas->GetHitProxyId();
515 Вызывает BatchedElements->AddReserveLines( 4 )
518 Вызывает BatchedElements->AddLine( FVector( Box[ 0 ], 0.0f ), FVector( Box[ 1 ], 0.0f ), BorderColor, HitProxyId )
519 Вызывает BatchedElements->AddLine( FVector( Box[ 1 ], 0.0f ), FVector( Box[ 2 ], 0.0f ), BorderColor, HitProxyId )
520 Вызывает BatchedElements->AddLine( FVector( Box[ 2 ], 0.0f ), FVector( Box[ 3 ], 0.0f ), BorderColor, HitProxyId )
521 Вызывает BatchedElements->AddLine( FVector( Box[ 3 ], 0.0f ), FVector( Box[ 0 ], 0.0f ), BorderColor, HitProxyId )
523 Если (SkeletalMeshComponents.Num())
525   Объявляет — TWeakObjectPtr<UDebugSkelMeshComponent>* ComponentPtr = SkeletalMeshComponents.Find(ComponentName);
526   Если (ComponentPtr && ComponentPtr->IsValid())
528     Объявляет — TWeakObjectPtr<USkeletalMeshComponent> SkeletalMeshComponent = *ComponentPtr;
530     Если (!SkeletalMeshComponent.IsValid() || !SkeletalMeshComponent->GetSkinnedAsset())
532       Завершает вызов без значения
535     Объявляет — const FSkeletalMeshRenderData* MeshRes = SkeletalMeshComponent->GetSkinnedAsset()->GetResourceForRendering();
536     Если (!MeshRes->LODRenderData.IsValidIndex(LODLevel))
538       Завершает вызов без значения
541     Если (UVChannel >= 0 && UVChannel < static_cast<int32>(MeshRes->LODRenderData[LODLevel].GetNumTexCoords()))
544       Объявляет — const FSkeletalMeshLODRenderData& lodModel = MeshRes->LODRenderData[LODLevel];
546       Если (!lodModel.RenderSections.IsValidIndex(SectionIndex))
548         Завершает вызов без значения
551       Объявляет — const FStaticMeshVertexBuffer& Vertices = lodModel.StaticVertexBuffers.StaticMeshVertexBuffer;
553       Объявляет — TArray<uint32> Indices;
554       Вызывает lodModel.MultiSizeIndexContainer.GetIndexBuffer(Indices)
556       Объявляет — uint32 NumTriangles = lodModel.RenderSections[SectionIndex].NumTriangles;
557       Объявляет — int IndexIndex = lodModel.RenderSections[SectionIndex].BaseIndex;
559       Вызывает BatchedElements->AddReserveLines(NumTriangles * 3)
561       Цикл — for (uint32 FaceIndex = 0 ; FaceIndex < NumTriangles ; ++FaceIndex, IndexIndex += 3)
565         Объявляет — FVector2D UV1(Vertices.GetVertexUV(Indices[IndexIndex + 0], UVChannel));
566         Объявляет — FVector2D UV2(Vertices.GetVertexUV(Indices[IndexIndex + 1], UVChannel));
567         Объявляет — FVector2D UV3(Vertices.GetVertexUV(Indices[IndexIndex + 2], UVChannel));
573         Операция — using Vector2DRealType = TDecay<decltype(DeclVal<FVector2D>().X)>::Type;
575         Объявляет — constexpr Vector2DRealType Zero = static_cast<Vector2DRealType>(0);
577         Записывает в UV1 значение ClampUVRange(UV1.X, UV1.Y) * UVBoxScale + UVBoxOrigin
578         Записывает в UV2 значение ClampUVRange(UV2.X, UV2.Y) * UVBoxScale + UVBoxOrigin
579         Записывает в UV3 значение ClampUVRange(UV3.X, UV3.Y) * UVBoxScale + UVBoxOrigin
581         Вызывает BatchedElements->AddLine( FVector(UV1, Zero), FVector(UV2, Zero), BorderColor, HitProxyId )
582         Вызывает BatchedElements->AddLine( FVector(UV2, Zero), FVector(UV3, Zero), BorderColor, HitProxyId )
583         Вызывает BatchedElements->AddLine( FVector(UV3, Zero), FVector(UV1, Zero), BorderColor, HitProxyId )
```

<a id="sym-519816"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 591 · function

```
void FCustomizableObjectEditorViewportClient::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & NodeMeshClipMorph)
```

AST · строки 591–617

```
593 Вызывает SetWidgetType(EWidgetType::ClipMorph)
595 Записывает в ClipMorphNode значение &NodeMeshClipMorph
597 Записывает в bClipMorphLocalStartOffset значение NodeMeshClipMorph.bLocalStartOffset
598 Записывает в MorphLength значение NodeMeshClipMorph.B
599 Записывает в Radius1 значение NodeMeshClipMorph.Radius
600 Записывает в Radius2 значение NodeMeshClipMorph.Radius2
601 Записывает в RotationAngle значение NodeMeshClipMorph.RotationAngle
602 Записывает в ClipMorphOrigin значение NodeMeshClipMorph.Origin
603 Записывает в ClipMorphLocalOffset значение NodeMeshClipMorph.StartOffset
605 Вызывает NodeMeshClipMorph.FindLocalAxes(ClipMorphXAxis, ClipMorphYAxis, ClipMorphNormal)
607 Если (bClipMorphLocalStartOffset)
609   Записывает в ClipMorphOffset значение ClipMorphLocalOffset.X * ClipMorphXAxis + ClipMorphLocalOffset.Y * ClipMorphYAxis + ClipMorphLocalOffset.Z * ClipMorphNormal
613 Иначе
615   Записывает в ClipMorphOffset значение ClipMorphLocalOffset
```

<a id="sym-519817"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 620 · function

```
void FCustomizableObjectEditorViewportClient::HideGizmoClipMorph()
```

AST · строки 620–626

```
622 Если (WidgetType == EWidgetType::ClipMorph)
624   Вызывает SetWidgetType(EWidgetType::Hidden)
```

<a id="sym-519818"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 629 · function

```
void FCustomizableObjectEditorViewportClient::ShowGizmoClipMesh(UCustomizableObjectNode & InClipMeshNode,FTransform * InClipMeshTransform,UObject & InClipMesh,int32 LODIndex,int32 SectionIndex,int32 MaterialSlotIndex)
```

AST с фрагментами · строки 629–716

```
631 Вызывает HideGizmoClipMesh()
633 Вызывает SetWidgetType(EWidgetType::ClipMesh)
635 Записывает в ClipMesh значение TStrongObjectPtr<UObject>(&InClipMesh)
636 Записывает в ClipMeshNode значение TStrongObjectPtr<UObject>(&InClipMeshNode)
637 Записывает в ClipMeshTransform значение InClipMeshTransform
639 Вызывает check(!TransformExternallyChangedDelegateHandle.IsValid())
640 Если (UCustomizableObjectNodeModifierClipWithMesh* NodeModifierClipWithMesh = Cast<UCustomizableObjectNodeModifierClipWithMesh>(ClipMeshNode.Get()))
642   Записывает в TransformExternallyChangedDelegateHandle значение NodeModifierClipWithMesh->TransformChangedDelegate.AddSP(this, &FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform)
644 Иначе
644   Если (UCustomizableObjectNodeModifierTransformInMesh* NodeModifierTransformInMesh = Cast<UCustomizableObjectNodeModifierTransformInMesh>(ClipMeshNode.Get()))
646     Записывает в TransformExternallyChangedDelegateHandle значение NodeModifierTransformInMesh->TransformChangedDelegate.AddSP(this, &FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform)
648   Иначе
648     Если (UCONodeClipMeshWithMesh* NodeClipMeshWithMesh = Cast<UCONodeClipMeshWithMesh>(ClipMeshNode.Get()))
650       Записывает в TransformExternallyChangedDelegateHandle значение NodeClipMeshWithMesh->TransformChangedDelegate.AddSP(this, &FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform)
652     Иначе
652       Если (UCONodeClipSkeletalMeshWithSkeletalMesh* NodeClipSkeletalMeshWithSkeletalMesh = Cast<UCONodeClipSkeletalMeshWithSkeletalMesh>(ClipMeshNode.Get()))
654         Записывает в TransformExternallyChangedDelegateHandle значение NodeClipSkeletalMeshWithSkeletalMesh->TransformChangedDelegate.AddSP(this, &FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform)
656       Иначе
656         Если (UCONodeTransformInMesh* NodeTransformInMesh = Cast<UCONodeTransformInMesh>(ClipMeshNode.Get()))
658           Записывает в TransformExternallyChangedDelegateHandle значение NodeTransformInMesh->TransformChangedDelegate.AddSP(this, &FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform)
660         Иначе
662           Вызывает unimplemented()
665 Объявляет — UMaterial* TargetMaterial = ClipMeshMaterial.Get();
667 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(&InClipMesh))
669   Вызывает ClipMeshStaticMeshComp->SetStaticMesh(StaticMesh)
670   Вызывает ClipMeshStaticMeshComp->SetVisibility(true)
671   Вызывает ClipMeshStaticMeshComp->SetWorldTransform(*ClipMeshTransform)
672   Вызывает ClipMeshStaticMeshComp->EmptyOverrideMaterials()
674   Если (MaterialSlotIndex >= 0)
676     Вызывает ClipMeshStaticMeshComp->SetMaterial(MaterialSlotIndex, TargetMaterial)
678   Иначе
680     Объявляет — const int32 StaticMaterialCount = StaticMesh->GetStaticMaterials().Num();
681     Цикл — for (int32 SlotIndex = 0; SlotIndex < StaticMaterialCount; SlotIndex++)
683       Вызывает ClipMeshStaticMeshComp->SetMaterial(SlotIndex, TargetMaterial)
687   Вызывает ClipMeshStaticMeshComp->SetSectionPreview(SectionIndex)
689 Иначе
689   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(&InClipMesh))
691     Вызывает ClipMeshSkeletalMeshComp->SetSkeletalMesh(SkeletalMesh)
692     Вызывает ClipMeshSkeletalMeshComp->SetVisibility(true)
693     Вызывает ClipMeshSkeletalMeshComp->SetWorldTransform(*ClipMeshTransform)
694     Вызывает ClipMeshSkeletalMeshComp->SetForcedLOD(LODIndex)
695     Вызывает ClipMeshSkeletalMeshComp->EmptyOverrideMaterials()
697     Если (MaterialSlotIndex >= 0)
699       Вызывает ClipMeshSkeletalMeshComp->SetMaterial(MaterialSlotIndex, TargetMaterial)
701     Иначе
703       Объявляет — const int32 StaticMaterialCount = SkeletalMesh->GetNumMaterials();
704       Цикл — for (int32 SlotIndex = 0; SlotIndex < StaticMaterialCount; SlotIndex++)
706         Вызывает ClipMeshSkeletalMeshComp->SetMaterial(SlotIndex, TargetMaterial)
710     Вызывает ClipMeshSkeletalMeshComp->SetSectionPreview(SectionIndex)
712   Иначе
714     Вызывает unimplemented()
```

<a id="sym-519819"></a>

## FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 719 · function

```
void FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform(const FTransform & InTransform)
```

AST · строки 719–729

```
721 Если (ClipMesh->IsA(UStaticMesh::StaticClass()))
723   Вызывает ClipMeshStaticMeshComp->SetWorldTransform(InTransform)
725 Иначе
725   Если (ClipMesh->IsA(USkeletalMesh::StaticClass()))
727     Вызывает ClipMeshSkeletalMeshComp->SetWorldTransform(InTransform)
```

<a id="sym-519820"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 732 · function

```
void FCustomizableObjectEditorViewportClient::HideGizmoClipMesh()
```

AST · строки 732–772

```
734 Если (WidgetType == EWidgetType::ClipMesh)
736   Вызывает ClipMeshStaticMeshComp->SetVisibility(false)
737   Вызывает ClipMeshSkeletalMeshComp->SetVisibility(false)
740   Если (ensure(TransformExternallyChangedDelegateHandle.IsValid()))
742     Если (UCustomizableObjectNodeModifierClipWithMesh* NodeModifierClipWithMesh = Cast<UCustomizableObjectNodeModifierClipWithMesh>(ClipMeshNode.Get()))
744       Вызывает NodeModifierClipWithMesh->TransformChangedDelegate.Remove(TransformExternallyChangedDelegateHandle)
746     Иначе
746       Если (UCustomizableObjectNodeModifierTransformInMesh* NodeModifierTransformInMesh = Cast<UCustomizableObjectNodeModifierTransformInMesh>(ClipMeshNode.Get()))
748         Вызывает NodeModifierTransformInMesh->TransformChangedDelegate.Remove(TransformExternallyChangedDelegateHandle)
750       Иначе
750         Если (UCONodeClipMeshWithMesh* NodeClipMeshWithMesh = Cast<UCONodeClipMeshWithMesh>(ClipMeshNode.Get()))
752           Вызывает NodeClipMeshWithMesh->TransformChangedDelegate.Remove(TransformExternallyChangedDelegateHandle)
754         Иначе
754           Если (UCONodeClipSkeletalMeshWithSkeletalMesh* NodeClipSkeletalMeshWithSkeletalMesh = Cast<UCONodeClipSkeletalMeshWithSkeletalMesh>(ClipMeshNode.Get()))
756             Вызывает NodeClipSkeletalMeshWithSkeletalMesh->TransformChangedDelegate.Remove(TransformExternallyChangedDelegateHandle)
758           Иначе
758             Если (UCONodeTransformInMesh* NodeTransformInMesh = Cast<UCONodeTransformInMesh>(ClipMeshNode.Get()))
760               Вызывает NodeTransformInMesh->TransformChangedDelegate.Remove(TransformExternallyChangedDelegateHandle)
762             Иначе
764               Вызывает unimplemented()
767     Вызывает TransformExternallyChangedDelegateHandle.Reset()
770   Вызывает SetWidgetType(EWidgetType::Hidden)
```

<a id="sym-519821"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 775 · function

```
void FCustomizableObjectEditorViewportClient::ShowGizmoProjector(const FWidgetLocationDelegate & InWidgetLocationDelegate,const FOnWidgetLocationChangedDelegate & InOnWidgetLocationChangedDelegate,const FWidgetDirectionDelegate & InWidgetDirectionDelegate,const FOnWidgetDirectionChangedDelegate & InOnWidgetDirectionChangedDelegate,const FWidgetUpDelegate & InWidgetUpDelegate,const FOnWidgetUpChangedDelegate & InOnWidgetUpChangedDelegate,const FWidgetScaleDelegate & InWidgetScaleDelegate,const FOnWidgetScaleChangedDelegate & InOnWidgetScaleChangedDelegate,const FWidgetAngleDelegate & InWidgetAngleDelegate,const FProjectorTypeDelegate & InProjectorTypeDelegate,const FWidgetColorDelegate & InWidgetColorDelegate,const FWidgetTrackingStartedDelegate & InWidgetTrackingStartedDelegate)
```

AST · строки 775–800

```
786 Вызывает SetWidgetType(EWidgetType::Projector)
788 Записывает в WidgetLocationDelegate значение InWidgetLocationDelegate
789 Записывает в OnWidgetLocationChangedDelegate значение InOnWidgetLocationChangedDelegate
790 Записывает в WidgetDirectionDelegate значение InWidgetDirectionDelegate
791 Записывает в OnWidgetDirectionChangedDelegate значение InOnWidgetDirectionChangedDelegate
792 Записывает в WidgetUpDelegate значение InWidgetUpDelegate
793 Записывает в OnWidgetUpChangedDelegate значение InOnWidgetUpChangedDelegate
794 Записывает в WidgetScaleDelegate значение InWidgetScaleDelegate
795 Записывает в OnWidgetScaleChangedDelegate значение InOnWidgetScaleChangedDelegate
796 Записывает в WidgetAngleDelegate значение InWidgetAngleDelegate
797 Записывает в ProjectorTypeDelegate значение InProjectorTypeDelegate
798 Записывает в WidgetColorDelegate значение InWidgetColorDelegate
799 Записывает в WidgetTrackingStartedDelegate значение InWidgetTrackingStartedDelegate
```

<a id="sym-519822"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 803 · function

```
void FCustomizableObjectEditorViewportClient::HideGizmoProjector()
```

AST · строки 803–809

```
805 Если (WidgetType == EWidgetType::Projector)
807   Вызывает SetWidgetType(EWidgetType::Hidden)
```

<a id="sym-519823"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 812 · function

```
void FCustomizableObjectEditorViewportClient::ShowGizmoLight(ULightComponent & Light)
```

AST · строки 812–817

```
814 Записывает в SelectedLightComponent значение &Light
816 Вызывает SetWidgetType(EWidgetType::Light)
```

<a id="sym-519824"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 820 · function

```
void FCustomizableObjectEditorViewportClient::HideGizmoLight()
```

AST · строки 820–826

```
822 Если (WidgetType == EWidgetType::Light)
824   Вызывает SetWidgetType(EWidgetType::Hidden)
```

<a id="sym-519825"></a>

## FCustomizableObjectEditorViewportClient::CreatePreviewActor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 829 · function

```
void FCustomizableObjectEditorViewportClient::CreatePreviewActor(const TWeakObjectPtr<UCustomizableObjectInstance> & InInstance)
```

AST · строки 829–845

```
831 Если (Actor)
833   Вызывает Actor->Destroy()
834   Вызывает SkeletalMeshComponents.Reset()
837 Вызывает Actor.Reset(GetWorld()->SpawnActor<ASkeletalMeshActor>())
839 Записывает в bUpdated значение false
841 Вызывает InInstance->PreSetSkeletalMeshNativeDelegate.AddSP(SharedThis(this), &FCustomizableObjectEditorViewportClient::OnPreSetSkeletalMesh)
842 Вызывает InInstance->UpdatedNativeDelegate.AddSP(SharedThis(this), &FCustomizableObjectEditorViewportClient::OnInstanceUpdate)
844 Вызывает Invalidate()
```

<a id="sym-519826"></a>

## FCustomizableObjectEditorViewportClient::GetPreviewMeshComponents

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 848 · function

```
TMap<FName,TWeakObjectPtr<UDebugSkelMeshComponent>> & FCustomizableObjectEditorViewportClient::GetPreviewMeshComponents()
```

Границы Ctags · строки 848–851

```
850 Возвращает SkeletalMeshComponents
```

<a id="sym-519827"></a>

## FCustomizableObjectEditorViewportClient::SetPreviewAnimationAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 854 · function

```
void FCustomizableObjectEditorViewportClient::SetPreviewAnimationAsset(UAnimationAsset * AnimAsset)
```

AST · строки 854–883

```
856 Перебор — for (TPair<FName,TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
858   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = Entry.Value.Get();
859   Если (!SkeletalMeshComponent)
861     Переходит к следующей итерации — continue;
864   Если (AnimAsset)
867     Если (SkeletalMeshComponent->PreviewInstance && AnimAsset == SkeletalMeshComponent->PreviewInstance->GetCurrentAsset() && SkeletalMeshComponent->IsPreviewOn())
871       Завершает вызов без значения
875     Если (AnimAsset->GetSkeleton() == nullptr)
877       Завершает вызов без значения
881   Вызывает SkeletalMeshComponent->EnablePreview(true, AnimAsset)
```

<a id="sym-519828"></a>

## FCustomizableObjectEditorViewportClient::OnPreSetSkeletalMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 886 · function

```
void FCustomizableObjectEditorViewportClient::OnPreSetSkeletalMesh(const FPreSetSkeletalMeshParams & Params)
```

AST · строки 886–957

```
888 Объявляет — TObjectPtr<UCustomizableObjectInstance> Instance = Params.Instance;
889 Если (!Instance)
891   Завершает вызов без значения
894 Объявляет — const UCustomizableObject* CO = Instance->GetCustomizableObject();
895 Если (!CO)
897   Завершает вызов без значения
901 Объявляет — TArray<FName> ToRemove;
902 Вызывает ToRemove.Reserve(SkeletalMeshComponents.Num())
903 Перебор — for (const TPair<FName,TWeakObjectPtr<UDebugSkelMeshComponent>>& Item : SkeletalMeshComponents)
906   Объявляет — bool bInstanceHasComponent = Instance->GetComponentMeshSkeletalMesh(Item.Key) != nullptr;
908   Если (!bInstanceHasComponent)
910     Если (UDebugSkelMeshComponent* Comp = Item.Value.Get())
912       Вызывает Comp->DestroyComponent()
914     Вызывает ToRemove.Add(Item.Key)
918 Перебор — for (const FName Name: ToRemove)
920   Вызывает SkeletalMeshComponents.Remove(Name)
924 Цикл — for (UE::Mutable::Private::FComponentId ComponentId = 0; ComponentId < CO->GetComponentCount(); ++ComponentId)
926   Объявляет — FName Name = CO->GetPrivate()->GetComponentName(ComponentId);
927   Если (Instance->GetComponentMeshSkeletalMesh(Name))
929     Если (!SkeletalMeshComponents.Contains(Name))
932       Объявляет — UDebugSkelMeshComponent* DebugComponent = NewObject<UDebugSkelMeshComponent>(Actor.Get(), Name, RF_Transient);
933       Записывает в DebugComponent->bCastInsetShadow значение true
934       Записывает в DebugComponent->bCanHighlightSelectedSections значение false
935       Записывает в DebugComponent->bComponentUseFixedSkelBounds значение true
936       Записывает в DebugComponent->bSyncAttachParentLOD значение false
937       Вызывает DebugComponent->MarkRenderStateDirty()
938       Вызывает DebugComponent->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
939       Вызывает DebugComponent->RegisterComponent()
941       Вызывает SkeletalMeshComponents.Add(Name, DebugComponent)
943       Объявляет — UCustomizableSkeletalComponent* CustomizableComponent = NewObject<UCustomizableSkeletalComponent>(DebugComponent);
944       Вызывает CustomizableComponent->SetSkipSetReferenceSkeletalMesh(true)
945       Вызывает CustomizableComponent->SetCustomizableObjectInstance(Instance)
946       Вызывает CustomizableComponent->SetComponentName(Name)
947       Вызывает CustomizableComponent->AttachToComponent(DebugComponent, FAttachmentTransformRules::KeepRelativeTransform)
948       Вызывает CustomizableComponent->RegisterComponent()
950       Записывает в DebugComponent->bDisableClothSimulation значение bDisableClothSimulation
951       Записывает в DebugComponent->bDrawNormals значение bDrawNormals
952       Записывает в DebugComponent->bDrawTangents значение bDrawTangents
953       Записывает в DebugComponent->bDrawBinormals значение bDrawBinormals
```

<a id="sym-519829"></a>

## FCustomizableObjectEditorViewportClient::OnInstanceUpdate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 960 · function

```
void FCustomizableObjectEditorViewportClient::OnInstanceUpdate(UCustomizableObjectInstance * Instance)
```

AST · строки 960–979

```
962 Если (!bUpdated)
964   Записывает в bUpdated значение true
966   Вызывает SetAnimation(CustomizableObjectEditorPtr.Pin()->GetCustomSettings()->Animation)
969 Вызывает Invalidate()
971 Если (Actor)
973   Если (Instance->GetPrivate()->SkeletalMeshStatus != ESkeletalMeshStatus::Success)
975     Вызывает Actor->GetRootComponent()->SetVisibility(false, true)
977   Вызывает Actor->GetRootComponent()->UpdateBounds()
```

<a id="sym-519830"></a>

## FCustomizableObjectEditorViewportClient::SetDrawUVOverlay

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 982 · function

```
void FCustomizableObjectEditorViewportClient::SetDrawUVOverlay()
```

AST · строки 982–986

```
984 Записывает в bDrawUVs значение !bDrawUVs
985 Вызывает Invalidate()
```

<a id="sym-519831"></a>

## FCustomizableObjectEditorViewportClient::SetDrawUV

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 989 · function

```
void FCustomizableObjectEditorViewportClient::SetDrawUV(const FName ComponentName,const int32 LODIndex,const int32 SectionIndex,const int32 UVIndex)
```

AST · строки 989–997

```
991 Записывает в UVDrawComponentName значение ComponentName
992 Записывает в UVDrawLODIndex значение LODIndex
993 Записывает в UVDrawSectionIndex значение SectionIndex
994 Записывает в UVDrawUVIndex значение UVIndex
996 Вызывает Invalidate()
```

<a id="sym-519832"></a>

## FCustomizableObjectEditorViewportClient::IsSetDrawUVOverlayChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1000 · function

```
bool FCustomizableObjectEditorViewportClient::IsSetDrawUVOverlayChecked() const
```

AST · строки 1000–1003

```
1002 Возвращает bDrawUVs
```

<a id="sym-519833"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowGrid

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1005 · function

```
void FCustomizableObjectEditorViewportClient::UpdateShowGrid(bool bKeepOldValue)
```

AST · строки 1005–1041

```
1007 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
1008 Объявляет — int32 ProfileIndex = GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex;
1010 Объявляет — bool bNewShowGridValue = true;
1012 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1014   Объявляет — bool bOldShowGridValue = Settings->Profiles[ProfileIndex].bShowFloor;
1016   Если (bKeepOldValue)
1019     Записывает в bNewShowGridValue значение bOldShowGridValue
1021   Иначе
1024     Записывает в bNewShowGridValue значение !bOldShowGridValue
1027   Записывает в Settings->Profiles[ProfileIndex].bShowFloor значение bNewShowGridValue
1030 Записывает в DrawHelper.bDrawGrid значение bNewShowGridValue
1032 Объявляет — FAdvancedPreviewScene* AdvancedScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
1033 Если (AdvancedScene != nullptr)
1035   Вызывает AdvancedScene->SetFloorVisibility(DrawHelper.bDrawGrid,true)
1038 Записывает в EngineShowFlags.Grid значение DrawHelper.bDrawGrid
1040 Вызывает Invalidate()
```

<a id="sym-519834"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowGridFromButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1043 · function

```
void FCustomizableObjectEditorViewportClient::UpdateShowGridFromButton()
```

Передаёт управление UpdateShowGrid с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1046

```
1045 Вызывает UpdateShowGrid(false)
```

<a id="sym-519835"></a>

## FCustomizableObjectEditorViewportClient::IsShowGridChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1048 · function

```
bool FCustomizableObjectEditorViewportClient::IsShowGridChecked() const
```

AST · строки 1048–1051

```
1050 Возвращает DrawHelper.bDrawGrid
```

<a id="sym-519836"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowSky

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1053 · function

```
void FCustomizableObjectEditorViewportClient::UpdateShowSky(bool bKeepOldValue)
```

AST · строки 1053–1078

```
1055 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
1056 Объявляет — int32 ProfileIndex = GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex;
1058 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1060   Объявляет — bool bOldDrawSky = Settings->Profiles[ProfileIndex].bShowEnvironment;
1062   Если (bKeepOldValue)
1064     Записывает в bDrawSky значение bOldDrawSky
1066   Иначе
1068     Записывает в bDrawSky значение !bOldDrawSky
1071   Записывает в Settings->Profiles[ProfileIndex].bShowEnvironment значение bDrawSky
1074 Объявляет — FAdvancedPreviewScene* PreviewSceneCasted = static_cast<FAdvancedPreviewScene*>(PreviewScene);
1075 Вызывает PreviewSceneCasted->SetEnvironmentVisibility(bDrawSky, true)
1077 Вызывает Invalidate()
```

<a id="sym-519837"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowSkyFromButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1080 · function

```
void FCustomizableObjectEditorViewportClient::UpdateShowSkyFromButton()
```

Передаёт управление UpdateShowSky с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1083

```
1082 Вызывает UpdateShowSky(false)
```

<a id="sym-519838"></a>

## FCustomizableObjectEditorViewportClient::IsShowSkyChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1085 · function

```
bool FCustomizableObjectEditorViewportClient::IsShowSkyChecked() const
```

AST · строки 1085–1088

```
1087 Возвращает bDrawSky
```

<a id="sym-519839"></a>

## FCustomizableObjectEditorViewportClient::SetShowBounds

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1090 · function

```
void FCustomizableObjectEditorViewportClient::SetShowBounds()
```

AST · строки 1090–1094

```
1092 Записывает в EngineShowFlags.Bounds значение 1 - EngineShowFlags.Bounds
1093 Вызывает Invalidate()
```

<a id="sym-519840"></a>

## FCustomizableObjectEditorViewportClient::InputKey

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1097 · function

```
bool FCustomizableObjectEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 1097–1143

```
1099 Объявляет — const bool bMouseButtonDown = EventArgs.Viewport->KeyState(EKeys::LeftMouseButton) || EventArgs.Viewport->KeyState(EKeys::MiddleMouseButton) || EventArgs.Viewport->KeyState(EKeys::RightMouseButton);
1101 Если (EventArgs.Event == IE_Pressed && !bMouseButtonDown)
1103   Если (EventArgs.Key == EKeys::F)
1105     Если (Actor.IsValid())
1107       Объявляет — FVector Center;
1108       Объявляет — FVector Extents;
1109       Вызывает Actor.Get()->GetActorBounds(false, Center, Extents, true)
1111       Вызывает FocusViewportOnBox(FBox(Center - Extents, Center + Extents), true)
1112       Возвращает true
1116   Иначе
1116     Если (WidgetType != EWidgetType::Hidden)
1118       Если (EventArgs.Key == EKeys::W)
1120         Вызывает SetWidgetMode(UE::Widget::WM_Translate)
1121         Возвращает true
1123       Иначе
1123         Если (EventArgs.Key == EKeys::E)
1125           Вызывает SetWidgetMode(UE::Widget::WM_Rotate)
1126           Возвращает true
1128         Иначе
1128           Если (EventArgs.Key == EKeys::R)
1130             Вызывает SetWidgetMode(UE::Widget::WM_Scale)
1131             Возвращает true
1134     Иначе
1134       Если (EventArgs.Key == EKeys::Q)
1136         Вызывает SetWidgetType(EWidgetType::Hidden)
1137         Возвращает true
1142 Возвращает FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-519841"></a>

## FCustomizableObjectEditorViewportClient::InputWidgetDelta

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1146 · function

```
bool FCustomizableObjectEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST с фрагментами · строки 1146–1319

```
1148 Если (CurrentAxis == EAxisList::None)
1150   Возвращает false
1153 Объявляет — const UE::Widget::EWidgetMode WidgetMode = GetWidgetMode();
1155 Выбор ветви — switch (WidgetType)
1157   Ветка EWidgetType::Projector
1159     Если (WidgetLocationDelegate.IsBound() && OnWidgetLocationChangedDelegate.IsBound())
1161       Если (Drag != FVector::ZeroVector)
1163         Вызывает OnWidgetLocationChangedDelegate.Execute(WidgetLocationDelegate.Execute() + Drag)
1167     Если (WidgetDirectionDelegate.IsBound() && OnWidgetDirectionChangedDelegate.IsBound())
1169       Объявляет — const FVector WidgetDirection = WidgetDirectionDelegate.Execute();
1170       Объявляет — const FVector NewWidgetDirection = Rot.RotateVector(WidgetDirection);
1172       Если (WidgetDirection != NewWidgetDirection)
1174         Вызывает OnWidgetDirectionChangedDelegate.Execute(NewWidgetDirection)
1178     Если (WidgetUpDelegate.IsBound() && OnWidgetUpChangedDelegate.IsBound())
1180       Объявляет — const FVector WidgetUp = WidgetUpDelegate.Execute();
1181       Объявляет — const FVector NewWidgetUp = Rot.RotateVector(WidgetUp);
1183       Если (WidgetUp != NewWidgetUp)
1185         Вызывает OnWidgetUpChangedDelegate.Execute(NewWidgetUp)
1189     Если (WidgetScaleDelegate.IsBound() && OnWidgetScaleChangedDelegate.IsBound())
1191       Объявляет — const FVector CorrectedScale(Scale.Y, Scale.Z, Scale.X);
1192       Если (CorrectedScale != FVector::ZeroVector)
1194         Вызывает OnWidgetScaleChangedDelegate.Execute(WidgetScaleDelegate.Execute() + CorrectedScale)
1198     Возвращает true
1201   Ветка EWidgetType::ClipMorph
1203     Если (WidgetMode == UE::Widget::WM_Translate)
1205       Если (CurrentAxis == EAxisList::Screen)
1207         Записывает в CurrentAxis значение EAxisList::XYZ
1210       Если (CurrentAxis & EAxisList::Z)
1212         Объявляет — const float dragZ = bClipMorphLocalStartOffset ? FVector::DotProduct(Drag, ClipMorphNormal) : Drag.Z;
1213         Обновляет ClipMorphLocalOffset.Z операцией += с dragZ
1214         Обновляет ClipMorphOffset операцией += с (bClipMorphLocalStartOffset) ? dragZ * ClipMorphNormal : FVector(0,0,dragZ)
1217       Если (CurrentAxis & EAxisList::X)
1219         Объявляет — const float dragX = bClipMorphLocalStartOffset ? FVector::DotProduct(Drag, ClipMorphXAxis) : Drag.X;
1220         Обновляет ClipMorphLocalOffset.X операцией += с dragX
1221         Обновляет ClipMorphOffset операцией += с (bClipMorphLocalStartOffset) ? dragX * ClipMorphXAxis : FVector(dragX, 0, 0)
1224       Если (CurrentAxis & EAxisList::Y)
1226         Объявляет — const float dragY = bClipMorphLocalStartOffset ? FVector::DotProduct(Drag, ClipMorphYAxis) : Drag.Y;
1227         Обновляет ClipMorphLocalOffset.Y операцией += с dragY
1228         Обновляет ClipMorphOffset операцией += с (bClipMorphLocalStartOffset) ? dragY * ClipMorphYAxis : FVector(0, dragY, 0)
1231       Записывает в ClipMorphNode->StartOffset значение ClipMorphLocalOffset
1233     Иначе
1233       Если (WidgetMode == UE::Widget::WM_Rotate)
1235         Объявляет — bool bClipMorphViewPortRotation = false;
1237         Если (CurrentAxis == EAxisList::X)
1239           Записывает в bClipMorphViewPortRotation значение true
1240           Объявляет — float Angle = ClipMorphNode->bInvertNormal ? Rot.GetComponentForAxis(EAxis::X) : -Rot.GetComponentForAxis(EAxis::X);
1241           Записывает в ClipMorphNormal значение ClipMorphNormal.RotateAngleAxis(Angle, ClipMorphXAxis)
1243         Иначе
1243           Если (CurrentAxis == EAxisList::Y)
1245             Записывает в bClipMorphViewPortRotation значение true
1246             Объявляет — float Angle = Rot.GetComponentForAxis(EAxis::Y);
1247             Записывает в ClipMorphNormal значение ClipMorphNormal.RotateAngleAxis(Angle, ClipMorphYAxis)
1250         Если (bClipMorphViewPortRotation)
1252           Вызывает ClipMorphNormal.Normalize()
1253           Записывает в ClipMorphNode->Normal значение ClipMorphNormal
1254           Вызывает ClipMorphNode->FindLocalAxes(ClipMorphXAxis, ClipMorphYAxis, ClipMorphNormal)
1256           Если (bClipMorphLocalStartOffset)
1258             Записывает в ClipMorphLocalOffset.Z значение FVector::DotProduct(ClipMorphOffset, ClipMorphNormal)
1259             Записывает в ClipMorphLocalOffset.Y значение FVector::DotProduct(ClipMorphOffset, ClipMorphYAxis)
1260             Записывает в ClipMorphLocalOffset.X значение FVector::DotProduct(ClipMorphOffset, ClipMorphXAxis)
1263           Записывает в ClipMorphNode->StartOffset значение ClipMorphLocalOffset
1267     Возвращает true
1269   Ветка EWidgetType::ClipMesh
1271     Если (WidgetMode == UE::Widget::WM_Translate)
1273       Вызывает ClipMeshTransform->AddToTranslation(Drag)
1275     Иначе
1275       Если (WidgetMode == UE::Widget::WM_Rotate)
1277         Вызывает ClipMeshTransform->ConcatenateRotation(Rot.Quaternion())
1279     Если (WidgetMode == UE::Widget::WM_Scale)
1281       Вызывает ClipMeshTransform->SetScale3D(ClipMeshTransform->GetScale3D() + Scale)
1284     Вызывает ClipMeshStaticMeshComp->Modify()
1285     Вызывает ClipMeshSkeletalMeshComp->Modify()
1286     Вызывает ClipMeshStaticMeshComp->SetWorldTransform(*ClipMeshTransform)
1287     Вызывает ClipMeshSkeletalMeshComp->SetWorldTransform(*ClipMeshTransform)
1289     Возвращает true
1292   Ветка EWidgetType::Light
1294     Если (WidgetMode == UE::Widget::WM_Translate)
1296       Вызывает SelectedLightComponent->AddWorldOffset(Drag)
1297       Вызывает SelectedLightComponent->MarkForNeededEndOfFrameRecreate()
1299     Иначе
1299       Если (WidgetMode == UE::Widget::WM_Rotate)
1301         Вызывает SelectedLightComponent->AddWorldRotation(Rot.Quaternion())
1302         Вызывает SelectedLightComponent->MarkForNeededEndOfFrameRecreate()
1305     Возвращает true
1308   Ветка EWidgetType::Hidden
1310     Возвращает false
1313   Ветка default
1315     Вызывает unimplemented()
1316     Возвращает false
```

<a id="sym-519842"></a>

## FCustomizableObjectEditorViewportClient::TrackingStarted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1322 · function

```
void FCustomizableObjectEditorViewportClient::TrackingStarted(const FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 1322–1330

```
1324 Если (!bIsDraggingWidget || !InInputState.IsLeftMouseButtonPressed() || (Widget->GetCurrentAxis() & EAxisList::All) == 0)
1326   Завершает вызов без значения
1329 Операция — (void)HandleBeginTransform()
```

<a id="sym-519843"></a>

## FCustomizableObjectEditorViewportClient::TrackingStopped

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1333 · function

```
void FCustomizableObjectEditorViewportClient::TrackingStopped()
```

AST · строки 1333–1336

```
1335 Операция — (void)HandleEndTransform()
```

<a id="sym-519844"></a>

## FCustomizableObjectEditorViewportClient::BeginTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1338 · function

```
bool FCustomizableObjectEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

Возвращает результат HandleBeginTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1338–1341

```
1340 Возвращает HandleBeginTransform()
```

<a id="sym-519845"></a>

## FCustomizableObjectEditorViewportClient::EndTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1343 · function

```
bool FCustomizableObjectEditorViewportClient::EndTransform(const FGizmoState & InState)
```

Возвращает результат HandleEndTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1343–1346

```
1345 Возвращает HandleEndTransform()
```

<a id="sym-519846"></a>

## FCustomizableObjectEditorViewportClient::HandleBeginTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1348 · function

```
bool FCustomizableObjectEditorViewportClient::HandleBeginTransform()
```

AST · строки 1348–1403

```
1350 Выбор ветви — switch (WidgetType)
1352   Ветка EWidgetType::Projector
1353   Ветка EWidgetType::ClipMorph
1354   Ветка EWidgetType::ClipMesh
1355   Ветка EWidgetType::Light
1357     Записывает в bManipulating значение true
1359     Объявляет — const UE::Widget::EWidgetMode WidgetMode = GetWidgetMode();
1361     Если (WidgetMode == UE::Widget::WM_Translate)
1363       Вызывает GEditor->BeginTransaction(LOCTEXT("CustomizableObjectEditor_Translate", "Translate"))
1365     Иначе
1365       Если (WidgetMode == UE::Widget::WM_Rotate)
1367         Вызывает GEditor->BeginTransaction(LOCTEXT("CustomizableObjectEditor_Rotate", "Rotate"))
1369       Иначе
1369         Если (WidgetMode == UE::Widget::WM_Scale)
1371           Вызывает GEditor->BeginTransaction(LOCTEXT("CustomizableObjectEditor_Scale", "Scale"))
1374     Выходит из ближайшего цикла или switch — break;
1377   Ветка EWidgetType::Hidden
1378     Выходит из ближайшего цикла или switch — break;
1379   Ветка default
1380     Вызывает unimplemented()
1383 Выбор ветви — switch (WidgetType)
1385   Ветка EWidgetType::Projector
1386     Вызывает WidgetTrackingStartedDelegate.ExecuteIfBound()
1387     Выходит из ближайшего цикла или switch — break;
1388   Ветка EWidgetType::ClipMorph
1389     Вызывает ClipMorphNode->Modify()
1390     Выходит из ближайшего цикла или switch — break;
1391   Ветка EWidgetType::ClipMesh
1392     Вызывает ClipMeshNode->Modify()
1393     Выходит из ближайшего цикла или switch — break;
1394   Ветка EWidgetType::Light
1395     Вызывает SelectedLightComponent->Modify()
1396     Выходит из ближайшего цикла или switch — break;
1397   Ветка EWidgetType::Hidden
1398     Возвращает true
1399   Ветка default
1400     Вызывает unimplemented()
1402 Возвращает false
```

<a id="sym-519847"></a>

## FCustomizableObjectEditorViewportClient::HandleEndTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1405 · function

```
bool FCustomizableObjectEditorViewportClient::HandleEndTransform()
```

AST · строки 1405–1428

```
1407 Выбор ветви — switch (WidgetType)
1409   Ветка EWidgetType::Projector
1410   Ветка EWidgetType::ClipMorph
1411   Ветка EWidgetType::ClipMesh
1412   Ветка EWidgetType::Light
1413     Если (bManipulating)
1415       Записывает в bManipulating значение false
1416       Вызывает GEditor->EndTransaction()
1417       Возвращает true
1420     Выходит из ближайшего цикла или switch — break;
1422   Ветка EWidgetType::Hidden
1423     Возвращает true
1424   Ветка default
1425     Вызывает unimplemented()
1427 Возвращает false
```

<a id="sym-519848"></a>

## FCustomizableObjectEditorViewportClient::GetWidgetLocation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1431 · function

```
FVector FCustomizableObjectEditorViewportClient::GetWidgetLocation() const
```

AST с фрагментами · строки 1431–1454

```
1433 Выбор ветви — switch (WidgetType)
1435   Ветка EWidgetType::Projector
1436     Возвращает WidgetLocationDelegate.IsBound() ?WidgetLocationDelegate.Execute() : FVector::ZeroVector
1438   Ветка EWidgetType::ClipMorph
1439     Возвращает ClipMorphOrigin + ClipMorphOffset
1441   Ветка EWidgetType::ClipMesh
1442     Возвращает ClipMeshTransform->GetTranslation()
1444   Ветка EWidgetType::Light
1445     Возвращает SelectedLightComponent->GetComponentLocation()
1447   Ветка EWidgetType::Hidden
1448     Возвращает FVector::ZeroVector
1450   Ветка default
1451     Вызывает unimplemented()
1452     Возвращает FVector::ZeroVector
```

<a id="sym-519849"></a>

## FCustomizableObjectEditorViewportClient::GetWidgetCoordSystem

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1457 · function

```
FMatrix FCustomizableObjectEditorViewportClient::GetWidgetCoordSystem() const
```

AST с фрагментами · строки 1457–1509

```
1459 Выбор ветви — switch (WidgetType)
1461   Ветка EWidgetType::Projector
1463     Объявляет — const FVector WidgetDirection = WidgetDirectionDelegate.IsBound() ? WidgetDirectionDelegate.Execute() : FVector::ForwardVector;
1467     Объявляет — const FVector WidgetUp = WidgetUpDelegate.IsBound() ? WidgetUpDelegate.Execute() : FVector::UpVector;
1471     Объявляет — const FVector YVector = FVector::CrossProduct(WidgetDirection, WidgetUp);
1472     Возвращает FMatrix(WidgetDirection, YVector, WidgetUp, FVector::ZeroVector)
1474   Ветка EWidgetType::ClipMorph
1476     Если (bClipMorphLocalStartOffset)
1478       Возвращает FMatrix(-ClipMorphXAxis, -ClipMorphYAxis, -ClipMorphNormal, FVector::ZeroVector)
1480     Иначе
1482       Возвращает FMatrix(FVector(1, 0, 0), FVector(0,1,0), FVector(0,0,1), FVector::ZeroVector)
1486   Ветка EWidgetType::ClipMesh
1488     Возвращает ClipMeshTransform->ToMatrixNoScale().RemoveTranslation()
1491   Ветка EWidgetType::Light
1493     Объявляет — FMatrix Rotation = SelectedLightComponent->GetComponentTransform().ToMatrixNoScale();
1494     Вызывает Rotation.SetOrigin(FVector::ZeroVector)
1495     Возвращает Rotation
1498   Ветка EWidgetType::Hidden
1500     Возвращает FMatrix::Identity
1503   Ветка default
1505     Вызывает unimplemented()
1506     Возвращает FMatrix::Identity
```

<a id="sym-519850"></a>

## FCustomizableObjectEditorViewportClient::GetWidgetCoordSystemSpace

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1512 · function

```
ECoordSystem FCustomizableObjectEditorViewportClient::GetWidgetCoordSystemSpace() const
```

Возвращает результат ModeTools->GetCoordSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1512–1515

```
1514 Возвращает ModeTools->GetCoordSystem()
```

<a id="sym-519851"></a>

## FCustomizableObjectEditorViewportClient::SetWidgetCoordSystemSpace

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1518 · function

```
void FCustomizableObjectEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

AST · строки 1518–1522

```
1520 Вызывает ModeTools->SetCoordSystem(NewCoordSystem)
1521 Вызывает Invalidate()
```

<a id="sym-519852"></a>

## FCustomizableObjectEditorViewportClient::SetViewportType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1524 · function

```
void FCustomizableObjectEditorViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

AST · строки 1524–1547

```
1527 Если (ViewportType == ELevelViewportType::LVT_Perspective)
1529   Записывает в bSetOrbitalOnPerspectiveMode значение bCameraLock
1533 Если (InViewportType == ELevelViewportType::LVT_Perspective || ViewportType == ELevelViewportType::LVT_Perspective)
1535   Если (InViewportType == ELevelViewportType::LVT_Perspective)
1537     Вызывает SetCameraMode(bSetOrbitalOnPerspectiveMode)
1539   Иначе
1541     Вызывает SetCameraMode(false)
1546 Вызывает FEditorViewportClient::SetViewportType(InViewportType)
```

<a id="sym-519853"></a>

## FCustomizableObjectEditorViewportClient::CanSetWidgetMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1551 · function

```
bool FCustomizableObjectEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1551–1554

```
1553 Возвращает true
```

<a id="sym-519854"></a>

## FCustomizableObjectEditorViewportClient::SetAnimation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1557 · function

```
void FCustomizableObjectEditorViewportClient::SetAnimation(UAnimationAsset * Animation)
```

AST · строки 1557–1569

```
1559 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
1561   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = Entry.Value.Get();
1562   Если (!PreviewMeshComponent)
1564     Переходит к следующей итерации — continue;
1567   Вызывает PreviewMeshComponent->EnablePreview(true, Animation)
```

<a id="sym-519855"></a>

## FCustomizableObjectEditorViewportClient::AddLightToScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1572 · function

```
void FCustomizableObjectEditorViewportClient::AddLightToScene(ULightComponent * AddedLight)
```

AST · строки 1572–1581

```
1574 Если (!AddedLight)
1576   Завершает вызов без значения
1579 Вызывает LightComponents.Add(AddedLight)
1580 Вызывает PreviewScene->AddComponent(AddedLight, AddedLight->GetComponentTransform())
```

<a id="sym-519856"></a>

## FCustomizableObjectEditorViewportClient::RemoveLightFromScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1584 · function

```
void FCustomizableObjectEditorViewportClient::RemoveLightFromScene(ULightComponent * RemovedLight)
```

AST · строки 1584–1593

```
1586 Если (!RemovedLight)
1588   Завершает вызов без значения
1591 Вызывает LightComponents.Remove(RemovedLight)
1592 Вызывает PreviewScene->RemoveComponent(RemovedLight)
```

<a id="sym-519857"></a>

## FCustomizableObjectEditorViewportClient::RemoveAllLightsFromScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1596 · function

```
void FCustomizableObjectEditorViewportClient::RemoveAllLightsFromScene()
```

AST · строки 1596–1604

```
1598 Перебор — for (ULightComponent* Light : LightComponents)
1600   Вызывает PreviewScene->RemoveComponent(Light)
1603 Вызывает LightComponents.Empty()
```

<a id="sym-519858"></a>

## SMutableSelectFolderDlg::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1612 · function

```
SMutableSelectFolderDlg::SLATE_BEGIN_ARGS(SMutableSelectFolderDlg)
```

AST · строки 1612–1614

```
1613 Пустое тело функции.
```

<a id="sym-519859"></a>

## SMutableSelectFolderDlg::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1616 · prototype

```
SMutableSelectFolderDlg::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-519860"></a>

## SMutableSelectFolderDlg::ShowModal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1623 · prototype

```
EAppReturnType::Type SMutableSelectFolderDlg::ShowModal()
```

[Разбор связанной реализации](symbols-0520.md#sym-519932)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-519861"></a>

## SMutableSelectFolderDlg::GetCustomBakingConfiguration

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1626 · prototype

```
FBakingConfiguration SMutableSelectFolderDlg::GetCustomBakingConfiguration() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519933)

Комментарий исходника

```
Get the object that contins all the user provided settings. It gets filled when the user interacts with the UI so it is always up to date.
```

<a id="sym-519862"></a>

## SMutableSelectFolderDlg::OnPathChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1629 · prototype

```
void SMutableSelectFolderDlg::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0520.md#sym-519918)

<a id="sym-519863"></a>

## SMutableSelectFolderDlg::OnButtonClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1630 · prototype

```
FReply SMutableSelectFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0520.md#sym-519919)

<a id="sym-519864"></a>

## SMutableSelectFolderDlg::OnNameChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1632 · prototype

```
void SMutableSelectFolderDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519920)

<a id="sym-519865"></a>

## SMutableSelectFolderDlg::OnExportAllResourcesValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1634 · prototype

```
void SMutableSelectFolderDlg::OnExportAllResourcesValueChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519921)

<a id="sym-519866"></a>

## SMutableSelectFolderDlg::OnGenerateConstantMaterialInstancesValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1635 · prototype

```
void SMutableSelectFolderDlg::OnGenerateConstantMaterialInstancesValueChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519922)

<a id="sym-519867"></a>

## SMutableSelectFolderDlg::OnRemoveRestrictedCharactersValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1636 · prototype

```
void SMutableSelectFolderDlg::OnRemoveRestrictedCharactersValueChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519923)

<a id="sym-519868"></a>

## SMutableSelectFolderDlg::OnSkeletalMeshPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1638 · prototype

```
void SMutableSelectFolderDlg::OnSkeletalMeshPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519924)

<a id="sym-519869"></a>

## SMutableSelectFolderDlg::OnSkeletonPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1639 · prototype

```
void SMutableSelectFolderDlg::OnSkeletonPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519925)

<a id="sym-519870"></a>

## SMutableSelectFolderDlg::OnPhysicsAssetPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1640 · prototype

```
void SMutableSelectFolderDlg::OnPhysicsAssetPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519926)

<a id="sym-519871"></a>

## SMutableSelectFolderDlg::OnTexturePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1641 · prototype

```
void SMutableSelectFolderDlg::OnTexturePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519927)

<a id="sym-519872"></a>

## SMutableSelectFolderDlg::OnMaterialPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1642 · prototype

```
void SMutableSelectFolderDlg::OnMaterialPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519928)

<a id="sym-519873"></a>

## SMutableSelectFolderDlg::OnMaterialInstancePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1643 · prototype

```
void SMutableSelectFolderDlg::OnMaterialInstancePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519929)

<a id="sym-519874"></a>

## SMutableSelectFolderDlg::OnMaterialDynamicInstancePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1644 · prototype

```
void SMutableSelectFolderDlg::OnMaterialDynamicInstancePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519930)

<a id="sym-519875"></a>

## SMutableSelectFolderDlg::OnMaterialConstantInstancePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1645 · prototype

```
void SMutableSelectFolderDlg::OnMaterialConstantInstancePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0520.md#sym-519931)

<a id="sym-519876"></a>

## FCustomizableObjectEditorViewportClient::BakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1657 · function

```
void FCustomizableObjectEditorViewportClient::BakeInstance()
```

AST · строки 1657–1687

```
1662 Объявляет — UCustomizableObjectInstance* Instance = CustomizableObjectEditorPtr.Pin()->GetPreviewInstance();
1663 Если (!Instance)
1665   Вызывает UE_LOGF(LogMutable, Error, "No Mutable Customizable Object instance was found in the current editor.")
1666   Завершает вызов без значения
1670 Объявляет — TObjectPtr<UCustomizableObject> InstanceToBakeCO = Instance->GetCustomizableObject();
1671 Если (!InstanceToBakeCO)
1673   Вызывает UE_LOGF(LogMutable, Error, "The Customizable Object instance provided for the baking does not have a Customizable Object set.")
1674   Завершает вызов без значения
1678 Записывает в BakeTempInstance значение TStrongObjectPtr<UCustomizableObjectInstance>(Instance->Clone())
1681 Если (ensure(BakeTempInstance))
1683   Объявляет — FCompileNativeDelegate OnCompilationCallbackNative;
1684   Вызывает OnCompilationCallbackNative.BindRaw(this, &FCustomizableObjectEditorViewportClient::OnCOForBakingCompilationEnd)
1685   Вызывает ScheduleCOCompilationForBaking(*BakeTempInstance, OnCompilationCallbackNative )
```

<a id="sym-519877"></a>

## FCustomizableObjectEditorViewportClient::OnCOForBakingCompilationEnd

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1690 · function

```
void FCustomizableObjectEditorViewportClient::OnCOForBakingCompilationEnd(const FCompileCallbackParams & InCompileCallbackParams)
```

AST · строки 1690–1705

```
1692 Если (InCompileCallbackParams.bRequestFailed || InCompileCallbackParams.bErrors)
1694   Вызывает UE_LOGF(LogMutable, Warning , "The Customizable Object failed the compilation. Skipping instance baking")
1695   Завершает вызов без значения
1698 Если (ensure(BakeTempInstance))
1701   Объявляет — FInstanceUpdateNativeDelegate UpdateDelegate;
1702   Вызывает UpdateDelegate.AddRaw(this, &FCustomizableObjectEditorViewportClient::OnInstanceForBakingUpdate)
1703   Вызывает ScheduleInstanceUpdateForBaking(*BakeTempInstance, UpdateDelegate)
```

<a id="sym-519878"></a>

## FCustomizableObjectEditorViewportClient::OnInstanceForBakingUpdate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1708 · function

```
void FCustomizableObjectEditorViewportClient::OnInstanceForBakingUpdate(const FUpdateContext & Result)
```

AST с фрагментами · строки 1708–1741

```
1711 Если (!UCustomizableObjectSystem::IsUpdateResultValid(Result.UpdateResult))
1713   Вызывает UE_LOGF(LogMutable, Warning , "Instance finished update with an error state : %ls. Skipping instance baking", *UEnum::GetValueAsString(Result.UpdateResult))
1714   Записывает в BakeTempInstance значение nullptr
1715   Завершает вызов без значения
1719 Если (ensure(BakeTempInstance))
1721   Объявляет — const UCustomizableObject* CO = BakeTempInstance->GetCustomizableObject();
1722   Фрагмент с неоднозначным синтаксисом — check(CO) const
1723   Объявляет — FText DefaultFileName = FText::Format(LOCTEXT("DefaultFileNameForBakeInstance", "{0}"), CO ? FText::AsCultureInvariant(CO->GetName()) : FText::GetEmpty());
1725   Объявляет — TSharedRef<SMutableSelectFolderDlg> FolderDlg = SNew(SMutableSelectFolderDlg) .DefaultAssetPath(FText()) .DefaultFileName(DefaultFileName);
1730   Если (FolderDlg->ShowModal() != EAppReturnType::Cancel)
1732     Вызывает BakeCustomizableObjectInstance( *BakeTempInstance, FolderDlg->GetCustomBakingConfiguration(), false)
1738   Записывает в BakeTempInstance значение nullptr
```

<a id="sym-519879"></a>

## FCustomizableObjectEditorViewportClient::StateChangeShowGeometryData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1744 · function

```
void FCustomizableObjectEditorViewportClient::StateChangeShowGeometryData()
```

AST · строки 1744–1748

```
1746 Записывает в StateChangeShowGeometryDataFlag значение !StateChangeShowGeometryDataFlag
1747 Вызывает Invalidate()
```

<a id="sym-519880"></a>

## FCustomizableObjectEditorViewportClient::ShowInstanceGeometryInformation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1751 · function

```
void FCustomizableObjectEditorViewportClient::ShowInstanceGeometryInformation(FCanvas * InCanvas)
```

AST · строки 1751–1794

```
1753 Объявляет — float YOffset = 50.0f;
1754 Объявляет — int32 ComponentIndex = 0;
1757 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
1759   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = Entry.Value.Get();
1761   Если (SkeletalMeshComponent && SkeletalMeshComponent->GetSkinnedAsset())
1763     Объявляет — const FSkeletalMeshRenderData* MeshRes = SkeletalMeshComponent->GetSkinnedAsset()->GetResourceForRendering();
1764     Объявляет — int32 NumLODLevel = MeshRes->LODRenderData.Num();
1766     Цикл — for (int32 i = 0; i < NumLODLevel; ++i)
1768       Объявляет — int32 NumTriangles = 0;
1769       Объявляет — int32 NumVertices = 0;
1770       Объявляет — const FSkeletalMeshLODRenderData& lodModel = MeshRes->LODRenderData[i];
1771       Цикл — for (int32 j = 0; j < lodModel.RenderSections.Num(); ++j)
1773         Обновляет NumTriangles операцией += с lodModel.RenderSections[j].NumTriangles
1774         Обновляет NumVertices операцией += с lodModel.RenderSections[j].NumVertices
1778       Вызывает InCanvas->DrawShadowedString( 6.0f, YOffset, *FText::Format(NSLOCTEXT("CustomizableObjectEditor", "ComponentGeometryReport", "Component {3} LOD {0} has {1} vertices and {2} triangles"), FText::AsNumber(i), FText::AsNumber(NumVertices), FText::AsNumber(NumTriangles), FText::AsNumber(ComponentIndex)).ToString(), GEngine->GetSmallFont(), FLinearColor::White )
1787       Обновляет YOffset операцией += с 20.0f
1791   Обновляет YOffset операцией += с 40.0f
1792   Операция — ComponentIndex++
```

<a id="sym-519881"></a>

## FCustomizableObjectEditorViewportClient::SetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1797 · function

```
void FCustomizableObjectEditorViewportClient::SetCustomizableObject(UCustomizableObject * CustomizableObjectParameter)
```

Выполняет присваивание CustomizableObject из CustomizableObjectParameter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1797–1800

```
1799 Записывает в CustomizableObject значение CustomizableObjectParameter
```

<a id="sym-519882"></a>

## FCustomizableObjectEditorViewportClient::DrawShadowedString

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1803 · function

```
void FCustomizableObjectEditorViewportClient::DrawShadowedString(FCanvas * Canvas,float StartX,float StartY,const FLinearColor & Color,float TextScale,FString String)
```

AST · строки 1803–1821

```
1805 Объявляет — UFont* StatFont = nullptr;
1807 Если (TextScale > 2.0f)
1809   Записывает в StatFont значение GEngine->GetLargeFont()
1811 Иначе
1811   Если (TextScale > 1.0f)
1813     Записывает в StatFont значение GEngine->GetMediumFont()
1815   Иначе
1817     Записывает в StatFont значение GEngine->GetSmallFont()
1820 Вызывает Canvas->DrawShadowedString(StartX, StartY, *String, StatFont, Color)
```

<a id="sym-519883"></a>

## FCustomizableObjectEditorViewportClient::SetAdvancedShowFlagsForScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1824 · function

```
void FCustomizableObjectEditorViewportClient::SetAdvancedShowFlagsForScene(const bool bAdvancedShowFlags)
```

AST · строки 1824–1834

```
1826 Если (bAdvancedShowFlags)
1828   Вызывает EngineShowFlags.EnableAdvancedFeatures()
1830 Иначе
1832   Вызывает EngineShowFlags.DisableAdvancedFeatures()
```

<a id="sym-519884"></a>

## FCustomizableObjectEditorViewportClient::OnAssetViewerSettingsChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1837 · function

```
void FCustomizableObjectEditorViewportClient::OnAssetViewerSettingsChanged(const FName & InPropertyName)
```

AST · строки 1837–1877

```
1839 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
1840 Объявляет — int32 ProfileIndex = GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex;
1842 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bPostProcessingEnabled) || InPropertyName == NAME_None)
1844   Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1846     Вызывает SetAdvancedShowFlagsForScene(Settings->Profiles[ProfileIndex].bPostProcessingEnabled)
1850 Иначе
1850   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bShowEnvironment))
1852     Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1854       Записывает в bDrawSky значение Settings->Profiles[ProfileIndex].bShowEnvironment
1856     Иначе
1858       Записывает в bDrawSky значение !bDrawSky
1862   Иначе
1862     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bShowFloor))
1864       Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1866         Записывает в DrawHelper.bDrawGrid значение Settings->Profiles[ProfileIndex].bShowFloor
1868       Иначе
1870         Записывает в DrawHelper.bDrawGrid значение !DrawHelper.bDrawGrid
1873       Записывает в EngineShowFlags.Grid значение DrawHelper.bDrawGrid
1875       Вызывает Invalidate()
```

<a id="sym-519885"></a>

## FCustomizableObjectEditorViewportClient::DrawCylinderArc

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1880 · function

```
void FCustomizableObjectEditorViewportClient::DrawCylinderArc(FPrimitiveDrawInterface * PDI,const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,float Radius,float HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,FColor Color,float MaxAngle)
```

AST · строки 1880–1952

```
1882 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
1883 Объявляет — TArray<uint32> MeshIndices;
1885 Объявляет — const float AngleDelta = MaxAngle / (Sides - 1);
1886 Объявляет — const float Offset = 0.5f * MaxAngle;
1888 Объявляет — FVector2f TC = FVector2f(0.0f, 0.0f);
1889 Объявляет — float TCStep = 1.0f / (Sides - 1);
1891 Объявляет — FVector TopOffset = HalfHeight * ZAxis;
1892 Объявляет — int32 BaseVertIndex = MeshVerts.Num();
1895 Цикл — for (uint32 SideIndex = 0; SideIndex < Sides; SideIndex++)
1897   Объявляет — const FVector Vertex = Base + (XAxis * FMath::Cos(AngleDelta * SideIndex - Offset) + YAxis * FMath::Sin(AngleDelta * SideIndex - Offset)) * Radius;
1898   Объявляет — FVector Normal = Vertex - Base;
1899   Вызывает Normal.Normalize()
1901   Объявляет — FDynamicMeshVertex MeshVertex;
1902   Записывает в MeshVertex.Position значение FVector3f(Vertex - TopOffset)
1903   Записывает в MeshVertex.TextureCoordinate[0] значение TC
1904   Вызывает MeshVertex.SetTangents((FVector3f)-ZAxis, FVector3f((-ZAxis) ^ Normal), (FVector3f)Normal)
1905   Записывает в MeshVertex.Color значение Color
1906   Вызывает MeshVerts.Add(MeshVertex)
1908   Обновляет TC.X операцией += с TCStep
1911 Записывает в TC значение FVector2f(0.0f, 1.0f)
1914 Цикл — for (uint32 SideIndex = 0; SideIndex < Sides; SideIndex++)
1916   Объявляет — const FVector Vertex = Base + (XAxis * FMath::Cos(AngleDelta * SideIndex - Offset) + YAxis * FMath::Sin(AngleDelta * SideIndex - Offset)) * Radius;
1917   Объявляет — FVector Normal = Vertex - Base;
1918   Вызывает Normal.Normalize()
1920   Объявляет — FDynamicMeshVertex MeshVertex;
1921   Записывает в MeshVertex.Position значение FVector3f(Vertex + TopOffset)
1922   Записывает в MeshVertex.TextureCoordinate[0] значение TC
1923   Вызывает MeshVertex.SetTangents((FVector3f)-ZAxis, FVector3f((-ZAxis) ^ Normal), (FVector3f)Normal)
1924   Записывает в MeshVertex.Color значение Color
1925   Вызывает MeshVerts.Add(MeshVertex)
1927   Обновляет TC.X операцией += с TCStep
1931 Цикл — for (uint32 SideIndex = 0; SideIndex < (Sides - 1); SideIndex++)
1933   Объявляет — int32 V0 = BaseVertIndex + SideIndex;
1934   Объявляет — int32 V1 = BaseVertIndex + ((SideIndex + 1) % Sides);
1935   Объявляет — int32 V2 = V0 + Sides;
1936   Объявляет — int32 V3 = V1 + Sides;
1938   Вызывает MeshIndices.Add(V0)
1939   Вызывает MeshIndices.Add(V2)
1940   Вызывает MeshIndices.Add(V1)
1942   Вызывает MeshIndices.Add(V2)
1943   Вызывает MeshIndices.Add(V3)
1944   Вызывает MeshIndices.Add(V1)
1947 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1948 Вызывает MeshBuilder.AddVertices(MeshVerts)
1949 Вызывает MeshBuilder.AddTriangles(MeshIndices)
1951 Вызывает MeshBuilder.Draw(PDI, CylToWorld, MaterialRenderProxy, DepthPriority, 0.f)
```

<a id="sym-519886"></a>

## FCustomizableObjectEditorViewportClient::GetFloorVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1955 · function

```
bool FCustomizableObjectEditorViewportClient::GetFloorVisibility()
```

AST · строки 1955–1968

```
1957 Объявляет — FAdvancedPreviewScene* AdvancedScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
1958 Если (AdvancedScene != nullptr)
1960   Объявляет — const UStaticMeshComponent* FloorMeshComponent = AdvancedScene->GetFloorMeshComponent();
1961   Если (FloorMeshComponent != nullptr)
1963     Возвращает FloorMeshComponent->IsVisible()
1967 Возвращает false
```

<a id="sym-519887"></a>

## FCustomizableObjectEditorViewportClient::SetFloorVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1971 · function

```
void FCustomizableObjectEditorViewportClient::SetFloorVisibility(bool Value)
```

AST · строки 1971–1978

```
1973 Объявляет — FAdvancedPreviewScene* AdvancedScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
1974 Если (AdvancedScene != nullptr)
1976   Вызывает AdvancedScene->SetFloorVisibility(Value)
```

<a id="sym-519888"></a>

## FCustomizableObjectEditorViewportClient::GetGridVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1981 · function

```
bool FCustomizableObjectEditorViewportClient::GetGridVisibility()
```

AST · строки 1981–1984

```
1983 Возвращает DrawHelper.bDrawGrid
```

<a id="sym-519889"></a>

## FCustomizableObjectEditorViewportClient::GetEnvironmentMeshVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1987 · function

```
bool FCustomizableObjectEditorViewportClient::GetEnvironmentMeshVisibility()
```

AST · строки 1987–1996

```
1989 Объявляет — FCustomizableObjectPreviewScene* CustomizableObjectPreviewScene = static_cast<FCustomizableObjectPreviewScene*>(PreviewScene);
1990 Если (CustomizableObjectPreviewScene != nullptr)
1992   Возвращает CustomizableObjectPreviewScene->GetSkyComponent()->IsVisible()
1995 Возвращает false
```

<a id="sym-519890"></a>

## FCustomizableObjectEditorViewportClient::SetEnvironmentMeshVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 1999 · function

```
void FCustomizableObjectEditorViewportClient::SetEnvironmentMeshVisibility(uint32 Value)
```

AST · строки 1999–2008

```
2001 Объявляет — FCustomizableObjectPreviewScene* CustomizableObjectPreviewScene = static_cast<FCustomizableObjectPreviewScene*>(PreviewScene);
2002 Если (CustomizableObjectPreviewScene != nullptr)
2004   Вызывает CustomizableObjectPreviewScene->GetSkyComponent()->SetVisibility(Value == 1, true)
2007 Вызывает Invalidate()
```

<a id="sym-519891"></a>

## FCustomizableObjectEditorViewportClient::IsOrbitalCameraActive

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2010 · function

```
bool FCustomizableObjectEditorViewportClient::IsOrbitalCameraActive() const
```

AST · строки 2010–2013

```
2012 Возвращает bCameraLock
```

<a id="sym-519892"></a>

## FCustomizableObjectEditorViewportClient::SetCameraMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2015 · function

```
void FCustomizableObjectEditorViewportClient::SetCameraMode(bool Value)
```

Передаёт управление EnableCameraLock с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 2015–2018

```
2017 Вызывает EnableCameraLock(Value)
```

<a id="sym-519893"></a>

## FCustomizableObjectEditorViewportClient::SetShowBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2021 · function

```
void FCustomizableObjectEditorViewportClient::SetShowBones()
```

AST · строки 2021–2024

```
2023 Записывает в bShowBones значение !bShowBones
```

<a id="sym-519894"></a>

## FCustomizableObjectEditorViewportClient::IsShowingBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2027 · function

```
bool FCustomizableObjectEditorViewportClient::IsShowingBones() const
```

AST · строки 2027–2030

```
2029 Возвращает bShowBones
```

<a id="sym-519895"></a>

## FCustomizableObjectEditorViewportClient::GetLightComponents

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2033 · function

```
const TArray<ULightComponent * > & FCustomizableObjectEditorViewportClient::GetLightComponents() const
```

Границы Ctags · строки 2033–2036

```
2035 Возвращает LightComponents
```

<a id="sym-519896"></a>

## FCustomizableObjectEditorViewportClient::SetPlaybackSpeedMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2039 · function

```
void FCustomizableObjectEditorViewportClient::SetPlaybackSpeedMode(EMutableAnimationPlaybackSpeeds::Type InMode)
```

AST · строки 2039–2048

```
2041 Записывает в AnimationPlaybackSpeedMode значение InMode
2043 Если (const UWorld* World = GetWorld())
2045   Объявляет — const float AnimationSpeed = (InMode == EMutableAnimationPlaybackSpeeds::Custom) ? GetCustomAnimationSpeed() : EMutableAnimationPlaybackSpeeds::Values[AnimationPlaybackSpeedMode];
2046   Записывает в World->GetWorldSettings()->TimeDilation значение AnimationSpeed
```

<a id="sym-519897"></a>

## FCustomizableObjectEditorViewportClient::SetCustomAnimationSpeed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2051 · function

```
void FCustomizableObjectEditorViewportClient::SetCustomAnimationSpeed(float Speed)
```

AST · строки 2051–2055

```
2053 Записывает в CustomAnimationSpeed значение Speed
2054 Вызывает SetPlaybackSpeedMode(EMutableAnimationPlaybackSpeeds::Custom)
```

<a id="sym-519898"></a>

## FCustomizableObjectEditorViewportClient::GetCustomAnimationSpeed

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2058 · function

```
float FCustomizableObjectEditorViewportClient::GetCustomAnimationSpeed() const
```

AST · строки 2058–2061

```
2060 Возвращает CustomAnimationSpeed
```

<a id="sym-519899"></a>

## FCustomizableObjectEditorViewportClient::GetPlaybackSpeedMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2064 · function

```
EMutableAnimationPlaybackSpeeds::Type FCustomizableObjectEditorViewportClient::GetPlaybackSpeedMode() const
```

AST · строки 2064–2067

```
2066 Возвращает AnimationPlaybackSpeedMode
```

<a id="sym-519900"></a>

## FCustomizableObjectEditorViewportClient::OnShowDisplayInfo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2070 · function

```
void FCustomizableObjectEditorViewportClient::OnShowDisplayInfo()
```

AST · строки 2070–2075

```
2072 Записывает в bShowDisplayInfo значение !bShowDisplayInfo
2074 Вызывает Invalidate()
```

<a id="sym-519901"></a>

## FCustomizableObjectEditorViewportClient::IsShowingMeshInfo

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2078 · function

```
bool FCustomizableObjectEditorViewportClient::IsShowingMeshInfo() const
```

AST · строки 2078–2081

```
2080 Возвращает bShowDisplayInfo
```

<a id="sym-519902"></a>

## FCustomizableObjectEditorViewportClient::OnEnableClothSimulation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2084 · function

```
void FCustomizableObjectEditorViewportClient::OnEnableClothSimulation()
```

AST · строки 2084–2098

```
2086 Записывает в bDisableClothSimulation значение !bDisableClothSimulation
2088 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
2090   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = Entry.Value.Get();
2091   Если (SkeletalMeshComponent)
2093     Записывает в SkeletalMeshComponent->bDisableClothSimulation значение bDisableClothSimulation
2097 Вызывает Invalidate()
```

<a id="sym-519903"></a>

## FCustomizableObjectEditorViewportClient::IsClothSimulationEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2101 · function

```
bool FCustomizableObjectEditorViewportClient::IsClothSimulationEnabled() const
```

AST · строки 2101–2104

```
2103 Возвращает bDisableClothSimulation
```

<a id="sym-519904"></a>

## FCustomizableObjectEditorViewportClient::OnDebugDrawPhysMeshWired

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2107 · function

```
void FCustomizableObjectEditorViewportClient::OnDebugDrawPhysMeshWired()
```

AST · строки 2107–2112

```
2109 Записывает в bShowDebugClothing значение !bShowDebugClothing
2111 Вызывает Invalidate()
```

<a id="sym-519905"></a>

## FCustomizableObjectEditorViewportClient::IsDebugDrawPhysMeshWired

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2115 · function

```
bool FCustomizableObjectEditorViewportClient::IsDebugDrawPhysMeshWired() const
```

AST · строки 2115–2118

```
2117 Возвращает bShowDebugClothing
```

<a id="sym-519906"></a>

## MergeLine

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2121 · function

```
FText MergeLine(const FText & InText,const FText & InNewLine)
```

AST · строки 2121–2129

```
2123 Если (InText.IsEmpty())
2125   Возвращает InNewLine
2128 Возвращает FText::Format(LOCTEXT("ViewportTextNewlineFormatter", "{0}\n{1}"), InText, InNewLine)
```

<a id="sym-519907"></a>

## FCustomizableObjectEditorViewportClient::GetMeshInfoText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2133 · function

```
FText FCustomizableObjectEditorViewportClient::GetMeshInfoText() const
```

AST · строки 2133–2248

```
2135 Объявляет — FText TextValue;
2136 Объявляет — bool bFirst = true;
2138 Перебор — for (const TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
2140   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = Entry.Value.Get();
2142   Если (!PreviewMeshComponent)
2144     Переходит к следующей итерации — continue;
2147   Объявляет — FSkeletalMeshRenderData* SkelMeshResource = PreviewMeshComponent->GetSkeletalMeshRenderData();
2148   Если (!SkelMeshResource)
2150     Переходит к следующей итерации — continue;
2153   Объявляет — const int32 LODIndex = FMath::Clamp(PreviewMeshComponent->GetPredictedLODLevel(), 0, SkelMeshResource->LODRenderData.Num() - 1);
2154   Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[LODIndex];
2157   Объявляет — const int32 NumBonesInUse = LODData.RequiredBones.Num();
2158   Объявляет — const int32 NumBonesMappedToVerts = LODData.ActiveBoneIndices.Num();
2159   Объявляет — const int32 NumSectionsInUse = LODData.RenderSections.Num();
2162   Объявляет — uint32 NumTotalTriangles = 0;
2163   Объявляет — int32 NumSections = LODData.RenderSections.Num();
2164   Цикл — for(int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
2166     Обновляет NumTotalTriangles операцией += с LODData.RenderSections[SectionIndex].NumTriangles
2169   Если (!bFirst)
2171     Записывает в TextValue значение FText::Format(LOCTEXT("MeshInfoComponentSeparation", "{0}\n"), TextValue)
2173   Записывает в bFirst значение false
2175   Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("MeshInfoFormat", "Component: {0}, LOD: {1}, Bones: {2} (Mapped to Vertices: {3}), Polys: {4}"), FText::FromString(Entry.Key.ToString()), FText::AsNumber(LODIndex), FText::AsNumber(NumBonesInUse), FText::AsNumber(NumBonesMappedToVerts), FText::AsNumber(NumTotalTriangles)))
2182   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); SectionIndex++)
2184     Объявляет — int32 SectionVerts = LODData.RenderSections[SectionIndex].GetNumVertices();
2186     Объявляет — FText SectionDisabledText = LODData.RenderSections[SectionIndex].bDisabled ? LOCTEXT("SectionIsDisbable", " Disabled") : FText::GetEmpty();
2187     Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("SectionFormat", " [Section {0}]{1} Verts: {2}, Bones: {3}, Max Influences: {4}"), FText::AsNumber(SectionIndex), SectionDisabledText, FText::AsNumber(SectionVerts), FText::AsNumber(LODData.RenderSections[SectionIndex].BoneMap.Num()), FText::AsNumber(LODData.RenderSections[SectionIndex].MaxBoneInfluences) ))
2196   Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("TotalVerts", "TOTAL Verts: {0}"), FText::AsNumber(LODData.GetNumVertices())))
2199   Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("Sections", "Sections: {0}"), NumSectionsInUse ))
2203   Объявляет — TArray<FTransform> LocalBoneTransforms = PreviewMeshComponent->GetBoneSpaceTransforms();
2204   Если (PreviewMeshComponent->BonesOfInterest.Num() > 0)
2206     Объявляет — int32 BoneIndex = PreviewMeshComponent->BonesOfInterest[0];
2207     Объявляет — FTransform ReferenceTransform = PreviewMeshComponent->GetReferenceSkeleton().GetRefBonePose()[BoneIndex];
2208     Объявляет — FTransform LocalTransform = LocalBoneTransforms[BoneIndex];
2209     Объявляет — FTransform ComponentTransform = PreviewMeshComponent->GetDrawTransform(BoneIndex);
2211     Объявляет — auto GetDisplayTransform = [](const FTransform& InTransform) -> FText { FRotator R(InTransform.GetRotation()); FVector T(InTransform.GetTranslation()); FVector S(InTransform.GetScale3D()); FString Output = FString::Printf(TEXT("Rotation: X(Roll) %f Y(Pitch)  %f Z(Yaw) %f\r\n"), R.Roll, R.Pitch, R.Yaw); Output += FString::Printf(TEXT("Translation: %f %f %f\r\n"), T.X, T.Y, T.Z); Output += FString::Printf(TEXT("Scale3D: %f %f %f\r\n"), S.X, S.Y, S.Z); return FText::FromString(Output); };
2224     Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("LocalTransform", "Local: {0}"), GetDisplayTransform(LocalTransform)))
2226     Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("ComponentTransform", "Component: {0}"), GetDisplayTransform(ComponentTransform)))
2228     Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("ReferenceTransform", "Reference: {0}"), GetDisplayTransform(ReferenceTransform)))
2231   Записывает в TextValue значение MergeLine(TextValue, FText::Format(LOCTEXT("ApproximateSize", "Approximate Size: {0}x{1}x{2}"), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.X * 2.0f)), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.Y * 2.0f)), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.Z * 2.0f))))
2236   Объявляет — uint32 NumNotiesWithErrors = PreviewMeshComponent->AnimNotifyErrors.Num();
2237   Цикл — for (uint32 i = 0; i < NumNotiesWithErrors; ++i)
2239     Объявляет — uint32 NumErrors = PreviewMeshComponent->AnimNotifyErrors[i].Errors.Num();
2240     Цикл — for (uint32 ErrorIdx = 0; ErrorIdx < NumErrors; ++ErrorIdx)
2242       Записывает в TextValue значение MergeLine(TextValue, FText::FromString(PreviewMeshComponent->AnimNotifyErrors[i].Errors[ErrorIdx]))
2247 Возвращает TextValue
```

<a id="sym-519908"></a>

## FCustomizableObjectEditorViewportClient::GetMeshInfoText::__anon46353c800202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2212 · function

```
FText FCustomizableObjectEditorViewportClient::GetMeshInfoText::__anon46353c800202(const FTransform& InTransform)
```

Лямбда AST · строки 2212–2222

```
2211 Захват лямбды — []
2213 Объявляет — FRotator R(InTransform.GetRotation());
2214 Объявляет — FVector T(InTransform.GetTranslation());
2215 Объявляет — FVector S(InTransform.GetScale3D());
2217 Объявляет — FString Output = FString::Printf(TEXT("Rotation: X(Roll) %f Y(Pitch)  %f Z(Yaw) %f\r\n"), R.Roll, R.Pitch, R.Yaw);
2218 Обновляет Output операцией += с FString::Printf(TEXT("Translation: %f %f %f\r\n"), T.X, T.Y, T.Z)
2219 Обновляет Output операцией += с FString::Printf(TEXT("Scale3D: %f %f %f\r\n"), S.X, S.Y, S.Z)
2221 Возвращает FText::FromString(Output)
```

<a id="sym-519909"></a>

## FCustomizableObjectEditorViewportClient::ToggleShowNormals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2251 · function

```
void FCustomizableObjectEditorViewportClient::ToggleShowNormals()
```

AST · строки 2251–2266

```
2253 Записывает в bDrawNormals значение !bDrawNormals
2255 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
2257   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = Entry.Value.Get();
2258   Если (SkeletalMeshComponent)
2260     Записывает в SkeletalMeshComponent->bDrawNormals значение bDrawNormals
2261     Вызывает SkeletalMeshComponent->MarkRenderStateDirty()
2265 Вызывает Invalidate()
```

<a id="sym-519910"></a>

## FCustomizableObjectEditorViewportClient::IsSetShowNormalsChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2269 · function

```
bool FCustomizableObjectEditorViewportClient::IsSetShowNormalsChecked() const
```

AST · строки 2269–2272

```
2271 Возвращает bDrawNormals
```

<a id="sym-519911"></a>

## FCustomizableObjectEditorViewportClient::ToggleShowTangents

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2275 · function

```
void FCustomizableObjectEditorViewportClient::ToggleShowTangents()
```

AST · строки 2275–2290

```
2277 Записывает в bDrawTangents значение !bDrawTangents
2279 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
2281   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = Entry.Value.Get();
2282   Если (SkeletalMeshComponent)
2284     Записывает в SkeletalMeshComponent->bDrawTangents значение bDrawTangents
2285     Вызывает SkeletalMeshComponent->MarkRenderStateDirty()
2289 Вызывает Invalidate()
```

<a id="sym-519912"></a>

## FCustomizableObjectEditorViewportClient::IsSetShowTangentsChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2293 · function

```
bool FCustomizableObjectEditorViewportClient::IsSetShowTangentsChecked() const
```

AST · строки 2293–2296

```
2295 Возвращает bDrawTangents
```

<a id="sym-519913"></a>

## FCustomizableObjectEditorViewportClient::ToggleShowBinormals

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2299 · function

```
void FCustomizableObjectEditorViewportClient::ToggleShowBinormals()
```

AST · строки 2299–2316

```
2301 Записывает в bDrawBinormals значение !bDrawBinormals
2303 Перебор — for (TPair<FName, TWeakObjectPtr<UDebugSkelMeshComponent>>& Entry : SkeletalMeshComponents)
2305   Объявляет — UDebugSkelMeshComponent* SkeletalMeshComponent = Entry.Value.Get();
2306   Если (SkeletalMeshComponent)
2308     Записывает в SkeletalMeshComponent->bDrawBinormals значение bDrawBinormals
2309     Вызывает SkeletalMeshComponent->MarkRenderStateDirty()
2313 Вызывает GetWorld()->SendAllEndOfFrameUpdates()
2315 Вызывает Invalidate()
```

<a id="sym-519914"></a>

## FCustomizableObjectEditorViewportClient::IsSetShowBinormalsChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2319 · function

```
bool FCustomizableObjectEditorViewportClient::IsSetShowBinormalsChecked() const
```

AST · строки 2319–2322

```
2321 Возвращает bDrawBinormals
```

<a id="sym-519915"></a>

## FCustomizableObjectEditorViewportClient::DrawMeshBones

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2325 · function

```
void FCustomizableObjectEditorViewportClient::DrawMeshBones(const UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI)
```

AST · строки 2325–2385

```
2327 Если (!MeshComponent || !MeshComponent->GetSkeletalMeshAsset() || MeshComponent->GetNumDrawTransform() == 0 || MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::Hidden)
2332   Завершает вызов без значения
2335 Объявляет — TArray<FTransform> WorldTransforms;
2336 Вызывает WorldTransforms.AddUninitialized(MeshComponent->GetNumDrawTransform())
2338 Объявляет — TArray<FLinearColor> BoneColors;
2339 Вызывает BoneColors.AddUninitialized(MeshComponent->GetNumDrawTransform())
2341 Объявляет — const TArray<FBoneIndexType>& DrawBoneIndices = MeshComponent->GetDrawBoneIndices();
2342 Цикл — for (int32 Index = 0; Index < DrawBoneIndices.Num(); ++Index)
2344   Объявляет — const int32 BoneIndex = DrawBoneIndices[Index];
2345   Записывает в WorldTransforms[BoneIndex] значение MeshComponent->GetDrawTransform(BoneIndex) * MeshComponent->GetComponentTransform()
2346   Записывает в BoneColors[BoneIndex] значение MeshComponent->GetBoneColor(BoneIndex)
2350 Объявляет — const FLinearColor VirtualBoneColor = GetDefault<UPersonaOptions>()->VirtualBoneColor;
2351 Перебор — for (const int16 VirtualBoneIndex : MeshComponent->GetReferenceSkeleton().GetRequiredVirtualBones())
2353   Записывает в BoneColors[VirtualBoneIndex] значение VirtualBoneColor
2356 Объявляет — constexpr bool bForceDraw = false;
2361 Объявляет — FSkelDebugDrawConfig DrawConfig;
2362 Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::All
2363 Записывает в DrawConfig.BoneDrawSize значение 1.0f
2364 Записывает в DrawConfig.bAddHitProxy значение false
2365 Записывает в DrawConfig.bForceDraw значение bForceDraw
2366 Записывает в DrawConfig.DefaultBoneColor значение GetMutableDefault<UPersonaOptions>()->DefaultBoneColor
2367 Записывает в DrawConfig.AffectedBoneColor значение GetMutableDefault<UPersonaOptions>()->AffectedBoneColor
2368 Записывает в DrawConfig.SelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->SelectedBoneColor
2369 Записывает в DrawConfig.ParentOfSelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->ParentOfSelectedBoneColor
2372 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
2374 Вызывает SkeletalDebugRendering::DrawBones( PDI, MeshComponent->GetComponentLocation(), DrawBoneIndices, MeshComponent->GetReferenceSkeleton(), WorldTransforms, MeshComponent->BonesOfInterest, BoneColors, HitProxies, DrawConfig )
```

<a id="sym-519916"></a>

## FCustomizableObjectEditorViewportClient::SetWidgetType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2388 · function

```
void FCustomizableObjectEditorViewportClient::SetWidgetType(EWidgetType Type)
```

AST · строки 2388–2394

```
2390 Записывает в WidgetType значение Type
2392 Вызывает SetWidgetMode(UE::Widget::WM_Translate)
2393 Вызывает Widget->SetDefaultVisibility(Type != EWidgetType::Hidden)
```

<a id="sym-519917"></a>

## SMutableSelectFolderDlg::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2400 · function

```
void SMutableSelectFolderDlg::Construct(const FArguments & InArgs)
```

AST · строки 2400–2809

```
2403 Записывает в BakeConfiguration.OutputPath значение FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString())
2404 Если (BakeConfiguration.OutputPath.IsEmpty())
2406   Записывает в BakeConfiguration.OutputPath значение TEXT("/Game")
2410 Записывает в BakeConfiguration.OutputFilesBaseName значение InArgs._DefaultFileName.ToString()
2412 Объявляет — FPathPickerConfig PathPickerConfig;
2413 Записывает в PathPickerConfig.DefaultPath значение BakeConfiguration.OutputPath
2414 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SMutableSelectFolderDlg::OnPathChange)
2415 Записывает в PathPickerConfig.bAddDefaultPath значение true
2417 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
2419 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SMutableSelectFolderDlg_Title", "Select target folder for baked resources")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 700)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(UE_MUTABLE_GET_BRUSH("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 14, "Regular")) ] + SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] // FileName + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("FileName", "File Name")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 14, "Regular")) ] + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(InArgs._DefaultFileName) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnNameChange) .MinDesiredWidth(250) ] ] ] ] + SVerticalBox::Slot() .Padding(2) .AutoHeight() [ SNew(SExpandableArea) .InitiallyCollapsed(false) .AreaTitle(LOCTEXT("FilePrefixSettingsTitle", "File Prefix Settings")) .AreaTitleFont(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 12, "Regular")) .BodyContent() [ SNew(SVerticalBox) // SKM + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SkeletalMeshPrefix", "Skeletal Mesh")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.SkeletalMeshAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnSkeletalMeshPrefixStringChange) .MinDesiredWidth(20) ] ] // Skeleton + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SkeletonPrefix", "Skeleton")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.SkeletonAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnSkeletonPrefixStringChange) .MinDesiredWidth(20) ] ] // Physics asset + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PhysicsAssetPrefix", "Physics Asset")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.PhysicsAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnPhysicsAssetPrefixStringChange) .MinDesiredWidth(20) ] ] // Texture + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TexturePrefix", "Texture")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.TextureAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnTexturePrefixStringChange) .MinDesiredWidth(20) ] ] // Material + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialPrefix", "Material")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.MaterialAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnMaterialPrefixStringChange) .MinDesiredWidth(20) ] ] // Material Instance + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialInstancePrefix", "Material Instance")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.MaterialInstanceAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnMaterialInstancePrefixStringChange) .MinDesiredWidth(20) ] ] // Material Dynamic Instance + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialDynamicInstance", "Material Dynamic Instance")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.MaterialDynamicInstanceAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnMaterialDynamicInstancePrefixStringChange) .MinDesiredWidth(20) ] ] // Material Constant Instance + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialConstantInstancePrefix", "Material Constant Instance")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(BakeConfiguration.MaterialConstantInstanceAssetPrefix)) .OnTextCommitted(this, &SMutableSelectFolderDlg::OnMaterialConstantInstancePrefixStringChange) .MinDesiredWidth(20) ] ] ] ] + SVerticalBox::Slot() .Padding(2) .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("OtherSettingsTitle", "Other Settings")) .AreaTitleFont(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 12, "Regular")) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ExportAllUsedResources", "Export all used resources  ")) .ToolTipText(LOCTEXT("Export all used Resources", "All the resources used by the object will be baked/stored in the target folder. Otherwise, only the assets that Mutable modifies will be baked/stored.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ExportAllResources", "Export all resources")) .HAlign(HAlign_Right) .IsChecked(BakeConfiguration.bExportAllResourcesOnBake ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SMutableSelectFolderDlg::OnExportAllResourcesValueChanged) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("GenerateConstantMaterialInstances", "Generate Constant Material Instances  ")) .ToolTipText(LOCTEXT("Generate Constant Material Instances", "All the material instances in the baked skeletal meshes will be constant instead of dynamic. They cannot be changed at runtime but they are lighter and required for UEFN.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("GenerateConstantMaterialInstances_Checkbox", "Generate Constant Material Instances")) .HAlign(HAlign_Right) .IsChecked(BakeConfiguration.bGenerateConstantMaterialInstancesOnBake ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SMutableSelectFolderDlg::OnGenerateConstantMaterialInstancesValueChanged) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RemoveRestrictedCharacters", "Remove Restricted Characters  ")) .ToolTipText(LOCTEXT("RemoveRestrictedCharacters_Tooltip", "Replaces invalid characters in the final composed resource names with '_'.")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("RemoveRestrictedCharacters_Checkbox", "Remove Restricted Characters")) .HAlign(HAlign_Right) .IsChecked(BakeConfiguration.bReplaceRestrictedCharacters ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SMutableSelectFolderDlg::OnRemoveRestrictedCharactersValueChanged) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(UE_MUTABLE_GET_MARGIN("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(UE_MUTABLE_GET_FLOAT("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(UE_MUTABLE_GET_FLOAT("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(UE_MUTABLE_GET_MARGIN("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SMutableSelectFolderDlg::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(UE_MUTABLE_GET_MARGIN("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SMutableSelectFolderDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-519918"></a>

## SMutableSelectFolderDlg::OnPathChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2812 · function

```
void SMutableSelectFolderDlg::OnPathChange(const FString & NewPath)
```

Выполняет присваивание BakeConfiguration.OutputPath из NewPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2812–2815

```
2814 Записывает в BakeConfiguration.OutputPath значение NewPath
```

<a id="sym-519919"></a>

## SMutableSelectFolderDlg::OnButtonClick

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2818 · function

```
FReply SMutableSelectFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 2818–2825

```
2820 Записывает в UserResponse значение ButtonID
2822 Вызывает RequestDestroyWindow()
2824 Возвращает FReply::Handled()
```

<a id="sym-519920"></a>

## SMutableSelectFolderDlg::OnNameChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2828 · function

```
void SMutableSelectFolderDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

AST · строки 2828–2831

```
2830 Записывает в BakeConfiguration.OutputFilesBaseName значение NewName.ToString()
```

<a id="sym-519921"></a>

## SMutableSelectFolderDlg::OnExportAllResourcesValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2834 · function

```
void SMutableSelectFolderDlg::OnExportAllResourcesValueChanged(ECheckBoxState InCheckboxState)
```

AST · строки 2834–2837

```
2836 Записывает в BakeConfiguration.bExportAllResourcesOnBake значение InCheckboxState == ECheckBoxState::Checked
```

<a id="sym-519922"></a>

## SMutableSelectFolderDlg::OnGenerateConstantMaterialInstancesValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2840 · function

```
void SMutableSelectFolderDlg::OnGenerateConstantMaterialInstancesValueChanged(ECheckBoxState InCheckboxState)
```

AST · строки 2840–2843

```
2842 Записывает в BakeConfiguration.bGenerateConstantMaterialInstancesOnBake значение InCheckboxState == ECheckBoxState::Checked
```

<a id="sym-519923"></a>

## SMutableSelectFolderDlg::OnRemoveRestrictedCharactersValueChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2846 · function

```
void SMutableSelectFolderDlg::OnRemoveRestrictedCharactersValueChanged(ECheckBoxState InCheckboxState)
```

AST · строки 2846–2849

```
2848 Записывает в BakeConfiguration.bReplaceRestrictedCharacters значение InCheckboxState == ECheckBoxState::Checked
```

<a id="sym-519924"></a>

## SMutableSelectFolderDlg::OnSkeletalMeshPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2852 · function

```
void SMutableSelectFolderDlg::OnSkeletalMeshPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2852–2855

```
2854 Записывает в BakeConfiguration.SkeletalMeshAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519925"></a>

## SMutableSelectFolderDlg::OnSkeletonPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2858 · function

```
void SMutableSelectFolderDlg::OnSkeletonPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2858–2861

```
2860 Записывает в BakeConfiguration.SkeletonAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519926"></a>

## SMutableSelectFolderDlg::OnPhysicsAssetPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2864 · function

```
void SMutableSelectFolderDlg::OnPhysicsAssetPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2864–2867

```
2866 Записывает в BakeConfiguration.PhysicsAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519927"></a>

## SMutableSelectFolderDlg::OnTexturePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2870 · function

```
void SMutableSelectFolderDlg::OnTexturePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2870–2873

```
2872 Записывает в BakeConfiguration.TextureAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519928"></a>

## SMutableSelectFolderDlg::OnMaterialPrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2876 · function

```
void SMutableSelectFolderDlg::OnMaterialPrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2876–2879

```
2878 Записывает в BakeConfiguration.MaterialAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519929"></a>

## SMutableSelectFolderDlg::OnMaterialInstancePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2882 · function

```
void SMutableSelectFolderDlg::OnMaterialInstancePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2882–2885

```
2884 Записывает в BakeConfiguration.MaterialInstanceAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519930"></a>

## SMutableSelectFolderDlg::OnMaterialDynamicInstancePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2888 · function

```
void SMutableSelectFolderDlg::OnMaterialDynamicInstancePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2888–2891

```
2890 Записывает в BakeConfiguration.MaterialDynamicInstanceAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519931"></a>

## SMutableSelectFolderDlg::OnMaterialConstantInstancePrefixStringChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2894 · function

```
void SMutableSelectFolderDlg::OnMaterialConstantInstancePrefixStringChange(const FText & NewPrefix,ETextCommit::Type CommitInfo)
```

AST · строки 2894–2897

```
2896 Записывает в BakeConfiguration.MaterialConstantInstanceAssetPrefix значение NewPrefix.ToString()
```

<a id="sym-519932"></a>

## SMutableSelectFolderDlg::ShowModal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2900 · function

```
EAppReturnType::Type SMutableSelectFolderDlg::ShowModal()
```

AST · строки 2900–2904

```
2902 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
2903 Возвращает UserResponse
```

<a id="sym-519933"></a>

## SMutableSelectFolderDlg::GetCustomBakingConfiguration

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.cpp, строка 2907 · function

```
FBakingConfiguration SMutableSelectFolderDlg::GetCustomBakingConfiguration() const
```

AST · строки 2907–2910

```
2909 Возвращает BakeConfiguration
```

<a id="sym-519934"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal(FVector,FWidgetLocationDelegate)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector,FWidgetLocationDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-519935"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 37 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWidgetLocationChangedDelegate,const FVector &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetLocationChangedDelegate,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-519936"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 40 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWidgetDirectionChangedDelegate,const FVector &)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetDirectionChangedDelegate,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-519937"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 43 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWidgetUpChangedDelegate,const FVector &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetUpChangedDelegate,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-519938"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 46 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWidgetScaleChangedDelegate,const FVector &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetScaleChangedDelegate,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-519939"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 50 · prototype

```
DECLARE_DELEGATE_RetVal(ECustomizableObjectProjectorType,FProjectorTypeDelegate)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (ECustomizableObjectProjectorType,FProjectorTypeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-519940"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal(FColor,FWidgetColorDelegate)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FColor,FWidgetColorDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-519941"></a>

## DECLARE_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 54 · prototype

```
DECLARE_DELEGATE(FWidgetTrackingStartedDelegate)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FWidgetTrackingStartedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-519942"></a>

## FCustomizableObjectEditorViewportClient::FCustomizableObjectEditorViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 93 · prototype

```
FCustomizableObjectEditorViewportClient::FCustomizableObjectEditorViewportClient(TWeakPtr<ICustomizableObjectInstanceEditor> InCustomizableObjectEditor,FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene,const TSharedPtr<SEditorViewport> & EditorViewportWidget)
```

[Разбор связанной реализации](symbols-0520.md#sym-519809)

<a id="sym-519943"></a>

## FCustomizableObjectEditorViewportClient::~FCustomizableObjectEditorViewportClient

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 94 · prototype

```
FCustomizableObjectEditorViewportClient::~FCustomizableObjectEditorViewportClient()
```

[Разбор связанной реализации](symbols-0520.md#sym-519810)

<a id="sym-519944"></a>

## FCustomizableObjectEditorViewportClient::Draw

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 100 · prototype

```
void FCustomizableObjectEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0520.md#sym-519812)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-519945"></a>

## FCustomizableObjectEditorViewportClient::Draw

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 101 · prototype

```
void FCustomizableObjectEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0520.md#sym-519813)

<a id="sym-519946"></a>

## FCustomizableObjectEditorViewportClient::InputKey

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 103 · prototype

```
bool FCustomizableObjectEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0520.md#sym-519840)

<a id="sym-519947"></a>

## FCustomizableObjectEditorViewportClient::InputWidgetDelta

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 104 · prototype

```
bool FCustomizableObjectEditorViewportClient::InputWidgetDelta(FViewport * Viewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-0520.md#sym-519841)

<a id="sym-519948"></a>

## FCustomizableObjectEditorViewportClient::TrackingStarted

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 105 · prototype

```
void FCustomizableObjectEditorViewportClient::TrackingStarted(const FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-0520.md#sym-519842)

<a id="sym-519949"></a>

## FCustomizableObjectEditorViewportClient::TrackingStopped

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 106 · prototype

```
void FCustomizableObjectEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0520.md#sym-519843)

<a id="sym-519950"></a>

## FCustomizableObjectEditorViewportClient::BeginTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 107 · prototype

```
bool FCustomizableObjectEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519844)

<a id="sym-519951"></a>

## FCustomizableObjectEditorViewportClient::EndTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 108 · prototype

```
bool FCustomizableObjectEditorViewportClient::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0520.md#sym-519845)

<a id="sym-519952"></a>

## FCustomizableObjectEditorViewportClient::CanSetWidgetMode

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 109 · prototype

```
bool FCustomizableObjectEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

[Разбор связанной реализации](symbols-0520.md#sym-519853)

<a id="sym-519953"></a>

## FCustomizableObjectEditorViewportClient::GetWidgetLocation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 110 · prototype

```
FVector FCustomizableObjectEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519848)

<a id="sym-519954"></a>

## FCustomizableObjectEditorViewportClient::GetWidgetCoordSystem

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 111 · prototype

```
FMatrix FCustomizableObjectEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519849)

<a id="sym-519955"></a>

## FCustomizableObjectEditorViewportClient::GetWidgetCoordSystemSpace

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 112 · prototype

```
ECoordSystem FCustomizableObjectEditorViewportClient::GetWidgetCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519850)

<a id="sym-519956"></a>

## FCustomizableObjectEditorViewportClient::SetWidgetCoordSystemSpace

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 113 · prototype

```
void FCustomizableObjectEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-0520.md#sym-519851)

<a id="sym-519957"></a>

## FCustomizableObjectEditorViewportClient::SetViewportType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 114 · prototype

```
void FCustomizableObjectEditorViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-0520.md#sym-519852)

<a id="sym-519958"></a>

## FCustomizableObjectEditorViewportClient::CreatePreviewActor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 117 · prototype

```
void FCustomizableObjectEditorViewportClient::CreatePreviewActor(const TWeakObjectPtr<UCustomizableObjectInstance> & InInstance)
```

[Разбор связанной реализации](symbols-0520.md#sym-519825)

<a id="sym-519959"></a>

## FCustomizableObjectEditorViewportClient::GetPreviewMeshComponents

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 119 · prototype

```
TMap<FName,TWeakObjectPtr<UDebugSkelMeshComponent>> & FCustomizableObjectEditorViewportClient::GetPreviewMeshComponents()
```

[Разбор связанной реализации](symbols-0520.md#sym-519826)

<a id="sym-519960"></a>

## FCustomizableObjectEditorViewportClient::SetPreviewAnimationAsset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 121 · prototype

```
void FCustomizableObjectEditorViewportClient::SetPreviewAnimationAsset(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-0520.md#sym-519827)

<a id="sym-519961"></a>

## FCustomizableObjectEditorViewportClient::DrawUVs

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 130 · prototype

```
void FCustomizableObjectEditorViewportClient::DrawUVs(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos)
```

[Разбор связанной реализации](symbols-0520.md#sym-519815)

Комментарий исходника

```
Draws the UV overlay for the current LOD.

@param	InViewport					The viewport to draw to
@param	InCanvas					The canvas to draw to
@param	InTextYPos					The Y-position to begin drawing the UV-Overlay at (due to text displayed above it).
```

<a id="sym-519962"></a>

## FCustomizableObjectEditorViewportClient::BakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 136 · prototype

```
void FCustomizableObjectEditorViewportClient::BakeInstance()
```

[Разбор связанной реализации](symbols-0520.md#sym-519876)

Комментарий исходника

```
Bake the instance currently present in the editor. Internally will schedule the compilation and later the update of the instance before baking
its resources.
```

<a id="sym-519963"></a>

## FCustomizableObjectEditorViewportClient::OnCOForBakingCompilationEnd

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 143 · prototype

```
void FCustomizableObjectEditorViewportClient::OnCOForBakingCompilationEnd(const FCompileCallbackParams & InCompileCallbackParams)
```

[Разбор связанной реализации](symbols-0520.md#sym-519877)

Комментарий исходника

```
Callback executed after the Customizable Object instance for baking had it's customizable object compiled
@param InCompileCallbackParams Data returned on compilation that includes the end state of the compilation
```

<a id="sym-519964"></a>

## FCustomizableObjectEditorViewportClient::OnInstanceForBakingUpdate

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 148 · prototype

```
void FCustomizableObjectEditorViewportClient::OnInstanceForBakingUpdate(const FUpdateContext & Result)
```

[Разбор связанной реализации](symbols-0520.md#sym-519878)

Комментарий исходника

```
Callback executed after the instance in the editor gets updated for baking its contents.
```

<a id="sym-519965"></a>

## FCustomizableObjectEditorViewportClient::StateChangeShowGeometryData

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 152 · prototype

```
void FCustomizableObjectEditorViewportClient::StateChangeShowGeometryData()
```

[Разбор связанной реализации](symbols-0520.md#sym-519879)

Комментарий исходника

```
Callback to show / hide instance geometry data
```

<a id="sym-519966"></a>

## FCustomizableObjectEditorViewportClient::SetDrawUVOverlay

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 155 · prototype

```
void FCustomizableObjectEditorViewportClient::SetDrawUVOverlay()
```

[Разбор связанной реализации](symbols-0520.md#sym-519830)

Комментарий исходника

```
Callback for toggling the UV overlay show flag.
```

<a id="sym-519967"></a>

## FCustomizableObjectEditorViewportClient::IsSetDrawUVOverlayChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 158 · prototype

```
bool FCustomizableObjectEditorViewportClient::IsSetDrawUVOverlayChecked() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519832)

Комментарий исходника

```
Callback for checking the UV overlay show flag.
```

<a id="sym-519968"></a>

## FCustomizableObjectEditorViewportClient::SetDrawUV

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 161 · prototype

```
void FCustomizableObjectEditorViewportClient::SetDrawUV(const FName ComponentName,const int32 LODIndex,const int32 SectionIndex,const int32 UVIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519831)

Комментарий исходника

```
Specify which UV to draw. -1 values will not draw anything.
```

<a id="sym-519969"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowGridFromButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 164 · prototype

```
void FCustomizableObjectEditorViewportClient::UpdateShowGridFromButton()
```

[Разбор связанной реализации](symbols-0520.md#sym-519834)

Комментарий исходника

```
Callback for toggling the grid show flag.
```

<a id="sym-519970"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowGrid

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 170 · prototype

```
void FCustomizableObjectEditorViewportClient::UpdateShowGrid(bool bKeepOldValue)
```

[Разбор связанной реализации](symbols-0520.md#sym-519833)

Комментарий исходника

```
Updates the visual state of the ShowGrid Button and CheckBox in the Preview Settings
@param bKeepOldValue - If true, it will keep the visibility of the grid and floor, otherwise it will invert it
```

<a id="sym-519971"></a>

## FCustomizableObjectEditorViewportClient::IsShowGridChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 173 · prototype

```
bool FCustomizableObjectEditorViewportClient::IsShowGridChecked() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519835)

Комментарий исходника

```
Callback for checking the grid show flag.
```

<a id="sym-519972"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowSkyFromButton

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 176 · prototype

```
void FCustomizableObjectEditorViewportClient::UpdateShowSkyFromButton()
```

[Разбор связанной реализации](symbols-0520.md#sym-519837)

Комментарий исходника

```
Callback for toggling the sky show flag.
```

<a id="sym-519973"></a>

## FCustomizableObjectEditorViewportClient::UpdateShowSky

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 182 · prototype

```
void FCustomizableObjectEditorViewportClient::UpdateShowSky(bool bKeepOldValue)
```

[Разбор связанной реализации](symbols-0520.md#sym-519836)

Комментарий исходника

```
Updates the visual state of the ShowSky Button and CheckBox in the Preview Settings
@param bKeepOldValue - If true, it will keep the visibility of the sky end environment, otherwise it will invert it
```

<a id="sym-519974"></a>

## FCustomizableObjectEditorViewportClient::IsShowSkyChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 185 · prototype

```
bool FCustomizableObjectEditorViewportClient::IsShowSkyChecked() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519838)

Комментарий исходника

```
Callback for checking the sky show flag.
```

<a id="sym-519975"></a>

## FCustomizableObjectEditorViewportClient::SetShowBounds

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 188 · prototype

```
void FCustomizableObjectEditorViewportClient::SetShowBounds()
```

[Разбор связанной реализации](symbols-0520.md#sym-519839)

Комментарий исходника

```
Callback for toggling the bounds show flag.
```

<a id="sym-519976"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 191 · prototype

```
void FCustomizableObjectEditorViewportClient::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & ClipPlainNode)
```

[Разбор связанной реализации](symbols-0520.md#sym-519816)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519977"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 194 · prototype

```
void FCustomizableObjectEditorViewportClient::HideGizmoClipMorph()
```

[Разбор связанной реализации](symbols-0520.md#sym-519817)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519978"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 197 · prototype

```
void FCustomizableObjectEditorViewportClient::ShowGizmoClipMesh(UCustomizableObjectNode & ClipMeshNode,FTransform * ClipMeshTransform,UObject & InClipMesh,int32 LODIndex,int32 SectionIndex,int32 MaterialSlotIndex)
```

[Разбор связанной реализации](symbols-0520.md#sym-519818)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519979"></a>

## FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 201 · prototype

```
void FCustomizableObjectEditorViewportClient::UpdateGizmoClipMeshTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0520.md#sym-519819)

Комментарий исходника

```
Do not call directly. Method invoked each time the transform value of the clipping mesh is modified from the node.
```

<a id="sym-519980"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 205 · prototype

```
void FCustomizableObjectEditorViewportClient::HideGizmoClipMesh()
```

[Разбор связанной реализации](symbols-0520.md#sym-519820)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519981"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 208 · prototype

```
void FCustomizableObjectEditorViewportClient::ShowGizmoProjector(const FWidgetLocationDelegate & WidgetLocationDelegate,const FOnWidgetLocationChangedDelegate & OnWidgetLocationChangedDelegate,const FWidgetDirectionDelegate & WidgetDirectionDelegate,const FOnWidgetDirectionChangedDelegate & OnWidgetDirectionChangedDelegate,const FWidgetUpDelegate & WidgetUpDelegate,const FOnWidgetUpChangedDelegate & OnWidgetUpChangedDelegate,const FWidgetScaleDelegate & WidgetScaleDelegate,const FOnWidgetScaleChangedDelegate & OnWidgetScaleChangedDelegate,const FWidgetAngleDelegate & WidgetAngleDelegate,const FProjectorTypeDelegate & ProjectorTypeDelegate,const FWidgetColorDelegate & WidgetColorDelegate,const FWidgetTrackingStartedDelegate & WidgetTrackingStartedDelegate)
```

[Разбор связанной реализации](symbols-0520.md#sym-519821)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519982"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 219 · prototype

```
void FCustomizableObjectEditorViewportClient::HideGizmoProjector()
```

[Разбор связанной реализации](symbols-0520.md#sym-519822)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519983"></a>

## FCustomizableObjectEditorViewportClient::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 222 · prototype

```
void FCustomizableObjectEditorViewportClient::ShowGizmoLight(ULightComponent & Light)
```

[Разбор связанной реализации](symbols-0520.md#sym-519823)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519984"></a>

## FCustomizableObjectEditorViewportClient::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 225 · prototype

```
void FCustomizableObjectEditorViewportClient::HideGizmoLight()
```

[Разбор связанной реализации](symbols-0520.md#sym-519824)

Комментарий исходника

```
Do not call directly. Use ICustomizableObjectEditor functions instead.
```

<a id="sym-519985"></a>

## FCustomizableObjectEditorViewportClient::SetAnimation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 228 · prototype

```
void FCustomizableObjectEditorViewportClient::SetAnimation(UAnimationAsset * Animation)
```

[Разбор связанной реализации](symbols-0520.md#sym-519854)

Комментарий исходника

```
Play the animation.
```

<a id="sym-519986"></a>

## FCustomizableObjectEditorViewportClient::AddLightToScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 231 · prototype

```
void FCustomizableObjectEditorViewportClient::AddLightToScene(ULightComponent * AddedLight)
```

[Разбор связанной реализации](symbols-0520.md#sym-519855)

Комментарий исходника

```
Add Light Component to the scene.
```

<a id="sym-519987"></a>

## FCustomizableObjectEditorViewportClient::RemoveLightFromScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 234 · prototype

```
void FCustomizableObjectEditorViewportClient::RemoveLightFromScene(ULightComponent * RemovedLight)
```

[Разбор связанной реализации](symbols-0520.md#sym-519856)

Комментарий исходника

```
Remove Light component from the scene.
```

<a id="sym-519988"></a>

## FCustomizableObjectEditorViewportClient::RemoveAllLightsFromScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 237 · prototype

```
void FCustomizableObjectEditorViewportClient::RemoveAllLightsFromScene()
```

[Разбор связанной реализации](symbols-0520.md#sym-519857)

Комментарий исходника

```
Remove all Light components from the scene.
```

<a id="sym-519989"></a>

## FCustomizableObjectEditorViewportClient::SetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 240 · prototype

```
void FCustomizableObjectEditorViewportClient::SetCustomizableObject(UCustomizableObject * CustomizableObjectParameter)
```

[Разбор связанной реализации](symbols-0520.md#sym-519881)

Комментарий исходника

```
Setter of CustomizableObject
```

<a id="sym-519990"></a>

## FCustomizableObjectEditorViewportClient::DrawShadowedString

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 243 · prototype

```
void FCustomizableObjectEditorViewportClient::DrawShadowedString(FCanvas * Canvas,float StartX,float StartY,const FLinearColor & Color,float TextScale,FString String)
```

[Разбор связанной реализации](symbols-0520.md#sym-519882)

Комментарий исходника

```
Helper method to draw shadowed string on viewport
```

<a id="sym-519991"></a>

## FCustomizableObjectEditorViewportClient::ShowInstanceGeometryInformation

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 246 · prototype

```
void FCustomizableObjectEditorViewportClient::ShowInstanceGeometryInformation(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0520.md#sym-519880)

Комментарий исходника

```
Show pero LOD geometric information of the instance
```

<a id="sym-519992"></a>

## FCustomizableObjectEditorViewportClient::SetAdvancedShowFlagsForScene

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 249 · prototype

```
void FCustomizableObjectEditorViewportClient::SetAdvancedShowFlagsForScene(const bool bAdvancedShowFlags)
```

[Разбор связанной реализации](symbols-0520.md#sym-519883)

Комментарий исходника

```
Sets up the ShowFlag according to the current preview scene profile
```

<a id="sym-519993"></a>

## FCustomizableObjectEditorViewportClient::OnAssetViewerSettingsChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 252 · prototype

```
void FCustomizableObjectEditorViewportClient::OnAssetViewerSettingsChanged(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0520.md#sym-519884)

Комментарий исходника

```
Delegate for preview profile is changed (used for updating show flags)
```

<a id="sym-519994"></a>

## FCustomizableObjectEditorViewportClient::DrawCylinderArc

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 255 · prototype

```
void FCustomizableObjectEditorViewportClient::DrawCylinderArc(FPrimitiveDrawInterface * PDI,const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,float Radius,float HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,FColor Color,float MaxAngle)
```

[Разбор связанной реализации](symbols-0520.md#sym-519885)

Комментарий исходника

```
Debug draw a partial cylinder, given by MaxAngle in [0, 2PI]
```

<a id="sym-519995"></a>

## FCustomizableObjectEditorViewportClient::GetFloorVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 258 · prototype

```
bool FCustomizableObjectEditorViewportClient::GetFloorVisibility()
```

[Разбор связанной реализации](symbols-0520.md#sym-519886)

Комментарий исходника

```
Getter of viewport's floor visibility
```

<a id="sym-519996"></a>

## FCustomizableObjectEditorViewportClient::SetFloorVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 261 · prototype

```
void FCustomizableObjectEditorViewportClient::SetFloorVisibility(bool Value)
```

[Разбор связанной реализации](symbols-0520.md#sym-519887)

Комментарий исходника

```
Setter of viewport's floor visibility
```

<a id="sym-519997"></a>

## FCustomizableObjectEditorViewportClient::GetGridVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 264 · prototype

```
bool FCustomizableObjectEditorViewportClient::GetGridVisibility()
```

[Разбор связанной реализации](symbols-0520.md#sym-519888)

Комментарий исходника

```
Getter of viewport's grid visibility
```

<a id="sym-519998"></a>

## FCustomizableObjectEditorViewportClient::GetEnvironmentMeshVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 267 · prototype

```
bool FCustomizableObjectEditorViewportClient::GetEnvironmentMeshVisibility()
```

[Разбор связанной реализации](symbols-0520.md#sym-519889)

Комментарий исходника

```
Getter of viewport's environment visibility
```

<a id="sym-519999"></a>

## FCustomizableObjectEditorViewportClient::SetEnvironmentMeshVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 270 · prototype

```
void FCustomizableObjectEditorViewportClient::SetEnvironmentMeshVisibility(uint32 Value)
```

[Разбор связанной реализации](symbols-0520.md#sym-519890)

Комментарий исходника

```
Setter of viewport's environment visibility
```

<a id="sym-520000"></a>

## FCustomizableObjectEditorViewportClient::IsOrbitalCameraActive

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableObjectEditorViewportClient.h, строка 273 · prototype

```
bool FCustomizableObjectEditorViewportClient::IsOrbitalCameraActive() const
```

[Разбор связанной реализации](symbols-0520.md#sym-519891)

Комментарий исходника

```
Returns camera mode
```

