# Записи 1080001–1081000

[По модулям](README.md) · [Предыдущий том](symbols-1080.md) · [Следующий том](symbols-1082.md)

<a id="sym-1080001"></a>

## FPropertyValueImpl::SetOnPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 796 · function

```
void FPropertyValueImpl::SetOnPropertyResetToDefault(const FSimpleDelegate & InOnPropertyResetToDefault)
```

AST · строки 796–802

```
798 Если (PropertyNode.IsValid())
800   Вызывает PropertyNode.Pin()->OnPropertyResetToDefault().Add(InOnPropertyResetToDefault)
```

<a id="sym-1080002"></a>

## FPropertyValueImpl::SetOnCanItemChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 804 · function

```
void FPropertyValueImpl::SetOnCanItemChange(const FCanPropertyItemChange & InDelegate)
```

AST · строки 804–810

```
806 Если (PropertyNode.IsValid())
808   Записывает в PropertyNode.Pin()->OnCanItemChangeEvent() значение InDelegate
```

<a id="sym-1080003"></a>

## FPropertyValueImpl::CanItemChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 812 · function

```
bool FPropertyValueImpl::CanItemChange(EPropertyChangeType::Type Type,int32 Index)
```

AST · строки 812–832

```
814 Если (const TSharedPtr<FPropertyNode> Node = PropertyNode.Pin())
816   Объявляет — const FCanPropertyItemChange& Event = Node->OnCanItemChangeEvent();
817   Если (Event.IsBound())
819     Объявляет — FCanPropertyItemChangeRetType Result = Event.Execute(Type, Index);
820     Если (Result.HasError())
822       Объявляет — const FPropertyChangeBlocked& ErrorEvent = Node->OnChangeBlockedEvent();
823       Вызывает ErrorEvent.Broadcast(Node->GetProperty(), Result.GetError())
824       Возвращает false
827     Возвращает Result.GetValue()
831 Возвращает true
```

<a id="sym-1080004"></a>

## FPropertyValueImpl::SetOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 834 · function

```
FDelegateHandle FPropertyValueImpl::SetOnChangeBlocked(const FPropertyChangeBlocked::FDelegate & InDelegate)
```

AST · строки 834–842

```
836 Если (PropertyNode.IsValid())
838   Возвращает PropertyNode.Pin()->OnChangeBlockedEvent().Add(InDelegate)
841 Возвращает { }
```

<a id="sym-1080005"></a>

## FPropertyValueImpl::UnregisterOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 844 · function

```
void FPropertyValueImpl::UnregisterOnChangeBlocked(FDelegateHandle Handle)
```

AST · строки 844–850

```
846 Если (PropertyNode.IsValid())
848   Вызывает PropertyNode.Pin()->OnChangeBlockedEvent().Remove(Handle)
```

<a id="sym-1080006"></a>

## FPropertyValueImpl::SetOnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 852 · function

```
FDelegateHandle FPropertyValueImpl::SetOnRebuildChildren(const FSimpleDelegate & InOnRebuildChildren)
```

AST · строки 852–859

```
854 Если ( PropertyNode.IsValid() )
856   Возвращает PropertyNode.Pin()->OnRebuildChildren().Add(InOnRebuildChildren)
858 Возвращает {}
```

<a id="sym-1080007"></a>

## FPropertyValueImpl::UnregisterOnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 861 · function

```
void FPropertyValueImpl::UnregisterOnRebuildChildren(FDelegateHandle Handle)
```

AST · строки 861–867

```
863 Если (PropertyNode.IsValid())
865   Вызывает PropertyNode.Pin()->OnRebuildChildren().Remove(Handle)
```

<a id="sym-1080008"></a>

## GetArrayPropertyLastValidIndex

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 875 · function

```
int32 GetArrayPropertyLastValidIndex(FObjectPropertyNode * InObjectNode,const FString & InArrayName)
```

AST · строки 875–914

```
877 Объявляет — int32 ClampMax = MAX_int32;
879 Вызывает check(InObjectNode->GetNumObjects() == 1)
880 Объявляет — UObject* ParentObject = InObjectNode->GetUObject(0);
883 Объявляет — FProperty* FoundProperty = nullptr;
884 Цикл — for( TFieldIterator<FProperty> It(ParentObject->GetClass()); It; ++It )
886   Объявляет — FProperty* CurProp = *It;
887   Если (CurProp->GetName()==InArrayName)
889     Записывает в FoundProperty значение CurProp
890     Выходит из ближайшего цикла или switch — break;
894 Если (FoundProperty && (FoundProperty->ArrayDim == 1))
896   Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>( FoundProperty );
897   Если (ArrayProperty)
899     Объявляет — uint8* PropertyAddressBase = ArrayProperty->ContainerPtrToValuePtr<uint8>(ParentObject);
900     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, PropertyAddressBase);
901     Записывает в ClampMax значение ArrayHelper.Num() - 1
903   Иначе
905     Вызывает UE_LOGF(LogPropertyNode, Warning, "The property (%ls) passed for array clamping use is not an array.  Clamp will only ensure greater than zero.", *InArrayName)
908 Иначе
910   Вызывает UE_LOGF(LogPropertyNode, Warning, "The property (%ls) passed for array clamping was not found.  Clamp will only ensure greater than zero.", *InArrayName)
913 Возвращает ClampMax
```

<a id="sym-1080009"></a>

## FPropertyValueImpl::GetValueAsString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 917 · function

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsString(FString & OutString,EPropertyPortFlags PortFlags) const
```

AST · строки 917–934

```
919 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
921 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Success;
923 Если ( PropertyNodePin.IsValid() )
925   Объявляет — const bool bAllowAlternateDisplayValue = false;
926   Записывает в Res значение PropertyNodePin->GetPropertyValueString( OutString, bAllowAlternateDisplayValue, PortFlags )
928 Иначе
930   Записывает в Res значение FPropertyAccess::Fail
933 Возвращает Res
```

<a id="sym-1080010"></a>

## FPropertyValueImpl::GetValueAsDisplayString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 936 · function

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsDisplayString(FString & OutString,EPropertyPortFlags PortFlags) const
```

AST · строки 936–953

```
938 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
940 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Success;
942 Если ( PropertyNodePin.IsValid() )
944   Объявляет — const bool bAllowAlternateDisplayValue = true;
945   Записывает в Res значение PropertyNodePin->GetPropertyValueString(OutString, bAllowAlternateDisplayValue, PortFlags)
947 Иначе
949   Записывает в Res значение FPropertyAccess::Fail
952 Возвращает Res
```

<a id="sym-1080011"></a>

## FPropertyValueImpl::GetValueAsText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 955 · function

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsText(FText & OutText) const
```

AST · строки 955–971

```
957 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
959 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Success;
961 Если ( PropertyNodePin.IsValid() )
963   Записывает в Res значение PropertyNodePin->GetPropertyValueText( OutText, false/*bAllowAlternateDisplayValue*/ )
965 Иначе
967   Записывает в Res значение FPropertyAccess::Fail
970 Возвращает Res
```

<a id="sym-1080012"></a>

## FPropertyValueImpl::GetValueAsDisplayText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 973 · function

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsDisplayText(FText & OutText) const
```

AST · строки 973–989

```
975 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
977 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Success;
979 Если ( PropertyNodePin.IsValid() )
981   Записывает в Res значение PropertyNodePin->GetPropertyValueText( OutText, true/*bAllowAlternateDisplayValue*/ )
983 Иначе
985   Записывает в Res значение FPropertyAccess::Fail
988 Возвращает Res
```

<a id="sym-1080013"></a>

## FPropertyValueImpl::SetValueAsString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 991 · function

```
FPropertyAccess::Result FPropertyValueImpl::SetValueAsString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 991–1027

```
993 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
995 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
996 Если ( PropertyNodePin.IsValid() )
998   Объявляет — FProperty* NodeProperty = PropertyNodePin->GetProperty();
1000   Объявляет — FString Value = InValue;
1003   Если ( NodeProperty && NodeProperty->IsA( FNameProperty::StaticClass() ) )
1005     Вызывает Value.TrimStartAndEndInline()
1010   Объявляет — FComplexPropertyNode* ParentNode = PropertyNodePin->FindComplexParent();
1012   Объявляет — FString PreviousValue;
1013   Вызывает GetValueAsString( PreviousValue )
1015   Объявляет — const bool bDidValueChange = Value.Len() && (FCString::Strcmp(*PreviousValue, *Value) != 0);
1016   Объявляет — const bool bComingOutOfInteractiveChange = bInteractiveChangeInProgress && ( ( Flags & EPropertyValueSetFlags::InteractiveChange ) != EPropertyValueSetFlags::InteractiveChange );
1018   Если ( ParentNode && ( ParentNode->GetInstancesNum() == 1 || bComingOutOfInteractiveChange || bDidValueChange ) )
1020     Вызывает ImportText( Value, PropertyNodePin.Get(), Flags )
1023   Записывает в Result значение FPropertyAccess::Success
1026 Возвращает Result
```

<a id="sym-1080014"></a>

## FPropertyValueImpl::IsPropertyTypeOf

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1029 · function

```
bool FPropertyValueImpl::IsPropertyTypeOf(FFieldClass * ClassType) const
```

AST · строки 1029–1040

```
1031 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1032 Если ( PropertyNodePin.IsValid() )
1034   Если (FProperty* Property = PropertyNodePin->GetProperty())
1036     Возвращает Property->IsA( ClassType )
1039 Возвращает false
```

<a id="sym-1080015"></a>

## ClampValueFromMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1043 · function

```
Type ClampValueFromMetaData(Type InValue,FPropertyHandleBase & InPropertyHandle)
```

AST · строки 1043–1066

```
1045 Объявляет — Type RetVal = InValue;
1047 Объявляет — const FString& MinString = InPropertyHandle.GetMetaData(TEXT("ClampMin"));
1048 Если (MinString.Len())
1050   Вызывает checkSlow(MinString.IsNumeric())
1051   Объявляет — Type MinValue;
1052   Вызывает TTypeFromString<Type>::FromString(MinValue, *MinString)
1053   Записывает в RetVal значение FMath::Max<Type>(MinValue, RetVal)
1056 Объявляет — const FString& MaxString = InPropertyHandle.GetMetaData(TEXT("ClampMax"));
1057 Если (MaxString.Len())
1059   Вызывает checkSlow(MaxString.IsNumeric())
1060   Объявляет — Type MaxValue;
1061   Вызывает TTypeFromString<Type>::FromString(MaxValue, *MaxString)
1062   Записывает в RetVal значение FMath::Min<Type>(MaxValue, RetVal)
1065 Возвращает RetVal
```

<a id="sym-1080016"></a>

## ClampIntegerValueFromMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1069 · function

```
Type ClampIntegerValueFromMetaData(Type InValue,FPropertyHandleBase & InPropertyHandle,FPropertyNode & InPropertyNode)
```

AST · строки 1069–1103

```
1071 Объявляет — Type RetVal = ClampValueFromMetaData<Type>(InValue, InPropertyHandle);
1074 Объявляет — const FString& MultipleString = InPropertyHandle.GetMetaData(TEXT("Multiple"));
1075 Если (MultipleString.Len())
1077   Вызывает check(MultipleString.IsNumeric())
1078   Объявляет — Type MultipleValue;
1079   Вызывает TTypeFromString<Type>::FromString(MultipleValue, *MultipleString)
1080   Если (MultipleValue != 0)
1082     Обновляет RetVal операцией -= с Type(RetVal) % MultipleValue
1087 Объявляет — const FString& ArrayClampString = InPropertyHandle.GetMetaData(TEXT("ArrayClamp"));
1088 Если (ArrayClampString.Len())
1090   Объявляет — FObjectPropertyNode* ObjectPropertyNode = InPropertyNode.FindObjectItemParent();
1091   Если (ObjectPropertyNode && ObjectPropertyNode->GetNumObjects() == 1)
1093     Объявляет — Type LastValidIndex = static_cast<Type>(GetArrayPropertyLastValidIndex(ObjectPropertyNode, ArrayClampString));
1094     Записывает в RetVal значение FMath::Clamp<Type>(RetVal, 0, LastValidIndex)
1096   Иначе
1098     Вызывает UE_LOGF(LogPropertyNode, Warning, "Array Clamping isn't supported in multi-select (Param Name: %ls)", *InPropertyHandle.GetProperty()->GetName())
1102 Возвращает RetVal
```

<a id="sym-1080017"></a>

## FPropertyValueImpl::GetNumChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1106 · function

```
int32 FPropertyValueImpl::GetNumChildren() const
```

AST · строки 1106–1115

```
1108 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1109 Если ( PropertyNodePin.IsValid() )
1111   Возвращает PropertyNodePin->GetNumChildNodes()
1114 Возвращает 0
```

<a id="sym-1080018"></a>

## FPropertyValueImpl::GetPropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1117 · function

```
TSharedPtr<FPropertyNode> FPropertyValueImpl::GetPropertyNode() const
```

Возвращает результат PropertyNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1117–1120

```
1119 Возвращает PropertyNode.Pin()
```

<a id="sym-1080019"></a>

## FPropertyValueImpl::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1122 · function

```
TSharedPtr<FPropertyNode> FPropertyValueImpl::GetChildNode(FName ChildName,bool bRecurse) const
```

AST · строки 1122–1131

```
1124 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1125 Если ( PropertyNodePin.IsValid() )
1127   Возвращает PropertyNodePin->FindChildPropertyNode(ChildName, bRecurse)
1130 Возвращает nullptr
```

<a id="sym-1080020"></a>

## FPropertyValueImpl::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1134 · function

```
TSharedPtr<FPropertyNode> FPropertyValueImpl::GetChildNode(int32 ChildIndex) const
```

AST · строки 1134–1143

```
1136 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1137 Если ( PropertyNodePin.IsValid() && ChildIndex < PropertyNodePin->GetNumChildNodes() )
1139   Возвращает PropertyNodePin->GetChildNode( ChildIndex )
1142 Возвращает nullptr
```

<a id="sym-1080021"></a>

## FPropertyValueImpl::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1145 · function

```
bool FPropertyValueImpl::GetChildNode(const int32 ChildArrayIndex,TSharedPtr<FPropertyNode> & OutChildNode) const
```

AST · строки 1145–1154

```
1147 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1148 Если (PropertyNodePin.IsValid())
1150   Возвращает PropertyNodePin->GetChildNode(ChildArrayIndex, OutChildNode)
1153 Возвращает false
```

<a id="sym-1080022"></a>

## FPropertyValueImpl::ResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1157 · function

```
void FPropertyValueImpl::ResetToDefault()
```

AST · строки 1157–1185

```
1159 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1160 Если ( PropertyNodePin.IsValid() && !PropertyNodePin->IsEditConst() && PropertyNodePin->GetDiffersFromDefault() )
1162   Объявляет — EPropertyValueSetFlags::Type PropertyValueSetFlags = EPropertyValueSetFlags::ResetToDefault;
1165   Объявляет — const FProperty* Property = PropertyNodePin->GetProperty();
1166   Если ((Property && Property->HasAnyPropertyFlags(CPF_InstancedReference)) || (PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::EditInlineNew)))
1169     Обновляет PropertyValueSetFlags операцией |= с EPropertyValueSetFlags::InstanceObjects
1172   Объявляет — const bool bUseDisplayName = false;
1173   Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "PropertyWindowResetToDefault", "Reset to Default") );
1174   Объявляет — TSharedPtr<FPropertyNode>& KeyNode = PropertyNodePin->GetPropertyKeyNode();
1175   Объявляет — UE::CoreUObject::FScopedSetNullOnNonNullable ScopedSetNullOnNonNullable(UE::CoreUObject::EAllowSetNullOnNonNullableBehavior::Enabled);
1176   Если (KeyNode.IsValid())
1178     Вызывает FPropertyValueImpl(KeyNode, NotifyHook, PropertyUtilities.Pin()) .ImportText(KeyNode->GetDefaultValueAsString(bUseDisplayName), PropertyValueSetFlags)
1181   Вызывает ImportText(PropertyNodePin->GetDefaultValueAsString(bUseDisplayName), PropertyValueSetFlags)
1183   Вызывает PropertyNodePin->BroadcastPropertyResetToDefault()
```

<a id="sym-1080023"></a>

## FPropertyValueImpl::DiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1187 · function

```
bool FPropertyValueImpl::DiffersFromDefault() const
```

AST · строки 1187–1196

```
1189 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1190 Если ( PropertyNodePin.IsValid() )
1192   Возвращает PropertyNodePin->GetDiffersFromDefault()
1195 Возвращает false
```

<a id="sym-1080024"></a>

## FPropertyValueImpl::IsEditConst

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1198 · function

```
bool FPropertyValueImpl::IsEditConst() const
```

AST · строки 1198–1207

```
1200 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1201 Если ( PropertyNodePin.IsValid() )
1203   Возвращает PropertyNodePin->IsEditConst()
1206 Возвращает false
```

<a id="sym-1080025"></a>

## FPropertyValueImpl::IsExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1209 · function

```
bool FPropertyValueImpl::IsExpanded() const
```

AST · строки 1209–1218

```
1211 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1212 Если ( PropertyNodePin.IsValid() )
1214   Возвращает PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::Expanded)
1217 Возвращает false
```

<a id="sym-1080026"></a>

## FPropertyValueImpl::SetExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1220 · function

```
void FPropertyValueImpl::SetExpanded(bool bExpanded)
```

AST · строки 1220–1229

```
1222 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1223 Если (PropertyNodePin.IsValid() && PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::CanBeExpanded))
1225   Вызывает PropertyNodePin->SetNodeFlags(EPropertyNodeFlags::Expanded, bExpanded)
1227   Вызывает PropertyNodePin->RequestRebuildChildren()
```

<a id="sym-1080027"></a>

## FPropertyValueImpl::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1231 · function

```
FText FPropertyValueImpl::GetResetToDefaultLabel() const
```

AST · строки 1231–1240

```
1233 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1234 Если ( PropertyNodePin.IsValid() )
1236   Возвращает PropertyNodePin->GetResetToDefaultLabel()
1239 Возвращает FText::GetEmpty()
```

<a id="sym-1080028"></a>

## FPropertyValueImpl::AddChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1242 · function

```
int32 FPropertyValueImpl::AddChild()
```

AST · строки 1242–1457

```
1244 Объявляет — int32 ReturnLogicalIndex = INDEX_NONE;
1246 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1247 Если ( PropertyNodePin.IsValid() )
1249   Объявляет — FProperty* NodeProperty = PropertyNodePin->GetProperty();
1251   Объявляет — FReadAddressList ReadAddresses;
1252   Вызывает PropertyNodePin->GetReadAddress( !!PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, true, false, true )
1253   Если ( ReadAddresses.Num() )
1257     Объявляет — bool bHasChanges = false;
1260     Объявляет — bool bAddedMapEntry = false;
1262     Объявляет — TArray< TMap<FString, int32> > PreAddArrayIndicesPerObject;
1263     Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
1264     Объявляет — TArray< TArray< UObject* > > AffectedInstancesPerObject;
1265     Вызывает AffectedInstancesPerObject.SetNum(ReadAddresses.Num())
1268     Объявляет — TArray<const UObject*> TopLevelObjects;
1269     Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
1272     Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "AddChild", "Add Child") );
1273     Объявляет — FObjectPropertyNode* ObjectNode = PropertyNodePin->FindObjectItemParent();
1274     Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(NodeProperty);
1275     Объявляет — FSetProperty* Set = CastField<FSetProperty>(NodeProperty);
1276     Объявляет — FMapProperty* Map = CastField<FMapProperty>(NodeProperty);
1278     Вызывает check(Array || Set || Map)
1280     Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1282       Объявляет — void* Addr = ReadAddresses.GetAddress(i);
1283       Если ( Addr )
1285         Записывает в bHasChanges значение true
1286         Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1288         Если (!FApp::IsGame())
1290           Если (IsTemplate(Obj))
1292             Вызывает PropertyNodePin->GatherInstancesAffectedByContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Add, AffectedInstancesPerObject[i])
1296         Если (Obj)
1298           Вызывает TopLevelObjects.Add(Obj)
1302         Вызывает PreAddArrayIndicesPerObject.Add(TMap<FString, int32>())
1303         Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(PreAddArrayIndicesPerObject[i], PropertyNodePin.Get())
1307     Если ( bHasChanges )
1309       Объявляет — TSet< UObject* > AllAffectedInstances;
1310       Перебор — for (const TArray<UObject*>& AffectedInstances : AffectedInstancesPerObject)
1312         Вызывает AllAffectedInstances.Append(AffectedInstances)
1316       Вызывает PropertyNodePin->NotifyPreChange(NodeProperty, NotifyHook, AllAffectedInstances)
1318       Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
1320         Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(NodeProperty, EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
1321         Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(PreAddArrayIndicesPerObject)
1322         Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
1325       Цикл — for (int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1327         Объявляет — void* Addr = ReadAddresses.GetAddress(i);
1328         Если ( Addr )
1331           Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
1332           Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[i], PropertyNodePin.Get())
1334           Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1335           Если (Obj)
1337             Если (IsTemplate(Obj) && !FApp::IsGame())
1339               Вызывает PropertyNodePin->PropagateContainerPropertyChange(Obj, Addr, AffectedInstancesPerObject[i], EPropertyArrayChangeType::Add, -1)
1342             Вызывает TopLevelObjects.Add(Obj)
1345           Объявляет — int32 Index = INDEX_NONE;
1349           Объявляет — UObject* NewItemOuter = Obj;
1350           Если (const UObject* InstanceFromIDO = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(NewItemOuter))
1352             Записывает в NewItemOuter значение const_cast<UObject*>(InstanceFromIDO)
1356           Объявляет — EObjectFlags MaskedOuterFlags = RF_NoFlags;
1357           Если (NewItemOuter)
1359             Записывает в MaskedOuterFlags значение NewItemOuter->GetMaskedFlags(RF_PropagateToSubObjects)
1360             Если (NewItemOuter->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1362               Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
1366           Если (Array)
1368             Вызывает Array->PerformOperationWithSetter(Obj, Addr, [NewItemOuter, Array, &Index, &ReturnLogicalIndex, MaskedOuterFlags](void* DirectAddress) { FScriptArrayHelper ArrayHelper(Array, DirectAddress); Index = ArrayHelper.AddValue(); ReturnLogicalIndex = Index; // check whether the inner type is flagged as a non-nullable. if so, create it. FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(Array->Inner); if (InnerObjectProperty && InnerObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !InnerObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract)) { UObject* NewItem = NewObject<UObject>(NewItemOuter, InnerObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags); InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), NewItem); } })
1383           Иначе
1383             Если (Set)
1385               Вызывает Set->PerformOperationWithSetter(Obj, Addr, [NewItemOuter, Set, &Index, &ReturnLogicalIndex, MaskedOuterFlags](void* DirectAddress) { FScriptSetHelper SetHelper(Set, DirectAddress); Index = SetHelper.AddDefaultValue_Invalid_NeedsRehash(); ReturnLogicalIndex = SetHelper.FindLogicalIndex(Index); // check whether the element type is flagged as a non-nullable. if so, create it. FObjectProperty* ElementObjectProperty = CastField<FObjectProperty>(Set->ElementProp); if (ElementObjectProperty && ElementObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !ElementObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract)) { UObject* NewItem = NewObject<UObject>(NewItemOuter, ElementObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags); ElementObjectProperty->SetObjectPropertyValue(SetHelper.GetElementPtr(Index), NewItem); } SetHelper.Rehash(); })
1402             Иначе
1402               Если (Map)
1404                 Вызывает Map->PerformOperationWithSetter(Obj, Addr, [NewItemOuter, Map, &Index, &bAddedMapEntry, &ReturnLogicalIndex, MaskedOuterFlags](void* DirectAddress) { FScriptMapHelper MapHelper(Map, DirectAddress); Index = MapHelper.AddDefaultValue_Invalid_NeedsRehash(); ReturnLogicalIndex = MapHelper.FindLogicalIndex(Index); // check whether the key or value type is flagged as a non-nullable. if so, create it. { FObjectProperty* KeyObjectProperty = CastField<FObjectProperty>(Map->KeyProp); if (KeyObjectProperty && KeyObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !KeyObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract)) { UObject* NewItem = NewObject<UObject>(NewItemOuter, KeyObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags); KeyObjectProperty->SetObjectPropertyValue(MapHelper.GetKeyPtr(Index), NewItem); } } { FObjectProperty* ValueObjectProperty = CastField<FObjectProperty>(Map->ValueProp); if (ValueObjectProperty && ValueObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !ValueObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract)) { UObject* NewItem = NewObject<UObject>(NewItemOuter, ValueObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags); ValueObjectProperty->SetObjectPropertyValue(MapHelper.GetValuePtr(Index), NewItem); } } MapHelper.Rehash(); bAddedMapEntry = true; })
1434           Вызывает ArrayIndicesPerObject[i].Add(NodeProperty->GetName(), Index)
1438       Объявляет — FPropertyChangedEvent ChangeEvent(NodeProperty, EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
1439       Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1440       Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
1443       Вызывает PropertyNodePin->NotifyPostChange(ChangeEvent, NotifyHook)
1445       Если (PropertyUtilities.IsValid())
1447         Вызывает PropertyNodePin->FixPropertiesInEvent(ChangeEvent)
1448         Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
1451       Вызывает PropertyNodePin->RebuildChildren()
1456 Возвращает ReturnLogicalIndex
```

<a id="sym-1080029"></a>

## FPropertyValueImpl::AddChild::__anonfdc755b40802

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1369 · function

```
FPropertyValueImpl::AddChild::__anonfdc755b40802(void* DirectAddress)
```

Лямбда AST · строки 1369–1381

```
1368 Захват лямбды — [NewItemOuter, Array, &Index, &ReturnLogicalIndex, MaskedOuterFlags]
1370 Объявляет — FScriptArrayHelper ArrayHelper(Array, DirectAddress);
1371 Записывает в Index значение ArrayHelper.AddValue()
1372 Записывает в ReturnLogicalIndex значение Index
1375 Объявляет — FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(Array->Inner);
1376 Если (InnerObjectProperty && InnerObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !InnerObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract))
1378   Объявляет — UObject* NewItem = NewObject<UObject>(NewItemOuter, InnerObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags);
1379   Вызывает InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), NewItem)
```

<a id="sym-1080030"></a>

## FPropertyValueImpl::AddChild::__anonfdc755b40902

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1386 · function

```
FPropertyValueImpl::AddChild::__anonfdc755b40902(void* DirectAddress)
```

Лямбда AST · строки 1386–1400

```
1385 Захват лямбды — [NewItemOuter, Set, &Index, &ReturnLogicalIndex, MaskedOuterFlags]
1387 Объявляет — FScriptSetHelper SetHelper(Set, DirectAddress);
1388 Записывает в Index значение SetHelper.AddDefaultValue_Invalid_NeedsRehash()
1389 Записывает в ReturnLogicalIndex значение SetHelper.FindLogicalIndex(Index)
1392 Объявляет — FObjectProperty* ElementObjectProperty = CastField<FObjectProperty>(Set->ElementProp);
1393 Если (ElementObjectProperty && ElementObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !ElementObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract))
1395   Объявляет — UObject* NewItem = NewObject<UObject>(NewItemOuter, ElementObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags);
1396   Вызывает ElementObjectProperty->SetObjectPropertyValue(SetHelper.GetElementPtr(Index), NewItem)
1399 Вызывает SetHelper.Rehash()
```

<a id="sym-1080031"></a>

## FPropertyValueImpl::AddChild::__anonfdc755b40a02

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1405 · function

```
FPropertyValueImpl::AddChild::__anonfdc755b40a02(void* DirectAddress)
```

Лямбда AST · строки 1405–1431

```
1404 Захват лямбды — [NewItemOuter, Map, &Index, &bAddedMapEntry, &ReturnLogicalIndex, MaskedOuterFlags]
1406 Объявляет — FScriptMapHelper MapHelper(Map, DirectAddress);
1407 Записывает в Index значение MapHelper.AddDefaultValue_Invalid_NeedsRehash()
1408 Записывает в ReturnLogicalIndex значение MapHelper.FindLogicalIndex(Index)
1412 Объявляет — FObjectProperty* KeyObjectProperty = CastField<FObjectProperty>(Map->KeyProp);
1413 Если (KeyObjectProperty && KeyObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !KeyObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract))
1415   Объявляет — UObject* NewItem = NewObject<UObject>(NewItemOuter, KeyObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags);
1416   Вызывает KeyObjectProperty->SetObjectPropertyValue(MapHelper.GetKeyPtr(Index), NewItem)
1421 Объявляет — FObjectProperty* ValueObjectProperty = CastField<FObjectProperty>(Map->ValueProp);
1422 Если (ValueObjectProperty && ValueObjectProperty->HasAnyPropertyFlags(CPF_NonNullable) && !ValueObjectProperty->PropertyClass->HasAnyClassFlags(CLASS_Abstract))
1424   Объявляет — UObject* NewItem = NewObject<UObject>(NewItemOuter, ValueObjectProperty->PropertyClass, NAME_None, MaskedOuterFlags);
1425   Вызывает ValueObjectProperty->SetObjectPropertyValue(MapHelper.GetValuePtr(Index), NewItem)
1429 Вызывает MapHelper.Rehash()
1430 Записывает в bAddedMapEntry значение true
```

<a id="sym-1080032"></a>

## FPropertyValueImpl::ClearChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1459 · function

```
void FPropertyValueImpl::ClearChildren()
```

AST · строки 1459–1638

```
1461 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
1462 Если ( PropertyNodePin.IsValid() )
1464   Объявляет — FProperty* NodeProperty = PropertyNodePin->GetProperty();
1466   Объявляет — FReadAddressList ReadAddresses;
1467   Вызывает PropertyNodePin->GetReadAddress( !!PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, true, //bComparePropertyContents false, //bObjectForceCompare true )
1472   Если ( ReadAddresses.Num() )
1476     Объявляет — bool bHasChanges = false;
1479     Объявляет — TArray<const UObject*> TopLevelObjects;
1480     Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
1482     Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
1483     Объявляет — TArray< TArray< UObject* > > AffectedInstancesPerObject;
1484     Вызывает AffectedInstancesPerObject.SetNum(ReadAddresses.Num())
1487     Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "ClearChildren", "Clear Children") );
1488     Объявляет — FObjectPropertyNode* ObjectNode = PropertyNodePin->FindObjectItemParent();
1489     Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(NodeProperty);
1490     Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(NodeProperty);
1491     Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(NodeProperty);
1493     Вызывает check(ArrayProperty || SetProperty || MapProperty)
1495     Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1497       Объявляет — void* Addr = ReadAddresses.GetAddress(i);
1498       Если ( Addr )
1500         Записывает в bHasChanges значение true
1502         Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1503         Если (!FApp::IsGame())
1505           Если (IsTemplate(Obj))
1507             Вызывает PropertyNodePin->GatherInstancesAffectedByContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Clear, AffectedInstancesPerObject[i])
1511         Если (Obj)
1513           Вызывает TopLevelObjects.Add(Obj)
1517         Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
1518         Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[i], PropertyNodePin.Get())
1522     Если (bHasChanges)
1524       Объявляет — TSet< UObject* > AllAffectedInstances;
1525       Перебор — for (const TArray<UObject*>& AffectedInstances : AffectedInstancesPerObject)
1527         Вызывает AllAffectedInstances.Append(AffectedInstances)
1531       Вызывает PropertyNodePin->NotifyPreChange(NodeProperty, NotifyHook, AllAffectedInstances)
1533       Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
1535         Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(NodeProperty, EPropertyChangeType::ArrayClear, MakeArrayView(TopLevelObjects));
1536         Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1537         Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
1540       Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1542         Объявляет — void* Addr = ReadAddresses.GetAddress(i);
1543         Если ( Addr )
1545           Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1546           Если (Obj)
1548             Если (IsTemplate(Obj) && !FApp::IsGame())
1550               Вызывает PropertyNodePin->PropagateContainerPropertyChange(Obj, Addr, AffectedInstancesPerObject[i], EPropertyArrayChangeType::Clear, -1)
1554           Если (ArrayProperty)
1556             Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Addr);
1560             Объявляет — FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
1561             Если (ShouldOwnInstance(InnerObjectProperty, PropertyNodePin.Get()))
1563               Объявляет — const int32 ArraySize = ArrayHelper.Num();
1564               Цикл — for (int32 Index = 0; Index < ArraySize; ++Index)
1566                 Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(ArrayHelper.GetRawPtr(Index)))
1568                   Вызывает InstancedObject->Modify()
1569                   Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1574             Вызывает ArrayHelper.EmptyValues()
1576           Иначе
1576             Если (SetProperty)
1578               Объявляет — FScriptSetHelper SetHelper(SetProperty, Addr);
1582               Объявляет — FObjectProperty* ElementObjectProperty = CastField<FObjectProperty>(SetProperty->ElementProp);
1583               Если (ShouldOwnInstance(ElementObjectProperty, PropertyNodePin.Get()))
1585                 Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
1587                   Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(SetHelper.GetElementPtr(It)))
1589                     Вызывает InstancedObject->Modify()
1590                     Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1595               Вызывает SetHelper.EmptyElements()
1597             Иначе
1597               Если (MapProperty)
1599                 Объявляет — FScriptMapHelper MapHelper(MapProperty, Addr);
1603                 Объявляет — FObjectProperty* ValueObjectProperty = CastField<FObjectProperty>(MapProperty->ValueProp);
1604                 Если (ShouldOwnInstance(ValueObjectProperty, PropertyNodePin.Get()))
1606                   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
1608                     Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(MapHelper.GetValuePtr(It)))
1610                       Вызывает InstancedObject->Modify()
1611                       Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1616                 Вызывает MapHelper.EmptyValues()
1621       Объявляет — FPropertyChangedEvent ChangeEvent(NodeProperty, EPropertyChangeType::ArrayClear, MakeArrayView(TopLevelObjects));
1622       Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1623       Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
1626       Вызывает PropertyNodePin->NotifyPostChange( ChangeEvent, NotifyHook )
1628       Если (PropertyUtilities.IsValid())
1630         Вызывает PropertyNodePin->FixPropertiesInEvent(ChangeEvent)
1631         Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
1634       Вызывает PropertyNodePin->RebuildChildren()
```

<a id="sym-1080033"></a>

## FPropertyValueImpl::InsertChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1640 · function

```
void FPropertyValueImpl::InsertChild(int32 Index)
```

AST · строки 1640–1646

```
1642 Если ( PropertyNode.IsValid() )
1644   Вызывает InsertChild( PropertyNode.Pin()->GetChildNode(Index))
```

<a id="sym-1080034"></a>

## FPropertyValueImpl::InsertChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1648 · function

```
void FPropertyValueImpl::InsertChild(TSharedPtr<FPropertyNode> ChildNodeToInsertAfter)
```

AST · строки 1648–1737

```
1650 Объявляет — FPropertyNode* ChildNodePtr = ChildNodeToInsertAfter.Get();
1652 Объявляет — FPropertyNode* ParentNode = ChildNodePtr->GetParentNode();
1653 Объявляет — FObjectPropertyNode* ObjectNode = ChildNodePtr->FindObjectItemParent();
1655 Объявляет — FProperty* NodeProperty = ChildNodePtr->GetProperty();
1656 Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(NodeProperty->GetOwner<FField>());
1659 Объявляет — FReadAddressList ReadAddresses;
1660 Объявляет — void* Addr = nullptr;
1661 Вызывает ParentNode->GetReadAddress( !!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses )
1662 Если ( ReadAddresses.Num() )
1664   Записывает в Addr значение ReadAddresses.GetAddress(0)
1667 Если ( Addr )
1669   Объявляет — TArray< UObject* > AffectedInstances;
1672   Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "InsertChild", "Insert Child") );
1675   Объявляет — TArray<const UObject*> TopLevelObjects;
1677   Если (!FApp::IsGame())
1679     Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(0) : nullptr;
1680     Если (IsTemplate(Obj))
1682       Вызывает ChildNodePtr->GatherInstancesAffectedByContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Insert, AffectedInstances)
1685     Вызывает TopLevelObjects.Add(Obj)
1688   Объявляет — TSet< UObject* > AllAffectedInstances;
1689   Вызывает AllAffectedInstances.Append(AffectedInstances)
1692   Объявляет — TArray< TMap<FString,int32> > ArrayIndicesPerObject;
1693   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ReadAddresses.Num(); ++ObjectIndex)
1696     Вызывает ArrayIndicesPerObject.Add(TMap<FString,int32>())
1697     Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[ObjectIndex], ChildNodePtr )
1700   Вызывает ChildNodePtr->NotifyPreChange( ParentNode->GetProperty(), NotifyHook, AllAffectedInstances )
1702   Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
1704     Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(NodeProperty, EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
1705     Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1706     Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
1709   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty,Addr);
1710   Объявляет — int32 Index = ChildNodePtr->GetArrayIndex();
1712   Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(0) : nullptr;
1713   Если (Obj)
1715     Если (IsTemplate(Obj) && !FApp::IsGame())
1717       Вызывает ChildNodePtr->PropagateContainerPropertyChange(Obj, Addr, AffectedInstances, EPropertyArrayChangeType::Insert, Index)
1721   Вызывает ArrayHelper.InsertValues(Index, 1 )
1723   Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
1724   Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1725   Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
1727   Вызывает PropertyNode.Pin()->NotifyPostChange(ChangeEvent, NotifyHook)
1729   Если (PropertyUtilities.IsValid())
1731     Вызывает ChildNodePtr->FixPropertiesInEvent(ChangeEvent)
1732     Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
1735   Вызывает PropertyNode.Pin()->RebuildChildren()
```

<a id="sym-1080035"></a>

## FPropertyValueImpl::DeleteChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1740 · function

```
void FPropertyValueImpl::DeleteChild(int32 Index)
```

AST · строки 1740–1747

```
1742 Объявляет — TSharedPtr<FPropertyNode> ArrayParentPin = PropertyNode.Pin();
1743 Если ( ArrayParentPin.IsValid() )
1745   Вызывает DeleteChild( ArrayParentPin->GetChildNode( Index ) )
```

<a id="sym-1080036"></a>

## FPropertyValueImpl::DeleteChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1749 · function

```
void FPropertyValueImpl::DeleteChild(TSharedPtr<FPropertyNode> ChildNodeToDelete)
```

AST · строки 1749–1926

```
1751 Объявляет — FPropertyNode* ChildNodePtr = ChildNodeToDelete.Get();
1753 Объявляет — FPropertyNode* ParentNode = ChildNodePtr->GetParentNode();
1754 Объявляет — FObjectPropertyNode* ObjectNode = ChildNodePtr->FindObjectItemParent();
1756 Объявляет — FProperty* NodeProperty = ChildNodePtr->GetProperty();
1757 Объявляет — FArrayProperty* ArrayProperty = NodeProperty->GetOwner<FArrayProperty>();
1758 Объявляет — FSetProperty* SetProperty = NodeProperty->GetOwner<FSetProperty>();
1759 Объявляет — FMapProperty* MapProperty = NodeProperty->GetOwner<FMapProperty>();
1761 Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
1763 Вызывает check(ArrayProperty || SetProperty || MapProperty)
1765 Объявляет — FReadAddressList ReadAddresses;
1766 Вызывает ParentNode->GetReadAddress( !!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses )
1767 Если ( ReadAddresses.Num() )
1771   Объявляет — bool bHasChanges = false;
1773   Объявляет — TArray< TArray< UObject* > > AffectedInstancesPerObject;
1774   Вызывает AffectedInstancesPerObject.SetNum(ReadAddresses.Num())
1776   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "DeleteChild", "Delete Child"));
1779   Объявляет — TArray<const UObject*> TopLevelObjects;
1780   Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
1782   Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1784     Объявляет — uint8* Address = ReadAddresses.GetAddress(i);
1786     Если ( Address )
1788       Записывает в bHasChanges значение true
1790       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1792       Если (!FApp::IsGame())
1794         Если (IsTemplate(Obj))
1796           Вызывает ChildNodePtr->GatherInstancesAffectedByContainerPropertyChange(Obj, Address, EPropertyArrayChangeType::Delete, AffectedInstancesPerObject[i])
1800       Если (Obj)
1802         Вызывает TopLevelObjects.Add(Obj)
1805       Объявляет — int32 Index = ChildNodePtr->GetArrayIndex();
1808       Объявляет — int32 ArrayIndicesPerObjectIndex = ArrayIndicesPerObject.Add(TMap<FString, int32>());
1809       Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[ArrayIndicesPerObjectIndex], ChildNodePtr)
1810       Вызывает ArrayIndicesPerObject[ArrayIndicesPerObjectIndex].Add(NodeProperty->GetName(), Index)
1814   Если (bHasChanges)
1816     Объявляет — TSet< UObject* > AllAffectedInstances;
1817     Перебор — for (const TArray<UObject*>& AffectedInstances : AffectedInstancesPerObject)
1819       Вызывает AllAffectedInstances.Append(AffectedInstances)
1823     Вызывает ChildNodePtr->NotifyPreChange(NodeProperty, NotifyHook, AllAffectedInstances)
1825     Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
1827       Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayRemove, MakeArrayView(TopLevelObjects));
1828       Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1829       Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
1833     Цикл — for (int32 i = 0; i < ReadAddresses.Num(); ++i)
1835       Объявляет — uint8* Address = ReadAddresses.GetAddress(i);
1837       Если ( Address )
1839         Объявляет — int32 Index = ChildNodePtr->GetArrayIndex();
1841         Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1842         Если (Obj)
1844           Если (IsTemplate(Obj) && !FApp::IsGame())
1846             Вызывает ChildNodePtr->PropagateContainerPropertyChange(Obj, Address, AffectedInstancesPerObject[i], EPropertyArrayChangeType::Delete, Index)
1850         Если (ArrayProperty)
1852           Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Address);
1856           Объявляет — FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
1857           Если (ShouldOwnInstance(InnerObjectProperty, ParentNode))
1859             Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(ArrayHelper.GetRawPtr(ChildNodePtr->GetArrayIndex())))
1861               Вызывает InstancedObject->Modify()
1862               Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1866           Вызывает ArrayHelper.RemoveValues(ChildNodePtr->GetArrayIndex())
1868         Иначе
1868           Если (SetProperty)
1870             Объявляет — FScriptSetHelper SetHelper(SetProperty, Address);
1871             Объявляет — int32 InternalIndex = SetHelper.FindInternalIndex(ChildNodePtr->GetArrayIndex());
1875             Объявляет — FObjectProperty* ElementObjectProperty = CastField<FObjectProperty>(SetProperty->ElementProp);
1876             Если (ShouldOwnInstance(ElementObjectProperty, ParentNode))
1878               Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(SetHelper.GetElementPtr(InternalIndex)))
1880                 Вызывает InstancedObject->Modify()
1881                 Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1885             Вызывает SetHelper.RemoveAt(InternalIndex)
1886             Вызывает SetHelper.Rehash()
1888           Иначе
1888             Если (MapProperty)
1890               Объявляет — FScriptMapHelper MapHelper(MapProperty, Address);
1891               Объявляет — int32 InternalIndex = MapHelper.FindInternalIndex(ChildNodePtr->GetArrayIndex());
1895               Объявляет — FObjectProperty* ValueObjectProperty = CastField<FObjectProperty>(MapProperty->ValueProp);
1896               Если (ShouldOwnInstance(ValueObjectProperty, ParentNode))
1898                 Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(MapHelper.GetValuePtr(InternalIndex)))
1900                   Вызывает InstancedObject->Modify()
1901                   Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1905               Вызывает MapHelper.RemoveAt(InternalIndex)
1906               Вызывает MapHelper.Rehash()
1911     Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayRemove, MakeArrayView(TopLevelObjects));
1912     Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
1913     Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
1915     Вызывает PropertyNode.Pin()->NotifyPostChange(ChangeEvent, NotifyHook)
1917     Если (PropertyUtilities.IsValid())
1919       Вызывает ChildNodePtr->FixPropertiesInEvent(ChangeEvent)
1920       Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
1923     Вызывает PropertyNode.Pin()->RebuildChildren()
```

<a id="sym-1080037"></a>

## FPropertyValueImpl::SwapChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1928 · function

```
void FPropertyValueImpl::SwapChildren(int32 FirstIndex,int32 SecondIndex)
```

AST · строки 1928–1935

```
1930 Объявляет — TSharedPtr<FPropertyNode> ArrayParentPin = PropertyNode.Pin();
1931 Если (ArrayParentPin.IsValid())
1933   Вызывает SwapChildren(ArrayParentPin->GetChildNode(FirstIndex), ArrayParentPin->GetChildNode(SecondIndex))
```

<a id="sym-1080038"></a>

## FPropertyValueImpl::SwapChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 1937 · function

```
void FPropertyValueImpl::SwapChildren(TSharedPtr<FPropertyNode> FirstChildNode,TSharedPtr<FPropertyNode> SecondChildNode)
```

AST · строки 1937–2038

```
1939 Объявляет — FPropertyNode* FirstChildNodePtr = FirstChildNode.Get();
1940 Объявляет — FPropertyNode* SecondChildNodePtr = SecondChildNode.Get();
1942 Объявляет — FPropertyNode* ParentNode = FirstChildNodePtr->GetParentNode();
1943 Объявляет — FObjectPropertyNode* ObjectNode = FirstChildNodePtr->FindObjectItemParent();
1945 Объявляет — FProperty* FirstNodeProperty = FirstChildNodePtr->GetProperty();
1946 Объявляет — FProperty* SecondNodeProperty = SecondChildNodePtr->GetProperty();
1947 Объявляет — FArrayProperty* ArrayProperty = FirstNodeProperty->GetOwner<FArrayProperty>();
1949 Вызывает check(ArrayProperty)
1951 Объявляет — FReadAddressList ReadAddresses;
1952 Вызывает ParentNode->GetReadAddress( !!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses )
1953 Если ( ReadAddresses.Num() )
1955   Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "SwapChildren", "Swap Children") );
1957   Вызывает FirstChildNodePtr->NotifyPreChange( FirstNodeProperty, NotifyHook )
1958   Вызывает SecondChildNodePtr->NotifyPreChange( SecondNodeProperty, NotifyHook )
1961   Объявляет — TArray<const UObject*> TopLevelObjects;
1962   Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
1964   Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1966     Если (UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr)
1968       Вызывает TopLevelObjects.Add(Obj)
1972   Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
1974     Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayMove, MakeArrayView(TopLevelObjects));
1975     Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
1979   Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
1981     Объявляет — uint8* Address = ReadAddresses.GetAddress(i);
1983     Если ( Address )
1985       Объявляет — int32 FirstIndex = FirstChildNodePtr->GetArrayIndex();
1986       Объявляет — int32 SecondIndex = SecondChildNodePtr->GetArrayIndex();
1988       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
1989       Если (Obj)
1991         Если ((Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))) && !FApp::IsGame())
1994           Вызывает FirstChildNodePtr->PropagateContainerPropertyChange(Obj, Address, EPropertyArrayChangeType::Swap, FirstIndex, SecondIndex)
1998       Если (ArrayProperty)
2000         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Address);
2004         Объявляет — FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
2005         Если (ShouldOwnInstance(InnerObjectProperty, ParentNode))
2007           Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(ArrayHelper.GetRawPtr(FirstIndex)))
2009             Вызывает InstancedObject->Modify()
2010             Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2013           Если (UObject* InstancedObject = *reinterpret_cast<UObject**>(ArrayHelper.GetRawPtr(SecondIndex)))
2015             Вызывает InstancedObject->Modify()
2016             Вызывает InstancedObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2020         Вызывает ArrayHelper.SwapValues(FirstIndex, SecondIndex)
2025   Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayMove, MakeArrayView(TopLevelObjects));
2026   Вызывает FirstChildNodePtr->NotifyPostChange(ChangeEvent, NotifyHook)
2027   Вызывает SecondChildNodePtr->NotifyPostChange(ChangeEvent, NotifyHook)
2029   Если (PropertyUtilities.IsValid())
2031     Вызывает FirstChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2032     Вызывает SecondChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2033     Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
2036   Вызывает PropertyNode.Pin()->RebuildChildren()
```

<a id="sym-1080039"></a>

## FPropertyValueImpl::MoveElementTo

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2040 · function

```
void FPropertyValueImpl::MoveElementTo(int32 OriginalIndex,int32 NewIndex)
```

AST · строки 2040–2322

```
2042 Если (OriginalIndex == NewIndex)
2044   Завершает вызов без значения
2070 Если (NewIndex > OriginalIndex)
2072   Обновляет NewIndex операцией += с 1
2075 Иначе
2077   Обновляет OriginalIndex операцией += с 1
2081 Если (NewIndex < GetPropertyNode()->GetNumChildNodes())
2083   Объявляет — TSharedPtr<FPropertyNode> InsertAfterChild = PropertyNode.Pin()->GetChildNode(NewIndex);
2084   Объявляет — FPropertyNode* ChildNodePtr = InsertAfterChild.Get();
2086   Объявляет — FPropertyNode* ParentNode = ChildNodePtr->GetParentNode();
2087   Объявляет — FObjectPropertyNode* ObjectNode = ChildNodePtr->FindObjectItemParent();
2089   Объявляет — FProperty* NodeProperty = ChildNodePtr->GetProperty();
2090   Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(NodeProperty->GetOwner<FArrayProperty>());
2093   Объявляет — FReadAddressList ReadAddresses;
2094   Вызывает ParentNode->GetReadAddress(!!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses)
2095   Цикл — for (int32 i = 0; i < ReadAddresses.Num(); ++i)
2097     Объявляет — void* Addr = ReadAddresses.GetAddress(i);
2098     Если (Addr)
2100       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Addr);
2101       Объявляет — int32 Index = ChildNodePtr->GetArrayIndex();
2104       Объявляет — TArray<const UObject*> TopLevelObjects;
2106       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(0) : nullptr;
2107       Если (Obj)
2109         Если ((Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))))
2112           Вызывает ChildNodePtr->PropagateContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Insert, Index)
2115         Вызывает TopLevelObjects.Add(Obj)
2118       Вызывает ArrayHelper.InsertValues(Index, 1)
2121       Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
2122       Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ReadAddresses.Num(); ++ObjectIndex)
2125         Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
2126         Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[ObjectIndex], ChildNodePtr)
2129       Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
2130       Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
2132       Если (PropertyUtilities.IsValid())
2134         Вызывает ChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2139 Иначе
2141   Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
2142   Если (PropertyNodePin.IsValid())
2144     Объявляет — FProperty* NodeProperty = PropertyNodePin->GetProperty();
2146     Объявляет — FReadAddressList ReadAddresses;
2147     Вызывает PropertyNodePin->GetReadAddress(!!PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, true, false, true)
2148     Если (ReadAddresses.Num())
2152       Объявляет — bool bNotifiedPreChange = false;
2154       Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
2157       Объявляет — TArray<const UObject*> TopLevelObjects;
2158       Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
2160       Объявляет — FObjectPropertyNode* ObjectNode = PropertyNodePin->FindObjectItemParent();
2161       Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(NodeProperty);
2163       Вызывает check(Array)
2165       Цикл — for (int32 i = 0; i < ReadAddresses.Num(); ++i)
2167         Объявляет — void* Addr = ReadAddresses.GetAddress(i);
2168         Если (Addr)
2171           Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
2172           Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[i], PropertyNodePin.Get())
2174           Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
2175           Если (Obj)
2177             Если ((Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))))
2180               Вызывает PropertyNodePin->PropagateContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Add, -1)
2183             Вызывает TopLevelObjects.Add(Obj)
2186           Объявляет — int32 Index = INDEX_NONE;
2188           Объявляет — FScriptArrayHelper ArrayHelper(Array, Addr);
2189           Записывает в Index значение ArrayHelper.AddValue()
2191           Вызывает ArrayIndicesPerObject[i].Add(NodeProperty->GetName(), Index)
2195       Объявляет — FPropertyChangedEvent ChangeEvent(NodeProperty, EPropertyChangeType::ArrayAdd, MakeArrayView(TopLevelObjects));
2196       Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
2198       Если (PropertyUtilities.IsValid())
2200         Вызывает PropertyNodePin->FixPropertiesInEvent(ChangeEvent)
2207 Вызывает GetPropertyNode()->RebuildChildren()
2211 Объявляет — FPropertyNode* FirstChildNodePtr = GetPropertyNode()->GetChildNode(OriginalIndex).Get();
2212 Объявляет — FPropertyNode* SecondChildNodePtr = GetPropertyNode()->GetChildNode(NewIndex).Get();
2214 Объявляет — FPropertyNode* ParentNode = FirstChildNodePtr->GetParentNode();
2215 Объявляет — FObjectPropertyNode* ObjectNode = FirstChildNodePtr->FindObjectItemParent();
2217 Объявляет — FProperty* FirstNodeProperty = FirstChildNodePtr->GetProperty();
2218 Объявляет — FProperty* SecondNodeProperty = SecondChildNodePtr->GetProperty();
2219 Объявляет — FArrayProperty* ArrayProperty = FirstNodeProperty->GetOwner<FArrayProperty>();
2221 Вызывает check(ArrayProperty)
2223 Объявляет — FReadAddressList ReadAddresses;
2224 Вызывает ParentNode->GetReadAddress(!!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses)
2225 Если (ReadAddresses.Num())
2228   Объявляет — TArray<const UObject*> TopLevelObjects;
2229   Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
2232   Цикл — for (int32 i = 0; i < ReadAddresses.Num(); ++i)
2234     Объявляет — uint8* Address = ReadAddresses.GetAddress(i);
2236     Если (Address)
2238       Объявляет — int32 FirstIndex = FirstChildNodePtr->GetArrayIndex();
2239       Объявляет — int32 SecondIndex = SecondChildNodePtr->GetArrayIndex();
2241       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
2242       Если (Obj)
2244         Если ((Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))))
2247           Вызывает FirstChildNodePtr->PropagateContainerPropertyChange(Obj, Address, EPropertyArrayChangeType::Swap, FirstIndex, SecondIndex)
2250         Вызывает TopLevelObjects.Add(Obj)
2253       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Address);
2254       Вызывает ArrayHelper.SwapValues(FirstIndex, SecondIndex)
2258   Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayMove, MakeArrayView(TopLevelObjects));
2260   Если (PropertyUtilities.IsValid())
2262     Вызывает FirstChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2263     Вызывает SecondChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2270 Объявляет — FPropertyNode* ChildNodePtr = GetPropertyNode()->GetChildNode(OriginalIndex).Get();
2272 Объявляет — FPropertyNode* ParentNode = ChildNodePtr->GetParentNode();
2273 Объявляет — FObjectPropertyNode* ObjectNode = ChildNodePtr->FindObjectItemParent();
2275 Объявляет — FProperty* NodeProperty = ChildNodePtr->GetProperty();
2276 Объявляет — FArrayProperty* ArrayProperty = NodeProperty->GetOwner<FArrayProperty>();
2278 Объявляет — FReadAddressList ReadAddresses;
2279 Вызывает ParentNode->GetReadAddress(!!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses)
2280 Если (ReadAddresses.Num())
2283   Объявляет — TArray<const UObject*> TopLevelObjects;
2284   Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
2287   Цикл — for (int32 i = 0; i < ReadAddresses.Num(); ++i)
2289     Объявляет — uint8* Address = ReadAddresses.GetAddress(i);
2291     Если (Address)
2293       Объявляет — int32 Index = ChildNodePtr->GetArrayIndex();
2295       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
2296       Если (Obj)
2298         Если ((Obj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || (Obj->HasAnyFlags(RF_DefaultSubObject) && Obj->GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))) && !FApp::IsGame())
2302           Вызывает ChildNodePtr->PropagateContainerPropertyChange(Obj, Address, EPropertyArrayChangeType::Delete, Index)
2305         Вызывает TopLevelObjects.Add(Obj)
2308       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Address);
2309       Вызывает ArrayHelper.RemoveValues(ChildNodePtr->GetArrayIndex())
2313   Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::ArrayRemove, MakeArrayView(TopLevelObjects));
2314   Если (PropertyUtilities.IsValid())
2316     Вызывает ChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2321 Вызывает GetPropertyNode()->RebuildChildren()
```

<a id="sym-1080040"></a>

## FPropertyValueImpl::DuplicateChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2324 · function

```
void FPropertyValueImpl::DuplicateChild(int32 Index)
```

AST · строки 2324–2331

```
2326 Объявляет — TSharedPtr<FPropertyNode> ArrayParentPin = PropertyNode.Pin();
2327 Если ( ArrayParentPin.IsValid() )
2329   Вызывает DuplicateChild( ArrayParentPin->GetChildNode( Index ) )
```

<a id="sym-1080041"></a>

## FPropertyValueImpl::DuplicateChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2333 · function

```
void FPropertyValueImpl::DuplicateChild(TSharedPtr<FPropertyNode> ChildNodeToDuplicate)
```

AST · строки 2333–2419

```
2335 Объявляет — FPropertyNode* ChildNodePtr = ChildNodeToDuplicate.Get();
2337 Объявляет — FPropertyNode* ParentNode = ChildNodePtr->GetParentNode();
2338 Объявляет — FObjectPropertyNode* ObjectNode = ChildNodePtr->FindObjectItemParent();
2340 Объявляет — FProperty* NodeProperty = ChildNodePtr->GetProperty();
2341 Объявляет — FArrayProperty* ArrayProperty = NodeProperty->GetOwner<FArrayProperty>();
2343 Объявляет — FReadAddressList ReadAddresses;
2344 Объявляет — void* Addr = nullptr;
2345 Вызывает ParentNode->GetReadAddress( !!ParentNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses )
2346 Если ( ReadAddresses.Num() )
2348   Записывает в Addr значение ReadAddresses.GetAddress(0)
2351 Если ( Addr )
2353   Объявляет — TArray< UObject* > AffectedInstances;
2356   Объявляет — TArray<const UObject*> TopLevelObjects;
2358   Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "DuplicateChild", "Duplicate Child") );
2360   Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
2361   Объявляет — TSet< UObject* > AllAffectedInstances;
2362   Вызывает AllAffectedInstances.Append(AffectedInstances)
2364   Если (!FApp::IsGame())
2366     Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(0) : nullptr;
2367     Если (IsTemplate(Obj))
2369       Вызывает ChildNodePtr->GatherInstancesAffectedByContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Duplicate, AffectedInstances)
2372     Если (Obj)
2374       Вызывает TopLevelObjects.Add(Obj)
2377     Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
2378     Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[0], ChildNodePtr)
2381   Вызывает ChildNodePtr->NotifyPreChange( ParentNode->GetProperty(), NotifyHook, AllAffectedInstances )
2383   Если (PropertyUtilities.IsValid() && !bInteractiveChangeInProgress)
2385     Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(ParentNode->GetProperty(), EPropertyChangeType::Duplicate, MakeArrayView(TopLevelObjects));
2386     Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
2387     Вызывает PropertyUtilities.Pin()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
2390   Объявляет — int32 Index = ChildNodePtr->GetArrayIndex();
2391   Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(0) : nullptr;
2393   Если (Obj)
2395     Если (IsTemplate(Obj) && !FApp::IsGame())
2397       Вызывает ChildNodePtr->PropagateContainerPropertyChange(Obj, Addr, AffectedInstances, EPropertyArrayChangeType::Duplicate, Index)
2401   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Addr);
2402   Вызывает FPropertyNode::DuplicateArrayEntry(Obj, NodeProperty, ArrayHelper, Index)
2404   Объявляет — FPropertyChangedEvent ChangeEvent(ParentNode->GetProperty(), EPropertyChangeType::Duplicate, MakeArrayView(TopLevelObjects));
2405   Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
2406   Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
2408   Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
2409   Вызывает PropertyNodePin->NotifyPostChange(ChangeEvent, NotifyHook)
2411   Если (PropertyUtilities.IsValid())
2413     Вызывает ChildNodePtr->FixPropertiesInEvent(ChangeEvent)
2414     Вызывает PropertyUtilities.Pin()->NotifyFinishedChangingProperties(ChangeEvent)
2417   Вызывает PropertyNodePin->RebuildChildren()
```

<a id="sym-1080042"></a>

## FPropertyValueImpl::HasValidPropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2421 · function

```
bool FPropertyValueImpl::HasValidPropertyNode() const
```

AST · строки 2421–2424

```
2423 Возвращает PropertyNode.IsValid() && !PropertyNode.Pin()->IsDestroyed()
```

<a id="sym-1080043"></a>

## FPropertyValueImpl::GetDisplayName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2426 · function

```
FText FPropertyValueImpl::GetDisplayName() const
```

AST · строки 2426–2429

```
2428 Возвращает PropertyNode.IsValid() ? PropertyNode.Pin()->GetDisplayName() : FText::GetEmpty()
```

<a id="sym-1080044"></a>

## FPropertyValueImpl::ShowInvalidOperationError

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2431 · function

```
void FPropertyValueImpl::ShowInvalidOperationError(const FText & ErrorText)
```

AST · строки 2431–2439

```
2433 Если (!InvalidOperationError.IsValid())
2435   Объявляет — FNotificationInfo InvalidOperation(ErrorText);
2436   Записывает в InvalidOperation.ExpireDuration значение 3.0f
2437   Записывает в InvalidOperationError значение FSlateNotificationManager::Get().AddNotification(InvalidOperation)
```

<a id="sym-1080045"></a>

## IMPLEMENT_PROPERTY_ACCESSOR

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2452 · function

```
bool IMPLEMENT_PROPERTY_ACCESSOR(int8)
```

Границы Ctags · строки 2452–2479

```
2478 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080046"></a>

## FPropertyHandleBase::FPropertyHandleBase

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2481 · function

```
FPropertyHandleBase::FPropertyHandleBase(TSharedPtr<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

AST · строки 2481–2485

```
2482 Инициализирует — : Implementation( MakeShareable( new FPropertyValueImpl( PropertyNode, NotifyHook, PropertyUtilities ) ) )
2483 Пустое тело функции.
```

<a id="sym-1080047"></a>

## FPropertyHandleBase::GetValueData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2487 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetValueData(void * & OutAddress) const
```

Возвращает результат Implementation->GetValueData с аргументами OutAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2487–2490

```
2489 Возвращает Implementation->GetValueData(OutAddress)
```

<a id="sym-1080048"></a>

## FPropertyHandleBase::IsValidHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2492 · function

```
bool FPropertyHandleBase::IsValidHandle() const
```

Возвращает результат Implementation->HasValidPropertyNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2492–2495

```
2494 Возвращает Implementation->HasValidPropertyNode()
```

<a id="sym-1080049"></a>

## FPropertyHandleBase::IsSamePropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2497 · function

```
bool FPropertyHandleBase::IsSamePropertyNode(TSharedPtr<IPropertyHandle> OtherHandle) const
```

AST · строки 2497–2505

```
2499 Если (OtherHandle.IsValid() && OtherHandle->IsValidHandle())
2501   Возвращает GetPropertyNode() == StaticCastSharedPtr<FPropertyHandleBase>(OtherHandle)->GetPropertyNode()
2504 Возвращает !IsValidHandle()
```

<a id="sym-1080050"></a>

## FPropertyHandleBase::GetPropertyDisplayName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2507 · function

```
FText FPropertyHandleBase::GetPropertyDisplayName() const
```

Возвращает результат Implementation->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2507–2510

```
2509 Возвращает Implementation->GetDisplayName()
```

<a id="sym-1080051"></a>

## FPropertyHandleBase::SetPropertyDisplayName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2512 · function

```
void FPropertyHandleBase::SetPropertyDisplayName(FText InDisplayName)
```

AST · строки 2512–2518

```
2514 Если (Implementation->GetPropertyNode().IsValid())
2516   Вызывает Implementation->GetPropertyNode()->SetDisplayNameOverride(InDisplayName)
```

<a id="sym-1080052"></a>

## FPropertyHandleBase::ResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2520 · function

```
void FPropertyHandleBase::ResetToDefault()
```

Передаёт управление Implementation->ResetToDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2520–2523

```
2522 Вызывает Implementation->ResetToDefault()
```

<a id="sym-1080053"></a>

## FPropertyHandleBase::DiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2525 · function

```
bool FPropertyHandleBase::DiffersFromDefault() const
```

Возвращает результат Implementation->DiffersFromDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2525–2528

```
2527 Возвращает Implementation->DiffersFromDefault()
```

<a id="sym-1080054"></a>

## FPropertyHandleBase::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2530 · function

```
FText FPropertyHandleBase::GetResetToDefaultLabel() const
```

Возвращает результат Implementation->GetResetToDefaultLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2530–2533

```
2532 Возвращает Implementation->GetResetToDefaultLabel()
```

<a id="sym-1080055"></a>

## FPropertyHandleBase::MarkHiddenByCustomization

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2535 · function

```
void FPropertyHandleBase::MarkHiddenByCustomization()
```

AST · строки 2535–2541

```
2537 Если (TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode(); PropertyNode.IsValid() )
2539   Вызывает PropertyNode->SetNodeFlags( EPropertyNodeFlags::IsCustomized, true )
```

<a id="sym-1080056"></a>

## FPropertyHandleBase::MarkResetToDefaultCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2543 · function

```
void FPropertyHandleBase::MarkResetToDefaultCustomized(bool bCustomized)
```

AST · строки 2543–2549

```
2545 Если (TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode(); PropertyNode.IsValid())
2547   Вызывает PropertyNode->SetNodeFlags(EPropertyNodeFlags::HasCustomResetToDefault, bCustomized)
```

<a id="sym-1080057"></a>

## FPropertyHandleBase::ClearResetToDefaultCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2551 · function

```
void FPropertyHandleBase::ClearResetToDefaultCustomized()
```

AST · строки 2551–2557

```
2553 Если (TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode(); PropertyNode.IsValid())
2555   Вызывает PropertyNode->SetNodeFlags(EPropertyNodeFlags::HasCustomResetToDefault, false)
```

<a id="sym-1080058"></a>

## FPropertyHandleBase::GetPropertyPath

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2559 · function

```
FStringView FPropertyHandleBase::GetPropertyPath() const
```

AST · строки 2559–2567

```
2561 Если (Implementation->GetPropertyNode().IsValid())
2563   Возвращает Implementation->GetPropertyNode()->GetPropertyPath()
2566 Возвращает FStringView()
```

<a id="sym-1080059"></a>

## FPropertyHandleBase::CreateFPropertyPath

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2569 · function

```
TSharedPtr<FPropertyPath> FPropertyHandleBase::CreateFPropertyPath() const
```

AST · строки 2569–2576

```
2571 Если (Implementation->GetPropertyNode().IsValid())
2573   Возвращает FPropertyNode::CreatePropertyPath(Implementation->GetPropertyNode().ToSharedRef())
2575 Возвращает TSharedPtr<FPropertyPath>()
```

<a id="sym-1080060"></a>

## FPropertyHandleBase::GetArrayIndex

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2578 · function

```
int32 FPropertyHandleBase::GetArrayIndex() const
```

AST · строки 2578–2585

```
2580 Если (Implementation->GetPropertyNode().IsValid())
2582   Возвращает Implementation->GetPropertyNode()->GetArrayIndex()
2584 Возвращает INDEX_NONE
```

<a id="sym-1080061"></a>

## FPropertyHandleBase::RequestRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2587 · function

```
void FPropertyHandleBase::RequestRebuildChildren()
```

AST · строки 2587–2593

```
2589 Если (Implementation->GetPropertyNode().IsValid())
2591   Вызывает Implementation->GetPropertyNode()->RequestRebuildChildren()
```

<a id="sym-1080062"></a>

## FPropertyHandleBase::IsFavorite

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2595 · function

```
bool FPropertyHandleBase::IsFavorite() const
```

AST · строки 2595–2602

```
2597 Если (Implementation->GetPropertyNode().IsValid())
2599   Возвращает Implementation->GetPropertyNode()->IsFavorite()
2601 Возвращает false
```

<a id="sym-1080063"></a>

## FPropertyHandleBase::IsCategoryHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2604 · function

```
bool FPropertyHandleBase::IsCategoryHandle() const
```

AST · строки 2604–2607

```
2606 Возвращает Implementation->GetPropertyNode().IsValid() && Implementation->GetPropertyNode()->AsCategoryNode()
```

<a id="sym-1080064"></a>

## FPropertyHandleBase::IsCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2609 · function

```
bool FPropertyHandleBase::IsCustomized() const
```

AST · строки 2609–2612

```
2611 Возвращает Implementation->GetPropertyNode()->HasNodeFlags( EPropertyNodeFlags::IsCustomized ) != 0
```

<a id="sym-1080065"></a>

## FPropertyHandleBase::IsResetToDefaultCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2614 · function

```
bool FPropertyHandleBase::IsResetToDefaultCustomized() const
```

AST · строки 2614–2617

```
2616 Возвращает Implementation->GetPropertyNode()->HasNodeFlags(EPropertyNodeFlags::HasCustomResetToDefault) != 0
```

<a id="sym-1080066"></a>

## FPropertyHandleBase::GeneratePathToProperty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2619 · function

```
FString FPropertyHandleBase::GeneratePathToProperty() const
```

AST · строки 2619–2631

```
2621 Объявляет — FString OutPath;
2622 Если ( Implementation.IsValid() && Implementation->GetPropertyNode().IsValid() )
2624   Объявляет — const bool bArrayIndex = true;
2625   Объявляет — const bool bIgnoreCategories = true;
2626   Объявляет — FPropertyNode* StopParent = Implementation->GetPropertyNode()->FindObjectItemParent();
2627   Вызывает Implementation->GetPropertyNode()->GetQualifiedName( OutPath, bArrayIndex, StopParent, bIgnoreCategories )
2630 Возвращает OutPath
```

<a id="sym-1080067"></a>

## FPropertyHandleBase::CreatePropertyNameWidget

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2633 · function

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyNameWidget(const FText & NameOverride,const FText & ToolTipOverride,bool bDisplayResetToDefault,bool bDisplayText,bool bDisplayThumbnail) const
```

Возвращает результат CreatePropertyNameWidget с аргументами NameOverride, ToolTipOverride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2633–2636

```
2635 Возвращает CreatePropertyNameWidget(NameOverride, ToolTipOverride)
```

<a id="sym-1080068"></a>

## FPropertyHandleBase::CreatePropertyNameWidget

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2638 · function

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyNameWidget(const FText & NameOverride,const FText & ToolTipOverride) const
```

AST · строки 2638–2689

```
2640 Если ( Implementation.IsValid() && Implementation->GetPropertyNode().IsValid() )
2642   Операция — struct FPropertyNodeDisplayNameOverrideHelper { FPropertyNodeDisplayNameOverrideHelper(TSharedPtr<FPropertyValueImpl> InImplementation, const FText& InNameOverride, const FText& InToolTipOverride) : Implementation(InImplementation) , bResetDisplayName(false) , bResetToolTipText(false) { if (!InNameOverride.IsEmpty()) { bResetDisplayName = true; Implementation->GetPropertyNode()->SetDisplayNameOverride(InNameOverride); } if (!InToolTipOverride.IsEmpty()) { bResetToolTipText = true; Implementation->GetPropertyNode()->SetToolTipOverride(InToolTipOverride); } } ~FPropertyNodeDisplayNameOverrideHelper() { if (bResetDisplayName) { Implementation->GetPropertyNode()->SetDisplayNameOverride(FText::GetEmpty()); } if (bResetToolTipText) { Implementation->GetPropertyNode()->SetToolTipOverride(FText::GetEmpty()); } } private: TSharedPtr<FPropertyValueImpl> Implementation; bool bResetDisplayName; bool bResetToolTipText; }
2681   Объявляет — FPropertyNodeDisplayNameOverrideHelper TempPropertyNameOverride(Implementation, NameOverride, ToolTipOverride);
2683   Объявляет — TSharedPtr<FPropertyEditor> PropertyEditor = FPropertyEditor::Create( Implementation->GetPropertyNode().ToSharedRef(), Implementation->GetPropertyUtilities().ToSharedRef() );
2685   Возвращает SNew( SPropertyNameWidget, PropertyEditor )
2688 Возвращает SNullWidget::NullWidget
```

<a id="sym-1080069"></a>

## FPropertyHandleBase::CreatePropertyNameWidget::FPropertyNodeDisplayNameOverrideHelper::FPropertyNodeDisplayNameOverrideHelper

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2644 · function

```
FPropertyHandleBase::CreatePropertyNameWidget::FPropertyNodeDisplayNameOverrideHelper::FPropertyNodeDisplayNameOverrideHelper(TSharedPtr<FPropertyValueImpl> InImplementation,const FText & InNameOverride,const FText & InToolTipOverride)
```

AST · строки 2644–2660

```
2645 Инициализирует — : Implementation(InImplementation) , bResetDisplayName(false) , bResetToolTipText(false)
2649 Если (!InNameOverride.IsEmpty())
2651   Записывает в bResetDisplayName значение true
2652   Вызывает Implementation->GetPropertyNode()->SetDisplayNameOverride(InNameOverride)
2655 Если (!InToolTipOverride.IsEmpty())
2657   Записывает в bResetToolTipText значение true
2658   Вызывает Implementation->GetPropertyNode()->SetToolTipOverride(InToolTipOverride)
```

<a id="sym-1080070"></a>

## FPropertyHandleBase::CreatePropertyNameWidget::FPropertyNodeDisplayNameOverrideHelper::~FPropertyNodeDisplayNameOverrideHelper

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2662 · function

```
FPropertyHandleBase::CreatePropertyNameWidget::FPropertyNodeDisplayNameOverrideHelper::~FPropertyNodeDisplayNameOverrideHelper()
```

AST · строки 2662–2673

```
2664 Если (bResetDisplayName)
2666   Вызывает Implementation->GetPropertyNode()->SetDisplayNameOverride(FText::GetEmpty())
2669 Если (bResetToolTipText)
2671   Вызывает Implementation->GetPropertyNode()->SetToolTipOverride(FText::GetEmpty())
```

<a id="sym-1080071"></a>

## FPropertyHandleBase::CreatePropertyValueWidget

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2691 · function

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyValueWidget(bool bDisplayDefaultPropertyButtons) const
```

AST · строки 2691–2702

```
2693 Если ( Implementation.IsValid() && Implementation->GetPropertyNode().IsValid() )
2695   Объявляет — TSharedPtr<FPropertyEditor> PropertyEditor = FPropertyEditor::Create( Implementation->GetPropertyNode().ToSharedRef(), Implementation->GetPropertyUtilities().ToSharedRef() );
2697   Возвращает SNew( SPropertyValueWidget, PropertyEditor, Implementation->GetPropertyUtilities() ) .ShowPropertyButtons( bDisplayDefaultPropertyButtons )
2701 Возвращает SNullWidget::NullWidget
```

<a id="sym-1080072"></a>

## FPropertyHandleBase::CreatePropertyValueWidgetWithCustomization

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2704 · function

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyValueWidgetWithCustomization(const IDetailsView * DetailsView)
```

AST · строки 2704–2733

```
2706 Объявляет — FCustomPropertyTypeLayoutMap CustomPropertyTypeLayoutMap = [DetailsView]() { if ( DetailsView ) { return static_cast<const IDetailsViewPrivate*>( DetailsView )->GetCustomPropertyTypeLayoutMap(); } else { return FCustomPropertyTypeLayoutMap(); } }();
2718 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
2720 Объявляет — FPropertyTypeLayoutCallback LayoutCallback = PropertyEditorModule.GetPropertyTypeCustomization( GetProperty(), *this, CustomPropertyTypeLayoutMap );
2721 Если (LayoutCallback.IsValid())
2723   Объявляет — TSharedRef<IPropertyTypeCustomization> PropertyTypeCustomization = LayoutCallback.GetCustomizationInstance();
2725   Возвращает SNew( SStandaloneCustomizedValueWidget, PropertyTypeCustomization, AsShared() )
2727 Иначе
2730   Объявляет — const bool bDisplayDefaultPropertyButtons = false;
2731   Возвращает CreatePropertyValueWidget( bDisplayDefaultPropertyButtons )
```

<a id="sym-1080073"></a>

## FPropertyHandleBase::CreatePropertyValueWidgetWithCustomization::__anonfdc755b40b02

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2707 · function

```
FPropertyHandleBase::CreatePropertyValueWidgetWithCustomization::__anonfdc755b40b02()
```

Лямбда AST · строки 2707–2716

```
2706 Захват лямбды — [DetailsView]
2708 Если ( DetailsView )
2710   Возвращает static_cast<const IDetailsViewPrivate*>( DetailsView )->GetCustomPropertyTypeLayoutMap()
2712 Иначе
2714   Возвращает FCustomPropertyTypeLayoutMap()
```

<a id="sym-1080074"></a>

## SDefaultPropertyButtonWidgets::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2737 · function

```
SDefaultPropertyButtonWidgets::SLATE_BEGIN_ARGS(SDefaultPropertyButtonWidgets)
```

AST · строки 2737–2737

```
2737 Пустое тело функции.
```

<a id="sym-1080075"></a>

## SDefaultPropertyButtonWidgets::SLATE_END_ARGS

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2738 · function

```
SDefaultPropertyButtonWidgets::SLATE_END_ARGS()
```

Границы Ctags · строки 2738–2763

```
2742 Записывает в PropertyEditor значение InPropertyEditor
2743 Объявляет — TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox);
2745 Объявляет — TArray<TSharedRef<SWidget>> RequiredButtons;
2746 Вызывает PropertyEditorHelpers::MakeRequiredPropertyButtons(PropertyEditor.ToSharedRef(), RequiredButtons)
2747 Перебор — for (TSharedRef<SWidget> RequiredButton : RequiredButtons)
2749   Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ RequiredButton ]
2759 Операция — ChildSlot [ ButtonBox ]
```

<a id="sym-1080076"></a>

## FPropertyHandleBase::CreateDefaultPropertyButtonWidgets

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2769 · function

```
TSharedRef<SWidget> FPropertyHandleBase::CreateDefaultPropertyButtonWidgets() const
```

AST · строки 2769–2778

```
2771 Объявляет — TArray<TSharedRef<SWidget>> DefaultButtons;
2772 Если (Implementation.IsValid() && Implementation->GetPropertyNode().IsValid())
2774   Объявляет — TSharedRef<FPropertyEditor> PropertyEditor = FPropertyEditor::Create(Implementation->GetPropertyNode().ToSharedRef(), Implementation->GetPropertyUtilities().ToSharedRef());
2775   Возвращает SNew(SDefaultPropertyButtonWidgets, PropertyEditor)
2777 Возвращает SNullWidget::NullWidget
```

<a id="sym-1080077"></a>

## FPropertyHandleBase::CreateDefaultPropertyCopyPasteActions

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2780 · function

```
void FPropertyHandleBase::CreateDefaultPropertyCopyPasteActions(FUIAction & OutCopyAction,FUIAction & OutPasteAction) const
```

AST · строки 2780–2787

```
2782 Если (Implementation.IsValid())
2784   Вызывает OutCopyAction.ExecuteAction.BindStatic(&FPropertyHandleBase::CopyValueToClipboard, TWeakPtr<FPropertyValueImpl>(Implementation.ToSharedRef()))
2785   Вызывает OutPasteAction.ExecuteAction.BindStatic(&FPropertyHandleBase::PasteValueFromClipboard, TWeakPtr<FPropertyValueImpl>(Implementation.ToSharedRef()))
```

<a id="sym-1080078"></a>

## FPropertyHandleBase::IsEditConst

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2789 · function

```
bool FPropertyHandleBase::IsEditConst() const
```

Возвращает результат Implementation->IsEditConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2789–2792

```
2791 Возвращает Implementation->IsEditConst()
```

<a id="sym-1080079"></a>

## FPropertyHandleBase::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2794 · function

```
bool FPropertyHandleBase::IsEditable() const
```

AST · строки 2794–2797

```
2796 Возвращает !IsEditConst()
```

<a id="sym-1080080"></a>

## FPropertyHandleBase::IsExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2799 · function

```
bool FPropertyHandleBase::IsExpanded() const
```

Возвращает результат Implementation->IsExpanded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2799–2802

```
2801 Возвращает Implementation->IsExpanded()
```

<a id="sym-1080081"></a>

## FPropertyHandleBase::SetExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2804 · function

```
void FPropertyHandleBase::SetExpanded(bool bExpanded)
```

Передаёт управление Implementation->SetExpanded с аргументами bExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 2804–2807

```
2806 Вызывает Implementation->SetExpanded(bExpanded)
```

<a id="sym-1080082"></a>

## FPropertyHandleBase::GetValueAsFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2809 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsFormattedString(FString & OutValue,EPropertyPortFlags PortFlags) const
```

Возвращает результат Implementation->GetValueAsString с аргументами OutValue, PortFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2809–2812

```
2811 Возвращает Implementation->GetValueAsString(OutValue, PortFlags)
```

<a id="sym-1080083"></a>

## FPropertyHandleBase::GetValueAsDisplayString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2814 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsDisplayString(FString & OutValue,EPropertyPortFlags PortFlags) const
```

Возвращает результат Implementation->GetValueAsDisplayString с аргументами OutValue, PortFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2814–2817

```
2816 Возвращает Implementation->GetValueAsDisplayString(OutValue, PortFlags)
```

<a id="sym-1080084"></a>

## FPropertyHandleBase::GetValueAsFormattedText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2819 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsFormattedText(FText & OutValue) const
```

Возвращает результат Implementation->GetValueAsText с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2819–2822

```
2821 Возвращает Implementation->GetValueAsText(OutValue)
```

<a id="sym-1080085"></a>

## FPropertyHandleBase::GetValueAsDisplayText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2824 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsDisplayText(FText & OutValue) const
```

Возвращает результат Implementation->GetValueAsDisplayText с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2824–2827

```
2826 Возвращает Implementation->GetValueAsDisplayText(OutValue)
```

<a id="sym-1080086"></a>

## FPropertyHandleBase::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2829 · function

```
FPropertyAccess::Result FPropertyHandleBase::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

Возвращает результат Implementation->SetValueAsString с аргументами  InValue, Flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2829–2832

```
2831 Возвращает Implementation->SetValueAsString( InValue, Flags )
```

<a id="sym-1080087"></a>

## FPropertyHandleBase::GetChildHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2834 · function

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetChildHandle(FName ChildName,bool bRecurse) const
```

AST · строки 2834–2848

```
2837 Если ( ! ( Implementation->IsPropertyTypeOf(FArrayProperty::StaticClass() ) || Implementation->IsPropertyTypeOf(FSetProperty::StaticClass()) || Implementation->IsPropertyTypeOf(FMapProperty::StaticClass()) ) )
2839   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetChildNode( ChildName, bRecurse );
2841   Если ( PropertyNode.IsValid() )
2843     Возвращает PropertyEditorHelpers::GetPropertyHandle( PropertyNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities() )
2847 Возвращает nullptr
```

<a id="sym-1080088"></a>

## FPropertyHandleBase::GetChildHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2850 · function

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetChildHandle(uint32 ChildIndex) const
```

AST · строки 2850–2859

```
2852 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetChildNode( ChildIndex );
2854 Если ( PropertyNode.IsValid() )
2856   Возвращает PropertyEditorHelpers::GetPropertyHandle( PropertyNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities() )
2858 Возвращает nullptr
```

<a id="sym-1080089"></a>

## FPropertyHandleBase::GetParentHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2861 · function

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetParentHandle() const
```

AST · строки 2861–2870

```
2863 Объявляет — TSharedPtr<FPropertyNode> ParentNode = Implementation->GetPropertyNode()->GetParentNodeSharedPtr();
2864 Если ( ParentNode.IsValid() )
2866   Возвращает PropertyEditorHelpers::GetPropertyHandle( ParentNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities() )
2869 Возвращает nullptr
```

<a id="sym-1080090"></a>

## FPropertyHandleBase::GetKeyHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2872 · function

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetKeyHandle() const
```

AST · строки 2872–2881

```
2874 Объявляет — TSharedPtr<FPropertyNode> KeyNode = Implementation->GetPropertyNode()->GetPropertyKeyNode();
2875 Если (KeyNode.IsValid())
2877   Возвращает PropertyEditorHelpers::GetPropertyHandle(KeyNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities())
2880 Возвращает nullptr
```

<a id="sym-1080091"></a>

## FPropertyHandleBase::GetNumChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2883 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetNumChildren(uint32 & OutNumChildren) const
```

AST · строки 2883–2887

```
2885 Записывает в OutNumChildren значение Implementation->GetNumChildren()
2886 Возвращает FPropertyAccess::Success
```

<a id="sym-1080092"></a>

## FPropertyHandleBase::GetNumOuterObjects

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2889 · function

```
uint32 FPropertyHandleBase::GetNumOuterObjects() const
```

AST · строки 2889–2904

```
2891 Объявляет — uint32 NumObjects = 0;
2892 Если (Implementation->GetPropertyNode().IsValid())
2894   Объявляет — FObjectPropertyNode* ObjectNode = Implementation->GetPropertyNode()->FindObjectItemParent();
2897   Если (ObjectNode)
2899     Записывает в NumObjects значение ObjectNode->GetNumObjects()
2903 Возвращает NumObjects
```

<a id="sym-1080093"></a>

## FPropertyHandleBase::GetOuterObjects

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2906 · function

```
void FPropertyHandleBase::GetOuterObjects(TArray<UObject * > & OuterObjects) const
```

AST · строки 2906–2919

```
2908 Если (Implementation->GetPropertyNode().IsValid())
2910   Объявляет — FObjectPropertyNode* ObjectNode = Implementation->GetPropertyNode()->FindObjectItemParent();
2911   Если (ObjectNode)
2913     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNode->GetNumObjects(); ++ObjectIndex)
2915       Вызывает OuterObjects.Add(ObjectNode->GetUObject(ObjectIndex))
```

<a id="sym-1080094"></a>

## FPropertyHandleBase::GetOuterStructs

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2921 · function

```
void FPropertyHandleBase::GetOuterStructs(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

AST · строки 2921–2930

```
2923 Если (Implementation->GetPropertyNode().IsValid())
2925   Если (const FStructurePropertyNode* StructNode = Implementation->GetPropertyNode()->FindStructureItemParent())
2927     Вызывает StructNode->GetAllStructureData(OutStructs)
```

<a id="sym-1080095"></a>

## FPropertyHandleBase::GetOuterBaseClass

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2932 · function

```
const UClass * FPropertyHandleBase::GetOuterBaseClass() const
```

AST · строки 2932–2944

```
2934 Если (Implementation->GetPropertyNode().IsValid())
2936   Объявляет — FObjectPropertyNode* ObjectNode = Implementation->GetPropertyNode()->FindObjectItemParent();
2937   Если (ObjectNode)
2939     Возвращает ObjectNode->GetObjectBaseClass()
2943 Возвращает nullptr
```

<a id="sym-1080096"></a>

## FPropertyHandleBase::ReplaceOuterObjects

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2946 · function

```
void FPropertyHandleBase::ReplaceOuterObjects(const TArray<UObject * > & OuterObjects)
```

AST · строки 2946–2958

```
2948 Если (Implementation->GetPropertyNode().IsValid())
2950   Объявляет — FObjectPropertyNode* ObjectNode = Implementation->GetPropertyNode()->FindObjectItemParent();
2951   Если (ObjectNode)
2953     Вызывает ObjectNode->RemoveAllObjects()
2954     Вызывает ObjectNode->ClearCachedReadAddresses(true)
2955     Вызывает ObjectNode->AddObjects(OuterObjects)
```

<a id="sym-1080097"></a>

## FPropertyHandleBase::GetOuterPackages

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2960 · function

```
void FPropertyHandleBase::GetOuterPackages(TArray<UPackage * > & OuterPackages) const
```

AST · строки 2960–2991

```
2962 Если (Implementation->GetPropertyNode().IsValid())
2964   Объявляет — FComplexPropertyNode* ComplexNode = Implementation->GetPropertyNode()->FindComplexParent();
2965   Если (ComplexNode)
2967     Выбор ветви — switch (ComplexNode->GetPropertyType())
2969       Ветка FComplexPropertyNode::EPT_Object
2971         Объявляет — FObjectPropertyNode* ObjectNode = static_cast<FObjectPropertyNode*>(ComplexNode);
2972         Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNode->GetNumObjects(); ++ObjectIndex)
2974           Вызывает OuterPackages.Add(ObjectNode->GetUPackage(ObjectIndex))
2977         Выходит из ближайшего цикла или switch — break;
2979       Ветка FComplexPropertyNode::EPT_StandaloneStructure
2981         Объявляет — FStructurePropertyNode* StructNode = static_cast<FStructurePropertyNode*>(ComplexNode);
2982         Вызывает StructNode->GetOwnerPackages(OuterPackages)
2984         Выходит из ближайшего цикла или switch — break;
2986       Ветка default
2987         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1080098"></a>

## FPropertyHandleBase::EnumerateRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2993 · function

```
void FPropertyHandleBase::EnumerateRawData(const EnumerateRawDataFuncRef & InRawDataCallback)
```

Передаёт управление Implementation->EnumerateRawData с аргументами  InRawDataCallback . Сам вызов записан как отдельная инструкция.

AST · строки 2993–2996

```
2995 Вызывает Implementation->EnumerateRawData( InRawDataCallback )
```

<a id="sym-1080099"></a>

## FPropertyHandleBase::EnumerateConstRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 2998 · function

```
void FPropertyHandleBase::EnumerateConstRawData(const EnumerateConstRawDataFuncRef & InRawDataCallback) const
```

Передаёт управление Implementation->EnumerateConstRawData с аргументами  InRawDataCallback . Сам вызов записан как отдельная инструкция.

AST · строки 2998–3001

```
3000 Вызывает Implementation->EnumerateConstRawData( InRawDataCallback )
```

<a id="sym-1080100"></a>

## FPropertyHandleBase::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3003 · function

```
void FPropertyHandleBase::AccessRawData(TArray<void * > & RawData)
```

Передаёт управление Implementation->AccessRawData с аргументами  RawData . Сам вызов записан как отдельная инструкция.

AST · строки 3003–3006

```
3005 Вызывает Implementation->AccessRawData( RawData )
```

<a id="sym-1080101"></a>

## FPropertyHandleBase::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3008 · function

```
void FPropertyHandleBase::AccessRawData(TArray<const void * > & RawData) const
```

Передаёт управление Implementation->AccessRawData с аргументами RawData. Сам вызов записан как отдельная инструкция.

AST · строки 3008–3011

```
3010 Вызывает Implementation->AccessRawData(RawData)
```

<a id="sym-1080102"></a>

## FPropertyHandleBase::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3013 · function

```
void FPropertyHandleBase::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

Передаёт управление Implementation->SetOnPropertyValueChanged с аргументами InOnPropertyValueChanged. Сам вызов записан как отдельная инструкция.

AST · строки 3013–3016

```
3015 Вызывает Implementation->SetOnPropertyValueChanged(InOnPropertyValueChanged)
```

<a id="sym-1080103"></a>

## FPropertyHandleBase::SetOnPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3018 · function

```
void FPropertyHandleBase::SetOnPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnPropertyValueChanged)
```

Передаёт управление Implementation->SetOnPropertyValueChangedWithData с аргументами InOnPropertyValueChanged. Сам вызов записан как отдельная инструкция.

AST · строки 3018–3021

```
3020 Вызывает Implementation->SetOnPropertyValueChangedWithData(InOnPropertyValueChanged)
```

<a id="sym-1080104"></a>

## FPropertyHandleBase::SetOnChildPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3023 · function

```
void FPropertyHandleBase::SetOnChildPropertyValueChanged(const FSimpleDelegate & InOnChildPropertyValueChanged)
```

Передаёт управление Implementation->SetOnChildPropertyValueChanged с аргументами  InOnChildPropertyValueChanged . Сам вызов записан как отдельная инструкция.

AST · строки 3023–3026

```
3025 Вызывает Implementation->SetOnChildPropertyValueChanged( InOnChildPropertyValueChanged )
```

<a id="sym-1080105"></a>

## FPropertyHandleBase::SetOnChildPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3028 · function

```
void FPropertyHandleBase::SetOnChildPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnChildPropertyValueChanged)
```

Передаёт управление Implementation->SetOnChildPropertyValueChangedWithData с аргументами InOnChildPropertyValueChanged. Сам вызов записан как отдельная инструкция.

AST · строки 3028–3031

```
3030 Вызывает Implementation->SetOnChildPropertyValueChangedWithData(InOnChildPropertyValueChanged)
```

<a id="sym-1080106"></a>

## FPropertyHandleBase::SetOnPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3033 · function

```
void FPropertyHandleBase::SetOnPropertyValuePreChange(const FSimpleDelegate & InOnPropertyValuePreChange)
```

Передаёт управление Implementation->SetOnPropertyValuePreChange с аргументами InOnPropertyValuePreChange. Сам вызов записан как отдельная инструкция.

AST · строки 3033–3036

```
3035 Вызывает Implementation->SetOnPropertyValuePreChange(InOnPropertyValuePreChange)
```

<a id="sym-1080107"></a>

## FPropertyHandleBase::SetOnChildPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3038 · function

```
void FPropertyHandleBase::SetOnChildPropertyValuePreChange(const FSimpleDelegate & InOnChildPropertyValuePreChange)
```

Передаёт управление Implementation->SetOnChildPropertyValuePreChange с аргументами InOnChildPropertyValuePreChange. Сам вызов записан как отдельная инструкция.

AST · строки 3038–3041

```
3040 Вызывает Implementation->SetOnChildPropertyValuePreChange(InOnChildPropertyValuePreChange)
```

<a id="sym-1080108"></a>

## FPropertyHandleBase::SetOnPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3043 · function

```
void FPropertyHandleBase::SetOnPropertyResetToDefault(const FSimpleDelegate & InOnPropertyResetToDefault)
```

Передаёт управление Implementation->SetOnPropertyResetToDefault с аргументами InOnPropertyResetToDefault. Сам вызов записан как отдельная инструкция.

AST · строки 3043–3046

```
3045 Вызывает Implementation->SetOnPropertyResetToDefault(InOnPropertyResetToDefault)
```

<a id="sym-1080109"></a>

## FPropertyHandleBase::GetPropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3048 · function

```
TSharedPtr<FPropertyNode> FPropertyHandleBase::GetPropertyNode() const
```

Возвращает результат Implementation->GetPropertyNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3048–3051

```
3050 Возвращает Implementation->GetPropertyNode()
```

<a id="sym-1080110"></a>

## FPropertyHandleBase::OnCustomResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3053 · function

```
void FPropertyHandleBase::OnCustomResetToDefault(const FResetToDefaultOverride & CustomResetToDefault)
```

AST · строки 3053–3075

```
3055 Если (CustomResetToDefault.HasResetToDefaultHandler())
3057   Объявляет — FScopedTransaction Transaction(LOCTEXT("PropertyCustomResetToDefault", "Custom Reset to Default"));
3058   Если (Implementation->GetPropertyUtilities().IsValid() && Implementation->GetPropertyUtilities()->GetNotifyHook() != nullptr)
3060     Вызывает Implementation->GetPropertyNode()->NotifyPreChange(Implementation->GetPropertyNode()->GetProperty(), Implementation->GetPropertyUtilities()->GetNotifyHook())
3061     Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(Implementation->GetPropertyNode()->GetProperty());
3062     Вызывает Implementation->GetPropertyUtilities()->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
3065   Объявляет — FResetToDefaultHandler Delegate = CustomResetToDefault.GetPropertyResetToDefaultDelegate();
3066   Вызывает Delegate.ExecuteIfBound(SharedThis(this))
3069   Объявляет — FPropertyChangedEvent ChangeEvent(Implementation->GetPropertyNode()->GetProperty());
3070   Если (Implementation->GetPropertyUtilities().IsValid() && Implementation->GetPropertyUtilities()->GetNotifyHook() != nullptr)
3072     Вызывает Implementation->GetPropertyNode()->NotifyPostChange(ChangeEvent, Implementation->GetPropertyUtilities()->GetNotifyHook())
```

<a id="sym-1080111"></a>

## FPropertyHandleBase::GetIndexInArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3077 · function

```
int32 FPropertyHandleBase::GetIndexInArray() const
```

AST · строки 3077–3085

```
3079 Если ( Implementation->GetPropertyNode().IsValid() )
3081   Возвращает Implementation->GetPropertyNode()->GetArrayIndex()
3084 Возвращает INDEX_NONE
```

<a id="sym-1080112"></a>

## FPropertyHandleBase::GetPropertyClass

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3087 · function

```
const FFieldClass * FPropertyHandleBase::GetPropertyClass() const
```

AST · строки 3087–3096

```
3089 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3090 Если ( PropertyNode.IsValid() && PropertyNode->GetProperty() )
3092   Возвращает PropertyNode->GetProperty()->GetClass()
3095 Возвращает nullptr
```

<a id="sym-1080113"></a>

## FPropertyHandleBase::GetProperty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3098 · function

```
FProperty * FPropertyHandleBase::GetProperty() const
```

AST · строки 3098–3107

```
3100 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3101 Если ( PropertyNode.IsValid() )
3103   Возвращает PropertyNode->GetProperty()
3106 Возвращает nullptr
```

<a id="sym-1080114"></a>

## FPropertyHandleBase::GetMetaDataProperty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3109 · function

```
FProperty * FPropertyHandleBase::GetMetaDataProperty() const
```

AST · строки 3109–3118

```
3111 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3112 Если ( PropertyNode.IsValid() )
3114   Возвращает PropertyNode->GetMetaDataProperty()
3117 Возвращает nullptr
```

<a id="sym-1080115"></a>

## FPropertyHandleBase::HasMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3120 · function

```
bool FPropertyHandleBase::HasMetaData(const FName & Key) const
```

AST · строки 3120–3129

```
3122 Если (const FString* InstanceValue = GetInstanceMetaData(Key))
3124   Возвращает true
3127 Объявляет — const FProperty* MetaDataProperty = GetMetaDataProperty();
3128 Возвращает MetaDataProperty ? MetaDataProperty->HasMetaData(Key) : false
```

<a id="sym-1080116"></a>

## FPropertyHandleBase::GetMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3131 · function

```
const FString & FPropertyHandleBase::GetMetaData(const FName & Key) const
```

Границы Ctags · строки 3131–3143

```
3134 Объявляет — static const FString EmptyString = TEXT("");
3136 Если (const FString* InstanceValue = GetInstanceMetaData(Key))
3138   Возвращает *InstanceValue
3141 Объявляет — const FProperty* MetaDataProperty = GetMetaDataProperty();
3142 Возвращает MetaDataProperty ? MetaDataProperty->GetMetaData(Key) : EmptyString
```

<a id="sym-1080117"></a>

## FPropertyHandleBase::GetBoolMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3145 · function

```
bool FPropertyHandleBase::GetBoolMetaData(const FName & Key) const
```

AST · строки 3145–3154

```
3147 Если (!HasMetaData(Key))
3149   Возвращает false
3152 Объявляет — const FString& StringValue = GetMetaData(Key);
3153 Возвращает StringValue.IsEmpty() || StringValue == TEXT("true")
```

<a id="sym-1080118"></a>

## FPropertyHandleBase::GetIntMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3156 · function

```
int32 FPropertyHandleBase::GetIntMetaData(const FName & Key) const
```

AST · строки 3156–3160

```
3158 Объявляет — const FString& StringValue = GetMetaData(Key);
3159 Возвращает FCString::Atoi(*StringValue)
```

<a id="sym-1080119"></a>

## FPropertyHandleBase::GetFloatMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3162 · function

```
float FPropertyHandleBase::GetFloatMetaData(const FName & Key) const
```

AST · строки 3162–3166

```
3164 Объявляет — const FString& StringValue = GetMetaData(Key);
3165 Возвращает FCString::Atof(*StringValue)
```

<a id="sym-1080120"></a>

## FPropertyHandleBase::GetDoubleMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3168 · function

```
double FPropertyHandleBase::GetDoubleMetaData(const FName & Key) const
```

AST · строки 3168–3172

```
3170 Объявляет — const FString& StringValue = GetMetaData(Key);
3171 Возвращает FCString::Atod(*StringValue)
```

<a id="sym-1080121"></a>

## FPropertyHandleBase::GetClassMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3174 · function

```
UClass * FPropertyHandleBase::GetClassMetaData(const FName & Key) const
```

AST · строки 3174–3179

```
3176 Объявляет — const FString& ClassName = GetMetaData(Key);
3177 Объявляет — UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName);
3178 Возвращает FoundClass
```

<a id="sym-1080122"></a>

## FPropertyHandleBase::SetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3181 · function

```
void FPropertyHandleBase::SetInstanceMetaData(const FName & Key,const FString & Value)
```

AST · строки 3181–3188

```
3183 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3184 Если (PropertyNode.IsValid())
3186   Вызывает PropertyNode->SetInstanceMetaData(Key, Value)
```

<a id="sym-1080123"></a>

## FPropertyHandleBase::GetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3190 · function

```
const FString * FPropertyHandleBase::GetInstanceMetaData(const FName & Key) const
```

AST · строки 3190–3199

```
3192 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3193 Если (PropertyNode.IsValid())
3195   Возвращает PropertyNode->GetInstanceMetaData(Key)
3198 Возвращает nullptr
```

<a id="sym-1080124"></a>

## FPropertyHandleBase::GetInstanceMetaDataMap

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3201 · function

```
const TMap<FName,FString> * FPropertyHandleBase::GetInstanceMetaDataMap() const
```

AST · строки 3201–3210

```
3203 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3204 Если (PropertyNode.IsValid())
3206   Возвращает PropertyNode->GetInstanceMetaDataMap()
3209 Возвращает nullptr
```

<a id="sym-1080125"></a>

## FPropertyHandleBase::GetToolTipText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3212 · function

```
FText FPropertyHandleBase::GetToolTipText() const
```

AST · строки 3212–3221

```
3214 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3215 Если ( PropertyNode.IsValid() )
3217   Возвращает PropertyNode->GetToolTipText()
3220 Возвращает FText::GetEmpty()
```

<a id="sym-1080126"></a>

## FPropertyHandleBase::SetToolTipText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3223 · function

```
void FPropertyHandleBase::SetToolTipText(const FText & ToolTip)
```

AST · строки 3223–3230

```
3225 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3226 Если (PropertyNode.IsValid())
3228   Вызывает PropertyNode->SetToolTipOverride( ToolTip )
```

<a id="sym-1080127"></a>

## FPropertyHandleBase::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3232 · function

```
uint8 * FPropertyHandleBase::GetValueBaseAddress(uint8 * Base) const
```

AST · строки 3232–3241

```
3234 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3235 Если (PropertyNode.IsValid())
3237   Возвращает PropertyNode->GetValueBaseAddress(Base, PropertyNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0)
3240 Возвращает nullptr
```

<a id="sym-1080128"></a>

## FPropertyHandleBase::GetNumPerObjectValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3243 · function

```
int32 FPropertyHandleBase::GetNumPerObjectValues() const
```

AST · строки 3243–3255

```
3245 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3246 Если (PropertyNode.IsValid() && PropertyNode->GetProperty())
3248   Объявляет — FComplexPropertyNode* ComplexNode = PropertyNode->FindComplexParent();
3249   Если (ComplexNode)
3251     Возвращает ComplexNode->GetInstancesNum()
3254 Возвращает 0
```

<a id="sym-1080129"></a>

## FPropertyHandleBase::SetPerObjectValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3257 · function

```
FPropertyAccess::Result FPropertyHandleBase::SetPerObjectValues(const TArray<FString> & InPerObjectValues,EPropertyValueSetFlags::Type Flags)
```

AST · строки 3257–3279

```
3259 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3260 Если ( PropertyNode.IsValid() && PropertyNode->GetProperty() )
3262   Объявляет — FComplexPropertyNode* ComplexNode = PropertyNode->FindComplexParent();
3264   Если (ComplexNode && InPerObjectValues.Num() == ComplexNode->GetInstancesNum())
3266     Объявляет — TArray<FObjectBaseAddress> ObjectsToModify;
3267     Вызывает Implementation->GetObjectsToModify( ObjectsToModify, PropertyNode.Get() )
3269     Если (ObjectsToModify.Num() > 0)
3271       Вызывает Implementation->ImportText( ObjectsToModify, InPerObjectValues, PropertyNode.Get(), Flags )
3274     Возвращает FPropertyAccess::Success
3278 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080130"></a>

## FPropertyHandleBase::GetPerObjectValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3281 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetPerObjectValues(TArray<FString> & OutPerObjectValues) const
```

AST · строки 3281–3315

```
3283 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
3284 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3285 Если ( PropertyNode.IsValid() && PropertyNode->GetProperty() )
3288   Объявляет — FReadAddressList ReadAddresses;
3289   Вызывает PropertyNode->GetReadAddress( !!PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false )
3291   Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
3293   Если ( ReadAddresses.Num() > 0 )
3296     Вызывает OutPerObjectValues.SetNum( ReadAddresses.Num(), EAllowShrinking::No )
3297     Цикл — for ( int32 AddrIndex = 0 ; AddrIndex < ReadAddresses.Num() ; ++AddrIndex )
3299       Объявляет — uint8* Address = ReadAddresses.GetAddress(AddrIndex);
3300       Если ( Address )
3302         Вызывает NodeProperty->ExportText_Direct(OutPerObjectValues[AddrIndex], Address, Address, nullptr, 0 )
3304       Иначе
3306         Вызывает OutPerObjectValues[AddrIndex].Reset()
3310     Записывает в Result значение FPropertyAccess::Success
3314 Возвращает Result
```

<a id="sym-1080131"></a>

## FPropertyHandleBase::SetPerObjectValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3317 · function

```
FPropertyAccess::Result FPropertyHandleBase::SetPerObjectValue(const int32 ObjectIndex,const FString & ObjectValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 3317–3344

```
3319 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
3321 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3322 Если (PropertyNode.IsValid() && PropertyNode->GetProperty())
3324   Вызывает Implementation->EnumerateObjectsToModify(PropertyNode.Get(), [&](const FObjectBaseAddress& ObjectToModify, const int32 ObjIndex, const int32 NumObjects) -> bool { if (ObjIndex == ObjectIndex) { TArray<FObjectBaseAddress> ObjectsToModify; ObjectsToModify.Add(ObjectToModify); TArray<FString> PerObjectValues; PerObjectValues.Add(ObjectValue); Implementation->ImportText(ObjectsToModify, PerObjectValues, PropertyNode.Get(), Flags); Result = FPropertyAccess::Success; return false; // End enumeration } return true; })
3343 Возвращает Result
```

<a id="sym-1080132"></a>

## FPropertyHandleBase::SetPerObjectValue::__anonfdc755b40c02

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3325 · function

```
bool FPropertyHandleBase::SetPerObjectValue::__anonfdc755b40c02(const FObjectBaseAddress& ObjectToModify, const int32 ObjIndex, const int32 NumObjects)
```

Лямбда AST · строки 3325–3340

```
3324 Захват лямбды — [&]
3326 Если (ObjIndex == ObjectIndex)
3328   Объявляет — TArray<FObjectBaseAddress> ObjectsToModify;
3329   Вызывает ObjectsToModify.Add(ObjectToModify)
3331   Объявляет — TArray<FString> PerObjectValues;
3332   Вызывает PerObjectValues.Add(ObjectValue)
3334   Вызывает Implementation->ImportText(ObjectsToModify, PerObjectValues, PropertyNode.Get(), Flags)
3336   Записывает в Result значение FPropertyAccess::Success
3337   Возвращает false
3339 Возвращает true
```

<a id="sym-1080133"></a>

## FPropertyHandleBase::GetPerObjectValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3346 · function

```
FPropertyAccess::Result FPropertyHandleBase::GetPerObjectValue(const int32 ObjectIndex,FString & OutObjectValue) const
```

AST · строки 3346–3376

```
3348 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
3350 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3351 Если (PropertyNode.IsValid() && PropertyNode->GetProperty())
3354   Объявляет — FReadAddressList ReadAddresses;
3355   Вызывает PropertyNode->GetReadAddress(!!PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false)
3357   Объявляет — FProperty* NodeProperty = PropertyNode->GetProperty();
3359   Если (ReadAddresses.IsValidIndex(ObjectIndex))
3361     Объявляет — uint8* Address = ReadAddresses.GetAddress(ObjectIndex);
3362     Если (Address)
3364       Вызывает NodeProperty->ExportText_Direct(OutObjectValue, Address, Address, nullptr, 0)
3366     Иначе
3368       Вызывает OutObjectValue.Reset()
3371     Записывает в Result значение FPropertyAccess::Success
3375 Возвращает Result
```

<a id="sym-1080134"></a>

## FPropertyHandleBase::GeneratePossibleValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3378 · function

```
bool FPropertyHandleBase::GeneratePossibleValues(TArray<TSharedPtr<FString>> & OutOptionStrings,TArray<FText> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

AST · строки 3378–3394

```
3380 Объявляет — TArray<FText> DisplayNames;
3381 Объявляет — TArray<FString> ValueStrings;
3382 Объявляет — const bool bUsesDisplayNames = GeneratePossibleValues(ValueStrings, OutToolTips, OutRestrictedItems, &DisplayNames);
3384 Если (bUsesDisplayNames)
3386   Вызывает Algo::Transform(DisplayNames, OutOptionStrings, [](const FText& Str) { return MakeShared<FString>(Str.ToString()); })
3388 Иначе
3390   Вызывает Algo::Transform(ValueStrings, OutOptionStrings, [](const FString& Str) { return MakeShared<FString>(Str); })
3393 Возвращает bUsesDisplayNames
```

<a id="sym-1080135"></a>

## FPropertyHandleBase::GeneratePossibleValues::__anonfdc755b40d02

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3386 · function

```
FPropertyHandleBase::GeneratePossibleValues::__anonfdc755b40d02(const FText& Str)
```

Лямбда AST · строки 3386–3386

```
3386 Захват лямбды — []
3386 Возвращает MakeShared<FString>(Str.ToString())
```

<a id="sym-1080136"></a>

## FPropertyHandleBase::GeneratePossibleValues::__anonfdc755b40e02

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3390 · function

```
FPropertyHandleBase::GeneratePossibleValues::__anonfdc755b40e02(const FString& Str)
```

Лямбда AST · строки 3390–3390

```
3390 Захват лямбды — []
3390 Возвращает MakeShared<FString>(Str)
```

<a id="sym-1080137"></a>

## FPropertyHandleBase::GeneratePossibleValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3396 · function

```
bool FPropertyHandleBase::GeneratePossibleValues(TArray<FString> & OutOptionStrings,TArray<FText> & OutToolTips,TArray<bool> & OutRestrictedItems,TArray<FText> * OutDisplayNames)
```

AST · строки 3396–3554

```
3398 Объявляет — FProperty* Property = GetProperty();
3399 Если (Property == nullptr)
3401   Возвращает false
3404 Объявляет — bool bUsesAlternateDisplayValues = false;
3406 Объявляет — UEnum* Enum = nullptr;
3407 Если ( const FByteProperty* ByteProperty = CastField<const FByteProperty>( Property ) )
3409   Записывает в Enum значение ByteProperty->Enum
3411 Иначе
3411   Если ( const FEnumProperty* EnumProperty = CastField<const FEnumProperty>( Property ) )
3413     Записывает в Enum значение EnumProperty->GetEnum()
3415   Иначе
3415     Если ( Property->IsA(FStrProperty::StaticClass()) && Property->HasMetaData( TEXT("Enum") ) )
3417       Объявляет — const FString& EnumName = Property->GetMetaData(TEXT("Enum"));
3418       Записывает в Enum значение UClass::TryFindTypeSlow<UEnum>(EnumName, EFindFirstObjectOptions::ExactClass)
3419       Вызывает check( Enum )
3422 Если ( Enum )
3424   Объявляет — TArray<UObject*> OuterObjects;
3425   Вызывает GetOuterObjects(OuterObjects)
3427   Объявляет — const TArray<FName> ValidEnumValues = PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(Property, Enum);
3428   Объявляет — const TArray<FName> InvalidEnumValues = PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(Property, Enum);
3429   Объявляет — const TArray<FName> RestrictedEnumValues = PropertyEditorHelpers::GetRestrictedEnumsFromPropertyOverride(OuterObjects, Property, Enum);
3431   Объявляет — const TMap<FName, FText> EnumValueDisplayNameOverrides = PropertyEditorHelpers::GetEnumValueDisplayNamesFromPropertyOverride(Property, Enum);
3434   Цикл — for( int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex )
3437     Объявляет — bool bShouldBeHidden = Enum->HasMetaData(TEXT("Hidden"), EnumIndex ) || Enum->HasMetaData(TEXT("Spacer"), EnumIndex );
3438     Если (!bShouldBeHidden)
3440       Если (ValidEnumValues.Num() > 0)
3442         Записывает в bShouldBeHidden значение !ValidEnumValues.Contains(Enum->GetNameByIndex(EnumIndex))
3445       Иначе
3445         Если (InvalidEnumValues.Num() > 0)
3447           Записывает в bShouldBeHidden значение InvalidEnumValues.Contains(Enum->GetNameByIndex(EnumIndex))
3451     Если (!bShouldBeHidden)
3453       Записывает в bShouldBeHidden значение IsHidden(Enum->GetNameStringByIndex(EnumIndex))
3456     Если ( !bShouldBeHidden )
3459       Объявляет — FString EnumName = Enum->GetNameStringByIndex(EnumIndex);
3460       Объявляет — FString EnumDisplayName = EnumValueDisplayNameOverrides.FindRef(Enum->GetNameByIndex(EnumIndex)).ToString();
3461       Если (EnumDisplayName.IsEmpty())
3463         Записывает в EnumDisplayName значение Enum->GetDisplayNameTextByIndex(EnumIndex).ToString()
3466       Объявляет — FText RestrictionTooltip;
3467       Объявляет — const bool bIsRestricted = GenerateRestrictionToolTip(EnumName, RestrictionTooltip) || RestrictedEnumValues.Contains(Enum->GetNameByIndex(EnumIndex));
3468       Вызывает OutRestrictedItems.Add(bIsRestricted)
3470       Объявляет — const bool bHasDisplayName = EnumDisplayName.Len() > 0;
3472       Если (OutDisplayNames)
3474         Если (bHasDisplayName)
3476           Вызывает OutDisplayNames->Add(FText::FromString(EnumDisplayName))
3477           Записывает в bUsesAlternateDisplayValues значение true
3479         Иначе
3482           Вызывает OutDisplayNames->Add(FText::FromString(EnumName))
3486       Вызывает OutOptionStrings.Add(EnumName)
3488       Объявляет — FText EnumValueToolTip = bIsRestricted ? RestrictionTooltip : Enum->GetToolTipTextByIndex(EnumIndex);
3489       Вызывает OutToolTips.Add(MoveTemp(EnumValueToolTip))
3491     Иначе
3493       Вызывает OutToolTips.Add(FText())
3498 Объявляет — FName MetaDataKey = PropertyEditorHelpers::GetPropertyOptionsMetaDataKey(Property);
3499 Если (!MetaDataKey.IsNone())
3501   Объявляет — FString GetOptionsFunctionName = Property->GetOwnerProperty()->GetMetaData(MetaDataKey);
3502   Если (!GetOptionsFunctionName.IsEmpty())
3504     Объявляет — TArray<UObject*> OuterObjects;
3505     Вызывает GetOuterObjects(OuterObjects)
3507     Вызывает PropertyEditorUtils::GetPropertyOptions(OuterObjects, GetOptionsFunctionName, OutOptionStrings, OutDisplayNames)
3509     Если (OutDisplayNames && !OutDisplayNames->IsEmpty())
3511       Записывает в bUsesAlternateDisplayValues значение true
3515 Иначе
3515   Если ( Property->IsA(FClassProperty::StaticClass()) || Property->IsA(FSoftClassProperty::StaticClass()) )
3517     Объявляет — UClass* MetaClass = Property->IsA(FClassProperty::StaticClass()) ? CastFieldChecked<FClassProperty>(Property)->MetaClass : CastFieldChecked<FSoftClassProperty>(Property)->MetaClass;
3521     Объявляет — FString NoneStr( TEXT("None") );
3522     Вызывает OutOptionStrings.Add( NoneStr )
3523     Если (OutDisplayNames)
3525       Вызывает OutDisplayNames->Add(FText::FromString(NoneStr))
3528     Объявляет — const bool bAllowAbstract = Property->GetOwnerProperty()->HasMetaData(TEXT("AllowAbstract"));
3529     Объявляет — const bool bBlueprintBaseOnly = Property->GetOwnerProperty()->HasMetaData(TEXT("BlueprintBaseOnly"));
3530     Объявляет — const bool bAllowOnlyPlaceable = Property->GetOwnerProperty()->HasMetaData(TEXT("OnlyPlaceable"));
3531     Объявляет — UClass* InterfaceThatMustBeImplemented = Property->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement"));
3533     Если (!bAllowOnlyPlaceable || MetaClass->IsChildOf<AActor>())
3535       Цикл — for (TObjectIterator<UClass> It; It; ++It)
3537         Если (It->IsChildOf(MetaClass) && PropertyEditorHelpers::IsEditInlineClassAllowed(*It, bAllowAbstract) && (!bBlueprintBaseOnly || FKismetEditorUtilities::CanCreateBlueprintOfClass(*It)) && (!InterfaceThatMustBeImplemented || It->ImplementsInterface(InterfaceThatMustBeImplemented)) && (!bAllowOnlyPlaceable || !It->HasAnyClassFlags(CLASS_Abstract | CLASS_NotPlaceable)))
3543           Вызывает OutOptionStrings.Add(It->GetName())
3544           Если (OutDisplayNames)
3546             Вызывает OutDisplayNames->Add(FText::FromString(It->GetName()))
3553 Возвращает bUsesAlternateDisplayValues
```

<a id="sym-1080138"></a>

## FPropertyHandleBase::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3556 · function

```
void FPropertyHandleBase::NotifyPreChange()
```

AST · строки 3556–3563

```
3558 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3559 Если ( PropertyNode.IsValid() )
3561   Вызывает PropertyNode->NotifyPreChange( PropertyNode->GetProperty(), Implementation->GetNotifyHook() )
```

<a id="sym-1080139"></a>

## BuildArrayIndices

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3565 · function

```
TArray<TMap<FString,int32>> BuildArrayIndices(const TSharedPtr<FPropertyNode> & PropertyNode)
```

AST · строки 3565–3589

```
3567 Объявляет — TArray<TMap<FString, int32>> ArrayIndices;
3568 Объявляет — FReadAddressList ReadAddresses;
3569 Вызывает PropertyNode->GetReadAddress(PropertyNode->HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false, true)
3571 Объявляет — const int32 ObjectNum = ReadAddresses.Num();
3572 Если (ArrayIndices.IsEmpty())
3574   Вызывает ArrayIndices.SetNum(ObjectNum)
3577 Цикл — for (const FPropertyNode* ItemNode = PropertyNode.Get(); ItemNode; ItemNode = ItemNode->GetParentNode())
3579   Если (int32 Index = ItemNode->GetArrayIndex(); Index != INDEX_NONE)
3581     Цикл — for (int ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
3583       Вызывает ArrayIndices[ObjectIndex].Add(ItemNode->GetProperty()->GetName(), Index)
3588 Возвращает ArrayIndices
```

<a id="sym-1080140"></a>

## FPropertyHandleBase::NotifyPostChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3591 · function

```
void FPropertyHandleBase::NotifyPostChange(EPropertyChangeType::Type ChangeType)
```

AST · строки 3591–3612

```
3593 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3594 Если ( PropertyNode.IsValid() )
3596   Объявляет — TArray<const UObject*> ObjectsBeingChanged;
3597   Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindObjectItemParent();
3598   Если (ObjectNode)
3600     Вызывает ObjectsBeingChanged.Reserve(ObjectNode->GetNumObjects())
3601     Цикл — for(int32 ObjectIndex = 0; ObjectIndex < ObjectNode->GetNumObjects(); ++ObjectIndex)
3603       Вызывает ObjectsBeingChanged.Add(ObjectNode->GetUObject(ObjectIndex))
3607   Объявляет — FPropertyChangedEvent PropertyChangedEvent( PropertyNode->GetProperty(), ChangeType, MakeArrayView(ObjectsBeingChanged) );
3608   Объявляет — TArray<TMap<FString, int32>> ArrayIndices = BuildArrayIndices(PropertyNode);
3609   Вызывает PropertyChangedEvent.SetArrayIndexPerObject(ArrayIndices)
3610   Вызывает PropertyNode->NotifyPostChange( PropertyChangedEvent, Implementation->GetNotifyHook())
```

<a id="sym-1080141"></a>

## FPropertyHandleBase::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3614 · function

```
void FPropertyHandleBase::NotifyFinishedChangingProperties()
```

AST · строки 3614–3623

```
3616 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3617 Если ( PropertyNode.IsValid() )
3619   Объявляет — FPropertyChangedEvent ChangeEvent(PropertyNode->GetProperty(), EPropertyChangeType::ValueSet);
3620   Вызывает PropertyNode->FixPropertiesInEvent(ChangeEvent)
3621   Вызывает Implementation->GetPropertyUtilities()->NotifyFinishedChangingProperties(ChangeEvent)
```

<a id="sym-1080142"></a>

## FPropertyHandleBase::SetObjectValueFromSelection

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3625 · function

```
FPropertyAccess::Result FPropertyHandleBase::SetObjectValueFromSelection()
```

AST · строки 3625–3629

```
3628 Возвращает FPropertyAccess::Result::Fail
```

<a id="sym-1080143"></a>

## FPropertyHandleBase::AddRestriction

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3631 · function

```
void FPropertyHandleBase::AddRestriction(TSharedRef<const FPropertyRestriction> Restriction)
```

AST · строки 3631–3638

```
3633 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3634 Если ( PropertyNode.IsValid() )
3636   Вызывает PropertyNode->AddRestriction(Restriction)
```

<a id="sym-1080144"></a>

## FPropertyHandleBase::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3640 · function

```
bool FPropertyHandleBase::IsRestricted(const FString & Value) const
```

AST · строки 3640–3648

```
3642 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3643 Если ( PropertyNode.IsValid() )
3645   Возвращает PropertyNode->IsRestricted(Value)
3647 Возвращает false
```

<a id="sym-1080145"></a>

## FPropertyHandleBase::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3650 · function

```
bool FPropertyHandleBase::IsRestricted(const FString & Value,TArray<FText> & OutReasons) const
```

AST · строки 3650–3658

```
3652 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3653 Если ( PropertyNode.IsValid() )
3655   Возвращает PropertyNode->IsRestricted(Value, OutReasons)
3657 Возвращает false
```

<a id="sym-1080146"></a>

## FPropertyHandleBase::IsHidden

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3660 · function

```
bool FPropertyHandleBase::IsHidden(const FString & Value) const
```

AST · строки 3660–3668

```
3662 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3663 Если ( PropertyNode.IsValid() )
3665   Возвращает PropertyNode->IsHidden(Value)
3667 Возвращает false
```

<a id="sym-1080147"></a>

## FPropertyHandleBase::IsHidden

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3670 · function

```
bool FPropertyHandleBase::IsHidden(const FString & Value,TArray<FText> & OutReasons) const
```

AST · строки 3670–3678

```
3672 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3673 Если ( PropertyNode.IsValid() )
3675   Возвращает PropertyNode->IsHidden(Value, &OutReasons)
3677 Возвращает false
```

<a id="sym-1080148"></a>

## FPropertyHandleBase::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3680 · function

```
bool FPropertyHandleBase::IsDisabled(const FString & Value) const
```

AST · строки 3680–3688

```
3682 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3683 Если ( PropertyNode.IsValid() )
3685   Возвращает PropertyNode->IsDisabled(Value)
3687 Возвращает false
```

<a id="sym-1080149"></a>

## FPropertyHandleBase::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3690 · function

```
bool FPropertyHandleBase::IsDisabled(const FString & Value,TArray<FText> & OutReasons) const
```

AST · строки 3690–3698

```
3692 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3693 Если ( PropertyNode.IsValid() )
3695   Возвращает PropertyNode->IsDisabled(Value, &OutReasons)
3697 Возвращает false
```

<a id="sym-1080150"></a>

## FPropertyHandleBase::GenerateRestrictionToolTip

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3700 · function

```
bool FPropertyHandleBase::GenerateRestrictionToolTip(const FString & Value,FText & OutTooltip) const
```

AST · строки 3700–3708

```
3702 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3703 Если ( PropertyNode.IsValid() )
3705   Возвращает PropertyNode->GenerateRestrictionToolTip(Value, OutTooltip)
3707 Возвращает false
```

<a id="sym-1080151"></a>

## FPropertyHandleBase::SetIgnoreValidation

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3710 · function

```
void FPropertyHandleBase::SetIgnoreValidation(bool bInIgnore)
```

AST · строки 3710–3717

```
3712 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3713 Если ( PropertyNode.IsValid() )
3715   Вызывает PropertyNode->SetNodeFlags( EPropertyNodeFlags::SkipChildValidation, bInIgnore)
```

<a id="sym-1080152"></a>

## FPropertyHandleBase::AddChildStructure

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3719 · function

```
TArray<TSharedPtr<IPropertyHandle>> FPropertyHandleBase::AddChildStructure(TSharedRef<FStructOnScope> InStruct)
```

AST · строки 3719–3723

```
3721 Объявляет — TSharedRef<FStructOnScopeStructureDataProvider> StructProvider = MakeShared<FStructOnScopeStructureDataProvider>(InStruct.ToSharedPtr());
3722 Возвращает AddChildStructure(StructProvider)
```

<a id="sym-1080153"></a>

## FPropertyHandleBase::AddChildStructure

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3725 · function

```
TArray<TSharedPtr<IPropertyHandle>> FPropertyHandleBase::AddChildStructure(TSharedRef<IStructureDataProvider> InStructProvider)
```

AST · строки 3725–3762

```
3727 Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles;
3729 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
3730 Если ( !PropertyNode.IsValid() )
3732   Возвращает PropertyHandles
3735 Объявляет — TSharedPtr<FStructurePropertyNode> StructPropertyNode( new FStructurePropertyNode );
3736 Вызывает StructPropertyNode->SetStructure(InStructProvider)
3738 Объявляет — FPropertyNodeInitParams RootInitParams;
3739 Записывает в RootInitParams.ParentNode значение PropertyNode
3740 Записывает в RootInitParams.Property значение nullptr
3741 Записывает в RootInitParams.ArrayOffset значение 0
3742 Записывает в RootInitParams.ArrayIndex значение INDEX_NONE
3743 Записывает в RootInitParams.bAllowChildren значение true
3744 Записывает в RootInitParams.bForceHiddenPropertyVisibility значение FPropertySettings::Get().ShowHiddenProperties()
3745 Записывает в RootInitParams.bCreateCategoryNodes значение false
3747 Вызывает StructPropertyNode->InitNode(RootInitParams)
3750 Цикл — for (int32 ChildNodeIndex = 0; ChildNodeIndex < StructPropertyNode->GetNumChildNodes(); ChildNodeIndex++)
3752   Вызывает PropertyHandles.Add(PropertyEditorHelpers::GetPropertyHandle( StructPropertyNode->GetChildNode(ChildNodeIndex).ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities() ))
3759 Вызывает PropertyNode->AddChildNode(StructPropertyNode)
3761 Возвращает PropertyHandles
```

<a id="sym-1080154"></a>

## FPropertyHandleBase::RemoveChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3764 · function

```
void FPropertyHandleBase::RemoveChildren()
```

AST · строки 3764–3770

```
3766 Если (const TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode())
3768   Вызывает PropertyNode->RemoveAllChildNodes()
```

<a id="sym-1080155"></a>

## FPropertyHandleBase::CanResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3772 · function

```
bool FPropertyHandleBase::CanResetToDefault() const
```

AST · строки 3772–3785

```
3774 Объявляет — FProperty* Property = GetProperty();
3775 Если (Property == nullptr)
3777   Возвращает false
3781 Объявляет — const bool bFixedSized = (Property->PropertyFlags & CPF_EditFixedSize) != 0;
3782 Объявляет — const bool bCanResetToDefault = (Property->PropertyFlags & CPF_Config) == 0 && !IsEditConst();
3784 Возвращает bCanResetToDefault && !bFixedSized && DiffersFromDefault()
```

<a id="sym-1080156"></a>

## FPropertyHandleBase::ExecuteCustomResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3787 · function

```
void FPropertyHandleBase::ExecuteCustomResetToDefault(const FResetToDefaultOverride & InOnCustomResetToDefault)
```

AST · строки 3787–3802

```
3790 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtilities = Implementation->GetPropertyUtilities();
3791 Если (PropertyUtilities.IsValid())
3793   Объявляет — TSharedPtr<FPropertyHandleBase> ThisShared = SharedThis(this);
3794   Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateLambda([ThisShared, InOnCustomResetToDefault]() { if (ThisShared.IsValid()) { ThisShared->OnCustomResetToDefault(InOnCustomResetToDefault); } }))
```

<a id="sym-1080157"></a>

## FPropertyHandleBase::ExecuteCustomResetToDefault::__anonfdc755b40f02

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3795 · function

```
FPropertyHandleBase::ExecuteCustomResetToDefault::__anonfdc755b40f02()
```

Лямбда AST · строки 3795–3800

```
3794 Захват лямбды — [ThisShared, InOnCustomResetToDefault]
3796 Если (ThisShared.IsValid())
3798   Вызывает ThisShared->OnCustomResetToDefault(InOnCustomResetToDefault)
```

<a id="sym-1080158"></a>

## FPropertyHandleBase::GetDefaultCategoryName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3804 · function

```
FName FPropertyHandleBase::GetDefaultCategoryName() const
```

AST · строки 3804–3813

```
3806 Объявляет — FProperty* Property = GetProperty();
3807 Если (Property)
3809   Возвращает FObjectEditorUtils::GetCategoryFName(Property)
3812 Возвращает NAME_None
```

<a id="sym-1080159"></a>

## FPropertyHandleBase::GetDefaultCategoryText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3815 · function

```
FText FPropertyHandleBase::GetDefaultCategoryText() const
```

AST · строки 3815–3825

```
3817 Объявляет — FProperty* Property = GetProperty();
3819 Если (Property)
3821   Возвращает FObjectEditorUtils::GetCategoryText(Property)
3824 Возвращает FText::GetEmpty()
```

<a id="sym-1080160"></a>

## FPropertyHandleBase::CopyValueToClipboard

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3827 · function

```
void FPropertyHandleBase::CopyValueToClipboard(TWeakPtr<FPropertyValueImpl> ImplementationWeak)
```

AST · строки 3827–3838

```
3829 Объявляет — TSharedPtr<FPropertyValueImpl> Implementation = ImplementationWeak.Pin();
3830 Если (Implementation.IsValid())
3832   Объявляет — FString Value;
3833   Если (Implementation->GetValueAsString(Value, PPF_Copy) == FPropertyAccess::Success)
3835     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-1080161"></a>

## FPropertyHandleBase::PasteValueFromClipboard

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3840 · function

```
void FPropertyHandleBase::PasteValueFromClipboard(TWeakPtr<FPropertyValueImpl> ImplementationWeak)
```

AST · строки 3840–3852

```
3842 Объявляет — TSharedPtr<FPropertyValueImpl> Implementation = ImplementationWeak.Pin();
3843 Если (Implementation.IsValid())
3845   Объявляет — FString Value;
3846   Вызывает FPlatformApplicationMisc::ClipboardPaste(Value)
3847   Если (Value.IsEmpty() == false)
3849     Вызывает Implementation->SetValueAsString(Value, EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1080162"></a>

## IMPLEMENT_PROPERTY_VALUE

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3861 · function

```
FPropertyHandleInt IMPLEMENT_PROPERTY_VALUE(FPropertyHandleFloat)
```

Границы Ctags · строки 3861–3906

```
3878 Объявляет — FProperty* Property = PropertyNode->GetProperty();
3880 Если ( Property == nullptr )
3882   Возвращает false
3885 Объявляет — bool bIsSupported = Property->IsA<FInt8Property>() || Property->IsA<FInt16Property>() || Property->IsA<FIntProperty>() || Property->IsA<FInt64Property>() || Property->IsA<FUInt16Property>() || Property->IsA<FUInt32Property>() || Property->IsA<FUInt64Property>();
3894 Если (!bIsSupported)
3896   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
3899     Объявляет — const FProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
3900     Записывает в bIsSupported значение UnderlyingProperty && !UnderlyingProperty->IsA<FByteProperty>()
3905 Возвращает bIsSupported
```

<a id="sym-1080163"></a>

## GetIntegerValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3909 · function

```
ValueType GetIntegerValue(void * PropValue,FPropertyValueImpl & Implementation)
```

AST · строки 3909–3938

```
3911 Если (Implementation.IsPropertyTypeOf(PropertyClass::StaticClass()))
3913   Возвращает Implementation.GetPropertyValue<PropertyClass>(PropValue)
3916 Объявляет — const FNumericProperty* NumericProperty = nullptr;
3917 Если (Implementation.IsPropertyTypeOf(FEnumProperty::StaticClass()))
3919   Объявляет — const FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(Implementation.GetPropertyNode()->GetProperty());
3920   Записывает в NumericProperty значение EnumProperty->GetUnderlyingProperty()
3922 Иначе
3922   Если (Implementation.IsPropertyTypeOf(FNumericProperty::StaticClass()))
3924     Записывает в NumericProperty значение CastFieldChecked<const FNumericProperty>(Implementation.GetPropertyNode()->GetProperty())
3927 Если (NumericProperty)
3929   Объявляет — const bool bIsSignedInteger = NumericProperty->CanHoldValue(-1);
3930   Если (bIsSignedInteger)
3932     Возвращает static_cast<ValueType>(NumericProperty->GetSignedIntPropertyValue(PropValue))
3934   Возвращает static_cast<ValueType>(NumericProperty->GetUnsignedIntPropertyValue(PropValue))
3937 Возвращает 0
```

<a id="sym-1080164"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3940 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int8 & OutValue) const
```

AST · строки 3940–3951

```
3942 Объявляет — void* PropValue = nullptr;
3943 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
3945 Если (Res == FPropertyAccess::Success)
3947   Записывает в OutValue значение GetIntegerValue<FInt8Property, int8>(PropValue, *Implementation)
3950 Возвращает Res
```

<a id="sym-1080165"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3953 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int16 & OutValue) const
```

AST · строки 3953–3964

```
3955 Объявляет — void* PropValue = nullptr;
3956 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
3958 Если (Res == FPropertyAccess::Success)
3960   Записывает в OutValue значение GetIntegerValue<FInt16Property, int16>(PropValue, *Implementation)
3963 Возвращает Res
```

<a id="sym-1080166"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3966 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int32 & OutValue) const
```

AST · строки 3966–3977

```
3968 Объявляет — void* PropValue = nullptr;
3969 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
3971 Если (Res == FPropertyAccess::Success)
3973   Записывает в OutValue значение GetIntegerValue<FIntProperty, int32>(PropValue, *Implementation)
3976 Возвращает Res
```

<a id="sym-1080167"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3978 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int64 & OutValue) const
```

AST · строки 3978–3989

```
3980 Объявляет — void* PropValue = nullptr;
3981 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
3983 Если ( Res == FPropertyAccess::Success )
3985   Записывает в OutValue значение GetIntegerValue<FInt64Property,int64>(PropValue, *Implementation)
3988 Возвращает Res
```

<a id="sym-1080168"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 3991 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint8 & OutValue) const
```

AST · строки 3991–4002

```
3993 Объявляет — void* PropValue = nullptr;
3994 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
3996 Если (Res == FPropertyAccess::Success)
3998   Записывает в OutValue значение GetIntegerValue<FByteProperty, uint8>(PropValue, *Implementation)
4001 Возвращает Res
```

<a id="sym-1080169"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4004 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint16 & OutValue) const
```

AST · строки 4004–4015

```
4006 Объявляет — void* PropValue = nullptr;
4007 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
4009 Если (Res == FPropertyAccess::Success)
4011   Записывает в OutValue значение GetIntegerValue<FUInt16Property, uint16>(PropValue, *Implementation)
4014 Возвращает Res
```

<a id="sym-1080170"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4017 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint32 & OutValue) const
```

AST · строки 4017–4028

```
4019 Объявляет — void* PropValue = nullptr;
4020 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
4022 Если (Res == FPropertyAccess::Success)
4024   Записывает в OutValue значение GetIntegerValue<FUInt32Property, uint32>(PropValue, *Implementation)
4027 Возвращает Res
```

<a id="sym-1080171"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4030 · function

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint64 & OutValue) const
```

AST · строки 4030–4041

```
4032 Объявляет — void* PropValue = nullptr;
4033 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
4035 Если (Res == FPropertyAccess::Success)
4037   Записывает в OutValue значение GetIntegerValue<FUInt64Property, uint64>(PropValue, *Implementation)
4040 Возвращает Res
```

<a id="sym-1080172"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4043 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int8 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4043–4061

```
4045 Объявляет — FPropertyAccess::Result Res;
4047 Объявляет — int8 FinalValue = ClampIntegerValueFromMetaData<int8>( NewValue, *this, *Implementation->GetPropertyNode());
4049 Объявляет — FString ValueStr;
4050 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(GetProperty()))
4052   Записывает в ValueStr значение EnumProp->GetEnum()->GetNameStringByValue(FinalValue)
4054 Иначе
4056   Записывает в ValueStr значение LexToString(FinalValue)
4058 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4060 Возвращает Res
```

<a id="sym-1080173"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4064 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int16 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4064–4082

```
4066 Объявляет — FPropertyAccess::Result Res;
4068 Объявляет — int16 FinalValue = ClampIntegerValueFromMetaData<int16>(NewValue, *this, *Implementation->GetPropertyNode());
4070 Объявляет — FString ValueStr;
4071 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(GetProperty()))
4073   Записывает в ValueStr значение EnumProperty->GetEnum()->GetNameStringByValue(FinalValue)
4075 Иначе
4077   Записывает в ValueStr значение LexToString(FinalValue)
4079 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4081 Возвращает Res
```

<a id="sym-1080174"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4085 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int32 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4085–4103

```
4087 Объявляет — FPropertyAccess::Result Res;
4089 Объявляет — int32 FinalValue = ClampIntegerValueFromMetaData<int32>( NewValue, *this, *Implementation->GetPropertyNode());
4091 Объявляет — FString ValueStr;
4092 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(GetProperty()))
4094   Записывает в ValueStr значение EnumProperty->GetEnum()->GetNameStringByValue(FinalValue)
4096 Иначе
4098   Записывает в ValueStr значение LexToString(FinalValue)
4100 Записывает в Res значение Implementation->ImportText( ValueStr, Flags )
4102 Возвращает Res
```

<a id="sym-1080175"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4105 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int64 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4105–4123

```
4107 Объявляет — FPropertyAccess::Result Res;
4110 Объявляет — int64 FinalValue = ClampIntegerValueFromMetaData<int64>(NewValue, *this, *Implementation->GetPropertyNode());
4112 Объявляет — FString ValueStr;
4113 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(GetProperty()))
4115   Записывает в ValueStr значение EnumProperty->GetEnum()->GetNameStringByValue(FinalValue)
4117 Иначе
4119   Записывает в ValueStr значение LexToString(FinalValue)
4121 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4122 Возвращает Res
```

<a id="sym-1080176"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4125 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint8 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4125–4143

```
4127 Объявляет — FPropertyAccess::Result Res;
4129 Объявляет — uint8 FinalValue = ClampIntegerValueFromMetaData<uint8>(NewValue, *this, *Implementation->GetPropertyNode());
4131 Объявляет — FString ValueStr;
4132 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(GetProperty()))
4134   Записывает в ValueStr значение EnumProperty->GetEnum()->GetNameStringByValue(FinalValue)
4136 Иначе
4138   Записывает в ValueStr значение LexToString(FinalValue)
4140 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4142 Возвращает Res
```

<a id="sym-1080177"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4145 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint16 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4145–4163

```
4147 Объявляет — FPropertyAccess::Result Res;
4149 Объявляет — uint16 FinalValue = ClampIntegerValueFromMetaData<uint16>(NewValue, *this, *Implementation->GetPropertyNode());
4151 Объявляет — FString ValueStr;
4152 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(GetProperty()))
4154   Записывает в ValueStr значение EnumProperty->GetEnum()->GetNameStringByValue(FinalValue)
4156 Иначе
4158   Записывает в ValueStr значение LexToString(FinalValue)
4160 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4162 Возвращает Res
```

<a id="sym-1080178"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4166 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint32 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4166–4184

```
4168 Объявляет — FPropertyAccess::Result Res;
4170 Объявляет — uint32 FinalValue = ClampIntegerValueFromMetaData<uint32>(NewValue, *this, *Implementation->GetPropertyNode());
4172 Объявляет — FString ValueStr;
4173 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(GetProperty()))
4175   Записывает в ValueStr значение EnumProp->GetEnum()->GetNameStringByValue(FinalValue)
4177 Иначе
4179   Записывает в ValueStr значение LexToString(FinalValue)
4181 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4183 Возвращает Res
```

<a id="sym-1080179"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4186 · function

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint64 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4186–4203

```
4188 Объявляет — FPropertyAccess::Result Res;
4190 Объявляет — uint64 FinalValue = ClampIntegerValueFromMetaData<uint64>(NewValue, *this, *Implementation->GetPropertyNode());
4192 Объявляет — FString ValueStr;
4193 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(GetProperty()))
4195   Записывает в ValueStr значение EnumProperty->GetEnum()->GetNameStringByValue(FinalValue)
4197 Иначе
4199   Записывает в ValueStr значение LexToString(FinalValue)
4201 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
4202 Возвращает Res
```

<a id="sym-1080180"></a>

## FPropertyHandleFloat::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4206 · function

```
bool FPropertyHandleFloat::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4206–4216

```
4208 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4210 Если ( Property == nullptr )
4212   Возвращает false
4215 Возвращает Property->IsA(FFloatProperty::StaticClass())
```

<a id="sym-1080181"></a>

## FPropertyHandleFloat::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4218 · function

```
FPropertyAccess::Result FPropertyHandleFloat::GetValue(float & OutValue) const
```

AST · строки 4218–4229

```
4220 Объявляет — void* PropValue = nullptr;
4221 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
4223 Если ( Res == FPropertyAccess::Success )
4225   Записывает в OutValue значение Implementation->GetPropertyValue<FFloatProperty>(PropValue)
4228 Возвращает Res
```

<a id="sym-1080182"></a>

## FPropertyHandleFloat::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4231 · function

```
FPropertyAccess::Result FPropertyHandleFloat::SetValue(const float & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4231–4241

```
4233 Объявляет — FPropertyAccess::Result Res;
4235 Объявляет — float FinalValue = ClampValueFromMetaData<float>( NewValue, *this);
4237 Объявляет — const FString ValueStr = FString::Printf( TEXT("%f"), FinalValue );
4238 Записывает в Res значение Implementation->ImportText( ValueStr, Flags )
4240 Возвращает Res
```

<a id="sym-1080183"></a>

## FPropertyHandleDouble::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4244 · function

```
bool FPropertyHandleDouble::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4244–4254

```
4246 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4248 Если (Property == nullptr)
4250   Возвращает false
4253 Возвращает Property->IsA(FDoubleProperty::StaticClass())
```

<a id="sym-1080184"></a>

## FPropertyHandleDouble::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4256 · function

```
FPropertyAccess::Result FPropertyHandleDouble::GetValue(double & OutValue) const
```

AST · строки 4256–4267

```
4258 Объявляет — void* PropValue = nullptr;
4259 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
4261 Если (Res == FPropertyAccess::Success)
4263   Записывает в OutValue значение Implementation->GetPropertyValue<FDoubleProperty>(PropValue)
4266 Возвращает Res
```

<a id="sym-1080185"></a>

## FPropertyHandleDouble::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4269 · function

```
FPropertyAccess::Result FPropertyHandleDouble::SetValue(const double & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4269–4281

```
4271 Объявляет — FPropertyAccess::Result Res;
4273 Объявляет — double FinalValue = ClampValueFromMetaData<double>( NewValue, *this);
4275 Объявляет — FDoubleProperty* NumericProperty = CastFieldChecked<FDoubleProperty>(Implementation->GetPropertyNode()->GetProperty());
4276 Объявляет — const FString ValueStr = NumericProperty->GetNumericPropertyValueToString(&FinalValue);
4278 Записывает в Res значение Implementation->ImportText( ValueStr, Flags )
4280 Возвращает Res
```

<a id="sym-1080186"></a>

## FPropertyHandleBool::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4284 · function

```
bool FPropertyHandleBool::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4284–4294

```
4286 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4288 Если ( Property == nullptr )
4290   Возвращает false
4293 Возвращает Property->IsA(FBoolProperty::StaticClass())
```

<a id="sym-1080187"></a>

## FPropertyHandleBool::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4296 · function

```
FPropertyAccess::Result FPropertyHandleBool::GetValue(bool & OutValue) const
```

AST · строки 4296–4307

```
4298 Объявляет — void* PropValue = nullptr;
4299 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
4301 Если ( Res == FPropertyAccess::Success )
4303   Записывает в OutValue значение Implementation->GetPropertyValue<FBoolProperty>(PropValue)
4306 Возвращает Res
```

<a id="sym-1080188"></a>

## FPropertyHandleBool::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4309 · function

```
FPropertyAccess::Result FPropertyHandleBool::SetValue(const bool & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4309–4327

```
4311 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Fail;
4314 Объявляет — FString ValueStr;
4315 Если ( NewValue == false )
4317   Записывает в ValueStr значение TEXT("False")
4319 Иначе
4321   Записывает в ValueStr значение TEXT("True")
4324 Записывает в Res значение Implementation->ImportText( ValueStr, Flags )
4326 Возвращает Res
```

<a id="sym-1080189"></a>

## FPropertyHandleByte::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4329 · function

```
bool FPropertyHandleByte::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4329–4339

```
4331 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4333 Если ( Property == nullptr )
4335   Возвращает false
4338 Возвращает Property->IsA<FByteProperty>() || Property->IsA<FEnumProperty>()
```

<a id="sym-1080190"></a>

## FPropertyHandleByte::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4341 · function

```
FPropertyAccess::Result FPropertyHandleByte::GetValue(uint8 & OutValue) const
```

AST · строки 4341–4363

```
4343 Объявляет — void* PropValue = nullptr;
4344 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
4346 Если ( Res == FPropertyAccess::Success )
4348   Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = Implementation->GetPropertyNode();
4350   Объявляет — FProperty* Property = PropertyNodePin->GetProperty();
4351   Если ( Property->IsA<FByteProperty>() )
4353     Записывает в OutValue значение Implementation->GetPropertyValue<FByteProperty>(PropValue)
4355   Иначе
4357     Вызывает check(PropertyNodePin.IsValid())
4358     Записывает в OutValue значение static_cast<uint8>(CastFieldChecked<FEnumProperty>(Property)->GetUnderlyingProperty()->GetUnsignedIntPropertyValue(PropValue))
4362 Возвращает Res
```

<a id="sym-1080191"></a>

## FPropertyHandleByte::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4365 · function

```
FPropertyAccess::Result FPropertyHandleByte::SetValue(const uint8 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4365–4395

```
4367 Объявляет — FPropertyAccess::Result Res;
4368 Объявляет — FString ValueStr;
4370 Объявляет — FProperty* Property = GetProperty();
4372 Объявляет — UEnum* Enum = nullptr;
4373 Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
4375   Записывает в Enum значение ByteProperty->Enum
4377 Иначе
4377   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
4379     Записывает в Enum значение EnumProperty->GetEnum()
4382 Если (Enum)
4385   Записывает в ValueStr значение Enum->GetNameStringByValue(NewValue)
4387 Иначе
4390   Записывает в ValueStr значение FString::Printf( TEXT("%i"), NewValue )
4392 Записывает в Res значение Implementation->ImportText( ValueStr, Flags )
4394 Возвращает Res
```

<a id="sym-1080192"></a>

## FPropertyHandleString::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4399 · function

```
bool FPropertyHandleString::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4399–4413

```
4401 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4403 Если ( Property == nullptr )
4405   Возвращает false
4409 Возвращает ( Property->IsA(FNameProperty::StaticClass()) && Property->GetFName() != NAME_InitialState ) || Property->IsA( FStrProperty::StaticClass() ) || ( Property->IsA( FObjectPropertyBase::StaticClass() ) && !Property->HasAnyPropertyFlags(CPF_InstancedReference) ) || Property->IsA(FInterfaceProperty::StaticClass())
```

<a id="sym-1080193"></a>

## FPropertyHandleString::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4415 · function

```
FPropertyAccess::Result FPropertyHandleString::GetValue(FString & OutValue) const
```

Возвращает результат Implementation->GetValueAsString с аргументами  OutValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4415–4418

```
4417 Возвращает Implementation->GetValueAsString( OutValue )
```

<a id="sym-1080194"></a>

## FPropertyHandleString::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4420 · function

```
FPropertyAccess::Result FPropertyHandleString::SetValue(const FString & NewValue,EPropertyValueSetFlags::Type Flags)
```

Возвращает результат Implementation->SetValueAsString с аргументами  NewValue, Flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4420–4423

```
4422 Возвращает Implementation->SetValueAsString( NewValue, Flags )
```

<a id="sym-1080195"></a>

## FPropertyHandleString::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4425 · function

```
FPropertyAccess::Result FPropertyHandleString::SetValue(const TCHAR * NewValue,EPropertyValueSetFlags::Type Flags)
```

Возвращает результат Implementation->SetValueAsString с аргументами  NewValue, Flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4425–4428

```
4427 Возвращает Implementation->SetValueAsString( NewValue, Flags )
```

<a id="sym-1080196"></a>

## FPropertyHandleString::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4430 · function

```
FPropertyAccess::Result FPropertyHandleString::GetValue(FName & OutValue) const
```

AST · строки 4430–4441

```
4432 Объявляет — void* PropValue = nullptr;
4433 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
4435 Если ( Res == FPropertyAccess::Success )
4437   Записывает в OutValue значение Implementation->GetPropertyValue<FNameProperty>(PropValue)
4440 Возвращает Res
```

<a id="sym-1080197"></a>

## FPropertyHandleString::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4443 · function

```
FPropertyAccess::Result FPropertyHandleString::SetValue(const FName & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4443–4446

```
4445 Возвращает Implementation->SetValueAsString( NewValue.ToString(), Flags )
```

<a id="sym-1080198"></a>

## FPropertyHandleObject::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4450 · function

```
bool FPropertyHandleObject::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4450–4461

```
4452 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4454 Если ( Property == nullptr )
4456   Возвращает false
4459 Возвращает Property->IsA(FObjectPropertyBase::StaticClass()) || Property->IsA(FInterfaceProperty::StaticClass()) || PropertyEditorHelpers::IsSoftClassPath(Property) || PropertyEditorHelpers::IsSoftObjectPath(Property)
```

<a id="sym-1080199"></a>

## FPropertyHandleObject::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4463 · function

```
FPropertyAccess::Result FPropertyHandleObject::GetValue(UObject * & OutValue) const
```

AST · строки 4463–4466

```
4465 Возвращает FPropertyHandleObject::GetValue((const UObject*&)OutValue)
```

<a id="sym-1080200"></a>

## FPropertyHandleObject::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4468 · function

```
FPropertyAccess::Result FPropertyHandleObject::GetValue(const UObject * & OutValue) const
```

AST · строки 4468–4498

```
4470 Объявляет — void* PropValue = nullptr;
4471 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData( PropValue );
4473 Если ( Res == FPropertyAccess::Success )
4475   Объявляет — FProperty* Property = GetProperty();
4477   Если (Property->IsA(FObjectPropertyBase::StaticClass()))
4479     Записывает в OutValue значение Implementation->GetObjectPropertyValue(PropValue)
4481   Иначе
4481     Если (Property->IsA(FInterfaceProperty::StaticClass()))
4483       Объявляет — FInterfaceProperty* InterfaceProp = CastField<FInterfaceProperty>(Property);
4484       Объявляет — const FScriptInterface& ScriptInterface = InterfaceProp->GetPropertyValue(PropValue);
4485       Записывает в OutValue значение ScriptInterface.GetObject()
4487     Иначе
4490       Объявляет — FString ObjectPathString;
4491       Записывает в Res значение Implementation->GetValueAsString(ObjectPathString)
4492       Объявляет — FSoftObjectPath ObjectPath(ObjectPathString);
4493       Записывает в OutValue значение ObjectPath.ResolveObject()
4497 Возвращает Res
```

<a id="sym-1080201"></a>

## FPropertyHandleObject::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4500 · function

```
FPropertyAccess::Result FPropertyHandleObject::SetValue(UObject * const & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4500–4503

```
4502 Возвращает FPropertyHandleObject::SetValue((const UObject*)NewValue)
```

<a id="sym-1080202"></a>

## FPropertyHandleObject::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4505 · function

```
FPropertyAccess::Result FPropertyHandleObject::SetValue(const UObject * const & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4505–4516

```
4507 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNode = Implementation->GetPropertyNode();
4509 Если (!PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew))
4511   Объявляет — FString ObjectPathName = NewValue ? NewValue->GetPathName() : TEXT("None");
4512   Возвращает SetValueFromFormattedString(ObjectPathName, Flags)
4515 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080203"></a>

## FPropertyHandleObject::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4518 · function

```
FPropertyAccess::Result FPropertyHandleObject::GetValue(FAssetData & OutValue) const
```

AST · строки 4518–4529

```
4520 Объявляет — UObject* ObjectValue = nullptr;
4521 Объявляет — FPropertyAccess::Result Result = GetValue(ObjectValue);
4523 Если ( Result == FPropertyAccess::Success )
4525   Записывает в OutValue значение FAssetData(ObjectValue)
4528 Возвращает Result
```

<a id="sym-1080204"></a>

## FPropertyHandleObject::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4531 · function

```
FPropertyAccess::Result FPropertyHandleObject::SetValue(const FAssetData & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4531–4549

```
4533 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNode = Implementation->GetPropertyNode();
4535 Если (!PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew))
4537   Объявляет — const bool bSkipResolve = PropertyNode->GetProperty()->IsA(FSoftObjectProperty::StaticClass());
4538   Если (!bSkipResolve)
4541     Вызывает NewValue.GetAsset()
4544   Объявляет — FString ObjectPathName = NewValue.IsValid() ? FString::Printf(TEXT("%s'%s'"), *NewValue.AssetClassPath.ToString(), *NewValue.GetObjectPathString()) : TEXT("None");
4545   Возвращает SetValueFromFormattedString(ObjectPathName, Flags, bSkipResolve)
4548 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080205"></a>

## FPropertyHandleObject::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4551 · function

```
FPropertyAccess::Result FPropertyHandleObject::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 4551–4555

```
4553 Объявляет — const bool bSkipResolve = false;
4554 Возвращает SetValueFromFormattedString(InValue, Flags, bSkipResolve)
```

<a id="sym-1080206"></a>

## FPropertyHandleObject::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4557 · function

```
FPropertyAccess::Result FPropertyHandleObject::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags,bool bSkipResolve)
```

AST · строки 4557–4837

```
4560 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = Implementation->GetPropertyNode();
4561 Объявляет — FProperty* NodeProperty = PropertyNodePin.IsValid() ? PropertyNodePin->GetProperty() : nullptr;
4562 Объявляет — const TCHAR* ObjectBuffer = *InValue;
4563 Объявляет — TObjectPtr<UObject> QualifiedObject = nullptr;
4566 Объявляет — const bool bAllowAnyPackage = !InValue.Contains(TEXT("/"));
4568 Если (!NodeProperty)
4570   Возвращает FPropertyAccess::Fail
4572 Иначе
4572   Если (bSkipResolve)
4574     Возвращает FPropertyHandleBase::SetValueFromFormattedString(InValue, Flags)
4576   Иначе
4576     Если (FObjectPropertyBase::ParseObjectPropertyValue(NodeProperty, nullptr, UObject::StaticClass(), 0, ObjectBuffer, QualifiedObject, nullptr, bAllowAnyPackage))
4578       Если (QualifiedObject)
4580         Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(NodeProperty);
4581         Объявляет — FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(NodeProperty);
4582         Объявляет — FClassProperty* ClassProperty = CastField<FClassProperty>(NodeProperty);
4583         Объявляет — FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(NodeProperty);
4586         Объявляет — UClass* InterfaceThatMustBeImplemented = nullptr;
4587         Объявляет — UClass* RequiredClass = nullptr;
4588         Если (ClassProperty)
4590           Записывает в RequiredClass значение ClassProperty->MetaClass
4592         Иначе
4592           Если (SoftClassProperty)
4594             Записывает в RequiredClass значение SoftClassProperty->MetaClass
4596           Иначе
4596             Если (ObjectProperty)
4598               Записывает в RequiredClass значение ObjectProperty->PropertyClass
4599               Записывает в InterfaceThatMustBeImplemented значение ObjectProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement"))
4601             Иначе
4601               Если (InterfaceProperty)
4603                 Записывает в InterfaceThatMustBeImplemented значение InterfaceProperty->InterfaceClass
4605               Иначе
4605                 Если (PropertyEditorHelpers::IsSoftClassPath(NodeProperty))
4607                   Записывает в RequiredClass значение NodeProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MetaClass"))
4608                   Записывает в InterfaceThatMustBeImplemented значение NodeProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement"))
4610                 Иначе
4610                   Если (PropertyEditorHelpers::IsSoftObjectPath(NodeProperty))
4614                   Иначе
4616                     Возвращает FPropertyAccess::Fail
4620         Объявляет — UClass* QualifiedClass = Cast<UClass>(QualifiedObject);
4621         Если (!QualifiedClass)
4623           Записывает в QualifiedClass значение QualifiedObject->GetClass()
4627         Если ((Flags & EPropertyValueSetFlags::InstanceObjects) != 0 && !NodeProperty->HasAnyPropertyFlags(CPF_InstancedReference) && !PropertyNodePin->HasNodeFlags(EPropertyNodeFlags::EditInlineNew))
4631           Обновляет Flags операцией &= с ~EPropertyValueSetFlags::InstanceObjects
4634         Объявляет — const FString& AllowedClassesString = NodeProperty->GetMetaData("AllowedClasses");
4635         Объявляет — TArray<FString> AllowedClassNames;
4636         Вызывает AllowedClassesString.ParseIntoArrayWS(AllowedClassNames, TEXT(","), true)
4637         Объявляет — bool bSupportedObject = false;
4640         Если (AllowedClassNames.Num() > 0)
4642           Перебор — for (const FString& ClassName : AllowedClassNames)
4644             Объявляет — const UClass* AllowedClass = nullptr;
4645             Если (!FPackageName::IsShortPackageName(ClassName))
4647               Записывает в AllowedClass значение FindObject<UClass>(nullptr, *ClassName)
4649             Иначе
4651               Записывает в AllowedClass значение FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("FPropertyHandleObject::SetValueFromFormattedString"))
4654             Объявляет — const bool bIsInterface = AllowedClass && AllowedClass->HasAnyClassFlags(CLASS_Interface);
4657             Если ((AllowedClass && QualifiedClass->IsChildOf(AllowedClass)) || (bIsInterface && QualifiedObject->GetClass()->ImplementsInterface(AllowedClass)))
4659               Записывает в bSupportedObject значение true
4660               Выходит из ближайшего цикла или switch — break;
4664         Иначе
4666           Записывает в bSupportedObject значение true
4669         Если (bSupportedObject)
4671           Объявляет — const FString& GetAllowedClassesFunctionName = NodeProperty->GetMetaData("GetAllowedClasses");
4672           Если (!GetAllowedClassesFunctionName.IsEmpty() && NodeProperty->GetOwnerUObject())
4674             Объявляет — auto GetAllowedClasses = [&QualifiedObject, &QualifiedClass, &bSupportedObject](UObject* InObject, const UFunction* InGetAllowedClassesFunction) -> bool { DECLARE_DELEGATE_RetVal(TArray<UClass*>, FGetAllowedClasses); TArray<UClass*> AllowedClasses = FGetAllowedClasses::CreateUFunction(InObject, InGetAllowedClassesFunction->GetFName()).Execute(); if (AllowedClasses.Num() > 0) { bSupportedObject = false; for (const UClass* AllowedClass : AllowedClasses) { const bool bIsInterface = AllowedClass && AllowedClass->HasAnyClassFlags(CLASS_Interface); // Check if the object is an allowed class type this property supports if ((AllowedClass && QualifiedClass->IsChildOf(AllowedClass)) || (bIsInterface && QualifiedObject->GetClass()->ImplementsInterface(AllowedClass))) { bSupportedObject = true; break; } } if (!bSupportedObject) { return false; } } return true; };
4702             Объявляет — const UFunction* LibraryFunction = FindObject<UFunction>(nullptr, *GetAllowedClassesFunctionName);
4703             Если (LibraryFunction)
4705               Если (UObject* CDO = LibraryFunction->GetOwnerClass()->GetDefaultObject())
4707                 Вызывает GetAllowedClasses(CDO, LibraryFunction)
4710             Иначе
4713               Объявляет — TArray<UObject*> OuterObjects;
4714               Вызывает GetOuterObjects(OuterObjects)
4715               Перебор — for (UObject* Object : OuterObjects)
4717                 Объявляет — const UFunction* GetAllowedClassesFunction = Object->FindFunction(*GetAllowedClassesFunctionName);
4718                 Если (GetAllowedClassesFunction)
4720                   Если (!GetAllowedClasses(Object, GetAllowedClassesFunction))
4722                     Выходит из ближайшего цикла или switch — break;
4730         Если (bSupportedObject)
4732           Объявляет — const FString& DisallowedClassesString = NodeProperty->GetMetaData("DisallowedClasses");
4733           Объявляет — TArray<FString> DisallowedClassNames;
4734           Вызывает DisallowedClassesString.ParseIntoArrayWS(DisallowedClassNames, TEXT(","), true)
4736           Перебор — for (const FString& DisallowedClassName : DisallowedClassNames)
4738             Объявляет — const UClass* DisallowedClass = UClass::TryFindTypeSlow<UClass>(DisallowedClassName);
4739             Объявляет — const bool bIsInterface = DisallowedClass && DisallowedClass->HasAnyClassFlags(CLASS_Interface);
4741             Если ((DisallowedClass && QualifiedClass->IsChildOf(DisallowedClass)) || (bIsInterface && QualifiedObject->GetClass()->ImplementsInterface(DisallowedClass)))
4743               Записывает в bSupportedObject значение false
4744               Выходит из ближайшего цикла или switch — break;
4749         Если (bSupportedObject)
4751           Объявляет — const FString& GetDisallowedClassesFunctionName = NodeProperty->GetMetaData("GetDisallowedClasses");
4752           Если (!GetDisallowedClassesFunctionName.IsEmpty() && NodeProperty->GetOwnerUObject())
4754             Объявляет — TArray<UObject*> OuterObjects;
4755             Вызывает GetOuterObjects(OuterObjects)
4756             Перебор — for (UObject* Object : OuterObjects)
4758               Объявляет — const UFunction* GetDisallowedClassesFunction = Object->FindFunction(*GetDisallowedClassesFunctionName);
4759               Если (GetDisallowedClassesFunction)
4761                 Вызывает DECLARE_DELEGATE_RetVal(TArray<UClass*>, FGetAllowedClasses)
4762                 Объявляет — TArray<UClass*> DisallowedClasses = FGetAllowedClasses::CreateUFunction(Object, GetDisallowedClassesFunction->GetFName()).Execute();
4763                 Если (DisallowedClasses.Num() > 0)
4765                   Перебор — for (const UClass* DisallowedClass : DisallowedClasses)
4767                     Объявляет — const bool bIsInterface = DisallowedClass && DisallowedClass->HasAnyClassFlags(CLASS_Interface);
4770                     Если ((DisallowedClass && QualifiedClass->IsChildOf(DisallowedClass)) || (bIsInterface && QualifiedObject->GetClass()->ImplementsInterface(DisallowedClass)))
4772                       Записывает в bSupportedObject значение false
4773                       Выходит из ближайшего цикла или switch — break;
4776                   Если (!bSupportedObject)
4778                     Выходит из ближайшего цикла или switch — break;
4787         Если (RequiredClass && !QualifiedClass->IsChildOf(RequiredClass))
4789           Записывает в bSupportedObject значение false
4793         Если (InterfaceThatMustBeImplemented && !QualifiedClass->ImplementsInterface(InterfaceThatMustBeImplemented))
4795           Записывает в bSupportedObject значение false
4799         Объявляет — TArray<FText> RestrictReasons;
4800         Если (PropertyNodePin->IsRestricted(QualifiedObject->GetPathName(), RestrictReasons))
4802           Записывает в bSupportedObject значение false
4806         Объявляет — bool const bMustBeLevelActor = ObjectProperty ? ObjectProperty->GetOwnerProperty()->GetBoolMetaData(TEXT("MustBeLevelActor")) : false;
4807         Если (bMustBeLevelActor)
4809           Если (AActor* Actor = Cast<AActor>(QualifiedObject))
4811             Если (!Actor->GetLevel())
4814               Записывает в bSupportedObject значение false
4817           Иначе
4820             Записывает в bSupportedObject значение false
4824         Если (!bSupportedObject)
4826           Возвращает FPropertyAccess::Fail
4832       Возвращает FPropertyHandleBase::SetValueFromFormattedString(InValue, Flags)
4836 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080207"></a>

## FPropertyHandleObject::SetValueFromFormattedString::__anonfdc755b41002

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4675 · function

```
bool FPropertyHandleObject::SetValueFromFormattedString::__anonfdc755b41002(UObject* InObject, const UFunction* InGetAllowedClassesFunction)
```

Лямбда AST · строки 4675–4699

```
4674 Захват лямбды — [&QualifiedObject, &QualifiedClass, &bSupportedObject]
4676 Вызывает DECLARE_DELEGATE_RetVal(TArray<UClass*>, FGetAllowedClasses)
4677 Объявляет — TArray<UClass*> AllowedClasses = FGetAllowedClasses::CreateUFunction(InObject, InGetAllowedClassesFunction->GetFName()).Execute();
4678 Если (AllowedClasses.Num() > 0)
4680   Записывает в bSupportedObject значение false
4681   Перебор — for (const UClass* AllowedClass : AllowedClasses)
4683     Объявляет — const bool bIsInterface = AllowedClass && AllowedClass->HasAnyClassFlags(CLASS_Interface);
4686     Если ((AllowedClass && QualifiedClass->IsChildOf(AllowedClass)) || (bIsInterface && QualifiedObject->GetClass()->ImplementsInterface(AllowedClass)))
4688       Записывает в bSupportedObject значение true
4689       Выходит из ближайшего цикла или switch — break;
4692   Если (!bSupportedObject)
4694     Возвращает false
4698 Возвращает true
```

<a id="sym-1080208"></a>

## FPropertyHandleObject::SetObjectValueFromSelection

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4839 · function

```
FPropertyAccess::Result FPropertyHandleObject::SetObjectValueFromSelection()
```

AST · строки 4839–4976

```
4841 Объявляет — FPropertyAccess::Result Res = FPropertyAccess::Fail;
4842 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = Implementation->GetPropertyNode();
4843 Если (PropertyNodePin.IsValid())
4845   Объявляет — FProperty* NodeProperty = PropertyNodePin->GetProperty();
4847   Объявляет — FObjectPropertyBase* ObjProp = CastField<FObjectPropertyBase>(NodeProperty);
4848   Объявляет — FInterfaceProperty* IntProp = CastField<FInterfaceProperty>(NodeProperty);
4849   Объявляет — FClassProperty* ClassProp = CastField<FClassProperty>(NodeProperty);
4850   Объявляет — FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(NodeProperty);
4851   Объявляет — UClass* const InterfaceThatMustBeImplemented = NodeProperty ? NodeProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MustImplement")) : nullptr;
4853   Если (ClassProp || SoftClassProperty || PropertyEditorHelpers::IsSoftClassPath(NodeProperty))
4855     Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
4857     Объявляет — UClass* RequiredClass = nullptr;
4858     Если (ClassProp)
4860       Записывает в RequiredClass значение ClassProp->MetaClass
4862     Иначе
4862       Если (SoftClassProperty)
4864         Записывает в RequiredClass значение SoftClassProperty->MetaClass
4866       Иначе
4868         Записывает в RequiredClass значение NodeProperty->GetOwnerProperty()->GetClassMetaData(TEXT("MetaClass"))
4871     Объявляет — const UClass* const SelectedClass = GEditor->GetFirstSelectedClass(RequiredClass);
4872     Если (SelectedClass)
4875       Если (NodeProperty->GetOwnerProperty()->HasMetaData("GetClassFilter"))
4877         Объявляет — const FString& GetClassFilterFunctionName = NodeProperty->GetOwnerProperty()->GetMetaData("GetClassFilter");
4878         Если (!GetClassFilterFunctionName.IsEmpty())
4880           Объявляет — TArray<UObject*> ObjectList;
4881           Вызывает GetOuterObjects(ObjectList)
4882           Если (const UClass* OuterBaseClass = GetOuterBaseClass())
4884             Объявляет — UObject* OuterBaseCDO = OuterBaseClass->GetDefaultObject<UObject>();
4885             Объявляет — const UFunction* GetClassFilterFunction = OuterBaseCDO ? OuterBaseCDO->FindFunction(*GetClassFilterFunctionName) : nullptr;
4886             Если (ensure(GetClassFilterFunction && GetClassFilterFunction->HasAllFunctionFlags(FUNC_Static)))
4888               Если (FOnShouldFilterClass::CreateUFunction(OuterBaseCDO, GetClassFilterFunction->GetFName()).Execute(SelectedClass))
4891                 Возвращает FPropertyAccess::Fail
4898       Если (!InterfaceThatMustBeImplemented || SelectedClass->ImplementsInterface(InterfaceThatMustBeImplemented))
4900         Объявляет — FString const ClassPathName = SelectedClass->GetPathName();
4902         Объявляет — TArray<FText> RestrictReasons;
4903         Если (PropertyNodePin->IsRestricted(ClassPathName, RestrictReasons))
4905           Вызывает check(RestrictReasons.Num() > 0)
4906           Вызывает FMessageDialog::Open(EAppMsgType::Ok, RestrictReasons[0])
4908         Иначе
4911           Записывает в Res значение SetValueFromFormattedString(ClassPathName, EPropertyValueSetFlags::DefaultFlags)
4916   Иначе
4918     Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
4920     Объявляет — UClass* ObjPropClass = UObject::StaticClass();
4921     Если (ObjProp)
4923       Записывает в ObjPropClass значение ObjProp->PropertyClass
4925     Иначе
4925       Если (IntProp)
4927         Записывает в ObjPropClass значение IntProp->InterfaceClass
4930     Объявляет — bool const bMustBeLevelActor = ObjProp ? ObjProp->GetOwnerProperty()->GetBoolMetaData(TEXT("MustBeLevelActor")) : false;
4933     Объявляет — UObject* SelectedObject = nullptr;
4935     Если (bMustBeLevelActor)
4940       Объявляет — USelection* const SelectedSet = GEditor->GetSelectedActors();
4941       Записывает в SelectedObject значение SelectedSet->GetTop(ObjPropClass, InterfaceThatMustBeImplemented)
4943     Иначе
4946       Объявляет — USelection* const SelectedSet = GEditor->GetSelectedSet(ObjPropClass);
4947       Записывает в SelectedObject значение SelectedSet->GetTop(ObjPropClass, InterfaceThatMustBeImplemented)
4950     Если (SelectedObject)
4952       Объявляет — FString const ObjPathName = SelectedObject->GetPathName();
4954       Объявляет — TArray<FText> RestrictReasons;
4955       Если (PropertyNodePin->IsRestricted(ObjPathName, RestrictReasons))
4957         Вызывает check(RestrictReasons.Num() > 0)
4958         Вызывает FMessageDialog::Open(EAppMsgType::Ok, RestrictReasons[0])
4960       Иначе
4960         Если (SetValueFromFormattedString(SelectedObject->GetPathName(), EPropertyValueSetFlags::DefaultFlags) != FPropertyAccess::Success)
4963           Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( NSLOCTEXT("UnrealEd", "ObjectAssignmentsFailed", "Failed to assign {0} to the {1} property, see log for details."), FText::FromString(SelectedObject->GetPathName()), PropertyNodePin->GetDisplayName()))
4967         Иначе
4969           Записывает в Res значение FPropertyAccess::Success
4975 Возвращает Res
```

<a id="sym-1080209"></a>

## FPropertyHandleMixed::FPropertyHandleMixed

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4980 · function

```
FPropertyHandleMixed::FPropertyHandleMixed(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

AST · строки 4980–4981

```
4981 Инициализирует — : FPropertyHandleBase(PropertyNode, NotifyHook, PropertyUtilities)
4981 Пустое тело функции.
```

<a id="sym-1080210"></a>

## FPropertyHandleMixed::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4983 · function

```
bool FPropertyHandleMixed::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 4983–4993

```
4985 Объявляет — FProperty* Property = PropertyNode->GetProperty();
4987 Если (Property == nullptr)
4989   Возвращает false
4992 Возвращает Property->IsA(FFloatProperty::StaticClass()) || Property->IsA(FDoubleProperty::StaticClass())
```

<a id="sym-1080211"></a>

## FPropertyHandleMixed::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 4995 · function

```
FPropertyAccess::Result FPropertyHandleMixed::GetValue(double & OutValue) const
```

AST · строки 4995–5013

```
4997 Объявляет — void* PropValue = nullptr;
4998 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
5000 Если (Res == FPropertyAccess::Success)
5002   Если (Implementation->IsPropertyTypeOf(FFloatProperty::StaticClass()))
5004     Записывает в OutValue значение Implementation->GetPropertyValue<FFloatProperty>(PropValue)
5006   Иначе
5008     Записывает в OutValue значение Implementation->GetPropertyValue<FDoubleProperty>(PropValue)
5012 Возвращает Res
```

<a id="sym-1080212"></a>

## FPropertyHandleMixed::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5015 · function

```
FPropertyAccess::Result FPropertyHandleMixed::SetValue(const double & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5015–5025

```
5017 Объявляет — FPropertyAccess::Result Res;
5019 Объявляет — double FinalValue = ClampValueFromMetaData<double>(NewValue, *this);
5021 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), FinalValue);
5022 Записывает в Res значение Implementation->ImportText(ValueStr, Flags)
5024 Возвращает Res
```

<a id="sym-1080213"></a>

## FPropertyHandleMixed::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5027 · function

```
FPropertyAccess::Result FPropertyHandleMixed::GetValue(float & OutValue) const
```

AST · строки 5027–5033

```
5029 Объявляет — double AsDouble;
5030 Объявляет — FPropertyAccess::Result Res = GetValue(AsDouble);
5031 Записывает в OutValue значение static_cast<float>(AsDouble)
5032 Возвращает Res
```

<a id="sym-1080214"></a>

## FPropertyHandleMixed::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5035 · function

```
FPropertyAccess::Result FPropertyHandleMixed::SetValue(const float & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5035–5038

```
5037 Возвращает SetValue((double)NewValue)
```

<a id="sym-1080215"></a>

## FPropertyHandleStruct::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5041 · function

```
bool FPropertyHandleStruct::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 5041–5049

```
5043 Если (FComplexPropertyNode* ComplexNode = PropertyNode->AsComplexNode())
5045   Возвращает (ComplexNode->AsStructureNode() != nullptr)
5048 Возвращает false
```

<a id="sym-1080216"></a>

## FPropertyHandleStruct::AsStruct

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5051 · function

```
TSharedPtr<IPropertyHandleStruct> FPropertyHandleStruct::AsStruct()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5051–5054

```
5053 Возвращает SharedThis(this)
```

<a id="sym-1080217"></a>

## FPropertyHandleStruct::GetStructData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5056 · function

```
TSharedPtr<FStructOnScope> FPropertyHandleStruct::GetStructData() const
```

AST · строки 5056–5066

```
5058 Объявляет — TSharedPtr<FStructurePropertyNode> StructPropertyNode = StaticCastSharedPtr<FStructurePropertyNode>(Implementation->GetPropertyNode());
5060 Если (StructPropertyNode.IsValid())
5062   Возвращает StructPropertyNode->GetStructData()
5065 Возвращает nullptr
```

<a id="sym-1080218"></a>

## FPropertyHandleVector::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5069 · function

```
bool FPropertyHandleVector::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 5069–5093

```
5071 Объявляет — FProperty* Property = PropertyNode->GetProperty();
5073 Если ( Property == nullptr )
5075   Возвращает false
5078 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Property);
5080 Объявляет — bool bSupported = false;
5081 Если ( StructProp && StructProp->Struct )
5083   Объявляет — FName StructName = StructProp->Struct->GetFName();
5085   Записывает в bSupported значение StructName == NAME_Vector || StructName == NAME_Vector2D || StructName == NAME_Vector4 || StructName == NAME_Quat || StructName == FDeprecateSlateVector2D::StaticStruct()->GetFName()
5092 Возвращает bSupported
```

<a id="sym-1080219"></a>

## FPropertyHandleVector::FPropertyHandleVector

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5095 · function

```
FPropertyHandleVector::FPropertyHandleVector(TSharedRef<class FPropertyNode> PropertyNode,class FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

AST · строки 5095–5118

```
5096 Инициализирует — : FPropertyHandleStruct( PropertyNode, NotifyHook, PropertyUtilities )
5098 Объявляет — const bool bRecurse = false;
5099 Если ( TSharedPtr<FPropertyNode> XComponentPropertyNode = Implementation->GetChildNode("X", bRecurse) )
5101   Вызывает VectorComponents.Add( MakeShareable( new FPropertyHandleMixed( XComponentPropertyNode.ToSharedRef(), NotifyHook, PropertyUtilities ) ) )
5104 Если ( TSharedPtr<FPropertyNode> YComponentPropertyNode = Implementation->GetChildNode("Y", bRecurse) )
5106   Вызывает VectorComponents.Add( MakeShareable( new FPropertyHandleMixed( YComponentPropertyNode.ToSharedRef(), NotifyHook, PropertyUtilities ) ) )
5109 Если ( TSharedPtr<FPropertyNode> ZComponentPropertyNode = Implementation->GetChildNode("Z", bRecurse) )
5111   Вызывает VectorComponents.Add( MakeShareable( new FPropertyHandleMixed( ZComponentPropertyNode.ToSharedRef(), NotifyHook, PropertyUtilities ) ) )
5114 Если ( TSharedPtr<FPropertyNode> WComponentPropertyNode = Implementation->GetChildNode("W", bRecurse) )
5116   Вызывает VectorComponents.Add( MakeShareable( new FPropertyHandleMixed( WComponentPropertyNode.ToSharedRef(), NotifyHook, PropertyUtilities ) ) )
```

<a id="sym-1080220"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5120 · function

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FVector2D & OutValue) const
```

AST · строки 5120–5146

```
5122 Если ( VectorComponents.Num() == 2 )
5125   Объявляет — FPropertyAccess::Result ResX = VectorComponents[0]->GetValue( OutValue.X );
5126   Объявляет — FPropertyAccess::Result ResY = VectorComponents[1]->GetValue( OutValue.Y );
5128   Если ( ResX == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail )
5131     Возвращает FPropertyAccess::Fail
5133   Иначе
5133     Если ( ResX == FPropertyAccess::MultipleValues || ResY == FPropertyAccess::MultipleValues )
5136       Возвращает FPropertyAccess::MultipleValues
5138     Иначе
5140       Возвращает FPropertyAccess::Success
5145 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080221"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5148 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FVector2D & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5148–5162

```
5151 Объявляет — FPropertyAccess::Result ResX = VectorComponents[0]->SetValue( NewValue.X, Flags );
5152 Объявляет — FPropertyAccess::Result ResY = VectorComponents[1]->SetValue( NewValue.Y, Flags );
5154 Если ( ResX == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail )
5156   Возвращает FPropertyAccess::Fail
5158 Иначе
5160   Возвращает FPropertyAccess::Success
```

<a id="sym-1080222"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5164 · function

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FVector & OutValue) const
```

AST · строки 5164–5191

```
5166 Если ( VectorComponents.Num() == 3 )
5169   Объявляет — FPropertyAccess::Result ResX = VectorComponents[0]->GetValue( OutValue.X );
5170   Объявляет — FPropertyAccess::Result ResY = VectorComponents[1]->GetValue( OutValue.Y );
5171   Объявляет — FPropertyAccess::Result ResZ = VectorComponents[2]->GetValue( OutValue.Z );
5173   Если ( ResX == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail || ResZ == FPropertyAccess::Fail )
5176     Возвращает FPropertyAccess::Fail
5178   Иначе
5178     Если ( ResX == FPropertyAccess::MultipleValues || ResY == FPropertyAccess::MultipleValues || ResZ == FPropertyAccess::MultipleValues )
5181       Возвращает FPropertyAccess::MultipleValues
5183     Иначе
5185       Возвращает FPropertyAccess::Success
5190 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080223"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5193 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FVector & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5193–5213

```
5195 Если ( VectorComponents.Num() == 3)
5198   Объявляет — FPropertyAccess::Result ResX = VectorComponents[0]->SetValue( NewValue.X, Flags );
5199   Объявляет — FPropertyAccess::Result ResY = VectorComponents[1]->SetValue( NewValue.Y, Flags );
5200   Объявляет — FPropertyAccess::Result ResZ = VectorComponents[2]->SetValue( NewValue.Z, Flags );
5202   Если ( ResX == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail || ResZ == FPropertyAccess::Fail )
5204     Возвращает FPropertyAccess::Fail
5206   Иначе
5208     Возвращает FPropertyAccess::Success
5212 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080224"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5215 · function

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FVector4 & OutValue) const
```

AST · строки 5215–5243

```
5217 Если ( VectorComponents.Num() == 4 )
5220   Объявляет — FPropertyAccess::Result ResX = VectorComponents[0]->GetValue( OutValue.X );
5221   Объявляет — FPropertyAccess::Result ResY = VectorComponents[1]->GetValue( OutValue.Y );
5222   Объявляет — FPropertyAccess::Result ResZ = VectorComponents[2]->GetValue( OutValue.Z );
5223   Объявляет — FPropertyAccess::Result ResW = VectorComponents[3]->GetValue( OutValue.W );
5225   Если ( ResX == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail || ResZ == FPropertyAccess::Fail || ResW == FPropertyAccess::Fail )
5228     Возвращает FPropertyAccess::Fail
5230   Иначе
5230     Если ( ResX == FPropertyAccess::MultipleValues || ResY == FPropertyAccess::MultipleValues || ResZ == FPropertyAccess::MultipleValues || ResW == FPropertyAccess::MultipleValues )
5233       Возвращает FPropertyAccess::MultipleValues
5235     Иначе
5237       Возвращает FPropertyAccess::Success
5242 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080225"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5246 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FVector4 & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5246–5262

```
5249 Объявляет — FPropertyAccess::Result ResX = VectorComponents[0]->SetValue( NewValue.X, Flags );
5250 Объявляет — FPropertyAccess::Result ResY = VectorComponents[1]->SetValue( NewValue.Y, Flags );
5251 Объявляет — FPropertyAccess::Result ResZ = VectorComponents[2]->SetValue( NewValue.Z, Flags );
5252 Объявляет — FPropertyAccess::Result ResW = VectorComponents[3]->SetValue( NewValue.W, Flags );
5254 Если ( ResX == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail || ResZ == FPropertyAccess::Fail || ResW == FPropertyAccess::Fail )
5256   Возвращает FPropertyAccess::Fail
5258 Иначе
5260   Возвращает FPropertyAccess::Success
```

<a id="sym-1080226"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5264 · function

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FQuat & OutValue) const
```

AST · строки 5264–5277

```
5266 Объявляет — FVector4 VectorProxy;
5267 Объявляет — FPropertyAccess::Result Res = GetValue(VectorProxy);
5268 Если (Res == FPropertyAccess::Success)
5270   Записывает в OutValue.X значение VectorProxy.X
5271   Записывает в OutValue.Y значение VectorProxy.Y
5272   Записывает в OutValue.Z значение VectorProxy.Z
5273   Записывает в OutValue.W значение VectorProxy.W
5276 Возвращает Res
```

<a id="sym-1080227"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5279 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FQuat & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5279–5288

```
5281 Объявляет — FVector4 VectorProxy;
5282 Записывает в VectorProxy.X значение NewValue.X
5283 Записывает в VectorProxy.Y значение NewValue.Y
5284 Записывает в VectorProxy.Z значение NewValue.Z
5285 Записывает в VectorProxy.W значение NewValue.W
5287 Возвращает SetValue(VectorProxy)
```

<a id="sym-1080228"></a>

## FPropertyHandleVector::SetX

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5290 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetX(double InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5290–5295

```
5292 Объявляет — FPropertyAccess::Result Res = VectorComponents[0]->SetValue( InValue, Flags );
5294 Возвращает Res
```

<a id="sym-1080229"></a>

## FPropertyHandleVector::SetY

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5297 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetY(double InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5297–5302

```
5299 Объявляет — FPropertyAccess::Result Res = VectorComponents[1]->SetValue( InValue, Flags );
5301 Возвращает Res
```

<a id="sym-1080230"></a>

## FPropertyHandleVector::SetZ

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5304 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetZ(double InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5304–5314

```
5306 Если ( VectorComponents.Num() > 2 )
5308   Объявляет — FPropertyAccess::Result Res = VectorComponents[2]->SetValue( InValue, Flags );
5310   Возвращает Res
5313 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080231"></a>

## FPropertyHandleVector::SetW

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5316 · function

```
FPropertyAccess::Result FPropertyHandleVector::SetW(double InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5316–5326

```
5318 Если ( VectorComponents.Num() == 4 )
5320   Объявляет — FPropertyAccess::Result Res = VectorComponents[3]->SetValue( InValue, Flags );
5322   Возвращает Res
5325 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080232"></a>

## FPropertyHandleRotator::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5330 · function

```
bool FPropertyHandleRotator::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 5330–5341

```
5332 Объявляет — FProperty* Property = PropertyNode->GetProperty();
5334 Если ( Property == nullptr )
5336   Возвращает false
5339 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Property);
5340 Возвращает StructProp && StructProp->Struct->GetFName() == NAME_Rotator
```

<a id="sym-1080233"></a>

## FPropertyHandleRotator::FPropertyHandleRotator

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5343 · function

```
FPropertyHandleRotator::FPropertyHandleRotator(TSharedRef<class FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

AST · строки 5343–5366

```
5344 Инициализирует — : FPropertyHandleStruct( PropertyNode, NotifyHook, PropertyUtilities )
5346 Если (Implementation->GetNumChildren() > 0)
5348   Объявляет — const bool bRecurse = false;
5351   Если (TSharedPtr<FPropertyNode> RollNode = Implementation->GetChildNode("Roll", bRecurse))
5353     Записывает в RollValue значение MakeShareable(new FPropertyHandleMixed(RollNode.ToSharedRef(), NotifyHook, PropertyUtilities))
5356   Если (TSharedPtr<FPropertyNode> PitchNode = Implementation->GetChildNode("Pitch", bRecurse))
5358     Записывает в PitchValue значение MakeShareable(new FPropertyHandleMixed(PitchNode.ToSharedRef(), NotifyHook, PropertyUtilities))
5361   Если (TSharedPtr<FPropertyNode> YawNode = Implementation->GetChildNode("Yaw", bRecurse))
5363     Записывает в YawValue значение MakeShareable(new FPropertyHandleMixed(YawNode.ToSharedRef(), NotifyHook, PropertyUtilities))
```

<a id="sym-1080234"></a>

## FPropertyHandleRotator::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5369 · function

```
FPropertyAccess::Result FPropertyHandleRotator::GetValue(FRotator & OutValue) const
```

AST · строки 5369–5393

```
5371 Если (!RollValue || !PitchValue || !YawValue)
5373   Возвращает FPropertyAccess::Fail
5377 Объявляет — FPropertyAccess::Result ResR = RollValue->GetValue( OutValue.Roll );
5378 Объявляет — FPropertyAccess::Result ResP = PitchValue->GetValue( OutValue.Pitch );
5379 Объявляет — FPropertyAccess::Result ResY = YawValue->GetValue( OutValue.Yaw );
5381 Если ( ResR == FPropertyAccess::MultipleValues || ResP == FPropertyAccess::MultipleValues || ResY == FPropertyAccess::MultipleValues )
5383   Возвращает FPropertyAccess::MultipleValues
5385 Иначе
5385   Если ( ResR == FPropertyAccess::Fail || ResP == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail )
5387     Возвращает FPropertyAccess::Fail
5389   Иначе
5391     Возвращает FPropertyAccess::Success
```

<a id="sym-1080235"></a>

## FPropertyHandleRotator::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5395 · function

```
FPropertyAccess::Result FPropertyHandleRotator::SetValue(const FRotator & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5395–5415

```
5397 Если (!RollValue || !PitchValue || !YawValue)
5399   Возвращает FPropertyAccess::Fail
5403 Объявляет — FPropertyAccess::Result ResR = RollValue->SetValue( NewValue.Roll, Flags );
5404 Объявляет — FPropertyAccess::Result ResP = PitchValue->SetValue( NewValue.Pitch, Flags );
5405 Объявляет — FPropertyAccess::Result ResY = YawValue->SetValue( NewValue.Yaw, Flags );
5407 Если ( ResR == FPropertyAccess::Fail || ResP == FPropertyAccess::Fail || ResY == FPropertyAccess::Fail )
5409   Возвращает FPropertyAccess::Fail
5411 Иначе
5413   Возвращает FPropertyAccess::Success
```

<a id="sym-1080236"></a>

## FPropertyHandleRotator::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5417 · function

```
FPropertyAccess::Result FPropertyHandleRotator::GetValue(FQuat & OutValue) const
```

AST · строки 5417–5432

```
5419 Если (!RollValue || !PitchValue || !YawValue)
5421   Возвращает FPropertyAccess::Fail
5424 Объявляет — FRotator RotatorProxy;
5425 Объявляет — FPropertyAccess::Result Res = GetValue(RotatorProxy);
5426 Если (Res == FPropertyAccess::Success)
5428   Записывает в OutValue значение RotatorProxy.Quaternion()
5431 Возвращает Res
```

<a id="sym-1080237"></a>

## FPropertyHandleRotator::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5434 · function

```
FPropertyAccess::Result FPropertyHandleRotator::SetValue(const FQuat & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5434–5443

```
5436 Если (!RollValue || !PitchValue || !YawValue)
5438   Возвращает FPropertyAccess::Fail
5441 Объявляет — const FRotator RotatorProxy(InValue);
5442 Возвращает SetValue(RotatorProxy, Flags)
```

<a id="sym-1080238"></a>

## FPropertyHandleRotator::SetRoll

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5445 · function

```
FPropertyAccess::Result FPropertyHandleRotator::SetRoll(double InRoll,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5445–5454

```
5447 Если (!RollValue)
5449   Возвращает FPropertyAccess::Fail
5452 Объявляет — FPropertyAccess::Result Res = RollValue->SetValue( InRoll, Flags );
5453 Возвращает Res
```

<a id="sym-1080239"></a>

## FPropertyHandleRotator::SetPitch

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5456 · function

```
FPropertyAccess::Result FPropertyHandleRotator::SetPitch(double InPitch,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5456–5465

```
5458 Если (!PitchValue)
5460   Возвращает FPropertyAccess::Fail
5463 Объявляет — FPropertyAccess::Result Res = PitchValue->SetValue( InPitch, Flags );
5464 Возвращает Res
```

<a id="sym-1080240"></a>

## FPropertyHandleRotator::SetYaw

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5467 · function

```
FPropertyAccess::Result FPropertyHandleRotator::SetYaw(double InYaw,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5467–5476

```
5469 Если (!YawValue)
5471   Возвращает FPropertyAccess::Fail
5474 Объявляет — FPropertyAccess::Result Res = YawValue->SetValue( InYaw, Flags );
5475 Возвращает Res
```

<a id="sym-1080241"></a>

## FPropertyHandleColor::FPropertyHandleColor

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5478 · function

```
FPropertyHandleColor::FPropertyHandleColor(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

AST · строки 5478–5481

```
5479 Инициализирует — : FPropertyHandleStruct(PropertyNode, NotifyHook, PropertyUtilities)
5480 Пустое тело функции.
```

<a id="sym-1080242"></a>

## FPropertyHandleColor::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5483 · function

```
bool FPropertyHandleColor::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 5483–5494

```
5485 Объявляет — FProperty* Property = PropertyNode->GetProperty();
5487 Если ( FStructProperty* StructProperty = CastField<FStructProperty>(Property) )
5489   Возвращает StructProperty->Struct == FSlateColor::StaticStruct() || StructProperty->Struct == TBaseStructure<FLinearColor>::Get()
5493 Возвращает false
```

<a id="sym-1080243"></a>

## FPropertyHandleColor::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5496 · function

```
FPropertyAccess::Result FPropertyHandleColor::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5496–5530

```
5498 Объявляет — FProperty* Property = Implementation->GetPropertyNode()->GetProperty();
5500 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
5502   Объявляет — FString OutValue;
5503   Объявляет — FLinearColor LinearColor;
5505   Если (LinearColor.InitFromString(InValue))
5507     Если (StructProperty->Struct == FSlateColor::StaticStruct())
5509       Если (InValue.Contains("ColorUseRule"))
5511         Возвращает Implementation->SetValueAsString(InValue, Flags)
5513       Иначе
5515         Вызывает LinearColor.InitFromString(InValue)
5516         Объявляет — FSlateColor SlateColor(LinearColor);
5517         Вызывает Implementation->GetPropertyNode()->GetProperty()->ExportText_Direct(OutValue, &SlateColor, &SlateColor, nullptr, 0)
5518         Возвращает Implementation->SetValueAsString(OutValue, Flags)
5521     Иначе
5521       Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
5523         Вызывает Implementation->GetPropertyNode()->GetProperty()->ExportText_Direct(OutValue, &LinearColor, &LinearColor, nullptr, 0)
5524         Возвращает Implementation->SetValueAsString(OutValue, Flags)
5529 Возвращает FPropertyAccess::Result::Fail
```

<a id="sym-1080244"></a>

## FPropertyHandleArray::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5533 · function

```
bool FPropertyHandleArray::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 5533–5540

```
5535 Объявляет — FProperty* Property = PropertyNode->GetProperty();
5536 Объявляет — int32 ArrayIndex = PropertyNode->GetArrayIndex();
5539 Возвращает ( ( Property && Property->ArrayDim != 1 && ArrayIndex == -1 ) || CastField<const FArrayProperty>(Property) )
```

<a id="sym-1080245"></a>

## FPropertyHandleArray::AddItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5543 · function

```
FPropertyHandleItemAddResult FPropertyHandleArray::AddItem()
```

AST · строки 5543–5557

```
5545 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5546 Объявляет — int32 Index = INDEX_NONE;
5547 Если ( IsEditable() )
5549   Если (Implementation->CanItemChange(EPropertyChangeType::ArrayAdd, Index))
5551     Записывает в Index значение Implementation->AddChild()
5552     Записывает в Result значение FPropertyAccess::Success
5553     Возвращает FPropertyHandleItemAddResult(Index, Result)
5556 Возвращает FPropertyHandleItemAddResult()
```

<a id="sym-1080246"></a>

## FPropertyHandleArray::EmptyArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5559 · function

```
FPropertyAccess::Result FPropertyHandleArray::EmptyArray()
```

AST · строки 5559–5572

```
5561 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5562 Если ( IsEditable() )
5564   Если (Implementation->CanItemChange(EPropertyChangeType::ArrayClear, INDEX_NONE))
5566     Вызывает Implementation->ClearChildren()
5567     Записывает в Result значение FPropertyAccess::Success
5571 Возвращает Result
```

<a id="sym-1080247"></a>

## FPropertyHandleArray::Insert

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5574 · function

```
FPropertyAccess::Result FPropertyHandleArray::Insert(int32 Index)
```

AST · строки 5574–5587

```
5576 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5577 Если ( IsEditable() && Index < Implementation->GetNumChildren() )
5579   Если (Implementation->CanItemChange(EPropertyChangeType::ArrayAdd, Index))
5581     Вызывает Implementation->InsertChild( Index )
5582     Записывает в Result значение FPropertyAccess::Success
5586 Возвращает Result
```

<a id="sym-1080248"></a>

## FPropertyHandleArray::DuplicateItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5589 · function

```
FPropertyAccess::Result FPropertyHandleArray::DuplicateItem(int32 Index)
```

AST · строки 5589–5602

```
5591 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5592 Если ( IsEditable() && Index < Implementation->GetNumChildren() )
5594   Если (Implementation->CanItemChange(EPropertyChangeType::Duplicate, Index))
5596     Вызывает Implementation->DuplicateChild( Index )
5597     Записывает в Result значение FPropertyAccess::Success
5601 Возвращает Result
```

<a id="sym-1080249"></a>

## FPropertyHandleArray::DeleteItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5604 · function

```
FPropertyAccess::Result FPropertyHandleArray::DeleteItem(int32 Index)
```

AST · строки 5604–5617

```
5606 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5607 Если ( IsEditable() && Index < Implementation->GetNumChildren() )
5609   Если (Implementation->CanItemChange(EPropertyChangeType::ArrayRemove, Index))
5611     Вызывает Implementation->DeleteChild( Index )
5612     Записывает в Result значение FPropertyAccess::Success
5616 Возвращает Result
```

<a id="sym-1080250"></a>

## FPropertyHandleArray::SwapItems

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5619 · function

```
FPropertyAccess::Result FPropertyHandleArray::SwapItems(int32 FirstIndex,int32 SecondIndex)
```

AST · строки 5619–5633

```
5621 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5622 Если (IsEditable() && FirstIndex >= 0 && SecondIndex >= 0 && FirstIndex < Implementation->GetNumChildren() && SecondIndex < Implementation->GetNumChildren())
5624   Если (Implementation->CanItemChange(EPropertyChangeType::ArrayMove, FirstIndex) && Implementation->CanItemChange(EPropertyChangeType::ArrayMove, SecondIndex))
5627     Вызывает Implementation->SwapChildren(FirstIndex, SecondIndex)
5628     Записывает в Result значение FPropertyAccess::Success
5632 Возвращает Result
```

<a id="sym-1080251"></a>

## FPropertyHandleArray::GetNumElements

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5635 · function

```
FPropertyAccess::Result FPropertyHandleArray::GetNumElements(uint32 & OutNumItems) const
```

AST · строки 5635–5639

```
5637 Записывает в OutNumItems значение Implementation->GetNumChildren()
5638 Возвращает FPropertyAccess::Success
```

<a id="sym-1080252"></a>

## FPropertyHandleArray::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5641 · function

```
FDelegateHandle FPropertyHandleArray::SetOnNumElementsChanged(const FSimpleDelegate & OnChildrenChanged)
```

Возвращает результат Implementation->SetOnRebuildChildren с аргументами  OnChildrenChanged . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5641–5644

```
5643 Возвращает Implementation->SetOnRebuildChildren( OnChildrenChanged )
```

<a id="sym-1080253"></a>

## FPropertyHandleArray::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5646 · function

```
void FPropertyHandleArray::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

Передаёт управление Implementation->UnregisterOnRebuildChildren с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 5646–5649

```
5648 Вызывает Implementation->UnregisterOnRebuildChildren(Handle)
```

<a id="sym-1080254"></a>

## FPropertyHandleArray::SetOnCanItemChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5651 · function

```
void FPropertyHandleArray::SetOnCanItemChange(const FCanPropertyItemChange & InDelegate)
```

Передаёт управление Implementation->SetOnCanItemChange с аргументами InDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 5651–5654

```
5653 Вызывает Implementation->SetOnCanItemChange(InDelegate)
```

<a id="sym-1080255"></a>

## FPropertyHandleArray::SetOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5656 · function

```
FDelegateHandle FPropertyHandleArray::SetOnChangeBlocked(const FPropertyChangeBlocked::FDelegate & InDelegate)
```

Возвращает результат Implementation->SetOnChangeBlocked с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5656–5659

```
5658 Возвращает Implementation->SetOnChangeBlocked(InDelegate)
```

<a id="sym-1080256"></a>

## FPropertyHandleArray::UnregisterOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5661 · function

```
void FPropertyHandleArray::UnregisterOnChangeBlocked(FDelegateHandle Handle)
```

Возвращает результат Implementation->UnregisterOnChangeBlocked с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5661–5664

```
5663 Возвращает Implementation->UnregisterOnChangeBlocked(Handle)
```

<a id="sym-1080257"></a>

## FPropertyHandleArray::AsArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5666 · function

```
TSharedPtr<IPropertyHandleArray> FPropertyHandleArray::AsArray()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5666–5669

```
5668 Возвращает SharedThis(this)
```

<a id="sym-1080258"></a>

## FPropertyHandleArray::GetElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5671 · function

```
TSharedRef<IPropertyHandle> FPropertyHandleArray::GetElement(int32 Index) const
```

AST · строки 5671–5675

```
5673 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetChildNode( Index );
5674 Возвращает PropertyEditorHelpers::GetPropertyHandle( PropertyNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities() ).ToSharedRef()
```

<a id="sym-1080259"></a>

## FPropertyHandleArray::MoveElementTo

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5677 · function

```
FPropertyAccess::Result FPropertyHandleArray::MoveElementTo(int32 OriginalIndex,int32 NewIndex)
```

AST · строки 5677–5687

```
5679 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
5680 Если (IsEditable() && OriginalIndex >= 0 && NewIndex >= 0)
5682   Вызывает Implementation->MoveElementTo(OriginalIndex, NewIndex)
5683   Записывает в Result значение FPropertyAccess::Success
5686 Возвращает Result
```

<a id="sym-1080260"></a>

## FPropertyHandleArray::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5689 · function

```
FPropertyAccess::Result FPropertyHandleArray::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 5689–5735

```
5691 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Success;
5694 Если (InValue.StartsWith("(\"") && InValue.EndsWith("\")"))
5696   Если (EmptyArray() != FPropertyAccess::Success)
5698     Возвращает FPropertyAccess::Fail
5701   Объявляет — TArray<FString> Values;
5704   Вызывает InValue.LeftChop(1).RightChop(1).ParseIntoArray(Values, TEXT(","), true)
5706   Перебор — for (const FString& Value : Values)
5708     Если (AddItem() != FPropertyAccess::Success)
5710       Возвращает FPropertyAccess::Fail
5712     Объявляет — uint32 NumElements = 0;
5713     Если (GetNumElements(NumElements) != FPropertyAccess::Success || NumElements == 0)
5715       Возвращает FPropertyAccess::Fail
5718     Объявляет — const TSharedRef<IPropertyHandle> Property = GetElement( NumElements - 1 );
5719     Вызывает ensure(!Property->AsStruct())
5722     Объявляет — FString FormattedString = Value.TrimQuotes();
5724     Если (Property->IsValidHandle() && Property->SetValueFromFormattedString(FormattedString, Flags) == FPropertyAccess::Fail)
5726       Записывает в Result значение FPropertyAccess::Fail
5730 Иначе
5732   Записывает в Result значение FPropertyHandleBase::SetValueFromFormattedString(InValue, Flags)
5734 Возвращает Result
```

<a id="sym-1080261"></a>

## FPropertyHandleArray::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5737 · function

```
bool FPropertyHandleArray::IsEditable() const
```

AST · строки 5737–5741

```
5740 Возвращает Implementation->HasValidPropertyNode() && !Implementation->IsEditConst() && Implementation->IsPropertyTypeOf(FArrayProperty::StaticClass())
```

<a id="sym-1080262"></a>

## FPropertyHandleOptional::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5743 · function

```
bool FPropertyHandleOptional::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 5743–5748

```
5745 Объявляет — FProperty* Property = PropertyNode->GetProperty();
5747 Возвращает !!CastField<FOptionalProperty>(Property)
```

<a id="sym-1080263"></a>

## FPropertyHandleOptional::GetOptionalValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5751 · function

```
FPropertyAccess::Result FPropertyHandleOptional::GetOptionalValue(FProperty * & OutValue)
```

AST · строки 5751–5770

```
5753 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNode = Implementation->GetPropertyNode();
5754 Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(PropertyNode->GetProperty());
5756 Объявляет — uint8* ValueAddress = nullptr;
5757 Объявляет — FPropertyAccess::Result Result = PropertyNode->GetSingleReadAddress(ValueAddress);
5759 Если (Result != FPropertyAccess::Success)
5761   Возвращает Result
5764 Если (OptionalProperty->IsSet(ValueAddress))
5766   Записывает в OutValue значение OptionalProperty->GetValueProperty()
5769 Возвращает Result
```

<a id="sym-1080264"></a>

## FPropertyHandleOptional::SetOptionalValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5772 · function

```
FPropertyAccess::Result FPropertyHandleOptional::SetOptionalValue(FProperty * NewProperty,const UClass * NewObjectClass)
```

AST · строки 5772–5930

```
5774 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetPropertyNode();
5775 Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(PropertyNode->GetProperty());
5777 Объявляет — FReadAddressList ReadAddresses;
5778 Если (!PropertyNode->GetReadAddress(ReadAddresses))
5780   Возвращает FPropertyAccess::Fail
5783 Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
5784 Вызывает ArrayIndicesPerObject.Reserve(ReadAddresses.Num())
5785 Объявляет — TArray<TArray<UObject*>> AffectedInstancesPerObject;
5786 Вызывает AffectedInstancesPerObject.SetNum(ReadAddresses.Num())
5789 Объявляет — TArray<const UObject*> TopLevelObjects;
5790 Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
5793 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "SetOptional", "Set Optional"));
5794 Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindObjectItemParent();
5796 Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
5798   Объявляет — void* Addr = ReadAddresses.GetAddress(i);
5799   Если ( Addr )
5801     Если (!FApp::IsGame())
5803       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
5804       Если (IsTemplate(Obj))
5806         Вызывает PropertyNode->GatherInstancesAffectedByContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Add, AffectedInstancesPerObject[i])
5809       Если (Obj)
5811         Вызывает TopLevelObjects.Add(Obj)
5817   Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
5818   Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[i], PropertyNode.Get())
5821 Объявляет — TSet< UObject* > AllAffectedInstances;
5822 Перебор — for (const TArray<UObject*>& AffectedInstances : AffectedInstancesPerObject)
5824   Вызывает AllAffectedInstances.Append(AffectedInstances)
5828 Объявляет — FNotifyHook* NotifyHook = Implementation->GetNotifyHook();
5829 Вызывает PropertyNode->NotifyPreChange(OptionalProperty, NotifyHook, AllAffectedInstances)
5831 Если (TSharedPtr<IPropertyUtilities> PropertyUtilities = Implementation->GetPropertyUtilities())
5833   Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(OptionalProperty, EPropertyChangeType::ValueSet, MakeArrayView(TopLevelObjects));
5834   Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
5835   Вызывает StartedChangingPropertiesEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
5836   Вызывает PropertyUtilities->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
5839 Цикл — for (int i = 0; i < ReadAddresses.Num(); i++)
5841   Объявляет — void* Addr = ReadAddresses.GetAddress(i);
5842   Объявляет — void* ValuePtr = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(Addr);
5844   Если (NewProperty)
5846     Вызывает OptionalProperty->SetValueProperty(NewProperty)
5850   Объявляет — FProperty* ValueProperty = OptionalProperty->GetValueProperty();
5852   Объявляет — static const FName DefaultSomeMetaDataName = "DefaultSome";
5853   Объявляет — const FString* DefaultSomeString = OptionalProperty->FindMetaData(DefaultSomeMetaDataName);
5854   Если (ValueProperty && DefaultSomeString)
5856     Вызывает ValueProperty->ImportText_Direct(**DefaultSomeString, ValuePtr, nullptr, 0)
5859   Если (ValueProperty && NewObjectClass)
5861     Если (ValueProperty->IsA(FClassProperty::StaticClass()) || ValueProperty->IsA(FSoftClassProperty::StaticClass()))
5863       Если (FObjectPropertyBase* ClassProperty = CastField<FObjectPropertyBase>(ValueProperty))
5865         Объявляет — void* ClassPropertyValuePtr = ClassProperty->ContainerPtrToValuePtr<void>(ValuePtr);
5866         Вызывает ClassProperty->SetObjectPropertyValue(ClassPropertyValuePtr, const_cast<UClass*>(NewObjectClass))
5869     Иначе
5869       Если (NewObjectClass->HasAnyClassFlags(EClassFlags::CLASS_Abstract))
5871         Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("SetOptionalAbstractError", "Error: Cannot construct an object from an 'abstract' class."))
5873       Иначе
5873         Если (NewObjectClass->HasAnyClassFlags(EClassFlags::CLASS_Interface))
5875           Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("SetOptionalInterfaceError", "Error: Cannot construct an object from an 'interface' class."))
5877         Иначе
5879           Объявляет — UObject* Outer = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
5880           Если (!Outer)
5882             Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("SetOptionalOuterError", "Could not create value for optional object as could not determine outer object."))
5884           Вызывает TopLevelObjects.Add(Outer)
5886           Объявляет — UObject* UseOuter = (NewObjectClass->IsChildOf(UClass::StaticClass()) ? Cast<UClass>(Outer)->GetDefaultObject() : Outer);
5887           Объявляет — EObjectFlags MaskedOuterFlags = UseOuter ? UseOuter->GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
5888           Если (UseOuter && UseOuter->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
5890             Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
5896           Объявляет — UObject* Obj = NewObject<UObject>(UseOuter, NewObjectClass, NAME_None, MaskedOuterFlags);
5897           Если (Obj)
5899             Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(ValueProperty))
5901               Объявляет — void* ObjectPropertyValuePtr = ObjectProperty->ContainerPtrToValuePtr<void>(Addr);
5902               Вызывает ObjectProperty->SetObjectPropertyValue(ObjectPropertyValuePtr, Obj)
5905           Иначе
5907             Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("SetOptionalUnknownType", "Could not create value for optional object (support for this type may not yet be implemented)"))
5913 Объявляет — FPropertyChangedEvent ChangeEvent(OptionalProperty, EPropertyChangeType::ValueSet, MakeArrayView(TopLevelObjects));
5914 Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
5915 Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
5918 Вызывает PropertyNode->NotifyPostChange(ChangeEvent, NotifyHook)
5920 Если (TSharedPtr<IPropertyUtilities> PropertyUtilities = Implementation->GetPropertyUtilities())
5922   Вызывает PropertyNode->FixPropertiesInEvent(ChangeEvent)
5923   Вызывает PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
5927 Вызывает PropertyNode->RequestRebuildChildren()
5929 Возвращает FPropertyAccess::Success
```

<a id="sym-1080265"></a>

## FPropertyHandleOptional::ClearOptionalValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 5932 · function

```
FPropertyAccess::Result FPropertyHandleOptional::ClearOptionalValue()
```

AST · строки 5932–6028

```
5934 Если (!IsEditable())
5936   Возвращает FPropertyAccess::Fail
5939 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNode = Implementation->GetPropertyNode();
5940 Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(PropertyNode->GetProperty());
5942 Если (!OptionalProperty)
5944   Возвращает FPropertyAccess::Fail
5947 Объявляет — FReadAddressList ReadAddresses;
5948 Если (!PropertyNode->GetReadAddress(ReadAddresses))
5950   Возвращает FPropertyAccess::Fail
5953 Объявляет — TArray< TMap<FString, int32> > ArrayIndicesPerObject;
5954 Вызывает ArrayIndicesPerObject.Reserve(ReadAddresses.Num())
5955 Объявляет — TArray<TArray<UObject*>> AffectedInstancesPerObject;
5956 Вызывает AffectedInstancesPerObject.SetNum(ReadAddresses.Num())
5959 Объявляет — TArray<const UObject*> TopLevelObjects;
5960 Вызывает TopLevelObjects.Reserve(ReadAddresses.Num())
5963 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearOptional", "Clear Optional"));
5964 Объявляет — FObjectPropertyNode* ObjectNode = PropertyNode->FindObjectItemParent();
5966 Цикл — for ( int32 i = 0 ; i < ReadAddresses.Num() ; ++i )
5968   Объявляет — void* Addr = ReadAddresses.GetAddress(i);
5969   Если ( Addr )
5971     Если (!FApp::IsGame())
5973       Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
5974       Если (IsTemplate(Obj))
5976         Вызывает PropertyNode->GatherInstancesAffectedByContainerPropertyChange(Obj, Addr, EPropertyArrayChangeType::Clear, AffectedInstancesPerObject[i])
5981   Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
5982   Вызывает FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(ArrayIndicesPerObject[i], PropertyNode.Get())
5985 Объявляет — TSet< UObject* > AllAffectedInstances;
5986 Перебор — for (const TArray<UObject*>& AffectedInstances : AffectedInstancesPerObject)
5988   Вызывает AllAffectedInstances.Append(AffectedInstances)
5992 Объявляет — FNotifyHook* NotifyHook = Implementation->GetNotifyHook();
5993 Вызывает PropertyNode->NotifyPreChange(OptionalProperty, NotifyHook, AllAffectedInstances)
5995 Если (TSharedPtr<IPropertyUtilities> PropertyUtilities = Implementation->GetPropertyUtilities())
5997   Объявляет — FPropertyChangedEvent StartedChangingPropertiesEvent(OptionalProperty, EPropertyChangeType::ValueSet, MakeArrayView(TopLevelObjects));
5998   Вызывает StartedChangingPropertiesEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
5999   Вызывает PropertyUtilities->NotifyStartedChangingProperties(StartedChangingPropertiesEvent)
6002 Цикл — for (int i = 0; i < ReadAddresses.Num(); i++)
6004   Объявляет — UObject* Obj = ObjectNode ? ObjectNode->GetUObject(i) : nullptr;
6005   Вызывает TopLevelObjects.Add(Obj)
6007   Объявляет — void* Addr = ReadAddresses.GetAddress(i);
6008   Вызывает OptionalProperty->MarkUnset(Addr)
6011 Объявляет — FPropertyChangedEvent ChangeEvent(OptionalProperty, EPropertyChangeType::ValueSet, MakeArrayView(TopLevelObjects));
6012 Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
6013 Вызывает ChangeEvent.SetInstancesChanged(MoveTemp(AllAffectedInstances))
6016 Вызывает PropertyNode->NotifyPostChange(ChangeEvent, NotifyHook)
6018 Если (TSharedPtr<IPropertyUtilities> PropertyUtilities = Implementation->GetPropertyUtilities())
6020   Вызывает PropertyNode->FixPropertiesInEvent(ChangeEvent)
6021   Вызывает PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
6025 Вызывает PropertyNode->RequestRebuildChildren()
6027 Возвращает FPropertyAccess::Success
```

<a id="sym-1080266"></a>

## FPropertyHandleOptional::AsOptional

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6030 · function

```
TSharedPtr<IPropertyHandleOptional> FPropertyHandleOptional::AsOptional()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6030–6033

```
6032 Возвращает SharedThis(this)
```

<a id="sym-1080267"></a>

## FPropertyHandleOptional::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6035 · function

```
bool FPropertyHandleOptional::IsEditable() const
```

AST · строки 6035–6039

```
6038 Возвращает Implementation->HasValidPropertyNode() && !Implementation->IsEditConst() && Implementation->IsPropertyTypeOf(FOptionalProperty::StaticClass())
```

<a id="sym-1080268"></a>

## FPropertyHandleText::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6042 · function

```
bool FPropertyHandleText::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 6042–6053

```
6044 Объявляет — FProperty* Property = PropertyNode->GetProperty();
6046 Если ( Property == nullptr )
6048   Возвращает false
6052 Возвращает Property->IsA(FTextProperty::StaticClass())
```

<a id="sym-1080269"></a>

## FPropertyHandleText::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6055 · function

```
FPropertyAccess::Result FPropertyHandleText::GetValue(FText & OutValue) const
```

Возвращает результат Implementation->GetValueAsText с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6055–6058

```
6057 Возвращает Implementation->GetValueAsText(OutValue)
```

<a id="sym-1080270"></a>

## FPropertyHandleText::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6060 · function

```
FPropertyAccess::Result FPropertyHandleText::SetValue(const FText & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6060–6065

```
6062 Объявляет — FString StringValue;
6063 Вызывает FTextStringHelper::WriteToBuffer(StringValue, NewValue)
6064 Возвращает ImportFormattedTextString(StringValue, Flags)
```

<a id="sym-1080271"></a>

## FPropertyHandleText::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6067 · function

```
FPropertyAccess::Result FPropertyHandleText::SetValue(const FString & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6067–6070

```
6069 Возвращает SetValue(FText::FromString(NewValue), Flags)
```

<a id="sym-1080272"></a>

## FPropertyHandleText::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6072 · function

```
FPropertyAccess::Result FPropertyHandleText::SetValue(const TCHAR * NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6072–6075

```
6074 Возвращает SetValue(FText::FromString(NewValue), Flags)
```

<a id="sym-1080273"></a>

## FPropertyHandleText::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6077 · function

```
FPropertyAccess::Result FPropertyHandleText::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

Возвращает результат ImportFormattedTextString с аргументами InValue, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6077–6080

```
6079 Возвращает ImportFormattedTextString(InValue, Flags)
```

<a id="sym-1080274"></a>

## FPropertyHandleText::ImportFormattedTextString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6082 · function

```
FPropertyAccess::Result FPropertyHandleText::ImportFormattedTextString(const FString & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6082–6164

```
6084 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = GetPropertyNode();
6086 Объявляет — TArray<FObjectBaseAddress> ObjectsToModify;
6087 Вызывает Implementation->GetObjectsToModify(ObjectsToModify, PropertyNode.Get())
6089 Объявляет — TArray<FString> NewTextValuesToImport;
6091 Объявляет — TArray<UPackage*> OuterPackages;
6092 Вызывает GetOuterPackages(OuterPackages)
6094 Объявляет — FTextProperty* TextProperty = CastField<FTextProperty>(GetProperty());
6095 Объявляет — FStringView PropertyPath = GetPropertyPath();
6097 Объявляет — const FText NewTextValue = FTextStringHelper::CreateFromBuffer(*NewValue);
6098 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectsToModify.Num(); ++ObjectIndex)
6100   Объявляет — const FObjectBaseAddress& ObjectToModify = ObjectsToModify[ObjectIndex];
6101   Если (ObjectToModify.BaseAddress)
6103     Объявляет — FText ResolvedTextValue = NewTextValue;
6106     Если (TextProperty && NewTextValue.IsInitializedFromString())
6108       Объявляет — UPackage* OuterPackage = OuterPackages.IsValidIndex(ObjectIndex) ? OuterPackages[ObjectIndex] : nullptr;
6109       Объявляет — UObject* Object = ObjectToModify.Object;
6111       Объявляет — auto DeterministicTextKeyGenerator = [PropertyPath, OuterPackage, Object, TextProperty]() { auto GetNameKeyHash = [](const FName Name) { FNameBuilder Builder(Name); return TextKeyUtil::HashString(Builder.ToString(), Builder.Len()); }; auto GetObjectKeyHash = [](const UObject* Obj) { FNameBuilder Builder; if (Obj) { Obj->GetPathName(nullptr, Builder); } return TextKeyUtil::HashString(Builder.ToString(), Builder.Len()); }; // Build a unique and deterministic key from a combination of the outer package, object and text property info. // We can use both the Object or Outerpackage because in some cases (like for structs), we might not have an object but, if we do, we need to use that to create a unique key. FGuid KeyGuid(GetObjectKeyHash(Object != nullptr ? Object : OuterPackage), TextKeyUtil::HashString(PropertyPath), GetNameKeyHash(TextProperty->GetOwnerStruct()->GetFName()), GetNameKeyHash(TextProperty->GetFName())); #if USE_STABLE_LOCALIZATION_KEYS if (OuterPackage) { if (const FString PackageNamespace = TextNamespaceUtil::EnsurePackageNamespace(OuterPackage); !PackageNamespace.IsEmpty()) { // Mix the package namespace hash into the outer hash KeyGuid.A = TextKeyUtil::HashString(PackageNamespace, KeyGuid.A); } } #endif // USE_STABLE_LOCALIZATION_KEYS return KeyGuid.ToString(); };
6146       Объявляет — const FText* CurrentTextValue = reinterpret_cast<FText*>(ObjectToModify.BaseAddress);
6147       Записывает в ResolvedTextValue значение *CurrentTextValue
6148       Вызывает TextNamespaceUtil::EditTextProperty_Direct(OuterPackage, &ResolvedTextValue, TextProperty, TextNamespaceUtil::ETextEditAction::SourceString, NewTextValue.ToString(), DeterministicTextKeyGenerator)
6151     Объявляет — FString& NewTextValueToImport = NewTextValuesToImport.AddDefaulted_GetRef();
6152     Вызывает FTextStringHelper::WriteToBuffer(NewTextValueToImport, ResolvedTextValue)
6157 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
6158 Если (NewTextValuesToImport.Num() > 0)
6160   Записывает в Result значение Implementation->ImportText(ObjectsToModify, NewTextValuesToImport, PropertyNode.Get(), Flags)
6163 Возвращает Result
```

<a id="sym-1080275"></a>

## FPropertyHandleText::ImportFormattedTextString::__anonfdc755b41102

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6112 · function

```
FPropertyHandleText::ImportFormattedTextString::__anonfdc755b41102()
```

Лямбда AST · строки 6112–6144

```
6111 Захват лямбды — [PropertyPath, OuterPackage, Object, TextProperty]
6113 Объявляет — auto GetNameKeyHash = [](const FName Name) { FNameBuilder Builder(Name); return TextKeyUtil::HashString(Builder.ToString(), Builder.Len()); };
6119 Объявляет — auto GetObjectKeyHash = [](const UObject* Obj) { FNameBuilder Builder; if (Obj) { Obj->GetPathName(nullptr, Builder); } return TextKeyUtil::HashString(Builder.ToString(), Builder.Len()); };
6131 Объявляет — FGuid KeyGuid(GetObjectKeyHash(Object != nullptr ? Object : OuterPackage), TextKeyUtil::HashString(PropertyPath), GetNameKeyHash(TextProperty->GetOwnerStruct()->GetFName()), GetNameKeyHash(TextProperty->GetFName()));
6132 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
6133   Если (OuterPackage)
6135     Если (const FString PackageNamespace = TextNamespaceUtil::EnsurePackageNamespace(OuterPackage); !PackageNamespace.IsEmpty())
6139       Записывает в KeyGuid.A значение TextKeyUtil::HashString(PackageNamespace, KeyGuid.A)
6143 Возвращает KeyGuid.ToString()
```

<a id="sym-1080276"></a>

## FPropertyHandleText::ImportFormattedTextString::__anonfdc755b41102::__anonfdc755b41202

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6114 · function

```
FPropertyHandleText::ImportFormattedTextString::__anonfdc755b41102::__anonfdc755b41202(const FName Name)
```

Лямбда AST · строки 6114–6117

```
6113 Захват лямбды — []
6115 Объявляет — FNameBuilder Builder(Name);
6116 Возвращает TextKeyUtil::HashString(Builder.ToString(), Builder.Len())
```

<a id="sym-1080277"></a>

## FPropertyHandleText::ImportFormattedTextString::__anonfdc755b41102::__anonfdc755b41302

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6120 · function

```
FPropertyHandleText::ImportFormattedTextString::__anonfdc755b41102::__anonfdc755b41302(const UObject* Obj)
```

Лямбда AST · строки 6120–6127

```
6119 Захват лямбды — []
6121 Объявляет — FNameBuilder Builder;
6122 Если (Obj)
6124   Вызывает Obj->GetPathName(nullptr, Builder)
6126 Возвращает TextKeyUtil::HashString(Builder.ToString(), Builder.Len())
```

<a id="sym-1080278"></a>

## FPropertyHandleSet::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6168 · function

```
bool FPropertyHandleSet::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 6168–6173

```
6170 Объявляет — FProperty* Property = PropertyNode->GetProperty();
6172 Возвращает CastField<const FSetProperty>(Property) != nullptr
```

<a id="sym-1080279"></a>

## FPropertyHandleSet::HasDefaultElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6175 · function

```
bool FPropertyHandleSet::HasDefaultElement()
```

AST · строки 6175–6196

```
6177 Объявляет — TSharedPtr<FPropertyNode> PropNode = Implementation->GetPropertyNode();
6178 Если (PropNode.IsValid())
6180   Объявляет — TArray<FObjectBaseAddress> Addresses;
6181   Вызывает Implementation->GetObjectsToModify(Addresses, PropNode.Get())
6183   Если (Addresses.Num() > 0)
6185     Объявляет — const bool bIsSparseClassData = PropNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0;
6186     Объявляет — const bool bIsStruct = Addresses[0].bIsStruct;
6187     Объявляет — FSetProperty* SetProperty = CastFieldChecked<FSetProperty>(PropNode->GetProperty());
6188     Объявляет — FScriptSetHelper SetHelper(SetProperty, PropNode->GetValueBaseAddress(Addresses[0].StructAddress, bIsSparseClassData, bIsStruct));
6190     Объявляет — FDefaultConstructedPropertyElement DefaultElement(SetHelper.ElementProp);
6191     Возвращает SetHelper.FindElementIndex(DefaultElement.GetObjAddress()) != INDEX_NONE
6195 Возвращает false
```

<a id="sym-1080280"></a>

## FPropertyHandleSet::AddItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6198 · function

```
FPropertyHandleItemAddResult FPropertyHandleSet::AddItem()
```

AST с фрагментами · строки 6198–6327

```
6200 Если (IsEditable())
6211   Объявляет — static auto HasElement = [](const FScriptSetHelper& Helper, void* InBaseAddress, const FString& InElementValue) { FProperty* ElementProp = Helper.GetElementProperty(); void* TempElementStorage = ElementProp->AllocateAndInitializeValue(); ON_SCOPE_EXIT { ElementProp->DestroyAndFreeValue(TempElementStorage); }; for (int32 Index = 0, ItemsLeft = Helper.Num(); ItemsLeft > 0; ++Index) { if (Helper.IsValidIndex(Index)) { --ItemsLeft; const uint8* Element = Helper.GetElementPtr(Index); if (Element != InBaseAddress && ElementProp->ImportText_Direct(*InElementValue, TempElementStorage, nullptr, 0) && ElementProp->Identical(Element, TempElementStorage)) { return true; } } } return false; };
6239   Объявляет — TSharedPtr<FPropertyNode> PropNode = Implementation->GetPropertyNode();
6240   Если (PropNode.IsValid())
6242     Объявляет — TArray<FObjectBaseAddress> Addresses;
6243     Вызывает Implementation->GetObjectsToModify(Addresses, PropNode.Get())
6245     Если (Addresses.Num() > 0)
6247       Объявляет — const bool bIsSparseClassData = PropNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0;
6248       Объявляет — const bool bIsStruct = Addresses[0].bIsStruct;
6249       Объявляет — uint8* ValueBaseAddress = PropNode->GetValueBaseAddress(Addresses[0].StructAddress, bIsSparseClassData, bIsStruct);
6251       Объявляет — FSetProperty* SetProperty = CastFieldChecked<FSetProperty>(PropNode->GetProperty());
6252       Объявляет — FScriptSetHelper SetHelper(SetProperty, ValueBaseAddress);
6254       Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(SetProperty->GetElementProperty()))
6256         Если (const UEnum* Enum = EnumProperty->GetEnum())
6258           Объявляет — const TArray<FName> ValidPropertyEnums = PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(EnumProperty, Enum);
6259           Объявляет — const TArray<FName> InvalidPropertyEnums = PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(EnumProperty, Enum);
6262           Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
6264             Объявляет — static FString HiddenName(TEXT("Hidden"));
6265             Объявляет — static FString SpacerName(TEXT("Spacer"));
6268             Объявляет — bool bShouldBeHidden = Enum->HasMetaData(*HiddenName, EnumIndex) || Enum->HasMetaData(*SpacerName, EnumIndex);
6270             Если (!bShouldBeHidden)
6272               Если (ValidPropertyEnums.Num() > 0)
6274                 Записывает в bShouldBeHidden значение ValidPropertyEnums.Find(Enum->GetNameByIndex(EnumIndex)) == INDEX_NONE
6278               Если (InvalidPropertyEnums.Num() > 0)
6280                 Записывает в bShouldBeHidden значение InvalidPropertyEnums.Find(Enum->GetNameByIndex(EnumIndex)) != INDEX_NONE
6284             Если (bShouldBeHidden)
6286               Переходит к следующей итерации — continue;
6290             Если (HasElement(SetHelper, ValueBaseAddress, Enum->GetNameStringByIndex(EnumIndex)))
6292               Переходит к следующей итерации — continue;
6296             Объявляет — const int32 ChildNodeIndex = Implementation->AddChild();
6297             Вызывает Implementation->GetPropertyNode()->RebuildChildren()
6298             Если (ChildNodeIndex >= 0)
6300               Объявляет — TSharedPtr<FPropertyNode> ChildNode = Implementation->GetChildNode(ChildNodeIndex);
6301               Если (ChildNode.IsValid())
6304                 Вызывает Implementation->ImportText(Enum->GetNameStringByIndex(EnumIndex), ChildNode.Get(), EPropertyValueSetFlags::DefaultFlags)
6305                 Возвращает FPropertyHandleItemAddResult(ChildNodeIndex, FPropertyAccess::Success)
6311         Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("EnumSet_Add_AllValuesAdded", "Cannot add a new element to the set as all the enum values are already added"))
6312         Возвращает FPropertyHandleItemAddResult()
6315       Если (!HasDefaultElement())
6317         Объявляет — const int32 Index = Implementation->AddChild();
6318         Вызывает Implementation->GetPropertyNode()->RebuildChildren()
6319         Возвращает FPropertyHandleItemAddResult(Index, FPropertyAccess::Success)
6325 Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("DuplicateSetElement_Add", "Cannot add a new element to the set while an element with the same value exists"))
6326 Возвращает FPropertyHandleItemAddResult()
```

<a id="sym-1080281"></a>

## FPropertyHandleSet::AddItem::__anonfdc755b41402

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6212 · function

```
FPropertyHandleSet::AddItem::__anonfdc755b41402(const FScriptSetHelper& Helper, void* InBaseAddress, const FString& InElementValue)
```

Лямбда AST с фрагментами · строки 6212–6237

```
6211 Захват лямбды — []
6213 Объявляет — FProperty* ElementProp = Helper.GetElementProperty();
6215 Объявляет — void* TempElementStorage = ElementProp->AllocateAndInitializeValue();
6216 Операция — ON_SCOPE_EXIT { ElementProp->DestroyAndFreeValue(TempElementStorage); }
6221 Цикл — for (int32 Index = 0, ItemsLeft = Helper.Num(); ItemsLeft > 0; ++Index)
6223   Если (Helper.IsValidIndex(Index))
6225     Операция — --ItemsLeft
6227     Объявляет — const uint8* Element = Helper.GetElementPtr(Index);
6229     Если (Element != InBaseAddress && ElementProp->ImportText_Direct(*InElementValue, TempElementStorage, nullptr, 0) && ElementProp->Identical(Element, TempElementStorage))
6231       Возвращает true
6236 Возвращает false
```

<a id="sym-1080282"></a>

## FPropertyHandleSet::Empty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6329 · function

```
FPropertyAccess::Result FPropertyHandleSet::Empty()
```

AST · строки 6329–6339

```
6331 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
6332 Если (IsEditable())
6334   Вызывает Implementation->ClearChildren()
6335   Записывает в Result значение FPropertyAccess::Success
6338 Возвращает Result
```

<a id="sym-1080283"></a>

## FPropertyHandleSet::DeleteItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6341 · function

```
FPropertyAccess::Result FPropertyHandleSet::DeleteItem(int32 Index)
```

AST · строки 6341–6353

```
6343 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
6344 Объявляет — TSharedPtr<FPropertyNode> ItemNode;
6346 Если (IsEditable() && Implementation->GetChildNode(Index, ItemNode))
6348   Вызывает Implementation->DeleteChild(ItemNode)
6349   Записывает в Result значение FPropertyAccess::Success
6352 Возвращает Result
```

<a id="sym-1080284"></a>

## FPropertyHandleSet::GetNumElements

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6355 · function

```
FPropertyAccess::Result FPropertyHandleSet::GetNumElements(uint32 & OutNumChildren)
```

AST · строки 6355–6359

```
6357 Записывает в OutNumChildren значение Implementation->GetNumChildren()
6358 Возвращает FPropertyAccess::Success
```

<a id="sym-1080285"></a>

## FPropertyHandleSet::GetElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6361 · function

```
TSharedRef<IPropertyHandle> FPropertyHandleSet::GetElement(int32 Index) const
```

AST · строки 6361–6365

```
6363 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetChildNode(Index);
6364 Возвращает PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities()).ToSharedRef()
```

<a id="sym-1080286"></a>

## FPropertyHandleSet::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6367 · function

```
FDelegateHandle FPropertyHandleSet::SetOnNumElementsChanged(const FSimpleDelegate & OnChildrenChanged)
```

Возвращает результат Implementation->SetOnRebuildChildren с аргументами OnChildrenChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6367–6370

```
6369 Возвращает Implementation->SetOnRebuildChildren(OnChildrenChanged)
```

<a id="sym-1080287"></a>

## FPropertyHandleSet::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6372 · function

```
void FPropertyHandleSet::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

Передаёт управление Implementation->UnregisterOnRebuildChildren с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 6372–6375

```
6374 Вызывает Implementation->UnregisterOnRebuildChildren(Handle)
```

<a id="sym-1080288"></a>

## FPropertyHandleSet::AsSet

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6377 · function

```
TSharedPtr<IPropertyHandleSet> FPropertyHandleSet::AsSet()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6377–6380

```
6379 Возвращает SharedThis(this)
```

<a id="sym-1080289"></a>

## FPropertyHandleSet::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6382 · function

```
bool FPropertyHandleSet::IsEditable() const
```

AST · строки 6382–6386

```
6385 Возвращает Implementation->HasValidPropertyNode() && !Implementation->IsEditConst() && Implementation->IsPropertyTypeOf(FSetProperty::StaticClass())
```

<a id="sym-1080290"></a>

## FPropertyHandleSet::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6388 · function

```
FPropertyAccess::Result FPropertyHandleSet::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6388–6429

```
6390 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Success;
6393 Если (InValue.StartsWith("(\"") && InValue.EndsWith("\")"))
6395   Если (Empty() != FPropertyAccess::Success)
6397     Возвращает FPropertyAccess::Fail
6400   Объявляет — TArray<FString> Values;
6403   Вызывает InValue.LeftChop(1).RightChop(1).ParseIntoArray(Values, TEXT(","), true)
6404   Перебор — for (const FString& Value : Values)
6406     Вызывает AddItem()
6407     Объявляет — uint32 NumElements = 0;
6408     Если (GetNumElements(NumElements) != FPropertyAccess::Success || NumElements == 0)
6410       Возвращает FPropertyAccess::Fail
6412     Объявляет — const TSharedRef<IPropertyHandle> Property = GetElement( NumElements - 1 );
6413     Вызывает ensure(!Property->AsStruct())
6416     Объявляет — FString FormattedString = Value.TrimQuotes();
6418     Если ( Property->IsValidHandle() && Property->SetValueFromFormattedString(FormattedString, Flags) == FPropertyAccess::Fail)
6420       Записывает в Result значение FPropertyAccess::Fail
6424 Иначе
6426   Записывает в Result значение FPropertyHandleBase::SetValueFromFormattedString(InValue, Flags)
6428 Возвращает Result
```

<a id="sym-1080291"></a>

## FPropertyHandleMap::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6433 · function

```
bool FPropertyHandleMap::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 6433–6438

```
6435 Объявляет — FProperty* Property = PropertyNode->GetProperty();
6437 Возвращает CastField<const FMapProperty>(Property) != nullptr
```

<a id="sym-1080292"></a>

## FPropertyHandleMap::HasDefaultKey

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6440 · function

```
bool FPropertyHandleMap::HasDefaultKey()
```

AST · строки 6440–6461

```
6442 Объявляет — TSharedPtr<FPropertyNode> PropNode = Implementation->GetPropertyNode();
6443 Если (PropNode.IsValid())
6445   Объявляет — TArray<FObjectBaseAddress> Addresses;
6446   Вызывает Implementation->GetObjectsToModify(Addresses, PropNode.Get())
6448   Если (Addresses.Num() > 0)
6450     Объявляет — const bool bIsSparseClassData = PropNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0;
6451     Объявляет — const bool bIsStruct = Addresses[0].bIsStruct;
6452     Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(PropNode->GetProperty());
6453     Объявляет — FScriptMapHelper MapHelper(MapProperty, PropNode->GetValueBaseAddress(Addresses[0].StructAddress, bIsSparseClassData, bIsStruct));
6455     Объявляет — FDefaultConstructedPropertyElement DefaultKey(MapHelper.KeyProp);
6456     Возвращает MapHelper.FindMapIndexWithKey(DefaultKey.GetObjAddress()) != INDEX_NONE
6460 Возвращает false
```

<a id="sym-1080293"></a>

## FPropertyHandleMap::AddItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6463 · function

```
FPropertyHandleItemAddResult FPropertyHandleMap::AddItem()
```

AST с фрагментами · строки 6463–6613

```
6465 Если (IsEditable())
6476   Объявляет — static auto HasKey = [](const FScriptMapHelper& Helper, void* InBaseAddress, const FString& InKeyValue) { FProperty* KeyProp = Helper.GetKeyProperty(); void* TempKeyStorage = KeyProp->AllocateAndInitializeValue(); ON_SCOPE_EXIT { KeyProp->DestroyAndFreeValue(TempKeyStorage); }; for (int32 Index = 0, ItemsLeft = Helper.Num(); ItemsLeft > 0; ++Index) { if (Helper.IsValidIndex(Index)) { --ItemsLeft; const uint8* PairPtr = Helper.GetPairPtr(Index); const uint8* KeyPtr = KeyProp->ContainerPtrToValuePtr<const uint8>(PairPtr); if (KeyPtr != InBaseAddress && KeyProp->ImportText_Direct(*InKeyValue, TempKeyStorage, nullptr, 0) && KeyProp->Identical(KeyPtr, TempKeyStorage)) { return true; } } } return false; };
6505   Объявляет — TSharedPtr<FPropertyNode> PropNode = Implementation->GetPropertyNode();
6506   Если (PropNode.IsValid())
6508     Объявляет — TArray<FObjectBaseAddress> Addresses;
6509     Вызывает Implementation->GetObjectsToModify(Addresses, PropNode.Get())
6511     Если (Addresses.Num() > 0)
6513       Объявляет — const bool bIsSparseClassData = PropNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) != 0;
6514       Объявляет — const bool bIsStruct = Addresses[0].bIsStruct;
6515       Объявляет — uint8* ValueBaseAddress = PropNode->GetValueBaseAddress(Addresses[0].StructAddress, bIsSparseClassData, bIsStruct);
6517       Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(PropNode->GetProperty());
6518       Объявляет — FScriptMapHelper MapHelper(MapProperty, ValueBaseAddress);
6520       Объявляет — static const FName GetNextKeyMetaDataName = "GetNextKey";
6521       Объявляет — const FString* GetNextKeyMetaData = MapProperty->FindMetaData(GetNextKeyMetaDataName);
6522       Если (GetNextKeyMetaData && !bIsStruct)
6524         Если (UFunction* Function = Addresses[0].Object->FindFunction(FName(*GetNextKeyMetaData)))
6526           Объявляет — const FProperty* KeyProperty = MapProperty->GetKeyProperty();
6527           Объявляет — void* Value = FMemory_Alloca_Aligned(KeyProperty->GetElementSize(), MapProperty->GetMinAlignment());
6528           Вызывает KeyProperty->InitializeValue(Value)
6530           Вызывает Addresses[0].Object->ProcessEvent(Function, Value)
6532           Объявляет — FString StringValue;
6533           Вызывает KeyProperty->ExportText_Direct( StringValue, Value, nullptr, nullptr, PPF_None )
6537           Если (!HasKey(MapHelper, ValueBaseAddress, StringValue))
6539             Объявляет — const int32 ChildNodeIndex = AddItemWithKey(StringValue);
6540             Если (ChildNodeIndex != INDEX_NONE)
6542               Возвращает FPropertyHandleItemAddResult(ChildNodeIndex, FPropertyAccess::Success)
6547       Иначе
6547         Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(MapProperty->GetKeyProperty()))
6549           Если (const UEnum* Enum = EnumProperty->GetEnum())
6551             Объявляет — const TArray<FName> ValidPropertyEnums = PropertyEditorHelpers::GetValidEnumsFromPropertyOverride(EnumProperty, Enum);
6552             Объявляет — const TArray<FName> InvalidPropertyEnums = PropertyEditorHelpers::GetInvalidEnumsFromPropertyOverride(EnumProperty, Enum);
6555             Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; ++EnumIndex)
6557               Объявляет — static FString HiddenName(TEXT("Hidden"));
6558               Объявляет — static FString SpacerName(TEXT("Spacer"));
6561               Объявляет — bool bShouldBeHidden = Enum->HasMetaData(*HiddenName, EnumIndex) || Enum->HasMetaData(*SpacerName, EnumIndex);
6563               Если (!bShouldBeHidden)
6565                 Если (ValidPropertyEnums.Num() > 0)
6567                   Записывает в bShouldBeHidden значение ValidPropertyEnums.Find(Enum->GetNameByIndex(EnumIndex)) == INDEX_NONE
6571                 Если (InvalidPropertyEnums.Num() > 0)
6573                   Записывает в bShouldBeHidden значение InvalidPropertyEnums.Find(Enum->GetNameByIndex(EnumIndex)) != INDEX_NONE
6577               Если (bShouldBeHidden)
6579                 Переходит к следующей итерации — continue;
6583               Если (HasKey(MapHelper, ValueBaseAddress, Enum->GetNameStringByIndex(EnumIndex)))
6585                 Переходит к следующей итерации — continue;
6588               Объявляет — const int32 ChildNodeIndex = AddItemWithKey(Enum->GetNameStringByIndex(EnumIndex));
6589               Если (ChildNodeIndex != INDEX_NONE)
6591                 Возвращает FPropertyHandleItemAddResult(ChildNodeIndex, FPropertyAccess::Success)
6595             Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("EnumMap_Add_AllValuesAdded", "Cannot add a new element to the map as all the enum values are already added"))
6596             Возвращает FPropertyHandleItemAddResult()
6599         Иначе
6601           Если (!HasDefaultKey())
6603             Объявляет — const int32 Index = Implementation->AddChild();
6604             Возвращает FPropertyHandleItemAddResult(Index, FPropertyAccess::Success)
6611 Вызывает Implementation->ShowInvalidOperationError(LOCTEXT("DuplicateMapKey_Add", "Cannot add a new key to the map while a key with the same value exists"))
6612 Возвращает FPropertyHandleItemAddResult()
```

<a id="sym-1080294"></a>

## FPropertyHandleMap::AddItem::__anonfdc755b41502

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6477 · function

```
FPropertyHandleMap::AddItem::__anonfdc755b41502(const FScriptMapHelper& Helper, void* InBaseAddress, const FString& InKeyValue)
```

Лямбда AST с фрагментами · строки 6477–6503

```
6476 Захват лямбды — []
6478 Объявляет — FProperty* KeyProp = Helper.GetKeyProperty();
6480 Объявляет — void* TempKeyStorage = KeyProp->AllocateAndInitializeValue();
6481 Операция — ON_SCOPE_EXIT { KeyProp->DestroyAndFreeValue(TempKeyStorage); }
6486 Цикл — for (int32 Index = 0, ItemsLeft = Helper.Num(); ItemsLeft > 0; ++Index)
6488   Если (Helper.IsValidIndex(Index))
6490     Операция — --ItemsLeft
6492     Объявляет — const uint8* PairPtr = Helper.GetPairPtr(Index);
6493     Объявляет — const uint8* KeyPtr = KeyProp->ContainerPtrToValuePtr<const uint8>(PairPtr);
6495     Если (KeyPtr != InBaseAddress && KeyProp->ImportText_Direct(*InKeyValue, TempKeyStorage, nullptr, 0) && KeyProp->Identical(KeyPtr, TempKeyStorage))
6497       Возвращает true
6502 Возвращает false
```

<a id="sym-1080295"></a>

## FPropertyHandleMap::Empty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6615 · function

```
FPropertyAccess::Result FPropertyHandleMap::Empty()
```

AST · строки 6615–6625

```
6617 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
6618 Если (IsEditable())
6620   Вызывает Implementation->ClearChildren()
6621   Записывает в Result значение FPropertyAccess::Success
6624 Возвращает Result
```

<a id="sym-1080296"></a>

## FPropertyHandleMap::DeleteItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6627 · function

```
FPropertyAccess::Result FPropertyHandleMap::DeleteItem(int32 Index)
```

AST · строки 6627–6639

```
6629 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
6630 Объявляет — TSharedPtr<FPropertyNode> ItemNode;
6632 Если (IsEditable() && Implementation->GetChildNode(Index, ItemNode))
6634   Вызывает Implementation->DeleteChild(ItemNode)
6635   Записывает в Result значение FPropertyAccess::Success
6638 Возвращает Result
```

<a id="sym-1080297"></a>

## FPropertyHandleMap::GetNumElements

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6641 · function

```
FPropertyAccess::Result FPropertyHandleMap::GetNumElements(uint32 & OutNumChildren)
```

AST · строки 6641–6645

```
6643 Записывает в OutNumChildren значение Implementation->GetNumChildren()
6644 Возвращает FPropertyAccess::Success
```

<a id="sym-1080298"></a>

## FPropertyHandleMap::GetElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6647 · function

```
TSharedRef<IPropertyHandle> FPropertyHandleMap::GetElement(int32 Index) const
```

AST · строки 6647–6651

```
6649 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Implementation->GetChildNode(Index);
6650 Возвращает PropertyEditorHelpers::GetPropertyHandle(PropertyNode.ToSharedRef(), Implementation->GetNotifyHook(), Implementation->GetPropertyUtilities()).ToSharedRef()
```

<a id="sym-1080299"></a>

## FPropertyHandleMap::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6653 · function

```
FDelegateHandle FPropertyHandleMap::SetOnNumElementsChanged(const FSimpleDelegate & OnChildrenChanged)
```

Возвращает результат Implementation->SetOnRebuildChildren с аргументами OnChildrenChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6653–6656

```
6655 Возвращает Implementation->SetOnRebuildChildren(OnChildrenChanged)
```

<a id="sym-1080300"></a>

## FPropertyHandleMap::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6658 · function

```
void FPropertyHandleMap::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

Передаёт управление Implementation->UnregisterOnRebuildChildren с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 6658–6661

```
6660 Вызывает Implementation->UnregisterOnRebuildChildren(Handle)
```

<a id="sym-1080301"></a>

## FPropertyHandleMap::AsMap

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6663 · function

```
TSharedPtr<IPropertyHandleMap> FPropertyHandleMap::AsMap()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6663–6666

```
6665 Возвращает SharedThis(this)
```

<a id="sym-1080302"></a>

## FPropertyHandleMap::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6668 · function

```
bool FPropertyHandleMap::IsEditable() const
```

AST · строки 6668–6672

```
6671 Возвращает Implementation->HasValidPropertyNode() && !Implementation->IsEditConst() && Implementation->IsPropertyTypeOf(FMapProperty::StaticClass())
```

<a id="sym-1080303"></a>

## FPropertyHandleMap::AddItemWithKey

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6674 · function

```
int32 FPropertyHandleMap::AddItemWithKey(const FString & Value)
```

AST · строки 6674–6695

```
6677 Объявляет — const int32 ChildNodeIndex = Implementation->AddChild();
6678 Если (ChildNodeIndex >= 0)
6680   Объявляет — TSharedPtr<FPropertyNode> ChildNode = Implementation->GetChildNode(ChildNodeIndex);
6681   Если (ChildNode.IsValid())
6684     Объявляет — TSharedPtr<FPropertyNode> ChildKeyNode = ChildNode->GetPropertyKeyNode();
6685     Если (ChildKeyNode.IsValid())
6688       Вызывает Implementation->ImportText(Value, ChildKeyNode.Get(), EPropertyValueSetFlags::DefaultFlags)
6689       Возвращает ChildNodeIndex
6694 Возвращает INDEX_NONE
```

<a id="sym-1080304"></a>

## FPropertyHandleFieldPath::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6699 · function

```
bool FPropertyHandleFieldPath::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 6699–6710

```
6701 Объявляет — FProperty* Property = PropertyNode->GetProperty();
6703 Если (Property == nullptr)
6705   Возвращает false
6709 Возвращает Property->IsA<FFieldPathProperty>()
```

<a id="sym-1080305"></a>

## FPropertyHandleFieldPath::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6712 · function

```
FPropertyAccess::Result FPropertyHandleFieldPath::GetValue(FProperty * & OutValue) const
```

AST · строки 6712–6715

```
6714 Возвращает FPropertyHandleFieldPath::GetValue((const FProperty*&)OutValue)
```

<a id="sym-1080306"></a>

## FPropertyHandleFieldPath::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6717 · function

```
FPropertyAccess::Result FPropertyHandleFieldPath::GetValue(const FProperty * & OutValue) const
```

AST · строки 6717–6731

```
6719 Объявляет — void* PropValue = nullptr;
6720 Объявляет — FPropertyAccess::Result Res = Implementation->GetValueData(PropValue);
6722 Если (Res == FPropertyAccess::Success)
6724   Объявляет — FProperty* Property = GetProperty();
6725   Вызывает check(Property->IsA(FFieldPathProperty::StaticClass()))
6726   Объявляет — const TFieldPath<FProperty>* FieldPathValue = (const TFieldPath<FProperty>*)(PropValue);
6727   Записывает в OutValue значение FieldPathValue->Get()
6730 Возвращает Res
```

<a id="sym-1080307"></a>

## FPropertyHandleFieldPath::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6733 · function

```
FPropertyAccess::Result FPropertyHandleFieldPath::SetValue(FProperty * const & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6733–6736

```
6735 Возвращает FPropertyHandleFieldPath::SetValue((const FProperty*)NewValue)
```

<a id="sym-1080308"></a>

## FPropertyHandleFieldPath::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.cpp, строка 6738 · function

```
FPropertyAccess::Result FPropertyHandleFieldPath::SetValue(const FProperty * const & NewValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 6738–6749

```
6740 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNode = Implementation->GetPropertyNode();
6742 Если (!PropertyNode->HasNodeFlags(EPropertyNodeFlags::EditInlineNew))
6744   Объявляет — FString ObjectPathName = NewValue ? NewValue->GetPathName() : TEXT("None");
6745   Возвращает SetValueFromFormattedString(ObjectPathName, Flags)
6748 Возвращает FPropertyAccess::Fail
```

<a id="sym-1080309"></a>

## FObjectBaseAddress::FObjectBaseAddress

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 18 · prototype

```
FObjectBaseAddress::FObjectBaseAddress()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1080310"></a>

## FObjectBaseAddress::FObjectBaseAddress

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 19 · function

```
FObjectBaseAddress::FObjectBaseAddress(UObject * InObject,uint8 * InStructAddress,uint8 * InBaseAddress,bool bInIsStruct)
```

AST · строки 19–24

```
20 Инициализирует — : Object(InObject) , StructAddress(InStructAddress) , BaseAddress(InBaseAddress) , bIsStruct(bInIsStruct)
24 Пустое тело функции.
```

<a id="sym-1080311"></a>

## FPropertyValueImpl::FPropertyValueImpl

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 48 · prototype

```
FPropertyValueImpl::FPropertyValueImpl(TSharedPtr<FPropertyNode> InPropertyNode,FNotifyHook * InNotifyHook,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079973)

Комментарий исходника

```
Constructor

@param InPropertyNode	The property node containing information about the property to be edited
@param NotifyHook		Optional notify hook for pre/post edit change messages sent outside of objects being modified
```

<a id="sym-1080312"></a>

## FPropertyValueImpl::GenerateArrayIndexMapToObjectNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 55 · prototype

```
void FPropertyValueImpl::GenerateArrayIndexMapToObjectNode(TMap<FString,int32> & OutArrayIndexMap,FPropertyNode * PropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079982)

Комментарий исходника

```
Recurse up to the next object node, adding all array indices into a map according to their property name
@param ArrayIndexMap - for the current object, what properties use which array offsets
@param InNode - node to start adding array offsets for.  This function will move upward until it gets to an object node
```

<a id="sym-1080313"></a>

## FPropertyValueImpl::GetPropertyValueArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 60 · prototype

```
FString FPropertyValueImpl::GetPropertyValueArray() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079980)

Комментарий исходника

```
Gets the value as a string formatted for multiple values in an array
```

<a id="sym-1080314"></a>

## FPropertyValueImpl::EnumerateObjectsToModify

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 69 · prototype

```
void FPropertyValueImpl::EnumerateObjectsToModify(FPropertyNode * InPropertyNode,const EnumerateObjectsToModifyFuncRef & InObjectsToModifyCallback) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079974)

<a id="sym-1080315"></a>

## FPropertyValueImpl::GetObjectsToModify

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 77 · prototype

```
void FPropertyValueImpl::GetObjectsToModify(TArray<FObjectBaseAddress> & ObjectsToModify,FPropertyNode * InPropertyNode) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079975)

Комментарий исходника

```
Gets the objects that need to be modified from the passed in property node

@param ObjectsToModify	The addresses of the objects to modify
@param InPropertyNode	The property node to get objects from
```

<a id="sym-1080316"></a>

## FPropertyValueImpl::GetValueData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 85 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::GetValueData(void * & OutAddress) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079977)

Комментарий исходника

```
Gets the union of values with the appropriate type for the property set

@param OutAddress	The location of the property value
@return The result of the query
```

<a id="sym-1080317"></a>

## FPropertyValueImpl::GetValueEditStack

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 93 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::GetValueEditStack(FPropertyNodeEditStack & OutStack) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079978)

Комментарий исходника

```
Gets edit stack for this property

@param OutStack	Edit stack
@return The result of the query
```

<a id="sym-1080318"></a>

## FPropertyValueImpl::GetPropertyValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 102 · function

```
TProperty::TCppType FPropertyValueImpl::GetPropertyValue(void const * Address) const
```

AST · строки 102–107

```
104 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
105 Вызывает check(PropertyNodePin.IsValid())
106 Возвращает CastFieldChecked<TProperty>(PropertyNodePin->GetProperty())->GetPropertyValue(Address)
```

<a id="sym-1080319"></a>

## FPropertyValueImpl::GetObjectPropertyValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 115 · function

```
UObject * FPropertyValueImpl::GetObjectPropertyValue(void const * Address) const
```

AST · строки 115–120

```
117 Объявляет — TSharedPtr<FPropertyNode> PropertyNodePin = PropertyNode.Pin();
118 Вызывает check(PropertyNodePin.IsValid())
119 Возвращает CastFieldChecked<FObjectPropertyBase>(PropertyNodePin->GetProperty())->GetObjectPropertyValue(Address)
```

<a id="sym-1080320"></a>

## FPropertyValueImpl::ImportText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 129 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::ImportText(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079979)

Комментарий исходника

```
The core functionality for setting values on a property

@param	The value formatted as a string
@return	The result of attempting to set the value
```

<a id="sym-1080321"></a>

## FPropertyValueImpl::ImportText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 130 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::ImportText(const FString & InValue,FPropertyNode * PropertyNode,EPropertyValueSetFlags::Type Flags)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079983)

<a id="sym-1080322"></a>

## FPropertyValueImpl::ImportText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 131 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::ImportText(const TArray<FObjectBaseAddress> & InObjects,const TArray<FString> & InValues,FPropertyNode * PropertyNode,EPropertyValueSetFlags::Type Flags)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079984)

<a id="sym-1080323"></a>

## FPropertyValueImpl::EnumerateRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 138 · prototype

```
void FPropertyValueImpl::EnumerateRawData(const IPropertyHandle::EnumerateRawDataFuncRef & InRawDataCallback)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079987)

Комментарий исходника

```
Enumerate the raw data of this property.  (Each pointer can be cast to the property data type)

@param InRawDataCallback		The function to call for each data
```

<a id="sym-1080324"></a>

## FPropertyValueImpl::EnumerateConstRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 139 · prototype

```
void FPropertyValueImpl::EnumerateConstRawData(const IPropertyHandle::EnumerateConstRawDataFuncRef & InRawDataCallback) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079989)

<a id="sym-1080325"></a>

## FPropertyValueImpl::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 146 · prototype

```
void FPropertyValueImpl::AccessRawData(TArray<void * > & RawData)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079991)

Комментарий исходника

```
Accesses the raw data of this property. 

@param RawData	An array of raw data.
```

<a id="sym-1080326"></a>

## FPropertyValueImpl::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 147 · prototype

```
void FPropertyValueImpl::AccessRawData(TArray<const void * > & RawData) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079993)

<a id="sym-1080327"></a>

## FPropertyValueImpl::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 152 · prototype

```
void FPropertyValueImpl::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079995)

Комментарий исходника

```
Sets a delegate to call when the property value changes
```

<a id="sym-1080328"></a>

## FPropertyValueImpl::SetOnPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 153 · prototype

```
void FPropertyValueImpl::SetOnPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079996)

<a id="sym-1080329"></a>

## FPropertyValueImpl::SetOnChildPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 157 · prototype

```
void FPropertyValueImpl::SetOnChildPropertyValueChanged(const FSimpleDelegate & InOnChildPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079997)

Комментарий исходника

```
Sets a delegate to call when the property value of a child changes
```

<a id="sym-1080330"></a>

## FPropertyValueImpl::SetOnChildPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 158 · prototype

```
void FPropertyValueImpl::SetOnChildPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnChildPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079998)

<a id="sym-1080331"></a>

## FPropertyValueImpl::SetOnPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 162 · prototype

```
void FPropertyValueImpl::SetOnPropertyValuePreChange(const FSimpleDelegate & InOnPropertyValuePreChange)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079999)

Комментарий исходника

```
Sets a delegate to call when the property value is about to change
```

<a id="sym-1080332"></a>

## FPropertyValueImpl::SetOnChildPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 167 · prototype

```
void FPropertyValueImpl::SetOnChildPropertyValuePreChange(const FSimpleDelegate & InOnChildPropertyValuePreChange)
```

[Разбор связанной реализации](symbols-1080.md#sym-1080000)

Комментарий исходника

```
Sets a delegate to call when the property value of a child is about to change
```

<a id="sym-1080333"></a>

## FPropertyValueImpl::SetOnPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 172 · prototype

```
void FPropertyValueImpl::SetOnPropertyResetToDefault(const FSimpleDelegate & InOnPropertyResetToDefault)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080001)

Комментарий исходника

```
Sets a delegate to call when a property is reset to default
```

<a id="sym-1080334"></a>

## FPropertyValueImpl::SetOnCanItemChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 177 · prototype

```
void FPropertyValueImpl::SetOnCanItemChange(const FCanPropertyItemChange & InDelegate)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080002)

Комментарий исходника

```
Sets a delegate to call before an item in a container is being mutated
```

<a id="sym-1080335"></a>

## FPropertyValueImpl::CanItemChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 178 · prototype

```
bool FPropertyValueImpl::CanItemChange(EPropertyChangeType::Type Type,int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080003)

<a id="sym-1080336"></a>

## FPropertyValueImpl::SetOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 183 · prototype

```
FDelegateHandle FPropertyValueImpl::SetOnChangeBlocked(const FPropertyChangeBlocked::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080004)

Комментарий исходника

```
Sets a delegate to call when a property change has been disallowed
```

<a id="sym-1080337"></a>

## FPropertyValueImpl::UnregisterOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 188 · prototype

```
void FPropertyValueImpl::UnregisterOnChangeBlocked(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080005)

Комментарий исходника

```
Unregisters a delegate that's bound to OnChangeBlocked
```

<a id="sym-1080338"></a>

## FPropertyValueImpl::SetOnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 193 · prototype

```
FDelegateHandle FPropertyValueImpl::SetOnRebuildChildren(const FSimpleDelegate & InOnRebuildChildren)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080006)

Комментарий исходника

```
Sets a delegate to call when children of the property node must be rebuilt
```

<a id="sym-1080339"></a>

## FPropertyValueImpl::UnregisterOnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 198 · prototype

```
void FPropertyValueImpl::UnregisterOnRebuildChildren(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080007)

Комментарий исходника

```
Unregisters a delegate called when children of the property node must be rebuilt
```

<a id="sym-1080340"></a>

## FPropertyValueImpl::GetValueAsString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 208 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsString(FString & OutString,EPropertyPortFlags PortFlags=PPF_PropertyWindow) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080009)

Комментарий исходника

```
Get the value of a property as a formatted string.
Each FProperty has a specific string format that it sets

@param OutValue	The formatted string value to set
@param PortFlags	Determines how the property's value is accessed. Defaults to PPF_PropertyWindow
@return The result of attempting to get the value
```

<a id="sym-1080341"></a>

## FPropertyValueImpl::GetValueAsDisplayString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 217 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsDisplayString(FString & OutString,EPropertyPortFlags PortFlags) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080010)

Комментарий исходника

```
Get the value of a property as a formatted string, possibly using an alternate form more suitable for display in the UI

@param OutValue	The formatted string value to set
@param PortFlags	Determines how the property's value is accessed. 
@return The result of attempting to get the value
```

<a id="sym-1080342"></a>

## FPropertyValueImpl::GetValueAsText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 225 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsText(FText & OutText) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080011)

Комментарий исходника

```
Get the value of a property as FText.

@param OutValue The formatted text value to set
@return The result of attempting to get the value
```

<a id="sym-1080343"></a>

## FPropertyValueImpl::GetValueAsDisplayText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 233 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::GetValueAsDisplayText(FText & OutText) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080012)

Комментарий исходника

```
Get the value of a property as FText, possibly using an alternate form more suitable for display in the UI

@param OutValue The formatted text value to set
@return The result of attempting to get the value
```

<a id="sym-1080344"></a>

## FPropertyValueImpl::SetValueAsString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 242 · prototype

```
FPropertyAccess::Result FPropertyValueImpl::SetValueAsString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080013)

Комментарий исходника

```
Sets the value of a property formatted from a string.
Each FProperty has a specific string format it requires

@param InValue The formatted string value to set
@return The result of attempting to set the value
```

<a id="sym-1080345"></a>

## FPropertyValueImpl::IsPropertyTypeOf

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 250 · prototype

```
bool FPropertyValueImpl::IsPropertyTypeOf(FFieldClass * ClassType) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080014)

Комментарий исходника

```
Returns whether or not a property is of a specific subclass of FProperty

@param ClassType	The class type to check
@param true if the property is a ClassType
```

<a id="sym-1080346"></a>

## FPropertyValueImpl::GetPropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 255 · prototype

```
TSharedPtr<FPropertyNode> FPropertyValueImpl::GetPropertyNode() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080018)

Комментарий исходника

```
@return The property node used by this value
```

<a id="sym-1080347"></a>

## FPropertyValueImpl::GetNumChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 260 · prototype

```
int32 FPropertyValueImpl::GetNumChildren() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080017)

Комментарий исходника

```
@return The number of children the property node has
```

<a id="sym-1080348"></a>

## FPropertyValueImpl::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 268 · prototype

```
TSharedPtr<FPropertyNode> FPropertyValueImpl::GetChildNode(FName ChildName,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080019)

Комментарий исходника

```
Gets a child node of the property node

@param ChildName	The name of the child to get
@return The child property node or nullptr if it doesnt exist
```

<a id="sym-1080349"></a>

## FPropertyValueImpl::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 276 · prototype

```
TSharedPtr<FPropertyNode> FPropertyValueImpl::GetChildNode(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080020)

Комментарий исходника

```
Gets a child node of the property node

@param ChildIndex	The child index where the child is stored
@return The child property node or nullptr if it doesnt exist
```

<a id="sym-1080350"></a>

## FPropertyValueImpl::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 285 · prototype

```
bool FPropertyValueImpl::GetChildNode(const int32 ChildArrayIndex,TSharedPtr<FPropertyNode> & OutChildNode) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080021)

Комментарий исходника

```
Gets a child of the property node that has the given array index

@param ChildArrayIndex	The array index we're searching for. This is not necessarily the same value as the index where the child is stored
@param OutChildNode		The child property node whose array index matches ChildArrayIndex, or nullptr if it could not be found
@return True if a matching child property node was found, false otherwise
```

<a id="sym-1080351"></a>

## FPropertyValueImpl::ResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 290 · prototype

```
void FPropertyValueImpl::ResetToDefault()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080022)

Комментарий исходника

```
Rests the value to its default value
```

<a id="sym-1080352"></a>

## FPropertyValueImpl::DiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 295 · prototype

```
bool FPropertyValueImpl::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080023)

Комментарий исходника

```
@return true if the property value differs from its default value
```

<a id="sym-1080353"></a>

## FPropertyValueImpl::IsEditConst

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 300 · prototype

```
bool FPropertyValueImpl::IsEditConst() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080024)

Комментарий исходника

```
@return true if the property  is edit const and cannot be changed
```

<a id="sym-1080354"></a>

## FPropertyValueImpl::IsExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 305 · prototype

```
bool FPropertyValueImpl::IsExpanded() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080025)

Комментарий исходника

```
@return Whether or not the property is expanded
```

<a id="sym-1080355"></a>

## FPropertyValueImpl::SetExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 310 · prototype

```
void FPropertyValueImpl::SetExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080026)

Комментарий исходника

```
Set the expanded flag
```

<a id="sym-1080356"></a>

## FPropertyValueImpl::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 315 · prototype

```
FText FPropertyValueImpl::GetResetToDefaultLabel() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080027)

Комментарий исходника

```
@return The label to use for displaying reset to default values
```

<a id="sym-1080357"></a>

## FPropertyValueImpl::AddChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 321 · prototype

```
int32 FPropertyValueImpl::AddChild()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080028)

Комментарий исходника

```
Adds a child to the property node (container properties only)
@return The logical index of the added child.
```

<a id="sym-1080358"></a>

## FPropertyValueImpl::ClearChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 326 · prototype

```
void FPropertyValueImpl::ClearChildren()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080032)

Комментарий исходника

```
Removes all children from the property node (container properties only)
```

<a id="sym-1080359"></a>

## FPropertyValueImpl::InsertChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 331 · prototype

```
void FPropertyValueImpl::InsertChild(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080033)

Комментарий исходника

```
Inserts a child at Index (arrays only)
```

<a id="sym-1080360"></a>

## FPropertyValueImpl::InsertChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 336 · prototype

```
void FPropertyValueImpl::InsertChild(TSharedPtr<FPropertyNode> ChildNodeToInsertAfter)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080034)

Комментарий исходника

```
Inserts a child at the index provided by the child node (arrays only)
```

<a id="sym-1080361"></a>

## FPropertyValueImpl::DuplicateChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 341 · prototype

```
void FPropertyValueImpl::DuplicateChild(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080040)

Комментарий исходника

```
Duplicates the child at Index (containers only)
```

<a id="sym-1080362"></a>

## FPropertyValueImpl::DuplicateChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 346 · prototype

```
void FPropertyValueImpl::DuplicateChild(TSharedPtr<FPropertyNode> ChildNodeToDuplicate)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080041)

Комментарий исходника

```
Duplicates the provided child (containers only)
```

<a id="sym-1080363"></a>

## FPropertyValueImpl::DeleteChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 351 · prototype

```
void FPropertyValueImpl::DeleteChild(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080035)

Комментарий исходника

```
Deletes the child at Index (containers only)
```

<a id="sym-1080364"></a>

## FPropertyValueImpl::DeleteChild

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 356 · prototype

```
void FPropertyValueImpl::DeleteChild(TSharedPtr<FPropertyNode> ChildNodeToDelete)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080036)

Комментарий исходника

```
Deletes the provided child (containers only)
```

<a id="sym-1080365"></a>

## FPropertyValueImpl::SwapChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 361 · prototype

```
void FPropertyValueImpl::SwapChildren(int32 FirstIndex,int32 SecondIndex)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080037)

Комментарий исходника

```
Swaps the children at FirstIndex and SecondIndex
```

<a id="sym-1080366"></a>

## FPropertyValueImpl::SwapChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 366 · prototype

```
void FPropertyValueImpl::SwapChildren(TSharedPtr<FPropertyNode> FirstChildNode,TSharedPtr<FPropertyNode> SecondChildNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080038)

Комментарий исходника

```
Swaps the children provided children (containers only)
```

<a id="sym-1080367"></a>

## FPropertyValueImpl::MoveElementTo

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 371 · prototype

```
void FPropertyValueImpl::MoveElementTo(int32 OriginalIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080039)

Комментарий исходника

```
Moves the element at OriginalIndex to NewIndex
```

<a id="sym-1080368"></a>

## FPropertyValueImpl::HasValidPropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 376 · prototype

```
bool FPropertyValueImpl::HasValidPropertyNode() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080042)

Комментарий исходника

```
@return true if the property node is valid
```

<a id="sym-1080369"></a>

## FPropertyValueImpl::GetDisplayName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 381 · prototype

```
FText FPropertyValueImpl::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080043)

Комментарий исходника

```
@return The display name of the property
```

<a id="sym-1080370"></a>

## FPropertyValueImpl::GetNotifyHook

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 384 · function

```
FNotifyHook * FPropertyValueImpl::GetNotifyHook() const
```

AST · строки 384–384

```
384 Возвращает NotifyHook
```

<a id="sym-1080371"></a>

## FPropertyValueImpl::GetPropertyUtilities

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 386 · function

```
TSharedPtr<IPropertyUtilities> FPropertyValueImpl::GetPropertyUtilities() const
```

Возвращает результат PropertyUtilities.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает PropertyUtilities.Pin()
```

<a id="sym-1080372"></a>

## FPropertyValueImpl::ShowInvalidOperationError

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 388 · prototype

```
void FPropertyValueImpl::ShowInvalidOperationError(const FText & ErrorText)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080044)

<a id="sym-1080373"></a>

## FPropertyHandleBase::FPropertyHandleBase

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 415 · prototype

```
FPropertyHandleBase::FPropertyHandleBase(TSharedPtr<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080046)

<a id="sym-1080374"></a>

## FPropertyHandleBase::DECLARE_PROPERTY_ACCESSOR

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 419 · prototype

```
bool FPropertyHandleBase::DECLARE_PROPERTY_ACCESSOR(int8)
```

[Одноимённые определения макроса](macros.md#macro-355)

<a id="sym-1080375"></a>

## FPropertyHandleBase::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 444 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::SetValue(const TCHAR * InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080376"></a>

## FPropertyHandleBase::IsValidHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 447 · prototype

```
bool FPropertyHandleBase::IsValidHandle() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080048)

Комментарий исходника

```
IPropertyHandle interface
```

<a id="sym-1080377"></a>

## FPropertyHandleBase::IsSamePropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 448 · prototype

```
bool FPropertyHandleBase::IsSamePropertyNode(TSharedPtr<IPropertyHandle> OtherHandle) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080049)

<a id="sym-1080378"></a>

## FPropertyHandleBase::GetPropertyDisplayName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 449 · prototype

```
FText FPropertyHandleBase::GetPropertyDisplayName() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080050)

<a id="sym-1080379"></a>

## FPropertyHandleBase::SetPropertyDisplayName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 450 · prototype

```
void FPropertyHandleBase::SetPropertyDisplayName(FText InDisplayName)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080051)

<a id="sym-1080380"></a>

## FPropertyHandleBase::ResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 451 · prototype

```
void FPropertyHandleBase::ResetToDefault()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080052)

<a id="sym-1080381"></a>

## FPropertyHandleBase::DiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 452 · prototype

```
bool FPropertyHandleBase::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080053)

<a id="sym-1080382"></a>

## FPropertyHandleBase::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 453 · prototype

```
FText FPropertyHandleBase::GetResetToDefaultLabel() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080054)

<a id="sym-1080383"></a>

## FPropertyHandleBase::MarkHiddenByCustomization

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 454 · prototype

```
void FPropertyHandleBase::MarkHiddenByCustomization()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080055)

<a id="sym-1080384"></a>

## FPropertyHandleBase::MarkResetToDefaultCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 455 · prototype

```
void FPropertyHandleBase::MarkResetToDefaultCustomized(bool bCustomized=true)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080056)

<a id="sym-1080385"></a>

## FPropertyHandleBase::ClearResetToDefaultCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 456 · prototype

```
void FPropertyHandleBase::ClearResetToDefaultCustomized()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080057)

<a id="sym-1080386"></a>

## FPropertyHandleBase::IsCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 457 · prototype

```
bool FPropertyHandleBase::IsCustomized() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080064)

<a id="sym-1080387"></a>

## FPropertyHandleBase::IsResetToDefaultCustomized

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 458 · prototype

```
bool FPropertyHandleBase::IsResetToDefaultCustomized() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080065)

<a id="sym-1080388"></a>

## FPropertyHandleBase::GeneratePathToProperty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 459 · prototype

```
FString FPropertyHandleBase::GeneratePathToProperty() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080066)

<a id="sym-1080389"></a>

## FPropertyHandleBase::CreatePropertyNameWidget

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 460 · prototype

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyNameWidget(const FText & NameOverride,const FText & ToolTipOverride,bool bDisplayResetToDefault,bool bDisplayText,bool bDisplayThumbnail) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080067)

<a id="sym-1080390"></a>

## FPropertyHandleBase::CreatePropertyNameWidget

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 461 · prototype

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyNameWidget(const FText & NameOverride,const FText & ToolTipOverride) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080068)

<a id="sym-1080391"></a>

## FPropertyHandleBase::CreatePropertyValueWidget

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 462 · prototype

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyValueWidget(bool bDisplayDefaultPropertyButtons=true) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080071)

<a id="sym-1080392"></a>

## FPropertyHandleBase::CreatePropertyValueWidgetWithCustomization

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 463 · prototype

```
TSharedRef<SWidget> FPropertyHandleBase::CreatePropertyValueWidgetWithCustomization(const IDetailsView * DetailsView)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080072)

<a id="sym-1080393"></a>

## FPropertyHandleBase::CreateDefaultPropertyButtonWidgets

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 464 · prototype

```
TSharedRef<SWidget> FPropertyHandleBase::CreateDefaultPropertyButtonWidgets() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080076)

<a id="sym-1080394"></a>

## FPropertyHandleBase::CreateDefaultPropertyCopyPasteActions

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 465 · prototype

```
void FPropertyHandleBase::CreateDefaultPropertyCopyPasteActions(FUIAction & OutCopyAction,FUIAction & OutPasteAction) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080077)

<a id="sym-1080395"></a>

## FPropertyHandleBase::IsEditConst

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 466 · prototype

```
bool FPropertyHandleBase::IsEditConst() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080078)

<a id="sym-1080396"></a>

## FPropertyHandleBase::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 467 · prototype

```
bool FPropertyHandleBase::IsEditable() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080079)

<a id="sym-1080397"></a>

## FPropertyHandleBase::IsExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 468 · prototype

```
bool FPropertyHandleBase::IsExpanded() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080080)

<a id="sym-1080398"></a>

## FPropertyHandleBase::SetExpanded

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 469 · prototype

```
void FPropertyHandleBase::SetExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080081)

<a id="sym-1080399"></a>

## FPropertyHandleBase::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 470 · prototype

```
void FPropertyHandleBase::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080102)

<a id="sym-1080400"></a>

## FPropertyHandleBase::SetOnPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 471 · prototype

```
void FPropertyHandleBase::SetOnPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080103)

<a id="sym-1080401"></a>

## FPropertyHandleBase::SetOnChildPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 472 · prototype

```
void FPropertyHandleBase::SetOnChildPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080104)

<a id="sym-1080402"></a>

## FPropertyHandleBase::SetOnChildPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 473 · prototype

```
void FPropertyHandleBase::SetOnChildPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnChildPropertyValueChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080105)

<a id="sym-1080403"></a>

## FPropertyHandleBase::SetOnPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 474 · prototype

```
void FPropertyHandleBase::SetOnPropertyValuePreChange(const FSimpleDelegate & InOnPropertyValuePreChange)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080106)

<a id="sym-1080404"></a>

## FPropertyHandleBase::SetOnChildPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 475 · prototype

```
void FPropertyHandleBase::SetOnChildPropertyValuePreChange(const FSimpleDelegate & InOnPropertyValuePreChange)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080107)

<a id="sym-1080405"></a>

## FPropertyHandleBase::SetOnPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 476 · prototype

```
void FPropertyHandleBase::SetOnPropertyResetToDefault(const FSimpleDelegate & InOnPropertyResetToDefault)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080108)

<a id="sym-1080406"></a>

## FPropertyHandleBase::GetIndexInArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 478 · prototype

```
int32 FPropertyHandleBase::GetIndexInArray() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080111)

<a id="sym-1080407"></a>

## FPropertyHandleBase::GetValueAsFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 479 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsFormattedString(FString & OutValue,EPropertyPortFlags PortFlags=PPF_PropertyWindow) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080082)

<a id="sym-1080408"></a>

## FPropertyHandleBase::GetValueAsDisplayString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 480 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsDisplayString(FString & OutValue,EPropertyPortFlags PortFlags=PPF_PropertyWindow) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080083)

<a id="sym-1080409"></a>

## FPropertyHandleBase::GetValueAsFormattedText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 481 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsFormattedText(FText & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080084)

<a id="sym-1080410"></a>

## FPropertyHandleBase::GetValueAsDisplayText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 482 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetValueAsDisplayText(FText & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080085)

<a id="sym-1080411"></a>

## FPropertyHandleBase::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 483 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080086)

<a id="sym-1080412"></a>

## FPropertyHandleBase::GetChildHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 484 · prototype

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetChildHandle(uint32 ChildIndex) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080088)

<a id="sym-1080413"></a>

## FPropertyHandleBase::GetChildHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 485 · prototype

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetChildHandle(FName ChildName,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080087)

<a id="sym-1080414"></a>

## FPropertyHandleBase::GetParentHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 486 · prototype

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetParentHandle() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080089)

<a id="sym-1080415"></a>

## FPropertyHandleBase::GetKeyHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 487 · prototype

```
TSharedPtr<IPropertyHandle> FPropertyHandleBase::GetKeyHandle() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080090)

<a id="sym-1080416"></a>

## FPropertyHandleBase::EnumerateRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 488 · prototype

```
void FPropertyHandleBase::EnumerateRawData(const EnumerateRawDataFuncRef & InRawDataCallback)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080098)

<a id="sym-1080417"></a>

## FPropertyHandleBase::EnumerateConstRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 489 · prototype

```
void FPropertyHandleBase::EnumerateConstRawData(const EnumerateConstRawDataFuncRef & InRawDataCallback) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080099)

<a id="sym-1080418"></a>

## FPropertyHandleBase::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 490 · prototype

```
void FPropertyHandleBase::AccessRawData(TArray<void * > & RawData)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080100)

<a id="sym-1080419"></a>

## FPropertyHandleBase::AccessRawData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 491 · prototype

```
void FPropertyHandleBase::AccessRawData(TArray<const void * > & RawData) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080101)

<a id="sym-1080420"></a>

## FPropertyHandleBase::GetNumOuterObjects

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 492 · prototype

```
uint32 FPropertyHandleBase::GetNumOuterObjects() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080092)

<a id="sym-1080421"></a>

## FPropertyHandleBase::GetOuterObjects

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 493 · prototype

```
void FPropertyHandleBase::GetOuterObjects(TArray<UObject * > & OuterObjects) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080093)

<a id="sym-1080422"></a>

## FPropertyHandleBase::GetOuterStructs

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 494 · prototype

```
void FPropertyHandleBase::GetOuterStructs(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080094)

<a id="sym-1080423"></a>

## FPropertyHandleBase::GetOuterBaseClass

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 495 · prototype

```
const UClass * FPropertyHandleBase::GetOuterBaseClass() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080095)

<a id="sym-1080424"></a>

## FPropertyHandleBase::ReplaceOuterObjects

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 496 · prototype

```
void FPropertyHandleBase::ReplaceOuterObjects(const TArray<UObject * > & OuterObjects)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080096)

<a id="sym-1080425"></a>

## FPropertyHandleBase::GetOuterPackages

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 497 · prototype

```
void FPropertyHandleBase::GetOuterPackages(TArray<UPackage * > & OuterPackages) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080097)

<a id="sym-1080426"></a>

## FPropertyHandleBase::GetNumChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 498 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetNumChildren(uint32 & OutNumChildren) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080091)

<a id="sym-1080427"></a>

## FPropertyHandleBase::AsArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 499 · function

```
TSharedPtr<IPropertyHandleArray> FPropertyHandleBase::AsArray()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 499–499

```
499 Возвращает nullptr
```

<a id="sym-1080428"></a>

## FPropertyHandleBase::AsSet

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 500 · function

```
TSharedPtr<IPropertyHandleSet> FPropertyHandleBase::AsSet()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 500–500

```
500 Возвращает nullptr
```

<a id="sym-1080429"></a>

## FPropertyHandleBase::AsMap

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 501 · function

```
TSharedPtr<IPropertyHandleMap> FPropertyHandleBase::AsMap()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 501–501

```
501 Возвращает nullptr
```

<a id="sym-1080430"></a>

## FPropertyHandleBase::AsOptional

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 502 · function

```
TSharedPtr<IPropertyHandleOptional> FPropertyHandleBase::AsOptional()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 502–502

```
502 Возвращает nullptr
```

<a id="sym-1080431"></a>

## FPropertyHandleBase::AsStruct

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 503 · function

```
TSharedPtr<IPropertyHandleStruct> FPropertyHandleBase::AsStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 503–503

```
503 Возвращает nullptr
```

<a id="sym-1080432"></a>

## FPropertyHandleBase::GetPropertyClass

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 504 · prototype

```
const FFieldClass * FPropertyHandleBase::GetPropertyClass() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080112)

<a id="sym-1080433"></a>

## FPropertyHandleBase::GetProperty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 505 · prototype

```
FProperty * FPropertyHandleBase::GetProperty() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080113)

<a id="sym-1080434"></a>

## FPropertyHandleBase::GetMetaDataProperty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 506 · prototype

```
FProperty * FPropertyHandleBase::GetMetaDataProperty() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080114)

<a id="sym-1080435"></a>

## FPropertyHandleBase::HasMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 507 · prototype

```
bool FPropertyHandleBase::HasMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080115)

<a id="sym-1080436"></a>

## FPropertyHandleBase::GetMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 508 · prototype

```
const FString & FPropertyHandleBase::GetMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080116)

<a id="sym-1080437"></a>

## FPropertyHandleBase::GetBoolMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 509 · prototype

```
bool FPropertyHandleBase::GetBoolMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080117)

<a id="sym-1080438"></a>

## FPropertyHandleBase::GetIntMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 510 · prototype

```
int32 FPropertyHandleBase::GetIntMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080118)

<a id="sym-1080439"></a>

## FPropertyHandleBase::GetFloatMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 511 · prototype

```
float FPropertyHandleBase::GetFloatMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080119)

<a id="sym-1080440"></a>

## FPropertyHandleBase::GetDoubleMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 512 · prototype

```
double FPropertyHandleBase::GetDoubleMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080120)

<a id="sym-1080441"></a>

## FPropertyHandleBase::GetClassMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 513 · prototype

```
UClass * FPropertyHandleBase::GetClassMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080121)

<a id="sym-1080442"></a>

## FPropertyHandleBase::SetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 514 · prototype

```
void FPropertyHandleBase::SetInstanceMetaData(const FName & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080122)

<a id="sym-1080443"></a>

## FPropertyHandleBase::GetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 515 · prototype

```
const FString * FPropertyHandleBase::GetInstanceMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080123)

<a id="sym-1080444"></a>

## FPropertyHandleBase::GetInstanceMetaDataMap

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 516 · prototype

```
const TMap<FName,FString> * FPropertyHandleBase::GetInstanceMetaDataMap() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080124)

<a id="sym-1080445"></a>

## FPropertyHandleBase::GetToolTipText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 517 · prototype

```
FText FPropertyHandleBase::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080125)

<a id="sym-1080446"></a>

## FPropertyHandleBase::SetToolTipText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 518 · prototype

```
void FPropertyHandleBase::SetToolTipText(const FText & ToolTip)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080126)

<a id="sym-1080447"></a>

## FPropertyHandleBase::HasDocumentation

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 519 · function

```
bool FPropertyHandleBase::HasDocumentation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 519–519

```
519 Возвращает false
```

<a id="sym-1080448"></a>

## FPropertyHandleBase::GetDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 520 · function

```
FString FPropertyHandleBase::GetDocumentationLink()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–520

```
520 Возвращает FString()
```

<a id="sym-1080449"></a>

## FPropertyHandleBase::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 521 · function

```
FString FPropertyHandleBase::GetDocumentationExcerptName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–521

```
521 Возвращает FString()
```

<a id="sym-1080450"></a>

## FPropertyHandleBase::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 522 · prototype

```
uint8 * FPropertyHandleBase::GetValueBaseAddress(uint8 * Base) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080127)

<a id="sym-1080451"></a>

## FPropertyHandleBase::GetNumPerObjectValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 523 · prototype

```
int32 FPropertyHandleBase::GetNumPerObjectValues() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080128)

<a id="sym-1080452"></a>

## FPropertyHandleBase::SetPerObjectValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 524 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::SetPerObjectValues(const TArray<FString> & InPerObjectValues,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080129)

<a id="sym-1080453"></a>

## FPropertyHandleBase::GetPerObjectValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 525 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetPerObjectValues(TArray<FString> & OutPerObjectValues) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080130)

<a id="sym-1080454"></a>

## FPropertyHandleBase::SetPerObjectValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 526 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::SetPerObjectValue(const int32 ObjectIndex,const FString & ObjectValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080131)

<a id="sym-1080455"></a>

## FPropertyHandleBase::GetPerObjectValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 527 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::GetPerObjectValue(const int32 ObjectIndex,FString & OutObjectValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080133)

<a id="sym-1080456"></a>

## FPropertyHandleBase::GeneratePossibleValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 528 · prototype

```
bool FPropertyHandleBase::GeneratePossibleValues(TArray<TSharedPtr<FString>> & OutOptionStrings,TArray<FText> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080134)

<a id="sym-1080457"></a>

## FPropertyHandleBase::GeneratePossibleValues

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 529 · prototype

```
bool FPropertyHandleBase::GeneratePossibleValues(TArray<FString> & OutOptionStrings,TArray<FText> & OutToolTips,TArray<bool> & OutRestrictedItems,TArray<FText> * OutDisplayNames)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080137)

<a id="sym-1080458"></a>

## FPropertyHandleBase::SetObjectValueFromSelection

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 530 · prototype

```
FPropertyAccess::Result FPropertyHandleBase::SetObjectValueFromSelection()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080142)

<a id="sym-1080459"></a>

## FPropertyHandleBase::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 531 · prototype

```
void FPropertyHandleBase::NotifyPreChange()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080138)

<a id="sym-1080460"></a>

## FPropertyHandleBase::NotifyPostChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 532 · prototype

```
void FPropertyHandleBase::NotifyPostChange(EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080140)

<a id="sym-1080461"></a>

## FPropertyHandleBase::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 533 · prototype

```
void FPropertyHandleBase::NotifyFinishedChangingProperties()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080141)

<a id="sym-1080462"></a>

## FPropertyHandleBase::AddRestriction

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 534 · prototype

```
void FPropertyHandleBase::AddRestriction(TSharedRef<const FPropertyRestriction> Restriction)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080143)

<a id="sym-1080463"></a>

## FPropertyHandleBase::IsHidden

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 535 · prototype

```
bool FPropertyHandleBase::IsHidden(const FString & Value) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080146)

<a id="sym-1080464"></a>

## FPropertyHandleBase::IsHidden

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 536 · prototype

```
bool FPropertyHandleBase::IsHidden(const FString & Value,TArray<FText> & OutReasons) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080147)

<a id="sym-1080465"></a>

## FPropertyHandleBase::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 537 · prototype

```
bool FPropertyHandleBase::IsDisabled(const FString & Value) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080148)

<a id="sym-1080466"></a>

## FPropertyHandleBase::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 538 · prototype

```
bool FPropertyHandleBase::IsDisabled(const FString & Value,TArray<FText> & OutReasons) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080149)

<a id="sym-1080467"></a>

## FPropertyHandleBase::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 539 · prototype

```
bool FPropertyHandleBase::IsRestricted(const FString & Value) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080144)

<a id="sym-1080468"></a>

## FPropertyHandleBase::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 540 · prototype

```
bool FPropertyHandleBase::IsRestricted(const FString & Value,TArray<FText> & OutReasons) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080145)

<a id="sym-1080469"></a>

## FPropertyHandleBase::GenerateRestrictionToolTip

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 541 · prototype

```
bool FPropertyHandleBase::GenerateRestrictionToolTip(const FString & Value,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080150)

<a id="sym-1080470"></a>

## FPropertyHandleBase::SetIgnoreValidation

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 542 · prototype

```
void FPropertyHandleBase::SetIgnoreValidation(bool bInIgnore)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080151)

<a id="sym-1080471"></a>

## FPropertyHandleBase::AddChildStructure

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 543 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> FPropertyHandleBase::AddChildStructure(TSharedRef<FStructOnScope> ChildStructure)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080152)

<a id="sym-1080472"></a>

## FPropertyHandleBase::AddChildStructure

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 544 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> FPropertyHandleBase::AddChildStructure(TSharedRef<IStructureDataProvider> ChildStructProvider)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080153)

<a id="sym-1080473"></a>

## FPropertyHandleBase::RemoveChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 545 · prototype

```
void FPropertyHandleBase::RemoveChildren()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080154)

<a id="sym-1080474"></a>

## FPropertyHandleBase::CanResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 546 · prototype

```
bool FPropertyHandleBase::CanResetToDefault() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080155)

<a id="sym-1080475"></a>

## FPropertyHandleBase::ExecuteCustomResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 547 · prototype

```
void FPropertyHandleBase::ExecuteCustomResetToDefault(const FResetToDefaultOverride & InOnCustomResetToDefault)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080156)

<a id="sym-1080476"></a>

## FPropertyHandleBase::GetDefaultCategoryName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 548 · prototype

```
FName FPropertyHandleBase::GetDefaultCategoryName() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080158)

<a id="sym-1080477"></a>

## FPropertyHandleBase::GetDefaultCategoryText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 549 · prototype

```
FText FPropertyHandleBase::GetDefaultCategoryText() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080159)

<a id="sym-1080478"></a>

## FPropertyHandleBase::GetPropertyPath

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 550 · prototype

```
FStringView FPropertyHandleBase::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080058)

<a id="sym-1080479"></a>

## FPropertyHandleBase::CreateFPropertyPath

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 551 · prototype

```
TSharedPtr<FPropertyPath> FPropertyHandleBase::CreateFPropertyPath() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080059)

<a id="sym-1080480"></a>

## FPropertyHandleBase::GetArrayIndex

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 552 · prototype

```
int32 FPropertyHandleBase::GetArrayIndex() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080060)

<a id="sym-1080481"></a>

## FPropertyHandleBase::RequestRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 553 · prototype

```
void FPropertyHandleBase::RequestRebuildChildren()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080061)

<a id="sym-1080482"></a>

## FPropertyHandleBase::IsFavorite

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 554 · prototype

```
bool FPropertyHandleBase::IsFavorite() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080062)

<a id="sym-1080483"></a>

## FPropertyHandleBase::IsCategoryHandle

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 555 · prototype

```
bool FPropertyHandleBase::IsCategoryHandle() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080063)

<a id="sym-1080484"></a>

## FPropertyHandleBase::GetPropertyNode

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 557 · prototype

```
TSharedPtr<FPropertyNode> FPropertyHandleBase::GetPropertyNode() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080109)

<a id="sym-1080485"></a>

## FPropertyHandleBase::OnCustomResetToDefault

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 558 · prototype

```
void FPropertyHandleBase::OnCustomResetToDefault(const FResetToDefaultOverride & OnCustomResetToDefault)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080110)

<a id="sym-1080486"></a>

## FPropertyHandleBase::CopyValueToClipboard

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 561 · prototype

```
void FPropertyHandleBase::CopyValueToClipboard(TWeakPtr<FPropertyValueImpl> ImplementationWeak)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080160)

<a id="sym-1080487"></a>

## FPropertyHandleBase::PasteValueFromClipboard

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 562 · prototype

```
void FPropertyHandleBase::PasteValueFromClipboard(TWeakPtr<FPropertyValueImpl> ImplementationWeak)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080161)

<a id="sym-1080488"></a>

## FPropertyHandleInt::FPropertyHandleInt

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 571 · prototype

```
FPropertyHandleInt::FPropertyHandleInt(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080489"></a>

## FPropertyHandleInt::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 572 · prototype

```
bool FPropertyHandleInt::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080490"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 574 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int8 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080164)

<a id="sym-1080491"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 575 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int8 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080172)

<a id="sym-1080492"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 577 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int16 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080165)

<a id="sym-1080493"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 578 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int16 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080173)

<a id="sym-1080494"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 580 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080166)

<a id="sym-1080495"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 581 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int32 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080174)

<a id="sym-1080496"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 583 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080167)

<a id="sym-1080497"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 584 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const int64 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080175)

<a id="sym-1080498"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 586 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080168)

<a id="sym-1080499"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 587 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint8 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080176)

<a id="sym-1080500"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 589 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint16 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080169)

<a id="sym-1080501"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 590 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint16 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080177)

<a id="sym-1080502"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 592 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint32 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080170)

<a id="sym-1080503"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 593 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint32 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080178)

<a id="sym-1080504"></a>

## FPropertyHandleInt::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 595 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::GetValue(uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080171)

<a id="sym-1080505"></a>

## FPropertyHandleInt::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 596 · prototype

```
FPropertyAccess::Result FPropertyHandleInt::SetValue(const uint64 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080179)

<a id="sym-1080506"></a>

## FPropertyHandleFloat::FPropertyHandleFloat

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 602 · prototype

```
FPropertyHandleFloat::FPropertyHandleFloat(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080507"></a>

## FPropertyHandleFloat::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 603 · prototype

```
bool FPropertyHandleFloat::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080180)

<a id="sym-1080508"></a>

## FPropertyHandleFloat::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 604 · prototype

```
FPropertyAccess::Result FPropertyHandleFloat::GetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080181)

<a id="sym-1080509"></a>

## FPropertyHandleFloat::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 605 · prototype

```
FPropertyAccess::Result FPropertyHandleFloat::SetValue(const float & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080182)

<a id="sym-1080510"></a>

## FPropertyHandleDouble::FPropertyHandleDouble

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 611 · prototype

```
FPropertyHandleDouble::FPropertyHandleDouble(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080511"></a>

## FPropertyHandleDouble::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 612 · prototype

```
bool FPropertyHandleDouble::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080183)

<a id="sym-1080512"></a>

## FPropertyHandleDouble::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 613 · prototype

```
FPropertyAccess::Result FPropertyHandleDouble::GetValue(double & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080184)

<a id="sym-1080513"></a>

## FPropertyHandleDouble::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 614 · prototype

```
FPropertyAccess::Result FPropertyHandleDouble::SetValue(const double & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080185)

<a id="sym-1080514"></a>

## FPropertyHandleBool::FPropertyHandleBool

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 620 · prototype

```
FPropertyHandleBool::FPropertyHandleBool(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080515"></a>

## FPropertyHandleBool::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 621 · prototype

```
bool FPropertyHandleBool::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080186)

<a id="sym-1080516"></a>

## FPropertyHandleBool::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 622 · prototype

```
FPropertyAccess::Result FPropertyHandleBool::GetValue(bool & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080187)

<a id="sym-1080517"></a>

## FPropertyHandleBool::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 623 · prototype

```
FPropertyAccess::Result FPropertyHandleBool::SetValue(const bool & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080188)

<a id="sym-1080518"></a>

## FPropertyHandleByte::FPropertyHandleByte

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 629 · prototype

```
FPropertyHandleByte::FPropertyHandleByte(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080519"></a>

## FPropertyHandleByte::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 630 · prototype

```
bool FPropertyHandleByte::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080189)

<a id="sym-1080520"></a>

## FPropertyHandleByte::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 631 · prototype

```
FPropertyAccess::Result FPropertyHandleByte::GetValue(uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080190)

<a id="sym-1080521"></a>

## FPropertyHandleByte::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 632 · prototype

```
FPropertyAccess::Result FPropertyHandleByte::SetValue(const uint8 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080191)

<a id="sym-1080522"></a>

## FPropertyHandleString::FPropertyHandleString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 638 · prototype

```
FPropertyHandleString::FPropertyHandleString(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080523"></a>

## FPropertyHandleString::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 639 · prototype

```
bool FPropertyHandleString::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080192)

<a id="sym-1080524"></a>

## FPropertyHandleString::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 640 · prototype

```
FPropertyAccess::Result FPropertyHandleString::GetValue(FString & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080193)

<a id="sym-1080525"></a>

## FPropertyHandleString::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 641 · prototype

```
FPropertyAccess::Result FPropertyHandleString::SetValue(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080194)

<a id="sym-1080526"></a>

## FPropertyHandleString::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 642 · prototype

```
FPropertyAccess::Result FPropertyHandleString::SetValue(const TCHAR * InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080195)

<a id="sym-1080527"></a>

## FPropertyHandleString::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 644 · prototype

```
FPropertyAccess::Result FPropertyHandleString::GetValue(FName & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080196)

<a id="sym-1080528"></a>

## FPropertyHandleString::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 645 · prototype

```
FPropertyAccess::Result FPropertyHandleString::SetValue(const FName & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080197)

<a id="sym-1080529"></a>

## FPropertyHandleObject::FPropertyHandleObject

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 651 · prototype

```
FPropertyHandleObject::FPropertyHandleObject(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080530"></a>

## FPropertyHandleObject::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 652 · prototype

```
bool FPropertyHandleObject::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080198)

<a id="sym-1080531"></a>

## FPropertyHandleObject::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 653 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::GetValue(UObject * & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080199)

<a id="sym-1080532"></a>

## FPropertyHandleObject::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 654 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::SetValue(UObject * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080201)

<a id="sym-1080533"></a>

## FPropertyHandleObject::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 655 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::GetValue(const UObject * & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080200)

<a id="sym-1080534"></a>

## FPropertyHandleObject::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 656 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::SetValue(const UObject * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080202)

<a id="sym-1080535"></a>

## FPropertyHandleObject::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 657 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::GetValue(FAssetData & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080203)

<a id="sym-1080536"></a>

## FPropertyHandleObject::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 658 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::SetValue(const FAssetData & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080204)

<a id="sym-1080537"></a>

## FPropertyHandleObject::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 659 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080205)

<a id="sym-1080538"></a>

## FPropertyHandleObject::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 660 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags,bool bSkipResolve)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080206)

<a id="sym-1080539"></a>

## FPropertyHandleObject::SetObjectValueFromSelection

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 661 · prototype

```
FPropertyAccess::Result FPropertyHandleObject::SetObjectValueFromSelection()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080208)

<a id="sym-1080540"></a>

## FPropertyHandleMixed::FPropertyHandleMixed

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 668 · prototype

```
FPropertyHandleMixed::FPropertyHandleMixed(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080209)

<a id="sym-1080541"></a>

## FPropertyHandleMixed::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 669 · prototype

```
bool FPropertyHandleMixed::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080210)

<a id="sym-1080542"></a>

## FPropertyHandleMixed::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 670 · prototype

```
FPropertyAccess::Result FPropertyHandleMixed::GetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080213)

<a id="sym-1080543"></a>

## FPropertyHandleMixed::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 671 · prototype

```
FPropertyAccess::Result FPropertyHandleMixed::GetValue(double & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080211)

<a id="sym-1080544"></a>

## FPropertyHandleMixed::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 672 · prototype

```
FPropertyAccess::Result FPropertyHandleMixed::SetValue(const float & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080214)

<a id="sym-1080545"></a>

## FPropertyHandleMixed::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 673 · prototype

```
FPropertyAccess::Result FPropertyHandleMixed::SetValue(const double & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080212)

<a id="sym-1080546"></a>

## FPropertyHandleStruct::FPropertyHandleStruct

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 679 · prototype

```
FPropertyHandleStruct::FPropertyHandleStruct(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080547"></a>

## FPropertyHandleStruct::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 680 · prototype

```
bool FPropertyHandleStruct::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080215)

<a id="sym-1080548"></a>

## FPropertyHandleStruct::AsStruct

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 681 · prototype

```
TSharedPtr<IPropertyHandleStruct> FPropertyHandleStruct::AsStruct()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080216)

<a id="sym-1080549"></a>

## FPropertyHandleStruct::GetStructData

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 682 · prototype

```
TSharedPtr<FStructOnScope> FPropertyHandleStruct::GetStructData() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080217)

<a id="sym-1080550"></a>

## FPropertyHandleVector::FPropertyHandleVector

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 688 · prototype

```
FPropertyHandleVector::FPropertyHandleVector(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080219)

<a id="sym-1080551"></a>

## FPropertyHandleVector::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 689 · prototype

```
bool FPropertyHandleVector::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080218)

<a id="sym-1080552"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 690 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FVector & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080222)

<a id="sym-1080553"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 691 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FVector & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080223)

<a id="sym-1080554"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 693 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FVector2D & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080220)

<a id="sym-1080555"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 694 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FVector2D & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080221)

<a id="sym-1080556"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 696 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FVector4 & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080224)

<a id="sym-1080557"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 697 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FVector4 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080225)

<a id="sym-1080558"></a>

## FPropertyHandleVector::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 699 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::GetValue(FQuat & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080226)

<a id="sym-1080559"></a>

## FPropertyHandleVector::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 700 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetValue(const FQuat & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080227)

<a id="sym-1080560"></a>

## FPropertyHandleVector::SetX

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 702 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetX(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080228)

<a id="sym-1080561"></a>

## FPropertyHandleVector::SetY

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 703 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetY(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080229)

<a id="sym-1080562"></a>

## FPropertyHandleVector::SetZ

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 704 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetZ(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080230)

<a id="sym-1080563"></a>

## FPropertyHandleVector::SetW

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 705 · prototype

```
FPropertyAccess::Result FPropertyHandleVector::SetW(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080231)

<a id="sym-1080564"></a>

## FPropertyHandleRotator::FPropertyHandleRotator

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 713 · prototype

```
FPropertyHandleRotator::FPropertyHandleRotator(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080233)

<a id="sym-1080565"></a>

## FPropertyHandleRotator::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 714 · prototype

```
bool FPropertyHandleRotator::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080232)

<a id="sym-1080566"></a>

## FPropertyHandleRotator::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 715 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::GetValue(FRotator & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080234)

<a id="sym-1080567"></a>

## FPropertyHandleRotator::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 716 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::SetValue(const FRotator & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080235)

<a id="sym-1080568"></a>

## FPropertyHandleRotator::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 717 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::GetValue(FQuat & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080236)

<a id="sym-1080569"></a>

## FPropertyHandleRotator::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 718 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::SetValue(const FQuat & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080237)

<a id="sym-1080570"></a>

## FPropertyHandleRotator::SetRoll

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 720 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::SetRoll(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080238)

<a id="sym-1080571"></a>

## FPropertyHandleRotator::SetPitch

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 721 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::SetPitch(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080239)

<a id="sym-1080572"></a>

## FPropertyHandleRotator::SetYaw

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 722 · prototype

```
FPropertyAccess::Result FPropertyHandleRotator::SetYaw(double InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080240)

<a id="sym-1080573"></a>

## FPropertyHandleColor::FPropertyHandleColor

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 732 · prototype

```
FPropertyHandleColor::FPropertyHandleColor(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080241)

<a id="sym-1080574"></a>

## FPropertyHandleColor::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 733 · prototype

```
bool FPropertyHandleColor::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080242)

<a id="sym-1080575"></a>

## FPropertyHandleColor::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 735 · prototype

```
FPropertyAccess::Result FPropertyHandleColor::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080243)

<a id="sym-1080576"></a>

## FPropertyHandleArray::FPropertyHandleArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 741 · prototype

```
FPropertyHandleArray::FPropertyHandleArray(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080577"></a>

## FPropertyHandleArray::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 742 · prototype

```
bool FPropertyHandleArray::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080244)

<a id="sym-1080578"></a>

## FPropertyHandleArray::AddItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 744 · prototype

```
FPropertyHandleItemAddResult FPropertyHandleArray::AddItem()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080245)

Комментарий исходника

```
IPropertyHandleArray interface
```

<a id="sym-1080579"></a>

## FPropertyHandleArray::EmptyArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 745 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::EmptyArray()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080246)

<a id="sym-1080580"></a>

## FPropertyHandleArray::Insert

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 746 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::Insert(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080247)

<a id="sym-1080581"></a>

## FPropertyHandleArray::DuplicateItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 747 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::DuplicateItem(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080248)

<a id="sym-1080582"></a>

## FPropertyHandleArray::DeleteItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 748 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::DeleteItem(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080249)

<a id="sym-1080583"></a>

## FPropertyHandleArray::SwapItems

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 749 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::SwapItems(int32 FirstIndex,int32 SecondIndex)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080250)

<a id="sym-1080584"></a>

## FPropertyHandleArray::GetNumElements

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 750 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::GetNumElements(uint32 & OutNumItems) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080251)

<a id="sym-1080585"></a>

## FPropertyHandleArray::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 751 · prototype

```
FDelegateHandle FPropertyHandleArray::SetOnNumElementsChanged(const FSimpleDelegate & InOnNumElementsChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080252)

<a id="sym-1080586"></a>

## FPropertyHandleArray::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 752 · prototype

```
void FPropertyHandleArray::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080253)

<a id="sym-1080587"></a>

## FPropertyHandleArray::SetOnCanItemChange

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 753 · prototype

```
void FPropertyHandleArray::SetOnCanItemChange(const FCanPropertyItemChange & InDelegate)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080254)

<a id="sym-1080588"></a>

## FPropertyHandleArray::SetOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 754 · prototype

```
FDelegateHandle FPropertyHandleArray::SetOnChangeBlocked(const FPropertyChangeBlocked::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080255)

<a id="sym-1080589"></a>

## FPropertyHandleArray::UnregisterOnChangeBlocked

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 755 · prototype

```
void FPropertyHandleArray::UnregisterOnChangeBlocked(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080256)

<a id="sym-1080590"></a>

## FPropertyHandleArray::AsArray

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 756 · prototype

```
TSharedPtr<IPropertyHandleArray> FPropertyHandleArray::AsArray()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080257)

<a id="sym-1080591"></a>

## FPropertyHandleArray::GetElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 757 · prototype

```
TSharedRef<IPropertyHandle> FPropertyHandleArray::GetElement(int32 Index) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080258)

<a id="sym-1080592"></a>

## FPropertyHandleArray::MoveElementTo

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 758 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::MoveElementTo(int32 OriginalIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080259)

<a id="sym-1080593"></a>

## FPropertyHandleArray::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 759 · prototype

```
FPropertyAccess::Result FPropertyHandleArray::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080260)

<a id="sym-1080594"></a>

## FPropertyHandleArray::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 760 · prototype

```
bool FPropertyHandleArray::IsEditable() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080261)

<a id="sym-1080595"></a>

## FPropertyHandleOptional::FPropertyHandleOptional

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 766 · prototype

```
FPropertyHandleOptional::FPropertyHandleOptional(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080596"></a>

## FPropertyHandleOptional::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 767 · prototype

```
bool FPropertyHandleOptional::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080262)

<a id="sym-1080597"></a>

## FPropertyHandleOptional::GetOptionalValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 769 · prototype

```
FPropertyAccess::Result FPropertyHandleOptional::GetOptionalValue(FProperty * & OutValue)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080263)

Комментарий исходника

```
IPropertyHandleOptional interface
```

<a id="sym-1080598"></a>

## FPropertyHandleOptional::SetOptionalValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 770 · prototype

```
FPropertyAccess::Result FPropertyHandleOptional::SetOptionalValue(FProperty * NewProperty,const UClass * NewObjectClass)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080264)

<a id="sym-1080599"></a>

## FPropertyHandleOptional::ClearOptionalValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 771 · prototype

```
FPropertyAccess::Result FPropertyHandleOptional::ClearOptionalValue()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080265)

<a id="sym-1080600"></a>

## FPropertyHandleOptional::AsOptional

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 772 · prototype

```
TSharedPtr<IPropertyHandleOptional> FPropertyHandleOptional::AsOptional()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080266)

<a id="sym-1080601"></a>

## FPropertyHandleOptional::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 773 · prototype

```
bool FPropertyHandleOptional::IsEditable() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080267)

<a id="sym-1080602"></a>

## FPropertyHandleText::FPropertyHandleText

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 779 · prototype

```
FPropertyHandleText::FPropertyHandleText(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080603"></a>

## FPropertyHandleText::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 780 · prototype

```
bool FPropertyHandleText::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080268)

<a id="sym-1080604"></a>

## FPropertyHandleText::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 781 · prototype

```
FPropertyAccess::Result FPropertyHandleText::GetValue(FText & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080269)

<a id="sym-1080605"></a>

## FPropertyHandleText::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 782 · prototype

```
FPropertyAccess::Result FPropertyHandleText::SetValue(const FText & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080270)

<a id="sym-1080606"></a>

## FPropertyHandleText::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 784 · prototype

```
FPropertyAccess::Result FPropertyHandleText::SetValue(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080271)

<a id="sym-1080607"></a>

## FPropertyHandleText::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 785 · prototype

```
FPropertyAccess::Result FPropertyHandleText::SetValue(const TCHAR * InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080272)

<a id="sym-1080608"></a>

## FPropertyHandleText::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 786 · prototype

```
FPropertyAccess::Result FPropertyHandleText::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080273)

<a id="sym-1080609"></a>

## FPropertyHandleText::ImportFormattedTextString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 789 · prototype

```
FPropertyAccess::Result FPropertyHandleText::ImportFormattedTextString(const FString & InValue,EPropertyValueSetFlags::Type Flags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080274)

<a id="sym-1080610"></a>

## FPropertyHandleSet::FPropertyHandleSet

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 795 · prototype

```
FPropertyHandleSet::FPropertyHandleSet(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080611"></a>

## FPropertyHandleSet::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 796 · prototype

```
bool FPropertyHandleSet::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080278)

<a id="sym-1080612"></a>

## FPropertyHandleSet::AsSet

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 797 · prototype

```
TSharedPtr<IPropertyHandleSet> FPropertyHandleSet::AsSet()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080288)

<a id="sym-1080613"></a>

## FPropertyHandleSet::HasDefaultElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 800 · prototype

```
bool FPropertyHandleSet::HasDefaultElement()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080279)

Комментарий исходника

```
IPropertyHandleSet Interface
```

<a id="sym-1080614"></a>

## FPropertyHandleSet::AddItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 801 · prototype

```
FPropertyHandleItemAddResult FPropertyHandleSet::AddItem()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080280)

<a id="sym-1080615"></a>

## FPropertyHandleSet::Empty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 802 · prototype

```
FPropertyAccess::Result FPropertyHandleSet::Empty()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080282)

<a id="sym-1080616"></a>

## FPropertyHandleSet::DeleteItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 803 · prototype

```
FPropertyAccess::Result FPropertyHandleSet::DeleteItem(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080283)

<a id="sym-1080617"></a>

## FPropertyHandleSet::GetNumElements

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 804 · prototype

```
FPropertyAccess::Result FPropertyHandleSet::GetNumElements(uint32 & OutNumElements)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080284)

<a id="sym-1080618"></a>

## FPropertyHandleSet::GetElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 805 · prototype

```
TSharedRef<IPropertyHandle> FPropertyHandleSet::GetElement(int32 Index) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080285)

<a id="sym-1080619"></a>

## FPropertyHandleSet::SetValueFromFormattedString

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 806 · prototype

```
FPropertyAccess::Result FPropertyHandleSet::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080290)

<a id="sym-1080620"></a>

## FPropertyHandleSet::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 808 · prototype

```
FDelegateHandle FPropertyHandleSet::SetOnNumElementsChanged(const FSimpleDelegate & InOnNumElementsChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080286)

<a id="sym-1080621"></a>

## FPropertyHandleSet::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 809 · prototype

```
void FPropertyHandleSet::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080287)

<a id="sym-1080622"></a>

## FPropertyHandleSet::HasDocumentation

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 810 · function

```
bool FPropertyHandleSet::HasDocumentation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 810–810

```
810 Возвращает true
```

<a id="sym-1080623"></a>

## FPropertyHandleSet::GetDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 811 · function

```
FString FPropertyHandleSet::GetDocumentationLink()
```

Возвращает результат FString с аргументами "Engine/UI/LevelEditor/Details/Properties/Set/". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–811

```
811 Возвращает FString("Engine/UI/LevelEditor/Details/Properties/Set/")
```

<a id="sym-1080624"></a>

## FPropertyHandleSet::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 812 · function

```
FString FPropertyHandleSet::GetDocumentationExcerptName()
```

Возвращает результат FString с аргументами "Sets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–812

```
812 Возвращает FString("Sets")
```

<a id="sym-1080625"></a>

## FPropertyHandleSet::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 813 · prototype

```
bool FPropertyHandleSet::IsEditable() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080289)

<a id="sym-1080626"></a>

## FPropertyHandleMap::FPropertyHandleMap

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 819 · prototype

```
FPropertyHandleMap::FPropertyHandleMap(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080627"></a>

## FPropertyHandleMap::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 820 · prototype

```
bool FPropertyHandleMap::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080291)

<a id="sym-1080628"></a>

## FPropertyHandleMap::AsMap

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 821 · prototype

```
TSharedPtr<IPropertyHandleMap> FPropertyHandleMap::AsMap()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080301)

<a id="sym-1080629"></a>

## FPropertyHandleMap::HasDefaultKey

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 824 · prototype

```
bool FPropertyHandleMap::HasDefaultKey()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080292)

Комментарий исходника

```
IPropertyHandleMap Interface
```

<a id="sym-1080630"></a>

## FPropertyHandleMap::AddItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 825 · prototype

```
FPropertyHandleItemAddResult FPropertyHandleMap::AddItem()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080293)

<a id="sym-1080631"></a>

## FPropertyHandleMap::Empty

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 826 · prototype

```
FPropertyAccess::Result FPropertyHandleMap::Empty()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080295)

<a id="sym-1080632"></a>

## FPropertyHandleMap::DeleteItem

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 827 · prototype

```
FPropertyAccess::Result FPropertyHandleMap::DeleteItem(int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080296)

<a id="sym-1080633"></a>

## FPropertyHandleMap::GetNumElements

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 828 · prototype

```
FPropertyAccess::Result FPropertyHandleMap::GetNumElements(uint32 & OutNumElements)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080297)

<a id="sym-1080634"></a>

## FPropertyHandleMap::GetElement

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 829 · prototype

```
TSharedRef<IPropertyHandle> FPropertyHandleMap::GetElement(int32 Index) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080298)

<a id="sym-1080635"></a>

## FPropertyHandleMap::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 830 · prototype

```
FDelegateHandle FPropertyHandleMap::SetOnNumElementsChanged(const FSimpleDelegate & InOnNumElementsChanged)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080299)

<a id="sym-1080636"></a>

## FPropertyHandleMap::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 831 · prototype

```
void FPropertyHandleMap::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080300)

<a id="sym-1080637"></a>

## FPropertyHandleMap::HasDocumentation

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 832 · function

```
bool FPropertyHandleMap::HasDocumentation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 832–832

```
832 Возвращает true
```

<a id="sym-1080638"></a>

## FPropertyHandleMap::GetDocumentationLink

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 833 · function

```
FString FPropertyHandleMap::GetDocumentationLink()
```

Возвращает результат FString с аргументами "Engine/UI/LevelEditor/Details/Properties/Map/". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–833

```
833 Возвращает FString("Engine/UI/LevelEditor/Details/Properties/Map/")
```

<a id="sym-1080639"></a>

## FPropertyHandleMap::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 834 · function

```
FString FPropertyHandleMap::GetDocumentationExcerptName()
```

Возвращает результат FString с аргументами "Maps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–834

```
834 Возвращает FString("Maps")
```

<a id="sym-1080640"></a>

## FPropertyHandleMap::IsEditable

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 835 · prototype

```
bool FPropertyHandleMap::IsEditable() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080302)

<a id="sym-1080641"></a>

## FPropertyHandleMap::AddItemWithKey

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 838 · prototype

```
int32 FPropertyHandleMap::AddItemWithKey(const FString & Value)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080303)

<a id="sym-1080642"></a>

## FPropertyHandleFieldPath::FPropertyHandleFieldPath

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 844 · prototype

```
FPropertyHandleFieldPath::FPropertyHandleFieldPath(TSharedRef<FPropertyNode> PropertyNode,FNotifyHook * NotifyHook,TSharedPtr<IPropertyUtilities> PropertyUtilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1080643"></a>

## FPropertyHandleFieldPath::Supports

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 845 · prototype

```
bool FPropertyHandleFieldPath::Supports(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080304)

<a id="sym-1080644"></a>

## FPropertyHandleFieldPath::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 846 · prototype

```
FPropertyAccess::Result FPropertyHandleFieldPath::GetValue(FProperty * & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080305)

<a id="sym-1080645"></a>

## FPropertyHandleFieldPath::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 847 · prototype

```
FPropertyAccess::Result FPropertyHandleFieldPath::SetValue(FProperty * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080307)

<a id="sym-1080646"></a>

## FPropertyHandleFieldPath::GetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 848 · prototype

```
FPropertyAccess::Result FPropertyHandleFieldPath::GetValue(const FProperty * & OutValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080306)

<a id="sym-1080647"></a>

## FPropertyHandleFieldPath::SetValue

Source/Editor/PropertyEditor/Private/PropertyHandleImpl.h, строка 849 · prototype

```
FPropertyAccess::Result FPropertyHandleFieldPath::SetValue(const FProperty * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080308)

<a id="sym-1080648"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::FPropertyNodePolicyImpl

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 51 · function

```
PropertyEditorPolicy::FPropertyNodePolicyImpl::FPropertyNodePolicyImpl()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1080649"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::~FPropertyNodePolicyImpl

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 52 · function

```
PropertyEditorPolicy::FPropertyNodePolicyImpl::~FPropertyNodePolicyImpl()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1080650"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::GetArchetype

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 54 · function

```
UObject * PropertyEditorPolicy::FPropertyNodePolicyImpl::GetArchetype(const UObject * Object) const
```

AST · строки 54–65

```
56 Перебор — for (const IArchetypePolicy* ArchetypePolicy : ArchetypePolicies)
58   Если (UObject* Archetype = ArchetypePolicy->GetArchetypeForObject(Object))
60     Возвращает Archetype
64 Возвращает nullptr
```

<a id="sym-1080651"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::CanEditProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 67 · function

```
bool PropertyEditorPolicy::FPropertyNodePolicyImpl::CanEditProperty(const FEditPropertyChain & PropertyChain,const UObject * Object) const
```

AST · строки 67–78

```
69 Перебор — for (const IEditConstPolicy* EditConstPolicy : EditConstPolicies)
71   Если (!EditConstPolicy->CanEditProperty(PropertyChain, Object))
73     Возвращает false
77 Возвращает true
```

<a id="sym-1080652"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::CanEditProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 80 · function

```
bool PropertyEditorPolicy::FPropertyNodePolicyImpl::CanEditProperty(const FProperty * Property,const UObject * Object) const
```

AST · строки 80–91

```
82 Перебор — for (const IEditConstPolicy* EditConstPolicy : EditConstPolicies)
84   Если (!EditConstPolicy->CanEditProperty(Property, Object))
86     Возвращает false
90 Возвращает true
```

<a id="sym-1080653"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::RegisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 93 · function

```
void PropertyEditorPolicy::FPropertyNodePolicyImpl::RegisterArchetypePolicy(IArchetypePolicy * ArchetypePolicy)
```

AST · строки 93–98

```
95 Вызывает check(!ArchetypePolicies.Contains(ArchetypePolicy))
96 Вызывает ArchetypePolicies.Add(ArchetypePolicy)
97 Операция — PolicyEpoch++
```

<a id="sym-1080654"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::UnregisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 100 · function

```
void PropertyEditorPolicy::FPropertyNodePolicyImpl::UnregisterArchetypePolicy(IArchetypePolicy * ArchetypePolicy)
```

AST · строки 100–105

```
102 Вызывает check(ArchetypePolicies.Contains(ArchetypePolicy))
103 Вызывает ArchetypePolicies.Remove(ArchetypePolicy)
104 Операция — PolicyEpoch++
```

<a id="sym-1080655"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::RegisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 107 · function

```
void PropertyEditorPolicy::FPropertyNodePolicyImpl::RegisterEditConstPolicy(IEditConstPolicy * EditConstPolicy)
```

AST · строки 107–112

```
109 Вызывает check(!EditConstPolicies.Contains(EditConstPolicy))
110 Вызывает EditConstPolicies.Add(EditConstPolicy)
111 Операция — PolicyEpoch++
```

<a id="sym-1080656"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::UnregisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 114 · function

```
void PropertyEditorPolicy::FPropertyNodePolicyImpl::UnregisterEditConstPolicy(IEditConstPolicy * EditConstPolicy)
```

AST · строки 114–119

```
116 Вызывает check(EditConstPolicies.Contains(EditConstPolicy))
117 Вызывает EditConstPolicies.Remove(EditConstPolicy)
118 Операция — PolicyEpoch++
```

<a id="sym-1080657"></a>

## PropertyEditorPolicy::FPropertyNodePolicyImpl::GetPolicyEpoch

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 121 · function

```
int32 PropertyEditorPolicy::FPropertyNodePolicyImpl::GetPolicyEpoch() const
```

AST · строки 121–124

```
123 Возвращает PolicyEpoch
```

<a id="sym-1080658"></a>

## PropertyEditorPolicy::Get

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 131 · function

```
FPropertyNodePolicyImpl & PropertyEditorPolicy::Get()
```

Границы Ctags · строки 131–135

```
133 Объявляет — static FPropertyNodePolicyImpl Policy;
134 Возвращает Policy
```

<a id="sym-1080659"></a>

## FPropertyNode::RegisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 137 · function

```
void FPropertyNode::RegisterArchetypePolicy(PropertyEditorPolicy::IArchetypePolicy * ArchetypePolicy)
```

AST · строки 137–140

```
139 Вызывает PropertyEditorPolicy::Get().RegisterArchetypePolicy(ArchetypePolicy)
```

<a id="sym-1080660"></a>

## FPropertyNode::UnregisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 142 · function

```
void FPropertyNode::UnregisterArchetypePolicy(PropertyEditorPolicy::IArchetypePolicy * ArchetypePolicy)
```

AST · строки 142–145

```
144 Вызывает PropertyEditorPolicy::Get().UnregisterArchetypePolicy(ArchetypePolicy)
```

<a id="sym-1080661"></a>

## FPropertyNode::RegisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 147 · function

```
void FPropertyNode::RegisterEditConstPolicy(PropertyEditorPolicy::IEditConstPolicy * EditConstPolicy)
```

AST · строки 147–150

```
149 Вызывает PropertyEditorPolicy::Get().RegisterEditConstPolicy(EditConstPolicy)
```

<a id="sym-1080662"></a>

## FPropertyNode::UnregisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 152 · function

```
void FPropertyNode::UnregisterEditConstPolicy(PropertyEditorPolicy::IEditConstPolicy * EditConstPolicy)
```

AST · строки 152–155

```
154 Вызывает PropertyEditorPolicy::Get().UnregisterEditConstPolicy(EditConstPolicy)
```

<a id="sym-1080663"></a>

## FPropertyNode::GetArchetype

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 157 · function

```
UObject * FPropertyNode::GetArchetype(const UObject * Object)
```

AST · строки 157–160

```
159 Возвращает Object ? FObjectArchetypeHelper::GetArchetype(Object, &PropertyEditorPolicy::Get()) : nullptr
```

<a id="sym-1080664"></a>

## FPropertyNode::IsPropertyEditConst

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 162 · function

```
bool FPropertyNode::IsPropertyEditConst(const FEditPropertyChain & PropertyChain,UObject * Object)
```

AST · строки 162–165

```
164 Возвращает !PropertyEditorPolicy::Get().CanEditProperty(PropertyChain, Object)
```

<a id="sym-1080665"></a>

## FPropertyNode::IsPropertyEditConst

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 167 · function

```
bool FPropertyNode::IsPropertyEditConst(const FProperty * Property,UObject * Object)
```

AST · строки 167–170

```
169 Возвращает !PropertyEditorPolicy::Get().CanEditProperty(Property, Object)
```

<a id="sym-1080666"></a>

## FPropertySettings::Get

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 174 · function

```
FPropertySettings & FPropertySettings::Get()
```

Границы Ctags · строки 174–179

```
176 Объявляет — static FPropertySettings Settings;
178 Возвращает Settings
```

<a id="sym-1080667"></a>

## FPropertySettings::FPropertySettings

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 181 · function

```
FPropertySettings::FPropertySettings()
```

AST · строки 181–189

```
182 Инициализирует — : bShowFriendlyPropertyNames( true ) , bExpandDistributions( false ) , bShowHiddenProperties(false)
186 Вызывает GConfig->GetBool(TEXT("PropertySettings"), TEXT("ShowHiddenProperties"), bShowHiddenProperties, GEditorPerProjectIni)
187 Вызывает GConfig->GetBool(TEXT("PropertySettings"), TEXT("ShowFriendlyPropertyNames"), bShowFriendlyPropertyNames, GEditorPerProjectIni)
188 Вызывает GConfig->GetBool(TEXT("PropertySettings"), TEXT("ExpandDistributions"), bExpandDistributions, GEditorPerProjectIni)
```

<a id="sym-1080668"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 191 · prototype

```
DEFINE_LOG_CATEGORY(LogPropertyNode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1080669"></a>

## NotifyFindObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 193 · function

```
FObjectPropertyNode * NotifyFindObjectItemParent(FPropertyNode * InNode)
```

AST · строки 193–203

```
195 Объявляет — FObjectPropertyNode* Result = NULL;
196 Вызывает check(InNode)
197 Объявляет — FPropertyNode* ParentNode = InNode->GetParentNode();
198 Если (ParentNode)
200   Записывает в Result значение ParentNode->FindObjectItemParent()
202 Возвращает Result
```

<a id="sym-1080670"></a>

## FPropertyNode::FPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 205 · function

```
FPropertyNode::FPropertyNode()
```

AST · строки 205–222

```
206 Инициализирует — : Property(nullptr) , ArrayOffset(0) , ArrayIndex(-1) , MaxChildDepthAllowed(FPropertyNodeConstants::NoDepthRestrictions) , PropertyNodeFlags (EPropertyNodeFlags::NoFlags) , bRebuildChildrenRequested( false ) , bChildrenRebuilt(false) , bIgnoreInstancedReference(false) , PropertyPath(TEXT("")) , bIsEditConst(false) , bUpdateEditConstState(true) , UpdateEditConstStateEpoch(0) , bDiffersFromDefault(false) , bUpdateDiffersFromDefault(true) , UpdateDiffersFromDefaultEpoch(0)
221 Пустое тело функции.
```

<a id="sym-1080671"></a>

## FPropertyNode::~FPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 224 · function

```
FPropertyNode::~FPropertyNode()
```

Передаёт управление DestroyTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает DestroyTree()
```

<a id="sym-1080672"></a>

## FPropertyNode::InitNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 229 · function

```
void FPropertyNode::InitNode(const FPropertyNodeInitParams & InitParams)
```

AST · строки 229–441

```
232 Вызывает DestroyTree(/*bInDestroySelf*/false)
235 Вызывает check(InitParams.ParentNode.Get() != this)
236 Записывает в ParentNodeWeakPtr значение InitParams.ParentNode
239 Записывает в Property значение InitParams.Property
240 Записывает в ArrayOffset значение InitParams.ArrayOffset
241 Записывает в ArrayIndex значение InitParams.ArrayIndex
243 Объявляет — bool bIsSparse = InitParams.IsSparseProperty == FPropertyNodeInitParams::EIsSparseDataProperty::True;
245 Объявляет — TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
246 Если (ParentNode.IsValid() && InitParams.IsSparseProperty == FPropertyNodeInitParams::EIsSparseDataProperty::Inherit)
249   Записывает в MaxChildDepthAllowed значение ParentNode->MaxChildDepthAllowed
251   Если (MaxChildDepthAllowed > 0)
253     Операция — --MaxChildDepthAllowed
257   Записывает в bIsSparse значение bIsSparse || ParentNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData)
261 Объявляет — static const FName Name_AdvancedClassDisplay("AdvancedClassDisplay");
262 Объявляет — bool bAdvanced = Property.IsValid() ? ( Property->HasAnyPropertyFlags(CPF_AdvancedDisplay) || ( !Property->HasAnyPropertyFlags( CPF_SimpleDisplay ) && Property->GetOwnerClass() && Property->GetOwnerClass()->GetBoolMetaData(Name_AdvancedClassDisplay) ) ) : false;
264 Записывает в PropertyNodeFlags значение EPropertyNodeFlags::NoFlags
265 Вызывает SetNodeFlags(EPropertyNodeFlags::IsSparseClassData, bIsSparse)
267 Объявляет — static const FName Name_ShouldShowInViewport("ShouldShowInViewport");
268 Объявляет — bool bShouldShowInViewport = Property.IsValid() ? Property->GetBoolMetaData(Name_ShouldShowInViewport) : false;
269 Вызывает SetNodeFlags(EPropertyNodeFlags::ShouldShowInViewport, bShouldShowInViewport)
272 Если (ParentNode)
274   Если (ParentNode->HasNodeFlags(EPropertyNodeFlags::ShowCategories))
276     Вызывает SetNodeFlags(EPropertyNodeFlags::ShowCategories, true)
278   Иначе
280     Вызывает SetNodeFlags(EPropertyNodeFlags::ShowCategories, false)
284   Вызывает SetNodeFlags(EPropertyNodeFlags::IsAdvanced, ParentNode->HasNodeFlags(EPropertyNodeFlags::IsAdvanced) || bAdvanced )
286   Вызывает SetNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects, ParentNode->HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects))
288 Иначе
290   Вызывает SetNodeFlags(EPropertyNodeFlags::ShowCategories, InitParams.bCreateCategoryNodes )
291   Вызывает SetNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects, InitParams.bResolveInstanceDataObjects )
294 Вызывает SetNodeFlags(EPropertyNodeFlags::ShouldShowHiddenProperties, InitParams.bForceHiddenPropertyVisibility)
295 Вызывает SetNodeFlags(EPropertyNodeFlags::ShouldShowDisableEditOnInstance, InitParams.bCreateDisableEditOnInstanceNodes)
299 Вызывает InitBeforeNodeFlags()
301 Объявляет — bool bIsEditInlineNew = false;
302 Объявляет — bool bShowInnerObjectProperties = false;
303 Объявляет — const FProperty* MyProperty = Property.Get();
304 Если (MyProperty == nullptr)
307   Вызывает SetNodeFlags(EPropertyNodeFlags::SingleSelectOnly | EPropertyNodeFlags::EditInlineNew | EPropertyNodeFlags::ShowInnerObjectProperties, false)
309 Иначе
311   Объявляет — const bool GotReadAddresses = GetReadAddressUncached( *this, false, nullptr, false );
312   Объявляет — const bool bSingleSelectOnly = GetReadAddressUncached( *this, true, nullptr);
313   Вызывает SetNodeFlags(EPropertyNodeFlags::SingleSelectOnly, bSingleSelectOnly)
315   Объявляет — const FProperty* OwnerProperty = MyProperty->GetOwnerProperty();
317   Объявляет — const bool bIsObjectOrInterface = CastField<FObjectPropertyBase>(MyProperty) || CastField<FInterfaceProperty>(MyProperty);
318   Объявляет — bool bIsInsideContainer = CastField<FArrayProperty>(OwnerProperty) || CastField<FSetProperty>(OwnerProperty) || CastField<FMapProperty>(OwnerProperty) || CastField<FOptionalProperty>(OwnerProperty);
321   Если (const FMapProperty* MapProperty = CastField<FMapProperty>(OwnerProperty))
323     Объявляет — const FObjectPropertyBase* KeyObjectProperty = CastField<FObjectPropertyBase>(MapProperty->GetKeyProperty());
325     Если (KeyObjectProperty && KeyObjectProperty->PropertyClass && !KeyObjectProperty->PropertyClass->HasAnyClassFlags(EClassFlags::CLASS_EditInlineNew))
327       Записывает в bIsInsideContainer значение false
333   Объявляет — static const FName Name_EditInline("EditInline");
334   Объявляет — static const FName Name_ShowInnerProperties("ShowInnerProperties");
335   Объявляет — static const FName Name_NoEditInline("NoEditInline");
338   Записывает в bIsEditInlineNew значение GotReadAddresses && bIsObjectOrInterface && !MyProperty->HasMetaData(Name_NoEditInline) && (MyProperty->HasMetaData(Name_EditInline) || (bIsInsideContainer && OwnerProperty->HasMetaData(Name_EditInline)))
340   Записывает в bShowInnerObjectProperties значение bIsObjectOrInterface && MyProperty->HasMetaData(Name_ShowInnerProperties)
342   Если (bIsEditInlineNew)
344     Вызывает SetNodeFlags(EPropertyNodeFlags::EditInlineNew, true)
346   Иначе
346     Если (bShowInnerObjectProperties)
348       Вызывает SetNodeFlags(EPropertyNodeFlags::ShowInnerObjectProperties, true)
352   Объявляет — static const FName Name_MaxPropertyDepth("MaxPropertyDepth");
353   Если (Property->HasMetaData(Name_MaxPropertyDepth))
355     Объявляет — int32 NewMaxChildDepthAllowed = Property->GetIntMetaData(Name_MaxPropertyDepth);
357     Если (NewMaxChildDepthAllowed > 0)
360       Если (MaxChildDepthAllowed >= 0)
362         Записывает в MaxChildDepthAllowed значение FMath::Min(MaxChildDepthAllowed, NewMaxChildDepthAllowed)
364       Иначе
367         Записывает в MaxChildDepthAllowed значение NewMaxChildDepthAllowed
372   Объявляет — const FString& EditConditionString = MyProperty->GetMetaData(TEXT("EditCondition"));
375   Объявляет — const bool bIsStaticArrayParent = MyProperty->ArrayDim > 1 && GetArrayIndex() != -1;
376   Если (!EditConditionString.IsEmpty() && !bIsStaticArrayParent)
378     Записывает в EditConditionExpression значение EditConditionParser.Parse(EditConditionString)
379     Если (EditConditionExpression.IsValid())
381       Записывает в EditConditionContext значение MakeShareable(new FEditConditionContext(*this))
385   Объявляет — bool bRequiresValidation = bIsEditInlineNew || bShowInnerObjectProperties;
388   Обновляет bRequiresValidation операцией |= с MyProperty->IsA<FArrayProperty>() || MyProperty->IsA<FSetProperty>() || MyProperty->IsA<FMapProperty>() || MyProperty->IsA<FOptionalProperty>()
391   Обновляет bRequiresValidation операцией |= с (GetParentNode() && GetParentNode()->HasNodeFlags(EPropertyNodeFlags::RequiresValidation))
394   Объявляет — const FComplexPropertyNode* ComplexParent = GetParentNode() ? GetParentNode()->AsComplexNode() : nullptr;
395   Обновляет bRequiresValidation операцией |= с ComplexParent && ComplexParent->GetPropertyType() == FComplexPropertyNode::EPT_StandaloneStructure
397   Обновляет bRequiresValidation операцией |= с HasNodeFlags(EPropertyNodeFlags::SupportsDynamicInstancing)
399   Вызывает SetNodeFlags( EPropertyNodeFlags::RequiresValidation, bRequiresValidation )
401   Объявляет — UEnum* Enum = nullptr;
402   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(MyProperty))
404     Если (ByteProperty->IsEnum())
406       Записывает в Enum значение ByteProperty->Enum
409   Иначе
409     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(MyProperty))
411       Записывает в Enum значение EnumProperty->GetEnum()
414   Если (Enum && FEnumValuePermissionList::Get().HasFiltering(Enum))
416     Объявляет — TSharedRef<FPropertyRestriction> Restriction = MakeShared<FPropertyRestriction>(FText::FromString(TEXT("Not available")));
418     Цикл — for (int32 Index = 0; Index < Enum->NumEnums(); ++Index)
420       Объявляет — const FString NameString = Enum->GetNameStringByIndex(Index);
422       Если (!FEnumValuePermissionList::Get().DoesEnumValuePassFilter(Enum, FName(NameString)))
424         Вызывает Restriction->AddHiddenValue(NameString)
425         Вызывает Restriction->AddDisabledValue(NameString)
429     Вызывает AddRestriction(MoveTemp(Restriction))
433 Вызывает InitExpansionFlags()
435 Если (InitParams.bAllowChildren)
437   Вызывает RebuildChildren()
440 Записывает в PropertyPath значение FPropertyNode::CreatePropertyPath(this->AsShared())->ToString()
```

<a id="sym-1080673"></a>

## FPropertyNodeUtils::GetExpandedItems

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 445 · function

```
void FPropertyNodeUtils::GetExpandedItems(const TSharedPtr<FPropertyNode> & InPropertyNode,FStringPrefixTree & OutExpandedItems)
```

AST · строки 445–461

```
447 Если (InPropertyNode->HasNodeFlags(EPropertyNodeFlags::Expanded))
449   Объявляет — constexpr bool bWithArrayIndex = true;
450   Объявляет — FString Path;
451   Вызывает Path.Empty(128)
452   Вызывает InPropertyNode->GetQualifiedName(Path, bWithArrayIndex)
454   Вызывает OutExpandedItems.Insert(Path)
457 Цикл — for (int32 ChildIndex = 0; ChildIndex < InPropertyNode->GetNumChildNodes(); ++ChildIndex)
459   Вызывает GetExpandedItems(InPropertyNode->GetChildNode(ChildIndex), OutExpandedItems)
```

<a id="sym-1080674"></a>

## FPropertyNodeUtils::SetExpandedItems

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 463 · function

```
void FPropertyNodeUtils::SetExpandedItems(const TSharedPtr<FPropertyNode> & InPropertyNode,const FStringPrefixTree & InExpandedItems)
```

AST · строки 463–482

```
465 Объявляет — constexpr bool bWithArrayIndex = true;
466 Объявляет — FString Path;
467 Вызывает Path.Empty(128)
468 Вызывает InPropertyNode->GetQualifiedName(Path, bWithArrayIndex)
470 Если (InExpandedItems.Contains(Path))
472   Вызывает InPropertyNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
475 Если (InExpandedItems.AnyStartsWith(Path))
477   Цикл — for (int32 NodeIndex = 0; NodeIndex < InPropertyNode->GetNumChildNodes(); ++NodeIndex)
479     Вызывает SetExpandedItems(InPropertyNode->GetChildNode(NodeIndex), InExpandedItems)
```

<a id="sym-1080675"></a>

## FPropertyNode::RebuildChildren

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 488 · function

```
void FPropertyNode::RebuildChildren()
```

AST · строки 488–520

```
490 Вызывает CachedReadAddresses.Reset()
492 Объявляет — FStringPrefixTree ExpandedPropertyItemSet;
493 Объявляет — const TSharedRef<FPropertyNode> ThisAsSharedRef = AsShared();
494 Вызывает FPropertyNodeUtils::GetExpandedItems(ThisAsSharedRef, ExpandedPropertyItemSet)
496 Объявляет — constexpr bool bDestroySelf = false;
497 Вызывает DestroyTree(bDestroySelf)
499 Если (MaxChildDepthAllowed != 0)
504   Если (HasNodeFlags(EPropertyNodeFlags::CanBeExpanded) && (ChildNodes.Num() == 0))
506     Вызывает InitChildNodes()
507     Если (ExpandedPropertyItemSet.Size() > 0)
509       Вызывает FPropertyNodeUtils::SetExpandedItems(ThisAsSharedRef, ExpandedPropertyItemSet)
515 Записывает в bRebuildChildrenRequested значение false
516 Записывает в bChildrenRebuilt значение true
519 Вызывает OnRebuildChildrenEvent.Broadcast()
```

<a id="sym-1080676"></a>

## FPropertyNode::AddChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 522 · function

```
void FPropertyNode::AddChildNode(TSharedPtr<FPropertyNode> InNode)
```

Передаёт управление ChildNodes.Add с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает ChildNodes.Add(InNode)
```

<a id="sym-1080677"></a>

## FPropertyNode::RemoveAllChildNodes

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 527 · function

```
void FPropertyNode::RemoveAllChildNodes()
```

Передаёт управление DestroyTree с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает DestroyTree(false)
```

<a id="sym-1080678"></a>

## FPropertyNode::ClearCachedReadAddresses

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 532 · function

```
void FPropertyNode::ClearCachedReadAddresses(bool bRecursive)
```

AST · строки 532–543

```
534 Вызывает CachedReadAddresses.Reset()
536 Если ( bRecursive )
538   Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex )
540     Вызывает ChildNodes[ChildIndex]->ClearCachedReadAddresses( bRecursive )
```

<a id="sym-1080679"></a>

## FPropertyNode::FindComplexParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 546 · function

```
FComplexPropertyNode * FPropertyNode::FindComplexParent()
```

AST · строки 546–567

```
548 Объявляет — FPropertyNode* Cur = this;
549 Объявляет — FComplexPropertyNode* Found = NULL;
551 Цикл с условием — while( true )
553   Записывает в Found значение Cur->AsComplexNode()
554   Если ( Found )
556     Выходит из ближайшего цикла или switch — break;
558   Записывает в Cur значение Cur->GetParentNode()
559   Если ( !Cur )
562     Выходит из ближайшего цикла или switch — break;
566 Возвращает Found
```

<a id="sym-1080680"></a>

## FPropertyNode::FindComplexParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 571 · function

```
const FComplexPropertyNode * FPropertyNode::FindComplexParent() const
```

AST · строки 571–593

```
573 Объявляет — const FPropertyNode* Cur = this;
574 Объявляет — const FComplexPropertyNode* Found = NULL;
576 Цикл с условием — while( true )
578   Записывает в Found значение Cur->AsComplexNode()
579   Если ( Found )
581     Выходит из ближайшего цикла или switch — break;
583   Записывает в Cur значение Cur->GetParentNode()
584   Если ( !Cur )
587     Выходит из ближайшего цикла или switch — break;
592 Возвращает Found
```

<a id="sym-1080681"></a>

## FPropertyNode::FindObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 595 · function

```
class:FObjectPropertyNode * FPropertyNode::FindObjectItemParent()
```

AST · строки 595–612

```
597 Объявляет — FComplexPropertyNode* ComplexParent = FindComplexParent();
598 Если (!ComplexParent)
600   Возвращает nullptr
603 Если (FObjectPropertyNode* ObjectNode = ComplexParent->AsObjectNode())
605   Возвращает ObjectNode
607 Иначе
607   Если (FPropertyNode* ParentNodePtr = ComplexParent->GetParentNode())
609     Возвращает ParentNodePtr->FindObjectItemParent()
611 Возвращает nullptr
```

<a id="sym-1080682"></a>

## FPropertyNode::FindObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 614 · function

```
const class FObjectPropertyNode * FPropertyNode::FindObjectItemParent() const
```

AST · строки 614–631

```
616 Объявляет — const FComplexPropertyNode* ComplexParent = FindComplexParent();
617 Если (!ComplexParent)
619   Возвращает nullptr
622 Если (const FObjectPropertyNode* ObjectNode = ComplexParent->AsObjectNode())
624   Возвращает ObjectNode
626 Иначе
626   Если (const FPropertyNode* ParentNodePtr = ComplexParent->GetParentNode())
628     Возвращает ParentNodePtr->FindObjectItemParent()
630 Возвращает nullptr
```

<a id="sym-1080683"></a>

## FPropertyNode::FindStructureItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 633 · function

```
FStructurePropertyNode * FPropertyNode::FindStructureItemParent()
```

AST · строки 633–647

```
635 Объявляет — FComplexPropertyNode* ComplexParent = FindComplexParent();
636 Если (!ComplexParent)
638   Возвращает nullptr
641 Если (FStructurePropertyNode* StructureNode = ComplexParent->AsStructureNode())
643   Возвращает StructureNode
646 Возвращает nullptr
```

<a id="sym-1080684"></a>

## FPropertyNode::FindStructureItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 649 · function

```
const FStructurePropertyNode * FPropertyNode::FindStructureItemParent() const
```

AST · строки 649–663

```
651 Объявляет — const FComplexPropertyNode* ComplexParent = FindComplexParent();
652 Если (!ComplexParent)
654   Возвращает nullptr
657 Если (const FStructurePropertyNode* StructureNode = ComplexParent->AsStructureNode())
659   Возвращает StructureNode
662 Возвращает nullptr
```

<a id="sym-1080685"></a>

## FPropertyNode::FindRootObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 668 · function

```
FObjectPropertyNode * FPropertyNode::FindRootObjectItemParent()
```

AST · строки 668–689

```
671 Объявляет — FObjectPropertyNode* TopmostObjectItem=NULL;
673 Объявляет — FObjectPropertyNode* NextObjectItem = FindObjectItemParent();
674 Цикл с условием — while ( NextObjectItem != NULL )
676   Записывает в TopmostObjectItem значение NextObjectItem
677   Объявляет — FPropertyNode* NextObjectParent = NextObjectItem->GetParentNode();
678   Если ( NextObjectParent != NULL )
680     Записывает в NextObjectItem значение NextObjectParent->FindObjectItemParent()
682   Иначе
684     Выходит из ближайшего цикла или switch — break;
688 Возвращает TopmostObjectItem
```

<a id="sym-1080686"></a>

## FPropertyNode::DoesChildPropertyRequireValidation

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 691 · function

```
bool FPropertyNode::DoesChildPropertyRequireValidation(FProperty * InChildProp)
```

AST · строки 691–695

```
693 Возвращает InChildProp != nullptr && (CastField<FObjectProperty>(InChildProp) || CastField<FStructProperty>(InChildProp) || CastField<FArrayProperty>(InChildProp) || CastField<FSetProperty>(InChildProp) || CastField<FMapProperty>(InChildProp) || CastField<FOptionalProperty>(InChildProp))
```

<a id="sym-1080687"></a>

## FPropertyNode::MarkChildrenAsRebuilt

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 697 · function

```
void FPropertyNode::MarkChildrenAsRebuilt()
```

AST · строки 697–705

```
699 Записывает в bChildrenRebuilt значение false
701 Перебор — for (const TSharedPtr<FPropertyNode>& ChildNode : ChildNodes)
703   Вызывает ChildNode->MarkChildrenAsRebuilt()
```

<a id="sym-1080688"></a>

## FPropertyNode::EnsureDataIsValid

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 714 · function

```
EPropertyDataValidationResult FPropertyNode::EnsureDataIsValid()
```

AST · строки 714–1030

```
716 Операция — using FPropertyNodeInlineArray = TArray<TSharedPtr<const FPropertyNode>, TInlineAllocator<2>>;
717 Объявляет — auto GetChildStructureNodes = [Self = this](FPropertyNodeInlineArray& OutChildStructurePropertyNodes) { for (const TSharedPtr<FPropertyNode>& ChildNode : Self->ChildNodes) { if (const FComplexPropertyNode* ComplexNode = ChildNode->AsComplexNode()) { if (ComplexNode->AsStructureNode()) { OutChildStructurePropertyNodes.Emplace(ChildNode); } } } };
731 Объявляет — bool bValidateChildren = !HasNodeFlags(EPropertyNodeFlags::SkipChildValidation);
732 Объявляет — bool bValidateChildrenKeyNodes = false;
735 Если (bChildrenRebuilt)
737   Вызывает MarkChildrenAsRebuilt()
738   Возвращает EPropertyDataValidationResult::ChildrenRebuilt
742 Если (GetParentNode() == nullptr || HasNodeFlags(EPropertyNodeFlags::RequiresValidation))
744   Вызывает CachedReadAddresses.Reset()
747   Объявляет — bool bIgnoreAllMismatch = false;
749   Обновляет bIgnoreAllMismatch операцией |= с (MaxChildDepthAllowed==0)
752   Если (Property.IsValid())
754     Объявляет — FProperty* MyProperty = Property.Get();
755     Объявляет — UStruct* OwnerStruct = MyProperty->GetOwnerStruct();
757     Если (!OwnerStruct || OwnerStruct->IsStructTrashed())
760       Возвращает EPropertyDataValidationResult::ObjectInvalid
764     Объявляет — FPropertyNodeInlineArray CachedChildStructureNodes;
765     Вызывает GetChildStructureNodes(CachedChildStructureNodes)
768     Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(MyProperty);
769     Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(MyProperty);
770     Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(MyProperty);
771     Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(MyProperty);
774     Объявляет — int32 NumContainerChildren = -1;
776     Объявляет — bool bContainersHaveEqualNum = true;
778     Объявляет — bool bContainersMatchChildNum = true;
780     Объявляет — bool bContainerHasNewItem = false;
782     Объявляет — FProperty* ContainerElementProperty = MyProperty;
784     Если (ArrayProperty)
786       Записывает в ContainerElementProperty значение ArrayProperty->Inner
788     Иначе
788       Если (SetProperty)
790         Записывает в ContainerElementProperty значение SetProperty->ElementProp
792       Иначе
792         Если (MapProperty)
795           Записывает в bValidateChildrenKeyNodes значение DoesChildPropertyRequireValidation(MapProperty->KeyProp)
797           Записывает в ContainerElementProperty значение MapProperty->ValueProp
799         Иначе
799           Если (OptionalProperty)
801             Записывает в ContainerElementProperty значение OptionalProperty->GetValueProperty()
804     Записывает в bValidateChildren значение DoesChildPropertyRequireValidation(ContainerElementProperty)
805     Перебор — for (TSharedPtr<const FPropertyNode>& ChildStructureNode : CachedChildStructureNodes)
807       Обновляет bValidateChildren операцией |= с DoesChildPropertyRequireValidation(ChildStructureNode->Property.Get())
811     Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(MyProperty);
814     Объявляет — bool bObjectPropertyNull = true;
817     Объявляет — bool bIgnoreChangingChildren = !( HasNodeFlags(EPropertyNodeFlags::EditInlineNew) || HasNodeFlags(EPropertyNodeFlags::ShowInnerObjectProperties) || HasNodeFlags(EPropertyNodeFlags::DynamicInstance) );
824     Объявляет — bool bIgnoreStaticArray = (Property->ArrayDim > 1) && (ArrayIndex == -1);
827     Если (bIgnoreChangingChildren || bIgnoreStaticArray || HasNodeFlags(EPropertyNodeFlags::NoChildrenDueToCircularReference))
830       Записывает в ObjectProperty значение nullptr
833     Объявляет — FReadAddressList ReadAddresses;
834     Объявляет — const bool bSuccess = GetReadAddress( ReadAddresses );
836     Если (!bSuccess)
838       Вызывает UE_LOGF( LogPropertyNode, Verbose, "Object is invalid %ls", *Property->GetName() )
839       Возвращает EPropertyDataValidationResult::ObjectInvalid
843     Объявляет — bool bShowInnerObjectPropertiesObjectChanged = false;
846     Цикл — for (int32 Scan = 0; Scan < ReadAddresses.Num(); ++Scan)
848       Объявляет — uint8* Addr = ReadAddresses.GetAddress(Scan);
850       Если (Addr==NULL)
852         Вызывает UE_LOGF( LogPropertyNode, Verbose, "Object is invalid %ls", *Property->GetName() )
853         Возвращает EPropertyDataValidationResult::ObjectInvalid
856       Если ( ArrayProperty && !bIgnoreAllMismatch)
859         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Addr);
860         Объявляет — int32 ArrayNum = ArrayHelper.Num();
862         Если (NumContainerChildren == -1)
864           Записывает в NumContainerChildren значение ArrayNum
866         Записывает в bContainerHasNewItem значение GetNumChildNodes() < ArrayNum
868         Записывает в bContainersHaveEqualNum значение bContainersHaveEqualNum && (NumContainerChildren == ArrayNum)
870         Записывает в bContainersMatchChildNum значение bContainersMatchChildNum && (GetNumChildNodes() == ArrayNum)
873       Если (SetProperty && !bIgnoreAllMismatch)
876         Объявляет — int32 SetNum = FScriptSetHelper::Num(Addr);
878         Если (NumContainerChildren == -1)
880           Записывает в NumContainerChildren значение SetNum
883         Записывает в bContainerHasNewItem значение GetNumChildNodes() < SetNum
884         Записывает в bContainersHaveEqualNum значение bContainersHaveEqualNum && (NumContainerChildren == SetNum)
885         Записывает в bContainersMatchChildNum значение bContainersMatchChildNum && (GetNumChildNodes() == SetNum)
888       Если (MapProperty && !bIgnoreAllMismatch)
890         Объявляет — FScriptMapHelper MapHelper(MapProperty, Addr);
891         Объявляет — int32 MapNum = MapHelper.Num();
893         Если (NumContainerChildren == -1)
895           Записывает в NumContainerChildren значение MapNum
898         Записывает в bContainerHasNewItem значение GetNumChildNodes() < MapNum
899         Записывает в bContainersHaveEqualNum значение bContainersHaveEqualNum && (NumContainerChildren == MapNum)
900         Записывает в bContainersMatchChildNum значение bContainersMatchChildNum && (GetNumChildNodes() == MapNum)
903       Если (ObjectProperty && !bIgnoreAllMismatch)
905         Объявляет — UObject* Obj = ObjectProperty->GetObjectPropertyValue(Addr);
906         Если (HasNodeFlags(EPropertyNodeFlags::ResolveInstanceDataObjects))
908           Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
909           Если (UObject* Found = Repository.FindInstanceDataObject(Obj))
911             Записывает в Obj значение Found
914         Если (IsValid(Obj))
916           Если (!bShowInnerObjectPropertiesObjectChanged && HasNodeFlags(EPropertyNodeFlags::DynamicInstance|EPropertyNodeFlags::ShowInnerObjectProperties|EPropertyNodeFlags::EditInlineNew) && ChildNodes.Num() == 1)
920             Объявляет — bool bChildObjectFound = false;
921             Объявляет — FObjectPropertyNode* ChildObjectNode = ChildNodes[0]->AsObjectNode();
922             Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ChildObjectNode->GetNumObjects(); ++ObjectIndex)
924               Если (Obj == ChildObjectNode->GetUObject(ObjectIndex))
926                 Записывает в bChildObjectFound значение true
927                 Выходит из ближайшего цикла или switch — break;
930             Записывает в bShowInnerObjectPropertiesObjectChanged значение !bChildObjectFound
934         Если (Obj != nullptr)
936           Записывает в bObjectPropertyNull значение false
937           Выходит из ближайшего цикла или switch — break;
941       Если (OptionalProperty && !bIgnoreAllMismatch)
943         Объявляет — uint32 bIsSet = OptionalProperty->IsSet(Addr);
945         Записывает в bContainerHasNewItem значение bIsSet != GetNumChildNodes()
952     Если (CachedChildStructureNodes.IsEmpty() && bContainersHaveEqualNum && !bContainersMatchChildNum)
954       Вызывает RebuildChildren()
956       Если ( bContainerHasNewItem && ChildNodes.Num() )
958         Объявляет — TSharedPtr<FPropertyNode> LastChildNode = ChildNodes.Last();
960         Если ( LastChildNode->GetNumChildNodes() > 0 && LastChildNode->GetNumChildNodes() < 10 )
963           Вызывает LastChildNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
967       Возвращает EPropertyDataValidationResult::ArraySizeChanged
971     Если (CachedChildStructureNodes.IsEmpty() && bShowInnerObjectPropertiesObjectChanged)
973       Вызывает RebuildChildren()
974       Возвращает EPropertyDataValidationResult::EditInlineNewValueChanged
977     Объявляет — const bool bHasChildren = (GetNumChildNodes() > 0);
980     Если (!HasNodeFlags(EPropertyNodeFlags::ShowInnerObjectProperties) && ObjectProperty != nullptr && ((!bObjectPropertyNull && !bHasChildren) || (bObjectPropertyNull && bHasChildren)))
984       Вызывает RebuildChildren()
985       Возвращает EPropertyDataValidationResult::PropertiesChanged
990 Если ( bRebuildChildrenRequested )
992   Вызывает RebuildChildren()
994   Возвращает HasNodeFlags(EPropertyNodeFlags::ShowInnerObjectProperties) || (HasNodeFlags(EPropertyNodeFlags::EditInlineNew) && !IsEditConst()) ? EPropertyDataValidationResult::EditInlineNewValueChanged : EPropertyDataValidationResult::PropertiesChanged
997 Объявляет — EPropertyDataValidationResult FinalResult = EPropertyDataValidationResult::DataValid;
1000 Если (bValidateChildren || bValidateChildrenKeyNodes)
1002   Цикл — for (int32 Scan = 0; Scan < ChildNodes.Num(); ++Scan)
1004     Объявляет — TSharedPtr<FPropertyNode>& ChildNode = ChildNodes[Scan];
1005     Вызывает check(ChildNode.IsValid())
1007     Если (bValidateChildren)
1009       Объявляет — EPropertyDataValidationResult ChildDataResult = ChildNode->EnsureDataIsValid();
1010       Если (FinalResult == EPropertyDataValidationResult::DataValid && ChildDataResult != EPropertyDataValidationResult::DataValid)
1012         Записывает в FinalResult значение ChildDataResult
1017     Объявляет — TSharedPtr<FPropertyNode>& ChildKeyNode = ChildNode->GetPropertyKeyNode();
1018     Если (bValidateChildrenKeyNodes && ChildKeyNode.IsValid())
1020       Объявляет — EPropertyDataValidationResult ChildDataResult = ChildKeyNode->EnsureDataIsValid();
1021       Если (FinalResult == EPropertyDataValidationResult::DataValid && ChildDataResult != EPropertyDataValidationResult::DataValid)
1023         Записывает в FinalResult значение ChildDataResult
1029 Возвращает FinalResult
```

<a id="sym-1080689"></a>

## FPropertyNode::EnsureDataIsValid::__anonff00593c0102

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 718 · function

```
FPropertyNode::EnsureDataIsValid::__anonff00593c0102(FPropertyNodeInlineArray& OutChildStructurePropertyNodes)
```

Лямбда AST · строки 718–729

```
717 Захват лямбды — [Self = this]
719 Перебор — for (const TSharedPtr<FPropertyNode>& ChildNode : Self->ChildNodes)
721   Если (const FComplexPropertyNode* ComplexNode = ChildNode->AsComplexNode())
723     Если (ComplexNode->AsStructureNode())
725       Вызывает OutChildStructurePropertyNodes.Emplace(ChildNode)
```

<a id="sym-1080690"></a>

## FPropertyNodeEditStack::FPropertyNodeEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1032 · function

```
FPropertyNodeEditStack::FPropertyNodeEditStack(const FPropertyNode * InNode,const UObject * InObj)
```

Передаёт управление Initialize с аргументами InNode, InObj. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1035

```
1034 Вызывает Initialize(InNode, InObj)
```

<a id="sym-1080691"></a>

## FPropertyNodeEditStack::Initialize

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1037 · function

```
FPropertyAccess::Result FPropertyNodeEditStack::Initialize(const FPropertyNode * InNode,const UObject * InObj)
```

AST · строки 1037–1046

```
1039 Вызывает Cleanup()
1040 Объявляет — FPropertyAccess::Result Result = InitializeInternal(InNode, InObj);
1041 Если (Result != FPropertyAccess::Success)
1043   Вызывает Cleanup()
1045 Возвращает Result
```

<a id="sym-1080692"></a>

## FPropertyNodeEditStack::InitializeInternal

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1048 · function

```
FPropertyAccess::Result FPropertyNodeEditStack::InitializeInternal(const FPropertyNode * InNode,const UObject * InObj)
```

AST · строки 1048–1160

```
1050 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Success;
1051 Объявляет — const FPropertyNode* Parent = InNode->GetParentNode();
1052 Объявляет — const FProperty* Property = InNode->GetProperty();
1053 Если (Parent && Parent->GetProperty())
1056   Записывает в Result значение InitializeInternal(Parent, InObj)
1057   Если (Result != FPropertyAccess::Success)
1059     Возвращает Result
1063   Объявляет — const FProperty* ParentProperty = Parent->GetProperty();
1064   Если (Property == ParentProperty)
1067     Вызывает MemoryStack.Add(FMemoryFrame(Property, MemoryStack.Last().Memory + InNode->GetArrayIndex() * Property->GetElementSize()))
1069   Иначе
1069     Если (const FStructProperty* StructProp = CastField<FStructProperty>(ParentProperty))
1071       Если (Property->HasSetterOrGetter())
1075         Объявляет — FMemoryFrame PropertyFrame(Property, (uint8*)Property->AllocateAndInitializeValue());
1076         Объявляет — int32 StackIndex = MemoryStack.Add(PropertyFrame);
1077         Вызывает Property->GetValue_InContainer(MemoryStack[StackIndex - 1].Memory, PropertyFrame.Memory)
1079       Иначе
1081         Вызывает MemoryStack.Add(FMemoryFrame(Property, Property->ContainerPtrToValuePtr<uint8>(MemoryStack.Last().Memory)))
1084     Иначе
1084       Если (Property->GetOwner<FProperty>() == ParentProperty)
1086         Объявляет — uint8* ItemAddress = (uint8*)ParentProperty->GetValueAddressAtIndex_Direct(Property, (void*)MemoryStack.Last().Memory, InNode->GetArrayIndex());
1087         Если (ItemAddress)
1089           Вызывает MemoryStack.Add(FMemoryFrame(Property, ItemAddress))
1091         Иначе
1093           Возвращает FPropertyAccess::Fail
1096       Иначе
1098         Вызывает checkf(false, TEXT("Unsupported property chain: Current: %s, Parent: %s"), *Property->GetFullName(), *ParentProperty->GetFullName())
1101 Иначе
1103   Объявляет — const UObject* Object = InObj;
1104   Если (!Object)
1106     Объявляет — UObject* NodeObject = nullptr;
1107     Записывает в Result значение InNode->GetSingleObject(NodeObject)
1108     Если (Result != FPropertyAccess::Success)
1110       Возвращает Result
1112     Записывает в Object значение NodeObject
1116   Объявляет — uint8* Container = nullptr;
1117   Если (InNode->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
1119     Вызывает checkf(Object != nullptr, TEXT("No object pointer for property %s"), *GetNameSafe(Property))
1120     Записывает в Container значение (uint8*)Object->GetClass()->GetOrCreateSparseClassData()
1122   Иначе
1122     Если (Object)
1124       Записывает в Container значение (uint8*)Object
1126     Иначе
1128       Записывает в Result значение InNode->GetSingleReadAddress(Container)
1129       Если (Result != FPropertyAccess::Success)
1131         Возвращает Result
1134   Если (!Container)
1137     Возвращает FPropertyAccess::Fail
1139   Вызывает MemoryStack.Add(FMemoryFrame(nullptr, Container))
1142   Если (Property->HasSetterOrGetter())
1144     Объявляет — FMemoryFrame PropertyFrame(Property, (uint8*)Property->AllocateAndInitializeValue());
1145     Объявляет — int32 StackIndex = MemoryStack.Add(PropertyFrame);
1146     Вызывает Property->GetValue_InContainer(MemoryStack[StackIndex - 1].Memory, PropertyFrame.Memory)
1148   Иначе
1148     Если ((uint8*)Object == Container)
1150       Вызывает MemoryStack.Add(FMemoryFrame(Property, (uint8*)Property->ContainerPtrToValuePtr<uint8>(Container)))
1152     Иначе
1156       Вызывает MemoryStack.Add(FMemoryFrame(Property, Container))
1159 Возвращает Result
```

<a id="sym-1080693"></a>

## FPropertyNodeEditStack::CommitChanges

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1162 · function

```
void FPropertyNodeEditStack::CommitChanges()
```

AST · строки 1162–1173

```
1164 Цикл — for (int32 Index = MemoryStack.Num() - 1; Index > 0; --Index)
1166   Если (MemoryStack[Index].Property->HasSetterOrGetter() && MemoryStack[Index].Property != MemoryStack[Index - 1].Property)
1170     Вызывает MemoryStack[Index].Property->SetValue_InContainer(MemoryStack[Index - 1].Memory, MemoryStack[Index].Memory)
```

<a id="sym-1080694"></a>

## FPropertyNodeEditStack::Cleanup

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1175 · function

```
void FPropertyNodeEditStack::Cleanup()
```

AST · строки 1175–1187

```
1177 Цикл — for (int32 Index = MemoryStack.Num() - 1; Index > 0; --Index)
1179   Если (MemoryStack[Index].Property->HasSetterOrGetter() && MemoryStack[Index].Property != MemoryStack[Index - 1].Property)
1182     Вызывает MemoryStack[Index].Property->DestroyAndFreeValue(MemoryStack[Index].Memory)
1183     Записывает в MemoryStack[Index].Memory значение nullptr
1186 Вызывает MemoryStack.Empty()
```

<a id="sym-1080695"></a>

## FPropertyNodeEditStack::~FPropertyNodeEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1189 · function

```
FPropertyNodeEditStack::~FPropertyNodeEditStack()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1189–1192

```
1191 Вызывает Cleanup()
```

<a id="sym-1080696"></a>

## FPropertyNode::GetPropertyValueString

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1194 · function

```
FPropertyAccess::Result FPropertyNode::GetPropertyValueString(FString & OutString,const bool bAllowAlternateDisplayValue,EPropertyPortFlags PortFlags) const
```

AST · строки 1194–1248

```
1196 Объявляет — uint8* ValueAddress = nullptr;
1197 Объявляет — FPropertyAccess::Result Result = GetSingleReadAddress(ValueAddress);
1199 Если (ValueAddress != nullptr)
1201   Объявляет — const FProperty* PropertyPtr = GetProperty();
1204   Если (PropertyPtr != nullptr && GetParentNode() != nullptr)
1206     Вызывает FPropertyTextUtilities::PropertyToTextHelper(OutString, this, PropertyPtr, ValueAddress, nullptr, PortFlags)
1208     Объявляет — UEnum* Enum = nullptr;
1209     Объявляет — int64 EnumValue = 0;
1210     Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(PropertyPtr))
1212       Если (ByteProperty->Enum != nullptr)
1214         Записывает в Enum значение ByteProperty->Enum
1215         Записывает в EnumValue значение ByteProperty->GetPropertyValue(ValueAddress)
1218     Иначе
1218       Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(PropertyPtr))
1220         Записывает в Enum значение EnumProperty->GetEnum()
1221         Записывает в EnumValue значение EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(ValueAddress)
1224     Если (Enum != nullptr)
1226       Если (Enum->IsValidEnumValue(EnumValue))
1229         Записывает в OutString значение Enum->GetDisplayNameTextByValue(EnumValue).ToString()
1230         Если (!bAllowAlternateDisplayValue || OutString.Len() == 0)
1232           Записывает в OutString значение Enum->GetNameStringByValue(EnumValue)
1235       Иначе
1237         Записывает в Result значение FPropertyAccess::Fail
1241   Иначе
1243     Записывает в Result значение FPropertyAccess::Fail
1247 Возвращает Result
```

<a id="sym-1080697"></a>

## FPropertyNode::GetPropertyValueText

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1250 · function

```
FPropertyAccess::Result FPropertyNode::GetPropertyValueText(FText & OutText,const bool bAllowAlternateDisplayValue) const
```

AST · строки 1250–1307

```
1252 Объявляет — uint8* ValueAddress = nullptr;
1253 Объявляет — FPropertyAccess::Result Result = GetSingleReadAddress(ValueAddress);
1255 Если (ValueAddress != nullptr)
1257   Объявляет — const FProperty* PropertyPtr = GetProperty();
1258   Если (PropertyPtr)
1260     Если (PropertyPtr->IsA(FTextProperty::StaticClass()))
1262       Записывает в OutText значение CastField<FTextProperty>(PropertyPtr)->GetPropertyValue(ValueAddress)
1264     Иначе
1266       Объявляет — FString ExportedTextString;
1267       Вызывает FPropertyTextUtilities::PropertyToTextHelper(ExportedTextString, this, PropertyPtr, ValueAddress, nullptr, PPF_PropertyWindow)
1269       Объявляет — UEnum* Enum = nullptr;
1270       Объявляет — int64 EnumValue = 0;
1271       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(PropertyPtr))
1273         Записывает в Enum значение ByteProperty->Enum
1274         Записывает в EnumValue значение ByteProperty->GetPropertyValue(ValueAddress)
1276       Иначе
1276         Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(PropertyPtr))
1278           Записывает в Enum значение EnumProperty->GetEnum()
1279           Записывает в EnumValue значение EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(ValueAddress)
1282       Если (Enum)
1284         Если (Enum->IsValidEnumValue(EnumValue))
1287           Записывает в OutText значение Enum->GetDisplayNameTextByValue(EnumValue)
1289         Иначе
1291           Записывает в Result значение FPropertyAccess::Fail
1294       Иначе
1296         Записывает в OutText значение FText::FromString(ExportedTextString)
1300   Иначе
1302     Записывает в Result значение FPropertyAccess::Fail
1306 Возвращает Result
```

<a id="sym-1080698"></a>

## FPropertyNode::SetNodeFlags

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1314 · function

```
void FPropertyNode::SetNodeFlags(const EPropertyNodeFlags::Type InFlags,const bool InOnOff)
```

AST · строки 1314–1324

```
1316 Если (InOnOff)
1318   Обновляет PropertyNodeFlags операцией |= с InFlags
1320 Иначе
1322   Обновляет PropertyNodeFlags операцией &= с (~InFlags)
```

<a id="sym-1080699"></a>

## FPropertyNode::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1326 · function

```
bool FPropertyNode::GetChildNode(const int32 ChildArrayIndex,TSharedPtr<FPropertyNode> & OutChildNode)
```

AST · строки 1326–1340

```
1328 Записывает в OutChildNode значение nullptr
1330 Цикл — for (auto Child = ChildNodes.CreateIterator(); Child; ++Child)
1332   Если (Child->IsValid() && (*Child)->ArrayIndex == ChildArrayIndex)
1334     Записывает в OutChildNode значение *Child
1335     Возвращает true
1339 Возвращает false
```

<a id="sym-1080700"></a>

## FPropertyNode::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1342 · function

```
bool FPropertyNode::GetChildNode(const int32 ChildArrayIndex,TSharedPtr<FPropertyNode> & OutChildNode) const
```

AST · строки 1342–1356

```
1344 Записывает в OutChildNode значение nullptr
1346 Цикл — for (auto Child = ChildNodes.CreateConstIterator(); Child; ++Child)
1348   Если (Child->IsValid() && (*Child)->ArrayIndex == ChildArrayIndex)
1350     Записывает в OutChildNode значение *Child
1351     Возвращает true
1355 Возвращает false
```

<a id="sym-1080701"></a>

## FPropertyNode::FindChildPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1358 · function

```
TSharedPtr<FPropertyNode> FPropertyNode::FindChildPropertyNode(const FName InPropertyName,bool bRecurse)
```

AST · строки 1358–1400

```
1371 Объявляет — TDeque<TSharedPtr<FPropertyNode>> NodesToSearch;
1373 Объявляет — auto PushAll = [&NodesToSearch](const TArray<TSharedPtr<FPropertyNode>>& Nodes) { NodesToSearch.Reserve(NodesToSearch.Num() + Nodes.Num()); for (const TSharedPtr<FPropertyNode>& Node : Nodes) { NodesToSearch.PushLast(Node); } };
1382 Вызывает PushAll(ChildNodes)
1383 Цикл с условием — while (!NodesToSearch.IsEmpty())
1385   Объявляет — TSharedPtr<FPropertyNode> Node = NodesToSearch.First();
1386   Вызывает NodesToSearch.PopFirst()
1388   Если (Node->GetProperty() && Node->GetProperty()->GetFName() == InPropertyName)
1390     Возвращает Node
1393   Если (bRecurse)
1395     Вызывает PushAll(Node->ChildNodes)
1399 Возвращает nullptr
```

<a id="sym-1080702"></a>

## FPropertyNode::FindChildPropertyNode::__anonff00593c0202

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1374 · function

```
FPropertyNode::FindChildPropertyNode::__anonff00593c0202(const TArray<TSharedPtr<FPropertyNode>>& Nodes)
```

Лямбда AST · строки 1374–1380

```
1373 Захват лямбды — [&NodesToSearch]
1375 Вызывает NodesToSearch.Reserve(NodesToSearch.Num() + Nodes.Num())
1376 Перебор — for (const TSharedPtr<FPropertyNode>& Node : Nodes)
1378   Вызывает NodesToSearch.PushLast(Node)
```

<a id="sym-1080703"></a>

## FPropertyNode::IsPropertyConst

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1405 · function

```
bool FPropertyNode::IsPropertyConst() const
```

AST · строки 1405–1418

```
1407 Если (HasNodeFlags(EPropertyNodeFlags::IsReadOnly))
1409   Возвращает true
1412 Если (Property != nullptr)
1414   Возвращает Property->HasAllPropertyFlags(CPF_EditConst)
1417 Возвращает false
```

<a id="sym-1080704"></a>

## FPropertyNode::IsEditConst

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1421 · function

```
bool FPropertyNode::IsEditConst(const bool bIncludeEditCondition) const
```

AST · строки 1421–1530

```
1423 Если (bUpdateEditConstState || UpdateEditConstStateEpoch != PropertyEditorPolicy::Get().GetPolicyEpoch())
1425   Записывает в UpdateEditConstStateEpoch значение PropertyEditorPolicy::Get().GetPolicyEpoch()
1428   Объявляет — const FObjectPropertyNode* ObjectPropertyNode = FindObjectItemParent();
1430   Записывает в bIsEditConst значение IsPropertyConst()
1431   Если (!bIsEditConst && Property.IsValid() && ObjectPropertyNode)
1433     Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain(Property.Get());
1436     Объявляет — TSharedPtr<FPropertyNode> CurParent = ParentNodeWeakPtr.Pin();
1437     Цикл с условием — while (CurParent != nullptr)
1439       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(CurParent->GetProperty());
1440       Если (StructProperty == nullptr)
1442         Объявляет — const bool bIsContainerProperty = CastField<FArrayProperty>(CurParent->GetProperty()) || CastField<FSetProperty>(CurParent->GetProperty()) || CastField<FMapProperty>(CurParent->GetProperty()) || CastField<FOptionalProperty>(CurParent->GetProperty());
1444         Если (!bIsContainerProperty)
1446           Выходит из ближайшего цикла или switch — break;
1450       Если (CurParent->IsEditConst(bIncludeEditCondition))
1453         Записывает в bIsEditConst значение true
1455       Иначе
1455         Если (StructProperty)
1458           Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
1459           Если (ScriptStruct && ScriptStruct->StructFlags & STRUCT_CanEditChange)
1461             Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = ScriptStruct->GetCppStructOps();
1462             Вызывает check(TheCppStructOps)
1464             Объявляет — const int32 NumInstances = ObjectPropertyNode->GetInstancesNum();
1466             Объявляет — TArray<const void*> StructAddresses;
1467             Вызывает StructAddresses.Reset(NumInstances)
1469             Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
1471               Вызывает StructAddresses.Add(CurParent->GetValueAddressFromObject(ObjectPropertyNode->GetUObject(Index)))
1474             Перебор — for (const void* StructAddr : StructAddresses)
1476               Если (!TheCppStructOps->CanEditChange(*PropertyChain, StructAddr))
1478                 Записывает в bIsEditConst значение true
1479                 Выходит из ближайшего цикла или switch — break;
1485       Если (bIsEditConst)
1487         Выходит из ближайшего цикла или switch — break;
1490       Записывает в CurParent значение CurParent->ParentNodeWeakPtr.Pin()
1493     Если (!bIsEditConst)
1495       Цикл — for (TPropObjectConstIterator CurObjectIt(ObjectPropertyNode->ObjectConstIterator()); CurObjectIt; ++CurObjectIt)
1497         Объявляет — const TWeakObjectPtr<UObject> CurObject = *CurObjectIt;
1498         Если (CurObject.IsValid())
1500           Если (!PropertyEditorPolicy::Get().CanEditProperty(*PropertyChain, CurObject.Get()))
1502             Записывает в bIsEditConst значение true
1503             Выходит из ближайшего цикла или switch — break;
1506           Если (!CurObject->CanEditChange(*PropertyChain))
1509             Записывает в bIsEditConst значение true
1510             Выходит из ближайшего цикла или switch — break;
1518   Записывает в bIsEditConstWithoutCondition значение bIsEditConst
1521   Если (!bIsEditConst && HasEditCondition())
1523     Записывает в bIsEditConst значение !IsEditConditionMet()
1526   Записывает в bUpdateEditConstState значение false
1529 Возвращает bIncludeEditCondition ? bIsEditConst : bIsEditConstWithoutCondition
```

<a id="sym-1080705"></a>

## FPropertyNode::ShouldSkipSerialization

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1532 · function

```
bool FPropertyNode::ShouldSkipSerialization() const
```

AST · строки 1532–1535

```
1534 Возвращает Property != nullptr && Property->HasAnyPropertyFlags(CPF_SkipSerialization)
```

<a id="sym-1080706"></a>

## FPropertyNode::HasEditCondition

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1537 · function

```
bool FPropertyNode::HasEditCondition() const
```

Возвращает результат EditConditionExpression.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1537–1540

```
1539 Возвращает EditConditionExpression.IsValid()
```

<a id="sym-1080707"></a>

## FPropertyNode::IsEditConditionMet

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1542 · function

```
bool FPropertyNode::IsEditConditionMet() const
```

AST · строки 1542–1554

```
1544 Если (HasEditCondition())
1546   Объявляет — TValueOrError<bool, FText> Result = EditConditionParser.Evaluate(*EditConditionExpression.Get(), *EditConditionContext.Get());
1547   Если (Result.IsValid())
1549     Возвращает Result.GetValue()
1553 Возвращает true
```

<a id="sym-1080708"></a>

## FPropertyNode::SupportsEditConditionToggle

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1556 · function

```
bool FPropertyNode::SupportsEditConditionToggle() const
```

AST · строки 1556–1600

```
1558 Если (!Property.IsValid())
1560   Возвращает false
1563 Объявляет — FProperty* MyProperty = Property.Get();
1565 Объявляет — static const FName Name_HideEditConditionToggle("HideEditConditionToggle");
1566 Если (EditConditionExpression.IsValid() && !Property->HasMetaData(Name_HideEditConditionToggle))
1568   Объявляет — const FBoolProperty* ConditionalProperty = EditConditionContext->GetSingleBoolProperty(EditConditionExpression);
1569   Если (ConditionalProperty != nullptr)
1571     Объявляет — static const FName Name_InlineEditConditionToggle("InlineEditConditionToggle");
1572     Объявляет — const bool bIsInlineEditCondition = ConditionalProperty->HasMetaData(Name_InlineEditConditionToggle);
1573     Объявляет — const bool bIsEditable = ConditionalProperty->HasAllPropertyFlags(CPF_Edit);
1576     Если (UE::PropertyEditor::Private::bShowInlineEditConditionToggleWhenNotSpecifiedAndNotEditable)
1582       Если (bIsInlineEditCondition == bIsEditable)
1584         Возвращает true
1588     Если (bIsInlineEditCondition)
1590       Если (!bIsEditable)
1592         Вызывает UE_LOGF(LogPropertyNode, Warning, "Property being used as inline edit condition is not editable, but has InlineEditConditionToggle flag. Field \"%ls\" in class \"%ls\".", *ConditionalProperty->GetNameCPP(), *Property->GetOwnerStruct()->GetName())
1594       Возвращает true
1599 Возвращает false
```

<a id="sym-1080709"></a>

## FPropertyNode::ToggleEditConditionState

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1602 · function

```
void FPropertyNode::ToggleEditConditionState()
```

AST · строки 1602–1705

```
1604 Объявляет — const FBoolProperty* EditConditionProperty = EditConditionContext->GetSingleBoolProperty(EditConditionExpression);
1605 Вызывает check(EditConditionProperty != nullptr)
1607 Объявляет — FPropertyNode* MyParentNode = ParentNodeWeakPtr.Pin().Get();
1608 Вызывает check(MyParentNode != nullptr)
1610 Объявляет — bool OldValue = true;
1612 Объявляет — const bool bIsSparse = HasNodeFlags(EPropertyNodeFlags::IsSparseClassData);
1614 Объявляет — FComplexPropertyNode* ComplexParentNode = FindComplexParent();
1616 Если (!bIsSparse)
1619   Цикл — for (int32 Index = 0; Index < ComplexParentNode->GetInstancesNum(); ++Index)
1621     Объявляет — uint8* ValuePtr = ComplexParentNode->GetValuePtrOfInstance(Index, EditConditionProperty, MyParentNode);
1623     Обновляет OldValue операцией &= с EditConditionProperty->GetPropertyValue(ValuePtr)
1624     Вызывает EditConditionProperty->SetPropertyValue(ValuePtr, !OldValue)
1627 Иначе
1644   Объявляет — FObjectPropertyNode* ObjectPropertyNode = ComplexParentNode->AsObjectNode();
1645   Если (ObjectPropertyNode)
1647     Цикл — for (int32 Index = 0; Index < ObjectPropertyNode->GetInstancesNum(); ++Index)
1649       Объявляет — UObject* Object = ObjectPropertyNode->GetUObject(Index);
1650       Объявляет — uint8* ConditionedPropertyAddress = GetValueAddressFromObject(Object);
1651       Объявляет — const int32 ConditionedPropertyOffset = GetProperty()->GetOffset_ForInternal();
1652       Объявляет — uint8* OwningStructStartAddress = ConditionedPropertyAddress - ConditionedPropertyOffset;
1653       Объявляет — uint8* ValuePtr = EditConditionProperty->ContainerPtrToValuePtr<uint8>(OwningStructStartAddress);
1654       Обновляет OldValue операцией &= с EditConditionProperty->GetPropertyValue(ValuePtr)
1655       Вызывает EditConditionProperty->SetPropertyValue(ValuePtr, !OldValue)
1661 Объявляет — FObjectPropertyNode* ObjectNode = FindObjectItemParent();
1662 Если (ObjectNode != nullptr)
1664   Цикл — for (int32 ObjIndex = 0; ObjIndex < ObjectNode->GetNumObjects(); ++ObjIndex)
1666     Объявляет — TWeakObjectPtr<UObject> ObjectWeakPtr = ObjectNode->GetUObject(ObjIndex);
1667     Объявляет — UObject* Object = ObjectWeakPtr.Get();
1668     Если (Object != nullptr && Object->IsTemplate())
1670       Объявляет — TArray<UObject*> ArchetypeInstances;
1671       Вызывает Object->GetArchetypeInstances(ArchetypeInstances)
1673       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
1675         Объявляет — uint8* ArchetypeBaseOffset = nullptr;
1676         Если (!bIsSparse)
1678           Записывает в ArchetypeBaseOffset значение MyParentNode->GetValueAddressFromObject(ArchetypeInstances[InstanceIndex])
1680         Иначе
1682           Если (uint8* ConditionedPropertyAddress = GetValueAddressFromObject(ArchetypeInstances[InstanceIndex]))
1684             Объявляет — const int32 ConditionedPropertyOffset = GetProperty()->GetOffset_ForInternal();
1685             Объявляет — uint8* OwningStructStartAddress = ConditionedPropertyAddress - ConditionedPropertyOffset;
1686             Записывает в ArchetypeBaseOffset значение OwningStructStartAddress
1690         Если (ArchetypeBaseOffset != nullptr)
1692           Объявляет — uint8* ArchetypeValueAddr = EditConditionProperty->ContainerPtrToValuePtr<uint8>(ArchetypeBaseOffset);
1695           Объявляет — const bool CurValue = EditConditionProperty->GetPropertyValue(ArchetypeValueAddr);
1696           Если (OldValue == CurValue)
1698             Вызывает EditConditionProperty->SetPropertyValue(ArchetypeValueAddr, !OldValue)
```

<a id="sym-1080710"></a>

## FPropertyNode::IsOnlyVisibleWhenEditConditionMet

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1707 · function

```
bool FPropertyNode::IsOnlyVisibleWhenEditConditionMet() const
```

AST · строки 1707–1716

```
1709 Объявляет — static const FName Name_EditConditionHides("EditConditionHides");
1710 Если (Property.IsValid() && Property->HasMetaData(Name_EditConditionHides))
1712   Возвращает HasEditCondition()
1715 Возвращает false
```

<a id="sym-1080711"></a>

## FPropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1721 · function

```
bool FPropertyNode::GetQualifiedName(FString & PathPlusIndex,const bool bWithArrayIndex,const FPropertyNode * StopParent,bool bIgnoreCategories) const
```

AST · строки 1721–1750

```
1723 Объявляет — bool bAddedAnything = false;
1724 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
1725 Если (ParentNode && StopParent != ParentNode.Get())
1727   Записывает в bAddedAnything значение ParentNode->GetQualifiedName(PathPlusIndex, bWithArrayIndex, StopParent, bIgnoreCategories)
1730 Если (Property.IsValid())
1732   Если (bAddedAnything)
1734     Обновляет PathPlusIndex операцией += с TEXT(".")
1737   Вызывает Property->AppendName(PathPlusIndex)
1739   Если (bWithArrayIndex && (ArrayIndex != INDEX_NONE))
1741     Обновляет PathPlusIndex операцией += с TEXT("[")
1742     Вызывает PathPlusIndex.AppendInt(ArrayIndex)
1743     Обновляет PathPlusIndex операцией += с TEXT("]")
1746   Записывает в bAddedAnything значение true
1749 Возвращает bAddedAnything
```

<a id="sym-1080712"></a>

## FPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1752 · function

```
bool FPropertyNode::GetReadAddressUncached(const FPropertyNode & InPropertyNode,bool InRequiresSingleSelection,FReadAddressListData * OutAddresses,bool bComparePropertyContents,bool bObjectForceCompare,bool bArrayPropertiesCanDifferInSize) const
```

AST · строки 1752–1766

```
1759 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
1760 Если (ParentNode.IsValid())
1762   Возвращает ParentNode->GetReadAddressUncached( InPropertyNode, InRequiresSingleSelection, OutAddresses, bComparePropertyContents, bObjectForceCompare, bArrayPropertiesCanDifferInSize )
1765 Возвращает false
```

<a id="sym-1080713"></a>

## FPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1768 · function

```
bool FPropertyNode::GetReadAddressUncached(const FPropertyNode & InPropertyNode,FReadAddressListData & OutAddresses) const
```

AST · строки 1768–1776

```
1770 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
1771 Если (ParentNode.IsValid())
1773   Возвращает ParentNode->GetReadAddressUncached( InPropertyNode, OutAddresses )
1775 Возвращает false
```

<a id="sym-1080714"></a>

## FPropertyNode::GetReadAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1778 · function

```
bool FPropertyNode::GetReadAddress(bool InRequiresSingleSelection,FReadAddressList & OutAddresses,bool bComparePropertyContents,bool bObjectForceCompare,bool bArrayPropertiesCanDifferInSize) const
```

AST · строки 1778–1805

```
1785 Если (!ParentNodeWeakPtr.IsValid())
1787   Возвращает false
1791 Если ( CachedReadAddresses.Num() && !CachedReadAddresses.bRequiresCache && !HasNodeFlags(EPropertyNodeFlags::RequiresValidation) )
1793   Записывает в OutAddresses.ReadAddressListData значение &CachedReadAddresses
1794   Возвращает CachedReadAddresses.bAllValuesTheSame
1797 Вызывает CachedReadAddresses.Reset()
1799 Объявляет — bool bAllValuesTheSame = GetReadAddressUncached( *this, InRequiresSingleSelection, &CachedReadAddresses, bComparePropertyContents, bObjectForceCompare, bArrayPropertiesCanDifferInSize );
1800 Записывает в OutAddresses.ReadAddressListData значение &CachedReadAddresses
1801 Записывает в CachedReadAddresses.bAllValuesTheSame значение bAllValuesTheSame
1802 Записывает в CachedReadAddresses.bRequiresCache значение false
1804 Возвращает bAllValuesTheSame
```

<a id="sym-1080715"></a>

## FPropertyNode::GetReadAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1812 · function

```
bool FPropertyNode::GetReadAddress(FReadAddressList & OutAddresses) const
```

AST · строки 1812–1837

```
1814 Если (!ParentNodeWeakPtr.IsValid())
1816   Возвращает false
1820 Если ( CachedReadAddresses.Num() && !HasNodeFlags(EPropertyNodeFlags::RequiresValidation) )
1822   Записывает в OutAddresses.ReadAddressListData значение &CachedReadAddresses
1823   Возвращает true
1826 Вызывает CachedReadAddresses.Reset()
1828 Объявляет — bool bSuccess = GetReadAddressUncached( *this, CachedReadAddresses );
1829 Если ( bSuccess )
1831   Записывает в OutAddresses.ReadAddressListData значение &CachedReadAddresses
1834 Записывает в CachedReadAddresses.bRequiresCache значение false
1836 Возвращает bSuccess
```

<a id="sym-1080716"></a>

## FPropertyNode::GetSingleReadAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1839 · function

```
FPropertyAccess::Result FPropertyNode::GetSingleReadAddress(uint8 * & OutValueAddress) const
```

AST · строки 1839–1853

```
1841 Записывает в OutValueAddress значение nullptr
1842 Объявляет — FReadAddressList ReadAddresses;
1843 Объявляет — bool bAllValuesTheSame = GetReadAddress(!!HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false, true);
1845 Если ((ReadAddresses.Num() > 0 && bAllValuesTheSame) || ReadAddresses.Num() == 1)
1847   Записывает в OutValueAddress значение ReadAddresses.GetAddress(0)
1849   Возвращает FPropertyAccess::Success
1852 Возвращает ReadAddresses.Num() > 1 ? FPropertyAccess::MultipleValues : FPropertyAccess::Fail
```

<a id="sym-1080717"></a>

## FPropertyNode::GetSingleObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1855 · function

```
FPropertyAccess::Result FPropertyNode::GetSingleObject(UObject * & OutObject) const
```

AST · строки 1855–1869

```
1857 Записывает в OutObject значение nullptr
1858 Объявляет — FReadAddressList ReadAddresses;
1859 Объявляет — bool bAllValuesTheSame = GetReadAddress(HasNodeFlags(EPropertyNodeFlags::SingleSelectOnly), ReadAddresses, false, true);
1861 Если ((ReadAddresses.Num() > 0 && bAllValuesTheSame) || ReadAddresses.Num() == 1)
1863   Записывает в OutObject значение (UObject*)ReadAddresses.GetObject(0)
1865   Возвращает FPropertyAccess::Success
1868 Возвращает ReadAddresses.Num() > 1 ? FPropertyAccess::MultipleValues : FPropertyAccess::Fail
```

<a id="sym-1080718"></a>

## FPropertyNode::GetSingleEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1871 · function

```
FPropertyAccess::Result FPropertyNode::GetSingleEditStack(FPropertyNodeEditStack & OutStack) const
```

AST · строки 1871–1884

```
1873 Объявляет — UObject* Object = nullptr;
1874 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
1875 Если (GetProperty())
1877   Записывает в Result значение GetSingleObject(Object)
1878   Если (Result == FPropertyAccess::Success)
1880     Записывает в Result значение OutStack.Initialize(this, Object)
1883 Возвращает Result
```

<a id="sym-1080719"></a>

## FPropertyNode::GetStartAddressFromObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1886 · function

```
uint8 * FPropertyNode::GetStartAddressFromObject(const UObject * Obj) const
```

AST · строки 1886–1899

```
1888 Если (!Obj)
1890   Возвращает nullptr
1893 Если (HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
1895   Возвращает (uint8*)Obj->GetClass()->GetOrCreateSparseClassData()
1898 Возвращает (uint8*)Obj
```

<a id="sym-1080720"></a>

## FPropertyNode::GetValueBaseAddressFromObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1901 · function

```
uint8 * FPropertyNode::GetValueBaseAddressFromObject(const UObject * Obj) const
```

AST · строки 1901–1904

```
1903 Возвращает GetValueBaseAddress(GetStartAddressFromObject(Obj), HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
```

<a id="sym-1080721"></a>

## FPropertyNode::GetValueAddressFromObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1906 · function

```
uint8 * FPropertyNode::GetValueAddressFromObject(const UObject * Obj) const
```

AST · строки 1906–1909

```
1908 Возвращает GetValueAddress(GetStartAddressFromObject(Obj), HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
```

<a id="sym-1080722"></a>

## FPropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1912 · function

```
uint8 * FPropertyNode::GetValueBaseAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

AST · строки 1912–1929

```
1914 Объявляет — uint8* Result = NULL;
1916 Если (bIsSparseData)
1918   Записывает в Result значение StartAddress
1920 Иначе
1922   Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
1923   Если (ParentNode.IsValid())
1925     Записывает в Result значение ParentNode->GetValueAddress(StartAddress, bIsSparseData, bIsStruct)
1928 Возвращает Result
```

<a id="sym-1080723"></a>

## FPropertyNode::GetValueAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1931 · function

```
uint8 * FPropertyNode::GetValueAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct) const
```

Возвращает результат GetValueBaseAddress с аргументами StartAddress, bIsSparseData, bIsStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1931–1934

```
1933 Возвращает GetValueBaseAddress(StartAddress, bIsSparseData, bIsStruct)
```

<a id="sym-1080724"></a>

## FPropertyItemValueDataTrackerSlate::Reset

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1957 · function

```
void FPropertyItemValueDataTrackerSlate::Reset(FPropertyNode * InPropertyNode,UObject * InOwnerObject)
```

AST · строки 1957–1963

```
1959 Записывает в OwnerObject значение InOwnerObject
1960 Записывает в PropertyNode значение InPropertyNode
1961 Записывает в bHasDefaultValue значение false
1962 Вызывает InnerInitialize()
```

<a id="sym-1080725"></a>

## FPropertyItemValueDataTrackerSlate::InnerInitialize

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 1965 · function

```
void FPropertyItemValueDataTrackerSlate::InnerInitialize()
```

AST · строки 1965–2026

```
1967 Записывает в PropertyValueRoot.OwnerObject значение NULL
1968 Записывает в PropertyDefaultValueRoot.OwnerObject значение NULL
1969 Записывает в PropertyValueAddress значение NULL
1970 Записывает в PropertyValueBaseAddress значение NULL
1971 Записывает в PropertyDefaultBaseAddress значение NULL
1972 Записывает в PropertyDefaultAddress значение NULL
1974 Записывает в PropertyValueRoot.OwnerObject значение OwnerObject.Get()
1975 Вызывает check(PropertyNode)
1976 Объявляет — FProperty* Property = PropertyNode->GetProperty();
1977 Вызывает check(Property)
1978 Вызывает check(PropertyValueRoot.OwnerObject)
1982 Если (PropertyNode->FindStructureItemParent())
1984   Завершает вызов без значения
1987 Объявляет — FPropertyNode* ParentNode = PropertyNode->GetParentNode();
1990 Если ( Cast<UClass>(PropertyValueRoot.OwnerObject) != NULL )
1992   Записывает в PropertyValueRoot.OwnerObject значение Cast<UClass>(PropertyValueRoot.OwnerObject)->GetDefaultObject()
1995 Объявляет — const bool bIsContainerProperty = CastField<FArrayProperty>(Property) || CastField<FSetProperty>(Property) || CastField<FMapProperty>(Property) || CastField<FOptionalProperty>(Property);
1996 Объявляет — const bool bIsInsideContainerProperty = Property->GetOwner<FArrayProperty>() || Property->GetOwner<FSetProperty>() || Property->GetOwner<FMapProperty>() || Property->GetOwner<FOptionalProperty>();
1998 Объявляет — FPropertyNode* Node = bIsInsideContainerProperty ? ParentNode : PropertyNode;
2000 Записывает в PropertyValueBaseAddress значение Node->GetValueBaseAddressFromObject(PropertyValueRoot.OwnerObject)
2001 Записывает в PropertyValueAddress значение PropertyNode->GetValueAddressFromObject(PropertyValueRoot.OwnerObject)
2003 Если (IsValidTracker())
2005   Записывает в bHasDefaultValue значение Private_HasDefaultValue()
2008   Если (bHasDefaultValue)
2010     Записывает в PropertyDefaultValueRoot.OwnerObject значение PropertyValueRoot.OwnerObject ? FPropertyNode::GetArchetype(PropertyValueRoot.OwnerObject) : nullptr
2012     Записывает в PropertyDefaultBaseAddress значение Node->GetValueBaseAddressFromObject(PropertyDefaultValueRoot.OwnerObject)
2013     Записывает в PropertyDefaultAddress значение PropertyNode->GetValueAddressFromObject(PropertyDefaultValueRoot.OwnerObject)
2019     Если (bIsContainerProperty)
2021       Записывает в PropertyValueAddress значение PropertyValueBaseAddress
2022       Записывает в PropertyDefaultAddress значение PropertyDefaultBaseAddress
```

<a id="sym-1080726"></a>

## FPropertyItemValueDataTrackerSlate::FPropertyItemValueDataTrackerSlate

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2034 · function

```
FPropertyItemValueDataTrackerSlate::FPropertyItemValueDataTrackerSlate(FPropertyNode * InPropertyNode,UObject * InOwnerObject)
```

AST · строки 2034–2040

```
2035 Инициализирует — : OwnerObject(InOwnerObject) , PropertyNode(InPropertyNode) , bHasDefaultValue(false)
2039 Вызывает InnerInitialize()
```

<a id="sym-1080727"></a>

## FPropertyItemValueDataTrackerSlate::IsValidTracker

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2045 · function

```
bool FPropertyItemValueDataTrackerSlate::IsValidTracker() const
```

AST · строки 2045–2048

```
2047 Возвращает PropertyValueBaseAddress != nullptr && OwnerObject.IsValid()
```

<a id="sym-1080728"></a>

## FPropertyItemValueDataTrackerSlate::GetTopLevelObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2053 · function

```
UObject * FPropertyItemValueDataTrackerSlate::GetTopLevelObject()
```

AST · строки 2053–2085

```
2055 Вызывает check(PropertyNode)
2056 Объявляет — FObjectPropertyNode* RootNode = PropertyNode->FindRootObjectItemParent();
2057 Вызывает check(RootNode)
2059 Объявляет — TArray<UObject*> RootObjects;
2060 Цикл — for ( TPropObjectIterator Itor( RootNode->ObjectIterator() ) ; Itor ; ++Itor )
2062   Объявляет — TWeakObjectPtr<UObject> Object = *Itor;
2064   Если ( Object.IsValid() )
2066     Вызывает RootObjects.Add(Object.Get())
2070 Объявляет — UObject* Result;
2071 Цикл — for ( Result = PropertyValueRoot.OwnerObject; Result; Result = Result->GetOuter() )
2073   Если ( RootObjects.Contains(Result) )
2075     Выходит из ближайшего цикла или switch — break;
2079 Если ( !Result )
2082   Записывает в Result значение PropertyValueRoot.OwnerObject
2084 Возвращает Result
```

<a id="sym-1080729"></a>

## FPropertyItemValueDataTrackerSlate::HasDefaultValue

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2090 · function

```
bool FPropertyItemValueDataTrackerSlate::HasDefaultValue() const
```

AST · строки 2090–2090

```
2090 Возвращает bHasDefaultValue
```

<a id="sym-1080730"></a>

## FPropertyItemValueDataTrackerSlate::GetPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2096 · function

```
FPropertyNode * FPropertyItemValueDataTrackerSlate::GetPropertyNode() const
```

AST · строки 2096–2096

```
2096 Возвращает PropertyNode
```

<a id="sym-1080731"></a>

## FPropertyItemValueDataTrackerSlate::GetPropertyValueAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2101 · function

```
uint8 * FPropertyItemValueDataTrackerSlate::GetPropertyValueAddress() const
```

AST · строки 2101–2101

```
2101 Возвращает PropertyValueAddress
```

<a id="sym-1080732"></a>

## FPropertyItemValueDataTrackerSlate::GetPropertyDefaultBaseAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2106 · function

```
uint8 * FPropertyItemValueDataTrackerSlate::GetPropertyDefaultBaseAddress() const
```

AST · строки 2106–2106

```
2106 Возвращает PropertyDefaultBaseAddress
```

<a id="sym-1080733"></a>

## FPropertyItemValueDataTrackerSlate::GetPropertyDefaultAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2111 · function

```
uint8 * FPropertyItemValueDataTrackerSlate::GetPropertyDefaultAddress() const
```

AST · строки 2111–2111

```
2111 Возвращает PropertyDefaultAddress
```

<a id="sym-1080734"></a>

## FPropertyItemValueDataTrackerSlate::GetPropertyRootAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2116 · function

```
uint8 * FPropertyItemValueDataTrackerSlate::GetPropertyRootAddress() const
```

AST · строки 2116–2116

```
2116 Возвращает PropertyValueRoot.ValueAddress
```

<a id="sym-1080735"></a>

## FPropertyItemValueDataTrackerSlate::GetPropertyDefaultRootAddress

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2121 · function

```
uint8 * FPropertyItemValueDataTrackerSlate::GetPropertyDefaultRootAddress() const
```

AST · строки 2121–2121

```
2121 Возвращает PropertyDefaultValueRoot.ValueAddress
```

<a id="sym-1080736"></a>

## FPropertyItemValueDataTrackerSlate::Private_HasDefaultValue

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2130 · function

```
bool FPropertyItemValueDataTrackerSlate::Private_HasDefaultValue() const
```

AST · строки 2130–2206

```
2132 Объявляет — bool bResult = false;
2134 Если (IsValidTracker())
2136   Объявляет — UClass* OwnerClass = PropertyValueRoot.OwnerObject->GetClass();
2137   Если (GetPropertyNode()->HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
2139     Если (OwnerClass)
2141       Объявляет — UStruct* SparseClassDataStruct = OwnerClass->GetSparseClassDataStruct();
2142       Объявляет — UStruct* SparseClassDataArchetypeStruct = OwnerClass->GetSparseClassDataArchetypeStruct();
2144       Если (SparseClassDataStruct == SparseClassDataArchetypeStruct)
2146         Записывает в bResult значение true
2148       Иначе
2151         Объявляет — FPropertyNode* MemberPropertyNode = PropertyNode;
2152         Цикл — for (; MemberPropertyNode != nullptr; MemberPropertyNode = MemberPropertyNode->GetParentNode())
2154           Объявляет — FProperty* MemberProperty = MemberPropertyNode->GetProperty();
2155           Если (MemberProperty != nullptr)
2157             Если (MemberProperty->GetOwner<UClass>() != nullptr)
2159               Выходит из ближайшего цикла или switch — break;
2163         Если (MemberPropertyNode != nullptr && MemberPropertyNode->GetProperty())
2166           Записывает в bResult значение MemberPropertyNode->GetProperty()->IsInContainer(SparseClassDataArchetypeStruct)
2171     Возвращает bResult
2173   Вызывает check(PropertyValueBaseAddress)
2174   Вызывает check(PropertyValueRoot.OwnerObject)
2175   Объявляет — UObject* ParentDefault = FPropertyNode::GetArchetype(PropertyValueRoot.OwnerObject);
2176   Вызывает check(ParentDefault)
2177   Если (OwnerClass == ParentDefault->GetClass())
2180     Записывает в bResult значение true
2182   Иначе
2185     Объявляет — FPropertyNode* MemberPropertyNode = PropertyNode;
2186     Цикл — for ( ;MemberPropertyNode != NULL; MemberPropertyNode = MemberPropertyNode->GetParentNode() )
2188       Объявляет — FProperty* MemberProperty = MemberPropertyNode->GetProperty();
2189       Если ( MemberProperty != NULL )
2191         Если ( MemberProperty->GetOwner<UClass>() != NULL )
2193           Выходит из ближайшего цикла или switch — break;
2197     Если ( MemberPropertyNode != NULL && MemberPropertyNode->GetProperty())
2200       Записывает в bResult значение MemberPropertyNode->GetProperty()->IsInContainer(ParentDefault->GetClass())
2205 Возвращает bResult
```

<a id="sym-1080737"></a>

## FPropertyItemComponentCollector::FPropertyItemComponentCollector

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2270 · function

```
FPropertyItemComponentCollector::FPropertyItemComponentCollector(const FPropertyItemValueDataTrackerSlate & InValueTracker)
```

AST · строки 2270–2291

```
2271 Инициализирует — : ValueTracker(InValueTracker) , bContainsEditInlineNew( false )
2274 Вызывает check(ValueTracker.GetPropertyNode())
2275 Объявляет — FPropertyNode* PropertyNode = ValueTracker.GetPropertyNode();
2276 Вызывает check(PropertyNode)
2277 Объявляет — FProperty* Prop = PropertyNode->GetProperty();
2278 Если ( PropertyNode->GetArrayIndex() == INDEX_NONE )
2281   Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < Prop->ArrayDim; ArrayIndex++ )
2283     Вызывает ProcessProperty(Prop, ValueTracker.GetPropertyValueAddress() + ArrayIndex * Prop->GetElementSize())
2286 Иначе
2289   Вызывает ProcessProperty(Prop, ValueTracker.GetPropertyValueAddress())
```

<a id="sym-1080738"></a>

## FPropertyItemComponentCollector::ProcessProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2299 · function

```
void FPropertyItemComponentCollector::ProcessProperty(FProperty * Property,uint8 * PropertyValueAddress)
```

AST · строки 2299–2338

```
2301 Если ( Property != NULL )
2303   Обновляет bContainsEditInlineNew операцией |= с Property->HasMetaData(TEXT("EditInline")) && ((Property->PropertyFlags & CPF_EditConst) == 0)
2305   Если ( ProcessObjectProperty(CastField<FObjectPropertyBase>(Property), PropertyValueAddress) )
2307     Завершает вызов без значения
2309   Если ( ProcessStructProperty(CastField<FStructProperty>(Property), PropertyValueAddress) )
2311     Завершает вызов без значения
2313   Если ( ProcessInterfaceProperty(CastField<FInterfaceProperty>(Property), PropertyValueAddress) )
2315     Завершает вызов без значения
2317   Если ( ProcessDelegateProperty(CastField<FDelegateProperty>(Property), PropertyValueAddress) )
2319     Завершает вызов без значения
2321   Если ( ProcessMulticastDelegateProperty(CastField<FMulticastDelegateProperty>(Property), PropertyValueAddress) )
2323     Завершает вызов без значения
2325   Если ( ProcessArrayProperty(CastField<FArrayProperty>(Property), PropertyValueAddress) )
2327     Завершает вызов без значения
2329   Если ( ProcessSetProperty(CastField<FSetProperty>(Property), PropertyValueAddress) )
2331     Завершает вызов без значения
2333   Если ( ProcessMapProperty(CastField<FMapProperty>(Property), PropertyValueAddress) )
2335     Завершает вызов без значения
```

<a id="sym-1080739"></a>

## FPropertyItemComponentCollector::ProcessArrayProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2349 · function

```
bool FPropertyItemComponentCollector::ProcessArrayProperty(FArrayProperty * ArrayProp,uint8 * PropertyValueAddress)
```

AST · строки 2349–2368

```
2351 Объявляет — bool bResult = false;
2353 Если ( ArrayProp != NULL )
2355   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, PropertyValueAddress);
2357   Объявляет — uint8* ArrayValue = (uint8*)ArrayHelper.GetRawPtr();
2358   Объявляет — int32 ArraySize = ArrayHelper.Num();
2359   Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArraySize; ArrayIndex++ )
2361     Вызывает ProcessProperty(ArrayProp->Inner, ArrayValue + ArrayIndex * ArrayProp->Inner->GetElementSize())
2364   Записывает в bResult значение true
2367 Возвращает bResult
```

<a id="sym-1080740"></a>

## FPropertyItemComponentCollector::ProcessSetProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2378 · function

```
bool FPropertyItemComponentCollector::ProcessSetProperty(FSetProperty * SetProp,uint8 * PropertyValueAddress)
```

AST · строки 2378–2402

```
2380 Объявляет — bool bResult = false;
2382 Если (SetProp != NULL)
2384   Объявляет — FScriptSet* SetValuePtr = SetProp->GetPropertyValuePtr(PropertyValueAddress);
2386   Объявляет — FScriptSetLayout SetLayout = SetValuePtr->GetScriptLayout(SetProp->ElementProp->GetElementSize(), SetProp->ElementProp->GetMinAlignment());
2387   Объявляет — int32 ItemsLeft = SetValuePtr->Num();
2389   Цикл — for (int32 Index = 0; ItemsLeft > 0; ++Index)
2391     Если (SetValuePtr->IsValidIndex(Index))
2393       Операция — --ItemsLeft
2394       Вызывает ProcessProperty(SetProp->ElementProp, (uint8*)SetValuePtr->GetData(Index, SetLayout))
2398   Записывает в bResult значение true
2401 Возвращает bResult
```

<a id="sym-1080741"></a>

## FPropertyItemComponentCollector::ProcessMapProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2412 · function

```
bool FPropertyItemComponentCollector::ProcessMapProperty(FMapProperty * MapProp,uint8 * PropertyValueAddress)
```

AST · строки 2412–2431

```
2414 Объявляет — bool bResult = false;
2416 Если (MapProp != NULL)
2418   Объявляет — FScriptMapHelper MapHelper(MapProp, PropertyValueAddress);
2419   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
2421     Объявляет — uint8* Data = MapHelper.GetPairPtr(It);
2423     Вызывает ProcessProperty(MapProp->KeyProp, MapProp->KeyProp->ContainerPtrToValuePtr<uint8>(Data))
2424     Вызывает ProcessProperty(MapProp->ValueProp, MapProp->ValueProp->ContainerPtrToValuePtr<uint8>(Data))
2427   Записывает в bResult значение true
2430 Возвращает bResult
```

<a id="sym-1080742"></a>

## FPropertyItemComponentCollector::ProcessStructProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2441 · function

```
bool FPropertyItemComponentCollector::ProcessStructProperty(FStructProperty * StructProp,uint8 * PropertyValueAddress)
```

AST · строки 2441–2458

```
2443 Объявляет — bool bResult = false;
2445 Если ( StructProp != NULL )
2447   Цикл — for ( FProperty* Prop = StructProp->Struct->PropertyLink; Prop; Prop = Prop->PropertyLinkNext )
2449     Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < Prop->ArrayDim; ArrayIndex++ )
2451       Вызывает ProcessProperty(Prop, Prop->ContainerPtrToValuePtr<uint8>(PropertyValueAddress, ArrayIndex))
2454   Записывает в bResult значение true
2457 Возвращает bResult
```

<a id="sym-1080743"></a>

## FPropertyItemComponentCollector::ProcessObjectProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2468 · function

```
bool FPropertyItemComponentCollector::ProcessObjectProperty(FObjectPropertyBase * ObjectProp,uint8 * PropertyValueAddress)
```

AST · строки 2468–2484

```
2470 Объявляет — bool bResult = false;
2472 Если ( ObjectProp != NULL )
2474   Объявляет — UObject* ObjValue = ObjectProp->GetObjectPropertyValue(PropertyValueAddress);
2475   Если (ObjectProp->PropertyFlags & CPF_InstancedReference)
2477     Вызывает Components.AddUnique(ObjValue)
2480   Записывает в bResult значение true
2483 Возвращает bResult
```

<a id="sym-1080744"></a>

## FPropertyItemComponentCollector::ProcessInterfaceProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2494 · function

```
bool FPropertyItemComponentCollector::ProcessInterfaceProperty(FInterfaceProperty * InterfaceProp,uint8 * PropertyValueAddress)
```

AST · строки 2494–2511

```
2496 Объявляет — bool bResult = false;
2498 Если ( InterfaceProp != NULL )
2500   Объявляет — FScriptInterface* InterfaceValue = InterfaceProp->GetPropertyValuePtr(PropertyValueAddress);
2502   Объявляет — UObject* InterfaceObj = InterfaceValue->GetObject();
2503   Если (InterfaceObj && InterfaceObj->IsDefaultSubobject())
2505     Вызывает Components.AddUnique(InterfaceValue->GetObject())
2507   Записывает в bResult значение true
2510 Возвращает bResult
```

<a id="sym-1080745"></a>

## FPropertyItemComponentCollector::ProcessDelegateProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2521 · function

```
bool FPropertyItemComponentCollector::ProcessDelegateProperty(FDelegateProperty * DelegateProp,uint8 * PropertyValueAddress)
```

AST · строки 2521–2537

```
2523 Объявляет — bool bResult = false;
2525 Если ( DelegateProp != NULL )
2527   Объявляет — FScriptDelegate* DelegateValue = DelegateProp->GetPropertyValuePtr(PropertyValueAddress);
2528   Если (DelegateValue->GetUObject() && DelegateValue->GetUObject()->IsDefaultSubobject())
2530     Вызывает Components.AddUnique(DelegateValue->GetUObject())
2533   Записывает в bResult значение true
2536 Возвращает bResult
```

<a id="sym-1080746"></a>

## FPropertyItemComponentCollector::ProcessMulticastDelegateProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2547 · function

```
bool FPropertyItemComponentCollector::ProcessMulticastDelegateProperty(FMulticastDelegateProperty * MulticastDelegateProp,uint8 * PropertyValueAddress)
```

AST · строки 2547–2569

```
2549 Объявляет — bool bResult = false;
2551 Если ( MulticastDelegateProp != NULL )
2553   Если (const FMulticastScriptDelegate* MulticastDelegateValue = MulticastDelegateProp->GetMulticastDelegate(PropertyValueAddress))
2555     Объявляет — TArray<UObject*> AllObjects = MulticastDelegateValue->GetAllObjects();
2556     Цикл — for (TArray<UObject*>::TConstIterator CurObjectIt(AllObjects); CurObjectIt; ++CurObjectIt)
2558       Если ((*CurObjectIt)->IsDefaultSubobject())
2560         Вызывает Components.AddUnique((*CurObjectIt))
2565   Записывает в bResult значение true
2568 Возвращает bResult
```

<a id="sym-1080747"></a>

## FPropertyNode::GetDiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2574 · function

```
bool FPropertyNode::GetDiffersFromDefault(const uint8 * PropertyValueAddress,const uint8 * PropertyDefaultAddress,const uint8 * DefaultPropertyValueBaseAddress,const FProperty * InProperty,const UObject * TopLevelObject) const
```

AST · строки 2574–2631

```
2576 Объявляет — bool bDiffersFromDefaultValue = false;
2578 Если (DefaultPropertyValueBaseAddress != nullptr)
2580   Если (const FArrayProperty* OuterArrayProperty = InProperty->GetOwner<FArrayProperty>())
2583     Объявляет — FScriptArrayHelper ArrayHelper(OuterArrayProperty, DefaultPropertyValueBaseAddress);
2584     Если (!ArrayHelper.IsValidIndex(GetArrayIndex()))
2586       Записывает в bDiffersFromDefaultValue значение true
2589   Иначе
2589     Если (const FSetProperty* OuterSetProperty = InProperty->GetOwner<FSetProperty>())
2591       Объявляет — FScriptSetHelper SetHelper(OuterSetProperty, DefaultPropertyValueBaseAddress);
2592       Если (!SetHelper.IsValidIndex(GetArrayIndex()))
2594         Записывает в bDiffersFromDefaultValue значение true
2597     Иначе
2597       Если (const FMapProperty* OuterMapProperty = InProperty->GetOwner<FMapProperty>())
2599         Объявляет — FScriptMapHelper MapHelper(OuterMapProperty, DefaultPropertyValueBaseAddress);
2600         Если (!MapHelper.IsValidIndex(GetArrayIndex()))
2602           Записывает в bDiffersFromDefaultValue значение true
2605       Иначе
2605         Если (const FOptionalProperty* OuterOptionalProperty = InProperty->GetOwner<FOptionalProperty>())
2607           Если (!OuterOptionalProperty->IsSet(DefaultPropertyValueBaseAddress))
2609             Записывает в bDiffersFromDefaultValue значение true
2614 Если (!bDiffersFromDefaultValue)
2616   Если (PropertyValueAddress == nullptr || PropertyDefaultAddress == nullptr)
2620     Записывает в bDiffersFromDefaultValue значение true
2622   Иначе
2624     Объявляет — FString DefaultValue = GetDefaultValueAsString(PropertyDefaultAddress, InProperty, EValueAsStringMode::ForDiff, TopLevelObject);
2625     Объявляет — FString CurrentValue = GetDefaultValueAsString(PropertyValueAddress, InProperty, EValueAsStringMode::ForDiff, TopLevelObject);
2626     Записывает в bDiffersFromDefaultValue значение !(DefaultValue.Equals(CurrentValue, ESearchCase::CaseSensitive))
2630 Возвращает bDiffersFromDefaultValue
```

<a id="sym-1080748"></a>

## FPropertyNode::GetDiffersFromDefaultForObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2633 · function

```
bool FPropertyNode::GetDiffersFromDefaultForObject(FPropertyItemValueDataTrackerSlate & ValueTracker,FProperty * InProperty)
```

AST · строки 2633–2647

```
2635 Вызывает check( InProperty )
2637 Объявляет — const bool bIsValidTracker = ValueTracker.IsValidTracker();
2638 Объявляет — const bool bHasDefaultValue = ValueTracker.HasDefaultValue();
2639 Объявляет — const bool bHasParent = GetParentNode() != nullptr;
2641 Если (bIsValidTracker && bHasDefaultValue && bHasParent)
2643   Возвращает GetDiffersFromDefault(ValueTracker.GetPropertyValueAddress(), ValueTracker.GetPropertyDefaultAddress(), ValueTracker.GetPropertyDefaultBaseAddress(), InProperty, ValueTracker.GetTopLevelObject())
2646 Возвращает false
```

<a id="sym-1080749"></a>

## FPropertyNode::GetDiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2652 · function

```
bool FPropertyNode::GetDiffersFromDefault()
```

AST · строки 2652–2754

```
2654 Если ( bUpdateDiffersFromDefault || UpdateDiffersFromDefaultEpoch != PropertyEditorPolicy::Get().GetPolicyEpoch())
2656   Записывает в UpdateDiffersFromDefaultEpoch значение PropertyEditorPolicy::Get().GetPolicyEpoch()
2657   Записывает в bUpdateDiffersFromDefault значение false
2658   Записывает в bDiffersFromDefault значение false
2660   Объявляет — FProperty* Prop = GetProperty();
2661   Если (!Prop)
2663     Возвращает bDiffersFromDefault
2666   Если (const FStructurePropertyNode* StructNode = FindStructureItemParent())
2668     Объявляет — TArray<TSharedPtr<FStructOnScope>> Structs;
2669     Вызывает StructNode->GetAllStructureData(Structs)
2671     Объявляет — const bool bIsSparse = HasNodeFlags(EPropertyNodeFlags::IsSparseClassData);
2672     Объявляет — const bool bIsContainer = CastField<FArrayProperty>(Prop) || CastField<FSetProperty>(Prop) || CastField<FMapProperty>(Prop) || CastField<FOptionalProperty>(Prop);
2673     Объявляет — const bool bIsInsideContainerProperty = Property->GetOwner<FArrayProperty>() || Property->GetOwner<FSetProperty>() || Property->GetOwner<FMapProperty>() || Property->GetOwner<FOptionalProperty>();
2674     Объявляет — const FPropertyNode* BaseNode = bIsInsideContainerProperty ? GetParentNode() : this;
2676     Объявляет — FStructOnScope DefaultStruct;
2678     Объявляет — const FObjectPropertyNode* TopLevelObjectNode = StructNode->FindObjectItemParent();
2679     Цикл — for (int32 Index = 0; !bDiffersFromDefault && Index < Structs.Num(); Index++)
2681       Объявляет — const TSharedPtr<FStructOnScope>& StructData = Structs[Index];
2683       Если (!StructData.IsValid())
2685         Переходит к следующей итерации — continue;
2687       Объявляет — const UStruct* Struct = StructData->GetStruct();
2688       Если (!Struct)
2690         Переходит к следующей итерации — continue;
2693       Объявляет — const uint8* PropertyDefaultAddress;
2694       Объявляет — const uint8* PropertyDefaultBaseAddress;
2696       Объявляет — const UObject* TopLevelObject = (TopLevelObjectNode && Index < TopLevelObjectNode->GetNumObjects()) ? TopLevelObjectNode->GetUObject(Index) : nullptr;
2697       Если (TopLevelObject)
2699         Объявляет — UObject* ObjectArchetype = FPropertyNode::GetArchetype(TopLevelObject);
2700         Вызывает check(ObjectArchetype)
2702         Записывает в PropertyDefaultAddress значение GetValueAddress(StructNode->GetValueAddressFromObject(ObjectArchetype), bIsSparse, /*bIsStruct=*/true)
2703         Записывает в PropertyDefaultBaseAddress значение BaseNode->GetValueBaseAddress(StructNode->GetValueBaseAddressFromObject(ObjectArchetype), bIsSparse, /*bIsStruct=*/true)
2705       Иначе
2708         Если (DefaultStruct.GetStruct() != Struct)
2710           Вызывает DefaultStruct.Initialize(Struct)
2713         Вызывает check(DefaultStruct.IsValid())
2715         Записывает в PropertyDefaultAddress значение GetValueAddress(DefaultStruct.GetStructMemory(), bIsSparse, /*bIsStruct=*/true)
2716         Записывает в PropertyDefaultBaseAddress значение BaseNode->GetValueBaseAddress(DefaultStruct.GetStructMemory(), bIsSparse, /*bIsStruct=*/true)
2719       Объявляет — const uint8* PropertyValueAddress = GetValueAddress(StructData->GetStructMemory(), bIsSparse, /*bIsStruct=*/true);
2724       Если (bIsContainer)
2726         Объявляет — const uint8* PropertyValueBaseAddress = BaseNode->GetValueBaseAddress(StructData->GetStructMemory(), bIsSparse, /*bIsStruct=*/true);
2727         Записывает в PropertyValueAddress значение PropertyValueBaseAddress
2728         Записывает в PropertyDefaultAddress значение PropertyDefaultBaseAddress
2731       Записывает в bDiffersFromDefault значение GetDiffersFromDefault(PropertyValueAddress, PropertyDefaultAddress, PropertyDefaultBaseAddress, Prop, TopLevelObject)
2734   Иначе
2734     Если (FObjectPropertyNode* ObjectNode = FindObjectItemParent())
2737       Цикл — for (int32 ObjIndex = 0; ObjIndex < ObjectNode->GetNumObjects(); ++ObjIndex)
2739         Объявляет — UObject* Object = ObjectNode->GetUObject(ObjIndex);
2741         Объявляет — TSharedPtr<FPropertyItemValueDataTrackerSlate> ValueTracker = GetValueTracker(Object, ObjIndex);
2743         Если (Object && GetDiffersFromDefaultForObject(*ValueTracker, Prop))
2746           Записывает в bDiffersFromDefault значение true
2747           Выходит из ближайшего цикла или switch — break;
2753 Возвращает bDiffersFromDefault
```

<a id="sym-1080750"></a>

## FPropertyNode::GetDefaultValueAsString

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2757 · function

```
FString FPropertyNode::GetDefaultValueAsString(const uint8 * PropertyDefaultAddress,const FProperty * InProperty,EValueAsStringMode Mode,const UObject * TopLevelObject) const
```

AST с фрагментами · строки 2757–2806

```
2759 Объявляет — const bool bUseDisplayName = (Mode == EValueAsStringMode::UseDisplayName);
2760 Объявляет — FString DefaultValue;
2762 Объявляет — uint32 PortFlags = PPF_None;
2763 Если (Mode == EValueAsStringMode::UseDisplayName)
2765   Обновляет PortFlags операцией |= с PPF_PropertyWindow
2767 Иначе
2767   Если (Mode == EValueAsStringMode::ForDiff)
2769     Обновляет PortFlags операцией |= с PPF_ForDiff
2770     Если (TopLevelObject && !TopLevelObject->IsTemplate())
2772       Обновляет PortFlags операцией |= с PPF_ForDiffInstanceOnly
2776 Если (InProperty->ContainsInstancedObjectProperty())
2778   Обновляет PortFlags операцией |= с PPF_DeepComparison
2781 Если (!PropertyDefaultAddress)
2784   Объявляет — uint8* TempComplexPropAddr = (uint8*)FMemory::Malloc(InProperty->GetSize(), InProperty->GetMinAlignment());
2785   Вызывает InProperty->InitializeValue(TempComplexPropAddr)
2786   Операция — ON_SCOPE_EXIT { InProperty->DestroyValue(TempComplexPropAddr)
2789   Вызывает FMemory::Free(TempComplexPropAddr)
2790 Операция — ;
2792 Вызывает InProperty->ExportText_Direct(DefaultValue, TempComplexPropAddr, TempComplexPropAddr, nullptr, PortFlags)
```

<a id="sym-1080751"></a>

## FPropertyNode::GetDefaultValueAsStringForObject

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2808 · function

```
FString FPropertyNode::GetDefaultValueAsStringForObject(FPropertyItemValueDataTrackerSlate & ValueTracker,UObject * InObject,FProperty * InProperty,EValueAsStringMode Mode)
```

AST · строки 2808–2825

```
2810 Вызывает check( InObject )
2811 Вызывает check( InProperty )
2813 Объявляет — FString DefaultValue;
2816 Если ( InObject != UObject::StaticClass() && InObject != UObject::StaticClass()->GetDefaultObject() )
2818   Если ( ValueTracker.IsValidTracker() && ValueTracker.HasDefaultValue() )
2820     Записывает в DefaultValue значение GetDefaultValueAsString(ValueTracker.GetPropertyDefaultAddress(), InProperty, Mode, InObject)
2824 Возвращает DefaultValue
```

<a id="sym-1080752"></a>

## FPropertyNode::GetDefaultValueAsString

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2827 · function

```
FString FPropertyNode::GetDefaultValueAsString(bool bUseDisplayName)
```

AST · строки 2827–2958

```
2829 Объявляет — FString DefaultValue;
2830 Объявляет — FString DelimitedValue;
2831 Объявляет — bool bAllSame = true;
2832 Объявляет — const EValueAsStringMode Mode = bUseDisplayName ? EValueAsStringMode::UseDisplayName : EValueAsStringMode::None;
2834 Объявляет — FProperty* Prop = GetProperty();
2835 Если (!Prop)
2837   Возвращает DefaultValue
2840 Если (const FStructurePropertyNode* StructNode = FindStructureItemParent())
2842   Объявляет — TArray<TSharedPtr<FStructOnScope>> Structs;
2843   Вызывает StructNode->GetAllStructureData(Structs)
2845   Объявляет — const bool bIsSparse = HasNodeFlags(EPropertyNodeFlags::IsSparseClassData);
2846   Объявляет — const bool bIsContainer = CastField<FArrayProperty>(Prop) || CastField<FSetProperty>(Prop) || CastField<FMapProperty>(Prop) || CastField<FOptionalProperty>(Prop);
2847   Объявляет — const bool bIsInsideContainerProperty = Property->GetOwner<FArrayProperty>() || Property->GetOwner<FSetProperty>() || Property->GetOwner<FMapProperty>() || Property->GetOwner<FOptionalProperty>();
2848   Объявляет — const FPropertyNode* BaseNode = bIsInsideContainerProperty ? GetParentNode() : this;
2850   Объявляет — FStructOnScope DefaultStruct;
2851   Объявляет — FString NodeDefaultValue;
2853   Объявляет — const uint8* LastPropertyDefaultAddress = nullptr;
2854   Объявляет — const FObjectPropertyNode* TopLevelObjectNode = StructNode->FindObjectItemParent();
2855   Цикл — for (int32 StructIndex = 0; StructIndex < Structs.Num(); ++StructIndex)
2857     Объявляет — const TSharedPtr<FStructOnScope>& StructData = Structs[StructIndex];
2858     Если (!StructData.IsValid())
2860       Переходит к следующей итерации — continue;
2862     Объявляет — const UStruct* Struct = StructData->GetStruct();
2863     Если (!StructData)
2865       Переходит к следующей итерации — continue;
2868     Объявляет — const uint8* PropertyDefaultAddress;
2869     Объявляет — const uint8* PropertyDefaultBaseAddress;
2871     Объявляет — const UObject* TopLevelObject = (TopLevelObjectNode && StructIndex < TopLevelObjectNode->GetNumObjects()) ? TopLevelObjectNode->GetUObject(StructIndex) : nullptr;
2872     Если (TopLevelObject)
2874       Объявляет — UObject* ObjectArchetype = FPropertyNode::GetArchetype(TopLevelObject);
2875       Вызывает check(ObjectArchetype)
2877       Записывает в PropertyDefaultAddress значение GetValueAddress(StructNode->GetValueAddressFromObject(ObjectArchetype), bIsSparse, /*bIsStruct=*/true)
2878       Записывает в PropertyDefaultBaseAddress значение BaseNode->GetValueBaseAddress(StructNode->GetValueBaseAddressFromObject(ObjectArchetype), bIsSparse, /*bIsStruct=*/true)
2880     Иначе
2883       Если (DefaultStruct.GetStruct() != Struct)
2885         Вызывает DefaultStruct.Initialize(Struct)
2888       Вызывает check(DefaultStruct.IsValid())
2890       Записывает в PropertyDefaultAddress значение GetValueAddress(DefaultStruct.GetStructMemory(), bIsSparse, /*bIsStruct=*/true)
2891       Записывает в PropertyDefaultBaseAddress значение BaseNode->GetValueBaseAddress(DefaultStruct.GetStructMemory(), bIsSparse, /*bIsStruct=*/true)
2897     Если (bIsContainer)
2899       Записывает в PropertyDefaultAddress значение PropertyDefaultBaseAddress
2902     Если (NodeDefaultValue.IsEmpty() || PropertyDefaultAddress != LastPropertyDefaultAddress)
2905       Записывает в NodeDefaultValue значение GetDefaultValueAsString(PropertyDefaultAddress, Prop, Mode, TopLevelObject)
2906       Записывает в LastPropertyDefaultAddress значение PropertyDefaultAddress
2909     Если (DefaultValue.IsEmpty())
2911       Записывает в DefaultValue значение NodeDefaultValue
2914     Если (DelimitedValue.Len() > 0 && NodeDefaultValue.Len() > 0)
2916       Обновляет DelimitedValue операцией += с TEXT(", ")
2918     Обновляет DelimitedValue операцией += с NodeDefaultValue
2920     Если (!ensureAlwaysMsgf(NodeDefaultValue == DefaultValue, TEXT("Default values differ for different objects of property '%s'. First: \"%s\", Other: \"%s\""), *Prop->GetNameCPP(), *DefaultValue, *NodeDefaultValue))
2922       Записывает в bAllSame значение false
2926 Иначе
2926   Если (FObjectPropertyNode* ObjectNode = FindObjectItemParent())
2929     Цикл — for (int32 ObjIndex = 0; ObjIndex < ObjectNode->GetNumObjects(); ++ObjIndex)
2931       Объявляет — UObject* Object = ObjectNode->GetUObject( ObjIndex );
2932       Объявляет — TSharedPtr<FPropertyItemValueDataTrackerSlate> ValueTracker = GetValueTracker(Object, ObjIndex);
2934       Если (Object && ValueTracker.IsValid())
2936         Объявляет — const FString NodeDefaultValue = GetDefaultValueAsStringForObject( *ValueTracker, Object, Prop, Mode);
2938         Если (DefaultValue.IsEmpty())
2940           Записывает в DefaultValue значение NodeDefaultValue
2943         Если (DelimitedValue.Len() > 0 && NodeDefaultValue.Len() > 0)
2945           Обновляет DelimitedValue операцией += с TEXT(", ")
2947         Обновляет DelimitedValue операцией += с NodeDefaultValue
2949         Если (!ensureAlwaysMsgf(NodeDefaultValue == DefaultValue, TEXT("Default values differ for different objects of property '%s'. First: \"%s\", Other: \"%s\""), *Prop->GetNameCPP(), *DefaultValue, *NodeDefaultValue))
2951           Записывает в bAllSame значение false
2957 Возвращает bAllSame ? DefaultValue : DelimitedValue
```

<a id="sym-1080753"></a>

## FPropertyNode::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2960 · function

```
FText FPropertyNode::GetResetToDefaultLabel()
```

AST · строки 2960–2978

```
2962 Объявляет — FString DefaultValue = GetDefaultValueAsString();
2963 Объявляет — FText OutLabel = GetDisplayName();
2964 Если (DefaultValue.Len())
2966   Объявляет — const int32 MaxValueLen = 60;
2968   Если (DefaultValue.Len() > MaxValueLen)
2970     Вызывает DefaultValue.LeftInline( MaxValueLen, EAllowShrinking::No )
2971     Обновляет DefaultValue операцией += с TEXT( "..." )
2974   Возвращает FText::Format(NSLOCTEXT("FPropertyNode", "ResetToDefaultLabelFmt", "{0}: {1}"), OutLabel, FText::FromString(MoveTemp(DefaultValue)))
2977 Возвращает OutLabel
```

<a id="sym-1080754"></a>

## FPropertyNode::IsReorderable

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 2980 · function

```
bool FPropertyNode::IsReorderable()
```

AST · строки 2980–2997

```
2982 Объявляет — FProperty* NodeProperty = GetProperty();
2983 Если (NodeProperty == nullptr)
2985   Возвращает false
2988 Объявляет — const FArrayProperty* OuterArrayProp = NodeProperty->GetOwner<FArrayProperty>();
2990 Объявляет — static const FName Name_DisableReordering("EditFixedOrder");
2991 Объявляет — static const FName NAME_ArraySizeEnum("ArraySizeEnum");
2992 Возвращает OuterArrayProp != nullptr && !OuterArrayProp->HasMetaData(Name_DisableReordering) && !IsEditConst() && !OuterArrayProp->HasMetaData(NAME_ArraySizeEnum) && !FApp::IsGame()
```

<a id="sym-1080755"></a>

## FPropertyNode::AdjustEnumPropDisplayName

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3006 · function

```
bool FPropertyNode::AdjustEnumPropDisplayName(UEnum * InEnum,FString & DisplayName) const
```

AST · строки 3006–3021

```
3009 Объявляет — FMetaData& PackageMetaData = InEnum->GetPackage()->GetMetaData();
3010 Объявляет — FName AltDisplayName = FName(*(DisplayName+TEXT(".DisplayName")));
3011 Объявляет — FString ValueText = PackageMetaData.GetValue(InEnum, AltDisplayName);
3012 Если (ValueText.Len() > 0)
3015   Записывает в DisplayName значение ValueText
3016   Возвращает true
3020 Возвращает false
```

<a id="sym-1080756"></a>

## FPropertyNode::IsChildOfFavorite

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3024 · function

```
bool FPropertyNode::IsChildOfFavorite(void) const
```

AST · строки 3024–3034

```
3026 Цикл — for (const FPropertyNode* TestParentNode = GetParentNode(); TestParentNode != NULL; TestParentNode = TestParentNode->GetParentNode())
3028   Если (TestParentNode->HasNodeFlags(EPropertyNodeFlags::IsFavorite))
3030     Возвращает true
3033 Возвращает false
```

<a id="sym-1080757"></a>

## FPropertyNode::DestroyTree

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3039 · function

```
void FPropertyNode::DestroyTree(const bool bInDestroySelf)
```

AST · строки 3039–3055

```
3041 Если (bInDestroySelf)
3043   Записывает в bIsDestroyed значение true
3049 Перебор — for (TSharedPtr<FPropertyNode>& ChildNode : ChildNodes)
3051   Вызывает ChildNode->MarkDestroyedRecursive()
3054 Вызывает ChildNodes.Empty()
```

<a id="sym-1080758"></a>

## FPropertyNode::MarkDestroyedRecursive

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3057 · function

```
void FPropertyNode::MarkDestroyedRecursive()
```

AST · строки 3057–3066

```
3059 Записывает в bIsDestroyed значение true
3061 Перебор — for (TSharedPtr<FPropertyNode>& ChildNode : ChildNodes)
3063   Вызывает check(ChildNode.IsValid())
3064   Вызывает ChildNode->MarkDestroyedRecursive()
```

<a id="sym-1080759"></a>

## FPropertyNode::FilterNodes

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3071 · function

```
void FPropertyNode::FilterNodes(const TArray<FString> & InFilterStrings,const bool bParentSeenDueToFiltering)
```

AST · строки 3071–3180

```
3073 Если (const TSharedPtr<FPropertyNode>& KeyNode = GetPropertyKeyNode())
3075   Вызывает KeyNode->FilterNodes(InFilterStrings)
3079 Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering | EPropertyNodeFlags::IsSeenDueToChildFiltering | EPropertyNodeFlags::IsParentSeenDueToFiltering, false)
3080 Вызывает SetNodeFlags(EPropertyNodeFlags::IsBeingFiltered, InFilterStrings.Num() > 0 )
3084 Объявляет — bool bMultiObjectOnlyShowDiffering = false;
3084 Операция — ;
3086 Если (InFilterStrings.Num() > 0 /*|| (TopPropertyWindow->HasFlags(EPropertyWindowFlags::ShowOnlyModifiedItems)*/ || bMultiObjectOnlyShowDiffering)
3089   Объявляет — bool bPassedFilter = false;
3092   Объявляет — FText DisplayName = GetDisplayName();
3093   Объявляет — const FString& DisplayNameStr = DisplayName.ToString();
3094   Объявляет — TArray <FString> AcceptableNames;
3095   Вызывает AcceptableNames.Add(DisplayNameStr)
3098   Объявляет — static const FName TitlePropertyFName = FName(TEXT("TitleProperty"));
3099   Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
3100   Если (ParentNode && ParentNode->GetProperty())
3102     Объявляет — const FString& TitleProperty = ParentNode->GetProperty()->GetMetaData(TitlePropertyFName);
3103     Если (!TitleProperty.IsEmpty())
3105       Если (TSharedPtr<FPropertyNode> TitlePropertyNode = FindChildPropertyNode(*TitleProperty, true))
3107         Объявляет — FString TitlePropertyValue;
3108         Если (TitlePropertyNode->GetPropertyValueString(TitlePropertyValue, true /*bAllowAlternateDisplayValue*/) != FPropertyAccess::Result::Fail)
3110           Вызывает AcceptableNames.Add(TitlePropertyValue)
3117   Объявляет — static const FName KeywordPropertyName = FName(TEXT("Keywords"));
3118   Если (GetProperty())
3120     Объявляет — const FString& KeywordProperty = GetProperty()->GetMetaData(KeywordPropertyName);
3121     Если (!KeywordProperty.IsEmpty())
3123       Вызывает AcceptableNames.Add(KeywordProperty)
3128   Объявляет — FProperty* TheProperty = GetProperty();
3129   Если (TheProperty && (TheProperty->GetName() != DisplayNameStr))
3131     Вызывает AcceptableNames.Add(TheProperty->GetName())
3134   Записывает в bPassedFilter значение IsFilterAcceptable(AcceptableNames, InFilterStrings)
3136   Если (bPassedFilter)
3138     Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering, true)
3140   Вызывает SetNodeFlags(EPropertyNodeFlags::IsParentSeenDueToFiltering, bParentSeenDueToFiltering)
3142 Иначе
3145   Вызывает SetNodeFlags(EPropertyNodeFlags::IsParentSeenDueToFiltering, true)
3149 Объявляет — int32 StartRecursionPass = HasNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering) ? 1 : 0;
3153 Цикл — for (int32 RecursionPass = StartRecursionPass; RecursionPass >= 0; --RecursionPass)
3155   Цикл — for (int32 scan = 0; scan < ChildNodes.Num(); ++scan)
3157     Объявляет — TSharedPtr<FPropertyNode>& ScanNode = ChildNodes[scan];
3158     Вызывает check(ScanNode.IsValid())
3160     Объявляет — bool bChildParamParentVisible = false;
3162     Если (RecursionPass == 0)
3164       Записывает в bChildParamParentVisible значение bParentSeenDueToFiltering || HasNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering)
3166     Вызывает ScanNode->FilterNodes(InFilterStrings, bChildParamParentVisible)
3168     Если (ScanNode->HasNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering | EPropertyNodeFlags::IsSeenDueToChildFiltering))
3170       Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeenDueToChildFiltering, true)
3175   Если (HasNodeFlags(EPropertyNodeFlags::IsSeenDueToChildFiltering))
3177     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1080760"></a>

## FPropertyNode::ProcessSeenFlags

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3182 · function

```
void FPropertyNode::ProcessSeenFlags(const bool bParentAllowsVisible)
```

AST · строки 3182–3217

```
3185 Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeen, false)
3186 Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeenDueToChildFavorite, false )
3188 Объявляет — bool bAllowChildrenVisible;
3190 Если ( AsObjectNode() )
3192   Записывает в bAllowChildrenVisible значение true
3194 Иначе
3197   Записывает в bAllowChildrenVisible значение !!HasNodeFlags(EPropertyNodeFlags::IsSeenDueToChildFiltering)
3201 Цикл — for (int32 scan = 0; scan < ChildNodes.Num(); ++scan)
3203   Объявляет — TSharedPtr<FPropertyNode>& ScanNode = ChildNodes[scan];
3204   Вызывает check(ScanNode.IsValid())
3205   Вызывает ScanNode->ProcessSeenFlags(bParentAllowsVisible && bAllowChildrenVisible )
3208 Если (HasNodeFlags(EPropertyNodeFlags::IsSeenDueToFiltering | EPropertyNodeFlags::IsSeenDueToChildFiltering))
3210   Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeen, true)
3212 Иначе
3215   Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeen, bParentAllowsVisible && HasNodeFlags(EPropertyNodeFlags::IsParentSeenDueToFiltering))
```

<a id="sym-1080761"></a>

## FPropertyNode::ProcessSeenFlagsForFavorites

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3222 · function

```
void FPropertyNode::ProcessSeenFlagsForFavorites(void)
```

AST · строки 3222–3240

```
3224 Если ( !HasNodeFlags(EPropertyNodeFlags::IsFavorite) )
3226   Объявляет — bool bAnyChildFavorites = false;
3228   Цикл — for (int32 scan = 0; scan < ChildNodes.Num(); ++scan)
3230     Объявляет — TSharedPtr<FPropertyNode>& ScanNode = ChildNodes[scan];
3231     Вызывает check(ScanNode.IsValid())
3232     Вызывает ScanNode->ProcessSeenFlagsForFavorites()
3233     Записывает в bAnyChildFavorites значение bAnyChildFavorites || ScanNode->HasNodeFlags(EPropertyNodeFlags::IsFavorite | EPropertyNodeFlags::IsSeenDueToChildFavorite)
3235   Если (bAnyChildFavorites)
3237     Вызывает SetNodeFlags(EPropertyNodeFlags::IsSeenDueToChildFavorite, true)
```

<a id="sym-1080762"></a>

## FPropertyNode::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3243 · function

```
void FPropertyNode::NotifyPreChange(FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook)
```

AST · строки 3243–3247

```
3245 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain( PropertyAboutToChange );
3246 Вызывает NotifyPreChangeInternal(PropertyChain, PropertyAboutToChange, InNotifyHook)
```

<a id="sym-1080763"></a>

## FPropertyNode::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3249 · function

```
void FPropertyNode::NotifyPreChange(FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook,const TSet<UObject * > & AffectedInstances)
```

AST · строки 3249–3253

```
3251 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain( PropertyAboutToChange, AffectedInstances );
3252 Вызывает NotifyPreChangeInternal(PropertyChain, PropertyAboutToChange, InNotifyHook)
```

<a id="sym-1080764"></a>

## FPropertyNode::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3255 · function

```
void FPropertyNode::NotifyPreChange(FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook,TSet<UObject * > && AffectedInstances)
```

AST · строки 3255–3259

```
3257 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain( PropertyAboutToChange, MoveTemp(AffectedInstances) );
3258 Вызывает NotifyPreChangeInternal(PropertyChain, PropertyAboutToChange, InNotifyHook)
```

<a id="sym-1080765"></a>

## FPropertyNode::NotifyPreChangeInternal

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3261 · function

```
void FPropertyNode::NotifyPreChangeInternal(TSharedRef<FEditPropertyChain> PropertyChain,FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook)
```

AST · строки 3261–3335

```
3264 Если ( InNotifyHook )
3266   Если ( PropertyChain->Num() == 0 )
3268     Вызывает InNotifyHook->NotifyPreChange( PropertyAboutToChange )
3270   Иначе
3272     Вызывает InNotifyHook->NotifyPreChange( &PropertyChain.Get() )
3276 Объявляет — FObjectPropertyNode* ObjectNode = FindObjectItemParent();
3277 Если ( ObjectNode )
3279   Объявляет — FProperty* CurProperty = PropertyAboutToChange;
3282   Цикл с условием — while ( true )
3284     Цикл — for( TPropObjectIterator Itor( ObjectNode->ObjectIterator() ) ; Itor ; ++Itor )
3286       Объявляет — UObject* Object = Itor->Get();
3287       Если ( ensure( Object ) && PropertyChain->Num() == 0 )
3289         Вызывает Object->PreEditChange( Property.Get() )
3292       Иначе
3292         Если ( ensure( Object ) )
3294           Вызывает Object->PreEditChange( *PropertyChain )
3299     Записывает в CurProperty значение ObjectNode->GetStoredProperty()
3300     Объявляет — FObjectPropertyNode* PreviousObjectNode = ObjectNode;
3303     Записывает в ObjectNode значение NotifyFindObjectItemParent( ObjectNode )
3304     Если ( !ObjectNode )
3307       Выходит из ближайшего цикла или switch — break;
3309     Иначе
3309       Если ( PropertyChain->Num() > 0 )
3311         Вызывает PropertyChain->SetActivePropertyNode( CurProperty->GetOwnerProperty() )
3312         Цикл — for ( FPropertyNode* BaseItem = PreviousObjectNode; BaseItem && BaseItem != ObjectNode; BaseItem = BaseItem->GetParentNode())
3314           Объявляет — FProperty* ItemProperty = BaseItem->GetProperty();
3315           Если ( ItemProperty == NULL )
3319             Переходит к следующей итерации — continue;
3324           Если ( BaseItem->ArrayIndex == INDEX_NONE && ItemProperty->GetOwnerProperty() == ItemProperty )
3326             Вызывает PropertyChain->SetActiveMemberPropertyNode(ItemProperty)
3334 Вызывает BroadcastPropertyPreChangeDelegates()
```

<a id="sym-1080766"></a>

## FPropertyNode::NotifyPostChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3337 · function

```
void FPropertyNode::NotifyPostChange(FPropertyChangedEvent & InPropertyChangedEvent,class FNotifyHook * InNotifyHook)
```

AST · строки 3337–3544

```
3339 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain( InPropertyChangedEvent.Property );
3342 Объявляет — FProperty* const OriginalActiveProperty = PropertyChain->GetActiveMemberNode() ? PropertyChain->GetActiveMemberNode()->GetValue() : nullptr;
3346 Объявляет — FComplexPropertyNode* ComplexNode = FindComplexParent();
3347 Цикл с условием — while (ComplexNode)
3349   Вызывает ComplexNode->InvalidateCachedState()
3352   Объявляет — FPropertyNode* CurrentParent = ComplexNode->GetParentNode();
3353   Записывает в ComplexNode значение CurrentParent != nullptr ? CurrentParent->FindComplexParent() : nullptr
3357 Объявляет — FObjectPropertyNode* ObjectNode = FindObjectItemParent();
3358 Если ( ObjectNode )
3360   Объявляет — TWeakPtr<FObjectPropertyNode> ObjectNodeAsWeakPtr = ObjectNode->SharedThis<FObjectPropertyNode>(ObjectNode);
3361   Объявляет — TWeakPtr<FPropertyNode> ThisAsWeakPtr = AsShared();
3363   Объявляет — FProperty* CurProperty = InPropertyChangedEvent.Property;
3366   Объявляет — FScopedLevelDirtied LevelDirtyCallback;
3369   Цикл с условием — while ( true )
3371     Объявляет — TArray<FString> ObjectPaths;
3372     Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjects;
3376     Цикл — for (TPropObjectIterator Itor(ObjectNode->ObjectIterator()); Itor; ++Itor)
3378       Вызывает WeakObjects.Add(*Itor)
3379       Вызывает ObjectPaths.Add((*Itor)->GetPathName())
3382     Цикл — for (int32 CurrentObjectIndex = 0; CurrentObjectIndex < WeakObjects.Num(); ++CurrentObjectIndex)
3384       Объявляет — UObject* Object = WeakObjects[CurrentObjectIndex].Get();
3385       Если (Object == nullptr)
3390         Записывает в Object значение FindObject<UObject>(nullptr, *ObjectPaths[CurrentObjectIndex])
3391         Если (Object == nullptr)
3393           Переходит к следующей итерации — continue;
3399       Объявляет — auto ScopePostEditChange = [&PropertyChain, &InPropertyChangedEvent, &CurProperty, CurrentObjectIndex](UObject* Object) { // copy the property changed event FPropertyChangedEvent ChangedEvent = InPropertyChangedEvent; if (CurProperty != InPropertyChangedEvent.Property) { ChangedEvent.Property = CurProperty; ChangedEvent.MemberProperty = CurProperty; } ChangedEvent.ObjectIteratorIndex = CurrentObjectIndex; if (PropertyChain->Num() == 0) { Object->PostEditChangeProperty(ChangedEvent); } else { FPropertyChangedChainEvent ChainEvent(*PropertyChain, ChangedEvent); ChainEvent.ObjectIteratorIndex = CurrentObjectIndex; Object->PostEditChangeChainProperty(ChainEvent); } };
3423       Вызывает ScopePostEditChange(Object)
3424       Вызывает LevelDirtyCallback.Request()
3427     Если (!ThisAsWeakPtr.IsValid())
3429       Вызывает UE_LOGF(LogPropertyNode, Error, "The FPropertyNode was destroy while processing the PostEditChangeProperty or PostEditChangeChainProperty.")
3431       Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
3432       Завершает вызов без значения
3435     Если (!ObjectNodeAsWeakPtr.IsValid())
3437       Записывает в ObjectNode значение nullptr
3438       Вызывает UE_LOGF(LogPropertyNode, Error, "Object for property '%ls, was valid before the PostEditChange callback and now it's invalid", *Property->GetName())
3439       Выходит из ближайшего цикла или switch — break;
3443     Записывает в CurProperty значение ObjectNode->GetStoredProperty()
3444     Объявляет — FObjectPropertyNode* PreviousObjectNode = ObjectNode;
3447     Записывает в ObjectNode значение NotifyFindObjectItemParent( ObjectNode )
3448     Если ( !ObjectNode )
3451       Выходит из ближайшего цикла или switch — break;
3453     Иначе
3453       Если ( PropertyChain->Num() > 0 )
3455         Вызывает PropertyChain->SetActivePropertyNode(CurProperty->GetOwnerProperty())
3456         Цикл — for ( FPropertyNode* BaseItem = PreviousObjectNode; BaseItem && BaseItem != ObjectNode; BaseItem = BaseItem->GetParentNode())
3458           Объявляет — FProperty* ItemProperty = BaseItem->GetProperty();
3459           Если ( ItemProperty == NULL )
3463             Переходит к следующей итерации — continue;
3468           Если ( BaseItem->GetArrayIndex() == INDEX_NONE && ItemProperty->GetOwnerProperty() == ItemProperty )
3470             Вызывает PropertyChain->SetActiveMemberPropertyNode(ItemProperty)
3478 Вызывает BroadcastPropertyChangedDelegates(InPropertyChangedEvent)
3479 Вызывает BroadcastPropertyChangedDelegates()
3482 Если (PropertyChain->Num() > 0)
3484   Вызывает PropertyChain->SetActiveMemberPropertyNode(OriginalActiveProperty)
3485   Вызывает PropertyChain->SetActivePropertyNode(InPropertyChangedEvent.Property)
3489 Если ( InNotifyHook )
3491   Если ( PropertyChain->Num() == 0 )
3493     Вызывает InNotifyHook->NotifyPostChange( InPropertyChangedEvent, InPropertyChangedEvent.Property )
3495   Иначе
3497     Вызывает InPropertyChangedEvent.SetActiveMemberProperty(OriginalActiveProperty)
3498     Вызывает InNotifyHook->NotifyPostChange( InPropertyChangedEvent, &PropertyChain.Get() )
3505 Если (FindObjectItemParent() != nullptr)
3507   Объявляет — TSharedPtr<FPropertyNode> CurrentPropertyNode = FindObjectItemParent()->AsShared();
3508   Цикл — for (auto PropertyChainNode = PropertyChain->GetActiveMemberNode(); PropertyChainNode && CurrentPropertyNode.IsValid() ; PropertyChainNode = PropertyChainNode->GetNextNode())
3510     Если (const FProperty* CurrentProperty = PropertyChainNode->GetValue())
3512       Объявляет — const static FName NAME_ForceRebuildProperty(TEXT("ForceRebuildProperty"));
3513       Объявляет — const FString& ForceRebuildPropertyName = CurrentProperty->GetMetaData(NAME_ForceRebuildProperty);
3514       Если (!ForceRebuildPropertyName.IsEmpty())
3516         Объявляет — constexpr bool bRecursive = true;
3517         Объявляет — TSharedPtr<FPropertyNode> ForceRebuildNode = CurrentPropertyNode->FindChildPropertyNode(FName(*ForceRebuildPropertyName, FNAME_Find), bRecursive);
3519         Если (ForceRebuildNode.IsValid())
3521           Вызывает ForceRebuildNode->RequestRebuildChildren()
3523         Иначе
3525           Вызывает UE_LOGF(LogPropertyNode, Error, "Could not find named property '%ls' referenced from %ls ForceRebuildProperty", *ForceRebuildPropertyName, *CurrentPropertyNode->GetDisplayName().ToString())
3528       Иначе
3528         Если (CurrentProperty->HasMetaData(NAME_ForceRebuildProperty))
3530           Вызывает CurrentPropertyNode->RequestRebuildChildren()
3533       Записывает в CurrentPropertyNode значение CurrentPropertyNode->FindChildPropertyNode(CurrentProperty->GetFName())
3540 Вызывает ClearCachedReadAddresses(true)
3543 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1080767"></a>

## FPropertyNode::NotifyPostChange::__anonff00593c0302

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3400 · function

```
FPropertyNode::NotifyPostChange::__anonff00593c0302(UObject* Object)
```

Лямбда AST · строки 3400–3421

```
3399 Захват лямбды — [&PropertyChain, &InPropertyChangedEvent, &CurProperty, CurrentObjectIndex]
3402 Объявляет — FPropertyChangedEvent ChangedEvent = InPropertyChangedEvent;
3403 Если (CurProperty != InPropertyChangedEvent.Property)
3405   Записывает в ChangedEvent.Property значение CurProperty
3406   Записывает в ChangedEvent.MemberProperty значение CurProperty
3408 Записывает в ChangedEvent.ObjectIteratorIndex значение CurrentObjectIndex
3410 Если (PropertyChain->Num() == 0)
3412   Вызывает Object->PostEditChangeProperty(ChangedEvent)
3414 Иначе
3416   Объявляет — FPropertyChangedChainEvent ChainEvent(*PropertyChain, ChangedEvent);
3417   Записывает в ChainEvent.ObjectIteratorIndex значение CurrentObjectIndex
3419   Вызывает Object->PostEditChangeChainProperty(ChainEvent)
```

<a id="sym-1080768"></a>

## FPropertyNode::BroadcastPropertyChangedDelegates

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3547 · function

```
void FPropertyNode::BroadcastPropertyChangedDelegates()
```

AST · строки 3547–3562

```
3549 Вызывает PropertyValueChangedEvent.Broadcast()
3552 Объявляет — FPropertyNode* LocalParentNode = GetParentNode();
3553 Цикл с условием — while( LocalParentNode )
3555   Если ( LocalParentNode->OnChildPropertyValueChanged().IsBound() )
3557     Вызывает LocalParentNode->OnChildPropertyValueChanged().Broadcast()
3560   Записывает в LocalParentNode значение LocalParentNode->GetParentNode()
```

<a id="sym-1080769"></a>

## FPropertyNode::BroadcastPropertyChangedDelegates

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3564 · function

```
void FPropertyNode::BroadcastPropertyChangedDelegates(const FPropertyChangedEvent & Event)
```

AST · строки 3564–3579

```
3566 Вызывает PropertyValueChangedDelegate.Broadcast(Event)
3569 Объявляет — FPropertyNode* LocalParentNode = GetParentNode();
3570 Цикл с условием — while( LocalParentNode )
3572   Если ( LocalParentNode->OnChildPropertyValueChangedWithData().IsBound() )
3574     Вызывает LocalParentNode->OnChildPropertyValueChangedWithData().Broadcast(Event)
3577   Записывает в LocalParentNode значение LocalParentNode->GetParentNode()
```

<a id="sym-1080770"></a>

## FPropertyNode::BroadcastPropertyPreChangeDelegates

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3581 · function

```
void FPropertyNode::BroadcastPropertyPreChangeDelegates()
```

AST · строки 3581–3597

```
3583 Вызывает PropertyValuePreChangeEvent.Broadcast()
3586 Объявляет — FPropertyNode* LocalParentNode = GetParentNode();
3587 Цикл с условием — while (LocalParentNode)
3589   Если (LocalParentNode->OnChildPropertyValuePreChange().IsBound())
3591     Вызывает LocalParentNode->OnChildPropertyValuePreChange().Broadcast()
3594   Записывает в LocalParentNode значение LocalParentNode->GetParentNode()
```

<a id="sym-1080771"></a>

## FPropertyNode::BroadcastPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3599 · function

```
void FPropertyNode::BroadcastPropertyResetToDefault()
```

Передаёт управление PropertyResetToDefaultEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3599–3602

```
3601 Вызывает PropertyResetToDefaultEvent.Broadcast()
```

<a id="sym-1080772"></a>

## FPropertyNode::GetExpandedChildPropertyPaths

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3604 · function

```
void FPropertyNode::GetExpandedChildPropertyPaths(TSet<FString> & OutExpandedChildPropertyPaths) const
```

AST · строки 3604–3626

```
3606 Объявляет — TArray<const FPropertyNode*> RecursiveStack;
3607 Вызывает RecursiveStack.Add(this)
3609 Тело цикла — do
3611   Объявляет — const FPropertyNode* SearchNode = RecursiveStack.Pop();
3612   Если (SearchNode->HasNodeFlags(EPropertyNodeFlags::Expanded))
3614     Вызывает OutExpandedChildPropertyPaths.Add(SearchNode->PropertyPath)
3616     Цикл — for (int32 Index = 0; Index < SearchNode->GetNumChildNodes(); ++Index)
3618       Объявляет — TSharedPtr<FPropertyNode> ChildNode = SearchNode->GetChildNode(Index);
3619       Если (ChildNode.IsValid())
3621         Вызывает RecursiveStack.Push(ChildNode.Get())
3609 Условие продолжения — (RecursiveStack.Num() > 0)
```

<a id="sym-1080773"></a>

## FPropertyNode::SetExpandedChildPropertyNodes

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3628 · function

```
void FPropertyNode::SetExpandedChildPropertyNodes(const TSet<FString> & InNodesToExpand)
```

AST · строки 3628–3656

```
3630 Объявляет — TArray<FPropertyNode*> RecursiveStack;
3631 Вызывает RecursiveStack.Add(this)
3633 Тело цикла — do
3635   Объявляет — FPropertyNode* SearchNode = RecursiveStack.Pop();
3636   Если (InNodesToExpand.Contains(SearchNode->PropertyPath))
3638     Вызывает SearchNode->SetNodeFlags(EPropertyNodeFlags::Expanded, true)
3641     Цикл — for (int32 Index = 0; Index < SearchNode->GetNumChildNodes(); ++Index)
3643       Объявляет — TSharedPtr<FPropertyNode> ChildNode = SearchNode->GetChildNode(Index);
3644       Если (ChildNode.IsValid())
3646         Вызывает RecursiveStack.Push(ChildNode.Get())
3650   Иначе
3653     Вызывает SearchNode->SetNodeFlags(EPropertyNodeFlags::Expanded, false)
3633 Условие продолжения — (RecursiveStack.Num() > 0)
```

<a id="sym-1080774"></a>

## FPropertyNode::SetIgnoreInstancedReference

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3658 · function

```
void FPropertyNode::SetIgnoreInstancedReference()
```

Выполняет присваивание bIgnoreInstancedReference из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3658–3661

```
3660 Записывает в bIgnoreInstancedReference значение true
```

<a id="sym-1080775"></a>

## FPropertyNode::IsIgnoringInstancedReference

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3663 · function

```
bool FPropertyNode::IsIgnoringInstancedReference() const
```

AST · строки 3663–3666

```
3665 Возвращает bIgnoreInstancedReference
```

<a id="sym-1080776"></a>

## FPropertyNode::IsDestroyed

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3668 · function

```
bool FPropertyNode::IsDestroyed() const
```

AST · строки 3668–3671

```
3670 Возвращает bIsDestroyed
```

<a id="sym-1080777"></a>

## FPropertyNode::SetOnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3673 · function

```
FDelegateHandle FPropertyNode::SetOnRebuildChildren(const FSimpleDelegate & InOnRebuildChildren)
```

Возвращает результат OnRebuildChildrenEvent.Add с аргументами InOnRebuildChildren. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3673–3676

```
3675 Возвращает OnRebuildChildrenEvent.Add(InOnRebuildChildren)
```

<a id="sym-1080778"></a>

## FPropertyNode::GetValueTracker

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3678 · function

```
TSharedPtr<FPropertyItemValueDataTrackerSlate> FPropertyNode::GetValueTracker(UObject * Object,uint32 ObjIndex)
```

AST · строки 3678–3711

```
3680 Вызывает ensure( AsItemPropertyNode() )
3682 Объявляет — TSharedPtr< FPropertyItemValueDataTrackerSlate > RetVal;
3684 Если ( Object && Object != UObject::StaticClass() && Object != UObject::StaticClass()->GetDefaultObject() )
3686   Если ( !ObjectDefaultValueTrackers.IsValidIndex(ObjIndex) )
3688     Объявляет — uint32 NumToAdd = (ObjIndex - ObjectDefaultValueTrackers.Num()) + 1;
3689     Цикл с условием — while( NumToAdd > 0 )
3691       Вызывает ObjectDefaultValueTrackers.Add( TSharedPtr<FPropertyItemValueDataTrackerSlate> () )
3692       Операция — --NumToAdd
3696   Объявляет — TSharedPtr<FPropertyItemValueDataTrackerSlate>& ValueTracker = ObjectDefaultValueTrackers[ObjIndex];
3697   Если ( !ValueTracker.IsValid() )
3699     Записывает в ValueTracker значение MakeShareable( new FPropertyItemValueDataTrackerSlate( this, Object ) )
3701   Иначе
3703     Вызывает ValueTracker->Reset(this, Object)
3705   Записывает в RetVal значение ValueTracker
3709 Возвращает RetVal
```

<a id="sym-1080779"></a>

## FPropertyNode::BuildPropertyChain

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3713 · function

```
TSharedRef<FEditPropertyChain> FPropertyNode::BuildPropertyChain(FProperty * InProperty) const
```

AST · строки 3713–3753

```
3715 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain( MakeShareable( new FEditPropertyChain ) );
3717 Объявляет — const FPropertyNode* ItemNode = this;
3719 Объявляет — const FComplexPropertyNode* ComplexNode = FindObjectItemParent();
3720 Объявляет — FProperty* MemberProperty = InProperty;
3722 Тело цикла — do
3724   Если (ItemNode == ComplexNode && PropertyChain->GetHead())
3726     Записывает в MemberProperty значение PropertyChain->GetHead()->GetValue()
3729   Объявляет — FProperty* TheProperty = ItemNode->Property.Get();
3730   Если ( TheProperty )
3734     Если ( ItemNode->GetArrayIndex() == INDEX_NONE && TheProperty->GetOwnerProperty() == TheProperty )
3736       Вызывает PropertyChain->AddHead( TheProperty )
3739   Записывает в ItemNode значение ItemNode->GetParentNode()
3722 Условие продолжения — ( ItemNode != NULL )
3744 Если (ItemNode == ComplexNode && PropertyChain->GetHead())
3746   Записывает в MemberProperty значение PropertyChain->GetHead()->GetValue()
3749 Вызывает PropertyChain->SetActivePropertyNode( InProperty )
3750 Вызывает PropertyChain->SetActiveMemberPropertyNode( MemberProperty )
3752 Возвращает PropertyChain
```

<a id="sym-1080780"></a>

## FPropertyNode::BuildPropertyChain

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3755 · function

```
TSharedRef<FEditPropertyChain> FPropertyNode::BuildPropertyChain(FProperty * InProperty,const TSet<UObject * > & InAffectedArchetypeInstances) const
```

AST · строки 3755–3760

```
3757 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain(InProperty);
3758 Вызывает PropertyChain->SetAffectedArchetypeInstances(InAffectedArchetypeInstances)
3759 Возвращает PropertyChain
```

<a id="sym-1080781"></a>

## FPropertyNode::BuildPropertyChain

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3762 · function

```
TSharedRef<FEditPropertyChain> FPropertyNode::BuildPropertyChain(FProperty * InProperty,TSet<UObject * > && InAffectedArchetypeInstances) const
```

AST · строки 3762–3767

```
3764 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain(InProperty);
3765 Вызывает PropertyChain->SetAffectedArchetypeInstances(MoveTemp(InAffectedArchetypeInstances))
3766 Возвращает PropertyChain
```

<a id="sym-1080782"></a>

## FPropertyNode::FixPropertiesInEvent

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3769 · function

```
FPropertyChangedEvent & FPropertyNode::FixPropertiesInEvent(FPropertyChangedEvent & Event)
```

Границы Ctags · строки 3769–3781

```
3771 Вызывает ensure(Event.Property)
3773 Объявляет — TSharedRef<FEditPropertyChain> PropertyChain = BuildPropertyChain(Event.Property);
3774 Объявляет — auto MemberProperty = PropertyChain->GetActiveMemberNode() ? PropertyChain->GetActiveMemberNode()->GetValue() : NULL;
3775 Если (ensure(MemberProperty))
3777   Вызывает Event.SetActiveMemberProperty(MemberProperty)
3780 Возвращает Event
```

<a id="sym-1080783"></a>

## FPropertyNode::SetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3783 · function

```
void FPropertyNode::SetInstanceMetaData(const FName & Key,const FString & Value)
```

Передаёт управление InstanceMetaData.Add с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 3783–3786

```
3785 Вызывает InstanceMetaData.Add(Key, Value)
```

<a id="sym-1080784"></a>

## FPropertyNode::GetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3788 · function

```
const FString * FPropertyNode::GetInstanceMetaData(const FName & Key) const
```

Возвращает результат InstanceMetaData.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3788–3791

```
3790 Возвращает InstanceMetaData.Find(Key)
```

<a id="sym-1080785"></a>

## FPropertyNode::GetInstanceMetaDataMap

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3793 · function

```
const TMap<FName,FString> * FPropertyNode::GetInstanceMetaDataMap() const
```

Применяет унарный оператор & к InstanceMetaData и возвращает результат.

AST · строки 3793–3796

```
3795 Возвращает &InstanceMetaData
```

<a id="sym-1080786"></a>

## FPropertyNode::ParentOrSelfHasMetaData

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3798 · function

```
bool FPropertyNode::ParentOrSelfHasMetaData(const FName & MetaDataKey) const
```

AST · строки 3798–3812

```
3800 Если (Property.IsValid() && Property->HasMetaData(MetaDataKey))
3802   Возвращает true
3805 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
3806 Если (ParentNode.IsValid() && ParentNode->ParentOrSelfHasMetaData(MetaDataKey))
3808   Возвращает true
3811 Возвращает false
```

<a id="sym-1080787"></a>

## FPropertyNode::GetMetaDataProperty

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3814 · function

```
FProperty * FPropertyNode::GetMetaDataProperty()
```

AST · строки 3814–3829

```
3816 Объявляет — FProperty* MetaDataProperty = GetProperty();
3819 Если (GetArrayIndex() != INDEX_NONE)
3821   Объявляет — FPropertyNode* ParentNode = GetParentNode();
3822   Если (ParentNode)
3824     Записывает в MetaDataProperty значение ParentNode->GetProperty()
3828 Возвращает MetaDataProperty
```

<a id="sym-1080788"></a>

## FPropertyNode::InvalidateCachedState

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3831 · function

```
void FPropertyNode::InvalidateCachedState()
```

AST · строки 3831–3840

```
3833 Записывает в bUpdateDiffersFromDefault значение true
3834 Записывает в bUpdateEditConstState значение true
3836 Перебор — for( TSharedPtr<FPropertyNode>& ChildNode : ChildNodes )
3838   Вызывает ChildNode->InvalidateCachedState()
```

<a id="sym-1080789"></a>

## FPropertyNode::IsFilterAcceptable

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3846 · function

```
bool FPropertyNode::IsFilterAcceptable(const TArray<FString> & InAcceptableNames,const TArray<FString> & InFilterStrings)
```

AST · строки 3846–3872

```
3848 Объявляет — bool bCompleteMatchFound = true;
3849 Если (InFilterStrings.Num())
3852   Цикл — for (int32 TestNameIndex = 0; TestNameIndex < InAcceptableNames.Num(); ++TestNameIndex)
3854     Записывает в bCompleteMatchFound значение true
3856     Объявляет — FString TestName = InAcceptableNames[TestNameIndex];
3857     Цикл — for (int32 scan = 0; scan < InFilterStrings.Num(); scan++)
3859       Если (!TestName.Contains(InFilterStrings[scan]))
3861         Записывает в bCompleteMatchFound значение false
3862         Выходит из ближайшего цикла или switch — break;
3865     Если (bCompleteMatchFound)
3867       Выходит из ближайшего цикла или switch — break;
3871 Возвращает bCompleteMatchFound
```

<a id="sym-1080790"></a>

## FPropertyNode::PropagateContainerPropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3874 · function

```
void FPropertyNode::PropagateContainerPropertyChange(UObject * ModifiedObject,const void * OriginalContainerAddr,EPropertyArrayChangeType::Type ChangeType,int32 Index,int32 SwapIndex)
```

AST · строки 3874–3879

```
3876 Объявляет — TArray<UObject*> AffectedInstances;
3877 Вызывает GatherInstancesAffectedByContainerPropertyChange(ModifiedObject, OriginalContainerAddr, ChangeType, AffectedInstances)
3878 Вызывает PropagateContainerPropertyChange(ModifiedObject, OriginalContainerAddr, AffectedInstances, ChangeType, Index, SwapIndex)
```

<a id="sym-1080791"></a>

## FPropertyNode::GatherInstancesAffectedByContainerPropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3881 · function

```
void FPropertyNode::GatherInstancesAffectedByContainerPropertyChange(UObject * ModifiedObject,const void * OriginalContainerAddr,EPropertyArrayChangeType::Type ChangeType,TArray<UObject * > & OutAffectedInstances)
```

AST · строки 3881–3991

```
3883 Вызывает check(OriginalContainerAddr)
3885 Объявляет — FProperty* NodeProperty = GetProperty();
3887 Объявляет — FPropertyNode* ParentPropertyNode = GetParentNode();
3889 Объявляет — FComplexPropertyNode* ComplexParentNode = FindComplexParent();
3891 Объявляет — FProperty* ConvertedProperty = NULL;
3893 Если (ChangeType == EPropertyArrayChangeType::Add || ChangeType == EPropertyArrayChangeType::Clear)
3895   Записывает в ConvertedProperty значение NodeProperty
3897 Иначе
3899   Записывает в ConvertedProperty значение NodeProperty->GetOwner<FProperty>()
3902 Объявляет — TArray<UObject*> ArchetypeInstances, ObjectsToChange;
3903 Объявляет — FPropertyNode* SubobjectPropertyNode = NULL;
3904 Объявляет — UObject* Object = ModifiedObject;
3906 Если (Object->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
3909   Вызывает Object->GetArchetypeInstances(ArchetypeInstances)
3911 Иначе
3911   Если (Object->HasAnyFlags(RF_DefaultSubObject) && Object->GetOuter()->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
3914     Цикл — for (SubobjectPropertyNode = FindObjectItemParent(); SubobjectPropertyNode && !SubobjectPropertyNode->GetProperty(); SubobjectPropertyNode = SubobjectPropertyNode->GetParentNode())
3914       Операция — ;
3915     Если (SubobjectPropertyNode != NULL)
3918       Записывает в Object значение Object->GetOuter()
3919       Вызывает Object->GetArchetypeInstances(ArchetypeInstances)
3923 Вызывает ObjectsToChange.Push(Object)
3925 Цикл с условием — while (ObjectsToChange.Num() > 0)
3927   Вызывает check(ObjectsToChange.Num() > 0)
3930   Объявляет — UObject* ObjToChange = ObjectsToChange[0];
3931   Объявляет — UObject* ActualObjToChange = NULL;
3932   Вызывает ObjectsToChange.RemoveAt(0)
3934   Если (SubobjectPropertyNode)
3938     Записывает в ActualObjToChange значение *(UObject**)SubobjectPropertyNode->GetValueBaseAddressFromObject(ObjToChange)
3940   Иначе
3942     Записывает в ActualObjToChange значение ObjToChange
3945   Если (ActualObjToChange != ModifiedObject)
3947     Объявляет — uint8* Addr = NULL;
3949     Если (ChangeType == EPropertyArrayChangeType::Add || ChangeType == EPropertyArrayChangeType::Clear)
3951       Записывает в Addr значение GetValueBaseAddressFromObject(ActualObjToChange)
3953     Иначе
3955       Записывает в Addr значение ParentPropertyNode->GetValueBaseAddressFromObject(ActualObjToChange)
3958     Если (Addr != nullptr)
3960       Если (OriginalContainerAddr == Addr)
3962         Если (HasNodeFlags(EPropertyNodeFlags::IsSparseClassData) || (ComplexParentNode && ComplexParentNode->AsStructureNode()))
3966           Переходит к следующей итерации — continue;
3969         Вызывает checkf(false, TEXT("PropagateContainerPropertyChange tried to propagate a change onto itself!"))
3972       Объявляет — const bool bIsDefaultContainerContent = ConvertedProperty->Identical(OriginalContainerAddr, Addr, PPF_DeepComparison);
3973       Если (bIsDefaultContainerContent)
3975         Вызывает OutAffectedInstances.Add(ActualObjToChange)
3980   Цикл — for (int32 i=0; i < ArchetypeInstances.Num(); ++i)
3982     Объявляет — UObject* Obj = ArchetypeInstances[i];
3984     Если (GetArchetype(Obj) == ObjToChange)
3986       Вызывает ObjectsToChange.Push(Obj)
3987       Вызывает ArchetypeInstances.RemoveAt(i--)
```

<a id="sym-1080792"></a>

## FPropertyNode::DuplicateArrayEntry

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 3993 · function

```
void FPropertyNode::DuplicateArrayEntry(UObject * ModifiedObject,FProperty * NodeProperty,FScriptArrayHelper & ArrayHelper,int32 Index)
```

AST · строки 3993–4041

```
3995 Вызывает ArrayHelper.InsertValues(Index)
3997 Объявляет — void* SrcAddress = ArrayHelper.GetRawPtr(Index + 1);
3998 Объявляет — void* DestAddress = ArrayHelper.GetRawPtr(Index);
4000 Вызывает check(SrcAddress && DestAddress)
4003 Вызывает NodeProperty->CopyCompleteValue(DestAddress, SrcAddress)
4005 Объявляет — bool bHasDynamicInstancedReferences = false;
4006 Если (ModifiedObject && ModifiedObject->GetClass()->ShouldUseDynamicSubobjectInstancing())
4008   Записывает в bHasDynamicInstancedReferences значение true
4011 Объявляет — auto IsDynamicInstancedReference = [bHasDynamicInstancedReferences, ModifiedObject](const UObject* ReferencedObject) { return bHasDynamicInstancedReferences && ReferencedObject->IsInOuter(ModifiedObject); };
4018 Объявляет — FPropertyVisitorPath Path;
4019 Вызывает Path.Push(FPropertyVisitorInfo(NodeProperty))
4020 Объявляет — FPropertyVisitorData Data(SrcAddress, nullptr);
4021 Объявляет — FPropertyVisitorContext VisitorContext(Path, Data, FPropertyVisitorContext::EScope::ObjectRefs);
4022 Вызывает NodeProperty->Visit(VisitorContext, [&IsDynamicInstancedReference](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Context.Path.Top().Property)) { UObject* ReferencedObject = ObjectProperty->GetObjectPropertyValue(Context.Data.PropertyData); if (ReferencedObject && (ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference) || IsDynamicInstancedReference(ReferencedObject))) { // Make a deep copy UObject* DuplicatedObject = DuplicateObject(ReferencedObject, ReferencedObject->GetOuter()); ObjectProperty->SetObjectPropertyValue(Context.Data.PropertyData, DuplicatedObject); } // Continue on to the next property/item. return EPropertyVisitorControlFlow::StepOver; } // In the case of container/optional properties, this will recurse into any inner value(s). return EPropertyVisitorControlFlow::StepInto; })
```

<a id="sym-1080793"></a>

## FPropertyNode::DuplicateArrayEntry::__anonff00593c0402

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4012 · function

```
FPropertyNode::DuplicateArrayEntry::__anonff00593c0402(const UObject* ReferencedObject)
```

Лямбда AST · строки 4012–4014

```
4011 Захват лямбды — [bHasDynamicInstancedReferences, ModifiedObject]
4013 Возвращает bHasDynamicInstancedReferences && ReferencedObject->IsInOuter(ModifiedObject)
```

<a id="sym-1080794"></a>

## FPropertyNode::DuplicateArrayEntry::__anonff00593c0502

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4023 · function

```
EPropertyVisitorControlFlow FPropertyNode::DuplicateArrayEntry::__anonff00593c0502(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 4023–4040

```
4022 Захват лямбды — [&IsDynamicInstancedReference]
4024 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Context.Path.Top().Property))
4026   Объявляет — UObject* ReferencedObject = ObjectProperty->GetObjectPropertyValue(Context.Data.PropertyData);
4027   Если (ReferencedObject && (ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference) || IsDynamicInstancedReference(ReferencedObject)))
4030     Объявляет — UObject* DuplicatedObject = DuplicateObject(ReferencedObject, ReferencedObject->GetOuter());
4031     Вызывает ObjectProperty->SetObjectPropertyValue(Context.Data.PropertyData, DuplicatedObject)
4035   Возвращает EPropertyVisitorControlFlow::StepOver
4039 Возвращает EPropertyVisitorControlFlow::StepInto
```

<a id="sym-1080795"></a>

## FPropertyNode::PropagateContainerPropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4043 · function

```
void FPropertyNode::PropagateContainerPropertyChange(UObject * ModifiedObject,const void * OriginalContainerAddr,const TArray<UObject * > & AffectedInstances,EPropertyArrayChangeType::Type ChangeType,int32 Index,int32 SwapIndex)
```

AST · строки 4043–4186

```
4045 Вызывает check(OriginalContainerAddr)
4047 Объявляет — FProperty* NodeProperty = GetProperty();
4049 Объявляет — FPropertyNode* ParentPropertyNode = GetParentNode();
4051 Объявляет — FProperty* ConvertedProperty = NULL;
4053 Если (ChangeType == EPropertyArrayChangeType::Add || ChangeType == EPropertyArrayChangeType::Clear)
4055   Записывает в ConvertedProperty значение NodeProperty
4057 Иначе
4059   Записывает в ConvertedProperty значение NodeProperty->GetOwner<FProperty>()
4062 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ConvertedProperty);
4063 Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(ConvertedProperty);
4064 Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(ConvertedProperty);
4066 Вызывает check(ArrayProperty || SetProperty || MapProperty)
4068 Объявляет — FPropertyNode* SubobjectPropertyNode = NULL;
4070 Объявляет — UObject* Object = ModifiedObject;
4072 Если (Object->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
4076 Иначе
4076   Если (Object->HasAnyFlags(RF_DefaultSubObject) && Object->GetOuter()->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
4079     Цикл — for (SubobjectPropertyNode = FindObjectItemParent(); SubobjectPropertyNode && !SubobjectPropertyNode->GetProperty(); SubobjectPropertyNode = SubobjectPropertyNode->GetParentNode())
4079       Операция — ;
4080     Если (SubobjectPropertyNode != NULL)
4083       Записывает в Object значение Object->GetOuter()
4087 Перебор — for (UObject* InstanceToChange : AffectedInstances)
4089   Объявляет — uint8* Addr = NULL;
4091   Если (ChangeType == EPropertyArrayChangeType::Add || ChangeType == EPropertyArrayChangeType::Clear)
4093     Записывает в Addr значение GetValueBaseAddressFromObject(InstanceToChange)
4095   Иначе
4097     Записывает в Addr значение ParentPropertyNode->GetValueBaseAddressFromObject(InstanceToChange)
4100   Если (ArrayProperty)
4102     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Addr);
4104     Объявляет — int32 ElementToInitialize = -1;
4105     Выбор ветви — switch (ChangeType)
4107       Ветка EPropertyArrayChangeType::Add
4108         Записывает в ElementToInitialize значение ArrayHelper.AddValue()
4109         Выходит из ближайшего цикла или switch — break;
4110       Ветка EPropertyArrayChangeType::Clear
4111         Вызывает ArrayHelper.EmptyValues()
4112         Выходит из ближайшего цикла или switch — break;
4113       Ветка EPropertyArrayChangeType::Insert
4114         Вызывает ArrayHelper.InsertValues(ArrayIndex, 1)
4115         Записывает в ElementToInitialize значение ArrayIndex
4116         Выходит из ближайшего цикла или switch — break;
4117       Ветка EPropertyArrayChangeType::Delete
4118         Вызывает ArrayHelper.RemoveValues(ArrayIndex, 1)
4119         Выходит из ближайшего цикла или switch — break;
4120       Ветка EPropertyArrayChangeType::Duplicate
4121         Вызывает DuplicateArrayEntry(InstanceToChange, NodeProperty, ArrayHelper, ArrayIndex)
4122         Выходит из ближайшего цикла или switch — break;
4123       Ветка EPropertyArrayChangeType::Swap
4124         Если (SwapIndex != INDEX_NONE)
4126           Вызывает ArrayHelper.SwapValues(Index, SwapIndex)
4128         Выходит из ближайшего цикла или switch — break;
4132   Иначе
4132     Если (SetProperty)
4134       Объявляет — FScriptSetHelper SetHelper(SetProperty, Addr);
4136       Объявляет — int32 ElementToInitialize = -1;
4137       Выбор ветви — switch (ChangeType)
4139         Ветка EPropertyArrayChangeType::Add
4140           Записывает в ElementToInitialize значение SetHelper.AddDefaultValue_Invalid_NeedsRehash()
4141           Вызывает SetHelper.Rehash()
4142           Выходит из ближайшего цикла или switch — break;
4143         Ветка EPropertyArrayChangeType::Clear
4144           Вызывает SetHelper.EmptyElements()
4145           Выходит из ближайшего цикла или switch — break;
4146         Ветка EPropertyArrayChangeType::Insert
4147           Вызывает check(false)
4148           Выходит из ближайшего цикла или switch — break;
4149         Ветка EPropertyArrayChangeType::Delete
4150           Вызывает SetHelper.RemoveAt(SetHelper.FindInternalIndex(ArrayIndex))
4151           Вызывает SetHelper.Rehash()
4152           Выходит из ближайшего цикла или switch — break;
4153         Ветка EPropertyArrayChangeType::Duplicate
4154           Вызывает check(false)
4155           Выходит из ближайшего цикла или switch — break;
4158     Иначе
4158       Если (MapProperty)
4160         Объявляет — FScriptMapHelper MapHelper(MapProperty, Addr);
4163         Объявляет — int32 ElementToInitialize = -1;
4164         Выбор ветви — switch (ChangeType)
4166           Ветка EPropertyArrayChangeType::Add
4167             Записывает в ElementToInitialize значение MapHelper.AddDefaultValue_Invalid_NeedsRehash()
4168             Вызывает MapHelper.Rehash()
4169             Выходит из ближайшего цикла или switch — break;
4170           Ветка EPropertyArrayChangeType::Clear
4171             Вызывает MapHelper.EmptyValues()
4172             Выходит из ближайшего цикла или switch — break;
4173           Ветка EPropertyArrayChangeType::Insert
4174             Вызывает check(false)
4175             Выходит из ближайшего цикла или switch — break;
4176           Ветка EPropertyArrayChangeType::Delete
4177             Вызывает MapHelper.RemoveAt(MapHelper.FindInternalIndex(ArrayIndex))
4178             Вызывает MapHelper.Rehash()
4179             Выходит из ближайшего цикла или switch — break;
4180           Ветка EPropertyArrayChangeType::Duplicate
4181             Вызывает check(false)
4182             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1080796"></a>

## FPropertyNode::PropagatePropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4188 · function

```
void FPropertyNode::PropagatePropertyChange(UObject * ModifiedObject,const TCHAR * NewValue,const FString & PreviousValue)
```

AST · строки 4188–4318

```
4190 Объявляет — TArray<UObject*> ArchetypeInstances, ObjectsToChange;
4191 Объявляет — FPropertyNode* SubobjectPropertyNode = NULL;
4192 Объявляет — UObject* Object = ModifiedObject;
4194 Если (HasNodeFlags(EPropertyNodeFlags::IsSparseClassData))
4198   Если (ensure(Object->HasAnyFlags(RF_ClassDefaultObject)))
4200     Объявляет — TArray<UClass*> Children;
4201     Вызывает GetDerivedClasses(Object->GetClass(), Children)
4202     Перебор — for (UClass* ChildClass : Children)
4204       Если (ChildClass->GetDefaultObject(false) && !ChildClass->GetPackage()->HasAnyFlags(RF_Transient))
4207         Вызывает ArchetypeInstances.Add(ChildClass->GetDefaultObject(false))
4212 Иначе
4212   Если (Object->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
4215     Вызывает Object->GetArchetypeInstances(ArchetypeInstances)
4217   Иначе
4217     Если (Object->HasAnyFlags(RF_DefaultSubObject) && Object->GetOuter()->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
4220       Цикл — for (SubobjectPropertyNode = FindObjectItemParent(); SubobjectPropertyNode && !SubobjectPropertyNode->GetProperty(); SubobjectPropertyNode = SubobjectPropertyNode->GetParentNode())
4220         Операция — ;
4221       Если (SubobjectPropertyNode != NULL)
4224         Записывает в Object значение Object->GetOuter()
4225         Вызывает Object->GetArchetypeInstances(ArchetypeInstances)
4229 Объявляет — static const FName FNAME_EditableWhenInherited = GET_MEMBER_NAME_CHECKED(UActorComponent,bEditableWhenInherited);
4230 Если (GetProperty()->GetFName() == FNAME_EditableWhenInherited && ModifiedObject->IsA<UActorComponent>() && FString(TEXT("False")) == NewValue)
4232   Вызывает FBlueprintEditorUtils::HandleDisableEditableWhenInherited(ModifiedObject, ArchetypeInstances)
4235 Объявляет — FPropertyNode* Parent = GetParentNode();
4236 Объявляет — FProperty* ParentProp = Parent->GetProperty();
4237 Объявляет — FArrayProperty* ParentArrayProp = CastField<FArrayProperty>(ParentProp);
4238 Объявляет — FMapProperty* ParentMapProp = CastField<FMapProperty>(ParentProp);
4239 Объявляет — FSetProperty* ParentSetProp = CastField<FSetProperty>(ParentProp);
4240 Объявляет — FProperty* Prop = GetProperty();
4242 Если (ParentArrayProp && ParentArrayProp->Inner != Prop)
4244   Записывает в ParentArrayProp значение nullptr
4247 Если (ParentMapProp && ParentMapProp->KeyProp != Prop && ParentMapProp->ValueProp != Prop)
4249   Записывает в ParentMapProp значение nullptr
4252 Если (ParentSetProp && ParentSetProp->ElementProp != Prop)
4254   Записывает в ParentSetProp значение nullptr
4257 Вызывает ObjectsToChange.Push(Object)
4259 Цикл с условием — while (ObjectsToChange.Num() > 0)
4261   Вызывает check(ObjectsToChange.Num() > 0)
4264   Объявляет — UObject* ObjToChange = ObjectsToChange[0];
4265   Объявляет — UObject* ActualObjToChange = NULL;
4266   Вызывает ObjectsToChange.RemoveAt(0)
4268   Если (SubobjectPropertyNode)
4272     Записывает в ActualObjToChange значение *(UObject**)SubobjectPropertyNode->GetValueBaseAddressFromObject(ObjToChange)
4274   Иначе
4276     Записывает в ActualObjToChange значение ObjToChange
4279   Если (ActualObjToChange != ModifiedObject)
4281     Объявляет — uint8* DestSimplePropAddr = GetValueBaseAddressFromObject(ActualObjToChange);
4282     Если (DestSimplePropAddr != nullptr)
4284       Объявляет — FProperty* ComplexProperty = Prop;
4285       Объявляет — TSharedPtr<FPropertyNode> ComplexPropertyNode = AsShared();
4286       Если (ParentArrayProp || ParentMapProp || ParentSetProp)
4288         Записывает в ComplexProperty значение ParentProp
4289         Записывает в ComplexPropertyNode значение ParentNodeWeakPtr.Pin()
4292       Объявляет — const uint8* DestComplexPropAddr = ComplexPropertyNode->GetValueBaseAddressFromObject(ActualObjToChange);
4294       Объявляет — FString ActualCurrentValue;
4295       Вызывает ComplexProperty->ExportText_Direct(ActualCurrentValue, DestComplexPropAddr, DestComplexPropAddr, ActualObjToChange, PPF_ForDiff)
4297       Объявляет — const bool bShouldImport = ActualCurrentValue.Equals(PreviousValue, ESearchCase::CaseSensitive);
4300       Если (bShouldImport)
4302         Вызывает Prop->ImportText_Direct(NewValue, DestSimplePropAddr, ActualObjToChange, PPF_InstanceSubobjects)
4307   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
4309     Объявляет — UObject* Obj = ArchetypeInstances[InstanceIndex];
4311     Если (GetArchetype(Obj) == ObjToChange)
4313       Вызывает ObjectsToChange.Push(Obj)
4314       Вызывает ArchetypeInstances.RemoveAt(InstanceIndex--)
```

<a id="sym-1080797"></a>

## FPropertyNode::AddRestriction

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4320 · function

```
void FPropertyNode::AddRestriction(TSharedRef<const class FPropertyRestriction> Restriction)
```

Передаёт управление Restrictions.AddUnique с аргументами Restriction. Сам вызов записан как отдельная инструкция.

AST · строки 4320–4323

```
4322 Вызывает Restrictions.AddUnique(Restriction)
```

<a id="sym-1080798"></a>

## FPropertyNode::IsHidden

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4325 · function

```
bool FPropertyNode::IsHidden(const FString & Value,TArray<FText> * OutReasons) const
```

AST · строки 4325–4346

```
4327 Объявляет — bool bIsHidden = false;
4328 Цикл — for( auto It = Restrictions.CreateConstIterator() ; It ; ++It )
4330   Объявляет — TSharedRef<const FPropertyRestriction> Restriction = (*It);
4331   Если ( Restriction->IsValueHidden(Value) )
4333     Записывает в bIsHidden значение true
4334     Если (OutReasons)
4336       Вызывает OutReasons->Add(Restriction->GetReason())
4338     Иначе
4340       Выходит из ближайшего цикла или switch — break;
4345 Возвращает bIsHidden
```

<a id="sym-1080799"></a>

## FPropertyNode::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4348 · function

```
bool FPropertyNode::IsDisabled(const FString & Value,TArray<FText> * OutReasons) const
```

AST · строки 4348–4368

```
4350 Объявляет — bool bIsDisabled = false;
4351 Перебор — for (const TSharedRef<const FPropertyRestriction>& Restriction : Restrictions)
4353   Если ( Restriction->IsValueDisabled(Value) )
4355     Записывает в bIsDisabled значение true
4356     Если (OutReasons)
4358       Вызывает OutReasons->Add(Restriction->GetReason())
4360     Иначе
4362       Выходит из ближайшего цикла или switch — break;
4367 Возвращает bIsDisabled
```

<a id="sym-1080800"></a>

## FPropertyNode::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4370 · function

```
bool FPropertyNode::IsRestricted(const FString & Value,TArray<FText> & OutReasons) const
```

AST · строки 4370–4375

```
4372 Объявляет — const bool bIsHidden = IsHidden(Value, &OutReasons);
4373 Объявляет — const bool bIsDisabled = IsDisabled(Value, &OutReasons);
4374 Возвращает (bIsHidden || bIsDisabled)
```

<a id="sym-1080801"></a>

## FPropertyNode::GenerateRestrictionToolTip

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4377 · function

```
bool FPropertyNode::GenerateRestrictionToolTip(const FString & Value,FText & OutTooltip) const
```

AST · строки 4377–4400

```
4379 Объявляет — static FText ToolTipFormat = NSLOCTEXT("PropertyRestriction", "TooltipFormat ", "{0}{1}");
4380 Объявляет — static FText MultipleRestrictionsToolTopAdditionFormat = NSLOCTEXT("PropertyRestriction", "MultipleRestrictionToolTipAdditionFormat ", "({0} restrictions...)");
4382 Объявляет — TArray<FText> Reasons;
4383 Объявляет — const bool bRestricted = IsRestricted(Value, Reasons);
4385 Объявляет — FText Ret;
4386 Если ( bRestricted && Reasons.Num() > 0 )
4388   Если ( Reasons.Num() > 1 )
4390     Объявляет — FText NumberOfRestrictions = FText::AsNumber(Reasons.Num());
4392     Записывает в OutTooltip значение FText::Format(ToolTipFormat, Reasons[0], FText::Format(MultipleRestrictionsToolTopAdditionFormat,NumberOfRestrictions))
4394   Иначе
4396     Записывает в OutTooltip значение FText::Format(ToolTipFormat, Reasons[0], FText())
4399 Возвращает bRestricted
```

<a id="sym-1080802"></a>

## FComplexPropertyNode::SetDisplayNameOverride

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4402 · function

```
void FComplexPropertyNode::SetDisplayNameOverride(const FText & InDisplayNameOverride)
```

Выполняет присваивание DisplayNameOverride из InDisplayNameOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4402–4405

```
4404 Записывает в DisplayNameOverride значение InDisplayNameOverride
```

<a id="sym-1080803"></a>

## FComplexPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/PropertyNode.cpp, строка 4407 · function

```
FText FComplexPropertyNode::GetDisplayName() const
```

AST · строки 4407–4415

```
4409 Если (!DisplayNameOverride.IsEmpty())
4411   Возвращает DisplayNameOverride
4414 Возвращает FPropertyNode::GetDisplayName()
```

<a id="sym-1080804"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPropertyNode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1080805"></a>

## FPropertySettings::Get

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 103 · prototype

```
FPropertySettings & FPropertySettings::Get()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080666)

<a id="sym-1080806"></a>

## FPropertySettings::ShowFriendlyPropertyNames

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 104 · function

```
bool FPropertySettings::ShowFriendlyPropertyNames() const
```

AST · строки 104–104

```
104 Возвращает bShowFriendlyPropertyNames
```

<a id="sym-1080807"></a>

## FPropertySettings::ShowHiddenProperties

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 105 · function

```
bool FPropertySettings::ShowHiddenProperties() const
```

AST · строки 105–105

```
105 Возвращает bShowHiddenProperties
```

<a id="sym-1080808"></a>

## FPropertySettings::ExpandDistributions

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 106 · function

```
bool FPropertySettings::ExpandDistributions() const
```

AST · строки 106–106

```
106 Возвращает bExpandDistributions
```

<a id="sym-1080809"></a>

## FPropertySettings::FPropertySettings

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 108 · prototype

```
FPropertySettings::FPropertySettings()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080667)

<a id="sym-1080810"></a>

## FAddressPair::FAddressPair

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 117 · function

```
FAddressPair::FAddressPair(const UObject * InObject,uint8 * Address,bool bInIsStruct)
```

AST · строки 117–121

```
118 Инициализирует — : Object( InObject) , ReadAddress( Address ) , bIsStruct(bInIsStruct)
121 Пустое тело функции.
```

<a id="sym-1080811"></a>

## FReadAddressListData::FReadAddressListData

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 132 · function

```
FReadAddressListData::FReadAddressListData()
```

AST · строки 132–136

```
133 Инициализирует — : bAllValuesTheSame( false ) , bRequiresCache( true )
135 Пустое тело функции.
```

<a id="sym-1080812"></a>

## FReadAddressListData::Add

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 137 · function

```
void FReadAddressListData::Add(const UObject * Object,uint8 * Address,bool bIsStruct=false)
```

AST · строки 137–140

```
139 Вызывает ReadAddresses.Add(FAddressPair(Object, Address, bIsStruct))
```

<a id="sym-1080813"></a>

## FReadAddressListData::Num

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 142 · function

```
int32 FReadAddressListData::Num() const
```

Возвращает результат ReadAddresses.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает ReadAddresses.Num()
```

<a id="sym-1080814"></a>

## FReadAddressListData::GetAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 147 · function

```
uint8 * FReadAddressListData::GetAddress(int32 Index)
```

AST · строки 147–151

```
149 Объявляет — const FAddressPair& Pair = ReadAddresses[Index];
150 Возвращает (Pair.Object.IsValid() || Pair.bIsStruct) ? Pair.ReadAddress : 0
```

<a id="sym-1080815"></a>

## FReadAddressListData::GetObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 153 · function

```
const UObject * FReadAddressListData::GetObject(int32 Index)
```

AST · строки 153–157

```
155 Объявляет — const FAddressPair& Pair = ReadAddresses[Index];
156 Возвращает Pair.Object.Get()
```

<a id="sym-1080816"></a>

## FReadAddressListData::IsValidIndex

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 159 · function

```
bool FReadAddressListData::IsValidIndex(int32 Index) const
```

Возвращает результат ReadAddresses.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает ReadAddresses.IsValidIndex(Index)
```

<a id="sym-1080817"></a>

## FReadAddressListData::Reset

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 164 · function

```
void FReadAddressListData::Reset()
```

AST · строки 164–169

```
166 Вызывает ReadAddresses.Reset()
167 Записывает в bAllValuesTheSame значение false
168 Записывает в bRequiresCache значение true
```

<a id="sym-1080818"></a>

## FReadAddressList::FReadAddressList

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 184 · function

```
FReadAddressList::FReadAddressList()
```

AST · строки 184–186

```
185 Инициализирует — : ReadAddressListData(nullptr)
186 Пустое тело функции.
```

<a id="sym-1080819"></a>

## FReadAddressList::Num

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 188 · function

```
int32 FReadAddressList::Num() const
```

AST · строки 188–191

```
190 Возвращает (ReadAddressListData != nullptr) ? ReadAddressListData->Num() : 0
```

<a id="sym-1080820"></a>

## FReadAddressList::GetAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 193 · function

```
uint8 * FReadAddressList::GetAddress(int32 Index)
```

Возвращает результат ReadAddressListData->GetAddress с аргументами  Index . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает ReadAddressListData->GetAddress( Index )
```

<a id="sym-1080821"></a>

## FReadAddressList::GetObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 198 · function

```
const UObject * FReadAddressList::GetObject(int32 Index)
```

Возвращает результат ReadAddressListData->GetObject с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает ReadAddressListData->GetObject(Index)
```

<a id="sym-1080822"></a>

## FReadAddressList::IsValidIndex

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 203 · function

```
bool FReadAddressList::IsValidIndex(int32 Index) const
```

Возвращает результат ReadAddressListData->IsValidIndex с аргументами  Index . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает ReadAddressListData->IsValidIndex( Index )
```

<a id="sym-1080823"></a>

## FReadAddressList::Reset

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 208 · function

```
void FReadAddressList::Reset()
```

AST · строки 208–214

```
210 Если (ReadAddressListData != nullptr)
212   Вызывает ReadAddressListData->Reset()
```

<a id="sym-1080824"></a>

## FPropertyNodeInitParams::FPropertyNodeInitParams

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 256 · function

```
FPropertyNodeInitParams::FPropertyNodeInitParams()
```

AST · строки 256–267

```
257 Инициализирует — : ParentNode(nullptr) , Property(nullptr) , ArrayOffset(0) , ArrayIndex( INDEX_NONE ) , bAllowChildren( true ) , bForceHiddenPropertyVisibility( false ) , bCreateCategoryNodes( true ) , bCreateDisableEditOnInstanceNodes( true ) , bResolveInstanceDataObjects(false) , IsSparseProperty( EIsSparseDataProperty::Inherit )
267 Пустое тело функции.
```

<a id="sym-1080825"></a>

## FPropertyNodeEditStack::FMemoryFrame::FMemoryFrame

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 312 · prototype

```
FPropertyNodeEditStack::FMemoryFrame::FMemoryFrame()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1080826"></a>

## FPropertyNodeEditStack::FMemoryFrame::FMemoryFrame

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 313 · function

```
FPropertyNodeEditStack::FMemoryFrame::FMemoryFrame(const FProperty * InProperty,uint8 * InMemory)
```

AST · строки 313–317

```
314 Инициализирует — : Property(InProperty) , Memory(InMemory)
316 Пустое тело функции.
```

<a id="sym-1080827"></a>

## FPropertyNodeEditStack::FPropertyNodeEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 330 · prototype

```
FPropertyNodeEditStack::FPropertyNodeEditStack(const FPropertyNode * InNode,const UObject * InObj=nullptr)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080690)

Комментарий исходника

```
Constructs property stack for the specified node
InNode Property node to construct the stack for
InObj Optional Object instance that contains the property being modified (if not provided the root container pointer will be acquired from the provided node hierarchy)
```

<a id="sym-1080828"></a>

## FPropertyNodeEditStack::FPropertyNodeEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 331 · prototype

```
FPropertyNodeEditStack::FPropertyNodeEditStack()
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1080829"></a>

## FPropertyNodeEditStack::~FPropertyNodeEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 332 · prototype

```
FPropertyNodeEditStack::~FPropertyNodeEditStack()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080695)

<a id="sym-1080830"></a>

## FPropertyNodeEditStack::operator =

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 334 · prototype

```
FPropertyNodeEditStack & FPropertyNodeEditStack::operator =(const FPropertyNodeEditStack & Other)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1080831"></a>

## FPropertyNodeEditStack::FPropertyNodeEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 335 · prototype

```
FPropertyNodeEditStack::FPropertyNodeEditStack(const FPropertyNodeEditStack & Other)
```

Явное объявление · строки 335–335

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1080832"></a>

## FPropertyNodeEditStack::Initialize

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 342 · prototype

```
FPropertyAccess::Result FPropertyNodeEditStack::Initialize(const FPropertyNode * InNode,const UObject * InObj)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080691)

Комментарий исходника

```
Initializes property stack for the specified node
InNode Property node to construct the stack for
InObj Object instance that contains the property being modified
```

<a id="sym-1080833"></a>

## FPropertyNodeEditStack::GetDirectPropertyAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 348 · function

```
uint8 * FPropertyNodeEditStack::GetDirectPropertyAddress()
```

AST · строки 348–351

```
350 Возвращает MemoryStack.Last().Memory
```

<a id="sym-1080834"></a>

## FPropertyNodeEditStack::CommitChanges

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 356 · prototype

```
void FPropertyNodeEditStack::CommitChanges()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080693)

Комментарий исходника

```
Commits all modifications to temporarily allocated property values back to the actual member variables using setters and getters where available
```

<a id="sym-1080835"></a>

## FPropertyNodeEditStack::IsValid

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 359 · function

```
bool FPropertyNodeEditStack::IsValid() const
```

AST · строки 359–362

```
361 Возвращает MemoryStack.Num() > 0
```

<a id="sym-1080836"></a>

## FPropertyNodeEditStack::InitializeInternal

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 366 · prototype

```
FPropertyAccess::Result FPropertyNodeEditStack::InitializeInternal(const FPropertyNode * InNode,const UObject * InObj)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080692)

<a id="sym-1080837"></a>

## FPropertyNodeEditStack::Cleanup

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 367 · prototype

```
void FPropertyNodeEditStack::Cleanup()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080694)

<a id="sym-1080838"></a>

## FPropertyNode::FPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 379 · prototype

```
FPropertyNode::FPropertyNode()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080670)

<a id="sym-1080839"></a>

## FPropertyNode::~FPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 380 · prototype

```
FPropertyNode::~FPropertyNode()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080671)

<a id="sym-1080840"></a>

## FPropertyNode::InitNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 386 · prototype

```
void FPropertyNode::InitNode(const FPropertyNodeInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080672)

Комментарий исходника

```
Init Tree Node internally (used only derived classes to pass through variables that are common to all nodes
@param InitParams	Parameters for how the node should be initialized
```

<a id="sym-1080841"></a>

## FPropertyNode::RequestRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 391 · function

```
void FPropertyNode::RequestRebuildChildren()
```

Выполняет присваивание bRebuildChildrenRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–391

```
391 Записывает в bRebuildChildrenRequested значение true
```

<a id="sym-1080842"></a>

## FPropertyNode::RebuildChildren

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 396 · prototype

```
void FPropertyNode::RebuildChildren()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080675)

Комментарий исходника

```
Used for rebuilding this nodes children
```

<a id="sym-1080843"></a>

## FPropertyNode::MarkChildrenAsRebuilt

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 401 · prototype

```
void FPropertyNode::MarkChildrenAsRebuilt()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080687)

Комментарий исходника

```
Mark this and all children as having been rebuilt.
```

<a id="sym-1080844"></a>

## FPropertyNode::AddChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 406 · prototype

```
void FPropertyNode::AddChildNode(TSharedPtr<FPropertyNode> InNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080676)

Комментарий исходника

```
For derived windows to be able to add their nodes to the child array
```

<a id="sym-1080845"></a>

## FPropertyNode::RemoveAllChildNodes

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 411 · prototype

```
void FPropertyNode::RemoveAllChildNodes()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080677)

Комментарий исходника

```
Destroys all child nodes under this node
```

<a id="sym-1080846"></a>

## FPropertyNode::ClearCachedReadAddresses

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 416 · prototype

```
void FPropertyNode::ClearCachedReadAddresses(bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080678)

Комментарий исходника

```
Clears cached read address data
```

<a id="sym-1080847"></a>

## FPropertyNode::AsObjectNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 421 · function

```
FObjectPropertyNode * FPropertyNode::AsObjectNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 421–421

```
421 Возвращает nullptr
```

<a id="sym-1080848"></a>

## FPropertyNode::AsObjectNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 422 · function

```
const FObjectPropertyNode * FPropertyNode::AsObjectNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 422–422

```
422 Возвращает nullptr
```

<a id="sym-1080849"></a>

## FPropertyNode::AsComplexNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 427 · function

```
FComplexPropertyNode * FPropertyNode::AsComplexNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 427–427

```
427 Возвращает nullptr
```

<a id="sym-1080850"></a>

## FPropertyNode::AsComplexNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 428 · function

```
const FComplexPropertyNode * FPropertyNode::AsComplexNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 428–428

```
428 Возвращает nullptr
```

<a id="sym-1080851"></a>

## FPropertyNode::AsCategoryNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 433 · function

```
FCategoryPropertyNode * FPropertyNode::AsCategoryNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 433–433

```
433 Возвращает nullptr
```

<a id="sym-1080852"></a>

## FPropertyNode::AsCategoryNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 434 · function

```
const FCategoryPropertyNode * FPropertyNode::AsCategoryNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 434–434

```
434 Возвращает nullptr
```

<a id="sym-1080853"></a>

## FPropertyNode::AsItemPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 439 · function

```
FItemPropertyNode * FPropertyNode::AsItemPropertyNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 439–439

```
439 Возвращает nullptr
```

<a id="sym-1080854"></a>

## FPropertyNode::AsItemPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 440 · function

```
const FItemPropertyNode * FPropertyNode::AsItemPropertyNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 440–440

```
440 Возвращает nullptr
```

<a id="sym-1080855"></a>

## FPropertyNode::FindComplexParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 445 · prototype

```
FComplexPropertyNode * FPropertyNode::FindComplexParent()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080679)

Комментарий исходника

```
Follows the chain of items upwards until it finds the complex property that houses this item.
```

<a id="sym-1080856"></a>

## FPropertyNode::FindComplexParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 446 · prototype

```
const FComplexPropertyNode * FPropertyNode::FindComplexParent() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080680)

<a id="sym-1080857"></a>

## FPropertyNode::FindObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 451 · prototype

```
FObjectPropertyNode * FPropertyNode::FindObjectItemParent()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080681)

Комментарий исходника

```
Follows the chain of items upwards until it finds the object property that houses this item.
```

<a id="sym-1080858"></a>

## FPropertyNode::FindObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 452 · prototype

```
const FObjectPropertyNode * FPropertyNode::FindObjectItemParent() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080682)

<a id="sym-1080859"></a>

## FPropertyNode::FindStructureItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 457 · prototype

```
FStructurePropertyNode * FPropertyNode::FindStructureItemParent()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080683)

Комментарий исходника

```
Follows the chain of items upwards until it finds the structure property that houses this item.
```

<a id="sym-1080860"></a>

## FPropertyNode::FindStructureItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 458 · prototype

```
const FStructurePropertyNode * FPropertyNode::FindStructureItemParent() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080684)

<a id="sym-1080861"></a>

## FPropertyNode::FindRootObjectItemParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 463 · prototype

```
FObjectPropertyNode * FPropertyNode::FindRootObjectItemParent()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080685)

Комментарий исходника

```
Follows the top-most object window that contains this property window item.
```

<a id="sym-1080862"></a>

## FPropertyNode::EnsureDataIsValid

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 468 · prototype

```
EPropertyDataValidationResult FPropertyNode::EnsureDataIsValid()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080688)

Комментарий исходника

```
Used to see if any data has been destroyed from under the property tree.  Should only be called during Tick
```

<a id="sym-1080863"></a>

## FPropertyNode::GetPropertyValueString

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 479 · prototype

```
FPropertyAccess::Result FPropertyNode::GetPropertyValueString(FString & OutString,const bool bAllowAlternateDisplayValue,EPropertyPortFlags PortFlags=PPF_PropertyWindow) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080696)

Комментарий исходника

```
@param OutText						The property formatted in a string
@param bAllowAlternateDisplayValue	Allow the function to potentially use an alternate form more suitable for display in the UI
@param PortFlags						Determines how the property's value is accessed. Defaults to PPF_PropertyWindow
@return true if the value was retrieved successfully
```

<a id="sym-1080864"></a>

## FPropertyNode::GetPropertyValueText

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 486 · prototype

```
FPropertyAccess::Result FPropertyNode::GetPropertyValueText(FText & OutText,const bool bAllowAlternateDisplayValue) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080697)

Комментарий исходника

```
@param OutText			The property formatted in text
@param bAllowAlternateDisplayValue Allow the function to potentially use an alternate form more suitable for display in the UI
@return true if the value was retrieved successfully
```

<a id="sym-1080865"></a>

## FPropertyNode::HasNodeFlags

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 490 · function

```
bool FPropertyNode::HasNodeFlags(const EPropertyNodeFlags::Type InTestFlags) const
```

AST · строки 490–490

```
490 Возвращает (PropertyNodeFlags & InTestFlags) != 0
```

<a id="sym-1080866"></a>

## FPropertyNode::SetNodeFlags

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 496 · prototype

```
void FPropertyNode::SetNodeFlags(const EPropertyNodeFlags::Type InFlags,const bool InOnOff)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080698)

Комментарий исходника

```
Sets the flags used by the window and the root node
@param InFlags - flags to turn on or off
@param InOnOff - whether to toggle the bits on or off
```

<a id="sym-1080867"></a>

## FPropertyNode::FindChildPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 504 · prototype

```
TSharedPtr<FPropertyNode> FPropertyNode::FindChildPropertyNode(const FName InPropertyName,bool bRecurse=false)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080701)

Комментарий исходника

```
Finds a child of this property node

@param InPropertyName	The name of the property to find
@param bRecurse		true if we should recurse into children's children and so on.
```

<a id="sym-1080868"></a>

## FPropertyNode::GetParentNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 509 · function

```
FPropertyNode * FPropertyNode::GetParentNode()
```

AST · строки 509–509

```
509 Возвращает ParentNodeWeakPtr.Pin().Get()
```

<a id="sym-1080869"></a>

## FPropertyNode::GetParentNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 510 · function

```
const FPropertyNode * FPropertyNode::GetParentNode() const
```

AST · строки 510–510

```
510 Возвращает ParentNodeWeakPtr.Pin().Get()
```

<a id="sym-1080870"></a>

## FPropertyNode::GetParentNodeSharedPtr

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 511 · function

```
TSharedPtr<FPropertyNode> FPropertyNode::GetParentNodeSharedPtr()
```

Возвращает результат ParentNodeWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–511

```
511 Возвращает ParentNodeWeakPtr.Pin()
```

<a id="sym-1080871"></a>

## FPropertyNode::GetProperty

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 515 · function

```
FProperty * FPropertyNode::GetProperty()
```

Возвращает результат Property.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает Property.Get()
```

<a id="sym-1080872"></a>

## FPropertyNode::GetProperty

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 516 · function

```
const FProperty * FPropertyNode::GetProperty() const
```

Возвращает результат Property.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–516

```
516 Возвращает Property.Get()
```

<a id="sym-1080873"></a>

## FPropertyNode::GetArrayOffset

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 521 · function

```
int32 FPropertyNode::GetArrayOffset() const
```

AST · строки 521–521

```
521 Возвращает ArrayOffset
```

<a id="sym-1080874"></a>

## FPropertyNode::GetArrayIndex

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 522 · function

```
int32 FPropertyNode::GetArrayIndex() const
```

AST · строки 522–522

```
522 Возвращает ArrayIndex
```

<a id="sym-1080875"></a>

## FPropertyNode::GetNumChildNodes

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 527 · function

```
int32 FPropertyNode::GetNumChildNodes() const
```

Возвращает результат ChildNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает ChildNodes.Num()
```

<a id="sym-1080876"></a>

## FPropertyNode::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 532 · function

```
TSharedPtr<FPropertyNode> & FPropertyNode::GetChildNode(const int32 ChildIndex)
```

Границы Ctags · строки 532–536

```
534 Вызывает check(ChildNodes[ChildIndex].IsValid())
535 Возвращает ChildNodes[ChildIndex]
```

<a id="sym-1080877"></a>

## FPropertyNode::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 541 · function

```
const TSharedPtr<FPropertyNode> & FPropertyNode::GetChildNode(const int32 ChildIndex) const
```

Границы Ctags · строки 541–545

```
543 Вызывает check(ChildNodes[ChildIndex].IsValid())
544 Возвращает ChildNodes[ChildIndex]
```

<a id="sym-1080878"></a>

## FPropertyNode::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 550 · prototype

```
bool FPropertyNode::GetChildNode(const int32 ChildArrayIndex,TSharedPtr<FPropertyNode> & OutChildNode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080699)

Комментарий исходника

```
Returns the Child node whose ArrayIndex matches the supplied ChildIndex
```

<a id="sym-1080879"></a>

## FPropertyNode::GetChildNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 555 · prototype

```
bool FPropertyNode::GetChildNode(const int32 ChildArrayIndex,TSharedPtr<FPropertyNode> & OutChildNode) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080700)

Комментарий исходника

```
Returns the Child node whose ArrayIndex matches the supplied ChildIndex
```

<a id="sym-1080880"></a>

## FPropertyNode::IsPropertyConst

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 560 · prototype

```
bool FPropertyNode::IsPropertyConst() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080703)

Комментарий исходника

```
Returns whether this window's property is read only or has the CPF_EditConst flag.
```

<a id="sym-1080881"></a>

## FPropertyNode::IsEditConst

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 563 · prototype

```
bool FPropertyNode::IsEditConst(const bool bIncludeEditCondition=true) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080704)

Комментарий исходника

```
@return whether this window's property is constant (can't be edited by the user). If bIncludeEditCondition is false, the property is considered editable regardless of the EditCondition result.
```

<a id="sym-1080882"></a>

## FPropertyNode::ShouldSkipSerialization

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 568 · prototype

```
bool FPropertyNode::ShouldSkipSerialization() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080705)

Комментарий исходника

```
Returns whether this window's property should not be serialized (determined by the CPF_SkipSerialization flag).
```

<a id="sym-1080883"></a>

## FPropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 577 · prototype

```
bool FPropertyNode::GetQualifiedName(FString & PathPlusIndex,const bool bWithArrayIndex,const FPropertyNode * StopParent=nullptr,bool bIgnoreCategories=false) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080711)

Комментарий исходника

```
Gets the full name of this node
@param PathPlusIndex - return value with full path of node
@param bWithArrayIndex - If True, adds an array index (where appropriate)
@param StopParent	- Stop at this parent (if any). Does NOT include it in the path
@param bIgnoreCategories - Skip over categories
```

<a id="sym-1080884"></a>

## FPropertyNode::GetReadAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 581 · prototype

```
bool FPropertyNode::GetReadAddress(bool InRequiresSingleSelection,FReadAddressList & OutAddresses,bool bComparePropertyContents=true,bool bObjectForceCompare=false,bool bArrayPropertiesCanDifferInSize=false) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080714)

Комментарий исходника

```
The bArrayPropertiesCanDifferInSize flag is an override for array properties which want to display
e.g. the "Clear" and "Empty" buttons, even though the array properties may differ in the number of elements.
```

<a id="sym-1080885"></a>

## FPropertyNode::GetReadAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 592 · prototype

```
bool FPropertyNode::GetReadAddress(FReadAddressList & OutAddresses) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080715)

Комментарий исходника

```
fills in the OutAddresses array with the addresses of all of the available objects.
@param OutAddresses	Storage array for all of the objects' addresses.
```

<a id="sym-1080886"></a>

## FPropertyNode::GetSingleReadAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 599 · prototype

```
FPropertyAccess::Result FPropertyNode::GetSingleReadAddress(uint8 * & OutValueAddress) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080716)

Комментарий исходника

```
Fills in the OutValueAddress with the address of the value of all the available objects.
If multiple items are selected, this will return a null address unless they are all the same value.
@param OutValueAddress	The address of the item
```

<a id="sym-1080887"></a>

## FPropertyNode::GetSingleObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 606 · prototype

```
FPropertyAccess::Result FPropertyNode::GetSingleObject(UObject * & OutObject) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080717)

Комментарий исходника

```
Fills in the OutObject with the address of the object of all the available objects.
If multiple items are selected, this will return a null address unless they are all the same value.
@param OutObject	The address of the Object
```

<a id="sym-1080888"></a>

## FPropertyNode::GetSingleEditStack

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 612 · prototype

```
FPropertyAccess::Result FPropertyNode::GetSingleEditStack(FPropertyNodeEditStack & OutStack) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080718)

Комментарий исходника

```
Fills in the OutContainer with the address of the container (struct or UObject instance) that owns the property this node represents.
@param OutContainer	The address of the container instance
```

<a id="sym-1080889"></a>

## FPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 617 · prototype

```
bool FPropertyNode::GetReadAddressUncached(const FPropertyNode & InNode,bool InRequiresSingleSelection,FReadAddressListData * OutAddresses,bool bComparePropertyContents=true,bool bObjectForceCompare=false,bool bArrayPropertiesCanDifferInSize=false) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080712)

Комментарий исходника

```
Gets read addresses without accessing cached data.  Is less efficient but gets the must up to date data
```

<a id="sym-1080890"></a>

## FPropertyNode::GetReadAddressUncached

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 618 · prototype

```
bool FPropertyNode::GetReadAddressUncached(const FPropertyNode & InNode,FReadAddressListData & OutAddresses) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080713)

<a id="sym-1080891"></a>

## FPropertyNode::GetValueBaseAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 628 · prototype

```
uint8 * FPropertyNode::GetValueBaseAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct=false) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080722)

Комментарий исходника

```
Calculates the memory address for the data associated with this item's property.  This is typically the value of a FProperty or a UObject address.

@param	StartAddress	the location to use as the starting point for the calculation; typically the address of the object that contains this property.
@param	bIsSparseData	True if StartAddress is pointing to a sidecar structure containing sparse class data, false otherwise

@return	a pointer to a FProperty value or UObject.  (For dynamic arrays, you'd cast this value to an FArray*)
```

<a id="sym-1080892"></a>

## FPropertyNode::GetValueAddress

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 639 · prototype

```
uint8 * FPropertyNode::GetValueAddress(uint8 * StartAddress,bool bIsSparseData,bool bIsStruct=false) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080723)

Комментарий исходника

```
Calculates the memory address for the data associated with this item's value.  For most properties, identical to GetValueBaseAddress.  For items corresponding
to dynamic array elements, the pointer returned will be the location for that element's data.

@param	StartAddress	the location to use as the starting point for the calculation; typically the address of the object that contains this property.
@param	bIsSparseData	True if StartAddress is pointing to a sidecar structure containing sparse class data, false otherwise

@return	a pointer to a FProperty value or UObject.  (For dynamic arrays, you'd cast this value to whatever type is the Inner for the dynamic array)
```

<a id="sym-1080893"></a>

## FPropertyNode::GetStartAddressFromObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 645 · prototype

```
uint8 * FPropertyNode::GetStartAddressFromObject(const UObject * Obj) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080719)

Комментарий исходника

```
Caclulates the memory address for the starting point of the structure that contains the property this node uses.
This will often be Obj but may also point to a sidecar data structure.
```

<a id="sym-1080894"></a>

## FPropertyNode::GetValueBaseAddressFromObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 654 · prototype

```
uint8 * FPropertyNode::GetValueBaseAddressFromObject(const UObject * Obj) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080720)

Комментарий исходника

```
Calculates the memory address for the data associated with this item's property.  This is typically the value of a FProperty or a UObject address.

@param	Obj	The object that contains this property; used as the starting point for the calculation

@return	a pointer to a FProperty value or UObject.  (For dynamic arrays, you'd cast this value to an FArray*)
```

<a id="sym-1080895"></a>

## FPropertyNode::GetValueAddressFromObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 664 · prototype

```
uint8 * FPropertyNode::GetValueAddressFromObject(const UObject * Obj) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080721)

Комментарий исходника

```
Calculates the memory address for the data associated with this item's value.  For most properties, identical to GetValueBaseAddress.  For items corresponding
to dynamic array elements, the pointer returned will be the location for that element's data.

@param	Obj	The object that contains this property; used as the starting point for the calculation

@return	a pointer to a FProperty value or UObject.  (For dynamic arrays, you'd cast this value to whatever type is the Inner for the dynamic array)
```

<a id="sym-1080896"></a>

## FPropertyNode::SetDisplayNameOverride

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 669 · function

```
void FPropertyNode::SetDisplayNameOverride(const FText & InDisplayNameOverride)
```

AST · строки 669–669

```
669 Пустое тело функции.
```

<a id="sym-1080897"></a>

## FPropertyNode::SetFavorite

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 674 · function

```
void FPropertyNode::SetFavorite(bool FavoriteValue)
```

AST · строки 674–674

```
674 Пустое тело функции.
```

<a id="sym-1080898"></a>

## FPropertyNode::IsFavorite

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 679 · function

```
bool FPropertyNode::IsFavorite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 679–679

```
679 Возвращает false
```

<a id="sym-1080899"></a>

## FPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 684 · function

```
FText FPropertyNode::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–684

```
684 Возвращает FText::GetEmpty()
```

<a id="sym-1080900"></a>

## FPropertyNode::SetToolTipOverride

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 689 · function

```
void FPropertyNode::SetToolTipOverride(const FText & InToolTipOverride)
```

AST · строки 689–689

```
689 Пустое тело функции.
```

<a id="sym-1080901"></a>

## FPropertyNode::GetToolTipText

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 694 · function

```
FText FPropertyNode::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает FText::GetEmpty()
```

<a id="sym-1080902"></a>

## FPropertyNode::GetDiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 699 · prototype

```
bool FPropertyNode::GetDiffersFromDefault()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080749)

Комментарий исходника

```
If there is a property, sees if it matches.  Otherwise sees if the entire parent structure matches
```

<a id="sym-1080903"></a>

## FPropertyNode::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 704 · prototype

```
FText FPropertyNode::GetResetToDefaultLabel()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080753)

Комментарий исходника

```
@return The label for displaying a reset to default value
```

<a id="sym-1080904"></a>

## FPropertyNode::IsReorderable

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 709 · prototype

```
bool FPropertyNode::IsReorderable()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080754)

Комментарий исходника

```
@return If this property node is associated with a property that can be reordered within an array
```

<a id="sym-1080905"></a>

## FPropertyNode::IsChildOfFavorite

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 712 · prototype

```
bool FPropertyNode::IsChildOfFavorite() const
```

Комментарий исходника

```
Walks up the hierarchy and return true if any parent node is a favorite
```

<a id="sym-1080906"></a>

## FPropertyNode::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 714 · prototype

```
void FPropertyNode::NotifyPreChange(FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080762)

<a id="sym-1080907"></a>

## FPropertyNode::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 715 · prototype

```
void FPropertyNode::NotifyPreChange(FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook,const TSet<UObject * > & AffectedInstances)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080763)

<a id="sym-1080908"></a>

## FPropertyNode::NotifyPreChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 716 · prototype

```
void FPropertyNode::NotifyPreChange(FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook,TSet<UObject * > && AffectedInstances)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080764)

<a id="sym-1080909"></a>

## FPropertyNode::NotifyPostChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 718 · prototype

```
void FPropertyNode::NotifyPostChange(FPropertyChangedEvent & InPropertyChangedEvent,FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080766)

<a id="sym-1080910"></a>

## FPropertyNode::DECLARE_EVENT

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 720 · prototype

```
FPropertyNode::DECLARE_EVENT(FPropertyNode,FPropertyChildrenRebuiltEvent)
```

Явное объявление · строки 720–720

```
Объявляет событие. Аргументы объявления — (FPropertyNode,FPropertyChildrenRebuiltEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1080911"></a>

## FPropertyNode::SetOnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 721 · prototype

```
FDelegateHandle FPropertyNode::SetOnRebuildChildren(const FSimpleDelegate & InOnRebuildChildren)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080777)

<a id="sym-1080912"></a>

## FPropertyNode::OnRebuildChildren

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 722 · function

```
FPropertyChildrenRebuiltEvent & FPropertyNode::OnRebuildChildren()
```

Границы Ctags · строки 722–722

```
722 Возвращает OnRebuildChildrenEvent
```

<a id="sym-1080913"></a>

## FPropertyNode::PropagatePropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 731 · prototype

```
void FPropertyNode::PropagatePropertyChange(UObject * ModifiedObject,const TCHAR * NewValue,const FString & PreviousValue)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080796)

Комментарий исходника

```
Propagates the property change to all instances of an archetype

@param	ModifiedObject	Object which property has been modified
@param	NewValue		New value of the property
@param	PreviousValue	Value of the property before the modification
```

<a id="sym-1080914"></a>

## FPropertyNode::PropagateContainerPropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 741 · prototype

```
void FPropertyNode::PropagateContainerPropertyChange(UObject * ModifiedObject,const void * OriginalContainerAddr,EPropertyArrayChangeType::Type ChangeType,int32 Index,int32 SwapIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080790)

Комментарий исходника

```
Propagates the property change of a container property to all instances of an archetype

@param	ModifiedObject				Object which property has been modified
@param	OriginalContainerAddr		Original address holding the container value before the modification
@param	ChangeType					In which way was the container modified
@param	Index						Index of the modified item
```

<a id="sym-1080915"></a>

## FPropertyNode::DuplicateArrayEntry

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 747 · prototype

```
void FPropertyNode::DuplicateArrayEntry(UObject * ModifiedObject,FProperty * NodeProperty,FScriptArrayHelper & ArrayHelper,int32 Index)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080792)

Комментарий исходника

```
Helper function to centralize logic for duplcating an array entry and ensuring that instanced object references are correctly handled
```

<a id="sym-1080916"></a>

## FPropertyNode::GatherInstancesAffectedByContainerPropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 757 · prototype

```
void FPropertyNode::GatherInstancesAffectedByContainerPropertyChange(UObject * ModifiedObject,const void * OriginalContainerAddr,EPropertyArrayChangeType::Type ChangeType,TArray<UObject * > & OutAffectedInstances)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080791)

Комментарий исходника

```
Gather the list of all instances that will be affected by a container property change

@param	ModifiedObject				Object which property has been modified
@param	OriginalContainerAddr		Original address holding the container value before the modification
@param	ChangeType					In which way is the container modified
@param	OutAffectedInstances		Instances affected by the property change
```

<a id="sym-1080917"></a>

## FPropertyNode::PropagateContainerPropertyChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 768 · prototype

```
void FPropertyNode::PropagateContainerPropertyChange(UObject * ModifiedObject,const void * OriginalContainerAddr,const TArray<UObject * > & AffectedInstances,EPropertyArrayChangeType::Type ChangeType,int32 Index,int32 SwapIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080795)

Комментарий исходника

```
Propagates the property change of a container property to the provided archetype instances

@param	ModifiedObject				Object which property has been modified
@param	OriginalContainerAddr		Original address holding the container value before the modification
@param	AffectedInstances			Instances affected by the property change
@param	ChangeType					In which way was the container modified
@param	Index						Index of the modified item
```

<a id="sym-1080918"></a>

## FPropertyNode::DECLARE_EVENT

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 772 · prototype

```
FPropertyNode::DECLARE_EVENT(FPropertyNode,FPropertyValueChangedEvent)
```

Явное объявление · строки 772–772

```
Объявляет событие. Аргументы объявления — (FPropertyNode,FPropertyValueChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1080919"></a>

## FPropertyNode::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 774 · function

```
FPropertyNode::DECLARE_MULTICAST_DELEGATE_OneParam(FPropertyValueChangedWithData,const FPropertyChangedEvent &)
```

Границы Ctags · строки 774–775

```
775 Возвращает PropertyValueChangedEvent
```

<a id="sym-1080920"></a>

## FPropertyNode::OnPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 776 · function

```
FPropertyValueChangedWithData & FPropertyNode::OnPropertyValueChangedWithData()
```

Границы Ctags · строки 776–776

```
776 Возвращает PropertyValueChangedDelegate
```

<a id="sym-1080921"></a>

## FPropertyNode::OnChildPropertyValueChanged

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 779 · function

```
FPropertyValueChangedEvent & FPropertyNode::OnChildPropertyValueChanged()
```

Границы Ctags · строки 779–779

```
779 Возвращает ChildPropertyValueChangedEvent
```

<a id="sym-1080922"></a>

## FPropertyNode::OnChildPropertyValueChangedWithData

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 780 · function

```
FPropertyValueChangedWithData & FPropertyNode::OnChildPropertyValueChangedWithData()
```

Границы Ctags · строки 780–780

```
780 Возвращает ChildPropertyValueChangedDelegate
```

<a id="sym-1080923"></a>

## FPropertyNode::DECLARE_EVENT

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 783 · prototype

```
FPropertyNode::DECLARE_EVENT(FPropertyNode,FPropertyValuePreChangeEvent)
```

Явное объявление · строки 783–783

```
Объявляет событие. Аргументы объявления — (FPropertyNode,FPropertyValuePreChangeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1080924"></a>

## FPropertyNode::OnPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 784 · function

```
FPropertyValuePreChangeEvent & FPropertyNode::OnPropertyValuePreChange()
```

Границы Ctags · строки 784–784

```
784 Возвращает PropertyValuePreChangeEvent
```

<a id="sym-1080925"></a>

## FPropertyNode::OnChildPropertyValuePreChange

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 787 · function

```
FPropertyValuePreChangeEvent & FPropertyNode::OnChildPropertyValuePreChange()
```

Границы Ctags · строки 787–787

```
787 Возвращает ChildPropertyValuePreChangeEvent
```

<a id="sym-1080926"></a>

## FPropertyNode::DECLARE_EVENT

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 790 · prototype

```
FPropertyNode::DECLARE_EVENT(FPropertyNode,FPropertyResetToDefaultEvent)
```

Явное объявление · строки 790–790

```
Объявляет событие. Аргументы объявления — (FPropertyNode,FPropertyResetToDefaultEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1080927"></a>

## FPropertyNode::OnPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 791 · function

```
FPropertyResetToDefaultEvent & FPropertyNode::OnPropertyResetToDefault()
```

Границы Ctags · строки 791–791

```
791 Возвращает PropertyResetToDefaultEvent
```

<a id="sym-1080928"></a>

## FPropertyNode::OnCanItemChangeEvent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 797 · function

```
FCanPropertyItemChange & FPropertyNode::OnCanItemChangeEvent()
```

Границы Ctags · строки 797–797

```
797 Возвращает CanItemChangeEvent
```

<a id="sym-1080929"></a>

## FPropertyNode::OnChangeBlockedEvent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 800 · function

```
FPropertyChangeBlocked & FPropertyNode::OnChangeBlockedEvent()
```

Границы Ctags · строки 800–800

```
800 Возвращает ChangeBlockedEvent
```

<a id="sym-1080930"></a>

## FPropertyNode::FilterNodes

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 809 · prototype

```
void FPropertyNode::FilterNodes(const TArray<FString> & InFilterStrings,const bool bParentSeenDueToFiltering=false)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080759)

Комментарий исходника

```
Marks window's seem due to filtering flags
@param InFilterStrings	- List of strings that must be in the property name in order to display
				Empty InFilterStrings means display as normal
				All strings must match in order to be accepted by the filter
@param bParentAllowsVisible - is NOT true for an expander that is NOT expanded
```

<a id="sym-1080931"></a>

## FPropertyNode::ProcessSeenFlags

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 816 · prototype

```
void FPropertyNode::ProcessSeenFlags(const bool bParentAllowsVisible)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080760)

Комментарий исходника

```
Marks windows as visible based on the filter strings or standard visibility

@param bParentAllowsVisible - is NOT true for an expander that is NOT expanded
```

<a id="sym-1080932"></a>

## FPropertyNode::ProcessSeenFlagsForFavorites

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 821 · prototype

```
void FPropertyNode::ProcessSeenFlagsForFavorites()
```

Комментарий исходника

```
Marks windows as visible based their favorites status
```

<a id="sym-1080933"></a>

## FPropertyNode::IsVisible

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 826 · function

```
bool FPropertyNode::IsVisible() const
```

AST · строки 826–826

```
826 Возвращает HasNodeFlags(EPropertyNodeFlags::IsBeingFiltered) == 0 || HasNodeFlags(EPropertyNodeFlags::IsSeen) || HasNodeFlags(EPropertyNodeFlags::IsSeenDueToChildFiltering)
```

<a id="sym-1080934"></a>

## FPropertyNode::CreatePropertyPath

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 828 · function

```
TSharedRef<FPropertyPath> FPropertyNode::CreatePropertyPath(const TSharedRef<FPropertyNode> & PropertyNode)
```

AST · строки 828–865

```
830 Объявляет — TArray< FPropertyInfo > Properties;
831 Объявляет — FPropertyNode* CurrentNode = &PropertyNode.Get();
833 Если (CurrentNode != nullptr && CurrentNode->AsCategoryNode() != nullptr)
835   Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShared<FPropertyPath>();
836   Возвращает NewPath
839 Цикл с условием — while (CurrentNode != nullptr)
841   Если (CurrentNode->AsItemPropertyNode() != nullptr)
843     Объявляет — FPropertyInfo NewPropInfo;
844     Записывает в NewPropInfo.Property значение CurrentNode->GetProperty()
845     Если (!NewPropInfo.Property.IsValid())
847       Возвращает MakeShared<FPropertyPath>()
849     Записывает в NewPropInfo.ArrayIndex значение CurrentNode->GetArrayIndex()
851     Вызывает Properties.Add(NewPropInfo)
854   Записывает в CurrentNode значение CurrentNode->GetParentNode()
857 Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShared<FPropertyPath>();
859 Цикл — for (int PropertyIndex = Properties.Num() - 1; PropertyIndex >= 0; --PropertyIndex)
861   Вызывает NewPath->AddProperty(Properties[PropertyIndex])
864 Возвращает NewPath
```

<a id="sym-1080935"></a>

## FPropertyNode::FindPropertyNodeByPath

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 867 · function

```
TSharedPtr<FPropertyNode> FPropertyNode::FindPropertyNodeByPath(const TSharedPtr<FPropertyPath> Path,const TSharedRef<FPropertyNode> & StartingNode)
```

AST · строки 867–913

```
869 Если (!Path.IsValid() || Path->GetNumProperties() == 0)
871   Возвращает StartingNode
874 Объявляет — bool FailedToFindProperty = false;
875 Объявляет — TSharedPtr< FPropertyNode > PropertyNode = StartingNode;
876 Цикл — for (int PropertyIndex = 0; PropertyIndex < Path->GetNumProperties() && !FailedToFindProperty; PropertyIndex++)
878   Записывает в FailedToFindProperty значение true
879   Объявляет — const FPropertyInfo& PropInfo = Path->GetPropertyInfo(PropertyIndex);
881   Объявляет — TArray< TSharedRef< FPropertyNode > > ChildrenStack;
882   Вызывает ChildrenStack.Push(PropertyNode.ToSharedRef())
883   Цикл с условием — while (ChildrenStack.Num() > 0)
885     Объявляет — const TSharedRef< FPropertyNode > CurrentNode = ChildrenStack.Pop();
887     Цикл — for (int32 ChildIndex = 0; ChildIndex < CurrentNode->GetNumChildNodes(); ++ChildIndex)
889       Объявляет — const TSharedPtr< FPropertyNode > ChildNode = CurrentNode->GetChildNode(ChildIndex);
891       Если (ChildNode->AsItemPropertyNode() == nullptr)
893         Вызывает ChildrenStack.Add(ChildNode.ToSharedRef())
895       Иначе
895         Если (ChildNode.IsValid() && ChildNode->GetProperty() == PropInfo.Property.Get() && ChildNode->GetArrayIndex() == PropInfo.ArrayIndex)
899           Записывает в PropertyNode значение ChildNode
900           Записывает в FailedToFindProperty значение false
901           Выходит из ближайшего цикла или switch — break;
907 Если (FailedToFindProperty)
909   Записывает в PropertyNode значение nullptr
912 Возвращает PropertyNode
```

<a id="sym-1080936"></a>

## FPropertyNode::GetPossibleExtensionsForPath

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 916 · function

```
TArray<FPropertyInfo> FPropertyNode::GetPossibleExtensionsForPath(const TSharedPtr<FPropertyPath> Path,const TSharedRef<FPropertyNode> & StartingNode)
```

AST · строки 916–954

```
918 Объявляет — TArray< FPropertyInfo > PossibleExtensions;
919 Объявляет — TSharedPtr< FPropertyNode > PropertyNode = FindPropertyNodeByPath(Path, StartingNode);
921 Если (!PropertyNode.IsValid())
923   Возвращает PossibleExtensions
926 Цикл — for (int32 ChildIndex = 0; ChildIndex < PropertyNode->GetNumChildNodes(); ++ChildIndex)
928   Объявляет — TSharedPtr< FPropertyNode > CurrentNode = PropertyNode->GetChildNode(ChildIndex);
930   Если (CurrentNode.IsValid() && CurrentNode->AsItemPropertyNode() != nullptr)
932     Объявляет — FPropertyInfo NewPropInfo;
933     Записывает в NewPropInfo.Property значение CurrentNode->GetProperty()
934     Записывает в NewPropInfo.ArrayIndex значение CurrentNode->GetArrayIndex()
936     Объявляет — bool AlreadyExists = false;
937     Цикл — for (auto ExtensionIter = PossibleExtensions.CreateConstIterator(); ExtensionIter; ++ExtensionIter)
939       Если (*ExtensionIter == NewPropInfo)
941         Записывает в AlreadyExists значение true
942         Выходит из ближайшего цикла или switch — break;
946     Если (!AlreadyExists)
948       Вызывает PossibleExtensions.Add(NewPropInfo)
953 Возвращает PossibleExtensions
```

<a id="sym-1080937"></a>

## FPropertyNode::GetArchetype

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 956 · prototype

```
UObject * FPropertyNode::GetArchetype(const UObject * Object)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080663)

<a id="sym-1080938"></a>

## FPropertyNode::RegisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 958 · prototype

```
void FPropertyNode::RegisterArchetypePolicy(PropertyEditorPolicy::IArchetypePolicy * ArchetypePolicy)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080659)

<a id="sym-1080939"></a>

## FPropertyNode::UnregisterArchetypePolicy

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 959 · prototype

```
void FPropertyNode::UnregisterArchetypePolicy(PropertyEditorPolicy::IArchetypePolicy * ArchetypePolicy)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080660)

<a id="sym-1080940"></a>

## FPropertyNode::RegisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 961 · prototype

```
void FPropertyNode::RegisterEditConstPolicy(PropertyEditorPolicy::IEditConstPolicy * EditConstPolicy)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080661)

<a id="sym-1080941"></a>

## FPropertyNode::UnregisterEditConstPolicy

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 962 · prototype

```
void FPropertyNode::UnregisterEditConstPolicy(PropertyEditorPolicy::IEditConstPolicy * EditConstPolicy)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080662)

<a id="sym-1080942"></a>

## FPropertyNode::IsPropertyEditConst

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 964 · prototype

```
bool FPropertyNode::IsPropertyEditConst(const FEditPropertyChain & PropertyChain,UObject * Object)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080664)

<a id="sym-1080943"></a>

## FPropertyNode::IsPropertyEditConst

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 966 · prototype

```
bool FPropertyNode::IsPropertyEditConst(const FProperty * Property,UObject * Object)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080665)

<a id="sym-1080944"></a>

## FPropertyNode::AddRestriction

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 972 · prototype

```
void FPropertyNode::AddRestriction(TSharedRef<const FPropertyRestriction> Restriction)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080797)

Комментарий исходника

```
Adds a restriction to the possible values for this property.
@param Restriction	The restriction being added to this property.
```

<a id="sym-1080945"></a>

## FPropertyNode::IsHidden

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 979 · function

```
bool FPropertyNode::IsHidden(const FString & Value) const
```

Возвращает результат IsHidden с аргументами Value, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает IsHidden(Value, nullptr)
```

<a id="sym-1080946"></a>

## FPropertyNode::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 989 · function

```
bool FPropertyNode::IsDisabled(const FString & Value) const
```

Возвращает результат IsDisabled с аргументами Value, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–992

```
991 Возвращает IsDisabled(Value, nullptr)
```

<a id="sym-1080947"></a>

## FPropertyNode::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 994 · function

```
bool FPropertyNode::IsRestricted(const FString & Value) const
```

AST · строки 994–997

```
996 Возвращает IsHidden(Value) || IsDisabled(Value)
```

<a id="sym-1080948"></a>

## FPropertyNode::IsHidden

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1005 · prototype

```
bool FPropertyNode::IsHidden(const FString & Value,TArray<FText> * OutReasons) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080798)

Комментарий исходника

```
Tests if a value is hidden for this property.
@param Value			The value to test for being hidden.
@param OutReasons		If hidden, the reasons why.
@return				True if this value is hidden.
```

<a id="sym-1080949"></a>

## FPropertyNode::IsDisabled

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1013 · prototype

```
bool FPropertyNode::IsDisabled(const FString & Value,TArray<FText> * OutReasons) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080799)

Комментарий исходника

```
Tests if a value is disabled for this property.
@param Value			The value to test for being disabled.
@param OutReasons	If disabled, the reasons why.
@return				True if this value is disabled.
```

<a id="sym-1080950"></a>

## FPropertyNode::IsRestricted

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1021 · prototype

```
bool FPropertyNode::IsRestricted(const FString & Value,TArray<FText> & OutReasons) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080800)

Комментарий исходника

```
Tests if a value is restricted for this property.
@param Value			The value to test for being restricted.
@param OutReasons		If restricted, the reasons why.
@return				True if this value is restricted.
```

<a id="sym-1080951"></a>

## FPropertyNode::GenerateRestrictionToolTip

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1029 · prototype

```
bool FPropertyNode::GenerateRestrictionToolTip(const FString & Value,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080801)

Комментарий исходника

```
Generates a consistent tooltip describing this restriction for use in the editor.
@param Value			The value to test for restriction and generate the tooltip from.
@param OutTooltip	The tooltip describing why this value is restricted.
@return				True if this value is restricted.
```

<a id="sym-1080952"></a>

## FPropertyNode::GetRestrictions

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1031 · function

```
const TArray<TSharedRef<const FPropertyRestriction>> & FPropertyNode::GetRestrictions() const
```

Границы Ctags · строки 1031–1034

```
1033 Возвращает Restrictions
```

<a id="sym-1080953"></a>

## FPropertyNode::FixPropertiesInEvent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1036 · prototype

```
FPropertyChangedEvent & FPropertyNode::FixPropertiesInEvent(FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080782)

<a id="sym-1080954"></a>

## FPropertyNode::SetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1039 · prototype

```
void FPropertyNode::SetInstanceMetaData(const FName & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080783)

Комментарий исходника

```
Set metadata value for 'Key' to 'Value' on this property instance (as opposed to the class)
```

<a id="sym-1080955"></a>

## FPropertyNode::GetInstanceMetaData

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1046 · prototype

```
const FString * FPropertyNode::GetInstanceMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080784)

Комментарий исходника

```
Get metadata value for 'Key' for this property instance (as opposed to the class)

@return Pointer to metadata value; nullptr if Key not found
```

<a id="sym-1080956"></a>

## FPropertyNode::GetInstanceMetaDataMap

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1053 · prototype

```
const TMap<FName,FString> * FPropertyNode::GetInstanceMetaDataMap() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080785)

Комментарий исходника

```
Get metadata map for this property instance (as opposed to the class)

@return Map ptr containing metadata pairs
```

<a id="sym-1080957"></a>

## FPropertyNode::ParentOrSelfHasMetaData

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1055 · prototype

```
bool FPropertyNode::ParentOrSelfHasMetaData(const FName & MetaDataKey) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080786)

<a id="sym-1080958"></a>

## FPropertyNode::GetMetaDataProperty

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1060 · prototype

```
FProperty * FPropertyNode::GetMetaDataProperty()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080787)

Комментарий исходника

```
Gets the property we should use to read meta-data
```

<a id="sym-1080959"></a>

## FPropertyNode::InvalidateCachedState

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1065 · prototype

```
void FPropertyNode::InvalidateCachedState()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080788)

Комментарий исходника

```
Invalidates the cached state of this node in all children;
```

<a id="sym-1080960"></a>

## FPropertyNode::SetupKeyValueNodePair

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1067 · function

```
void FPropertyNode::SetupKeyValueNodePair(TSharedPtr<FPropertyNode> & KeyNode,TSharedPtr<FPropertyNode> & ValueNode)
```

AST · строки 1067–1073

```
1069 Вызывает check( KeyNode.IsValid() && ValueNode.IsValid() )
1070 Вызывает check( !KeyNode->PropertyKeyNode.IsValid() && !ValueNode->PropertyKeyNode.IsValid() )
1072 Записывает в ValueNode->PropertyKeyNode значение KeyNode
```

<a id="sym-1080961"></a>

## FPropertyNode::GetPropertyKeyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1075 · function

```
TSharedPtr<FPropertyNode> & FPropertyNode::GetPropertyKeyNode()
```

Границы Ctags · строки 1075–1075

```
1075 Возвращает PropertyKeyNode
```

<a id="sym-1080962"></a>

## FPropertyNode::GetPropertyKeyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1077 · function

```
const TSharedPtr<FPropertyNode> & FPropertyNode::GetPropertyKeyNode() const
```

Границы Ctags · строки 1077–1077

```
1077 Возвращает PropertyKeyNode
```

<a id="sym-1080963"></a>

## FPropertyNode::GetDefaultValueAsString

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1082 · prototype

```
FString FPropertyNode::GetDefaultValueAsString(bool bUseDisplayName=true)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080752)

Комментарий исходника

```
Gets the default value of the property as string.
```

<a id="sym-1080964"></a>

## FPropertyNode::BroadcastPropertyResetToDefault

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1087 · prototype

```
void FPropertyNode::BroadcastPropertyResetToDefault()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080771)

Комментарий исходника

```
Broadcasts reset to default property changes
```

<a id="sym-1080965"></a>

## FPropertyNode::SupportsEditConditionToggle

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1090 · prototype

```
bool FPropertyNode::SupportsEditConditionToggle() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080708)

Комментарий исходника

```
@return Whether this property should have an edit condition toggle.
```

<a id="sym-1080966"></a>

## FPropertyNode::ToggleEditConditionState

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1093 · prototype

```
void FPropertyNode::ToggleEditConditionState()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080709)

Комментарий исходника

```
Toggle the current state of the edit condition if this SupportsEditConditionToggle()
```

<a id="sym-1080967"></a>

## FPropertyNode::HasEditCondition

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1096 · prototype

```
bool FPropertyNode::HasEditCondition() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080706)

Комментарий исходника

```
@return Whether the property has a condition which must be met before allowing editing of it's value
```

<a id="sym-1080968"></a>

## FPropertyNode::IsEditConditionMet

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1099 · prototype

```
bool FPropertyNode::IsEditConditionMet() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080707)

Комментарий исходника

```
@return Whether the condition has been met to allow editing of this property's value
```

<a id="sym-1080969"></a>

## FPropertyNode::IsOnlyVisibleWhenEditConditionMet

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1102 · prototype

```
bool FPropertyNode::IsOnlyVisibleWhenEditConditionMet() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080710)

Комментарий исходника

```
@return Whether this property derives its visibility from its edit condition
```

<a id="sym-1080970"></a>

## FPropertyNode::GetExpandedChildPropertyPaths

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1108 · prototype

```
void FPropertyNode::GetExpandedChildPropertyPaths(TSet<FString> & OutExpandedChildPropertyPaths) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080772)

Комментарий исходника

```
Helper to fetch a list of child property nodes that are expanded
```

<a id="sym-1080971"></a>

## FPropertyNode::SetExpandedChildPropertyNodes

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1113 · prototype

```
void FPropertyNode::SetExpandedChildPropertyNodes(const TSet<FString> & InNodesToExpand)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080773)

Комментарий исходника

```
Helper to set the expansion state of a list of child property nodes
```

<a id="sym-1080972"></a>

## FPropertyNode::GetPropertyPath

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1118 · function

```
const FString & FPropertyNode::GetPropertyPath() const
```

Границы Ctags · строки 1118–1118

```
1118 Возвращает PropertyPath
```

<a id="sym-1080973"></a>

## FPropertyNode::SetIgnoreInstancedReference

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1121 · prototype

```
void FPropertyNode::SetIgnoreInstancedReference()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080774)

Комментарий исходника

```
Marks this property node as ignoring CPF_InstancedReference
```

<a id="sym-1080974"></a>

## FPropertyNode::IsIgnoringInstancedReference

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1124 · prototype

```
bool FPropertyNode::IsIgnoringInstancedReference() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080775)

Комментарий исходника

```
Queries whether the node would like to ignore CPF_InstancedReference semantics
```

<a id="sym-1080975"></a>

## FPropertyNode::IsDestroyed

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1127 · prototype

```
bool FPropertyNode::IsDestroyed() const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080776)

Комментарий исходника

```
Return true if DestroyTree() has been called on this node.
```

<a id="sym-1080976"></a>

## FPropertyNode::MarkDestroyedRecursive

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1132 · prototype

```
void FPropertyNode::MarkDestroyedRecursive()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080758)

Комментарий исходника

```
Sets bIsDestroyed on all nodes within the hierarchy
```

<a id="sym-1080977"></a>

## FPropertyNode::BuildPropertyChain

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1134 · prototype

```
TSharedRef<FEditPropertyChain> FPropertyNode::BuildPropertyChain(FProperty * PropertyAboutToChange) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080779)

<a id="sym-1080978"></a>

## FPropertyNode::BuildPropertyChain

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1137 · prototype

```
TSharedRef<FEditPropertyChain> FPropertyNode::BuildPropertyChain(FProperty * PropertyAboutToChange,const TSet<UObject * > & InAffectedArchetypeInstances) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080780)

<a id="sym-1080979"></a>

## FPropertyNode::BuildPropertyChain

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1138 · prototype

```
TSharedRef<FEditPropertyChain> FPropertyNode::BuildPropertyChain(FProperty * PropertyAboutToChange,TSet<UObject * > && InAffectedArchetypeInstances) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080781)

<a id="sym-1080980"></a>

## FPropertyNode::NotifyPreChangeInternal

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1140 · prototype

```
void FPropertyNode::NotifyPreChangeInternal(TSharedRef<FEditPropertyChain> PropertyChain,FProperty * PropertyAboutToChange,FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080765)

<a id="sym-1080981"></a>

## FPropertyNode::DestroyTree

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1145 · prototype

```
void FPropertyNode::DestroyTree(const bool bInDestroySelf=true)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080757)

Комментарий исходника

```
Destroys all node within the hierarchy
```

<a id="sym-1080982"></a>

## FPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1150 · function

```
void FPropertyNode::InitBeforeNodeFlags()
```

Границы Ctags · строки 1150–1150

```
1150 Пустое тело функции.
```

<a id="sym-1080983"></a>

## FPropertyNode::InitExpansionFlags

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1155 · function

```
void FPropertyNode::InitExpansionFlags()
```

Передаёт управление SetNodeFlags с аргументами EPropertyNodeFlags::CanBeExpanded, true. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1155

```
1155 Вызывает SetNodeFlags(EPropertyNodeFlags::CanBeExpanded, true)
```

<a id="sym-1080984"></a>

## FPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1160 · prototype

```
void FPropertyNode::InitChildNodes()
```

Явное объявление · строки 1160–1160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1080985"></a>

## FPropertyNode::IsFilterAcceptable

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1165 · prototype

```
bool FPropertyNode::IsFilterAcceptable(const TArray<FString> & InAcceptableNames,const TArray<FString> & InFilterStrings)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080789)

Комментарий исходника

```
Does the string compares to ensure this Name is acceptable to the filter that is passed in
```

<a id="sym-1080986"></a>

## FPropertyNode::ExpandParent

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1169 · prototype

```
void FPropertyNode::ExpandParent(bool bInRecursive)
```

Комментарий исходника

```
Make sure that parent nodes are expanded
```

<a id="sym-1080987"></a>

## FPropertyNode::GetStoredProperty

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1172 · function

```
FProperty * FPropertyNode::GetStoredProperty()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1172–1172

```
1172 Возвращает nullptr
```

<a id="sym-1080988"></a>

## FPropertyNode::GetDiffersFromDefault

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1174 · prototype

```
bool FPropertyNode::GetDiffersFromDefault(const uint8 * PropertyValueAddress,const uint8 * PropertyDefaultAddress,const uint8 * DefaultPropertyValueBaseAddress,const FProperty * InProperty,const UObject * TopLevelObject) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080747)

<a id="sym-1080989"></a>

## FPropertyNode::GetDiffersFromDefaultForObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1175 · prototype

```
bool FPropertyNode::GetDiffersFromDefaultForObject(FPropertyItemValueDataTrackerSlate & ValueTracker,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080748)

<a id="sym-1080990"></a>

## FPropertyNode::GetDefaultValueAsString

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1183 · prototype

```
FString FPropertyNode::GetDefaultValueAsString(const uint8 * PropertyDefaultAddress,const FProperty * InProperty,EValueAsStringMode Mode,const UObject * TopLevelObject) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080750)

<a id="sym-1080991"></a>

## FPropertyNode::GetDefaultValueAsStringForObject

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1184 · prototype

```
FString FPropertyNode::GetDefaultValueAsStringForObject(FPropertyItemValueDataTrackerSlate & ValueTracker,UObject * InObject,FProperty * InProperty,EValueAsStringMode Mode)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080751)

<a id="sym-1080992"></a>

## FPropertyNode::AdjustEnumPropDisplayName

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1193 · prototype

```
bool FPropertyNode::AdjustEnumPropDisplayName(UEnum * InEnum,FString & DisplayName) const
```

[Разбор связанной реализации](symbols-1081.md#sym-1080755)

Комментарий исходника

```
Helper function to obtain the display name for an enum property
@param InEnum		The enum whose metadata to pull from
@param DisplayName	The name of the enum value to adjust

@return	true if the DisplayName has been changed
```

<a id="sym-1080993"></a>

## FPropertyNode::BroadcastPropertyChangedDelegates

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1199 · prototype

```
void FPropertyNode::BroadcastPropertyChangedDelegates()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080768)

Комментарий исходника

```
Helper function for derived members to be able to
broadcast property changed notifications
```

<a id="sym-1080994"></a>

## FPropertyNode::BroadcastPropertyChangedDelegates

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1205 · prototype

```
void FPropertyNode::BroadcastPropertyChangedDelegates(const FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080769)

Комментарий исходника

```
Helper function for derived members to be able to 
broadcast property changed notifications including property changed event data
```

<a id="sym-1080995"></a>

## FPropertyNode::BroadcastPropertyPreChangeDelegates

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1212 · prototype

```
void FPropertyNode::BroadcastPropertyPreChangeDelegates()
```

[Разбор связанной реализации](symbols-1081.md#sym-1080770)

Комментарий исходника

```
Helper function for derived members to be able to
broadcast property pre-change notifications
```

<a id="sym-1080996"></a>

## FPropertyNode::GetValueTracker

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1220 · prototype

```
TSharedPtr<FPropertyItemValueDataTrackerSlate> FPropertyNode::GetValueTracker(UObject * Object,uint32 ObjIndex)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080778)

Комментарий исходника

```
Gets a value tracker for the default of this property in the passed in object

@param Object	The object to get the value for
@param ObjIndex	The index of the object in the parent property node's object array (for caching)
```

<a id="sym-1080997"></a>

## FPropertyNode::UpdateEditConstState

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1225 · prototype

```
void FPropertyNode::UpdateEditConstState()
```

Комментарий исходника

```
Updates and caches the current edit const state of this property
```

<a id="sym-1080998"></a>

## FPropertyNode::DoesChildPropertyRequireValidation

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1232 · prototype

```
bool FPropertyNode::DoesChildPropertyRequireValidation(FProperty * InChildProp)
```

[Разбор связанной реализации](symbols-1081.md#sym-1080686)

Комментарий исходника

```
Checks to see if the supplied property of a child node requires validation
@param	InChildProp		The property of the child node
@return	True if the property requires validation, false otherwise
```

<a id="sym-1080999"></a>

## FComplexPropertyNode::FComplexPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1360 · function

```
FComplexPropertyNode::FComplexPropertyNode()
```

AST · строки 1360–1360

```
1360 Инициализирует — : FPropertyNode()
1360 Пустое тело функции.
```

<a id="sym-1081000"></a>

## FComplexPropertyNode::~FComplexPropertyNode

Source/Editor/PropertyEditor/Private/PropertyNode.h, строка 1361 · prototype

```
FComplexPropertyNode::~FComplexPropertyNode()
```

Явное объявление · строки 1361–1361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

