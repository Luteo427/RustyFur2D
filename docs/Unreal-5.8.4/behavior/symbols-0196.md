# Записи 195001–196000

[По модулям](README.md) · [Предыдущий том](symbols-0195.md) · [Следующий том](symbols-0197.md)

<a id="sym-195001"></a>

## UDatasmithActorBindingElement::GetPropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1369 · function

```
UDatasmithBasePropertyCaptureElement * UDatasmithActorBindingElement::GetPropertyCapture(int32 Index)
```

AST · строки 1369–1386

```
1371 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1373   Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithActorBindingElement, DatasmithElement, nullptr)
1374   Объявляет — TSharedPtr<IDatasmithBasePropertyCaptureElement> PropertyElement = Element->GetPropertyCapture(Index);
1376   Если (PropertyElement->IsSubType(EDatasmithElementVariantSubType::PropertyCapture))
1378     Возвращает Scene->FindOrAddElement(StaticCastSharedPtr<IDatasmithPropertyCaptureElement>(PropertyElement))
1380   Иначе
1380     Если (PropertyElement->IsSubType(EDatasmithElementVariantSubType::ObjectPropertyCapture))
1382       Возвращает Scene->FindOrAddElement(StaticCastSharedPtr<IDatasmithObjectPropertyCaptureElement>(PropertyElement))
1385 Возвращает nullptr
```

<a id="sym-195002"></a>

## UDatasmithActorBindingElement::RemovePropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1388 · function

```
void UDatasmithActorBindingElement::RemovePropertyCapture(const UDatasmithBasePropertyCaptureElement * Property)
```

AST с фрагментами · строки 1388–1399

```
1390 Если (Property)
1392   Объявляет — TSharedPtr<IDatasmithBasePropertyCaptureElement> PropertyElement = Property->GetBasePropertyCaptureElement().Pin();
1393   Если (PropertyElement.IsValid())
1395     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithActorBindingElement, DatasmithElement, )
1396     Вызывает Element->RemovePropertyCapture(PropertyElement.ToSharedRef())
```

<a id="sym-195003"></a>

## UDatasmithActorBindingElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1401 · function

```
bool UDatasmithActorBindingElement::IsElementValid() const
```

AST · строки 1401–1405

```
1403 Вызывает DATASMITHOBJECTELEMENT_ISELEMENTVALID(DatasmithElement)
1404 Возвращает true
```

<a id="sym-195004"></a>

## UDatasmithVariantElement::CreateActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1407 · function

```
UDatasmithActorBindingElement * UDatasmithVariantElement::CreateActorBinding()
```

AST · строки 1407–1423

```
1409 Объявляет — TSharedPtr<IDatasmithVariantElement> ParentElement = GetVariantElement().Pin();
1410 Если (!ParentElement.IsValid())
1412   Возвращает nullptr
1415 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1417   Объявляет — TSharedPtr<IDatasmithActorBindingElement> Element = FDatasmithSceneFactory::CreateActorBinding();
1418   Вызывает ParentElement->AddActorBinding(Element.ToSharedRef())
1420   Возвращает Scene->FindOrAddElement(Element)
1422 Возвращает nullptr
```

<a id="sym-195005"></a>

## UDatasmithVariantElement::AddActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1428 · function

```
void UDatasmithVariantElement::AddActorBinding(const UDatasmithActorBindingElement * Binding)
```

AST с фрагментами · строки 1428–1439

```
1430 Если (Binding)
1432   Объявляет — TSharedPtr<IDatasmithActorBindingElement> BindingElement = Binding->GetActorBindingElement().Pin();
1433   Если (BindingElement.IsValid())
1435     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantElement, DatasmithElement, )
1436     Вызывает Element->AddActorBinding(BindingElement.ToSharedRef())
```

<a id="sym-195006"></a>

## UDatasmithVariantElement::GetActorBindingsCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1441 · function

```
int32 UDatasmithVariantElement::GetActorBindingsCount() const
```

AST · строки 1441–1445

```
1443 Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantElement, DatasmithElement, INDEX_NONE)
1444 Возвращает Element->GetActorBindingsCount()
```

<a id="sym-195007"></a>

## UDatasmithVariantElement::GetActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1447 · function

```
UDatasmithActorBindingElement * UDatasmithVariantElement::GetActorBinding(int32 Index)
```

AST · строки 1447–1456

```
1449 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1451   Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantElement, DatasmithElement, nullptr)
1452   Объявляет — TSharedPtr<IDatasmithActorBindingElement> BindingElement = Element->GetActorBinding(Index);
1453   Возвращает Scene->FindOrAddElement(BindingElement)
1455 Возвращает nullptr
```

<a id="sym-195008"></a>

## UDatasmithVariantElement::RemoveActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1458 · function

```
void UDatasmithVariantElement::RemoveActorBinding(const UDatasmithActorBindingElement * Binding)
```

AST с фрагментами · строки 1458–1469

```
1460 Если (Binding)
1462   Объявляет — TSharedPtr<IDatasmithActorBindingElement> BindingElement = Binding->GetActorBindingElement().Pin();
1463   Если (BindingElement.IsValid())
1465     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantElement, DatasmithElement, )
1466     Вызывает Element->RemoveActorBinding(BindingElement.ToSharedRef())
```

<a id="sym-195009"></a>

## UDatasmithVariantElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1471 · function

```
bool UDatasmithVariantElement::IsElementValid() const
```

AST · строки 1471–1475

```
1473 Вызывает DATASMITHOBJECTELEMENT_ISELEMENTVALID(DatasmithElement)
1474 Возвращает true
```

<a id="sym-195010"></a>

## UDatasmithVariantSetElement::CreateVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1477 · function

```
UDatasmithVariantElement * UDatasmithVariantSetElement::CreateVariant(FName InElementName)
```

AST · строки 1477–1511

```
1480 Объявляет — TSharedPtr<IDatasmithVariantSetElement> ParentElement = GetVariantSetElement().Pin();
1481 Если (!ParentElement.IsValid())
1483   Возвращает nullptr
1486 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1489   Если (InElementName == NAME_None)
1491     Записывает в InElementName значение FName(TEXT("Variant"))
1495   Объявляет — FDatasmithUniqueNameProvider NameProvider;
1496   Вызывает NameProvider.Reserve(ParentElement->GetVariantsCount())
1497   Вызывает FDatasmithUElementsUtils::ForVariantElement<IDatasmithVariantElement>(ParentElement, [&](TSharedPtr<IDatasmithVariantElement> Variant) { NameProvider.AddExistingName(FString(Variant->GetName())); return true; })
1502   Объявляет — FString UniqueElementName = NameProvider.GenerateUniqueName(InElementName.ToString());
1505   Объявляет — TSharedPtr<IDatasmithVariantElement> Element = FDatasmithSceneFactory::CreateVariant(*UniqueElementName);
1506   Вызывает ParentElement->AddVariant(Element.ToSharedRef())
1508   Возвращает Scene->FindOrAddElement(Element)
1510 Возвращает nullptr
```

<a id="sym-195011"></a>

## UDatasmithVariantSetElement::CreateVariant::__anon2b5960ac0302

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1498 · function

```
UDatasmithVariantSetElement::CreateVariant::__anon2b5960ac0302(TSharedPtr<IDatasmithVariantElement> Variant)
```

Лямбда AST · строки 1498–1501

```
1497 Захват лямбды — [&]
1499 Вызывает NameProvider.AddExistingName(FString(Variant->GetName()))
1500 Возвращает true
```

<a id="sym-195012"></a>

## UDatasmithVariantSetElement::AddVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1516 · function

```
void UDatasmithVariantSetElement::AddVariant(const UDatasmithVariantElement * Variant)
```

AST с фрагментами · строки 1516–1527

```
1518 Если (Variant)
1520   Объявляет — TSharedPtr<IDatasmithVariantElement> VariantElement = Variant->GetVariantElement().Pin();
1521   Если (VariantElement.IsValid())
1523     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantSetElement, DatasmithElement, )
1524     Вызывает Element->AddVariant(VariantElement.ToSharedRef())
```

<a id="sym-195013"></a>

## UDatasmithVariantSetElement::GetVariantsCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1529 · function

```
int32 UDatasmithVariantSetElement::GetVariantsCount() const
```

AST · строки 1529–1533

```
1531 Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantSetElement, DatasmithElement, INDEX_NONE)
1532 Возвращает Element->GetVariantsCount()
```

<a id="sym-195014"></a>

## UDatasmithVariantSetElement::GetVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1535 · function

```
UDatasmithVariantElement * UDatasmithVariantSetElement::GetVariant(int32 Index)
```

AST · строки 1535–1544

```
1537 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1539   Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantSetElement, DatasmithElement, nullptr)
1540   Объявляет — TSharedPtr<IDatasmithVariantElement> VariantElement = Element->GetVariant(Index);
1541   Возвращает Scene->FindOrAddElement(VariantElement)
1543 Возвращает nullptr
```

<a id="sym-195015"></a>

## UDatasmithVariantSetElement::RemoveVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1546 · function

```
void UDatasmithVariantSetElement::RemoveVariant(const UDatasmithVariantElement * Variant)
```

AST с фрагментами · строки 1546–1557

```
1548 Если (Variant)
1550   Объявляет — TSharedPtr<IDatasmithVariantElement> VariantElement = Variant->GetVariantElement().Pin();
1551   Если (VariantElement.IsValid())
1553     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithVariantSetElement, DatasmithElement, )
1554     Вызывает Element->RemoveVariant(VariantElement.ToSharedRef())
```

<a id="sym-195016"></a>

## UDatasmithVariantSetElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1559 · function

```
bool UDatasmithVariantSetElement::IsElementValid() const
```

AST · строки 1559–1563

```
1561 Вызывает DATASMITHOBJECTELEMENT_ISELEMENTVALID(DatasmithElement)
1562 Возвращает true
```

<a id="sym-195017"></a>

## UDatasmithLevelVariantSetsElement::CreateVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1565 · function

```
UDatasmithVariantSetElement * UDatasmithLevelVariantSetsElement::CreateVariantSet(FName InElementName)
```

AST · строки 1565–1599

```
1568 Объявляет — TSharedPtr<IDatasmithLevelVariantSetsElement> ParentElement = GetLevelVariantSetsElement().Pin();
1569 Если (!ParentElement.IsValid())
1571   Возвращает nullptr
1574 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1577   Если (InElementName == NAME_None)
1579     Записывает в InElementName значение FName(TEXT("VariantSet"))
1583   Объявляет — FDatasmithUniqueNameProvider NameProvider;
1584   Вызывает NameProvider.Reserve(ParentElement->GetVariantSetsCount())
1585   Вызывает FDatasmithUElementsUtils::ForVariantElement<IDatasmithVariantSetElement>(ParentElement, [&](TSharedPtr<IDatasmithVariantSetElement> VariantSet) { NameProvider.AddExistingName(FString(VariantSet->GetName())); return true; })
1590   Объявляет — FString UniqueElementName = NameProvider.GenerateUniqueName(InElementName.ToString());
1593   Объявляет — TSharedPtr<IDatasmithVariantSetElement> Element = FDatasmithSceneFactory::CreateVariantSet(*UniqueElementName);
1594   Вызывает ParentElement->AddVariantSet(Element.ToSharedRef())
1596   Возвращает Scene->FindOrAddElement(Element)
1598 Возвращает nullptr
```

<a id="sym-195018"></a>

## UDatasmithLevelVariantSetsElement::CreateVariantSet::__anon2b5960ac0402

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1586 · function

```
UDatasmithLevelVariantSetsElement::CreateVariantSet::__anon2b5960ac0402(TSharedPtr<IDatasmithVariantSetElement> VariantSet)
```

Лямбда AST · строки 1586–1589

```
1585 Захват лямбды — [&]
1587 Вызывает NameProvider.AddExistingName(FString(VariantSet->GetName()))
1588 Возвращает true
```

<a id="sym-195019"></a>

## UDatasmithLevelVariantSetsElement::AddVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1604 · function

```
void UDatasmithLevelVariantSetsElement::AddVariantSet(const UDatasmithVariantSetElement * VariantSet)
```

AST с фрагментами · строки 1604–1615

```
1606 Если (VariantSet)
1608   Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSetElement = VariantSet->GetVariantSetElement().Pin();
1609   Если (VariantSetElement.IsValid())
1611     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithLevelVariantSetsElement, DatasmithElement, )
1612     Вызывает Element->AddVariantSet(VariantSetElement.ToSharedRef())
```

<a id="sym-195020"></a>

## UDatasmithLevelVariantSetsElement::GetVariantSetsCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1617 · function

```
int32 UDatasmithLevelVariantSetsElement::GetVariantSetsCount() const
```

AST · строки 1617–1621

```
1619 Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithLevelVariantSetsElement, DatasmithElement, INDEX_NONE)
1620 Возвращает Element->GetVariantSetsCount()
```

<a id="sym-195021"></a>

## UDatasmithLevelVariantSetsElement::GetVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1623 · function

```
UDatasmithVariantSetElement * UDatasmithLevelVariantSetsElement::GetVariantSet(int32 Index)
```

AST · строки 1623–1632

```
1625 Если (UDatasmithSceneElementBase* Scene = GetTypedOuter<UDatasmithSceneElementBase>())
1627   Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithLevelVariantSetsElement, DatasmithElement, nullptr)
1628   Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSetElement = Element->GetVariantSet(Index);
1629   Возвращает Scene->FindOrAddElement(VariantSetElement)
1631 Возвращает nullptr
```

<a id="sym-195022"></a>

## UDatasmithLevelVariantSetsElement::RemoveVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1634 · function

```
void UDatasmithLevelVariantSetsElement::RemoveVariantSet(const UDatasmithVariantSetElement * VariantSet)
```

AST с фрагментами · строки 1634–1645

```
1636 Если (VariantSet)
1638   Объявляет — TSharedPtr<IDatasmithVariantSetElement> VariantSetElement = VariantSet->GetVariantSetElement().Pin();
1639   Если (VariantSetElement.IsValid())
1641     Вызывает DATASMITHOBJECTELEMENT_GETSHARED_AND_EARLYRETURN(IDatasmithLevelVariantSetsElement, DatasmithElement, )
1642     Вызывает Element->RemoveVariantSet(VariantSetElement.ToSharedRef())
```

<a id="sym-195023"></a>

## UDatasmithLevelVariantSetsElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUObjectElements.cpp, строка 1647 · function

```
bool UDatasmithLevelVariantSetsElement::IsElementValid() const
```

AST · строки 1647–1651

```
1649 Вызывает DATASMITHOBJECTELEMENT_ISELEMENTVALID(DatasmithElement)
1650 Возвращает true
```

<a id="sym-195024"></a>

## UDatasmithSceneElementBase::FDatasmithSceneCollector::FDatasmithSceneCollector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 146 · function

```
UDatasmithSceneElementBase::FDatasmithSceneCollector::FDatasmithSceneCollector()
```

Границы Ctags · строки 146–149

```
148 Пустое тело функции.
```

<a id="sym-195025"></a>

## UDatasmithSceneElementBase::FDatasmithSceneCollector::AddReferencedObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 151 · function

```
void UDatasmithSceneElementBase::FDatasmithSceneCollector::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 151–157

```
153 Если (IsValid(DatasmithSceneElement))
155   Вызывает DatasmithSceneElement->ExternalAddReferencedObjects(Collector)
```

<a id="sym-195026"></a>

## DatasmithSceneImpl::ExternalAddReferencedObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 162 · function

```
void DatasmithSceneImpl::ExternalAddReferencedObjects(FReferenceCollector & Collector,TMap<TWeakPtr<IElement>,TObjectPtr<UElement>> & Map)
```

AST · строки 162–170

```
165 Вызывает Map.Remove(TWeakPtr<IElement>())
166 Перебор — for (auto& Itt : Map)
168   Вызывает Collector.AddReferencedObject(Itt.Value)
```

<a id="sym-195027"></a>

## UDatasmithSceneElementBase::ExternalAddReferencedObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 173 · function

```
void UDatasmithSceneElementBase::ExternalAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 173–189

```
175 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, Materials)
176 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, MaterialIDs)
177 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, Meshes)
178 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, MeshActors)
179 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, LightActors)
180 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, CameraActors)
181 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, PostProcesses)
182 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, Textures)
183 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, PropertyCaptures)
184 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, ObjectPropertyCaptures)
185 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, ActorBindings)
186 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, Variants)
187 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, VariantSets)
188 Вызывает DatasmithSceneImpl::ExternalAddReferencedObjects(Collector, LevelVariantSets)
```

<a id="sym-195028"></a>

## UDatasmithSceneElementBase::UDatasmithSceneElementBase

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 194 · function

```
UDatasmithSceneElementBase::UDatasmithSceneElementBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 194–198

```
195 Инициализирует — : Super(ObjectInitializer)
197 Записывает в DatasmithSceneCollector.DatasmithSceneElement значение this
```

<a id="sym-195029"></a>

## UDatasmithSceneElementBase::GetHost

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 200 · function

```
FString UDatasmithSceneElementBase::GetHost() const
```

AST · строки 200–203

```
202 Возвращает FString(SceneElement->GetHost())
```

<a id="sym-195030"></a>

## UDatasmithSceneElementBase::GetExporterVersion

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 205 · function

```
FString UDatasmithSceneElementBase::GetExporterVersion() const
```

AST · строки 205–208

```
207 Возвращает FString(SceneElement->GetExporterVersion())
```

<a id="sym-195031"></a>

## UDatasmithSceneElementBase::GetVendor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 210 · function

```
FString UDatasmithSceneElementBase::GetVendor() const
```

AST · строки 210–213

```
212 Возвращает FString(SceneElement->GetVendor())
```

<a id="sym-195032"></a>

## UDatasmithSceneElementBase::GetProductName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 215 · function

```
FString UDatasmithSceneElementBase::GetProductName() const
```

AST · строки 215–218

```
217 Возвращает FString(SceneElement->GetProductName())
```

<a id="sym-195033"></a>

## UDatasmithSceneElementBase::GetProductVersion

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 220 · function

```
FString UDatasmithSceneElementBase::GetProductVersion() const
```

AST · строки 220–223

```
222 Возвращает FString(SceneElement->GetProductVersion())
```

<a id="sym-195034"></a>

## UDatasmithSceneElementBase::GetUserID

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 225 · function

```
FString UDatasmithSceneElementBase::GetUserID() const
```

AST · строки 225–228

```
227 Возвращает FString(SceneElement->GetUserID())
```

<a id="sym-195035"></a>

## UDatasmithSceneElementBase::GetUserOS

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 230 · function

```
FString UDatasmithSceneElementBase::GetUserOS() const
```

AST · строки 230–233

```
232 Возвращает FString(SceneElement->GetUserOS())
```

<a id="sym-195036"></a>

## UDatasmithSceneElementBase::GetExportDuration

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 235 · function

```
int32 UDatasmithSceneElementBase::GetExportDuration() const
```

Возвращает результат SceneElement->GetExportDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SceneElement->GetExportDuration()
```

<a id="sym-195037"></a>

## UDatasmithSceneElementBase::GetUsePhysicalSky

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 240 · function

```
bool UDatasmithSceneElementBase::GetUsePhysicalSky() const
```

Возвращает результат SceneElement->GetUsePhysicalSky без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает SceneElement->GetUsePhysicalSky()
```

<a id="sym-195038"></a>

## UDatasmithSceneElementBase::CreateMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 248 · function

```
UDatasmithMeshElement * UDatasmithSceneElementBase::CreateMesh(FName InElementName)
```

AST с фрагментами · строки 248–252

```
250 Объявляет — static FName NAME_Mesh = FName(TEXT("Mesh"));
251 Вызывает DATASMITHSCENE_CREATEELEMENTWITHUNIQUENAME_VIALOOP(IDatasmithMeshElement, NAME_Mesh, InElementName, SceneElement->GetMeshesCount, GetMesh, CreateMesh, AddMesh)
```

<a id="sym-195039"></a>

## UDatasmithSceneElementBase::GetMeshes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 254 · function

```
TArray<UDatasmithMeshElement * > UDatasmithSceneElementBase::GetMeshes()
```

Текст тела в диапазоне Ctags · строки 254–257

```
256 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithMeshElement, IDatasmithMeshElement, EDatasmithElementType::StaticMesh, SceneElement->GetMeshesCount, GetMesh)
```

<a id="sym-195040"></a>

## UDatasmithSceneElementBase::GetMeshByPathName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 259 · function

```
UDatasmithMeshElement * UDatasmithSceneElementBase::GetMeshByPathName(const FString & MeshPathName)
```

AST · строки 259–287

```
261 Объявляет — UDatasmithMeshElement* Result = nullptr;
263 Если (MeshPathName.IsEmpty())
265   Вызывает UE_LOGF(LogDatasmithImport, Warning, "The MeshPathName is empty.")
266   Возвращает nullptr
269 Если (!FPaths::IsRelative(MeshPathName))
271   Вызывает UE_LOGF(LogDatasmithImport, Log, "The MeshPathName '%ls' refer an Unreal path.", *MeshPathName)
272   Возвращает nullptr
275 Объявляет — const int32 MeshCount = SceneElement->GetMeshesCount();
276 Цикл — for (int32 Index = 0; Index < MeshCount; ++Index)
278   Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = SceneElement->GetMesh(Index);
279   Если (MeshElement->GetName() == MeshPathName)
281     Возвращает FindOrAddElement(MeshElement)
285 Вызывает UE_LOGF(LogDatasmithImport, Log, "The MeshPathName '%ls' couldn't be found.", *MeshPathName)
286 Возвращает nullptr
```

<a id="sym-195041"></a>

## UDatasmithSceneElementBase::RemoveMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 289 · function

```
void UDatasmithSceneElementBase::RemoveMesh(UDatasmithMeshElement * InElement)
```

AST · строки 289–292

```
291 Вызывает DATASMITHSCENE_EARLYRETURN_REMOVE(TEXT("Mesh"), IDatasmithMeshElement, GetDatasmithMeshElement, RemoveMesh)
```

<a id="sym-195042"></a>

## UDatasmithSceneElementBase::CreateMeshActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 297 · function

```
UDatasmithMeshActorElement * UDatasmithSceneElementBase::CreateMeshActor(FName InElementName)
```

AST с фрагментами · строки 297–301

```
299 Объявляет — static FName NAME_MeshActor = FName(TEXT("MeshActor"));
300 Вызывает DATASMITHSCENE_CREATEELEMENTWITHUNIQUENAME_VIALIST(IDatasmithMeshActorElement, NAME_MeshActor, InElementName, GetAllMeshActorsFromScene, CreateMeshActor, AddActor)
```

<a id="sym-195043"></a>

## UDatasmithSceneElementBase::GetMeshActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 303 · function

```
TArray<UDatasmithMeshActorElement * > UDatasmithSceneElementBase::GetMeshActors()
```

Текст тела в диапазоне Ctags · строки 303–306

```
305 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithMeshActorElement, IDatasmithMeshActorElement, EDatasmithElementType::StaticMeshActor, SceneElement->GetActorsCount, GetActor)
```

<a id="sym-195044"></a>

## UDatasmithSceneElementBase::GetAllMeshActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 308 · function

```
TArray<UDatasmithMeshActorElement * > UDatasmithSceneElementBase::GetAllMeshActors()
```

Текст тела в диапазоне Ctags · строки 308–311

```
310 Строка реализации — DATASMITHSCENE_GETALLACTORS(UDatasmithMeshActorElement, IDatasmithMeshActorElement, GetAllMeshActorsFromScene)
```

<a id="sym-195045"></a>

## UDatasmithSceneElementBase::RemoveMeshActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 313 · function

```
void UDatasmithSceneElementBase::RemoveMeshActor(UDatasmithMeshActorElement * InElement,EDatasmithActorRemovalRule RemoveRule)
```

Текст тела в диапазоне Ctags · строки 313–316

```
315 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVECHILD(TEXT("MeshActor"), IDatasmithMeshActorElement, GetDatasmithMeshActorElement, RemoveActor, RemoveRule)
```

<a id="sym-195046"></a>

## UDatasmithSceneElementBase::GetLightActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 321 · function

```
TArray<UDatasmithLightActorElement * > UDatasmithSceneElementBase::GetLightActors()
```

Текст тела в диапазоне Ctags · строки 321–324

```
323 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithLightActorElement, IDatasmithLightActorElement, EDatasmithElementType::Light, SceneElement->GetActorsCount, GetActor)
```

<a id="sym-195047"></a>

## UDatasmithSceneElementBase::GetAllLightActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 326 · function

```
TArray<UDatasmithLightActorElement * > UDatasmithSceneElementBase::GetAllLightActors()
```

Текст тела в диапазоне Ctags · строки 326–329

```
328 Строка реализации — DATASMITHSCENE_GETALLACTORS(UDatasmithLightActorElement, IDatasmithLightActorElement, GetAllLightActorsFromScene)
```

<a id="sym-195048"></a>

## UDatasmithSceneElementBase::RemoveLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 331 · function

```
void UDatasmithSceneElementBase::RemoveLightActor(UDatasmithLightActorElement * InElement,EDatasmithActorRemovalRule RemoveRule)
```

Текст тела в диапазоне Ctags · строки 331–334

```
333 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVECHILD(TEXT("LightActor"), IDatasmithLightActorElement, GetDatasmithLightActorElement, RemoveActor, RemoveRule)
```

<a id="sym-195049"></a>

## UDatasmithSceneElementBase::CreateCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 339 · function

```
UDatasmithCameraActorElement * UDatasmithSceneElementBase::CreateCameraActor(FName InElementName)
```

AST с фрагментами · строки 339–343

```
341 Объявляет — static FName NAME_CameraActor = FName(TEXT("CameraActor"));
342 Вызывает DATASMITHSCENE_CREATEELEMENTWITHUNIQUENAME_VIALIST(IDatasmithCameraActorElement, NAME_CameraActor, InElementName, GetAllCameraActorsFromScene, CreateCameraActor, AddActor)
```

<a id="sym-195050"></a>

## UDatasmithSceneElementBase::GetCameraActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 345 · function

```
TArray<UDatasmithCameraActorElement * > UDatasmithSceneElementBase::GetCameraActors()
```

Текст тела в диапазоне Ctags · строки 345–348

```
347 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithCameraActorElement, IDatasmithCameraActorElement, EDatasmithElementType::Camera, SceneElement->GetActorsCount, GetActor)
```

<a id="sym-195051"></a>

## UDatasmithSceneElementBase::GetAllCameraActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 350 · function

```
TArray<UDatasmithCameraActorElement * > UDatasmithSceneElementBase::GetAllCameraActors()
```

Текст тела в диапазоне Ctags · строки 350–353

```
352 Строка реализации — DATASMITHSCENE_GETALLACTORS(UDatasmithCameraActorElement, IDatasmithCameraActorElement, GetAllCameraActorsFromScene)
```

<a id="sym-195052"></a>

## UDatasmithSceneElementBase::RemoveCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 355 · function

```
void UDatasmithSceneElementBase::RemoveCameraActor(UDatasmithCameraActorElement * InElement,EDatasmithActorRemovalRule RemoveRule)
```

Текст тела в диапазоне Ctags · строки 355–358

```
357 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVECHILD(TEXT("CameraActor"), IDatasmithCameraActorElement, GetDatasmithCameraActorElement, RemoveActor, RemoveRule)
```

<a id="sym-195053"></a>

## UDatasmithSceneElementBase::GetCustomActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 363 · function

```
TArray<UDatasmithCustomActorElement * > UDatasmithSceneElementBase::GetCustomActors()
```

Текст тела в диапазоне Ctags · строки 363–366

```
365 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithCustomActorElement, IDatasmithCustomActorElement, EDatasmithElementType::CustomActor, SceneElement->GetActorsCount, GetActor)
```

<a id="sym-195054"></a>

## UDatasmithSceneElementBase::GetAllCustomActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 368 · function

```
TArray<UDatasmithCustomActorElement * > UDatasmithSceneElementBase::GetAllCustomActors()
```

Текст тела в диапазоне Ctags · строки 368–371

```
370 Строка реализации — DATASMITHSCENE_GETALLACTORS(UDatasmithCustomActorElement, IDatasmithCustomActorElement, GetAllCustomActorsFromScene)
```

<a id="sym-195055"></a>

## UDatasmithSceneElementBase::RemoveCustomActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 373 · function

```
void UDatasmithSceneElementBase::RemoveCustomActor(UDatasmithCustomActorElement * InElement,EDatasmithActorRemovalRule RemoveRule)
```

Текст тела в диапазоне Ctags · строки 373–376

```
375 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVECHILD(TEXT("CustomActor"), IDatasmithCustomActorElement, GetDatasmithCustomActorElement, RemoveActor, RemoveRule)
```

<a id="sym-195056"></a>

## UDatasmithSceneElementBase::CreateTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 381 · function

```
UDatasmithTextureElement * UDatasmithSceneElementBase::CreateTexture(FName InElementName)
```

AST с фрагментами · строки 381–385

```
383 Объявляет — static FName NAME_Texture = FName(TEXT("Texture"));
384 Вызывает DATASMITHSCENE_CREATEELEMENTWITHUNIQUENAME_VIALOOP(IDatasmithTextureElement, NAME_Texture, InElementName, SceneElement->GetTexturesCount, GetTexture, CreateTexture, AddTexture)
```

<a id="sym-195057"></a>

## UDatasmithSceneElementBase::GetTextures

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 387 · function

```
TArray<UDatasmithTextureElement * > UDatasmithSceneElementBase::GetTextures()
```

Текст тела в диапазоне Ctags · строки 387–390

```
389 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithTextureElement, IDatasmithTextureElement, EDatasmithElementType::Texture, SceneElement->GetTexturesCount, GetTexture)
```

<a id="sym-195058"></a>

## UDatasmithSceneElementBase::RemoveTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 392 · function

```
void UDatasmithSceneElementBase::RemoveTexture(UDatasmithTextureElement * InElement)
```

Текст тела в диапазоне Ctags · строки 392–395

```
394 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVE(TEXT("Texture"), IDatasmithTextureElement, GetDatasmithTextureElement, RemoveTexture)
```

<a id="sym-195059"></a>

## UDatasmithSceneElementBase::GetPostProcess

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 397 · function

```
UDatasmithPostProcessElement * UDatasmithSceneElementBase::GetPostProcess()
```

AST · строки 397–405

```
399 Объявляет — TSharedPtr<IDatasmithPostProcessElement> PostProcessElement = SceneElement->GetPostProcess();
400 Если (PostProcessElement.IsValid())
402   Возвращает FindOrAddElement(PostProcessElement)
404 Возвращает nullptr
```

<a id="sym-195060"></a>

## UDatasmithSceneElementBase::GetAllMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 410 · function

```
TArray<UDatasmithBaseMaterialElement * > UDatasmithSceneElementBase::GetAllMaterials()
```

Текст тела в диапазоне Ctags · строки 410–413

```
412 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithBaseMaterialElement, IDatasmithBaseMaterialElement, EDatasmithElementType::BaseMaterial, SceneElement->GetMaterialsCount, GetMaterial)
```

<a id="sym-195061"></a>

## UDatasmithSceneElementBase::RemoveMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 415 · function

```
void UDatasmithSceneElementBase::RemoveMaterial(UDatasmithBaseMaterialElement * InElement)
```

Текст тела в диапазоне Ctags · строки 415–418

```
417 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVE(TEXT("Material"), IDatasmithBaseMaterialElement, GetDatasmithBaseMaterialElement, RemoveMaterial)
```

<a id="sym-195062"></a>

## UDatasmithSceneElementBase::GetMetaData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 423 · function

```
TArray<UDatasmithMetaDataElement * > UDatasmithSceneElementBase::GetMetaData()
```

Текст тела в диапазоне Ctags · строки 423–426

```
425 Строка реализации — DATASMITHSCENE_GETALL(UDatasmithMetaDataElement, IDatasmithMetaDataElement, EDatasmithElementType::MetaData, SceneElement->GetMetaDataCount, GetMetaData)
```

<a id="sym-195063"></a>

## UDatasmithSceneElementBase::GetMetaDataForObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 428 · function

```
UDatasmithMetaDataElement * UDatasmithSceneElementBase::GetMetaDataForObject(UDatasmithObjectElement * Object)
```

AST · строки 428–446

```
430 Если (Object == nullptr)
432   Возвращает nullptr
435 Объявляет — TArray<UDatasmithMetaDataElement*> AllMetaData = GetMetaData();
437 Перебор — for (UDatasmithMetaDataElement* CurrentMetaData : AllMetaData)
439   Если (CurrentMetaData->GetAssociatedElement() == Object)
441     Возвращает CurrentMetaData
445 Возвращает nullptr
```

<a id="sym-195064"></a>

## UDatasmithSceneElementBase::GetMetaDataValueForKey

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 448 · function

```
FString UDatasmithSceneElementBase::GetMetaDataValueForKey(UDatasmithObjectElement * Object,const FString & Key)
```

AST · строки 448–461

```
450 Если (Object)
452   Если (UDatasmithMetaDataElement* MetaDataElement = GetMetaDataForObject(Object))
454     Если (UDatasmithKeyValueProperty* Property = MetaDataElement->GetPropertyByName(Key))
456       Возвращает Property->GetValue()
460 Возвращает FString()
```

<a id="sym-195065"></a>

## UDatasmithSceneElementBase::GetMetaDataKeysAndValuesForValue

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 463 · function

```
void UDatasmithSceneElementBase::GetMetaDataKeysAndValuesForValue(UDatasmithObjectElement * Object,const FString & StringToMatch,TArray<FString> & OutKeys,TArray<FString> & OutValues)
```

AST · строки 463–485

```
465 Вызывает OutKeys.Reset()
466 Вызывает OutValues.Reset()
468 Если (Object)
470   Если (UDatasmithMetaDataElement* MetaDataElement = GetMetaDataForObject(Object))
472     Объявляет — TArray<FString> Keys;
473     Объявляет — TArray<FString> Values;
474     Вызывает MetaDataElement->GetProperties(Keys, Values)
475     Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
477       Если (Values[i].Contains(StringToMatch))
479         Вызывает OutKeys.Add(Keys[i])
480         Вызывает OutValues.Add(Values[i])
```

<a id="sym-195066"></a>

## UDatasmithSceneElementBase::GetAllMetaData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 487 · function

```
void UDatasmithSceneElementBase::GetAllMetaData(TSubclassOf<UDatasmithObjectElement> ObjectClass,TArray<UDatasmithMetaDataElement * > & OutMetaData)
```

AST · строки 487–500

```
489 Вызывает OutMetaData.Reset()
491 Объявляет — TArray<UDatasmithMetaDataElement*> MetaDataElements = GetMetaData();
492 Перебор — for (UDatasmithMetaDataElement* MetaDataElement : MetaDataElements)
494   Объявляет — UDatasmithObjectElement* Object = MetaDataElement->GetAssociatedElement();
495   Если (Object && (ObjectClass == nullptr || Object->IsA(ObjectClass.Get())))
497     Вызывает OutMetaData.Add(MetaDataElement)
```

<a id="sym-195067"></a>

## UDatasmithSceneElementBase::GetAllObjectsAndValuesForKey

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 502 · function

```
void UDatasmithSceneElementBase::GetAllObjectsAndValuesForKey(const FString & Key,TSubclassOf<UDatasmithObjectElement> ObjectClass,TArray<UDatasmithObjectElement * > & OutObjects,TArray<FString> & OutValues)
```

AST · строки 502–526

```
504 Вызывает OutObjects.Reset()
505 Вызывает OutValues.Reset()
507 Если (Key.IsEmpty())
509   Завершает вызов без значения
512 Объявляет — TArray<UDatasmithMetaDataElement*> MetaDataElements;
513 Вызывает GetAllMetaData(ObjectClass, MetaDataElements)
515 Перебор — for (UDatasmithMetaDataElement* MetaDataElement : MetaDataElements)
517   Если (UDatasmithKeyValueProperty* Property = MetaDataElement->GetPropertyByName(Key))
519     Если (MetaDataElement->GetAssociatedElement())
521       Вызывает OutObjects.Add(MetaDataElement->GetAssociatedElement())
522       Вызывает OutValues.Add(Property->GetValue())
```

<a id="sym-195068"></a>

## UDatasmithSceneElementBase::CreateLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 528 · function

```
UDatasmithLevelVariantSetsElement * UDatasmithSceneElementBase::CreateLevelVariantSets(FName InElementName)
```

AST с фрагментами · строки 528–532

```
530 Объявляет — static FName NAME_LevelVariantSets = FName(TEXT("LevelVariantSets"));
531 Вызывает DATASMITHSCENE_CREATEELEMENTWITHUNIQUENAME_VIALOOP(IDatasmithLevelVariantSetsElement, NAME_LevelVariantSets, InElementName, SceneElement->GetLevelVariantSetsCount, GetLevelVariantSets, CreateLevelVariantSets, AddLevelVariantSets)
```

<a id="sym-195069"></a>

## UDatasmithSceneElementBase::GetAllLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 534 · function

```
TArray<UDatasmithLevelVariantSetsElement * > UDatasmithSceneElementBase::GetAllLevelVariantSets()
```

Передаёт управление DATASMITHSCENE_GETALL_SUBTYPE с аргументами UDatasmithLevelVariantSetsElement, IDatasmithLevelVariantSetsElement, EDatasmithElementType::Variant, EDatasmithElementVariantSubType::LevelVariantSets, SceneElement->GetLevelVariantSetsCount, GetLevelVariantSets. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает DATASMITHSCENE_GETALL_SUBTYPE(UDatasmithLevelVariantSetsElement, IDatasmithLevelVariantSetsElement, EDatasmithElementType::Variant, EDatasmithElementVariantSubType::LevelVariantSets, SceneElement->GetLevelVariantSetsCount, GetLevelVariantSets)
```

<a id="sym-195070"></a>

## UDatasmithSceneElementBase::RemoveLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 539 · function

```
void UDatasmithSceneElementBase::RemoveLevelVariantSets(UDatasmithLevelVariantSetsElement * InElement)
```

Текст тела в диапазоне Ctags · строки 539–542

```
541 Строка реализации — DATASMITHSCENE_EARLYRETURN_REMOVE(TEXT("LevelVariantSets"), IDatasmithLevelVariantSetsElement, GetLevelVariantSetsElement, RemoveLevelVariantSets)
```

<a id="sym-195071"></a>

## UDatasmithSceneElementBase::AttachActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 547 · function

```
void UDatasmithSceneElementBase::AttachActor(UDatasmithActorElement * NewParent,UDatasmithActorElement * Child,EDatasmithActorAttachmentRule AttachmentRule)
```

AST с фрагментами · строки 547–552

```
549 Вызывает DATASMITHSCENE_TESTARGUMENT(TEXT("Actor"), ParentElement, IDatasmithActorElement, NewParent, GetIDatasmithActorElement)
550 Вызывает DATASMITHSCENE_TESTARGUMENT(TEXT("Actor"), ChildElement, IDatasmithActorElement, Child, GetIDatasmithActorElement)
551 Вызывает SceneElement->AttachActor(ParentElement, ChildElement, AttachmentRule)
```

<a id="sym-195072"></a>

## UDatasmithSceneElementBase::AttachActorToSceneRoot

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 554 · function

```
void UDatasmithSceneElementBase::AttachActorToSceneRoot(UDatasmithActorElement * Child,EDatasmithActorAttachmentRule AttachmentRule)
```

AST с фрагментами · строки 554–558

```
556 Вызывает DATASMITHSCENE_TESTARGUMENT(TEXT("Actor"), ChildElement, IDatasmithActorElement, Child, GetIDatasmithActorElement)
557 Вызывает SceneElement->AttachActorToSceneRoot(ChildElement, AttachmentRule)
```

<a id="sym-195073"></a>

## UDatasmithSceneElementBase::SetDatasmithSceneElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 560 · function

```
void UDatasmithSceneElementBase::SetDatasmithSceneElement(TSharedPtr<IDatasmithScene> InElement)
```

AST · строки 560–565

```
562 Записывает в SceneElement значение InElement
564 Вызывает Reset()
```

<a id="sym-195074"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 570 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMaterialIDElement> & Element) const
```

AST · строки 570–578

```
572 Объявляет — const TSharedPtr<IDatasmithMaterialIDElement> MaterialElement = Element.Pin();
573 Если (MaterialElement.IsValid())
575   Возвращает FDatasmithSceneUtils::IsMaterialIDUsedInScene(SceneElement, MaterialElement)
577 Возвращает false
```

<a id="sym-195075"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 580 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithBaseMaterialElement> & Element) const
```

Передаёт управление DATASMITHSCENE_ISELEMENTVALID с аргументами SceneElement->GetMaterialsCount, GetMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает DATASMITHSCENE_ISELEMENTVALID(SceneElement->GetMaterialsCount, GetMaterial)
```

<a id="sym-195076"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 585 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMeshElement> & Element) const
```

Передаёт управление DATASMITHSCENE_ISELEMENTVALID с аргументами SceneElement->GetMeshesCount, GetMesh. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает DATASMITHSCENE_ISELEMENTVALID(SceneElement->GetMeshesCount, GetMesh)
```

<a id="sym-195077"></a>

## DatasmithSceneImpl::IsActorElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 593 · function

```
bool DatasmithSceneImpl::IsActorElementValid(const TSharedPtr<class IDatasmithScene> & SceneElement,const TWeakPtr<T> & Element)
```

AST · строки 593–603

```
595 Объявляет — TSharedPtr<IDatasmithActorElement> SharedElement = Element.Pin();
596 Объявляет — bool bFound = false;
597 Если (SharedElement.IsValid() && SceneElement.IsValid())
599   Объявляет — FDatasmithSceneUtils::TActorHierarchy Hierarchy;
600   Записывает в bFound значение FDatasmithSceneUtils::FindActorHierarchy(SceneElement.Get(), SharedElement, Hierarchy)
602 Возвращает bFound
```

<a id="sym-195078"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 606 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMeshActorElement> & Element) const
```

Возвращает результат DatasmithSceneImpl::IsActorElementValid с аргументами SceneElement, Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает DatasmithSceneImpl::IsActorElementValid(SceneElement, Element)
```

<a id="sym-195079"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 611 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithLightActorElement> & Element) const
```

Возвращает результат DatasmithSceneImpl::IsActorElementValid с аргументами SceneElement, Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает DatasmithSceneImpl::IsActorElementValid(SceneElement, Element)
```

<a id="sym-195080"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 616 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithCameraActorElement> & Element) const
```

Возвращает результат DatasmithSceneImpl::IsActorElementValid с аргументами SceneElement, Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает DatasmithSceneImpl::IsActorElementValid(SceneElement, Element)
```

<a id="sym-195081"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 621 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithTextureElement> & Element) const
```

Передаёт управление DATASMITHSCENE_ISELEMENTVALID с аргументами SceneElement->GetTexturesCount, GetTexture. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает DATASMITHSCENE_ISELEMENTVALID(SceneElement->GetTexturesCount, GetTexture)
```

<a id="sym-195082"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 626 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithPostProcessElement> & Element) const
```

AST · строки 626–634

```
628 Объявляет — const TSharedPtr<IDatasmithPostProcessElement> PostProcessElement = Element.Pin();
629 Если (PostProcessElement.IsValid())
631   Возвращает FDatasmithSceneUtils::IsPostProcessUsedInScene(SceneElement, PostProcessElement)
633 Возвращает false
```

<a id="sym-195083"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 636 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMetaDataElement> & Element) const
```

Передаёт управление DATASMITHSCENE_ISELEMENTVALID с аргументами SceneElement->GetMetaDataCount, GetMetaData. Сам вызов записан как отдельная инструкция.

AST · строки 636–639

```
638 Вызывает DATASMITHSCENE_ISELEMENTVALID(SceneElement->GetMetaDataCount, GetMetaData)
```

<a id="sym-195084"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 641 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithCustomActorElement> & Element) const
```

Возвращает результат DatasmithSceneImpl::IsActorElementValid с аргументами SceneElement, Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает DatasmithSceneImpl::IsActorElementValid(SceneElement, Element)
```

<a id="sym-195085"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 646 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithBasePropertyCaptureElement> & Element) const
```

AST · строки 646–668

```
648 Объявляет — TSharedPtr<IDatasmithBasePropertyCaptureElement> PinnedElement = Element.Pin();
649 Если (!PinnedElement.IsValid())
651   Возвращает false
654 Объявляет — bool bIsValid = false;
655 Вызывает FDatasmithUElementsUtils::ForVariantElement<IDatasmithBasePropertyCaptureElement>(SceneElement, [&](TSharedPtr<IDatasmithBasePropertyCaptureElement> CurrentElement) { if (CurrentElement == PinnedElement) { bIsValid = true; // Stop iterating return false; } return true; })
667 Возвращает bIsValid
```

<a id="sym-195086"></a>

## UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 656 · function

```
UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00102(TSharedPtr<IDatasmithBasePropertyCaptureElement> CurrentElement)
```

Лямбда AST · строки 656–665

```
655 Захват лямбды — [&]
657 Если (CurrentElement == PinnedElement)
659   Записывает в bIsValid значение true
662   Возвращает false
664 Возвращает true
```

<a id="sym-195087"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 670 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithActorBindingElement> & Element) const
```

AST · строки 670–692

```
672 Объявляет — TSharedPtr<IDatasmithActorBindingElement> PinnedElement = Element.Pin();
673 Если (!PinnedElement.IsValid())
675   Возвращает false
678 Объявляет — bool bIsValid = false;
679 Вызывает FDatasmithUElementsUtils::ForVariantElement<IDatasmithActorBindingElement>(SceneElement, [&](TSharedPtr<IDatasmithActorBindingElement> CurrentElement) { if (CurrentElement == PinnedElement) { bIsValid = true; // Stop iterating return false; } return true; })
691 Возвращает bIsValid
```

<a id="sym-195088"></a>

## UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 680 · function

```
UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00202(TSharedPtr<IDatasmithActorBindingElement> CurrentElement)
```

Лямбда AST · строки 680–689

```
679 Захват лямбды — [&]
681 Если (CurrentElement == PinnedElement)
683   Записывает в bIsValid значение true
686   Возвращает false
688 Возвращает true
```

<a id="sym-195089"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 694 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithVariantElement> & Element) const
```

AST · строки 694–716

```
696 Объявляет — TSharedPtr<IDatasmithVariantElement> PinnedElement = Element.Pin();
697 Если (!PinnedElement.IsValid())
699   Возвращает false
702 Объявляет — bool bIsValid = false;
703 Вызывает FDatasmithUElementsUtils::ForVariantElement<IDatasmithVariantElement>(SceneElement, [&](TSharedPtr<IDatasmithVariantElement> CurrentElement) { if (CurrentElement == PinnedElement) { bIsValid = true; // Stop iterating return false; } return true; })
715 Возвращает bIsValid
```

<a id="sym-195090"></a>

## UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00302

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 704 · function

```
UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00302(TSharedPtr<IDatasmithVariantElement> CurrentElement)
```

Лямбда AST · строки 704–713

```
703 Захват лямбды — [&]
705 Если (CurrentElement == PinnedElement)
707   Записывает в bIsValid значение true
710   Возвращает false
712 Возвращает true
```

<a id="sym-195091"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 718 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithVariantSetElement> & Element) const
```

AST · строки 718–740

```
720 Объявляет — TSharedPtr<IDatasmithVariantSetElement> PinnedElement = Element.Pin();
721 Если (!PinnedElement.IsValid())
723   Возвращает false
726 Объявляет — bool bIsValid = false;
727 Вызывает FDatasmithUElementsUtils::ForVariantElement<IDatasmithVariantSetElement>(SceneElement, [&](const TSharedPtr<IDatasmithVariantSetElement>& CurrentElement) { if (CurrentElement == PinnedElement) { bIsValid = true; // Stop iterating return false; } return true; })
739 Возвращает bIsValid
```

<a id="sym-195092"></a>

## UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00402

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 728 · function

```
UDatasmithSceneElementBase::IsElementValid::__anonbacc45f00402(const TSharedPtr<IDatasmithVariantSetElement>& CurrentElement)
```

Лямбда AST · строки 728–737

```
727 Захват лямбды — [&]
729 Если (CurrentElement == PinnedElement)
731   Записывает в bIsValid значение true
734   Возвращает false
736 Возвращает true
```

<a id="sym-195093"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 742 · function

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithLevelVariantSetsElement> & Element) const
```

Передаёт управление DATASMITHSCENE_ISELEMENTVALID с аргументами SceneElement->GetLevelVariantSetsCount, GetLevelVariantSets. Сам вызов записан как отдельная инструкция.

AST · строки 742–745

```
744 Вызывает DATASMITHSCENE_ISELEMENTVALID(SceneElement->GetLevelVariantSetsCount, GetLevelVariantSets)
```

<a id="sym-195094"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 750 · function

```
UDatasmithObjectElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithElement> & InElement)
```

AST · строки 750–818

```
752 Если (!InElement.IsValid())
754   Возвращает nullptr
757 Объявляет — UDatasmithObjectElement* Object = nullptr;
759 Если (InElement->IsA(EDatasmithElementType::Actor))
761   Записывает в Object значение FindOrAddActorElement(StaticCastSharedPtr<IDatasmithActorElement>(InElement))
763 Иначе
763   Если (InElement->IsA(EDatasmithElementType::Texture))
765     Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithTextureElement>(InElement))
767   Иначе
767     Если (InElement->IsA(EDatasmithElementType::BaseMaterial))
769       Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithBaseMaterialElement>(InElement))
771     Иначе
771       Если (InElement->IsA(EDatasmithElementType::MaterialId))
773         Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithMaterialIDElement>(InElement))
775       Иначе
775         Если (InElement->IsA(EDatasmithElementType::StaticMesh))
777           Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithMeshElement>(InElement))
779         Иначе
779           Если (InElement->IsA(EDatasmithElementType::PostProcess))
781             Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithPostProcessElement>(InElement))
783           Иначе
783             Если (InElement->IsA(EDatasmithElementType::MetaData))
785               Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithMetaDataElement>(InElement))
787             Иначе
787               Если (InElement->IsA(EDatasmithElementType::Variant))
789                 Объявляет — TSharedPtr<IDatasmithVariantElement> VariantElement = StaticCastSharedPtr<IDatasmithVariantElement>(InElement);
791                 Если (VariantElement->IsSubType(EDatasmithElementVariantSubType::PropertyCapture))
793                   Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithPropertyCaptureElement>(InElement))
795                 Иначе
795                   Если (VariantElement->IsSubType(EDatasmithElementVariantSubType::ObjectPropertyCapture))
797                     Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithObjectPropertyCaptureElement>(InElement))
799                   Иначе
799                     Если (VariantElement->IsSubType(EDatasmithElementVariantSubType::ActorBinding))
801                       Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithActorBindingElement>(InElement))
803                     Иначе
803                       Если (VariantElement->IsSubType(EDatasmithElementVariantSubType::Variant))
805                         Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithVariantElement>(InElement))
807                       Иначе
807                         Если (VariantElement->IsSubType(EDatasmithElementVariantSubType::VariantSet))
809                           Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithVariantSetElement>(InElement))
811                         Иначе
811                           Если (VariantElement->IsSubType(EDatasmithElementVariantSubType::LevelVariantSets))
813                             Записывает в Object значение FindOrAddElement(StaticCastSharedPtr<IDatasmithLevelVariantSetsElement>(InElement))
817 Возвращает Object
```

<a id="sym-195095"></a>

## UDatasmithSceneElementBase::FindOrAddActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 820 · function

```
UDatasmithActorElement * UDatasmithSceneElementBase::FindOrAddActorElement(const TSharedPtr<IDatasmithActorElement> & InElement)
```

AST · строки 820–843

```
822 Если (InElement->IsA(EDatasmithElementType::StaticMeshActor))
824   Объявляет — TSharedPtr<IDatasmithMeshActorElement> MeshActorElement = StaticCastSharedPtr<IDatasmithMeshActorElement>(InElement);
825   Возвращает FindOrAddElement(MeshActorElement)
827 Иначе
827   Если (InElement->IsA(EDatasmithElementType::Light))
829     Объявляет — TSharedPtr<IDatasmithLightActorElement> LightActorElement = StaticCastSharedPtr<IDatasmithLightActorElement>(InElement);
830     Возвращает FindOrAddElement(LightActorElement)
832   Иначе
832     Если (InElement->IsA(EDatasmithElementType::Camera))
834       Объявляет — TSharedPtr<IDatasmithCameraActorElement> CameraActorElement = StaticCastSharedPtr<IDatasmithCameraActorElement>(InElement);
835       Возвращает FindOrAddElement(CameraActorElement)
837     Иначе
837       Если (InElement->IsA(EDatasmithElementType::CustomActor))
839         Объявляет — TSharedPtr<IDatasmithCustomActorElement> CustomActorElement = StaticCastSharedPtr<IDatasmithCustomActorElement>(InElement);
840         Возвращает FindOrAddElement(CustomActorElement)
842 Возвращает nullptr
```

<a id="sym-195096"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 845 · function

```
UDatasmithBaseMaterialElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithBaseMaterialElement> & InElement)
```

AST · строки 845–851

```
847 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, Materials, InElement, [&](UDatasmithBaseMaterialElement* Element) { Element->SetDatasmithBaseMaterialElement(InElement); })
```

<a id="sym-195097"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00502

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 848 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00502(UDatasmithBaseMaterialElement* Element)
```

Лямбда AST · строки 848–850

```
847 Захват лямбды — [&]
849 Вызывает Element->SetDatasmithBaseMaterialElement(InElement)
```

<a id="sym-195098"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 853 · function

```
UDatasmithMaterialIDElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMaterialIDElement> & InElement)
```

AST · строки 853–859

```
855 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, MaterialIDs, InElement, [&](UDatasmithMaterialIDElement* Element) { Element->SetDatasmithMaterialIDElement(InElement); })
```

<a id="sym-195099"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00602

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 856 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00602(UDatasmithMaterialIDElement* Element)
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — [&]
857 Вызывает Element->SetDatasmithMaterialIDElement(InElement)
```

<a id="sym-195100"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 861 · function

```
UDatasmithMeshElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMeshElement> & InElement)
```

AST · строки 861–867

```
863 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, Meshes, InElement, [&](UDatasmithMeshElement* Element) { Element->SetDatasmithMeshElement(InElement); })
```

<a id="sym-195101"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00702

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 864 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00702(UDatasmithMeshElement* Element)
```

Лямбда AST · строки 864–866

```
863 Захват лямбды — [&]
865 Вызывает Element->SetDatasmithMeshElement(InElement)
```

<a id="sym-195102"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 869 · function

```
UDatasmithMeshActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMeshActorElement> & InElement)
```

AST · строки 869–875

```
871 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, MeshActors, InElement, [&](UDatasmithMeshActorElement* Element) { Element->SetDatasmithMeshActorElement(InElement); })
```

<a id="sym-195103"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00802

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 872 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00802(UDatasmithMeshActorElement* Element)
```

Лямбда AST · строки 872–874

```
871 Захват лямбды — [&]
873 Вызывает Element->SetDatasmithMeshActorElement(InElement)
```

<a id="sym-195104"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 877 · function

```
UDatasmithLightActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithLightActorElement> & InElement)
```

AST · строки 877–883

```
879 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, LightActors, InElement, [&](UDatasmithLightActorElement* Element) { Element->SetDatasmithLightActorElement(InElement); })
```

<a id="sym-195105"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00902

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 880 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00902(UDatasmithLightActorElement* Element)
```

Лямбда AST · строки 880–882

```
879 Захват лямбды — [&]
881 Вызывает Element->SetDatasmithLightActorElement(InElement)
```

<a id="sym-195106"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 885 · function

```
UDatasmithCameraActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithCameraActorElement> & InElement)
```

AST · строки 885–891

```
887 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, CameraActors, InElement, [&](UDatasmithCameraActorElement* Element) { Element->SetDatasmithCameraActorElement(InElement); })
```

<a id="sym-195107"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00a02

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 888 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00a02(UDatasmithCameraActorElement* Element)
```

Лямбда AST · строки 888–890

```
887 Захват лямбды — [&]
889 Вызывает Element->SetDatasmithCameraActorElement(InElement)
```

<a id="sym-195108"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 893 · function

```
UDatasmithPostProcessElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithPostProcessElement> & InElement)
```

AST · строки 893–899

```
895 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, PostProcesses, InElement, [&](UDatasmithPostProcessElement* Element) { Element->SetDatasmithPostProcessElement(InElement); })
```

<a id="sym-195109"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00b02

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 896 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00b02(UDatasmithPostProcessElement* Element)
```

Лямбда AST · строки 896–898

```
895 Захват лямбды — [&]
897 Вызывает Element->SetDatasmithPostProcessElement(InElement)
```

<a id="sym-195110"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 901 · function

```
UDatasmithTextureElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithTextureElement> & InElement)
```

AST · строки 901–907

```
903 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, Textures, InElement, [&](UDatasmithTextureElement* Element) { Element->SetDatasmithTextureElement(InElement); })
```

<a id="sym-195111"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00c02

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 904 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00c02(UDatasmithTextureElement* Element)
```

Лямбда AST · строки 904–906

```
903 Захват лямбды — [&]
905 Вызывает Element->SetDatasmithTextureElement(InElement)
```

<a id="sym-195112"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 909 · function

```
UDatasmithMetaDataElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMetaDataElement> & InElement)
```

AST · строки 909–915

```
911 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, MetaData, InElement, [&](UDatasmithMetaDataElement* Element) { Element->SetDatasmithMetaDataElement(InElement); })
```

<a id="sym-195113"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00d02

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 912 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00d02(UDatasmithMetaDataElement* Element)
```

Лямбда AST · строки 912–914

```
911 Захват лямбды — [&]
913 Вызывает Element->SetDatasmithMetaDataElement(InElement)
```

<a id="sym-195114"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 917 · function

```
UDatasmithCustomActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithCustomActorElement> & InElement)
```

AST · строки 917–923

```
919 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, CustomActors, InElement, [&](UDatasmithCustomActorElement* Element) { Element->SetDatasmithCustomActorElement(InElement); })
```

<a id="sym-195115"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00e02

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 920 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00e02(UDatasmithCustomActorElement* Element)
```

Лямбда AST · строки 920–922

```
919 Захват лямбды — [&]
921 Вызывает Element->SetDatasmithCustomActorElement(InElement)
```

<a id="sym-195116"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 925 · function

```
UDatasmithPropertyCaptureElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithPropertyCaptureElement> & InElement)
```

AST · строки 925–931

```
927 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, PropertyCaptures, InElement, [&](UDatasmithPropertyCaptureElement* Element) { Element->SetPropertyCaptureElement(InElement); })
```

<a id="sym-195117"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00f02

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 928 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f00f02(UDatasmithPropertyCaptureElement* Element)
```

Лямбда AST · строки 928–930

```
927 Захват лямбды — [&]
929 Вызывает Element->SetPropertyCaptureElement(InElement)
```

<a id="sym-195118"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 933 · function

```
UDatasmithObjectPropertyCaptureElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithObjectPropertyCaptureElement> & InElement)
```

AST · строки 933–939

```
935 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, ObjectPropertyCaptures, InElement, [&](UDatasmithObjectPropertyCaptureElement* Element) { Element->SetObjectPropertyCaptureElement(InElement); })
```

<a id="sym-195119"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01002

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 936 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01002(UDatasmithObjectPropertyCaptureElement* Element)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [&]
937 Вызывает Element->SetObjectPropertyCaptureElement(InElement)
```

<a id="sym-195120"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 941 · function

```
UDatasmithActorBindingElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithActorBindingElement> & InElement)
```

AST · строки 941–947

```
943 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, ActorBindings, InElement, [&](UDatasmithActorBindingElement* Element) { Element->SetActorBindingElement(InElement); })
```

<a id="sym-195121"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 944 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01102(UDatasmithActorBindingElement* Element)
```

Лямбда AST · строки 944–946

```
943 Захват лямбды — [&]
945 Вызывает Element->SetActorBindingElement(InElement)
```

<a id="sym-195122"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 949 · function

```
UDatasmithVariantElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithVariantElement> & InElement)
```

AST · строки 949–955

```
951 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, Variants, InElement, [&](UDatasmithVariantElement* Element) { Element->SetVariantElement(InElement); })
```

<a id="sym-195123"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 952 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01202(UDatasmithVariantElement* Element)
```

Лямбда AST · строки 952–954

```
951 Захват лямбды — [&]
953 Вызывает Element->SetVariantElement(InElement)
```

<a id="sym-195124"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 957 · function

```
UDatasmithVariantSetElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithVariantSetElement> & InElement)
```

AST · строки 957–963

```
959 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, VariantSets, InElement, [&](UDatasmithVariantSetElement* Element) { Element->SetVariantSetElement(InElement); })
```

<a id="sym-195125"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01302

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 960 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01302(UDatasmithVariantSetElement* Element)
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — [&]
961 Вызывает Element->SetVariantSetElement(InElement)
```

<a id="sym-195126"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 965 · function

```
UDatasmithLevelVariantSetsElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithLevelVariantSetsElement> & InElement)
```

AST · строки 965–971

```
967 Возвращает FDatasmithUElementsUtils::FindOrAddElement(this, LevelVariantSets, InElement, [&](UDatasmithLevelVariantSetsElement* Element) { Element->SetLevelVariantSetsElement(InElement); })
```

<a id="sym-195127"></a>

## UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01402

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 968 · function

```
UDatasmithSceneElementBase::FindOrAddElement::__anonbacc45f01402(UDatasmithLevelVariantSetsElement* Element)
```

Лямбда AST · строки 968–970

```
967 Захват лямбды — [&]
969 Вызывает Element->SetLevelVariantSetsElement(InElement)
```

<a id="sym-195128"></a>

## DatasmithSceneImpl::Reset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 976 · function

```
void DatasmithSceneImpl::Reset(T & Elements)
```

AST · строки 976–987

```
978 Перебор — for (auto& Itt : Elements)
980   Объявляет — auto& Element = Itt.Value;
981   Если (Element)
983     Вызывает Element->MarkAsGarbage()
986 Вызывает Elements.Reset()
```

<a id="sym-195129"></a>

## UDatasmithSceneElementBase::Reset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/ObjectElements/DatasmithUSceneElement.cpp, строка 990 · function

```
void UDatasmithSceneElementBase::Reset()
```

AST · строки 990–1006

```
992 Вызывает DatasmithSceneImpl::Reset(Materials)
993 Вызывает DatasmithSceneImpl::Reset(MaterialIDs)
994 Вызывает DatasmithSceneImpl::Reset(Meshes)
995 Вызывает DatasmithSceneImpl::Reset(MeshActors)
996 Вызывает DatasmithSceneImpl::Reset(LightActors)
997 Вызывает DatasmithSceneImpl::Reset(CameraActors)
998 Вызывает DatasmithSceneImpl::Reset(PostProcesses)
999 Вызывает DatasmithSceneImpl::Reset(Textures)
1000 Вызывает DatasmithSceneImpl::Reset(PropertyCaptures)
1001 Вызывает DatasmithSceneImpl::Reset(ObjectPropertyCaptures)
1002 Вызывает DatasmithSceneImpl::Reset(ActorBindings)
1003 Вызывает DatasmithSceneImpl::Reset(Variants)
1004 Вызывает DatasmithSceneImpl::Reset(VariantSets)
1005 Вызывает DatasmithSceneImpl::Reset(LevelVariantSets)
```

<a id="sym-195130"></a>

## DatasmithConsumerDetailsUtil::VerifyObjectName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 32 · function

```
bool DatasmithConsumerDetailsUtil::VerifyObjectName(const FString & ObjectName,FText & OutErrorMessage)
```

AST с фрагментами · строки 32–48

```
34 Если ( !FFileHelper::IsFilenameValidForSaving(ObjectName, OutErrorMessage) )
37   Возвращает false
41 Если ( !FName::IsValidXName( ObjectName, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage ) )
44   Возвращает false
47 Возвращает true
```

<a id="sym-195131"></a>

## DatasmithConsumerDetailsUtil::SConstrainedBox::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 54 · function

```
DatasmithConsumerDetailsUtil::SConstrainedBox::SLATE_BEGIN_ARGS(SConstrainedBox)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-195132"></a>

## DatasmithConsumerDetailsUtil::SConstrainedBox::SLATE_DEFAULT_SLOT

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 55 · function

```
DatasmithConsumerDetailsUtil::SConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 55–64

```
60 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-195133"></a>

## DatasmithConsumerDetailsUtil::SConstrainedBox::ComputeDesiredSize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 66 · function

```
FVector2D DatasmithConsumerDetailsUtil::SConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 66–72

```
69 Объявляет — const float MinWidthVal = 2000;
70 Объявляет — const FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
71 Возвращает FVector2D(FMath::Max(MinWidthVal, ChildSize.X), ChildSize.Y)
```

<a id="sym-195134"></a>

## DatasmithConsumerDetailsUtil::SFolderProperty::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 78 · function

```
DatasmithConsumerDetailsUtil::SFolderProperty::SLATE_BEGIN_ARGS(SFolderProperty)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-195135"></a>

## DatasmithConsumerDetailsUtil::SFolderProperty::Construct

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 82 · function

```
void DatasmithConsumerDetailsUtil::SFolderProperty::Construct(const FArguments & InArgs,UDatasmithConsumer * InConsumer)
```

AST · строки 82–121

```
84 Записывает в ConsumerPtr значение InConsumer
85 Записывает в bCommitting значение false
86 Записывает в bTextValid значение true
88 Объявляет — FSlateFontInfo FontInfo = IDetailLayoutBuilder::GetDetailFont();
90 Объявляет — TSharedRef<SWidget> BrowseButton = PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP( this, &SFolderProperty::OnBrowseContentFolder ) );
92 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 2.5f, 2.0f, 2.5f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(9.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(ContentFolderTextBox, SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .HintText(LOCTEXT("DataprepSlateHelper_ContentFolderHintText", "Set the content folder to save in")) .IsReadOnly(false) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &SFolderProperty::OnTextCommitted)) .OnTextChanged(FOnTextChanged::CreateSP(this, &SFolderProperty::OnTextChanged)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(EHorizontalAlignment::HAlign_Right) [ BrowseButton ] ] ]
120 Вызывает UpdateContentFolderText()
```

<a id="sym-195136"></a>

## DatasmithConsumerDetailsUtil::SFolderProperty::OnBrowseContentFolder

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 124 · function

```
void DatasmithConsumerDetailsUtil::SFolderProperty::OnBrowseContentFolder()
```

AST · строки 124–157

```
127 Если ( UDataprepContentConsumer* DataprepConsumer = ConsumerPtr.Get() )
129   Объявляет — FString Path = DataprepConsumer->GetTargetContentFolder();
130   Если ( Path.IsEmpty() )
132     Записывает в Path значение FPaths::GetPath( DataprepConsumer->GetOutermost()->GetPathName() )
134   Обновляет Path операцией += с TEXT("/")
136   Объявляет — TSharedRef<SDlgPickPath> PickContentPathDlg = SNew(SDlgPickPath) .Title(LOCTEXT("DataprepSlateHelper_ChooseImportRootContentPath", "Choose Location for importing the Datasmith content")) .DefaultPath(FText::FromString(Path));
141   Если ( PickContentPathDlg->ShowModal() == EAppReturnType::Ok )
143     Объявляет — FScopedTransaction Transaction( LOCTEXT("Consumer_SetTargetContentFolder", "Set Target Content Folder") );
145     Объявляет — FText ErrorReason;
146     Если ( DataprepConsumer->SetTargetContentFolder( PickContentPathDlg->GetPath().ToString(), ErrorReason ) )
148       Вызывает UpdateContentFolderText()
150     Иначе
152       Вызывает Transaction.Cancel()
153       Вызывает UE_LOGF( LogDatasmithImport, Error, "%ls", *ErrorReason.ToString() )
```

<a id="sym-195137"></a>

## DatasmithConsumerDetailsUtil::SFolderProperty::OnTextChanged

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 160 · function

```
void DatasmithConsumerDetailsUtil::SFolderProperty::OnTextChanged(const FText & InText)
```

AST с фрагментами · строки 160–250

```
162 Объявляет — FText OutErrorMessage = FText::GetEmpty();
163 Объявляет — FString FolderPath = InText.ToString();
166 Если ( FolderPath.Len() > 0 )
168   Если (FolderPath.StartsWith( TEXT("..")))
170     Записывает в OutErrorMessage значение LOCTEXT( "InvalidFolderName_RelativePath", "Relative path is not accepted." )
172   Иначе
174     Если ( FolderPath.StartsWith( TEXT("/Content") ) )
176       Записывает в FolderPath значение FolderPath.Replace( TEXT( "/Content" ), TEXT( "/Game" ) )
179     Если (FolderPath.Len() <= FPlatformMisc::GetMaxPathLength())
181       Если (FolderPath[FolderPath.Len() - 1] == L'/')
183         Вызывает FolderPath.LeftInline(FolderPath.Len() - 1, EAllowShrinking::No)
186       Если (FolderPath != TEXT( "/Game" ))
188         Объявляет — FString FolderName = FPaths::GetBaseFilename(FolderPath);
190         Если (VerifyObjectName(FolderName, OutErrorMessage))
192           Объявляет — const FString InvalidChars = INVALID_LONGPACKAGE_CHARACTERS TEXT("/[]");
195           Объявляет — FString Char;
196           Цикл — for( int32 CharIdx = 0; CharIdx < FolderName.Len(); ++CharIdx )
198             Записывает в Char значение FolderName.Mid(CharIdx, 1)
200             Если ( InvalidChars.Contains(*Char) )
202               Объявляет — FString ReadableInvalidChars = InvalidChars;
203               Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\r"), TEXT(""))
204               Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\n"), TEXT(""))
205               Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\t"), TEXT(""))
207               Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InvalidFolderName_InvalidCharacters", "A folder name may not contain any of the following characters: {0}"), FText::FromString(ReadableInvalidChars))
208               Выходит из ближайшего цикла или switch — break;
212           Если (OutErrorMessage.IsEmpty())
214             Если (FFileHelper::IsFilenameValidForSaving(FolderPath, OutErrorMessage))
216               Объявляет — FString PathOnDisk;
217               Если (FPackageName::TryConvertLongPackageNameToFilename(FolderPath, PathOnDisk))
220                 Если (PathOnDisk.Len() > FPlatformMisc::GetMaxPathLength() - 32/*MAX_CLASS_NAME_LENGTH*/)
223                   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFolderPathTooLong", "The full path for the folder is too deep, the maximum is '{0}'. Please choose a shorter name for the folder or create it in a shallower folder structure."), FText::AsNumber(FPlatformMisc::GetMaxPathLength() - 32/*MAX_CLASS_NAME_LENGTH*/))
226               Иначе
228                 Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFolderFailedDiskPath", "Folder path could not be converted to disk path: '{0}'"), FText::FromString(FolderPath))
235     Иначе
237       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("InvalidFolderName_TooLongForCooking", "Filename is too long ({0} characters); this may interfere with cooking for consoles. Unreal filenames should be no longer than {1} characters. Filename value: {2}" ), FText::AsNumber(FolderPath.Len()), FText::AsNumber(FPlatformMisc::GetMaxPathLength()), FText::FromString(FolderPath) )
242 Иначе
244   Записывает в OutErrorMessage значение LOCTEXT( "InvalidFolderName_IsTooShort", "Please provide a name for this folder." )
247 Записывает в bTextValid значение OutErrorMessage.IsEmpty()
249 Вызывает ContentFolderTextBox->SetError(OutErrorMessage)
```

<a id="sym-195138"></a>

## DatasmithConsumerDetailsUtil::SFolderProperty::UpdateContentFolderText

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 252 · function

```
void DatasmithConsumerDetailsUtil::SFolderProperty::UpdateContentFolderText()
```

AST · строки 252–275

```
254 Вызывает ContentFolderTextBox->SetError(FText::GetEmpty())
256 Если (UDataprepContentConsumer* Consumer = ConsumerPtr.Get())
258   Объявляет — FString TargetContentFolder( Consumer->GetTargetContentFolder() );
260   Если ( TargetContentFolder.IsEmpty() )
262     Записывает в TargetContentFolder значение TEXT("/Content")
264   Иначе
264     Если ( TargetContentFolder.StartsWith( TEXT( "/Game" ) ) )
266       Записывает в TargetContentFolder значение TargetContentFolder.Replace( TEXT( "/Game" ), TEXT( "/Content" ) )
269   Вызывает ContentFolderTextBox->SetText( FText::FromString( TargetContentFolder + TEXT( "/" ) ) )
271 Иначе
273   Вызывает ContentFolderTextBox->SetText( TAttribute<FText>() )
```

<a id="sym-195139"></a>

## DatasmithConsumerDetailsUtil::SFolderProperty::OnTextCommitted

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 277 · function

```
void DatasmithConsumerDetailsUtil::SFolderProperty::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 277–326

```
279 Если (bCommitting)
281   Завершает вызов без значения
284 Если (!bTextValid)
286   Вызывает UpdateContentFolderText()
287   Записывает в bTextValid значение true
288   Завершает вызов без значения
291 Если ( UDataprepContentConsumer* DataprepConsumer = ConsumerPtr.Get() )
293   Записывает в bCommitting значение true
295   Объявляет — FString NewContentFolder( NewText.ToString() );
298   Если ( NewContentFolder.StartsWith( TEXT("/Content") ) )
300     Записывает в NewContentFolder значение NewContentFolder.Replace( TEXT( "/Content" ), TEXT( "/Game" ) )
304   Если ( !NewContentFolder.IsEmpty() && NewContentFolder[ NewContentFolder.Len()-1 ] == TEXT('/') )
306     Записывает в NewContentFolder[ NewContentFolder.Len()-1 ] значение 0
307     Записывает в NewContentFolder значение NewContentFolder.LeftChop(1)
310   Если (NewContentFolder != DataprepConsumer->GetTargetContentFolder())
312     Объявляет — FScopedTransaction Transaction( LOCTEXT("Consumer_SetTargetContentFolder", "Set Target Content Folder") );
314     Объявляет — FText ErrorReason;
315     Если ( !DataprepConsumer->SetTargetContentFolder( NewContentFolder, ErrorReason ) )
317       Вызывает Transaction.Cancel()
318       Вызывает UE_LOGF( LogDatasmithImport, Error, "%ls", *ErrorReason.ToString() )
321     Вызывает UpdateContentFolderText()
324   Записывает в bCommitting значение false
```

<a id="sym-195140"></a>

## DatasmithConsumerDetailsUtil::SLevelProperty::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 340 · function

```
DatasmithConsumerDetailsUtil::SLevelProperty::SLATE_BEGIN_ARGS(SLevelProperty)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-195141"></a>

## DatasmithConsumerDetailsUtil::SLevelProperty::Construct

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 344 · function

```
void DatasmithConsumerDetailsUtil::SLevelProperty::Construct(const FArguments & InArgs,UDatasmithConsumer * InConsumer)
```

AST · строки 344–370

```
346 Записывает в ConsumerPtr значение InConsumer
347 Записывает в bCommitting значение false
348 Записывает в bTextValid значение true
350 Объявляет — FSlateFontInfo FontInfo = IDetailLayoutBuilder::GetDetailFont();
352 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) .Padding(5.0f, 2.5f, 2.0f, 2.5f) [ SAssignNew(LevelTextBox, SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .HintText(LOCTEXT("DataprepLevelProperty_HintText", "Set the name of the level to save in")) .IsReadOnly(false) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &SLevelProperty::OnTextCommitted)) .OnTextChanged(FOnTextChanged::CreateSP(this, &SLevelProperty::OnTextChanged)) ] ]
369 Вызывает UpdateLevelText()
```

<a id="sym-195142"></a>

## DatasmithConsumerDetailsUtil::SLevelProperty::UpdateLevelText

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 373 · function

```
void DatasmithConsumerDetailsUtil::SLevelProperty::UpdateLevelText()
```

AST · строки 373–385

```
375 Вызывает LevelTextBox->SetError(FText::GetEmpty())
377 Если (UDatasmithConsumer* Consumer = ConsumerPtr.Get())
379   Вызывает LevelTextBox->SetText( FText::FromString( Consumer->GetLevelName() ) )
381 Иначе
383   Вызывает LevelTextBox->SetText( TAttribute<FText>() )
```

<a id="sym-195143"></a>

## DatasmithConsumerDetailsUtil::SLevelProperty::OnTextChanged

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 387 · function

```
void DatasmithConsumerDetailsUtil::SLevelProperty::OnTextChanged(const FText & InText)
```

AST · строки 387–406

```
389 Объявляет — const FString NewLevelName = InText.ToString();
391 Объявляет — FText OutErrorMessage = FText::GetEmpty();
393 Объявляет — int32 Index;
394 Если (NewLevelName.FindChar(L'/', Index))
396   Записывает в OutErrorMessage значение LOCTEXT( "InvalidLevelName_RelativePath", "Path or relative path is not accepted." )
398 Иначе
400   Вызывает VerifyObjectName(NewLevelName, OutErrorMessage)
403 Записывает в bTextValid значение OutErrorMessage.IsEmpty()
405 Вызывает LevelTextBox->SetError(OutErrorMessage)
```

<a id="sym-195144"></a>

## DatasmithConsumerDetailsUtil::SLevelProperty::OnTextCommitted

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 408 · function

```
void DatasmithConsumerDetailsUtil::SLevelProperty::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 408–445

```
410 Если (bCommitting)
412   Завершает вызов без значения
415 Если (!bTextValid)
417   Вызывает UpdateLevelText()
418   Записывает в bTextValid значение true
419   Завершает вызов без значения
422 Если ( UDatasmithConsumer* DataprepConsumer = ConsumerPtr.Get() )
424   Записывает в bCommitting значение true
426   Объявляет — const FString NewLevelName = NewText.ToString();
428   Если (NewLevelName != DataprepConsumer->GetLevelName())
430     Объявляет — FScopedTransaction Transaction( LOCTEXT("Consumer_SetLevelName", "Set Output Level") );
432     Объявляет — FText OutReason;
433     Если ( !DataprepConsumer->SetLevelName( NewLevelName, OutReason ) )
435       Вызывает Transaction.Cancel()
437       Вызывает UE_LOGF( LogDatasmithImport, Error, "Cannot create a level named %ls - %ls", *NewLevelName, *OutReason.ToString() )
440     Вызывает UpdateLevelText()
443   Записывает в bCommitting значение false
```

<a id="sym-195145"></a>

## FDatasmithConsumerDetails::CustomizeDetails

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.cpp, строка 457 · function

```
void FDatasmithConsumerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 457–517

```
459 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
460 Вызывает DetailBuilder.GetObjectsBeingCustomized( Objects )
461 Вызывает check( Objects.Num() > 0 )
463 Объявляет — UDatasmithConsumer* Consumer = Cast< UDatasmithConsumer >(Objects[0].Get());
464 Вызывает check( Consumer )
467 Объявляет — IDetailCategoryBuilder& ImportSettingsCategoryBuilder = DetailBuilder.EditCategory( NAME_None, FText::GetEmpty(), ECategoryPriority::Important );
469 Объявляет — TSharedRef<IPropertyHandle> TargetFolderHandle = DetailBuilder.GetProperty( TEXT("TargetContentFolder"), UDataprepContentConsumer::StaticClass() );
470 Вызывает TargetFolderHandle->MarkHiddenByCustomization()
472 Объявляет — TSharedRef<IPropertyHandle> LevelNameHandle = DetailBuilder.GetProperty( TEXT("LevelName"), UDataprepContentConsumer::StaticClass() );
473 Вызывает LevelNameHandle->MarkHiddenByCustomization()
475 Объявляет — TSharedRef<IPropertyHandle> LevelPathHandle = DetailBuilder.GetProperty( TEXT("OutputLevelPath"), UDatasmithConsumer::StaticClass() );
476 Вызывает LevelPathHandle->MarkHiddenByCustomization()
479 Объявляет — using namespace DatasmithConsumerDetailsUtil;
481 Объявляет — FText PropertyName = FText::FromString( TEXT( "Folder" ) );
482 Объявляет — FDetailWidgetRow& CustomRow = ImportSettingsCategoryBuilder.AddCustomRow( PropertyName );
484 Операция — CustomRow.NameContent() [ SNew( STextBlock ) .Text( PropertyName ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
491 Операция — CustomRow.ValueContent() .MinDesiredWidth( 2000.0f ) [ SNew( SFolderProperty, Consumer ) ]
499 Объявляет — using namespace DatasmithConsumerDetailsUtil;
501 Объявляет — FText PropertyName = FText::FromString( TEXT( "Level Name" ) );
502 Объявляет — FDetailWidgetRow& CustomRow = ImportSettingsCategoryBuilder.AddCustomRow( PropertyName );
504 Операция — CustomRow.NameContent() [ SNew( STextBlock ) .Text( PropertyName ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
511 Операция — CustomRow.ValueContent() .MinDesiredWidth( 2000.0f ) [ SNew( SLevelProperty, Consumer ) ]
```

<a id="sym-195146"></a>

## FDatasmithConsumerDetails::MakeDetails

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.h, строка 15 · function

```
TSharedRef<IDetailCustomization> FDatasmithConsumerDetails::MakeDetails()
```

AST · строки 15–15

```
15 Возвращает MakeShared<FDatasmithConsumerDetails>()
```

<a id="sym-195147"></a>

## FDatasmithConsumerDetails::CustomizeDetails

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithConsumerDetails.h, строка 18 · prototype

```
void FDatasmithConsumerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0196.md#sym-195145)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-195148"></a>

## Datasmith::DisplayOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithDisplayHelper.cpp, строка 16 · function

```
FDisplayResult Datasmith::DisplayOptions(const TArray<TStrongObjectPtr<UObject>> & Options,const FDisplayParameters & Parameters)
```

AST · строки 16–25

```
18 Объявляет — TArray<UObject*> ImportOptions;
19 Перебор — for (const auto& OptionObject : Options)
21   Вызывает ImportOptions.Add(OptionObject.Get())
24 Возвращает DisplayOptions(ImportOptions, Parameters)
```

<a id="sym-195149"></a>

## Datasmith::DisplayOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithDisplayHelper.cpp, строка 27 · function

```
FDisplayResult Datasmith::DisplayOptions(const TArray<UObject * > & Options,const FDisplayParameters & Parameters)
```

AST · строки 27–66

```
29 Объявляет — TSharedPtr<SWindow> ParentWindow;
31 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
33   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
34   Записывает в ParentWindow значение MainFrame.GetParentWindow()
37 Объявляет — const FText& Title = !Parameters.WindowTitle.IsEmpty() ? Parameters.WindowTitle : LOCTEXT("DatasmithOptionWindow_DefaultTitle", "Datasmith Options");
38 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(Title) .SizingRule(ESizingRule::Autosized);
42 Объявляет — TSharedPtr<SDatasmithOptionsWindow> OptionsWindow;
43 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SDatasmithOptionsWindow) .ImportOptions(Options) .WidgetWindow(Window) .FileNameText(Parameters.FileLabel) .FilePathText(Parameters.FileTooltip) .PackagePathText(Parameters.PackageLabel) .ProceedButtonLabel(Parameters.ProceedButtonLabel) .ProceedButtonTooltip(Parameters.ProceedButtonTooltip) .CancelButtonLabel(Parameters.CancelButtonLabel) .CancelButtonTooltip(Parameters.CancelButtonTooltip) .bAskForSameOption(Parameters.bAskForSameOption) .MinDetailHeight(Parameters.MinDetailHeight) .MinDetailWidth(Parameters.MinDetailWidth) )
60 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
62 Объявляет — FDisplayResult Result;
63 Записывает в Result.bValidated значение OptionsWindow->ShouldImport()
64 Записывает в Result.bUseSameOption значение Parameters.bAskForSameOption && OptionsWindow->UseSameOptions()
65 Возвращает Result
```

<a id="sym-195150"></a>

## Datasmith::DisplayOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithDisplayHelper.cpp, строка 68 · function

```
FDisplayResult Datasmith::DisplayOptions(const TStrongObjectPtr<UObject> & Options,const FDisplayParameters & Parameters)
```

Возвращает результат DisplayOptions с аргументами TArray<TStrongObjectPtr<UObject>>{Options}, Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает DisplayOptions(TArray<TStrongObjectPtr<UObject>>{Options}, Parameters)
```

<a id="sym-195151"></a>

## SDatasmithOptionsWindow::Construct

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 25 · function

```
void SDatasmithOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 25–163

```
27 Записывает в ImportOptions значение InArgs._ImportOptions
28 Записывает в Window значение InArgs._WidgetWindow
29 Записывает в bShouldProceed значение false
30 Записывает в bUseSameOptions значение true
32 Объявляет — TSharedPtr<SBox> DetailsViewBox;
33 Объявляет — FText VersionText(FText::Format(LOCTEXT("DatasmithOptionWindow_Version", " Version   {0}"), FText::FromString(FDatasmithUtils::GetEnterpriseVersionAsString())));
35 Объявляет — TSharedRef< SCompoundWidget > WarningWidget = ConstructWarningWidget( InArgs._FileFormatVersion, InArgs._FileSDKVersion );
37 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 10) .AutoHeight() [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(InArgs._FileNameText) .ToolTipText(InArgs._FilePathText) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Visibility(InArgs._PackagePathText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) .Text(InArgs._PackagePathText) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(DetailsViewBox, SBox) .MinDesiredHeight(InArgs._MinDetailHeight) .MinDesiredWidth(InArgs._MinDetailWidth) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) .HAlign(HAlign_Fill) [ WarningWidget ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew( SCheckBox ) .Visibility(InArgs._bAskForSameOption ? EVisibility::Visible : EVisibility::Collapsed) .IsChecked(bUseSameOptions ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SDatasmithOptionsWindow::OnSameOptionToggle) .Padding(5) [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(LOCTEXT("DatasmithOptionWindow_SameOption", "Use those options for all elements")) ] ] + SVerticalBox::Slot() .Padding(0, 3) .AutoHeight() [ SNew(SUniformGridPanel) .SlotPadding(0) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Left) [ SNew(SUniformGridPanel) .SlotPadding(5) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Left) [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(VersionText) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Left) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Help")) .OnMouseButtonDown(this, &SDatasmithOptionsWindow::OnHelp) ] ] ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5, 0) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(InArgs._ProceedButtonLabel) .ToolTipText(InArgs._ProceedButtonTooltip) .OnClicked(this, &SDatasmithOptionsWindow::OnProceed) ] + SHorizontalBox::Slot() .Padding(5, 0) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(InArgs._CancelButtonLabel) .ToolTipText(InArgs._CancelButtonTooltip) .OnClicked(this, &SDatasmithOptionsWindow::OnCancel) ] ] ] ]
153 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
154 Объявляет — FDetailsViewArgs DetailsViewArgs;
155 Записывает в DetailsViewArgs.bAllowSearch значение false
156 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
157 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
158 Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
160 Вызывает DetailsViewBox->SetContent(DetailsView.ToSharedRef())
162 Вызывает DetailsView->SetObjects(ImportOptions)
```

<a id="sym-195152"></a>

## SDatasmithOptionsWindow::OnSameOptionToggle

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 165 · function

```
void SDatasmithOptionsWindow::OnSameOptionToggle(ECheckBoxState InCheckState)
```

AST · строки 165–168

```
167 Записывает в bUseSameOptions значение InCheckState == ECheckBoxState::Checked
```

<a id="sym-195153"></a>

## SDatasmithOptionsWindow::OnHelp

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 170 · function

```
FReply SDatasmithOptionsWindow::OnHelp(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 170–174

```
172 Вызывает FPlatformProcess::LaunchURL( *GetDocumentationURL(), nullptr, nullptr )
173 Возвращает FReply::Handled()
```

<a id="sym-195154"></a>

## SDatasmithOptionsWindow::ConstructWarningWidget

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 176 · function

```
TSharedRef<SCompoundWidget> SDatasmithOptionsWindow::ConstructWarningWidget(float FileVersion,FText FileSDKVersion)
```

AST · строки 176–237

```
178 Объявляет — const bool bIsOlder = FileVersion > 0.f && FileVersion < FDatasmithUtils::GetDatasmithFormatVersionAsFloat();
179 Объявляет — const bool bIsNewer = FileVersion > 0.f && FileVersion > FDatasmithUtils::GetDatasmithFormatVersionAsFloat();
180 Объявляет — const bool bIsIncompatible = FileVersion > 0.f && FMath::FloorToInt( FileVersion ) != FMath::FloorToInt( FDatasmithUtils::GetDatasmithFormatVersionAsFloat() );
182 Объявляет — const bool bIsError = bIsNewer || bIsIncompatible;
183 Объявляет — const bool bIsWarning = !bIsError && bIsOlder;
185 Объявляет — FText UpdateText;
187 Если ( bIsNewer )
189   Записывает в UpdateText значение FText::Format( LOCTEXT( "UpdateVersion_UnrealStudio", "For best results, install Unreal Studio version {0} or later." ), FileSDKVersion )
191 Иначе
193   Записывает в UpdateText значение LOCTEXT( "UpdateVersion_Datasmith", "For best results, update your Datasmith exporter plugin if possible." )
196 Объявляет — FText WarningText( FText::Format( LOCTEXT( "VersionWarning", "The selected file was created with a version of a Datasmith exporter ({0})\nthat doesn't match your Unreal Engine version ({1}).\n{2}" ), FileSDKVersion, FText::FromString( FDatasmithUtils::GetEnterpriseVersionAsString() ), UpdateText ) );
202 Объявляет — FLinearColor MessageColor = bIsError ? FLinearColor::Red : FLinearColor::Yellow;
203 Объявляет — FString IconName = TEXT("NotificationList.DefaultMessage");
205 Объявляет — TSharedRef< SCompoundWidget > WarningWidget = SNew(SBorder) .BorderBackgroundColor( MessageColor ) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) .Padding(5) .HAlign(HAlign_Left) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(*IconName)) ] ] + SGridPanel::Slot(1, 0) .Padding(5) .HAlign(HAlign_Left) [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(WarningText) ] ];
234 Вызывает WarningWidget->SetVisibility( ( bIsError || bIsWarning ) ? EVisibility::Visible : EVisibility::Collapsed )
236 Возвращает WarningWidget
```

<a id="sym-195155"></a>

## FDatasmithImportOptionHelpURLTestHelper::FDatasmithImportOptionHelpURLTestHelper

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 247 · function

```
FDatasmithImportOptionHelpURLTestHelper::FDatasmithImportOptionHelpURLTestHelper(FDatasmithImportOptionHelpURLTest * InOptionHelpURLTest,const FString & InURL)
```

AST · строки 247–250

```
248 Инициализирует — : OptionHelpURLTest(InOptionHelpURLTest) , URLToValidate(InURL)
250 Пустое тело функции.
```

<a id="sym-195156"></a>

## FDatasmithImportOptionHelpURLTestHelper::SendHttpRequest

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 255 · prototype

```
bool FDatasmithImportOptionHelpURLTestHelper::SendHttpRequest()
```

[Разбор связанной реализации](symbols-0196.md#sym-195159)

Комментарий исходника

```
Send an asynchronous http request to the URLToValidate and validate that the http response is Ok(200)
```

<a id="sym-195157"></a>

## FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 260 · prototype

```
void FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult(const TSharedPtr<FDatasmithImportOptionHelpURLTestHelper,ESPMode::ThreadSafe> & HelperPtr)
```

[Разбор связанной реализации](symbols-0196.md#sym-195161)

Комментарий исходника

```
Evaluate if the HttpRequest has completed at regular interval, until it completes or reach MaxTimeoutDelay.
```

<a id="sym-195158"></a>

## FDatasmithImportOptionHelpURLTest::RunTest

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 275 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDatasmithImportOptionHelpURLTest,"Editor.Import.Datasmith.Validate Documentation URL",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDatasmithImportOptionHelpURLTest::RunTest(const FString & Parameters)
```

AST · строки 275–290

```
277 Объявляет — TSharedPtr<FDatasmithImportOptionHelpURLTestHelper, ESPMode::ThreadSafe> URLTestHelper = MakeShared<FDatasmithImportOptionHelpURLTestHelper, ESPMode::ThreadSafe>(this, SDatasmithOptionsWindow::GetDocumentationURL());
278 Записывает в URLTestHelper->OptionHelpURLTest значение this
280 Если (!URLTestHelper->SendHttpRequest())
282   Вызывает AddError(FString::Printf(TEXT("Could not send Http request to validate datasmith documentation URL: %s"), *SDatasmithOptionsWindow::GetDocumentationURL()))
283   Возвращает false
285 Иначе
287   Вызывает FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult(URLTestHelper)
288   Возвращает true
```

<a id="sym-195159"></a>

## FDatasmithImportOptionHelpURLTestHelper::SendHttpRequest

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 292 · function

```
bool FDatasmithImportOptionHelpURLTestHelper::SendHttpRequest()
```

AST · строки 292–312

```
294 Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
295 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = HttpModule.CreateRequest();
296 Вызывает HttpRequest->SetVerb(TEXT("GET"))
297 Вызывает HttpRequest->SetURL(URLToValidate)
298 Вызывает HttpRequest->SetHeader(TEXT("Accept"), TEXT("*/*"))
299 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([this](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully) { if (bConnectedSuccessfully) { bHttpRequestHasValidURL = Response->GetResponseCode() == EHttpResponseCodes::Ok; } bHttpRequestCompleted = true; })
308 Объявляет — TOptional<float> RequestTimeout = HttpRequest->GetTimeout();
309 Записывает в MaxTimeoutDelay значение RequestTimeout.IsSet() ? RequestTimeout.GetValue() : HttpModule.GetHttpActivityTimeout()
311 Возвращает HttpRequest->ProcessRequest()
```

<a id="sym-195160"></a>

## FDatasmithImportOptionHelpURLTestHelper::SendHttpRequest::__anon60daedac0102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 300 · function

```
FDatasmithImportOptionHelpURLTestHelper::SendHttpRequest::__anon60daedac0102(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bConnectedSuccessfully)
```

Лямбда AST · строки 300–306

```
299 Захват лямбды — [this]
301 Если (bConnectedSuccessfully)
303   Записывает в bHttpRequestHasValidURL значение Response->GetResponseCode() == EHttpResponseCodes::Ok
305 Записывает в bHttpRequestCompleted значение true
```

<a id="sym-195161"></a>

## FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 314 · function

```
void FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult(const TSharedPtr<FDatasmithImportOptionHelpURLTestHelper,ESPMode::ThreadSafe> & HelperPtr)
```

AST · строки 314–332

```
316 Объявляет — const float TotalWaitTime = HelperPtr->NumberOfTries * HelperPtr->CommandDelay;
317 Если (!HelperPtr->bHttpRequestCompleted && TotalWaitTime < HelperPtr->MaxTimeoutDelay)
321   Вызывает HelperPtr->OptionHelpURLTest->AddCommand(new FDelayedFunctionLatentCommand([HelperPtr]() { FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult(HelperPtr); }, HelperPtr->CommandDelay))
326 Иначе
326   Если (!(HelperPtr->bHttpRequestCompleted && HelperPtr->bHttpRequestHasValidURL))
328     Вызывает HelperPtr->OptionHelpURLTest->AddError(FString::Printf(TEXT("Http request could not reach datasmith documentation URL, link might be outdated: %s"), *HelperPtr->URLToValidate))
331 Операция — HelperPtr->NumberOfTries++
```

<a id="sym-195162"></a>

## FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult::__anon60daedac0202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithImportOptionsWindow.cpp, строка 322 · function

```
FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult::__anon60daedac0202()
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [HelperPtr]
323 Вызывает FDatasmithImportOptionHelpURLTestHelper::EvaluateHttpRequestResult(HelperPtr)
```

<a id="sym-195163"></a>

## FDatasmithStyle::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 11 · function

```
void FDatasmithStyle::Initialize()
```

AST · строки 11–18

```
13 Если (!DatasmithStyleInstance.IsValid())
15   Записывает в DatasmithStyleInstance значение Create()
16   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*DatasmithStyleInstance)
```

<a id="sym-195164"></a>

## FDatasmithStyle::Shutdown

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 20 · function

```
void FDatasmithStyle::Shutdown()
```

AST · строки 20–27

```
22 Если (DatasmithStyleInstance.IsValid())
24   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*DatasmithStyleInstance)
25   Вызывает DatasmithStyleInstance.Reset()
```

<a id="sym-195165"></a>

## FDatasmithStyle::GetStyleSetName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 29 · function

```
FName FDatasmithStyle::GetStyleSetName()
```

AST · строки 29–33

```
31 Объявляет — static FName StyleSetName(TEXT("DatasmithStyle"));
32 Возвращает StyleSetName
```

<a id="sym-195166"></a>

## FDatasmithStyle::GetContextName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 35 · function

```
FName FDatasmithStyle::GetContextName()
```

AST · строки 35–39

```
37 Объявляет — static FName ContextName(TEXT("Datasmith"));
38 Возвращает ContextName
```

<a id="sym-195167"></a>

## FDatasmithStyle::Create

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 46 · function

```
TUniquePtr<FSlateStyleSet> FDatasmithStyle::Create()
```

AST · строки 46–51

```
48 Объявляет — TUniquePtr< FSlateStyleSet > Style = MakeUnique<FSlateStyleSet>(GetStyleSetName());
49 Вызывает Style->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Enterprise"))
50 Возвращает Style
```

<a id="sym-195168"></a>

## FDatasmithStyle::SetIcon

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 53 · function

```
void FDatasmithStyle::SetIcon(const FString & StyleName,const FString & ResourcePath)
```

AST · строки 53–65

```
55 Объявляет — FSlateStyleSet* Style = DatasmithStyleInstance.Get();
57 Объявляет — FString Name(GetContextName().ToString());
58 Записывает в Name значение Name + "." + StyleName
59 Вызывает Style->Set(*Name, new IMAGE_BRUSH(ResourcePath, Icon40x40))
61 Обновляет Name операцией += с ".Small"
62 Вызывает Style->Set(*Name, new IMAGE_BRUSH(ResourcePath, Icon20x20))
64 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-195169"></a>

## FDatasmithStyle::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UI/DatasmithStyle.cpp, строка 69 · function

```
const ISlateStyle & FDatasmithStyle::Get()
```

Границы Ctags · строки 69–73

```
71 Вызывает check(DatasmithStyleInstance)
72 Возвращает *DatasmithStyleInstance
```

<a id="sym-195170"></a>

## UUVGenerationFlattenMappingOperation::OnExecution_Implementation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.cpp, строка 16 · function

```
void UUVGenerationFlattenMappingOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST с фрагментами · строки 16–96

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUVGenerationFlattenMappingOperation::OnExecution_Implementation)
20 Объявляет — TSet<UStaticMesh*> StaticMeshes;
22 Перебор — for (UObject* Object : InContext.Objects)
24   Если (AActor* Actor = Cast<AActor>(Object))
26     Если (!IsValidChecked(Actor) || Actor->IsUnreachable())
28       Переходит к следующей итерации — continue;
31     Объявляет — TInlineComponentArray<UStaticMeshComponent*> ComponentArray;
32     Вызывает Actor->GetComponents(ComponentArray)
33     Перебор — for (UStaticMeshComponent* MeshComponent : ComponentArray)
35       Если (UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh())
37         Вызывает StaticMeshes.Add(StaticMesh)
41   Иначе
41     Если (UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(Object))
43       Если (UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh())
45         Вызывает StaticMeshes.Add(StaticMesh)
48     Иначе
48       Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
50         Вызывает StaticMeshes.Add(StaticMesh)
55 Объявляет — auto Compute = [&](UStaticMesh* StaticMesh) { for (int32 LodIndex = 0; LodIndex < StaticMesh->GetNumSourceModels(); ++LodIndex) { if (!StaticMesh->IsMeshDescriptionValid(LodIndex)) { continue; } int32 TargetChannel = UVChannel; if (ChannelSelection == EUnwrappedUVDatasmithOperationChannelSelection::FirstEmptyChannel) { TargetChannel = UVGenerationUtils::GetNextOpenUVChannel(StaticMesh, LodIndex); if (TargetChannel < 0) { continue; } } FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(LodIndex).BuildSettings; FMeshDescription& MeshDescription = *StaticMesh->GetMeshDescription(LodIndex); UUVGenerationFlattenMapping::GenerateUVs(MeshDescription, TargetChannel, BuildSettings.bRemoveDegenerates, AngleThreshold); } };
82 Объявляет — TArray<UStaticMesh*> StaticMeshArray(StaticMeshes.Array());
83 Вызывает Algo::SortBy( StaticMeshArray, [](const UStaticMesh* Mesh) { return Mesh->IsMeshDescriptionValid(0) ? Mesh->GetMeshDescription(0)->Vertices().Num() : 0; }, TGreater<>() )
89 Вызывает ParallelFor(StaticMeshArray.Num(), [&](int32 Index) { Compute(StaticMeshArray[Index]); }, EParallelForFlags::Unbalanced )
```

<a id="sym-195171"></a>

## UUVGenerationFlattenMappingOperation::OnExecution_Implementation::__anonf0ab42050102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.cpp, строка 56 · function

```
UUVGenerationFlattenMappingOperation::OnExecution_Implementation::__anonf0ab42050102(UStaticMesh* StaticMesh)
```

Лямбда AST · строки 56–79

```
55 Захват лямбды — [&]
57 Цикл — for (int32 LodIndex = 0; LodIndex < StaticMesh->GetNumSourceModels(); ++LodIndex)
59   Если (!StaticMesh->IsMeshDescriptionValid(LodIndex))
61     Переходит к следующей итерации — continue;
64   Объявляет — int32 TargetChannel = UVChannel;
65   Если (ChannelSelection == EUnwrappedUVDatasmithOperationChannelSelection::FirstEmptyChannel)
67     Записывает в TargetChannel значение UVGenerationUtils::GetNextOpenUVChannel(StaticMesh, LodIndex)
68     Если (TargetChannel < 0)
70       Переходит к следующей итерации — continue;
74   Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(LodIndex).BuildSettings;
75   Объявляет — FMeshDescription& MeshDescription = *StaticMesh->GetMeshDescription(LodIndex);
77   Вызывает UUVGenerationFlattenMapping::GenerateUVs(MeshDescription, TargetChannel, BuildSettings.bRemoveDegenerates, AngleThreshold)
```

<a id="sym-195172"></a>

## UUVGenerationFlattenMappingOperation::OnExecution_Implementation::__anonf0ab42050202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.cpp, строка 85 · function

```
UUVGenerationFlattenMappingOperation::OnExecution_Implementation::__anonf0ab42050202(const UStaticMesh* Mesh)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — []
85 Возвращает Mesh->IsMeshDescriptionValid(0) ? Mesh->GetMeshDescription(0)->Vertices().Num() : 0
```

<a id="sym-195173"></a>

## UUVGenerationFlattenMappingOperation::OnExecution_Implementation::__anonf0ab42050302

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.cpp, строка 91 · function

```
UUVGenerationFlattenMappingOperation::OnExecution_Implementation::__anonf0ab42050302(int32 Index)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&]
92 Вызывает Compute(StaticMeshArray[Index])
```

<a id="sym-195174"></a>

## UUVGenerationFlattenMappingOperation::UUVGenerationFlattenMappingOperation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.h, строка 22 · function

```
UUVGenerationFlattenMappingOperation::UUVGenerationFlattenMappingOperation()
```

AST · строки 22–27

```
23 Инициализирует — : ChannelSelection(EUnwrappedUVDatasmithOperationChannelSelection::FirstEmptyChannel), UVChannel(0), AngleThreshold(66.f)
26 Пустое тело функции.
```

<a id="sym-195175"></a>

## UUVGenerationFlattenMappingOperation::GetCategory_Implementation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.h, строка 41 · function

```
FText UUVGenerationFlattenMappingOperation::GetCategory_Implementation() const
```

AST · строки 41–44

```
43 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-195176"></a>

## UUVGenerationFlattenMappingOperation::OnExecution_Implementation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationDataprepOperation.h, строка 47 · prototype

```
void UUVGenerationFlattenMappingOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0196.md#sym-195170)

<a id="sym-195177"></a>

## FUVGenerationFlattenMappingInternal::GetFacesFrom

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 47 · prototype

```
TArray<FaceStruct> FUVGenerationFlattenMappingInternal::GetFacesFrom(FMeshDescription & InMesh,const TArray<int32> & OverlappingCorners={})
```

Реализация для этой записи пока не установлена.

<a id="sym-195178"></a>

## FUVGenerationFlattenMappingInternal::CalculateUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 48 · prototype

```
void FUVGenerationFlattenMappingInternal::CalculateUVs(TArray<FaceStruct> & FlattenFaces,int32 VertexNum,float AngleThreshold,float AreaWeight)
```

[Разбор связанной реализации](symbols-0196.md#sym-195209)

<a id="sym-195179"></a>

## FUVGenerationFlattenMappingInternal::GetUVIslands

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 51 · prototype

```
void FUVGenerationFlattenMappingInternal::GetUVIslands(const TArray<TArray<FaceStruct * >> & FaceGroups,const TArray<int32> & EdgeInUse,TArray<TArray<FaceStruct * >> & IslandsOfFaces)
```

[Разбор связанной реализации](symbols-0196.md#sym-195196)

<a id="sym-195180"></a>

## FUVGenerationFlattenMappingInternal::BoundsOfIsland

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 52 · prototype

```
void FUVGenerationFlattenMappingInternal::BoundsOfIsland(TArray<FaceStruct * > & Faces,double & MinX,double & MinY,double & MaxX,double & MaxY)
```

[Разбор связанной реализации](symbols-0196.md#sym-195197)

<a id="sym-195181"></a>

## FUVGenerationFlattenMappingInternal::GetIslandSizes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 53 · prototype

```
void FUVGenerationFlattenMappingInternal::GetIslandSizes(TArray<TArray<FaceStruct * >> & IslandsOfFaces,double & MaxWidth,double & MaxHeight,TArray<FVector4> & IslandsBoundingBoxes)
```

[Разбор связанной реализации](symbols-0196.md#sym-195198)

<a id="sym-195182"></a>

## FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 56 · prototype

```
void FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes(TArray<TArray<FaceStruct * >> & IslandsOfFaces)
```

[Разбор связанной реализации](symbols-0196.md#sym-195199)

Комментарий исходника

```
Rotate each island so that its UVs are mostly axis aligned
```

<a id="sym-195183"></a>

## FUVGenerationFlattenMappingInternal::ExpandIslands

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 57 · prototype

```
void FUVGenerationFlattenMappingInternal::ExpandIslands(TArray<TArray<FaceStruct * >> & IslandsOfFaces)
```

[Разбор связанной реализации](symbols-0196.md#sym-195202)

<a id="sym-195184"></a>

## FUVGenerationFlattenMappingInternal::AlignIslandOnAxes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 59 · prototype

```
void FUVGenerationFlattenMappingInternal::AlignIslandOnAxes(TArray<FaceStruct * > & IslandOfFaces)
```

[Разбор связанной реализации](symbols-0196.md#sym-195201)

<a id="sym-195185"></a>

## FUVGenerationFlattenMappingInternal::ExpandIsland

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 60 · prototype

```
void FUVGenerationFlattenMappingInternal::ExpandIsland(int32 IslandIndex,TArray<TArray<FaceStruct * >> & IslandsOfFaces,const TArray<FVector4> & IslandsBoundingBoxes,double MaxSize,double ScaleFactor)
```

[Разбор связанной реализации](symbols-0196.md#sym-195204)

<a id="sym-195186"></a>

## FUVGenerationFlattenMappingInternal::GetBestCandidateProjection

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 62 · prototype

```
FVector FUVGenerationFlattenMappingInternal::GetBestCandidateProjection(const TSet<FaceStruct * > & TempMeshFaces,FVector CandidatesProjectVec[19])
```

[Разбор связанной реализации](symbols-0196.md#sym-195205)

<a id="sym-195187"></a>

## FUVGenerationFlattenMappingInternal::CreateGroupUVIslands

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 63 · prototype

```
void FUVGenerationFlattenMappingInternal::CreateGroupUVIslands(TSet<FaceStruct * > TempMeshFaces,TArray<TArray<FaceStruct * >> & IslandsOfFaces,const TArray<int32> & EdgeInUse,float AngleThreshold,float AreaWeight)
```

[Разбор связанной реализации](symbols-0196.md#sym-195206)

<a id="sym-195188"></a>

## FUVGenerationFlattenMappingInternal::FVertexPair::FVertexPair

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 69 · function

```
FUVGenerationFlattenMappingInternal::FVertexPair::FVertexPair()
```

AST · строки 69–69

```
69 Инициализирует — : A(0), B(0)
69 Пустое тело функции.
```

<a id="sym-195189"></a>

## FUVGenerationFlattenMappingInternal::FVertexPair::FVertexPair

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 70 · function

```
FUVGenerationFlattenMappingInternal::FVertexPair::FVertexPair(int32 A,int32 B)
```

AST · строки 70–70

```
70 Инициализирует — : A(A), B(B)
70 Пустое тело функции.
```

<a id="sym-195190"></a>

## FUVGenerationFlattenMappingInternal::AddFaceVertexPair

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 73 · prototype

```
void FUVGenerationFlattenMappingInternal::AddFaceVertexPair(FaceStruct * Face,TArray<TArray<FVertexPair>> & VertexPair,TArray<int32> & EdgeInUse)
```

[Разбор связанной реализации](symbols-0196.md#sym-195194)

<a id="sym-195191"></a>

## FUVGenerationFlattenMappingInternal::SplitInGeomGroups

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 75 · prototype

```
int32 FUVGenerationFlattenMappingInternal::SplitInGeomGroups(TArray<FaceStruct> & Faces)
```

[Разбор связанной реализации](symbols-0196.md#sym-195195)

<a id="sym-195192"></a>

## FUVGenerationFlattenMappingInternal::Rotate2D

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 77 · prototype

```
FVector2D FUVGenerationFlattenMappingInternal::Rotate2D(FVector2D Point,float Angle)
```

[Разбор связанной реализации](symbols-0196.md#sym-195207)

<a id="sym-195193"></a>

## FUVGenerationFlattenMappingInternal::ComputeOrientedBox2D

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 78 · prototype

```
TArray<FVector2D> FUVGenerationFlattenMappingInternal::ComputeOrientedBox2D(const TArray<FVector2D> & ConvexHull)
```

[Разбор связанной реализации](symbols-0196.md#sym-195208)

<a id="sym-195194"></a>

## FUVGenerationFlattenMappingInternal::AddFaceVertexPair

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 81 · function

```
void FUVGenerationFlattenMappingInternal::AddFaceVertexPair(FaceStruct * Face,TArray<TArray<FVertexPair>> & VertexPair,TArray<int32> & EdgeInUse)
```

AST · строки 81–166

```
83 Вызывает ensure( VertexPair.IsValidIndex( Face->V0 ) && VertexPair.IsValidIndex( Face->V1 ) && VertexPair.IsValidIndex( Face->V2 ) )
85 Если ( !VertexPair.IsValidIndex( Face->V0 ) || !VertexPair.IsValidIndex( Face->V1 ) || !VertexPair.IsValidIndex( Face->V2 ) )
87   Завершает вызов без значения
92 Объявляет — int32 Index = -1;
93 Цикл — for (int32 i = 0; i < VertexPair[Face->V0].Num(); i++)
95   Если (VertexPair[Face->V0][i].A == Face->V1)
97     Записывает в Index значение (int32)VertexPair[Face->V0][i].B
101 Если (Index == -1)
103   Объявляет — FVertexPair t1(Face->V1, EdgeInUse.Num());
104   Вызывает VertexPair[Face->V0].Add(t1)
106   Объявляет — FVertexPair t2(Face->V0, EdgeInUse.Num());
107   Вызывает VertexPair[Face->V1].Add(t2)
108   Записывает в Face->Edges[0] значение EdgeInUse.Num()
109   Вызывает EdgeInUse.Add(1)
111 Иначе
113   Операция — EdgeInUse[Index]++
114   Записывает в Face->Edges[0] значение Index
117 Записывает в Index значение -1
118 Цикл — for (int32 i = 0; i < VertexPair[Face->V1].Num(); i++)
120   Если (VertexPair[Face->V1][i].A == Face->V2)
122     Записывает в Index значение (int32)VertexPair[Face->V1][i].B
126 Если (Index == -1)
128   Объявляет — FVertexPair t1(Face->V2, EdgeInUse.Num());
129   Вызывает VertexPair[Face->V1].Add(t1)
131   Объявляет — FVertexPair t2(Face->V1, EdgeInUse.Num());
132   Вызывает VertexPair[Face->V2].Add(t2)
133   Записывает в Face->Edges[1] значение EdgeInUse.Num()
134   Вызывает EdgeInUse.Add(1)
136 Иначе
138   Операция — EdgeInUse[Index]++
139   Записывает в Face->Edges[1] значение Index
142 Записывает в Index значение -1
143 Цикл — for (int32 i = 0; i < VertexPair[Face->V2].Num(); i++)
145   Если (VertexPair[Face->V2][i].A == Face->V0)
147     Записывает в Index значение (int32)VertexPair[Face->V2][i].B
151 Если (Index == -1)
153   Объявляет — FVertexPair t1(Face->V0, EdgeInUse.Num());
154   Вызывает VertexPair[Face->V2].Add(t1)
156   Объявляет — FVertexPair t2(Face->V2, EdgeInUse.Num());
157   Вызывает VertexPair[Face->V0].Add(t2)
158   Записывает в Face->Edges[2] значение EdgeInUse.Num()
159   Вызывает EdgeInUse.Add(1)
161 Иначе
163   Операция — EdgeInUse[Index]++
164   Записывает в Face->Edges[2] значение Index
```

<a id="sym-195195"></a>

## FUVGenerationFlattenMappingInternal::SplitInGeomGroups

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 168 · function

```
int32 FUVGenerationFlattenMappingInternal::SplitInGeomGroups(TArray<FaceStruct> & Faces)
```

AST с фрагментами · строки 168–289

```
170 Операция — TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithFlattenMappingInternal::SplitInGeomGroups) TMap< int32, TArray<FaceStruct*, TInlineAllocator<8> > > HashVertexFaces
174 Объявляет — TArray<FaceStruct*> FriendFaces;
175 Вызывает FriendFaces.AddDefaulted(Faces.Num())
177 Цикл — for (int32 Face = 0; Face < Faces.Num(); Face++)
179   Записывает в FriendFaces[Face] значение &Faces[Face]
182 Объявляет — int32 maxVert = 0;
184 Цикл — for (int32 Face = 0; Face < FriendFaces.Num(); Face++)
186   Объявляет — FaceStruct* FriendFace = FriendFaces[ Face ];
188   Записывает в maxVert значение FMath::Max(maxVert, FMath::Max(FriendFace->V0, FMath::Max(FriendFace->V1, FriendFace->V2)))
190   Если (!HashVertexFaces.Contains(FriendFace->V0))
192     Объявляет — TArray<FaceStruct*, TInlineAllocator<8> > Vec;
193     Вызывает Vec.Add(FriendFace)
194     Вызывает HashVertexFaces.Emplace(FriendFace->V0, Vec)
196   Иначе
198     Вызывает HashVertexFaces.Find(FriendFace->V0)->Add(FriendFace)
201   Если (!HashVertexFaces.Contains(FriendFace->V1))
203     Объявляет — TArray<FaceStruct*, TInlineAllocator<8> > Vec;
204     Вызывает Vec.Add(FriendFace)
205     Вызывает HashVertexFaces.Emplace(FriendFace->V1, Vec)
207   Иначе
209     Вызывает HashVertexFaces.Find(FriendFace->V1)->Add(FriendFace)
212   Если (!HashVertexFaces.Contains(FriendFace->V2))
214     Объявляет — TArray<FaceStruct*, TInlineAllocator<8> > Vec;
215     Вызывает Vec.Add(FriendFace)
216     Вызывает HashVertexFaces.Emplace(FriendFace->V2, Vec)
218   Иначе
220     Вызывает HashVertexFaces.Find(FriendFace->V2)->Add(FriendFace)
224 Объявляет — int32 CurrentGroup = 0;
225 Объявляет — TSet<int32> AlreadyParsedVertex;
226 Объявляет — TSet<int32> InUseVertex;
232 Объявляет — TArray<int32> Keys;
233 Вызывает HashVertexFaces.GenerateKeyArray(Keys)
235 Перебор — for (int32 Key : Keys)
237   Объявляет — TArray<FaceStruct*, TInlineAllocator<8>>* Values = HashVertexFaces.Find(Key);
238   Если (Values == nullptr)
240     Переходит к следующей итерации — continue;
243   Вызывает InUseVertex.Reset()
245   Перебор — for (FaceStruct* Face : *Values)
247     Записывает в Face->Group значение CurrentGroup
248     Вызывает InUseVertex.Emplace(Face->V0)
249     Вызывает InUseVertex.Emplace(Face->V1)
250     Вызывает InUseVertex.Emplace(Face->V2)
253   Вызывает HashVertexFaces.Remove(Key)
255   Цикл с условием — while (InUseVertex.Num() > 0)
257     Объявляет — auto VerticesIt = InUseVertex.CreateIterator();
259     Объявляет — int32 currVertex = *VerticesIt;
260     Если (HashVertexFaces.Contains(currVertex))
262       Объявляет — const TArray<FaceStruct*, TInlineAllocator<8>> & fv = *HashVertexFaces.Find(currVertex);
263       Цикл — for (int32 i = 0; i < fv.Num(); i++)
265         Записывает в fv[i]->Group значение CurrentGroup
266         Если (!AlreadyParsedVertex.Contains(fv[i]->V0))
268           Вызывает InUseVertex.Emplace(fv[i]->V0)
271         Если (!AlreadyParsedVertex.Contains(fv[i]->V1))
273           Вызывает InUseVertex.Emplace(fv[i]->V1)
276         Если (!AlreadyParsedVertex.Contains(fv[i]->V2))
278           Вызывает InUseVertex.Emplace(fv[i]->V2)
281       Вызывает HashVertexFaces.Remove(currVertex)
283     Вызывает AlreadyParsedVertex.Emplace(currVertex)
284     Вызывает VerticesIt.RemoveCurrent()
286   Операция — CurrentGroup++
288 Возвращает CurrentGroup
```

<a id="sym-195196"></a>

## FUVGenerationFlattenMappingInternal::GetUVIslands

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 292 · function

```
void FUVGenerationFlattenMappingInternal::GetUVIslands(const TArray<TArray<FaceStruct * >> & FaceGroups,const TArray<int32> & EdgeInUse,TArray<TArray<FaceStruct * >> & IslandsOfFaces)
```

AST · строки 292–376

```
294 Объявляет — int32 FaceGroupIndex = FaceGroups.Num();
296 Цикл с условием — while (FaceGroupIndex > 0)
298   Операция — FaceGroupIndex--
299   Объявляет — const TArray<FaceStruct*>& FacesAtThisProjection = FaceGroups[FaceGroupIndex];
301   Если (FacesAtThisProjection.Num() <= 0)
303     Переходит к следующей итерации — continue;
307   Объявляет — TArray< TArray<int32> > EdgeFaces;
308   Вызывает EdgeFaces.AddDefaulted( EdgeInUse.Num() )
310   Цикл — for (int32 f = 0; f < FacesAtThisProjection.Num(); f++)
312     Цикл — for (int32 k = 0; k < 3; k++)
314       Объявляет — int32 EdgeIndex = FacesAtThisProjection[f]->Edges[k];
315       Если (EdgeInUse[EdgeIndex] > 1)
317         Вызывает EdgeFaces[EdgeIndex].Add(f)
322   Объявляет — TArray<int32> FacesToProcess;
323   Вызывает FacesToProcess.AddUninitialized( FacesAtThisProjection.Num() )
325   Цикл — for ( int32 i = 0; i < FacesAtThisProjection.Num(); ++i )
327     Записывает в FacesToProcess[i] значение i
330   Объявляет — TArray<bool> ProcessedFaces;
331   Вызывает ProcessedFaces.AddZeroed( FacesAtThisProjection.Num() )
333   Объявляет — TArray<int32> CurrentFacesToSearch;
334   Вызывает CurrentFacesToSearch.Reserve( FacesAtThisProjection.Num() )
336   Цикл — for ( int32 i = 0; i < FacesToProcess.Num(); ++i )
338     Объявляет — int32 FaceIndex = FacesToProcess[i];
340     Если ( ProcessedFaces[FaceIndex] )
342       Переходит к следующей итерации — continue;
345     Объявляет — TArray<FaceStruct*> NewIslandOfFaces;
346     Вызывает NewIslandOfFaces.Add( FacesAtThisProjection[ FaceIndex ] )
348     Вызывает CurrentFacesToSearch.Empty( FacesAtThisProjection.Num() )
349     Вызывает CurrentFacesToSearch.Add( FaceIndex )
351     Цикл с условием — while ( CurrentFacesToSearch.Num() > 0 )
353       Объявляет — int32 CurrentFaceIndex = CurrentFacesToSearch.Pop( EAllowShrinking::No );
355       Цикл — for (int32 Edge = 0; Edge < 3; Edge++)
357         Объявляет — int32 EdgeIndex = FacesAtThisProjection[CurrentFaceIndex]->Edges[Edge];
358         Цикл — for (int32 FaceAtEdge = 0; FaceAtEdge < EdgeFaces[EdgeIndex].Num(); FaceAtEdge++)
360           Объявляет — int32 OtherFaceIndex = EdgeFaces[EdgeIndex][FaceAtEdge];
361           Если (CurrentFaceIndex != OtherFaceIndex && !ProcessedFaces[OtherFaceIndex])
363             Вызывает CurrentFacesToSearch.Add( OtherFaceIndex )
364             Вызывает NewIslandOfFaces.Add( FacesAtThisProjection[OtherFaceIndex] )
365             Записывает в ProcessedFaces[OtherFaceIndex] значение true
370       Записывает в ProcessedFaces[CurrentFaceIndex] значение true
373     Вызывает IslandsOfFaces.Add( NewIslandOfFaces )
```

<a id="sym-195197"></a>

## FUVGenerationFlattenMappingInternal::BoundsOfIsland

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 378 · function

```
void FUVGenerationFlattenMappingInternal::BoundsOfIsland(TArray<FaceStruct * > & Faces,double & MinX,double & MinY,double & MaxX,double & MaxY)
```

AST · строки 378–400

```
380 Записывает в MinX значение Faces[0]->Uvs[0][0]
381 Записывает в MaxX значение MinX
382 Записывает в MinY значение Faces[0]->Uvs[0][1]
383 Записывает в MaxY значение MinY
385 Объявляет — double X, Y;
386 Цикл — for (int32 i = 0; i < Faces.Num(); i++)
388   Цикл — for (int32 j = 0; j < 3;j++)
390     Записывает в X значение Faces[i]->Uvs[j][0]
391     Записывает в Y значение Faces[i]->Uvs[j][1]
393     Записывает в MinX значение FMath::Min(X, MinX)
394     Записывает в MinY значение FMath::Min(Y, MinY)
396     Записывает в MaxX значение FMath::Max(X, MaxX)
397     Записывает в MaxY значение FMath::Max(Y, MaxY)
```

<a id="sym-195198"></a>

## FUVGenerationFlattenMappingInternal::GetIslandSizes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 402 · function

```
void FUVGenerationFlattenMappingInternal::GetIslandSizes(TArray<TArray<FaceStruct * >> & IslandsOfFaces,double & MaxWidth,double & MaxHeight,TArray<FVector4> & IslandsBoundingBoxes)
```

AST · строки 402–421

```
404 Объявляет — double MinX, MinY, MaxX, MaxY;
405 Записывает в MinX значение MinY = MaxX = MaxY = 0.0f
407 Записывает в MaxWidth значение 0
408 Записывает в MaxHeight значение 0
410 Цикл — for (int32 IslandId = 0; IslandId < IslandsOfFaces.Num(); IslandId++)
412   Вызывает BoundsOfIsland(IslandsOfFaces[IslandId], MinX, MinY, MaxX, MaxY)
413   Вызывает IslandsBoundingBoxes.Add(FVector4(MinX, MinY, MaxX, MaxY))
415   Объявляет — double Width = MaxX - MinX;
416   Объявляет — double Height = MaxY - MinY;
418   Записывает в MaxWidth значение FMath::Max( Width, MaxWidth )
419   Записывает в MaxHeight значение FMath::Max( Height, MaxHeight )
```

<a id="sym-195199"></a>

## FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 423 · function

```
void FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes(TArray<TArray<FaceStruct * >> & IslandsOfFaces)
```

AST · строки 423–429

```
425 Вызывает ParallelFor( IslandsOfFaces.Num(), [ &IslandsOfFaces ]( int32 Index ) { AlignIslandOnAxes( IslandsOfFaces[ Index ] ); } )
```

<a id="sym-195200"></a>

## FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes::__anon3a3b349d0102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 426 · function

```
FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes::__anon3a3b349d0102( int32 Index )
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [ &IslandsOfFaces ]
427 Вызывает AlignIslandOnAxes( IslandsOfFaces[ Index ] )
```

<a id="sym-195201"></a>

## FUVGenerationFlattenMappingInternal::AlignIslandOnAxes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 431 · function

```
void FUVGenerationFlattenMappingInternal::AlignIslandOnAxes(TArray<FaceStruct * > & Island)
```

AST с фрагментами · строки 431–496

```
433 Операция — TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithFlattenMappingInternal::AlignIslandOnAxes) TSet< FVector2D > Vertices
436 Вызывает Vertices.Reserve( Island.Num() * 3 )
438 Перебор — for ( const FaceStruct* Face : Island )
440   Вызывает Vertices.Add( Face->Uvs[0] )
441   Вызывает Vertices.Add( Face->Uvs[1] )
442   Вызывает Vertices.Add( Face->Uvs[2] )
445 Объявляет — TArray< FVector2D > VerticesArray = Vertices.Array();
447 Объявляет — TArray< int32 > ConvexHullIndices;
448 Вызывает ConvexHull2D::ComputeConvexHull( VerticesArray, ConvexHullIndices )
450 Объявляет — TArray< FVector2D > ConvexHull;
451 Вызывает ConvexHull.Reserve( ConvexHullIndices.Num() )
453 Перебор — for ( int32 Index : ConvexHullIndices )
455   Вызывает ConvexHull.Emplace( VerticesArray[ Index ] )
458 Объявляет — FVector IslandTangent(ForceInit);
460 Объявляет — TArray< FVector2D > OBB = ComputeOrientedBox2D( ConvexHull );
462 Если ( OBB.Num() >= 3 )
464   Объявляет — FVector LongestOOBBSide( ForceInit );
466   Цикл — for ( int32 i = 0; i < 3; ++i ) // Test the first two sides
468     Объявляет — FVector OOBBSide = FVector( OBB[ i + 1 ] - OBB[ i ], 0.f );
470     Если ( OOBBSide.Size() > LongestOOBBSide.Size() )
472       Записывает в LongestOOBBSide значение OOBBSide
476   Записывает в IslandTangent значение LongestOOBBSide
479 Объявляет — FQuat IslandRotation( ForceInit );
481 Если ( !IslandTangent.IsNearlyZero() )
483   Вызывает IslandTangent.Normalize()
485   Записывает в IslandRotation значение FQuat::FindBetweenNormals( IslandTangent, FVector::ForwardVector )
488 Цикл — for ( int32 Face = 0; Face < Island.Num(); Face++ )
490   Цикл — for ( int32 UVIndex = 0; UVIndex < 3; UVIndex++ )
492     Объявляет — FVector RotatedUVs = IslandRotation.RotateVector( FVector( Island[Face]->Uvs[UVIndex], 0.f ) );
493     Записывает в Island[Face]->Uvs[UVIndex] значение FVector2D( RotatedUVs.X, RotatedUVs.Y )
```

<a id="sym-195202"></a>

## FUVGenerationFlattenMappingInternal::ExpandIslands

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 498 · function

```
void FUVGenerationFlattenMappingInternal::ExpandIslands(TArray<TArray<FaceStruct * >> & IslandsOfFaces)
```

AST · строки 498–512

```
500 Объявляет — TArray<FVector4> IslandsBoundingBoxes;
501 Объявляет — double MaxWidth = 0;
502 Объявляет — double MaxHeight = 0;
503 Вызывает GetIslandSizes(IslandsOfFaces, MaxWidth, MaxHeight, IslandsBoundingBoxes)
505 Объявляет — double MaxSize = FMath::Max(MaxWidth, MaxHeight);
506 Объявляет — double ScaleFactor = 1.0f / MaxSize;
508 Вызывает ParallelFor( IslandsOfFaces.Num(), [ &IslandsOfFaces, &IslandsBoundingBoxes, MaxSize, ScaleFactor ]( int32 Index ) { ExpandIsland( Index, IslandsOfFaces, IslandsBoundingBoxes, MaxSize, ScaleFactor ); } )
```

<a id="sym-195203"></a>

## FUVGenerationFlattenMappingInternal::ExpandIslands::__anon3a3b349d0202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 509 · function

```
FUVGenerationFlattenMappingInternal::ExpandIslands::__anon3a3b349d0202( int32 Index )
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — [ &IslandsOfFaces, &IslandsBoundingBoxes, MaxSize, ScaleFactor ]
510 Вызывает ExpandIsland( Index, IslandsOfFaces, IslandsBoundingBoxes, MaxSize, ScaleFactor )
```

<a id="sym-195204"></a>

## FUVGenerationFlattenMappingInternal::ExpandIsland

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 514 · function

```
void FUVGenerationFlattenMappingInternal::ExpandIsland(int32 IslandIndex,TArray<TArray<FaceStruct * >> & IslandsOfFaces,const TArray<FVector4> & IslandsBoundingBoxes,double MaxSize,double ScaleFactor)
```

AST · строки 514–532

```
516 Объявляет — double CurrentWidth = IslandsBoundingBoxes[IslandIndex][2] - IslandsBoundingBoxes[IslandIndex][0];
517 Объявляет — double CurrentHeight = IslandsBoundingBoxes[IslandIndex][3] - IslandsBoundingBoxes[IslandIndex][1];
519 Объявляет — double OffsetX = (1.0 - (CurrentWidth / MaxSize)) / 2.0;
520 Объявляет — double OffsetY = (1.0 - (CurrentHeight / MaxSize)) / 2.0;
522 Объявляет — TArray< FaceStruct* >& Island = IslandsOfFaces[ IslandIndex ];
524 Перебор — for ( FaceStruct* Face : Island )
526   Цикл — for (int32 UVIndex = 0; UVIndex < 3; UVIndex++)
528     Записывает в Face->Uvs[UVIndex][0] значение OffsetX + (Face->Uvs[UVIndex][0] - IslandsBoundingBoxes[IslandIndex][0]) * ScaleFactor
529     Записывает в Face->Uvs[UVIndex][1] значение OffsetY + (Face->Uvs[UVIndex][1] - IslandsBoundingBoxes[IslandIndex][1]) * ScaleFactor
```

<a id="sym-195205"></a>

## FUVGenerationFlattenMappingInternal::GetBestCandidateProjection

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 536 · function

```
FVector FUVGenerationFlattenMappingInternal::GetBestCandidateProjection(const TSet<FaceStruct * > & TempMeshFaces,FVector CandidatesProjectVec[19])
```

AST · строки 536–581

```
538 Ветка препроцессора — #if 0
539   Объявляет — double candidatesArea[19] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
541   Цикл — for (int32 c = 0; c<NUM_CANDIDATES; c++)
544     Если (CandidatesProjectVec[c][3]>0 || c == 0)
546       Цикл — for (auto itr = TempMeshFaces.begin(); itr != TempMeshFaces.end(); ++itr)
548         Объявляет — double dotproduct = CandidatesProjectVec[c].DotProduct((*itr)->Normal);
549         Если (dotproduct> USER_PROJECTION_LIMIT_CONVERTED)
551           Обновляет candidatesArea[c] операцией += с (*itr)->Area
557   Цикл — for (int32 c = 7; c < NUM_CANDIDATES; c++)
559     Обновляет candidatesArea[c] операцией *= с 0.75
561   Объявляет — int32 bestCandidate = 0;
562   Объявляет — double bestCandidateArea = candidatesArea[0];
564   Цикл — for (int32 c = 1; c < NUM_CANDIDATES; c++)
566     Если (candidatesArea[c] > bestCandidateArea)
568       Записывает в bestCandidateArea значение candidatesArea[c]
569       Записывает в bestCandidate значение c
574   Если (bestCandidate != 0)
575     Записывает в CandidatesProjectVec[bestCandidate][3] значение -1
577   Возвращает CandidatesProjectVec[bestCandidate]
578   Ветка препроцессора — #else
579     Возвращает CandidatesProjectVec[0]
```

<a id="sym-195206"></a>

## FUVGenerationFlattenMappingInternal::CreateGroupUVIslands

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 583 · function

```
void FUVGenerationFlattenMappingInternal::CreateGroupUVIslands(TSet<FaceStruct * > TempMeshFaces,TArray<TArray<FaceStruct * >> & IslandsOfFaces,const TArray<int32> & EdgeInUse,float AngleThreshold,float AreaWeight)
```

AST · строки 583–936

```
585 Объявляет — const float SlopeProjectionLimit = FMath::Cos(FMath::DegreesToRadians(AngleThreshold));
586 Объявляет — const float SlopeProjectionLimitHalf = FMath::Cos(FMath::DegreesToRadians(AngleThreshold / 2.f));
589 Объявляет — double MostDifferentAngle = -1.0f;
590 Объявляет — int32 MostDifferentIndex = 0;
592 Объявляет — double BiggestArea = -1;
594 Объявляет — FVector CandidatesProjectVec[19];
595 Записывает в CandidatesProjectVec[0] значение FVector(0.f, 0.f, 1.f)
596 Записывает в CandidatesProjectVec[1] значение FVector(0.f, 0.f, 1.f)
597 Записывает в CandidatesProjectVec[2] значение FVector(0.f, 0.f, -1.f)
598 Записывает в CandidatesProjectVec[3] значение FVector(0.f, 1.f, 0.f)
599 Записывает в CandidatesProjectVec[4] значение FVector(0.f, -1.f, 0.f)
600 Записывает в CandidatesProjectVec[5] значение FVector(1.f, 0.f, 0.f)
601 Записывает в CandidatesProjectVec[6] значение FVector(-1.f, 0.f, 0.f)
603 Объявляет — const double Sqrt2 = FMath::Sqrt(2.f);
605 Записывает в CandidatesProjectVec[7] значение FVector(0, Sqrt2, Sqrt2)
606 Записывает в CandidatesProjectVec[8] значение FVector(0, Sqrt2, -Sqrt2)
607 Записывает в CandidatesProjectVec[9] значение FVector(0, -Sqrt2, Sqrt2)
608 Записывает в CandidatesProjectVec[10] значение FVector(0, -Sqrt2, -Sqrt2)
610 Записывает в CandidatesProjectVec[11] значение FVector(Sqrt2, Sqrt2, 0.f)
611 Записывает в CandidatesProjectVec[12] значение FVector(Sqrt2, -Sqrt2, 0.f)
612 Записывает в CandidatesProjectVec[13] значение FVector(-Sqrt2, Sqrt2, 0.f)
613 Записывает в CandidatesProjectVec[14] значение FVector(-Sqrt2, -Sqrt2, 0.f)
615 Записывает в CandidatesProjectVec[15] значение FVector(Sqrt2, 0.f, Sqrt2)
616 Записывает в CandidatesProjectVec[16] значение FVector(Sqrt2, 0.f, -Sqrt2)
617 Записывает в CandidatesProjectVec[17] значение FVector(-Sqrt2, 0.f, Sqrt2)
618 Записывает в CandidatesProjectVec[18] значение FVector(-Sqrt2, 0.f, -Sqrt2)
622 Объявляет — TArray<FaceStruct*> NextProjectionFaces;
624 Объявляет — TArray<FVector> ProjectVecs;
626 Объявляет — TArray<FaceStruct*> ValidFaces;
627 Объявляет — int32 MaxEdgeIndex = 0;
628 Цикл — for (auto itr = TempMeshFaces.CreateIterator(); itr; ++itr)
630   Если ((*itr)->Area > BiggestArea )
632     Записывает в BiggestArea значение (*itr)->Area
634     Записывает в CandidatesProjectVec[0] значение (*itr)->Normal
636   Записывает в MaxEdgeIndex значение FMath::Max(MaxEdgeIndex, (*itr)->V0)
637   Записывает в MaxEdgeIndex значение FMath::Max(MaxEdgeIndex, (*itr)->V1)
638   Записывает в MaxEdgeIndex значение FMath::Max(MaxEdgeIndex, (*itr)->V2)
639   Вызывает ValidFaces.Add((*itr))
642 Если (BiggestArea <= 0)
644   Завершает вызов без значения
647 Объявляет — FVector NewProjectVec = GetBestCandidateProjection(TempMeshFaces, CandidatesProjectVec);
649 Объявляет — bool bExit = false;
651 Цикл с условием — while (bExit == false)
654   Цикл — for (auto itr = TempMeshFaces.CreateIterator(); itr; ++itr)
657     Если (FVector::DotProduct( NewProjectVec, (*itr)->Normal ) > SlopeProjectionLimitHalf)
659       Вызывает NextProjectionFaces.Add((*itr))
660       Вызывает itr.RemoveCurrent()
664   Объявляет — FVector AverageProjectionVector = FVector(0, 0, 0);
665   Цикл — for (int32 Face = 0; Face < (int32)NextProjectionFaces.Num(); Face++)
667     Обновляет AverageProjectionVector операцией += с NextProjectionFaces[Face]->Normal * ((NextProjectionFaces[Face]->Area * AreaWeight) + (1.0 - AreaWeight))
669   Вызывает AverageProjectionVector.Normalize()
671   Если (AverageProjectionVector[0] != 0 || AverageProjectionVector[1] != 0 || AverageProjectionVector[2] != 0)
673     Вызывает ProjectVecs.Add(AverageProjectionVector)
677   Записывает в MostDifferentAngle значение 1.0
678   Записывает в MostDifferentIndex значение -1
680   Объявляет — FaceStruct* MostUniqueFace = NULL;
681   Цикл — for (auto itr = TempMeshFaces.CreateIterator(); itr; ++itr)
683     Объявляет — float AngleDifference = -1.f;
686     Цикл — for (int32 p = 0; p < ProjectVecs.Num(); p++)
688       Записывает в AngleDifference значение FMath::Max( AngleDifference, FVector::DotProduct( ProjectVecs[p], (*itr)->Normal ) )
691     Если (AngleDifference < MostDifferentAngle)
693       Записывает в MostUniqueFace значение (*itr)
694       Записывает в MostDifferentAngle значение AngleDifference
698   Если (MostUniqueFace && MostDifferentAngle < SlopeProjectionLimit)
700     Записывает в NewProjectVec значение MostUniqueFace->Normal
701     Вызывает NextProjectionFaces.Empty()
702     Вызывает NextProjectionFaces.Add(MostUniqueFace)
703     Вызывает TempMeshFaces.Remove(MostUniqueFace)
704     Вызывает NextProjectionFaces.Empty()
706   Иначе
708     Если (ProjectVecs.Num() >= 1 || TempMeshFaces.Num()==0)
710       Записывает в bExit значение true
715 Если (ProjectVecs.Num() < 1)
717   Завершает вызов без значения
721 Объявляет — TArray< TArray<FaceStruct*> > FaceProjectionGroupList;
722 Вызывает FaceProjectionGroupList.AddDefaulted(ProjectVecs.Num())
728 Объявляет — TArray< TMap<int32, int32> > EdgeProjectionGroupList;
729 Вызывает EdgeProjectionGroupList.SetNum(ProjectVecs.Num())
732 Объявляет — TArray<FVector2D> BestAnglesForFace;
733 Вызывает BestAnglesForFace.AddDefaulted(ValidFaces.Num())
735 Цикл — for (int32 FaceIndex = 0; FaceIndex < ValidFaces.Num(); FaceIndex++)
737   Объявляет — FVector Normal = ValidFaces[FaceIndex]->Normal;
740   Объявляет — double BestAngle = -1;
741   Объявляет — double SecondBestAngle = -1;
742   Объявляет — int32 BestAngleIdx = -1;
743   Объявляет — int32 SecondBestAngleIdx = -1;
746   Цикл — for (int32 p = 0; p < ProjectVecs.Num(); p++)
748     Объявляет — float NewAngle = FVector::DotProduct( Normal, ProjectVecs[p] );
750     Если (NewAngle > SecondBestAngle)
752       Если (NewAngle >= BestAngle)
754         Записывает в SecondBestAngle значение BestAngle
755         Записывает в BestAngle значение NewAngle
756         Записывает в SecondBestAngleIdx значение BestAngleIdx
757         Записывает в BestAngleIdx значение p
759       Иначе
761         Записывает в SecondBestAngle значение NewAngle
762         Записывает в SecondBestAngleIdx значение p
767   Записывает в BestAnglesForFace[FaceIndex][0] значение FMath::Max(0, BestAngleIdx)
768   Записывает в BestAnglesForFace[FaceIndex][1] значение SecondBestAngleIdx
770   Если (SecondBestAngle > SlopeProjectionLimit)
772     Записывает в BestAnglesForFace[FaceIndex][1] значение (int32)SecondBestAngleIdx
774   Иначе
776     Записывает в BestAnglesForFace[FaceIndex][1] значение (int32)BestAnglesForFace[FaceIndex][0]
782 Цикл — for (int32 FaceIndex = (int32)ValidFaces.Num() - 1; FaceIndex >= 0; FaceIndex--)
784   Объявляет — int32 PrefAngleIdx = (int32)BestAnglesForFace[FaceIndex][0];
785   Объявляет — const FaceStruct* Face = ValidFaces[FaceIndex];
787   Объявляет — TMap<int32, int32>& EdgeProjectionGroup = EdgeProjectionGroupList[PrefAngleIdx];
788   Операция — EdgeProjectionGroup.FindOrAdd(Face->V0)++
789   Операция — EdgeProjectionGroup.FindOrAdd(Face->V1)++
790   Операция — EdgeProjectionGroup.FindOrAdd(Face->V2)++
793 Объявляет — TMap< int32, TSet< int32 > > AnglesIndexToFaces;
795 Цикл — for (int32 FaceIndex = 0; FaceIndex < ValidFaces.Num(); FaceIndex++)
797   Объявляет — int32 PrefAngleIdx = (int32)BestAnglesForFace[FaceIndex][0];
798   Объявляет — int32 AltAngleIdx = (int32)BestAnglesForFace[FaceIndex][1];
800   Если (AltAngleIdx >= 0 && AltAngleIdx != PrefAngleIdx)
802     Вызывает AnglesIndexToFaces.FindOrAdd( AltAngleIdx ).Add( FaceIndex )
806 Объявляет — TArray< int32 > AnglesIndicesToParse;
807 Цикл — for ( auto It = AnglesIndexToFaces.CreateConstIterator(); It; ++It )
809   Вызывает AnglesIndicesToParse.Add( It->Key )
813 Цикл с условием — while( AnglesIndicesToParse.Num() )
815   Объявляет — int32 AnglesIndexToParse = AnglesIndicesToParse.Pop();
817   Цикл — for( auto It = AnglesIndexToFaces[ AnglesIndexToParse ].CreateIterator(); It; ++It )
819     Объявляет — int32 FaceIndex = *It;
821     Объявляет — const FaceStruct* Face = ValidFaces[FaceIndex];
823     Объявляет — int32 PrefAngleIdx = (int32)BestAnglesForFace[FaceIndex][0];
824     Объявляет — int32 AltAngleIdx = (int32)BestAnglesForFace[FaceIndex][1];
827     Если (AltAngleIdx >= 0 && AltAngleIdx != PrefAngleIdx)
829       Объявляет — TMap<int32, int32>& EdgeProjectionGroup = EdgeProjectionGroupList[PrefAngleIdx];
831       Объявляет — int32 UnconnectedVert = 0;
833       Объявляет — const int32* Value = EdgeProjectionGroup.Find(Face->V0);
834       Если (Value == nullptr || *Value < 2)
836         Операция — UnconnectedVert++
839       Записывает в Value значение EdgeProjectionGroup.Find(Face->V1)
840       Если (Value == nullptr || *Value < 2)
842         Операция — UnconnectedVert++
845       Записывает в Value значение EdgeProjectionGroup.Find(Face->V2)
846       Если (Value == nullptr || *Value < 2)
848         Операция — UnconnectedVert++
851       Объявляет — TMap<int32, int32>& AltEdgeProjectionGroup = EdgeProjectionGroupList[AltAngleIdx];
853       Объявляет — int32 AltUnconnectedVert = 0;
854       Записывает в Value значение AltEdgeProjectionGroup.Find(Face->V0)
855       Если (Value == nullptr || *Value < 1)
857         Операция — AltUnconnectedVert++
859       Записывает в Value значение AltEdgeProjectionGroup.Find(Face->V1)
860       Если (Value == nullptr || *Value < 1)
862         Операция — AltUnconnectedVert++
864       Записывает в Value значение AltEdgeProjectionGroup.Find(Face->V2)
865       Если (Value == nullptr || *Value < 1)
867         Операция — AltUnconnectedVert++
870       Если (UnconnectedVert > AltUnconnectedVert)
872         Операция — EdgeProjectionGroup.FindChecked(Face->V0)--
873         Операция — EdgeProjectionGroup.FindChecked(Face->V1)--
874         Операция — EdgeProjectionGroup.FindChecked(Face->V2)--
876         Операция — AltEdgeProjectionGroup.FindOrAdd(Face->V0)++
877         Операция — AltEdgeProjectionGroup.FindOrAdd(Face->V1)++
878         Операция — AltEdgeProjectionGroup.FindOrAdd(Face->V2)++
880         Записывает в BestAnglesForFace[FaceIndex][0] значение (int32)BestAnglesForFace[FaceIndex][1]
881         Записывает в BestAnglesForFace[FaceIndex][1] значение -1
883         Вызывает It.RemoveCurrent()
885         Если ( AnglesIndexToFaces.Contains( PrefAngleIdx ) )
887           Вызывает AnglesIndicesToParse.AddUnique( PrefAngleIdx )
890         Если ( AnglesIndexToFaces.Contains( AltAngleIdx ) )
892           Вызывает AnglesIndicesToParse.AddUnique( AltAngleIdx )
896     Иначе
898       Вызывает It.RemoveCurrent()
904 Цикл — for (int32 FaceIndex = (int32)ValidFaces.Num() - 1; FaceIndex >= 0; FaceIndex--)
906   Объявляет — int32 PrefAngleIdx = (int32)BestAnglesForFace[FaceIndex][0];
907   Вызывает FaceProjectionGroupList[PrefAngleIdx].Add(ValidFaces[FaceIndex])
912 Цикл — for (int32 i = 0; i < ProjectVecs.Num(); i++)
915   Если (FaceProjectionGroupList[i].Num() < 1)
917     Переходит к следующей итерации — continue;
920   Объявляет — FQuat ProjectionToUp = FQuat::FindBetweenNormals( ProjectVecs[i], FVector::UpVector );
923   Цикл — for (int32 f = 0; f < FaceProjectionGroupList[i].Num(); f++)
925     Объявляет — FaceStruct* Face = FaceProjectionGroupList[i][f];
927     Цикл — for (int32 v = 0; v < 3; v++)
929       Объявляет — FVector Temp = ProjectionToUp.RotateVector(Face->VertexPosition[v]);
930       Записывает в Face->Uvs[v] значение FVector2D(Temp[0], Temp[1])
935 Вызывает GetUVIslands(FaceProjectionGroupList, EdgeInUse, IslandsOfFaces)
```

<a id="sym-195207"></a>

## FUVGenerationFlattenMappingInternal::Rotate2D

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 938 · function

```
FVector2D FUVGenerationFlattenMappingInternal::Rotate2D(FVector2D Point,float Angle)
```

AST · строки 938–944

```
940 Объявляет — float RotatedX = Point.X * FMath::Cos( Angle ) - Point.Y * FMath::Sin( Angle );
941 Объявляет — float RotatedY = Point.X * FMath::Sin( Angle ) + Point.Y * FMath::Cos( Angle );
943 Возвращает FVector2D( RotatedX, RotatedY )
```

<a id="sym-195208"></a>

## FUVGenerationFlattenMappingInternal::ComputeOrientedBox2D

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 946 · function

```
TArray<FVector2D> FUVGenerationFlattenMappingInternal::ComputeOrientedBox2D(const TArray<FVector2D> & ConvexHull)
```

AST · строки 946–1020

```
948 Если ( ConvexHull.Num() <= 1 )
950   Возвращает TArray< FVector2D >()
953 Объявляет — FBox2D SmallestAABBox( ForceInit );
954 Объявляет — float MinAngle = 0.f;
956 Цикл — for ( int32 i = 0; i < ConvexHull.Num(); ++i )
958   Объявляет — int32 NextIndex = i + 1;
960   Объявляет — FVector2D Current( ConvexHull[ i ] );
961   Объявляет — FVector2D Next( ConvexHull[ NextIndex % ConvexHull.Num() ] );
963   Объявляет — FVector2D Segment = Current - Next;
965   Объявляет — FVector2D MinPoint( TNumericLimits<float>::Max(), TNumericLimits<float>::Max() );
966   Объявляет — FVector2D MaxPoint( TNumericLimits<float>::Lowest(), TNumericLimits<float>::Lowest() );
969   Объявляет — float Angle = FMath::Acos( Segment.GetSafeNormal().X );
970   Если ( Angle > PI * 0.5f )
972     Записывает в Angle значение -1.f * ( PI - Angle )
976   Перебор — for ( FVector2D Point : ConvexHull )
978     Объявляет — FVector2D RotatedPoint = Rotate2D( Point, -Angle );
980     Записывает в MinPoint.X значение FMath::Min( MinPoint.X, RotatedPoint.X )
981     Записывает в MaxPoint.X значение FMath::Max( MaxPoint.X, RotatedPoint.X )
983     Записывает в MaxPoint.Y значение FMath::Max( MaxPoint.Y, RotatedPoint.Y )
984     Записывает в MinPoint.Y значение FMath::Min( MinPoint.Y, RotatedPoint.Y )
987   Объявляет — FBox2D AABBox( MinPoint, MaxPoint );
989   Если ( !SmallestAABBox.bIsValid || SmallestAABBox.GetArea() > AABBox.GetArea() )
991     Записывает в SmallestAABBox значение AABBox
992     Записывает в MinAngle значение Angle
996 Объявляет — TArray< FVector2D > Result;
998 Если ( SmallestAABBox.bIsValid )
1000   Объявляет — FVector2D BoxCenter;
1001   Объявляет — FVector2D BoxExtents;
1002   Вызывает SmallestAABBox.GetCenterAndExtents( BoxCenter, BoxExtents )
1004   Объявляет — FVector2D BoxMin = BoxCenter - BoxExtents;
1005   Объявляет — FVector2D BoxMax = BoxCenter + BoxExtents;
1007   Объявляет — FVector2D BottomLeft = BoxCenter + FVector2D( BoxMin.X, BoxMin.Y );
1008   Объявляет — FVector2D TopLeft = BoxCenter + FVector2D( BoxMin.X, BoxMax.Y );
1009   Объявляет — FVector2D TopRight = BoxCenter + FVector2D( BoxMax.X, BoxMax.Y );
1010   Объявляет — FVector2D BottomRight = BoxCenter + FVector2D( BoxMax.X, BoxMin.Y );
1013   Вызывает Result.Add( Rotate2D( BottomLeft, MinAngle ) )
1014   Вызывает Result.Add( Rotate2D( TopLeft, MinAngle ) )
1015   Вызывает Result.Add( Rotate2D( TopRight, MinAngle ) )
1016   Вызывает Result.Add( Rotate2D( BottomRight, MinAngle ) )
1019 Возвращает Result
```

<a id="sym-195209"></a>

## FUVGenerationFlattenMappingInternal::CalculateUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1022 · function

```
void FUVGenerationFlattenMappingInternal::CalculateUVs(TArray<FaceStruct> & FlattenFaces,int32 VertexNum,float AngleThreshold,float AreaWeight)
```

AST с фрагментами · строки 1022–1117

```
1024 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithFlattenMappingInternal::CalculateUVs)
1026 Объявляет — int32 NumGeomGroups = FUVGenerationFlattenMappingInternal::SplitInGeomGroups(FlattenFaces);
1029 Объявляет — TArray< TSet< FUVGenerationFlattenMappingInternal::FaceStruct* > > TempMeshFaces;
1031 Вызывает TempMeshFaces.AddDefaulted(NumGeomGroups)
1034 Если (NumGeomGroups > 256)
1036   Объявляет — int32 PerGroup = (NumGeomGroups) / 256;
1037   Объявляет — int32 MaxGroup = 0;
1038   Цикл — for (int32 Face = 0; Face < FlattenFaces.Num(); Face++)
1040     Если (FlattenFaces[Face].Area > 0)
1042       Объявляет — int32 CurrentGroup = FlattenFaces[Face].Group % PerGroup;
1043       Если (CurrentGroup > MaxGroup)
1045         Записывает в MaxGroup значение CurrentGroup
1047       Вызывает TempMeshFaces[CurrentGroup].Add(&FlattenFaces[Face])
1051 Иначе
1053   Цикл — for (int32 Face = 0; Face < FlattenFaces.Num(); Face++)
1055     Если (FlattenFaces[Face].Area > 0)
1057       Вызывает TempMeshFaces[FlattenFaces[Face].Group].Add(&FlattenFaces[Face])
1062 Вызывает TempMeshFaces.RemoveAllSwap([](const TSet< FUVGenerationFlattenMappingInternal::FaceStruct* >& Element) { return Element.Num() <= 0; }, EAllowShrinking::No)
1067 Объявляет — const int32 NumGeomGroupsNotEmpty = TempMeshFaces.Num();
1071 Объявляет — TArray< TArray< FUVGenerationFlattenMappingInternal::FaceStruct* > > IslandsOfFaces;
1072 Объявляет — TArray< TArray< TArray< FUVGenerationFlattenMappingInternal::FaceStruct* > > > IslandsOfFacesbyGroup;
1074 Вызывает IslandsOfFacesbyGroup.AddDefaulted(NumGeomGroupsNotEmpty)
1076 Вызывает ParallelFor(NumGeomGroupsNotEmpty, [&TempMeshFaces, &IslandsOfFacesbyGroup, VertexNum, AngleThreshold, AreaWeight](int32 Index) { if (TempMeshFaces[Index].Num() > 0) { // cannot create a edge usage vector like // TArray<int32> EdgeInUse(InMesh.GetMeshEdgeCount(), 0); // since fbx sdk is superslow here! // we'll create a pair of vertex connection TArray<int32> EdgeInUse; TArray< TArray< FVertexPair > > VertexPair; VertexPair.AddDefaulted(VertexNum); for (auto itr = TempMeshFaces[Index].CreateIterator(); itr; ++itr) { FUVGenerationFlattenMappingInternal::AddFaceVertexPair((*itr), VertexPair, EdgeInUse); } FUVGenerationFlattenMappingInternal::CreateGroupUVIslands(TempMeshFaces[Index], IslandsOfFacesbyGroup[Index], EdgeInUse, AngleThreshold, AreaWeight); } })
1097 Цикл — for (int32 i = 0; i < IslandsOfFacesbyGroup.Num(); i++)
1099   Вызывает IslandsOfFaces.Append(IslandsOfFacesbyGroup[i])
1102 Вызывает FUVGenerationFlattenMappingInternal::AlignIslandsOnAxes(IslandsOfFaces)
1103 Вызывает FUVGenerationFlattenMappingInternal::ExpandIslands(IslandsOfFaces)
1106 Объявляет — int32 IslandIndex = 0;
1107 Перебор — for (TArray< FUVGenerationFlattenMappingInternal::FaceStruct* >& Faces : IslandsOfFaces)
1109   Перебор — for(FUVGenerationFlattenMappingInternal::FaceStruct* Face : Faces)
1111     Записывает в Face->Group значение IslandIndex
1114   Операция — ++IslandIndex
```

<a id="sym-195210"></a>

## FUVGenerationFlattenMappingInternal::CalculateUVs::__anon3a3b349d0302

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1063 · function

```
FUVGenerationFlattenMappingInternal::CalculateUVs::__anon3a3b349d0302(const TSet< FUVGenerationFlattenMappingInternal::FaceStruct* >& Element)
```

Лямбда AST · строки 1063–1065

```
1062 Захват лямбды — []
1064 Возвращает Element.Num() <= 0
```

<a id="sym-195211"></a>

## FUVGenerationFlattenMappingInternal::CalculateUVs::__anon3a3b349d0402

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1077 · function

```
FUVGenerationFlattenMappingInternal::CalculateUVs::__anon3a3b349d0402(int32 Index)
```

Лямбда AST · строки 1077–1095

```
1076 Захват лямбды — [&TempMeshFaces, &IslandsOfFacesbyGroup, VertexNum, AngleThreshold, AreaWeight]
1078 Если (TempMeshFaces[Index].Num() > 0)
1084   Объявляет — TArray<int32> EdgeInUse;
1086   Объявляет — TArray< TArray< FVertexPair > > VertexPair;
1087   Вызывает VertexPair.AddDefaulted(VertexNum)
1089   Цикл — for (auto itr = TempMeshFaces[Index].CreateIterator(); itr; ++itr)
1091     Вызывает FUVGenerationFlattenMappingInternal::AddFaceVertexPair((*itr), VertexPair, EdgeInUse)
1093   Вызывает FUVGenerationFlattenMappingInternal::CreateGroupUVIslands(TempMeshFaces[Index], IslandsOfFacesbyGroup[Index], EdgeInUse, AngleThreshold, AreaWeight)
```

<a id="sym-195212"></a>

## FUVGenerationFlattenMappingInternal::GetFacesFrom

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1119 · function

```
TArray<FUVGenerationFlattenMappingInternal::FaceStruct> FUVGenerationFlattenMappingInternal::GetFacesFrom(FMeshDescription & InMesh,const TArray<int32> & InstanceIDMapping)
```

AST · строки 1119–1185

```
1121 Объявляет — int32 NumTris = InMesh.Triangles().Num();
1123 Объявляет — TArray< FUVGenerationFlattenMappingInternal::FaceStruct > FlattenFaces;
1124 Вызывает FlattenFaces.Reserve(NumTris)
1125 Объявляет — const TVertexAttributesConstRef<FVector3f> VertexPositions = InMesh.VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
1126 Объявляет — const TVertexInstanceAttributesConstRef<FVector3f> Normals = InMesh.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
1128 Объявляет — const FVertexInstanceArray& Instances = InMesh.VertexInstances();
1129 Вызывает check(InstanceIDMapping.Num() == 0 || InstanceIDMapping.Num() == Instances.GetArraySize())
1131 Перебор — for (const FPolygonID PolygonID : InMesh.Polygons().GetElementIDs())
1133   Объявляет — TArrayView<const FTriangleID> TriangleIDs = InMesh.GetPolygonTriangles(PolygonID);
1134   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
1136     Объявляет — FaceStruct Face;
1137     Записывает в Face.Group значение -1
1138     Записывает в Face.PolygonID значение PolygonID.GetValue()
1140     Объявляет — FVertexInstanceID InstanceIDs[3];
1141     Объявляет — FVertexID VertexIDs[3];
1142     Цикл — for (int32 i = 0; i < 3; ++i)
1144       Объявляет — FVertexInstanceID OriginalID = InMesh.GetTriangleVertexInstance(TriangleID, i);
1145       Записывает в InstanceIDs[i] значение OriginalID
1146       Записывает в VertexIDs[i] значение InMesh.GetVertexInstanceVertex(InstanceIDs[i])
1147       Записывает в Face.UvIndex[i] значение OriginalID.GetValue()
1148       Записывает в Face.Uvs[i] значение FVector2D::ZeroVector
1151     Объявляет — const FVector& P0 = (FVector)VertexPositions[VertexIDs[0]];
1152     Объявляет — const FVector& P1 = (FVector)VertexPositions[VertexIDs[1]];
1153     Объявляет — const FVector& P2 = (FVector)VertexPositions[VertexIDs[2]];
1156     Объявляет — FVector RawNormal = (P1 - P2) ^ (P0 - P2);
1157     Объявляет — double RawNormalSize = RawNormal.Size();
1158     Записывает в Face.Normal значение RawNormal/RawNormalSize
1159     Записывает в Face.Area значение 0.5 * RawNormalSize
1162     Если (Face.Area < SMALL_NUMBER)
1165       Записывает в Face.Normal значение (FVector)(Normals[InstanceIDs[0]] + Normals[InstanceIDs[1]] + Normals[InstanceIDs[2]]) / 3.f
1166       Если (!Face.Normal.Normalize())
1168         Переходит к следующей итерации — continue;
1172     Записывает в Face.V0 значение VertexIDs[0].GetValue()
1173     Записывает в Face.V1 значение VertexIDs[1].GetValue()
1174     Записывает в Face.V2 значение VertexIDs[2].GetValue()
1176     Записывает в Face.VertexPosition[0] значение 0.01 * P0
1177     Записывает в Face.VertexPosition[1] значение 0.01 * P1
1178     Записывает в Face.VertexPosition[2] значение 0.01 * P2
1180     Вызывает FlattenFaces.Add(Face)
1184 Возвращает FlattenFaces
```

<a id="sym-195213"></a>

## UUVGenerationFlattenMapping::GenerateFlattenMappingUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1187 · function

```
void UUVGenerationFlattenMapping::GenerateFlattenMappingUVs(UStaticMesh * InStaticMesh,int32 UVChannel,float AngleThreshold)
```

AST · строки 1187–1216

```
1189 Если (InStaticMesh == nullptr)
1191   Завершает вызов без значения
1194 Вызывает InStaticMesh->Modify()
1195 Объявляет — FScopedSlowTask SlowTask(InStaticMesh->GetNumSourceModels(), FText::FromString(InStaticMesh->GetName()));
1197 Цикл — for (int32 LodIndex = 0; LodIndex < InStaticMesh->GetNumSourceModels(); ++LodIndex)
1199   Вызывает SlowTask.EnterProgressFrame(1)
1201   Если (!InStaticMesh->IsMeshDescriptionValid(LodIndex))
1203     Переходит к следующей итерации — continue;
1206   Объявляет — FMeshBuildSettings& BuildSettings = InStaticMesh->GetSourceModel(LodIndex).BuildSettings;
1207   Объявляет — FMeshDescription& MeshDescription = *InStaticMesh->GetMeshDescription(LodIndex);
1208   Вызывает UUVGenerationFlattenMapping::GenerateUVs(MeshDescription, UVChannel, BuildSettings.bRemoveDegenerates, AngleThreshold)
1210   Объявляет — UStaticMesh::FCommitMeshDescriptionParams CommitMeshDescriptionParam;
1211   Записывает в CommitMeshDescriptionParam.bUseHashAsGuid значение true
1212   Вызывает InStaticMesh->CommitMeshDescription(LodIndex, CommitMeshDescriptionParam)
1215 Вызывает InStaticMesh->PostEditChange()
```

<a id="sym-195214"></a>

## UUVGenerationFlattenMapping::GenerateUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1218 · function

```
void UUVGenerationFlattenMapping::GenerateUVs(FMeshDescription & InMesh,int32 UVChannel,bool bRemoveDegenerates,float AngleThreshold)
```

AST · строки 1218–1302

```
1220 Если (!ensure(UVChannel >= 0 && UVChannel < MAX_MESH_TEXTURE_COORDS_MD))
1222   Завершает вызов без значения
1225 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUVGenerationFlattenMapping::GenerateUVs)
1227 Объявляет — const TArray<int32> OverlappingCorners = GetOverlappingCornersRemapping(InMesh, bRemoveDegenerates);
1228 Объявляет — const TVertexInstanceAttributesRef<FVector2f> UVChannels = InMesh.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
1229 Если (UVChannels.GetNumChannels() < UVChannel + 1)
1231   Вызывает UVChannels.SetNumChannels(UVChannel + 1)
1235 Объявляет — TArray< FUVGenerationFlattenMappingInternal::FaceStruct > FlattenFaces = FUVGenerationFlattenMappingInternal::GetFacesFrom(InMesh, OverlappingCorners);
1237 Вызывает FUVGenerationFlattenMappingInternal::CalculateUVs(FlattenFaces, InMesh.Vertices().Num(), AngleThreshold, FLATTEN_AREA_WEIGHT)
1241 Объявляет — TMap<int32, int32> ProcessedVertexInstances;
1242 Объявляет — TSet<int32> PolygonsToRetriangulate;
1243 Вызывает ProcessedVertexInstances.Reserve( InMesh.VertexInstances().Num() )
1245 Объявляет — TAttributesSet<FVertexInstanceID>& VertexInstanceAttributesSet = InMesh.VertexInstanceAttributes();
1247 Перебор — for (FUVGenerationFlattenMappingInternal::FaceStruct& Face : FlattenFaces)
1249   Объявляет — bool bFoundSharedInstance = false;
1250   Цикл — for(int32 Corner = 0; Corner < 3; ++Corner)
1252     Объявляет — int32* GroupIndexPtr = ProcessedVertexInstances.Find( Face.UvIndex[Corner] );
1255     Если ( GroupIndexPtr == nullptr )
1257       Вызывает UVChannels.Set( FVertexInstanceID( Face.UvIndex[Corner] ), UVChannel, FVector2f(Face.Uvs[Corner]) )
1258       Вызывает ProcessedVertexInstances.Add( Face.UvIndex[Corner], Face.Group )
1261     Иначе
1261       Если ( *GroupIndexPtr != Face.Group)
1264         Объявляет — FVertexInstanceID OriginalID( Face.UvIndex[Corner] );
1265         Объявляет — FVertexInstanceID NewInstanceID = InMesh.CreateVertexInstance( InMesh.GetVertexInstanceVertex( OriginalID ) );
1268         Вызывает VertexInstanceAttributesSet.ForEach( [&](const FName AttributeName, auto AttributeArrayRef) { for(int32 Index = 0; Index < AttributeArrayRef.GetNumChannels(); ++Index) { AttributeArrayRef.Set( NewInstanceID, Index, AttributeArrayRef.Get(OriginalID, Index) ); } } )
1279         Вызывает UVChannels.Set( NewInstanceID, UVChannel, FVector2f(Face.Uvs[Corner]) )
1282         Объявляет — const FPolygonID PolygonID( Face.PolygonID );
1283         Объявляет — TArray<FVertexInstanceID, TInlineAllocator<8>> PolygonVerts = InMesh.GetPolygonVertexInstances<TInlineAllocator<8>>( PolygonID );
1284         Объявляет — const int32 FoundIndex = PolygonVerts.Find( OriginalID );
1285         Вызывает check(FoundIndex != INDEX_NONE)
1286         Записывает в PolygonVerts[FoundIndex] значение NewInstanceID
1287         Вызывает InMesh.SetPolygonVertexInstances( PolygonID, PolygonVerts )
1290         Вызывает PolygonsToRetriangulate.Add( Face.PolygonID )
1292         Записывает в Face.UvIndex[Corner] значение NewInstanceID.GetValue()
1298 Перебор — for (int32 PolygonIDValue : PolygonsToRetriangulate)
1300   Вызывает InMesh.ComputePolygonTriangulation( FPolygonID( PolygonIDValue ) )
```

<a id="sym-195215"></a>

## UUVGenerationFlattenMapping::GenerateUVs::__anon3a3b349d0502

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1270 · function

```
UUVGenerationFlattenMapping::GenerateUVs::__anon3a3b349d0502(const FName AttributeName, auto AttributeArrayRef)
```

Лямбда AST · строки 1270–1275

```
1269 Захват лямбды — [&]
1271 Цикл — for(int32 Index = 0; Index < AttributeArrayRef.GetNumChannels(); ++Index)
1273   Вызывает AttributeArrayRef.Set( NewInstanceID, Index, AttributeArrayRef.Get(OriginalID, Index) )
```

<a id="sym-195216"></a>

## UUVGenerationFlattenMapping::GetOverlappingCornersRemapping

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationFlattenMapping.cpp, строка 1304 · function

```
TArray<int32> UUVGenerationFlattenMapping::GetOverlappingCornersRemapping(const FMeshDescription & InMeshDescription,const bool bRemoveDegenerates)
```

AST · строки 1304–1355

```
1306 Объявляет — float ComparisonThreshold = bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
1307 Объявляет — FOverlappingCorners OverlappingCorners;
1308 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, InMeshDescription, ComparisonThreshold)
1312 Объявляет — const FVertexInstanceArray& Instances = InMeshDescription.VertexInstances();
1313 Объявляет — int32 InstanceCount = Instances.GetArraySize();
1316 Объявляет — TArray<int32> OverlappingVerticesRemapping;
1317 Вызывает OverlappingVerticesRemapping.AddUninitialized(InstanceCount)
1319 Объявляет — TArray<FVertexInstanceID> UsedVertexInstancePerWedge;
1322 Объявляет — int WedgeCount = 3 * InMeshDescription.Triangles().Num();
1323 Вызывает UsedVertexInstancePerWedge.AddDefaulted(WedgeCount)
1325 Объявляет — int32 CurrentWedge = 0;
1326 Перебор — for (const FPolygonID PolygonID : InMeshDescription.Polygons().GetElementIDs())
1328   Перебор — for (const FTriangleID& TriangleIDs : InMeshDescription.GetPolygonTriangles(PolygonID))
1330     Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1332       Объявляет — const FVertexInstanceID TriangleVertexInstanceID = InMeshDescription.GetTriangleVertexInstance(TriangleIDs, Corner);
1333       Объявляет — FVertexInstanceID ReplacementVertexInstanceId = TriangleVertexInstanceID;
1336       Объявляет — const TArray<int32>& OverlappingWedges = OverlappingCorners.FindIfOverlapping(CurrentWedge);
1337       Если (OverlappingWedges.Num())
1340         Объявляет — int32 ReplacementWedge = OverlappingWedges[0];
1341         Если (ReplacementWedge < CurrentWedge)
1343           Записывает в ReplacementVertexInstanceId значение UsedVertexInstancePerWedge[ReplacementWedge]
1347       Записывает в OverlappingVerticesRemapping[TriangleVertexInstanceID.GetValue()] значение ReplacementVertexInstanceId.GetValue()
1348       Записывает в UsedVertexInstancePerWedge[CurrentWedge] значение ReplacementVertexInstanceId
1349       Операция — ++CurrentWedge
1354 Возвращает OverlappingVerticesRemapping
```

<a id="sym-195217"></a>

## UVGenerationUtils::GetNextOpenUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationUtils.cpp, строка 13 · function

```
int32 UVGenerationUtils::GetNextOpenUVChannel(UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 13–46

```
15 Если (!StaticMesh->IsMeshDescriptionValid(LODIndex))
17   Возвращает -1
20 Объявляет — FMeshDescription* Mesh = StaticMesh->GetMeshDescription(LODIndex);
21 Объявляет — int32 NumberOfUVs = StaticMesh->GetNumUVChannels(LODIndex);
22 Объявляет — int32 FirstEmptyUVs = 0;
24 Цикл — for (; FirstEmptyUVs < NumberOfUVs; ++FirstEmptyUVs)
26   Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> UVChannels = Mesh->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
27   Объявляет — const FVector2f DefValue = UVChannels.GetDefaultValue();
28   Объявляет — bool bHasNonDefaultValue = false;
30   Перебор — for (FVertexInstanceID InstanceID : Mesh->VertexInstances().GetElementIDs())
32     Если (UVChannels.Get(InstanceID, FirstEmptyUVs) != DefValue)
34       Записывает в bHasNonDefaultValue значение true
35       Выходит из ближайшего цикла или switch — break;
39   Если (!bHasNonDefaultValue)
42     Выходит из ближайшего цикла или switch — break;
45 Возвращает FirstEmptyUVs < MAX_MESH_TEXTURE_COORDS_MD ? FirstEmptyUVs : -1
```

<a id="sym-195218"></a>

## UVGenerationUtils::SetupGeneratedLightmapUVResolution

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/UVTools/UVGenerationUtils.cpp, строка 48 · function

```
void UVGenerationUtils::SetupGeneratedLightmapUVResolution(UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 48–69

```
50 Если (!StaticMesh->IsMeshDescriptionValid(LODIndex))
52   Завершает вызов без значения
55 Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(LODIndex).BuildSettings;
56 Объявляет — FMeshDescription& Mesh = *StaticMesh->GetMeshDescription(LODIndex);
59 Объявляет — float ComparisonThreshold = BuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
60 Объявляет — FOverlappingCorners OverlappingCorners;
61 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, Mesh, ComparisonThreshold)
64 Объявляет — int32 ChartCount = FStaticMeshOperations::GetUVChartCount(Mesh, BuildSettings.SrcLightmapIndex, ELightmapUVVersion::Latest, OverlappingCorners);
65 Объявляет — const int32 AbsoluteMinResolution = 1 << FMath::CeilLogTwo(FMath::Sqrt(static_cast<float>(ChartCount)));
66 Объявляет — const int32 LightmapResolution = FMath::Clamp(BuildSettings.MinLightmapResolution, AbsoluteMinResolution, 512);
68 Записывает в BuildSettings.MinLightmapResolution значение LightmapResolution
```

<a id="sym-195219"></a>

## DatasmithImportFactoryHelper::LoadJsonFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImportFactoryHelper.cpp, строка 23 · function

```
TSharedPtr<FJsonObject> DatasmithImportFactoryHelper::LoadJsonFile(const FString & JsonFilename)
```

AST · строки 23–48

```
25 Объявляет — FArchive* FileAr = IFileManager::Get().CreateFileReader(*JsonFilename);
26 Если (FileAr)
28   Объявляет — TSharedPtr<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
30   Операция — using FJsonReader = TJsonReader<TCHAR>;
31   Операция — using FJsonReaderFactory = TJsonReaderFactory<TCHAR>;
33   Объявляет — TSharedRef<FJsonReader> Reader = FJsonReaderFactory::Create(FileAr);
34   Объявляет — bool bJsonLoaded = FJsonSerializer::Deserialize(Reader, RootJsonObject);
35   Вызывает FileAr->Close()
37   Операция — delete FileAr
39   Если (!bJsonLoaded)
41     Возвращает TSharedPtr<FJsonObject>()
44   Возвращает RootJsonObject
47 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-195220"></a>

## DatasmithImportFactoryHelper::ComputeBounds

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImportFactoryHelper.cpp, строка 50 · function

```
void DatasmithImportFactoryHelper::ComputeBounds(USceneComponent * ActorComponent,FBox & Bounds)
```

AST · строки 50–70

```
52 Если ( !ActorComponent )
54   Завершает вызов без значения
57 Объявляет — const UPrimitiveComponent* PrimComp = Cast<const UPrimitiveComponent>(ActorComponent);
58 Если (PrimComp)
60   Если ( PrimComp->IsRegistered() && !PrimComp->bHiddenInGame )
62     Обновляет Bounds операцией += с PrimComp->Bounds.GetBox()
66 Перебор — for ( USceneComponent* ChildComponent : ActorComponent->GetAttachChildren() )
68   Вызывает ComputeBounds( ChildComponent, Bounds )
```

<a id="sym-195221"></a>

## DatasmithImportFactoryHelper::SetupSceneViewport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImportFactoryHelper.cpp, строка 72 · function

```
void DatasmithImportFactoryHelper::SetupSceneViewport(AActor * SceneActor,TArray<FAssetData> & AssetDataList)
```

AST · строки 72–115

```
74 Если ( !GCurrentLevelEditingViewportClient || !GEditor->GetActiveViewport())
76   Завершает вызов без значения
79 Объявляет — bool bFoundAViewComponent = false;
81 Объявляет — TOptional< TWeakObjectPtr< AActor > > OriginalActorLock;
82 Если ( FLevelEditorViewportClient::FindViewComponentForActor( SceneActor ) )
84   Записывает в OriginalActorLock значение GCurrentLevelEditingViewportClient->GetActiveActorLock()
85   Вызывает GCurrentLevelEditingViewportClient->SetActorLock( SceneActor )
86   Записывает в bFoundAViewComponent значение true
89 Если ( !bFoundAViewComponent )
91   Объявляет — FBox Bounds( ForceInit );
92   Вызывает ComputeBounds( SceneActor->GetRootComponent(), Bounds )
94   Вызывает GCurrentLevelEditingViewportClient->FocusViewportOnBox( Bounds, true )
97 Объявляет — bool bIsInGameView = GCurrentLevelEditingViewportClient->IsInGameView();
98 Вызывает GCurrentLevelEditingViewportClient->SetGameView( true )
99 Вызывает GCurrentLevelEditingViewportClient->SetIsCameraCut()
102 Если ( OriginalActorLock )
105   Записывает в GCurrentLevelEditingViewportClient->ViewFOV значение GCurrentLevelEditingViewportClient->FOVAngle
107   Вызывает GCurrentLevelEditingViewportClient->SetActorLock( OriginalActorLock->Get() )
108   Вызывает GCurrentLevelEditingViewportClient->UpdateViewForLockedActor()
111   Вызывает GEditor->RemovePerspectiveViewRotation( true, true, false )
114 Вызывает GCurrentLevelEditingViewportClient->SetGameView( bIsInGameView )
```

<a id="sym-195222"></a>

## DatasmithImportFactoryHelper::LoadJsonFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImportFactoryHelper.h, строка 15 · prototype

```
TSharedPtr<FJsonObject> DatasmithImportFactoryHelper::LoadJsonFile(const FString & JsonFilename)
```

[Разбор связанной реализации](symbols-0196.md#sym-195219)

<a id="sym-195223"></a>

## DatasmithImportFactoryHelper::ComputeBounds

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImportFactoryHelper.h, строка 17 · prototype

```
void DatasmithImportFactoryHelper::ComputeBounds(USceneComponent * ActorComponent,FBox & Bounds)
```

[Разбор связанной реализации](symbols-0196.md#sym-195220)

<a id="sym-195224"></a>

## DatasmithImportFactoryHelper::SetupSceneViewport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImportFactoryHelper.h, строка 19 · prototype

```
void DatasmithImportFactoryHelper::SetupSceneViewport(AActor * SceneActor,TArray<FAssetData> & AssetDataList)
```

[Разбор связанной реализации](symbols-0196.md#sym-195221)

<a id="sym-195225"></a>

## UE::DatasmithImporterImpl::Private::FDatasmithWriter::FDatasmithWriter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 84 · function

```
UE::DatasmithImporterImpl::Private::FDatasmithWriter::FDatasmithWriter(UObject & Object,TArray<uint8> & Bytes)
```

AST · строки 84–94

```
85 Инициализирует — : FObjectWriter(Bytes)
87 Вызывает SetIsLoading(false)
88 Вызывает SetIsSaving(true)
89 Вызывает SetIsPersistent(true)
91 Вызывает SetPortFlags(GetPortFlags() | PPF_Duplicate)
93 Вызывает Object.Serialize(*this)
```

<a id="sym-195226"></a>

## UE::DatasmithImporterImpl::Private::FDatasmithReader::FDatasmithReader

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 100 · function

```
UE::DatasmithImporterImpl::Private::FDatasmithReader::FDatasmithReader(UObject & Object,const TArray<uint8> & Bytes)
```

AST · строки 100–110

```
101 Инициализирует — : FObjectReader(Bytes)
103 Вызывает SetIsLoading(true)
104 Вызывает SetIsSaving(false)
105 Вызывает SetIsPersistent(true)
107 Вызывает SetPortFlags(GetPortFlags() | PPF_Duplicate)
109 Вызывает Object.Serialize(*this)
```

<a id="sym-195227"></a>

## FDatasmithImporterImpl::ReportProgress

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 114 · function

```
void FDatasmithImporterImpl::ReportProgress(FScopedSlowTask * SlowTask,const float ExpectedWorkThisFrame,const FText & Text)
```

AST · строки 114–120

```
116 Если (SlowTask)
118   Вызывает SlowTask->EnterProgressFrame(ExpectedWorkThisFrame, Text)
```

<a id="sym-195228"></a>

## FDatasmithImporterImpl::HasUserCancelledTask

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 122 · function

```
bool FDatasmithImporterImpl::HasUserCancelledTask(FFeedbackContext * FeedbackContext)
```

AST · строки 122–130

```
124 Если (FeedbackContext)
126   Возвращает FeedbackContext->ReceivedUserCancel()
129 Возвращает false
```

<a id="sym-195229"></a>

## FDatasmithImporterImpl::PublicizeAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 132 · function

```
UObject * FDatasmithImporterImpl::PublicizeAsset(UObject * SourceAsset,const TCHAR * DestinationPath,UObject * ExistingAsset)
```

AST · строки 132–235

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithImporterImpl::PublicizeAsset)
136 Объявляет — UPackage* DestinationPackage = nullptr;
138 Объявляет — const FString AssetName = UPackageTools::SanitizePackageName(SourceAsset->GetName());
140 Если ( !ExistingAsset )
142   Объявляет — FString SanitizedDestinationPath = UPackageTools::SanitizePackageName( DestinationPath );
143   Объявляет — bool bPathIsComplete = AssetName == FPaths::GetBaseFilename( SanitizedDestinationPath );
144   Объявляет — FString DestinationPackagePath = bPathIsComplete ? SanitizedDestinationPath : FPaths::Combine( SanitizedDestinationPath, AssetName );
145   Объявляет — FString DestinationAssetPath = DestinationPackagePath + TEXT(".") + AssetName;
146   Записывает в ExistingAsset значение FDatasmithImporterUtils::FindObject<UObject>( nullptr, DestinationAssetPath )
148   Записывает в DestinationPackage значение ExistingAsset ? ExistingAsset->GetOutermost() : CreatePackage( *DestinationPackagePath )
150 Иначе
152   Записывает в DestinationPackage значение ExistingAsset->GetOutermost()
156 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
157 Если (ExistingAsset && AssetEditorSubsystem->FindEditorForAsset(ExistingAsset, false) != nullptr)
159   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(ExistingAsset)
162 Вызывает DestinationPackage->FullyLoad()
164 Объявляет — UObject* DestinationAsset = ExistingAsset;
166 Объявляет — FString OldAssetPathName;
169 Если ( ExistingAsset != nullptr && ExistingAsset != SourceAsset )
171   Записывает в OldAssetPathName значение ExistingAsset->GetPathName()
173   Записывает в DestinationAsset значение FDatasmithImporterUtils::DuplicateObject( SourceAsset, DestinationPackage, ExistingAsset->GetFName() )
176   Если ( ExistingAsset->GetFName() != SourceAsset->GetFName() )
178     Если (DestinationAsset->Rename(*AssetName, DestinationPackage, REN_Test))
180       Вызывает DestinationAsset->Rename(*AssetName, DestinationPackage, REN_DontCreateRedirectors | REN_NonTransactional)
185     Иначе
187       Объявляет — const UObject* ExistingObject = StaticFindObject(nullptr, DestinationPackage, AssetName, EFindObjectFlags::ExactClass);
188       Вызывает UE_LOGF(LogDatasmithImport, Warning, "Renaming %ls to %ls failed because the latter already exists.", *DestinationAsset->GetFullName(), *ExistingObject->GetFullName())
190       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
192       Объявляет — FString NewAssetName;
193       Объявляет — FString DestinationPackagePath;
194       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DestinationPackage->GetPathName(), TEXT(""), DestinationPackagePath, NewAssetName)
196       Записывает в DestinationPackage значение CreatePackage(*DestinationPackagePath)
197       Вызывает DestinationAsset->Rename(*NewAssetName, DestinationPackage, REN_DontCreateRedirectors | REN_NonTransactional)
199       Вызывает UE_LOGF(LogDatasmithImport, Log, "Asset has been renamed to %ls.", *(DestinationPackagePath + TEXT(".") + NewAssetName))
203   Если ( UStaticMesh* DestinationMesh = Cast< UStaticMesh >( DestinationAsset ) )
206     Цикл — for ( TObjectIterator< UStaticMeshComponent > It; It; ++It )
208       Если ( It->GetStaticMesh() == DestinationMesh )
210         Вызывает It->FixupOverrideColorsIfNecessary( true )
211         Вызывает It->InvalidateLightingCache()
216 Иначе
218   Вызывает SourceAsset->Rename( *AssetName, DestinationPackage, REN_DontCreateRedirectors | REN_NonTransactional )
219   Записывает в DestinationAsset значение SourceAsset
222 Вызывает DestinationAsset->SetFlags( RF_Public )
223 Вызывает DestinationAsset->MarkPackageDirty()
225 Если ( !ExistingAsset )
227   Вызывает FAssetRegistryModule::AssetCreated( DestinationAsset )
229 Иначе
229   Если ( !OldAssetPathName.IsEmpty() )
231     Вызывает FAssetRegistryModule::AssetRenamed( DestinationAsset, OldAssetPathName )
234 Возвращает DestinationAsset
```

<a id="sym-195230"></a>

## FDatasmithImporterImpl::CheckAssetPersistenceValidity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 237 · function

```
void FDatasmithImporterImpl::CheckAssetPersistenceValidity(UObject * Asset,FDatasmithImportContext & ImportContext)
```

AST · строки 237–248

```
239 Если (Asset == nullptr)
241   Завершает вызов без значения
244 Объявляет — UPackage* Package = Asset->GetOutermost();
245 Объявляет — const FString PackageName = Package->GetName();
247 Вызывает CheckAssetPersistenceValidity(PackageName, ImportContext, Asset->IsA<UWorld>() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension())
```

<a id="sym-195231"></a>

## FDatasmithImporterImpl::SetTexturesMode

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 251 · function

```
void FDatasmithImporterImpl::SetTexturesMode(FDatasmithImportContext & ImportContext)
```

AST · строки 251–359

```
253 Объявляет — const int32 TexturesCount = ImportContext.FilteredScene->GetTexturesCount();
254 Объявляет — const int32 MaterialsCount = ImportContext.FilteredScene->GetMaterialsCount();
256 Объявляет — FFeedbackContext* FeedbackContext = ImportContext.FeedbackContext;
257 Цикл — for ( int32 TextureIndex = 0; TextureIndex < TexturesCount && !ImportContext.bUserCancelled; ++TextureIndex )
259   Если (FDatasmithImporterImpl::HasUserCancelledTask(ImportContext.FeedbackContext))
261     Записывает в ImportContext.bUserCancelled значение true
264   Объявляет — TSharedPtr< IDatasmithTextureElement > TextureElement = ImportContext.FilteredScene->GetTexture( TextureIndex );
265   Если (TextureElement->GetTextureMode() == EDatasmithTextureMode::Ies)
267     Переходит к следующей итерации — continue;
270   Объявляет — const FString TextureName = ObjectTools::SanitizeObjectName( TextureElement->GetName() );
272   Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < MaterialsCount; ++MaterialIndex )
274     Объявляет — const TSharedPtr< IDatasmithBaseMaterialElement >& BaseMaterialElement = ImportContext.FilteredScene->GetMaterial( MaterialIndex );
276     Если ( BaseMaterialElement->IsA( EDatasmithElementType::Material ) )
278       Объявляет — const TSharedPtr< IDatasmithMaterialElement >& MaterialElement = StaticCastSharedPtr< IDatasmithMaterialElement >( BaseMaterialElement );
280       Цикл — for ( int32 s = 0; s < MaterialElement->GetShadersCount(); ++s )
282         Объявляет — const TSharedPtr< IDatasmithShaderElement >& ShaderElement = MaterialElement->GetShader(s);
284         Если ( FCString::Strlen( ShaderElement->GetDiffuseTexture() ) > 0 && ShaderElement->GetDiffuseTexture() == TextureName)
286           Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::Diffuse)
288         Иначе
288           Если ( FCString::Strlen( ShaderElement->GetReflectanceTexture() ) > 0 && ShaderElement->GetReflectanceTexture() == TextureName)
290             Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::Specular)
292           Иначе
292             Если ( FCString::Strlen( ShaderElement->GetNormalTexture() ) > 0 && ShaderElement->GetNormalTexture() == TextureName)
294               Если (!ShaderElement->GetNormalTextureSampler().bInvert)
296                 Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::Normal)
298               Иначе
300                 Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::NormalGreenInv)
305     Иначе
305       Если ( BaseMaterialElement->IsA( EDatasmithElementType::UEPbrMaterial ) )
307         Объявляет — const TSharedPtr< IDatasmithUEPbrMaterialElement >& MaterialElement = StaticCastSharedPtr< IDatasmithUEPbrMaterialElement >( BaseMaterialElement );
309         Объявляет — TFunction< bool( IDatasmithMaterialExpression* ) > IsTextureConnected;
310         Записывает в IsTextureConnected значение [ &TextureName, &IsTextureConnected ]( IDatasmithMaterialExpression* MaterialExpression ) -> bool { if ( !MaterialExpression ) { return false; } if ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::Texture ) ) { IDatasmithMaterialExpressionTexture* TextureExpression = static_cast< IDatasmithMaterialExpressionTexture* >( MaterialExpression ); if ( TextureExpression->GetTexturePathName() == TextureName ) { return true; } } for ( int32 InputIndex = 0; InputIndex < MaterialExpression->GetInputCount(); ++InputIndex ) { IDatasmithMaterialExpression* ConnectedExpression = MaterialExpression->GetInput( InputIndex )->GetExpression(); if ( ConnectedExpression && IsTextureConnected( ConnectedExpression ) ) { return true; } } return false; }
340         Если ( IsTextureConnected( MaterialElement->GetBaseColor().GetExpression() ) )
342           Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::Diffuse)
344         Иначе
344           Если ( IsTextureConnected( MaterialElement->GetSpecular().GetExpression() ) )
346             Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::Specular)
348           Иначе
348             Если ( IsTextureConnected( MaterialElement->GetNormal().GetExpression() ) )
350               Если ( TextureElement->GetTextureMode() != EDatasmithTextureMode::Bump && TextureElement->GetTextureMode() != EDatasmithTextureMode::NormalGreenInv)
353                 Вызывает TextureElement->SetTextureMode(EDatasmithTextureMode::Normal)
```

<a id="sym-195232"></a>

## FDatasmithImporterImpl::SetTexturesMode::__anonefe3c8e70102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 311 · function

```
bool FDatasmithImporterImpl::SetTexturesMode::__anonefe3c8e70102( IDatasmithMaterialExpression* MaterialExpression )
```

Лямбда AST · строки 311–338

```
310 Захват лямбды — [ &TextureName, &IsTextureConnected ]
312 Если ( !MaterialExpression )
314   Возвращает false
317 Если ( MaterialExpression->IsSubType( EDatasmithMaterialExpressionType::Texture ) )
319   Объявляет — IDatasmithMaterialExpressionTexture* TextureExpression = static_cast< IDatasmithMaterialExpressionTexture* >( MaterialExpression );
321   Если ( TextureExpression->GetTexturePathName() == TextureName )
323     Возвращает true
327 Цикл — for ( int32 InputIndex = 0; InputIndex < MaterialExpression->GetInputCount(); ++InputIndex )
329   Объявляет — IDatasmithMaterialExpression* ConnectedExpression = MaterialExpression->GetInput( InputIndex )->GetExpression();
331   Если ( ConnectedExpression && IsTextureConnected( ConnectedExpression ) )
333     Возвращает true
337 Возвращает false
```

<a id="sym-195233"></a>

## FDatasmithImporterImpl::CompileMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 361 · function

```
void FDatasmithImporterImpl::CompileMaterial(UObject * Material,FMaterialUpdateContext * MaterialUpdateContext)
```

AST · строки 361–408

```
363 Если ( !Material->IsA< UMaterialInterface >() && !Material->IsA< UMaterialFunctionInterface >() )
365   Завершает вызов без значения
368 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithImporterImpl::CompileMaterial)
370 Объявляет — TUniquePtr<FMaterialUpdateContext> LocalMaterialUpdateContext;
371 Если (MaterialUpdateContext == nullptr)
373   Записывает в LocalMaterialUpdateContext значение MakeUnique<FMaterialUpdateContext>()
374   Записывает в MaterialUpdateContext значение LocalMaterialUpdateContext.Get()
377 Если ( UMaterialInterface* MaterialInterface = Cast< UMaterialInterface >( Material ) )
379   Вызывает MaterialUpdateContext->AddMaterialInterface( MaterialInterface )
382 Если ( UMaterialInstanceConstant* ConstantMaterialInstance = Cast< UMaterialInstanceConstant >( Material ) )
385   Если ( ConstantMaterialInstance->BasePropertyOverrides.bOverride_BlendMode == true )
387     Вызывает ConstantMaterialInstance->ForceRecompileForRendering()
389   Иначе
392     Объявляет — FStaticParameterSet StaticParameters;
393     Вызывает ConstantMaterialInstance->GetStaticParameterValues( StaticParameters )
395     Перебор — for ( FStaticSwitchParameter& Switch : StaticParameters.StaticSwitchParameters )
397       Если ( Switch.bOverride )
399         Вызывает ConstantMaterialInstance->ForceRecompileForRendering()
400         Выходит из ближайшего цикла или switch — break;
406 Вызывает Material->PreEditChange( nullptr )
407 Вызывает Material->PostEditChange()
```

<a id="sym-195234"></a>

## FDatasmithImporterImpl::FixReferencesForObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 410 · function

```
void FDatasmithImporterImpl::FixReferencesForObject(UObject * Object,const TMap<UObject *,UObject * > & ReferencesToRemap)
```

AST · строки 410–417

```
412 Если ( ReferencesToRemap.Num() > 0 )
414   Объявляет — constexpr EArchiveReplaceObjectFlags ReplaceFlags = (EArchiveReplaceObjectFlags::IgnoreOuterRef | EArchiveReplaceObjectFlags::IgnoreArchetypeRef);
415   Объявляет — FArchiveReplaceObjectRef< UObject > ArchiveReplaceObjectRef( Object, ReferencesToRemap, ReplaceFlags);
```

<a id="sym-195235"></a>

## FDatasmithImporterImpl::MigrateTemplates

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 425 · function

```
TArray<FDatasmithImporterImpl::FMigratedTemplatePairType> FDatasmithImporterImpl::MigrateTemplates(UObject * SourceObject,UObject * DestinationObject,const TMap<UObject *,UObject * > * ReferencesToRemap,bool bIsForActor)
```

AST · строки 425–470

```
427 Объявляет — TArray< FMigratedTemplatePairType > Results;
429 Если ( !SourceObject )
431   Возвращает Results
434 Объявляет — TMap< TSubclassOf< UDatasmithObjectTemplate >, TObjectPtr<UDatasmithObjectTemplate> >* SourceTemplates = FDatasmithObjectTemplateUtils::FindOrCreateObjectTemplates( SourceObject );
436 Если ( !SourceTemplates )
438   Возвращает Results
441 Перебор — for ( const TPair< TSubclassOf< UDatasmithObjectTemplate >, TObjectPtr<UDatasmithObjectTemplate> >& SourceTemplatePair : *SourceTemplates )
443   Если ( bIsForActor == SourceTemplatePair.Value->bIsActorTemplate )
445     Объявляет — FMigratedTemplatePairType& Result = Results.AddDefaulted_GetRef();
447     Объявляет — TStrongObjectPtr< UDatasmithObjectTemplate > SourceTemplate{ NewObject< UDatasmithObjectTemplate >(GetTransientPackage(), SourceTemplatePair.Key.Get()) };
449     Вызывает SourceTemplate->Load(SourceObject)
451     Если ( ReferencesToRemap )
453       Вызывает FixReferencesForObject(SourceTemplate.Get(), *ReferencesToRemap)
456     Записывает в Result.Key значение SourceTemplate
458     Если (IsValid(DestinationObject) && !DestinationObject->IsUnreachable())
460       Записывает в Result.Value значение TStrongObjectPtr< UDatasmithObjectTemplate >(UDatasmithObjectTemplate::GetDifference( DestinationObject, SourceTemplate.Get()))
462     Иначе
464       Записывает в Result.Value значение SourceTemplate
469 Возвращает Results
```

<a id="sym-195236"></a>

## FDatasmithImporterImpl::ApplyMigratedTemplates

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 480 · function

```
void FDatasmithImporterImpl::ApplyMigratedTemplates(TArray<FMigratedTemplatePairType> & MigratedTemplates,UObject * DestinationObject)
```

AST · строки 480–491

```
482 Перебор — for ( FMigratedTemplatePairType& MigratedTemplate : MigratedTemplates )
484   Объявляет — UDatasmithObjectTemplate* SourceTemplate = MigratedTemplate.Key.Get();
485   Объявляет — UDatasmithObjectTemplate* DestinationTemplate = MigratedTemplate.Value.Get();
487   Вызывает DestinationTemplate->Apply(DestinationObject, true)
488   Вызывает FDatasmithObjectTemplateUtils::SetObjectTemplate(DestinationObject, SourceTemplate)
```

<a id="sym-195237"></a>

## FDatasmithImporterImpl::FinalizeAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 493 · function

```
UObject * FDatasmithImporterImpl::FinalizeAsset(UObject * SourceAsset,const TCHAR * AssetPath,UObject * ExistingAsset,TMap<UObject *,UObject * > * ReferencesToRemap)
```

AST · строки 493–512

```
495 Если ( ReferencesToRemap )
497   Вызывает FixReferencesForObject( SourceAsset, *ReferencesToRemap )
500 Объявляет — TArray< FMigratedTemplatePairType > MigratedTemplates = MigrateTemplates( SourceAsset, ExistingAsset, ReferencesToRemap, false );
502 Объявляет — UObject* FinalAsset = PublicizeAsset( SourceAsset, AssetPath, ExistingAsset );
504 Вызывает ApplyMigratedTemplates( MigratedTemplates, FinalAsset )
506 Если ( ReferencesToRemap && SourceAsset && SourceAsset != FinalAsset )
508   Вызывает ReferencesToRemap->Add( SourceAsset, FinalAsset )
511 Возвращает FinalAsset
```

<a id="sym-195238"></a>

## FDatasmithImporterImpl::DeleteImportSceneActorIfNeeded

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 514 · function

```
void FDatasmithImporterImpl::DeleteImportSceneActorIfNeeded(FDatasmithActorImportContext & ActorContext,bool bForce)
```

AST · строки 514–543

```
516 Объявляет — auto& ImportSceneActor = ActorContext.ImportSceneActor;
517 Если ( !ActorContext.FinalSceneActors.Contains(ImportSceneActor) || bForce )
519   Если ( ImportSceneActor )
522     Объявляет — TArray< TSoftObjectPtr< AActor > > RelatedActors;
523     Вызывает ImportSceneActor->RelatedActors.GenerateValueArray( RelatedActors )
525     Записывает в ImportSceneActor->Scene значение nullptr
526     Вызывает ImportSceneActor->RelatedActors.Empty()
528     Цикл с условием — while(RelatedActors.Num() > 0)
530       Объявляет — TSoftObjectPtr< AActor > ActorPtr = RelatedActors.Pop(EAllowShrinking::No);
531       Если (AActor* RelatedActor = ActorPtr.Get())
533         Вызывает FDatasmithImporterUtils::DeleteActor( *RelatedActor )
537     Вызывает FDatasmithImporterUtils::DeleteActor( *ImportSceneActor )
540     Записывает в ImportSceneActor значение nullptr
```

<a id="sym-195239"></a>

## FDatasmithImporterImpl::PublicizeComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 545 · function

```
UActorComponent * FDatasmithImporterImpl::PublicizeComponent(UActorComponent & SourceComponent,UActorComponent * DestinationComponent,AActor & DestinationActor,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer)
```

AST · строки 545–590

```
547 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithImporterImpl::PublicizeComponent)
549 Если ( !SourceComponent.HasAnyFlags( RF_Transient | RF_TextExportTransient | RF_DuplicateTransient ) )
551   Если (!DestinationComponent || !IsValidChecked(DestinationComponent) || DestinationComponent->IsUnreachable())
553     Если (DestinationComponent)
556       Вызывает DestinationComponent->Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_NonTransactional)
559     Если ( UActorComponent* OldComponent = static_cast<UActorComponent*>( FindObjectWithOuter( &DestinationActor, UActorComponent::StaticClass(), SourceComponent.GetFName() ) ) )
561       Вызывает OldComponent->DestroyComponent( true )
563       Вызывает OldComponent->Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_NonTransactional)
567     Записывает в DestinationComponent значение NewObject<UActorComponent>(&DestinationActor, SourceComponent.GetClass(), SourceComponent.GetFName(), RF_Transactional)
570   Вызывает check(DestinationComponent)
572   Если ( &SourceComponent != DestinationComponent )
574     Вызывает CopyObject( SourceComponent, *DestinationComponent, ReusableBuffer )
576     Если ( DestinationComponent->GetFName() != SourceComponent.GetFName() )
578       Вызывает DestinationComponent->Rename( *SourceComponent.GetName() )
582   Вызывает ReferencesToRemap.Add(&SourceComponent, DestinationComponent)
584   Вызывает PublicizeSubObjects( SourceComponent, *DestinationComponent, ReferencesToRemap, ReusableBuffer )
586   Возвращает DestinationComponent
589 Возвращает nullptr
```

<a id="sym-195240"></a>

## FDatasmithImporterImpl::FinalizeSceneComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 592 · function

```
USceneComponent * FDatasmithImporterImpl::FinalizeSceneComponent(FDatasmithImportContext & ImportContext,USceneComponent & SourceComponent,AActor & DestinationActor,USceneComponent * DestinationParent,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer,TArray<TPair<USceneComponent &,TArray<FMigratedTemplatePairType>>> & ComponentsToApplyMigratedTemplate)
```

AST · строки 592–679

```
595 Объявляет — USceneComponent* DestinationComponent = static_cast<USceneComponent*>( StaticFindObjectFastSafe(SourceComponent.GetClass(), &DestinationActor, SourceComponent.GetFName(), EFindObjectFlags::ExactClass) );
597 Объявляет — FName SourceComponentDatasmithId = FDatasmithImporterUtils::GetDatasmithElementId(&SourceComponent);
599 Если ( SourceComponentDatasmithId.IsNone() )
602   Если ( !DestinationComponent || !IsValidChecked(DestinationComponent) || DestinationComponent->IsUnreachable() )
604     Записывает в DestinationComponent значение static_cast<USceneComponent*> ( PublicizeComponent(SourceComponent, DestinationComponent, DestinationActor, ReferencesToRemap, ReusableBuffer) )
605     Если ( DestinationComponent )
608       Вызывает DestinationComponent->UpdateComponentToWorld()
612 Иначе
615   Если ( !DestinationComponent )
622     Перебор — for ( UActorComponent* Component : DestinationActor.GetInstanceComponents() )
624       Если ( Component && ( Component->GetClass() == SourceComponent.GetClass() ) )
626         Объявляет — FName ComponentDatasmithId = FDatasmithImporterUtils::GetDatasmithElementId( Component );
627         Если ( ComponentDatasmithId.IsEqual( SourceComponentDatasmithId ) )
629           Записывает в DestinationComponent значение static_cast< USceneComponent* >( Component )
630           Выходит из ближайшего цикла или switch — break;
636     Если (DestinationComponent)
638       Если (UActorComponent* OldComponent = static_cast<UActorComponent*>(FindObjectWithOuter(&DestinationActor, UActorComponent::StaticClass(), SourceComponent.GetFName())))
642         Вызывает OldComponent->Rename(nullptr, OldComponent->GetOuter(), REN_DontCreateRedirectors | REN_NonTransactional)
647   Объявляет — TArray< FMigratedTemplatePairType > MigratedTemplates = MigrateTemplates( &SourceComponent, DestinationComponent, &ReferencesToRemap, false );
654   Записывает в DestinationComponent значение static_cast< USceneComponent* > ( PublicizeComponent( SourceComponent, DestinationComponent, DestinationActor, ReferencesToRemap, ReusableBuffer ) )
656   Если ( DestinationComponent )
658     Вызывает ComponentsToApplyMigratedTemplate.Emplace( *DestinationComponent, MoveTemp(MigratedTemplates) )
662 Объявляет — USceneComponent* AttachParentForChildren = DestinationComponent ? nullptr : DestinationParent;
663 Перебор — for ( USceneComponent* Child : SourceComponent.GetAttachChildren() )
666   Если ( Child && Child->GetOuter() == SourceComponent.GetOuter() )
668     Если ( USceneComponent* DestinationChild = FinalizeSceneComponent( ImportContext, *Child, DestinationActor, AttachParentForChildren, ReferencesToRemap, ReusableBuffer, ComponentsToApplyMigratedTemplate))
670       Если ( AttachParentForChildren )
672         Вызывает DestinationChild->AttachToComponent(AttachParentForChildren, FAttachmentTransformRules::KeepRelativeTransform)
678 Возвращает DestinationComponent
```

<a id="sym-195241"></a>

## FDatasmithImporterImpl::FinalizeComponents

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 681 · function

```
void FDatasmithImporterImpl::FinalizeComponents(FDatasmithImportContext & ImportContext,AActor & SourceActor,AActor & DestinationActor,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer,TArray<TPair<USceneComponent &,TArray<FMigratedTemplatePairType>>> & ComponentsToApplyMigratedTemplate)
```

AST · строки 681–714

```
683 Объявляет — USceneComponent* ParentComponent = nullptr;
686 Объявляет — UObject** ObjectPtr = ReferencesToRemap.Find( SourceActor.GetRootComponent()->GetAttachParent() );
687 Если ( ObjectPtr )
689   Записывает в ParentComponent значение Cast<USceneComponent>( *ObjectPtr )
694 Объявляет — USceneComponent* RootComponent = SourceActor.GetRootComponent();
695 Если ( RootComponent )
697   Вызывает FinalizeSceneComponent( ImportContext, *RootComponent, DestinationActor, ParentComponent, ReferencesToRemap, ReusableBuffer, ComponentsToApplyMigratedTemplate )
702 Перебор — for ( UActorComponent* SourceComponent : SourceActor.GetComponents() )
705   Если ( SourceComponent && !SourceComponent->GetClass()->IsChildOf<USceneComponent>() )
707     Объявляет — UActorComponent* DestinationComponent = static_cast< UActorComponent* >( FindObjectWithOuter( &DestinationActor, SourceComponent->GetClass(), SourceComponent->GetFName() ) );
708     Если (!DestinationComponent)
710       Записывает в DestinationComponent значение PublicizeComponent( *SourceComponent, DestinationComponent, DestinationActor, ReferencesToRemap, ReusableBuffer )
```

<a id="sym-195242"></a>

## FDatasmithImporterImpl::PublicizeSubObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 716 · function

```
void FDatasmithImporterImpl::PublicizeSubObjects(UObject & SourceObject,UObject & DestinationObject,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer)
```

AST · строки 716–752

```
718 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatasmithImporterImpl::PublicizeSubObjects)
719 Объявляет — TArray<UObject*> SourceSubObjects;
720 Вызывает ForEachObjectWithOuter( &SourceObject, [&SourceSubObjects](UObject* SourceSubObject) { SourceSubObjects.Add(SourceSubObject); } , EGetObjectsFlags::None)
726 Перебор — for(UObject* SourceSubObject : SourceSubObjects)
729   Если ( !SourceSubObject->IsA<UActorComponent>() && !SourceSubObject->HasAnyFlags( RF_Transient | RF_TextExportTransient | RF_DuplicateTransient | RF_BeginDestroyed | RF_FinishDestroyed ) )
731     Объявляет — UObject* DestinationSubObject = FindObjectFast<UObject>( &DestinationObject, SourceSubObject->GetFName() );
733     Если ( !DestinationSubObject || !IsValidChecked(DestinationSubObject) || DestinationSubObject->IsUnreachable() || DestinationSubObject->GetClass() != SourceSubObject->GetClass() )
735       Если ( DestinationSubObject )
738         Вызывает DestinationSubObject->Rename( nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional )
741       Записывает в DestinationSubObject значение NewObject<UObject>( &DestinationObject, SourceSubObject->GetClass(), SourceSubObject->GetFName(), SourceSubObject->GetFlags() )
744     Вызывает CopyObject( *SourceSubObject, *DestinationSubObject, ReusableBuffer )
746     Вызывает ReferencesToRemap.Add( SourceSubObject, DestinationSubObject )
748     Вызывает PublicizeSubObjects( *SourceSubObject, *DestinationSubObject, ReferencesToRemap, ReusableBuffer )
```

<a id="sym-195243"></a>

## FDatasmithImporterImpl::PublicizeSubObjects::__anonefe3c8e70202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 721 · function

```
FDatasmithImporterImpl::PublicizeSubObjects::__anonefe3c8e70202(UObject* SourceSubObject)
```

Лямбда AST · строки 721–723

```
720 Захват лямбды — [&SourceSubObjects]
722 Вызывает SourceSubObjects.Add(SourceSubObject)
```

<a id="sym-195244"></a>

## FDatasmithImporterImpl::CopyObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 754 · function

```
void FDatasmithImporterImpl::CopyObject(UObject & Source,UObject & Destination,TArray<uint8> & TempBuffer)
```

AST · строки 754–761

```
757 Вызывает TempBuffer.Reset()
758 Объявляет — using namespace UE::DatasmithImporterImpl::Private;
759 Объявляет — FDatasmithWriter DatasmithWriter( Source, TempBuffer );
760 Объявляет — FDatasmithReader DatasmithReader( Destination, TempBuffer );
```

<a id="sym-195245"></a>

## FDatasmithImporterImpl::GatherUnsupportedVirtualTexturesAndMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 763 · function

```
void FDatasmithImporterImpl::GatherUnsupportedVirtualTexturesAndMaterials(const TMap<TSharedRef<IDatasmithBaseMaterialElement>,UMaterialInterface * > & ImportedMaterials,TSet<UTexture2D * > & VirtualTexturesToConvert,TArray<UMaterial * > & MaterialsToRefreshAfterVirtualTextureConversion)
```

AST · строки 763–827

```
766 Объявляет — TMultiMap<UMaterial*, FMaterialParameterInfo> TextureParametersToConvertMap;
769 Перебор — for (const TPair< TSharedRef< IDatasmithBaseMaterialElement >, UMaterialInterface* >& ImportedMaterialPair : ImportedMaterials)
771   Объявляет — UMaterialInterface* CurrentMaterialInterface = ImportedMaterialPair.Value;
772   Объявляет — UMaterial* BaseMaterial = CurrentMaterialInterface->GetMaterial();
774   Если (!TextureParametersToConvertMap.Contains(BaseMaterial))
776     Объявляет — bool bRequiresTextureCheck = false;
777     Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
778     Объявляет — TArray<FGuid> Guids;
779     Вызывает BaseMaterial->GetAllTextureParameterInfo(OutParameterInfo, Guids)
781     Цикл — for (int32 ParameterInfoIndex = 0; ParameterInfoIndex < OutParameterInfo.Num(); ++ParameterInfoIndex)
783       Объявляет — UTexture* TextureParameter = nullptr;
785       Если (BaseMaterial->GetTextureParameterValue(OutParameterInfo[ParameterInfoIndex], TextureParameter) && VirtualTexturesToConvert.Contains(Cast<UTexture2D>(TextureParameter)))
787         Записывает в bRequiresTextureCheck значение true
788         Вызывает TextureParametersToConvertMap.Add(BaseMaterial, OutParameterInfo[ParameterInfoIndex])
792     Если (bRequiresTextureCheck)
794       Вызывает MaterialsToRefreshAfterVirtualTextureConversion.Add(BaseMaterial)
796     Иначе
799       Вызывает TextureParametersToConvertMap.Add(BaseMaterial, FMaterialParameterInfo())
802       Перебор — for (UObject* ReferencedTexture : BaseMaterial->GetReferencedTextures())
804         Если (VirtualTexturesToConvert.Contains(Cast<UTexture2D>(ReferencedTexture)))
806           Вызывает MaterialsToRefreshAfterVirtualTextureConversion.Add(BaseMaterial)
807           Выходит из ближайшего цикла или switch — break;
813   Цикл — for (auto ParameterInfoIt = TextureParametersToConvertMap.CreateKeyIterator(BaseMaterial); ParameterInfoIt; ++ParameterInfoIt)
815     Объявляет — UTexture* TextureParameter = nullptr;
817     Если (CurrentMaterialInterface->GetTextureParameterValue(ParameterInfoIt.Value(), TextureParameter) && TextureParameter && TextureParameter->VirtualTextureStreaming)
820       Если (UTexture2D* TextureToConvert = Cast<UTexture2D>(TextureParameter))
822         Вызывает VirtualTexturesToConvert.Add(TextureToConvert)
```

<a id="sym-195246"></a>

## FDatasmithImporterImpl::ConvertUnsupportedVirtualTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 829 · function

```
void FDatasmithImporterImpl::ConvertUnsupportedVirtualTexture(FDatasmithImportContext & ImportContext,TSet<UTexture2D * > & VirtualTexturesToConvert,const TMap<UObject *,UObject * > & ReferencesToRemap)
```

AST · строки 829–858

```
831 Объявляет — TArray<UMaterial*> MaterialsToRefreshAfterVirtualTextureConversion;
832 Вызывает GatherUnsupportedVirtualTexturesAndMaterials(ObjectPtrDecay(ImportContext.ImportedMaterials), ImportContext.AssetsContext.VirtualTexturesToConvert, MaterialsToRefreshAfterVirtualTextureConversion)
834 Если (VirtualTexturesToConvert.Num() != 0)
836   Перебор — for (UTexture2D*& TextureToConvert : VirtualTexturesToConvert)
838     Если (UObject* const* RemappedTexture = ReferencesToRemap.Find(TextureToConvert))
840       Записывает в TextureToConvert значение Cast<UTexture2D>(*RemappedTexture)
843     Вызывает ImportContext.LogWarning(FText::Format(LOCTEXT("DatasmithVirtualTextureConverted", "The imported texture {0} could not be imported as texture as it is not supported in all the materials using it."), FText::FromString(TextureToConvert->GetName())))
846   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialsToRefreshAfterVirtualTextureConversion.Num(); ++MaterialIndex)
848     Если (UObject* const* RemappedMaterial = ReferencesToRemap.Find(MaterialsToRefreshAfterVirtualTextureConversion[MaterialIndex]))
850       Записывает в MaterialsToRefreshAfterVirtualTextureConversion[MaterialIndex] значение Cast<UMaterial>(*RemappedMaterial)
854   Объявляет — TArray<UTexture2D*> TexturesToConvertList(VirtualTexturesToConvert.Array());
855   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
856   Вызывает AssetTools.ConvertVirtualTextures(TexturesToConvertList, true, &MaterialsToRefreshAfterVirtualTextureConversion)
```

<a id="sym-195247"></a>

## FDatasmithImporterImpl::FScopedFinalizeActorChanges::FScopedFinalizeActorChanges

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 860 · function

```
FDatasmithImporterImpl::FScopedFinalizeActorChanges::FScopedFinalizeActorChanges(AActor * InFinalizedActor,FDatasmithImportContext & InImportContext)
```

Границы Ctags · строки 860–872

```
865 Вызывает FinalizedActor->UnregisterAllComponents( /* bForReregister = */true)
868 Перебор — for (UActorComponent* Component : FinalizedActor->GetComponents())
870   Вызывает ComponentsToValidate.Add(Component)
```

<a id="sym-195248"></a>

## FDatasmithImporterImpl::FScopedFinalizeActorChanges::~FScopedFinalizeActorChanges

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 874 · function

```
FDatasmithImporterImpl::FScopedFinalizeActorChanges::~FScopedFinalizeActorChanges()
```

Границы Ctags · строки 874–887

```
876 Перебор — for (UActorComponent* Component : FinalizedActor->GetComponents())
878   Если (Component->IsRegistered() && ComponentsToValidate.Contains(Component))
880     Вызывает ensureMsgf(false, TEXT("All components should still be unregistered at this point. Otherwise some datasmith templates might not have been applied properly."))
881     Выходит из ближайшего цикла или switch — break;
885 Вызывает FinalizedActor->PostEditImport()
886 Вызывает FinalizedActor->PostEditChange()
```

<a id="sym-195249"></a>

## FDatasmithImporterImpl::CheckAssetPersistenceValidity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 889 · function

```
bool FDatasmithImporterImpl::CheckAssetPersistenceValidity(const FString & PackageName,FDatasmithImportContext & ImportContext,const FString & Extension)
```

AST · строки 889–899

```
891 Объявляет — FText OutReason;
892 Если (!CheckAssetPersistenceValidity(PackageName, ImportContext, Extension, OutReason))
894   Вызывает ImportContext.LogWarning(OutReason)
895   Возвращает false
898 Возвращает true
```

<a id="sym-195250"></a>

## FDatasmithImporterImpl::CheckAssetPersistenceValidity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.cpp, строка 901 · function

```
bool FDatasmithImporterImpl::CheckAssetPersistenceValidity(const FString & PackageName,FDatasmithImportContext & ImportContext,const FString & Extension,FText & OutReason)
```

AST · строки 901–983

```
904 Объявляет — const FString BasePackageFileName = FPackageName::LongPackageNameToFilename( PackageName );
905 Объявляет — const FString AbsolutePathToAsset = FPaths::ConvertRelativePathToFull( BasePackageFileName );
908 Объявляет — const FString FakeAbsolutePathToAsset = AbsolutePathToAsset + Extension;
910 Записывает в OutReason значение FText::GetEmpty()
913 Если ( FPlatformMisc::GetMaxPathLength() < FakeAbsolutePathToAsset.Len() )
915   Записывает в OutReason значение FText::Format(LOCTEXT("DatasmithImportInvalidLength", "Saving may partially fail because path for asset {0} is too long. Rename before saving."), FText::FromString( PackageName ))
918 Иначе
918   Если ( IFileManager::Get().FileExists( *FakeAbsolutePathToAsset ) )
920     Объявляет — FFileStatData FileStatData = IFileManager::Get().GetStatData( *FakeAbsolutePathToAsset );
921     Если ( FileStatData.bIsReadOnly )
924       Объявляет — bool bCanCheckedOut = false;
926       Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
927       Если (SourceControlProvider.IsAvailable() && SourceControlProvider.IsEnabled())
929         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), FakeAbsolutePathToAsset)
930         Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(FakeAbsolutePathToAsset, EStateCacheUsage::Use);
931         Если ( SourceControlState.IsValid() && SourceControlState->CanCheckout() )
934           Записывает в bCanCheckedOut значение true
938       Если (!bCanCheckedOut)
940         Записывает в OutReason значение FText::Format(LOCTEXT("DatasmithImportInvalidSaving", "Saving may partially fail because file asset {0} cannot be overwritten. Check your privileges."), FText::FromString( PackageName ))
945   Иначе
945     Если (GUnrealEd != nullptr && !GUnrealEd->HasMountWritePermissionForPackage(PackageName))
947       Записывает в OutReason значение FText::Format(LOCTEXT("DatasmithImportInvalidFolder", "Cannot write in folder {0} to store asset {1}. Check access to folder."), FText::FromString( FPaths::GetPath( FakeAbsolutePathToAsset ) ), FText::FromString( PackageName ))
952 Объявляет — constexpr int32 MaxGameNameLen = 20;
955 Объявляет — const FString GameName = FApp::GetProjectName();
956 Объявляет — FString GameNamePadded = GameName;
957 Цикл с условием — while (GameNamePadded.Len() < MaxGameNameLen)
959   Обновляет GameNamePadded операцией += с TEXT(" ")
962 Объявляет — const FString AbsoluteGamePath = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
963 Объявляет — const FString AbsoluteGameCookPath = AbsoluteGamePath / TEXT("Saved") / TEXT("Cooked") / TEXT("Windows") / GameName;
965 Объявляет — FString AssetPathWithinCookDir = AbsolutePathToAsset;
966 Вызывает FPaths::RemoveDuplicateSlashes(AssetPathWithinCookDir)
967 Вызывает AssetPathWithinCookDir.RemoveFromStart(AbsoluteGamePath, ESearchCase::CaseSensitive)
970 Объявляет — FString AbsoluteCookPathToAsset = AbsoluteGameCookPath / AssetPathWithinCookDir;
972 Вызывает AbsoluteCookPathToAsset.ReplaceInline(*GameName, *GameNamePadded, ESearchCase::CaseSensitive)
975 Объявляет — const int32 MaxCookPath = GetDefault<UEditorExperimentalSettings>()->bEnableLongPathsSupport ? FPlatformMisc::GetMaxPathLength() : 260 /* MAX_PATH */;
977 Если (AbsoluteCookPathToAsset.Len() > MaxCookPath)
979   Записывает в OutReason значение FText::Format(LOCTEXT("DatasmithImportInvalidCooking", "Cooking may fail because path for asset {0} is too long. Rename before cooking."), FText::FromString(PackageName))
982 Возвращает OutReason.IsEmpty()
```

<a id="sym-195251"></a>

## FDatasmithImporterImpl::ReportProgress

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 27 · prototype

```
void FDatasmithImporterImpl::ReportProgress(FScopedSlowTask * SlowTask,const float ExpectedWorkThisFrame,const FText & Text)
```

[Разбор связанной реализации](symbols-0196.md#sym-195227)

<a id="sym-195252"></a>

## FDatasmithImporterImpl::HasUserCancelledTask

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 29 · prototype

```
bool FDatasmithImporterImpl::HasUserCancelledTask(FFeedbackContext * FeedbackContext)
```

[Разбор связанной реализации](symbols-0196.md#sym-195228)

<a id="sym-195253"></a>

## FDatasmithImporterImpl::PublicizeAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 31 · prototype

```
UObject * FDatasmithImporterImpl::PublicizeAsset(UObject * SourceAsset,const TCHAR * DestinationPath,UObject * ExistingAsset)
```

[Разбор связанной реализации](symbols-0196.md#sym-195229)

<a id="sym-195254"></a>

## FDatasmithImporterImpl::CheckAssetPersistenceValidity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 39 · prototype

```
bool FDatasmithImporterImpl::CheckAssetPersistenceValidity(const FString & PackageName,FDatasmithImportContext & ImportContext,const FString & Extension,FText & OutReason)
```

[Разбор связанной реализации](symbols-0196.md#sym-195250)

Комментарий исходника

```
Verifies the input asset can successfully be saved and/or cooked.
The code below is heavily inspired from:
		- ContentBrowserUtils::IsValidPackageForCooking
#ueent_todo Make ContentBrowserUtils::IsValidPackageForCooking public. Not game to do it so late in 4.22
```

<a id="sym-195255"></a>

## FDatasmithImporterImpl::CheckAssetPersistenceValidity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 40 · prototype

```
bool FDatasmithImporterImpl::CheckAssetPersistenceValidity(const FString & PackageName,FDatasmithImportContext & ImportContext,const FString & Extension)
```

[Разбор связанной реализации](symbols-0196.md#sym-195249)

<a id="sym-195256"></a>

## FDatasmithImporterImpl::CheckAssetPersistenceValidity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 42 · prototype

```
void FDatasmithImporterImpl::CheckAssetPersistenceValidity(UObject * Asset,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0196.md#sym-195230)

<a id="sym-195257"></a>

## FDatasmithImporterImpl::SetTexturesMode

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 45 · prototype

```
void FDatasmithImporterImpl::SetTexturesMode(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0196.md#sym-195231)

Комментарий исходника

```
Set the texture mode on each texture element based on its usage in the materials
```

<a id="sym-195258"></a>

## FDatasmithImporterImpl::CompileMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 47 · prototype

```
void FDatasmithImporterImpl::CompileMaterial(UObject * Material,FMaterialUpdateContext * MaterialUpdateContext=nullptr)
```

[Разбор связанной реализации](symbols-0196.md#sym-195233)

<a id="sym-195259"></a>

## FDatasmithImporterImpl::FixReferencesForObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 49 · prototype

```
void FDatasmithImporterImpl::FixReferencesForObject(UObject * Object,const TMap<UObject *,UObject * > & ReferencesToRemap)
```

[Разбор связанной реализации](symbols-0196.md#sym-195234)

<a id="sym-195260"></a>

## FDatasmithImporterImpl::MigrateTemplates

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 59 · prototype

```
TArray<FMigratedTemplatePairType> FDatasmithImporterImpl::MigrateTemplates(UObject * SourceObject,UObject * DestinationObject,const TMap<UObject *,UObject * > * ReferencesToRemap,bool bIsForActor)
```

Комментарий исходника

```
Creates templates to apply the values from the SourceObject on the DestinationObject.

@returns An array of template pairs. The key is the template for the object, the value is a template to force apply to the object,
		it contains the values from the key and any overrides that were present on the DestinationObject.
```

<a id="sym-195261"></a>

## FDatasmithImporterImpl::ApplyMigratedTemplates

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 69 · prototype

```
void FDatasmithImporterImpl::ApplyMigratedTemplates(TArray<FMigratedTemplatePairType> & MigratedTemplates,UObject * DestinationObject)
```

[Разбор связанной реализации](symbols-0196.md#sym-195236)

Комментарий исходника

```
Applies the templates created from MigrateTemplates to DestinationObject.

For an Object A that should be duplicated over an existing A', for which we want to keep the Datasmith overrides:
- Call MigrateTemplates(A, A')
- Duplicate A over A'
- ApplyMigratedTemplates(A')
```

<a id="sym-195262"></a>

## FDatasmithImporterImpl::FinalizeAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 71 · prototype

```
UObject * FDatasmithImporterImpl::FinalizeAsset(UObject * SourceAsset,const TCHAR * AssetPath,UObject * ExistingAsset,TMap<UObject *,UObject * > * ReferencesToRemap)
```

[Разбор связанной реализации](symbols-0196.md#sym-195237)

<a id="sym-195263"></a>

## FDatasmithImporterImpl::DeleteImportSceneActorIfNeeded

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 73 · prototype

```
void FDatasmithImporterImpl::DeleteImportSceneActorIfNeeded(FDatasmithActorImportContext & ActorContext,bool bForce=false)
```

[Разбор связанной реализации](symbols-0196.md#sym-195238)

<a id="sym-195264"></a>

## FDatasmithImporterImpl::PublicizeComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 75 · prototype

```
UActorComponent * FDatasmithImporterImpl::PublicizeComponent(UActorComponent & SourceComponent,UActorComponent * DestinationComponent,AActor & DestinationActor,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer)
```

[Разбор связанной реализации](symbols-0196.md#sym-195239)

<a id="sym-195265"></a>

## FDatasmithImporterImpl::FinalizeSceneComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 77 · prototype

```
USceneComponent * FDatasmithImporterImpl::FinalizeSceneComponent(FDatasmithImportContext & ImportContext,USceneComponent & SourceComponent,AActor & DestinationActor,USceneComponent * DestinationParent,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer,TArray<TPair<USceneComponent &,TArray<FMigratedTemplatePairType>>> & ComponentsToApplyMigratedTemplat)
```

[Разбор связанной реализации](symbols-0196.md#sym-195240)

<a id="sym-195266"></a>

## FDatasmithImporterImpl::FinalizeComponents

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 79 · prototype

```
void FDatasmithImporterImpl::FinalizeComponents(FDatasmithImportContext & ImportContext,AActor & SourceActor,AActor & DestinationActor,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer,TArray<TPair<USceneComponent &,TArray<FMigratedTemplatePairType>>> & ComponentsToApplyMigratedTemplat)
```

[Разбор связанной реализации](symbols-0196.md#sym-195241)

<a id="sym-195267"></a>

## FDatasmithImporterImpl::PublicizeSubObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 81 · prototype

```
void FDatasmithImporterImpl::PublicizeSubObjects(UObject & SourceObject,UObject & DestinationObject,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer)
```

[Разбор связанной реализации](symbols-0196.md#sym-195242)

<a id="sym-195268"></a>

## FDatasmithImporterImpl::CopyObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 83 · prototype

```
void FDatasmithImporterImpl::CopyObject(UObject & Source,UObject & Destination,TArray<uint8> & TempBuffer)
```

[Разбор связанной реализации](symbols-0196.md#sym-195244)

<a id="sym-195269"></a>

## FDatasmithImporterImpl::GatherUnsupportedVirtualTexturesAndMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 85 · prototype

```
void FDatasmithImporterImpl::GatherUnsupportedVirtualTexturesAndMaterials(const TMap<TSharedRef<IDatasmithBaseMaterialElement>,UMaterialInterface * > & ImportedMaterials,TSet<UTexture2D * > & VirtualTexturesToConvert,TArray<UMaterial * > & MaterialsToRefreshAfterVirtualTextureConversion)
```

[Разбор связанной реализации](symbols-0196.md#sym-195245)

<a id="sym-195270"></a>

## FDatasmithImporterImpl::ConvertUnsupportedVirtualTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 87 · prototype

```
void FDatasmithImporterImpl::ConvertUnsupportedVirtualTexture(FDatasmithImportContext & ImportContext,TSet<UTexture2D * > & VirtualTexturesToConvert,const TMap<UObject *,UObject * > & ReferencesToRemap)
```

[Разбор связанной реализации](symbols-0196.md#sym-195246)

<a id="sym-195271"></a>

## FDatasmithImporterImpl::FScopedFinalizeActorChanges::FScopedFinalizeActorChanges

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 98 · prototype

```
FDatasmithImporterImpl::FScopedFinalizeActorChanges::FScopedFinalizeActorChanges(AActor * InFinalizedActor,FDatasmithImportContext & InImportContext)
```

[Разбор связанной реализации](symbols-0196.md#sym-195247)

<a id="sym-195272"></a>

## FDatasmithImporterImpl::FScopedFinalizeActorChanges::~FScopedFinalizeActorChanges

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterImpl.h, строка 100 · prototype

```
FDatasmithImporterImpl::FScopedFinalizeActorChanges::~FScopedFinalizeActorChanges()
```

[Разбор связанной реализации](symbols-0196.md#sym-195248)

<a id="sym-195273"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 70 · prototype

```
DEFINE_LOG_CATEGORY(LogDatasmithImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-195274"></a>

## DatasmithImporterUtilsImpl::GetUsableMaxAssetPathLength

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 85 · function

```
int32 DatasmithImporterUtilsImpl::GetUsableMaxAssetPathLength()
```

AST · строки 85–113

```
87 Объявляет — const int32 MinWorkable = 60;
88 Объявляет — static int32 ProjectConstraint;
89 Объявляет — static bool RunOnce = [&]() { const FString ProjectContentDir = FPaths::ProjectContentDir(); const FString FullPathProjectContentDir = FPaths::ConvertRelativePathToFull(ProjectContentDir); ProjectConstraint = FPlatformMisc::GetMaxPathLength() - FullPathProjectContentDir.Len(); if (ProjectConstraint < MinWorkable) { UE_LOGF(LogDatasmithImport, Error, "Datasmith can encounter import issues due to a Content path too long, and an OS limitation on path length.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength()); } if (GDatasmithMaxAssetPathLength > ProjectConstraint) { UE_LOGF(LogDatasmithImport, Warning, "The Datasmith.MaxAssetPathLength value (%d) is too high for the current setup.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , GDatasmithMaxAssetPathLength, *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength()); } return true; }();
112 Возвращает FMath::Max(FMath::Min(GDatasmithMaxAssetPathLength, ProjectConstraint), MinWorkable)
```

<a id="sym-195275"></a>

## DatasmithImporterUtilsImpl::GetUsableMaxAssetPathLength::__anonc1eaae860102

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 90 · function

```
DatasmithImporterUtilsImpl::GetUsableMaxAssetPathLength::__anonc1eaae860102()
```

Лямбда AST · строки 90–110

```
89 Захват лямбды — [&]
91 Объявляет — const FString ProjectContentDir = FPaths::ProjectContentDir();
92 Объявляет — const FString FullPathProjectContentDir = FPaths::ConvertRelativePathToFull(ProjectContentDir);
93 Записывает в ProjectConstraint значение FPlatformMisc::GetMaxPathLength() - FullPathProjectContentDir.Len()
95 Если (ProjectConstraint < MinWorkable)
97   Вызывает UE_LOGF(LogDatasmithImport, Error, "Datasmith can encounter import issues due to a Content path too long, and an OS limitation on path length.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength())
102 Если (GDatasmithMaxAssetPathLength > ProjectConstraint)
104   Вызывает UE_LOGF(LogDatasmithImport, Warning, "The Datasmith.MaxAssetPathLength value (%d) is too high for the current setup.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , GDatasmithMaxAssetPathLength, *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength())
109 Возвращает true
```

<a id="sym-195276"></a>

## FDatasmithImporterUtils::LoadDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 117 · function

```
TSharedPtr<IDatasmithScene> FDatasmithImporterUtils::LoadDatasmithScene(UDatasmithScene * DatasmithSceneAsset)
```

AST · строки 117–139

```
119 Если ( DatasmithSceneAsset->DatasmithSceneBulkData.GetElementCount() > 0 )
121   Объявляет — TArrayView< uint8 > Bytes = MakeArrayView( reinterpret_cast< uint8* >( DatasmithSceneAsset->DatasmithSceneBulkData.Lock( LOCK_READ_ONLY ) ), DatasmithSceneAsset->DatasmithSceneBulkData.GetElementCount() );
124   Объявляет — FUTF8ToTCHAR Converter( reinterpret_cast< ANSICHAR* >( Bytes.GetData() ) );
126   Объявляет — FString XmlBuffer( Converter.Get() );
128   Объявляет — TSharedRef< IDatasmithScene > DatasmithScene = FDatasmithSceneFactory::CreateScene( *DatasmithSceneAsset->GetName() );
130   Объявляет — FDatasmithSceneXmlReader DatasmithSceneXmlReader;
131   Вызывает DatasmithSceneXmlReader.ParseBuffer( XmlBuffer, DatasmithScene )
133   Вызывает DatasmithSceneAsset->DatasmithSceneBulkData.Unlock()
135   Возвращает DatasmithScene
138 Возвращает TSharedPtr< IDatasmithScene >()
```

<a id="sym-195277"></a>

## FDatasmithImporterUtils::SaveDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 141 · function

```
void FDatasmithImporterUtils::SaveDatasmithScene(TSharedRef<IDatasmithScene> DatasmithScene,UDatasmithScene * DatasmithSceneAsset)
```

AST · строки 141–161

```
143 Если ( !DatasmithSceneAsset )
145   Завершает вызов без значения
148 Объявляет — TArray< uint8 > Bytes;
149 Объявляет — FMemoryWriter MemoryWriter( Bytes, true );
151 Объявляет — FDatasmithSceneXmlWriter DatasmithSceneXmlWriter;
152 Вызывает DatasmithSceneXmlWriter.Serialize( DatasmithScene, MemoryWriter )
154 Вызывает DatasmithSceneAsset->DatasmithSceneBulkData.Lock( LOCK_READ_WRITE )
156 Объявляет — uint8* Dest = reinterpret_cast< uint8* >( DatasmithSceneAsset->DatasmithSceneBulkData.Realloc( Bytes.Num() ) );
158 Вызывает FPlatformMemory::Memcpy( Dest, Bytes.GetData(), Bytes.Num() )
160 Вызывает DatasmithSceneAsset->DatasmithSceneBulkData.Unlock()
```

<a id="sym-195278"></a>

## FDatasmithImporterUtils::CreateImportSceneActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 163 · function

```
ADatasmithSceneActor * FDatasmithImporterUtils::CreateImportSceneActor(FDatasmithImportContext & ImportContext,FTransform WorldTransform)
```

AST · строки 163–216

```
165 Объявляет — TSharedRef< IDatasmithActorElement > SceneActorElement = FDatasmithSceneFactory::CreateActor( *ImportContext.SceneName );
166 Вызывает SceneActorElement->SetLabel( *ImportContext.SceneName )
168 Вызывает SceneActorElement->SetTranslation( WorldTransform.GetLocation() )
169 Вызывает SceneActorElement->SetRotation( WorldTransform.GetRotation() )
170 Вызывает SceneActorElement->SetScale( WorldTransform.GetScale3D() )
172 Объявляет — ADatasmithSceneActor* SceneActor = Cast< ADatasmithSceneActor >( FDatasmithActorImporter::ImportActor( ADatasmithSceneActor::StaticClass(), SceneActorElement, ImportContext, EDatasmithImportActorPolicy::Full ) );
173 Если (!ensure( SceneActor ))
175   Возвращает nullptr
178 Записывает в SceneActor->SpriteScale значение 0.1f
180 Объявляет — USceneComponent* RootComponent = SceneActor->GetRootComponent();
182 Если ( !RootComponent )
184   Записывает в RootComponent значение NewObject<USceneComponent>(SceneActor, *ImportContext.SceneName, RF_Transactional)
185   Вызывает RootComponent->SetWorldTransform( WorldTransform )
187   Вызывает SceneActor->SetRootComponent( RootComponent )
188   Вызывает SceneActor->AddInstanceComponent( RootComponent )
190   Записывает в RootComponent->Mobility значение EComponentMobility::Static
191   Записывает в RootComponent->bVisualizeComponent значение true
193   Вызывает RootComponent->RegisterComponent()
196 Объявляет — FVector Geolocation = ImportContext.Scene->GetGeolocation();
198 Если (Geolocation.X != TNumericLimits<double>::Max())
200   Вызывает UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(SceneActor, TEXT("Geolocation_Latitude"), FString::SanitizeFloat(Geolocation.X))
203 Если (Geolocation.Y != TNumericLimits<double>::Max())
205   Вызывает UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(SceneActor, TEXT("Geolocation_Longitude"), FString::SanitizeFloat(Geolocation.Y))
208 Если (Geolocation.Z != TNumericLimits<double>::Max())
210   Вызывает UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(SceneActor, TEXT("Geolocation_Elevation"), FString::SanitizeFloat(Geolocation.Z))
213 Записывает в ImportContext.ActorsContext.ImportSceneActor значение SceneActor
215 Возвращает SceneActor
```

<a id="sym-195279"></a>

## FDatasmithImporterUtils::FindSceneActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 218 · function

```
TArray<ADatasmithSceneActor * > FDatasmithImporterUtils::FindSceneActors(UWorld * World,UDatasmithScene * DatasmithScene)
```

AST · строки 218–263

```
220 Если ( World == nullptr || DatasmithScene == nullptr )
222   Возвращает TArray< ADatasmithSceneActor* >()
225 Объявляет — auto IsValidSceneActor = [DatasmithScene, World]( AActor* Actor ) { ADatasmithSceneActor* NullSceneActor = nullptr; if (Actor != nullptr) { // Don't consider transient actors in non-play worlds
			// Don't consider the builder brush // Don't consider the WorldSettings actor, even though it is technically editable bool bIsValidActor = Actor->IsEditable() && !Actor->IsTemplate() && !Actor->HasAnyFlags(RF_Transient) && !FActorEditorUtils::IsABuilderBrush(Actor) && !Actor->IsA(AWorldSettings::StaticClass()); if ( bIsValidActor ) { if( ADatasmithSceneActor* SceneActor = Cast< ADatasmithSceneActor >( Actor ) ) { // A scene can be used by multiple loaded levels. Only the SceneActors of the current level are valid return (SceneActor->Scene == DatasmithScene && SceneActor->GetLevel() == World->GetCurrentLevel()) ? SceneActor : NullSceneActor; } return NullSceneActor; } } return NullSceneActor; };
251 Объявляет — TArray< ADatasmithSceneActor* > SceneActors;
252 Объявляет — const EActorIteratorFlags Flags = EActorIteratorFlags::SkipPendingKill;
253 Цикл — for ( TActorIterator< AActor > It( World, AActor::StaticClass(), Flags ); It; ++It )
255   Объявляет — AActor* Actor = *It;
256   Если ( ADatasmithSceneActor* SceneActor = IsValidSceneActor( Actor ) )
258     Вызывает SceneActors.Add( SceneActor )
262 Возвращает SceneActors
```

<a id="sym-195280"></a>

## FDatasmithImporterUtils::FindSceneActors::__anonc1eaae860202

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 226 · function

```
FDatasmithImporterUtils::FindSceneActors::__anonc1eaae860202( AActor* Actor )
```

Лямбда AST · строки 226–249

```
225 Захват лямбды — [DatasmithScene, World]
227 Объявляет — ADatasmithSceneActor* NullSceneActor = nullptr;
229 Если (Actor != nullptr)
234   Объявляет — bool bIsValidActor = Actor->IsEditable() && !Actor->IsTemplate() && !Actor->HasAnyFlags(RF_Transient) && !FActorEditorUtils::IsABuilderBrush(Actor) && !Actor->IsA(AWorldSettings::StaticClass());
236   Если ( bIsValidActor )
238     Если ( ADatasmithSceneActor* SceneActor = Cast< ADatasmithSceneActor >( Actor ) )
241       Возвращает (SceneActor->Scene == DatasmithScene && SceneActor->GetLevel() == World->GetCurrentLevel()) ? SceneActor : NullSceneActor
244     Возвращает NullSceneActor
248 Возвращает NullSceneActor
```

<a id="sym-195281"></a>

## FDatasmithImporterUtils::DeleteNonImportedDatasmithElementFromSceneActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 265 · function

```
void FDatasmithImporterUtils::DeleteNonImportedDatasmithElementFromSceneActor(ADatasmithSceneActor & SourceSceneActor,ADatasmithSceneActor & DestinationSceneActor,const TSet<FName> & IgnoredDatasmithActors)
```

AST · строки 265–379

```
269 Операция — struct FDepthSortPredicate { bool operator()(const int32 A, const int32 B) const { return A > B; } }
277 Объявляет — TSortedMap< int32, TArray< FName >, FDefaultAllocator, FDepthSortPredicate > DepthMap;
279 Перебор — for ( const auto& NameActorPair : DestinationSceneActor.RelatedActors )
281   Если ( AActor* RelatedActor = NameActorPair.Value.Get() )
283     Объявляет — int32 Depth = 0;
285     Объявляет — AActor* ParentActor = RelatedActor->GetAttachParentActor();
286     Цикл с условием — while ( ParentActor )
288       Операция — ++Depth
289       Записывает в ParentActor значение ParentActor->GetAttachParentActor()
292     Объявляет — TArray< FName >& ActorNamesAtDepth = DepthMap.FindOrAdd( Depth );
293     Вызывает ActorNamesAtDepth.Add( NameActorPair.Key )
297 Перебор — for ( auto DepthNamesPair : DepthMap )
299   Перебор — for ( FName& ActorUniqueId : DepthNamesPair.Value )
301     Объявляет — AActor* Actor = DestinationSceneActor.RelatedActors[ ActorUniqueId ].Get();
302     Объявляет — const TSoftObjectPtr< AActor > SourceActorPtr = SourceSceneActor.RelatedActors.FindRef( ActorUniqueId );
303     Объявляет — const bool bIsSourceActorValid = SourceActorPtr.IsValid() && !SourceActorPtr->IsPendingKillPending();
305     Если ( Actor && !IgnoredDatasmithActors.Contains( ActorUniqueId ) )
307       Если ( bIsSourceActorValid )
311         Объявляет — AActor* SourceActor = SourceActorPtr.Get();
312         Вызывает check( SourceActor )
315         Объявляет — TSet< FName > ImportedDatasmithComponents;
316         Вызывает ImportedDatasmithComponents.Reserve( SourceActor->GetComponents().Num() )
317         Перебор — for ( UActorComponent* SourceComponent : SourceActor->GetComponents() )
319           Объявляет — FName DatasmithId = GetDatasmithElementId( SourceComponent );
320           Если ( !DatasmithId.IsNone() )
322             Вызывает ImportedDatasmithComponents.Add( DatasmithId )
327         Объявляет — TArray< UActorComponent* > ComponentsToRemove;
328         Перебор — for ( UActorComponent* Component : Actor->GetComponents() )
330           Объявляет — FName DatasmithId = GetDatasmithElementId( Component );
331           Если ( !( DatasmithId.IsNone() || ImportedDatasmithComponents.Contains( DatasmithId ) || IgnoredDatasmithActors.Contains(ActorUniqueId) ) )
333             Вызывает ComponentsToRemove.Add( Component )
338         Перебор — for ( UActorComponent* ComponentToRemove : ComponentsToRemove )
341           Если ( !ComponentToRemove->IsBeingDestroyed() )
343             Вызывает ComponentToRemove->DestroyComponent( true )
347       Иначе
352         Объявляет — TArray< USceneComponent* > AttachChildren = Actor->GetRootComponent()->GetAttachChildren();
353         Объявляет — USceneComponent* AttachParent = Actor->GetRootComponent()->GetAttachParent();
354         Перебор — for ( USceneComponent* ChildComponent : AttachChildren )
356           Если ( ChildComponent->GetOwner() != Actor && !ChildComponent->GetOwner()->IsActorBeingDestroyed() )
360             Если ( UDatasmithSceneComponentTemplate* ComponentTemplate = FDatasmithObjectTemplateUtils::GetObjectTemplate<UDatasmithSceneComponentTemplate>( ChildComponent ) )
362               Если ( ComponentTemplate->AttachParent == ChildComponent->GetAttachParent() )
364                 Записывает в ComponentTemplate->AttachParent значение AttachParent
369             Вызывает ChildComponent->AttachToComponent( AttachParent, FAttachmentTransformRules::KeepWorldTransform )
373         Вызывает DeleteActor( *Actor )
374         Вызывает DestinationSceneActor.RelatedActors.Remove( ActorUniqueId )
```

<a id="sym-195282"></a>

## FDatasmithImporterUtils::DeleteNonImportedDatasmithElementFromSceneActor::FDepthSortPredicate::operator ()

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 271 · function

```
bool FDatasmithImporterUtils::DeleteNonImportedDatasmithElementFromSceneActor::FDepthSortPredicate::operator ()(const int32 A,const int32 B) const
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 271–274

```
273 Возвращает A > B
```

<a id="sym-195283"></a>

## FDatasmithImporterUtils::DeleteActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 382 · function

```
void FDatasmithImporterUtils::DeleteActor(AActor & Actor)
```

AST · строки 382–447

```
384 Объявляет — UWorld* ActorWorld = Actor.GetWorld();
385 Если ( ActorWorld )
387   Если ( ActorWorld == GWorld )
389     Если ( GEditor )
391       Объявляет — ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>();
392       Вызывает LayersSubsystem->DisassociateActorFromLayers( &Actor )
399   Операция — struct FObjectExternalReferenceCleaner : public FArchiveUObject { FObjectExternalReferenceCleaner() {} virtual FArchive& operator<<(UObject*& ObjRef) override { if(ObjRef != nullptr) { // Set to null any pointer to an external asset if( ObjRef->HasAnyFlags( RF_Standalone | RF_Public ) ) { ObjRef = nullptr; } } return *this; } }
418   Объявляет — TArray< UObject* > SubObjectsArray;
419   Вызывает GetObjectsWithOuter( &Actor, SubObjectsArray, EGetObjectsFlags::IncludeNestedObjects)
421   Перебор — for(UObject* SubObject : SubObjectsArray)
423     Если (SubObject)
425       Объявляет — FObjectExternalReferenceCleaner Ar;
426       Вызывает SubObject->Serialize(Ar)
431   Объявляет — FObjectExternalReferenceCleaner Ar;
432   Вызывает Actor.Serialize(Ar)
437   Если (GEditor && Actor.IsSelected())
439     Вызывает GEditor->SelectActor( &Actor, false, true )
442   Вызывает ActorWorld->EditorDestroyActor( &Actor, true )
445   Вызывает Actor.UObject::Rename( nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
```

<a id="sym-195284"></a>

## FDatasmithImporterUtils::DeleteActor::FObjectExternalReferenceCleaner::FObjectExternalReferenceCleaner

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 401 · function

```
FDatasmithImporterUtils::DeleteActor::FObjectExternalReferenceCleaner::FObjectExternalReferenceCleaner()
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-195285"></a>

## FDatasmithImporterUtils::DeleteActor::FObjectExternalReferenceCleaner::operator <<

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 403 · function

```
FArchive & FDatasmithImporterUtils::DeleteActor::FObjectExternalReferenceCleaner::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 403–415

```
405 Если (ObjRef != nullptr)
408   Если ( ObjRef->HasAnyFlags( RF_Standalone | RF_Public ) )
410     Записывает в ObjRef значение nullptr
414 Возвращает *this
```

<a id="sym-195286"></a>

## FDatasmithImporterUtils::AddUniqueLayersToWorld

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 449 · function

```
void FDatasmithImporterUtils::AddUniqueLayersToWorld(UWorld * World,const TSet<FName> & LayerNames)
```

AST · строки 449–485

```
451 Если (!World || !IsValidChecked(World) || World->IsUnreachable() || LayerNames.Num() == 0)
453   Завершает вызов без значения
456 Объявляет — TSet< FName > ExistingLayers;
457 Перебор — for (ULayer* Layer : World->Layers)
459   Вызывает ExistingLayers.Add(Layer->GetLayerName())
462 Объявляет — ULayersSubsystem* LayersSubsystem = GEditor ? GEditor->GetEditorSubsystem<ULayersSubsystem>() : nullptr;
463 Перебор — for (const FName& LayerName : LayerNames)
465   Если (!ExistingLayers.Contains(LayerName))
468     Если (LayersSubsystem && GWorld && World == GWorld.GetReference())
470       Вызывает LayersSubsystem->CreateLayer(LayerName)
472     Иначе
474       Объявляет — ULayer* NewLayer = NewObject<ULayer>(World, NAME_None, RF_Transactional);
475       Вызывает check(NewLayer != NULL)
477       Вызывает World->Modify()
478       Вызывает World->Layers.Add(NewLayer)
480       Вызывает NewLayer->SetLayerName(LayerName)
481       Вызывает NewLayer->SetVisible(true)
```

<a id="sym-195287"></a>

## FDatasmithImporterUtils::GetAssetNameMaxCharCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 488 · function

```
int32 FDatasmithImporterUtils::GetAssetNameMaxCharCount(const UPackage * ParentPackage)
```

AST · строки 488–501

```
492 Объявляет — int32 MaxAssetPathLength = DatasmithImporterUtilsImpl::GetUsableMaxAssetPathLength();
495 Объявляет — int32 InternalNameConstraint = (NAME_SIZE - 100);
497 Объявляет — int32 PackageLength = 1 + (ParentPackage ? ParentPackage->GetPathName().Len() : 20);
498 Объявляет — int32 Budget = FMath::Min((InternalNameConstraint - PackageLength) / 2, MaxAssetPathLength - PackageLength);
499 Записывает в Budget значение FMath::Min(Budget, 255 - 10)
500 Возвращает FMath::Max(0, Budget)
```

<a id="sym-195288"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 504 · function

```
bool FDatasmithImporterUtils::CanCreateAsset(const FString & AssetPathName,const UClass * AssetClass,FText & OutFailReason)
```

AST · строки 504–545

```
506 Выбор ветви — switch(CanCreateAsset(AssetPathName, AssetClass))
508   Ветка EAssetCreationStatus::CS_NameTooShort
510     Записывает в OutFailReason значение FText::Format(LOCTEXT("AssetPathTooShort", "Invalid asset path {0} (name too short). Skipping this asset..."), FText::FromString(AssetPathName))
511     Возвращает false
514   Ветка EAssetCreationStatus::CS_NameTooLong
516     Записывает в OutFailReason значение FText::Format(LOCTEXT("AssetPathTooLong", "Path too long for asset {0}. Skipping this asset..."), FText::FromString(AssetPathName))
517     Возвращает false
520   Ветка EAssetCreationStatus::CS_HasRedirector
522     Записывает в OutFailReason значение FText::Format(LOCTEXT("FoundRedirectionForAsset", "Found redirection for asset {0}. Skipping this asset..."), FText::FromString(AssetPathName))
523     Возвращает false
526   Ветка EAssetCreationStatus::CS_ClassMismatch
528     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
529     Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetPathName));
531     Объявляет — const FString FoundClassName(AssetData.GetClass()->GetFName().ToString());
532     Объявляет — const FString ExpectedClassName(AssetClass->GetFName().ToString());
533     Записывает в OutFailReason значение FText::Format(LOCTEXT("AssetClassMismatch", "Found asset {0} of class {1} instead of class {2}. Skipping this asset..."), FText::FromString(AssetPathName), FText::FromString(FoundClassName), FText::FromString(ExpectedClassName) )
534     Возвращает false
537   Ветка EAssetCreationStatus::CS_CanCreate
538   Ветка default
540     Выходит из ближайшего цикла или switch — break;
544 Возвращает true
```

<a id="sym-195289"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 547 · function

```
FDatasmithImporterUtils::EAssetCreationStatus FDatasmithImporterUtils::CanCreateAsset(const FString & AssetPathName,const UClass * AssetClass)
```

AST · строки 547–584

```
549 Если (AssetPathName.Len() >= NAME_SIZE)
551   Возвращает EAssetCreationStatus::CS_NameTooLong
554 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
555 Вызывает AssetPathName.FindLastChar('/', IndexOfLastSlash)
556 Если (AssetPathName.Len() - IndexOfLastSlash <= 2)
558   Объявляет — FString AssetName = FPackageName::GetShortName(AssetPathName);
559   Возвращает EAssetCreationStatus::CS_NameTooShort
562 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
564 Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetPathName));
567 Если (!AssetData.IsValid())
569   Возвращает EAssetCreationStatus::CS_CanCreate
573 Если (AssetData.IsRedirector())
575   Возвращает EAssetCreationStatus::CS_HasRedirector
578 Иначе
578   Если (!AssetData.GetClass()->IsChildOf(AssetClass))
580     Возвращает EAssetCreationStatus::CS_ClassMismatch
583 Возвращает EAssetCreationStatus::CS_CanCreate
```

<a id="sym-195290"></a>

## FDatasmithImporterUtils::FindDatasmithSceneForAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 586 · function

```
UDatasmithScene * FDatasmithImporterUtils::FindDatasmithSceneForAsset(UObject * Asset)
```

AST · строки 586–652

```
588 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked< FAssetRegistryModule >( TEXT("AssetRegistry") );
589 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
591 Объявляет — TArray< FAssetData > DatasmithSceneAssets;
592 Вызывает AssetRegistry.GetAssetsByClass( UDatasmithScene::StaticClass()->GetClassPathName(), DatasmithSceneAssets, true )
594 Перебор — for ( FAssetData& DatasmithSceneAsset : DatasmithSceneAssets )
596   Если ( UDatasmithScene* DatasmithScene = Cast< UDatasmithScene >( DatasmithSceneAsset.GetAsset() ) )
598     Если ( UStaticMesh* StaticMesh = Cast< UStaticMesh >( Asset ) )
600       Перебор — for ( const auto& AssetPair : *FDatasmithFindAssetTypeHelper< UStaticMesh >::GetAssetsMap( DatasmithScene ) )
602         Если ( AssetPair.Value == StaticMesh )
604           Возвращает DatasmithScene
608     Иначе
608       Если ( UMaterialInterface* MaterialInterface = Cast< UMaterialInterface >( Asset ) )
610         Перебор — for ( const auto& AssetPair : *FDatasmithFindAssetTypeHelper< UMaterialInterface >::GetAssetsMap( DatasmithScene ) )
612           Если ( AssetPair.Value == MaterialInterface )
614             Возвращает DatasmithScene
618       Иначе
618         Если ( UTexture* Texture = Cast< UTexture >( Asset ) )
620           Перебор — for ( const auto& AssetPair : *FDatasmithFindAssetTypeHelper< UTexture >::GetAssetsMap( DatasmithScene ) )
622             Если ( AssetPair.Value == Texture )
624               Возвращает DatasmithScene
628         Иначе
628           Если ( ULevelSequence* LevelSequence = Cast< ULevelSequence >( Asset ) )
630             Перебор — for ( const auto& AssetPair : *FDatasmithFindAssetTypeHelper< ULevelSequence >::GetAssetsMap( DatasmithScene ) )
632               Если ( AssetPair.Value == LevelSequence )
634                 Возвращает DatasmithScene
638           Иначе
638             Если ( ULevelVariantSets* LevelVariantSets = Cast< ULevelVariantSets >( Asset ) )
640               Перебор — for ( const auto& AssetPair : *FDatasmithFindAssetTypeHelper< ULevelVariantSets >::GetAssetsMap( DatasmithScene ) )
642                 Если ( AssetPair.Value == LevelVariantSets )
644                   Возвращает DatasmithScene
651 Возвращает nullptr
```

<a id="sym-195291"></a>

## FDatasmithImporterUtils::GetDatasmithElementId

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 654 · function

```
FName FDatasmithImporterUtils::GetDatasmithElementId(UObject * Object)
```

AST · строки 654–658

```
656 Объявляет — FString Id = GetDatasmithElementIdString(Object);
657 Возвращает Id.IsEmpty() ? NAME_None : FName(*Id)
```

<a id="sym-195292"></a>

## FDatasmithImporterUtils::GetDatasmithElementIdString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 660 · function

```
FString FDatasmithImporterUtils::GetDatasmithElementIdString(UObject * Object)
```

AST · строки 660–671

```
662 Объявляет — FString ElementId = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(Object, UDatasmithAssetUserData::UniqueIdMetaDataKey);
664 Если ( Object != nullptr && ElementId.IsEmpty() )
666   Объявляет — const FString ObjectPath = FPaths::Combine( Object->GetOutermost()->GetName(), Object->GetName() );
667   Возвращает FMD5::HashBytes( reinterpret_cast<const uint8*>(*ObjectPath), ObjectPath.Len() * sizeof(TCHAR) )
670 Возвращает ElementId
```

<a id="sym-195293"></a>

## FDatasmithImporterUtilsHelper::SetupPointLightElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 675 · function

```
void FDatasmithImporterUtilsHelper::SetupPointLightElement(const UPointLightComponent * PointLightComponent,IDatasmithPointLightElement * PointLightElement)
```

AST · строки 675–704

```
677 Выбор ветви — switch ( PointLightComponent->IntensityUnits )
679   Ветка ELightUnits::Candelas
680     Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::Candelas )
681     Выходит из ближайшего цикла или switch — break;
682   Ветка ELightUnits::Lumens
683     Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::Lumens )
684     Выходит из ближайшего цикла или switch — break;
685   Ветка ELightUnits::EV
686     Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::EV )
687     Выходит из ближайшего цикла или switch — break;
688   Ветка default
689     Вызывает PointLightElement->SetIntensityUnits( EDatasmithLightUnits::Unitless )
690     Выходит из ближайшего цикла или switch — break;
693 Вызывает PointLightElement->SetSourceRadius( PointLightComponent->SourceRadius )
694 Вызывает PointLightElement->SetSourceLength( PointLightComponent->SourceLength )
695 Вызывает PointLightElement->SetAttenuationRadius( PointLightComponent->AttenuationRadius )
697 Если ( PointLightComponent->IESTexture != nullptr && PointLightComponent->IESTexture->AssetImportData != nullptr )
699   Вызывает PointLightElement->SetIesFile( *PointLightComponent->IESTexture->AssetImportData->GetFirstFilename() )
700   Вызывает PointLightElement->SetUseIesBrightness( PointLightComponent->bUseIESBrightness )
701   Вызывает PointLightElement->SetIesBrightnessScale( PointLightComponent->IESBrightnessScale )
```

<a id="sym-195294"></a>

## FDatasmithImporterUtilsHelper::ConvertAreaLightActorToActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 706 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithImporterUtilsHelper::ConvertAreaLightActorToActorElement(const ADatasmithAreaLightActor * AreaLightActor)
```

AST · строки 706–732

```
708 Объявляет — TSharedPtr< IDatasmithAreaLightElement > AreaLightElement = FDatasmithSceneFactory::CreateAreaLight( *AreaLightActor->GetName() );
710 Вызывает AreaLightElement->SetLightShape( (EDatasmithLightShape)AreaLightActor->LightShape )
711 Вызывает AreaLightElement->SetLength( AreaLightActor->Dimensions.X )
712 Вызывает AreaLightElement->SetWidth( AreaLightActor->Dimensions.Y )
713 Вызывает AreaLightElement->SetColor( AreaLightActor->Color )
714 Вызывает AreaLightElement->SetIntensity( AreaLightActor->Intensity )
715 Вызывает AreaLightElement->SetIntensityUnits( (EDatasmithLightUnits)AreaLightActor->IntensityUnits )
716 Вызывает AreaLightElement->SetTemperature( AreaLightActor->Temperature )
717 Вызывает AreaLightElement->SetUseTemperature( AreaLightActor->Temperature != 6500.0f )
719 Если ( AreaLightActor->IESTexture != nullptr && AreaLightActor->IESTexture->AssetImportData != nullptr )
721   Вызывает AreaLightElement->SetIesFile( *AreaLightActor->IESTexture->AssetImportData->GetFirstFilename() )
722   Вызывает AreaLightElement->SetUseIesBrightness( AreaLightActor->bUseIESBrightness )
723   Вызывает AreaLightElement->SetIesBrightnessScale( AreaLightActor->IESBrightnessScale )
724   Вызывает AreaLightElement->SetIesRotation( AreaLightActor->Rotation.Quaternion() )
727 Вызывает AreaLightElement->SetSourceRadius( AreaLightActor->SourceRadius )
728 Вызывает AreaLightElement->SetSourceLength( AreaLightActor->SourceLength )
729 Вызывает AreaLightElement->SetAttenuationRadius( AreaLightActor->AttenuationRadius )
731 Возвращает AreaLightElement
```

<a id="sym-195295"></a>

## FDatasmithImporterUtilsHelper::ConvertLightActorToActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 734 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithImporterUtilsHelper::ConvertLightActorToActorElement(const ALight * LightActor)
```

AST · строки 734–785

```
736 Объявляет — TSharedPtr< IDatasmithLightActorElement > LightActorElement;
738 Объявляет — const ULightComponent* LightComponent = LightActor->GetLightComponent();
740 Если (LightActor->IsA<ADirectionalLight>())
742   Записывает в LightActorElement значение FDatasmithSceneFactory::CreateDirectionalLight( *LightActor->GetName() )
744 Иначе
744   Если (LightActor->IsA<ASpotLight>())
746     Объявляет — TSharedPtr< IDatasmithSpotLightElement > SpotLightActorElement = FDatasmithSceneFactory::CreateSpotLight( *LightActor->GetName() );
748     Объявляет — const USpotLightComponent* SpotLightComponent = Cast<USpotLightComponent>(LightComponent);
750     Вызывает SetupPointLightElement( SpotLightComponent, SpotLightActorElement.Get() )
752     Вызывает SpotLightActorElement->SetInnerConeAngle( SpotLightComponent->InnerConeAngle )
753     Вызывает SpotLightActorElement->SetOuterConeAngle(SpotLightComponent->OuterConeAngle )
755     Записывает в LightActorElement значение SpotLightActorElement
757   Иначе
757     Если (LightActor->IsA<ARectLight>())
759       Вызывает UE_LOGF(LogDatasmithImport, Warning, "Import of RectLight is not yet supported")
760       Возвращает TSharedPtr< IDatasmithLightActorElement >()
762     Иначе
764       Объявляет — TSharedPtr< IDatasmithPointLightElement > PointLightActorElement = FDatasmithSceneFactory::CreatePointLight( *LightActor->GetName() );
766       Вызывает SetupPointLightElement( Cast<UPointLightComponent>(LightComponent), PointLightActorElement.Get() )
768       Записывает в LightActorElement значение PointLightActorElement
771 Вызывает LightActorElement->SetEnabled( LightComponent->IsVisible() )
772 Вызывает LightActorElement->SetIntensity( LightComponent->Intensity )
773 Вызывает LightActorElement->SetColor( FLinearColor( LightComponent->LightColor ) )
774 Вызывает LightActorElement->SetUseTemperature( LightComponent->bUseTemperature )
775 Вызывает LightActorElement->SetTemperature( LightComponent->Temperature )
777 Если ( LightComponent->LightFunctionMaterial != nullptr )
779   Объявляет — FString MaterialTag = FDatasmithImporterUtils::GetDatasmithElementIdString( LightComponent->LightFunctionMaterial );
780   Объявляет — TSharedPtr< IDatasmithMaterialIDElement > MaterialIDElement = FDatasmithSceneFactory::CreateMaterialId( *MaterialTag );
781   Вызывает LightActorElement->SetLightFunctionMaterial( MaterialIDElement )
784 Возвращает LightActorElement
```

<a id="sym-195296"></a>

## FDatasmithImporterUtilsHelper::ConvertPostProcessToPostProcessElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 787 · function

```
TSharedPtr<IDatasmithPostProcessElement> FDatasmithImporterUtilsHelper::ConvertPostProcessToPostProcessElement(const FPostProcessSettings & PostProcessSettings)
```

AST · строки 787–803

```
789 Объявляет — TSharedPtr< IDatasmithPostProcessElement > PostProcessElement = FDatasmithSceneFactory::CreatePostProcess();
791 Вызывает PostProcessElement->SetTemperature( PostProcessSettings.WhiteTemp )
792 Вызывает PostProcessElement->SetVignette( PostProcessSettings.VignetteIntensity )
793 Вызывает PostProcessElement->SetSaturation( PostProcessSettings.ColorSaturation.W )
795 Если ( PostProcessSettings.AutoExposureMethod == EAutoExposureMethod::AEM_Manual )
797   Вызывает PostProcessElement->SetCameraISO( PostProcessSettings.CameraISO )
798   Вызывает PostProcessElement->SetCameraShutterSpeed( PostProcessSettings.CameraShutterSpeed )
799   Вызывает PostProcessElement->SetDepthOfFieldFstop( PostProcessSettings.DepthOfFieldFstop )
802 Возвращает PostProcessElement
```

<a id="sym-195297"></a>

## FDatasmithImporterUtilsHelper::ConvertCameraActorToActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 805 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithImporterUtilsHelper::ConvertCameraActorToActorElement(const ACineCameraActor * CameraActor)
```

AST · строки 805–822

```
807 Объявляет — TSharedPtr< IDatasmithCameraActorElement > CameraElement = FDatasmithSceneFactory::CreateCameraActor( *CameraActor->GetName() );
809 Объявляет — const UCineCameraComponent* CineCameraComponent = CameraActor->GetCineCameraComponent();
811 Вызывает CameraElement->SetSensorWidth( CineCameraComponent->Filmback.SensorWidth )
812 Вызывает CameraElement->SetSensorAspectRatio( CineCameraComponent->Filmback.SensorWidth / CineCameraComponent->Filmback.SensorHeight )
813 Вызывает CameraElement->SetFocalLength( CineCameraComponent->CurrentFocalLength )
814 Вызывает CameraElement->SetFStop( CineCameraComponent->CurrentAperture )
815 Вызывает CameraElement->SetEnableDepthOfField( CineCameraComponent->FocusSettings.FocusMethod == ECameraFocusMethod::Manual )
817 Объявляет — TSharedPtr< IDatasmithPostProcessElement > PostProcessElement = ConvertPostProcessToPostProcessElement( CineCameraComponent->PostProcessSettings );
819 Вызывает CameraElement->SetPostProcess( PostProcessElement )
821 Возвращает CameraElement
```

<a id="sym-195298"></a>

## FDatasmithImporterUtilsHelper::ConvertLandscapeActorToActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 825 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithImporterUtilsHelper::ConvertLandscapeActorToActorElement(const ALandscape * LandscapeActor)
```

AST · строки 825–832

```
827 Объявляет — TSharedPtr< IDatasmithLandscapeElement > LandscapeActorElement = FDatasmithSceneFactory::CreateLandscape( *LandscapeActor->GetName() );
829 Вызывает LandscapeActorElement->SetScale( LandscapeActor->GetActorRelativeScale3D() )
831 Возвращает LandscapeActorElement
```

<a id="sym-195299"></a>

## FDatasmithImporterUtilsHelper::ExtractMetaDataFromActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 834 · function

```
void FDatasmithImporterUtilsHelper::ExtractMetaDataFromActor(const AActor * Actor,TSharedPtr<IDatasmithActorElement> & ActorElement,TSharedPtr<IDatasmithScene> & SceneElement)
```

AST · строки 834–870

```
836 Если (UActorComponent* ActorComponent = Actor->GetRootComponent())
838   Если ( ActorComponent->GetClass()->ImplementsInterface( UInterface_AssetUserData::StaticClass() ) )
840     Объявляет — IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >( ActorComponent );
842     Если ( UDatasmithAssetUserData* DatasmithUserData = AssetUserData->GetAssetUserData< UDatasmithAssetUserData >() )
844       Объявляет — const FName UniqueIdMetaDataKey( UDatasmithAssetUserData::UniqueIdMetaDataKey );
846       Объявляет — TSharedPtr<IDatasmithMetaDataElement> MetaDataElement = FDatasmithSceneFactory::CreateMetaData( ActorElement->GetName() );
848       Перебор — for(const auto& MetaDataEntry : DatasmithUserData->MetaData)
850         Если ( MetaDataEntry.Key != UniqueIdMetaDataKey )
852           Объявляет — TSharedRef< IDatasmithKeyValueProperty > KeyValueProperty = FDatasmithSceneFactory::CreateKeyValueProperty( *MetaDataEntry.Key.ToString() );
854           Вызывает KeyValueProperty->SetValue( *MetaDataEntry.Value )
855           Вызывает KeyValueProperty->SetPropertyType( EDatasmithKeyValuePropertyType::String )
857           Вызывает MetaDataElement->AddProperty( KeyValueProperty )
862       Если ( MetaDataElement->GetPropertiesCount() > 0 )
864         Вызывает MetaDataElement->SetAssociatedElement( ActorElement )
865         Вызывает SceneElement->AddMetaData( MetaDataElement )
```

<a id="sym-195300"></a>

## FDatasmithImporterUtilsHelper::ConvertActorToActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 872 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithImporterUtilsHelper::ConvertActorToActorElement(AActor * Actor,TSharedPtr<IDatasmithScene> & SceneElement)
```

AST · строки 872–1095

```
874 Если (Actor == nullptr)
876   Возвращает TSharedPtr< IDatasmithActorElement >()
879 Объявляет — FSoftObjectPath LightShapeBlueprintRef = FSoftObjectPath( TEXT("/DatasmithContent/Datasmith/DatasmithArealight.DatasmithArealight") );
880 Объявляет — UBlueprint* LightShapeBlueprint = Cast< UBlueprint >( LightShapeBlueprintRef.TryLoad() );
882 Объявляет — bool bNeedsTemplates = FDatasmithObjectTemplateUtils::GetObjectTemplate<UDatasmithActorTemplate>( Actor ) == nullptr;
884 Объявляет — auto AddTemplate = [](UClass* TemplateClass, UObject* Source, UObject* Outer) { UDatasmithObjectTemplate* DatasmithTemplate = NewObject< UDatasmithObjectTemplate >( Outer, TemplateClass ); DatasmithTemplate->Load( Source ); FDatasmithObjectTemplateUtils::SetObjectTemplate( Outer, DatasmithTemplate ); };
891 Объявляет — auto CreateMeshActorElement = [&](FString& ElementName, UStaticMeshComponent* StaticMeshComponent) { TSharedPtr< IDatasmithMeshActorElement > StaticMeshActorElement = FDatasmithSceneFactory::CreateMeshActor( *ElementName ); for( UMaterialInterface* MaterialInterface : StaticMeshComponent->OverrideMaterials ) { if ( MaterialInterface ) { StaticMeshActorElement->AddMaterialOverride( *MaterialInterface->GetName(), 0 ); } StaticMeshActorElement->AddMaterialOverride( TEXT(""), 0 ); } if ( UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh() ) { FString StaticMeshTag = FDatasmithImporterUtils::GetDatasmithElementIdString( StaticMesh ); StaticMeshActorElement->SetStaticMeshPathName(*StaticMeshTag); } if(bNeedsTemplates) { AddTemplate( UDatasmithStaticMeshComponentTemplate::StaticClass(), StaticMeshComponent, StaticMeshComponent ); } return StaticMeshActorElement; };
918 Объявляет — FString ActorName = Actor->GetName();
920 Если (bNeedsTemplates)
922   Вызывает AddTemplate( UDatasmithActorTemplate::StaticClass(), Actor, Actor )
924   Объявляет — USceneComponent* RootComponent = Actor->GetRootComponent();
925   Вызывает AddTemplate( UDatasmithSceneComponentTemplate::StaticClass(), RootComponent, RootComponent->GetOwner() )
926   Вызывает UDatasmithAssetUserData::SetDatasmithUserDataValueForKey(RootComponent, UDatasmithAssetUserData::UniqueIdMetaDataKey, Actor->GetName() )
929 Объявляет — TSharedPtr< IDatasmithActorElement > ActorElement;
931 Если ( AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(Actor) )
933   Записывает в ActorElement значение CreateMeshActorElement( ActorName, StaticMeshActor->GetStaticMeshComponent() )
935 Иначе
935   Если ( ADatasmithAreaLightActor* AreaLightActor = Cast<ADatasmithAreaLightActor>(Actor) )
937     Если (bNeedsTemplates)
939       Вызывает AddTemplate( UDatasmithAreaLightActorTemplate::StaticClass(), AreaLightActor, AreaLightActor )
942     Записывает в ActorElement значение ConvertAreaLightActorToActorElement( AreaLightActor )
944   Иначе
944     Если ( ALight* LightActor = Cast<ALight>(Actor) )
946       Если (bNeedsTemplates)
948         Объявляет — ULightComponent* LightComponent = LightActor->GetLightComponent();
949         Вызывает AddTemplate( UDatasmithLightComponentTemplate::StaticClass(), LightComponent, LightComponent )
951         Если (UPointLightComponent* PointLightComponent = Cast< UPointLightComponent >(LightComponent))
953           Вызывает AddTemplate( UDatasmithPointLightComponentTemplate::StaticClass(), LightComponent, LightComponent )
957       Записывает в ActorElement значение ConvertLightActorToActorElement( LightActor )
959     Иначе
959       Если ( ALightmassPortal* LightmassActor = Cast<ALightmassPortal>(Actor) )
961         Объявляет — TSharedPtr< IDatasmithLightmassPortalElement > LightmassActorElement = FDatasmithSceneFactory::CreateLightmassPortal( *ActorName );
962         Записывает в ActorElement значение LightmassActorElement
964       Иначе
964         Если ( ACineCameraActor* CameraActor = Cast<ACineCameraActor>(Actor) )
966           Если (bNeedsTemplates)
968             Объявляет — UCineCameraComponent* CineCameraComponent = CameraActor->GetCineCameraComponent();
969             Вызывает AddTemplate( UDatasmithCineCameraComponentTemplate::StaticClass(), CineCameraComponent, CineCameraComponent )
972           Записывает в ActorElement значение ConvertCameraActorToActorElement( CameraActor )
974         Иначе
974           Если ( ALandscape* LandscapeActor = Cast<ALandscape>(Actor) )
976             Записывает в ActorElement значение ConvertLandscapeActorToActorElement( LandscapeActor )
978           Иначе
978             Если ( APostProcessVolume* PostProcessVolume = Cast<APostProcessVolume>(Actor) )
980               Объявляет — TSharedPtr< IDatasmithPostProcessVolumeElement > PostProcessVolumeElement = FDatasmithSceneFactory::CreatePostProcessVolume( *ActorName );
982               Вызывает PostProcessVolumeElement->SetEnabled( PostProcessVolume->bEnabled )
983               Вызывает PostProcessVolumeElement->SetUnbound( PostProcessVolume->bUnbound )
985               Объявляет — TSharedPtr< IDatasmithPostProcessElement > PostProcessElement = ConvertPostProcessToPostProcessElement( PostProcessVolume->Settings );
987               Вызывает PostProcessVolumeElement->SetSettings( PostProcessElement.ToSharedRef() )
989               Записывает в ActorElement значение PostProcessVolumeElement
991             Иначе
993               Объявляет — EDatasmithElementType ActorType = EDatasmithElementType::None;
995               Если ( Actor->GetInstanceComponents().Num() > 0 )
997                 Перебор — for(const UActorComponent* ActorComponent : Actor->GetInstanceComponents())
999                   Если (Cast<UHierarchicalInstancedStaticMeshComponent>(ActorComponent) != nullptr)
1001                     Записывает в ActorType значение EDatasmithElementType::HierarchicalInstanceStaticMesh
1002                     Выходит из ближайшего цикла или switch — break;
1007               Выбор ветви — switch(ActorType)
1009                 Ветка EDatasmithElementType::HierarchicalInstanceStaticMesh
1011                   Объявляет — const UHierarchicalInstancedStaticMeshComponent* HISMComponent = nullptr;
1012                   Перебор — for(const UActorComponent* ActorComponent : Actor->GetInstanceComponents())
1014                     Если (Cast<UHierarchicalInstancedStaticMeshComponent>(ActorComponent) != nullptr)
1016                       Записывает в HISMComponent значение Cast<UHierarchicalInstancedStaticMeshComponent>(ActorComponent)
1017                       Выходит из ближайшего цикла или switch — break;
1020                   Вызывает check( HISMComponent )
1022                   Объявляет — TSharedPtr< IDatasmithHierarchicalInstancedStaticMeshActorElement > HISMActorElement = FDatasmithSceneFactory::CreateHierarchicalInstanceStaticMeshActor( *ActorName );
1023                   Вызывает HISMActorElement->ReserveSpaceForInstances( HISMComponent->GetInstanceCount() )
1025                   Цикл — for(int32 Index = 0; Index < HISMComponent->GetInstanceCount(); ++Index)
1027                     Объявляет — FTransform InstanceTransform;
1028                     Вызывает HISMComponent->GetInstanceTransform( Index, InstanceTransform )
1030                     Вызывает HISMActorElement->AddInstance( InstanceTransform )
1033                   Перебор — for(UMaterialInterface* MaterialInterface : HISMComponent->OverrideMaterials)
1036                     Если (MaterialInterface)
1038                       Вызывает HISMActorElement->AddMaterialOverride(*MaterialInterface->GetName(), 0)
1042                   Объявляет — FString StaticMeshTag = FDatasmithImporterUtils::GetDatasmithElementIdString( HISMComponent->GetStaticMesh() );
1043                   Вызывает HISMActorElement->SetStaticMeshPathName( *StaticMeshTag )
1045                   Записывает в ActorElement значение HISMActorElement
1047                   Выходит из ближайшего цикла или switch — break;
1048                 Ветка EDatasmithElementType::None
1049                 Ветка default
1051                   Записывает в ActorElement значение FDatasmithSceneFactory::CreateActor( *ActorName )
1052                   Объявляет — TArray<UStaticMeshComponent*> MeshComponents;
1053                   Вызывает Actor->GetComponents( MeshComponents )
1054                   Перебор — for(UStaticMeshComponent* MeshComponent : MeshComponents)
1056                     Объявляет — TSharedPtr< IDatasmithMeshActorElement > MeshActorElement = CreateMeshActorElement( ActorName, MeshComponent );
1057                     Вызывает MeshActorElement->SetIsAComponent(true)
1058                     Вызывает ActorElement->AddChild( MeshActorElement )
1061                   Выходит из ближайшего цикла или switch — break;
1065 Если (!ActorElement.IsValid())
1067   Возвращает TSharedPtr< IDatasmithActorElement >()
1071 Вызывает ActorElement->SetLabel( *Actor->GetActorLabel() )
1074 Объявляет — const FTransform& WorldTransform = Actor->GetTransform();
1076 Вызывает ActorElement->SetTranslation( WorldTransform.GetLocation() )
1077 Вызывает ActorElement->SetRotation( WorldTransform.GetRotation() )
1078 Вызывает ActorElement->SetScale( WorldTransform.GetScale3D() )
1081 Если (Actor->Layers.Num() > 0)
1083   Объявляет — FString CsvLayersNames = Actor->Layers[0].ToString();
1084   Цикл — for(int32 Index = 1; Index < Actor->Layers.Num(); ++Index)
1086     Обновляет CsvLayersNames операцией += с TEXT(",") + Actor->Layers[Index].ToString()
1089   Вызывает ActorElement->SetLayer( *CsvLayersNames )
1092 Вызывает ExtractMetaDataFromActor( Actor, ActorElement, SceneElement )
1094 Возвращает ActorElement
```

<a id="sym-195301"></a>

## FDatasmithImporterUtilsHelper::ConvertActorToActorElement::__anonc1eaae860302

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 885 · function

```
FDatasmithImporterUtilsHelper::ConvertActorToActorElement::__anonc1eaae860302(UClass* TemplateClass, UObject* Source, UObject* Outer)
```

Лямбда AST · строки 885–889

```
884 Захват лямбды — []
886 Объявляет — UDatasmithObjectTemplate* DatasmithTemplate = NewObject< UDatasmithObjectTemplate >( Outer, TemplateClass );
887 Вызывает DatasmithTemplate->Load( Source )
888 Вызывает FDatasmithObjectTemplateUtils::SetObjectTemplate( Outer, DatasmithTemplate )
```

<a id="sym-195302"></a>

## FDatasmithImporterUtilsHelper::ConvertActorToActorElement::__anonc1eaae860402

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 892 · function

```
FDatasmithImporterUtilsHelper::ConvertActorToActorElement::__anonc1eaae860402(FString& ElementName, UStaticMeshComponent* StaticMeshComponent)
```

Лямбда AST · строки 892–916

```
891 Захват лямбды — [&]
893 Объявляет — TSharedPtr< IDatasmithMeshActorElement > StaticMeshActorElement = FDatasmithSceneFactory::CreateMeshActor( *ElementName );
895 Перебор — for( UMaterialInterface* MaterialInterface : StaticMeshComponent->OverrideMaterials )
897   Если ( MaterialInterface )
899     Вызывает StaticMeshActorElement->AddMaterialOverride( *MaterialInterface->GetName(), 0 )
901   Вызывает StaticMeshActorElement->AddMaterialOverride( TEXT(""), 0 )
904 Если ( UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh() )
906   Объявляет — FString StaticMeshTag = FDatasmithImporterUtils::GetDatasmithElementIdString( StaticMesh );
907   Вызывает StaticMeshActorElement->SetStaticMeshPathName(*StaticMeshTag)
910 Если (bNeedsTemplates)
912   Вызывает AddTemplate( UDatasmithStaticMeshComponentTemplate::StaticClass(), StaticMeshComponent, StaticMeshComponent )
915 Возвращает StaticMeshActorElement
```

<a id="sym-195303"></a>

## FDatasmithImporterUtilsHelper::AddActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1097 · function

```
void FDatasmithImporterUtilsHelper::AddActorElement(TSharedPtr<IDatasmithActorElement> & ParentActorElement,TSharedPtr<IDatasmithScene> & SceneElement,const TArray<AActor * > & ChildrenActors)
```

AST · строки 1097–1115

```
1099 Перебор — for(AActor* ChildActor : ChildrenActors)
1101   Объявляет — TSharedPtr< IDatasmithActorElement > ChildActorElement = ConvertActorToActorElement( ChildActor, SceneElement );
1103   Если (!ChildActorElement.IsValid())
1105     Переходит к следующей итерации — continue;
1108   Вызывает ParentActorElement->AddChild( ChildActorElement )
1110   Объявляет — TArray<AActor*> ActorsToVisit;
1111   Вызывает ChildActor->GetAttachedActors( ActorsToVisit )
1113   Вызывает AddActorElement( ChildActorElement, SceneElement, ActorsToVisit )
```

<a id="sym-195304"></a>

## FDatasmithImporterUtils::FillSceneElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1118 · function

```
void FDatasmithImporterUtils::FillSceneElement(TSharedPtr<IDatasmithScene> & SceneElement,const TArray<AActor * > & RootActors)
```

AST · строки 1118–1139

```
1120 Перебор — for( AActor* RootActor : RootActors )
1123   Объявляет — TSharedPtr< IDatasmithActorElement > RootActorElement = FDatasmithImporterUtilsHelper::ConvertActorToActorElement( RootActor, SceneElement );
1125   Если (!RootActorElement.IsValid())
1127     Переходит к следующей итерации — continue;
1131   Вызывает SceneElement->AddActor( RootActorElement )
1134   Объявляет — TArray<AActor*> ActorsToVisit;
1135   Вызывает RootActor->GetAttachedActors( ActorsToVisit )
1137   Вызывает FDatasmithImporterUtilsHelper::AddActorElement( RootActorElement, SceneElement, ActorsToVisit )
```

<a id="sym-195305"></a>

## FDatasmithImporterUtils::GetOrderedListOfMaterialsReferencedByMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1141 · function

```
TArray<FDatasmithImporterUtils::FFunctionAndMaterialsThatUseIt> FDatasmithImporterUtils::GetOrderedListOfMaterialsReferencedByMaterials(TSharedPtr<IDatasmithScene> & SceneElement)
```

AST · строки 1141–1258

```
1144 Объявляет — TMap<FString, TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>> MaterialToFunctionNameMap;
1146 Объявляет — TMap<FString, TSharedPtr<IDatasmithUEPbrMaterialElement>> MaterialNameMap;
1149 Вызывает MaterialToFunctionNameMap.Reserve(SceneElement->GetMaterialsCount())
1150 Вызывает MaterialNameMap.Reserve(SceneElement->GetMaterialsCount())
1151 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < SceneElement->GetMaterialsCount(); ++MaterialIndex)
1153   Объявляет — const TSharedPtr<IDatasmithBaseMaterialElement> BaseMaterialElement = SceneElement->GetMaterial(MaterialIndex);
1155   Если (!BaseMaterialElement->IsA(EDatasmithElementType::UEPbrMaterial))
1157     Переходит к следующей итерации — continue;
1160   Объявляет — const TSharedPtr<IDatasmithUEPbrMaterialElement> UEPbrMaterialElement = StaticCastSharedPtr<IDatasmithUEPbrMaterialElement>(BaseMaterialElement);
1162   Объявляет — FString BaseMaterialName = BaseMaterialElement->GetName();
1163   Объявляет — uint32 BaseMaterialHash = GetTypeHash(BaseMaterialName);
1164   Записывает в MaterialNameMap.FindOrAddByHash(BaseMaterialHash, MoveTemp(BaseMaterialName)) значение UEPbrMaterialElement
1166   Цикл — for (int32 MaterialExpressionIndex = 0; MaterialExpressionIndex < UEPbrMaterialElement->GetExpressionsCount(); ++MaterialExpressionIndex)
1168     Если (UEPbrMaterialElement->GetExpression(MaterialExpressionIndex)->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
1170       Объявляет — const FString FunctionPathName(StaticCast<IDatasmithMaterialExpressionFunctionCall*>(UEPbrMaterialElement->GetExpression(MaterialExpressionIndex))->GetFunctionPathName());
1171       Если (FPaths::IsRelative(FunctionPathName))
1173         Объявляет — uint32 FunctionPathNameHash = GetTypeHash(FunctionPathName);
1174         Если (TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>* Values = MaterialToFunctionNameMap.FindByHash(FunctionPathNameHash, FunctionPathName))
1176           Вызывает check(!Values->ContainsByHash(BaseMaterialHash, BaseMaterialElement->GetName()))
1179         Вызывает MaterialToFunctionNameMap.FindOrAddByHash(BaseMaterialHash, BaseMaterialElement->GetName()).AddByHash(FunctionPathNameHash, FunctionPathName)
1186 Объявляет — TArray<FFunctionAndMaterialsThatUseIt> ReferencedMaterialAndTheirReferencer;
1187 Вызывает ReferencedMaterialAndTheirReferencer.Reserve(MaterialToFunctionNameMap.Num())
1188 Объявляет — TMap<TSharedPtr<IDatasmithUEPbrMaterialElement>, int32> VisitedAndInsertionIndex;
1189 Вызывает VisitedAndInsertionIndex.Reserve(MaterialToFunctionNameMap.Num())
1192 Объявляет — TFunction<void (const TSharedPtr<IDatasmithUEPbrMaterialElement>&, const TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>&, const TSharedPtr<IDatasmithUEPbrMaterialElement>&)> DepthFirstSearch;
1194 Записывает в DepthFirstSearch значение [&MaterialToFunctionNameMap, &MaterialNameMap, &ReferencedMaterialAndTheirReferencer, &VisitedAndInsertionIndex, &DepthFirstSearch] (const TSharedPtr<IDatasmithUEPbrMaterialElement>& CurrentElement, const TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>& Dependencies, const TSharedPtr<IDatasmithUEPbrMaterialElement>& Parent) { uint32 CurrentHash = GetTypeHash(CurrentElement); // Check if visited if (int32* Index = VisitedAndInsertionIndex.FindByHash(CurrentHash, CurrentElement)) { // update output to add the dependent ReferencedMaterialAndTheirReferencer[*Index].Value.Add(Parent); return; } // Visit children for (const FString& Dependency : Dependencies) { uint32 DependencyHash = GetTypeHash(Dependency); const TSharedPtr<IDatasmithUEPbrMaterialElement>* NextElement = MaterialNameMap.FindByHash(DependencyHash, Dependency); if (NextElement) { if (const TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>* NextElementDependencies = MaterialToFunctionNameMap.FindByHash(DependencyHash, Dependency)) { DepthFirstSearch(*NextElement, *NextElementDependencies, CurrentElement); } else { DepthFirstSearch(*NextElement, TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>(), CurrentElement); } } } // Mark Visited and add to output VisitedAndInsertionIndex.AddByHash(CurrentHash, CurrentElement, ReferencedMaterialAndTheirReferencer.Num()); TArray<TSharedPtr<IDatasmithUEPbrMaterialElement>> Parents; Parents.Add(Parent); ReferencedMaterialAndTheirReferencer.Emplace(CurrentElement, MoveTemp(Parents)); }
1231 Перебор — for (const TPair<FString, TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>>& Pair : MaterialToFunctionNameMap)
1233   Объявляет — const TSharedPtr<IDatasmithUEPbrMaterialElement>& CurrentElement = MaterialNameMap.FindChecked(Pair.Key);
1235   Если (!VisitedAndInsertionIndex.Contains(CurrentElement))
1238     Перебор — for (const FString& Dependency : Pair.Value)
1240       Объявляет — uint32 DependencyHash = GetTypeHash(Dependency);
1241       Объявляет — const TSharedPtr<IDatasmithUEPbrMaterialElement>* CurrentDependency = MaterialNameMap.FindByHash(DependencyHash, Dependency);
1242       Если (CurrentDependency)
1244         Если (const TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>* DependenciesOfDependency = MaterialToFunctionNameMap.FindByHash(DependencyHash, Dependency))
1246           Вызывает DepthFirstSearch(*CurrentDependency, *DependenciesOfDependency, CurrentElement)
1248         Иначе
1250           Вызывает DepthFirstSearch(*CurrentDependency, TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>(), CurrentElement)
1257 Возвращает ReferencedMaterialAndTheirReferencer
```

<a id="sym-195306"></a>

## FDatasmithImporterUtils::GetOrderedListOfMaterialsReferencedByMaterials::__anonc1eaae860502

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1195 · function

```
FDatasmithImporterUtils::GetOrderedListOfMaterialsReferencedByMaterials::__anonc1eaae860502(const TSharedPtr<IDatasmithUEPbrMaterialElement>& CurrentElement, const TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>& Dependencies, const TSharedPtr<IDatasmithUEPbrMaterialElement>& Parent)
```

Лямбда AST · строки 1195–1229

```
1194 Захват лямбды — [&MaterialToFunctionNameMap, &MaterialNameMap, &ReferencedMaterialAndTheirReferencer, &VisitedAndInsertionIndex, &DepthFirstSearch]
1196 Объявляет — uint32 CurrentHash = GetTypeHash(CurrentElement);
1198 Если (int32* Index = VisitedAndInsertionIndex.FindByHash(CurrentHash, CurrentElement))
1201   Вызывает ReferencedMaterialAndTheirReferencer[*Index].Value.Add(Parent)
1202   Завершает вызов без значения
1206 Перебор — for (const FString& Dependency : Dependencies)
1208   Объявляет — uint32 DependencyHash = GetTypeHash(Dependency);
1209   Объявляет — const TSharedPtr<IDatasmithUEPbrMaterialElement>* NextElement = MaterialNameMap.FindByHash(DependencyHash, Dependency);
1210   Если (NextElement)
1212     Если (const TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>* NextElementDependencies = MaterialToFunctionNameMap.FindByHash(DependencyHash, Dependency))
1214       Вызывает DepthFirstSearch(*NextElement, *NextElementDependencies, CurrentElement)
1216     Иначе
1218       Вызывает DepthFirstSearch(*NextElement, TSet<FString, TStringPointerSetKeyFuncs_DEPRECATED<FString>>(), CurrentElement)
1224 Вызывает VisitedAndInsertionIndex.AddByHash(CurrentHash, CurrentElement, ReferencedMaterialAndTheirReferencer.Num())
1225 Объявляет — TArray<TSharedPtr<IDatasmithUEPbrMaterialElement>> Parents;
1226 Вызывает Parents.Add(Parent)
1228 Вызывает ReferencedMaterialAndTheirReferencer.Emplace(CurrentElement, MoveTemp(Parents))
```

<a id="sym-195307"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::FDatasmithMaterialImportIterator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1260 · function

```
FDatasmithImporterUtils::FDatasmithMaterialImportIterator::FDatasmithMaterialImportIterator(const FDatasmithImportContext & InImportContext)
```

Границы Ctags · строки 1260–1300

```
1264 Если (!ImportContext.bIsAReimport || !ImportContext.SceneAsset)
1266   Завершает вызов без значения
1269 Объявляет — auto DoesParentWithSameNameExist = [this](TSharedPtr<IDatasmithBaseMaterialElement> Mat) { if (TSoftObjectPtr<UMaterialInterface>* MatInterface = ImportContext.SceneAsset->Materials.Find(Mat->GetName())) { if (UMaterialInstanceConstant* MaterialInstance = Cast< UMaterialInstanceConstant >(MatInterface->Get())) { const FString ParentDatasmithUniqueId = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(MaterialInstance->Parent, UDatasmithAssetUserData::UniqueIdMetaDataKey); return MaterialInstance->Parent && ParentDatasmithUniqueId == Mat->GetName(); } } return false; };
1283 Вызывает SortedMaterials.Reserve(ImportContext.FilteredScene->GetMaterialsCount())
1284 Объявляет — int32 NumMaterialMovedToFront = 0;
1286 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < ImportContext.FilteredScene->GetMaterialsCount(); ++MaterialIndex)
1288   Вызывает SortedMaterials.Add(ImportContext.FilteredScene->GetMaterial(MaterialIndex))
1291   Если (DoesParentWithSameNameExist(SortedMaterials[MaterialIndex]))
1293     Если (NumMaterialMovedToFront != MaterialIndex)
1295       Вызывает SortedMaterials.Swap(NumMaterialMovedToFront,MaterialIndex)
1297     Операция — NumMaterialMovedToFront++
```

<a id="sym-195308"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::FDatasmithMaterialImportIterator::__anonc1eaae860602

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1270 · function

```
FDatasmithImporterUtils::FDatasmithMaterialImportIterator::FDatasmithMaterialImportIterator::__anonc1eaae860602(TSharedPtr<IDatasmithBaseMaterialElement> Mat)
```

Лямбда AST · строки 1270–1281

```
1269 Захват лямбды — [this]
1271 Если (TSoftObjectPtr<UMaterialInterface>* MatInterface = ImportContext.SceneAsset->Materials.Find(Mat->GetName()))
1273   Если (UMaterialInstanceConstant* MaterialInstance = Cast< UMaterialInstanceConstant >(MatInterface->Get()))
1275     Объявляет — const FString ParentDatasmithUniqueId = UDatasmithAssetUserData::GetDatasmithUserDataValueForKey(MaterialInstance->Parent, UDatasmithAssetUserData::UniqueIdMetaDataKey);
1276     Возвращает MaterialInstance->Parent && ParentDatasmithUniqueId == Mat->GetName()
1280 Возвращает false
```

<a id="sym-195309"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator ++

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1302 · function

```
FDatasmithImporterUtils::FDatasmithMaterialImportIterator & FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator ++()
```

Границы Ctags · строки 1302–1306

```
1304 Операция — ++CurrentIndex
1305 Возвращает *this
```

<a id="sym-195310"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator bool

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1308 · function

```
FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator bool() const
```

Границы Ctags · строки 1308–1318

```
1310 Если (ImportContext.bIsAReimport)
1312   Возвращает CurrentIndex < SortedMaterials.Num()
1314 Иначе
1316   Возвращает CurrentIndex < ImportContext.FilteredScene->GetMaterialsCount()
```

<a id="sym-195311"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::Value

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1320 · function

```
const TSharedPtr<IDatasmithBaseMaterialElement> & FDatasmithImporterUtils::FDatasmithMaterialImportIterator::Value() const
```

Границы Ctags с фрагментами · строки 1320–1332

```
1322 Если (ImportContext.bIsAReimport)
1324   Возвращает SortedMaterials[CurrentIndex]
1326 Иначе
1329   Объявляет — const TSharedPtr<const IDatasmithScene>& DatasmithScene(ImportContext.FilteredScene);
1330   Возвращает DatasmithScene->GetMaterial(CurrentIndex)
```

<a id="sym-195312"></a>

## FDatasmithImporterUtils::StaticDuplicateObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1334 · function

```
UObject * FDatasmithImporterUtils::StaticDuplicateObject(UObject * SourceObject,UObject * Outer,const FName Name)
```

AST · строки 1334–1348

```
1336 Если (UStaticMesh* SourceMesh = Cast< UStaticMesh >(SourceObject))
1338   Объявляет — const bool bIgnoreBulkData = false;
1339   Возвращает DuplicateStaticMesh(SourceMesh, Outer, Name, bIgnoreBulkData)
1347 Возвращает ::DuplicateObject< UObject >( SourceObject, Outer, Name )
```

<a id="sym-195313"></a>

## FDatasmithImporterUtils::DuplicateStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1350 · function

```
UStaticMesh * FDatasmithImporterUtils::DuplicateStaticMesh(UStaticMesh * SourceStaticMesh,UObject * Outer,const FName Name,bool bIgnoreBulkData)
```

AST · строки 1350–1404

```
1354 Объявляет — TArray<FStaticMeshSourceModel> SourceModels = SourceStaticMesh->MoveSourceModels();
1355 Объявляет — FStaticMeshSourceModel HiResSourceModel = SourceStaticMesh->MoveHiResSourceModel();
1358 Вызывает SourceStaticMesh->SetFlags(RF_ArchetypeObject)
1365 Объявляет — UStaticMesh* DuplicateMesh = ::DuplicateObject< UStaticMesh >(SourceStaticMesh, Outer, Name);
1368 Вызывает SourceStaticMesh->ClearFlags(RF_ArchetypeObject)
1369 Вызывает DuplicateMesh->ClearFlags(RF_ArchetypeObject)
1370 Вызывает DuplicateMesh->GetHiResSourceModel().CreateSubObjects(DuplicateMesh)
1372 Если (bIgnoreBulkData)
1376   Перебор — for (FStaticMeshSourceModel& SourceModel : SourceModels)
1378     Объявляет — FStaticMeshSourceModel& DuplicateSourceModel = DuplicateMesh->AddSourceModel();
1381     Записывает в DuplicateSourceModel.BuildSettings значение SourceModel.BuildSettings
1382     Записывает в DuplicateSourceModel.ReductionSettings значение SourceModel.ReductionSettings
1383     Записывает в DuplicateSourceModel.ScreenSize значение SourceModel.ScreenSize
1384     Записывает в DuplicateSourceModel.bImportWithBaseMesh значение SourceModel.bImportWithBaseMesh
1385     Записывает в DuplicateSourceModel.SourceImportFilename значение SourceModel.SourceImportFilename
1389   Вызывает SourceStaticMesh->SetSourceModels(MoveTemp(SourceModels))
1390   Вызывает SourceStaticMesh->SetHiResSourceModel(MoveTemp(HiResSourceModel))
1392 Иначе
1396   Вызывает SourceStaticMesh->MarkAsGarbage()
1399   Вызывает DuplicateMesh->SetSourceModels(MoveTemp(SourceModels))
1400   Вызывает DuplicateMesh->SetHiResSourceModel(MoveTemp(HiResSourceModel))
1403 Возвращает DuplicateMesh
```

<a id="sym-195314"></a>

## FScopedLogger::FScopedLogger

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1406 · function

```
FScopedLogger::FScopedLogger(FName LogTitle,const FText & LogLabel)
```

AST · строки 1406–1412

```
1407 Инициализирует — : Title(LogTitle) , MessageLogModule(FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog")) , LogListing(MessageLogModule.GetLogListing(Title))
1411 Вызывает LogListing->SetLabel(LogLabel)
```

<a id="sym-195315"></a>

## FScopedLogger::~FScopedLogger

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1414 · function

```
FScopedLogger::~FScopedLogger()
```

Передаёт управление Dump с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1414–1417

```
1416 Вызывает Dump(true)
```

<a id="sym-195316"></a>

## FScopedLogger::Push

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1419 · function

```
TSharedRef<FTokenizedMessage> FScopedLogger::Push(EMessageSeverity::Type Severity,const FText & Message)
```

AST · строки 1419–1426

```
1421 Объявляет — FScopeLock Lock(&TokenizedMessageCS);
1423 Вызывает TokenizedMessages.Add(FTokenizedMessage::Create(Severity, Message))
1425 Возвращает TokenizedMessages.Last()
```

<a id="sym-195317"></a>

## FScopedLogger::Dump

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1428 · function

```
void FScopedLogger::Dump(bool bClearPrevious)
```

AST · строки 1428–1443

```
1430 Объявляет — FScopeLock Lock(&TokenizedMessageCS);
1432 Если (TokenizedMessages.Num() > 0)
1434   Если (bClearPrevious)
1436     Вызывает ClearLog()
1439   Вызывает LogListing->AddMessages(TokenizedMessages)
1440   Вызывает LogListing->NotifyIfAnyMessages(NSLOCTEXT("DatasmithLoggerNotification", "Log", "There were issues with the import."), EMessageSeverity::Info)
1441   Вызывает ClearPending()
```

<a id="sym-195318"></a>

## FScopedLogger::ClearLog

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1445 · function

```
void FScopedLogger::ClearLog()
```

Передаёт управление LogListing->ClearMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1445–1448

```
1447 Вызывает LogListing->ClearMessages()
```

<a id="sym-195319"></a>

## FScopedLogger::ClearPending

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1450 · function

```
void FScopedLogger::ClearPending()
```

AST · строки 1450–1455

```
1452 Объявляет — FScopeLock Lock(&TokenizedMessageCS);
1454 Вызывает TokenizedMessages.Empty()
```

<a id="sym-195320"></a>

## FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1457 · function

```
bool FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles(FString PlmXmlFileName,const TSet<FString> & FilesToProcess,TArray<FString> & FilesNotProcessed)
```

AST · строки 1457–1572

```
1461 Объявляет — FDatasmithSceneSource SomeCADFileSource;
1462 Вызывает SomeCADFileSource.SetSourceFile("test.jt")
1463 Объявляет — TSharedPtr<IDatasmithTranslator> TranslatorForCADFiles = FDatasmithTranslatorManager::Get().SelectFirstCompatible(SomeCADFileSource);
1464 Если (!TranslatorForCADFiles.IsValid())
1466   Вызывает UE_LOGF(LogDatasmithImport, Error, "Datasmith import error: no translator found for CAD files. Abort import.")
1467   Возвращает false
1470 Объявляет — FName CADTranslatorName = TranslatorForCADFiles->GetFName();
1471 Объявляет — TArray<FString> FilesToProcessWithPlmXml;
1472 Перебор — for (const FString& FileName : FilesToProcess)
1474   Объявляет — FDatasmithSceneSource Source;
1475   Вызывает Source.SetSourceFile(FileName)
1476   Объявляет — TSharedPtr<IDatasmithTranslator> Translator = FDatasmithTranslatorManager::Get().SelectFirstCompatible(Source);
1478   Объявляет — bool bIsCADFile = Translator.IsValid() && (Translator->GetFName() == CADTranslatorName);
1479   Если (bIsCADFile)
1481     Вызывает FilesToProcessWithPlmXml.Add(FileName)
1483   Иначе
1485     Вызывает FilesNotProcessed.Add(FileName)
1491 Если (FilesToProcessWithPlmXml.Num() <= 0)
1493   Возвращает false
1496 Операция — class FXmlWriter { public: FString Buffer; FXmlWriter() { Buffer = TEXT("<?xml version=\"1.0\" encoding=\"utf-8\"?>"); Buffer += LINE_TERMINATOR; } class FTagGuard { public: FTagGuard(FXmlWriter& InWriter, FString Opening, FString InClosing) : Writer(InWriter) , Closing(InClosing) { Writer.Buffer += Opening; Writer.Buffer += LINE_TERMINATOR; } ~FTagGuard() { Writer.Buffer += Closing; Writer.Buffer += LINE_TERMINATOR; } private: FXmlWriter& Writer; FString Closing; }; }
1528 Объявляет — FXmlWriter Writer;
1529 Объявляет — FString& Buffer = Writer.Buffer;
1533 Объявляет — FXmlWriter::FTagGuard PLMXMLTag(Writer, TEXT("<PLMXML xmlns=\"http://www.plmxml.org/Schemas/PLMXMLSchema\">"), "</PLMXML>");
1534 Объявляет — FXmlWriter::FTagGuard ProductDefTag(Writer, TEXT("<ProductDef id=\"id1\">"), TEXT("</ProductDef>"));
1537 Объявляет — int32 CurrentId = 2;
1540 Объявляет — TArray<FString> InstanceIds;
1541 Вызывает InstanceIds.Reserve(FilesToProcessWithPlmXml.Num())
1542 Перебор — for (const FString& FileName : FilesToProcessWithPlmXml)
1544   Вызывает InstanceIds.Add(FString::Printf(TEXT("id%d"), CurrentId++))
1546 Объявляет — FXmlWriter::FTagGuard InstanceGraphTag(Writer, FString::Printf(TEXT("<InstanceGraph id=\"id2\" rootRefs=\"%s\">"), *FString::Join(InstanceIds, TEXT(" "))), TEXT("</InstanceGraph>"));
1548 Цикл — for (int32 FileIndex = 0; FileIndex < FilesToProcessWithPlmXml.Num(); ++FileIndex)
1550   Объявляет — const FString& FileName = FilesToProcessWithPlmXml[FileIndex];
1551   Объявляет — FString InstanceId = InstanceIds[FileIndex];
1552   Объявляет — FString InstanceName = FPaths::GetBaseFilename(FileName);
1553   Объявляет — FString PartId = FString::Printf(TEXT("id%d"), CurrentId++);
1554   Объявляет — FString RepresentationId = FString::Printf(TEXT("id%d"), CurrentId++);
1556   Объявляет — FXmlWriter::FTagGuard ProductInstanceTag(Writer, FString::Printf(TEXT("<ProductInstance id=\"%s\" name=\"%s\" partRef=\"#%s\">"), *InstanceId, *InstanceName, *PartId), TEXT("</ProductInstance>"));
1559   Объявляет — FXmlWriter::FTagGuard ProductRevisionViewTag(Writer, FString::Printf(TEXT("<ProductRevisionView id=\"%s\" name=\"%s\">"), *PartId, *InstanceName), TEXT("</ProductRevisionView>"));
1561   Объявляет — FXmlWriter::FTagGuard RepresentationTag(Writer, FString::Printf(TEXT("<Representation id=\"%s\" location=\"%s\">"), *RepresentationId, *FileName), TEXT("</Representation>"));
1566 Если (!FFileHelper::SaveStringToFile(Buffer, *PlmXmlFileName, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
1568   Вызывает UE_LOGF(LogDatasmithImport, Error, "Datasmith import error: Failed to create PlmXml file '%ls' for parallel loading ...", *PlmXmlFileName)
1569   Возвращает false
1571 Возвращает true
```

<a id="sym-195321"></a>

## FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles::FXmlWriter::FXmlWriter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1501 · function

```
FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles::FXmlWriter::FXmlWriter()
```

AST · строки 1501–1505

```
1503 Записывает в Buffer значение TEXT("<?xml version=\"1.0\" encoding=\"utf-8\"?>")
1504 Обновляет Buffer операцией += с LINE_TERMINATOR
```

<a id="sym-195322"></a>

## FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles::FXmlWriter::FTagGuard::FTagGuard

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1510 · function

```
FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles::FXmlWriter::FTagGuard::FTagGuard(FXmlWriter & InWriter,FString Opening,FString InClosing)
```

AST · строки 1510–1516

```
1511 Инициализирует — : Writer(InWriter) , Closing(InClosing)
1514 Обновляет Writer.Buffer операцией += с Opening
1515 Обновляет Writer.Buffer операцией += с LINE_TERMINATOR
```

<a id="sym-195323"></a>

## FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles::FXmlWriter::FTagGuard::~FTagGuard

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithImporterUtils.cpp, строка 1517 · function

```
FDatasmithImporterUtils::CreatePlmXmlSceneFromCADFiles::FXmlWriter::FTagGuard::~FTagGuard()
```

AST · строки 1517–1521

```
1519 Обновляет Writer.Buffer операцией += с Closing
1520 Обновляет Writer.Buffer операцией += с LINE_TERMINATOR
```

<a id="sym-195324"></a>

## __anon782f1e460111::PreviousPowerOfTwo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 37 · function

```
int32 __anon782f1e460111::PreviousPowerOfTwo(int32 Reference)
```

AST · строки 37–48

```
39 Объявляет — int32 PreviousValue = 2;
40 Объявляет — int32 NextValue = PreviousValue << 1;
41 Цикл с условием — while (Reference > NextValue)
43   Записывает в PreviousValue значение NextValue
44   Записывает в NextValue значение PreviousValue << 1
47 Возвращает PreviousValue
```

<a id="sym-195325"></a>

## __anon782f1e460111::NextPowerOfTwo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 50 · function

```
int32 __anon782f1e460111::NextPowerOfTwo(int32 Reference)
```

AST · строки 50–53

```
52 Возвращает PreviousPowerOfTwo(Reference) << 1
```

<a id="sym-195326"></a>

## __anon782f1e460111::NearestPowerOfTwo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 55 · function

```
int32 __anon782f1e460111::NearestPowerOfTwo(int32 Reference)
```

AST · строки 55–69

```
57 Объявляет — int32 PreviousValue = PreviousPowerOfTwo(Reference);
59 Объявляет — int32 NextValue = PreviousValue << 1;
61 Если ((NextValue - Reference)<(Reference - PreviousValue))
63   Возвращает NextValue
65 Иначе
67   Возвращает PreviousValue
```

<a id="sym-195327"></a>

## __anon782f1e460111::ToPowerOfTwo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 71 · function

```
int32 __anon782f1e460111::ToPowerOfTwo(int32 Reference,EDSResizeTextureMode ResizeTexturesMode)
```

AST · строки 71–84

```
73 Выбор ветви — switch (ResizeTexturesMode)
75   Ветка EDSResizeTextureMode::NearestPowerOfTwo
76     Возвращает NearestPowerOfTwo(Reference)
77   Ветка EDSResizeTextureMode::PreviousPowerOfTwo
78     Возвращает PreviousPowerOfTwo(Reference)
79   Ветка EDSResizeTextureMode::NextPowerOfTwo
80     Возвращает NextPowerOfTwo(Reference)
81   Ветка default
82     Возвращает Reference
```

<a id="sym-195328"></a>

## __anon782f1e460111::NinePoints::NinePoints

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 89 · function

```
__anon782f1e460111::NinePoints::NinePoints()
```

AST · строки 89–89

```
89 Записывает в aa значение ab = ac = ba = bb = bc = ca = cb = cc = 0
```

<a id="sym-195329"></a>

## __anon782f1e460111::Tile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 93 · function

```
int32 __anon782f1e460111::Tile(int32 x,int32 MaxTile)
```

AST · строки 93–106

```
95 Если (x < 0)
97   Записывает в x значение MaxTile - 1
100 Если (x >= MaxTile)
102   Записывает в x значение 0
105 Возвращает x
```

<a id="sym-195330"></a>

## __anon782f1e460111::FFreeImageWrapper::IsValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 111 · function

```
bool __anon782f1e460111::FFreeImageWrapper::IsValid()
```

Результат определяет оператор != для левого операнда FreeImageDllHandle и правого операнда nullptr.

AST · строки 111–111

```
111 Возвращает FreeImageDllHandle != nullptr
```

<a id="sym-195331"></a>

## __anon782f1e460111::FFreeImageWrapper::FreeImage_Initialise

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 113 · prototype

```
void __anon782f1e460111::FFreeImageWrapper::FreeImage_Initialise()
```

[Разбор связанной реализации](symbols-0196.md#sym-195332)

<a id="sym-195332"></a>

## __anon782f1e460111::FFreeImageWrapper::FreeImage_Initialise

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 121 · function

```
void __anon782f1e460111::FFreeImageWrapper::FreeImage_Initialise()
```

AST · строки 121–145

```
123 Если (FreeImageDllHandle != nullptr)
125   Завершает вызов без значения
130 Вызывает check(IsInGameThread())
132 Если (FreeImageDllHandle == nullptr)
134   Объявляет — FString FreeImageDir = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/FreeImage"), FPlatformProcess::GetBinariesSubdirectory());
135   Объявляет — FString FreeImageLibDir = FPaths::Combine(FreeImageDir, TEXT(FREEIMAGE_LIB_FILENAME));
136   Вызывает FPlatformProcess::PushDllDirectory(*FreeImageDir)
137   Записывает в FreeImageDllHandle значение FPlatformProcess::GetDllHandle(*FreeImageLibDir)
138   Вызывает FPlatformProcess::PopDllDirectory(*FreeImageDir)
141 Если (FreeImageDllHandle)
143   Вызывает ::FreeImage_Initialise()
```

<a id="sym-195333"></a>

## DatasmithTextureResizeInternal::ConvertToNormalMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 151 · prototype

```
FIBITMAP * DatasmithTextureResizeInternal::ConvertToNormalMap(FIBITMAP * Bump,FREE_IMAGE_FORMAT FifW)
```

[Разбор связанной реализации](symbols-0196.md#sym-195341)

<a id="sym-195334"></a>

## DatasmithTextureResizeInternal::PyramidProcess

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 152 · prototype

```
FIBITMAP * DatasmithTextureResizeInternal::PyramidProcess(FIBITMAP * Grey,int32 Level=1)
```

[Разбор связанной реализации](symbols-0196.md#sym-195340)

<a id="sym-195335"></a>

## DatasmithTextureResizeInternal::GetBitmapPixelInfo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 153 · prototype

```
void DatasmithTextureResizeInternal::GetBitmapPixelInfo(FIBITMAP * Bitmap,int32 & BitsPerPixel,int32 & ChannelCount)
```

[Разбор связанной реализации](symbols-0196.md#sym-195342)

<a id="sym-195336"></a>

## FDatasmithTextureResize::IsSupportedTextureExtension

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 156 · function

```
bool FDatasmithTextureResize::IsSupportedTextureExtension(const FString & Extension)
```

AST · строки 156–167

```
158 Возвращает Extension == TEXT(".bmp") || Extension == TEXT(".float") || Extension == TEXT(".pcx") || Extension == TEXT(".tga") || Extension == TEXT(".jpg") || Extension == TEXT(".jpeg") || Extension == TEXT(".exr") || Extension == TEXT(".dds") || Extension == TEXT(".hdr")
```

<a id="sym-195337"></a>

## FDatasmithTextureResize::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 169 · function

```
void FDatasmithTextureResize::Initialize()
```

Передаёт управление FFreeImageWrapper::FreeImage_Initialise без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает FFreeImageWrapper::FreeImage_Initialise()
```

<a id="sym-195338"></a>

## FDatasmithTextureResize::GetBestTextureExtension

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 174 · function

```
bool FDatasmithTextureResize::GetBestTextureExtension(const TCHAR * Source,FString & Extension)
```

AST · строки 174–241

```
176 Записывает в Extension значение FPaths::GetExtension(Source, true).ToLower()
177 Если (IsSupportedTextureExtension(Extension))
179   Возвращает true
182 Вызывает Extension.Reset()
184 Вызывает Initialize()
187 Объявляет — FREE_IMAGE_FORMAT FileType = FIF_UNKNOWN;
190 Записывает в FileType значение FreeImage_GetFileType(TCHAR_TO_FICHAR(Source), 0)
193 Если (FileType == FIF_UNKNOWN)
195   Записывает в FileType значение FreeImage_GetFIFFromFilename(TCHAR_TO_FICHAR(Source))
199 Если (FileType == FIF_UNKNOWN)
201   Возвращает false
205 Если (!FreeImage_FIFSupportsReading(FileType))
207   Возвращает false
211 Объявляет — FIBITMAP* Bitmap = FreeImage_Load(FileType, TCHAR_TO_FICHAR(Source), 0);
214 Если (!Bitmap)
216   Возвращает false
219 Объявляет — int32 BitsPerPixel = 0;
220 Объявляет — int32 ChannelCount = -1;
221 Вызывает DatasmithTextureResizeInternal::GetBitmapPixelInfo(Bitmap, BitsPerPixel, ChannelCount)
224 Если (ChannelCount < 1)
228 Иначе
228   Если (BitsPerPixel % ChannelCount != 0)
230     Записывает в Extension значение TEXT(".tga")
232   Иначе
235     Записывает в Extension значение ChannelCount < 4 ? TEXT(".png") : TEXT(".tga")
238 Вызывает FreeImage_Unload(Bitmap)
240 Возвращает true
```

<a id="sym-195339"></a>

## FDatasmithTextureResize::ResizeTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 243 · function

```
EDSTextureUtilsError FDatasmithTextureResize::ResizeTexture(const TCHAR * Source,const TCHAR * Destination,EDSResizeTextureMode Mode,uint32 MaxSize,bool bGenerateNormalMap)
```

AST · строки 243–429

```
245 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
247 Если (!PlatformFile.FileExists(Source) || FString(Source).Len() < 3)
249   Возвращает EDSTextureUtilsError::FileNotFound
252 Вызывает Initialize()
254 Если ( !FFreeImageWrapper::IsValid() )
256   Вызывает PlatformFile.CopyFile(Destination, Source, EPlatformFileRead::AllowWrite, EPlatformFileWrite::AllowRead)
257   Возвращает EDSTextureUtilsError::FreeImageNotFound
261 Объявляет — FREE_IMAGE_FORMAT FileType = FIF_UNKNOWN;
264 Записывает в FileType значение FreeImage_GetFileType(TCHAR_TO_FICHAR(Source), 0)
267 Если (FileType == FIF_UNKNOWN)
269   Записывает в FileType значение FreeImage_GetFIFFromFilename(TCHAR_TO_FICHAR(Source))
273 Если (FileType == FIF_UNKNOWN)
275   Возвращает EDSTextureUtilsError::InvalidFileType
279 Если (!FreeImage_FIFSupportsReading(FileType))
281   Возвращает EDSTextureUtilsError::InvalidFileType
285 Объявляет — FIBITMAP* Bitmap = FreeImage_Load(FileType, TCHAR_TO_FICHAR(Source), 0);
288 Если (!Bitmap)
290   Возвращает EDSTextureUtilsError::FileReadIssue
296 Объявляет — BYTE* Bits = FreeImage_GetBits(Bitmap);
297 Если (Bits == nullptr)
299   Возвращает EDSTextureUtilsError::InvalidData
303 Объявляет — const uint32 OriginalWidth = FreeImage_GetWidth(Bitmap);
304 Объявляет — const uint32 OriginalHeight = FreeImage_GetHeight(Bitmap);
307 Если ((Bits == 0) || (OriginalWidth == 0) || (OriginalHeight == 0))
309   Возвращает EDSTextureUtilsError::InvalidData
312 Объявляет — FREE_IMAGE_FORMAT FifW = FreeImage_GetFIFFromFilename(TCHAR_TO_FICHAR(Destination));
314 Если (bGenerateNormalMap)
316   Записывает в Bitmap значение DatasmithTextureResizeInternal::ConvertToNormalMap(Bitmap, FifW)
317   Если (!Bitmap)
319     Возвращает EDSTextureUtilsError::InvalidData
323 Объявляет — uint32 NewWidth = OriginalWidth;
324 Объявляет — uint32 NewHeight = OriginalHeight;
326 Если (OriginalHeight > MaxSize && OriginalHeight > OriginalWidth)
328   Записывает в NewWidth значение FMath::RoundToInt((float)MaxSize * (float)OriginalWidth / (float)OriginalHeight)
329   Записывает в NewHeight значение MaxSize
331 Иначе
331   Если (OriginalWidth > MaxSize && OriginalWidth >= OriginalHeight)
333     Записывает в NewHeight значение FMath::RoundToInt((float)MaxSize * (float)OriginalHeight / (float)OriginalWidth)
334     Записывает в NewWidth значение MaxSize
337 Объявляет — FIBITMAP* RescaledImage = nullptr;
338 Если (Mode != EDSResizeTextureMode::NoResize)
340   Записывает в NewWidth значение ToPowerOfTwo(NewWidth, Mode)
341   Записывает в NewHeight значение ToPowerOfTwo(NewHeight, Mode)
344   Записывает в RescaledImage значение (NewHeight != OriginalHeight || NewWidth != OriginalWidth) ? FreeImage_Rescale(Bitmap, NewWidth, NewHeight, FREE_IMAGE_FILTER::FILTER_LANCZOS3) : Bitmap
346 Иначе
348   Записывает в RescaledImage значение Bitmap
351 Если (FifW == FileType && bGenerateNormalMap == false && OriginalHeight == NewHeight && OriginalWidth == NewWidth)
353   Вызывает PlatformFile.CopyFile(Destination, Source, EPlatformFileRead::AllowWrite, EPlatformFileWrite::AllowRead)
355   Вызывает FreeImage_Unload(Bitmap)
357   Возвращает EDSTextureUtilsError::NoError
360 Объявляет — BOOL bSuccessfullySaved = FALSE;
362 Если (FifW == FIF_EXR || FifW == FIF_HDR)
365   Записывает в bSuccessfullySaved значение FreeImage_Save(FifW, RescaledImage, TCHAR_TO_FICHAR(Destination), 0)
368 Иначе
368   Если (bGenerateNormalMap == true)
370     Объявляет — FIBITMAP* InFloat = FreeImage_ConvertTo24Bits(RescaledImage);
372     Записывает в bSuccessfullySaved значение FreeImage_Save(FifW, InFloat, TCHAR_TO_FICHAR(Destination), 0)
373     Вызывает FreeImage_Unload(InFloat)
375   Иначе
378     Если (FreeImage_GetImageType(RescaledImage) == FIT_BITMAP)
380       Записывает в bSuccessfullySaved значение FreeImage_Save(FifW, RescaledImage, TCHAR_TO_FICHAR(Destination), 0)
383     Если (!bSuccessfullySaved)
385       Объявляет — int32 BitsPerPixel = 0;
386       Объявляет — int32 ChannelCount = -1;
387       Вызывает DatasmithTextureResizeInternal::GetBitmapPixelInfo(RescaledImage, BitsPerPixel, ChannelCount)
390       Если (FifW == FIF_PNG)
392         Объявляет — FIBITMAP* ConvertedBitmap = RescaledImage;
393         Если ((BitsPerPixel / ChannelCount) > 16)
395           Записывает в ConvertedBitmap значение FreeImage_ConvertToType(RescaledImage, FIT_UINT16, TRUE)
397         Иначе
397           Если ((BitsPerPixel / ChannelCount) < 16)
399             Записывает в ConvertedBitmap значение FreeImage_ConvertToType(RescaledImage, FIT_BITMAP, TRUE)
402         Записывает в bSuccessfullySaved значение FreeImage_Save(FifW, ConvertedBitmap, TCHAR_TO_FICHAR(Destination), 0)
404         Если (ConvertedBitmap != RescaledImage)
406           Вызывает FreeImage_Unload(ConvertedBitmap)
409       Иначе
411         Обновляет ChannelCount операцией += с (BitsPerPixel % ChannelCount) ? 1 : 0
412         Объявляет — FIBITMAP* In8BitPerChannel = ChannelCount > 3 ? FreeImage_ConvertTo32Bits(RescaledImage) : FreeImage_ConvertTo24Bits(RescaledImage);
413         Записывает в bSuccessfullySaved значение FreeImage_Save(FifW, In8BitPerChannel, TCHAR_TO_FICHAR(Destination), 0)
414         Вызывает FreeImage_Unload(In8BitPerChannel)
420 Если (Mode != EDSResizeTextureMode::NoResize && RescaledImage != Bitmap)
422   Вызывает FreeImage_Unload(RescaledImage)
426 Вызывает FreeImage_Unload(Bitmap)
428 Возвращает bSuccessfullySaved == TRUE ? EDSTextureUtilsError::NoError : EDSTextureUtilsError::FileNotSaved
```

<a id="sym-195340"></a>

## DatasmithTextureResizeInternal::PyramidProcess

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 431 · function

```
FIBITMAP * DatasmithTextureResizeInternal::PyramidProcess(FIBITMAP * Grey,int32 Level)
```

AST · строки 431–463

```
433 Объявляет — int32 Height = FreeImage_GetHeight(Grey);
434 Объявляет — int32 Width = FreeImage_GetWidth(Grey);
436 Если (Height <= 8 || Width <= 8 || Level >3)
438   Возвращает nullptr
441 Объявляет — FIBITMAP* GreyDown = FreeImage_Rescale(Grey, Width / 4, Height / 4, FREE_IMAGE_FILTER::FILTER_LANCZOS3);
442 Объявляет — FIBITMAP* Previous = PyramidProcess(GreyDown, Level + 1);
444 Если (Previous == nullptr)
446   Возвращает Grey
449 Объявляет — FIBITMAP* GreyUp = FreeImage_Rescale(Previous, Width, Height, FREE_IMAGE_FILTER::FILTER_BICUBIC);
451 Цикл — for (int32 y = 0; y < Height; y++)
453   Объявляет — float* Bits = (float*)FreeImage_GetScanLine(Grey, y);
454   Объявляет — float* bitsUp = (float*)FreeImage_GetScanLine(GreyUp, y);
456   Цикл — for (int32 x = 0; x < Width; x++)
458     Записывает в Bits[x] значение (Bits[x] * 0.5f + bitsUp[x] * 0.5f) + bitsUp[x] * 1.5f
462 Возвращает Grey
```

<a id="sym-195341"></a>

## DatasmithTextureResizeInternal::ConvertToNormalMap

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 465 · function

```
FIBITMAP * DatasmithTextureResizeInternal::ConvertToNormalMap(FIBITMAP * Bump,FREE_IMAGE_FORMAT FifW)
```

AST · строки 465–622

```
467 Объявляет — int32 Height = FreeImage_GetHeight(Bump);
468 Объявляет — int32 Width = FreeImage_GetWidth(Bump);
469 Объявляет — FIBITMAP* Grey = FreeImage_ConvertToFloat(Bump);
470 Объявляет — FIBITMAP* Normal = FreeImage_ConvertToRGBAF(Bump);
471 Вызывает FreeImage_Unload(Bump)
480 Объявляет — FIBITMAP* GreyPyramid = PyramidProcess(Grey);
482 Если (!GreyPyramid)
484   Возвращает nullptr
487 Объявляет — TArray<NinePoints> Values;
489 Вызывает Values.AddDefaulted(Height * Width)
492 Объявляет — float MinVal = 99999;
493 Объявляет — float MaxVal = -99999;
494 Цикл — for (int32 y = 0; y < Height; y++)
496   Объявляет — float* Bits = reinterpret_cast< float*>(FreeImage_GetScanLine(GreyPyramid, y));
497   Цикл — for (int32 x = 0; x < Width; x++)
499     Записывает в Values[y*Width + x].bb значение Bits[x]
500     Если (Values[y*Width + x].bb > MaxVal)
502       Записывает в MaxVal значение Values[y*Width + x].bb
505     Если (Values[y*Width + x].bb < MinVal)
507       Записывает в MinVal значение Values[y*Width + x].bb
512 Вызывает FreeImage_Unload(GreyPyramid)
514 Цикл — for (int32 y = 0; y < Height; y++)
516   Цикл — for (int32 x = 0; x < Width; x++) //equalize
518     Записывает в Values[y*Width + x].bb значение (Values[y*Width + x].bb - MinVal) / (MaxVal - MinVal)
522 Цикл — for (int32 y = 0; y < Height; y++)
524   Цикл — for (int32 x = 0; x < Width; x++)
526     Записывает в Values[y*Width + x].aa значение Values[Tile(y - 1, Height)*Width + Tile(x - 1, Width)].bb
527     Записывает в Values[y*Width + x].ba значение Values[Tile(y - 1, Height)*Width + x].bb
528     Записывает в Values[y*Width + x].ca значение Values[Tile(y - 1, Height)*Width + Tile(x + 1, Width)].bb
529     Записывает в Values[y*Width + x].ab значение Values[ y*Width + Tile(x - 1, Width)].bb
530     Записывает в Values[y*Width + x].cb значение Values[ y*Width + Tile(x + 1, Width)].bb
531     Записывает в Values[y*Width + x].ac значение Values[Tile(y + 1, Height)*Width + Tile(x - 1, Width)].bb
532     Записывает в Values[y*Width + x].bc значение Values[Tile(y + 1, Height)*Width + x].bb
533     Записывает в Values[y*Width + x].cc значение Values[Tile(y + 1, Height)*Width + Tile(x + 1, Width)].bb
537 Объявляет — float Scale = 1.0f;
538 Объявляет — float MaxValueN = 0.f;
540 Цикл — for (int32 y = 0; y < Height; y++)
542   Объявляет — FIRGBAF*Bits = (FIRGBAF*)FreeImage_GetScanLine(Normal, y);
543   Цикл — for (int32 x = 0; x < Width; x++)
545     Объявляет — int32 pos = y*Width + x;
547     Записывает в Bits[x].red значение (Scale* -(Values[pos].cc - Values[pos].ac + 2.0f*(Values[pos].cb - Values[pos].ab) + Values[pos].ca - Values[pos].aa))
548     Если (FMath::Abs(Bits[x].red) > MaxValueN)
550       Записывает в MaxValueN значение FMath::Abs(Bits[x].red)
553     Записывает в Bits[x].green значение -(Scale* -(Values[pos].aa - Values[pos].ac + 2.0f*(Values[pos].ba - Values[pos].bc) + Values[pos].ca - Values[pos].cc))
554     Если (FMath::Abs(Bits[x].green) > MaxValueN)
556       Записывает в MaxValueN значение FMath::Abs(Bits[x].green)
559     Записывает в Bits[x].blue значение 1.0f
560     Записывает в Bits[x].alpha значение Values[y*Width + x].bb
564 Записывает в MaxValueN значение 1.0f / MaxValueN
565 Цикл — for (int32 y = 0; y < Height; y++)
567   Объявляет — FIRGBAF* Bits = (FIRGBAF*)FreeImage_GetScanLine(Normal, y);
569   Цикл — for (int32 x = 0; x < Width; x++)
571     Записывает в Bits[x].red значение Bits[x].red * MaxValueN
572     Если (Bits[x].red > 0)
574       Записывает в Bits[x].red значение FMath::Sqrt(Bits[x].red)
577     Если (Bits[x].red < 0)
579       Записывает в Bits[x].red значение -FMath::Sqrt(FMath::Abs(Bits[x].red))
582     Записывает в Bits[x].green значение Bits[x].green * MaxValueN
583     Если (Bits[x].green > 0)
585       Записывает в Bits[x].green значение FMath::Sqrt(Bits[x].green)
588     Если (Bits[x].green < 0)
590       Записывает в Bits[x].green значение -FMath::Sqrt(FMath::Abs(Bits[x].green))
593     Записывает в Bits[x].blue значение 0.5f + 0.5f * FMath::Sqrt(1 - (Bits[x].red)*(Bits[x].red) + (Bits[x].green)*(Bits[x].green))
595     Записывает в Bits[x].green значение 0.5f + 0.5f * Bits[x].green
596     Записывает в Bits[x].red значение 0.5f + 0.5f * Bits[x].red
600 Если (FifW == FIF_EXR || FifW == FIF_HDR)
602   Возвращает Normal
605 Объявляет — FIBITMAP* Normal8 = FreeImage_Allocate(Width, Height, 4 * sizeof(DWORD), 0, 0, 0);
607 Цикл — for (int32 y = 0; y < Height; y++)
609   Объявляет — FIRGBAF* Bits = (FIRGBAF*)FreeImage_GetScanLine(Normal, y);
610   Цикл — for (int32 x = 0; x < Width; x++)
612     Объявляет — RGBQUAD Color;
613     Записывает в Color.rgbRed значение (BYTE)(255.f * (FMath::Max(0.0f, FMath::Min(1.0f, Bits[x].red))))
614     Записывает в Color.rgbGreen значение (BYTE)(255.f *(1.0 - (FMath::Max(0.0f, FMath::Min(1.0f, Bits[x].green)))))
615     Записывает в Color.rgbBlue значение (BYTE)(255.f * (FMath::Max(0.0f, FMath::Min(1.0f, Bits[x].blue))))
616     Вызывает FreeImage_SetPixelColor(Normal8, x, y, &Color)
619 Вызывает FreeImage_Unload(Normal)
621 Возвращает Normal8
```

<a id="sym-195342"></a>

## DatasmithTextureResizeInternal::GetBitmapPixelInfo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Private/Utility/DatasmithTextureResize.cpp, строка 624 · function

```
void DatasmithTextureResizeInternal::GetBitmapPixelInfo(FIBITMAP * Bitmap,int32 & BitsPerPixel,int32 & ChannelCount)
```

AST · строки 624–692

```
626 Записывает в BitsPerPixel значение FreeImage_GetBPP(Bitmap)
627 Записывает в ChannelCount значение -1
628 Выбор ветви — switch (FreeImage_GetImageType(Bitmap))
630   Ветка FIT_RGB16
631   Ветка FIT_RGBF
633     Записывает в ChannelCount значение 3
634     Выходит из ближайшего цикла или switch — break;
636   Ветка FIT_RGBAF
637   Ветка FIT_RGBA16
639     Записывает в ChannelCount значение 4
640     Выходит из ближайшего цикла или switch — break;
642   Ветка FIT_UINT16
643   Ветка FIT_INT16
645     Записывает в ChannelCount значение BitsPerPixel / 16
646     Выходит из ближайшего цикла или switch — break;
648   Ветка FIT_UINT32
649   Ветка FIT_INT32
650   Ветка FIT_FLOAT
652     Записывает в ChannelCount значение BitsPerPixel / 32
653     Выходит из ближайшего цикла или switch — break;
655   Ветка FIT_DOUBLE
657     Записывает в ChannelCount значение BitsPerPixel / 64
658     Выходит из ближайшего цикла или switch — break;
660   Ветка FIT_COMPLEX
662     Записывает в ChannelCount значение BitsPerPixel / 128
663     Выходит из ближайшего цикла или switch — break;
665   Ветка FIT_BITMAP
667     Если (BitsPerPixel == 16)
671       Объявляет — unsigned RedMask = FreeImage_GetRedMask(Bitmap);
672       Объявляет — unsigned GreenMask = FreeImage_GetGreenMask(Bitmap);
673       Объявляет — unsigned BlueMask = FreeImage_GetBlueMask(Bitmap);
674       Если ( (RedMask == FI16_565_RED_MASK && GreenMask == FI16_565_GREEN_MASK && BlueMask == FI16_565_BLUE_MASK) || (RedMask == FI16_555_RED_MASK && GreenMask == FI16_555_GREEN_MASK && BlueMask == FI16_555_BLUE_MASK))
677         Записывает в ChannelCount значение 3
680     Иначе
682       Записывает в ChannelCount значение BitsPerPixel == 32 ? 4 : (BitsPerPixel == 24 ? 3 : 1)
684     Выходит из ближайшего цикла или switch — break;
686   Ветка FIT_UNKNOWN
687   Ветка default
689     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-195343"></a>

## UActorFactoryDatasmithScene::SpawnRelatedActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ActorFactoryDatasmithScene.h, строка 17 · prototype

```
void UActorFactoryDatasmithScene::SpawnRelatedActors(class ADatasmithSceneActor * DatasmithSceneActor,bool bReimportDeletedActors)
```

[Разбор связанной реализации](symbols-0195.md#sym-194172)

<a id="sym-195344"></a>

## UActorFactoryDatasmithScene::CanCreateActorFrom

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ActorFactoryDatasmithScene.h, строка 20 · prototype

```
bool UActorFactoryDatasmithScene::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0195.md#sym-194174)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-195345"></a>

## UActorFactoryDatasmithScene::SpawnActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ActorFactoryDatasmithScene.h, строка 23 · prototype

```
AActor * UActorFactoryDatasmithScene::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0195.md#sym-194175)

<a id="sym-195346"></a>

## FDatasmithActorImporter::ImportActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 47 · prototype

```
AActor * FDatasmithActorImporter::ImportActor(UClass * ActorClass,const TSharedRef<IDatasmithActorElement> & ActorElement,FDatasmithImportContext & ImportContext,EDatasmithImportActorPolicy ImportActorPolicy,TFunction<void (AActor *)> PostSpawnFunc=TFunction<void (AActor *)> ())
```

[Разбор связанной реализации](symbols-0195.md#sym-194177)

Комментарий исходника

```
Imports an actor of class ActorClass based on ActorElement

@param ActorClass		The class of the actor to import
@param ActorElement		The Datasmith element containing the data for the actor
@param ImportContext		The context in which we're importing
@param ImportActorPolicy	How to handle existing and deleted actors
@param PostSpawnFunc		Function to invoke right after spawning a new actor, before any additional setup is performed

@return	Returns the imported actor. The root component is not registered to allow edits. The caller needs to register it when the setup is complete.
```

<a id="sym-195347"></a>

## FDatasmithActorImporter::ImportSceneComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 61 · prototype

```
USceneComponent * FDatasmithActorImporter::ImportSceneComponent(UClass * ComponentClass,const TSharedRef<IDatasmithActorElement> & ActorElement,FDatasmithImportContext & ImportContext,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194178)

Комментарий исходника

```
Imports a scene component of class ComponentClass based on ActorElement
Will add the component as an instance component of Outer if Outer is an Actor

@param ComponentClass	The class of the scene component to import. Needs to be a USceneComponent or a child of USceneComponent
@param ActorElement		The Datasmith element containing the data for the component
@param ImportContext		The context in which we're importing
@param Outer				The outer that will contain the component

@return	Returns the importer scene component. The component is not registered to allow edits. The caller needs to register it when the setup is complete.
```

<a id="sym-195348"></a>

## FDatasmithActorImporter::ImportBaseActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 66 · prototype

```
AActor * FDatasmithActorImporter::ImportBaseActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194179)

Комментарий исходника

```
Spawns an actor with a SceneComponent
```

<a id="sym-195349"></a>

## FDatasmithActorImporter::ImportBaseActorAsComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 67 · prototype

```
USceneComponent * FDatasmithActorImporter::ImportBaseActorAsComponent(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithActorElement> & ActorElement,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194180)

<a id="sym-195350"></a>

## FDatasmithActorImporter::ImportStaticMeshActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 72 · prototype

```
AStaticMeshActor * FDatasmithActorImporter::ImportStaticMeshActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithMeshActorElement> & MeshActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194181)

Комментарий исходника

```
Spawns a static mesh actor
```

<a id="sym-195351"></a>

## FDatasmithActorImporter::ImportStaticMeshComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 73 · prototype

```
UStaticMeshComponent * FDatasmithActorImporter::ImportStaticMeshComponent(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithMeshActorElement> & MeshActorElement,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194182)

<a id="sym-195352"></a>

## FDatasmithActorImporter::ImportClothActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 77 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AActor * FDatasmithActorImporter::ImportClothActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithClothActorElement> & ClothActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194183)

<a id="sym-195353"></a>

## FDatasmithActorImporter::ImportCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 83 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS AActor * FDatasmithActorImporter::ImportCameraActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithCameraActorElement> & CameraActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194185)

Комментарий исходника

```
Spawns a cine camera actor
```

<a id="sym-195354"></a>

## FDatasmithActorImporter::ImportLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 88 · prototype

```
AActor * FDatasmithActorImporter::ImportLightActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithLightActorElement> & LightActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194188)

Комментарий исходника

```
Spawns a light actor. The light class depends on the LightActorElement type.
```

<a id="sym-195355"></a>

## FDatasmithActorImporter::ImportEnvironment

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 93 · prototype

```
AActor * FDatasmithActorImporter::ImportEnvironment(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithEnvironmentElement> & EnvironmentElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194189)

Комментарий исходника

```
Spawns a cine camera actor
```

<a id="sym-195356"></a>

## FDatasmithActorImporter::ImportCustomActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 98 · prototype

```
AActor * FDatasmithActorImporter::ImportCustomActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithCustomActorElement> & CustomActorElement,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194186)

Комментарий исходника

```
Spawns an actor with a class defined by the CustomActorElement class name
```

<a id="sym-195357"></a>

## FDatasmithActorImporter::ImportDecalActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 103 · prototype

```
AActor * FDatasmithActorImporter::ImportDecalActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithDecalActorElement> & DecalActorElement,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194198)

Комментарий исходника

```
Spawns a Decal actor
```

<a id="sym-195358"></a>

## FDatasmithActorImporter::ImportLandscapeActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 108 · prototype

```
AActor * FDatasmithActorImporter::ImportLandscapeActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithLandscapeElement> & LandscapeActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194187)

Комментарий исходника

```
Spawns a landscape actor
```

<a id="sym-195359"></a>

## FDatasmithActorImporter::ImportHierarchicalInstancedStaticMeshAsActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 113 · prototype

```
AActor * FDatasmithActorImporter::ImportHierarchicalInstancedStaticMeshAsActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithHierarchicalInstancedStaticMeshActorElement> & HierarchicalInstancedStatictMeshActorElement,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194190)

Комментарий исходника

```
Spawns an actor with a hierarchical instanced static mesh component
```

<a id="sym-195360"></a>

## FDatasmithActorImporter::ImportHierarchicalInstancedStaticMeshComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 115 · prototype

```
UHierarchicalInstancedStaticMeshComponent * FDatasmithActorImporter::ImportHierarchicalInstancedStaticMeshComponent(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithHierarchicalInstancedStaticMeshActorElement> & HierarchicalInstancedStaticMeshActorElement,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194191)

<a id="sym-195361"></a>

## FDatasmithActorImporter::SetupActorProperties

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 125 · prototype

```
void FDatasmithActorImporter::SetupActorProperties(AActor * ImportedActor,const TSharedRef<IDatasmithActorElement> & ActorElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194193)

Комментарий исходника

```
Handle Actor common properties (Layers, Tags)

@param ImportedActor	    The actual actor being imported
@param ActorElement	    The Datasmith element containing the data for the component
@param ImportContext	    The context in which we're importing
```

<a id="sym-195362"></a>

## FDatasmithActorImporter::SetupSceneComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 126 · prototype

```
void FDatasmithActorImporter::SetupSceneComponent(USceneComponent * SceneComponent,const TSharedRef<IDatasmithActorElement> & ActorElement,USceneComponent * Parent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194194)

<a id="sym-195363"></a>

## FDatasmithActorImporter::SetupStaticMeshComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 131 · prototype

```
void FDatasmithActorImporter::SetupStaticMeshComponent(FDatasmithImportContext & ImportContext,UStaticMeshComponent * StaticMeshComponent,const TSharedRef<IDatasmithMeshActorElement> & MeshActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194184)

Комментарий исходника

```
Sets the properties of a static mesh component based on the MeshActorElement values
```

<a id="sym-195364"></a>

## FDatasmithActorImporter::SetupHierarchicalInstancedStaticMeshComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 136 · prototype

```
void FDatasmithActorImporter::SetupHierarchicalInstancedStaticMeshComponent(FDatasmithImportContext & ImportContext,UHierarchicalInstancedStaticMeshComponent * HierarchicalInstancedStaticMeshComponent,const TSharedRef<IDatasmithHierarchicalInstancedStaticMeshActorElement> & HierarchicalInstancedStatictMeshActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194192)

Комментарий исходника

```
Sets the properties of a hierarchical instanced static mesh component based on the HierarchicalInstancedStatictMeshActorElement values
```

<a id="sym-195365"></a>

## FDatasmithActorImporter::ParseCsvLayers

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 147 · prototype

```
TSet<FName> FDatasmithActorImporter::ParseCsvLayers(const TCHAR * CsvLayersNames)
```

[Разбор связанной реализации](symbols-0195.md#sym-194195)

Комментарий исходника

```
Parse Layer names to a Set of FNames

@param CsvLayerNames		Comma separated string containing the list of names of the layers the actor pertains to.
@return Returns the Set of valid Layer names
```

<a id="sym-195366"></a>

## FDatasmithActorImporter::OverrideStaticMeshActorMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 152 · prototype

```
void FDatasmithActorImporter::OverrideStaticMeshActorMaterials(const FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithMeshActorElement> & MeshActorElement,const UStaticMesh * StaticMesh,UDatasmithStaticMeshComponentTemplate * StaticMeshComponentTemplate)
```

[Разбор связанной реализации](symbols-0195.md#sym-194196)

Комментарий исходника

```
Sets the materials on a static mesh actor to override the ones from the static mesh
```

<a id="sym-195367"></a>

## FDatasmithActorImporter::OverrideStaticMeshActorMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithActorImporter.h, строка 153 · prototype

```
void FDatasmithActorImporter::OverrideStaticMeshActorMaterial(const FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithMaterialIDElement> & SubMaterial,UDatasmithStaticMeshComponentTemplate * StaticMeshComponentTemplate,int32 MeshSubMaterialIdx)
```

[Разбор связанной реализации](symbols-0195.md#sym-194197)

<a id="sym-195368"></a>

## FDatasmithImportFactoryCreateFileResult::FDatasmithImportFactoryCreateFileResult

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 25 · prototype

```
FDatasmithImportFactoryCreateFileResult::FDatasmithImportFactoryCreateFileResult()
```

[Разбор связанной реализации](symbols-0195.md#sym-194231)

<a id="sym-195369"></a>

## FDatasmithImportFactoryCreateFileResult::FillFromImportContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 27 · prototype

```
void FDatasmithImportFactoryCreateFileResult::FillFromImportContext(const FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194232)

<a id="sym-195370"></a>

## UDatasmithSceneElement::ConstructDatasmithSceneFromFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 57 · prototype

```
UDatasmithSceneElement * UDatasmithSceneElement::ConstructDatasmithSceneFromFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0195.md#sym-194209)

Комментарий исходника

```
Open an existing UDatasmith file from disk.
@param	FilePath UDatasmith file path to open. ie: c:/MyFolder/MyFiles.udatasmith
@return	The opened DatasmithScene, that can be modified and can be imported.
```

<a id="sym-195371"></a>

## UDatasmithSceneElement::ConstructDatasmithSceneFromSourceUri

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 65 · prototype

```
UDatasmithSceneElement * UDatasmithSceneElement::ConstructDatasmithSceneFromSourceUri(const FString & SourceUri)
```

[Разбор связанной реализации](symbols-0195.md#sym-194210)

Комментарий исходника

```
Open an existing Datasmith source from the SourceUri.
@param	SourceUri Uri of the datasmith scene to open. ie: file://c:/MyFolder/MyFiles.udatasmith
@return	The opened DatasmithScene, that can be modified and can be imported.
```

<a id="sym-195372"></a>

## UDatasmithSceneElement::ConstructDatasmithSceneFromCADFiles

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 73 · prototype

```
UDatasmithSceneElement * UDatasmithSceneElement::ConstructDatasmithSceneFromCADFiles(const TArray<FString> & FilePaths)
```

[Разбор связанной реализации](symbols-0195.md#sym-194212)

Комментарий исходника

```
Open set of CAD files as actors in a single datasmith scene
Importing set of files into single DatasmithScene asset(with ImportScene) is supported only for CAD files
@return	The opened DatasmithScene, that can be modified and can be imported.
```

<a id="sym-195373"></a>

## UDatasmithSceneElement::GetExistingDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 81 · prototype

```
UDatasmithSceneElement * UDatasmithSceneElement::GetExistingDatasmithScene(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0195.md#sym-194213)

Комментарий исходника

```
Open an existing DatasmithScene asset file from disk.
@param   AssetPath Path of the DFatasmithScene asset (eg. "/Game/MyAsset")
@return  The opened DatasmithScene, that can be modified and can be reimported.
```

<a id="sym-195374"></a>

## UDatasmithSceneElement::TranslateScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 88 · prototype

```
bool UDatasmithSceneElement::TranslateScene()
```

[Разбор связанной реализации](symbols-0195.md#sym-194214)

Комментарий исходника

```
Trigger the translation phase, which populates the DatasmithScene.
note that options should have been set before that and any modification to the scene made prior will be lost.
```

<a id="sym-195375"></a>

## UDatasmithSceneElement::ImportScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 96 · prototype

```
FDatasmithImportFactoryCreateFileResult UDatasmithSceneElement::ImportScene(const FString & DestinationFolder)
```

[Разбор связанной реализации](symbols-0195.md#sym-194215)

Комментарий исходника

```
Import a Datasmith Scene created with ConstructDatasmithSceneFromFile.
@param	DestinationFolder	Destination of where you want the asset to be imported. ie: /Game/MyFolder1
@return	A structure that contains the created actor or the blueprint actor depending of the options specified at the import.
```

<a id="sym-195376"></a>

## UDatasmithSceneElement::ImportScenes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 104 · prototype

```
TArray<FDatasmithImportFactoryCreateFileResult> UDatasmithSceneElement::ImportScenes(const FString & DestinationFolder)
```

[Разбор связанной реализации](symbols-0195.md#sym-194211)

Комментарий исходника

```
Import a Datasmith Scene created with ConstructDatasmithSceneFromFiles into an array of scenes.
@param	DestinationFolder	Destination of where you want the asset to be imported. ie: /Game/MyFolder1
@return	An array of import results corresponding to array of input files
```

<a id="sym-195377"></a>

## UDatasmithSceneElement::ReimportScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 111 · prototype

```
FDatasmithImportFactoryCreateFileResult UDatasmithSceneElement::ReimportScene()
```

[Разбор связанной реализации](symbols-0195.md#sym-194216)

Комментарий исходника

```
Reimport a scene opened with GetExistingDatasmithScene
@return	A structure that contains the created actor or the blueprint actor depending of the options specified at the import.
```

<a id="sym-195378"></a>

## UDatasmithSceneElement::GetOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 119 · prototype

```
UObject * UDatasmithSceneElement::GetOptions(UClass * OptionType=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194217)

Комментарий исходника

```
Fetch the typed options for this scene
@param OptionType	Type of the option structure to get
@return The option structure found
```

<a id="sym-195379"></a>

## UDatasmithSceneElement::GetAllOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 126 · prototype

```
TMap<UClass *,UObject * > UDatasmithSceneElement::GetAllOptions()
```

[Разбор связанной реализации](symbols-0195.md#sym-194218)

Комментарий исходника

```
List all the options structures applicable on this scene
@return A map of options type to option object
```

<a id="sym-195380"></a>

## UDatasmithSceneElement::GetImportOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 130 · prototype

```
UDatasmithImportOptions * UDatasmithSceneElement::GetImportOptions()
```

[Разбор связанной реализации](symbols-0195.md#sym-194220)

<a id="sym-195381"></a>

## UDatasmithSceneElement::DestroyScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 137 · prototype

```
void UDatasmithSceneElement::DestroyScene()
```

[Разбор связанной реализации](symbols-0195.md#sym-194221)

Комментарий исходника

```
Destroy reference to the udatasmith file. The Scene will no longer be available.
DestroyScene is called automatically after ImportScene.
```

<a id="sym-195382"></a>

## UDatasmithStaticMeshBlueprintLibrary::ComputeLightmapResolution

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 163 · prototype

```
void UDatasmithStaticMeshBlueprintLibrary::ComputeLightmapResolution(const TArray<UObject * > & Objects,bool bApplyChanges,float IdealRatio=0.2f)
```

[Разбор связанной реализации](symbols-0195.md#sym-194223)

Комментарий исходника

```
Sets the proper lightmap resolution to get the desired lightmap density ratio

@param	Objects					List of static meshes and static mesh actors to update.
@param	bApplyChanges			Indicates if changes must be apply or not.
@param	IdealRatio				The desired lightmap density ratio
```

<a id="sym-195383"></a>

## UDatasmithStaticMeshBlueprintLibrary::SetupStaticLighting

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 174 · prototype

```
void UDatasmithStaticMeshBlueprintLibrary::SetupStaticLighting(const TArray<UObject * > & Objects,bool bApplyChanges,bool bGenerateLightmapUVs,float LightmapResolutionIdealRatio=0.2f)
```

[Разбор связанной реализации](symbols-0195.md#sym-194222)

Комментарий исходника

```
Setup the Lightmap UVs settings to enable or disable the lightmap generation on the static meshes found in the Assets list

@param	Assets							List of objects to set the generate lightmap uvs flag on. Only Static Meshes and Static Mesh Components will be affected.
@param	bApplyChanges					Indicates if changes must be apply or not.
@param	bGenerateLightmapUVs			The value to set for the generate lightmap uvs flag.
@param	LightmapResolutionIdealRatio	The desired lightmap density ratio
```

<a id="sym-195384"></a>

## UDatasmithStaticMeshBlueprintLibrary::ComputeLightmapResolution

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 177 · prototype

```
void UDatasmithStaticMeshBlueprintLibrary::ComputeLightmapResolution(const TMap<UStaticMesh *,TSet<UStaticMeshComponent * >> & StaticMeshMap,bool bApplyChanges,float IdealRatio=0.2f)
```

[Разбор связанной реализации](symbols-0195.md#sym-194224)

<a id="sym-195385"></a>

## UDatasmithStaticMeshBlueprintLibrary::ComputeLightmapResolution

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithBlueprintLibrary.h, строка 179 · prototype

```
int32 UDatasmithStaticMeshBlueprintLibrary::ComputeLightmapResolution(UStaticMesh * StaticMesh,float IdealRatio,const FVector & StaticMeshScale)
```

[Разбор связанной реализации](symbols-0195.md#sym-194229)

<a id="sym-195386"></a>

## FDatasmithCameraImporter::ImportCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithCameraImporter.h, строка 16 · prototype

```
AActor * FDatasmithCameraImporter::ImportCameraActor(const TSharedRef<IDatasmithCameraActorElement> & CameraElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194233)

<a id="sym-195387"></a>

## FDatasmithCameraImporter::PostImportCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithCameraImporter.h, строка 17 · prototype

```
void FDatasmithCameraImporter::PostImportCameraActor(const TSharedRef<IDatasmithCameraActorElement> & CameraElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194235)

<a id="sym-195388"></a>

## FDatasmithCameraImporter::ImportCineCameraComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithCameraImporter.h, строка 19 · prototype

```
UCineCameraComponent * FDatasmithCameraImporter::ImportCineCameraComponent(const TSharedRef<IDatasmithCameraActorElement> & CameraElement,FDatasmithImportContext & ImportContext,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194234)

<a id="sym-195389"></a>

## FDatasmithCameraImporter::SetupCineCameraComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithCameraImporter.h, строка 22 · prototype

```
void FDatasmithCameraImporter::SetupCineCameraComponent(UCineCameraComponent * CineCameraComponent,const TSharedRef<IDatasmithCameraActorElement> & CameraElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194236)

<a id="sym-195390"></a>

## FDatasmithActorUniqueLabelProvider::FDatasmithActorUniqueLabelProvider

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 61 · prototype

```
FDatasmithActorUniqueLabelProvider::FDatasmithActorUniqueLabelProvider(UWorld * World=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194490)

<a id="sym-195391"></a>

## FDatasmithActorUniqueLabelProvider::PopulateLabelFrom

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 62 · prototype

```
void FDatasmithActorUniqueLabelProvider::PopulateLabelFrom(UWorld * World)
```

[Разбор связанной реализации](symbols-0195.md#sym-194491)

<a id="sym-195392"></a>

## FScopedLogger::FScopedLogger

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 72 · prototype

```
FScopedLogger::FScopedLogger(FName LogTitle,const FText & LogLabel)
```

[Разбор связанной реализации](symbols-0196.md#sym-195314)

<a id="sym-195393"></a>

## FScopedLogger::~FScopedLogger

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 73 · prototype

```
FScopedLogger::~FScopedLogger()
```

[Разбор связанной реализации](symbols-0196.md#sym-195315)

<a id="sym-195394"></a>

## FScopedLogger::FScopedLogger

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 75 · prototype

```
FScopedLogger::FScopedLogger(const FScopedLogger &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-195395"></a>

## FScopedLogger::operator =

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 76 · prototype

```
FScopedLogger & FScopedLogger::operator =(const FScopedLogger &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-195396"></a>

## FScopedLogger::FScopedLogger

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 77 · prototype

```
FScopedLogger::FScopedLogger(FScopedLogger &&)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-195397"></a>

## FScopedLogger::operator =

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 78 · prototype

```
FScopedLogger & FScopedLogger::operator =(FScopedLogger &&)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-195398"></a>

## FScopedLogger::Push

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 81 · prototype

```
TSharedRef<FTokenizedMessage> FScopedLogger::Push(EMessageSeverity::Type Severity,const FText & Message)
```

[Разбор связанной реализации](symbols-0196.md#sym-195316)

Комментарий исходника

```
Append a message
```

<a id="sym-195399"></a>

## FScopedLogger::Dump

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 84 · prototype

```
void FScopedLogger::Dump(bool bClearPrevious=false)
```

[Разбор связанной реализации](symbols-0196.md#sym-195317)

Комментарий исходника

```
Display pending messages, show the log window
```

<a id="sym-195400"></a>

## FScopedLogger::ClearLog

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 87 · prototype

```
void FScopedLogger::ClearLog()
```

[Разбор связанной реализации](symbols-0196.md#sym-195318)

Комментарий исходника

```
Clear log window
```

<a id="sym-195401"></a>

## FScopedLogger::ClearPending

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 90 · prototype

```
void FScopedLogger::ClearPending()
```

[Разбор связанной реализации](symbols-0196.md#sym-195319)

<a id="sym-195402"></a>

## FDatasmithActorImportContext::FDatasmithActorImportContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 102 · prototype

```
FDatasmithActorImportContext::FDatasmithActorImportContext(UWorld * World=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194492)

<a id="sym-195403"></a>

## FDatasmithActorImportContext::Init

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 104 · prototype

```
bool FDatasmithActorImportContext::Init()
```

[Разбор связанной реализации](symbols-0195.md#sym-194493)

<a id="sym-195404"></a>

## FDatasmithAssetsImportContext::FDatasmithAssetsImportContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 126 · prototype

```
FDatasmithAssetsImportContext::FDatasmithAssetsImportContext(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194494)

<a id="sym-195405"></a>

## FDatasmithAssetsImportContext::Init

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 131 · prototype

```
bool FDatasmithAssetsImportContext::Init()
```

[Разбор связанной реализации](symbols-0195.md#sym-194495)

Комментарий исходника

```
Inits the context by setting the paths and creating the packages to be ready to import assets.
```

<a id="sym-195406"></a>

## FDatasmithAssetsImportContext::ReInit

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 136 · prototype

```
void FDatasmithAssetsImportContext::ReInit(const FString & NewRootFolder)
```

[Разбор связанной реализации](symbols-0195.md#sym-194496)

Комментарий исходника

```
Updates all package paths based on a new root folder path e.g. "/Game/NewScene"
```

<a id="sym-195407"></a>

## FDatasmithAssetsImportContext::GetParentContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 140 · function

```
const FDatasmithImportContext & FDatasmithAssetsImportContext::GetParentContext() const
```

Границы Ctags · строки 140–140

```
140 Возвращает *ParentContext
```

<a id="sym-195408"></a>

## FDatasmithAssetsImportContext::GetParentContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 141 · function

```
FDatasmithImportContext & FDatasmithAssetsImportContext::GetParentContext()
```

Границы Ctags · строки 141–141

```
141 Возвращает *ParentContext
```

<a id="sym-195409"></a>

## FDatasmithImportContext::FDatasmithImportContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 214 · prototype

```
FDatasmithImportContext::FDatasmithImportContext(const FString & InFileName,bool bLoadConfig,const FName & LoggerName,const FText & LoggerLabel,TSharedPtr<IDatasmithTranslator> InSceneTranslator=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194467)

<a id="sym-195410"></a>

## FDatasmithImportContext::FDatasmithImportContext

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 216 · prototype

```
FDatasmithImportContext::FDatasmithImportContext(const TSharedPtr<UE::DatasmithImporter::FExternalSource> & InExternalSource,bool bLoadConfig,const FName & LoggerName,const FText & LoggerLabel)
```

[Разбор связанной реализации](symbols-0195.md#sym-194468)

<a id="sym-195411"></a>

## FDatasmithImportContext::Init

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 313 · prototype

```
bool FDatasmithImportContext::Init(TSharedRef<IDatasmithScene> InScene,const FString & InImportPath,EObjectFlags InFlags,FFeedbackContext * InWarn,const TSharedPtr<FJsonObject> & ImportSettingsJson,bool bSilent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194474)

Комментарий исходника

```
Initialize members required before loading anything

@param Scene		The IDatasmithScene that we will be importing
@param InParent	The package in which we are
@param bSilent	Doesn't display the options dialog and skips other user input requests
```

<a id="sym-195412"></a>

## FDatasmithImportContext::Init

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 324 · prototype

```
bool FDatasmithImportContext::Init(const FString & InImportPath,EObjectFlags InFlags,FFeedbackContext * InWarn,const TSharedPtr<FJsonObject> & ImportSettingsJson,bool bSilent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194475)

Комментарий исходника

```
Initialize members required before loading anything, must call InitScene() independendly when using this function.

@param InImportPath			The path where the scene will be imported
@param InFlags				Flags applied to all generated objects during the following import
@param InWarn				Feedback context for the following import
@param ImportSettingsJson	When bSilent, options as json
@param bSilent				Doesn't display the options dialog and skips other user input requests
```

<a id="sym-195413"></a>

## FDatasmithImportContext::InitOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 337 · prototype

```
bool FDatasmithImportContext::InitOptions(TSharedRef<IDatasmithScene> InScene,const TSharedPtr<FJsonObject> & ImportSettingsJson,bool bSilent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194476)

Комментарий исходника

```
First part of the Init process, replaces Init, requires a call to SetupDestination and InitScene after that.
Displays the options to the end-user (blocking call), and updates translator accordingly.
When silent, Json options are parsed instead.

@param InScene              Scene that the context will use for the translation and import
@param ImportSettingsJson   When bSilent, options as json
@param bSilent              Flag that prevents options to be displayed and edited
@return false if the user canceled -> import should not occurs in that case.
```

<a id="sym-195414"></a>

## FDatasmithImportContext::InitOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 349 · prototype

```
bool FDatasmithImportContext::InitOptions(const TSharedPtr<FJsonObject> & ImportSettingsJson,const TOptional<FString> & InImportPath,bool bSilent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194477)

Комментарий исходника

```
First part of the Init process, requires a call to SetupDestination and InitScene after that.
Displays the options to the end-user (blocking call), and updates translator accordingly.
When silent, Json options are parsed instead.

@param ImportSettingsJson   When bSilent, options as json
@param InImportPath         Optional import path displayed when bSilent is false.
@param bSilent              Flag that prevents options to be displayed and edited
@return false if the user canceled -> import should not occurs in that case.
```

<a id="sym-195415"></a>

## FDatasmithImportContext::SetupDestination

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 361 · prototype

```
bool FDatasmithImportContext::SetupDestination(const FString & InImportPath,EObjectFlags InFlags,FFeedbackContext * InWarn,bool bSilent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194478)

Комментарий исходника

```
Second part of the Init process, replaces Init, requires a call to InitOptions before that.
Setup destination packages

@param InImportPath   Destination package's name
@param InFlags        Flags applied to all generated objects during the following import
@param InWarn         Feedback context for the following import
@param bSilent        When false, prompt the user to save dirty packages
@return false if the user canceled -> import should not occurs in that case.
```

<a id="sym-195416"></a>

## FDatasmithImportContext::InitScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 368 · prototype

```
void FDatasmithImportContext::InitScene(const TSharedRef<IDatasmithScene> & InScene)
```

[Разбор связанной реализации](symbols-0195.md#sym-194479)

Комментарий исходника

```
Set the scene and initialize related members. Should be called before starting the import process.

@param InScene	Scene that will be used for the import, it should already be translated/loaded.
```

<a id="sym-195417"></a>

## FDatasmithImportContext::UpdateImportOption

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 373 · prototype

```
void FDatasmithImportContext::UpdateImportOption(UDatasmithOptionsBase * Option)
```

[Разбор связанной реализации](symbols-0195.md#sym-194469)

Комментарий исходника

```
Replace or add options based on it's UClass.
```

<a id="sym-195418"></a>

## FDatasmithImportContext::LogError

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 376 · prototype

```
TSharedRef<FTokenizedMessage> FDatasmithImportContext::LogError(const FText & InErrorMessage)
```

[Разбор связанной реализации](symbols-0195.md#sym-194471)

Комментарий исходника

```
Push messages for display to the end-user
```

<a id="sym-195419"></a>

## FDatasmithImportContext::LogWarning

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 377 · prototype

```
TSharedRef<FTokenizedMessage> FDatasmithImportContext::LogWarning(const FText & InWarningMessage,bool bPerformance=false)
```

[Разбор связанной реализации](symbols-0195.md#sym-194472)

<a id="sym-195420"></a>

## FDatasmithImportContext::LogInfo

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 378 · prototype

```
TSharedRef<FTokenizedMessage> FDatasmithImportContext::LogInfo(const FText & InInfoMessage)
```

[Разбор связанной реализации](symbols-0195.md#sym-194473)

<a id="sym-195421"></a>

## FDatasmithImportContext::ShouldImportActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 380 · prototype

```
bool FDatasmithImportContext::ShouldImportActors() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194486)

<a id="sym-195422"></a>

## FDatasmithImportContext::AddImportedActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 383 · prototype

```
void FDatasmithImportContext::AddImportedActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0195.md#sym-194483)

Комментарий исходника

```
Add newly created Actor to context's map
```

<a id="sym-195423"></a>

## FDatasmithImportContext::GetImportedActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 385 · prototype

```
TArray<AActor * > FDatasmithImportContext::GetImportedActors() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194484)

<a id="sym-195424"></a>

## FDatasmithImportContext::AddSceneComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 388 · prototype

```
void FDatasmithImportContext::AddSceneComponent(const FString & InName,USceneComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-0195.md#sym-194485)

Комментарий исходника

```
Add newly created SceneComponent to context's map
```

<a id="sym-195425"></a>

## FDatasmithImportContext::DisplayMessages

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 391 · prototype

```
void FDatasmithImportContext::DisplayMessages()
```

[Разбор связанной реализации](symbols-0195.md#sym-194480)

Комментарий исходника

```
Displays all the messages that were added through AddMessage in the MessageLogModule
```

<a id="sym-195426"></a>

## FDatasmithImportContext::SetupBaseOptionsVisibility

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 394 · prototype

```
void FDatasmithImportContext::SetupBaseOptionsVisibility()
```

[Разбор связанной реализации](symbols-0195.md#sym-194481)

<a id="sym-195427"></a>

## FDatasmithImportContext::ResetBaseOptionsVisibility

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 395 · prototype

```
void FDatasmithImportContext::ResetBaseOptionsVisibility()
```

[Разбор связанной реализации](symbols-0195.md#sym-194482)

<a id="sym-195428"></a>

## FDatasmithImportContext::FInternalReferenceCollector::FInternalReferenceCollector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 414 · prototype

```
FDatasmithImportContext::FInternalReferenceCollector::FInternalReferenceCollector(FDatasmithImportContext * InImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194487)

<a id="sym-195429"></a>

## FDatasmithImportContext::FInternalReferenceCollector::AddReferencedObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 417 · prototype

```
void FDatasmithImportContext::FInternalReferenceCollector::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0195.md#sym-194489)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-195430"></a>

## FDatasmithImportContext::FInternalReferenceCollector::GetReferencerName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportContext.h, строка 418 · function

```
FString FDatasmithImportContext::FInternalReferenceCollector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDatasmithImportContext::FInternalReferenceCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает TEXT("FDatasmithImportContext::FInternalReferenceCollector")
```

<a id="sym-195431"></a>

## DatasmithImportFactoryImpl::ImportDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 29 · prototype

```
bool DatasmithImportFactoryImpl::ImportDatasmithScene(FDatasmithImportContext & InContext,bool & bOutOperationCancelled)
```

[Разбор связанной реализации](symbols-0195.md#sym-194500)

Комментарий исходника

```
Imports the content described in the DatasmithScene object held by the incoming FDatasmithImportContext
This is a helper to allow other import plugin to use the same mechanism to import content into UE

@return true on successful import
```

<a id="sym-195432"></a>

## UDatasmithImportFactory::UDatasmithImportFactory

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 40 · prototype

```
UDatasmithImportFactory::UDatasmithImportFactory()
```

[Разбор связанной реализации](symbols-0195.md#sym-194503)

<a id="sym-195433"></a>

## UDatasmithImportFactory::FactoryCanImport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 43 · prototype

```
bool UDatasmithImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0195.md#sym-194504)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-195434"></a>

## UDatasmithImportFactory::GetDisplayName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 44 · prototype

```
FText UDatasmithImportFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194505)

<a id="sym-195435"></a>

## UDatasmithImportFactory::DoesSupportClass

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 46 · prototype

```
bool UDatasmithImportFactory::DoesSupportClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0195.md#sym-194506)

Комментарий исходника

```
Used on import path edition to select factories that can produce InClass type of asset.
```

<a id="sym-195436"></a>

## UDatasmithImportFactory::ResolveSupportedClass

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 47 · prototype

```
UClass * UDatasmithImportFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-0195.md#sym-194507)

<a id="sym-195437"></a>

## UDatasmithImportFactory::CleanUp

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 48 · prototype

```
void UDatasmithImportFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0195.md#sym-194508)

<a id="sym-195438"></a>

## UDatasmithImportFactory::FactoryCreateFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 49 · prototype

```
UObject * UDatasmithImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * InParms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0195.md#sym-194512)

<a id="sym-195439"></a>

## UDatasmithImportFactory::CreateFromExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 50 · prototype

```
UObject * UDatasmithImportFactory::CreateFromExternalSource(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const TSharedRef<UE::DatasmithImporter::FExternalSource> & InExternalSource,const TCHAR * InParms,FFeedbackContext * InWarn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0195.md#sym-194513)

<a id="sym-195440"></a>

## UDatasmithImportFactory::GetImportSettingsParser

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 51 · function

```
IImportSettingsParser * UDatasmithImportFactory::GetImportSettingsParser()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 51–51

```
51 Возвращает this
```

<a id="sym-195441"></a>

## UDatasmithImportFactory::ParseFromJson

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 55 · prototype

```
void UDatasmithImportFactory::ParseFromJson(TSharedRef<FJsonObject> InImportSettingsJson)
```

[Разбор связанной реализации](symbols-0195.md#sym-194516)

Комментарий исходника

```
~ Begin IImportSettings Interface
```

<a id="sym-195442"></a>

## UDatasmithImportFactory::CanReimport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 59 · prototype

```
bool UDatasmithImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0195.md#sym-194517)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-195443"></a>

## UDatasmithImportFactory::SetReimportPaths

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 60 · prototype

```
void UDatasmithImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0195.md#sym-194518)

<a id="sym-195444"></a>

## UDatasmithImportFactory::Reimport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 61 · prototype

```
EReimportResult::Type UDatasmithImportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0195.md#sym-194523)

<a id="sym-195445"></a>

## UDatasmithImportFactory::GetPriority

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 62 · prototype

```
int32 UDatasmithImportFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194524)

<a id="sym-195446"></a>

## UDatasmithImportFactory::GetFactoryObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 63 · function

```
TObjectPtr<UObject> * UDatasmithImportFactory::GetFactoryObject() const
```

Применяет унарный оператор & к GCMark и возвращает результат.

AST · строки 63–66

```
65 Возвращает &GCMark
```

<a id="sym-195447"></a>

## UDatasmithImportFactory::Import

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 71 · prototype

```
bool UDatasmithImportFactory::Import(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194515)

Комментарий исходника

```
Imports the Datasmith Scene *
```

<a id="sym-195448"></a>

## UDatasmithImportFactory::GetLoggerName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 74 · function

```
FName UDatasmithImportFactory::GetLoggerName() const
```

Возвращает результат TEXT с аргументами "DatasmithImport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает TEXT("DatasmithImport")
```

<a id="sym-195449"></a>

## UDatasmithImportFactory::IsExtensionSupported

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 77 · prototype

```
bool UDatasmithImportFactory::IsExtensionSupported(const FString & Filename)
```

[Разбор связанной реализации](symbols-0195.md#sym-194509)

Комментарий исходника

```
@return true when the file extension is on the supported extension list.
```

<a id="sym-195450"></a>

## UDatasmithImportFactory::ValidateFilesForReimport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 80 · prototype

```
void UDatasmithImportFactory::ValidateFilesForReimport(TArray<FString> & Filenames)
```

[Разбор связанной реализации](symbols-0195.md#sym-194511)

Комментарий исходника

```
filter filenames to keep files currently accessible
```

<a id="sym-195451"></a>

## UDatasmithImportFactory::ReimportMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 82 · prototype

```
EReimportResult::Type UDatasmithImportFactory::ReimportMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0195.md#sym-194522)

<a id="sym-195452"></a>

## UDatasmithImportFactory::ReimportScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 83 · prototype

```
EReimportResult::Type UDatasmithImportFactory::ReimportScene(UDatasmithScene * SceneAsset)
```

[Разбор связанной реализации](symbols-0195.md#sym-194521)

<a id="sym-195453"></a>

## UDatasmithImportFactory::ReimportStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 84 · prototype

```
EReimportResult::Type UDatasmithImportFactory::ReimportStaticMesh(UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-0195.md#sym-194520)

<a id="sym-195454"></a>

## UDatasmithImportFactory::OnObjectReimported

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImportFactory.h, строка 87 · prototype

```
void UDatasmithImportFactory::OnObjectReimported(UObject * Object,UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0195.md#sym-194519)

Комментарий исходника

```
Callback used to complete re-import of static mesh if it was edited
```

<a id="sym-195455"></a>

## FDatasmithImporter::ImportStaticMeshes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 39 · prototype

```
void FDatasmithImporter::ImportStaticMeshes(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194532)

Комментарий исходника

```
Imports the meshes associated with the mesh elements
```

<a id="sym-195456"></a>

## FDatasmithImporter::ImportClothes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 42 · prototype

```
void FDatasmithImporter::ImportClothes(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194534)

<a id="sym-195457"></a>

## FDatasmithImporter::ImportStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 47 · prototype

```
UStaticMesh * FDatasmithImporter::ImportStaticMesh(FDatasmithImportContext & ImportContext,TSharedRef<IDatasmithMeshElement> MeshElement,UStaticMesh * ExistingStaticMesh,FDatasmithMeshElementPayload * MeshPayload=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194535)

Комментарий исходника

```
@return The imported Static Mesh
```

<a id="sym-195458"></a>

## FDatasmithImporter::FinalizeStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 60 · prototype

```
UStaticMesh * FDatasmithImporter::FinalizeStaticMesh(UStaticMesh * SourceStaticMesh,const TCHAR * StaticMeshesFolderPath,UStaticMesh * ExistingStaticMesh,TMap<UObject *,UObject * > * ReferencesToRemap=nullptr,bool bBuild=true)
```

[Разбор связанной реализации](symbols-0195.md#sym-194536)

Комментарий исходника

```
Copy a static mesh from its transient package into its final public package and builds it.

@param SourceStaticMesh			The static mesh to finalize.
@param StaticMeshesFolderPath	The path where to put the final static mesh, if we don't have an ExistingStaticMesh
@param ExistingStaticMesh		An optional existing static mesh on which we will finalize over.
@param ReferencesToRemap			A map of migrated objects. If SourceStaticMesh refers to any key objects, those references will be replaced by the corresponding map value.
@param bBuild					Specify if the static mesh building should be performed.

@return The resulting static mesh
```

<a id="sym-195459"></a>

## FDatasmithImporter::FinalizeCloth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 63 · prototype

```
UObject * FDatasmithImporter::FinalizeCloth(UObject * SourceCloth,const TCHAR * FolderPath,UObject * ExistingCloth,TMap<UObject *,UObject * > * ReferencesToRemap=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194537)

<a id="sym-195460"></a>

## FDatasmithImporter::CreateStaticMeshAssetImportData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 68 · prototype

```
void FDatasmithImporter::CreateStaticMeshAssetImportData(FDatasmithImportContext & InContext,TSharedRef<IDatasmithMeshElement> MeshElement,UStaticMesh * ImportedStaticMesh,TArray<UDatasmithAdditionalData * > & AdditionalData)
```

[Разбор связанной реализации](symbols-0195.md#sym-194538)

Комментарий исходника

```
Creates the AssetImportData associated with a UStaticMesh. Used when reimporting.
```

<a id="sym-195461"></a>

## FDatasmithImporter::ImportTextures

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 73 · prototype

```
void FDatasmithImporter::ImportTextures(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194539)

Комментарий исходника

```
Imports the textures
```

<a id="sym-195462"></a>

## FDatasmithImporter::ImportTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 78 · prototype

```
UTexture * FDatasmithImporter::ImportTexture(FDatasmithImportContext & ImportContext,class FDatasmithTextureImporter & DatasmithTextureImporter,TSharedRef<IDatasmithTextureElement> TextureElement,UTexture * ExistingTexture,const TArray<uint8> & TextureData,const FString & Extension)
```

[Разбор связанной реализации](symbols-0195.md#sym-194542)

Комментарий исходника

```
@return The imported texture
```

<a id="sym-195463"></a>

## FDatasmithImporter::FinalizeTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 90 · prototype

```
UTexture * FDatasmithImporter::FinalizeTexture(UTexture * SourceTexture,const TCHAR * TexturesFolderPath,UTexture * ExistingTexture,TMap<UObject *,UObject * > * ReferencesToRemap=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194543)

Комментарий исходника

```
Copy a texture from its transient package into its final public package and builds it.

@param SourceTexture			The texture to finalize.
@param TexturesFolderPath	The path where to put the final texture, if we don't have an ExistingTexture
@param ExistingTexture		An optional existing texture on which we will finalize over.
@param ReferencesToRemap		A map of migrated objects. If SourceTexture refers to any key objects, those references will be replaced by the corresponding map value.

@return The resulting texture
```

<a id="sym-195464"></a>

## FDatasmithImporter::ImportMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 95 · prototype

```
void FDatasmithImporter::ImportMaterials(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194544)

Комментарий исходника

```
Imports the materials
```

<a id="sym-195465"></a>

## FDatasmithImporter::ImportMaterialFunction

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 100 · prototype

```
UMaterialFunction * FDatasmithImporter::ImportMaterialFunction(FDatasmithImportContext & ImportContext,TSharedRef<IDatasmithBaseMaterialElement> MaterialElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194545)

Комментарий исходника

```
@return The imported MaterialFunction
```

<a id="sym-195466"></a>

## FDatasmithImporter::FinalizeMaterialFunction

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 112 · prototype

```
UMaterialFunction * FDatasmithImporter::FinalizeMaterialFunction(UObject * SourceMaterialFunction,const TCHAR * MaterialFunctionsFolderPath,UMaterialFunction * ExistingMaterialFunction,TMap<UObject *,UObject * > * ReferencesToRemap)
```

[Разбор связанной реализации](symbols-0195.md#sym-194546)

Комментарий исходника

```
Copy a material function from its transient package into its final public package.

@param SourceMaterialFunction		The material function to finalize.
@param MaterialFunctionFolderPath	The path where to put the final material function, if we don't have an ExistingMaterialFunction.
@param ExistingMaterialFunction		An optional existing material function on which we will finalize over.
@param ReferencesToRemap				A map of migrated objects. If SourceMaterialFunction refers to any key objects those references will be replaced by the corresponding map value.

@return The resulting material function.
```

<a id="sym-195467"></a>

## FDatasmithImporter::ImportMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 117 · prototype

```
UMaterialInterface * FDatasmithImporter::ImportMaterial(FDatasmithImportContext & ImportContext,TSharedRef<IDatasmithBaseMaterialElement> MaterialElement,UMaterialInterface * ExistingMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194547)

Комментарий исходника

```
@return The imported material
```

<a id="sym-195468"></a>

## FDatasmithImporter::FinalizeMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 133 · prototype

```
UObject * FDatasmithImporter::FinalizeMaterial(UObject * SourceMaterial,const TCHAR * MaterialFolderPath,const TCHAR * TransientFolderPath,const TCHAR * RootFolderPath,UMaterialInterface * ExistingMaterial,TMap<UObject *,UObject * > * ReferencesToRemap=nullptr,FMaterialUpdateContext * MaterialUpdateContext=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194548)

Комментарий исходника

```
Copy a material from its transient package into its final public package and builds it.
Also finalizes the parent material for instances when it's under the same path as the SourceMaterial.

@param SourceMaterial		The material to finalize.
@param MaterialFolderPath	The path where to put the final material, if we don't have an ExistingMaterial
@param MaterialFolderPath	The transient path of the imported scene, used to finalize parent materials.
@param MaterialFolderPath	The root folder where we want to import the scene, used to finalize parent materials.
@param ExistingMaterial		An optional existing material on which we will finalize over.
@param ReferencesToRemap		A map of migrated objects. If SourceMaterial refers to any key objects, those references will be replaced by the corresponding map value.
@param MaterialUpdateContext		An optional material update context to batch updates and improve performance.

@return The resulting material
```

<a id="sym-195469"></a>

## FDatasmithImporter::ImportActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 138 · prototype

```
void FDatasmithImporter::ImportActors(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194549)

Комментарий исходника

```
Imports the actors
```

<a id="sym-195470"></a>

## FDatasmithImporter::ImportActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 143 · prototype

```
AActor * FDatasmithImporter::ImportActor(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithActorElement> & ActorElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194550)

Комментарий исходника

```
Imports the given actor element with its hierarchy
```

<a id="sym-195471"></a>

## FDatasmithImporter::ImportActorAsComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 152 · prototype

```
void FDatasmithImporter::ImportActorAsComponent(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithActorElement> & ActorElement,AActor * InRootActor,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194551)

Комментарий исходника

```
Adds a new component to the root actor. The component class is determined by the ActorElement type.

@param ImportContext		The context in which we're importing
@param ActorElement		The Datasmith element containing the data for the component
@param RootActor			The actor in which to add the component
```

<a id="sym-195472"></a>

## FDatasmithImporter::FinalizeActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 157 · prototype

```
void FDatasmithImporter::FinalizeActors(FDatasmithImportContext & ImportContext,TMap<UObject *,UObject * > * AssetReferencesToRemap)
```

[Разбор связанной реализации](symbols-0195.md#sym-194552)

Комментарий исходника

```
Finalizes all the actors
```

<a id="sym-195473"></a>

## FDatasmithImporter::FinalizeActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 170 · prototype

```
AActor * FDatasmithImporter::FinalizeActor(FDatasmithImportContext & ImportContext,AActor & SourceActor,AActor * ExistingActor,TMap<UObject *,UObject * > & ReferencesToRemap,TArray<uint8> & ReusableBuffer)
```

[Разбор связанной реализации](symbols-0195.md#sym-194553)

Комментарий исходника

```
Migrates an actor from the import world to the final world. Generating templates based on their current values.

@param ImportContext			The context used by the import process.
@param SourceActor			The actor to finalize.
@param ExistingActor			An optional existing actor on which we will finalize over.
@param ReferencesToRemap		A map of migrated objects. If SourceActor refers to any key objects, those references will be replaced by the corresponding map value.
@param ReusableBuffer		An array that will be used for the migration of the data from the temp actor to the final actor. The array doesn't have to be empty the function will clean it before using it and it will try to keep it's existing allocation.

@return The resulting actor
```

<a id="sym-195474"></a>

## FDatasmithImporter::ImportLevelSequences

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 175 · prototype

```
void FDatasmithImporter::ImportLevelSequences(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194555)

Комментарий исходника

```
Imports the level sequences
```

<a id="sym-195475"></a>

## FDatasmithImporter::FinalizeLevelSequence

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 180 · prototype

```
ULevelSequence * FDatasmithImporter::FinalizeLevelSequence(ULevelSequence * SourceLevelSequence,const TCHAR * AnimationsFolderPath,ULevelSequence * ExistingLevelSequence)
```

[Разбор связанной реализации](symbols-0195.md#sym-194556)

Комментарий исходника

```
Copy a level sequence from its transient package into its final public package and builds it.
```

<a id="sym-195476"></a>

## FDatasmithImporter::ImportLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 185 · prototype

```
void FDatasmithImporter::ImportLevelVariantSets(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194557)

Комментарий исходника

```
Imports the level variant sets
```

<a id="sym-195477"></a>

## FDatasmithImporter::FinalizeLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 190 · prototype

```
ULevelVariantSets * FDatasmithImporter::FinalizeLevelVariantSets(ULevelVariantSets * SourceLevelVariantSets,const TCHAR * VariantsFolderPath,ULevelVariantSets * ExistingLevelVariantSets)
```

[Разбор связанной реализации](symbols-0195.md#sym-194558)

Комментарий исходника

```
Copy a level sequence from its transient package into its final public package and builds it.
```

<a id="sym-195478"></a>

## FDatasmithImporter::ImportMetaDataForObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 195 · prototype

```
void FDatasmithImporter::ImportMetaDataForObject(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithElement> & DatasmithElement,UObject * Object)
```

[Разбор связанной реализации](symbols-0195.md#sym-194559)

Комментарий исходника

```
Imports the meta data associated to a DatasmithElement and sets it on the Object.
```

<a id="sym-195479"></a>

## FDatasmithImporter::FilterElementsToImport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 200 · prototype

```
void FDatasmithImporter::FilterElementsToImport(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194560)

Комментарий исходника

```
Filter elements in the scene that needs to be imported
```

<a id="sym-195480"></a>

## FDatasmithImporter::FinalizeImport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 205 · prototype

```
void FDatasmithImporter::FinalizeImport(FDatasmithImportContext & ImportContext,const TSet<UObject * > & ValidAssets)
```

[Разбор связанной реализации](symbols-0195.md#sym-194562)

Комментарий исходника

```
Publicize the import and fix the references on the assets and actors. Also, update the final datasmith scenes.
```

<a id="sym-195481"></a>

## FDatasmithImporter::FDatasmithImporter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporter.h, строка 210 · prototype

```
FDatasmithImporter::FDatasmithImporter()
```

Явное объявление · строки 210–210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-195482"></a>

## UDatasmithImporterEditorSettings::UDatasmithImporterEditorSettings

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterEditorSettings.h, строка 13 · prototype

```
UDatasmithImporterEditorSettings::UDatasmithImporterEditorSettings()
```

[Разбор связанной реализации](symbols-0195.md#sym-194564)

<a id="sym-195483"></a>

## FDatasmithImporterHelper::Import

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 22 · function

```
void FDatasmithImporterHelper::Import()
```

AST · строки 22–25

```
24 Вызывает ImportInternal(GetTypedDefaultObject<TFactory>())
```

<a id="sym-195484"></a>

## FDatasmithImporterHelper::Import

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 28 · function

```
void FDatasmithImporterHelper::Import(const TSharedRef<UE::DatasmithImporter::FExternalSource> & ExternalSource)
```

AST · строки 28–31

```
30 Вызывает ImportInternal(GetTypedDefaultObject<TFactory>(), ExternalSource)
```

<a id="sym-195485"></a>

## FDatasmithImporterHelper::GetFilter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 34 · function

```
FString FDatasmithImporterHelper::GetFilter()
```

AST · строки 34–38

```
36 Вызывает GetTypedDefaultObject<TFactory>()->InitializeFormats()
37 Возвращает GetFilterStringInternal(GetTypedDefaultObject<TFactory>())
```

<a id="sym-195486"></a>

## FDatasmithImporterHelper::GetFormats

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 41 · function

```
TArray<FString> FDatasmithImporterHelper::GetFormats()
```

AST · строки 41–45

```
43 Вызывает GetTypedDefaultObject<TFactory>()->InitializeFormats()
44 Возвращает GetTypedDefaultObject<TFactory>()->Formats
```

<a id="sym-195487"></a>

## FDatasmithImporterHelper::GetTypedDefaultObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 50 · function

```
T * FDatasmithImporterHelper::GetTypedDefaultObject()
```

AST · строки 50–53

```
52 Возвращает T::StaticClass()->template GetDefaultObject<T>()
```

<a id="sym-195488"></a>

## FDatasmithImporterHelper::ImportInternal

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 55 · prototype

```
void FDatasmithImporterHelper::ImportInternal(UFactory * Factory)
```

[Разбор связанной реализации](symbols-0195.md#sym-194568)

<a id="sym-195489"></a>

## FDatasmithImporterHelper::ImportInternal

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 56 · prototype

```
void FDatasmithImporterHelper::ImportInternal(UFactory * Factory,const TSharedRef<UE::DatasmithImporter::FExternalSource> & ExternalSource)
```

[Разбор связанной реализации](symbols-0195.md#sym-194569)

<a id="sym-195490"></a>

## FDatasmithImporterHelper::GetFilterStringInternal

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterHelper.h, строка 57 · prototype

```
FString FDatasmithImporterHelper::GetFilterStringInternal(UFactory * Factory)
```

[Разбор связанной реализации](symbols-0195.md#sym-194570)

<a id="sym-195491"></a>

## IDatasmithImporterModule::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterModule.h, строка 26 · function

```
IDatasmithImporterModule & IDatasmithImporterModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IDatasmithImporterModule>(DATASMITHIMPORTER_MODULE_NAME)
```

<a id="sym-195492"></a>

## IDatasmithImporterModule::IsAvailable

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterModule.h, строка 36 · function

```
bool IDatasmithImporterModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded(DATASMITHIMPORTER_MODULE_NAME)
```

<a id="sym-195493"></a>

## IDatasmithImporterModule::ResetOverrides

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterModule.h, строка 44 · prototype

```
void IDatasmithImporterModule::ResetOverrides(UObject * Object)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-195494"></a>

## IDatasmithImporterModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterModule.h, строка 46 · prototype

```
IDatasmithImporterModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGenerateDatasmithImportMenu,struct FToolMenuSection &)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGenerateDatasmithImportMenu,struct FToolMenuSection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-195495"></a>

## IDatasmithImporterModule::OnGenerateDatasmithImportMenu

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithImporterModule.h, строка 47 · prototype

```
FOnGenerateDatasmithImportMenu & IDatasmithImporterModule::OnGenerateDatasmithImportMenu()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-195496"></a>

## FDatasmithLandscapeImporter::ImportLandscapeActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLandscapeImporter.h, строка 16 · prototype

```
AActor * FDatasmithLandscapeImporter::ImportLandscapeActor(const TSharedRef<IDatasmithLandscapeElement> & LandscapeActorElement,FDatasmithImportContext & ImportContext,EDatasmithImportActorPolicy ImportActorPolicy)
```

[Разбор связанной реализации](symbols-0195.md#sym-194641)

<a id="sym-195497"></a>

## FDatasmithLevelSequenceImporter::ImportLevelSequence

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLevelSequenceImporter.h, строка 13 · prototype

```
ULevelSequence * FDatasmithLevelSequenceImporter::ImportLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequenceElement,FDatasmithImportContext & InImportContext,ULevelSequence * ExistingLevelSequence)
```

[Разбор связанной реализации](symbols-0195.md#sym-194656)

<a id="sym-195498"></a>

## FDatasmithLevelSequenceImporter::CanImportLevelSequence

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLevelSequenceImporter.h, строка 17 · prototype

```
bool FDatasmithLevelSequenceImporter::CanImportLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequenceElement,const FDatasmithImportContext & InImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194657)

Комментарий исходника

```
Checks if we parsed and created all necessary ULevelSequence assets that need to be used as subsequences
by the IDatasmithSubsequenceAnimationElements contained in LevelSequenceElement
```

<a id="sym-195499"></a>

## FDatasmithLevelVariantSetsImporter::ImportLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLevelVariantSetsImporter.h, строка 13 · prototype

```
ULevelVariantSets * FDatasmithLevelVariantSetsImporter::ImportLevelVariantSets(const TSharedRef<IDatasmithLevelVariantSetsElement> & LevelVariantSets,FDatasmithImportContext & InImportContext,ULevelVariantSets * ExistingLevelVariantSets)
```

[Разбор связанной реализации](symbols-0195.md#sym-194665)

<a id="sym-195500"></a>

## FDatasmithLightImporter::ImportLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 41 · prototype

```
AActor * FDatasmithLightImporter::ImportLightActor(const TSharedRef<IDatasmithLightActorElement> & LightElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194669)

<a id="sym-195501"></a>

## FDatasmithLightImporter::ImportLightComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 42 · prototype

```
USceneComponent * FDatasmithLightImporter::ImportLightComponent(const TSharedRef<IDatasmithLightActorElement> & LightElement,FDatasmithImportContext & ImportContext,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194670)

<a id="sym-195502"></a>

## FDatasmithLightImporter::CreateHDRISkyLight

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 44 · prototype

```
AActor * FDatasmithLightImporter::CreateHDRISkyLight(const TSharedPtr<IDatasmithShaderElement> & ShaderElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194681)

<a id="sym-195503"></a>

## FDatasmithLightImporter::CreatePhysicalSky

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 46 · prototype

```
AActor * FDatasmithLightImporter::CreatePhysicalSky(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194682)

<a id="sym-195504"></a>

## FDatasmithLightImporter::SetTextureLightProfile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 49 · prototype

```
void FDatasmithLightImporter::SetTextureLightProfile(const TSharedRef<IDatasmithLightActorElement> & LightElement,class UDatasmithLightComponentTemplate * LightComponentTemplate,FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194671)

<a id="sym-195505"></a>

## FDatasmithLightImporter::SetupLightComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 51 · prototype

```
void FDatasmithLightImporter::SetupLightComponent(ULightComponent * LightComponent,const TSharedPtr<IDatasmithLightActorElement> & LightElement,FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194672)

<a id="sym-195506"></a>

## FDatasmithLightImporter::SetupPointLightComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 52 · prototype

```
void FDatasmithLightImporter::SetupPointLightComponent(UPointLightComponent * PointLightComponent,const TSharedRef<IDatasmithPointLightElement> & PointLightElement,FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194673)

<a id="sym-195507"></a>

## FDatasmithLightImporter::SetupSpotLightComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 53 · prototype

```
void FDatasmithLightImporter::SetupSpotLightComponent(USpotLightComponent * SpotLightComponent,const TSharedRef<IDatasmithSpotLightElement> & SpotLightElement,FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194674)

<a id="sym-195508"></a>

## FDatasmithLightImporter::ImportAreaLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 55 · prototype

```
AActor * FDatasmithLightImporter::ImportAreaLightActor(const TSharedRef<IDatasmithAreaLightElement> & AreaLightElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194675)

<a id="sym-195509"></a>

## FDatasmithLightImporter::ImportAreaLightComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 56 · prototype

```
USceneComponent * FDatasmithLightImporter::ImportAreaLightComponent(const TSharedRef<IDatasmithAreaLightElement> & AreaLightElement,FDatasmithImportContext & ImportContext,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194676)

<a id="sym-195510"></a>

## FDatasmithLightImporter::CreateAreaLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 58 · prototype

```
AActor * FDatasmithLightImporter::CreateAreaLightActor(const TSharedRef<IDatasmithAreaLightElement> & AreaLightElement,FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194678)

<a id="sym-195511"></a>

## FDatasmithLightImporter::SetupAreaLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 59 · prototype

```
void FDatasmithLightImporter::SetupAreaLightActor(const TSharedRef<IDatasmithAreaLightElement> & AreaLightElement,FDatasmithImportContext & ImportContext,ADatasmithAreaLightActor * LightShapeActor)
```

[Разбор связанной реализации](symbols-0195.md#sym-194679)

<a id="sym-195512"></a>

## FDatasmithLightImporter::ImportLightmassPortalComponent

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 60 · prototype

```
ULightmassPortalComponent * FDatasmithLightImporter::ImportLightmassPortalComponent(const TSharedRef<IDatasmithLightmassPortalElement> & LightElement,FDatasmithImportContext & ImportContext,UObject * Outer,FDatasmithActorUniqueLabelProvider & UniqueNameProvider)
```

[Разбор связанной реализации](symbols-0195.md#sym-194677)

<a id="sym-195513"></a>

## FDatasmithLightImporter::CreateSkyLight

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithLightImporter.h, строка 61 · prototype

```
AActor * FDatasmithLightImporter::CreateSkyLight(const TSharedPtr<IDatasmithShaderElement> & ShaderElement,FDatasmithImportContext & ImportContext,bool bUseHDRMat)
```

[Разбор связанной реализации](symbols-0195.md#sym-194680)

<a id="sym-195514"></a>

## FDatasmithMaterialExpressions::CreateDatasmithMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 64 · prototype

```
UMaterialInterface * FDatasmithMaterialExpressions::CreateDatasmithMaterial(UPackage * Package,const TSharedPtr<IDatasmithMaterialElement> & MaterialElement,FDatasmithAssetsImportContext & AssetsContext,UMaterial * ExistingMaterial,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194750)

<a id="sym-195515"></a>

## FDatasmithMaterialExpressions::CreateUEPbrMaterialFunction

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 65 · prototype

```
UMaterialFunction * FDatasmithMaterialExpressions::CreateUEPbrMaterialFunction(UPackage * Package,const TSharedPtr<IDatasmithUEPbrMaterialElement> & MaterialElement,FDatasmithAssetsImportContext & AssetsContext,UMaterial * ExistingMaterial,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194768)

<a id="sym-195516"></a>

## FDatasmithMaterialExpressions::CreateUEPbrMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 66 · prototype

```
UMaterialInterface * FDatasmithMaterialExpressions::CreateUEPbrMaterial(UPackage * Package,const TSharedPtr<IDatasmithUEPbrMaterialElement> & MaterialElement,FDatasmithAssetsImportContext & AssetsContext,UMaterial * ExistingMaterial,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194770)

<a id="sym-195517"></a>

## FDatasmithMaterialExpressions::CreateUEPbrMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 67 · prototype

```
UMaterialInterface * FDatasmithMaterialExpressions::CreateUEPbrMaterialInstance(UPackage * Package,const TSharedPtr<IDatasmithUEPbrMaterialElement> & MaterialElement,FDatasmithAssetsImportContext & AssetsContext,UMaterialInterface * ParentMaterial,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194771)

<a id="sym-195518"></a>

## FDatasmithMaterialExpressions::CreateDatasmithEnvironmentMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 68 · prototype

```
UMaterialInterface * FDatasmithMaterialExpressions::CreateDatasmithEnvironmentMaterial(UPackage * Package,const TSharedPtr<IDatasmithShaderElement> & ShaderElement,FDatasmithAssetsImportContext & AssetsContext,UMaterial * ExistingMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194753)

<a id="sym-195519"></a>

## FDatasmithMaterialExpressions::AddCompExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 71 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddCompExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194742)

<a id="sym-195520"></a>

## FDatasmithMaterialExpressions::ForEachParamsNameInMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 73 · prototype

```
void FDatasmithMaterialExpressions::ForEachParamsNameInMaterial(const TSharedPtr<IDatasmithUEPbrMaterialElement> & MaterialElement,const TFunctionRef<void (FName Expression,const EDatasmithMaterialExpressionType & ExpressionType,int32 Index)> & CallbackForEach)
```

[Разбор связанной реализации](symbols-0195.md#sym-194743)

<a id="sym-195521"></a>

## FDatasmithMaterialExpressions::TemperatureToColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 75 · prototype

```
FLinearColor FDatasmithMaterialExpressions::TemperatureToColor(float Kelvin)
```

Реализация для этой записи пока не установлена.

<a id="sym-195522"></a>

## FDatasmithMaterialExpressions::FindOrAddAttributesFromMatFunc

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 77 · prototype

```
UMaterialExpressionMakeMaterialAttributes * FDatasmithMaterialExpressions::FindOrAddAttributesFromMatFunc(UMaterialFunction * Func)
```

[Разбор связанной реализации](symbols-0195.md#sym-194700)

<a id="sym-195523"></a>

## FDatasmithMaterialExpressions::FindOrAddOutputFromMatFunc

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 78 · prototype

```
UMaterialExpressionFunctionOutput * FDatasmithMaterialExpressions::FindOrAddOutputFromMatFunc(UMaterialFunction * Func)
```

[Разбор связанной реализации](symbols-0195.md#sym-194701)

<a id="sym-195524"></a>

## FDatasmithMaterialExpressions::GetSamplersRecursive

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 80 · prototype

```
void FDatasmithMaterialExpressions::GetSamplersRecursive(UMaterialExpression * Expression,TArray<UMaterialExpressionTextureSample * > & TextureSamplers)
```

[Разбор связанной реализации](symbols-0195.md#sym-194702)

<a id="sym-195525"></a>

## FDatasmithMaterialExpressions::GetSamplers

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 83 · function

```
void FDatasmithMaterialExpressions::GetSamplers(const ExpressionsArrayType & Expressions,TArray<FExpressionInput * > ExpressionInputs,TArray<UMaterialExpressionTextureSample * > & TextureSamplers)
```

AST · строки 83–89

```
85 Перебор — for (UMaterialExpression* Expression : Expressions)
87   Вызывает GetSamplersRecursive(Expression, TextureSamplers)
```

<a id="sym-195526"></a>

## FDatasmithMaterialExpressions::GetTextureSamplersMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 91 · prototype

```
void FDatasmithMaterialExpressions::GetTextureSamplersMaterial(UMaterialInterface * MaterialInterface,TArray<UMaterialExpressionTextureSample * > & TextureSamplers)
```

[Разбор связанной реализации](symbols-0195.md#sym-194703)

<a id="sym-195527"></a>

## FDatasmithMaterialExpressions::GetTextureSamplersFunc

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 92 · prototype

```
void FDatasmithMaterialExpressions::GetTextureSamplersFunc(UMaterialFunction * MaterialFunc,TArray<UMaterialExpressionTextureSample * > & TextureSamplers)
```

[Разбор связанной реализации](symbols-0195.md#sym-194704)

<a id="sym-195528"></a>

## FDatasmithMaterialExpressions::GetTextureSamplers

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 93 · prototype

```
void FDatasmithMaterialExpressions::GetTextureSamplers(UObject * UnrealMatOrFunc,TArray<UMaterialExpressionTextureSample * > & TextureSamplers)
```

[Разбор связанной реализации](symbols-0195.md#sym-194705)

<a id="sym-195529"></a>

## FDatasmithMaterialExpressions::MatOrFuncDelExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 95 · prototype

```
bool FDatasmithMaterialExpressions::MatOrFuncDelExpression(UObject * Object,UMaterialExpression * ToBeConnected)
```

[Разбор связанной реализации](symbols-0195.md#sym-194706)

<a id="sym-195530"></a>

## FDatasmithMaterialExpressions::Constant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 97 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Constant(UObject * UnrealMaterial,double Value)
```

[Разбор связанной реализации](symbols-0195.md#sym-194707)

<a id="sym-195531"></a>

## FDatasmithMaterialExpressions::Multiply

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 98 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Multiply(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,double ValueA,UMaterialExpression * ToBeConnectedB,double ValueB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194708)

<a id="sym-195532"></a>

## FDatasmithMaterialExpressions::Divide

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 99 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Divide(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,double ValueA,UMaterialExpression * ToBeConnectedB,double ValueB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194709)

<a id="sym-195533"></a>

## FDatasmithMaterialExpressions::Add

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 100 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Add(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,double ValueA,UMaterialExpression * ToBeConnectedB,double ValueB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194710)

<a id="sym-195534"></a>

## FDatasmithMaterialExpressions::Subtract

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 101 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Subtract(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,double ValueA,UMaterialExpression * ToBeConnectedB,double ValueB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194711)

<a id="sym-195535"></a>

## FDatasmithMaterialExpressions::Lerp

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 102 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Lerp(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,double ValueA,bool bAllowCleanUpA,UMaterialExpression * ToBeConnectedB,double ValueB,bool bAllowCleanUpB,UMaterialExpression * Alpha,double ValueAlpha)
```

[Разбор связанной реализации](symbols-0195.md#sym-194712)

<a id="sym-195536"></a>

## FDatasmithMaterialExpressions::HsvExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 105 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::HsvExpression(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,const TArray<double> & Hsv)
```

[Разбор связанной реализации](symbols-0195.md#sym-194714)

<a id="sym-195537"></a>

## FDatasmithMaterialExpressions::HsvExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 106 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::HsvExpression(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,UMaterialExpression * ToBeConnectedB)
```

Реализация для этой записи пока не установлена.

<a id="sym-195538"></a>

## FDatasmithMaterialExpressions::HsvExpressionCustom

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 107 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::HsvExpressionCustom(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,UMaterialExpression * ToBeConnectedB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194713)

<a id="sym-195539"></a>

## FDatasmithMaterialExpressions::Fresnel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 109 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Fresnel(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,double ValueA,UMaterialExpression * ToBeConnectedB,double ValueB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194715)

<a id="sym-195540"></a>

## FDatasmithMaterialExpressions::Power

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 110 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Power(UObject * UnrealMaterial,UMaterialExpression * ToBeConnectedA,UMaterialExpression * ToBeConnectedB,double ValueB)
```

[Разбор связанной реализации](symbols-0195.md#sym-194716)

<a id="sym-195541"></a>

## FDatasmithMaterialExpressions::Desaturate

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 111 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::Desaturate(UObject * UnrealMaterial,UMaterialExpression * ToBeConnected)
```

[Разбор связанной реализации](symbols-0195.md#sym-194717)

<a id="sym-195542"></a>

## FDatasmithMaterialExpressions::OneMinus

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 112 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::OneMinus(UObject * UnrealMaterial,UMaterialExpression * ToBeConnected)
```

[Разбор связанной реализации](symbols-0195.md#sym-194718)

<a id="sym-195543"></a>

## FDatasmithMaterialExpressions::CalcIORComplex

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 114 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CalcIORComplex(double IORn,double IORk,UObject * UnrealMaterial,UMaterialExpression * ToBeConnected90,bool bAllowCleanUpExpr90=true,UMaterialExpression * ToBeConnected0=nullptr,bool bAllowCleanUpExpr0=true)
```

[Разбор связанной реализации](symbols-0195.md#sym-194719)

<a id="sym-195544"></a>

## FDatasmithMaterialExpressions::CalcIORSimple

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 115 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CalcIORSimple(double IORn,double IORk,UObject * UnrealMaterial,UMaterialExpression * ToBeConnected90,bool bAllowCleanUpExpr90=true,UMaterialExpression * ToBeConnected0=nullptr,bool bAllowCleanUpExpr0=true)
```

[Разбор связанной реализации](symbols-0195.md#sym-194720)

<a id="sym-195545"></a>

## FDatasmithMaterialExpressions::CalcIOR

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 116 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CalcIOR(double IORn,double IORk,UObject * UnrealMaterial,UMaterialExpression * ToBeConnected90,bool bAllowCleanUpExpr90=true,UMaterialExpression * ToBeConnected0=nullptr,bool bAllowCleanUpExpr0=true)
```

[Разбор связанной реализации](symbols-0195.md#sym-194721)

<a id="sym-195546"></a>

## FDatasmithMaterialExpressions::RefractionIOR

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 117 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::RefractionIOR(double IOR,UObject * UnrealMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194722)

<a id="sym-195547"></a>

## FDatasmithMaterialExpressions::AddCroppedUVMappingExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 119 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddCroppedUVMappingExpression(UObject * UnrealMaterial,const FDatasmithTextureSampler & UV,UMaterialExpressionTextureCoordinate * ToBeConnected)
```

[Разбор связанной реализации](symbols-0195.md#sym-194735)

<a id="sym-195548"></a>

## FDatasmithMaterialExpressions::CreateUEPbrMaterialGraph

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 121 · prototype

```
void FDatasmithMaterialExpressions::CreateUEPbrMaterialGraph(const TSharedPtr<IDatasmithUEPbrMaterialElement> & MaterialElement,FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194767)

<a id="sym-195549"></a>

## FDatasmithMaterialExpressions::GetUEPbrImportBlendMode

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 122 · prototype

```
EBlendMode FDatasmithMaterialExpressions::GetUEPbrImportBlendMode(const TSharedPtr<IDatasmithUEPbrMaterialElement> & MaterialElement,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194769)

<a id="sym-195550"></a>

## FDatasmithMaterialExpressions::DatasmithTextureSlotToMaterialProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 123 · prototype

```
EMaterialProperty FDatasmithMaterialExpressions::DatasmithTextureSlotToMaterialProperty(EDatasmithTextureSlot InSlot)
```

[Разбор связанной реализации](symbols-0195.md#sym-194723)

<a id="sym-195551"></a>

## FDatasmithMaterialExpressions::GetMaterialOrFunctionSlot

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 124 · prototype

```
FExpressionInput * FDatasmithMaterialExpressions::GetMaterialOrFunctionSlot(UObject * UnrealMatOrFunc,EDatasmithTextureSlot InSlot)
```

[Разбор связанной реализации](symbols-0195.md#sym-194724)

<a id="sym-195552"></a>

## FDatasmithMaterialExpressions::ConnectToSlot

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 125 · prototype

```
void FDatasmithMaterialExpressions::ConnectToSlot(UMaterialExpression * ToBeConnected,UObject * UnrealMatOrFunc,EDatasmithTextureSlot Slot,int32 InputChannel=0)
```

[Разбор связанной реализации](symbols-0195.md#sym-194725)

<a id="sym-195553"></a>

## FDatasmithMaterialExpressions::AddTextureObjectExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 127 · prototype

```
UMaterialExpressionTextureObject * FDatasmithMaterialExpressions::AddTextureObjectExpression(UTexture * Texture,UObject * UnrealMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194726)

<a id="sym-195554"></a>

## FDatasmithMaterialExpressions::AddTextureExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 128 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddTextureExpression(UTexture * Texture,FDatasmithTextureSampler uv,double IOR,double IORk,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,UMaterialExpressionTextureSample ** OutTextureSample=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194727)

<a id="sym-195555"></a>

## FDatasmithMaterialExpressions::AddUVMirrorExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 129 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddUVMirrorExpression(UObject * UnrealMaterial,UMaterialExpression * Expression,int XTile,int YTile)
```

[Разбор связанной реализации](symbols-0195.md#sym-194728)

<a id="sym-195556"></a>

## FDatasmithMaterialExpressions::AddConstExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 130 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddConstExpression(double Val,double IOR,double IORk,UObject * UnrealMaterial,EDatasmithTextureSlot Slot)
```

[Разбор связанной реализации](symbols-0195.md#sym-194729)

<a id="sym-195557"></a>

## FDatasmithMaterialExpressions::AddRGBExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 131 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddRGBExpression(FLinearColor Col,double IOR,double IORk,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,bool bForceEvenIfBlack=false)
```

[Разбор связанной реализации](symbols-0195.md#sym-194730)

<a id="sym-195558"></a>

## FDatasmithMaterialExpressions::AddRGBAExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 132 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddRGBAExpression(FLinearColor Col,double IOR,double IORk,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,bool bForceEvenIfBlack=false)
```

[Разбор связанной реализации](symbols-0195.md#sym-194731)

<a id="sym-195559"></a>

## FDatasmithMaterialExpressions::AddRegularExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 133 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddRegularExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194733)

<a id="sym-195560"></a>

## FDatasmithMaterialExpressions::AddHueTintExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 134 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddHueTintExpression(UObject * UnrealMaterial,UMaterialExpression * Expression,float Amount,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0195.md#sym-194734)

<a id="sym-195561"></a>

## FDatasmithMaterialExpressions::AddCCorrectExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 135 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddCCorrectExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,bool bUseGamma,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194736)

<a id="sym-195562"></a>

## FDatasmithMaterialExpressions::AddMultiplyExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 136 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddMultiplyExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194737)

<a id="sym-195563"></a>

## FDatasmithMaterialExpressions::AddMixExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 137 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddMixExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194738)

<a id="sym-195564"></a>

## FDatasmithMaterialExpressions::AddCompositeExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 138 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddCompositeExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194739)

<a id="sym-195565"></a>

## FDatasmithMaterialExpressions::AddIorExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 139 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddIorExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194740)

<a id="sym-195566"></a>

## FDatasmithMaterialExpressions::AddFresnelExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 140 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::AddFresnelExpression(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,EDatasmithTextureSlot Slot,const FDatasmithAssetsImportContext & AssetsContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194741)

<a id="sym-195567"></a>

## FDatasmithMaterialExpressions::AddGlassNode

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 143 · prototype

```
void FDatasmithMaterialExpressions::AddGlassNode(UMaterialExpression * RefleExpression,UMaterialExpression * OpacityExpression,double IOR,double IORRefra,UObject * UnrealMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194744)

Комментарий исходника

```
glass node includes custom reflection
```

<a id="sym-195568"></a>

## FDatasmithMaterialExpressions::CreateDatasmithMaterialHelper

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 145 · prototype

```
void FDatasmithMaterialExpressions::CreateDatasmithMaterialHelper(UPackage * Package,const TSharedPtr<IDatasmithShaderElement> & ShaderElement,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194748)

<a id="sym-195569"></a>

## FDatasmithMaterialExpressions::CreateDatasmithMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 146 · prototype

```
UMaterialInterface * FDatasmithMaterialExpressions::CreateDatasmithMaterial(UPackage * Package,const TSharedPtr<IDatasmithShaderElement> & ShaderElement,FDatasmithAssetsImportContext & AssetsContext,UMaterial * ExistingMaterial,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194751)

<a id="sym-195570"></a>

## FDatasmithMaterialExpressions::CreateDatasmithMaterialFunc

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 147 · prototype

```
UMaterialFunction * FDatasmithMaterialExpressions::CreateDatasmithMaterialFunc(UPackage * Package,const TSharedPtr<IDatasmithMaterialElement> & MaterialElement,const TSharedPtr<IDatasmithShaderElement> & ShaderElement,const FDatasmithAssetsImportContext & AssetsContext,UMaterialFunction * FindMaterialFunc,EObjectFlags ObjectFlags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194752)

<a id="sym-195571"></a>

## FDatasmithMaterialExpressions::GatherConnectedExpressions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 150 · prototype

```
void FDatasmithMaterialExpressions::GatherConnectedExpressions(UMaterialExpression * Expression,TArray<UMaterialExpression * > & ThisRowExpressions,int32 ChildNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-195572"></a>

## FDatasmithMaterialExpressions::GetCorrectExpressionFromComp

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 151 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::GetCorrectExpressionFromComp(const TSharedPtr<IDatasmithCompositeTexture> & Comp,UObject * UnrealMaterial,const FDatasmithAssetsImportContext & AssetsContext,int32 Index,bool bMask,bool bRgbNoAlpha)
```

[Разбор связанной реализации](symbols-0195.md#sym-194732)

<a id="sym-195573"></a>

## FDatasmithMaterialExpressions::CreateDatasmithMaterialCoat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 152 · prototype

```
void FDatasmithMaterialExpressions::CreateDatasmithMaterialCoat(const FDatasmithAssetsImportContext & AssetsContext,const TSharedPtr<IDatasmithShaderElement> & ShaderElement,UObject * UnrealMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194745)

<a id="sym-195574"></a>

## FDatasmithMaterialExpressions::ModulateNormalAmount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 153 · prototype

```
void FDatasmithMaterialExpressions::ModulateNormalAmount(UObject * UnrealMatOrFunc,double Amount)
```

[Разбор связанной реализации](symbols-0195.md#sym-194746)

<a id="sym-195575"></a>

## FDatasmithMaterialExpressions::CreateParallaxOffset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 154 · prototype

```
void FDatasmithMaterialExpressions::CreateParallaxOffset(UObject * UnrealMatOrFunc,UMaterialExpressionTextureObject * TextureObject,FDatasmithTextureSampler UV,float Amount)
```

[Разбор связанной реализации](symbols-0195.md#sym-194747)

<a id="sym-195576"></a>

## FDatasmithMaterialExpressions::BlendFunctions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 155 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDatasmithMaterialExpressions::BlendFunctions(UMaterial * UnrealMaterial,const FDatasmithAssetsImportContext & AssetsContext,const TSharedPtr<IDatasmithShaderElement> & ShaderTop,UMaterialExpressionMaterialFunctionCall * CallTop,UMaterialExpressionMaterialFunctionCall * CallBase,UMaterialFunction * BlendFunc)
```

[Разбор связанной реализации](symbols-0195.md#sym-194749)

<a id="sym-195577"></a>

## FDatasmithMaterialExpressions::CreateExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 158 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateExpression(class IDatasmithMaterialExpression * MaterialExpression,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194754)

<a id="sym-195578"></a>

## FDatasmithMaterialExpressions::CreateTextureExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 159 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateTextureExpression(class IDatasmithMaterialExpressionTexture & DatasmithTextureExpression,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194756)

<a id="sym-195579"></a>

## FDatasmithMaterialExpressions::CreateTextureCoordinateExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 160 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateTextureCoordinateExpression(class IDatasmithMaterialExpressionTextureCoordinate & DatasmithTextureCoordinateExpression,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194757)

<a id="sym-195580"></a>

## FDatasmithMaterialExpressions::CreateFlattenNormalExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 161 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateFlattenNormalExpression(class IDatasmithMaterialExpressionFlattenNormal & DatasmithFlattenNormal,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194758)

<a id="sym-195581"></a>

## FDatasmithMaterialExpressions::CreateBoolExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 162 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateBoolExpression(class IDatasmithMaterialExpressionBool & DatasmithBool,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194759)

<a id="sym-195582"></a>

## FDatasmithMaterialExpressions::CreateColorExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 163 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateColorExpression(class IDatasmithMaterialExpressionColor & DatasmithColor,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194760)

<a id="sym-195583"></a>

## FDatasmithMaterialExpressions::CreateScalarExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 164 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateScalarExpression(class IDatasmithMaterialExpressionScalar & DatasmithScalar,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194761)

<a id="sym-195584"></a>

## FDatasmithMaterialExpressions::CreateGenericExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 165 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateGenericExpression(class IDatasmithMaterialExpressionGeneric & DatasmithGeneric,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194764)

<a id="sym-195585"></a>

## FDatasmithMaterialExpressions::CreateFunctionCallExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 166 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateFunctionCallExpression(class IDatasmithMaterialExpressionFunctionCall & DatasmithFunctionCall,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194765)

<a id="sym-195586"></a>

## FDatasmithMaterialExpressions::CreateCustomExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 167 · prototype

```
UMaterialExpression * FDatasmithMaterialExpressions::CreateCustomExpression(class IDatasmithMaterialExpressionCustom & DatasmithCustom,const FDatasmithAssetsImportContext & AssetsContext,UObject * UnrealMaterialOrFunction)
```

[Разбор связанной реализации](symbols-0195.md#sym-194762)

<a id="sym-195587"></a>

## FDatasmithMaterialExpressions::ConnectExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 169 · prototype

```
void FDatasmithMaterialExpressions::ConnectExpression(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,TArray<TStrongObjectPtr<UMaterialExpression>> & MaterialExpressions,class IDatasmithMaterialExpression * MaterialExpression,FExpressionInput * MaterialInput,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0195.md#sym-194755)

<a id="sym-195588"></a>

## FDatasmithMaterialExpressions::ConnectAnyExpression

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialExpressions.h, строка 170 · prototype

```
void FDatasmithMaterialExpressions::ConnectAnyExpression(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,TArray<TStrongObjectPtr<UMaterialExpression>> & MaterialExpressions,class IDatasmithMaterialExpression & DatasmithExpression,FExpressionInput * ExpressionInput,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0195.md#sym-194766)

<a id="sym-195589"></a>

## FDatasmithMaterialImporter::CreateMaterialFunction

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialImporter.h, строка 30 · prototype

```
UMaterialFunction * FDatasmithMaterialImporter::CreateMaterialFunction(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithBaseMaterialElement> & MaterialElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194777)

<a id="sym-195590"></a>

## FDatasmithMaterialImporter::CreateMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialImporter.h, строка 32 · prototype

```
UMaterialInterface * FDatasmithMaterialImporter::CreateMaterial(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithBaseMaterialElement> & BaseMaterialElement,UMaterialInterface * ExistingMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194778)

<a id="sym-195591"></a>

## FDatasmithMaterialImporter::GetMaterialRequirements

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialImporter.h, строка 34 · prototype

```
int32 FDatasmithMaterialImporter::GetMaterialRequirements(UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-0195.md#sym-194782)

<a id="sym-195592"></a>

## FDatasmithMaterialImporter::ImportMaterialInstance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialImporter.h, строка 37 · prototype

```
UMaterialInterface * FDatasmithMaterialImporter::ImportMaterialInstance(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithMaterialInstanceElement> & MaterialElement,UMaterialInterface * ExistingMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194779)

<a id="sym-195593"></a>

## FDatasmithMaterialImporter::ImportDecalMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithMaterialImporter.h, строка 38 · prototype

```
UMaterialInterface * FDatasmithMaterialImporter::ImportDecalMaterial(FDatasmithImportContext & ImportContext,const TSharedRef<IDatasmithDecalMaterialElement> & MaterialElement,UMaterialInterface * ExistingMaterial)
```

[Разбор связанной реализации](symbols-0195.md#sym-194780)

<a id="sym-195594"></a>

## FDatasmithPostProcessImporter::CopyDatasmithPostProcessToUEPostProcess

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithPostProcessImporter.h, строка 16 · prototype

```
FDatasmithPostProcessSettingsTemplate FDatasmithPostProcessImporter::CopyDatasmithPostProcessToUEPostProcess(const TSharedPtr<IDatasmithPostProcessElement> & Src)
```

[Разбор связанной реализации](symbols-0195.md#sym-194783)

<a id="sym-195595"></a>

## FDatasmithPostProcessImporter::ImportPostProcessVolume

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithPostProcessImporter.h, строка 17 · prototype

```
AActor * FDatasmithPostProcessImporter::ImportPostProcessVolume(const TSharedRef<IDatasmithPostProcessVolumeElement> & PostProcessVolumeElement,FDatasmithImportContext & ImportContext,EDatasmithImportActorPolicy ImportActorPolicy)
```

[Разбор связанной реализации](symbols-0195.md#sym-194784)

<a id="sym-195596"></a>

## FDatasmithStaticMeshImporter::ImportStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 31 · prototype

```
UStaticMesh * FDatasmithStaticMeshImporter::ImportStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & Payload,EObjectFlags ObjectFlags,const FDatasmithStaticMeshImportOptions & ImportOptions,FDatasmithAssetsImportContext & AssetsContext,UStaticMesh * ExistingMesh)
```

[Разбор связанной реализации](symbols-0195.md#sym-194791)

Комментарий исходника

```
Imports a static mesh from a Mesh Element
```

<a id="sym-195597"></a>

## FDatasmithStaticMeshImporter::ShouldRecomputeNormals

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 33 · prototype

```
bool FDatasmithStaticMeshImporter::ShouldRecomputeNormals(const FMeshDescription & MeshDescription,int32 BuildRequirements)
```

[Разбор связанной реализации](symbols-0195.md#sym-194792)

<a id="sym-195598"></a>

## FDatasmithStaticMeshImporter::ShouldRecomputeTangents

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 34 · prototype

```
bool FDatasmithStaticMeshImporter::ShouldRecomputeTangents(const FMeshDescription & MeshDescription,int32 BuildRequirements)
```

[Разбор связанной реализации](symbols-0195.md#sym-194794)

<a id="sym-195599"></a>

## FDatasmithStaticMeshImporter::CalculateMeshesLightmapWeights

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 37 · prototype

```
TMap<TSharedRef<IDatasmithMeshElement>,float> FDatasmithStaticMeshImporter::CalculateMeshesLightmapWeights(const TSharedRef<IDatasmithScene> & SceneElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194809)

Комментарий исходника

```
Calculates a lightmap density ratio for each IDatasmithMeshElement in the IDatasmithScene.
```

<a id="sym-195600"></a>

## FDatasmithStaticMeshImporter::SetupStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 40 · prototype

```
void FDatasmithStaticMeshImporter::SetupStaticMesh(FDatasmithAssetsImportContext & AssetsContext,TSharedRef<IDatasmithMeshElement> MeshElement,UStaticMesh * StaticMesh,const FDatasmithStaticMeshImportOptions & StaticMeshImportOptions,float LightmapWeight)
```

[Разбор связанной реализации](symbols-0195.md#sym-194808)

Комментарий исходника

```
Setup a UStaticMesh from an IDatasmithMeshElement.
```

<a id="sym-195601"></a>

## FDatasmithStaticMeshImporter::CleanupMeshDescriptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 43 · prototype

```
void FDatasmithStaticMeshImporter::CleanupMeshDescriptions(TArray<FMeshDescription> & MeshDescriptions)
```

[Разбор связанной реализации](symbols-0195.md#sym-194790)

Комментарий исходника

```
Cleanup any invalid data in mesh descriptions that might cause the editor to crash or behave erratically (i.e. Having vertex position with NaN values).
```

<a id="sym-195602"></a>

## FDatasmithStaticMeshImporter::PreBuildStaticMeshes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 46 · prototype

```
void FDatasmithStaticMeshImporter::PreBuildStaticMeshes(FDatasmithImportContext & ImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194800)

Комментарий исходника

```
Builds the lightmap UVs and tangents for all the imported meshes.
```

<a id="sym-195603"></a>

## FDatasmithStaticMeshImporter::PreBuildStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 54 · prototype

```
bool FDatasmithStaticMeshImporter::PreBuildStaticMesh(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0195.md#sym-194796)

Комментарий исходника

```
Performs threadable build step on the static mesh, to be called before BuildStaticMesh

@param StaticMesh        Mesh to process
@return false if the mesh has no triangles or all its triangles are degenerated. True otherwise
```

<a id="sym-195604"></a>

## FDatasmithStaticMeshImporter::BuildStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 59 · prototype

```
void FDatasmithStaticMeshImporter::BuildStaticMesh(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0195.md#sym-194797)

Комментарий исходника

```
Performs the actual building of the static mesh
```

<a id="sym-195605"></a>

## FDatasmithStaticMeshImporter::BuildStaticMeshes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 67 · prototype

```
void FDatasmithStaticMeshImporter::BuildStaticMeshes(const TArray<UStaticMesh * > & StaticMeshes,TFunction<bool (UStaticMesh *)> ProgressCallback=nullptr)
```

[Разбор связанной реализации](symbols-0195.md#sym-194798)

Комментарий исходника

```
Performs the actual building of the static meshes in batch for better efficiency

@param		StaticMeshes		The list of all static meshes to build.
@param		ProgressCallback	If provided, will be used to abort task and report progress to higher level functions (should return true to continue, false to abort).
```

<a id="sym-195606"></a>

## FDatasmithStaticMeshImporter::ProcessCollision

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 70 · prototype

```
void FDatasmithStaticMeshImporter::ProcessCollision(UStaticMesh * StaticMesh,const TArray<FVector3f> & VertexPositions)
```

[Разбор связанной реализации](symbols-0195.md#sym-194799)

<a id="sym-195607"></a>

## FDatasmithStaticMeshImporter::ApplyMaterialsToStaticMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithStaticMeshImporter.h, строка 75 · prototype

```
void FDatasmithStaticMeshImporter::ApplyMaterialsToStaticMesh(const FDatasmithAssetsImportContext & AssetsContext,const TSharedRef<IDatasmithMeshElement> & MeshElement,class UDatasmithStaticMeshTemplate * StaticMeshTemplate)
```

[Разбор связанной реализации](symbols-0195.md#sym-194810)

Комментарий исходника

```
Applies the UMaterialInterfaces related to the IDatasmithMeshElement to the UStaticMesh.
```

<a id="sym-195608"></a>

## FDatasmithTextureImporter::FDatasmithTextureImporter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 25 · prototype

```
FDatasmithTextureImporter::FDatasmithTextureImporter(FDatasmithImportContext & InImportContext)
```

[Разбор связанной реализации](symbols-0195.md#sym-194813)

<a id="sym-195609"></a>

## FDatasmithTextureImporter::~FDatasmithTextureImporter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 26 · prototype

```
FDatasmithTextureImporter::~FDatasmithTextureImporter()
```

[Разбор связанной реализации](symbols-0195.md#sym-194814)

<a id="sym-195610"></a>

## FDatasmithTextureImporter::CreateTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 28 · prototype

```
UTexture * FDatasmithTextureImporter::CreateTexture(const TSharedPtr<IDatasmithTextureElement> & TextureElement,const TArray<uint8> & TextureData,const FString & Extension)
```

[Разбор связанной реализации](symbols-0195.md#sym-194817)

<a id="sym-195611"></a>

## FDatasmithTextureImporter::GetTextureData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 29 · prototype

```
bool FDatasmithTextureImporter::GetTextureData(const TSharedPtr<IDatasmithTextureElement> & TextureElement,TArray<uint8> & TextureData,FString & Extension)
```

[Разбор связанной реализации](symbols-0195.md#sym-194816)

<a id="sym-195612"></a>

## FDatasmithTextureImporter::CreateIESTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 30 · prototype

```
UTexture * FDatasmithTextureImporter::CreateIESTexture(const TSharedPtr<IDatasmithTextureElement> & TextureElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194818)

<a id="sym-195613"></a>

## FDatasmithTextureImporter::CreateTextureAsync

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 32 · prototype

```
UE::Interchange::FAssetImportResultRef FDatasmithTextureImporter::CreateTextureAsync(const TSharedPtr<IDatasmithTextureElement> & TextureElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194819)

<a id="sym-195614"></a>

## FDatasmithTextureImporter::ResizeTextureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 35 · prototype

```
bool FDatasmithTextureImporter::ResizeTextureElement(const TSharedPtr<IDatasmithTextureElement> & TextureElement,FString & ResizedFilename)
```

[Разбор связанной реализации](symbols-0195.md#sym-194815)

<a id="sym-195615"></a>

## UDatasmithTexturePipeline::ExecutePipeline

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 49 · prototype

```
void UDatasmithTexturePipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0195.md#sym-194820)

<a id="sym-195616"></a>

## UDatasmithTexturePipeline::IsScripted

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/DatasmithTextureImporter.h, строка 51 · function

```
bool UDatasmithTexturePipeline::IsScripted()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-195617"></a>

## UDatasmithObjectElement::GetElementName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 25 · prototype

```
FString UDatasmithObjectElement::GetElementName() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194828)

Комментарий исходника

```
Gets the element name
```

<a id="sym-195618"></a>

## UDatasmithObjectElement::GetLabel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 29 · prototype

```
FString UDatasmithObjectElement::GetLabel() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194829)

Комментарий исходника

```
Gets the element label used in the UI
```

<a id="sym-195619"></a>

## UDatasmithObjectElement::SetLabel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 33 · prototype

```
void UDatasmithObjectElement::SetLabel(const FString & InLabel)
```

[Разбор связанной реализации](symbols-0195.md#sym-194830)

Комментарий исходника

```
Sets the element label used in the UI
```

<a id="sym-195620"></a>

## UDatasmithObjectElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 37 · prototype

```
bool UDatasmithObjectElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194831)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195621"></a>

## UDatasmithObjectElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 45 · prototype

```
TWeakPtr<IDatasmithElement> UDatasmithObjectElement::GetIDatasmithElement() const
```

Явное объявление · строки 45–45

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-195622"></a>

## UDatasmithKeyValueProperty::GetPropertyType

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 59 · prototype

```
EDatasmithKeyValuePropertyType UDatasmithKeyValueProperty::GetPropertyType() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194948)

Комментарий исходника

```
Get the type of this property
```

<a id="sym-195623"></a>

## UDatasmithKeyValueProperty::SetPropertyType

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 63 · prototype

```
void UDatasmithKeyValueProperty::SetPropertyType(EDatasmithKeyValuePropertyType InType)
```

[Разбор связанной реализации](symbols-0195.md#sym-194949)

Комментарий исходника

```
Set the type of this property
```

<a id="sym-195624"></a>

## UDatasmithKeyValueProperty::GetValue

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 67 · prototype

```
FString UDatasmithKeyValueProperty::GetValue() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194950)

Комментарий исходника

```
Get the value of this property
```

<a id="sym-195625"></a>

## UDatasmithKeyValueProperty::SetValue

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 71 · prototype

```
void UDatasmithKeyValueProperty::SetValue(const FString & Value)
```

[Разбор связанной реализации](symbols-0195.md#sym-194951)

Комментарий исходника

```
Sets the value of this property
```

<a id="sym-195626"></a>

## UDatasmithKeyValueProperty::GetDatasmithKeyValueProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 74 · function

```
TWeakPtr<IDatasmithKeyValueProperty> UDatasmithKeyValueProperty::GetDatasmithKeyValueProperty() const
```

AST · строки 74–74

```
74 Возвращает KeyValueProperty
```

<a id="sym-195627"></a>

## UDatasmithKeyValueProperty::SetDatasmithKeyValueProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 75 · function

```
void UDatasmithKeyValueProperty::SetDatasmithKeyValueProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InElement)
```

Выполняет присваивание KeyValueProperty из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в KeyValueProperty значение InElement
```

<a id="sym-195628"></a>

## UDatasmithKeyValueProperty::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 78 · prototype

```
bool UDatasmithKeyValueProperty::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194952)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195629"></a>

## UDatasmithKeyValueProperty::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 81 · function

```
TWeakPtr<IDatasmithElement> UDatasmithKeyValueProperty::GetIDatasmithElement() const
```

AST · строки 81–81

```
81 Возвращает KeyValueProperty
```

<a id="sym-195630"></a>

## UDatasmithActorElement::GetTranslation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 98 · prototype

```
FVector UDatasmithActorElement::GetTranslation() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194832)

Комментарий исходника

```
Get absolute translation of this entity
```

<a id="sym-195631"></a>

## UDatasmithActorElement::SetTranslation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 102 · prototype

```
void UDatasmithActorElement::SetTranslation(FVector Value)
```

[Разбор связанной реализации](symbols-0195.md#sym-194833)

Комментарий исходника

```
Set absolute translation of this entity
```

<a id="sym-195632"></a>

## UDatasmithActorElement::GetScale

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 106 · prototype

```
FVector UDatasmithActorElement::GetScale() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194834)

Комментарий исходника

```
Get absolute scale of this entity
```

<a id="sym-195633"></a>

## UDatasmithActorElement::SetScale

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 110 · prototype

```
void UDatasmithActorElement::SetScale(FVector Value)
```

[Разбор связанной реализации](symbols-0195.md#sym-194835)

Комментарий исходника

```
Set absolute scale of this entity
```

<a id="sym-195634"></a>

## UDatasmithActorElement::GetRotation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 114 · prototype

```
FQuat UDatasmithActorElement::GetRotation() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194836)

Комментарий исходника

```
Get rotation (in quaternion format) of this entity
```

<a id="sym-195635"></a>

## UDatasmithActorElement::SetRotation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 118 · prototype

```
void UDatasmithActorElement::SetRotation(FQuat Value)
```

[Разбор связанной реализации](symbols-0195.md#sym-194837)

Комментарий исходника

```
Set rotation (in quaternion format) of this entity
```

<a id="sym-195636"></a>

## UDatasmithActorElement::GetLayer

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 122 · prototype

```
FString UDatasmithActorElement::GetLayer() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194838)

Комментарий исходника

```
Get the the name of the layer that contains this entity
```

<a id="sym-195637"></a>

## UDatasmithActorElement::SetLayer

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 126 · prototype

```
void UDatasmithActorElement::SetLayer(const FString & InLayer)
```

[Разбор связанной реализации](symbols-0195.md#sym-194839)

Комментарий исходника

```
Set the the the layer that contains this entity, layer will be auto-created from its name
```

<a id="sym-195638"></a>

## UDatasmithActorElement::GetTags

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 130 · prototype

```
TArray<FString> UDatasmithActorElement::GetTags() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194840)

Комментарий исходника

```
Get the tags of an Actor element
```

<a id="sym-195639"></a>

## UDatasmithActorElement::SetTags

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 134 · prototype

```
void UDatasmithActorElement::SetTags(const TArray<FString> & InTags)
```

[Разбор связанной реализации](symbols-0195.md#sym-194841)

Комментарий исходника

```
Set the tags of an Actor element
```

<a id="sym-195640"></a>

## UDatasmithActorElement::AddChild

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 138 · prototype

```
void UDatasmithActorElement::AddChild(UDatasmithActorElement * InChild)
```

[Разбор связанной реализации](symbols-0195.md#sym-194842)

Комментарий исходника

```
Adds a child to the Actor Element
```

<a id="sym-195641"></a>

## UDatasmithActorElement::GetChildrenCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 142 · prototype

```
int32 UDatasmithActorElement::GetChildrenCount() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194843)

Комментарий исходника

```
Get the number of children on this actor
```

<a id="sym-195642"></a>

## UDatasmithActorElement::GetChildren

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 146 · prototype

```
TArray<UDatasmithActorElement * > UDatasmithActorElement::GetChildren() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194844)

Комментарий исходника

```
Get the children of the mesh actor. Use AddChild -or- RemoveChild to modify the actor's children
```

<a id="sym-195643"></a>

## UDatasmithActorElement::RemoveChild

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 150 · prototype

```
void UDatasmithActorElement::RemoveChild(UDatasmithActorElement * InChild)
```

[Разбор связанной реализации](symbols-0195.md#sym-194845)

Комментарий исходника

```
Remove a new child from the Actor Element
```

<a id="sym-195644"></a>

## UDatasmithActorElement::GetVisibility

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 154 · prototype

```
bool UDatasmithActorElement::GetVisibility() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194846)

Комментарий исходника

```
Get the actor's visibility
```

<a id="sym-195645"></a>

## UDatasmithActorElement::SetVisibility

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 158 · prototype

```
void UDatasmithActorElement::SetVisibility(bool bInVisibility)
```

[Разбор связанной реализации](symbols-0195.md#sym-194847)

Комментарий исходника

```
Set the actor's visibility
```

<a id="sym-195646"></a>

## UDatasmithActorElement::GetIDatasmithActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 161 · prototype

```
TWeakPtr<IDatasmithActorElement> UDatasmithActorElement::GetIDatasmithActorElement() const
```

Явное объявление · строки 161–161

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-195647"></a>

## UDatasmithMeshElement::GetFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 176 · prototype

```
FString UDatasmithMeshElement::GetFile() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194848)

Комментарий исходника

```
Get the output filename, it can be absolute or relative to the scene file
```

<a id="sym-195648"></a>

## UDatasmithMeshElement::GetBoundingBoxWidth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 180 · prototype

```
float UDatasmithMeshElement::GetBoundingBoxWidth() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194849)

Комментарий исходника

```
Get the bounding box width
```

<a id="sym-195649"></a>

## UDatasmithMeshElement::GetBoundingBoxHeight

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 184 · prototype

```
float UDatasmithMeshElement::GetBoundingBoxHeight() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194850)

Комментарий исходника

```
Get the bounding box height
```

<a id="sym-195650"></a>

## UDatasmithMeshElement::GetBoundingBoxDepth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 188 · prototype

```
float UDatasmithMeshElement::GetBoundingBoxDepth() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194851)

Комментарий исходника

```
Get the bounding box depth
```

<a id="sym-195651"></a>

## UDatasmithMeshElement::GetBoundingBoxSize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 192 · prototype

```
FVector UDatasmithMeshElement::GetBoundingBoxSize() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194852)

Комментарий исходника

```
Get the bounding box represented by a Vector. X is Width, Y is Height, Z is Depth.
```

<a id="sym-195652"></a>

## UDatasmithMeshElement::GetLightMapArea

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 196 · prototype

```
float UDatasmithMeshElement::GetLightMapArea() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194853)

Комментарий исходника

```
Get the total surface area
```

<a id="sym-195653"></a>

## UDatasmithMeshElement::GetLightmapCoordinateIndex

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 200 · prototype

```
int32 UDatasmithMeshElement::GetLightmapCoordinateIndex() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194854)

Комментарий исходника

```
Get the UV channel that will be used for the lightmap
```

<a id="sym-195654"></a>

## UDatasmithMeshElement::SetLightmapCoordinateIndex

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 207 · prototype

```
void UDatasmithMeshElement::SetLightmapCoordinateIndex(int32 UVChannel)
```

[Разбор связанной реализации](symbols-0195.md#sym-194855)

Комментарий исходника

```
Set the UV channel that will be used for the lightmap
Note: If the lightmap coordinate index is something greater than -1 it will make the importer skip the lightmap generation
```

<a id="sym-195655"></a>

## UDatasmithMeshElement::GetLightmapSourceUV

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 211 · prototype

```
int32 UDatasmithMeshElement::GetLightmapSourceUV() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194856)

Комментарий исходника

```
Get the source UV channel that will be used at import to generate the lightmap UVs
```

<a id="sym-195656"></a>

## UDatasmithMeshElement::SetLightmapSourceUV

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 215 · prototype

```
void UDatasmithMeshElement::SetLightmapSourceUV(int32 UVChannel)
```

[Разбор связанной реализации](symbols-0195.md#sym-194857)

Комментарий исходника

```
Set the source UV channel that will be used at import to generate the lightmap UVs
```

<a id="sym-195657"></a>

## UDatasmithMeshElement::SetMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 219 · prototype

```
void UDatasmithMeshElement::SetMaterial(const FString & MaterialName,int32 SlotId)
```

[Разбор связанной реализации](symbols-0195.md#sym-194858)

Комментарий исходника

```
Set the material name to associate with slot SlotId
```

<a id="sym-195658"></a>

## UDatasmithMeshElement::GetMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 223 · prototype

```
FString UDatasmithMeshElement::GetMaterial(int32 SlotId)
```

[Разбор связанной реализации](symbols-0195.md#sym-194859)

Комментарий исходника

```
Get the material name in the material slot SlotId
```

<a id="sym-195659"></a>

## UDatasmithMeshElement::GetDatasmithMeshElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 226 · function

```
TWeakPtr<IDatasmithMeshElement> UDatasmithMeshElement::GetDatasmithMeshElement() const
```

AST · строки 226–226

```
226 Возвращает MeshElement
```

<a id="sym-195660"></a>

## UDatasmithMeshElement::SetDatasmithMeshElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 227 · function

```
void UDatasmithMeshElement::SetDatasmithMeshElement(const TSharedPtr<IDatasmithMeshElement> & InElement)
```

Выполняет присваивание MeshElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–227

```
227 Записывает в MeshElement значение InElement
```

<a id="sym-195661"></a>

## UDatasmithMeshElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 230 · prototype

```
bool UDatasmithMeshElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194860)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195662"></a>

## UDatasmithMeshElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 233 · function

```
TWeakPtr<IDatasmithElement> UDatasmithMeshElement::GetIDatasmithElement() const
```

AST · строки 233–233

```
233 Возвращает MeshElement
```

<a id="sym-195663"></a>

## UDatasmithMeshActorElement::AddMaterialOverride

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 251 · prototype

```
void UDatasmithMeshActorElement::AddMaterialOverride(class UDatasmithMaterialIDElement * Material)
```

[Разбор связанной реализации](symbols-0195.md#sym-194861)

Комментарий исходника

```
Adds a new material to the Actor Element
```

<a id="sym-195664"></a>

## UDatasmithMeshActorElement::GetMaterialOverridesCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 255 · prototype

```
int32 UDatasmithMeshActorElement::GetMaterialOverridesCount() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194862)

Комментарий исходника

```
Get the amount of materials on this mesh
```

<a id="sym-195665"></a>

## UDatasmithMeshActorElement::GetMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 259 · prototype

```
TArray<UDatasmithMaterialIDElement * > UDatasmithMeshActorElement::GetMaterials() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194863)

Комментарий исходника

```
Get the i-th material of this actor
```

<a id="sym-195666"></a>

## UDatasmithMeshActorElement::RemoveMaterialOverride

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 263 · prototype

```
void UDatasmithMeshActorElement::RemoveMaterialOverride(class UDatasmithMaterialIDElement * Material)
```

[Разбор связанной реализации](symbols-0195.md#sym-194864)

Комментарий исходника

```
Get the amount of materials on this mesh
```

<a id="sym-195667"></a>

## UDatasmithMeshActorElement::GetStaticMeshPathName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 267 · prototype

```
FString UDatasmithMeshActorElement::GetStaticMeshPathName() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194865)

Комментарий исходника

```
Get the path name of the StaticMesh associated with the actor
```

<a id="sym-195668"></a>

## UDatasmithMeshActorElement::SetStaticMeshPathName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 274 · prototype

```
void UDatasmithMeshActorElement::SetStaticMeshPathName(const FString & InStaticMeshName)
```

[Разбор связанной реализации](symbols-0195.md#sym-194866)

Комментарий исходника

```
Set the path name of the StaticMesh that the actor is using
It can be either a package path to refer to an existing mesh or a mesh name to refer to a MeshElement in the DatasmithScene
```

<a id="sym-195669"></a>

## UDatasmithMeshActorElement::IsStaticMeshPathRelative

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 276 · prototype

```
bool UDatasmithMeshActorElement::IsStaticMeshPathRelative() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194868)

<a id="sym-195670"></a>

## UDatasmithMeshActorElement::GetMeshElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 280 · prototype

```
UDatasmithMeshElement * UDatasmithMeshActorElement::GetMeshElement()
```

[Разбор связанной реализации](symbols-0195.md#sym-194867)

Комментарий исходника

```
Get the Datasmith MeshElement associated with the actor. The Mesh can be a direct reference to an Unreal Mesh. If it's the case it will return an invalid MeshElement.
```

<a id="sym-195671"></a>

## UDatasmithMeshActorElement::GetBoundingBoxSize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 288 · prototype

```
FVector UDatasmithMeshActorElement::GetBoundingBoxSize() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194869)

Комментарий исходника

```
Get the Bounding Box of the Actor as a Vector. X is Width, Y is Height, Z is Depth.
The value will are taken from the MeshElement and are factored by the Actor Scale.
Bounding Box size can only be calculated if the Mesh can be found.
```

<a id="sym-195672"></a>

## UDatasmithMeshActorElement::GetDatasmithMeshActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 291 · function

```
TWeakPtr<IDatasmithMeshActorElement> UDatasmithMeshActorElement::GetDatasmithMeshActorElement() const
```

AST · строки 291–291

```
291 Возвращает MeshActorElemement
```

<a id="sym-195673"></a>

## UDatasmithMeshActorElement::SetDatasmithMeshActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 292 · function

```
void UDatasmithMeshActorElement::SetDatasmithMeshActorElement(const TSharedPtr<IDatasmithMeshActorElement> & InElement)
```

Выполняет присваивание MeshActorElemement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–292

```
292 Записывает в MeshActorElemement значение InElement
```

<a id="sym-195674"></a>

## UDatasmithMeshActorElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 295 · prototype

```
bool UDatasmithMeshActorElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194870)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195675"></a>

## UDatasmithMeshActorElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 297 · function

```
TWeakPtr<IDatasmithElement> UDatasmithMeshActorElement::GetIDatasmithElement() const
```

AST · строки 297–297

```
297 Возвращает MeshActorElemement
```

<a id="sym-195676"></a>

## UDatasmithMeshActorElement::GetIDatasmithActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 298 · function

```
TWeakPtr<IDatasmithActorElement> UDatasmithMeshActorElement::GetIDatasmithActorElement() const
```

AST · строки 298–298

```
298 Возвращает MeshActorElemement
```

<a id="sym-195677"></a>

## UDatasmithLightActorElement::IsEnabled

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 316 · prototype

```
bool UDatasmithLightActorElement::IsEnabled() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194871)

Комментарий исходника

```
Return true on light enabled, false otherwise
```

<a id="sym-195678"></a>

## UDatasmithLightActorElement::SetEnabled

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 320 · prototype

```
void UDatasmithLightActorElement::SetEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0195.md#sym-194872)

Комментарий исходника

```
Set enable property of the light
```

<a id="sym-195679"></a>

## UDatasmithLightActorElement::GetIntensity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 324 · prototype

```
float UDatasmithLightActorElement::GetIntensity() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194873)

Комментарий исходника

```
Get light intensity
```

<a id="sym-195680"></a>

## UDatasmithLightActorElement::SetIntensity

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 328 · prototype

```
void UDatasmithLightActorElement::SetIntensity(float Intensity)
```

[Разбор связанной реализации](symbols-0195.md#sym-194874)

Комментарий исходника

```
Set light intensity
```

<a id="sym-195681"></a>

## UDatasmithLightActorElement::GetColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 332 · prototype

```
FLinearColor UDatasmithLightActorElement::GetColor() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194875)

Комментарий исходника

```
Get light color on linear mode
```

<a id="sym-195682"></a>

## UDatasmithLightActorElement::SetColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 336 · prototype

```
void UDatasmithLightActorElement::SetColor(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0195.md#sym-194876)

Комментарий исходника

```
Set light color on linear mode
```

<a id="sym-195683"></a>

## UDatasmithLightActorElement::GetTemperature

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 340 · prototype

```
float UDatasmithLightActorElement::GetTemperature() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194877)

Комментарий исходника

```
Get the light temperature in Kelvin
```

<a id="sym-195684"></a>

## UDatasmithLightActorElement::SetTemperature

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 344 · prototype

```
void UDatasmithLightActorElement::SetTemperature(float Temperature)
```

[Разбор связанной реализации](symbols-0195.md#sym-194878)

Комментарий исходника

```
Set the light temperature in Kelvin
```

<a id="sym-195685"></a>

## UDatasmithLightActorElement::GetUseTemperature

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 348 · prototype

```
bool UDatasmithLightActorElement::GetUseTemperature() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194879)

Комментарий исходника

```
Get if the light color is controlled by temperature
```

<a id="sym-195686"></a>

## UDatasmithLightActorElement::SetUseTemperature

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 352 · prototype

```
void UDatasmithLightActorElement::SetUseTemperature(bool bUseTemperature)
```

[Разбор связанной реализации](symbols-0195.md#sym-194880)

Комментарий исходника

```
Set if the light color is controlled by temperature
```

<a id="sym-195687"></a>

## UDatasmithLightActorElement::GetIesFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 356 · prototype

```
FString UDatasmithLightActorElement::GetIesFile() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194881)

Комментарий исходника

```
Get the path of the Ies definition file
```

<a id="sym-195688"></a>

## UDatasmithLightActorElement::SetIesFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 360 · prototype

```
void UDatasmithLightActorElement::SetIesFile(const FString & IesFile)
```

[Разбор связанной реализации](symbols-0195.md#sym-194882)

Комментарий исходника

```
Set the path of the Ies definition file
```

<a id="sym-195689"></a>

## UDatasmithLightActorElement::GetUseIes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 364 · prototype

```
bool UDatasmithLightActorElement::GetUseIes() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194883)

Комментарий исходника

```
Set if this light is controlled by Ies definition file
```

<a id="sym-195690"></a>

## UDatasmithLightActorElement::SetUseIes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 368 · prototype

```
void UDatasmithLightActorElement::SetUseIes(bool bUseIes)
```

[Разбор связанной реализации](symbols-0195.md#sym-194884)

Комментарий исходника

```
Get if this light is controlled by Ies definition file
```

<a id="sym-195691"></a>

## UDatasmithLightActorElement::GetIesBrightnessScale

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 372 · prototype

```
float UDatasmithLightActorElement::GetIesBrightnessScale() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194885)

Комментарий исходника

```
Get the Ies brightness multiplier
```

<a id="sym-195692"></a>

## UDatasmithLightActorElement::SetIesBrightnessScale

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 376 · prototype

```
void UDatasmithLightActorElement::SetIesBrightnessScale(float IesBrightnessScale)
```

[Разбор связанной реализации](symbols-0195.md#sym-194886)

Комментарий исходника

```
Set the Ies brightness multiplier
```

<a id="sym-195693"></a>

## UDatasmithLightActorElement::GetUseIesBrightness

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 380 · prototype

```
bool UDatasmithLightActorElement::GetUseIesBrightness() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194887)

Комментарий исходника

```
Get if the emissive amount of the ies is controlled by the brightness scale
```

<a id="sym-195694"></a>

## UDatasmithLightActorElement::SetUseIesBrightness

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 384 · prototype

```
void UDatasmithLightActorElement::SetUseIesBrightness(bool bUseIesBrightness)
```

[Разбор связанной реализации](symbols-0195.md#sym-194888)

Комментарий исходника

```
Set if the emissive amount of the ies is controlled by the brightness scale
```

<a id="sym-195695"></a>

## UDatasmithLightActorElement::GetDatasmithLightActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 387 · function

```
TWeakPtr<IDatasmithLightActorElement> UDatasmithLightActorElement::GetDatasmithLightActorElement() const
```

AST · строки 387–387

```
387 Возвращает LightActorElement
```

<a id="sym-195696"></a>

## UDatasmithLightActorElement::SetDatasmithLightActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 388 · function

```
void UDatasmithLightActorElement::SetDatasmithLightActorElement(const TSharedPtr<IDatasmithLightActorElement> & InElement)
```

Выполняет присваивание LightActorElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–388

```
388 Записывает в LightActorElement значение InElement
```

<a id="sym-195697"></a>

## UDatasmithLightActorElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 391 · prototype

```
bool UDatasmithLightActorElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194889)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195698"></a>

## UDatasmithLightActorElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 393 · function

```
TWeakPtr<IDatasmithElement> UDatasmithLightActorElement::GetIDatasmithElement() const
```

AST · строки 393–393

```
393 Возвращает LightActorElement
```

<a id="sym-195699"></a>

## UDatasmithLightActorElement::GetIDatasmithActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 394 · function

```
TWeakPtr<IDatasmithActorElement> UDatasmithLightActorElement::GetIDatasmithActorElement() const
```

AST · строки 394–394

```
394 Возвращает LightActorElement
```

<a id="sym-195700"></a>

## UDatasmithCameraActorElement::GetSensorWidth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 412 · prototype

```
float UDatasmithCameraActorElement::GetSensorWidth() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194890)

Комментарий исходника

```
Get camera sensor width in millimeters
```

<a id="sym-195701"></a>

## UDatasmithCameraActorElement::SetSensorWidth

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 416 · prototype

```
void UDatasmithCameraActorElement::SetSensorWidth(float SensorWidth)
```

[Разбор связанной реализации](symbols-0195.md#sym-194891)

Комментарий исходника

```
Set camera sensor width in millimeters
```

<a id="sym-195702"></a>

## UDatasmithCameraActorElement::GetSensorAspectRatio

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 420 · prototype

```
float UDatasmithCameraActorElement::GetSensorAspectRatio() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194892)

Комментарий исходника

```
Get framebuffer aspect ratio (width/height)
```

<a id="sym-195703"></a>

## UDatasmithCameraActorElement::SetSensorAspectRatio

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 424 · prototype

```
void UDatasmithCameraActorElement::SetSensorAspectRatio(float SensorAspectRatio)
```

[Разбор связанной реализации](symbols-0195.md#sym-194893)

Комментарий исходника

```
Set framebuffer aspect ratio (width/height)
```

<a id="sym-195704"></a>

## UDatasmithCameraActorElement::GetFocusDistance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 428 · prototype

```
float UDatasmithCameraActorElement::GetFocusDistance() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194894)

Комментарий исходника

```
Get camera focus distance in centimeters
```

<a id="sym-195705"></a>

## UDatasmithCameraActorElement::SetFocusDistance

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 432 · prototype

```
void UDatasmithCameraActorElement::SetFocusDistance(float FocusDistance)
```

[Разбор связанной реализации](symbols-0195.md#sym-194895)

Комментарий исходника

```
Set camera focus distance in centimeters
```

<a id="sym-195706"></a>

## UDatasmithCameraActorElement::GetFStop

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 436 · prototype

```
float UDatasmithCameraActorElement::GetFStop() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194896)

Комментарий исходника

```
Get camera FStop also known as FNumber
```

<a id="sym-195707"></a>

## UDatasmithCameraActorElement::SetFStop

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 440 · prototype

```
void UDatasmithCameraActorElement::SetFStop(float FStop)
```

[Разбор связанной реализации](symbols-0195.md#sym-194897)

Комментарий исходника

```
Set camera FStop also known as FNumber
```

<a id="sym-195708"></a>

## UDatasmithCameraActorElement::GetFocalLength

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 444 · prototype

```
float UDatasmithCameraActorElement::GetFocalLength() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194898)

Комментарий исходника

```
Get camera focal length in millimeters
```

<a id="sym-195709"></a>

## UDatasmithCameraActorElement::SetFocalLength

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 448 · prototype

```
void UDatasmithCameraActorElement::SetFocalLength(float FocalLength)
```

[Разбор связанной реализации](symbols-0195.md#sym-194899)

Комментарий исходника

```
Set camera focal length in millimeters
```

<a id="sym-195710"></a>

## UDatasmithCameraActorElement::GetPostProcess

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 452 · prototype

```
UDatasmithPostProcessElement * UDatasmithCameraActorElement::GetPostProcess()
```

[Разбор связанной реализации](symbols-0195.md#sym-194915)

Комментарий исходника

```
Get camera's postprocess
```

<a id="sym-195711"></a>

## UDatasmithCameraActorElement::GetLookAtActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 456 · prototype

```
FString UDatasmithCameraActorElement::GetLookAtActor() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194900)

Комментарий исходника

```
Get camera look at actor name
```

<a id="sym-195712"></a>

## UDatasmithCameraActorElement::SetLookAtActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 460 · prototype

```
void UDatasmithCameraActorElement::SetLookAtActor(const FString & ActorPathName)
```

[Разбор связанной реализации](symbols-0195.md#sym-194901)

Комментарий исходника

```
Set camera look at actor name
```

<a id="sym-195713"></a>

## UDatasmithCameraActorElement::GetLookAtAllowRoll

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 464 · prototype

```
bool UDatasmithCameraActorElement::GetLookAtAllowRoll() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194902)

Комментарий исходника

```
Get camera look at allow roll state
```

<a id="sym-195714"></a>

## UDatasmithCameraActorElement::SetLookAtAllowRoll

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 468 · prototype

```
void UDatasmithCameraActorElement::SetLookAtAllowRoll(bool bAllow)
```

[Разбор связанной реализации](symbols-0195.md#sym-194903)

Комментарий исходника

```
Set camera look at allow roll state
```

<a id="sym-195715"></a>

## UDatasmithCameraActorElement::GetDatasmithCameraActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 471 · function

```
TWeakPtr<IDatasmithCameraActorElement> UDatasmithCameraActorElement::GetDatasmithCameraActorElement() const
```

AST · строки 471–471

```
471 Возвращает CameraActorElement
```

<a id="sym-195716"></a>

## UDatasmithCameraActorElement::SetDatasmithCameraActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 472 · function

```
void UDatasmithCameraActorElement::SetDatasmithCameraActorElement(const TSharedPtr<IDatasmithCameraActorElement> & InElement)
```

Выполняет присваивание CameraActorElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 472–472

```
472 Записывает в CameraActorElement значение InElement
```

<a id="sym-195717"></a>

## UDatasmithCameraActorElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 475 · prototype

```
bool UDatasmithCameraActorElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194916)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195718"></a>

## UDatasmithCameraActorElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 477 · function

```
TWeakPtr<IDatasmithElement> UDatasmithCameraActorElement::GetIDatasmithElement() const
```

AST · строки 477–477

```
477 Возвращает CameraActorElement
```

<a id="sym-195719"></a>

## UDatasmithCameraActorElement::GetIDatasmithActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 478 · function

```
TWeakPtr<IDatasmithActorElement> UDatasmithCameraActorElement::GetIDatasmithActorElement() const
```

AST · строки 478–478

```
478 Возвращает CameraActorElement
```

<a id="sym-195720"></a>

## UDatasmithCustomActorElement::GetClassOrPathName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 495 · prototype

```
FString UDatasmithCustomActorElement::GetClassOrPathName() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194904)

Комментарий исходника

```
The blueprint to instantiate.
```

<a id="sym-195721"></a>

## UDatasmithCustomActorElement::SetClassOrPathName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 498 · prototype

```
void UDatasmithCustomActorElement::SetClassOrPathName(const FString & InPathName)
```

[Разбор связанной реализации](symbols-0195.md#sym-194905)

<a id="sym-195722"></a>

## UDatasmithCustomActorElement::GetPropertiesCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 502 · prototype

```
int32 UDatasmithCustomActorElement::GetPropertiesCount() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194906)

Комментарий исходника

```
Get the total amount of properties in this blueprint actor
```

<a id="sym-195723"></a>

## UDatasmithCustomActorElement::GetProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 506 · prototype

```
UDatasmithKeyValueProperty * UDatasmithCustomActorElement::GetProperty(int32 i)
```

[Разбор связанной реализации](symbols-0195.md#sym-194907)

Комментарий исходника

```
Get the property i-th of this blueprint actor
```

<a id="sym-195724"></a>

## UDatasmithCustomActorElement::GetPropertyByName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 510 · prototype

```
UDatasmithKeyValueProperty * UDatasmithCustomActorElement::GetPropertyByName(const FString & InName)
```

[Разбор связанной реализации](symbols-0195.md#sym-194908)

Комментарий исходника

```
Get a property by its name if it exists
```

<a id="sym-195725"></a>

## UDatasmithCustomActorElement::AddProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 514 · prototype

```
void UDatasmithCustomActorElement::AddProperty(UDatasmithKeyValueProperty * Property)
```

[Разбор связанной реализации](symbols-0195.md#sym-194909)

Комментарий исходника

```
Add a property to this blueprint actor
```

<a id="sym-195726"></a>

## UDatasmithCustomActorElement::RemoveProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 518 · prototype

```
void UDatasmithCustomActorElement::RemoveProperty(UDatasmithKeyValueProperty * Property)
```

[Разбор связанной реализации](symbols-0195.md#sym-194910)

Комментарий исходника

```
Removes a property from this blueprint actor, doesn't preserve ordering
```

<a id="sym-195727"></a>

## UDatasmithCustomActorElement::GetDatasmithCustomActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 521 · function

```
TWeakPtr<IDatasmithCustomActorElement> UDatasmithCustomActorElement::GetDatasmithCustomActorElement() const
```

AST · строки 521–521

```
521 Возвращает CustomActorElement
```

<a id="sym-195728"></a>

## UDatasmithCustomActorElement::SetDatasmithCustomActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 522 · function

```
void UDatasmithCustomActorElement::SetDatasmithCustomActorElement(const TSharedPtr<IDatasmithCustomActorElement> & InElement)
```

Выполняет присваивание CustomActorElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 522–522

```
522 Записывает в CustomActorElement значение InElement
```

<a id="sym-195729"></a>

## UDatasmithCustomActorElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 525 · prototype

```
bool UDatasmithCustomActorElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194911)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195730"></a>

## UDatasmithCustomActorElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 526 · prototype

```
bool UDatasmithCustomActorElement::IsElementValid(const TWeakPtr<IDatasmithKeyValueProperty> & Element) const
```

[Разбор связанной реализации](symbols-0195.md#sym-194912)

<a id="sym-195731"></a>

## UDatasmithCustomActorElement::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 528 · prototype

```
UDatasmithKeyValueProperty * UDatasmithCustomActorElement::FindOrAddElement(const TSharedPtr<IDatasmithKeyValueProperty> & InElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194913)

<a id="sym-195732"></a>

## UDatasmithCustomActorElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 531 · function

```
TWeakPtr<IDatasmithElement> UDatasmithCustomActorElement::GetIDatasmithElement() const
```

AST · строки 531–531

```
531 Возвращает CustomActorElement
```

<a id="sym-195733"></a>

## UDatasmithCustomActorElement::GetIDatasmithActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 532 · function

```
TWeakPtr<IDatasmithActorElement> UDatasmithCustomActorElement::GetIDatasmithActorElement() const
```

AST · строки 532–532

```
532 Возвращает CustomActorElement
```

<a id="sym-195734"></a>

## UDatasmithBaseMaterialElement::GetDatasmithBaseMaterialElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 549 · function

```
TWeakPtr<IDatasmithBaseMaterialElement> UDatasmithBaseMaterialElement::GetDatasmithBaseMaterialElement() const
```

AST · строки 549–549

```
549 Возвращает BaseMaterialElemement
```

<a id="sym-195735"></a>

## UDatasmithBaseMaterialElement::SetDatasmithBaseMaterialElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 550 · function

```
void UDatasmithBaseMaterialElement::SetDatasmithBaseMaterialElement(const TSharedPtr<IDatasmithBaseMaterialElement> & InElement)
```

Выполняет присваивание BaseMaterialElemement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–550

```
550 Записывает в BaseMaterialElemement значение InElement
```

<a id="sym-195736"></a>

## UDatasmithBaseMaterialElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 553 · prototype

```
bool UDatasmithBaseMaterialElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194917)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195737"></a>

## UDatasmithBaseMaterialElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 556 · function

```
TWeakPtr<IDatasmithElement> UDatasmithBaseMaterialElement::GetIDatasmithElement() const
```

AST · строки 556–556

```
556 Возвращает BaseMaterialElemement
```

<a id="sym-195738"></a>

## UDatasmithMaterialIDElement::GetId

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 572 · prototype

```
int32 UDatasmithMaterialIDElement::GetId() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194918)

<a id="sym-195739"></a>

## UDatasmithMaterialIDElement::GetDatasmithMaterialIDElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 575 · function

```
TWeakPtr<IDatasmithMaterialIDElement> UDatasmithMaterialIDElement::GetDatasmithMaterialIDElement() const
```

AST · строки 575–575

```
575 Возвращает MaterialElemement
```

<a id="sym-195740"></a>

## UDatasmithMaterialIDElement::SetDatasmithMaterialIDElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 576 · function

```
void UDatasmithMaterialIDElement::SetDatasmithMaterialIDElement(const TSharedPtr<IDatasmithMaterialIDElement> & InElement)
```

Выполняет присваивание MaterialElemement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 576–576

```
576 Записывает в MaterialElemement значение InElement
```

<a id="sym-195741"></a>

## UDatasmithMaterialIDElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 579 · prototype

```
bool UDatasmithMaterialIDElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194919)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195742"></a>

## UDatasmithMaterialIDElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 582 · function

```
TWeakPtr<IDatasmithElement> UDatasmithMaterialIDElement::GetIDatasmithElement() const
```

AST · строки 582–582

```
582 Возвращает MaterialElemement
```

<a id="sym-195743"></a>

## UDatasmithPostProcessElement::GetTemperature

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 600 · prototype

```
float UDatasmithPostProcessElement::GetTemperature() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194920)

Комментарий исходника

```
Get color filter temperature in Kelvin
```

<a id="sym-195744"></a>

## UDatasmithPostProcessElement::SetTemperature

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 604 · prototype

```
void UDatasmithPostProcessElement::SetTemperature(float Temperature)
```

[Разбор связанной реализации](symbols-0195.md#sym-194921)

Комментарий исходника

```
Set color filter temperature in Kelvin
```

<a id="sym-195745"></a>

## UDatasmithPostProcessElement::GetColorFilter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 608 · prototype

```
FLinearColor UDatasmithPostProcessElement::GetColorFilter() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194922)

Комментарий исходника

```
Set color filter in linear color scale
```

<a id="sym-195746"></a>

## UDatasmithPostProcessElement::SetColorFilter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 612 · prototype

```
void UDatasmithPostProcessElement::SetColorFilter(FLinearColor ColorFilter)
```

[Разбор связанной реализации](symbols-0195.md#sym-194923)

Комментарий исходника

```
Get color filter in linear color scale
```

<a id="sym-195747"></a>

## UDatasmithPostProcessElement::GetVignette

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 616 · prototype

```
float UDatasmithPostProcessElement::GetVignette() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194924)

Комментарий исходника

```
Get vignette amount
```

<a id="sym-195748"></a>

## UDatasmithPostProcessElement::SetVignette

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 620 · prototype

```
void UDatasmithPostProcessElement::SetVignette(float Vignette)
```

[Разбор связанной реализации](symbols-0195.md#sym-194925)

Комментарий исходника

```
Set vignette amount
```

<a id="sym-195749"></a>

## UDatasmithPostProcessElement::GetDof

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 624 · prototype

```
float UDatasmithPostProcessElement::GetDof() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194926)

Комментарий исходника

```
Get depth of field multiplier
```

<a id="sym-195750"></a>

## UDatasmithPostProcessElement::SetDof

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 628 · prototype

```
void UDatasmithPostProcessElement::SetDof(float Dof)
```

[Разбор связанной реализации](symbols-0195.md#sym-194927)

Комментарий исходника

```
Set depth of field multiplier
```

<a id="sym-195751"></a>

## UDatasmithPostProcessElement::GetMotionBlur

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 632 · prototype

```
float UDatasmithPostProcessElement::GetMotionBlur() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194928)

Комментарий исходника

```
Get motion blur multiplier
```

<a id="sym-195752"></a>

## UDatasmithPostProcessElement::SetMotionBlur

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 636 · prototype

```
void UDatasmithPostProcessElement::SetMotionBlur(float MotionBlur)
```

[Разбор связанной реализации](symbols-0195.md#sym-194929)

Комментарий исходника

```
Set motion blur multiplier
```

<a id="sym-195753"></a>

## UDatasmithPostProcessElement::GetSaturation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 640 · prototype

```
float UDatasmithPostProcessElement::GetSaturation() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194930)

Комментарий исходника

```
Get color saturation
```

<a id="sym-195754"></a>

## UDatasmithPostProcessElement::SetSaturation

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 644 · prototype

```
void UDatasmithPostProcessElement::SetSaturation(float Saturation)
```

[Разбор связанной реализации](symbols-0195.md#sym-194931)

Комментарий исходника

```
Set color saturation
```

<a id="sym-195755"></a>

## UDatasmithPostProcessElement::GetCameraISO

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 648 · prototype

```
float UDatasmithPostProcessElement::GetCameraISO() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194932)

Комментарий исходника

```
Get camera ISO
```

<a id="sym-195756"></a>

## UDatasmithPostProcessElement::SetCameraISO

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 652 · prototype

```
void UDatasmithPostProcessElement::SetCameraISO(float CameraISO)
```

[Разбор связанной реализации](symbols-0195.md#sym-194933)

Комментарий исходника

```
Set camera ISO
```

<a id="sym-195757"></a>

## UDatasmithPostProcessElement::GetCameraShutterSpeed

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 656 · prototype

```
float UDatasmithPostProcessElement::GetCameraShutterSpeed() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194934)

Комментарий исходника

```
Get camera shutter speed in 1/seconds (ie: 60 = 1/60s)
```

<a id="sym-195758"></a>

## UDatasmithPostProcessElement::SetCameraShutterSpeed

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 660 · prototype

```
void UDatasmithPostProcessElement::SetCameraShutterSpeed(float CameraShutterSpeed)
```

[Разбор связанной реализации](symbols-0195.md#sym-194935)

Комментарий исходника

```
Set camera shutter speed in 1/seconds (ie: 60 = 1/60s)
```

<a id="sym-195759"></a>

## UDatasmithPostProcessElement::GetDatasmithPostProcessElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 663 · function

```
TWeakPtr<IDatasmithPostProcessElement> UDatasmithPostProcessElement::GetDatasmithPostProcessElement() const
```

AST · строки 663–663

```
663 Возвращает PostProcessElemement
```

<a id="sym-195760"></a>

## UDatasmithPostProcessElement::SetDatasmithPostProcessElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 664 · function

```
void UDatasmithPostProcessElement::SetDatasmithPostProcessElement(const TSharedPtr<IDatasmithPostProcessElement> & InElement)
```

Выполняет присваивание PostProcessElemement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 664–664

```
664 Записывает в PostProcessElemement значение InElement
```

<a id="sym-195761"></a>

## UDatasmithPostProcessElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 667 · prototype

```
bool UDatasmithPostProcessElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194936)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195762"></a>

## UDatasmithPostProcessElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 670 · function

```
TWeakPtr<IDatasmithElement> UDatasmithPostProcessElement::GetIDatasmithElement() const
```

AST · строки 670–670

```
670 Возвращает PostProcessElemement
```

<a id="sym-195763"></a>

## UDatasmithTextureElement::GetFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 688 · prototype

```
FString UDatasmithTextureElement::GetFile() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194937)

Комментарий исходника

```
Get texture filename
```

<a id="sym-195764"></a>

## UDatasmithTextureElement::SetFile

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 692 · prototype

```
void UDatasmithTextureElement::SetFile(const FString & File)
```

[Разбор связанной реализации](symbols-0195.md#sym-194938)

Комментарий исходника

```
Set texture filename
```

<a id="sym-195765"></a>

## UDatasmithTextureElement::GetTextureMode

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 696 · prototype

```
EDatasmithTextureMode UDatasmithTextureElement::GetTextureMode() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194939)

Комментарий исходника

```
Get texture usage
```

<a id="sym-195766"></a>

## UDatasmithTextureElement::SetTextureMode

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 700 · prototype

```
void UDatasmithTextureElement::SetTextureMode(EDatasmithTextureMode Mode)
```

[Разбор связанной реализации](symbols-0195.md#sym-194940)

Комментарий исходника

```
Set texture usage
```

<a id="sym-195767"></a>

## UDatasmithTextureElement::GetAllowResize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 704 · prototype

```
bool UDatasmithTextureElement::GetAllowResize() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194941)

Комментарий исходника

```
Get allow texture resizing
```

<a id="sym-195768"></a>

## UDatasmithTextureElement::SetAllowResize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 708 · prototype

```
void UDatasmithTextureElement::SetAllowResize(bool bAllowResize)
```

[Разбор связанной реализации](symbols-0195.md#sym-194942)

Комментарий исходника

```
Set allow texture resizing
```

<a id="sym-195769"></a>

## UDatasmithTextureElement::GetRGBCurve

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 712 · prototype

```
float UDatasmithTextureElement::GetRGBCurve() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194943)

Комментарий исходника

```
Get texture gamma <= 0 for auto
```

<a id="sym-195770"></a>

## UDatasmithTextureElement::SetRGBCurve

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 716 · prototype

```
void UDatasmithTextureElement::SetRGBCurve(float InRGBCurve)
```

[Разбор связанной реализации](symbols-0195.md#sym-194944)

Комментарий исходника

```
Set texture gamma <= 0 for auto
```

<a id="sym-195771"></a>

## UDatasmithTextureElement::GetColorSpace

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 720 · prototype

```
EDatasmithColorSpace UDatasmithTextureElement::GetColorSpace() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194945)

Комментарий исходника

```
Gets the color space of the texture
```

<a id="sym-195772"></a>

## UDatasmithTextureElement::SetColorSpace

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 724 · prototype

```
void UDatasmithTextureElement::SetColorSpace(EDatasmithColorSpace Option)
```

[Разбор связанной реализации](symbols-0195.md#sym-194946)

Комментарий исходника

```
Sets the color space of the texture
```

<a id="sym-195773"></a>

## UDatasmithTextureElement::GetDatasmithTextureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 727 · function

```
TWeakPtr<IDatasmithTextureElement> UDatasmithTextureElement::GetDatasmithTextureElement() const
```

AST · строки 727–727

```
727 Возвращает TextureElemement
```

<a id="sym-195774"></a>

## UDatasmithTextureElement::SetDatasmithTextureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 728 · function

```
void UDatasmithTextureElement::SetDatasmithTextureElement(const TSharedPtr<IDatasmithTextureElement> & InElement)
```

Выполняет присваивание TextureElemement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 728–728

```
728 Записывает в TextureElemement значение InElement
```

<a id="sym-195775"></a>

## UDatasmithTextureElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 731 · prototype

```
bool UDatasmithTextureElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194947)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195776"></a>

## UDatasmithTextureElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 734 · function

```
TWeakPtr<IDatasmithElement> UDatasmithTextureElement::GetIDatasmithElement() const
```

AST · строки 734–734

```
734 Возвращает TextureElemement
```

<a id="sym-195777"></a>

## UDatasmithMetaDataElement::GetPropertiesCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 750 · prototype

```
int32 UDatasmithMetaDataElement::GetPropertiesCount() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194953)

<a id="sym-195778"></a>

## UDatasmithMetaDataElement::GetProperty

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 754 · prototype

```
UDatasmithKeyValueProperty * UDatasmithMetaDataElement::GetProperty(int32 i)
```

[Разбор связанной реализации](symbols-0195.md#sym-194954)

Комментарий исходника

```
Get the property i-th of this meta data
```

<a id="sym-195779"></a>

## UDatasmithMetaDataElement::GetPropertyByName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 758 · prototype

```
UDatasmithKeyValueProperty * UDatasmithMetaDataElement::GetPropertyByName(const FString & InName)
```

[Разбор связанной реализации](symbols-0195.md#sym-194955)

Комментарий исходника

```
Get a property by its name if it exists
```

<a id="sym-195780"></a>

## UDatasmithMetaDataElement::GetAssociatedElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 762 · prototype

```
UDatasmithObjectElement * UDatasmithMetaDataElement::GetAssociatedElement() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194956)

Комментарий исходника

```
Get the element that is associated with this meta data
```

<a id="sym-195781"></a>

## UDatasmithMetaDataElement::GetProperties

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 766 · prototype

```
void UDatasmithMetaDataElement::GetProperties(TArray<FString> & OutKeys,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-0195.md#sym-194957)

Комментарий исходника

```
Get this metadata element properties as a map of keys and values
```

<a id="sym-195782"></a>

## UDatasmithMetaDataElement::GetDatasmithMetaDataElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 769 · function

```
TWeakPtr<IDatasmithMetaDataElement> UDatasmithMetaDataElement::GetDatasmithMetaDataElement() const
```

AST · строки 769–769

```
769 Возвращает MetaDataElement
```

<a id="sym-195783"></a>

## UDatasmithMetaDataElement::SetDatasmithMetaDataElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 770 · function

```
void UDatasmithMetaDataElement::SetDatasmithMetaDataElement(const TSharedPtr<IDatasmithMetaDataElement> & InElement)
```

Выполняет присваивание MetaDataElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 770–770

```
770 Записывает в MetaDataElement значение InElement
```

<a id="sym-195784"></a>

## UDatasmithMetaDataElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 773 · prototype

```
bool UDatasmithMetaDataElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194958)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195785"></a>

## UDatasmithMetaDataElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 774 · prototype

```
bool UDatasmithMetaDataElement::IsElementValid(const TWeakPtr<IDatasmithKeyValueProperty> & Element) const
```

[Разбор связанной реализации](symbols-0195.md#sym-194959)

<a id="sym-195786"></a>

## UDatasmithMetaDataElement::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 776 · prototype

```
UDatasmithKeyValueProperty * UDatasmithMetaDataElement::FindOrAddElement(const TSharedPtr<IDatasmithKeyValueProperty> & InElement)
```

[Разбор связанной реализации](symbols-0195.md#sym-194960)

<a id="sym-195787"></a>

## UDatasmithMetaDataElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 779 · function

```
TWeakPtr<IDatasmithElement> UDatasmithMetaDataElement::GetIDatasmithElement() const
```

AST · строки 779–779

```
779 Возвращает MetaDataElement
```

<a id="sym-195788"></a>

## UDatasmithBasePropertyCaptureElement::SetPropertyPath

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 798 · prototype

```
void UDatasmithBasePropertyCaptureElement::SetPropertyPath(const FString & Path) const
```

[Разбор связанной реализации](symbols-0195.md#sym-194962)

Комментарий исходника

```
Sets the path used when attempting to capture a generic property
```

<a id="sym-195789"></a>

## UDatasmithBasePropertyCaptureElement::GetPropertyPath

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 802 · prototype

```
FString UDatasmithBasePropertyCaptureElement::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194963)

Комментарий исходника

```
Gets the path used when attempting to capture a generic property
```

<a id="sym-195790"></a>

## UDatasmithBasePropertyCaptureElement::SetCategory

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 806 · prototype

```
void UDatasmithBasePropertyCaptureElement::SetCategory(EDatasmithPropertyCategory Category)
```

[Разбор связанной реализации](symbols-0195.md#sym-194964)

Комментарий исходника

```
Sets the category of this property capture
```

<a id="sym-195791"></a>

## UDatasmithBasePropertyCaptureElement::GetCategory

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 810 · prototype

```
EDatasmithPropertyCategory UDatasmithBasePropertyCaptureElement::GetCategory() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194965)

Комментарий исходника

```
Gets the category of this property capture
```

<a id="sym-195792"></a>

## UDatasmithBasePropertyCaptureElement::GetBasePropertyCaptureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 813 · function

```
TWeakPtr<IDatasmithBasePropertyCaptureElement> UDatasmithBasePropertyCaptureElement::GetBasePropertyCaptureElement() const
```

AST · строки 813–813

```
813 Возвращает DatasmithElement
```

<a id="sym-195793"></a>

## UDatasmithBasePropertyCaptureElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 816 · prototype

```
bool UDatasmithBasePropertyCaptureElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194966)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195794"></a>

## UDatasmithBasePropertyCaptureElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 819 · function

```
TWeakPtr<IDatasmithElement> UDatasmithBasePropertyCaptureElement::GetIDatasmithElement() const
```

AST · строки 819–819

```
819 Возвращает DatasmithElement
```

<a id="sym-195795"></a>

## UDatasmithPropertyCaptureElement::GetValueBool

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 837 · prototype

```
bool UDatasmithPropertyCaptureElement::GetValueBool()
```

[Разбор связанной реализации](symbols-0195.md#sym-194969)

Комментарий исходника

```
Get the recorded value for this property as a boolean.
Returned value is meaningless if the property is not of boolean type.
```

<a id="sym-195796"></a>

## UDatasmithPropertyCaptureElement::SetValueBool

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 841 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueBool(bool InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194970)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195797"></a>

## UDatasmithPropertyCaptureElement::GetValueInt

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 848 · prototype

```
int32 UDatasmithPropertyCaptureElement::GetValueInt()
```

[Разбор связанной реализации](symbols-0195.md#sym-194971)

Комментарий исходника

```
Get the recorded value for this property as an int32.
Returned value is meaningless if the property is not of int32 type.
```

<a id="sym-195798"></a>

## UDatasmithPropertyCaptureElement::SetValueInt

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 852 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueInt(int32 InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194972)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195799"></a>

## UDatasmithPropertyCaptureElement::GetValueFloat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 859 · prototype

```
float UDatasmithPropertyCaptureElement::GetValueFloat()
```

[Разбор связанной реализации](symbols-0195.md#sym-194973)

Комментарий исходника

```
Get the recorded value for this property as a float.
Returned value is meaningless if the property is not of float type.
```

<a id="sym-195800"></a>

## UDatasmithPropertyCaptureElement::SetValueFloat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 863 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueFloat(float InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194974)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195801"></a>

## UDatasmithPropertyCaptureElement::GetValueString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 870 · prototype

```
FString UDatasmithPropertyCaptureElement::GetValueString()
```

[Разбор связанной реализации](symbols-0195.md#sym-194975)

Комментарий исходника

```
Get the recorded value for this property as a string.
Returned value is meaningless if the property is not of string type.
```

<a id="sym-195802"></a>

## UDatasmithPropertyCaptureElement::SetValueString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 874 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueString(const FString & InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194976)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195803"></a>

## UDatasmithPropertyCaptureElement::GetValueRotator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 881 · prototype

```
FRotator UDatasmithPropertyCaptureElement::GetValueRotator()
```

[Разбор связанной реализации](symbols-0195.md#sym-194977)

Комментарий исходника

```
Get the recorded value for this property as a rotator.
Returned value is meaningless if the property is not of rotator type.
```

<a id="sym-195804"></a>

## UDatasmithPropertyCaptureElement::SetValueRotator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 885 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueRotator(FRotator InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194978)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195805"></a>

## UDatasmithPropertyCaptureElement::GetValueColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 892 · prototype

```
FColor UDatasmithPropertyCaptureElement::GetValueColor()
```

[Разбор связанной реализации](symbols-0195.md#sym-194979)

Комментарий исходника

```
Get the recorded value for this property as a color.
Returned value is meaningless if the property is not of color type.
```

<a id="sym-195806"></a>

## UDatasmithPropertyCaptureElement::SetValueColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 896 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueColor(FColor InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194980)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195807"></a>

## UDatasmithPropertyCaptureElement::GetValueLinearColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 903 · prototype

```
FLinearColor UDatasmithPropertyCaptureElement::GetValueLinearColor()
```

[Разбор связанной реализации](symbols-0195.md#sym-194981)

Комментарий исходника

```
Get the recorded value for this property as a linear color.
Returned value is meaningless if the property is not of linear color type.
```

<a id="sym-195808"></a>

## UDatasmithPropertyCaptureElement::SetValueLinearColor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 907 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueLinearColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194982)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195809"></a>

## UDatasmithPropertyCaptureElement::GetValueVector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 914 · prototype

```
FVector UDatasmithPropertyCaptureElement::GetValueVector()
```

[Разбор связанной реализации](symbols-0195.md#sym-194983)

Комментарий исходника

```
Get the recorded value for this property as a vector.
Returned value is meaningless if the property is not of vector type.
```

<a id="sym-195810"></a>

## UDatasmithPropertyCaptureElement::SetValueVector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 918 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueVector(FVector InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194984)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195811"></a>

## UDatasmithPropertyCaptureElement::GetValueQuat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 925 · prototype

```
FQuat UDatasmithPropertyCaptureElement::GetValueQuat()
```

[Разбор связанной реализации](symbols-0195.md#sym-194985)

Комментарий исходника

```
Get the recorded value for this property as a quat.
Returned value is meaningless if the property is not of quat type.
```

<a id="sym-195812"></a>

## UDatasmithPropertyCaptureElement::SetValueQuat

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 929 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueQuat(FQuat InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194986)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195813"></a>

## UDatasmithPropertyCaptureElement::GetValueVector4

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 936 · prototype

```
FVector4 UDatasmithPropertyCaptureElement::GetValueVector4()
```

[Разбор связанной реализации](symbols-0195.md#sym-194987)

Комментарий исходника

```
Get the recorded value for this property as a vector4.
Returned value is meaningless if the property is not of vector4 type.
```

<a id="sym-195814"></a>

## UDatasmithPropertyCaptureElement::SetValueVector4

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 940 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueVector4(FVector4 InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194988)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195815"></a>

## UDatasmithPropertyCaptureElement::GetValueVector2D

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 947 · prototype

```
FVector2D UDatasmithPropertyCaptureElement::GetValueVector2D()
```

[Разбор связанной реализации](symbols-0195.md#sym-194989)

Комментарий исходника

```
Get the recorded value for this property as a vector2d.
Returned value is meaningless if the property is not of vector2 type.
```

<a id="sym-195816"></a>

## UDatasmithPropertyCaptureElement::SetValueVector2D

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 951 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueVector2D(FVector2D InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194990)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195817"></a>

## UDatasmithPropertyCaptureElement::GetValueIntPoint

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 958 · prototype

```
FIntPoint UDatasmithPropertyCaptureElement::GetValueIntPoint()
```

[Разбор связанной реализации](symbols-0195.md#sym-194991)

Комментарий исходника

```
Get the recorded value for this property as an int point.
Returned value is meaningless if the property is not of int point type.
```

<a id="sym-195818"></a>

## UDatasmithPropertyCaptureElement::SetValueIntPoint

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 962 · prototype

```
void UDatasmithPropertyCaptureElement::SetValueIntPoint(FIntPoint InValue)
```

[Разбор связанной реализации](symbols-0195.md#sym-194992)

Комментарий исходника

```
Set the recorded value for this capture
```

<a id="sym-195819"></a>

## UDatasmithPropertyCaptureElement::GetPropertyCaptureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 965 · function

```
TWeakPtr<IDatasmithPropertyCaptureElement> UDatasmithPropertyCaptureElement::GetPropertyCaptureElement() const
```

AST · строки 965–965

```
965 Возвращает StaticCastSharedPtr<IDatasmithPropertyCaptureElement>(DatasmithElement.Pin())
```

<a id="sym-195820"></a>

## UDatasmithPropertyCaptureElement::SetPropertyCaptureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 966 · function

```
void UDatasmithPropertyCaptureElement::SetPropertyCaptureElement(const TSharedPtr<IDatasmithPropertyCaptureElement> & InElement)
```

Выполняет присваивание DatasmithElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 966–966

```
966 Записывает в DatasmithElement значение InElement
```

<a id="sym-195821"></a>

## UDatasmithObjectPropertyCaptureElement::SetRecordedObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 980 · prototype

```
void UDatasmithObjectPropertyCaptureElement::SetRecordedObject(UDatasmithObjectElement * Object)
```

[Разбор связанной реализации](symbols-0195.md#sym-194993)

Комментарий исходника

```
Gets the category of this property capture
```

<a id="sym-195822"></a>

## UDatasmithObjectPropertyCaptureElement::GetRecordedObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 984 · prototype

```
UDatasmithObjectElement * UDatasmithObjectPropertyCaptureElement::GetRecordedObject() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194994)

Комментарий исходника

```
Gets the category of this property capture
```

<a id="sym-195823"></a>

## UDatasmithObjectPropertyCaptureElement::GetObjectPropertyCaptureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 987 · function

```
TWeakPtr<IDatasmithObjectPropertyCaptureElement> UDatasmithObjectPropertyCaptureElement::GetObjectPropertyCaptureElement() const
```

AST · строки 987–987

```
987 Возвращает StaticCastSharedPtr<IDatasmithObjectPropertyCaptureElement>(DatasmithElement.Pin())
```

<a id="sym-195824"></a>

## UDatasmithObjectPropertyCaptureElement::SetObjectPropertyCaptureElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 988 · function

```
void UDatasmithObjectPropertyCaptureElement::SetObjectPropertyCaptureElement(const TSharedPtr<IDatasmithObjectPropertyCaptureElement> & InElement)
```

Выполняет присваивание DatasmithElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 988–988

```
988 Записывает в DatasmithElement значение InElement
```

<a id="sym-195825"></a>

## UDatasmithActorBindingElement::SetActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1002 · prototype

```
void UDatasmithActorBindingElement::SetActor(UDatasmithActorElement * Actor)
```

[Разбор связанной реализации](symbols-0195.md#sym-194995)

Комментарий исходника

```
Sets the actor that this binding will try capturing
```

<a id="sym-195826"></a>

## UDatasmithActorBindingElement::GetActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1006 · prototype

```
UDatasmithActorElement * UDatasmithActorBindingElement::GetActor() const
```

[Разбор связанной реализации](symbols-0195.md#sym-194996)

Комментарий исходника

```
Gets the actor that this binding will try capturing
```

<a id="sym-195827"></a>

## UDatasmithActorBindingElement::CreatePropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1010 · prototype

```
UDatasmithPropertyCaptureElement * UDatasmithActorBindingElement::CreatePropertyCapture()
```

[Разбор связанной реализации](symbols-0195.md#sym-194997)

Комментарий исходника

```
Create a new property capture and add it to this binding
```

<a id="sym-195828"></a>

## UDatasmithActorBindingElement::CreateObjectPropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1014 · prototype

```
UDatasmithObjectPropertyCaptureElement * UDatasmithActorBindingElement::CreateObjectPropertyCapture()
```

[Разбор связанной реализации](symbols-0195.md#sym-194998)

Комментарий исходника

```
Create a new object property capture and add it to this binding
```

<a id="sym-195829"></a>

## UDatasmithActorBindingElement::AddPropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1018 · prototype

```
void UDatasmithActorBindingElement::AddPropertyCapture(const UDatasmithBasePropertyCaptureElement * Prop)
```

[Разбор связанной реализации](symbols-0195.md#sym-194999)

Комментарий исходника

```
Adds an existing property capture to this binding
```

<a id="sym-195830"></a>

## UDatasmithActorBindingElement::GetPropertyCapturesCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1022 · prototype

```
int32 UDatasmithActorBindingElement::GetPropertyCapturesCount() const
```

[Разбор связанной реализации](symbols-0195.md#sym-195000)

Комментарий исходника

```
Gets how many properties will be captured from the bound actor
```

<a id="sym-195831"></a>

## UDatasmithActorBindingElement::GetPropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1026 · prototype

```
UDatasmithBasePropertyCaptureElement * UDatasmithActorBindingElement::GetPropertyCapture(int32 Index)
```

[Разбор связанной реализации](symbols-0196.md#sym-195001)

Комментарий исходника

```
Gets property that will be captured from the bound actor
```

<a id="sym-195832"></a>

## UDatasmithActorBindingElement::RemovePropertyCapture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1030 · prototype

```
void UDatasmithActorBindingElement::RemovePropertyCapture(const UDatasmithBasePropertyCaptureElement * Prop)
```

[Разбор связанной реализации](symbols-0196.md#sym-195002)

Комментарий исходника

```
Removes one of the properties that will be captured from the bound actor
```

<a id="sym-195833"></a>

## UDatasmithActorBindingElement::GetActorBindingElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1033 · function

```
TWeakPtr<IDatasmithActorBindingElement> UDatasmithActorBindingElement::GetActorBindingElement() const
```

AST · строки 1033–1033

```
1033 Возвращает DatasmithElement
```

<a id="sym-195834"></a>

## UDatasmithActorBindingElement::SetActorBindingElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1034 · function

```
void UDatasmithActorBindingElement::SetActorBindingElement(const TSharedPtr<IDatasmithActorBindingElement> & InElement)
```

Выполняет присваивание DatasmithElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1034–1034

```
1034 Записывает в DatasmithElement значение InElement
```

<a id="sym-195835"></a>

## UDatasmithActorBindingElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1037 · prototype

```
bool UDatasmithActorBindingElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195003)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195836"></a>

## UDatasmithActorBindingElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1040 · function

```
TWeakPtr<IDatasmithElement> UDatasmithActorBindingElement::GetIDatasmithElement() const
```

AST · строки 1040–1040

```
1040 Возвращает DatasmithElement
```

<a id="sym-195837"></a>

## UDatasmithVariantElement::CreateActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1057 · prototype

```
UDatasmithActorBindingElement * UDatasmithVariantElement::CreateActorBinding()
```

[Разбор связанной реализации](symbols-0196.md#sym-195004)

Комментарий исходника

```
Create a new actor binding and add it to this variant
```

<a id="sym-195838"></a>

## UDatasmithVariantElement::AddActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1061 · prototype

```
void UDatasmithVariantElement::AddActorBinding(const UDatasmithActorBindingElement * Binding)
```

[Разбор связанной реализации](symbols-0196.md#sym-195005)

Комментарий исходника

```
Adds an existing actor binding to this variant
```

<a id="sym-195839"></a>

## UDatasmithVariantElement::GetActorBindingsCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1065 · prototype

```
int32 UDatasmithVariantElement::GetActorBindingsCount() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195006)

Комментарий исходника

```
Gets how many actor bindings are in this variant
```

<a id="sym-195840"></a>

## UDatasmithVariantElement::GetActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1069 · prototype

```
UDatasmithActorBindingElement * UDatasmithVariantElement::GetActorBinding(int32 Index)
```

[Разбор связанной реализации](symbols-0196.md#sym-195007)

Комментарий исходника

```
Gets an actor binding from this variant
```

<a id="sym-195841"></a>

## UDatasmithVariantElement::RemoveActorBinding

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1073 · prototype

```
void UDatasmithVariantElement::RemoveActorBinding(const UDatasmithActorBindingElement * Binding)
```

[Разбор связанной реализации](symbols-0196.md#sym-195008)

Комментарий исходника

```
Removes an actor binding from this variant
```

<a id="sym-195842"></a>

## UDatasmithVariantElement::GetVariantElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1076 · function

```
TWeakPtr<IDatasmithVariantElement> UDatasmithVariantElement::GetVariantElement() const
```

AST · строки 1076–1076

```
1076 Возвращает DatasmithElement
```

<a id="sym-195843"></a>

## UDatasmithVariantElement::SetVariantElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1077 · function

```
void UDatasmithVariantElement::SetVariantElement(const TSharedPtr<IDatasmithVariantElement> & InElement)
```

Выполняет присваивание DatasmithElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1077–1077

```
1077 Записывает в DatasmithElement значение InElement
```

<a id="sym-195844"></a>

## UDatasmithVariantElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1080 · prototype

```
bool UDatasmithVariantElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195009)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195845"></a>

## UDatasmithVariantElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1083 · function

```
TWeakPtr<IDatasmithElement> UDatasmithVariantElement::GetIDatasmithElement() const
```

AST · строки 1083–1083

```
1083 Возвращает DatasmithElement
```

<a id="sym-195846"></a>

## UDatasmithVariantSetElement::CreateVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1100 · prototype

```
UDatasmithVariantElement * UDatasmithVariantSetElement::CreateVariant(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195010)

Комментарий исходника

```
Create a new variant and add it to the parent variant set
```

<a id="sym-195847"></a>

## UDatasmithVariantSetElement::AddVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1104 · prototype

```
void UDatasmithVariantSetElement::AddVariant(const UDatasmithVariantElement * Variant)
```

[Разбор связанной реализации](symbols-0196.md#sym-195012)

Комментарий исходника

```
Adds an existing variant to this variant set
```

<a id="sym-195848"></a>

## UDatasmithVariantSetElement::GetVariantsCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1108 · prototype

```
int32 UDatasmithVariantSetElement::GetVariantsCount() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195013)

Комментарий исходника

```
Gets how many variants are in this variant set
```

<a id="sym-195849"></a>

## UDatasmithVariantSetElement::GetVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1112 · prototype

```
UDatasmithVariantElement * UDatasmithVariantSetElement::GetVariant(int32 Index)
```

[Разбор связанной реализации](symbols-0196.md#sym-195014)

Комментарий исходника

```
Gets a variant from this variant set
```

<a id="sym-195850"></a>

## UDatasmithVariantSetElement::RemoveVariant

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1116 · prototype

```
void UDatasmithVariantSetElement::RemoveVariant(const UDatasmithVariantElement * Variant)
```

[Разбор связанной реализации](symbols-0196.md#sym-195015)

Комментарий исходника

```
Removes a variant from this variant set
```

<a id="sym-195851"></a>

## UDatasmithVariantSetElement::GetVariantSetElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1119 · function

```
TWeakPtr<IDatasmithVariantSetElement> UDatasmithVariantSetElement::GetVariantSetElement() const
```

AST · строки 1119–1119

```
1119 Возвращает DatasmithElement
```

<a id="sym-195852"></a>

## UDatasmithVariantSetElement::SetVariantSetElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1120 · function

```
void UDatasmithVariantSetElement::SetVariantSetElement(const TSharedPtr<IDatasmithVariantSetElement> & InElement)
```

Выполняет присваивание DatasmithElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1120–1120

```
1120 Записывает в DatasmithElement значение InElement
```

<a id="sym-195853"></a>

## UDatasmithVariantSetElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1123 · prototype

```
bool UDatasmithVariantSetElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195016)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195854"></a>

## UDatasmithVariantSetElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1126 · function

```
TWeakPtr<IDatasmithElement> UDatasmithVariantSetElement::GetIDatasmithElement() const
```

AST · строки 1126–1126

```
1126 Возвращает DatasmithElement
```

<a id="sym-195855"></a>

## UDatasmithLevelVariantSetsElement::CreateVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1143 · prototype

```
UDatasmithVariantSetElement * UDatasmithLevelVariantSetsElement::CreateVariantSet(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195017)

Комментарий исходника

```
Create a new variant set and add it to the parent level variant sets
```

<a id="sym-195856"></a>

## UDatasmithLevelVariantSetsElement::AddVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1147 · prototype

```
void UDatasmithLevelVariantSetsElement::AddVariantSet(const UDatasmithVariantSetElement * VariantSet)
```

[Разбор связанной реализации](symbols-0196.md#sym-195019)

Комментарий исходника

```
Adds an existing variant set to this level variant sets
```

<a id="sym-195857"></a>

## UDatasmithLevelVariantSetsElement::GetVariantSetsCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1151 · prototype

```
int32 UDatasmithLevelVariantSetsElement::GetVariantSetsCount() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195020)

Комментарий исходника

```
Gets how many variant sets are in this level variant sets
```

<a id="sym-195858"></a>

## UDatasmithLevelVariantSetsElement::GetVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1155 · prototype

```
UDatasmithVariantSetElement * UDatasmithLevelVariantSetsElement::GetVariantSet(int32 Index)
```

[Разбор связанной реализации](symbols-0196.md#sym-195021)

Комментарий исходника

```
Gets a variant set from this level variant sets
```

<a id="sym-195859"></a>

## UDatasmithLevelVariantSetsElement::RemoveVariantSet

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1159 · prototype

```
void UDatasmithLevelVariantSetsElement::RemoveVariantSet(const UDatasmithVariantSetElement * VariantSet)
```

[Разбор связанной реализации](symbols-0196.md#sym-195022)

Комментарий исходника

```
Removes a variant set from this level variant sets
```

<a id="sym-195860"></a>

## UDatasmithLevelVariantSetsElement::GetLevelVariantSetsElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1162 · function

```
TWeakPtr<IDatasmithLevelVariantSetsElement> UDatasmithLevelVariantSetsElement::GetLevelVariantSetsElement() const
```

AST · строки 1162–1162

```
1162 Возвращает DatasmithElement
```

<a id="sym-195861"></a>

## UDatasmithLevelVariantSetsElement::SetLevelVariantSetsElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1163 · function

```
void UDatasmithLevelVariantSetsElement::SetLevelVariantSetsElement(const TSharedPtr<IDatasmithLevelVariantSetsElement> & InElement)
```

Выполняет присваивание DatasmithElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1163–1163

```
1163 Записывает в DatasmithElement значение InElement
```

<a id="sym-195862"></a>

## UDatasmithLevelVariantSetsElement::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1166 · prototype

```
bool UDatasmithLevelVariantSetsElement::IsElementValid() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195023)

Комментарий исходника

```
Is the Element still valid for the Datasmith Scene
```

<a id="sym-195863"></a>

## UDatasmithLevelVariantSetsElement::GetIDatasmithElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUObjectElements.h, строка 1169 · function

```
TWeakPtr<IDatasmithElement> UDatasmithLevelVariantSetsElement::GetIDatasmithElement() const
```

AST · строки 1169–1169

```
1169 Возвращает DatasmithElement
```

<a id="sym-195864"></a>

## UDatasmithSceneElementBase::FDatasmithSceneCollector::FDatasmithSceneCollector

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 20 · prototype

```
UDatasmithSceneElementBase::FDatasmithSceneCollector::FDatasmithSceneCollector()
```

[Разбор связанной реализации](symbols-0196.md#sym-195024)

<a id="sym-195865"></a>

## UDatasmithSceneElementBase::FDatasmithSceneCollector::AddReferencedObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 22 · prototype

```
void UDatasmithSceneElementBase::FDatasmithSceneCollector::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0196.md#sym-195025)

<a id="sym-195866"></a>

## UDatasmithSceneElementBase::FDatasmithSceneCollector::GetReferencerName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 23 · function

```
FString UDatasmithSceneElementBase::FDatasmithSceneCollector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UDatasmithSceneElementBase::FDatasmithSceneCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TEXT("UDatasmithSceneElementBase::FDatasmithSceneCollector")
```

<a id="sym-195867"></a>

## UDatasmithSceneElementBase::GetHost

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 33 · prototype

```
FString UDatasmithSceneElementBase::GetHost() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195029)

Комментарий исходника

```
Sets the name of the host application which created the scene
```

<a id="sym-195868"></a>

## UDatasmithSceneElementBase::GetExporterVersion

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 37 · prototype

```
FString UDatasmithSceneElementBase::GetExporterVersion() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195030)

Комментарий исходника

```
Returns the Datasmith version used to export the scene
```

<a id="sym-195869"></a>

## UDatasmithSceneElementBase::GetVendor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 41 · prototype

```
FString UDatasmithSceneElementBase::GetVendor() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195031)

Комментарий исходника

```
Returns the vendor name of the application used to export the scene
```

<a id="sym-195870"></a>

## UDatasmithSceneElementBase::GetProductName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 45 · prototype

```
FString UDatasmithSceneElementBase::GetProductName() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195032)

Комментарий исходника

```
Returns the product name of the application used to export the scene
```

<a id="sym-195871"></a>

## UDatasmithSceneElementBase::GetProductVersion

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 49 · prototype

```
FString UDatasmithSceneElementBase::GetProductVersion() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195033)

Комментарий исходника

```
Returns the product version of the application used to export the scene
```

<a id="sym-195872"></a>

## UDatasmithSceneElementBase::GetUserID

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 53 · prototype

```
FString UDatasmithSceneElementBase::GetUserID() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195034)

Комментарий исходника

```
Returns the user identifier who exported the scene
```

<a id="sym-195873"></a>

## UDatasmithSceneElementBase::GetUserOS

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 57 · prototype

```
FString UDatasmithSceneElementBase::GetUserOS() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195035)

Комментарий исходника

```
Returns the OS name used by user who exported the scene
```

<a id="sym-195874"></a>

## UDatasmithSceneElementBase::GetExportDuration

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 61 · prototype

```
int32 UDatasmithSceneElementBase::GetExportDuration() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195036)

Комментарий исходника

```
Returns the time taken to export the scene
```

<a id="sym-195875"></a>

## UDatasmithSceneElementBase::GetUsePhysicalSky

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 69 · prototype

```
bool UDatasmithSceneElementBase::GetUsePhysicalSky() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195037)

Комментарий исходника

```
Physical Sky could be generated in a large amount of modes, like material, lights etc
that's why it has been added as static, just enable it and it is done.
Notice that if a HDRI environment is used this gets disabled.
```

<a id="sym-195876"></a>

## UDatasmithSceneElementBase::CreateMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 74 · prototype

```
UDatasmithMeshElement * UDatasmithSceneElementBase::CreateMesh(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195038)

Комментарий исходника

```
Create a new Mesh and add it to the Datasmith scene
```

<a id="sym-195877"></a>

## UDatasmithSceneElementBase::GetMeshes

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 78 · prototype

```
TArray<UDatasmithMeshElement * > UDatasmithSceneElementBase::GetMeshes()
```

[Разбор связанной реализации](symbols-0196.md#sym-195039)

Комментарий исходника

```
Create an array with all the Mesh in the Datasmith scene. Use CreateMesh -or- RemoveMesh to modify the Datasmith scene.
```

<a id="sym-195878"></a>

## UDatasmithSceneElementBase::GetMeshByPathName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 85 · prototype

```
UDatasmithMeshElement * UDatasmithSceneElementBase::GetMeshByPathName(const FString & MeshPathName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195040)

Комментарий исходника

```
Find in the Datasmith scene the MeshElement that correspond to the mesh path name.
The function will return an invalid MeshElement, if the MeshPathName is empty or if it's not relative to the Datasmith scene or if it's not found.
```

<a id="sym-195879"></a>

## UDatasmithSceneElementBase::RemoveMesh

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 89 · prototype

```
void UDatasmithSceneElementBase::RemoveMesh(UDatasmithMeshElement * InMesh)
```

[Разбор связанной реализации](symbols-0196.md#sym-195041)

Комментарий исходника

```
Remove the mesh from the Datasmith scene
```

<a id="sym-195880"></a>

## UDatasmithSceneElementBase::CreateMeshActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 94 · prototype

```
UDatasmithMeshActorElement * UDatasmithSceneElementBase::CreateMeshActor(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195042)

Комментарий исходника

```
Create a new MeshActor and add it to the Datasmith scene
```

<a id="sym-195881"></a>

## UDatasmithSceneElementBase::GetMeshActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 101 · prototype

```
TArray<UDatasmithMeshActorElement * > UDatasmithSceneElementBase::GetMeshActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195043)

Комментарий исходника

```
Create an array with the MeshActor in the Datasmith scene that are at the root level of the hierarchy.
Use CreateMeshActor -or- RemoveMeshActor to modify the Datasmith scene.
```

<a id="sym-195882"></a>

## UDatasmithSceneElementBase::GetAllMeshActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 108 · prototype

```
TArray<UDatasmithMeshActorElement * > UDatasmithSceneElementBase::GetAllMeshActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195044)

Комментарий исходника

```
Create an array with all the MeshActor in the Datasmith scene without taking into account the hierarchy.
Use CreateMeshActor -or- RemoveMeshActor to modify the Datasmith scene.
```

<a id="sym-195883"></a>

## UDatasmithSceneElementBase::RemoveMeshActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 112 · prototype

```
void UDatasmithSceneElementBase::RemoveMeshActor(UDatasmithMeshActorElement * InMeshActor,EDatasmithActorRemovalRule RemoveRule=EDatasmithActorRemovalRule::RemoveChildren)
```

[Разбор связанной реализации](symbols-0196.md#sym-195045)

Комментарий исходника

```
Remove the MeshActor from the Datasmith scene
```

<a id="sym-195884"></a>

## UDatasmithSceneElementBase::GetLightActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 120 · prototype

```
TArray<UDatasmithLightActorElement * > UDatasmithSceneElementBase::GetLightActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195046)

Комментарий исходника

```
Create an array with the LightActor in the Datasmith scene that are at the root level of the hierarchy.
Use RemoveLightActor to modify the Datasmith scene.
```

<a id="sym-195885"></a>

## UDatasmithSceneElementBase::GetAllLightActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 127 · prototype

```
TArray<UDatasmithLightActorElement * > UDatasmithSceneElementBase::GetAllLightActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195047)

Комментарий исходника

```
Create an array with all the LightActor in the Datasmith scene without taking into account the hierarchy.
Use RemoveLightActor to modify the Datasmith scene.
```

<a id="sym-195886"></a>

## UDatasmithSceneElementBase::RemoveLightActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 131 · prototype

```
void UDatasmithSceneElementBase::RemoveLightActor(UDatasmithLightActorElement * InLightActor,EDatasmithActorRemovalRule RemoveRule=EDatasmithActorRemovalRule::RemoveChildren)
```

[Разбор связанной реализации](symbols-0196.md#sym-195048)

Комментарий исходника

```
Remove the LightActor from the Datasmith scene
```

<a id="sym-195887"></a>

## UDatasmithSceneElementBase::CreateCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 136 · prototype

```
UDatasmithCameraActorElement * UDatasmithSceneElementBase::CreateCameraActor(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195049)

Комментарий исходника

```
Create a new Camera Actor and add it to the Datasmith scene
```

<a id="sym-195888"></a>

## UDatasmithSceneElementBase::GetCameraActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 143 · prototype

```
TArray<UDatasmithCameraActorElement * > UDatasmithSceneElementBase::GetCameraActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195050)

Комментарий исходника

```
Create an array with the CameraActor in the Datasmith scene that are at the root level of the hierarchy.
Use CreateCameraActor -or- RemoveCameraActor to modify the Datasmith scene.
```

<a id="sym-195889"></a>

## UDatasmithSceneElementBase::GetAllCameraActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 150 · prototype

```
TArray<UDatasmithCameraActorElement * > UDatasmithSceneElementBase::GetAllCameraActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195051)

Комментарий исходника

```
Create an array with all the CameraActor in the Datasmith scene without taking into account the hierarchy.
Use CreateCameraActor -or- RemoveCameraActor to modify the Datasmith scene.
```

<a id="sym-195890"></a>

## UDatasmithSceneElementBase::RemoveCameraActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 154 · prototype

```
void UDatasmithSceneElementBase::RemoveCameraActor(UDatasmithCameraActorElement * InMeshActor,EDatasmithActorRemovalRule RemoveRule=EDatasmithActorRemovalRule::RemoveChildren)
```

[Разбор связанной реализации](symbols-0196.md#sym-195052)

Комментарий исходника

```
Remove the Camera actor from the Datasmith scene
```

<a id="sym-195891"></a>

## UDatasmithSceneElementBase::GetCustomActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 162 · prototype

```
TArray<UDatasmithCustomActorElement * > UDatasmithSceneElementBase::GetCustomActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195053)

Комментарий исходника

```
Create an array with the CustomActor in the Datasmith scene that are at the root level of the hierarchy.
Use RemoveCustomActor to modify the Datasmith scene.
```

<a id="sym-195892"></a>

## UDatasmithSceneElementBase::GetAllCustomActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 169 · prototype

```
TArray<UDatasmithCustomActorElement * > UDatasmithSceneElementBase::GetAllCustomActors()
```

[Разбор связанной реализации](symbols-0196.md#sym-195054)

Комментарий исходника

```
Create an array with all the CustomActor in the Datasmith scene without taking into account the hierarchy.
Use RemoveCustomActor to modify the Datasmith scene.
```

<a id="sym-195893"></a>

## UDatasmithSceneElementBase::RemoveCustomActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 173 · prototype

```
void UDatasmithSceneElementBase::RemoveCustomActor(UDatasmithCustomActorElement * InCustomActor,EDatasmithActorRemovalRule RemoveRule=EDatasmithActorRemovalRule::RemoveChildren)
```

[Разбор связанной реализации](symbols-0196.md#sym-195055)

Комментарий исходника

```
Remove the LightActor from the Datasmith scene
```

<a id="sym-195894"></a>

## UDatasmithSceneElementBase::CreateTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 178 · prototype

```
UDatasmithTextureElement * UDatasmithSceneElementBase::CreateTexture(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195056)

Комментарий исходника

```
Create a new Texture and add it to the Datasmith scene
```

<a id="sym-195895"></a>

## UDatasmithSceneElementBase::GetTextures

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 182 · prototype

```
TArray<UDatasmithTextureElement * > UDatasmithSceneElementBase::GetTextures()
```

[Разбор связанной реализации](symbols-0196.md#sym-195057)

Комментарий исходника

```
Create an array with all the Textures in the Datasmith scene. Call CreateTexture -or- RemoveTexture to modify the Datasmith scene.
```

<a id="sym-195896"></a>

## UDatasmithSceneElementBase::RemoveTexture

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 186 · prototype

```
void UDatasmithSceneElementBase::RemoveTexture(UDatasmithTextureElement * InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195058)

Комментарий исходника

```
Remove the Texture from the Datasmith scene
```

<a id="sym-195897"></a>

## UDatasmithSceneElementBase::GetAllMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 191 · prototype

```
TArray<UDatasmithBaseMaterialElement * > UDatasmithSceneElementBase::GetAllMaterials()
```

[Разбор связанной реализации](symbols-0196.md#sym-195060)

Комментарий исходника

```
Create an array with all the Materials in the Datasmith scene
```

<a id="sym-195898"></a>

## UDatasmithSceneElementBase::RemoveMaterial

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 195 · prototype

```
void UDatasmithSceneElementBase::RemoveMaterial(UDatasmithBaseMaterialElement * InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195061)

Комментарий исходника

```
Remove the material from the Datasmith scene
```

<a id="sym-195899"></a>

## UDatasmithSceneElementBase::GetPostProcess

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 200 · prototype

```
UDatasmithPostProcessElement * UDatasmithSceneElementBase::GetPostProcess()
```

[Разбор связанной реализации](symbols-0196.md#sym-195059)

Комментарий исходника

```
Get the Postprocess used by the scene. Can be invalid.
```

<a id="sym-195900"></a>

## UDatasmithSceneElementBase::GetMetaData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 203 · prototype

```
TArray<UDatasmithMetaDataElement * > UDatasmithSceneElementBase::GetMetaData()
```

[Разбор связанной реализации](symbols-0196.md#sym-195062)

<a id="sym-195901"></a>

## UDatasmithSceneElementBase::GetMetaDataForObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 208 · prototype

```
UDatasmithMetaDataElement * UDatasmithSceneElementBase::GetMetaDataForObject(UDatasmithObjectElement * Object)
```

[Разбор связанной реализации](symbols-0196.md#sym-195063)

<a id="sym-195902"></a>

## UDatasmithSceneElementBase::GetMetaDataValueForKey

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 217 · prototype

```
FString UDatasmithSceneElementBase::GetMetaDataValueForKey(UDatasmithObjectElement * Object,const FString & Key)
```

[Разбор связанной реализации](symbols-0196.md#sym-195064)

Комментарий исходника

```
Get the value associated with the given key of the metadata element associated with the given object.
@param	Object	The Object that is associated with the metadata element of interest.
@param	Key		The key to find in the metadata element.
@return			The string value associated with the given key
```

<a id="sym-195903"></a>

## UDatasmithSceneElementBase::GetMetaDataKeysAndValuesForValue

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 227 · prototype

```
void UDatasmithSceneElementBase::GetMetaDataKeysAndValuesForValue(UDatasmithObjectElement * Object,const FString & StringToMatch,TArray<FString> & OutKeys,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-0196.md#sym-195065)

Комментарий исходника

```
Get the keys and values for which the associated value contains the string to match for the metadata element associated with the given object.
@param	Object			The Object that is associated with the metadata element of interest.
@param	StringToMatch	The string to match in the values.
@param	OutKeys			Output array of keys for which the associated values contain the string to match.
@param	OutValues		Output array of values associated to the keys.
```

<a id="sym-195904"></a>

## UDatasmithSceneElementBase::GetAllMetaData

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 235 · prototype

```
void UDatasmithSceneElementBase::GetAllMetaData(TSubclassOf<UDatasmithObjectElement> ObjectClass,TArray<UDatasmithMetaDataElement * > & OutMetadatas)
```

[Разбор связанной реализации](symbols-0196.md#sym-195066)

Комментарий исходника

```
Find all metadata elements associated with objects of the given type.
@param	ObjectClass		Class of the object on which to filter, if specificed; otherwise there's no filtering
@param	OutMetadatas	Output array of metadata elements.
```

<a id="sym-195905"></a>

## UDatasmithSceneElementBase::GetAllObjectsAndValuesForKey

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 245 · prototype

```
void UDatasmithSceneElementBase::GetAllObjectsAndValuesForKey(const FString & Key,TSubclassOf<UDatasmithObjectElement> ObjectClass,TArray<UDatasmithObjectElement * > & OutObjects,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-0196.md#sym-195067)

Комментарий исходника

```
Find all objects of the given type that have a metadata element that contains the given key and their associated values.
@param	Key			The key to find in the metadata element.
@param	ObjectClass	Class of the object on which to filter, if specificed; otherwise there's no filtering
@param	OutObjects	Output array of objects for which the metadata element contains the given key.
@param	OutValues	Output array of values associated with each object in OutObjects.
```

<a id="sym-195906"></a>

## UDatasmithSceneElementBase::CreateLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 250 · prototype

```
UDatasmithLevelVariantSetsElement * UDatasmithSceneElementBase::CreateLevelVariantSets(FName InElementName)
```

[Разбор связанной реализации](symbols-0196.md#sym-195068)

Комментарий исходника

```
Create a new level variant sets and add it to the Datasmith scene
```

<a id="sym-195907"></a>

## UDatasmithSceneElementBase::GetAllLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 257 · prototype

```
TArray<UDatasmithLevelVariantSetsElement * > UDatasmithSceneElementBase::GetAllLevelVariantSets()
```

[Разбор связанной реализации](symbols-0196.md#sym-195069)

Комментарий исходника

```
Create an array with all the level variants sets from the Datasmith scene
Use CreateLevelVariantSets -or- RemoveLevelVariantSets to modify the Datasmith scene.
```

<a id="sym-195908"></a>

## UDatasmithSceneElementBase::RemoveLevelVariantSets

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 261 · prototype

```
void UDatasmithSceneElementBase::RemoveLevelVariantSets(UDatasmithLevelVariantSetsElement * InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195070)

Комментарий исходника

```
Remove the level variant sets from the Datasmith scene
```

<a id="sym-195909"></a>

## UDatasmithSceneElementBase::AttachActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 266 · prototype

```
void UDatasmithSceneElementBase::AttachActor(UDatasmithActorElement * NewParent,UDatasmithActorElement * Child,EDatasmithActorAttachmentRule AttachmentRule)
```

[Разбор связанной реализации](symbols-0196.md#sym-195071)

Комментарий исходника

```
Attach the actor to its new parent. Detach the actor if it was already attached.
```

<a id="sym-195910"></a>

## UDatasmithSceneElementBase::AttachActorToSceneRoot

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 270 · prototype

```
void UDatasmithSceneElementBase::AttachActorToSceneRoot(UDatasmithActorElement * NewParent,EDatasmithActorAttachmentRule AttachmentRule)
```

[Разбор связанной реализации](symbols-0196.md#sym-195072)

Комментарий исходника

```
Attach the actor to the scene root. Detach the actor if it was already attached.
```

<a id="sym-195911"></a>

## UDatasmithSceneElementBase::SetDatasmithSceneElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 273 · prototype

```
void UDatasmithSceneElementBase::SetDatasmithSceneElement(TSharedPtr<class IDatasmithScene> InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195073)

<a id="sym-195912"></a>

## UDatasmithSceneElementBase::GetSceneElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 274 · function

```
TSharedPtr<class IDatasmithScene> UDatasmithSceneElementBase::GetSceneElement()
```

AST · строки 274–274

```
274 Возвращает SceneElement
```

<a id="sym-195913"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 276 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithBaseMaterialElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195075)

<a id="sym-195914"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 277 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMaterialIDElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195074)

<a id="sym-195915"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 278 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMeshElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195076)

<a id="sym-195916"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 279 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMeshActorElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195078)

<a id="sym-195917"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 280 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithLightActorElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195079)

<a id="sym-195918"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 281 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithCameraActorElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195080)

<a id="sym-195919"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 282 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithTextureElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195081)

<a id="sym-195920"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 283 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithPostProcessElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195082)

<a id="sym-195921"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 284 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithMetaDataElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195083)

<a id="sym-195922"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 285 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithCustomActorElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195084)

<a id="sym-195923"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 286 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithBasePropertyCaptureElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195085)

<a id="sym-195924"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 287 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithActorBindingElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195087)

<a id="sym-195925"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 288 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithVariantElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195089)

<a id="sym-195926"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 289 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithVariantSetElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195091)

<a id="sym-195927"></a>

## UDatasmithSceneElementBase::IsElementValid

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 290 · prototype

```
bool UDatasmithSceneElementBase::IsElementValid(const TWeakPtr<IDatasmithLevelVariantSetsElement> & Element) const
```

[Разбор связанной реализации](symbols-0196.md#sym-195093)

<a id="sym-195928"></a>

## UDatasmithSceneElementBase::FindOrAddActorElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 292 · prototype

```
UDatasmithActorElement * UDatasmithSceneElementBase::FindOrAddActorElement(const TSharedPtr<IDatasmithActorElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195095)

<a id="sym-195929"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 294 · prototype

```
UDatasmithObjectElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195094)

<a id="sym-195930"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 295 · prototype

```
UDatasmithBaseMaterialElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithBaseMaterialElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195096)

<a id="sym-195931"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 296 · prototype

```
UDatasmithMaterialIDElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMaterialIDElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195098)

<a id="sym-195932"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 297 · prototype

```
UDatasmithMeshElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMeshElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195100)

<a id="sym-195933"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 298 · prototype

```
UDatasmithMeshActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMeshActorElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195102)

<a id="sym-195934"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 299 · prototype

```
UDatasmithLightActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithLightActorElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195104)

<a id="sym-195935"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 300 · prototype

```
UDatasmithCameraActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithCameraActorElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195106)

<a id="sym-195936"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 301 · prototype

```
UDatasmithPostProcessElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithPostProcessElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195108)

<a id="sym-195937"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 302 · prototype

```
UDatasmithTextureElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithTextureElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195110)

<a id="sym-195938"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 303 · prototype

```
UDatasmithMetaDataElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithMetaDataElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195112)

<a id="sym-195939"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 304 · prototype

```
UDatasmithCustomActorElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithCustomActorElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195114)

<a id="sym-195940"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 305 · prototype

```
UDatasmithPropertyCaptureElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithPropertyCaptureElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195116)

<a id="sym-195941"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 306 · prototype

```
UDatasmithObjectPropertyCaptureElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithObjectPropertyCaptureElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195118)

<a id="sym-195942"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 307 · prototype

```
UDatasmithActorBindingElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithActorBindingElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195120)

<a id="sym-195943"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 308 · prototype

```
UDatasmithVariantElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithVariantElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195122)

<a id="sym-195944"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 309 · prototype

```
UDatasmithVariantSetElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithVariantSetElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195124)

<a id="sym-195945"></a>

## UDatasmithSceneElementBase::FindOrAddElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 310 · prototype

```
UDatasmithLevelVariantSetsElement * UDatasmithSceneElementBase::FindOrAddElement(const TSharedPtr<IDatasmithLevelVariantSetsElement> & InElement)
```

[Разбор связанной реализации](symbols-0196.md#sym-195126)

<a id="sym-195946"></a>

## UDatasmithSceneElementBase::Reset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 313 · prototype

```
void UDatasmithSceneElementBase::Reset()
```

[Разбор связанной реализации](symbols-0196.md#sym-195129)

<a id="sym-195947"></a>

## UDatasmithSceneElementBase::ExternalAddReferencedObjects

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/ObjectElements/DatasmithUSceneElement.h, строка 316 · prototype

```
void UDatasmithSceneElementBase::ExternalAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0196.md#sym-195027)

<a id="sym-195948"></a>

## Datasmith::DisplayOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithDisplayHelper.h, строка 38 · prototype

```
FDisplayResult Datasmith::DisplayOptions(const TArray<TStrongObjectPtr<UObject>> & Options,const FDisplayParameters & Parameters={})
```

[Разбор связанной реализации](symbols-0196.md#sym-195148)

Комментарий исходника

```
Display custom objects as options for user inputs

@param Options Objects to be displayed for user inputs
@return bool   true if workflow should continue, false on cancellation
```

<a id="sym-195949"></a>

## Datasmith::DisplayOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithDisplayHelper.h, строка 39 · prototype

```
FDisplayResult Datasmith::DisplayOptions(const TArray<UObject * > & Options,const FDisplayParameters & Parameters={})
```

[Разбор связанной реализации](symbols-0196.md#sym-195149)

<a id="sym-195950"></a>

## Datasmith::DisplayOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithDisplayHelper.h, строка 40 · prototype

```
FDisplayResult Datasmith::DisplayOptions(const TStrongObjectPtr<UObject> & Options,const FDisplayParameters & Parameters={})
```

[Разбор связанной реализации](symbols-0196.md#sym-195150)

<a id="sym-195951"></a>

## SDatasmithOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 16 · function

```
SDatasmithOptionsWindow::SLATE_BEGIN_ARGS(SDatasmithOptionsWindow)
```

AST · строки 16–19

```
17 Инициализирует — : _FileFormatVersion(0.f) , _bAskForSameOption(false)
19 Пустое тело функции.
```

<a id="sym-195952"></a>

## SDatasmithOptionsWindow::Construct

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 38 · prototype

```
void SDatasmithOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0196.md#sym-195151)

<a id="sym-195953"></a>

## SDatasmithOptionsWindow::SupportsKeyboardFocus

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 40 · function

```
bool SDatasmithOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-195954"></a>

## SDatasmithOptionsWindow::OnKeyDown

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 42 · function

```
FReply SDatasmithOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 42–50

```
44 Если (InKeyEvent.GetKey() == EKeys::Escape)
46   Возвращает OnCancel()
49 Возвращает FReply::Unhandled()
```

<a id="sym-195955"></a>

## SDatasmithOptionsWindow::ShouldImport

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 52 · function

```
bool SDatasmithOptionsWindow::ShouldImport() const
```

AST · строки 52–55

```
54 Возвращает bShouldProceed
```

<a id="sym-195956"></a>

## SDatasmithOptionsWindow::UseSameOptions

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 57 · function

```
bool SDatasmithOptionsWindow::UseSameOptions() const
```

AST · строки 57–60

```
59 Возвращает bUseSameOptions
```

<a id="sym-195957"></a>

## SDatasmithOptionsWindow::GetDocumentationURL

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 62 · function

```
const FString & SDatasmithOptionsWindow::GetDocumentationURL()
```

Границы Ctags · строки 62–62

```
62 Возвращает DocumentationURL
```

<a id="sym-195958"></a>

## SDatasmithOptionsWindow::OnProceed

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 65 · function

```
FReply SDatasmithOptionsWindow::OnProceed()
```

AST · строки 65–73

```
67 Записывает в bShouldProceed значение true
68 Если (Window.IsValid())
70   Вызывает Window.Pin()->RequestDestroyWindow()
72 Возвращает FReply::Handled()
```

<a id="sym-195959"></a>

## SDatasmithOptionsWindow::OnCancel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 75 · function

```
FReply SDatasmithOptionsWindow::OnCancel()
```

AST · строки 75–84

```
77 Записывает в bShouldProceed значение false
78 Записывает в bUseSameOptions значение false
79 Если (Window.IsValid())
81   Вызывает Window.Pin()->RequestDestroyWindow()
83 Возвращает FReply::Handled()
```

<a id="sym-195960"></a>

## SDatasmithOptionsWindow::OnHelp

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 86 · prototype

```
FReply SDatasmithOptionsWindow::OnHelp(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0196.md#sym-195153)

<a id="sym-195961"></a>

## SDatasmithOptionsWindow::OnSameOptionToggle

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 88 · prototype

```
void SDatasmithOptionsWindow::OnSameOptionToggle(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0196.md#sym-195152)

<a id="sym-195962"></a>

## SDatasmithOptionsWindow::ConstructWarningWidget

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithImportOptionsWindow.h, строка 90 · prototype

```
TSharedRef<class SCompoundWidget> SDatasmithOptionsWindow::ConstructWarningWidget(float FileVersion,FText FileSDKVersion)
```

[Разбор связанной реализации](symbols-0196.md#sym-195154)

<a id="sym-195963"></a>

## FDatasmithStyle::Initialize

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 13 · prototype

```
void FDatasmithStyle::Initialize()
```

[Разбор связанной реализации](symbols-0196.md#sym-195163)

<a id="sym-195964"></a>

## FDatasmithStyle::Shutdown

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 14 · prototype

```
void FDatasmithStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0196.md#sym-195164)

<a id="sym-195965"></a>

## FDatasmithStyle::Get

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 15 · prototype

```
const ISlateStyle & FDatasmithStyle::Get()
```

[Разбор связанной реализации](symbols-0196.md#sym-195169)

<a id="sym-195966"></a>

## FDatasmithStyle::GetStyleSetName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 16 · prototype

```
FName FDatasmithStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0196.md#sym-195165)

<a id="sym-195967"></a>

## FDatasmithStyle::GetContextName

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 17 · prototype

```
FName FDatasmithStyle::GetContextName()
```

[Разбор связанной реализации](symbols-0196.md#sym-195166)

<a id="sym-195968"></a>

## FDatasmithStyle::SetIcon

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 20 · prototype

```
void FDatasmithStyle::SetIcon(const FString & StyleName,const FString & ResourcePath)
```

[Разбор связанной реализации](symbols-0196.md#sym-195168)

Комментарий исходника

```
Adds an icon (.png in the given ResourcePath) with the given style name to this style set
```

<a id="sym-195969"></a>

## FDatasmithStyle::Create

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UI/DatasmithStyle.h, строка 23 · prototype

```
TUniquePtr<class FSlateStyleSet> FDatasmithStyle::Create()
```

[Разбор связанной реализации](symbols-0196.md#sym-195167)

<a id="sym-195970"></a>

## UUVGenerationFlattenMapping::GenerateFlattenMappingUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UVTools/UVGenerationFlattenMapping.h, строка 20 · prototype

```
void UUVGenerationFlattenMapping::GenerateFlattenMappingUVs(UStaticMesh * InStaticMesh,int32 UVChannel,float AngleThreshold=66.f)
```

[Разбор связанной реализации](symbols-0196.md#sym-195213)

<a id="sym-195971"></a>

## UUVGenerationFlattenMapping::GenerateUVs

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UVTools/UVGenerationFlattenMapping.h, строка 22 · prototype

```
void UUVGenerationFlattenMapping::GenerateUVs(FMeshDescription & InMesh,int32 UVChannel,bool bRemoveDegenerate,float AngleThreshold=66.f)
```

[Разбор связанной реализации](symbols-0196.md#sym-195214)

<a id="sym-195972"></a>

## UUVGenerationFlattenMapping::GetOverlappingCornersRemapping

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UVTools/UVGenerationFlattenMapping.h, строка 26 · prototype

```
TArray<int32> UUVGenerationFlattenMapping::GetOverlappingCornersRemapping(const FMeshDescription & InMeshDescription,bool bRemoveDegenerates)
```

[Разбор связанной реализации](symbols-0196.md#sym-195216)

<a id="sym-195973"></a>

## UVGenerationUtils::GetNextOpenUVChannel

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UVTools/UVGenerationUtils.h, строка 16 · prototype

```
int32 UVGenerationUtils::GetNextOpenUVChannel(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0196.md#sym-195217)

Комментарий исходника

```
Returns the index of the next open UV channel, existing channels filled with default values are considered open.
If no open channel is found, returns -1.
```

<a id="sym-195974"></a>

## UVGenerationUtils::SetupGeneratedLightmapUVResolution

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/UVTools/UVGenerationUtils.h, строка 24 · prototype

```
void UVGenerationUtils::SetupGeneratedLightmapUVResolution(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0196.md#sym-195218)

Комментарий исходника

```
Setup the a good lightmap minimal resolution for the given static mesh LOD in its build settings.

@param StaticMesh	The StaticMesh being set up
@param LODIndex		The LOD being set up.
```

<a id="sym-195975"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmithImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-195976"></a>

## FDatasmithImporterUtils::LoadDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 37 · prototype

```
TSharedPtr<IDatasmithScene> FDatasmithImporterUtils::LoadDatasmithScene(UDatasmithScene * DatasmithSceneAsset)
```

[Разбор связанной реализации](symbols-0196.md#sym-195276)

Комментарий исходника

```
Loads an IDatasmithScene from a UDatasmithScene
```

<a id="sym-195977"></a>

## FDatasmithImporterUtils::SaveDatasmithScene

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 40 · prototype

```
void FDatasmithImporterUtils::SaveDatasmithScene(TSharedRef<IDatasmithScene> DatasmithScene,UDatasmithScene * DatasmithSceneAsset)
```

[Разбор связанной реализации](symbols-0196.md#sym-195277)

Комментарий исходника

```
Saves an IDatasmithScene into a UDatasmithScene
```

<a id="sym-195978"></a>

## FDatasmithImporterUtils::CreateImportSceneActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 43 · prototype

```
ADatasmithSceneActor * FDatasmithImporterUtils::CreateImportSceneActor(FDatasmithImportContext & ImportContext,FTransform WorldTransform)
```

[Разбор связанной реализации](symbols-0196.md#sym-195278)

Комментарий исходника

```
Spawns a ADatasmithSceneActor and adds it to the ImportContext
```

<a id="sym-195979"></a>

## FDatasmithImporterUtils::FindSceneActors

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 50 · prototype

```
TArray<ADatasmithSceneActor * > FDatasmithImporterUtils::FindSceneActors(UWorld * World,UDatasmithScene * DatasmithScene)
```

[Разбор связанной реализации](symbols-0196.md#sym-195279)

Комментарий исходника

```
Finds all the ADatasmithSceneActor in the world that refers to the given scene
@param World			    Scope of the search
@param DatasmithScene    SceneActor must reference this scene to be included
```

<a id="sym-195980"></a>

## FDatasmithImporterUtils::DeleteNonImportedDatasmithElementFromSceneActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 59 · prototype

```
void FDatasmithImporterUtils::DeleteNonImportedDatasmithElementFromSceneActor(ADatasmithSceneActor & SourceSceneActor,ADatasmithSceneActor & DestinationSceneActor,const TSet<FName> & IgnoredDatasmithElements)
```

[Разбор связанной реализации](symbols-0196.md#sym-195281)

Комментарий исходника

```
Delete non imported datasmith elements (actors and components) from a Datasmith Scene Actor hierarchy

@param SourceSceneActor           The scene on which the actors where imported
@param DestinationSceneActor      The scene on which the actors will be deleted
@param IgnoredDatasmithElements   The Datasmith actors that shouldn't be deleted if they aren't imported
```

<a id="sym-195981"></a>

## FDatasmithImporterUtils::DeleteActor

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 66 · prototype

```
void FDatasmithImporterUtils::DeleteActor(AActor & Actor)
```

[Разбор связанной реализации](symbols-0196.md#sym-195283)

Комментарий исходника

```
Delete an actor
Remove it from the it's level, mark it pending kill and move it the transient package to avoid any potential name collision
@param Actor The actor to delete
```

<a id="sym-195982"></a>

## FDatasmithImporterUtils::FindAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 74 · prototype

```
ObjectType * FDatasmithImporterUtils::FindAsset(const FDatasmithAssetsImportContext & AssetsContext,const TCHAR * ObjectPathName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196027)

Комментарий исходника

```
Finds a UStaticMesh, UTexture or UMaterialInterface.
Relative paths are resolved based on the AssetsContext.
Absolute paths are sent through FDatasmithImporterUtils::FindObject.
```

<a id="sym-195983"></a>

## FDatasmithImporterUtils::FindObject

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 85 · prototype

```
ObjectType * FDatasmithImporterUtils::FindObject(const UPackage * ParentPackage,const FString & ObjectName)
```

[Разбор связанной реализации](symbols-0197.md#sym-196029)

Комментарий исходника

```
Find an object with a given name in a package
Use FSoftObjectPath to perform the search
Load the package /ParentPackage/ObjectName if it exists and is not in memory yet

@param	ParentPackage				Parent package to look in
@param	ObjectName					Name of object to look for
```

<a id="sym-195984"></a>

## FDatasmithImporterUtils::AddUniqueLayersToWorld

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 93 · prototype

```
void FDatasmithImporterUtils::AddUniqueLayersToWorld(UWorld * World,const TSet<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-0196.md#sym-195286)

Комментарий исходника

```
Add a layer to the world if there is no other layer with the same name

@param World			The world to which the layers will be added
@param LayerNames	The name of the layers to be added
```

<a id="sym-195985"></a>

## FDatasmithImporterUtils::GetAssetNameMaxCharCount

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 102 · prototype

```
int32 FDatasmithImporterUtils::GetAssetNameMaxCharCount(const UPackage * ParentPackage)
```

[Разбор связанной реализации](symbols-0196.md#sym-195287)

Комментарий исходника

```
Try to compute a char budget for asset names, including FNames constraints, OS constraints,
parent package, and user defined limitation.

@param ParentPackage destination of the asset (Package path consume a part of the budget)
@return An estimation of the budget for asset names
```

<a id="sym-195986"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 112 · prototype

```
bool FDatasmithImporterUtils::CanCreateAsset(const UPackage * Package,const FString & AssetName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0197.md#sym-196030)

Комментарий исходника

```
@param Package			Package to create the asset in
@param AssetName			The name of the asset to create
@param OutFailReason		Text containing explanation about failure
Given a package, a name and a class, check if an existing asset with a different class
would not prevent the creation of such asset. A special report is done for object redirector
```

<a id="sym-195987"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 122 · function

```
bool FDatasmithImporterUtils::CanCreateAsset(const FString & AssetPathName,FText & OutFailReason)
```

AST · строки 122–125

```
124 Возвращает CanCreateAsset( AssetPathName, ObjectType::StaticClass(), OutFailReason )
```

<a id="sym-195988"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 135 · prototype

```
bool FDatasmithImporterUtils::CanCreateAsset(const FString & AssetPathName,const UClass * AssetClass,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0196.md#sym-195288)

Комментарий исходника

```
@param AssetPathName		Full path name of the asset to create
@param AssetClass		Class of the asset to create
@param OutFailReason		Text containing explanation about failure
Returns true if the asset can be safely created
Given a path and a class, check if an existing asset with a different class
would not prevent the creation of such asset. A special report is done for object redirector
```

<a id="sym-195989"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 144 · prototype

```
EAssetCreationStatus FDatasmithImporterUtils::CanCreateAsset(const FString & AssetPathName,const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0196.md#sym-195289)

Комментарий исходника

```
@param AssetPathName		Full path name of the asset to create
@param AssetClass		Class of the asset to create
Returns a state from the creation enumeration, EAssetCreationStatus.
Given a path and a class, check if an existing asset with a different class
would not prevent the creation of such asset.
```

<a id="sym-195990"></a>

## FDatasmithImporterUtils::CanCreateAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 151 · function

```
EAssetCreationStatus FDatasmithImporterUtils::CanCreateAsset(const FString & AssetPathName)
```

AST · строки 151–154

```
153 Возвращает CanCreateAsset(AssetPathName, ObjectType::StaticClass())
```

<a id="sym-195991"></a>

## FDatasmithImporterUtils::FindDatasmithSceneForAsset

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 159 · prototype

```
UDatasmithScene * FDatasmithImporterUtils::FindDatasmithSceneForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0196.md#sym-195290)

Комментарий исходника

```
Finds the UDatasmithScene for which the Asset belongs to.
```

<a id="sym-195992"></a>

## FDatasmithImporterUtils::GetDatasmithElementId

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 161 · prototype

```
FName FDatasmithImporterUtils::GetDatasmithElementId(UObject * Object)
```

[Разбор связанной реализации](symbols-0196.md#sym-195291)

<a id="sym-195993"></a>

## FDatasmithImporterUtils::GetDatasmithElementIdString

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 162 · prototype

```
FString FDatasmithImporterUtils::GetDatasmithElementIdString(UObject * Object)
```

[Разбор связанной реализации](symbols-0196.md#sym-195292)

<a id="sym-195994"></a>

## FDatasmithImporterUtils::FillSceneElement

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 169 · prototype

```
void FDatasmithImporterUtils::FillSceneElement(TSharedPtr<IDatasmithScene> & SceneElement,const TArray<AActor * > & RootActors)
```

[Разбор связанной реализации](symbols-0196.md#sym-195304)

Комментарий исходника

```
Converts AActor objects into DatasmithActorElement objects and add them to a DatasmithScene
@param SceneElement		DatasmithScene to populate
@param RootActors		Array of root actors to convert and add to the DatasmithScene
```

<a id="sym-195995"></a>

## FDatasmithImporterUtils::GetOrderedListOfMaterialsReferencedByMaterials

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 181 · prototype

```
TArray<FFunctionAndMaterialsThatUseIt> FDatasmithImporterUtils::GetOrderedListOfMaterialsReferencedByMaterials(TSharedPtr<IDatasmithScene> & SceneElement)
```

Комментарий исходника

```
Finds all materials that are referenced by other materials in the scene and returns a list ordered
by dependencies, making sure that materials referencing other materials in the list will come after.
The list also include the direct parents (materials or functions) that are using the functions.

@param SceneElement		DatasmithScene holding the materials.
```

<a id="sym-195996"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::FDatasmithMaterialImportIterator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 186 · prototype

```
FDatasmithImporterUtils::FDatasmithMaterialImportIterator::FDatasmithMaterialImportIterator(const FDatasmithImportContext & InImportContext)
```

[Разбор связанной реализации](symbols-0196.md#sym-195307)

<a id="sym-195997"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator ++

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 189 · prototype

```
FDatasmithMaterialImportIterator & FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator ++()
```

[Разбор связанной реализации](symbols-0196.md#sym-195309)

Комментарий исходника

```
Advances the iterator to the next element.
```

<a id="sym-195998"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator bool

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 192 · prototype

```
FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator bool() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195310)

Комментарий исходника

```
conversion to "bool" returning true if the iterator is valid.
```

<a id="sym-195999"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator !

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 195 · function

```
bool FDatasmithImporterUtils::FDatasmithMaterialImportIterator::operator !() const
```

AST · строки 195–198

```
197 Возвращает !(bool)*this
```

<a id="sym-196000"></a>

## FDatasmithImporterUtils::FDatasmithMaterialImportIterator::Value

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/Public/Utility/DatasmithImporterUtils.h, строка 201 · prototype

```
const TSharedPtr<IDatasmithBaseMaterialElement> & FDatasmithImporterUtils::FDatasmithMaterialImportIterator::Value() const
```

[Разбор связанной реализации](symbols-0196.md#sym-195311)

Комментарий исходника

```
Const Accessor.
```

