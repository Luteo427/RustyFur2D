# Записи 104001–105000

[По модулям](README.md) · [Предыдущий том](symbols-0104.md) · [Следующий том](symbols-0106.md)

<a id="sym-104001"></a>

## UBaseCameraObject::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 102 · function

```
void UBaseCameraObject::PostInitProperties()
```

AST · строки 102–111

```
104 Вызывает Super::PostInitProperties()
106 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_WasLoaded) && !Guid.IsValid())
109   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104002"></a>

## UBaseCameraObject::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 113 · function

```
void UBaseCameraObject::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 113–121

```
115 Вызывает Super::PostDuplicate(DuplicateMode)
117 Если (DuplicateMode == EDuplicateMode::Normal)
119   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104003"></a>

## UBaseCameraObject::FindParameterDefinitionByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 123 · function

```
bool UBaseCameraObject::FindParameterDefinitionByName(const FName ParameterName,FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

AST · строки 123–136

```
125 Объявляет — const FCameraObjectInterfaceParameterDefinition* FoundItem = ParameterDefinitions.FindByPredicate( [ParameterName](const FCameraObjectInterfaceParameterDefinition& Item) { return Item.ParameterName == ParameterName; });
130 Если (FoundItem)
132   Записывает в OutParameterDefinition значение *FoundItem
133   Возвращает true
135 Возвращает false
```

<a id="sym-104004"></a>

## UBaseCameraObject::FindParameterDefinitionByName::__anon122075450502

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 127 · function

```
UBaseCameraObject::FindParameterDefinitionByName::__anon122075450502(const FCameraObjectInterfaceParameterDefinition& Item)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [ParameterName]
128 Возвращает Item.ParameterName == ParameterName
```

<a id="sym-104005"></a>

## UBaseCameraObject::FindParameterDefinitionByGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 138 · function

```
bool UBaseCameraObject::FindParameterDefinitionByGuid(const FGuid & ParameterGuid,FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

AST · строки 138–151

```
140 Объявляет — const FCameraObjectInterfaceParameterDefinition* FoundItem = ParameterDefinitions.FindByPredicate( [&ParameterGuid](const FCameraObjectInterfaceParameterDefinition& Item) { return Item.ParameterGuid == ParameterGuid; });
145 Если (FoundItem)
147   Записывает в OutParameterDefinition значение *FoundItem
148   Возвращает true
150 Возвращает false
```

<a id="sym-104006"></a>

## UBaseCameraObject::FindParameterDefinitionByGuid::__anon122075450602

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 142 · function

```
UBaseCameraObject::FindParameterDefinitionByGuid::__anon122075450602(const FCameraObjectInterfaceParameterDefinition& Item)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&ParameterGuid]
143 Возвращает Item.ParameterGuid == ParameterGuid
```

<a id="sym-104007"></a>

## UBaseCameraObject::UpgradeInterfaceConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 155 · function

```
void UBaseCameraObject::UpgradeInterfaceConnections(IObjectTreeGraphRootObject * RootObject,FName DefaultGraphName)
```

AST · строки 155–199

```
157 Если (!ensure(RootObject))
159   Завершает вызов без значения
162 Объявляет — TArray<UCameraObjectInterfaceParameterBase*> AllParameters;
163 Вызывает AllParameters.Append(Interface.BlendableParameters)
164 Вызывает AllParameters.Append(Interface.DataParameters)
168 Перебор — for (UCameraObjectInterfaceParameterBase* Parameter : AllParameters)
170   Объявляет — UCameraObjectInterfaceParameterGetter* GetterNode = nullptr;
171   Объявляет — const bool bIsConnected = (Parameter->Target_DEPRECATED && Parameter->TargetPropertyName_DEPRECATED != NAME_None);
173   Если (Parameter->bHasGraphNode_DEPRECATED || bIsConnected)
175     Записывает в GetterNode значение NewObject<UCameraObjectInterfaceParameterGetter>(this)
176     Записывает в GetterNode->ParameterGuid значение Parameter->GetGuid()
177     Записывает в GetterNode->GraphNodePos значение Parameter->GraphNodePos_DEPRECATED
178     Вызывает RootObject->AddConnectableObject(DefaultGraphName, GetterNode)
180     Записывает в Parameter->bHasGraphNode_DEPRECATED значение false
181     Записывает в Parameter->GraphNodePos_DEPRECATED значение FIntVector2::ZeroValue
184   Если (bIsConnected)
186     Вызывает ensure(GetterNode)
188     Объявляет — FCameraObjectConnection Connection;
189     Записывает в Connection.Source значение GetterNode
190     Записывает в Connection.Target значение Parameter->Target_DEPRECATED
191     Записывает в Connection.TargetPropertyName значение Parameter->TargetPropertyName_DEPRECATED
193     Вызывает Connections.Connections.Add(Connection)
195     Записывает в Parameter->Target_DEPRECATED значение nullptr
196     Записывает в Parameter->TargetPropertyName_DEPRECATED значение NAME_None
```

<a id="sym-104008"></a>

## FBaseCameraObjectReference::FindMetaData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 11 · function

```
const FCameraObjectInterfaceParameterMetaData * FBaseCameraObjectReference::FindMetaData(const FGuid & PropertyID) const
```

AST · строки 11–18

```
13 Возвращает ParameterMetaData.FindByPredicate( [PropertyID](const FCameraObjectInterfaceParameterMetaData& Item) { return Item.ParameterGuid == PropertyID; })
```

<a id="sym-104009"></a>

## FBaseCameraObjectReference::FindMetaData::__anona194ab940102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 15 · function

```
FBaseCameraObjectReference::FindMetaData::__anona194ab940102(const FCameraObjectInterfaceParameterMetaData& Item)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [PropertyID]
16 Возвращает Item.ParameterGuid == PropertyID
```

<a id="sym-104010"></a>

## FBaseCameraObjectReference::GetMetaData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 20 · function

```
FCameraObjectInterfaceParameterMetaData & FBaseCameraObjectReference::GetMetaData(const FGuid & PropertyID)
```

Границы Ctags · строки 20–29

```
22 Объявляет — FCameraObjectInterfaceParameterMetaData* MetaData = ParameterMetaData.FindByPredicate( [PropertyID](const FCameraObjectInterfaceParameterMetaData& Item) { return Item.ParameterGuid == PropertyID; });
27 Вызывает check(MetaData)
28 Возвращает *MetaData
```

<a id="sym-104011"></a>

## FBaseCameraObjectReference::GetMetaData::__anona194ab940202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 24 · function

```
FBaseCameraObjectReference::GetMetaData::__anona194ab940202(const FCameraObjectInterfaceParameterMetaData& Item)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [PropertyID]
25 Возвращает Item.ParameterGuid == PropertyID
```

<a id="sym-104012"></a>

## FBaseCameraObjectReference::IsParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 31 · function

```
bool FBaseCameraObjectReference::IsParameterOverridden(const FGuid & PropertyID) const
```

Возвращает результат Parameters.IsPropertyOverriden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Parameters.IsPropertyOverriden(PropertyID)
```

<a id="sym-104013"></a>

## FBaseCameraObjectReference::SetParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 36 · function

```
void FBaseCameraObjectReference::SetParameterOverridden(const FGuid & PropertyID,bool bIsOverridden)
```

Передаёт управление Parameters.SetPropertyOverriden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Parameters.SetPropertyOverriden(PropertyID, bIsOverridden)
```

<a id="sym-104014"></a>

## FBaseCameraObjectReference::NeedsRebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 41 · function

```
bool FBaseCameraObjectReference::NeedsRebuildParameters() const
```

AST · строки 41–61

```
43 Объявляет — const UBaseCameraObject* CameraObject = GetCameraObject();
45 Если ((!CameraObject && Parameters.IsValid()) || (CameraObject && !Parameters.IsValid()))
47   Возвращает true
50 Если (CameraObject)
52   Объявляет — const UPropertyBag* AssetParametersType = CameraObject->GetDefaultParameters().GetPropertyBagStruct();
53   Объявляет — const UPropertyBag* ReferenceParametersType = Parameters.GetPropertyBagStruct();
54   Если (AssetParametersType != ReferenceParametersType)
56     Возвращает true
60 Возвращает false
```

<a id="sym-104015"></a>

## FBaseCameraObjectReference::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 63 · function

```
bool FBaseCameraObjectReference::RebuildParametersIfNeeded()
```

AST · строки 63–71

```
65 Если (NeedsRebuildParameters())
67   Вызывает RebuildParameters()
68   Возвращает true
70 Возвращает false
```

<a id="sym-104016"></a>

## FBaseCameraObjectReference::RebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 73 · function

```
void FBaseCameraObjectReference::RebuildParameters()
```

AST · строки 73–126

```
75 Объявляет — const UBaseCameraObject* CameraObject = GetCameraObject();
77 Если (CameraObject)
79   Вызывает Parameters.MigrateToNewBagInstanceWithOverrides(CameraObject->GetDefaultParameters())
81   Если (const UPropertyBag* ParametersType = Parameters.GetPropertyBagStruct())
85     Объявляет — TSet<FGuid> ExistingMetaDataIDs;
86     Цикл — for (TArray<FCameraObjectInterfaceParameterMetaData>::TIterator It = ParameterMetaData.CreateIterator(); It; ++It)
88       Вызывает ExistingMetaDataIDs.Add(It->ParameterGuid)
91     Объявляет — TSet<FGuid> WantedMetaDataIDs;
92     Объявляет — TMap<FGuid, ECameraObjectInterfaceParameterType> WantedParameterTypes;
93     Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : CameraObject->GetParameterDefinitions())
95       Вызывает WantedMetaDataIDs.Add(Definition.ParameterGuid)
96       Вызывает WantedParameterTypes.Add(Definition.ParameterGuid, Definition.ParameterType)
99     Объявляет — TSet<FGuid> RemovedMetaDataIDs = ExistingMetaDataIDs.Difference(WantedMetaDataIDs);
100     Цикл — for (TArray<FCameraObjectInterfaceParameterMetaData>::TIterator It = ParameterMetaData.CreateIterator(); It; ++It)
102       Если (RemovedMetaDataIDs.Contains(It->ParameterGuid))
104         Вызывает It.RemoveCurrentSwap()
108     Объявляет — TSet<FGuid> AddedMetaDataIDs = WantedMetaDataIDs.Difference(ExistingMetaDataIDs);
109     Перебор — for (const FGuid& ParameterGuid : AddedMetaDataIDs)
111       Объявляет — FCameraObjectInterfaceParameterMetaData NewMetaData;
112       Записывает в NewMetaData.ParameterGuid значение ParameterGuid
113       Вызывает ParameterMetaData.Add(NewMetaData)
116   Иначе
118     Вызывает ParameterMetaData.Reset()
121 Иначе
123   Вызывает Parameters.Reset()
124   Вызывает ParameterMetaData.Reset()
```

<a id="sym-104017"></a>

## FBaseCameraObjectReference::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 128 · function

```
void FBaseCameraObjectReference::GetCustomCameraNodeParameters(UE::Cameras::FCameraNodeParameterInfos & OutParameterInfos)
```

AST с фрагментами · строки 128–262

```
130 Вызывает RebuildParametersIfNeeded()
132 Объявляет — const UBaseCameraObject* CameraObject = GetCameraObject();
133 Если (!CameraObject)
135   Завершает вызов без значения
138 Объявляет — uint8* ParametersMemory = Parameters.GetMutableValue().GetMemory();
139 Объявляет — const UPropertyBag* ParametersStruct = Parameters.GetPropertyBagStruct();
140 Объявляет — const FInstancedPropertyBag& DefaultParameters = CameraObject->GetDefaultParameters();
141 Если (!ensure(ParametersMemory && ParametersStruct && ParametersStruct == DefaultParameters.GetPropertyBagStruct()))
143   Завершает вызов без значения
146 Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : CameraObject->GetParameterDefinitions())
148   Если (!Definition.bIsVisible)
150     Переходит к следующей итерации — continue;
153   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = ParametersStruct->FindPropertyDescByID(Definition.ParameterGuid);
154   Если (!ensure(PropertyDesc && PropertyDesc->CachedProperty))
156     Переходит к следующей итерации — continue;
159   Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
161     Если (!ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::Struct))
163       Переходит к следующей итерации — continue;
166     Выбор ветви — switch (Definition.VariableType)
168       Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ if (ensure(PropertyDesc->ValueTypeObject == F##ValueName##CameraParameter::StaticStruct()))\ {\ using CameraParameterType = F##ValueName##CameraParameter;\ void* PropertyValue = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(ParametersMemory);\ if (ensure(PropertyValue))\ {\ CameraParameterType* CameraParameter = static_cast<CameraParameterType*>(PropertyValue);\ OutParameterInfos.AddBlendableParameter(\ Definition.ParameterName,\ Definition.VariableType,\ nullptr,\ reinterpret_cast<uint8*>(&CameraParameter->Value),\ &CameraParameter->VariableID);\ }\ }\ break;
186       Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
187       Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
188       Ветка ECameraVariableType::BlendableStruct
190         Объявляет — void* PropertyValue = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(ParametersMemory);
191         Если (ensure(PropertyValue))
193           Объявляет — FCameraObjectInterfaceParameterMetaData& MetaData = GetMetaData(Definition.ParameterGuid);
194           Вызывает OutParameterInfos.AddBlendableParameter( Definition.ParameterName, Definition.VariableType, Definition.BlendableStructType, reinterpret_cast<uint8*>(PropertyValue), &MetaData.OverrideVariableID)
202         Выходит из ближайшего цикла или switch — break;
205   Иначе
205     Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Data)
207       Объявляет — FCameraObjectInterfaceParameterMetaData& MetaData = GetMetaData(Definition.ParameterGuid);
209       Объявляет — ECameraContextDataContainerType ContainerType = ECameraContextDataContainerType::None;
210       Если (PropertyDesc->ContainerTypes.GetFirstContainerType() == EPropertyBagContainerType::Array)
212         Записывает в ContainerType значение ECameraContextDataContainerType::Array
215       Объявляет — const uint8* DefaultValue = reinterpret_cast<uint8*>(PropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(ParametersMemory));
217       Выбор ветви — switch (Definition.DataType)
219         Ветка ECameraContextDataType::Name
220           Если (ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::Name))
222             Вызывает OutParameterInfos.AddDataParameter(Definition.ParameterName, ECameraContextDataType::Name, ContainerType, nullptr, DefaultValue, &MetaData.OverrideDataID)
224           Выходит из ближайшего цикла или switch — break;
225         Ветка ECameraContextDataType::String
226           Если (ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::String))
228             Вызывает OutParameterInfos.AddDataParameter(Definition.ParameterName, ECameraContextDataType::String, ContainerType, nullptr, DefaultValue, &MetaData.OverrideDataID)
230           Выходит из ближайшего цикла или switch — break;
231         Ветка ECameraContextDataType::Enum
232           Если (ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::Enum && PropertyDesc->ValueTypeObject == Definition.DataTypeObject))
235             Объявляет — const UEnum* EnumType = CastChecked<const UEnum>(Definition.DataTypeObject);
236             Вызывает OutParameterInfos.AddDataParameter(Definition.ParameterName, ECameraContextDataType::Enum, ContainerType, EnumType, DefaultValue, &MetaData.OverrideDataID)
238           Выходит из ближайшего цикла или switch — break;
239         Ветка ECameraContextDataType::Struct
240           Если (ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::Struct && PropertyDesc->ValueTypeObject == Definition.DataTypeObject))
243             Объявляет — const UScriptStruct* DataType = CastChecked<const UScriptStruct>(Definition.DataTypeObject);
244             Вызывает OutParameterInfos.AddDataParameter(Definition.ParameterName, ECameraContextDataType::Struct, ContainerType, DataType, DefaultValue, &MetaData.OverrideDataID)
246           Выходит из ближайшего цикла или switch — break;
247         Ветка ECameraContextDataType::Object
248           Если (ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::Object))
250             Вызывает OutParameterInfos.AddDataParameter(Definition.ParameterName, ECameraContextDataType::Object, ContainerType, Definition.DataTypeObject, DefaultValue, &MetaData.OverrideDataID)
252           Выходит из ближайшего цикла или switch — break;
253         Ветка ECameraContextDataType::Class
254           Если (ensure(PropertyDesc->ValueType == EPropertyBagPropertyType::Class))
256             Вызывает OutParameterInfos.AddDataParameter(Definition.ParameterName, ECameraContextDataType::Class, ContainerType, Definition.DataTypeObject, DefaultValue, &MetaData.OverrideDataID)
258           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-104018"></a>

## FBaseCameraObjectReference::PostBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 264 · function

```
bool FBaseCameraObjectReference::PostBuild()
```

AST с фрагментами · строки 264–319

```
266 Объявляет — const UPropertyBag* ParametersStruct = Parameters.GetPropertyBagStruct();
267 Объявляет — const uint8* ParametersMemory = Parameters.GetValue().GetMemory();
268 Если (!ParametersStruct || !ParametersMemory)
270   Возвращает false
276 Объявляет — bool bDidModify = false;
277 Перебор — for (const FCameraObjectInterfaceParameterMetaData& MetaData : ParameterMetaData)
279   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = ParametersStruct->FindPropertyDescByID(MetaData.ParameterGuid);
280   Если (!ensure(PropertyDesc))
282     Переходит к следующей итерации — continue;
285   Если (PropertyDesc->ValueType == EPropertyBagPropertyType::Struct)
287     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ if (PropertyDesc->ValueTypeObject == F##ValueName##CameraParameter::StaticStruct())\ {\ using CameraParameterType = F##ValueName##CameraParameter;\ const CameraParameterType* PropertyValue = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<CameraParameterType>(ParametersMemory);\ if (ensure(PropertyValue) && PropertyValue->VariableID.IsValid())\ {\ if (!Parameters.IsPropertyOverriden(MetaData.ParameterGuid))\ {\ Parameters.SetPropertyOverriden(MetaData.ParameterGuid, true);\ bDidModify = true;\ }\ }\ }\ else
302     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
303     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
309   Если (MetaData.OverrideVariableID.IsValid() || MetaData.OverrideDataID.IsValid())
311     Если (!Parameters.IsPropertyOverriden(MetaData.ParameterGuid))
313       Вызывает Parameters.SetPropertyOverriden(MetaData.ParameterGuid, true)
314       Записывает в bDidModify значение true
318 Возвращает bDidModify
```

<a id="sym-104019"></a>

## FBaseCameraObjectReference::PostSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObjectReference.cpp, строка 321 · function

```
void FBaseCameraObjectReference::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 321–336

```
323 Если (Ar.IsLoading())
325   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (FCameraObjectInterfaceParameterMetaData& MetaData : ParameterMetaData)
328   Если (MetaData.bIsOverridden_DEPRECATED)
330     Вызывает Parameters.SetPropertyOverriden(MetaData.ParameterGuid, true)
331     Записывает в MetaData.bIsOverridden_DEPRECATED значение false
334   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-104020"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendCameraNode.cpp, строка 10 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FBlendCameraNodeEvaluator)
```

Передаёт управление OnBlendParameters с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 10–15

```
14 Вызывает OnBlendParameters(Params, OutResult)
```

<a id="sym-104021"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::BlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendCameraNode.cpp, строка 17 · function

```
void UE::Cameras::FBlendCameraNodeEvaluator::BlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

Передаёт управление OnBlendResults с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает OnBlendResults(Params, OutResult)
```

<a id="sym-104022"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::InitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendCameraNode.cpp, строка 22 · function

```
bool UE::Cameras::FBlendCameraNodeEvaluator::InitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

Возвращает результат OnInitializeFromInterruption с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает OnInitializeFromInterruption(Params)
```

<a id="sym-104023"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::SetReversed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendCameraNode.cpp, строка 27 · function

```
bool UE::Cameras::FBlendCameraNodeEvaluator::SetReversed(bool bInReverse)
```

Возвращает результат OnSetReversed с аргументами bInReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает OnSetReversed(bInReverse)
```

<a id="sym-104024"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::Freeze

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendCameraNode.cpp, строка 32 · function

```
void UE::Cameras::FBlendCameraNodeEvaluator::Freeze()
```

AST · строки 32–39

```
34 Вызывает OnFreeze()
38 Вызывает SetPrivateCameraNode(nullptr)
```

<a id="sym-104025"></a>

## UBlendStackCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 37 · function

```
FCameraNodeEvaluatorPtr UBlendStackCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 37–51

```
39 Объявляет — using namespace UE::Cameras;
41 Выбор ветви — switch (BlendStackType)
43   Ветка ECameraBlendStackType::AdditivePersistent
44     Возвращает Builder.BuildEvaluator<FPersistentBlendStackCameraNodeEvaluator>()
45   Ветка ECameraBlendStackType::IsolatedTransient
46     Возвращает Builder.BuildEvaluator<FTransientBlendStackCameraNodeEvaluator>()
47   Ветка default
48     Вызывает ensure(false)
49     Возвращает nullptr
```

<a id="sym-104026"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 74 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FBlendStackCameraNodeEvaluator)
```

Границы Ctags · строки 74–83

```
78 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
80 Ветка препроцессора — #if WITH_EDITOR || UE_GAMEPLAY_CAMERAS_DEBUG
81   Записывает в bAutoCameraPoseMovementTrail значение false
```

<a id="sym-104027"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::~FBlendStackCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 85 · function

```
UE::Cameras::FBlendStackCameraNodeEvaluator::~FBlendStackCameraNodeEvaluator()
```

AST · строки 85–89

```
88 Вызывает PopEntries(Entries.Num())
```

<a id="sym-104028"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::InitializeEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 91 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::InitializeEntry(FCameraRigEntry & NewEntry,const UCameraRigAsset * CameraRig,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,UBlendStackRootCameraNode * EntryRootNode,bool bIsActiveEntry)
```

AST · строки 91–161

```
99 Вызывает NewEntry.EvaluatorHierarchy.Reset()
102 Объявляет — FCameraNodeEvaluatorTreeBuildParams BuildParams;
103 Записывает в BuildParams.RootCameraNode значение EntryRootNode
104 Записывает в BuildParams.AllocationInfo значение &CameraRig->AllocationInfo.EvaluatorInfo
105 Объявляет — FCameraNodeEvaluator* RootEvaluator = NewEntry.EvaluatorStorage.BuildEvaluatorTree(BuildParams);
108 Вызывает NewEntry.ContextResult.VariableTable.Initialize(CameraRig->AllocationInfo.VariableTableInfo)
109 Вызывает NewEntry.ContextResult.ContextDataTable.Initialize(CameraRig->AllocationInfo.ContextDataTableInfo)
110 Вызывает NewEntry.Result.VariableTable.Initialize(CameraRig->AllocationInfo.VariableTableInfo)
111 Вызывает NewEntry.Result.ContextDataTable.Initialize(CameraRig->AllocationInfo.ContextDataTableInfo)
114 Объявляет — const FCameraNodeEvaluationResult& ContextResult = EvaluationContext->GetInitialResult();
115 Вызывает NewEntry.ContextResult.VariableTable.OverrideAll(ContextResult.VariableTable, true)
116 Вызывает NewEntry.ContextResult.ContextDataTable.OverrideAll(ContextResult.ContextDataTable)
119 Если (bIsActiveEntry && EvaluationContext)
121   Объявляет — const FCameraNodeEvaluationResult* ActiveOnlyResult = EvaluationContext->GetConditionalResult(ECameraEvaluationDataCondition::ActiveCameraRig);
122   Если (ActiveOnlyResult)
124     Вызывает NewEntry.ContextResult.VariableTable.OverrideAll(ActiveOnlyResult->VariableTable, true)
125     Вызывает NewEntry.ContextResult.ContextDataTable.OverrideAll(ActiveOnlyResult->ContextDataTable)
130 Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(NewEntry.ContextResult);
131 Вызывает Helper.ApplyParameterDefaults(CameraRig)
134 Если (RootEvaluator)
136   Объявляет — FCameraNodeEvaluatorInitializeParams InitParams(&NewEntry.EvaluatorHierarchy);
137   Записывает в InitParams.Evaluator значение OwningEvaluator
138   Записывает в InitParams.EvaluationContext значение EvaluationContext
139   Если (!bIsActiveEntry)
141     Записывает в InitParams.LastActiveCameraRigInfo значение GetActiveCameraRigEvaluationInfo()
143   Записывает в InitParams.Layer значение Layer
144   Вызывает RootEvaluator->Initialize(InitParams, NewEntry.ContextResult)
148 Вызывает NewEntry.Result.OverrideAll(NewEntry.ContextResult, true)
151 Записывает в NewEntry.EntryID значение FBlendStackEntryID(NextEntryID++)
152 Записывает в NewEntry.EvaluationContext значение EvaluationContext
153 Записывает в NewEntry.CameraRig значение CameraRig
154 Записывает в NewEntry.RootNode значение EntryRootNode
155 Записывает в NewEntry.Flags.bWasContextInitialResultValid значение EvaluationContext->GetInitialResult().bIsValid
156 Записывает в NewEntry.Flags.bIsFirstFrame значение true
157 Если (RootEvaluator)
159   Записывает в NewEntry.RootEvaluator значение RootEvaluator->CastThisChecked<FBlendStackRootCameraNodeEvaluator>()
```

<a id="sym-104029"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::IndexOfEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 163 · function

```
int32 UE::Cameras::FBlendStackCameraNodeEvaluator::IndexOfEntry(const FBlendStackEntryID EntryID) const
```

AST · строки 163–169

```
165 Возвращает Entries.IndexOfByPredicate([EntryID](const FCameraRigEntry& Item) { return Item.EntryID == EntryID; })
```

<a id="sym-104030"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::IndexOfEntry::__anon3babdd740102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 166 · function

```
UE::Cameras::FBlendStackCameraNodeEvaluator::IndexOfEntry::__anon3babdd740102(const FCameraRigEntry& Item)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [EntryID]
167 Возвращает Item.EntryID == EntryID
```

<a id="sym-104031"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::FreezeEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 171 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::FreezeEntry(FCameraRigEntry & Entry)
```

AST · строки 171–206

```
173 Если (Entry.RootEvaluator)
176   Объявляет — FBlendCameraNodeEvaluator* BlendEvaluator = Entry.RootEvaluator->GetBlendEvaluator();
177   Если (BlendEvaluator)
179     Вызывает BlendEvaluator->Freeze()
183   Объявляет — FCameraNodeEvaluator* RootEvaluator = Entry.RootEvaluator->GetRootEvaluator();
184   Если (RootEvaluator)
186     Объявляет — FCameraNodeEvaluatorTeardownParams TeardownParams;
187     Записывает в TeardownParams.Evaluator значение this->OwningEvaluator
188     Записывает в TeardownParams.EvaluationContext значение Entry.EvaluationContext.Pin()
189     Записывает в TeardownParams.Layer значение Layer
191     Вызывает RootEvaluator->Teardown(TeardownParams)
193     Вызывает Entry.EvaluatorStorage.DestroyEvaluatorTree(RootEvaluator, true)
195     Вызывает Entry.RootEvaluator->SetRootEvaluator(nullptr)
199 Вызывает Entry.EvaluatorHierarchy.Reset()
201 Записывает в Entry.RootNode значение nullptr
203 Вызывает Entry.EvaluationContext.Reset()
205 Записывает в Entry.Flags.bIsFrozen значение true
```

<a id="sym-104032"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::GetActiveCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 208 · function

```
FCameraRigEvaluationInfo UE::Cameras::FBlendStackCameraNodeEvaluator::GetActiveCameraRigEvaluationInfo() const
```

AST · строки 208–222

```
210 Если (Entries.Num() > 0)
212   Объявляет — const FCameraRigEntry& ActiveEntry = Entries.Last();
213   Объявляет — FCameraRigEvaluationInfo Info( FCameraRigInstanceID::FromBlendStackEntryID(ActiveEntry.EntryID, Layer), ActiveEntry.EvaluationContext.Pin(), ActiveEntry.CameraRig, &ActiveEntry.Result, ActiveEntry.RootEvaluator ? ActiveEntry.RootEvaluator->GetRootEvaluator() : nullptr);
219   Возвращает Info
221 Возвращает FCameraRigEvaluationInfo()
```

<a id="sym-104033"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::GetCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 224 · function

```
FCameraRigEvaluationInfo UE::Cameras::FBlendStackCameraNodeEvaluator::GetCameraRigEvaluationInfo(FBlendStackEntryID EntryID) const
```

AST · строки 224–239

```
226 Объявляет — const int32 EntryIndex = IndexOfEntry(EntryID);
227 Если (EntryIndex != INDEX_NONE)
229   Объявляет — const FCameraRigEntry& Entry = Entries[EntryIndex];
230   Объявляет — FCameraRigEvaluationInfo Info( FCameraRigInstanceID::FromBlendStackEntryID(Entry.EntryID, Layer), Entry.EvaluationContext.Pin(), Entry.CameraRig, &Entry.Result, Entry.RootEvaluator ? Entry.RootEvaluator->GetRootEvaluator() : nullptr);
236   Возвращает Info
238 Возвращает FCameraRigEvaluationInfo()
```

<a id="sym-104034"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::HasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 241 · function

```
bool UE::Cameras::FBlendStackCameraNodeEvaluator::HasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

AST · строки 241–251

```
243 Перебор — for (const FCameraRigEntry& Entry : Entries)
245   Если (Entry.EvaluationContext == InContext)
247     Возвращает true
250 Возвращает false
```

<a id="sym-104035"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 253 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FBlendStackCameraNodeEvaluator::OnGetChildren()
```

AST · строки 253–264

```
255 Объявляет — FCameraNodeEvaluatorChildrenView View;
256 Перебор — for (FCameraRigEntry& Entry : Entries)
258   Если (Entry.RootEvaluator)
260     Вызывает View.Add(Entry.RootEvaluator)
263 Возвращает View
```

<a id="sym-104036"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 266 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 266–272

```
268 Записывает в OwningEvaluator значение Params.Evaluator
270 Объявляет — const UBlendStackCameraNode* BlendStack = GetCameraNodeAs<UBlendStackCameraNode>();
271 Записывает в Layer значение BlendStack->Layer
```

<a id="sym-104037"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 274 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 274–291

```
276 Вызывает ensure(Params.Evaluator == OwningEvaluator)
279 Цикл — for (int32 Index = Entries.Num() - 1; Index >= 0; --Index)
281   Объявляет — FCameraRigEntry& Entry(Entries[Index]);
282   Объявляет — TSharedPtr<const FCameraEvaluationContext> CurContext = Entry.EvaluationContext.Pin();
284   Если (!Entry.Flags.bIsFrozen)
286     Объявляет — FCameraOperationParams CurParams(Params);
287     Записывает в CurParams.EvaluationContext значение CurContext
288     Вызывает Entry.EvaluatorHierarchy.CallExecuteOperation(CurParams, Operation)
```

<a id="sym-104038"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::ResolveEntries

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 293 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::ResolveEntries(const FCameraNodeEvaluationParams & Params,TArray<FResolvedEntry> & OutResolvedEntries)
```

AST с фрагментами · строки 293–393

```
295 Объявляет — constexpr ECameraVariableTableFilter VariableTableFilter = ECameraVariableTableFilter::ChangedOnly;
296 Объявляет — constexpr ECameraContextDataTableFilter ContextDataTableFilter = ECameraContextDataTableFilter::ChangedOnly;
300 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
302   Объявляет — FCameraRigEntry& Entry(Entries[Index]);
303   Объявляет — TSharedPtr<const FCameraEvaluationContext> CurContext = Entry.EvaluationContext.Pin();
305   Объявляет — FResolvedEntry& ResolvedEntry = OutResolvedEntries.Emplace_GetRef(Entry, CurContext);
306   Записывает в ResolvedEntry.EntryIndex значение Index
307   Если (Index == Entries.Num() - 1)
309     Записывает в ResolvedEntry.bIsActiveEntry значение true
313   Если (!Entry.Flags.bIsFrozen)
319     Если (UNLIKELY(!CurContext.IsValid()))
321       Если (!Params.IsStatelessEvaluation())
323         Вызывает FreezeEntry(Entry)
325         Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
326           Если (Entry.Flags.bLogWarnings)
328             Вызывает UE_LOGF(LogCameraSystem, Warning, "Freezing camera rig '%ls' because its evaluation context isn't valid anymore.", *GetNameSafe(Entry.CameraRig))
331             Записывает в Entry.Flags.bLogWarnings значение false
336       Переходит к следующей итерации — continue;
340     Объявляет — const FCameraNodeEvaluationResult& ContextResult(CurContext->GetInitialResult());
341     Если (UNLIKELY(!ContextResult.bIsValid))
343       Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
344         Если (Entry.Flags.bLogWarnings)
346           Вызывает UE_LOGF(LogCameraSystem, Warning, "Camera rig '%ls' may experience a hitch because its initial result isn't valid.", *GetNameSafe(Entry.CameraRig))
349           Записывает в Entry.Flags.bLogWarnings значение false
353       Переходит к следующей итерации — continue;
358     Если (UNLIKELY(!Entry.Flags.bWasContextInitialResultValid && !Entry.Flags.bIsFirstFrame))
360       Записывает в Entry.Flags.bForceCameraCut значение true
362     Записывает в Entry.Flags.bWasContextInitialResultValid значение true
365     Объявляет — FCameraNodeEvaluationResult& CurResult = Entry.Result;
366     Вызывает CurResult.ResetFrameFlags()
369     Вызывает Entry.ContextResult.CameraPose.OverrideChanged(ContextResult.CameraPose)
370     Вызывает Entry.ContextResult.VariableTable.Override(ContextResult.VariableTable, VariableTableFilter)
371     Вызывает Entry.ContextResult.ContextDataTable.Override(ContextResult.ContextDataTable, ContextDataTableFilter)
372     Если (ResolvedEntry.bIsActiveEntry)
374       Если (const FCameraNodeEvaluationResult* ActiveOnlyResult = ResolvedEntry.Context->GetConditionalResult(ECameraEvaluationDataCondition::ActiveCameraRig))
376         Вызывает Entry.ContextResult.VariableTable.Override(ActiveOnlyResult->VariableTable, VariableTableFilter)
377         Вызывает Entry.ContextResult.ContextDataTable.Override(ActiveOnlyResult->ContextDataTable, ContextDataTableFilter)
380     Записывает в Entry.ContextResult.bIsCameraCut значение ContextResult.bIsCameraCut
381     Записывает в Entry.ContextResult.bIsValid значение ContextResult.bIsValid
387   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
390     Записывает в Entry.Flags.bLogWarnings значение true
```

<a id="sym-104039"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnRunFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 395 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnRunFinished(FCameraNodeEvaluationResult & OutResult)
```

AST · строки 395–419

```
398 Перебор — for (FCameraRigEntry& Entry : Entries)
400   Записывает в Entry.Flags.bIsFirstFrame значение false
401   Записывает в Entry.Flags.bForceCameraCut значение false
404 Ветка препроцессора — #if WITH_EDITOR || UE_GAMEPLAY_CAMERAS_DEBUG
410   Если (Entries.Num() > 0)
412     Объявляет — const FCameraRigEntry& ActiveEntry = Entries.Last();
413     Вызывает OutResult.AppendCameraPoseLocationTrail(ActiveEntry.Result)
415     Вызывает OutResult.AddCameraPoseTrailPointIfNeeded()
```

<a id="sym-104040"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 421 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntry(int32 EntryIndex)
```

AST · строки 421–439

```
423 Если (!ensure(Entries.IsValidIndex(EntryIndex)))
425   Завершает вызов без значения
428 Объявляет — FCameraRigEntry& Entry = Entries[EntryIndex];
429 Ветка препроцессора — #if WITH_EDITOR
430   Вызывает RemoveListenedPackages(Entry)
433 Если (OnCameraRigEventDelegate.IsBound())
435   Вызывает BroadcastCameraRigEvent(EBlendStackCameraRigEventType::Popped, Entry)
438 Вызывает Entries.RemoveAt(EntryIndex)
```

<a id="sym-104041"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntries

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 441 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntries(int32 FirstIndexToKeep)
```

AST · строки 441–478

```
443 Если (UNLIKELY(Entries.IsEmpty()))
445   Завершает вызов без значения
448 Ветка препроцессора — #if WITH_EDITOR
449   Объявляет — IGameplayCamerasModule& GameplayCamerasModule = FModuleManager::GetModuleChecked<IGameplayCamerasModule>("GameplayCameras");
450   Объявляет — TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager();
453 Цикл — for (int32 Index = 0; Index < FirstIndexToKeep; ++Index)
455   Объявляет — FCameraRigEntry& FirstEntry = Entries[0];
457   Если (FirstEntry.RootEvaluator)
459     Объявляет — FCameraNodeEvaluatorTeardownParams TeardownParams;
460     Записывает в TeardownParams.Evaluator значение this->OwningEvaluator
461     Записывает в TeardownParams.EvaluationContext значение FirstEntry.EvaluationContext.Pin()
462     Записывает в TeardownParams.Layer значение Layer
464     Вызывает FirstEntry.RootEvaluator->Teardown(TeardownParams)
467   Ветка препроцессора — #if WITH_EDITOR
468     Вызывает RemoveListenedPackages(LiveEditManager, FirstEntry)
471   Если (OnCameraRigEventDelegate.IsBound())
473     Вызывает BroadcastCameraRigEvent(EBlendStackCameraRigEventType::Popped, FirstEntry)
476   Вызывает Entries.RemoveAt(0)
```

<a id="sym-104042"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::AddPackageListeners

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 482 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::AddPackageListeners(FCameraRigEntry & Entry)
```

AST · строки 482–511

```
484 Если (!ensure(Entry.CameraRig))
486   Завершает вызов без значения
489 Объявляет — IGameplayCamerasModule& GameplayCamerasModule = FModuleManager::GetModuleChecked<IGameplayCamerasModule>("GameplayCameras");
490 Объявляет — TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager();
491 Если (!LiveEditManager)
493   Завершает вызов без значения
496 Объявляет — FCameraRigPackages EntryPackages;
497 Вызывает Entry.CameraRig->GatherPackages(EntryPackages)
499 Вызывает Entry.ListenedPackages.Reset()
500 Вызывает Entry.ListenedPackages.Append(EntryPackages)
502 Перебор — for (const UPackage* ListenPackage : EntryPackages)
504   Объявляет — int32& NumListens = AllListenedPackages.FindOrAdd(ListenPackage, 0);
505   Если (NumListens == 0)
507     Вызывает LiveEditManager->AddListener(ListenPackage, this)
509   Операция — ++NumListens
```

<a id="sym-104043"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 513 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages(FCameraRigEntry & Entry)
```

AST · строки 513–518

```
515 Объявляет — IGameplayCamerasModule& GameplayCamerasModule = FModuleManager::GetModuleChecked<IGameplayCamerasModule>("GameplayCameras");
516 Объявляет — TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager();
517 Вызывает RemoveListenedPackages(LiveEditManager, Entry)
```

<a id="sym-104044"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 520 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages(TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager,FCameraRigEntry & Entry)
```

AST · строки 520–545

```
522 Если (!LiveEditManager)
524   Завершает вызов без значения
527 Перебор — for (TWeakObjectPtr<const UPackage> WeakListenPackage : Entry.ListenedPackages)
529   Объявляет — int32* NumListens = AllListenedPackages.Find(WeakListenPackage);
530   Если (ensure(NumListens))
532     Операция — --(*NumListens)
533     Если (*NumListens == 0)
535       Если (const UPackage* ListenPackage = WeakListenPackage.Get())
537         Вызывает LiveEditManager->RemoveListener(ListenPackage, this)
539       Вызывает AllListenedPackages.Remove(WeakListenPackage)
544 Вызывает Entry.ListenedPackages.Reset()
```

<a id="sym-104045"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::BroadcastCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 549 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::BroadcastCameraRigEvent(EBlendStackCameraRigEventType EventType,const FCameraRigEntry & Entry,const UCameraRigTransition * Transition) const
```

AST · строки 549–563

```
551 Объявляет — FBlendStackCameraRigEvent Event;
552 Записывает в Event.EventType значение EventType
553 Записывает в Event.BlendStackEvaluator значение this
554 Записывает в Event.CameraRigInfo значение FCameraRigEvaluationInfo( FCameraRigInstanceID::FromBlendStackEntryID(Entry.EntryID, Layer), Entry.EvaluationContext.Pin(), Entry.CameraRig, &Entry.Result, Entry.RootEvaluator)
560 Записывает в Event.Transition значение Transition
562 Вызывает OnCameraRigEventDelegate.Broadcast(Event)
```

<a id="sym-104046"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 565 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 565–574

```
567 Перебор — for (FCameraRigEntry& Entry : Entries)
569   Вызывает Collector.AddReferencedObject(Entry.CameraRig)
570   Вызывает Collector.AddReferencedObject(Entry.RootNode)
571   Вызывает Entry.ContextResult.AddReferencedObjects(Collector)
572   Вызывает Entry.Result.AddReferencedObjects(Collector)
```

<a id="sym-104047"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 576 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 576–603

```
578 Объявляет — int32 NumEntriesToSerialize = Entries.Num();
580 Если (Ar.IsSaving())
582   Объявляет — int32 NumEntries = Entries.Num();
583   Операция — Ar << NumEntries
585 Иначе
585   Если (Ar.IsLoading())
587     Объявляет — int32 LoadedNumEntries = 0;
588     Операция — Ar << LoadedNumEntries
590     Вызывает ensureMsgf( LoadedNumEntries == Entries.Num(), TEXT("The number of entries changed since this blend stack was serialized!"))
593     Записывает в NumEntriesToSerialize значение LoadedNumEntries
596 Цикл — for (int32 Index = 0; Index < NumEntriesToSerialize; ++Index)
598   Объявляет — FCameraRigEntry& Entry(Entries[Index]);
599   Вызывает Entry.ContextResult.Serialize(Ar)
600   Вызывает Entry.Result.Serialize(Ar)
601   Вызывает Ar.SerializeBits(static_cast<void*>(&Entry.Flags), sizeof(FCameraRigEntry::Flags))
```

<a id="sym-104048"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnPostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 607 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnPostBuildAsset(const FGameplayCameraAssetBuildEvent & BuildEvent)
```

AST · строки 607–650

```
609 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
611   Объявляет — FCameraRigEntry& Entry(Entries[Index]);
612   Объявляет — const bool bRebuildEntry = Entry.ListenedPackages.Contains(BuildEvent.AssetPackage);
613   Если (!bRebuildEntry)
615     Переходит к следующей итерации — continue;
618   Если (!Entry.Flags.bIsFrozen)
621     Вызывает Entry.EvaluatorStorage.DestroyEvaluatorTree()
622     Вызывает Entry.EvaluatorHierarchy.Reset()
625     Записывает в Entry.RootNode->RootNode значение Entry.CameraRig->RootNode
630     Записывает в Entry.RootNode->Blend значение NewObject<UPopBlendCameraNode>(Entry.RootNode, NAME_None)
633     Вызывает InitializeEntry( Entry, Entry.CameraRig, Entry.EvaluationContext.Pin(), Entry.RootNode, Index == Entries.Num() - 1)
640   Иначе
644     Вызывает Entry.Result.VariableTable.UnsetAllValues()
645     Вызывает Entry.Result.ContextDataTable.UnsetAllValues()
648   Вызывает OnEntryReinitialized(Index)
```

<a id="sym-104049"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 657 · function

```
,FBlendStackEntryCameraDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(int32,EntryIndex)
```

Границы Ctags · строки 657–673

```
668 Объявляет — FBlendStackSummaryCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FBlendStackSummaryCameraDebugBlock>(*this);
669 Перебор — for (const FCameraRigEntry& Entry : Entries)
671   Вызывает DebugBlock.AddChild(&Builder.BuildDebugBlock<FCameraPoseLocationTrailDebugBlock>(Entry.Result))
```

<a id="sym-104050"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::BuildDetailedDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 675 · function

```
FBlendStackCameraDebugBlock * UE::Cameras::FBlendStackCameraNodeEvaluator::BuildDetailedDebugBlock(const FCameraDebugBlockBuildParams & Params,const FLinearColor & StartColor,const FLinearColor & EndColor,FCameraDebugBlockBuilder & Builder)
```

AST · строки 675–725

```
680 Объявляет — FBlendStackCameraDebugBlock& StackDebugBlock = Builder.BuildDebugBlock<FBlendStackCameraDebugBlock>();
681 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
683   Объявляет — const FCameraRigEntry& Entry(Entries[Index]);
685   Объявляет — const FLinearColor EntryColor = LerpLinearColorUsingHSV( StartColor, EndColor, Index, Entries.Num());
691   Объявляет — FBlendStackEntryCameraDebugBlock& EntryDebugBlock = Builder.BuildDebugBlock<FBlendStackEntryCameraDebugBlock>();
692   Записывает в EntryDebugBlock.EntryIndex значение Index
693   Записывает в EntryDebugBlock.EntryColor значение EntryColor
694   Записывает в EntryDebugBlock.EntryID значение Entry.EntryID
695   Записывает в EntryDebugBlock.CameraRigName значение GetNameSafe(Entry.CameraRig)
696   Записывает в EntryDebugBlock.bIsFrozen значение Entry.Flags.bIsFrozen
697   Вызывает StackDebugBlock.AddChild(&EntryDebugBlock)
699   Объявляет — FCameraNodeEvaluator* BlendEvaluator = Entry.RootEvaluator ? Entry.RootEvaluator->GetBlendEvaluator() : nullptr;
700   Если (BlendEvaluator)
702     Вызывает Builder.StartParentDebugBlockOverride(EntryDebugBlock)
704     Вызывает BlendEvaluator->BuildDebugBlocks(Params, Builder)
706     Вызывает Builder.EndParentDebugBlockOverride()
708   Иначе
711     Вызывает EntryDebugBlock.AddChild(&Builder.BuildDebugBlock<FCameraDebugBlock>())
714   Объявляет — FCameraNodeEvaluationResultDebugBlock& ResultDebugBlock = Builder.BuildDebugBlock<FCameraNodeEvaluationResultDebugBlock>();
715   Вызывает EntryDebugBlock.AddChild(&ResultDebugBlock)
717   Вызывает ResultDebugBlock.Initialize(Entry.Result, Builder)
718   Вызывает ResultDebugBlock.GetCameraPoseDebugBlock()->WithShowUnchangedCVar(TEXT("GameplayCameras.Debug.BlendStack.ShowUnchanged"))
719   Вызывает ResultDebugBlock.GetVariableTableDebugBlock()->WithShowVariableIDsCVar(TEXT("GameplayCameras.Debug.BlendStack.ShowVariableIDs"))
720   Вызывает ResultDebugBlock.GetContextDataTableDebugBlock()->WithShowDataIDsCVar(TEXT("GameplayCameras.Debug.BlendStack.ShowDataIDs"))
724 Возвращает &StackDebugBlock
```

<a id="sym-104051"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 727 · prototype

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FBlendStackSummaryCameraDebugBlock)
```

[Одноимённые определения макроса](macros.md#macro-1928)

<a id="sym-104052"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 729 · function

```
UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock()
```

AST · строки 729–731

```
730 Пустое тело функции.
```

<a id="sym-104053"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 733 · function

```
UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock(const FBlendStackCameraNodeEvaluator & InEvaluator)
```

AST · строки 733–740

```
735 Объявляет — const UBlendStackCameraNode* BlendStack = InEvaluator.GetCameraNodeAs<UBlendStackCameraNode>();
737 Записывает в NumEntries значение InEvaluator.Entries.Num()
738 Записывает в BlendStackType значение BlendStack->BlendStackType
739 Записывает в BlendStackLayer значение BlendStack->Layer
```

<a id="sym-104054"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 742 · function

```
void UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 742–750

```
744 Если (BlendStackLayer != ECameraRigLayer::None)
746   Объявляет — UEnum* LayerEnum = StaticEnum<ECameraRigLayer>();
747   Вызывает Renderer.AddText(TEXT("(%s) "), *LayerEnum->GetDisplayNameTextByValue((int64)BlendStackLayer).ToString())
749 Вызывает Renderer.AddText(TEXT("%d entries"), NumEntries)
```

<a id="sym-104055"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 752 · function

```
void UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 752–757

```
754 Операция — Ar << NumEntries
755 Операция — Ar << BlendStackType
756 Операция — Ar << BlendStackLayer
```

<a id="sym-104056"></a>

## UE::Cameras::FBlendStackEntryCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 759 · function

```
void UE::Cameras::FBlendStackEntryCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 759–782

```
761 Вызывает Renderer.AddText( TEXT("{cam_passive}[%d ID=%s] {cam_notice}%s{cam_default}"), EntryIndex + 1, *LexToString(EntryID), *CameraRigName)
764 Если (bIsFrozen)
766   Вызывает Renderer.AddText(" {cam_notice2}FROZEN{cam_default}")
768 Вызывает Renderer.NewLine()
772 Объявляет — FScopedGlobalCameraPoseRenderingParams ScopedParams(*LexToString(EntryIndex + 1), EntryColor);
774 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenBlocks(GetChildren());
775 Перебор — for (FCameraDebugBlock* ChildBlock : ChildrenBlocks)
777   Вызывает ChildBlock->DebugDraw(Params, Renderer)
780 Вызывает Renderer.SkipChildrenBlocks()
```

<a id="sym-104057"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 784 · prototype

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FBlendStackCameraDebugBlock)
```

[Одноимённые определения макроса](macros.md#macro-1928)

<a id="sym-104058"></a>

## UE::Cameras::FBlendStackCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackCameraNode.cpp, строка 786 · function

```
void UE::Cameras::FBlendStackCameraDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 786–789

```
788 Операция — Ar << StartEndColors
```

<a id="sym-104059"></a>

## UBlendStackRootCameraNode::UBlendStackRootCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 18 · function

```
UBlendStackRootCameraNode::UBlendStackRootCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjInit)
21 Вызывает AddNodeFlags(ECameraNodeFlags::CustomGetChildren)
```

<a id="sym-104060"></a>

## UBlendStackRootCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 24 · function

```
FCameraNodeChildrenView UBlendStackRootCameraNode::OnGetChildren()
```

AST · строки 24–36

```
26 Объявляет — FCameraNodeChildrenView Children;
27 Если (Blend)
29   Вызывает Children.Add(Blend)
31 Если (RootNode)
33   Вызывает Children.Add(RootNode)
35 Возвращает Children
```

<a id="sym-104061"></a>

## UBlendStackRootCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 38 · function

```
FCameraNodeEvaluatorPtr UBlendStackRootCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 38–42

```
40 Объявляет — using namespace UE::Cameras;
41 Возвращает Builder.BuildEvaluator<FBlendStackRootCameraNodeEvaluator>()
```

<a id="sym-104062"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 50 · function

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FString,CameraRigAssetName)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::NeedsParameterUpdate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 50–59

```
58 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsParameterUpdate)
```

<a id="sym-104063"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 61 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnGetChildren()
```

AST · строки 61–77

```
63 Объявляет — FCameraNodeEvaluatorChildrenView Children;
64 Если (BlendEvaluator)
66   Вызывает Children.Add(BlendEvaluator)
68 Перебор — for (FBlendedParameterOverrides& BlendedParameterOverrides : BlendedParameterOverridesStack)
70   Вызывает Children.Add(BlendedParameterOverrides.BlendEvaluator)
72 Если (RootEvaluator)
74   Вызывает Children.Add(RootEvaluator)
76 Возвращает Children
```

<a id="sym-104064"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 79 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 79–85

```
81 Объявляет — const UBlendStackRootCameraNode* RootNode = GetCameraNodeAs<UBlendStackRootCameraNode>();
83 Записывает в BlendEvaluator значение Params.BuildEvaluatorAs<FBlendCameraNodeEvaluator>(RootNode->Blend)
84 Записывает в RootEvaluator значение Params.BuildEvaluator(RootNode->RootNode)
```

<a id="sym-104065"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 87 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 87–99

```
89 Объявляет — const UBlendStackRootCameraNode* RootNode = GetCameraNodeAs<UBlendStackRootCameraNode>();
90 Если (RootNode->RootNode)
92   Объявляет — const UCameraRigAsset* CameraRig = RootNode->RootNode->GetTypedOuter<const UCameraRigAsset>();
93   Записывает в BlendablePrefabCameraRig значение FindInnermostCameraRigPrefab(CameraRig)
95   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
96     Записывает в CameraRigAssetName значение GetNameSafe(CameraRig)
```

<a id="sym-104066"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetBlendEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 101 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetBlendEvaluator(FBlendCameraNodeEvaluator * InBlendEvaluator)
```

Выполняет присваивание BlendEvaluator из InBlendEvaluator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в BlendEvaluator значение InBlendEvaluator
```

<a id="sym-104067"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetRootEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 106 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetRootEvaluator(FCameraNodeEvaluator * InRootEvaluator)
```

Выполняет присваивание RootEvaluator из InRootEvaluator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в RootEvaluator значение InRootEvaluator
```

<a id="sym-104068"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::CompareCameraRigForMerging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 111 · function

```
ECameraRigMergingEligibility UE::Cameras::FBlendStackRootCameraNodeEvaluator::CompareCameraRigForMerging(const UCameraRigAsset * CameraRig) const
```

AST · строки 111–132

```
113 Объявляет — const UCameraRigAsset* NewCameraRigPrefab = FindInnermostCameraRigPrefab(CameraRig);
115 Если (NewCameraRigPrefab != BlendablePrefabCameraRig)
117   Возвращает ECameraRigMergingEligibility::Different
120 Если (BlendedParameterOverridesStack.IsEmpty())
122   Возвращает ECameraRigMergingEligibility::EligibleForMerge
125 Объявляет — const FBlendedParameterOverrides& TopEntry = BlendedParameterOverridesStack.Top();
126 Если (TopEntry.CameraRig == CameraRig)
128   Возвращает ECameraRigMergingEligibility::Active
131 Возвращает ECameraRigMergingEligibility::EligibleForMerge
```

<a id="sym-104069"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::MergeCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 134 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::MergeCameraRig(const FCameraNodeEvaluatorBuildParams & BuildParams,const FCameraNodeEvaluatorInitializeParams & InitParams,FCameraNodeEvaluationResult & InitResult,const UCameraRigAsset * CameraRig,const UBlendCameraNode * Blend)
```

AST · строки 134–178

```
141 Если (!ensureMsgf(CameraRig, TEXT("No camera rig given.")))
143   Завершает вызов без значения
146 Если (!ensureMsgf(BlendablePrefabCameraRig, TEXT("Adding blended parameter overrides for a camera rig that doesn't support it.")))
149   Завершает вызов без значения
152 Вызывает InitializeBlendedParameterOverridesStack()
154 Объявляет — FBlendedParameterOverrides BlendedParameterOverrides;
155 Записывает в BlendedParameterOverrides.CameraRig значение CameraRig
156 Записывает в BlendedParameterOverrides.Blend значение Blend
158 Вызывает BuildNestedPrefabTrail(CameraRig, BlendedParameterOverrides.PrefabTrail)
160 Объявляет — const FCameraObjectAllocationInfo& AllocationInfo = BlendablePrefabCameraRig->AllocationInfo;
161 Вызывает BlendedParameterOverrides.Result.VariableTable.Initialize(AllocationInfo.VariableTableInfo)
163 Если (Blend)
165   Записывает в BlendedParameterOverrides.BlendEvaluator значение BuildParams.BuildEvaluatorAs<FBlendCameraNodeEvaluator>(Blend)
167 Если (BlendedParameterOverrides.BlendEvaluator)
169   Вызывает BlendedParameterOverrides.BlendEvaluator->Initialize(InitParams, InitResult)
172 Вызывает BlendedParameterOverridesStack.Add(MoveTemp(BlendedParameterOverrides))
175 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
176   Записывает в CameraRigAssetName значение GetNameSafe(CameraRig)
```

<a id="sym-104070"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigPrefab

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 180 · function

```
const UCameraRigAsset * UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigPrefab(const UCameraRigAsset * CameraRig)
```

AST · строки 180–188

```
182 Если (CameraRig)
184   Объявляет — TArray<TObjectPtr<const UCameraRigCameraNode>> PrefabTrail;
185   Возвращает BuildNestedPrefabTrail(CameraRig, PrefabTrail)
187 Возвращает nullptr
```

<a id="sym-104071"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 190 · function

```
FCameraNodeEvaluator * UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigEvaluator(FCameraNodeEvaluator * CameraNodeEvaluator)
```

AST · строки 190–198

```
192 Если (CameraNodeEvaluator)
194   Объявляет — TArray<FCameraRigCameraNodeEvaluator*> EvaluatorTrail;
195   Возвращает BuildNestedEvaluatorTrail(CameraNodeEvaluator, EvaluatorTrail)
197 Возвращает CameraNodeEvaluator
```

<a id="sym-104072"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::InitializeBlendedParameterOverridesStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 200 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::InitializeBlendedParameterOverridesStack()
```

AST · строки 200–225

```
202 Если (!BlendedParameterOverridesStack.IsEmpty())
204   Завершает вызов без значения
209 Объявляет — FCameraNodeEvaluator* InnermostRootEvaluator = FindInnermostCameraRigEvaluator(RootEvaluator);
210 Записывает в RootEvaluator значение InnermostRootEvaluator
212 Объявляет — const UBlendStackRootCameraNode* ThisNode = GetCameraNodeAs<UBlendStackRootCameraNode>();
213 Объявляет — const UCameraRigAsset* OriginalCameraRig = ThisNode->RootNode->GetTypedOuter<const UCameraRigAsset>();
215 Объявляет — FBlendedParameterOverrides InitialParameterOverrides;
216 Записывает в InitialParameterOverrides.CameraRig значение OriginalCameraRig
219 Вызывает BuildNestedPrefabTrail(OriginalCameraRig, InitialParameterOverrides.PrefabTrail)
221 Объявляет — const FCameraObjectAllocationInfo& AllocationInfo = BlendablePrefabCameraRig->AllocationInfo;
222 Вызывает InitialParameterOverrides.Result.VariableTable.Initialize(AllocationInfo.VariableTableInfo)
224 Вызывает BlendedParameterOverridesStack.Add(MoveTemp(InitialParameterOverrides))
```

<a id="sym-104073"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedPrefabTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 227 · function

```
const UCameraRigAsset * UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedPrefabTrail(const UCameraRigAsset * CameraRig,TArray<TObjectPtr<const UCameraRigCameraNode>> & OutPrefabNodes)
```

AST · строки 227–242

```
229 Если (const UCameraRigCameraNode* PrefabNode = Cast<const UCameraRigCameraNode>(CameraRig->RootNode))
231   Если (ensureMsgf(!OutPrefabNodes.Contains(PrefabNode), TEXT("Circular camera rig prefab reference detected!")))
233     Вызывает OutPrefabNodes.Add(PrefabNode)
235     Если (const UCameraRigAsset* InnerCameraRig = PrefabNode->CameraRigReference.GetCameraRig())
237       Возвращает BuildNestedPrefabTrail(InnerCameraRig, OutPrefabNodes)
241 Возвращает CameraRig
```

<a id="sym-104074"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedEvaluatorTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 244 · function

```
FCameraNodeEvaluator * UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedEvaluatorTrail(FCameraNodeEvaluator * CameraNodeEvaluator,TArray<FCameraRigCameraNodeEvaluator * > & OutPrefabEvaluators)
```

AST · строки 244–259

```
246 Если (FCameraRigCameraNodeEvaluator* PrefabNodeEvaluator = CameraNodeEvaluator->CastThis<FCameraRigCameraNodeEvaluator>())
248   Если (ensureMsgf(!OutPrefabEvaluators.Contains(PrefabNodeEvaluator), TEXT("Circular camera rig prefab reference detected!")))
250     Вызывает OutPrefabEvaluators.Add(PrefabNodeEvaluator)
252     Если (FCameraNodeEvaluator* InnerNodeEvaluator = PrefabNodeEvaluator->GetCameraRigRootEvaluator())
254       Возвращает BuildNestedEvaluatorTrail(InnerNodeEvaluator, OutPrefabEvaluators)
258 Возвращает CameraNodeEvaluator
```

<a id="sym-104075"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 261 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

Передаёт управление RunBlendedParameterOverridesStack с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает RunBlendedParameterOverridesStack(Params, OutResult)
```

<a id="sym-104076"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 266 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 266–276

```
268 Если (BlendEvaluator)
270   Вызывает BlendEvaluator->Run(Params, OutResult)
272 Если (RootEvaluator)
274   Вызывает RootEvaluator->Run(Params, OutResult)
```

<a id="sym-104077"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::RunBlendedParameterOverridesStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 278 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::RunBlendedParameterOverridesStack(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 278–329

```
280 Если (BlendedParameterOverridesStack.IsEmpty())
282   Завершает вызов без значения
285 Объявляет — int32 PopEntriesBelow = INDEX_NONE;
286 Цикл — for (int32 EntryIndex = 0; EntryIndex < BlendedParameterOverridesStack.Num(); ++EntryIndex)
288   Объявляет — FBlendedParameterOverrides& BlendedParameterOverrides(BlendedParameterOverridesStack[EntryIndex]);
289   Операция — FCameraNodeEvaluationResult& CurResult(BlendedParameterOverrides.Result)
293   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(&CurResult.VariableTable, nullptr);
294   Вызывает Helper.ApplyParameterDefaults(BlendablePrefabCameraRig)
297   Цикл — for (int32 Index = BlendedParameterOverrides.PrefabTrail.Num() - 1; Index >= 0; --Index)
299     Объявляет — const UCameraRigCameraNode* CurPrefabNode = BlendedParameterOverrides.PrefabTrail[Index];
300     Вызывает CurPrefabNode->CameraRigReference.ApplyParameterOverrides(CurResult.VariableTable, false)
304   Если (BlendedParameterOverrides.BlendEvaluator)
306     Вызывает BlendedParameterOverrides.BlendEvaluator->Run(Params.EvaluationParams, CurResult)
308     Объявляет — FCameraNodePreBlendParams BlendParams(Params.EvaluationParams, Params.LastCameraPose, CurResult.VariableTable);
309     Записывает в BlendParams.VariableTableFilter значение ECameraVariableTableFilter::InputOnly
310     Объявляет — FCameraNodePreBlendResult BlendResult(OutResult.VariableTable);
311     Вызывает BlendedParameterOverrides.BlendEvaluator->BlendParameters(BlendParams, BlendResult)
313     Если (BlendResult.bIsBlendFinished && BlendResult.bIsBlendFull)
315       Записывает в PopEntriesBelow значение EntryIndex
318   Иначе
320     Вызывает OutResult.VariableTable.Override(CurResult.VariableTable, ECameraVariableTableFilter::InputOnly)
322     Записывает в PopEntriesBelow значение EntryIndex
325 Если (PopEntriesBelow > 0)
327   Вызывает BlendedParameterOverridesStack.RemoveAt(0, PopEntriesBelow)
```

<a id="sym-104078"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 331 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 331–342

```
333 Вызывает Collector.AddReferencedObject(BlendablePrefabCameraRig)
335 Перебор — for (FBlendedParameterOverrides& BlendedParameterOverrides: BlendedParameterOverridesStack)
337   Вызывает Collector.AddReferencedObject(BlendedParameterOverrides.CameraRig)
338   Вызывает Collector.AddReferencedObject(BlendedParameterOverrides.Blend)
339   Вызывает Collector.AddReferencedObjects(BlendedParameterOverrides.PrefabTrail)
340   Вызывает BlendedParameterOverrides.Result.AddReferencedObjects(Collector)
```

<a id="sym-104079"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 346 · function

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 346–396

```
348 Объявляет — FBlendStackRootCameraDebugBlock& DebugBlock = Builder.StartChildDebugBlock<FBlendStackRootCameraDebugBlock>();
349 Записывает в DebugBlock.CameraRigAssetName значение CameraRigAssetName
350 Вызывает Algo::Transform(BlendedParameterOverridesStack, DebugBlock.BlendedParameterOverridesEntries, [](const FBlendedParameterOverrides& Item) { return GetNameSafe(Item.CameraRig); })
356 Если (BlendEvaluator)
358   Вызывает BlendEvaluator->BuildDebugBlocks(Params, Builder)
360 Иначе
363   Вызывает Builder.StartChildDebugBlock<FCameraDebugBlock>()
364   Вызывает Builder.EndChildDebugBlock()
367 Вызывает Builder.StartChildDebugBlock<FCameraDebugBlock>()
368 Перебор — for (const FBlendedParameterOverrides& BlendedParameterOverrides : BlendedParameterOverridesStack)
370   Если (BlendedParameterOverrides.BlendEvaluator)
372     Вызывает BlendedParameterOverrides.BlendEvaluator->BuildDebugBlocks(Params, Builder)
374   Иначе
377     Вызывает Builder.StartChildDebugBlock<FCameraDebugBlock>()
378     Вызывает Builder.EndChildDebugBlock()
381 Вызывает Builder.EndChildDebugBlock()
383 Если (RootEvaluator)
385   Вызывает RootEvaluator->BuildDebugBlocks(Params, Builder)
387 Иначе
390   Вызывает Builder.StartChildDebugBlock<FCameraDebugBlock>()
391   Вызывает Builder.EndChildDebugBlock()
394 Вызывает Builder.EndChildDebugBlock()
395 Вызывает Builder.SkipChildren()
```

<a id="sym-104080"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuildDebugBlocks::__anonaa51cc780102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 352 · function

```
UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuildDebugBlocks::__anonaa51cc780102(const FBlendedParameterOverrides& Item)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — []
353 Возвращает GetNameSafe(Item.CameraRig)
```

<a id="sym-104081"></a>

## UE::Cameras::FBlendStackRootCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.cpp, строка 398 · function

```
void UE::Cameras::FBlendStackRootCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 398–429

```
400 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
402 Вызывает Renderer.AddText(TEXT("{cam_passive}<Blend>{cam_default}\n"))
403 Вызывает Renderer.AddIndent()
404 Вызывает ChildrenView[0]->DebugDraw(Params, Renderer)
405 Вызывает Renderer.RemoveIndent()
407 Если (!BlendedParameterOverridesEntries.IsEmpty())
409   Вызывает Renderer.AddText(TEXT("{cam_passive}<%d Merged Camera Rigs>{cam_default}\n"), BlendedParameterOverridesEntries.Num())
410   Вызывает Renderer.AddIndent()
412   Объявляет — int32 ChildIndex = 0;
413   Перебор — for (FCameraDebugBlock* ParameterOverridesDebugBlock : ChildrenView[1]->GetChildren())
415     Объявляет — const FString& ParameterOverridesCameraRigName = BlendedParameterOverridesEntries[ChildIndex++];
416     Вызывает Renderer.AddText(ParameterOverridesCameraRigName)
417     Вызывает ParameterOverridesDebugBlock->DebugDraw(Params, Renderer)
420   Вызывает Renderer.RemoveIndent()
423 Вызывает Renderer.AddText(TEXT("{cam_passive}<CameraRig> {cam_default}Running {cam_notice}%s{cam_default}\n"), *CameraRigAssetName)
424 Вызывает Renderer.AddIndent()
425 Вызывает ChildrenView[2]->DebugDraw(Params, Renderer)
426 Вызывает Renderer.RemoveIndent()
428 Вызывает Renderer.SkipAllBlocks()
```

<a id="sym-104082"></a>

## UBlendStackRootCameraNode::UBlendStackRootCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 26 · prototype

```
UBlendStackRootCameraNode::UBlendStackRootCameraNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0105.md#sym-104059)

<a id="sym-104083"></a>

## UBlendStackRootCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 31 · prototype

```
FCameraNodeChildrenView UBlendStackRootCameraNode::OnGetChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104060)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-104084"></a>

## UBlendStackRootCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 32 · prototype

```
FCameraNodeEvaluatorPtr UBlendStackRootCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104061)

<a id="sym-104085"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::FBlendStackRootCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 67 · prototype

```
UE::Cameras::FBlendStackRootCameraNodeEvaluator::FBlendStackRootCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-104086"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::GetBlendEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 69 · function

```
FBlendCameraNodeEvaluator * UE::Cameras::FBlendStackRootCameraNodeEvaluator::GetBlendEvaluator() const
```

AST · строки 69–69

```
69 Возвращает BlendEvaluator
```

<a id="sym-104087"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::GetRootEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 70 · function

```
FCameraNodeEvaluator * UE::Cameras::FBlendStackRootCameraNodeEvaluator::GetRootEvaluator() const
```

AST · строки 70–70

```
70 Возвращает RootEvaluator
```

<a id="sym-104088"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetBlendEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 72 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetBlendEvaluator(FBlendCameraNodeEvaluator * InBlendEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104066)

<a id="sym-104089"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetRootEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 73 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::SetRootEvaluator(FCameraNodeEvaluator * InRootEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104067)

<a id="sym-104090"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::CompareCameraRigForMerging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 75 · prototype

```
ECameraRigMergingEligibility UE::Cameras::FBlendStackRootCameraNodeEvaluator::CompareCameraRigForMerging(const UCameraRigAsset * CameraRig) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104068)

<a id="sym-104091"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::MergeCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 77 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::MergeCameraRig(const FCameraNodeEvaluatorBuildParams & BuildParams,const FCameraNodeEvaluatorInitializeParams & InitParams,FCameraNodeEvaluationResult & InitResult,const UCameraRigAsset * CameraRig,const UBlendCameraNode * Blend)
```

[Разбор связанной реализации](symbols-0105.md#sym-104069)

<a id="sym-104092"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 87 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104063)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-104093"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 88 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104064)

<a id="sym-104094"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 89 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104065)

<a id="sym-104095"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 90 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104075)

<a id="sym-104096"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 91 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104076)

<a id="sym-104097"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 92 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104078)

<a id="sym-104098"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 95 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104079)

<a id="sym-104099"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigPrefab

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 102 · prototype

```
const UCameraRigAsset * UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigPrefab(const UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0105.md#sym-104070)

<a id="sym-104100"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 103 · prototype

```
FCameraNodeEvaluator * UE::Cameras::FBlendStackRootCameraNodeEvaluator::FindInnermostCameraRigEvaluator(FCameraNodeEvaluator * CameraNodeEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104071)

<a id="sym-104101"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedPrefabTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 105 · prototype

```
const UCameraRigAsset * UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedPrefabTrail(const UCameraRigAsset * CameraRig,TArray<TObjectPtr<const UCameraRigCameraNode>> & OutPrefabNodes)
```

[Разбор связанной реализации](symbols-0105.md#sym-104073)

<a id="sym-104102"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedEvaluatorTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 106 · prototype

```
FCameraNodeEvaluator * UE::Cameras::FBlendStackRootCameraNodeEvaluator::BuildNestedEvaluatorTrail(FCameraNodeEvaluator * CameraNodeEvaluator,TArray<FCameraRigCameraNodeEvaluator * > & OutPrefabEvaluators)
```

[Разбор связанной реализации](symbols-0105.md#sym-104074)

<a id="sym-104103"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::InitializeBlendedParameterOverridesStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 108 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::InitializeBlendedParameterOverridesStack()
```

[Разбор связанной реализации](symbols-0105.md#sym-104072)

<a id="sym-104104"></a>

## UE::Cameras::FBlendStackRootCameraNodeEvaluator::RunBlendedParameterOverridesStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BlendStackRootCameraNode.h, строка 109 · prototype

```
void UE::Cameras::FBlendStackRootCameraNodeEvaluator::RunBlendedParameterOverridesStack(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104077)

<a id="sym-104105"></a>

## UE::Cameras::Private::FBuiltInCameraVariablesGuids::FBuiltInCameraVariablesGuids

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 25 · function

```
UE::Cameras::Private::FBuiltInCameraVariablesGuids::FBuiltInCameraVariablesGuids()
```

AST · строки 25–36

```
27 Записывает в YawGuid значение FGuid(0x6E23348F, 0x290E460F, 0x9432ED80, 0xE7CA03F2)
28 Записывает в PitchGuid значение FGuid(0xB7142BDA, 0x677545A4, 0xB06CD07B, 0x712D1F89)
29 Записывает в RollGuid значение FGuid(0xDABC149B, 0xDE7D4917, 0x820C7EEB, 0xE2A9846C)
30 Записывает в ZoomGuid значение FGuid(0x56BF6A94, 0x87B34648, 0x84A4391B, 0xDAD27061)
32 Записывает в YawPitchGuid значение FGuid(0x67B7828D, 0xC6454907, 0x92BEB40D, 0xEB8C838C)
34 Записывает в FreezeControlRotationGuid значение FGuid(0x39EDC23E, 0x70F24041, 0x971B7BD6, 0x80F640D1)
35 Записывает в ControlRotationGuid значение FGuid(0x2AB5FCA4, 0xD62C494C, 0xB700C8F9, 0x8CD2D8E8)
```

<a id="sym-104106"></a>

## UE::Cameras::Private::MakeCameraVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 39 · function

```
void UE::Cameras::Private::MakeCameraVariableDefinition(FCameraVariableDefinition & OutDefinition,const FGuid & VariableGuid,ECameraVariableType VariableType,bool bIsInput,const FString & VariableName)
```

AST · строки 39–50

```
44 Записывает в OutDefinition.VariableID значение FCameraVariableID::FromHashValue(GetTypeHash(VariableGuid))
45 Записывает в OutDefinition.VariableType значение VariableType
46 Записывает в OutDefinition.bIsInput значение bIsInput
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Записывает в OutDefinition.VariableName значение VariableName
```

<a id="sym-104107"></a>

## UE::Cameras::FBuiltInCameraVariables::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 54 · function

```
const FBuiltInCameraVariables & UE::Cameras::FBuiltInCameraVariables::Get()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FBuiltInCameraVariables Instance;
57 Возвращает Instance
```

<a id="sym-104108"></a>

## UE::Cameras::FBuiltInCameraVariables::FBuiltInCameraVariables

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 60 · function

```
UE::Cameras::FBuiltInCameraVariables::FBuiltInCameraVariables()
```

AST · строки 60–75

```
62 Объявляет — using namespace Private;
64 Объявляет — FBuiltInCameraVariablesGuids KnownGuids;
66 Вызывает MakeCameraVariableDefinition(YawDefinition, KnownGuids.YawGuid, ECameraVariableType::Double, true, TEXT("Yaw"))
67 Вызывает MakeCameraVariableDefinition(PitchDefinition, KnownGuids.PitchGuid, ECameraVariableType::Double, true, TEXT("Pitch"))
68 Вызывает MakeCameraVariableDefinition(RollDefinition, KnownGuids.RollGuid, ECameraVariableType::Double, true, TEXT("Roll"))
69 Вызывает MakeCameraVariableDefinition(ZoomDefinition, KnownGuids.ZoomGuid, ECameraVariableType::Double, true, TEXT("Zoom"))
71 Вызывает MakeCameraVariableDefinition(YawPitchDefinition, KnownGuids.YawPitchGuid, ECameraVariableType::Vector2d, true, TEXT("YawPitch"))
73 Вызывает MakeCameraVariableDefinition(FreezeControlRotationDefinition, KnownGuids.FreezeControlRotationGuid, ECameraVariableType::Boolean, true, TEXT("FreezeControlRotation"))
74 Вызывает MakeCameraVariableDefinition(ControlRotationDefinition, KnownGuids.ControlRotationGuid, ECameraVariableType::Rotator3d, true, TEXT("ControlRotation"))
```

<a id="sym-104109"></a>

## UE::Cameras::FBuiltInCameraVariables::GetDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 77 · function

```
const FCameraVariableDefinition & UE::Cameras::FBuiltInCameraVariables::GetDefinition(EBuiltInDoubleCameraVariable BuiltInVariable) const
```

Границы Ctags · строки 77–93

```
79 Объявляет — static const FCameraVariableDefinition Invalid;
80 Выбор ветви — switch (BuiltInVariable)
82   Ветка EBuiltInDoubleCameraVariable::Yaw
83     Возвращает YawDefinition
84   Ветка EBuiltInDoubleCameraVariable::Pitch
85     Возвращает PitchDefinition
86   Ветка EBuiltInDoubleCameraVariable::Roll
87     Возвращает RollDefinition
88   Ветка EBuiltInDoubleCameraVariable::Zoom
89     Возвращает ZoomDefinition
90   Ветка default
91     Возвращает Invalid
```

<a id="sym-104110"></a>

## UE::Cameras::FBuiltInCameraVariables::GetDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 95 · function

```
const FCameraVariableDefinition & UE::Cameras::FBuiltInCameraVariables::GetDefinition(EBuiltInVector2dCameraVariable BuiltInVariable) const
```

Границы Ctags · строки 95–105

```
97 Объявляет — static const FCameraVariableDefinition Invalid;
98 Выбор ветви — switch (BuiltInVariable)
100   Ветка EBuiltInVector2dCameraVariable::YawPitch
101     Возвращает YawPitchDefinition
102   Ветка default
103     Возвращает Invalid
```

<a id="sym-104111"></a>

## UE::Cameras::FBuiltInCameraVariables::GetDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BuiltInCameraVariables.cpp, строка 107 · function

```
const FCameraVariableDefinition & UE::Cameras::FBuiltInCameraVariables::GetDefinition(EBuiltInRotator3dCameraVariable BuiltInVariable) const
```

Границы Ctags · строки 107–117

```
109 Объявляет — static const FCameraVariableDefinition Invalid;
110 Выбор ветви — switch (BuiltInVariable)
112   Ветка EBuiltInRotator3dCameraVariable::ControlRotation
113     Возвращает ControlRotationDefinition
114   Ветка default
115     Возвращает Invalid
```

<a id="sym-104112"></a>

## UCameraAssetInterfaceParameter::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 19 · function

```
void UCameraAssetInterfaceParameter::PostLoad()
```

AST · строки 19–27

```
21 Если (!Guid.IsValid())
23   Записывает в Guid значение FGuid::NewGuid()
26 Вызывает Super::PostLoad()
```

<a id="sym-104113"></a>

## UCameraAssetInterfaceParameter::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 29 · function

```
void UCameraAssetInterfaceParameter::PostInitProperties()
```

AST · строки 29–38

```
31 Вызывает Super::PostInitProperties()
33 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_WasLoaded) && !Guid.IsValid())
36   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104114"></a>

## UCameraAssetInterfaceParameter::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 40 · function

```
void UCameraAssetInterfaceParameter::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 40–48

```
42 Вызывает Super::PostDuplicate(DuplicateMode)
44 Если (DuplicateMode == EDuplicateMode::Normal)
46   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104115"></a>

## UCameraAssetInterfaceParameter::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 50 · function

```
bool UCameraAssetInterfaceParameter::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

AST · строки 50–74

```
52 Объявляет — UCameraRigAsset* CameraRig = SourceCameraRig.Get();
53 Если (!CameraRig)
55   Возвращает false
58 Объявляет — const FCameraObjectInterfaceParameterDefinition* SourceParameter = CameraRig->GetParameterDefinitions() .FindByPredicate( [this](const FCameraObjectInterfaceParameterDefinition& Item) { return Item.ParameterName == SourceParameterName; });
64 Если (!SourceParameter)
66   Возвращает false
70 Записывает в OutParameterDefinition значение *SourceParameter
71 Записывает в OutParameterDefinition.ParameterName значение FName(InterfaceParameterName)
73 Возвращает true
```

<a id="sym-104116"></a>

## UCameraAssetInterfaceParameter::GetParameterDefinition::__anon43f90f130102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 61 · function

```
UCameraAssetInterfaceParameter::GetParameterDefinition::__anon43f90f130102(const FCameraObjectInterfaceParameterDefinition& Item)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this]
62 Возвращает Item.ParameterName == SourceParameterName
```

<a id="sym-104117"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 76 · function

```
bool operator ==(const FCameraAssetAllocationInfo & A,const FCameraAssetAllocationInfo & B)
```

AST · строки 76–80

```
78 Возвращает A.VariableTableInfo == B.VariableTableInfo && A.ContextDataTableInfo == B.ContextDataTableInfo
```

<a id="sym-104118"></a>

## UCameraAsset::SetCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 84 · function

```
void UCameraAsset::SetCameraDirector(UCameraDirector * InCameraDirector)
```

AST · строки 84–96

```
86 Объявляет — using namespace UE::Cameras;
88 Если (CameraDirector != InCameraDirector)
90   Записывает в CameraDirector значение InCameraDirector
92   Объявляет — TCameraPropertyChangedEvent<UCameraDirector*> ChangedEvent;
93   Записывает в ChangedEvent.NewValue значение CameraDirector
94   Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnCameraDirectorChanged, this, ChangedEvent)
```

<a id="sym-104119"></a>

## UCameraAsset::AddEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 98 · function

```
void UCameraAsset::AddEnterTransition(UCameraRigTransition * InTransition)
```

AST · строки 98–109

```
100 Объявляет — using namespace UE::Cameras;
102 Вызывает ensure(InTransition)
104 Вызывает EnterTransitions.Add(InTransition)
106 Объявляет — TCameraArrayChangedEvent<UCameraRigTransition*> ChangedEvent;
107 Записывает в ChangedEvent.EventType значение ECameraArrayChangedEventType::Add
108 Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnEnterTransitionsChanged, this, ChangedEvent)
```

<a id="sym-104120"></a>

## UCameraAsset::RemoveEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 111 · function

```
int32 UCameraAsset::RemoveEnterTransition(UCameraRigTransition * InTransition)
```

AST · строки 111–123

```
113 Объявляет — using namespace UE::Cameras;
115 Объявляет — const int32 NumRemoved = EnterTransitions.Remove(InTransition);
116 Если (NumRemoved > 0)
118   Объявляет — TCameraArrayChangedEvent<UCameraRigTransition*> ChangedEvent;
119   Записывает в ChangedEvent.EventType значение ECameraArrayChangedEventType::Remove
120   Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnEnterTransitionsChanged, this, ChangedEvent)
122 Возвращает NumRemoved
```

<a id="sym-104121"></a>

## UCameraAsset::AddExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 125 · function

```
void UCameraAsset::AddExitTransition(UCameraRigTransition * InTransition)
```

AST · строки 125–136

```
127 Объявляет — using namespace UE::Cameras;
129 Вызывает ensure(InTransition)
131 Вызывает ExitTransitions.Add(InTransition)
133 Объявляет — TCameraArrayChangedEvent<UCameraRigTransition*> ChangedEvent;
134 Записывает в ChangedEvent.EventType значение ECameraArrayChangedEventType::Add
135 Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnExitTransitionsChanged, this, ChangedEvent)
```

<a id="sym-104122"></a>

## UCameraAsset::RemoveExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 138 · function

```
int32 UCameraAsset::RemoveExitTransition(UCameraRigTransition * InTransition)
```

AST · строки 138–150

```
140 Объявляет — using namespace UE::Cameras;
142 Объявляет — const int32 NumRemoved = ExitTransitions.Remove(InTransition);
143 Если (NumRemoved > 0)
145   Объявляет — TCameraArrayChangedEvent<UCameraRigTransition*> ChangedEvent;
146   Записывает в ChangedEvent.EventType значение ECameraArrayChangedEventType::Remove
147   Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnExitTransitionsChanged, this, ChangedEvent)
149 Возвращает NumRemoved
```

<a id="sym-104123"></a>

## UCameraAsset::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 152 · function

```
void UCameraAsset::Serialize(FArchive & Ar)
```

AST · строки 152–167

```
156 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
157   Вызывает Ar.UsingCustomVersion(FOverridablePropertyBagCustomVersion::GUID)
160 Вызывает Super::Serialize(Ar)
162 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
163   Записывает в bDefaultParametersMayHaveMissingPropertyFlags значение Ar.CustomVer(FOverridablePropertyBagCustomVersion::GUID) < FOverridablePropertyBagCustomVersion::MissingPropertyFlags
164   Ветка препроцессора — #else
165     Записывает в bDefaultParametersMayHaveMissingPropertyFlags значение true
```

<a id="sym-104124"></a>

## UCameraAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 169 · function

```
void UCameraAsset::PostLoad()
```

AST · строки 169–202

```
171 Вызывает Super::PostLoad()
173 Если (bDefaultParametersMayHaveMissingPropertyFlags)
175   Объявляет — using namespace UE::Cameras;
176   Вызывает FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties(ParameterDefinitions, DefaultParameters)
177   Записывает в bDefaultParametersMayHaveMissingPropertyFlags значение false
180 Ветка препроцессора — #if WITH_EDITOR
181   Если (CameraDirector)
183     Объявляет — EObjectFlags Flags = CameraDirector->GetFlags();
184     Если (EnumHasAnyFlags(Flags, (RF_Public | RF_Standalone)))
186       Вызывает UE_LOGF(LogCameraSystem, Warning, "Removing incorrect object flags from camera director inside '%ls', please re-save the asset.", *GetPathNameSafe(this))
189       Вызывает CameraDirector->Modify()
190       Вызывает CameraDirector->ClearFlags(RF_Public | RF_Standalone)
195 Если (ParameterDefinitions.Num() > 0 && Interface.Parameters.IsEmpty())
200   Записывает в bNeedsDefaultInterface значение true
```

<a id="sym-104125"></a>

## UCameraAsset::GetAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 204 · function

```
void UCameraAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 204–212

```
206 Если (CameraDirector)
208   Вызывает CameraDirector->ExtendAssetRegistryTags(Context)
211 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-104126"></a>

## UCameraAsset::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 216 · function

```
void UCameraAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 216–239

```
218 Объявляет — using namespace UE::Cameras;
220 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
221 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCameraAsset, CameraDirector))
223   Объявляет — TCameraPropertyChangedEvent<UCameraDirector*> ChangedEvent;
224   Записывает в ChangedEvent.NewValue значение CameraDirector
225   Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnCameraDirectorChanged, this, ChangedEvent)
227 Иначе
227   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCameraAsset, EnterTransitions))
229     Объявляет — TCameraArrayChangedEvent<UCameraRigTransition*> ChangedEvent(PropertyChangedEvent.ChangeType);
230     Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnEnterTransitionsChanged, this, ChangedEvent)
232   Иначе
232     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCameraAsset, ExitTransitions))
234       Объявляет — TCameraArrayChangedEvent<UCameraRigTransition*> ChangedEvent(PropertyChangedEvent.ChangeType);
235       Вызывает EventHandlers.Notify(&ICameraAssetEventHandler::OnExitTransitionsChanged, this, ChangedEvent)
238 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-104127"></a>

## UCameraAsset::BuildCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 243 · function

```
void UCameraAsset::BuildCamera()
```

AST · строки 243–251

```
245 Объявляет — using namespace UE::Cameras;
247 Объявляет — FCameraBuildLog BuildLog;
248 Вызывает BuildLog.SetForwardMessagesToLogging(true)
249 Объявляет — FCameraBuildContext BuildContext(BuildLog);
250 Вызывает BuildCamera(BuildContext)
```

<a id="sym-104128"></a>

## UCameraAsset::BuildCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 253 · function

```
void UCameraAsset::BuildCamera(UE::Cameras::FCameraBuildContext & InBuildContext)
```

AST · строки 253–259

```
255 Объявляет — using namespace UE::Cameras;
257 Объявляет — FCameraAssetBuilder Builder(InBuildContext);
258 Вызывает Builder.BuildCamera(this)
```

<a id="sym-104129"></a>

## UCameraAsset::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 261 · function

```
void UCameraAsset::DirtyBuildStatus()
```

Выполняет присваивание BuildStatus из ECameraBuildStatus::Dirty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в BuildStatus значение ECameraBuildStatus::Dirty
```

<a id="sym-104130"></a>

## UCameraAsset::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 266 · function

```
void UCameraAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 266–285

```
268 Ветка препроцессора — #if WITH_EDITOR
270   Объявляет — const bool bIsUserObject = !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject);
271   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
272     Объявляет — const bool bIsEditorAutoSave = ObjectSaveContext.IsFromAutoSave();
273     Ветка препроцессора — #else
274       Объявляет — const bool bIsEditorAutoSave = ((ObjectSaveContext.GetSaveFlags() & SAVE_FromAutosave) != 0);
276   Если (bIsUserObject && !bIsEditorAutoSave)
279     Вызывает BuildCamera()
284 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-104131"></a>

## UCameraAsset::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 289 · function

```
void UCameraAsset::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 289–293

```
291 Записывает в NodePosX значение TransitionGraphNodePos.X
292 Записывает в NodePosY значение TransitionGraphNodePos.Y
```

<a id="sym-104132"></a>

## UCameraAsset::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 295 · function

```
void UCameraAsset::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 295–301

```
297 Вызывает Modify(bMarkDirty)
299 Записывает в TransitionGraphNodePos.X значение NodePosX
300 Записывает в TransitionGraphNodePos.Y значение NodePosY
```

<a id="sym-104133"></a>

## UCameraAsset::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 303 · function

```
const FString & UCameraAsset::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 303–306

```
305 Возвращает TransitionGraphNodeComment
```

<a id="sym-104134"></a>

## UCameraAsset::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 308 · function

```
void UCameraAsset::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 308–313

```
310 Вызывает Modify()
312 Записывает в TransitionGraphNodeComment значение NewComment
```

<a id="sym-104135"></a>

## UCameraAsset::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 315 · function

```
void UCameraAsset::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

Передаёт управление OutObjects.Append с аргументами AllSharedTransitionsObjects. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает OutObjects.Append(AllSharedTransitionsObjects)
```

<a id="sym-104136"></a>

## UCameraAsset::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 320 · function

```
void UCameraAsset::AddConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 320–326

```
322 Вызывает Modify()
324 Объявляет — const int32 Index = AllSharedTransitionsObjects.AddUnique(InObject);
325 Вызывает ensure(Index == AllSharedTransitionsObjects.Num() - 1)
```

<a id="sym-104137"></a>

## UCameraAsset::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAsset.cpp, строка 328 · function

```
void UCameraAsset::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 328–334

```
330 Вызывает Modify()
332 Объявляет — const int32 NumRemoved = AllSharedTransitionsObjects.Remove(InObject);
333 Вызывает ensure(NumRemoved == 1)
```

<a id="sym-104138"></a>

## FCameraAssetReference::FCameraAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 11 · function

```
FCameraAssetReference::FCameraAssetReference()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-104139"></a>

## FCameraAssetReference::FCameraAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 15 · function

```
FCameraAssetReference::FCameraAssetReference(UCameraAsset * InCameraAsset)
```

AST · строки 15–18

```
16 Инициализирует — : CameraAsset(InCameraAsset)
17 Пустое тело функции.
```

<a id="sym-104140"></a>

## FCameraAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 20 · function

```
void FCameraAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraNodeEvaluationResult & OutResult,bool bDrivenOnly) const
```

AST · строки 20–36

```
22 Объявляет — using namespace UE::Cameras;
23 Если (CameraAsset)
25   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(OutResult);
26   Записывает в Helper.bDrivenOnly значение bDrivenOnly
27   Вызывает Helper.ApplyFilteredParameters( CameraAsset, CameraAsset->GetParameterDefinitions(), Parameters, [this](const FCameraObjectInterfaceParameterDefinition& Definition) -> bool { return Parameters.IsPropertyOverriden(Definition.ParameterGuid); })
```

<a id="sym-104141"></a>

## FCameraAssetReference::ApplyParameterOverrides::__anonf7aa2d220102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 32 · function

```
bool FCameraAssetReference::ApplyParameterOverrides::__anonf7aa2d220102(const FCameraObjectInterfaceParameterDefinition& Definition)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [this]
33 Возвращает Parameters.IsPropertyOverriden(Definition.ParameterGuid)
```

<a id="sym-104142"></a>

## FCameraAssetReference::IsParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 38 · function

```
bool FCameraAssetReference::IsParameterOverridden(const FGuid PropertyID) const
```

Возвращает результат Parameters.IsPropertyOverriden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Parameters.IsPropertyOverriden(PropertyID)
```

<a id="sym-104143"></a>

## FCameraAssetReference::SetParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 43 · function

```
void FCameraAssetReference::SetParameterOverridden(const FGuid PropertyID,bool bIsOverridden)
```

Передаёт управление Parameters.SetPropertyOverriden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Parameters.SetPropertyOverriden(PropertyID, bIsOverridden)
```

<a id="sym-104144"></a>

## FCameraAssetReference::NeedsRebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 48 · function

```
bool FCameraAssetReference::NeedsRebuildParameters() const
```

AST · строки 48–66

```
50 Если ((!CameraAsset && Parameters.IsValid()) || (CameraAsset && !Parameters.IsValid()))
52   Возвращает true
55 Если (CameraAsset)
57   Объявляет — const UPropertyBag* AssetParametersType = CameraAsset->GetDefaultParameters().GetPropertyBagStruct();
58   Объявляет — const UPropertyBag* ReferenceParametersType = Parameters.GetPropertyBagStruct();
59   Если (AssetParametersType != ReferenceParametersType)
61     Возвращает true
65 Возвращает false
```

<a id="sym-104145"></a>

## FCameraAssetReference::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 68 · function

```
bool FCameraAssetReference::RebuildParametersIfNeeded()
```

AST · строки 68–76

```
70 Если (NeedsRebuildParameters())
72   Вызывает RebuildParameters()
73   Возвращает true
75 Возвращает false
```

<a id="sym-104146"></a>

## FCameraAssetReference::RebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 78 · function

```
void FCameraAssetReference::RebuildParameters()
```

AST · строки 78–88

```
80 Если (CameraAsset)
82   Вызывает Parameters.MigrateToNewBagInstanceWithOverrides(CameraAsset->GetDefaultParameters())
84 Иначе
86   Вызывает Parameters.Reset()
```

<a id="sym-104147"></a>

## FCameraAssetReference::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 90 · function

```
bool FCameraAssetReference::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 90–100

```
92 Если (Tag.Type == NAME_SoftObjectProperty)
94   Объявляет — FSoftObjectPtr CameraAssetPath;
95   Операция — Slot << CameraAssetPath
96   Записывает в CameraAsset значение Cast<UCameraAsset>(CameraAssetPath.Get())
97   Возвращает true
99 Возвращает false
```

<a id="sym-104148"></a>

## FCameraAssetReference::PostSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraAssetReference.cpp, строка 102 · function

```
void FCameraAssetReference::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 102–114

```
104 Если (Ar.IsLoading())
106   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
111   Вызывает ParameterOverrideGuids_DEPRECATED.Reset()
112   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-104149"></a>

## UE::Cameras::FCameraContextDataTable::FCameraContextDataTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 13 · function

```
UE::Cameras::FCameraContextDataTable::FCameraContextDataTable()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-104150"></a>

## UE::Cameras::FCameraContextDataTable::~FCameraContextDataTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 17 · function

```
UE::Cameras::FCameraContextDataTable::~FCameraContextDataTable()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-104151"></a>

## UE::Cameras::FCameraContextDataTable::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 21 · function

```
void UE::Cameras::FCameraContextDataTable::AddReferencedObjects(FReferenceCollector & ReferenceCollector)
```

AST · строки 21–95

```
23 Перебор — for (FEntry& Entry : Entries)
25   Вызывает ReferenceCollector.AddReferencedObject(Entry.TypeObject)
27   Если (Entry.ContainerType == ECameraContextDataContainerType::None)
29     Объявляет — uint8* RawData = Memory + Entry.Offset;
31     Выбор ветви — switch (Entry.Type)
33       Ветка ECameraContextDataType::Struct
35         Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(Entry.TypeObject);
36         Если (ensure(StructType))
38           Вызывает ReferenceCollector.AddPropertyReferencesWithStructARO(StructType, RawData)
41         Выходит из ближайшего цикла или switch — break;
42       Ветка ECameraContextDataType::Object
44         Объявляет — TObjectPtr<UObject>* TypedData = reinterpret_cast<TObjectPtr<UObject>*>(RawData);
45         Вызывает ReferenceCollector.AddReferencedObject(*TypedData)
47         Выходит из ближайшего цикла или switch — break;
48       Ветка ECameraContextDataType::Class
50         Объявляет — TObjectPtr<UClass>* TypedData = reinterpret_cast<TObjectPtr<UClass>*>(RawData);
51         Вызывает ReferenceCollector.AddReferencedObject(*TypedData)
53         Выходит из ближайшего цикла или switch — break;
56   Иначе
56     Если (Entry.ContainerType == ECameraContextDataContainerType::Array)
58       Объявляет — FArrayEntryHelper Helper(Entry, Memory);
60       Выбор ветви — switch (Entry.Type)
62         Ветка ECameraContextDataType::Struct
64           Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(Entry.TypeObject);
65           Если (ensure(StructType))
67             Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
69               Вызывает ReferenceCollector.AddPropertyReferencesWithStructARO(StructType, Helper.GetRawPtr(Index))
73           Выходит из ближайшего цикла или switch — break;
74         Ветка ECameraContextDataType::Object
76           Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
78             Объявляет — TObjectPtr<UObject>* TypedData = reinterpret_cast<TObjectPtr<UObject>*>(Helper.GetRawPtr(Index));
79             Вызывает ReferenceCollector.AddReferencedObject(*TypedData)
82           Выходит из ближайшего цикла или switch — break;
83         Ветка ECameraContextDataType::Class
85           Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
87             Объявляет — TObjectPtr<UClass>* TypedData = reinterpret_cast<TObjectPtr<UClass>*>(Helper.GetRawPtr(Index));
88             Вызывает ReferenceCollector.AddReferencedObject(*TypedData)
91           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-104152"></a>

## UE::Cameras::FCameraContextDataTable::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 97 · function

```
void UE::Cameras::FCameraContextDataTable::Initialize(const FCameraContextDataTableAllocationInfo & AllocationInfo)
```

AST · строки 97–136

```
100 Вызывает DestroyBuffer()
101 Вызывает Entries.Reset()
102 Вызывает EntryLookup.Reset()
105 Объявляет — uint32 TotalSizeOf = 0;
106 Объявляет — uint32 MaxAlignOf = 0;
107 Объявляет — uint32 CurSizeOf, CurAlignOf;
109 Перебор — for (const FCameraContextDataDefinition& DataDefinition : AllocationInfo.DataDefinitions)
111   Вызывает GetDataTypeAllocationInfo(DataDefinition.DataType, DataDefinition.DataContainerType, DataDefinition.DataTypeObject, CurSizeOf, CurAlignOf)
112   Объявляет — const uint32 NewEntryOffset = Align(TotalSizeOf, CurAlignOf);
113   Записывает в TotalSizeOf значение NewEntryOffset + CurSizeOf
114   Записывает в MaxAlignOf значение FMath::Max(MaxAlignOf, CurAlignOf)
116   Объявляет — FEntry NewEntry;
117   Вызывает CreateEntry(DataDefinition, NewEntry)
118   Записывает в NewEntry.Offset значение NewEntryOffset
119   Вызывает Entries.Add(NewEntry)
120   Вызывает EntryLookup.Add(NewEntry.ID, Entries.Num() - 1)
124 Записывает в MaxAlignOf значение FMath::Max(GDefaultAlignment, MaxAlignOf)
125 Записывает в Memory значение reinterpret_cast<uint8*>(FMemory::Malloc(TotalSizeOf, MaxAlignOf))
126 Записывает в Capacity значение TotalSizeOf
127 Записывает в Alignment значение MaxAlignOf
128 Записывает в Used значение TotalSizeOf
131 Перебор — for (const FEntry& Entry : Entries)
133   Объявляет — uint8* DataPtr = Memory + Entry.Offset;
134   Вызывает ConstructDataValue(Entry.Type, Entry.ContainerType, Entry.TypeObject, DataPtr)
```

<a id="sym-104153"></a>

## UE::Cameras::FCameraContextDataTable::EnsureData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 138 · function

```
bool UE::Cameras::FCameraContextDataTable::EnsureData(const FCameraContextDataTableAllocationInfo & AllocationInfo)
```

AST · строки 138–189

```
140 Объявляет — uint32 TotalSizeOf = Used;
141 Объявляет — uint32 MaxAlignOf = 0;
142 Объявляет — uint32 CurSizeOf, CurAlignOf;
144 Объявляет — bool bAllExist = true;
145 Объявляет — int32 FirstNewEntry = Entries.Num();
147 Перебор — for (const FCameraContextDataDefinition& DataDefinition : AllocationInfo.DataDefinitions)
149   Если (EntryLookup.Contains(DataDefinition.DataID))
151     Переходит к следующей итерации — continue;
154   Вызывает GetDataTypeAllocationInfo(DataDefinition.DataType, DataDefinition.DataContainerType, DataDefinition.DataTypeObject, CurSizeOf, CurAlignOf)
155   Объявляет — const uint32 NewEntryOffset = Align(TotalSizeOf, CurAlignOf);
156   Записывает в TotalSizeOf значение NewEntryOffset + CurSizeOf
157   Записывает в MaxAlignOf значение FMath::Max(MaxAlignOf, CurAlignOf)
159   Объявляет — FEntry NewEntry;
160   Вызывает CreateEntry(DataDefinition, NewEntry)
161   Записывает в NewEntry.Offset значение NewEntryOffset
162   Вызывает Entries.Add(NewEntry)
163   Вызывает EntryLookup.Add(NewEntry.ID, Entries.Num() - 1)
165   Записывает в bAllExist значение false
168 Если (!bAllExist)
171   Записывает в Alignment значение FMath::Max(Alignment, MaxAlignOf)
173   Если (TotalSizeOf > Capacity)
175     Вызывает ReallocateBuffer(TotalSizeOf)
178   Записывает в Used значение TotalSizeOf
180   Цикл — for (int32 Index = FirstNewEntry; Index < Entries.Num(); ++Index)
182     Объявляет — const FEntry& Entry = Entries[Index];
183     Объявляет — uint8* DataPtr = Memory + Entry.Offset;
184     Вызывает ConstructDataValue(Entry.Type, Entry.ContainerType, Entry.TypeObject, DataPtr)
188 Возвращает bAllExist
```

<a id="sym-104154"></a>

## UE::Cameras::FCameraContextDataTable::AddData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 191 · function

```
void UE::Cameras::FCameraContextDataTable::AddData(const FCameraContextDataDefinition & DataDefinition)
```

AST · строки 191–223

```
193 Если (!ensure(!EntryLookup.Contains(DataDefinition.DataID)))
195   Завершает вызов без значения
198 Объявляет — uint32 SizeOf, AlignOf;
199 Вызывает GetDataTypeAllocationInfo(DataDefinition.DataType, DataDefinition.DataContainerType, DataDefinition.DataTypeObject, SizeOf, AlignOf)
201 Объявляет — uint8* DataPtr = Align(Memory + Used, AlignOf);
202 Объявляет — uint32 NewUsed = (DataPtr + SizeOf) - Memory;
204 Если (NewUsed > Capacity)
207   Записывает в Alignment значение FMath::Max(AlignOf, GDefaultAlignment)
209   Вызывает ReallocateBuffer(NewUsed)
211   Записывает в DataPtr значение Align(Memory + Used, AlignOf)
214 Записывает в Used значение NewUsed
216 Объявляет — FEntry NewEntry;
217 Вызывает CreateEntry(DataDefinition, NewEntry)
218 Записывает в NewEntry.Offset значение DataPtr - Memory
219 Вызывает Entries.Add(NewEntry)
220 Вызывает EntryLookup.Add(DataDefinition.DataID, Entries.Num() - 1)
222 Вызывает ConstructDataValue(NewEntry.Type, NewEntry.ContainerType, NewEntry.TypeObject, Memory + NewEntry.Offset)
```

<a id="sym-104155"></a>

## UE::Cameras::FCameraContextDataTable::CreateEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 225 · function

```
void UE::Cameras::FCameraContextDataTable::CreateEntry(const FCameraContextDataDefinition & DataDefinition,FEntry & OutEntry)
```

AST · строки 225–240

```
227 Записывает в OutEntry.ID значение DataDefinition.DataID
228 Записывает в OutEntry.Type значение DataDefinition.DataType
229 Записывает в OutEntry.ContainerType значение DataDefinition.DataContainerType
230 Записывает в OutEntry.TypeObject значение DataDefinition.DataTypeObject
231 Записывает в OutEntry.Offset значение 0
232 Записывает в OutEntry.Flags значение EEntryFlags::None
233 Если (DataDefinition.bAutoReset)
235   Обновляет OutEntry.Flags операцией |= с EEntryFlags::AutoReset
237 Ветка препроцессора — #if WITH_EDITORONLY_DATA
238   Записывает в OutEntry.DebugName значение DataDefinition.DataName
```

<a id="sym-104156"></a>

## UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 242 · function

```
bool UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo(ECameraContextDataType DataType,const UObject * DataTypeObject,uint32 & OutSizeOf,uint32 & OutAlignOf)
```

AST · строки 242–281

```
244 Выбор ветви — switch (DataType)
246   Ветка ECameraContextDataType::Name
247     Записывает в OutSizeOf значение sizeof(FName)
248     Записывает в OutAlignOf значение alignof(FName)
249     Выходит из ближайшего цикла или switch — break;
250   Ветка ECameraContextDataType::String
251     Записывает в OutSizeOf значение sizeof(FString)
252     Записывает в OutAlignOf значение alignof(FString)
253     Выходит из ближайшего цикла или switch — break;
254   Ветка ECameraContextDataType::Enum
255     Записывает в OutSizeOf значение sizeof(uint32)
256     Записывает в OutAlignOf значение alignof(uint32)
257     Выходит из ближайшего цикла или switch — break;
258   Ветка ECameraContextDataType::Struct
260     Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(DataTypeObject);
261     Если (ensure(StructType))
263       Записывает в OutSizeOf значение StructType->GetPropertiesSize()
264       Записывает в OutAlignOf значение StructType->GetMinAlignment()
267     Выходит из ближайшего цикла или switch — break;
268   Ветка ECameraContextDataType::Object
269     Записывает в OutSizeOf значение sizeof(TObjectPtr<UObject>)
270     Записывает в OutAlignOf значение alignof(TObjectPtr<UObject>)
271     Выходит из ближайшего цикла или switch — break;
272   Ветка ECameraContextDataType::Class
273     Записывает в OutSizeOf значение sizeof(TObjectPtr<UClass>)
274     Записывает в OutAlignOf значение alignof(TObjectPtr<UClass>)
275     Выходит из ближайшего цикла или switch — break;
276   Ветка default
277     Вызывает ensure(false)
278     Возвращает false
280 Возвращает true
```

<a id="sym-104157"></a>

## UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 283 · function

```
bool UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint32 & OutSizeOf,uint32 & OutAlignOf)
```

AST · строки 283–296

```
285 Если (DataContainerType == ECameraContextDataContainerType::None)
287   Возвращает GetDataTypeAllocationInfo(DataType, DataTypeObject, OutSizeOf, OutAlignOf)
289 Иначе
289   Если (DataContainerType == ECameraContextDataContainerType::Array)
291     Записывает в OutSizeOf значение sizeof(FEntryScriptArray)
292     Записывает в OutAlignOf значение alignof(FEntryScriptArray)
293     Возвращает true
295 Возвращает false
```

<a id="sym-104158"></a>

## UE::Cameras::FCameraContextDataTable::ConstructDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 298 · function

```
bool UE::Cameras::FCameraContextDataTable::ConstructDataValue(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * DataPtr)
```

AST · строки 298–337

```
300 Выбор ветви — switch (DataType)
302   Ветка ECameraContextDataType::Name
303     Операция — new (DataPtr) FName()
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ECameraContextDataType::String
306     Операция — new (DataPtr) FString()
307     Выходит из ближайшего цикла или switch — break;
308   Ветка ECameraContextDataType::Enum
310     Объявляет — const UEnum* EnumType = Cast<const UEnum>(DataTypeObject);
311     Если (ensure(EnumType))
313       Записывает в *reinterpret_cast<uint32*>(DataPtr) значение (uint32)EnumType->GetValueByIndex(0)
316     Выходит из ближайшего цикла или switch — break;
317   Ветка ECameraContextDataType::Struct
319     Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(DataTypeObject);
320     Если (ensure(StructType))
322       Вызывает StructType->InitializeDefaultValue(DataPtr)
325     Выходит из ближайшего цикла или switch — break;
326   Ветка ECameraContextDataType::Object
327     Операция — new (DataPtr) TObjectPtr<UObject>()
328     Выходит из ближайшего цикла или switch — break;
329   Ветка ECameraContextDataType::Class
330     Операция — new (DataPtr) TObjectPtr<UClass>()
331     Выходит из ближайшего цикла или switch — break;
332   Ветка default
333     Вызывает ensure(false)
334     Возвращает false
336 Возвращает true
```

<a id="sym-104159"></a>

## UE::Cameras::FCameraContextDataTable::ConstructDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 339 · function

```
bool UE::Cameras::FCameraContextDataTable::ConstructDataValue(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint8 * DataPtr)
```

AST · строки 339–350

```
341 Если (DataContainerType == ECameraContextDataContainerType::None)
343   Возвращает ConstructDataValue(DataType, DataTypeObject, DataPtr)
345 Иначе
345   Если (DataContainerType == ECameraContextDataContainerType::Array)
347     Операция — new (DataPtr) FEntryScriptArray()
349 Возвращает false
```

<a id="sym-104160"></a>

## UE::Cameras::FCameraContextDataTable::DestroyDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 352 · function

```
bool UE::Cameras::FCameraContextDataTable::DestroyDataValue(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * DataPtr)
```

AST с фрагментами · строки 352–385

```
354 Выбор ветви — switch (DataType)
356   Ветка ECameraContextDataType::Name
357     Вызывает ((FName*)DataPtr)->~FName()
358     Выходит из ближайшего цикла или switch — break;
359   Ветка ECameraContextDataType::String
360     Вызывает ((FString*)DataPtr)->~FString()
361     Выходит из ближайшего цикла или switch — break;
362   Ветка ECameraContextDataType::Enum
364     Выходит из ближайшего цикла или switch — break;
365   Ветка ECameraContextDataType::Struct
367     Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(DataTypeObject);
368     Если (ensure(StructType))
370       Вызывает StructType->DestroyStruct(DataPtr)
373     Выходит из ближайшего цикла или switch — break;
374   Ветка ECameraContextDataType::Object
375     Операция — ((TObjectPtr<UObject>*)DataPtr)->~TObjectPtr<UObject>()
376     Выходит из ближайшего цикла или switch — break;
377   Ветка ECameraContextDataType::Class
378     Операция — ((TObjectPtr<UClass>*)DataPtr)->~TObjectPtr<UClass>()
379     Выходит из ближайшего цикла или switch — break;
380   Ветка default
381     Вызывает ensure(false)
382     Возвращает false
384 Возвращает true
```

<a id="sym-104161"></a>

## UE::Cameras::FCameraContextDataTable::DestroyDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 387 · function

```
bool UE::Cameras::FCameraContextDataTable::DestroyDataValue(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint8 * DataPtr)
```

AST · строки 387–404

```
389 Если (DataContainerType == ECameraContextDataContainerType::None)
391   Возвращает DestroyDataValue(DataType, DataTypeObject, DataPtr)
393 Иначе
393   Если (DataContainerType == ECameraContextDataContainerType::Array)
395     Объявляет — FArrayEntryHelper Helper(DataType, DataTypeObject, DataPtr);
396     Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
398       Объявляет — uint8* RawElementPtr = Helper.GetRawPtr(Index);
399       Вызывает DestroyDataValue(DataType, DataTypeObject, RawElementPtr)
401     Вызывает ((FEntryScriptArray*)DataPtr)->~FEntryScriptArray()
403 Возвращает false
```

<a id="sym-104162"></a>

## UE::Cameras::FCameraContextDataTable::ReallocateBuffer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 406 · function

```
void UE::Cameras::FCameraContextDataTable::ReallocateBuffer(uint32 MinRequired)
```

AST · строки 406–427

```
408 Объявляет — uint32 NewCapacity = Capacity <= 0 ? GDefaultCapacity : Capacity * 2;
409 Если (MinRequired > 0)
411   Записывает в NewCapacity значение FMath::Max(NewCapacity, MinRequired)
414 Объявляет — uint8* OldMemory = Memory;
415 Объявляет — uint8* NewMemory = reinterpret_cast<uint8*>(FMemory::Malloc(NewCapacity, Alignment));
417 Если (OldMemory)
421   Вызывает FMemory::Memmove(NewMemory, OldMemory, Capacity)
422   Вызывает FMemory::Free(OldMemory)
425 Записывает в Memory значение NewMemory
426 Записывает в Capacity значение NewCapacity
```

<a id="sym-104163"></a>

## UE::Cameras::FCameraContextDataTable::DestroyBuffer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 429 · function

```
void UE::Cameras::FCameraContextDataTable::DestroyBuffer()
```

AST · строки 429–447

```
431 Если (!Memory)
433   Завершает вызов без значения
436 Перебор — for (const FEntry& Entry : Entries)
438   Объявляет — uint8* DataPtr = Memory + Entry.Offset;
439   Вызывает DestroyDataValue(Entry.Type, Entry.ContainerType, Entry.TypeObject, DataPtr)
442 Вызывает FMemory::Free(Memory)
444 Записывает в Memory значение nullptr
445 Записывает в Capacity значение 0
446 Записывает в Used значение 0
```

<a id="sym-104164"></a>

## UE::Cameras::FCameraContextDataTable::GetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 449 · function

```
const FName & UE::Cameras::FCameraContextDataTable::GetNameData(FCameraContextDataID InID) const
```

Границы Ctags · строки 449–458

```
451 Если (const FName* Value = GetDataImpl<FName>(InID, ECameraContextDataType::Name, nullptr))
453   Возвращает *Value
456 Объявляет — static FName DefaultValue(NAME_None);
457 Возвращает DefaultValue
```

<a id="sym-104165"></a>

## UE::Cameras::FCameraContextDataTable::GetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 460 · function

```
const FString & UE::Cameras::FCameraContextDataTable::GetStringData(FCameraContextDataID InID) const
```

Границы Ctags · строки 460–469

```
462 Если (const FString* Value = GetDataImpl<FString>(InID, ECameraContextDataType::String, nullptr))
464   Возвращает *Value
467 Объявляет — static FString DefaultValue;
468 Возвращает DefaultValue
```

<a id="sym-104166"></a>

## UE::Cameras::FCameraContextDataTable::GetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 471 · function

```
uint32 UE::Cameras::FCameraContextDataTable::GetEnumData(FCameraContextDataID InID,const UEnum * EnumType) const
```

AST · строки 471–478

```
473 Если (const uint32* Value = GetDataImpl<uint32>(InID, ECameraContextDataType::Enum, EnumType))
475   Возвращает *Value
477 Возвращает 0
```

<a id="sym-104167"></a>

## UE::Cameras::FCameraContextDataTable::GetStructViewData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 480 · function

```
FConstStructView UE::Cameras::FCameraContextDataTable::GetStructViewData(FCameraContextDataID InID,const UScriptStruct * StructType) const
```

AST · строки 480–489

```
482 Объявляет — const uint8* RawData = TryGetData(InID, ECameraContextDataType::Struct, StructType);
483 Если (RawData)
485   Объявляет — FConstStructView ReturnValue(StructType, RawData);
486   Возвращает ReturnValue
488 Возвращает FStructView()
```

<a id="sym-104168"></a>

## UE::Cameras::FCameraContextDataTable::GetInstancedStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 491 · function

```
FInstancedStruct UE::Cameras::FCameraContextDataTable::GetInstancedStructData(FCameraContextDataID InID,const UScriptStruct * StructType) const
```

AST · строки 491–501

```
493 Объявляет — const uint8* RawData = TryGetData(InID, ECameraContextDataType::Struct, StructType);
494 Если (RawData)
496   Объявляет — FInstancedStruct ReturnValue;
497   Вызывает ReturnValue.InitializeAs(StructType, RawData)
498   Возвращает ReturnValue
500 Возвращает FInstancedStruct()
```

<a id="sym-104169"></a>

## UE::Cameras::FCameraContextDataTable::GetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 503 · function

```
UObject * UE::Cameras::FCameraContextDataTable::GetObjectData(FCameraContextDataID InID) const
```

AST · строки 503–510

```
505 Если (const TObjectPtr<UObject>* Value = GetDataImpl<TObjectPtr<UObject>>(InID, ECameraContextDataType::Object, nullptr))
507   Возвращает Value->Get()
509 Возвращает nullptr
```

<a id="sym-104170"></a>

## UE::Cameras::FCameraContextDataTable::GetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 512 · function

```
UClass * UE::Cameras::FCameraContextDataTable::GetClassData(FCameraContextDataID InID) const
```

AST · строки 512–519

```
514 Если (const TObjectPtr<UClass>* Value = GetDataImpl<TObjectPtr<UClass>>(InID, ECameraContextDataType::Class, nullptr))
516   Возвращает Value->Get()
518 Возвращает nullptr
```

<a id="sym-104171"></a>

## UE::Cameras::FCameraContextDataTable::SetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 521 · function

```
void UE::Cameras::FCameraContextDataTable::SetNameData(FCameraContextDataID InID,const FName & InData)
```

Передаёт управление SetDataImpl с аргументами InID, ECameraContextDataType::Name, nullptr, InData. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает SetDataImpl(InID, ECameraContextDataType::Name, nullptr, InData)
```

<a id="sym-104172"></a>

## UE::Cameras::FCameraContextDataTable::SetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 526 · function

```
void UE::Cameras::FCameraContextDataTable::SetStringData(FCameraContextDataID InID,const FString & InData)
```

Передаёт управление SetDataImpl с аргументами InID, ECameraContextDataType::String, nullptr, InData. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает SetDataImpl(InID, ECameraContextDataType::String, nullptr, InData)
```

<a id="sym-104173"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 531 · function

```
void UE::Cameras::FCameraContextDataTable::SetEnumData(FCameraContextDataID InID,const UEnum * EnumType,uint32 InData)
```

Передаёт управление SetDataImpl с аргументами InID, ECameraContextDataType::Enum, EnumType, InData. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает SetDataImpl(InID, ECameraContextDataType::Enum, EnumType, InData)
```

<a id="sym-104174"></a>

## UE::Cameras::FCameraContextDataTable::SetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 536 · function

```
void UE::Cameras::FCameraContextDataTable::SetObjectData(FCameraContextDataID InID,UObject * InData)
```

AST · строки 536–540

```
538 Объявляет — TObjectPtr<UObject> ActualData(InData);
539 Вызывает SetDataImpl(InID, ECameraContextDataType::Object, nullptr, ActualData)
```

<a id="sym-104175"></a>

## UE::Cameras::FCameraContextDataTable::SetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 542 · function

```
void UE::Cameras::FCameraContextDataTable::SetClassData(FCameraContextDataID InID,UClass * InData)
```

AST · строки 542–546

```
544 Объявляет — TObjectPtr<UClass> ActualData(InData);
545 Вызывает SetDataImpl(InID, ECameraContextDataType::Class, nullptr, ActualData)
```

<a id="sym-104176"></a>

## UE::Cameras::FCameraContextDataTable::SetStructViewData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 548 · function

```
void UE::Cameras::FCameraContextDataTable::SetStructViewData(FCameraContextDataID InID,const FStructView & InData)
```

AST · строки 548–561

```
550 Объявляет — FEntry* Entry = FindEntry(InID);
551 Если (ensure(Entry && Entry->Type == ECameraContextDataType::Struct && Entry->ContainerType == ECameraContextDataContainerType::None && InData.GetScriptStruct() == Entry->TypeObject))
556   Объявляет — uint8* DataPtr = Memory + Entry->Offset;
557   Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(Entry->TypeObject);
558   Вызывает StructType->CopyScriptStruct(DataPtr, InData.GetMemory())
559   Вызывает EnumAddFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104177"></a>

## UE::Cameras::FCameraContextDataTable::SetInstancedStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 563 · function

```
void UE::Cameras::FCameraContextDataTable::SetInstancedStructData(FCameraContextDataID InID,const FInstancedStruct & InData)
```

AST · строки 563–576

```
565 Объявляет — FEntry* Entry = FindEntry(InID);
566 Если (ensure(Entry && Entry->Type == ECameraContextDataType::Struct && Entry->ContainerType == ECameraContextDataContainerType::None && InData.GetScriptStruct() == Entry->TypeObject))
571   Объявляет — uint8* DataPtr = Memory + Entry->Offset;
572   Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(Entry->TypeObject);
573   Вызывает StructType->CopyScriptStruct(DataPtr, InData.GetMemory())
574   Вызывает EnumAddFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104178"></a>

## UE::Cameras::FCameraContextDataTable::SetNameArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 578 · function

```
void UE::Cameras::FCameraContextDataTable::SetNameArrayData(FCameraContextDataID InID,TConstArrayView<FName> InData)
```

Передаёт управление SetArrayDataImpl с аргументами InID, ECameraContextDataType::Name, nullptr, InData. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::Name, nullptr, InData)
```

<a id="sym-104179"></a>

## UE::Cameras::FCameraContextDataTable::SetStringArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 583 · function

```
void UE::Cameras::FCameraContextDataTable::SetStringArrayData(FCameraContextDataID InID,TConstArrayView<FString> InData)
```

Передаёт управление SetArrayDataImpl с аргументами InID, ECameraContextDataType::String, nullptr, InData. Сам вызов записан как отдельная инструкция.

AST · строки 583–586

```
585 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::String, nullptr, InData)
```

<a id="sym-104180"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 588 · function

```
void UE::Cameras::FCameraContextDataTable::SetEnumArrayData(FCameraContextDataID InID,const UEnum * EnumType,TConstArrayView<uint32> InData)
```

Передаёт управление SetArrayDataImpl с аргументами InID, ECameraContextDataType::Enum, EnumType, InData. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::Enum, EnumType, InData)
```

<a id="sym-104181"></a>

## UE::Cameras::FCameraContextDataTable::SetObjectArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 593 · function

```
void UE::Cameras::FCameraContextDataTable::SetObjectArrayData(FCameraContextDataID InID,TConstArrayView<UObject * > InData)
```

AST · строки 593–597

```
595 Объявляет — TArray<TObjectPtr<UObject>> InDataPtrs(InData);
596 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::Object, nullptr, TConstArrayView<TObjectPtr<UObject>>(InDataPtrs))
```

<a id="sym-104182"></a>

## UE::Cameras::FCameraContextDataTable::SetClassArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 599 · function

```
void UE::Cameras::FCameraContextDataTable::SetClassArrayData(FCameraContextDataID InID,TConstArrayView<UClass * > InData)
```

AST · строки 599–603

```
601 Объявляет — TArray<TObjectPtr<UClass>> InDataPtrs(InData);
602 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::Class, nullptr, TConstArrayView<TObjectPtr<UClass>>(InDataPtrs))
```

<a id="sym-104183"></a>

## UE::Cameras::FCameraContextDataTable::SetStructViewArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 605 · function

```
void UE::Cameras::FCameraContextDataTable::SetStructViewArrayData(FCameraContextDataID InID,TConstArrayView<FStructView> InData)
```

AST · строки 605–626

```
607 Объявляет — FEntry* Entry = FindEntry(InID);
608 Если (ensure(Entry && Entry->Type == ECameraContextDataType::Struct && Entry->ContainerType == ECameraContextDataContainerType::Array))
612   Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(Entry->TypeObject);
614   Объявляет — FArrayEntryHelper Helper(*Entry, Memory);
615   Вызывает Helper.Resize(InData.Num())
616   Цикл — for (int32 Index = 0; Index < InData.Num(); ++Index)
618     Объявляет — uint8* RawData = Helper.GetRawPtr(Index);
619     Если (ensure(StructType == InData[Index].GetScriptStruct()))
621       Вызывает StructType->CopyScriptStruct(RawData, InData[Index].GetMemory())
624   Вызывает EnumAddFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104184"></a>

## UE::Cameras::FCameraContextDataTable::SetInstancedStructArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 628 · function

```
void UE::Cameras::FCameraContextDataTable::SetInstancedStructArrayData(FCameraContextDataID InID,TConstArrayView<FInstancedStruct> InData)
```

AST · строки 628–649

```
630 Объявляет — FEntry* Entry = FindEntry(InID);
631 Если (ensure(Entry && Entry->Type == ECameraContextDataType::Struct && Entry->ContainerType == ECameraContextDataContainerType::Array))
635   Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(Entry->TypeObject);
637   Объявляет — FArrayEntryHelper Helper(*Entry, Memory);
638   Вызывает Helper.Resize(InData.Num())
639   Цикл — for (int32 Index = 0; Index < InData.Num(); ++Index)
641     Объявляет — uint8* RawData = Helper.GetRawPtr(Index);
642     Если (ensure(StructType == InData[Index].GetScriptStruct()))
644       Вызывает StructType->CopyScriptStruct(RawData, InData[Index].GetMemory())
647   Вызывает EnumAddFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104185"></a>

## UE::Cameras::FCameraContextDataTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 651 · function

```
const FCameraContextDataTable::FEntry * UE::Cameras::FCameraContextDataTable::FindEntry(FCameraContextDataID InID) const
```

AST · строки 651–655

```
653 Объявляет — const int32* IndexPtr = EntryLookup.Find(InID);
654 Возвращает IndexPtr ? &Entries[*IndexPtr] : nullptr
```

<a id="sym-104186"></a>

## UE::Cameras::FCameraContextDataTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 657 · function

```
FCameraContextDataTable::FEntry * UE::Cameras::FCameraContextDataTable::FindEntry(FCameraContextDataID InID)
```

AST · строки 657–661

```
659 Объявляет — const int32* IndexPtr = EntryLookup.Find(InID);
660 Возвращает IndexPtr ? &Entries[*IndexPtr] : nullptr
```

<a id="sym-104187"></a>

## UE::Cameras::FCameraContextDataTable::GetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 663 · function

```
const uint8 * UE::Cameras::FCameraContextDataTable::GetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten) const
```

AST · строки 663–675

```
669 Объявляет — const uint8* Data = TryGetData(DataID, ExpectedDataType, ExpectedDataTypeObject, bOnlyIfWritten);
670 Вызывает ensureMsgf( Data, TEXT("Can't get camera context data (ID '%d') because it doesn't exist in the table, or isn't of the expected data type."), DataID.GetValue())
674 Возвращает Data
```

<a id="sym-104188"></a>

## UE::Cameras::FCameraContextDataTable::TryGetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 677 · function

```
const uint8 * UE::Cameras::FCameraContextDataTable::TryGetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten) const
```

AST · строки 677–696

```
683 Объявляет — const FEntry* Entry = FindEntry(DataID);
684 Если (Entry)
686   Если (Entry->Type == ExpectedDataType && Entry->ContainerType == ECameraContextDataContainerType::None && Entry->TypeObject == ExpectedDataTypeObject && (!bOnlyIfWritten || EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written)))
691     Возвращает Memory + Entry->Offset
695 Возвращает nullptr
```

<a id="sym-104189"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 698 · function

```
const FCameraContextDataTable::FEntryScriptArray * UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten) const
```

AST · строки 698–717

```
704 Объявляет — const FEntry* Entry = FindEntry(DataID);
705 Если (Entry)
707   Если (Entry->Type == ExpectedDataType && Entry->ContainerType == ECameraContextDataContainerType::Array && Entry->TypeObject == ExpectedDataTypeObject && (!bOnlyIfWritten || EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written)))
712     Возвращает (FEntryScriptArray*)(Memory + Entry->Offset)
716 Возвращает nullptr
```

<a id="sym-104190"></a>

## UE::Cameras::FCameraContextDataTable::TryGetRawDataPtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 719 · function

```
const uint8 * UE::Cameras::FCameraContextDataTable::TryGetRawDataPtr(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten) const
```

AST · строки 719–737

```
725 Объявляет — const FEntry* Entry = FindEntry(DataID);
726 Если (Entry)
728   Если (Entry->Type == ExpectedDataType && Entry->TypeObject == ExpectedDataTypeObject && (!bOnlyIfWritten || EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written)))
732     Возвращает Memory + Entry->Offset
736 Возвращает nullptr
```

<a id="sym-104191"></a>

## UE::Cameras::FCameraContextDataTable::SetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 739 · function

```
void UE::Cameras::FCameraContextDataTable::SetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,const uint8 * InRawDataPtr,bool bMarkAsWrittenThisFrame)
```

AST · строки 739–748

```
746 Объявляет — const bool bDidSet = TrySetData(DataID, ExpectedDataType, ExpectedDataTypeObject, InRawDataPtr, bMarkAsWrittenThisFrame);
747 Вызывает ensureMsgf(bDidSet, TEXT("Can't set camera context data (ID '%d') beacuse it doesn't exist in the table."), DataID.GetValue())
```

<a id="sym-104192"></a>

## UE::Cameras::FCameraContextDataTable::TrySetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 750 · function

```
bool UE::Cameras::FCameraContextDataTable::TrySetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,const uint8 * InRawDataPtr,bool bMarkAsWrittenThisFrame)
```

AST · строки 750–780

```
757 Объявляет — FEntry* Entry = FindEntry(DataID);
758 Если (!Entry)
760   Возвращает false
763 Если (!ensure(Entry->Type == ExpectedDataType && Entry->ContainerType == ECameraContextDataContainerType::None && Entry->TypeObject == ExpectedDataTypeObject))
767   Возвращает false
770 Объявляет — uint8* DataPtr = Memory + Entry->Offset;
771 Вызывает SetDataValue(Entry->Type, Entry->TypeObject, DataPtr, InRawDataPtr)
773 Обновляет Entry->Flags операцией |= с EEntryFlags::Written
774 Если (bMarkAsWrittenThisFrame)
776   Обновляет Entry->Flags операцией |= с EEntryFlags::WrittenThisFrame
779 Возвращает true
```

<a id="sym-104193"></a>

## UE::Cameras::FCameraContextDataTable::TrySetArrayDataNum

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 782 · function

```
bool UE::Cameras::FCameraContextDataTable::TrySetArrayDataNum(FCameraContextDataID DataID,int32 Count,bool bMarkAsWrittenThisFrame)
```

AST · строки 782–808

```
787 Объявляет — FEntry* Entry = FindEntry(DataID);
788 Если (!Entry)
790   Возвращает false
793 Если (!ensure(Entry->ContainerType == ECameraContextDataContainerType::Array))
795   Возвращает false
798 Объявляет — FArrayEntryHelper Helper(*Entry, Memory);
799 Вызывает Helper.Resize(Count)
801 Обновляет Entry->Flags операцией |= с EEntryFlags::Written
802 Если (bMarkAsWrittenThisFrame)
804   Обновляет Entry->Flags операцией |= с EEntryFlags::WrittenThisFrame
807 Возвращает true
```

<a id="sym-104194"></a>

## UE::Cameras::FCameraContextDataTable::TrySetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 810 · function

```
bool UE::Cameras::FCameraContextDataTable::TrySetArrayData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,int32 Index,const uint8 * InRawDataPtr,bool bMarkAsWrittenThisFrame)
```

AST · строки 810–847

```
818 Объявляет — FEntry* Entry = FindEntry(DataID);
819 Если (!Entry)
821   Возвращает false
824 Если (!ensure(Entry->Type == ExpectedDataType && Entry->ContainerType == ECameraContextDataContainerType::Array && Entry->TypeObject == ExpectedDataTypeObject))
828   Возвращает false
831 Объявляет — FArrayEntryHelper Helper(*Entry, Memory);
832 Если (!ensure(Helper.IsValidIndex(Index)))
834   Возвращает false
837 Объявляет — uint8* DataPtr = Helper.GetRawPtr(Index);
838 Вызывает SetDataValue(Entry->Type, Entry->TypeObject, DataPtr, InRawDataPtr)
840 Обновляет Entry->Flags операцией |= с EEntryFlags::Written
841 Если (bMarkAsWrittenThisFrame)
843   Обновляет Entry->Flags операцией |= с EEntryFlags::WrittenThisFrame
846 Возвращает true
```

<a id="sym-104195"></a>

## UE::Cameras::FCameraContextDataTable::TryGetMutableRawDataPtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 849 · function

```
uint8 * UE::Cameras::FCameraContextDataTable::TryGetMutableRawDataPtr(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bMarkAsWrittenThisFrame)
```

AST · строки 849–870

```
855 Объявляет — FEntry* Entry = FindEntry(DataID);
856 Если (Entry)
858   Если (Entry->Type == ExpectedDataType && Entry->TypeObject == ExpectedDataTypeObject)
860     Обновляет Entry->Flags операцией |= с EEntryFlags::Written
861     Если (bMarkAsWrittenThisFrame)
863       Обновляет Entry->Flags операцией |= с EEntryFlags::WrittenThisFrame
865     Возвращает Memory + Entry->Offset
869 Возвращает nullptr
```

<a id="sym-104196"></a>

## UE::Cameras::FCameraContextDataTable::SetDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 872 · function

```
bool UE::Cameras::FCameraContextDataTable::SetDataValue(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint8 * DestDataPtr,const uint8 * SrcDataPtr)
```

AST · строки 872–891

```
874 Если (DataContainerType == ECameraContextDataContainerType::None)
876   Возвращает SetDataValue(DataType, DataTypeObject, DestDataPtr, SrcDataPtr)
878 Иначе
878   Если (DataContainerType == ECameraContextDataContainerType::Array)
880     Объявляет — FArrayEntryHelper DestHelper(DataType, DataTypeObject, DestDataPtr);
881     Объявляет — FArrayEntryHelper SrcHelper(DataType, DataTypeObject, const_cast<uint8*>(SrcDataPtr));
882     Вызывает DestHelper.Resize(SrcHelper.Num())
883     Цикл — for (int32 Index = 0; Index < SrcHelper.Num(); ++Index)
885       Объявляет — uint8* DestElementPtr = DestHelper.GetRawPtr(Index);
886       Объявляет — const uint8* SrcElementPtr = SrcHelper.GetRawPtr(Index);
887       Вызывает SetDataValue(DataType, DataTypeObject, DestElementPtr, SrcElementPtr)
890 Возвращает false
```

<a id="sym-104197"></a>

## UE::Cameras::FCameraContextDataTable::SetDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 893 · function

```
bool UE::Cameras::FCameraContextDataTable::SetDataValue(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * DestDataPtr,const uint8 * SrcDataPtr)
```

AST · строки 893–926

```
895 Выбор ветви — switch (DataType)
897   Ветка ECameraContextDataType::Name
898     Записывает в *reinterpret_cast<FName*>(DestDataPtr) значение *reinterpret_cast<const FName*>(SrcDataPtr)
899     Выходит из ближайшего цикла или switch — break;
900   Ветка ECameraContextDataType::String
901     Записывает в *reinterpret_cast<FString*>(DestDataPtr) значение *reinterpret_cast<const FString*>(SrcDataPtr)
902     Выходит из ближайшего цикла или switch — break;
903   Ветка ECameraContextDataType::Enum
904     Записывает в *reinterpret_cast<uint32*>(DestDataPtr) значение *reinterpret_cast<const uint32*>(SrcDataPtr)
905     Выходит из ближайшего цикла или switch — break;
906   Ветка ECameraContextDataType::Struct
908     Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(DataTypeObject);
909     Если (ensure(StructType))
911       Вызывает StructType->CopyScriptStruct(DestDataPtr, SrcDataPtr)
914     Выходит из ближайшего цикла или switch — break;
915   Ветка ECameraContextDataType::Object
916     Записывает в *reinterpret_cast<TObjectPtr<UObject>*>(DestDataPtr) значение *reinterpret_cast<const TObjectPtr<UObject>*>(SrcDataPtr)
917     Выходит из ближайшего цикла или switch — break;
918   Ветка ECameraContextDataType::Class
919     Записывает в *reinterpret_cast<TObjectPtr<UClass>*>(DestDataPtr) значение *reinterpret_cast<const TObjectPtr<UClass>*>(SrcDataPtr)
920     Выходит из ближайшего цикла или switch — break;
921   Ветка default
922     Вызывает ensure(false)
923     Возвращает false
925 Возвращает true
```

<a id="sym-104198"></a>

## UE::Cameras::FCameraContextDataTable::IsValueWritten

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 928 · function

```
bool UE::Cameras::FCameraContextDataTable::IsValueWritten(FCameraContextDataID InID) const
```

AST · строки 928–935

```
930 Если (const FEntry* Entry = FindEntry(InID))
932   Возвращает EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written)
934 Возвращает false
```

<a id="sym-104199"></a>

## UE::Cameras::FCameraContextDataTable::UnsetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 937 · function

```
void UE::Cameras::FCameraContextDataTable::UnsetValue(FCameraContextDataID InID)
```

AST · строки 937–943

```
939 Если (FEntry* Entry = FindEntry(InID))
941   Возвращает EnumRemoveFlags(Entry->Flags, EEntryFlags::Written)
```

<a id="sym-104200"></a>

## UE::Cameras::FCameraContextDataTable::UnsetAllValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 945 · function

```
void UE::Cameras::FCameraContextDataTable::UnsetAllValues()
```

AST · строки 945–951

```
947 Перебор — for (FEntry& Entry : Entries)
949   Вызывает EnumRemoveFlags(Entry.Flags, EEntryFlags::Written)
```

<a id="sym-104201"></a>

## UE::Cameras::FCameraContextDataTable::IsValueWrittenThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 953 · function

```
bool UE::Cameras::FCameraContextDataTable::IsValueWrittenThisFrame(FCameraContextDataID InID) const
```

AST · строки 953–960

```
955 Если (const FEntry* Entry = FindEntry(InID))
957   Возвращает EnumHasAnyFlags(Entry->Flags, EEntryFlags::WrittenThisFrame)
959 Возвращает false
```

<a id="sym-104202"></a>

## UE::Cameras::FCameraContextDataTable::ClearAllWrittenThisFrameFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 962 · function

```
void UE::Cameras::FCameraContextDataTable::ClearAllWrittenThisFrameFlags()
```

AST · строки 962–968

```
964 Перебор — for (FEntry& Entry : Entries)
966   Вызывает EnumRemoveFlags(Entry.Flags, EEntryFlags::WrittenThisFrame)
```

<a id="sym-104203"></a>

## UE::Cameras::FCameraContextDataTable::AutoResetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 970 · function

```
void UE::Cameras::FCameraContextDataTable::AutoResetValues()
```

AST · строки 970–979

```
972 Перебор — for (FEntry& Entry : Entries)
974   Если (EnumHasAnyFlags(Entry.Flags, EEntryFlags::AutoReset))
976     Вызывает EnumRemoveFlags(Entry.Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104204"></a>

## UE::Cameras::FCameraContextDataTable::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 981 · function

```
void UE::Cameras::FCameraContextDataTable::OverrideAll(const FCameraContextDataTable & OtherTable)
```

Передаёт управление InternalOverride с аргументами OtherTable, ECameraContextDataTableFilter::None. Сам вызов записан как отдельная инструкция.

AST · строки 981–984

```
983 Вызывает InternalOverride(OtherTable, ECameraContextDataTableFilter::None)
```

<a id="sym-104205"></a>

## UE::Cameras::FCameraContextDataTable::OverrideKnown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 986 · function

```
void UE::Cameras::FCameraContextDataTable::OverrideKnown(const FCameraContextDataTable & OtherTable)
```

Передаёт управление InternalOverride с аргументами OtherTable, ECameraContextDataTableFilter::KnownOnly. Сам вызов записан как отдельная инструкция.

AST · строки 986–989

```
988 Вызывает InternalOverride(OtherTable, ECameraContextDataTableFilter::KnownOnly)
```

<a id="sym-104206"></a>

## UE::Cameras::FCameraContextDataTable::Override

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 991 · function

```
void UE::Cameras::FCameraContextDataTable::Override(const FCameraContextDataTable & OtherTable,ECameraContextDataTableFilter Filter)
```

Передаёт управление InternalOverride с аргументами OtherTable, Filter. Сам вызов записан как отдельная инструкция.

AST · строки 991–994

```
993 Вызывает InternalOverride(OtherTable, Filter)
```

<a id="sym-104207"></a>

## UE::Cameras::FCameraContextDataTable::InternalOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 996 · function

```
void UE::Cameras::FCameraContextDataTable::InternalOverride(const FCameraContextDataTable & OtherTable,ECameraContextDataTableFilter Filter)
```

AST · строки 996–1039

```
998 Объявляет — const bool bKnownOnly = EnumHasAllFlags(Filter, ECameraContextDataTableFilter::KnownOnly);
999 Объявляет — const bool bChangedOnly = EnumHasAllFlags(Filter, ECameraContextDataTableFilter::ChangedOnly);
1001 Перебор — for (const FEntry& OtherEntry : OtherTable.Entries)
1003   Объявляет — const EEntryFlags OtherFlags = OtherEntry.Flags;
1004   Если (EnumHasAnyFlags(OtherFlags, EEntryFlags::Written) && (!bChangedOnly || EnumHasAnyFlags(OtherFlags, EEntryFlags::WrittenThisFrame)))
1007     Объявляет — int32 ThisIndex = EntryLookup.FindRef(OtherEntry.ID, INDEX_NONE);
1008     Если (ThisIndex == INDEX_NONE)
1010       Если (bKnownOnly)
1012         Переходит к следующей итерации — continue;
1015       Объявляет — FCameraContextDataDefinition OtherEntryDefinition;
1016       Записывает в OtherEntryDefinition.DataID значение OtherEntry.ID
1017       Записывает в OtherEntryDefinition.DataType значение OtherEntry.Type
1018       Записывает в OtherEntryDefinition.DataContainerType значение OtherEntry.ContainerType
1019       Записывает в OtherEntryDefinition.DataTypeObject значение OtherEntry.TypeObject
1020       Вызывает AddData(OtherEntryDefinition)
1021       Записывает в ThisIndex значение Entries.Num() - 1
1024     Вызывает ensure(ThisIndex != INDEX_NONE)
1026     Объявляет — FEntry& ThisEntry = Entries[ThisIndex];
1027     Если (!ensure(ThisEntry.Type == OtherEntry.Type && ThisEntry.TypeObject == OtherEntry.TypeObject))
1029       Переходит к следующей итерации — continue;
1032     Объявляет — uint8* ThisDataPtr = Memory + ThisEntry.Offset;
1033     Объявляет — uint8* OtherDataPtr = OtherTable.Memory + OtherEntry.Offset;
1034     Вызывает SetDataValue(ThisEntry.Type, ThisEntry.ContainerType, ThisEntry.TypeObject, ThisDataPtr, OtherDataPtr)
1036     Вызывает EnumAddFlags(ThisEntry.Flags, EEntryFlags::Written | (OtherFlags & EEntryFlags::WrittenThisFrame))
```

<a id="sym-104208"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 1041 · function

```
UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper(const FEntry & Entry,uint8 * TableMemory)
```

Передаёт управление check с аргументами Entry.ContainerType == ECameraContextDataContainerType::Array. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1041–1045

```
1044 Вызывает check(Entry.ContainerType == ECameraContextDataContainerType::Array)
```

<a id="sym-104209"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 1047 · function

```
UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * RawPtr)
```

Границы Ctags · строки 1047–1060

```
1049 Записывает в ElementType значение DataType
1050 Записывает в ElementTypeObject значение DataTypeObject
1052 Объявляет — uint32 SizeOf, AlignOf;
1053 Вызывает FCameraContextDataTable::GetDataTypeAllocationInfo(DataType, DataTypeObject, SizeOf, AlignOf)
1056 Записывает в ElementSizeOf значение Align(SizeOf, AlignOf)
1057 Записывает в ElementAlignOf значение AlignOf
1059 Записывает в ScriptArray значение (FEntryScriptArray*)RawPtr
```

<a id="sym-104210"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::IsValidIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 1062 · function

```
bool UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::IsValidIndex(int32 Index) const
```

Границы Ctags · строки 1062–1065

```
1064 Возвращает Index >= 0 && Index < Num()
```

<a id="sym-104211"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Num

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 1067 · function

```
int32 UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Num() const
```

Возвращает результат ScriptArray->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1067–1070

```
1069 Возвращает ScriptArray->Num()
```

<a id="sym-104212"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::GetRawPtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 1072 · function

```
uint8 * UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::GetRawPtr(int32 Index)
```

Границы Ctags · строки 1072–1076

```
1074 Вызывает checkSlow(IsValidIndex(Index))
1075 Возвращает (uint8*)ScriptArray->GetData() + Index * ElementSizeOf
```

<a id="sym-104213"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Resize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTable.cpp, строка 1078 · function

```
void UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Resize(int32 Count)
```

Границы Ctags · строки 1078–1099

```
1080 Объявляет — int32 OldNum = Num();
1081 Если (Count > OldNum)
1083   Вызывает ScriptArray->Add(Count - OldNum, (int32)ElementSizeOf, ElementAlignOf)
1084   Цикл — for (int32 Index = OldNum; Index < Count; ++Index)
1086     Объявляет — uint8* ElementPtr = GetRawPtr(Index);
1087     Вызывает FCameraContextDataTable::ConstructDataValue(ElementType, ElementTypeObject, ElementPtr)
1090 Иначе
1090   Если (Count < OldNum)
1092     Цикл — for (int32 Index = Count; Index < OldNum; ++Index)
1094       Объявляет — uint8* ElementPtr = GetRawPtr(Index);
1095       Вызывает FCameraContextDataTable::DestroyDataValue(ElementType, ElementTypeObject, ElementPtr)
1097     Вызывает ScriptArray->Remove(Count, OldNum - Count, (int32)ElementSizeOf, ElementAlignOf)
```

<a id="sym-104214"></a>

## UE::Cameras::Private::GetKnownContextDataDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTableAllocationInfo.cpp, строка 10 · function

```
void UE::Cameras::Private::GetKnownContextDataDefinitions(const FCameraContextDataTableAllocationInfo & AllocationInfo,TMap<FCameraContextDataID,int32> & OutKnownIDs)
```

AST с фрагментами · строки 10–19

```
14 Цикл — for (auto It = AllocationInfo.DataDefinitions.CreateConstIterator(); It; ++It)
16   Объявляет — const FCameraContextDataDefinition& ContextDataDefinition(*It);
17   Вызывает OutKnownIDs.Add(ContextDataDefinition.DataID, It.GetIndex())
```

<a id="sym-104215"></a>

## FCameraContextDataTableAllocationInfo::Combine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTableAllocationInfo.cpp, строка 23 · function

```
void FCameraContextDataTableAllocationInfo::Combine(const FCameraContextDataTableAllocationInfo & OtherInfo)
```

AST · строки 23–41

```
25 Объявляет — TMap<FCameraContextDataID, int32> KnownIDs;
26 Вызывает UE::Cameras::Private::GetKnownContextDataDefinitions(*this, KnownIDs)
28 Перебор — for (const FCameraContextDataDefinition& OtherDataDefinition : OtherInfo.DataDefinitions)
30   Объявляет — const int32 KnownIndex = KnownIDs.FindRef(OtherDataDefinition.DataID, INDEX_NONE);
31   Если (KnownIndex == INDEX_NONE)
33     Вызывает DataDefinitions.Add(OtherDataDefinition)
35   Иначе
37     Объявляет — const FCameraContextDataDefinition& KnownDataDefinition(DataDefinitions[KnownIndex]);
38     Вызывает ensure(KnownDataDefinition == OtherDataDefinition)
```

<a id="sym-104216"></a>

## FCameraContextDataTableAllocationInfo::Contains

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraContextDataTableAllocationInfo.cpp, строка 43 · function

```
bool FCameraContextDataTableAllocationInfo::Contains(const FCameraContextDataTableAllocationInfo & OtherInfo) const
```

AST · строки 43–58

```
45 Объявляет — TMap<FCameraContextDataID, int32> KnownIDs;
46 Вызывает UE::Cameras::Private::GetKnownContextDataDefinitions(*this, KnownIDs)
48 Перебор — for (const FCameraContextDataDefinition& OtherDataDefinition : OtherInfo.DataDefinitions)
50   Объявляет — const int32 KnownIndex = KnownIDs.FindRef(OtherDataDefinition.DataID, INDEX_NONE);
51   Если (KnownIndex == INDEX_NONE)
53     Возвращает false
57 Возвращает true
```

<a id="sym-104217"></a>

## UCameraDirector::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirector.cpp, строка 11 · function

```
void UCameraDirector::PostLoad()
```

AST с фрагментами · строки 11–22

```
13 Вызывает Super::PostLoad()
15 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
21 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-104218"></a>

## UCameraDirector::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirector.cpp, строка 24 · function

```
FCameraDirectorEvaluatorPtr UCameraDirector::BuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

AST · строки 24–30

```
26 Объявляет — using namespace UE::Cameras;
27 Объявляет — FCameraDirectorEvaluator* NewEvaluator = OnBuildEvaluator(Builder);
28 Вызывает NewEvaluator->SetPrivateCameraDirector(this)
29 Возвращает NewEvaluator
```

<a id="sym-104219"></a>

## UCameraDirector::BuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirector.cpp, строка 32 · function

```
void UCameraDirector::BuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

Передаёт управление OnBuildCameraDirector с аргументами BuildContext. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает OnBuildCameraDirector(BuildContext)
```

<a id="sym-104220"></a>

## UCameraDirector::GatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirector.cpp, строка 37 · function

```
void UCameraDirector::GatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

AST · строки 37–58

```
39 Вызывает OnGatherRigUsageInfo(UsageInfo)
42 Перебор — for (const FCameraRigProxyRedirectTableEntry& Entry : CameraRigProxyRedirectTable.Entries)
44   Если (Entry.CameraRigProxy)
46     Вызывает UsageInfo.CameraRigProxies.AddUnique(Entry.CameraRigProxy)
48   Если (Entry.CameraRig)
50     Вызывает UsageInfo.CameraRigs.AddUnique(Entry.CameraRig)
56 Вызывает UsageInfo.CameraRigs.Remove(GetMutableDefault<UCameraRigAsset>())
57 Вызывает UsageInfo.CameraRigProxies.Remove(GetMutableDefault<UCameraRigProxyAsset>())
```

<a id="sym-104221"></a>

## UCameraDirector::ExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirector.cpp, строка 60 · function

```
void UCameraDirector::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 60–106

```
62 Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
63 Вызывает GatherRigUsageInfo(UsageInfo)
66 Объявляет — FAssetRegistryTag NumCameraRigsTag;
67 Записывает в NumCameraRigsTag.Name значение TEXT("NumUsedCameraRigs")
68 Записывает в NumCameraRigsTag.Value значение LexToString(UsageInfo.CameraRigs.Num())
69 Вызывает Context.AddTag(NumCameraRigsTag)
71 Объявляет — TStringBuilder<256> CameraRigListBuilder;
72 Перебор — for (const UCameraRigAsset* CameraRig : UsageInfo.CameraRigs)
74   Объявляет — const UPackage* CameraRigPackage = CameraRig->GetPackage();
75   Операция — CameraRigListBuilder << CameraRigPackage->GetName()
76   Операция — CameraRigListBuilder << TEXT("\n")
79 Объявляет — FAssetRegistryTag CameraRigsTag;
80 Записывает в CameraRigsTag.Name значение TEXT("UsedCameraRigs")
81 Записывает в CameraRigsTag.Value значение CameraRigListBuilder.ToString()
82 Вызывает Context.AddTag(CameraRigsTag)
86 Объявляет — FAssetRegistryTag NumCameraRigProxiesTag;
87 Записывает в NumCameraRigProxiesTag.Name значение TEXT("NumUsedCameraRigProxies")
88 Записывает в NumCameraRigProxiesTag.Value значение LexToString(UsageInfo.CameraRigProxies.Num())
89 Вызывает Context.AddTag(NumCameraRigProxiesTag)
91 Объявляет — TStringBuilder<256> CameraRigProxyListBuilder;
92 Перебор — for (const UCameraRigProxyAsset* CameraRigProxy : UsageInfo.CameraRigProxies)
94   Объявляет — const UPackage* CameraRigPackage = CameraRigProxy->GetPackage();
95   Операция — CameraRigProxyListBuilder << CameraRigPackage->GetName()
96   Операция — CameraRigProxyListBuilder << TEXT("\n")
99 Объявляет — FAssetRegistryTag CameraRigProxiesTag;
100 Записывает в CameraRigProxiesTag.Name значение TEXT("UsedCameraRigProxies")
101 Записывает в CameraRigProxiesTag.Value значение CameraRigProxyListBuilder.ToString()
102 Вызывает Context.AddTag(CameraRigProxiesTag)
105 Вызывает OnExtendAssetRegistryTags(Context)
```

<a id="sym-104222"></a>

## UCameraDirector::FactoryCreateAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirector.cpp, строка 110 · function

```
void UCameraDirector::FactoryCreateAsset(const FCameraDirectorFactoryCreateParams & InParams)
```

Передаёт управление OnFactoryCreateAsset с аргументами InParams. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает OnFactoryCreateAsset(InParams)
```

<a id="sym-104223"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 13 · function

```
bool UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded(const FCameraDirectorEvaluator * InDirectorEvaluator)
```

AST · строки 13–16

```
15 Возвращает ResolveCameraRigProxyIfNeeded(InDirectorEvaluator->GetCameraDirector())
```

<a id="sym-104224"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 18 · function

```
bool UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded(const UCameraDirector * InDirector)
```

AST · строки 18–29

```
20 Если (CameraRig == nullptr && CameraRigProxy != nullptr && ensure(InDirector))
22   Объявляет — const FCameraRigProxyRedirectTable& ProxyTable = InDirector->CameraRigProxyRedirectTable;
24   Объявляет — FCameraRigProxyResolveParams ResolveParams;
25   Записывает в ResolveParams.CameraRigProxy значение CameraRigProxy
26   Записывает в CameraRig значение ProxyTable.ResolveProxy(ResolveParams)
28 Возвращает CameraRig != nullptr
```

<a id="sym-104225"></a>

## UE::Cameras::FCameraDirectorEvaluatorStorage::DestroyEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 31 · function

```
void UE::Cameras::FCameraDirectorEvaluatorStorage::DestroyEvaluator()
```

Передаёт управление Evaluator.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Evaluator.Reset()
```

<a id="sym-104226"></a>

## UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 36 · function

```
UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI(FCameraDirectorEvaluator)
```

Границы Ctags · строки 36–40

```
39 Пустое тело функции.
```

<a id="sym-104227"></a>

## UE::Cameras::FCameraDirectorEvaluator::SetPrivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 42 · function

```
void UE::Cameras::FCameraDirectorEvaluator::SetPrivateCameraDirector(const UCameraDirector * InCameraDirector)
```

Выполняет присваивание PrivateCameraDirector из InCameraDirector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в PrivateCameraDirector значение InCameraDirector
```

<a id="sym-104228"></a>

## UE::Cameras::FCameraDirectorEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 47 · function

```
void UE::Cameras::FCameraDirectorEvaluator::Initialize(const FCameraDirectorInitializeParams & Params)
```

AST · строки 47–52

```
49 Записывает в WeakOwnerContext значение Params.OwnerContext
51 Вызывает OnInitialize(Params)
```

<a id="sym-104229"></a>

## UE::Cameras::FCameraDirectorEvaluator::Activate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 54 · function

```
void UE::Cameras::FCameraDirectorEvaluator::Activate(const FCameraDirectorActivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 54–59

```
56 Записывает в Evaluator значение Params.Evaluator
58 Вызывает OnActivate(Params, OutResult)
```

<a id="sym-104230"></a>

## UE::Cameras::FCameraDirectorEvaluator::Deactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 61 · function

```
void UE::Cameras::FCameraDirectorEvaluator::Deactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 61–66

```
63 Вызывает OnDeactivate(Params, OutResult)
65 Записывает в Evaluator значение nullptr
```

<a id="sym-104231"></a>

## UE::Cameras::FCameraDirectorEvaluator::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 68 · function

```
void UE::Cameras::FCameraDirectorEvaluator::Run(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 68–87

```
70 Вызывает OnRun(Params, OutResult)
73 Если (NextActivationTransitionOverride || bNextActivationForce)
75   Перебор — for (FCameraRigActivationDeactivationRequest& Request : OutResult.Requests)
77     Если (Request.RequestType == ECameraRigActivationDeactivationRequestType::Activate && Request.Layer == ECameraRigLayer::Main)
79       Записывает в Request.TransitionOverride значение NextActivationTransitionOverride
80       Обновляет Request.bForceActivateDeactivate операцией |= с bNextActivationForce
85 Записывает в NextActivationTransitionOverride значение nullptr
86 Записывает в bNextActivationForce значение false
```

<a id="sym-104232"></a>

## UE::Cameras::FCameraDirectorEvaluator::FindCameraRigByProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 89 · function

```
const UCameraRigAsset * UE::Cameras::FCameraDirectorEvaluator::FindCameraRigByProxy(const UCameraRigProxyAsset * InProxy) const
```

AST · строки 89–101

```
91 Если (!ensure(PrivateCameraDirector))
93   Возвращает nullptr
96 Объявляет — const FCameraRigProxyRedirectTable& ProxyTable = PrivateCameraDirector->CameraRigProxyRedirectTable;
98 Объявляет — FCameraRigProxyResolveParams ResolveParams;
99 Записывает в ResolveParams.CameraRigProxy значение InProxy
100 Возвращает ProxyTable.ResolveProxy(ResolveParams)
```

<a id="sym-104233"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnEndCameraSystemUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 103 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnEndCameraSystemUpdate()
```

AST · строки 103–108

```
106 Записывает в NextActivationTransitionOverride значение nullptr
107 Записывает в bNextActivationForce значение false
```

<a id="sym-104234"></a>

## UE::Cameras::FCameraDirectorEvaluator::OverrideNextActivationTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 110 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OverrideNextActivationTransition(const UCameraRigTransition * TransitionOverride)
```

Выполняет присваивание NextActivationTransitionOverride из TransitionOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в NextActivationTransitionOverride значение TransitionOverride
```

<a id="sym-104235"></a>

## UE::Cameras::FCameraDirectorEvaluator::ForceNextActivation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 115 · function

```
void UE::Cameras::FCameraDirectorEvaluator::ForceNextActivation()
```

Выполняет присваивание bNextActivationForce из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в bNextActivationForce значение true
```

<a id="sym-104236"></a>

## UE::Cameras::FCameraDirectorEvaluator::AddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 120 · function

```
bool UE::Cameras::FCameraDirectorEvaluator::AddChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext)
```

AST · строки 120–163

```
122 Объявляет — TSharedPtr<FCameraEvaluationContext> OwnerContext = WeakOwnerContext.Pin();
123 Если (!ensureMsgf(OwnerContext, TEXT("Can't add child evaluation context when the parent/owner context is invalid!")))
125   Возвращает false
128 Объявляет — FChildContextManulationParams Params;
129 Записывает в Params.ParentContext значение OwnerContext
130 Записывает в Params.ChildContext значение InContext.ToSharedPtr()
131 Объявляет — FChildContextManulationResult Result;
132 Вызывает OnAddChildEvaluationContext(Params, Result)
134 Объявляет — bool bReturn = false;
135 Объявляет — bool bRegisterAndActivateChildContext = false;
136 Выбор ветви — switch (Result.Result)
138   Ветка EChildContextManipulationResult::Failure
139   Ветка default
141     Выходит из ближайшего цикла или switch — break;
142   Ветка EChildContextManipulationResult::Success
144     Записывает в bRegisterAndActivateChildContext значение true
145     Записывает в bReturn значение true
146     Выходит из ближайшего цикла или switch — break;
147   Ветка EChildContextManipulationResult::ChildContextSuccess
150     Записывает в bReturn значение true
151     Выходит из ближайшего цикла или switch — break;
153 Если (bRegisterAndActivateChildContext)
155   Вызывает OwnerContext->RegisterChildContext(InContext)
157   Объявляет — FCameraEvaluationContextActivateParams ActivateParams;
158   Записывает в ActivateParams.Evaluator значение Evaluator
159   Записывает в ActivateParams.ParentContext значение OwnerContext
160   Вызывает InContext->Activate(ActivateParams)
162 Возвращает bReturn
```

<a id="sym-104237"></a>

## UE::Cameras::FCameraDirectorEvaluator::RemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 165 · function

```
bool UE::Cameras::FCameraDirectorEvaluator::RemoveChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext)
```

AST · строки 165–202

```
167 Объявляет — TSharedPtr<FCameraEvaluationContext> OwnerContext = WeakOwnerContext.Pin();
168 Если (!ensureMsgf(OwnerContext, TEXT("Can't remove child evaluation context when the parent/owner context is invalid!")))
170   Возвращает false
173 Объявляет — FChildContextManulationParams Params;
174 Записывает в Params.ParentContext значение OwnerContext
175 Записывает в Params.ChildContext значение InContext
176 Объявляет — FChildContextManulationResult Result;
177 Вызывает OnRemoveChildEvaluationContext(Params, Result)
179 Объявляет — bool bReturn = false;
180 Объявляет — bool bUnregisterAndDeactivateChildContext = false;
181 Выбор ветви — switch (Result.Result)
183   Ветка EChildContextManipulationResult::Failure
184   Ветка default
185     Выходит из ближайшего цикла или switch — break;
186   Ветка EChildContextManipulationResult::Success
187     Записывает в bUnregisterAndDeactivateChildContext значение true
188     Записывает в bReturn значение true
189     Выходит из ближайшего цикла или switch — break;
190   Ветка EChildContextManipulationResult::ChildContextSuccess
191     Записывает в bReturn значение true
192     Выходит из ближайшего цикла или switch — break;
194 Если (bUnregisterAndDeactivateChildContext)
196   Вызывает OwnerContext->UnregisterChildContext(InContext)
198   Объявляет — FCameraEvaluationContextDeactivateParams DeactivateParams;
199   Вызывает InContext->Deactivate(DeactivateParams)
201 Возвращает bReturn
```

<a id="sym-104238"></a>

## UE::Cameras::FCameraDirectorEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraDirectorEvaluator.cpp, строка 204 · function

```
void UE::Cameras::FCameraDirectorEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 204–209

```
206 Вызывает Collector.AddReferencedObject(PrivateCameraDirector)
208 Вызывает OnAddReferencedObjects(Collector)
```

<a id="sym-104239"></a>

## UE::Cameras::FEditorPreviewCameraDirectorEvaluator::FEditorPreviewCameraDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 26 · function

```
UE::Cameras::FEditorPreviewCameraDirectorEvaluator::FEditorPreviewCameraDirectorEvaluator()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-104240"></a>

## UE::Cameras::FEditorPreviewCameraDirectorEvaluator::FEditorPreviewCameraDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 29 · function

```
UE::Cameras::FEditorPreviewCameraDirectorEvaluator::FEditorPreviewCameraDirectorEvaluator(TConstArrayView<const UCameraRigAsset * > InCameraRigs)
```

AST · строки 29–31

```
30 Инициализирует — : CameraRigs(InCameraRigs)
31 Пустое тело функции.
```

<a id="sym-104241"></a>

## UE::Cameras::FEditorPreviewCameraDirectorEvaluator::GetCameraRigIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 33 · function

```
int32 UE::Cameras::FEditorPreviewCameraDirectorEvaluator::GetCameraRigIndex() const
```

AST · строки 33–33

```
33 Возвращает PreviewIndex
```

<a id="sym-104242"></a>

## UE::Cameras::FEditorPreviewCameraDirectorEvaluator::SetCameraRigIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 34 · function

```
void UE::Cameras::FEditorPreviewCameraDirectorEvaluator::SetCameraRigIndex(int32 Index)
```

Выполняет присваивание PreviewIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в PreviewIndex значение Index
```

<a id="sym-104243"></a>

## UE::Cameras::FEditorPreviewCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 38 · function

```
void UE::Cameras::FEditorPreviewCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 38–49

```
40 Если (!CameraRigs.IsValidIndex(PreviewIndex))
42   Записывает в PreviewIndex значение (CameraRigs.IsEmpty() ? INDEX_NONE : 0)
45 Если (PreviewIndex != INDEX_NONE && CameraRigs[PreviewIndex] != nullptr)
47   Вызывает OutResult.Add(GetEvaluationContext(), CameraRigs[PreviewIndex])
```

<a id="sym-104244"></a>

## UE::Cameras::FEditorPreviewCameraDirectorEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 51 · function

```
void UE::Cameras::FEditorPreviewCameraDirectorEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами CameraRigs. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Collector.AddReferencedObjects(CameraRigs)
```

<a id="sym-104245"></a>

## UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 66 · function

```
FEditorPreviewCameraDirectorEvaluator UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI(FCameraEvaluationContext)
```

Границы Ctags · строки 66–70

```
69 Пустое тело функции.
```

<a id="sym-104246"></a>

## UE::Cameras::FCameraEvaluationContext::FCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 72 · function

```
UE::Cameras::FCameraEvaluationContext::FCameraEvaluationContext(const FCameraEvaluationContextInitializeParams & Params)
```

Передаёт управление Initialize с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Initialize(Params)
```

<a id="sym-104247"></a>

## UE::Cameras::FCameraEvaluationContext::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 77 · function

```
void UE::Cameras::FCameraEvaluationContext::Initialize(const FCameraEvaluationContextInitializeParams & Params)
```

AST с фрагментами · строки 77–127

```
79 Если (!ensureMsgf(!bInitialized, TEXT("This evaluation context has already been initialized!")))
81   Завершает вызов без значения
84 Записывает в WeakOwner значение Params.Owner
85 Записывает в CameraAsset значение Params.CameraAsset
86 Записывает в WeakPlayerController значение Params.PlayerController
88 Если (CameraAsset)
90   Объявляет — const FCameraAssetAllocationInfo& AllocationInfo = CameraAsset->GetAllocationInfo();
92   Ветка препроцессора — #if WITH_EDITOR
96     Если (AllocationInfo.VariableTableInfo.VariableDefinitions.IsEmpty() && AllocationInfo.ContextDataTableInfo.DataDefinitions.IsEmpty())
99       Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
100       Если (UCameraDirector* Director = CameraAsset->GetCameraDirector())
102         Вызывает Director->GatherRigUsageInfo(UsageInfo)
105       Объявляет — FCameraAssetAllocationInfo RuntimeAllocationInfo;
106       Перебор — for (const UCameraRigAsset* Rig : UsageInfo.CameraRigs)
108         Если (Rig)
110           Вызывает RuntimeAllocationInfo.VariableTableInfo.Combine(Rig->AllocationInfo.VariableTableInfo)
111           Вызывает RuntimeAllocationInfo.ContextDataTableInfo.Combine(Rig->AllocationInfo.ContextDataTableInfo)
115       Вызывает InitialResult.VariableTable.Initialize(RuntimeAllocationInfo.VariableTableInfo)
116       Вызывает InitialResult.ContextDataTable.Initialize(RuntimeAllocationInfo.ContextDataTableInfo)
118     Фрагмент с неоднозначным синтаксисом — else
121   Вызывает InitialResult.VariableTable.Initialize(AllocationInfo.VariableTableInfo)
122   Вызывает InitialResult.ContextDataTable.Initialize(AllocationInfo.ContextDataTableInfo)
126 Записывает в bInitialized значение true
```

<a id="sym-104248"></a>

## UE::Cameras::FCameraEvaluationContext::~FCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 129 · function

```
UE::Cameras::FCameraEvaluationContext::~FCameraEvaluationContext()
```

AST · строки 129–133

```
130 Пустое тело функции.
```

<a id="sym-104249"></a>

## UE::Cameras::FCameraEvaluationContext::GetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 135 · function

```
UWorld * UE::Cameras::FCameraEvaluationContext::GetWorld() const
```

AST · строки 135–142

```
137 Если (UObject* Owner = GetOwner())
139   Возвращает Owner->GetWorld()
141 Возвращает nullptr
```

<a id="sym-104250"></a>

## UE::Cameras::FCameraEvaluationContext::GetViewportSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 144 · function

```
FIntPoint UE::Cameras::FCameraEvaluationContext::GetViewportSize() const
```

AST · строки 144–159

```
146 Если (OverrideViewportSize.IsSet())
148   Возвращает OverrideViewportSize.GetValue()
151 Если (APlayerController* PlayerController = GetPlayerController())
153   Объявляет — int32 ViewportSizeX = 0, ViewportSizeY = 0;
154   Вызывает PlayerController->GetViewportSize(ViewportSizeX, ViewportSizeY)
155   Возвращает FIntPoint(ViewportSizeX, ViewportSizeY)
158 Возвращает FIntPoint(EForceInit::ForceInit)
```

<a id="sym-104251"></a>

## UE::Cameras::FCameraEvaluationContext::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 161 · function

```
void UE::Cameras::FCameraEvaluationContext::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 161–176

```
163 Вызывает Collector.AddReferencedObject(CameraAsset)
165 Вызывает OnAddReferencedObjects(Collector)
167 Если (DirectorEvaluator)
169   Вызывает DirectorEvaluator->AddReferencedObjects(Collector)
172 Перебор — for (TSharedPtr<FCameraEvaluationContext> ChildContext : ChildrenContexts)
174   Вызывает ChildContext->AddReferencedObjects(Collector)
```

<a id="sym-104252"></a>

## UE::Cameras::FCameraEvaluationContext::OnEndCameraSystemUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 178 · function

```
void UE::Cameras::FCameraEvaluationContext::OnEndCameraSystemUpdate()
```

AST · строки 178–207

```
180 Вызывает InitialResult.CameraPose.ClearAllChangedFlags()
182 Вызывает InitialResult.VariableTable.AutoResetValues()
183 Вызывает InitialResult.VariableTable.ClearAllWrittenThisFrameFlags()
185 Вызывает InitialResult.ContextDataTable.AutoResetValues()
186 Вызывает InitialResult.ContextDataTable.ClearAllWrittenThisFrameFlags()
188 Перебор — for (FConditionalResults::ElementType& Pair : ConditionalResults)
190   Объявляет — FCameraNodeEvaluationResult& Result = Pair.Value;
191   Вызывает Result.CameraPose.ClearAllChangedFlags()
192   Вызывает Result.VariableTable.AutoResetValues()
193   Вызывает Result.VariableTable.ClearAllWrittenThisFrameFlags()
194   Вызывает Result.ContextDataTable.AutoResetValues()
195   Вызывает Result.ContextDataTable.ClearAllWrittenThisFrameFlags()
198 Если (DirectorEvaluator)
200   Вызывает DirectorEvaluator->OnEndCameraSystemUpdate()
203 Перебор — for (TSharedPtr<FCameraEvaluationContext> ChildContext : ChildrenContexts)
205   Вызывает ChildContext->OnEndCameraSystemUpdate()
```

<a id="sym-104253"></a>

## UE::Cameras::FCameraEvaluationContext::AutoCreateDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 209 · function

```
void UE::Cameras::FCameraEvaluationContext::AutoCreateDirectorEvaluator()
```

AST · строки 209–232

```
211 Если (DirectorEvaluator == nullptr)
213   Если (!CameraAsset)
215     Вызывает UE_LOGF(LogCameraSystem, Error, "Activating an evaluation context without a camera!")
216     Завершает вызов без значения
218   Если (!CameraAsset->GetCameraDirector())
220     Вызывает UE_LOGF(LogCameraSystem, Error, "Activating an evaluation context without a camera director!")
221     Завершает вызов без значения
224   Объявляет — const UCameraDirector* CameraDirector = CameraAsset->GetCameraDirector();
225   Объявляет — FCameraDirectorEvaluatorBuilder DirectorBuilder(DirectorEvaluatorStorage);
226   Записывает в DirectorEvaluator значение CameraDirector->BuildEvaluator(DirectorBuilder)
228   Объявляет — FCameraDirectorInitializeParams InitParams;
229   Записывает в InitParams.OwnerContext значение SharedThis(this)
230   Вызывает DirectorEvaluator->Initialize(InitParams)
```

<a id="sym-104254"></a>

## UE::Cameras::FCameraEvaluationContext::AutoCreateEditorPreviewDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 236 · function

```
void UE::Cameras::FCameraEvaluationContext::AutoCreateEditorPreviewDirectorEvaluator(const FCameraEvaluationContextActivateParams & Params)
```

AST · строки 236–280

```
239 Если (DirectorEvaluator)
241   Завершает вызов без значения
245 Если (!ensure(Params.Evaluator))
247   Завершает вызов без значения
249 Если (Params.Evaluator->GetRole() != ECameraSystemEvaluatorRole::EditorPreview)
251   Завершает вызов без значения
256 Объявляет — UCameraDirector* CameraDirector = nullptr;
257 Если (CameraAsset && CameraAsset->GetCameraDirector())
259   Записывает в CameraDirector значение CameraAsset->GetCameraDirector()
262 Если (CameraDirector && CameraDirector->bRunInEditor)
264   Завершает вызов без значения
268 Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
269 Если (CameraDirector)
271   Вызывает CameraDirector->GatherRigUsageInfo(UsageInfo)
274 Объявляет — FCameraDirectorEvaluatorBuilder DirectorBuilder(DirectorEvaluatorStorage);
275 Записывает в DirectorEvaluator значение DirectorBuilder.BuildEvaluator<FEditorPreviewCameraDirectorEvaluator>(UsageInfo.CameraRigs)
277 Объявляет — FCameraDirectorInitializeParams InitParams;
278 Записывает в InitParams.OwnerContext значение SharedThis(this)
279 Вызывает DirectorEvaluator->Initialize(InitParams)
```

<a id="sym-104255"></a>

## UE::Cameras::FCameraEvaluationContext::SetEditorPreviewCameraRigIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 282 · function

```
void UE::Cameras::FCameraEvaluationContext::SetEditorPreviewCameraRigIndex(int32 Index)
```

AST · строки 282–294

```
284 Если (!DirectorEvaluator)
286   Завершает вызов без значения
289 Объявляет — FEditorPreviewCameraDirectorEvaluator* EditorPreviewEvaluator = DirectorEvaluator->CastThis<FEditorPreviewCameraDirectorEvaluator>();
290 Если (EditorPreviewEvaluator)
292   Вызывает EditorPreviewEvaluator->SetCameraRigIndex(Index)
```

<a id="sym-104256"></a>

## UE::Cameras::FCameraEvaluationContext::GetOrAddConditionalResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 298 · function

```
FCameraNodeEvaluationResult & UE::Cameras::FCameraEvaluationContext::GetOrAddConditionalResult(ECameraEvaluationDataCondition Condition)
```

Границы Ctags · строки 298–316

```
300 Если (FCameraNodeEvaluationResult* ExistingResult = ConditionalResults.Find(Condition))
302   Возвращает *ExistingResult
305 Объявляет — FCameraNodeEvaluationResult& NewResult = ConditionalResults.Add(Condition);
307 Если (CameraAsset)
309   Объявляет — const FCameraAssetAllocationInfo& AllocationInfo = CameraAsset->GetAllocationInfo();
311   Вызывает NewResult.VariableTable.Initialize(AllocationInfo.VariableTableInfo)
312   Вызывает NewResult.ContextDataTable.Initialize(AllocationInfo.ContextDataTableInfo)
315 Возвращает NewResult
```

<a id="sym-104257"></a>

## UE::Cameras::FCameraEvaluationContext::Activate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 318 · function

```
void UE::Cameras::FCameraEvaluationContext::Activate(const FCameraEvaluationContextActivateParams & Params)
```

AST · строки 318–350

```
320 Если (!ensureMsgf(bInitialized, TEXT("This evaluation context needs to be initialized!")))
322   Завершает вызов без значения
324 Если (!ensureMsgf(!bActivated, TEXT("This evaluation context has already been activated!")))
326   Завершает вызов без значения
329 Вызывает OnActivate(Params)
331 Ветка препроцессора — #if WITH_EDITOR
332   Вызывает AutoCreateEditorPreviewDirectorEvaluator(Params)
335 Вызывает AutoCreateDirectorEvaluator()
337 Записывает в CameraSystemEvaluator значение Params.Evaluator
338 Записывает в bActivated значение true
340 Если (DirectorEvaluator)
342   Объявляет — FCameraDirectorActivateParams DirectorParams;
343   Записывает в DirectorParams.Evaluator значение Params.Evaluator
344   Объявляет — FCameraDirectorEvaluationResult DirectorResult;
345   Вызывает DirectorEvaluator->Activate(DirectorParams, DirectorResult)
348   Вызывает ExecuteSetupAndTeardownRequests(DirectorResult)
```

<a id="sym-104258"></a>

## UE::Cameras::FCameraEvaluationContext::Deactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 352 · function

```
void UE::Cameras::FCameraEvaluationContext::Deactivate(const FCameraEvaluationContextDeactivateParams & Params)
```

AST · строки 352–376

```
354 Если (!ensureMsgf(bActivated, TEXT("This evaluation context has not been activated!")))
356   Завершает вызов без значения
359 Если (DirectorEvaluator)
361   Объявляет — FCameraDirectorDeactivateParams DirectorParams;
362   Объявляет — FCameraDirectorEvaluationResult DirectorResult;
363   Вызывает DirectorEvaluator->Deactivate(DirectorParams, DirectorResult)
366   Вызывает ExecuteSetupAndTeardownRequests(DirectorResult)
372 Вызывает OnDeactivate(Params)
374 Записывает в CameraSystemEvaluator значение nullptr
375 Записывает в bActivated значение false
```

<a id="sym-104259"></a>

## UE::Cameras::FCameraEvaluationContext::ExecuteSetupAndTeardownRequests

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 378 · function

```
void UE::Cameras::FCameraEvaluationContext::ExecuteSetupAndTeardownRequests(FCameraDirectorEvaluationResult & DirectorResult)
```

AST · строки 378–408

```
380 Если (!ensure(CameraSystemEvaluator))
382   Завершает вызов без значения
385 Объявляет — FRootCameraNodeEvaluator* RootEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
387 Перебор — for (FCameraRigActivationDeactivationRequest& Request : DirectorResult.Requests)
389   Если (Request.Layer == ECameraRigLayer::Main)
394     Объявляет — UObject* RequestedCameraObject = Request.CameraRig ? (UObject*)Request.CameraRig : (UObject*)Request.CameraRigProxy;
395     Вызывает UE_LOGF(LogCameraSystem, Error, "Main layer camera rigs can only be activated/deactivated during the director's normal update. " "Ignoring request to activate/deactivate '%ls'.", *GetNameSafe(RequestedCameraObject))
399     Переходит к следующей итерации — continue;
402   Вызывает Request.ResolveCameraRigProxyIfNeeded(DirectorEvaluator)
403   Если (Request.IsValid())
405     Вызывает RootEvaluator->ExecuteCameraDirectorRequest(Request)
```

<a id="sym-104260"></a>

## UE::Cameras::FCameraEvaluationContext::GetCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 410 · function

```
TSharedPtr<FCameraSystemEvaluator> UE::Cameras::FCameraEvaluationContext::GetCameraSystemEvaluator() const
```

AST · строки 410–417

```
412 Если (CameraSystemEvaluator)
414   Возвращает CameraSystemEvaluator->AsShared()
416 Возвращает TSharedPtr<FCameraSystemEvaluator>()
```

<a id="sym-104261"></a>

## UE::Cameras::FCameraEvaluationContext::AddChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 419 · function

```
bool UE::Cameras::FCameraEvaluationContext::AddChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

AST · строки 419–428

```
421 Если (DirectorEvaluator)
423   Вызывает ensure(DirectorEvaluator->GetEvaluationContext() == SharedThis(this))
424   Возвращает DirectorEvaluator->AddChildEvaluationContext(ChildContext)
427 Возвращает false
```

<a id="sym-104262"></a>

## UE::Cameras::FCameraEvaluationContext::RemoveChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 430 · function

```
bool UE::Cameras::FCameraEvaluationContext::RemoveChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

AST · строки 430–439

```
432 Если (DirectorEvaluator)
434   Вызывает ensure(DirectorEvaluator->GetEvaluationContext() == SharedThis(this))
435   Возвращает DirectorEvaluator->RemoveChildEvaluationContext(ChildContext)
438 Возвращает false
```

<a id="sym-104263"></a>

## UE::Cameras::FCameraEvaluationContext::RegisterChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 441 · function

```
bool UE::Cameras::FCameraEvaluationContext::RegisterChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

AST · строки 441–451

```
443 Если (!ensureMsgf(ChildContext->WeakParent == nullptr, TEXT("The given evaluation context already has a parent!")))
445   Возвращает false
448 Записывает в ChildContext->WeakParent значение SharedThis(this)
449 Вызывает ChildrenContexts.Add(ChildContext)
450 Возвращает true
```

<a id="sym-104264"></a>

## UE::Cameras::FCameraEvaluationContext::UnregisterChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContext.cpp, строка 453 · function

```
bool UE::Cameras::FCameraEvaluationContext::UnregisterChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

AST · строки 453–464

```
455 Если (!ensureMsgf(ChildContext->WeakParent == SharedThis(this), TEXT("The given evaluation context isn't our child!")))
457   Возвращает false
460 Записывает в ChildContext->WeakParent значение nullptr
461 Объявляет — const int32 NumRemoved = ChildrenContexts.Remove(ChildContext);
462 Вызывает ensureMsgf(NumRemoved == 1, TEXT("The given evaluation context wasn't in our list of children!"))
463 Возвращает true
```

<a id="sym-104265"></a>

## UE::Cameras::FCameraEvaluationContextStack::~FCameraEvaluationContextStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 13 · function

```
UE::Cameras::FCameraEvaluationContextStack::~FCameraEvaluationContextStack()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Reset()
```

<a id="sym-104266"></a>

## UE::Cameras::FCameraEvaluationContextStack::GetActiveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 18 · function

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextStack::GetActiveContext() const
```

AST · строки 18–28

```
20 Перебор — for (const FContextEntry& Entry : ReverseIterate(Entries))
22   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
24     Возвращает Context
27 Возвращает nullptr
```

<a id="sym-104267"></a>

## UE::Cameras::FCameraEvaluationContextStack::HasContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 30 · function

```
bool UE::Cameras::FCameraEvaluationContextStack::HasContext(TSharedRef<FCameraEvaluationContext> Context) const
```

AST · строки 30–40

```
32 Перебор — for (const FContextEntry& Entry : ReverseIterate(Entries))
34   Если (Context == Entry.WeakContext)
36     Возвращает true
39 Возвращает false
```

<a id="sym-104268"></a>

## UE::Cameras::FCameraEvaluationContextStack::PushContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 42 · function

```
void UE::Cameras::FCameraEvaluationContextStack::PushContext(TSharedRef<FCameraEvaluationContext> Context)
```

AST · строки 42–73

```
44 Вызывает checkf(Evaluator, TEXT("Can't push context when no evaluator is set! Did you call Initialize?"))
47 Объявляет — const int32 ExistingIndex = Entries.IndexOfByPredicate( [Context](const FContextEntry& Entry) { return Entry.WeakContext == Context; });
49 Если (ExistingIndex != INDEX_NONE)
51   Если (ExistingIndex < Entries.Num() - 1)
53     Объявляет — FContextEntry EntryCopy(MoveTemp(Entries[ExistingIndex]));
54     Вызывает Entries.RemoveAt(ExistingIndex)
55     Вызывает Entries.Add(MoveTemp(EntryCopy))
57     Вызывает OnStackChangedEvent.Broadcast()
59   Завершает вызов без значения
63 Объявляет — FContextEntry NewEntry;
65 Объявляет — FCameraEvaluationContextActivateParams ActivateParams;
66 Записывает в ActivateParams.Evaluator значение Evaluator
67 Вызывает Context->Activate(ActivateParams)
69 Записывает в NewEntry.WeakContext значение Context
70 Вызывает Entries.Push(MoveTemp(NewEntry))
72 Вызывает OnStackChangedEvent.Broadcast()
```

<a id="sym-104269"></a>

## UE::Cameras::FCameraEvaluationContextStack::PushContext::__anonf56fd0a60102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 48 · function

```
UE::Cameras::FCameraEvaluationContextStack::PushContext::__anonf56fd0a60102(const FContextEntry& Entry)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [Context]
48 Возвращает Entry.WeakContext == Context
```

<a id="sym-104270"></a>

## UE::Cameras::FCameraEvaluationContextStack::AddChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 75 · function

```
bool UE::Cameras::FCameraEvaluationContextStack::AddChildContext(TSharedRef<FCameraEvaluationContext> Context,TSharedPtr<FCameraEvaluationContext> ParentContext)
```

AST · строки 75–109

```
77 Если (ParentContext == nullptr && !Entries.IsEmpty())
79   Записывает в ParentContext значение GetActiveContext()
83 Если (!ParentContext.IsValid())
85   Возвращает false
89 Объявляет — const int32 ExistingIndex = Entries.IndexOfByPredicate( [Context](const FContextEntry& Entry) { return Entry.WeakContext == Context; });
91 Если (ExistingIndex != INDEX_NONE)
93   Возвращает false
97 Если (!ensureMsgf(Context != ParentContext, TEXT("Can't add a context as a child of itself")))
99   Возвращает false
102 Объявляет — FCameraDirectorEvaluator* DirectorEvaluator = ParentContext->GetDirectorEvaluator();
103 Если (ensureMsgf(DirectorEvaluator, TEXT("Can't add child context, active context has no camera director evaluator!")))
105   Возвращает DirectorEvaluator->AddChildEvaluationContext(Context)
108 Возвращает false
```

<a id="sym-104271"></a>

## UE::Cameras::FCameraEvaluationContextStack::AddChildContext::__anonf56fd0a60202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 90 · function

```
UE::Cameras::FCameraEvaluationContextStack::AddChildContext::__anonf56fd0a60202(const FContextEntry& Entry)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [Context]
90 Возвращает Entry.WeakContext == Context
```

<a id="sym-104272"></a>

## UE::Cameras::FCameraEvaluationContextStack::RemoveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 111 · function

```
bool UE::Cameras::FCameraEvaluationContextStack::RemoveContext(TSharedRef<FCameraEvaluationContext> Context)
```

AST · строки 111–128

```
113 Цикл — for (auto It = Entries.CreateIterator(); It; ++It)
115   Объявляет — FContextEntry& Entry = (*It);
116   Если (Entry.WeakContext == Context)
118     Объявляет — FCameraEvaluationContextDeactivateParams DeactivateParams;
119     Вызывает Context->Deactivate(DeactivateParams)
121     Вызывает It.RemoveCurrent()
123     Вызывает OnStackChangedEvent.Broadcast()
124     Возвращает true
127 Возвращает false
```

<a id="sym-104273"></a>

## UE::Cameras::FCameraEvaluationContextStack::RemoveContextsOwnedBy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 130 · function

```
bool UE::Cameras::FCameraEvaluationContextStack::RemoveContextsOwnedBy(UObject * ContextOwner,bool bAlsoRemoveInnerOwners)
```

AST · строки 130–161

```
132 Объявляет — bool bRemovedAny = false;
134 Цикл — for (auto It = Entries.CreateIterator(); It; ++It)
136   Объявляет — FContextEntry& Entry = (*It);
137   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
139     Если (!Context->GetOwner())
141       Переходит к следующей итерации — continue;
144     Если (Context->GetOwner() == ContextOwner || (bAlsoRemoveInnerOwners && Context->GetOwner()->IsIn(ContextOwner)))
146       Объявляет — FCameraEvaluationContextDeactivateParams DeactivateParams;
147       Вызывает Context->Deactivate(DeactivateParams)
149       Вызывает It.RemoveCurrent()
150       Записывает в bRemovedAny значение true
155 Если (bRemovedAny)
157   Вызывает OnStackChangedEvent.Broadcast()
160 Возвращает bRemovedAny
```

<a id="sym-104274"></a>

## UE::Cameras::FCameraEvaluationContextStack::PopContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 163 · function

```
void UE::Cameras::FCameraEvaluationContextStack::PopContext()
```

AST · строки 163–167

```
165 Вызывает Entries.Pop()
166 Вызывает OnStackChangedEvent.Broadcast()
```

<a id="sym-104275"></a>

## UE::Cameras::FCameraEvaluationContextStack::GetAllContexts

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 169 · function

```
void UE::Cameras::FCameraEvaluationContextStack::GetAllContexts(TArray<TSharedPtr<FCameraEvaluationContext>> & OutContexts) const
```

AST · строки 169–178

```
171 Перебор — for (const FContextEntry& Entry : Entries)
173   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
175     Вызывает OutContexts.Add(Context)
```

<a id="sym-104276"></a>

## UE::Cameras::FCameraEvaluationContextStack::FindContextByOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 180 · function

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextStack::FindContextByOwner(const UObject * InOwner) const
```

AST · строки 180–193

```
182 Перебор — for (const FContextEntry& Entry : Entries)
184   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
186     Если (Context->GetOwner() == InOwner)
188       Возвращает Context
192 Возвращает TSharedPtr<FCameraEvaluationContext>()
```

<a id="sym-104277"></a>

## UE::Cameras::FCameraEvaluationContextStack::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 195 · function

```
void UE::Cameras::FCameraEvaluationContextStack::Reset()
```

AST · строки 195–207

```
197 Перебор — for (FContextEntry& Entry : Entries)
199   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
201     Объявляет — FCameraEvaluationContextDeactivateParams DeactivateParams;
202     Вызывает Context->Deactivate(DeactivateParams)
205 Вызывает Entries.Reset()
206 Вызывает OnStackChangedEvent.Broadcast()
```

<a id="sym-104278"></a>

## UE::Cameras::FCameraEvaluationContextStack::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 209 · function

```
void UE::Cameras::FCameraEvaluationContextStack::Initialize(FCameraSystemEvaluator & InEvaluator)
```

AST · строки 209–212

```
211 Записывает в Evaluator значение &InEvaluator
```

<a id="sym-104279"></a>

## UE::Cameras::FCameraEvaluationContextStack::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 214 · function

```
void UE::Cameras::FCameraEvaluationContextStack::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 214–223

```
216 Перебор — for (FContextEntry& Entry : Entries)
218   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
220     Вызывает Context->AddReferencedObjects(Collector)
```

<a id="sym-104280"></a>

## UE::Cameras::FCameraEvaluationContextStack::OnEndCameraSystemUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationContextStack.cpp, строка 225 · function

```
void UE::Cameras::FCameraEvaluationContextStack::OnEndCameraSystemUpdate()
```

AST · строки 225–263

```
230 Объявляет — bool bRemovedAny = false;
231 Объявляет — TArray<TSharedPtr<FCameraEvaluationContext>> ContextsToVisit;
232 Цикл — for (auto It = Entries.CreateIterator(); It; ++It)
234   Если (TSharedPtr<FCameraEvaluationContext> Context = It->WeakContext.Pin())
236     Вызывает ContextsToVisit.Add(Context)
238   Иначе
240     Вызывает It.RemoveCurrent()
241     Записывает в bRemovedAny значение true
244 Цикл с условием — while (!ContextsToVisit.IsEmpty())
246   Объявляет — TSharedPtr<FCameraEvaluationContext> Context = ContextsToVisit.Pop();
247   Вызывает Context->OnEndCameraSystemUpdate()
249   Объявляет — TArrayView<const TSharedPtr<FCameraEvaluationContext>> ChildrenContexts(Context->GetChildrenContexts());
250   Перебор — for (TSharedPtr<FCameraEvaluationContext> ChildContext : ReverseIterate(ChildrenContexts))
252     Если (ChildContext)
254       Вызывает ContextsToVisit.Add(ChildContext)
259 Если (bRemovedAny)
261   Вызывает OnStackChangedEvent.Broadcast()
```

<a id="sym-104281"></a>

## UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 11 · function

```
UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI(FCameraEvaluationService)
```

Границы Ctags · строки 11–15

```
14 Пустое тело функции.
```

<a id="sym-104282"></a>

## UE::Cameras::FCameraEvaluationService::~FCameraEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 17 · function

```
UE::Cameras::FCameraEvaluationService::~FCameraEvaluationService()
```

AST · строки 17–31

```
19 Если (!ensureMsgf( Evaluator == nullptr, TEXT("Evaluation service being destroyed without having been torn down properly")))
23   Если (EnumHasAllFlags(PrivateFlags, ECameraEvaluationServiceFlags::NeedsRootCameraNodeEvents))
25     Если (FRootCameraNodeEvaluator* RootNodeEvaluator = Evaluator->GetRootNodeEvaluator())
27       Вызывает RootNodeEvaluator->OnCameraRigEvent().RemoveAll(this)
```

<a id="sym-104283"></a>

## UE::Cameras::FCameraEvaluationService::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 33 · function

```
void UE::Cameras::FCameraEvaluationService::Initialize(const FCameraEvaluationServiceInitializeParams & Params)
```

AST · строки 33–49

```
35 Вызывает ensureMsgf(!Evaluator, TEXT("Evaluation service has already been initialized"))
36 Вызывает ensureMsgf(Params.Evaluator, TEXT("Evaluation service initialized with an invalid system evaluator"))
37 Записывает в Evaluator значение Params.Evaluator
39 Вызывает OnInitialize(Params)
41 Если (Evaluator && EnumHasAllFlags(PrivateFlags, ECameraEvaluationServiceFlags::NeedsRootCameraNodeEvents))
43   Объявляет — FRootCameraNodeEvaluator* RootNodeEvaluator = Params.Evaluator->GetRootNodeEvaluator();
44   Если (ensure(RootNodeEvaluator))
46     Вызывает RootNodeEvaluator->OnCameraRigEvent().AddRaw(this, &FCameraEvaluationService::RootCameraNodeEventHandler)
```

<a id="sym-104284"></a>

## UE::Cameras::FCameraEvaluationService::PreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 51 · function

```
void UE::Cameras::FCameraEvaluationService::PreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

Передаёт управление OnPreUpdate с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает OnPreUpdate(Params, OutResult)
```

<a id="sym-104285"></a>

## UE::Cameras::FCameraEvaluationService::PostCameraDirectorUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 56 · function

```
void UE::Cameras::FCameraEvaluationService::PostCameraDirectorUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

Передаёт управление OnPostCameraDirectorUpdate с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает OnPostCameraDirectorUpdate(Params, OutResult)
```

<a id="sym-104286"></a>

## UE::Cameras::FCameraEvaluationService::PostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 61 · function

```
void UE::Cameras::FCameraEvaluationService::PostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

Передаёт управление OnPostUpdate с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает OnPostUpdate(Params, OutResult)
```

<a id="sym-104287"></a>

## UE::Cameras::FCameraEvaluationService::Teardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 66 · function

```
void UE::Cameras::FCameraEvaluationService::Teardown(const FCameraEvaluationServiceTeardownParams & Params)
```

AST · строки 66–84

```
68 Вызывает ensureMsgf( Params.Evaluator && Evaluator == Params.Evaluator, TEXT("Evaluation service torn down with an invalid system evaluator"))
72 Вызывает OnTeardown(Params)
74 Если (Evaluator && EnumHasAllFlags(PrivateFlags, ECameraEvaluationServiceFlags::NeedsRootCameraNodeEvents))
76   Объявляет — FRootCameraNodeEvaluator* RootNodeEvaluator = Evaluator->GetRootNodeEvaluator();
77   Если (ensure(RootNodeEvaluator))
79     Вызывает RootNodeEvaluator->OnCameraRigEvent().RemoveAll(this)
83 Записывает в Evaluator значение nullptr
```

<a id="sym-104288"></a>

## UE::Cameras::FCameraEvaluationService::RootCameraNodeEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 86 · function

```
void UE::Cameras::FCameraEvaluationService::RootCameraNodeEventHandler(const FRootCameraNodeCameraRigEvent & InEvent)
```

Передаёт управление OnRootCameraNodeEvent с аргументами InEvent. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает OnRootCameraNodeEvent(InEvent)
```

<a id="sym-104289"></a>

## UE::Cameras::FCameraEvaluationService::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 91 · function

```
void UE::Cameras::FCameraEvaluationService::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление OnAddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает OnAddReferencedObjects(Collector)
```

<a id="sym-104290"></a>

## UE::Cameras::FCameraEvaluationService::HasAllEvaluationServiceFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 96 · function

```
bool UE::Cameras::FCameraEvaluationService::HasAllEvaluationServiceFlags(ECameraEvaluationServiceFlags InFlags) const
```

Возвращает результат EnumHasAllFlags с аргументами PrivateFlags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает EnumHasAllFlags(PrivateFlags, InFlags)
```

<a id="sym-104291"></a>

## UE::Cameras::FCameraEvaluationService::SetEvaluationServiceFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 101 · function

```
void UE::Cameras::FCameraEvaluationService::SetEvaluationServiceFlags(ECameraEvaluationServiceFlags InFlags)
```

Выполняет присваивание PrivateFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в PrivateFlags значение InFlags
```

<a id="sym-104292"></a>

## UE::Cameras::FCameraEvaluationService::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraEvaluationService.cpp, строка 108 · function

```
void UE::Cameras::FCameraEvaluationService::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Передаёт управление OnBuildDebugBlocks с аргументами Params, Builder. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает OnBuildDebugBlocks(Params, Builder)
```

<a id="sym-104293"></a>

## UE::Cameras::FCameraIKAim::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 27 · function

```
bool UE::Cameras::FCameraIKAim::Run(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo)
```

AST · строки 27–51

```
29 Объявляет — FCameraIKAimParams ValidatedParams(Params);
32 Объявляет — const UGameplayCamerasSettings* Settings = UGameplayCamerasSettings::StaticClass()->GetDefaultObject<UGameplayCamerasSettings>();
33 Если (ValidatedParams.AngleTolerance <= 0)
35   Записывает в ValidatedParams.AngleTolerance значение FMath::Max(0.1, Settings->DefaultIKAimingAngleTolerance)
37 Если (ValidatedParams.DistanceTolerance <= 0)
39   Записывает в ValidatedParams.DistanceTolerance значение FMath::Max(0.1, Settings->DefaultIKAimingDistanceTolerance)
41 Если (ValidatedParams.MinDistance <= 0)
43   Записывает в ValidatedParams.MinDistance значение FMath::Max(0.1, Settings->DefaultIKAimingMinDistance)
45 Если (ValidatedParams.MaxIterations == 0)
47   Записывает в ValidatedParams.MaxIterations значение FMath::Max((uint8)1, Settings->DefaultIKAimingMaxIterations)
50 Возвращает DoRun(ValidatedParams, CameraRigInfo)
```

<a id="sym-104294"></a>

## UE::Cameras::FCameraIKAim::DoRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 53 · function

```
bool UE::Cameras::FCameraIKAim::DoRun(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo)
```

AST · строки 53–110

```
55 Если (!ensureMsgf(CameraRigInfo.CameraRig, TEXT("Can't aim invalid camera rig!")))
57   Возвращает false
59 Если (!ensureMsgf(CameraRigInfo.EvaluationContext, TEXT("Can't aim camera rig '%s', it has no evalution context!"), *CameraRigInfo.CameraRig->GetPathName()))
61   Возвращает false
64 Объявляет — FCameraSystemEvaluator* CameraSystemEvaluator = Params.Evaluator;
67 Вызывает ScratchResult.VariableTable.Initialize(CameraRigInfo.CameraRig->AllocationInfo.VariableTableInfo)
70 Объявляет — FRootCameraNodeEvaluator* CameraSystemRootEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
71 Объявляет — FSingleCameraRigHierarchyBuildParams HierarchyParams;
72 Записывает в HierarchyParams.CameraRigInfo значение CameraRigInfo
73 Вызывает CameraSystemRootEvaluator->BuildSingleCameraRigHierarchy(HierarchyParams, CameraSystemHierarchy)
76 Объявляет — FAimIterationInfo IterationInfo;
77 Объявляет — double LastErrorAngle = TNumericLimits<double>::Max();
78 Объявляет — double LastErrorDistance = TNumericLimits<double>::Max();
80 Цикл с условием — while (IterationInfo.IterationIndex < Params.MaxIterations)
82   Вызывает DoRunIteration(Params, CameraRigInfo, IterationInfo)
84   Если (IterationInfo.Result == EAimResult::Failed || IterationInfo.Result == EAimResult::Aborted || IterationInfo.Result == EAimResult::Completed)
86     Выходит из ближайшего цикла или switch — break;
89   Вызывает ensure(IterationInfo.Result == EAimResult::Corrected)
92   Если (IterationInfo.ErrorAngle >= LastErrorAngle || IterationInfo.ErrorDistance >= LastErrorDistance)
94     Вызывает UE_LOGF(LogCameraSystem, Error, "Can't converge towards a solution while aiming camera rig '%ls'. Aborting.", *CameraRigInfo.CameraRig->GetPathName())
95     Записывает в IterationInfo.Result значение EAimResult::Aborted
96     Выходит из ближайшего цикла или switch — break;
99   Записывает в LastErrorAngle значение IterationInfo.ErrorAngle
100   Записывает в LastErrorDistance значение IterationInfo.ErrorDistance
101   Операция — ++IterationInfo.IterationIndex
104 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
105   Записывает в LastRunDebugInfo.DesiredTarget значение Params.TargetLocation
106   Записывает в LastRunDebugInfo.bSucceeded значение (IterationInfo.Result == EAimResult::Completed)
109 Возвращает IterationInfo.Result == EAimResult::Completed || IterationInfo.Result == EAimResult::Corrected
```

<a id="sym-104295"></a>

## UE::Cameras::FCameraIKAim::DoRunIteration

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 112 · function

```
void UE::Cameras::FCameraIKAim::DoRunIteration(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo,FAimIterationInfo & IterationInfo)
```

AST с фрагментами · строки 112–150

```
114 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
115   Объявляет — FCameraIKAimIterationDebugInfo& IterationDebugInfo = LastRunDebugInfo.Iterations.Emplace_GetRef();
119 Вызывает RunRootCameraNode(Params, CameraRigInfo)
122 Объявляет — const bool bContinueIteration = CheckTolerance(Params, CameraRigInfo, IterationInfo);
123 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
124   Записывает в IterationDebugInfo.CameraPoseLocation значение ScratchResult.CameraPose.GetLocation()
125   Записывает в IterationDebugInfo.CameraPoseRotation значение ScratchResult.CameraPose.GetRotation()
126   Записывает в IterationDebugInfo.ErrorAngle значение IterationInfo.ErrorAngle
127   Записывает в IterationDebugInfo.ErrorDistance значение IterationInfo.ErrorDistance
128   Записывает в IterationDebugInfo.bNeededSolver значение bContinueIteration
130 Если (!bContinueIteration)
132   Завершает вызов без значения
137 Объявляет — const FCameraRigJoint* FoundItem = FCameraAimingMath::FindPivotJoint(ScratchResult);
138 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
139   Записывает в IterationDebugInfo.bFoundSolver значение (FoundItem != nullptr)
141 Если (!FoundItem)
143   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't figure out how to aim camera rig '%ls'.", *CameraRigInfo.CameraRig->GetPathName())
144   Записывает в IterationInfo.Result значение EAimResult::Failed
145   Завершает вызов без значения
148 Объявляет — const FCameraRigJoint& PivotJoint(*FoundItem);
149 Вызывает AimTwoBonesCameraRig(Params, CameraRigInfo, PivotJoint.Transform, IterationInfo)
```

<a id="sym-104296"></a>

## UE::Cameras::FCameraIKAim::RunRootCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 152 · function

```
void UE::Cameras::FCameraIKAim::RunRootCameraNode(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo)
```

AST · строки 152–190

```
155 Вызывает ScratchResult.Reset()
158 Вызывает ScratchResult.VariableTable.OverrideAll(CameraRigInfo.LastResult->VariableTable, true)
162 Вызывает EvaluatorSnapshot.Reset()
164 Объявляет — FCameraNodeEvaluatorSerializeParams SerializeParams;
165 Объявляет — FMemoryWriter Writer(EvaluatorSnapshot);
166 Вызывает CameraSystemHierarchy.CallSerialize(SerializeParams, Writer)
171 Объявляет — FSingleCameraRigEvaluationParams SingleParams;
172 Записывает в SingleParams.EvaluationParams.DeltaTime значение Params.DeltaTime
173 Записывает в SingleParams.EvaluationParams.bIsFirstFrame значение Params.bIsFirstFrame
174 Записывает в SingleParams.EvaluationParams.bIsActiveCameraRig значение Params.bIsActiveCameraRig
175 Записывает в SingleParams.EvaluationParams.EvaluationType значение ECameraNodeEvaluationType::IK
176 Записывает в SingleParams.EvaluationParams.EvaluationContext значение CameraRigInfo.EvaluationContext
177 Записывает в SingleParams.EvaluationParams.Evaluator значение Params.Evaluator
178 Записывает в SingleParams.CameraRigInfo значение CameraRigInfo
180 Объявляет — FRootCameraNodeEvaluator* RootEvaluator = Params.Evaluator->GetRootNodeEvaluator();
181 Вызывает RootEvaluator->RunSingleCameraRig(SingleParams, ScratchResult)
186 Объявляет — FCameraNodeEvaluatorSerializeParams SerializeParams;
187 Объявляет — FMemoryReader Reader(EvaluatorSnapshot);
188 Вызывает CameraSystemHierarchy.CallSerialize(SerializeParams, Reader)
```

<a id="sym-104297"></a>

## UE::Cameras::FCameraIKAim::CheckTolerance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 192 · function

```
bool UE::Cameras::FCameraIKAim::CheckTolerance(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo,FAimIterationInfo & IterationInfo)
```

AST · строки 192–255

```
194 Объявляет — const FCameraPose& ResultPose = ScratchResult.CameraPose;
199 Объявляет — const double TargetDistance = ResultPose.GetTargetDistance();
200 Объявляет — const FVector3d CurrentAim(ResultPose.GetAimDir() * TargetDistance);
201 Объявляет — const FVector3d CurrentLocationToDesiredTarget(Params.TargetLocation - ResultPose.GetLocation());
202 Объявляет — const double DistanceToDesiredTarget(CurrentLocationToDesiredTarget.Length());
204 Если (TargetDistance < Params.MinDistance || DistanceToDesiredTarget < Params.MinDistance)
206   Вызывает UE_LOGF(LogCameraSystem, Warning, "Aborting aiming of camera rig '%ls': current target is %f away, minimium distance is %f", *CameraRigInfo.CameraRig->GetPathName(), TargetDistance, Params.MinDistance)
208   Записывает в IterationInfo.Result значение EAimResult::Aborted
209   Возвращает false
233 Объявляет — const double OrthLength = FVector3d::CrossProduct(CurrentAim, CurrentLocationToDesiredTarget).Length();
234 Объявляет — const double SinAngle = OrthLength / (TargetDistance * DistanceToDesiredTarget);
236 Объявляет — const double ErrorAngle = FMath::RadiansToDegrees(FMath::Asin(SinAngle));
237 Записывает в IterationInfo.ErrorAngle значение ErrorAngle
239 Объявляет — const double ErrorDistance = OrthLength / TargetDistance;
240 Записывает в IterationInfo.ErrorDistance значение ErrorDistance
242 Если (ErrorAngle <= Params.AngleTolerance)
244   Записывает в IterationInfo.Result значение EAimResult::Completed
245   Возвращает false
248 Если (ErrorDistance <= Params.DistanceTolerance)
250   Записывает в IterationInfo.Result значение EAimResult::Completed
251   Возвращает false
254 Возвращает true
```

<a id="sym-104298"></a>

## UE::Cameras::FCameraIKAim::AimTwoBonesCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 257 · function

```
void UE::Cameras::FCameraIKAim::AimTwoBonesCameraRig(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo,const FTransform3d & PivotTransform,FAimIterationInfo & IterationInfo)
```

AST · строки 257–305

```
259 Объявляет — FRotator3d Correction;
260 Объявляет — const bool bGotCorrection = FCameraAimingMath::ComputeTwoBonesCorrection( ScratchResult.CameraPose, PivotTransform.GetLocation(), Params.TargetLocation, Correction);
262 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
263   Объявляет — FCameraIKAimIterationDebugInfo& IterationDebugInfo = LastRunDebugInfo.Iterations.Last();
264   Записывает в IterationDebugInfo.PivotJointLocation значение PivotTransform.GetLocation()
265   Записывает в IterationDebugInfo.bSolvingSuccess значение bGotCorrection
267 Если (!bGotCorrection)
269   Записывает в IterationInfo.Result значение EAimResult::Failed
270   Завершает вызов без значения
273 Объявляет — FCameraOperationParams OperationParams;
274 Записывает в OperationParams.Evaluator значение Params.Evaluator
275 Записывает в OperationParams.EvaluationContext значение CameraRigInfo.EvaluationContext
277 Объявляет — FYawPitchCameraOperation Operation;
278 Записывает в Operation.Yaw значение FConsumableDouble::Delta(Correction.Yaw)
279 Записывает в Operation.Pitch значение FConsumableDouble::Delta(Correction.Pitch)
281 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
282   Записывает в IterationDebugInfo.YawPitchCorrection значение FVector2d(Correction.Yaw, Correction.Pitch)
285 Вызывает CameraSystemHierarchy.ForEachEvaluator(TEXT("ActiveCameraRig"), ECameraNodeEvaluatorFlags::SupportsOperations, [&OperationParams, &Operation](FCameraNodeEvaluator* Evaluator) { Evaluator->ExecuteOperation(OperationParams, Operation); })
291 Если (Operation.Yaw.HasValue() || Operation.Pitch.HasValue())
293   Вызывает UE_LOGF(LogCameraSystem, Warning, "Aborting aiming of camera rig '%ls': not all corrections were consumed by the camera nodes.", *CameraRigInfo.CameraRig->GetPathName())
296   Записывает в IterationInfo.Result значение EAimResult::Aborted
298 Иначе
300   Записывает в IterationInfo.Result значение EAimResult::Corrected
302 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
303   Записывает в IterationDebugInfo.bSolvingSuccess значение (IterationInfo.Result == EAimResult::Corrected)
```

<a id="sym-104299"></a>

## UE::Cameras::FCameraIKAim::AimTwoBonesCameraRig::__anonfd896d3e0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 287 · function

```
UE::Cameras::FCameraIKAim::AimTwoBonesCameraRig::__anonfd896d3e0102(FCameraNodeEvaluator* Evaluator)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [&OperationParams, &Operation]
288 Вызывает Evaluator->ExecuteOperation(OperationParams, Operation)
```

<a id="sym-104300"></a>

## UE::Cameras::FCameraIKAim::GetLastRunDebugInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 309 · function

```
void UE::Cameras::FCameraIKAim::GetLastRunDebugInfo(FCameraIKAimDebugInfo & OutDebugInfo) const
```

Выполняет присваивание OutDebugInfo из LastRunDebugInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в OutDebugInfo значение LastRunDebugInfo
```

<a id="sym-104301"></a>

## UE::Cameras::FCameraIKAimDebugInfo::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 314 · function

```
void UE::Cameras::FCameraIKAimDebugInfo::DebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer) const
```

AST · строки 314–390

```
316 Вызывает Renderer.AddText(TEXT("IK aiming "))
317 Если (bSucceeded)
319   Вызывает Renderer.AddText(TEXT("{cam_good}succeeded"))
321 Иначе
323   Вызывает Renderer.AddText(TEXT("{cam_error}failed"))
325 Вызывает Renderer.AddText(TEXT("{cam_default} in %d iterations\n"), Iterations.Num())
327 Объявляет — UFont* SmallFont = GEngine->GetSmallFont();
328 Вызывает Renderer.DrawPoint(DesiredTarget, 2.f, FLinearColor::Yellow, 2.f)
330 Вызывает Renderer.AddIndent()
332 Объявляет — int32 IterationIndex = 0;
333 Объявляет — const FVector2d TextOffset(-20, -20);
334 Перебор — for (const FCameraIKAimIterationDebugInfo& IterationDebugInfo : Iterations)
336   Объявляет — const bool bDirectionIsNormalized = true;
337   Объявляет — const FVector3d TargetDir = FVector3d::ForwardVector;
338   Объявляет — FRay3d DirectionRay( IterationDebugInfo.CameraPoseLocation, IterationDebugInfo.CameraPoseRotation.RotateVector(TargetDir), bDirectionIsNormalized);
342   Объявляет — const FLinearColor IterationColor = LerpLinearColorUsingHSV( FLinearColor::Yellow, FLinearColor::Red, IterationIndex, Iterations.Num());
345   Вызывает Renderer.DrawLine( IterationDebugInfo.CameraPoseLocation, DirectionRay.PointAt(1000.0), IterationColor)
349   Вызывает Renderer.DrawTextView( IterationDebugInfo.CameraPoseLocation, TextOffset, FString::Format(TEXT("Iteration {0}"), { IterationIndex + 1 }), IterationColor, SmallFont)
356   Вызывает Renderer.AddText( TEXT("%d : error angle %.2fdeg, error distance %.1fcm, "), IterationIndex + 1, IterationDebugInfo.ErrorAngle, IterationDebugInfo.ErrorDistance)
361   Операция — ++IterationIndex
363   Если (!IterationDebugInfo.bNeededSolver)
365     Вызывает Renderer.AddText(TEXT(" {cam_good}reached tolerance{cam_default}\n"))
366     Переходит к следующей итерации — continue;
368   Если (!IterationDebugInfo.bFoundSolver)
370     Вызывает Renderer.AddText(TEXT(" {cam_error}couldn't find solver{cam_default}\n"))
371     Переходит к следующей итерации — continue;
374   Вызывает Renderer.AddText(TEXT(" pivot %s"), *IterationDebugInfo.PivotJointLocation.ToString())
375   Вызывает Renderer.AddText( TEXT(" correction Yaw=%.1f Pitch=%.1f"), IterationDebugInfo.YawPitchCorrection.X, IterationDebugInfo.YawPitchCorrection.Y)
380   Если (!IterationDebugInfo.bSolvingSuccess)
382     Вызывает Renderer.AddText(TEXT(", {cam_error}couldn't compute correction{cam_default}\n"))
383     Переходит к следующей итерации — continue;
386   Вызывает Renderer.NewLine()
389 Вызывает Renderer.RemoveIndent()
```

<a id="sym-104302"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 392 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraIKAimIterationDebugInfo & IterationDebugInfo)
```

Границы Ctags · строки 392–407

```
394 Операция — Ar << IterationDebugInfo.CameraPoseLocation
395 Операция — Ar << IterationDebugInfo.CameraPoseRotation
396 Операция — Ar << IterationDebugInfo.ErrorAngle
397 Операция — Ar << IterationDebugInfo.ErrorDistance
399 Операция — Ar << IterationDebugInfo.PivotJointLocation
400 Операция — Ar << IterationDebugInfo.YawPitchCorrection
402 Операция — Ar << IterationDebugInfo.bNeededSolver
403 Операция — Ar << IterationDebugInfo.bFoundSolver
404 Операция — Ar << IterationDebugInfo.bSolvingSuccess
406 Возвращает Ar
```

<a id="sym-104303"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraIKAim.cpp, строка 409 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraIKAimDebugInfo & DebugInfo)
```

Границы Ctags · строки 409–416

```
411 Операция — Ar << DebugInfo.Iterations
412 Операция — Ar << DebugInfo.DesiredTarget
413 Операция — Ar << DebugInfo.bSucceeded
415 Возвращает Ar
```

<a id="sym-104304"></a>

## UCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 10 · function

```
void UCameraNode::PostLoad()
```

AST · строки 10–25

```
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14   Если (GraphNodePosX_DEPRECATED != 0 || GraphNodePosY_DEPRECATED != 0)
16     Записывает в GraphNodePos значение FIntVector2(GraphNodePosX_DEPRECATED, GraphNodePosY_DEPRECATED)
18     Записывает в GraphNodePosX_DEPRECATED значение 0
19     Записывает в GraphNodePosY_DEPRECATED значение 0
24 Вызывает Super::PostLoad()
```

<a id="sym-104305"></a>

## UCameraNode::GetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 27 · function

```
FCameraNodeChildrenView UCameraNode::GetChildren()
```

AST · строки 27–61

```
29 Если (EnumHasAnyFlags(PrivateFlags, ECameraNodeFlags::CustomGetChildren))
31   Возвращает OnGetChildren()
34 Объявляет — const UClass* ThisClass = GetClass();
35 Объявляет — FCameraNodeChildrenView ChildrenView;
36 Цикл — for (TFieldIterator<FProperty> PropertyIt(ThisClass); PropertyIt; ++PropertyIt)
38   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(*PropertyIt))
40     Если (ObjectProperty->PropertyClass->IsChildOf<UCameraNode>())
42       Объявляет — UObject* Child = ObjectProperty->GetObjectPropertyValue_InContainer(this);
43       Вызывает ChildrenView.Add(CastChecked<UCameraNode>(Child, ECastCheckedType::NullAllowed))
46   Иначе
46     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(*PropertyIt))
48       Объявляет — FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner);
49       Если (InnerObjectProperty && InnerObjectProperty->PropertyClass->IsChildOf<UCameraNode>())
51         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(this));
52         Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
54           Объявляет — UObject* Child = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index));
55           Вызывает ChildrenView.Add(CastChecked<UCameraNode>(Child, ECastCheckedType::NullAllowed))
60 Возвращает ChildrenView
```

<a id="sym-104306"></a>

## UCameraNode::PreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 63 · function

```
void UCameraNode::PreBuild(FCameraBuildContext & BuildContext)
```

Передаёт управление OnPreBuild с аргументами BuildContext. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает OnPreBuild(BuildContext)
```

<a id="sym-104307"></a>

## UCameraNode::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 68 · function

```
void UCameraNode::Build(FCameraObjectBuildContext & BuildContext)
```

Передаёт управление OnBuild с аргументами BuildContext. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает OnBuild(BuildContext)
```

<a id="sym-104308"></a>

## UCameraNode::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 73 · function

```
FCameraNodeEvaluatorPtr UCameraNode::BuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 73–79

```
75 Объявляет — using namespace UE::Cameras;
76 Объявляет — FCameraNodeEvaluator* NewEvaluator = OnBuildEvaluator(Builder);
77 Вызывает NewEvaluator->SetPrivateCameraNode(this)
78 Возвращает NewEvaluator
```

<a id="sym-104309"></a>

## UCameraNode::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 83 · function

```
void UCameraNode::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 83–87

```
85 Записывает в NodePosX значение GraphNodePos.X
86 Записывает в NodePosY значение GraphNodePos.Y
```

<a id="sym-104310"></a>

## UCameraNode::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 89 · function

```
void UCameraNode::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 89–95

```
91 Вызывает Modify(bMarkDirty)
93 Записывает в GraphNodePos.X значение NodePosX
94 Записывает в GraphNodePos.Y значение NodePosY
```

<a id="sym-104311"></a>

## UCameraNode::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 97 · function

```
const FString & UCameraNode::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 97–100

```
99 Возвращает GraphNodeComment
```

<a id="sym-104312"></a>

## UCameraNode::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNode.cpp, строка 102 · function

```
void UCameraNode::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 102–107

```
104 Вызывает Modify()
106 Записывает в GraphNodeComment значение NewComment
```

<a id="sym-104313"></a>

## UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 14 · function

```
UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI(FCameraNodeEvaluator)
```

Границы Ctags · строки 14–19

```
18 Пустое тело функции.
```

<a id="sym-104314"></a>

## UE::Cameras::FCameraNodeEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 21 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::Reset()
```

AST · строки 21–33

```
23 Вызывает CameraPose.Reset()
24 Вызывает CameraRigJoints.Reset()
25 Вызывает PostProcessSettings.Reset()
27 Записывает в bIsCameraCut значение false
28 Записывает в bIsValid значение false
30 Ветка препроцессора — #if WITH_EDITOR || UE_GAMEPLAY_CAMERAS_DEBUG
31   Вызывает CameraPoseLocationTrail.Reset()
```

<a id="sym-104315"></a>

## UE::Cameras::FCameraNodeEvaluationResult::ResetFrameFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 35 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::ResetFrameFlags()
```

AST · строки 35–40

```
37 Вызывает CameraPose.ClearAllChangedFlags()
38 Вызывает VariableTable.ClearAllWrittenThisFrameFlags()
39 Вызывает ContextDataTable.ClearAllWrittenThisFrameFlags()
```

<a id="sym-104316"></a>

## UE::Cameras::FCameraNodeEvaluationResult::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 42 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::OverrideAll(const FCameraNodeEvaluationResult & OtherResult,bool bIncludePrivateValues)
```

AST · строки 42–51

```
44 Вызывает CameraPose.OverrideAll(OtherResult.CameraPose)
45 Вызывает VariableTable.OverrideAll(OtherResult.VariableTable, bIncludePrivateValues)
46 Вызывает ContextDataTable.OverrideAll(OtherResult.ContextDataTable)
47 Вызывает CameraRigJoints.OverrideAll(OtherResult.CameraRigJoints)
48 Вызывает PostProcessSettings.OverrideAll(OtherResult.PostProcessSettings)
49 Записывает в bIsCameraCut значение OtherResult.bIsCameraCut
50 Записывает в bIsValid значение OtherResult.bIsValid
```

<a id="sym-104317"></a>

## UE::Cameras::FCameraNodeEvaluationResult::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 53 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::LerpAll(const FCameraNodeEvaluationResult & ToResult,float BlendFactor,bool bIncludePrivateValues)
```

AST · строки 53–74

```
56 Вызывает CameraPose.LerpAll(ToResult.CameraPose, BlendFactor)
57 Вызывает VariableTable.LerpAll(ToResult.VariableTable, BlendFactor, bIncludePrivateValues)
60 Вызывает CameraRigJoints.LerpAll(ToResult.CameraRigJoints, BlendFactor)
63 Вызывает PostProcessSettings.LerpAll(ToResult.PostProcessSettings, BlendFactor)
67 Если (BlendFactor > 0.f && ToResult.bIsCameraCut)
69   Записывает в bIsCameraCut значение true
73 Записывает в bIsValid значение (bIsValid && ToResult.bIsValid)
```

<a id="sym-104318"></a>

## UE::Cameras::FCameraNodeEvaluationResult::GetViewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 76 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::GetViewInfo(FMinimalViewInfo & OutViewInfo) const
```

AST · строки 76–85

```
79 Вызывает CameraPose.GetViewInfo(OutViewInfo)
81 Записывает в OutViewInfo.PostProcessSettings значение PostProcessSettings.Get()
82 Записывает в OutViewInfo.PostProcessBlendWeight значение 1.f
84 Вызывает CameraPose.ApplyPhysicalCameraSettings(OutViewInfo.PostProcessSettings, false)
```

<a id="sym-104319"></a>

## UE::Cameras::FCameraNodeEvaluationResult::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 87 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::Serialize(FArchive & Ar)
```

AST · строки 87–95

```
89 Вызывает CameraPose.SerializeWithFlags(Ar)
90 Вызывает VariableTable.Serialize(Ar)
91 Вызывает CameraRigJoints.Serialize(Ar)
92 Вызывает PostProcessSettings.Serialize(Ar)
93 Операция — Ar << bIsCameraCut
94 Операция — Ar << bIsValid
```

<a id="sym-104320"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 97 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление ContextDataTable.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ContextDataTable.AddReferencedObjects(Collector)
```

<a id="sym-104321"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 104 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded()
```

AST · строки 104–107

```
106 Вызывает AddCameraPoseTrailPointIfNeeded(CameraPose.GetLocation())
```

<a id="sym-104322"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 109 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded(const FVector3d & Point)
```

AST · строки 109–115

```
111 Если (CameraPoseLocationTrail.IsEmpty() || !CameraPoseLocationTrail.Last().Equals(Point))
113   Вызывает CameraPoseLocationTrail.Add(Point)
```

<a id="sym-104323"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AppendCameraPoseLocationTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 117 · function

```
void UE::Cameras::FCameraNodeEvaluationResult::AppendCameraPoseLocationTrail(const FCameraNodeEvaluationResult & InResult)
```

AST · строки 117–121

```
119 Вызывает ensure(this != &InResult)
120 Вызывает CameraPoseLocationTrail.Append(InResult.CameraPoseLocationTrail)
```

<a id="sym-104324"></a>

## UE::Cameras::FCameraNodeEvaluationResult::GetCameraPoseLocationTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 123 · function

```
TConstArrayView<FVector3d> UE::Cameras::FCameraNodeEvaluationResult::GetCameraPoseLocationTrail() const
```

AST · строки 123–126

```
125 Возвращает CameraPoseLocationTrail
```

<a id="sym-104325"></a>

## UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 130 · function

```
FCameraNodeEvaluator * UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluator(const UCameraNode * InNode) const
```

AST · строки 130–139

```
132 Если (InNode)
134   Объявляет — FCameraNodeEvaluator* NewEvaluator = InNode->BuildEvaluator(Builder);
135   Вызывает NewEvaluator->Build(*this)
136   Возвращает NewEvaluator
138 Возвращает nullptr
```

<a id="sym-104326"></a>

## UE::Cameras::FCameraNodeEvaluator::SetPrivateCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 141 · function

```
void UE::Cameras::FCameraNodeEvaluator::SetPrivateCameraNode(TObjectPtr<const UCameraNode> InCameraNode)
```

Выполняет присваивание PrivateCameraNode из InCameraNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в PrivateCameraNode значение InCameraNode
```

<a id="sym-104327"></a>

## UE::Cameras::FCameraNodeEvaluator::AddNodeEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 146 · function

```
void UE::Cameras::FCameraNodeEvaluator::AddNodeEvaluatorFlags(ECameraNodeEvaluatorFlags InFlags)
```

AST · строки 146–149

```
148 Обновляет PrivateFlags операцией |= с InFlags
```

<a id="sym-104328"></a>

## UE::Cameras::FCameraNodeEvaluator::SetNodeEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 151 · function

```
void UE::Cameras::FCameraNodeEvaluator::SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags InFlags)
```

Выполняет присваивание PrivateFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в PrivateFlags значение InFlags
```

<a id="sym-104329"></a>

## UE::Cameras::FCameraNodeEvaluator::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 156 · function

```
void UE::Cameras::FCameraNodeEvaluator::Build(const FCameraNodeEvaluatorBuildParams & Params)
```

Передаёт управление OnBuild с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает OnBuild(Params)
```

<a id="sym-104330"></a>

## UE::Cameras::FCameraNodeEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 161 · function

```
void UE::Cameras::FCameraNodeEvaluator::Initialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 161–177

```
163 Если (Params.Hierarchy)
165   Вызывает Params.Hierarchy->AddEvaluator(this)
168 Вызывает OnInitialize(Params, OutResult)
170 Перебор — for (FCameraNodeEvaluator* Child : GetChildren())
172   Если (Child)
174     Вызывает Child->Initialize(Params, OutResult)
```

<a id="sym-104331"></a>

## UE::Cameras::FCameraNodeEvaluator::Teardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 179 · function

```
void UE::Cameras::FCameraNodeEvaluator::Teardown(const FCameraNodeEvaluatorTeardownParams & Params)
```

AST · строки 179–190

```
181 Вызывает OnTeardown(Params)
183 Перебор — for (FCameraNodeEvaluator* Child : GetChildren())
185   Если (Child)
187     Вызывает Child->Teardown(Params)
```

<a id="sym-104332"></a>

## UE::Cameras::FCameraNodeEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 192 · function

```
void UE::Cameras::FCameraNodeEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 192–208

```
194 Если (PrivateCameraNode)
196   Вызывает Collector.AddReferencedObject(PrivateCameraNode)
199 Вызывает OnAddReferencedObjects(Collector)
201 Перебор — for (FCameraNodeEvaluator* Child : GetChildren())
203   Если (Child)
205     Вызывает Child->AddReferencedObjects(Collector)
```

<a id="sym-104333"></a>

## UE::Cameras::FCameraNodeEvaluator::GetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 210 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraNodeEvaluator::GetChildren()
```

Возвращает результат OnGetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает OnGetChildren()
```

<a id="sym-104334"></a>

## UE::Cameras::FCameraNodeEvaluator::UpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 215 · function

```
void UE::Cameras::FCameraNodeEvaluator::UpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 215–221

```
217 Если (!PrivateCameraNode || PrivateCameraNode->bIsEnabled)
219   Вызывает OnUpdateParameters(Params, OutResult)
```

<a id="sym-104335"></a>

## UE::Cameras::FCameraNodeEvaluator::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 223 · function

```
void UE::Cameras::FCameraNodeEvaluator::Run(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 223–236

```
225 Если (!PrivateCameraNode || PrivateCameraNode->bIsEnabled)
227   Вызывает OnRun(Params, OutResult)
229   Ветка препроцессора — #if WITH_EDITOR || UE_GAMEPLAY_CAMERAS_DEBUG
230     Если (bAutoCameraPoseMovementTrail)
232       Вызывает OutResult.AddCameraPoseTrailPointIfNeeded()
```

<a id="sym-104336"></a>

## UE::Cameras::FCameraNodeEvaluator::ExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 238 · function

```
void UE::Cameras::FCameraNodeEvaluator::ExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 238–244

```
240 Если (!PrivateCameraNode || PrivateCameraNode->bIsEnabled)
242   Вызывает OnExecuteOperation(Params, Operation)
```

<a id="sym-104337"></a>

## UE::Cameras::FCameraNodeEvaluator::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 246 · function

```
void UE::Cameras::FCameraNodeEvaluator::Serialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

Передаёт управление OnSerialize с аргументами Params, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает OnSerialize(Params, Ar)
```

<a id="sym-104338"></a>

## UE::Cameras::FCameraNodeEvaluator::DrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 253 · function

```
void UE::Cameras::FCameraNodeEvaluator::DrawEditorPreview(const FCameraEditorPreviewDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 253–265

```
255 Вызывает OnDrawEditorPreview(Params, Renderer)
257 Объявляет — FCameraNodeEvaluatorChildrenView ChildrenView(GetChildren());
258 Перебор — for (FCameraNodeEvaluator* Child : ChildrenView)
260   Если (Child)
262     Вызывает Child->DrawEditorPreview(Params, Renderer)
```

<a id="sym-104339"></a>

## UE::Cameras::FCameraNodeEvaluator::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 271 · function

```
void UE::Cameras::FCameraNodeEvaluator::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 271–306

```
274 Вызывает Builder.StartChildDebugBlock<FCameraNodeEvaluatorDebugBlock>(PrivateCameraNode)
277 Объявляет — const int32 PreviousLevel = Builder.GetHierarchyLevel();
278 Вызывает OnBuildDebugBlocks(Params, Builder)
279 Если (!ensureMsgf( PreviousLevel == Builder.GetHierarchyLevel(), TEXT("Node evaluator added new children debug blocks but forgot to end them!")))
283   Объявляет — const int32 LevelsToEnd = Builder.GetHierarchyLevel() - PreviousLevel;
284   Цикл — for (int32 Index = 0; Index < LevelsToEnd; ++Index)
286     Вызывает Builder.EndChildDebugBlock()
291 Объявляет — ECameraDebugBlockBuildVisitFlags VisitFlags = Builder.GetVisitFlags();
292 Вызывает Builder.ResetVisitFlags()
293 Если (!EnumHasAnyFlags(VisitFlags, ECameraDebugBlockBuildVisitFlags::SkipChildren))
295   Объявляет — FCameraNodeEvaluatorChildrenView ChildrenView(GetChildren());
296   Перебор — for (FCameraNodeEvaluator* Child : ChildrenView)
298     Если (Child)
300       Вызывает Child->BuildDebugBlocks(Params, Builder)
305 Вызывает Builder.EndChildDebugBlock()
```

<a id="sym-104340"></a>

## UE::Cameras::FCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluator.cpp, строка 308 · function

```
void UE::Cameras::FCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 308–310

```
309 Пустое тело функции.
```

<a id="sym-104341"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 8 · function

```
UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-104342"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 12 · function

```
UE::Cameras::FCameraNodeEvaluatorHierarchy::FCameraNodeEvaluatorHierarchy(FCameraNodeEvaluator * InRootEvaluator)
```

Передаёт управление Build с аргументами InRootEvaluator. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Build(InRootEvaluator)
```

<a id="sym-104343"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 17 · function

```
TArrayView<FCameraNodeEvaluator * const> UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy() const
```

AST · строки 17–20

```
19 Возвращает FlattenedHierarchy
```

<a id="sym-104344"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 22 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::GetFlattenedHierarchy(ECameraNodeEvaluatorFlags FilterFlags,TArray<FCameraNodeEvaluator * > OutEvaluators) const
```

AST · строки 22–31

```
24 Перебор — for (FCameraNodeEvaluator* Evaluator : FlattenedHierarchy)
26   Если (EnumHasAllFlags(Evaluator->GetNodeEvaluatorFlags(), FilterFlags))
28     Вызывает OutEvaluators.Add(Evaluator)
```

<a id="sym-104345"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 33 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::Build(FCameraNodeEvaluator * InRootEvaluator)
```

AST · строки 33–38

```
35 Вызывает Reset()
37 Вызывает Append(InRootEvaluator)
```

<a id="sym-104346"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::Append

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 40 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::Append(FCameraNodeEvaluator * InRootEvaluator)
```

AST · строки 40–63

```
42 Если (!InRootEvaluator)
44   Завершает вызов без значения
47 Объявляет — TArray<FCameraNodeEvaluator*> EvaluatorStack;
48 Вызывает EvaluatorStack.Add(InRootEvaluator)
49 Цикл с условием — while (!EvaluatorStack.IsEmpty())
51   Объявляет — FCameraNodeEvaluator* TopEvaluator = EvaluatorStack.Pop();
52   Вызывает FlattenedHierarchy.Add(TopEvaluator)
54   Объявляет — FCameraNodeEvaluatorChildrenView TopEvaluatorChildren(TopEvaluator->GetChildren());
55   Перебор — for (FCameraNodeEvaluator* ChildEvaluator : ReverseIterate(TopEvaluatorChildren))
57     Если (ChildEvaluator)
59       Вызывает EvaluatorStack.Add(ChildEvaluator)
```

<a id="sym-104347"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::AppendTagged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 65 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::AppendTagged(const FName TaggedRangeName,FCameraNodeEvaluator * InRootEvaluator)
```

AST · строки 65–71

```
67 Объявляет — FTaggedRange& NewRange = TaggedRanges.Add(TaggedRangeName);
68 Записывает в NewRange.StartIndex значение FlattenedHierarchy.Num()
69 Вызывает Append(InRootEvaluator)
70 Записывает в NewRange.EndIndex значение FlattenedHierarchy.Num()
```

<a id="sym-104348"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::AddEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 73 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::AddEvaluator(FCameraNodeEvaluator * Evaluator)
```

AST · строки 73–79

```
75 Если (Evaluator)
77   Вызывает FlattenedHierarchy.Add(Evaluator)
```

<a id="sym-104349"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 81 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::Reset()
```

Передаёт управление FlattenedHierarchy.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FlattenedHierarchy.Reset()
```

<a id="sym-104350"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 86 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::CallUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 86–93

```
88 Вызывает ForEachEvaluator(ECameraNodeEvaluatorFlags::NeedsParameterUpdate, [&Params, &OutResult](FCameraNodeEvaluator* Evaluator) { Evaluator->UpdateParameters(Params, OutResult); })
```

<a id="sym-104351"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallUpdateParameters::__anonaeb50bab0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 90 · function

```
UE::Cameras::FCameraNodeEvaluatorHierarchy::CallUpdateParameters::__anonaeb50bab0102(FCameraNodeEvaluator* Evaluator)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&Params, &OutResult]
91 Вызывает Evaluator->UpdateParameters(Params, OutResult)
```

<a id="sym-104352"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 95 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::CallExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 95–102

```
97 Вызывает ForEachEvaluator(ECameraNodeEvaluatorFlags::SupportsOperations, [&Params, &Operation](FCameraNodeEvaluator* Evaluator) { Evaluator->ExecuteOperation(Params, Operation); })
```

<a id="sym-104353"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallExecuteOperation::__anonaeb50bab0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 99 · function

```
UE::Cameras::FCameraNodeEvaluatorHierarchy::CallExecuteOperation::__anonaeb50bab0202(FCameraNodeEvaluator* Evaluator)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&Params, &Operation]
100 Вызывает Evaluator->ExecuteOperation(Params, Operation)
```

<a id="sym-104354"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 104 · function

```
void UE::Cameras::FCameraNodeEvaluatorHierarchy::CallSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 104–111

```
106 Вызывает ForEachEvaluator(ECameraNodeEvaluatorFlags::NeedsSerialize, [&Params, &Ar](FCameraNodeEvaluator* Evaluator) { Evaluator->Serialize(Params, Ar); })
```

<a id="sym-104355"></a>

## UE::Cameras::FCameraNodeEvaluatorHierarchy::CallSerialize::__anonaeb50bab0302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorHierarchy.cpp, строка 108 · function

```
UE::Cameras::FCameraNodeEvaluatorHierarchy::CallSerialize::__anonaeb50bab0302(FCameraNodeEvaluator* Evaluator)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&Params, &Ar]
109 Вызывает Evaluator->Serialize(Params, Ar)
```

<a id="sym-104356"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluatorTree

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorStorage.cpp, строка 11 · function

```
FCameraNodeEvaluatorPtr UE::Cameras::FCameraNodeEvaluatorStorage::BuildEvaluatorTree(const FCameraNodeEvaluatorTreeBuildParams & Params)
```

AST · строки 11–29

```
13 Если (Params.AllocationInfo)
15   Объявляет — const uint16 NewCapacity = Params.AllocationInfo->TotalSizeof;
16   Объявляет — const uint16 NewAlignment = Params.AllocationInfo->MaxAlignof;
17   Если (NewCapacity > 0 && NewAlignment > 0)
19     Вызывает Super::AllocatePage(NewCapacity, NewAlignment)
23 Объявляет — FCameraNodeEvaluatorBuilder Builder(*this);
24 Объявляет — FCameraNodeEvaluatorBuildParams BuildParams(Builder);
26 Объявляет — FCameraNodeEvaluatorPtr RootEvaluator = BuildParams.BuildEvaluator(Params.RootCameraNode);
28 Возвращает RootEvaluator
```

<a id="sym-104357"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorStorage.cpp, строка 31 · function

```
void UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree(bool bFreeAllocations)
```

Передаёт управление Super::DestroyObjects с аргументами bFreeAllocations. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Super::DestroyObjects(bFreeAllocations)
```

<a id="sym-104358"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorStorage.cpp, строка 36 · function

```
void UE::Cameras::FCameraNodeEvaluatorStorage::DestroyEvaluatorTree(FCameraNodeEvaluator * InRootEvaluator,bool bResetMemory)
```

AST · строки 36–67

```
38 Если (!InRootEvaluator)
40   Завершает вызов без значения
43 Объявляет — const FCameraObjectTypeRegistry& TypeRegistry = FCameraObjectTypeRegistry::Get();
45 Объявляет — TArray<FCameraNodeEvaluator*> Stack;
46 Вызывает Stack.Add(InRootEvaluator)
47 Цикл с условием — while (Stack.Num() > 0)
49   Объявляет — FCameraNodeEvaluator* Evaluator = Stack.Pop(EAllowShrinking::No);
50   Объявляет — FCameraNodeEvaluatorChildrenView Children(Evaluator->GetChildren());
51   Перебор — for (FCameraNodeEvaluator* Child : ReverseIterate(Children))
53     Если (Child)
55       Вызывает Stack.Add(Child)
59   Объявляет — const FCameraObjectTypeID TypeID = Evaluator->GetTypeID();
60   Объявляет — const FCameraObjectTypeInfo* TypeInfo = TypeRegistry.GetTypeInfo(TypeID);
62   Если (ensure(TypeInfo))
64     Вызывает Super::DestroyObject(Evaluator, bResetMemory ? TypeInfo->Sizeof : 0)
```

<a id="sym-104359"></a>

## UE::Cameras::FCameraNodeEvaluatorStorage::GetAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeEvaluatorStorage.cpp, строка 69 · function

```
void UE::Cameras::FCameraNodeEvaluatorStorage::GetAllocationInfo(FCameraNodeEvaluatorAllocationInfo & OutAllocationInfo)
```

AST · строки 69–77

```
71 Объявляет — uint32 TotalUsed;
72 Объявляет — uint32 FirstAlignment;
73 Вызывает Super::GetAllocationInfo(TotalUsed, FirstAlignment)
75 Записывает в OutAllocationInfo.TotalSizeof значение TotalUsed
76 Записывает в OutAllocationInfo.MaxAlignof значение FirstAlignment
```

<a id="sym-104360"></a>

## UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 10 · function

```
UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-104361"></a>

## UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 14 · function

```
UE::Cameras::FCameraNodeHierarchy::FCameraNodeHierarchy(UBaseCameraObject * InCameraObject)
```

Передаёт управление Build с аргументами InCameraObject. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Build(InCameraObject)
```

<a id="sym-104362"></a>

## UE::Cameras::FCameraNodeHierarchy::GetFlattenedHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 19 · function

```
TArrayView<UCameraNode * const> UE::Cameras::FCameraNodeHierarchy::GetFlattenedHierarchy() const
```

AST · строки 19–22

```
21 Возвращает FlattenedHierarchy
```

<a id="sym-104363"></a>

## UE::Cameras::FCameraNodeHierarchy::Num

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 24 · function

```
int32 UE::Cameras::FCameraNodeHierarchy::Num() const
```

Возвращает результат FlattenedHierarchy.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FlattenedHierarchy.Num()
```

<a id="sym-104364"></a>

## UE::Cameras::FCameraNodeHierarchy::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 29 · function

```
void UE::Cameras::FCameraNodeHierarchy::Build(UBaseCameraObject * InCameraObject)
```

AST · строки 29–32

```
31 Вызывает Build(InCameraObject ? InCameraObject->GetRootNode() : nullptr)
```

<a id="sym-104365"></a>

## UE::Cameras::FCameraNodeHierarchy::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 34 · function

```
void UE::Cameras::FCameraNodeHierarchy::Build(UCameraNode * InRootCameraNode)
```

AST · строки 34–59

```
36 Вызывает Reset()
38 Если (!InRootCameraNode)
40   Завершает вызов без значения
43 Объявляет — TArray<UCameraNode*> NodeStack;
44 Вызывает NodeStack.Add(InRootCameraNode)
45 Цикл с условием — while (!NodeStack.IsEmpty())
47   Объявляет — UCameraNode* CurrentNode = NodeStack.Pop();
48   Вызывает FlattenedHierarchy.Add(CurrentNode)
50   Объявляет — FCameraNodeChildrenView CurrentChildren = CurrentNode->GetChildren();
51   Перебор — for (UCameraNode* ChildNode : ReverseIterate(CurrentChildren))
53     Если (ChildNode)
55       Вызывает NodeStack.Add(ChildNode)
```

<a id="sym-104366"></a>

## UE::Cameras::FCameraNodeHierarchy::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 61 · function

```
void UE::Cameras::FCameraNodeHierarchy::Reset()
```

Передаёт управление FlattenedHierarchy.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает FlattenedHierarchy.Reset()
```

<a id="sym-104367"></a>

## UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 68 · function

```
bool UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects(TArrayView<UObject * const> ConnectableObjects,TSet<UObject * > & OutMissingObjects)
```

AST · строки 68–72

```
70 Объявляет — TSet<UObject*> ConnectableObjectsSet(ConnectableObjects);
71 Возвращает FindMissingConnectableObjects(ConnectableObjectsSet, OutMissingObjects)
```

<a id="sym-104368"></a>

## UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraNodeHierarchy.cpp, строка 74 · function

```
bool UE::Cameras::FCameraNodeHierarchy::FindMissingConnectableObjects(const TSet<UObject * > ConnectableObjectsSet,TSet<UObject * > & OutMissingObjects)
```

AST · строки 74–79

```
76 Объявляет — TSet<UObject*> FlattenedHierarchySet(MakeArrayView((UObject**)FlattenedHierarchy.GetData(), FlattenedHierarchy.Num()));
77 Записывает в OutMissingObjects значение FlattenedHierarchySet.Difference(ConnectableObjectsSet)
78 Возвращает !OutMissingObjects.IsEmpty()
```

<a id="sym-104369"></a>

## UCameraObjectInterfaceParameterBase::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 11 · function

```
void UCameraObjectInterfaceParameterBase::PostLoad()
```

AST · строки 11–19

```
13 Если (!Guid.IsValid())
15   Записывает в Guid значение FGuid::NewGuid()
18 Вызывает Super::PostLoad()
```

<a id="sym-104370"></a>

## UCameraObjectInterfaceParameterBase::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 21 · function

```
void UCameraObjectInterfaceParameterBase::PostInitProperties()
```

AST · строки 21–30

```
23 Вызывает Super::PostInitProperties()
25 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_WasLoaded) && !Guid.IsValid())
28   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104371"></a>

## UCameraObjectInterfaceParameterBase::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 32 · function

```
void UCameraObjectInterfaceParameterBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 32–40

```
34 Вызывает Super::PostDuplicate(DuplicateMode)
36 Если (DuplicateMode == EDuplicateMode::Normal)
38   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104372"></a>

## UCameraObjectInterfaceBlendableParameter::GetVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 42 · function

```
FCameraVariableDefinition UCameraObjectInterfaceBlendableParameter::GetVariableDefinition() const
```

AST · строки 42–54

```
44 Объявляет — FCameraVariableDefinition Definition;
45 Записывает в Definition.VariableID значение PrivateVariableID
46 Записывает в Definition.VariableType значение VariableType
47 Записывает в Definition.BlendableStructType значение BlendableStructType
48 Записывает в Definition.bIsPrivate значение true
49 Записывает в Definition.bIsInput значение bIsPreBlended
50 Ветка препроцессора — #if WITH_EDITORONLY_DATA
51   Записывает в Definition.VariableName значение GetVariableName()
53 Возвращает Definition
```

<a id="sym-104373"></a>

## UCameraObjectInterfaceBlendableParameter::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 56 · function

```
void UCameraObjectInterfaceBlendableParameter::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

AST · строки 56–65

```
58 Записывает в OutParameterDefinition.ParameterName значение FName(InterfaceParameterName)
59 Записывает в OutParameterDefinition.ParameterGuid значение Guid
60 Записывает в OutParameterDefinition.ParameterType значение ECameraObjectInterfaceParameterType::Blendable
61 Записывает в OutParameterDefinition.bIsVisible значение bIsVisible
62 Записывает в OutParameterDefinition.VariableID значение PrivateVariableID
63 Записывает в OutParameterDefinition.VariableType значение VariableType
64 Записывает в OutParameterDefinition.BlendableStructType значение BlendableStructType
```

<a id="sym-104374"></a>

## UCameraObjectInterfaceDataParameter::GetDataDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 67 · function

```
FCameraContextDataDefinition UCameraObjectInterfaceDataParameter::GetDataDefinition() const
```

AST · строки 67–78

```
69 Объявляет — FCameraContextDataDefinition Definition;
70 Записывает в Definition.DataID значение PrivateDataID
71 Записывает в Definition.DataType значение DataType
72 Записывает в Definition.DataContainerType значение DataContainerType
73 Записывает в Definition.DataTypeObject значение DataTypeObject
74 Ветка препроцессора — #if WITH_EDITORONLY_DATA
75   Записывает в Definition.DataName значение GetDataName()
77 Возвращает Definition
```

<a id="sym-104375"></a>

## UCameraObjectInterfaceDataParameter::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 80 · function

```
void UCameraObjectInterfaceDataParameter::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

AST · строки 80–90

```
82 Записывает в OutParameterDefinition.ParameterName значение FName(InterfaceParameterName)
83 Записывает в OutParameterDefinition.ParameterGuid значение Guid
84 Записывает в OutParameterDefinition.ParameterType значение ECameraObjectInterfaceParameterType::Data
85 Записывает в OutParameterDefinition.bIsVisible значение bIsVisible
86 Записывает в OutParameterDefinition.DataID значение PrivateDataID
87 Записывает в OutParameterDefinition.DataType значение DataType
88 Записывает в OutParameterDefinition.DataContainerType значение DataContainerType
89 Записывает в OutParameterDefinition.DataTypeObject значение DataTypeObject
```

<a id="sym-104376"></a>

## UCameraObjectInterfaceBlendableParameter::GetVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 94 · function

```
FString UCameraObjectInterfaceBlendableParameter::GetVariableName() const
```

AST · строки 94–98

```
96 Объявляет — const UObject* Owner = GetOuter();
97 Возвращает FString::Printf(TEXT("Override_%s_%s"), *GetNameSafe(Owner), *InterfaceParameterName)
```

<a id="sym-104377"></a>

## UCameraObjectInterfaceDataParameter::GetDataName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 100 · function

```
FString UCameraObjectInterfaceDataParameter::GetDataName() const
```

AST · строки 100–104

```
102 Объявляет — const UObject* Owner = GetOuter();
103 Возвращает FString::Printf(TEXT("Override_%s_%s"), *GetNameSafe(Owner), *InterfaceParameterName)
```

<a id="sym-104378"></a>

## FCameraObjectInterface::FindBlendableParameterByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 108 · function

```
UCameraObjectInterfaceBlendableParameter * FCameraObjectInterface::FindBlendableParameterByName(const FString & ParameterName) const
```

AST · строки 108–116

```
110 Объявляет — const TObjectPtr<UCameraObjectInterfaceBlendableParameter>* FoundItem = BlendableParameters.FindByPredicate( [&ParameterName](UCameraObjectInterfaceBlendableParameter* Item) { return Item->InterfaceParameterName == ParameterName; });
115 Возвращает FoundItem ? *FoundItem : nullptr
```

<a id="sym-104379"></a>

## FCameraObjectInterface::FindBlendableParameterByName::__anon090ef95b0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 112 · function

```
FCameraObjectInterface::FindBlendableParameterByName::__anon090ef95b0102(UCameraObjectInterfaceBlendableParameter* Item)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&ParameterName]
113 Возвращает Item->InterfaceParameterName == ParameterName
```

<a id="sym-104380"></a>

## FCameraObjectInterface::FindDataParameterByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 118 · function

```
UCameraObjectInterfaceDataParameter * FCameraObjectInterface::FindDataParameterByName(const FString & ParameterName) const
```

AST · строки 118–126

```
120 Объявляет — const TObjectPtr<UCameraObjectInterfaceDataParameter>* FoundItem = DataParameters.FindByPredicate( [&ParameterName](UCameraObjectInterfaceDataParameter* Item) { return Item->InterfaceParameterName == ParameterName; });
125 Возвращает FoundItem ? *FoundItem : nullptr
```

<a id="sym-104381"></a>

## FCameraObjectInterface::FindDataParameterByName::__anon090ef95b0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 122 · function

```
FCameraObjectInterface::FindDataParameterByName::__anon090ef95b0202(UCameraObjectInterfaceDataParameter* Item)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&ParameterName]
123 Возвращает Item->InterfaceParameterName == ParameterName
```

<a id="sym-104382"></a>

## FCameraObjectInterface::FindBlendableParameterByGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 128 · function

```
UCameraObjectInterfaceBlendableParameter * FCameraObjectInterface::FindBlendableParameterByGuid(const FGuid & ParameterGuid) const
```

AST · строки 128–136

```
130 Объявляет — const TObjectPtr<UCameraObjectInterfaceBlendableParameter>* FoundItem = BlendableParameters.FindByPredicate( [&ParameterGuid](UCameraObjectInterfaceBlendableParameter* Item) { return Item->GetGuid() == ParameterGuid; });
135 Возвращает FoundItem ? *FoundItem : nullptr
```

<a id="sym-104383"></a>

## FCameraObjectInterface::FindBlendableParameterByGuid::__anon090ef95b0302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 132 · function

```
FCameraObjectInterface::FindBlendableParameterByGuid::__anon090ef95b0302(UCameraObjectInterfaceBlendableParameter* Item)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&ParameterGuid]
133 Возвращает Item->GetGuid() == ParameterGuid
```

<a id="sym-104384"></a>

## FCameraObjectInterface::FindDataParameterByGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 138 · function

```
UCameraObjectInterfaceDataParameter * FCameraObjectInterface::FindDataParameterByGuid(const FGuid & ParameterGuid) const
```

AST · строки 138–146

```
140 Объявляет — const TObjectPtr<UCameraObjectInterfaceDataParameter>* FoundItem = DataParameters.FindByPredicate( [&ParameterGuid](UCameraObjectInterfaceDataParameter* Item) { return Item->GetGuid() == ParameterGuid; });
145 Возвращает FoundItem ? *FoundItem : nullptr
```

<a id="sym-104385"></a>

## FCameraObjectInterface::FindDataParameterByGuid::__anon090ef95b0402

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 142 · function

```
FCameraObjectInterface::FindDataParameterByGuid::__anon090ef95b0402(UCameraObjectInterfaceDataParameter* Item)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&ParameterGuid]
143 Возвращает Item->GetGuid() == ParameterGuid
```

<a id="sym-104386"></a>

## FCameraObjectInterface::HasBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 148 · function

```
bool FCameraObjectInterface::HasBlendableParameter(const FString & ParameterName) const
```

AST · строки 148–151

```
150 Возвращает FindBlendableParameterByName(ParameterName) != nullptr
```

<a id="sym-104387"></a>

## UCameraObjectInterfaceParameterGetter::GetInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 153 · function

```
UCameraObjectInterfaceParameterBase * UCameraObjectInterfaceParameterGetter::GetInterfaceParameter() const
```

AST · строки 153–170

```
155 Если (ParameterGuid.IsValid())
157   Если (UBaseCameraObject* CameraObject = GetTypedOuter<UBaseCameraObject>())
159     Если (UCameraObjectInterfaceBlendableParameter* BlendableParameter = CameraObject->Interface.FindBlendableParameterByGuid(ParameterGuid))
161       Возвращает BlendableParameter
163     Если (UCameraObjectInterfaceDataParameter* DataParameter = CameraObject->Interface.FindDataParameterByGuid(ParameterGuid))
165       Возвращает DataParameter
169 Возвращает nullptr
```

<a id="sym-104388"></a>

## UCameraObjectInterfaceParameterGetter::GetInterfaceParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 172 · function

```
FString UCameraObjectInterfaceParameterGetter::GetInterfaceParameterName() const
```

AST · строки 172–179

```
174 Если (UCameraObjectInterfaceParameterBase* Parameter = GetInterfaceParameter())
176   Возвращает Parameter->InterfaceParameterName
178 Возвращает FString()
```

<a id="sym-104389"></a>

## UCameraObjectInterfaceParameterGetter::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 183 · function

```
void UCameraObjectInterfaceParameterGetter::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 183–187

```
185 Записывает в NodePosX значение GraphNodePos.X
186 Записывает в NodePosY значение GraphNodePos.Y
```

<a id="sym-104390"></a>

## UCameraObjectInterfaceParameterGetter::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectInterface.cpp, строка 189 · function

```
void UCameraObjectInterfaceParameterGetter::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 189–195

```
191 Вызывает Modify(bMarkDirty)
193 Записывает в GraphNodePos.X значение NodePosX
194 Записывает в GraphNodePos.Y значение NodePosY
```

<a id="sym-104391"></a>

## UE::Cameras::FCameraObjectTypeID::RegisterNewID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 8 · function

```
uint32 UE::Cameras::FCameraObjectTypeID::RegisterNewID()
```

AST · строки 8–12

```
10 Объявляет — static uint32 ID = 0;
11 Возвращает ID++
```

<a id="sym-104392"></a>

## UE::Cameras::FCameraObjectTypeRegistry::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 14 · function

```
FCameraObjectTypeRegistry & UE::Cameras::FCameraObjectTypeRegistry::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FCameraObjectTypeRegistry StaticRegistry;
17 Возвращает StaticRegistry
```

<a id="sym-104393"></a>

## UE::Cameras::FCameraObjectTypeRegistry::RegisterType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 20 · function

```
void UE::Cameras::FCameraObjectTypeRegistry::RegisterType(FCameraObjectTypeID TypeID,FCameraObjectTypeInfo && TypeInfo)
```

AST · строки 20–27

```
22 Вызывает ensureMsgf( !TypeIDsByName.Contains(TypeInfo.TypeName), TEXT("Type '%s' has already been registered!"), *TypeInfo.TypeName.ToString())
25 Вызывает TypeIDsByName.Add(TypeInfo.TypeName, TypeID.GetTypeID())
26 Вызывает TypeInfos.Insert(TypeID.GetTypeID(), MoveTemp(TypeInfo))
```

<a id="sym-104394"></a>

## UE::Cameras::FCameraObjectTypeRegistry::FindTypeByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 29 · function

```
FCameraObjectTypeID UE::Cameras::FCameraObjectTypeRegistry::FindTypeByName(const FName & TypeName) const
```

AST · строки 29–36

```
31 Если (const uint32* RegisteredTypeID = TypeIDsByName.Find(TypeName))
33   Возвращает FCameraObjectTypeID{ *RegisteredTypeID }
35 Возвращает FCameraObjectTypeID::Invalid()
```

<a id="sym-104395"></a>

## UE::Cameras::FCameraObjectTypeRegistry::GetTypeInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 38 · function

```
const FCameraObjectTypeInfo * UE::Cameras::FCameraObjectTypeRegistry::GetTypeInfo(FCameraObjectTypeID TypeID) const
```

AST · строки 38–48

```
40 Если (ensureMsgf( TypeID.IsValid() && TypeInfos.IsValidIndex(TypeID.GetTypeID()), TEXT("Given type ID is not valid, or not registered.")))
44   Объявляет — const FCameraObjectTypeInfo& TypeInfo = TypeInfos[TypeID.GetTypeID()];
45   Возвращает &TypeInfo
47 Возвращает nullptr
```

<a id="sym-104396"></a>

## UE::Cameras::FCameraObjectTypeRegistry::GetTypeNameSafe

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 50 · function

```
FName UE::Cameras::FCameraObjectTypeRegistry::GetTypeNameSafe(FCameraObjectTypeID TypeID) const
```

AST · строки 50–61

```
52 Если (TypeID.IsValid())
54   Если (const FCameraObjectTypeInfo* TypeInfo = GetTypeInfo(TypeID))
56     Возвращает TypeInfo->TypeName
60 Возвращает NAME_None
```

<a id="sym-104397"></a>

## UE::Cameras::FCameraObjectTypeRegistry::ConstructObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraObjectRtti.cpp, строка 63 · function

```
void UE::Cameras::FCameraObjectTypeRegistry::ConstructObject(FCameraObjectTypeID TypeID,void * Ptr)
```

AST · строки 63–70

```
65 Если (ensureMsgf(TypeInfos.IsValidIndex(TypeID.GetTypeID()), TEXT("Invalid camera object type ID!")))
67   Объявляет — const FCameraObjectTypeInfo& TypeInfo = TypeInfos[TypeID.GetTypeID()];
68   Вызывает TypeInfo.Constructor(Ptr)
```

<a id="sym-104398"></a>

## UE::Cameras::FCameraOperationTypeID::RegisterNew

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraOperation.cpp, строка 8 · function

```
FCameraOperationTypeID UE::Cameras::FCameraOperationTypeID::RegisterNew()
```

AST · строки 8–12

```
10 Объявляет — static uint32 NextID = (uint32)EBuiltInCameraOperationTypes::MAX + 1;
11 Возвращает FCameraOperationTypeID(NextID++)
```

<a id="sym-104399"></a>

## FBooleanCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 16 · function

```
bool FBooleanCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 16–25

```
18 Если (Tag.Type == NAME_BoolProperty)
20   Записывает в Value значение (Tag.BoolVal != 0)
21   Возвращает true
24 Возвращает false
```

<a id="sym-104400"></a>

## FInteger32CameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 27 · function

```
bool FInteger32CameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 27–36

```
29 Если (Tag.Type == NAME_IntProperty || Tag.Type == NAME_Int32Property)
31   Операция — Slot << Value
32   Возвращает true
35 Возвращает false
```

<a id="sym-104401"></a>

## FFloatCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 38 · function

```
bool FFloatCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 38–47

```
40 Если (Tag.Type == NAME_FloatProperty)
42   Операция — Slot << Value
43   Возвращает true
46 Возвращает false
```

<a id="sym-104402"></a>

## FDoubleCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 50 · function

```
bool FDoubleCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 50–59

```
52 Если (Tag.GetType().IsStruct(NAME_DoubleProperty))
54   Операция — Slot << Value
55   Возвращает true
58 Возвращает false
```

<a id="sym-104403"></a>

## FVector2fCameraParameter::FVector2fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 61 · function

```
FVector2fCameraParameter::FVector2fCameraParameter()
```

AST · строки 61–64

```
62 Инициализирует — : Value(EForceInit::ForceInit)
63 Пустое тело функции.
```

<a id="sym-104404"></a>

## FVector2fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 66 · function

```
bool FVector2fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 66–75

```
68 Если (Tag.GetType().IsStruct(NAME_Vector2f) || Tag.GetType().IsStruct(NAME_Vector2D))
70   Операция — Slot << Value
71   Возвращает true
74 Возвращает false
```

<a id="sym-104405"></a>

## FVector2dCameraParameter::FVector2dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 77 · function

```
FVector2dCameraParameter::FVector2dCameraParameter()
```

AST · строки 77–80

```
78 Инициализирует — : Value(EForceInit::ForceInit)
79 Пустое тело функции.
```

<a id="sym-104406"></a>

## FVector2dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 82 · function

```
bool FVector2dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 82–91

```
84 Если (Tag.GetType().IsStruct(NAME_Vector2d))
86   Операция — Slot << Value
87   Возвращает true
90 Возвращает false
```

<a id="sym-104407"></a>

## FVector3fCameraParameter::FVector3fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 93 · function

```
FVector3fCameraParameter::FVector3fCameraParameter()
```

AST · строки 93–96

```
94 Инициализирует — : Value(EForceInit::ForceInit)
95 Пустое тело функции.
```

<a id="sym-104408"></a>

## FVector3fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 98 · function

```
bool FVector3fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 98–107

```
100 Если (Tag.GetType().IsStruct(NAME_Vector3f))
102   Операция — Slot << Value
103   Возвращает true
106 Возвращает false
```

<a id="sym-104409"></a>

## FVector3dCameraParameter::FVector3dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 109 · function

```
FVector3dCameraParameter::FVector3dCameraParameter()
```

AST · строки 109–112

```
110 Инициализирует — : Value(EForceInit::ForceInit)
111 Пустое тело функции.
```

<a id="sym-104410"></a>

## FVector3dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 114 · function

```
bool FVector3dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 114–123

```
116 Если (Tag.GetType().IsStruct(NAME_Vector3d))
118   Операция — Slot << Value
119   Возвращает true
122 Возвращает false
```

<a id="sym-104411"></a>

## FVector4fCameraParameter::FVector4fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 125 · function

```
FVector4fCameraParameter::FVector4fCameraParameter()
```

AST · строки 125–128

```
126 Инициализирует — : Value(EForceInit::ForceInit)
127 Пустое тело функции.
```

<a id="sym-104412"></a>

## FVector4fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 130 · function

```
bool FVector4fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 130–139

```
132 Если (Tag.GetType().IsStruct(NAME_Vector4f))
134   Операция — Slot << Value
135   Возвращает true
138 Возвращает false
```

<a id="sym-104413"></a>

## FVector4dCameraParameter::FVector4dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 141 · function

```
FVector4dCameraParameter::FVector4dCameraParameter()
```

AST · строки 141–144

```
142 Инициализирует — : Value(EForceInit::ForceInit)
143 Пустое тело функции.
```

<a id="sym-104414"></a>

## FVector4dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 146 · function

```
bool FVector4dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 146–155

```
148 Если (Tag.GetType().IsStruct(NAME_Vector4d))
150   Операция — Slot << Value
151   Возвращает true
154 Возвращает false
```

<a id="sym-104415"></a>

## FRotator3fCameraParameter::FRotator3fCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 157 · function

```
FRotator3fCameraParameter::FRotator3fCameraParameter()
```

AST · строки 157–160

```
158 Инициализирует — : Value(EForceInit::ForceInit)
159 Пустое тело функции.
```

<a id="sym-104416"></a>

## FRotator3fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 162 · function

```
bool FRotator3fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 162–171

```
164 Если (Tag.GetType().IsStruct(NAME_Rotator3f))
166   Операция — Slot << Value
167   Возвращает true
170 Возвращает false
```

<a id="sym-104417"></a>

## FRotator3dCameraParameter::FRotator3dCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 173 · function

```
FRotator3dCameraParameter::FRotator3dCameraParameter()
```

AST · строки 173–176

```
174 Инициализирует — : Value(EForceInit::ForceInit)
175 Пустое тело функции.
```

<a id="sym-104418"></a>

## FRotator3dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 178 · function

```
bool FRotator3dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 178–187

```
180 Если (Tag.GetType().IsStruct(NAME_Rotator3d))
182   Операция — Slot << Value
183   Возвращает true
186 Возвращает false
```

<a id="sym-104419"></a>

## FTransform3fCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 189 · function

```
bool FTransform3fCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 189–198

```
191 Если (Tag.GetType().IsStruct(NAME_Transform3f))
193   Операция — Slot << Value
194   Возвращает true
197 Возвращает false
```

<a id="sym-104420"></a>

## FTransform3dCameraParameter::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraParameters.cpp, строка 200 · function

```
bool FTransform3dCameraParameter::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 200–209

```
202 Если (Tag.GetType().IsStruct(NAME_Transform3d))
204   Операция — Slot << Value
205   Возвращает true
208 Возвращает false
```

<a id="sym-104421"></a>

## FCameraPoseFlags::All

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 19 · function

```
const FCameraPoseFlags & FCameraPoseFlags::All()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FCameraPoseFlags Instance(true);
22 Возвращает Instance
```

<a id="sym-104422"></a>

## FCameraPoseFlags::FCameraPoseFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 25 · function

```
FCameraPoseFlags::FCameraPoseFlags()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-104423"></a>

## FCameraPoseFlags::FCameraPoseFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 29 · function

```
FCameraPoseFlags::FCameraPoseFlags(bool bInValue)
```

Передаёт управление SetAllFlags с аргументами bInValue. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает SetAllFlags(bInValue)
```

<a id="sym-104424"></a>

## FCameraPoseFlags::SetAllFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 34 · function

```
FCameraPoseFlags & FCameraPoseFlags::SetAllFlags(bool bInValue)
```

Границы Ctags с фрагментами · строки 34–44

```
36 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ PropName = bInValue;
39 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
41 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
43 Возвращает *this
```

<a id="sym-104425"></a>

## FCameraPoseFlags::ExclusiveCombine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 46 · function

```
FCameraPoseFlags & FCameraPoseFlags::ExclusiveCombine(const FCameraPoseFlags & OtherFlags)
```

Границы Ctags с фрагментами · строки 46–60

```
48 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ if (OtherFlags.PropName)\ {\ ensureMsgf(!PropName, TEXT("Exclusive combination failed: " #PropName " set on both flags!"));\ PropName = true;\ }
55 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
57 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
59 Возвращает *this
```

<a id="sym-104426"></a>

## FCameraPoseFlags::AND

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 62 · function

```
FCameraPoseFlags & FCameraPoseFlags::AND(const FCameraPoseFlags & OtherFlags)
```

Границы Ctags с фрагментами · строки 62–72

```
64 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ PropName = PropName && OtherFlags.PropName;
67 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
69 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
71 Возвращает *this
```

<a id="sym-104427"></a>

## FCameraPoseFlags::OR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 74 · function

```
FCameraPoseFlags & FCameraPoseFlags::OR(const FCameraPoseFlags & OtherFlags)
```

Границы Ctags с фрагментами · строки 74–84

```
76 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ PropName = PropName || OtherFlags.PropName;
79 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
81 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
83 Возвращает *this
```

<a id="sym-104428"></a>

## FCameraPose::FCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 86 · function

```
FCameraPose::FCameraPose()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-104429"></a>

## FCameraPose::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 90 · function

```
void FCameraPose::Reset()
```

AST · строки 90–95

```
92 Записывает в *this значение FCameraPose()
94 Вызывает ClearAllChangedFlags()
```

<a id="sym-104430"></a>

## FCameraPose::SetAllChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 97 · function

```
void FCameraPose::SetAllChangedFlags()
```

Передаёт управление ChangedFlags.SetAllFlags с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ChangedFlags.SetAllFlags(true)
```

<a id="sym-104431"></a>

## FCameraPose::ClearAllChangedFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 102 · function

```
void FCameraPose::ClearAllChangedFlags()
```

Передаёт управление ChangedFlags.SetAllFlags с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает ChangedFlags.SetAllFlags(false)
```

<a id="sym-104432"></a>

## FCameraPose::GetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 107 · function

```
FTransform3d FCameraPose::GetTransform() const
```

AST · строки 107–113

```
109 Объявляет — FTransform3d Transform;
110 Вызывает Transform.SetLocation(Location)
111 Вызывает Transform.SetRotation(Rotation.Quaternion())
112 Возвращает Transform
```

<a id="sym-104433"></a>

## FCameraPose::SetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 115 · function

```
void FCameraPose::SetTransform(FTransform3d Transform,bool bForceSet)
```

AST · строки 115–119

```
117 Вызывает SetLocation(Transform.GetLocation(), bForceSet)
118 Вызывает SetRotation(Transform.GetRotation().Rotator(), bForceSet)
```

<a id="sym-104434"></a>

## FCameraPose::GetEffectiveFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 121 · function

```
double FCameraPose::GetEffectiveFieldOfView(bool bIncludeOverscan) const
```

Возвращает результат GetEffectiveFieldOfView с аргументами FocalLength, FieldOfView, SensorWidth, SensorHeight, SqueezeFactor, bIncludeOverscan ? Overscan : 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает GetEffectiveFieldOfView(FocalLength, FieldOfView, SensorWidth, SensorHeight, SqueezeFactor, bIncludeOverscan ? Overscan : 1.0f)
```

<a id="sym-104435"></a>

## FCameraPose::GetEffectiveFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 126 · function

```
double FCameraPose::GetEffectiveFieldOfView(float FocalLength,float FieldOfView,float SensorWidth,float SensorHeight,float SqueezeFactor,float Overscan)
```

AST · строки 126–178

```
128 Объявляет — const bool bValidFocalLength = (FocalLength > 0.f);
129 Объявляет — const bool bValidFieldOfView = (FieldOfView > 0.f);
131 Ветка препроцессора — #if !NO_LOGGING
132   Объявляет — static bool GEmitZeroFocalLenthAndFieldOfViewWarning = true;
133   Объявляет — static bool GEmitFocalLengthPrioritizationWarning = true;
135   Если (!bValidFocalLength && !bValidFieldOfView && GEmitZeroFocalLenthAndFieldOfViewWarning)
137     Вызывает UE_LOGF(LogCameraSystem, Warning, "Both FocalLength and FieldOfView have a zero or negative value! Using default FocalLength.")
139     Записывает в GEmitZeroFocalLenthAndFieldOfViewWarning значение false
142   Если (bValidFocalLength && bValidFieldOfView && GEmitFocalLengthPrioritizationWarning)
144     Вызывает UE_LOGF(LogCameraSystem, Warning, "Both FocalLength and FieldOfView are specified on a camera pose! Using FocalLength first.")
146     Записывает в GEmitFocalLengthPrioritizationWarning значение false
150 Если (!bValidFocalLength && !bValidFieldOfView)
152   Записывает в FocalLength значение 35.f
155 Если (FocalLength > 0.f)
158   Объявляет — double CroppedSensorWidth = SensorWidth * SqueezeFactor;
159   Объявляет — const double AspectRatio = GetSensorAspectRatio(SensorWidth, SensorHeight);
160   Если (AspectRatio > 0.0)
162     Объявляет — double DesqueezeAspectRatio = AspectRatio * SqueezeFactor;
163     Если (AspectRatio < DesqueezeAspectRatio)
165       Обновляет CroppedSensorWidth операцией *= с AspectRatio / DesqueezeAspectRatio
169   Объявляет — const double EffectiveOverscan = (1.0 + Overscan);
171   Возвращает FMath::RadiansToDegrees(2.0 * FMath::Atan(CroppedSensorWidth * EffectiveOverscan / (2.0 * FocalLength)))
173 Иначе
176   Возвращает FieldOfView
```

<a id="sym-104436"></a>

## FCameraPose::GetSensorAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 180 · function

```
double FCameraPose::GetSensorAspectRatio() const
```

Возвращает результат GetSensorAspectRatio с аргументами SensorWidth, SensorHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает GetSensorAspectRatio(SensorWidth, SensorHeight)
```

<a id="sym-104437"></a>

## FCameraPose::GetSensorAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 185 · function

```
double FCameraPose::GetSensorAspectRatio(float SensorWidth,float SensorHeight)
```

AST · строки 185–188

```
187 Возвращает (SensorHeight > 0.f) ? (SensorWidth / SensorHeight) : 0.0
```

<a id="sym-104438"></a>

## FCameraPose::GetDefaultSensorSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 190 · function

```
void FCameraPose::GetDefaultSensorSize(float & OutSensorWidth,float & OutSensorHeight)
```

AST · строки 190–194

```
192 Записывает в OutSensorWidth значение 24.89f
193 Записывает в OutSensorHeight значение 18.67f
```

<a id="sym-104439"></a>

## FCameraPose::GetEffectiveAspectRatioAxisConstraint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 196 · function

```
EAspectRatioAxisConstraint FCameraPose::GetEffectiveAspectRatioAxisConstraint() const
```

Возвращает результат GetEffectiveAspectRatioAxisConstraint с аргументами EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–200

```
199 Возвращает GetEffectiveAspectRatioAxisConstraint(EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV)
```

<a id="sym-104440"></a>

## FCameraPose::GetEffectiveAspectRatioAxisConstraint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 202 · function

```
EAspectRatioAxisConstraint FCameraPose::GetEffectiveAspectRatioAxisConstraint(EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint) const
```

AST · строки 202–209

```
204 Если (OverrideAspectRatioAxisConstraint)
206   Возвращает AspectRatioAxisConstraint
208 Возвращает DefaultAspectRatioAxisConstraint
```

<a id="sym-104441"></a>

## FCameraPose::GetHorizontalProjectionOffset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 211 · function

```
double FCameraPose::GetHorizontalProjectionOffset() const
```

AST · строки 211–228

```
214 Объявляет — double CroppedSensorWidth = SensorWidth * SqueezeFactor;
215 Объявляет — const double AspectRatio = GetSensorAspectRatio(SensorWidth, SensorHeight);
216 Если (AspectRatio > 0.0)
218   Объявляет — double DesqueezeAspectRatio = AspectRatio * SqueezeFactor;
219   Если (AspectRatio < DesqueezeAspectRatio)
221     Обновляет CroppedSensorWidth операцией *= с AspectRatio / DesqueezeAspectRatio
225 Объявляет — const double EffectiveOverscan = (1.0f + Overscan);
227 Возвращает 2.0 * SensorHorizontalOffset / (CroppedSensorWidth * EffectiveOverscan)
```

<a id="sym-104442"></a>

## FCameraPose::GetVerticalProjectionOffset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 230 · function

```
double FCameraPose::GetVerticalProjectionOffset() const
```

AST · строки 230–247

```
233 Объявляет — double CroppedSensorHeight = SensorHeight;
234 Объявляет — const double AspectRatio = GetSensorAspectRatio(SensorWidth, SensorHeight);
235 Если (AspectRatio > 0.0)
237   Объявляет — double DesqueezeAspectRatio = AspectRatio * SqueezeFactor;
238   Если (DesqueezeAspectRatio < AspectRatio)
240     Обновляет CroppedSensorHeight операцией *= с DesqueezeAspectRatio / AspectRatio
244 Объявляет — const double EffectiveOverscan = (1.0f + Overscan);
246 Возвращает 2.0 * SensorVerticalOffset / (CroppedSensorHeight * EffectiveOverscan)
```

<a id="sym-104443"></a>

## FCameraPose::GetViewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 249 · function

```
void FCameraPose::GetViewInfo(FMinimalViewInfo & OutViewInfo) const
```

AST · строки 249–286

```
251 Записывает в OutViewInfo.Location значение Location
252 Записывает в OutViewInfo.Rotation значение Rotation
253 Записывает в OutViewInfo.FOV значение GetEffectiveFieldOfView()
254 Записывает в OutViewInfo.DesiredFOV значение OutViewInfo.FOV
256 Записывает в OutViewInfo.AspectRatio значение GetSensorAspectRatio()
257 Записывает в OutViewInfo.bConstrainAspectRatio значение ConstrainAspectRatio
258 Записывает в OutViewInfo.AspectRatioAxisConstraint значение OverrideAspectRatioAxisConstraint ? TOptional<EAspectRatioAxisConstraint>(AspectRatioAxisConstraint.GetValue()) : TOptional<EAspectRatioAxisConstraint>()
262 Записывает в OutViewInfo.ProjectionMode значение ProjectionMode
263 Если (ProjectionMode == ECameraProjectionMode::Orthographic)
265   Записывает в OutViewInfo.OrthoWidth значение OrthographicWidth
268 Записывает в OutViewInfo.PerspectiveNearClipPlane значение NearClippingPlane > 0.0f ? NearClippingPlane : GNearClippingPlane
270 Записывает в OutViewInfo.bUseFirstPersonParameters значение EnableFirstPerson
271 Если (EnableFirstPerson)
273   Записывает в OutViewInfo.FirstPersonFOV значение FirstPersonFieldOfView > 0 ? FirstPersonFieldOfView : OutViewInfo.FOV
274   Записывает в OutViewInfo.FirstPersonScale значение FirstPersonScale > 0 ? FirstPersonScale : 1.f
276 Иначе
278   Записывает в OutViewInfo.FirstPersonFOV значение OutViewInfo.FOV
279   Записывает в OutViewInfo.FirstPersonScale значение 1.f
282 Записывает в OutViewInfo.OffCenterProjectionOffset.X значение GetHorizontalProjectionOffset()
283 Записывает в OutViewInfo.OffCenterProjectionOffset.Y значение GetVerticalProjectionOffset()
285 Вызывает OutViewInfo.ApplyOverscan(GetOverscan())
```

<a id="sym-104444"></a>

## FCameraPose::ApplyPhysicalCameraSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 288 · function

```
bool FCameraPose::ApplyPhysicalCameraSettings(FPostProcessSettings & PostProcessSettings,bool bOverwriteSettings) const
```

AST · строки 288–321

```
290 Если (!EnablePhysicalCamera || PhysicalCameraBlendWeight <= 0.f)
292   Возвращает false
295 Операция — #define UE_LERP_PP(SettingName, Value)\ if (!PostProcessSettings.bOverride_##SettingName || bOverwriteSettings)\ {\ PostProcessSettings.bOverride_##SettingName = true;\ PostProcessSettings.SettingName = FMath::Lerp(PostProcessSettings.SettingName, Value, PhysicalCameraBlendWeight);\ }
302 Вызывает UE_LERP_PP(CameraISO, ISO)
303 Вызывает UE_LERP_PP(CameraShutterSpeed, ShutterSpeed)
305 Вызывает UE_LERP_PP(DepthOfFieldFstop, Aperture)
306 Вызывает UE_LERP_PP(DepthOfFieldBladeCount, DiaphragmBladeCount)
309 Вызывает UE_LERP_PP(DepthOfFieldMinFstop, GGameplayCamerasDefaultMinFstop)
312 Вызывает UE_LERP_PP(DepthOfFieldFocalDistance, FocusDistance)
314 Объявляет — const float EffectiveOverscan = (1.0f + Overscan);
315 Вызывает UE_LERP_PP(DepthOfFieldSensorWidth, SensorWidth * EffectiveOverscan)
316 Вызывает UE_LERP_PP(DepthOfFieldSqueezeFactor, SqueezeFactor)
318 Операция — #undef UE_LERP_PP
320 Возвращает true
```

<a id="sym-104445"></a>

## FCameraPose::GetAimRay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 323 · function

```
FRay3d FCameraPose::GetAimRay() const
```

AST · строки 323–328

```
325 Объявляет — const bool bDirectionIsNormalized = false;
326 Объявляет — const FVector3d TargetDir{ TargetDistance, 0, 0 };
327 Возвращает FRay3d(Location, Rotation.RotateVector(TargetDir), bDirectionIsNormalized)
```

<a id="sym-104446"></a>

## FCameraPose::GetAimDir

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 330 · function

```
FVector3d FCameraPose::GetAimDir() const
```

Возвращает результат Rotation.RotateVector с аргументами FVector3d{ 1, 0, 0 }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает Rotation.RotateVector(FVector3d{ 1, 0, 0 })
```

<a id="sym-104447"></a>

## FCameraPose::GetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 335 · function

```
FVector3d FCameraPose::GetTarget() const
```

AST · строки 335–338

```
337 Возвращает Location + TargetDistance * GetAimDir()
```

<a id="sym-104448"></a>

## FCameraPose::GetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 340 · function

```
FVector3d FCameraPose::GetTarget(double InTargetDistance) const
```

AST · строки 340–343

```
342 Возвращает Location + InTargetDistance * GetAimDir()
```

<a id="sym-104449"></a>

## FCameraPose::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 345 · function

```
void FCameraPose::OverrideAll(const FCameraPose & OtherPose)
```

Передаёт управление InternalOverrideChanged с аргументами OtherPose, false. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает InternalOverrideChanged(OtherPose, false)
```

<a id="sym-104450"></a>

## FCameraPose::OverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 350 · function

```
void FCameraPose::OverrideChanged(const FCameraPose & OtherPose)
```

Передаёт управление InternalOverrideChanged с аргументами OtherPose, true. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает InternalOverrideChanged(OtherPose, true)
```

<a id="sym-104451"></a>

## FCameraPose::InternalOverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 355 · function

```
void FCameraPose::InternalOverrideChanged(const FCameraPose & OtherPose,bool bChangedOnly)
```

AST с фрагментами · строки 355–368

```
357 Объявляет — const FCameraPoseFlags& OtherPoseChangedFlags = OtherPose.GetChangedFlags();
359 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ if (!bChangedOnly || OtherPoseChangedFlags.PropName)\ {\ Set##PropName(OtherPose.Get##PropName());\ }
365 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
367 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
```

<a id="sym-104452"></a>

## FCameraPose::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 370 · function

```
void FCameraPose::LerpAll(const FCameraPose & ToPose,float Factor)
```

AST · строки 370–374

```
372 Объявляет — FCameraPoseFlags DummyFlags(true);
373 Вызывает InternalLerpChanged(ToPose, Factor, DummyFlags, false, DummyFlags, false)
```

<a id="sym-104453"></a>

## FCameraPose::LerpChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 376 · function

```
void FCameraPose::LerpChanged(const FCameraPose & ToPose,float Factor)
```

AST · строки 376–380

```
378 Объявляет — FCameraPoseFlags DummyFlags(true);
379 Вызывает InternalLerpChanged(ToPose, Factor, DummyFlags, false, DummyFlags, true)
```

<a id="sym-104454"></a>

## FCameraPose::LerpChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 382 · function

```
void FCameraPose::LerpChanged(const FCameraPose & ToPose,float Factor,const FCameraPoseFlags & InMask,bool bInvertMask,FCameraPoseFlags & OutMask)
```

Передаёт управление InternalLerpChanged с аргументами ToPose, Factor, InMask, bInvertMask, OutMask, true. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает InternalLerpChanged(ToPose, Factor, InMask, bInvertMask, OutMask, true)
```

<a id="sym-104455"></a>

## FCameraPose::InternalLerpChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 387 · function

```
void FCameraPose::InternalLerpChanged(const FCameraPose & ToPose,float Factor,const FCameraPoseFlags & InMask,bool bInvertMask,FCameraPoseFlags & OutMask,bool bChangedOnly)
```

AST с фрагментами · строки 387–509

```
389 Если (UNLIKELY(Factor == 0.f))
391   Завершает вызов без значения
394 Объявляет — const bool bIsOverride = (Factor == 1.f);
395 Объявляет — const FCameraPoseFlags& ToPoseChangedFlags = ToPose.GetChangedFlags();
397 Если (bIsOverride)
402   Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ if ((!bInvertMask && InMask.PropName) || (bInvertMask && !InMask.PropName))\ {\ if (!bChangedOnly || ToPoseChangedFlags.PropName)\ {\ Set##PropName(ToPose.Get##PropName());\ }\ OutMask.PropName = true;\ }
412   Вызывает UE_CAMERA_POSE_FOR_TRANSFORM_PROPERTIES()
413   Вызывает UE_CAMERA_POSE_FOR_INTERPOLABLE_PROPERTIES()
414   Вызывает UE_CAMERA_POSE_FOR_FLIPPING_PROPERTIES()
416   Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
418   Если ( (!bInvertMask && (InMask.FieldOfView || InMask.FocalLength)) || (bInvertMask && (!InMask.FieldOfView || !InMask.FocalLength)))
422     Если (!bChangedOnly || (ToPoseChangedFlags.FieldOfView || ToPoseChangedFlags.FocalLength))
424       Вызывает SetFocalLength(ToPose.GetFocalLength())
425       Вызывает SetFieldOfView(ToPose.GetFieldOfView())
429 Иначе
438   Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ if ((!bInvertMask && InMask.PropName) || (bInvertMask && !InMask.PropName))\ {\ if (!bChangedOnly || ToPoseChangedFlags.PropName)\ {\ Set##PropName(FMath::Lerp(Get##PropName(), ToPose.Get##PropName(), Factor));\ }\ OutMask.PropName = true;\ }
448   Вызывает UE_CAMERA_POSE_FOR_TRANSFORM_PROPERTIES()
449   Вызывает UE_CAMERA_POSE_FOR_INTERPOLABLE_PROPERTIES()
451   Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
455   Если ( (!bInvertMask && (InMask.FieldOfView || InMask.FocalLength)) || (bInvertMask && (!InMask.FieldOfView || !InMask.FocalLength)))
459     Вызывает ensureMsgf( (FocalLength <= 0 || FieldOfView <= 0) && (ToPose.FocalLength <= 0 || ToPose.FieldOfView <= 0), TEXT("Can't specify both FocalLength and FieldOfView on a camera pose!"))
464     Если (!bChangedOnly || (ToPoseChangedFlags.FocalLength || ToPoseChangedFlags.FieldOfView))
474       Объявляет — const float FromFocalLength = GetFocalLength();
475       Объявляет — const float ToFocalLength = ToPose.GetFocalLength();
476       Если (FromFocalLength > 0 && ToFocalLength > 0)
478         Вызывает SetFocalLength(FMath::Lerp(FromFocalLength, ToFocalLength, Factor))
480       Иначе
482         Объявляет — const float FromFieldOfView = GetEffectiveFieldOfView();
483         Объявляет — const float ToFieldOfView = ToPose.GetEffectiveFieldOfView();
484         Вызывает SetFieldOfView(FMath::Lerp(FromFieldOfView, ToFieldOfView, Factor))
485         Вызывает SetFocalLength(-1)
487       Записывает в OutMask.FieldOfView значение true
488       Записывает в OutMask.FocalLength значение true
494   Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ if ((!bInvertMask && InMask.PropName) || (bInvertMask && !InMask.PropName))\ {\ if ((!bChangedOnly || ToPoseChangedFlags.PropName) && Factor >= 0.5f)\ {\ Set##PropName(ToPose.Get##PropName());\ }\ OutMask.PropName = true;\ }
504   Вызывает UE_CAMERA_POSE_FOR_FLIPPING_PROPERTIES()
506   Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
```

<a id="sym-104456"></a>

## FCameraPose::SerializeWithFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 511 · function

```
void FCameraPose::SerializeWithFlags(FArchive & Ar,FCameraPose & CameraPose)
```

AST · строки 511–514

```
513 Вызывает Ar.Serialize(static_cast<void*>(&CameraPose), sizeof(FCameraPose))
```

<a id="sym-104457"></a>

## FCameraPose::SerializeWithFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraPose.cpp, строка 516 · function

```
void FCameraPose::SerializeWithFlags(FArchive & Ar)
```

Передаёт управление FCameraPose::SerializeWithFlags с аргументами Ar, *this. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает FCameraPose::SerializeWithFlags(Ar, *this)
```

<a id="sym-104458"></a>

## UCameraRigAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 20 · function

```
void UCameraRigAsset::PostLoad()
```

AST с фрагментами · строки 20–76

```
22 Вызывает Super::PostLoad()
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Если (GraphNodePosX_DEPRECATED != 0 || GraphNodePosY_DEPRECATED != 0)
28     Записывает в NodeGraphNodePos значение FIntVector2(GraphNodePosX_DEPRECATED, GraphNodePosY_DEPRECATED)
30     Записывает в GraphNodePosX_DEPRECATED значение 0
31     Записывает в GraphNodePosY_DEPRECATED значение 0
37   Цикл — for (auto It = AllNodeTreeObjects.CreateIterator(); It; ++It)
39     Операция — UObject* Item(*It)
40     Если (!Item)
42       Вызывает It.RemoveCurrent()
43       Переходит к следующей итерации — continue;
45     Если (UCameraObjectInterfaceParameterBase* InterfaceParameter = Cast<UCameraObjectInterfaceParameterBase>(Item))
48       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InterfaceParameter->bHasGraphNode_DEPRECATED = true;
50       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS It.RemoveCurrent();
52       Переходит к следующей итерации — continue;
60 Перебор — for (UCameraObjectInterfaceBlendableParameter* BlendableParameter : Interface.BlendableParameters)
62   Если (BlendableParameter->VariableType == ECameraVariableType::Boolean)
64     Если (BlendableParameter->PrivateVariable_DEPRECATED)
66       Записывает в BlendableParameter->VariableType значение BlendableParameter->PrivateVariable_DEPRECATED->GetVariableType()
67       Записывает в BlendableParameter->PrivateVariable_DEPRECATED значение nullptr
72 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Вызывает UpgradeInterfaceConnections(this, NodeTreeGraphName)
```

<a id="sym-104459"></a>

## UCameraRigAsset::GetOwnedGameplayTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 78 · function

```
void UCameraRigAsset::GetOwnedGameplayTags(FGameplayTagContainer & TagContainer) const
```

Передаёт управление TagContainer.AppendTags с аргументами GameplayTags. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает TagContainer.AppendTags(GameplayTags)
```

<a id="sym-104460"></a>

## UCameraRigAsset::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 83 · function

```
void UCameraRigAsset::BuildCameraRig()
```

AST · строки 83–91

```
85 Объявляет — using namespace UE::Cameras;
87 Объявляет — FCameraBuildLog BuildLog;
88 Вызывает BuildLog.SetForwardMessagesToLogging(true)
89 Объявляет — FCameraBuildContext BuildContext(BuildLog);
90 Вызывает BuildCameraRig(BuildContext)
```

<a id="sym-104461"></a>

## UCameraRigAsset::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 93 · function

```
void UCameraRigAsset::BuildCameraRig(UE::Cameras::FCameraBuildContext & InBuildContext)
```

AST · строки 93–99

```
95 Объявляет — using namespace UE::Cameras;
97 Объявляет — FCameraRigAssetBuilder Builder(InBuildContext);
98 Вызывает Builder.BuildCameraRig(this)
```

<a id="sym-104462"></a>

## UCameraRigAsset::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 101 · function

```
void UCameraRigAsset::DirtyBuildStatus()
```

Выполняет присваивание BuildStatus из ECameraBuildStatus::Dirty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в BuildStatus значение ECameraBuildStatus::Dirty
```

<a id="sym-104463"></a>

## UCameraRigAsset::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 106 · function

```
void UCameraRigAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 106–125

```
108 Ветка препроцессора — #if WITH_EDITOR
110   Объявляет — const bool bIsUserObject = !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject);
111   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
112     Объявляет — const bool bIsEditorAutoSave = ObjectSaveContext.IsFromAutoSave();
113     Ветка препроцессора — #else
114       Объявляет — const bool bIsEditorAutoSave = ((ObjectSaveContext.GetSaveFlags() & SAVE_FromAutosave) != 0);
116   Если (bIsUserObject && !bIsEditorAutoSave)
119     Вызывает BuildCameraRig()
124 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-104464"></a>

## UCameraRigAsset::GatherPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 129 · function

```
void UCameraRigAsset::GatherPackages(FCameraRigPackages & OutPackages) const
```

AST · строки 129–156

```
131 Объявляет — TArray<UCameraNode*> NodeStack;
132 Если (RootNode)
134   Вызывает NodeStack.Add(RootNode)
136 Цикл с условием — while (!NodeStack.IsEmpty())
138   Объявляет — UCameraNode* CurrentNode = NodeStack.Pop();
139   Объявляет — const UPackage* CurrentPackage = CurrentNode->GetOutermost();
140   Вызывает OutPackages.AddUnique(CurrentPackage)
142   Если (IAssetReferenceCameraNode* AssetReferencer = Cast<IAssetReferenceCameraNode>(CurrentNode))
144     Вызывает AssetReferencer->GatherPackages(OutPackages)
147   Объявляет — FCameraNodeChildrenView CurrentChildren = CurrentNode->GetChildren();
148   Перебор — for (UCameraNode* CurrentChild : ReverseIterate(CurrentChildren))
150     Если (CurrentChild)
152       Вызывает NodeStack.Add(CurrentChild)
```

<a id="sym-104465"></a>

## UCameraRigAsset::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 158 · function

```
void UCameraRigAsset::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 158–170

```
160 Если (InGraphName == NodeTreeGraphName)
162   Записывает в NodePosX значение NodeGraphNodePos.X
163   Записывает в NodePosY значение NodeGraphNodePos.Y
165 Иначе
165   Если (InGraphName == TransitionsGraphName)
167     Записывает в NodePosX значение TransitionGraphNodePos.X
168     Записывает в NodePosY значение TransitionGraphNodePos.Y
```

<a id="sym-104466"></a>

## UCameraRigAsset::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 172 · function

```
void UCameraRigAsset::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 172–186

```
174 Вызывает Modify(bMarkDirty)
176 Если (InGraphName == NodeTreeGraphName)
178   Записывает в NodeGraphNodePos.X значение NodePosX
179   Записывает в NodeGraphNodePos.Y значение NodePosY
181 Иначе
181   Если (InGraphName == TransitionsGraphName)
183     Записывает в TransitionGraphNodePos.X значение NodePosX
184     Записывает в TransitionGraphNodePos.Y значение NodePosY
```

<a id="sym-104467"></a>

## UCameraRigAsset::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 188 · function

```
EObjectTreeGraphObjectSupportFlags UCameraRigAsset::GetSupportFlags(FName InGraphName) const
```

AST · строки 188–191

```
190 Возвращает EObjectTreeGraphObjectSupportFlags::CommentText
```

<a id="sym-104468"></a>

## UCameraRigAsset::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 193 · function

```
const FString & UCameraRigAsset::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 193–206

```
195 Если (InGraphName == NodeTreeGraphName)
197   Возвращает NodeGraphNodeComment
199 Иначе
199   Если (InGraphName == TransitionsGraphName)
201     Возвращает TransitionGraphNodeComment
204 Объявляет — static FString InvalidString;
205 Возвращает InvalidString
```

<a id="sym-104469"></a>

## UCameraRigAsset::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 208 · function

```
void UCameraRigAsset::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 208–220

```
210 Вызывает Modify()
212 Если (InGraphName == NodeTreeGraphName)
214   Записывает в NodeGraphNodeComment значение NewComment
216 Иначе
216   Если (InGraphName == TransitionsGraphName)
218     Записывает в TransitionGraphNodeComment значение NewComment
```

<a id="sym-104470"></a>

## UCameraRigAsset::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 222 · function

```
void UCameraRigAsset::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

AST · строки 222–225

```
224 Записывает в OutName значение FText::FromString(GetName())
```

<a id="sym-104471"></a>

## UCameraRigAsset::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 227 · function

```
void UCameraRigAsset::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

AST · строки 227–237

```
229 Если (InGraphName == NodeTreeGraphName)
231   Вызывает OutObjects.Append(AllNodeTreeObjects)
233 Иначе
233   Если (InGraphName == TransitionsGraphName)
235     Вызывает OutObjects.Append(AllTransitionsObjects)
```

<a id="sym-104472"></a>

## UCameraRigAsset::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 239 · function

```
void UCameraRigAsset::AddConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 239–257

```
241 Объявляет — using namespace UE::Cameras;
243 Вызывает Modify()
245 Если (InGraphName == NodeTreeGraphName)
247   Объявляет — const int32 Index = AllNodeTreeObjects.AddUnique(InObject);
248   Вызывает ensure(Index == AllNodeTreeObjects.Num() - 1)
249   Вызывает EventHandlers.Notify(&ICameraRigAssetEventHandler::OnObjectAddedToGraph, NodeTreeGraphName, InObject)
251 Иначе
251   Если (InGraphName == TransitionsGraphName)
253     Объявляет — const int32 Index = AllTransitionsObjects.AddUnique(InObject);
254     Вызывает ensure(Index == AllTransitionsObjects.Num() - 1)
255     Вызывает EventHandlers.Notify(&ICameraRigAssetEventHandler::OnObjectAddedToGraph, TransitionsGraphName, InObject)
```

<a id="sym-104473"></a>

## UCameraRigAsset::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 259 · function

```
void UCameraRigAsset::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 259–277

```
261 Объявляет — using namespace UE::Cameras;
263 Вызывает Modify()
265 Если (InGraphName == NodeTreeGraphName)
267   Объявляет — const int32 NumRemoved = AllNodeTreeObjects.Remove(InObject);
268   Вызывает ensure(NumRemoved == 1)
269   Вызывает EventHandlers.Notify(&ICameraRigAssetEventHandler::OnObjectRemovedFromGraph, NodeTreeGraphName, InObject)
271 Иначе
271   Если (InGraphName == TransitionsGraphName)
273     Объявляет — const int32 NumRemoved = AllTransitionsObjects.Remove(InObject);
274     Вызывает ensure(NumRemoved == 1)
275     Вызывает EventHandlers.Notify(&ICameraRigAssetEventHandler::OnObjectRemovedFromGraph, TransitionsGraphName, InObject)
```

<a id="sym-104474"></a>

## UCameraRigAsset::GetAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 281 · function

```
void UCameraRigAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 281–314

```
283 Объявляет — const UEnum* VariableTypeEnum = StaticEnum<ECameraVariableType>();
284 Перебор — for (const UCameraObjectInterfaceBlendableParameter* BlendableParameter : Interface.BlendableParameters)
286   Если (BlendableParameter)
288     Объявляет — FAssetRegistryTag BlendableParameterTag;
289     Записывает в BlendableParameterTag.Name значение FName(BlendableParameter->InterfaceParameterName)
290     Записывает в BlendableParameterTag.Value значение VariableTypeEnum->GetNameStringByValue((int64)BlendableParameter->VariableType)
291     Записывает в BlendableParameterTag.Type значение FAssetRegistryTag::TT_Alphabetical
292     Вызывает Context.AddTag(BlendableParameterTag)
296 Объявляет — const UEnum* ContextDataTypeEnum = StaticEnum<ECameraContextDataType>();
297 Перебор — for (const UCameraObjectInterfaceDataParameter* DataParameter : Interface.DataParameters)
299   Если (DataParameter)
301     Объявляет — FAssetRegistryTag DataParameterTag;
302     Записывает в DataParameterTag.Name значение FName(DataParameter->InterfaceParameterName)
303     Записывает в DataParameterTag.Value значение ContextDataTypeEnum->GetNameStringByValue((int64)DataParameter->DataType)
304     Если (DataParameter->DataContainerType == ECameraContextDataContainerType::Array)
306       Обновляет DataParameterTag.Value операцией += с TEXT("[]")
308     Записывает в DataParameterTag.Type значение FAssetRegistryTag::TT_Alphabetical
309     Вызывает Context.AddTag(DataParameterTag)
313 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-104475"></a>

## UCameraRigAsset::GetAssetRegistryTagMetadata

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAsset.cpp, строка 318 · function

```
void UCameraRigAsset::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

Передаёт управление Super::GetAssetRegistryTagMetadata с аргументами OutMetadata. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
```

<a id="sym-104476"></a>

## FCameraRigAssetReference::FCameraRigAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 14 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCameraRigAssetReference::FCameraRigAssetReference()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-104477"></a>

## FCameraRigAssetReference::FCameraRigAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 18 · function

```
FCameraRigAssetReference::FCameraRigAssetReference(UCameraRigAsset * InCameraRig)
```

AST · строки 18–21

```
19 Инициализирует — : CameraRig(InCameraRig)
20 Пустое тело функции.
```

<a id="sym-104478"></a>

## FCameraRigAssetReference::GetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 25 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const UBaseCameraObject * FCameraRigAssetReference::GetCameraObject() const
```

AST · строки 25–28

```
27 Возвращает CameraRig
```

<a id="sym-104479"></a>

## FCameraRigAssetReference::EnsureAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 30 · function

```
void FCameraRigAssetReference::EnsureAllocationInfo(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

AST · строки 30–38

```
32 Если (CameraRig)
34   Объявляет — const FCameraObjectAllocationInfo& AllocationInfo = CameraRig->AllocationInfo;
35   Вызывает OutResult.VariableTable.EnsureVariables(AllocationInfo.VariableTableInfo)
36   Вызывает OutResult.ContextDataTable.EnsureData(AllocationInfo.ContextDataTableInfo)
```

<a id="sym-104480"></a>

## FCameraRigAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 40 · function

```
void FCameraRigAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,bool bDrivenOnly) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutVariableTable, nullptr, bDrivenOnly, false. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает ApplyParameterOverridesImpl(&OutVariableTable, nullptr, bDrivenOnly, false)
```

<a id="sym-104481"></a>

## FCameraRigAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 45 · function

```
void FCameraRigAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,UE::Cameras::FCameraContextDataTable & OutContextDataTable,bool bDrivenOnly) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutVariableTable, &OutContextDataTable, bDrivenOnly, false. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ApplyParameterOverridesImpl(&OutVariableTable, &OutContextDataTable, bDrivenOnly, false)
```

<a id="sym-104482"></a>

## FCameraRigAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 50 · function

```
void FCameraRigAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraNodeEvaluationResult & OutResult,bool bDrivenOnly) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutResult.VariableTable, &OutResult.ContextDataTable, bDrivenOnly, false. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает ApplyParameterOverridesImpl(&OutResult.VariableTable, &OutResult.ContextDataTable, bDrivenOnly, false)
```

<a id="sym-104483"></a>

## FCameraRigAssetReference::ApplyParameterOverridesAndDefaults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 55 · function

```
void FCameraRigAssetReference::ApplyParameterOverridesAndDefaults(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutResult.VariableTable, &OutResult.ContextDataTable, false, true. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ApplyParameterOverridesImpl(&OutResult.VariableTable, &OutResult.ContextDataTable, false, true)
```

<a id="sym-104484"></a>

## FCameraRigAssetReference::ApplyParameterOverridesImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 60 · function

```
void FCameraRigAssetReference::ApplyParameterOverridesImpl(UE::Cameras::FCameraVariableTable * OutVariableTable,UE::Cameras::FCameraContextDataTable * OutContextDataTable,bool bDrivenOnly,bool bApplyUnwrittenDefaults) const
```

AST · строки 60–74

```
62 Объявляет — using namespace UE::Cameras;
64 Если (CameraRig)
66   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(OutVariableTable, OutContextDataTable);
67   Записывает в Helper.bDrivenOnly значение bDrivenOnly
68   Вызывает Helper.ApplyParameterOverrides(CameraRig, Parameters)
69   Если (bApplyUnwrittenDefaults)
71     Вызывает Helper.ApplyParameterDefaults(CameraRig, true)
```

<a id="sym-104485"></a>

## FCameraRigAssetReference::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 76 · function

```
bool FCameraRigAssetReference::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 76–86

```
78 Если (Tag.Type == NAME_SoftObjectProperty)
80   Объявляет — FSoftObjectPtr CameraRigPath;
81   Операция — Slot << CameraRigPath
82   Записывает в CameraRig значение Cast<UCameraRigAsset>(CameraRigPath.Get())
83   Возвращает true
85 Возвращает false
```

<a id="sym-104486"></a>

## FCameraRigAssetReference::PostSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigAssetReference.cpp, строка 88 · function

```
void FCameraRigAssetReference::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 88–153

```
90 Если (Ar.IsLoading())
92   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Make a property bag with the legacy overrides, and then set the values in it. bool bHasAnyLegacyOverride = false;
96   Объявляет — TArray<FPropertyBagPropertyDesc> LegacyParameterProperties;
97   Объявляет — TArray<FCameraObjectInterfaceParameterMetaData> LegacyParameterMetaData;
99   Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ for (F##ValueName##CameraRigParameterOverride& ParameterOverride : ParameterOverrides_DEPRECATED.ValueName##Overrides)\ {\ FName PropertyName(ParameterOverride.InterfaceParameterName);\ EPropertyBagPropertyType PropertyType = EPropertyBagPropertyType::Struct;\ const UObject* PropertyTypeObject = F##ValueName##CameraParameter::StaticStruct();\ FPropertyBagPropertyDesc LegacyParameterProperty(PropertyName, PropertyType, PropertyTypeObject);\ LegacyParameterProperty.ID = ParameterOverride.InterfaceParameterGuid;\ LegacyParameterProperties.Add(LegacyParameterProperty);\ FCameraObjectInterfaceParameterMetaData MetaData;\ MetaData.ParameterGuid = ParameterOverride.InterfaceParameterGuid;\ MetaData.bIsOverridden_DEPRECATED = true;\ LegacyParameterMetaData.Add(MetaData);\ bHasAnyLegacyOverride = true;\ }
114   Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
115   Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
117   Если (bHasAnyLegacyOverride)
119     Записывает в Parameters значение FInstancedOverridablePropertyBag()
120     Вызывает Parameters.AddProperties(LegacyParameterProperties)
122     Записывает в ParameterMetaData значение LegacyParameterMetaData
124     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ for (F##ValueName##CameraRigParameterOverride& ParameterOverride : ParameterOverrides_DEPRECATED.ValueName##Overrides)\ {\ FName PropertyName(ParameterOverride.InterfaceParameterName);\ Parameters.SetValueStruct<F##ValueName##CameraParameter>(PropertyName, ParameterOverride.Value);\ }
130     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
131     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
133     Записывает в ParameterOverrides_DEPRECATED значение FCameraRigParameterOverrides()
136   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!ParameterOverrideGuids_DEPRECATED.IsEmpty())
140   Перебор — for (const FGuid& Guid : ParameterOverrideGuids_DEPRECATED)
142     Объявляет — FCameraObjectInterfaceParameterMetaData MetaData;
143     Записывает в MetaData.ParameterGuid значение Guid
144     Записывает в MetaData.bIsOverridden_DEPRECATED значение true
145     Вызывает ParameterMetaData.Add(MetaData)
148   Вызывает ParameterOverrideGuids_DEPRECATED.Reset()
152 Вызывает FBaseCameraObjectReference::PostSerialize(Ar)
```

<a id="sym-104487"></a>

## UE::Cameras::FCameraRigCombinationRegistry::FCameraRigCombinationKey::FCameraRigCombinationKey

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 16 · function

```
UE::Cameras::FCameraRigCombinationRegistry::FCameraRigCombinationKey::FCameraRigCombinationKey(TArrayView<const UCameraRigAsset * > InCombination)
```

Границы Ctags · строки 16–26

```
18 Записывает в CachedHash значение 0
19 Перебор — for (const UCameraRigAsset* CameraRig : InCombination)
21   Вызывает ensure(CameraRig)
22   Объявляет — TWeakObjectPtr<const UCameraRigAsset> WeakCameraRig(CameraRig);
23   Записывает в CachedHash значение HashCombine(CachedHash, GetTypeHash(WeakCameraRig))
24   Вызывает Combination.Add(WeakCameraRig)
```

<a id="sym-104488"></a>

## UE::Cameras::FCameraRigCombinationRegistry::FindOrCreateCombination

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 28 · function

```
const UCameraRigAsset * UE::Cameras::FCameraRigCombinationRegistry::FindOrCreateCombination(TArrayView<const UCameraRigAsset * > InCombination)
```

AST · строки 28–56

```
30 Объявляет — FCameraRigCombinationKey Key(InCombination);
31 Объявляет — int32& Index = Combinations.FindOrAdd(Key, INDEX_NONE);
32 Если (Index == INDEX_NONE)
34   Записывает в Index значение CombinedCameraRigs.Find(nullptr)
35   Если (Index == INDEX_NONE)
37     Записывает в Index значение CombinedCameraRigs.Add(nullptr)
39   Вызывает check(CombinedCameraRigs.IsValidIndex(Index))
41   Объявляет — UCameraRigAsset* NewCombinedCameraRig = NewObject<UCameraRigAsset>();
42   Объявляет — UCombinedCameraRigsCameraNode* PrefabNode = NewObject<UCombinedCameraRigsCameraNode>(NewCombinedCameraRig);
44   Перебор — for (const UCameraRigAsset* IndividualCameraRig : InCombination)
46     Вызывает PrefabNode->CameraRigReferences.Add(const_cast<UCameraRigAsset*>(IndividualCameraRig))
48     Вызывает NewCombinedCameraRig->AllocationInfo.Append(IndividualCameraRig->AllocationInfo)
51   Записывает в NewCombinedCameraRig->RootNode значение PrefabNode
53   Записывает в CombinedCameraRigs[Index] значение NewCombinedCameraRig
55 Возвращает CombinedCameraRigs[Index]
```

<a id="sym-104489"></a>

## UE::Cameras::FCameraRigCombinationRegistry::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 58 · function

```
void UE::Cameras::FCameraRigCombinationRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами CombinedCameraRigs. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Collector.AddReferencedObjects(CombinedCameraRigs)
```

<a id="sym-104490"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 69 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnGetChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-104491"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 70 · prototype

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104500)

<a id="sym-104492"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 71 · prototype

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104499)

<a id="sym-104493"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 72 · prototype

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104501)

<a id="sym-104494"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 75 · prototype

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104503)

<a id="sym-104495"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 80 · prototype

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::ApplyParameterOverrides(FCameraVariableTable & OutVariableTable,bool bDrivenOnly)
```

[Разбор связанной реализации](symbols-0105.md#sym-104502)

<a id="sym-104496"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 90 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(int32,CameraRigIndex)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-104497"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 91 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FString,CameraRigName)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-104498"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 94 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FCombinedCameraRigCameraDebugBlock)
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами CameraRigRootEvaluators. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–99

```
98 Возвращает FCameraNodeEvaluatorChildrenView(CameraRigRootEvaluators)
```

<a id="sym-104499"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 101 · function

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 101–118

```
103 Объявляет — const UCombinedCameraRigsCameraNode* CombinedRigsNode = GetCameraNodeAs<UCombinedCameraRigsCameraNode>();
104 Перебор — for (const FCameraRigAssetReference& IndividualCameraRigReference : CombinedRigsNode->CameraRigReferences)
106   Если (const UCameraRigAsset* CameraRig = IndividualCameraRigReference.GetCameraRig())
108     Если (CameraRig->RootNode)
110       Объявляет — FCameraNodeEvaluator* CameraRigRootEvaluator = Params.BuildEvaluator(CameraRig->RootNode);
111       Если (CameraRigRootEvaluator)
113         Вызывает CameraRigRootEvaluators.Add(CameraRigRootEvaluator)
```

<a id="sym-104500"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 120 · function

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Передаёт управление ApplyParameterOverrides с аргументами OutResult.VariableTable, false. Сам вызов записан как отдельная инструкция.

AST · строки 120–124

```
123 Вызывает ApplyParameterOverrides(OutResult.VariableTable, false)
```

<a id="sym-104501"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 126 · function

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 126–135

```
129 Вызывает ApplyParameterOverrides(OutResult.VariableTable, true)
131 Перебор — for (FCameraNodeEvaluator* CameraRigRootEvaluator : CameraRigRootEvaluators)
133   Вызывает CameraRigRootEvaluator->Run(Params, OutResult)
```

<a id="sym-104502"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 137 · function

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::ApplyParameterOverrides(FCameraVariableTable & OutVariableTable,bool bDrivenOnly)
```

AST · строки 137–144

```
139 Объявляет — const UCombinedCameraRigsCameraNode* CombinedRigsNode = GetCameraNodeAs<UCombinedCameraRigsCameraNode>();
140 Перебор — for (const FCameraRigAssetReference& IndividualCameraRigReference : CombinedRigsNode->CameraRigReferences)
142   Вызывает IndividualCameraRigReference.ApplyParameterOverrides(OutVariableTable, bDrivenOnly)
```

<a id="sym-104503"></a>

## UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 148 · function

```
void UE::Cameras::FCombinedCameraRigsCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 148–178

```
151 Цикл — for (int32 Index = 0; Index < CameraRigRootEvaluators.Num(); ++Index)
153   Объявляет — FCameraNodeEvaluator* CameraRigRootEvaluator(CameraRigRootEvaluators[Index]);
154   Если (!CameraRigRootEvaluator)
156     Переходит к следующей итерации — continue;
159   Объявляет — FString CameraRigName;
160   Если (const UCameraNode* CameraRigRootNode = CameraRigRootEvaluator->GetCameraNode())
162     Если (const UCameraRigAsset* CameraRig = CameraRigRootNode->GetTypedOuter<UCameraRigAsset>())
164       Записывает в CameraRigName значение CameraRig->GetName()
168   Объявляет — FCombinedCameraRigCameraDebugBlock& ChildBlock = Builder.StartChildDebugBlock<FCombinedCameraRigCameraDebugBlock>();
169   Записывает в ChildBlock.CameraRigIndex значение Index
170   Записывает в ChildBlock.CameraRigName значение CameraRigName
172   Вызывает CameraRigRootEvaluator->BuildDebugBlocks(Params, Builder)
174   Вызывает Builder.EndChildDebugBlock()
177 Вызывает Builder.SkipChildren()
```

<a id="sym-104504"></a>

## UE::Cameras::FCombinedCameraRigCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 180 · function

```
void UE::Cameras::FCombinedCameraRigCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 180–183

```
182 Вызывает Renderer.AddText(TEXT("{cam_passive}[%d] {cam_notice}%s{cam_default}\n"), CameraRigIndex + 1, *CameraRigName)
```

<a id="sym-104505"></a>

## UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 189 · function

```
void UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs(const UCameraRigAsset * InCameraRig,TArray<const UCameraRigAsset * > & OutCameraRigs)
```

AST · строки 189–210

```
191 Если (!InCameraRig)
193   Завершает вызов без значения
196 Если (const UCombinedCameraRigsCameraNode* CameraRigCombinationNode = Cast<UCombinedCameraRigsCameraNode>(InCameraRig->RootNode))
198   Перебор — for (const FCameraRigAssetReference& CameraRigReference : CameraRigCombinationNode->CameraRigReferences)
200     Если (const UCameraRigAsset* CameraRig = CameraRigReference.GetCameraRig())
202       Вызывает OutCameraRigs.Add(CameraRig)
206 Иначе
208   Вызывает OutCameraRigs.Add(InCameraRig)
```

<a id="sym-104506"></a>

## UCombinedCameraRigsCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.cpp, строка 212 · function

```
FCameraNodeEvaluatorPtr UCombinedCameraRigsCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 212–216

```
214 Объявляет — using namespace UE::Cameras;
215 Возвращает Builder.BuildEvaluator<FCombinedCameraRigsCameraNodeEvaluator>()
```

<a id="sym-104507"></a>

## UE::Cameras::FCameraRigCombinationRegistry::FindOrCreateCombination

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 19 · prototype

```
const UCameraRigAsset * UE::Cameras::FCameraRigCombinationRegistry::FindOrCreateCombination(TArrayView<const UCameraRigAsset * > InCombination)
```

[Разбор связанной реализации](symbols-0105.md#sym-104488)

<a id="sym-104508"></a>

## UE::Cameras::FCameraRigCombinationRegistry::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 21 · prototype

```
void UE::Cameras::FCameraRigCombinationRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104489)

<a id="sym-104509"></a>

## UE::Cameras::FCameraRigCombinationRegistry::FCameraRigCombinationKey::FCameraRigCombinationKey

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 29 · prototype

```
UE::Cameras::FCameraRigCombinationRegistry::FCameraRigCombinationKey::FCameraRigCombinationKey(TArrayView<const UCameraRigAsset * > InCombination)
```

[Разбор связанной реализации](symbols-0105.md#sym-104487)

<a id="sym-104510"></a>

## UE::Cameras::GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 34 · function

```
uint32 UE::Cameras::GetTypeHash(const FCameraRigCombinationKey & Key)
```

AST · строки 34–37

```
36 Возвращает Key.CachedHash
```

<a id="sym-104511"></a>

## UE::Cameras::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 39 · function

```
bool UE::Cameras::operator ==(const FCameraRigCombinationKey & A,const FCameraRigCombinationKey & B)
```

Результат определяет оператор == для левого операнда A.Combination и правого операнда B.Combination.

AST · строки 39–42

```
41 Возвращает A.Combination == B.Combination
```

<a id="sym-104512"></a>

## UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 59 · prototype

```
void UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs(const UCameraRigAsset * InCameraRig,TArray<const UCameraRigAsset * > & OutCameraRigs)
```

[Разбор связанной реализации](symbols-0105.md#sym-104505)

<a id="sym-104513"></a>

## UCombinedCameraRigsCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigCombinationRegistry.h, строка 64 · prototype

```
FCameraNodeEvaluatorPtr UCombinedCameraRigsCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104506)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-104514"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 11 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraRigJoint & RigJoint)
```

Границы Ctags · строки 11–16

```
13 Операция — Ar << RigJoint.VariableID
14 Операция — Ar << RigJoint.Transform
15 Возвращает Ar
```

<a id="sym-104515"></a>

## UE::Cameras::FCameraRigJoints::AddJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 18 · function

```
void UE::Cameras::FCameraRigJoints::AddJoint(const FCameraRigJoint & InJoint)
```

Передаёт управление Joints.Add с аргументами InJoint. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Joints.Add(InJoint)
```

<a id="sym-104516"></a>

## UE::Cameras::FCameraRigJoints::AddJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 23 · function

```
void UE::Cameras::FCameraRigJoints::AddJoint(const FCameraVariableDefinition & InVariableDefinition,const FTransform3d & InTransform)
```

Передаёт управление AddJoint с аргументами FCameraRigJoint{ InVariableDefinition.VariableID, InTransform }. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает AddJoint(FCameraRigJoint{ InVariableDefinition.VariableID, InTransform })
```

<a id="sym-104517"></a>

## UE::Cameras::FCameraRigJoints::AddYawPitchJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 28 · function

```
void UE::Cameras::FCameraRigJoints::AddYawPitchJoint(const FTransform3d & InTransform)
```

AST · строки 28–31

```
30 Вызывает AddJoint(FBuiltInCameraVariables::Get().YawPitchDefinition, InTransform)
```

<a id="sym-104518"></a>

## UE::Cameras::FCameraRigJoints::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 33 · function

```
void UE::Cameras::FCameraRigJoints::Reset()
```

Передаёт управление Joints.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Joints.Reset()
```

<a id="sym-104519"></a>

## UE::Cameras::FCameraRigJoints::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 38 · function

```
void UE::Cameras::FCameraRigJoints::Serialize(FArchive & Ar)
```

AST · строки 38–41

```
40 Операция — Ar << Joints
```

<a id="sym-104520"></a>

## UE::Cameras::FCameraRigJoints::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 43 · function

```
void UE::Cameras::FCameraRigJoints::OverrideAll(const FCameraRigJoints & OtherJoints)
```

Выполняет присваивание Joints из OtherJoints.Joints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в Joints значение OtherJoints.Joints
```

<a id="sym-104521"></a>

## UE::Cameras::FCameraRigJoints::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigJoints.cpp, строка 48 · function

```
void UE::Cameras::FCameraRigJoints::LerpAll(const FCameraRigJoints & ToJoints,float BlendFactor)
```

AST с фрагментами · строки 48–96

```
50 Объявляет — const bool bFlipOldNewJoints = (BlendFactor >= 0.5f);
54 Операция — using FFlaggedJoints = TTuple<FCameraRigJoint, bool>;
55 Объявляет — TMap<FCameraVariableID, FFlaggedJoints> JointsPerVariable;
56 Объявляет — const bool bKeepExistingJoints = !bFlipOldNewJoints;
57 Перебор — for (const FCameraRigJoint& Joint : Joints)
59   Вызывает JointsPerVariable.Add(Joint.VariableID, { Joint, bKeepExistingJoints })
64 Перебор — for (const FCameraRigJoint& OtherJoint : ToJoints.Joints)
66   Если (FFlaggedJoints* FlaggedJoint = JointsPerVariable.Find(OtherJoint.VariableID))
68     Объявляет — FCameraRigJoint& Joint = FlaggedJoint->Key;
70     Объявляет — FTransform3d OutTransform;
71     Вызывает OutTransform.SetLocation(FMath::Lerp(Joint.Transform.GetLocation(), OtherJoint.Transform.GetLocation(), BlendFactor))
72     Вызывает OutTransform.SetRotation(FMath::Lerp(Joint.Transform.GetRotation(), OtherJoint.Transform.GetRotation(), BlendFactor))
73     Вызывает OutTransform.SetScale3D(FMath::Lerp(Joint.Transform.GetScale3D(), OtherJoint.Transform.GetScale3D(), BlendFactor))
75     Записывает в Joint.Transform значение OutTransform
77     Записывает в FlaggedJoint->Value значение true
79   Иначе
79     Если (bFlipOldNewJoints)
81       Вызывает JointsPerVariable.Add(OtherJoint.VariableID, { OtherJoint, true })
87 Вызывает Joints.Reset()
88 Перебор — for (auto& Pair : JointsPerVariable)
90   Объявляет — const FFlaggedJoints& FlaggedJoint(Pair.Value);
91   Если (FlaggedJoint.Value)
93     Вызывает Joints.Add(FlaggedJoint.Key)
```

<a id="sym-104522"></a>

## UCameraRigProxyAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigProxyAsset.cpp, строка 9 · function

```
void UCameraRigProxyAsset::PostLoad()
```

AST · строки 9–17

```
11 Вызывает Super::PostLoad()
13 Если (!Guid.IsValid())
15   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104523"></a>

## UCameraRigProxyAsset::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigProxyAsset.cpp, строка 19 · function

```
void UCameraRigProxyAsset::PostInitProperties()
```

AST · строки 19–28

```
21 Вызывает Super::PostInitProperties()
23 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_WasLoaded) && !Guid.IsValid())
26   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104524"></a>

## UCameraRigProxyAsset::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigProxyAsset.cpp, строка 30 · function

```
void UCameraRigProxyAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 30–38

```
32 Вызывает Super::PostDuplicate(DuplicateMode)
34 Если (DuplicateMode == EDuplicateMode::Normal)
36   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104525"></a>

## FCameraRigProxyRedirectTable::ResolveProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigProxyRedirectTable.cpp, строка 7 · function

```
UCameraRigAsset * FCameraRigProxyRedirectTable::ResolveProxy(const FCameraRigProxyResolveParams & InParams) const
```

AST · строки 7–19

```
9 Вызывает ensure(InParams.CameraRigProxy)
11 Перебор — for (const FCameraRigProxyRedirectTableEntry& Entry : Entries)
13   Если (InParams.CameraRigProxy == Entry.CameraRigProxy)
15     Возвращает Entry.CameraRig
18 Возвращает nullptr
```

<a id="sym-104526"></a>

## UCameraRigTransitionCondition::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 15 · function

```
void UCameraRigTransitionCondition::PostLoad()
```

AST · строки 15–30

```
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Если (GraphNodePosX_DEPRECATED != 0 || GraphNodePosY_DEPRECATED != 0)
21     Записывает в GraphNodePos значение FIntVector2(GraphNodePosX_DEPRECATED, GraphNodePosY_DEPRECATED)
23     Записывает в GraphNodePosX_DEPRECATED значение 0
24     Записывает в GraphNodePosY_DEPRECATED значение 0
29 Вызывает Super::PostLoad()
```

<a id="sym-104527"></a>

## UCameraRigTransitionCondition::TransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 32 · function

```
bool UCameraRigTransitionCondition::TransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

Возвращает результат OnTransitionMatches с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает OnTransitionMatches(Params)
```

<a id="sym-104528"></a>

## UCameraRigTransitionCondition::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 37 · function

```
void UCameraRigTransitionCondition::Build(FCameraObjectBuildContext & BuildContext)
```

Передаёт управление OnBuild с аргументами BuildContext. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает OnBuild(BuildContext)
```

<a id="sym-104529"></a>

## UCameraRigTransitionCondition::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 44 · function

```
void UCameraRigTransitionCondition::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 44–48

```
46 Записывает в NodePosX значение GraphNodePos.X
47 Записывает в NodePosY значение GraphNodePos.Y
```

<a id="sym-104530"></a>

## UCameraRigTransitionCondition::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 50 · function

```
void UCameraRigTransitionCondition::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 50–56

```
52 Вызывает Modify(bMarkDirty)
54 Записывает в GraphNodePos.X значение NodePosX
55 Записывает в GraphNodePos.Y значение NodePosY
```

<a id="sym-104531"></a>

## UCameraRigTransitionCondition::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 58 · function

```
const FString & UCameraRigTransitionCondition::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 58–61

```
60 Возвращает GraphNodeComment
```

<a id="sym-104532"></a>

## UCameraRigTransitionCondition::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 63 · function

```
void UCameraRigTransitionCondition::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 63–68

```
65 Вызывает Modify()
67 Записывает в GraphNodeComment значение NewComment
```

<a id="sym-104533"></a>

## UCameraRigTransition::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 72 · function

```
void UCameraRigTransition::PostLoad()
```

AST · строки 72–87

```
74 Ветка препроцессора — #if WITH_EDITORONLY_DATA
76   Если (GraphNodePosX_DEPRECATED != 0 || GraphNodePosY_DEPRECATED != 0)
78     Записывает в GraphNodePos значение FIntVector2(GraphNodePosX_DEPRECATED, GraphNodePosY_DEPRECATED)
80     Записывает в GraphNodePosX_DEPRECATED значение 0
81     Записывает в GraphNodePosY_DEPRECATED значение 0
86 Вызывает Super::PostLoad()
```

<a id="sym-104534"></a>

## UCameraRigTransition::AllConditionsMatch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 89 · function

```
bool UCameraRigTransition::AllConditionsMatch(const FCameraRigTransitionConditionMatchParams & Params) const
```

AST · строки 89–100

```
91 Перебор — for (const UCameraRigTransitionCondition* Condition : Conditions)
93   Если (Condition && !Condition->TransitionMatches(Params))
95     Возвращает false
99 Возвращает true
```

<a id="sym-104535"></a>

## UCameraRigTransition::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 102 · function

```
void UCameraRigTransition::Build(FCameraObjectBuildContext & BuildContext)
```

AST · строки 102–128

```
104 Если (Blend)
106   Вызывает Blend->Build(BuildContext)
108 Иначе
110   Вызывает BuildContext.BuildLog.AddMessage( EMessageSeverity::Error, this, LOCTEXT("NullBlendError", "No blend defined on transition. To make a straight-cut transition, use the Pop blend."))
115 Перебор — for (UCameraRigTransitionCondition* Condition : Conditions)
117   Если (Condition)
119     Вызывает Condition->Build(BuildContext)
121   Иначе
123     Вызывает BuildContext.BuildLog.AddMessage( EMessageSeverity::Error, this, LOCTEXT("NullConditionError", "Found an invalid transition condition."))
```

<a id="sym-104536"></a>

## UCameraRigTransition::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 132 · function

```
void UCameraRigTransition::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 132–136

```
134 Записывает в NodePosX значение GraphNodePos.X
135 Записывает в NodePosY значение GraphNodePos.Y
```

<a id="sym-104537"></a>

## UCameraRigTransition::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 138 · function

```
void UCameraRigTransition::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 138–144

```
140 Вызывает Modify(bMarkDirty)
142 Записывает в GraphNodePos.X значение NodePosX
143 Записывает в GraphNodePos.Y значение NodePosY
```

<a id="sym-104538"></a>

## UCameraRigTransition::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 146 · function

```
const FString & UCameraRigTransition::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 146–149

```
148 Возвращает GraphNodeComment
```

<a id="sym-104539"></a>

## UCameraRigTransition::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraRigTransition.cpp, строка 151 · function

```
void UCameraRigTransition::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 151–156

```
153 Вызывает Modify()
155 Записывает в GraphNodeComment значение NewComment
```

<a id="sym-104540"></a>

## UCameraShakeAsset::BuildCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 14 · function

```
void UCameraShakeAsset::BuildCameraShake()
```

AST · строки 14–22

```
16 Объявляет — using namespace UE::Cameras;
18 Объявляет — FCameraBuildLog BuildLog;
19 Вызывает BuildLog.SetForwardMessagesToLogging(true)
20 Объявляет — FCameraBuildContext BuildContext(BuildLog);
21 Вызывает BuildCameraShake(BuildContext)
```

<a id="sym-104541"></a>

## UCameraShakeAsset::BuildCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 24 · function

```
void UCameraShakeAsset::BuildCameraShake(UE::Cameras::FCameraBuildContext & InBuildContext)
```

AST · строки 24–30

```
26 Объявляет — using namespace UE::Cameras;
28 Объявляет — FCameraShakeAssetBuilder Builder(InBuildContext);
29 Вызывает Builder.BuildCameraShake(this)
```

<a id="sym-104542"></a>

## UCameraShakeAsset::GetRootNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 32 · function

```
UCameraNode * UCameraShakeAsset::GetRootNode()
```

AST · строки 32–35

```
34 Возвращает RootNode
```

<a id="sym-104543"></a>

## UCameraShakeAsset::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 37 · function

```
void UCameraShakeAsset::DirtyBuildStatus()
```

Выполняет присваивание BuildStatus из ECameraBuildStatus::Dirty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в BuildStatus значение ECameraBuildStatus::Dirty
```

<a id="sym-104544"></a>

## UCameraShakeAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 42 · function

```
void UCameraShakeAsset::PostLoad()
```

AST · строки 42–50

```
44 Вызывает Super::PostLoad()
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Вызывает UpgradeInterfaceConnections(this, NAME_None)
```

<a id="sym-104545"></a>

## UCameraShakeAsset::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 52 · function

```
void UCameraShakeAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 52–71

```
54 Ветка препроцессора — #if WITH_EDITOR
56   Объявляет — const bool bIsUserObject = !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject);
57   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
58     Объявляет — const bool bIsEditorAutoSave = ObjectSaveContext.IsFromAutoSave();
59     Ветка препроцессора — #else
60       Объявляет — const bool bIsEditorAutoSave = ((ObjectSaveContext.GetSaveFlags() & SAVE_FromAutosave) != 0);
62   Если (bIsUserObject && !bIsEditorAutoSave)
65     Вызывает BuildCameraShake()
70 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-104546"></a>

## UCameraShakeAsset::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 75 · function

```
void UCameraShakeAsset::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 75–79

```
77 Записывает в NodePosX значение GraphNodePos.X
78 Записывает в NodePosY значение GraphNodePos.Y
```

<a id="sym-104547"></a>

## UCameraShakeAsset::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 81 · function

```
void UCameraShakeAsset::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 81–87

```
83 Вызывает Modify(bMarkDirty)
85 Записывает в GraphNodePos.X значение NodePosX
86 Записывает в GraphNodePos.Y значение NodePosY
```

<a id="sym-104548"></a>

## UCameraShakeAsset::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 89 · function

```
EObjectTreeGraphObjectSupportFlags UCameraShakeAsset::GetSupportFlags(FName InGraphName) const
```

AST · строки 89–92

```
91 Возвращает EObjectTreeGraphObjectSupportFlags::CommentText
```

<a id="sym-104549"></a>

## UCameraShakeAsset::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 94 · function

```
const FString & UCameraShakeAsset::GetGraphNodeCommentText(FName InGraphName) const
```

Границы Ctags · строки 94–97

```
96 Возвращает GraphNodeComment
```

<a id="sym-104550"></a>

## UCameraShakeAsset::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 99 · function

```
void UCameraShakeAsset::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

AST · строки 99–104

```
101 Вызывает Modify()
103 Записывает в GraphNodeComment значение NewComment
```

<a id="sym-104551"></a>

## UCameraShakeAsset::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 106 · function

```
void UCameraShakeAsset::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

AST · строки 106–109

```
108 Записывает в OutName значение FText::FromString(GetName())
```

<a id="sym-104552"></a>

## UCameraShakeAsset::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 111 · function

```
void UCameraShakeAsset::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

Передаёт управление OutObjects.Append с аргументами AllNodeObjects. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает OutObjects.Append(AllNodeObjects)
```

<a id="sym-104553"></a>

## UCameraShakeAsset::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 116 · function

```
void UCameraShakeAsset::AddConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 116–124

```
118 Объявляет — using namespace UE::Cameras;
120 Вызывает Modify()
122 Объявляет — const int32 Index = AllNodeObjects.AddUnique(InObject);
123 Вызывает ensure(Index == AllNodeObjects.Num() - 1)
```

<a id="sym-104554"></a>

## UCameraShakeAsset::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAsset.cpp, строка 126 · function

```
void UCameraShakeAsset::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

AST · строки 126–134

```
128 Объявляет — using namespace UE::Cameras;
130 Вызывает Modify()
132 Объявляет — const int32 NumRemoved = AllNodeObjects.Remove(InObject);
133 Вызывает ensure(NumRemoved == 1)
```

<a id="sym-104555"></a>

## FCameraShakeAssetReference::FCameraShakeAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 11 · function

```
FCameraShakeAssetReference::FCameraShakeAssetReference()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-104556"></a>

## FCameraShakeAssetReference::FCameraShakeAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 15 · function

```
FCameraShakeAssetReference::FCameraShakeAssetReference(UCameraShakeAsset * InCameraShake)
```

AST · строки 15–18

```
16 Инициализирует — : CameraShake(InCameraShake)
17 Пустое тело функции.
```

<a id="sym-104557"></a>

## FCameraShakeAssetReference::GetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 20 · function

```
const UBaseCameraObject * FCameraShakeAssetReference::GetCameraObject() const
```

AST · строки 20–23

```
22 Возвращает CameraShake
```

<a id="sym-104558"></a>

## FCameraShakeAssetReference::EnsureAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 25 · function

```
void FCameraShakeAssetReference::EnsureAllocationInfo(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

AST · строки 25–33

```
27 Если (CameraShake)
29   Объявляет — const FCameraObjectAllocationInfo& AllocationInfo = CameraShake->AllocationInfo;
30   Вызывает OutResult.VariableTable.EnsureVariables(AllocationInfo.VariableTableInfo)
31   Вызывает OutResult.ContextDataTable.EnsureData(AllocationInfo.ContextDataTableInfo)
```

<a id="sym-104559"></a>

## FCameraShakeAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 35 · function

```
void FCameraShakeAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,bool bDrivenOnly) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutVariableTable, nullptr, bDrivenOnly, false. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ApplyParameterOverridesImpl(&OutVariableTable, nullptr, bDrivenOnly, false)
```

<a id="sym-104560"></a>

## FCameraShakeAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 40 · function

```
void FCameraShakeAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraVariableTable & OutVariableTable,UE::Cameras::FCameraContextDataTable & OutContextDataTable,bool bDrivenOnly) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutVariableTable, &OutContextDataTable, bDrivenOnly, false. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает ApplyParameterOverridesImpl(&OutVariableTable, &OutContextDataTable, bDrivenOnly, false)
```

<a id="sym-104561"></a>

## FCameraShakeAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 45 · function

```
void FCameraShakeAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraNodeEvaluationResult & OutResult,bool bDrivenOnly) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutResult.VariableTable, &OutResult.ContextDataTable, bDrivenOnly, false. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ApplyParameterOverridesImpl(&OutResult.VariableTable, &OutResult.ContextDataTable, bDrivenOnly, false)
```

<a id="sym-104562"></a>

## FCameraShakeAssetReference::ApplyParameterOverridesAndDefaults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 50 · function

```
void FCameraShakeAssetReference::ApplyParameterOverridesAndDefaults(UE::Cameras::FCameraNodeEvaluationResult & OutResult) const
```

Передаёт управление ApplyParameterOverridesImpl с аргументами &OutResult.VariableTable, &OutResult.ContextDataTable, false, true. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает ApplyParameterOverridesImpl(&OutResult.VariableTable, &OutResult.ContextDataTable, false, true)
```

<a id="sym-104563"></a>

## FCameraShakeAssetReference::ApplyParameterOverridesImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraShakeAssetReference.cpp, строка 55 · function

```
void FCameraShakeAssetReference::ApplyParameterOverridesImpl(UE::Cameras::FCameraVariableTable * OutVariableTable,UE::Cameras::FCameraContextDataTable * OutContextDataTable,bool bDrivenOnly,bool bApplyUnwrittenDefaults) const
```

AST · строки 55–69

```
57 Объявляет — using namespace UE::Cameras;
59 Если (CameraShake)
61   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(OutVariableTable, OutContextDataTable);
62   Записывает в Helper.bDrivenOnly значение bDrivenOnly
63   Вызывает Helper.ApplyParameterOverrides(CameraShake, Parameters)
64   Если (bApplyUnwrittenDefaults)
66     Вызывает Helper.ApplyParameterDefaults(CameraShake, true)
```

<a id="sym-104564"></a>

## UE::Cameras::FCameraSystemEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 36 · function

```
void UE::Cameras::FCameraSystemEvaluationResult::Reset()
```

AST · строки 36–43

```
38 Вызывает CameraPose.ClearAllChangedFlags()
39 Вызывает VariableTable.ClearAllWrittenThisFrameFlags()
40 Вызывает ContextDataTable.ClearAllWrittenThisFrameFlags()
41 Записывает в bIsCameraCut значение false
42 Записывает в bIsValid значение false
```

<a id="sym-104565"></a>

## UE::Cameras::FCameraSystemEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 45 · function

```
void UE::Cameras::FCameraSystemEvaluationResult::Reset(const FCameraNodeEvaluationResult & NodeResult)
```

AST · строки 45–58

```
47 Вызывает Reset()
50 Записывает в CameraPose значение NodeResult.CameraPose
52 Вызывает VariableTable.OverrideAll(NodeResult.VariableTable)
53 Вызывает ContextDataTable.OverrideAll(NodeResult.ContextDataTable)
54 Вызывает PostProcessSettings.OverrideAll(NodeResult.PostProcessSettings)
56 Записывает в bIsCameraCut значение NodeResult.bIsCameraCut
57 Записывает в bIsValid значение true
```

<a id="sym-104566"></a>

## UE::Cameras::FCameraSystemEvaluator::FCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 60 · function

```
UE::Cameras::FCameraSystemEvaluator::FCameraSystemEvaluator()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-104567"></a>

## UE::Cameras::FCameraSystemEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 64 · function

```
void UE::Cameras::FCameraSystemEvaluator::Initialize(TObjectPtr<UObject> InOwner)
```

AST · строки 64–69

```
66 Объявляет — FCameraSystemEvaluatorCreateParams Params;
67 Записывает в Params.Owner значение InOwner
68 Вызывает Initialize(Params)
```

<a id="sym-104568"></a>

## UE::Cameras::FCameraSystemEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 71 · function

```
void UE::Cameras::FCameraSystemEvaluator::Initialize(const FCameraSystemEvaluatorCreateParams & Params)
```

AST · строки 71–118

```
73 Объявляет — UObject* Owner = Params.Owner;
74 Если (!Owner)
76   Записывает в Owner значение GetTransientPackage()
78 Записывает в WeakOwner значение Owner
80 Записывает в Role значение Params.Role
82 Если (Params.RootNodeFactory)
84   Записывает в RootNode значение Params.RootNodeFactory()
86 Иначе
88   Записывает в RootNode значение NewObject<UDefaultRootCameraNode>(Owner, TEXT("RootNode"))
91 Вызывает ContextStack.Initialize(*this)
93 Объявляет — FCameraNodeEvaluatorTreeBuildParams BuildParams;
94 Записывает в BuildParams.RootCameraNode значение RootNode
95 Записывает в RootEvaluator значение static_cast<FRootCameraNodeEvaluator*>(RootEvaluatorStorage.BuildEvaluatorTree(BuildParams))
97 Вызывает RegisterEvaluationService(MakeShared<FCameraModifierService>())
98 Вызывает RegisterEvaluationService(MakeShared<FCameraParameterSetterService>())
99 Вызывает RegisterEvaluationService(MakeShared<FCameraShakeService>())
100 Вызывает RegisterEvaluationService(MakeShared<FOrientationInitializationService>())
101 Вызывает RegisterEvaluationService(MakeShared<FCameraActionService>())
103 Записывает в CameraRigCombinationRegistry значение MakeShared<FCameraRigCombinationRegistry>()
105 Если (ensure(RootEvaluator))
107   Объявляет — FCameraNodeEvaluatorInitializeParams InitParams;
108   Записывает в InitParams.Evaluator значение this
109   Вызывает RootEvaluator->Initialize(InitParams, RootNodeResult)
112 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
113   Если (!DebugID.IsValid())
115     Записывает в DebugID значение FCameraSystemDebugRegistry::Get().RegisterCameraSystemEvaluator(SharedThis(this))
```

<a id="sym-104569"></a>

## UE::Cameras::FCameraSystemEvaluator::~FCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 120 · function

```
UE::Cameras::FCameraSystemEvaluator::~FCameraSystemEvaluator()
```

AST · строки 120–142

```
122 Вызывает ContextStack.OnStackChanged().Clear()
123 Вызывает ContextStack.Reset()
126 Объявляет — FCameraEvaluationServiceTeardownParams TeardownParams;
127 Записывает в TeardownParams.Evaluator значение this
128 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
130   Вызывает EvaluationService->Teardown(TeardownParams)
132 Вызывает EvaluationServices.Reset()
135 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
136   Если (DebugID.IsValid())
138     Вызывает FCameraSystemDebugRegistry::Get().UnregisterCameraSystemEvaluator(DebugID)
139     Записывает в DebugID значение FCameraSystemDebugID()
```

<a id="sym-104570"></a>

## UE::Cameras::FCameraSystemEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 144 · function

```
void UE::Cameras::FCameraSystemEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 144–161

```
146 Вызывает Collector.AddReferencedObject(RootNode)
147 Вызывает ContextStack.AddReferencedObjects(Collector)
148 Вызывает RootNodeResult.AddReferencedObjects(Collector)
149 Если (RootEvaluator)
151   Вызывает RootEvaluator->AddReferencedObjects(Collector)
153 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
155   Вызывает EvaluationService->AddReferencedObjects(Collector)
157 Если (CameraRigCombinationRegistry)
159   Вызывает CameraRigCombinationRegistry->AddReferencedObjects(Collector)
```

<a id="sym-104571"></a>

## UE::Cameras::FCameraSystemEvaluator::PushEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 163 · function

```
void UE::Cameras::FCameraSystemEvaluator::PushEvaluationContext(TSharedRef<FCameraEvaluationContext> EvaluationContext)
```

Передаёт управление ContextStack.PushContext с аргументами EvaluationContext. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает ContextStack.PushContext(EvaluationContext)
```

<a id="sym-104572"></a>

## UE::Cameras::FCameraSystemEvaluator::RemoveEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 168 · function

```
void UE::Cameras::FCameraSystemEvaluator::RemoveEvaluationContext(TSharedRef<FCameraEvaluationContext> EvaluationContext)
```

Передаёт управление ContextStack.RemoveContext с аргументами EvaluationContext. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает ContextStack.RemoveContext(EvaluationContext)
```

<a id="sym-104573"></a>

## UE::Cameras::FCameraSystemEvaluator::PopEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 173 · function

```
void UE::Cameras::FCameraSystemEvaluator::PopEvaluationContext()
```

Передаёт управление ContextStack.PopContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает ContextStack.PopContext()
```

<a id="sym-104574"></a>

## UE::Cameras::FCameraSystemEvaluator::RegisterEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 178 · function

```
void UE::Cameras::FCameraSystemEvaluator::RegisterEvaluationService(TSharedRef<FCameraEvaluationService> EvaluationService)
```

AST · строки 178–186

```
180 Вызывает EvaluationServices.Add(EvaluationService)
182 Объявляет — FCameraEvaluationServiceInitializeParams InitParams;
183 Записывает в InitParams.Evaluator значение this
184 Вызывает EvaluationService->Initialize(InitParams)
```

<a id="sym-104575"></a>

## UE::Cameras::FCameraSystemEvaluator::UnregisterEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 188 · function

```
void UE::Cameras::FCameraSystemEvaluator::UnregisterEvaluationService(TSharedRef<FCameraEvaluationService> EvaluationService)
```

AST · строки 188–196

```
191 Объявляет — FCameraEvaluationServiceTeardownParams TeardownParams;
192 Записывает в TeardownParams.Evaluator значение this
193 Вызывает EvaluationService->Teardown(TeardownParams)
195 Вызывает EvaluationServices.Remove(EvaluationService)
```

<a id="sym-104576"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluationServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 198 · function

```
void UE::Cameras::FCameraSystemEvaluator::GetEvaluationServices(TArray<TSharedPtr<FCameraEvaluationService>> & OutEvaluationServices) const
```

Выполняет присваивание OutEvaluationServices из EvaluationServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в OutEvaluationServices значение EvaluationServices
```

<a id="sym-104577"></a>

## UE::Cameras::FCameraSystemEvaluator::FindEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 203 · function

```
TSharedPtr<FCameraEvaluationService> UE::Cameras::FCameraSystemEvaluator::FindEvaluationService(const FCameraObjectTypeID & TypeID) const
```

AST · строки 203–213

```
205 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
207   Если (EvaluationService.Get()->IsKindOf(TypeID))
209     Возвращает EvaluationService
212 Возвращает nullptr
```

<a id="sym-104578"></a>

## UE::Cameras::FCameraSystemEvaluator::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 215 · function

```
void UE::Cameras::FCameraSystemEvaluator::Update(const FCameraSystemEvaluationParams & Params)
```

Передаёт управление UpdateImpl с аргументами Params.DeltaTime, ECameraNodeEvaluationType::Standard. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает UpdateImpl(Params.DeltaTime, ECameraNodeEvaluationType::Standard)
```

<a id="sym-104579"></a>

## UE::Cameras::FCameraSystemEvaluator::UpdateImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 220 · function

```
void UE::Cameras::FCameraSystemEvaluator::UpdateImpl(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

AST · строки 220–288

```
222 Вызывает SCOPE_CYCLE_COUNTER(CameraSystemEval_Total)
226 Вызывает RootNodeResult.ResetFrameFlags()
229 Вызывает RootNodeResult.VariableTable.AutoResetValues()
230 Вызывает RootNodeResult.ContextDataTable.AutoResetValues()
233 Вызывает PreUpdateServices(DeltaTime, EvaluationType)
236 Объявляет — TSharedPtr<FCameraEvaluationContext> ActiveContext = ContextStack.GetActiveContext();
237 Если (UNLIKELY(!ActiveContext.IsValid()))
239   Записывает в Result.bIsValid значение false
240   Записывает в PreVisualResult.bIsValid значение false
242   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
243     Вызывает BuildDebugBlocksIfNeeded()
246   Вызывает ContextStack.OnEndCameraSystemUpdate()
248   Завершает вызов без значения
252 Объявляет — FCameraDirectorEvaluator* ActiveDirectorEvaluator = ActiveContext->GetDirectorEvaluator();
253 Если (ActiveDirectorEvaluator)
255   Вызывает UpdateCameraDirector(DeltaTime, ActiveDirectorEvaluator)
258 Вызывает PostCameraDirectorUpdateServices(DeltaTime, EvaluationType)
262 Объявляет — FCameraNodeEvaluationParams NodeParams;
263 Записывает в NodeParams.Evaluator значение this
264 Записывает в NodeParams.DeltaTime значение DeltaTime
265 Записывает в NodeParams.EvaluationType значение EvaluationType
267 Вызывает RootNodeResult.Reset()
269 Вызывает RootEvaluator->Run(NodeParams, RootNodeResult)
271 Записывает в RootNodeResult.bIsValid значение true
275 Вызывает PostUpdateServices(DeltaTime, EvaluationType)
278 Вызывает PreVisualResult.Reset(RootEvaluator->GetPreVisualLayerResult())
279 Вызывает Result.Reset(RootNodeResult)
282 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
283   Вызывает BuildDebugBlocksIfNeeded()
287 Вызывает ContextStack.OnEndCameraSystemUpdate()
```

<a id="sym-104580"></a>

## UE::Cameras::FCameraSystemEvaluator::UpdateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 290 · function

```
void UE::Cameras::FCameraSystemEvaluator::UpdateCameraDirector(float DeltaTime,FCameraDirectorEvaluator * CameraDirectorEvaluator)
```

AST · строки 290–356

```
292 Вызывает check(CameraDirectorEvaluator)
294 Объявляет — FCameraDirectorEvaluationResult DirectorResult;
296 Объявляет — FCameraDirectorEvaluationParams DirectorParams;
297 Записывает в DirectorParams.DeltaTime значение DeltaTime
299 Вызывает CameraDirectorEvaluator->Run(DirectorParams, DirectorResult)
302 Объявляет — TArray<FCameraRigActivationDeactivationRequest, TInlineAllocator<2>> MainLayerActivations;
303 Объявляет — TArray<FCameraRigActivationDeactivationRequest, TInlineAllocator<2>> MainLayerDeactivations;
305 Перебор — for (FCameraRigActivationDeactivationRequest& Request : DirectorResult.Requests)
307   Вызывает Request.ResolveCameraRigProxyIfNeeded(CameraDirectorEvaluator)
308   Если (!Request.IsValid())
310     Переходит к следующей итерации — continue;
314   Если (Request.Layer == ECameraRigLayer::Main)
316     Если (Request.RequestType == ECameraRigActivationDeactivationRequestType::Activate)
318       Вызывает MainLayerActivations.Add(Request)
320     Иначе
320       Если (Request.RequestType == ECameraRigActivationDeactivationRequestType::Deactivate)
322         Вызывает MainLayerDeactivations.Add(Request)
325   Иначе
327     Вызывает RootEvaluator->ExecuteCameraDirectorRequest(Request)
331 Если (MainLayerActivations.Num() == 1)
333   Вызывает RootEvaluator->ExecuteCameraDirectorRequest(MainLayerActivations[0])
335 Иначе
335   Если (MainLayerActivations.Num() > 1)
337     Объявляет — FCameraRigActivationDeactivationRequest CombinedRequest;
338     Записывает в CombinedRequest.RequestType значение ECameraRigActivationDeactivationRequestType::Activate
339     Вызывает GetCombinedCameraRigRequest(MainLayerActivations, CombinedRequest)
341     Вызывает RootEvaluator->ExecuteCameraDirectorRequest(CombinedRequest)
344 Если (MainLayerDeactivations.Num() == 1)
346   Вызывает RootEvaluator->ExecuteCameraDirectorRequest(MainLayerDeactivations[0])
348 Иначе
348   Если (MainLayerDeactivations.Num() > 1)
350     Объявляет — FCameraRigActivationDeactivationRequest CombinedRequest;
351     Записывает в CombinedRequest.RequestType значение ECameraRigActivationDeactivationRequestType::Deactivate
352     Вызывает GetCombinedCameraRigRequest(MainLayerDeactivations, CombinedRequest)
354     Вызывает RootEvaluator->ExecuteCameraDirectorRequest(CombinedRequest)
```

<a id="sym-104581"></a>

## UE::Cameras::FCameraSystemEvaluator::GetCombinedCameraRigRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 358 · function

```
void UE::Cameras::FCameraSystemEvaluator::GetCombinedCameraRigRequest(TConstArrayView<FCameraRigActivationDeactivationRequest> Requests,FCameraRigActivationDeactivationRequest & OutCombinedRequest)
```

AST · строки 358–403

```
362 Ветка препроцессора — #if WITH_EDITOR
363   Объявляет — const UGameplayCamerasSettings* Settings = GetDefault<UGameplayCamerasSettings>();
364   Если (Requests.Num() > Settings->CombinedCameraRigNumThreshold)
366     Вызывает UE_LOGF(LogCameraSystem, Warning, "Activating %d camera rigs combined! Is the camera director doing this on purpose? " "If so, raise the CombinedCameraRigNumThreshold setting to remove this warning.", Requests.Num())
375 Объявляет — TArray<const UCameraRigAsset*> Combination;
376 Объявляет — TSharedPtr<const FCameraEvaluationContext> CommonContext = Requests[0].EvaluationContext;
377 Объявляет — const UCameraRigTransition* FirstTransitionOverride = nullptr;
378 Объявляет — bool bAnyForceActivationDeactivation = false;
379 Перебор — for (const FCameraRigActivationDeactivationRequest& Request : Requests)
381   Вызывает Combination.Add(Request.CameraRig)
382   Вызывает ensureMsgf(Request.EvaluationContext == CommonContext, TEXT("All combined camera rigs must be activated from the same evaluation context."))
385   Если (Request.TransitionOverride)
387     Если (ensureMsgf(FirstTransitionOverride == nullptr || FirstTransitionOverride == Request.TransitionOverride, TEXT("Only one transition override can be specified when activating/deactivating multiple main-layer rigs.")))
390       Записывает в FirstTransitionOverride значение Request.TransitionOverride
394   Обновляет bAnyForceActivationDeactivation операцией |= с Request.bForceActivateDeactivate
397 Объявляет — const UCameraRigAsset* CombinedCameraRig = CameraRigCombinationRegistry->FindOrCreateCombination(Combination);
399 Записывает в OutCombinedRequest.EvaluationContext значение CommonContext
400 Записывает в OutCombinedRequest.CameraRig значение CombinedCameraRig
401 Записывает в OutCombinedRequest.TransitionOverride значение FirstTransitionOverride
402 Записывает в OutCombinedRequest.bForceActivateDeactivate значение bAnyForceActivationDeactivation
```

<a id="sym-104582"></a>

## UE::Cameras::FCameraSystemEvaluator::PreUpdateServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 405 · function

```
void UE::Cameras::FCameraSystemEvaluator::PreUpdateServices(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

AST · строки 405–421

```
407 Объявляет — FCameraEvaluationServiceUpdateParams ServiceUpdateParams;
408 Записывает в ServiceUpdateParams.Evaluator значение this
409 Записывает в ServiceUpdateParams.DeltaTime значение DeltaTime
410 Записывает в ServiceUpdateParams.EvaluationType значение EvaluationType
412 Объявляет — FCameraEvaluationServiceUpdateResult ServiceUpdateResult(RootNodeResult);
414 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
416   Если (EvaluationService->HasAllEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPreUpdate))
418     Вызывает EvaluationService->PreUpdate(ServiceUpdateParams, ServiceUpdateResult)
```

<a id="sym-104583"></a>

## UE::Cameras::FCameraSystemEvaluator::PostCameraDirectorUpdateServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 423 · function

```
void UE::Cameras::FCameraSystemEvaluator::PostCameraDirectorUpdateServices(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

AST · строки 423–439

```
425 Объявляет — FCameraEvaluationServiceUpdateParams ServiceUpdateParams;
426 Записывает в ServiceUpdateParams.Evaluator значение this
427 Записывает в ServiceUpdateParams.DeltaTime значение DeltaTime
428 Записывает в ServiceUpdateParams.EvaluationType значение EvaluationType
430 Объявляет — FCameraEvaluationServiceUpdateResult ServiceUpdateResult(RootNodeResult);
432 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
434   Если (EvaluationService->HasAllEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPostCameraDirectorUpdate))
436     Вызывает EvaluationService->PostCameraDirectorUpdate(ServiceUpdateParams, ServiceUpdateResult)
```

<a id="sym-104584"></a>

## UE::Cameras::FCameraSystemEvaluator::PostUpdateServices

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 441 · function

```
void UE::Cameras::FCameraSystemEvaluator::PostUpdateServices(float DeltaTime,ECameraNodeEvaluationType EvaluationType)
```

AST · строки 441–457

```
443 Объявляет — FCameraEvaluationServiceUpdateParams ServiceUpdateParams;
444 Записывает в ServiceUpdateParams.Evaluator значение this
445 Записывает в ServiceUpdateParams.DeltaTime значение DeltaTime
446 Записывает в ServiceUpdateParams.EvaluationType значение EvaluationType
448 Объявляет — FCameraEvaluationServiceUpdateResult ServiceUpdateResult(RootNodeResult);
450 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
452   Если (EvaluationService->HasAllEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPostUpdate))
454     Вызывает EvaluationService->PostUpdate(ServiceUpdateParams, ServiceUpdateResult)
```

<a id="sym-104585"></a>

## UE::Cameras::FCameraSystemEvaluator::ViewRotationPreviewUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 459 · function

```
void UE::Cameras::FCameraSystemEvaluator::ViewRotationPreviewUpdate(const FCameraSystemEvaluationParams & Params,FCameraSystemViewRotationEvaluationResult & OutResult)
```

AST · строки 459–487

```
461 Вызывает SCOPE_CYCLE_COUNTER(CameraSystemEval_Total)
463 Вызывает EvaluatorSnapshot.Reset()
465 Объявляет — FMemoryWriter Writer(EvaluatorSnapshot);
466 Объявляет — FCameraNodeEvaluatorHierarchy CameraSystemHierarchy(RootEvaluator);
468 Объявляет — FCameraNodeEvaluatorSerializeParams SerializeParams;
469 Вызывает CameraSystemHierarchy.CallSerialize(SerializeParams, Writer)
472 Объявляет — FCameraNodeEvaluationParams NodeParams;
473 Записывает в NodeParams.Evaluator значение this
474 Записывает в NodeParams.DeltaTime значение Params.DeltaTime
475 Записывает в NodeParams.EvaluationType значение ECameraNodeEvaluationType::ViewRotationPreview
477 Вызывает RootNodeResult.Reset()
479 Вызывает RootEvaluator->Run(NodeParams, RootNodeResult)
481 Объявляет — const FRotator3d& PreviewRotation = RootNodeResult.CameraPose.GetRotation();
482 Обновляет OutResult.DeltaRotation операцией += с (PreviewRotation - OutResult.ViewRotation).GetNormalized()
485 Объявляет — FMemoryReader Reader(EvaluatorSnapshot);
486 Вызывает CameraSystemHierarchy.CallSerialize(SerializeParams, Reader)
```

<a id="sym-104586"></a>

## UE::Cameras::FCameraSystemEvaluator::GetEvaluatedCameraView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 489 · function

```
void UE::Cameras::FCameraSystemEvaluator::GetEvaluatedCameraView(FMinimalViewInfo & DesiredView)
```

Передаёт управление RootNodeResult.GetViewInfo с аргументами DesiredView. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает RootNodeResult.GetViewInfo(DesiredView)
```

<a id="sym-104587"></a>

## UE::Cameras::FCameraSystemEvaluator::ExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 494 · function

```
void UE::Cameras::FCameraSystemEvaluator::ExecuteOperation(FCameraOperation & Operation)
```

AST · строки 494–499

```
496 Объявляет — FCameraOperationParams Params;
497 Записывает в Params.Evaluator значение this
498 Вызывает RootEvaluator->ExecuteOperation(Params, Operation)
```

<a id="sym-104588"></a>

## UE::Cameras::FCameraSystemEvaluator::EditorPreviewUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 503 · function

```
void UE::Cameras::FCameraSystemEvaluator::EditorPreviewUpdate(const FCameraSystemEvaluationParams & Params)
```

Передаёт управление UpdateImpl с аргументами Params.DeltaTime, ECameraNodeEvaluationType::EditorPreview. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает UpdateImpl(Params.DeltaTime, ECameraNodeEvaluationType::EditorPreview)
```

<a id="sym-104589"></a>

## UE::Cameras::FCameraSystemEvaluator::DrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 508 · function

```
void UE::Cameras::FCameraSystemEvaluator::DrawEditorPreview(const FCameraSystemEditorPreviewParams & Params)
```

AST · строки 508–540

```
510 Объявляет — FCameraEditorPreviewDrawParams NodeParams;
512 Объявляет — UObject* Owner = WeakOwner.Get();
513 Объявляет — UWorld* OwnerWorld = (Owner && Params.bDrawWorldDebug) ? Owner->GetWorld() : nullptr;
514 Объявляет — FCameraDebugRenderer Renderer(OwnerWorld, Params.SceneView, Params.Canvas, !Params.bIsLockedToCamera);
516 Вызывает Renderer.BeginDrawing()
518 Если (RootDebugBlock)
520   Объявляет — FRootCameraDebugDrawParams RootParams;
521   Вызывает RootDebugBlock->RootDebugDraw(RootParams, Renderer)
523 Иначе
525   Вызывает RootEvaluator->DrawEditorPreview(NodeParams, Renderer)
527   Если (!Params.bIsLockedToCamera)
529     Объявляет — const FLinearColor TrailColor(FColorList::LightBlue);
530     Объявляет — TConstArrayView<FVector3d> Trail = RootNodeResult.GetCameraPoseLocationTrail();
531     Цикл — for (int32 Index = 1; Index < Trail.Num(); ++Index)
533       Объявляет — const FVector3d& PrevPoint(Trail[Index - 1]);
534       Объявляет — const FVector3d& NextPoint(Trail[Index]);
535       Вызывает Renderer.DrawLine(PrevPoint, NextPoint, TrailColor, 1.f)
539 Вызывает Renderer.EndDrawing()
```

<a id="sym-104590"></a>

## UE::Cameras::FCameraSystemEvaluator::IsDebugTraceEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 546 · function

```
bool UE::Cameras::FCameraSystemEvaluator::IsDebugTraceEnabled()
```

AST · строки 546–553

```
548 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
549   Возвращает FCameraSystemTrace::IsTraceEnabled()
550   Ветка препроцессора — #else
551     Возвращает false
```

<a id="sym-104591"></a>

## UE::Cameras::FCameraSystemEvaluator::ShouldBuildOrDrawDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 555 · function

```
bool UE::Cameras::FCameraSystemEvaluator::ShouldBuildOrDrawDebugBlocks()
```

AST · строки 555–559

```
557 Объявляет — const bool bTraceEnabled = IsDebugTraceEnabled();
558 Возвращает bTraceEnabled || GGameplayCamerasDebugEnable
```

<a id="sym-104592"></a>

## UE::Cameras::FCameraSystemEvaluator::BuildDebugBlocksIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 561 · function

```
void UE::Cameras::FCameraSystemEvaluator::BuildDebugBlocksIfNeeded()
```

AST · строки 561–578

```
563 Если (!ShouldBuildOrDrawDebugBlocks())
565   Записывает в RootDebugBlock значение nullptr
566   Завершает вызов без значения
570 Вызывает DebugBlockStorage.DestroyDebugBlocks()
573 Записывает в RootDebugBlock значение DebugBlockStorage.BuildDebugBlock<FRootCameraDebugBlock>()
575 Объявляет — FCameraDebugBlockBuildParams BuildParams;
576 Объявляет — FCameraDebugBlockBuilder DebugBlockBuilder(DebugBlockStorage, *RootDebugBlock);
577 Вызывает RootDebugBlock->BuildDebugBlocks(*this, BuildParams, DebugBlockBuilder)
```

<a id="sym-104593"></a>

## UE::Cameras::FCameraSystemEvaluator::DebugUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraSystemEvaluator.cpp, строка 580 · function

```
void UE::Cameras::FCameraSystemEvaluator::DebugUpdate(const FCameraSystemDebugUpdateParams & Params)
```

AST · строки 580–602

```
582 Если (!ShouldBuildOrDrawDebugBlocks() || !RootDebugBlock)
584   Завершает вызов без значения
587 Объявляет — UObject* Owner = WeakOwner.Get();
588 Объявляет — UWorld* OwnerWorld = Owner ? Owner->GetWorld() : nullptr;
590 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
591   Если (IsDebugTraceEnabled())
593     Вызывает FCameraSystemTrace::TraceEvaluation(OwnerWorld, Result, *RootDebugBlock)
597 Объявляет — FRootCameraDebugDrawParams RootParams;
598 Записывает в RootParams.bFromDefaultCameraSystem значение Params.bIsDefaultCameraSystem
599 Записывает в RootParams.bForceDraw значение Params.bForceDraw
600 Объявляет — FCameraDebugRenderer Renderer(OwnerWorld, Params.CanvasObject, Params.bIsDebugCameraEnabled);
601 Вызывает RootDebugBlock->RootDebugDraw(RootParams, Renderer)
```

<a id="sym-104594"></a>

## UCameraValueInterpolator::BuildDoubleInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraValueInterpolator.cpp, строка 7 · function

```
TUniquePtr<UE::Cameras::TCameraValueInterpolator<double>> UCameraValueInterpolator::BuildDoubleInterpolator() const
```

Возвращает результат OnBuildDoubleInterpolator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает OnBuildDoubleInterpolator()
```

<a id="sym-104595"></a>

## UCameraValueInterpolator::BuildVector2dInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraValueInterpolator.cpp, строка 12 · function

```
TUniquePtr<UE::Cameras::TCameraValueInterpolator<FVector2d>> UCameraValueInterpolator::BuildVector2dInterpolator() const
```

Возвращает результат OnBuildVector2dInterpolator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает OnBuildVector2dInterpolator()
```

<a id="sym-104596"></a>

## UCameraValueInterpolator::BuildVector3dInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraValueInterpolator.cpp, строка 17 · function

```
TUniquePtr<UE::Cameras::TCameraValueInterpolator<FVector3d>> UCameraValueInterpolator::BuildVector3dInterpolator() const
```

Возвращает результат OnBuildVector3dInterpolator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает OnBuildVector3dInterpolator()
```

<a id="sym-104597"></a>

## UCameraVariableAsset::UCameraVariableAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 7 · function

```
UCameraVariableAsset::UCameraVariableAsset(const FObjectInitializer & ObjectInit)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInit)
9 Пустое тело функции.
```

<a id="sym-104598"></a>

## UCameraVariableAsset::GetVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 12 · function

```
FCameraVariableID UCameraVariableAsset::GetVariableID() const
```

AST · строки 12–16

```
14 Вызывает ensure(Guid.IsValid())
15 Возвращает FCameraVariableID::FromHashValue(GetTypeHash(Guid))
```

<a id="sym-104599"></a>

## UCameraVariableAsset::GetVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 18 · function

```
FCameraVariableDefinition UCameraVariableAsset::GetVariableDefinition() const
```

AST · строки 18–30

```
20 Объявляет — FCameraVariableDefinition VariableDefinition;
21 Записывает в VariableDefinition.VariableID значение GetVariableID()
22 Записывает в VariableDefinition.VariableType значение GetVariableType()
23 Записывает в VariableDefinition.bIsPrivate значение bIsPrivate
24 Записывает в VariableDefinition.bIsInput значение bIsPreBlended
25 Записывает в VariableDefinition.bAutoReset значение bAutoReset
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Записывает в VariableDefinition.VariableName значение GetDisplayName()
29 Возвращает VariableDefinition
```

<a id="sym-104600"></a>

## UCameraVariableAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 32 · function

```
void UCameraVariableAsset::PostLoad()
```

AST · строки 32–40

```
34 Если (!Guid.IsValid())
36   Записывает в Guid значение FGuid::NewGuid()
39 Вызывает Super::PostLoad()
```

<a id="sym-104601"></a>

## UCameraVariableAsset::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 42 · function

```
void UCameraVariableAsset::PostInitProperties()
```

AST · строки 42–51

```
44 Вызывает Super::PostInitProperties()
46 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_WasLoaded) && !Guid.IsValid())
49   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104602"></a>

## UCameraVariableAsset::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 53 · function

```
void UCameraVariableAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 53–61

```
55 Вызывает Super::PostDuplicate(DuplicateMode)
57 Если (DuplicateMode == EDuplicateMode::Normal)
59   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-104603"></a>

## UCameraVariableAsset::GetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 65 · function

```
FString UCameraVariableAsset::GetDisplayName() const
```

AST · строки 65–72

```
67 Если (!DisplayName.IsEmpty())
69   Возвращает DisplayName
71 Возвращает GetName()
```

<a id="sym-104604"></a>

## UCameraVariableAsset::GetDisplayText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableAssets.cpp, строка 78 · function

```
FText UCameraVariableAsset::GetDisplayText() const
```

AST · строки 78–85

```
80 Если (!DisplayName.IsEmpty())
82   Возвращает FText::FromString(DisplayName)
84 Возвращает FText::FromName(GetFName())
```

<a id="sym-104605"></a>

## UCameraVariableCollection::UCameraVariableCollection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableCollection.cpp, строка 11 · function

```
UCameraVariableCollection::UCameraVariableCollection(const FObjectInitializer & ObjectInit)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInit)
13 Пустое тело функции.
```

<a id="sym-104606"></a>

## UCameraVariableCollection::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableCollection.cpp, строка 16 · function

```
void UCameraVariableCollection::PostLoad()
```

AST · строки 16–32

```
18 Вызывает Super::PostLoad()
20 Ветка препроцессора — #if WITH_EDITOR
21   Перебор — for (UCameraVariableAsset* Variable : Variables)
23     Если (!Variable->HasAnyFlags(RF_Public))
25       Вызывает UE_LOGF(LogCameraSystem, Warning, "Adding missing RF_Public flag on variable '%ls'.", *GetPathNameSafe(Variable))
26       Вызывает Variable->SetFlags(RF_Public)
30   Вызывает CleanUpStrayObjects()
```

<a id="sym-104607"></a>

## UCameraVariableCollection::CleanUpStrayObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableCollection.cpp, строка 36 · function

```
void UCameraVariableCollection::CleanUpStrayObjects()
```

AST · строки 36–84

```
38 Объявляет — UPackage* CollectionPackage = GetOutermost();
39 Если (!CollectionPackage || CollectionPackage == GetTransientPackage())
41   Завершает вызов без значения
44 Объявляет — TSet<UObject*> StrayObjects;
45 Объявляет — TSet<UCameraVariableAsset*> KnownVariables(Variables);
47 Объявляет — TArray<UObject*> ObjectsInPackage;
48 Вызывает GetObjectsWithPackage(CollectionPackage, ObjectsInPackage)
49 Перебор — for (UObject* Object : ObjectsInPackage)
51   Объявляет — UCameraVariableAsset* Variable = Cast<UCameraVariableAsset>(Object);
52   Если (!Variable)
54     Переходит к следующей итерации — continue;
56   Если (KnownVariables.Contains(Variable))
58     Переходит к следующей итерации — continue;
61   Вызывает Variable->ClearFlags(RF_Public | RF_Standalone)
62   Вызывает StrayObjects.Add(Variable)
65 Если (StrayObjects.Num() > 0)
68   Перебор — for (UObject* Object : ObjectsInPackage)
70     Если (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object))
72       Если (StrayObjects.Contains(Redirector->DestinationObject))
74         Вызывает Redirector->ClearFlags(RF_Public | RF_Standalone)
75         Записывает в Redirector->DestinationObject значение nullptr
80   Вызывает UE_LOGF(LogCameraSystem, Warning, "Cleaned up %d stray camera variables in camera variable collection '%ls'. Please resave the asset.", StrayObjects.Num(), *GetPathNameSafe(this))
```

<a id="sym-104608"></a>

## UE::Cameras::FCameraVariableSetter::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableSetter.cpp, строка 13 · function

```
void UE::Cameras::FCameraVariableSetter::Update(float DeltaTime)
```

Передаёт управление UpdateState с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает UpdateState(DeltaTime)
```

<a id="sym-104609"></a>

## UE::Cameras::FCameraVariableSetter::Stop

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableSetter.cpp, строка 18 · function

```
void UE::Cameras::FCameraVariableSetter::Stop(bool bImmediately)
```

AST · строки 18–44

```
20 Объявляет — EState PrevState = State;
21 Если (PrevState != EState::Inactive)
23   Если (!bImmediately)
25     Записывает в State значение EState::BlendOut
26     Если (PrevState == EState::Full)
28       Записывает в CurrentTime значение 0.f
30     Иначе
30       Если (PrevState == EState::BlendIn)
33         Объявляет — const float BlendInPercent = (BlendInTime > 0.f) ? FMath::Clamp(CurrentTime / BlendInTime, 0.f, 1.f) : 1.f;
34         Записывает в CurrentTime значение (1.f - BlendInPercent) * BlendOutTime
38   Иначе
40     Записывает в State значение EState::Inactive
```

<a id="sym-104610"></a>

## UE::Cameras::FCameraVariableSetter::UpdateState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableSetter.cpp, строка 46 · function

```
void UE::Cameras::FCameraVariableSetter::UpdateState(float DeltaTime)
```

AST · строки 46–76

```
48 Если (State == EState::BlendIn || State == EState::BlendOut)
50   Объявляет — const float NewTime = CurrentTime + DeltaTime;
51   Если (State == EState::BlendIn)
53     Если (NewTime < BlendInTime)
55       Записывает в CurrentTime значение NewTime
57     Иначе
59       Записывает в State значение EState::Full
60       Записывает в CurrentTime значение BlendInTime
63   Иначе
63     Если (State == EState::BlendOut)
65       Если (NewTime < BlendOutTime)
67         Записывает в CurrentTime значение NewTime
69       Иначе
71         Записывает в State значение EState::Inactive
72         Записывает в CurrentTime значение BlendOutTime
```

<a id="sym-104611"></a>

## UE::Cameras::FCameraVariableSetter::GetBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableSetter.cpp, строка 78 · function

```
float UE::Cameras::FCameraVariableSetter::GetBlendFactor()
```

AST · строки 78–111

```
80 Объявляет — float BlendPercent = 0.f;
81 Выбор ветви — switch (State)
83   Ветка EState::BlendIn
84     Записывает в BlendPercent значение (BlendInTime > 0.f) ? (CurrentTime / BlendInTime) : 1.f
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EState::Full
87     Записывает в BlendPercent значение 1.f
88     Выходит из ближайшего цикла или switch — break;
89   Ветка EState::BlendOut
90     Записывает в BlendPercent значение 1.f - ((BlendOutTime > 0.f) ? (CurrentTime / BlendOutTime) : 1.f)
91     Выходит из ближайшего цикла или switch — break;
92   Ветка EState::Inactive
93   Ветка default
94     Выходит из ближайшего цикла или switch — break;
97 Записывает в BlendPercent значение FMath::Clamp(BlendPercent, 0.f, 1.f)
98 Выбор ветви — switch (BlendType)
100   Ветка ECameraVariableSetterBlendType::None
101     Возвращает BlendPercent >= 1.f ? 1.f : 0.f
102   Ветка ECameraVariableSetterBlendType::Linear
103     Возвращает BlendPercent
104   Ветка ECameraVariableSetterBlendType::SmoothStep
105     Возвращает SmoothStep(BlendPercent)
106   Ветка ECameraVariableSetterBlendType::SmootherStep
107     Возвращает SmootherStep(BlendPercent)
108   Ветка default
109     Возвращает 1.f
```

<a id="sym-104612"></a>

## UE::Cameras::Private::IsVariableInMask

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 17 · function

```
bool UE::Cameras::Private::IsVariableInMask(FCameraVariableID VariableID,const FCameraVariableTableFlags * InMask,bool bInvertMask)
```

AST · строки 17–25

```
19 Если (InMask)
21   Объявляет — const bool bIsInMask = InMask->VariableIDs.Contains(VariableID);
22   Возвращает bInvertMask ? !bIsInMask : bIsInMask
24 Возвращает true
```

<a id="sym-104613"></a>

## UE::Cameras::FCameraVariableTable::bCachedBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 33 · prototype

```
bool UE::Cameras::FCameraVariableTable::bCachedBlendableStructs(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-104614"></a>

## UE::Cameras::FCameraVariableTable::FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 35 · function

```
UE::Cameras::FCameraVariableTable::FCameraVariableTable()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-104615"></a>

## UE::Cameras::FCameraVariableTable::FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 39 · function

```
UE::Cameras::FCameraVariableTable::FCameraVariableTable(FCameraVariableTable && Other)
```

AST · строки 39–51

```
40 Инициализирует — : Entries(MoveTemp(Other.Entries)) , EntryLookup(MoveTemp(Other.EntryLookup)) , Memory(Other.Memory) , Capacity(Other.Capacity) , Alignment(Other.Alignment) , Used(Other.Used)
47 Записывает в Other.Memory значение nullptr
48 Записывает в Other.Capacity значение 0
49 Записывает в Other.Alignment значение 0
50 Записывает в Other.Used значение 0
```

<a id="sym-104616"></a>

## UE::Cameras::FCameraVariableTable::operator =

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 53 · function

```
FCameraVariableTable & UE::Cameras::FCameraVariableTable::operator =(FCameraVariableTable && Other)
```

Границы Ctags · строки 53–68

```
55 Записывает в Entries значение MoveTemp(Other.Entries)
56 Записывает в EntryLookup значение MoveTemp(Other.EntryLookup)
57 Записывает в Memory значение Other.Memory
58 Записывает в Capacity значение Other.Capacity
59 Записывает в Alignment значение Other.Alignment
60 Записывает в Used значение Other.Used
62 Записывает в Other.Memory значение nullptr
63 Записывает в Other.Capacity значение 0
64 Записывает в Other.Alignment значение 0
65 Записывает в Other.Used значение 0
67 Возвращает *this
```

<a id="sym-104617"></a>

## UE::Cameras::FCameraVariableTable::~FCameraVariableTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 70 · function

```
UE::Cameras::FCameraVariableTable::~FCameraVariableTable()
```

AST · строки 70–78

```
72 Если (Memory)
74   Вызывает FMemory::Free(Memory)
75   Записывает в Memory значение nullptr
76   Записывает в Capacity значение Alignment = Used = 0
```

<a id="sym-104618"></a>

## UE::Cameras::FCameraVariableTable::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 80 · function

```
void UE::Cameras::FCameraVariableTable::Initialize(const FCameraVariableTableAllocationInfo & AllocationInfo)
```

AST · строки 80–118

```
83 Вызывает Entries.Reset()
84 Вызывает EntryLookup.Reset()
85 Если (Memory)
87   Вызывает FMemory::Free(Memory)
88   Записывает в Memory значение nullptr
92 Объявляет — uint32 TotalSizeOf = 0;
93 Объявляет — uint32 MaxAlignOf = 0;
94 Объявляет — uint32 CurSizeOf, CurAlignOf;
95 Перебор — for (const FCameraVariableDefinition& VariableDefinition : AllocationInfo.VariableDefinitions)
97   Вызывает GetVariableTypeAllocationInfo(VariableDefinition.VariableType, VariableDefinition.BlendableStructType, CurSizeOf, CurAlignOf)
98   Объявляет — const uint32 NewEntryOffset = Align(TotalSizeOf, CurAlignOf);
99   Записывает в TotalSizeOf значение NewEntryOffset + CurSizeOf
100   Записывает в MaxAlignOf значение FMath::Max(MaxAlignOf, CurAlignOf)
102   Объявляет — FEntry NewEntry;
103   Вызывает CreateEntry(VariableDefinition, NewEntry)
104   Записывает в NewEntry.Offset значение NewEntryOffset
105   Вызывает Entries.Add(NewEntry)
106   Вызывает EntryLookup.Add(NewEntry.ID, Entries.Num() - 1)
110 Записывает в MaxAlignOf значение FMath::Max(GDefaultAlignment, MaxAlignOf)
111 Записывает в Memory значение reinterpret_cast<uint8*>(FMemory::Malloc(TotalSizeOf, MaxAlignOf))
112 Записывает в Capacity значение TotalSizeOf
113 Записывает в Alignment значение MaxAlignOf
114 Записывает в Used значение TotalSizeOf
117 Вызывает InitializeEntries()
```

<a id="sym-104619"></a>

## UE::Cameras::FCameraVariableTable::CreateEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 120 · function

```
void UE::Cameras::FCameraVariableTable::CreateEntry(const FCameraVariableDefinition & VariableDefinition,FEntry & OutEntry)
```

AST · строки 120–142

```
122 Записывает в OutEntry.ID значение VariableDefinition.VariableID
123 Записывает в OutEntry.Type значение VariableDefinition.VariableType
124 Записывает в OutEntry.StructType значение VariableDefinition.BlendableStructType
125 Записывает в OutEntry.Offset значение 0
126 Записывает в OutEntry.Flags значение EEntryFlags::None
127 Если (VariableDefinition.bIsPrivate)
129   Обновляет OutEntry.Flags операцией |= с EEntryFlags::Private
131 Если (VariableDefinition.bIsInput)
133   Обновляет OutEntry.Flags операцией |= с EEntryFlags::Input
135 Если (VariableDefinition.bAutoReset)
137   Обновляет OutEntry.Flags операцией |= с EEntryFlags::AutoReset
139 Ветка препроцессора — #if WITH_EDITORONLY_DATA
140   Записывает в OutEntry.DebugName значение VariableDefinition.VariableName
```

<a id="sym-104620"></a>

## UE::Cameras::FCameraVariableTable::InitializeEntries

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 144 · function

```
void UE::Cameras::FCameraVariableTable::InitializeEntries(int32 StartIndex,int32 EndIndex)
```

AST с фрагментами · строки 144–170

```
146 Записывает в EndIndex значение (EndIndex >= 0 ? EndIndex : Entries.Num())
147 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
149   Объявляет — const FEntry& Entry = Entries[Index];
150   Объявляет — uint8* ValuePtr = Memory + Entry.Offset;
151   Выбор ветви — switch (Entry.Type)
153     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ {\ ValueType* TypedValuePtr = reinterpret_cast<ValueType*>(ValuePtr);\ *TypedValuePtr = ValueType();\ }\ break;
160     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
161     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
162     Ветка ECameraVariableType::BlendableStruct
164       Вызывает check(Entry.StructType)
165       Вызывает Entry.StructType->InitializeStruct(ValuePtr)
167       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-104621"></a>

## UE::Cameras::FCameraVariableTable::EnsureVariables

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 172 · function

```
bool UE::Cameras::FCameraVariableTable::EnsureVariables(const FCameraVariableTableAllocationInfo & AllocationInfo)
```

AST · строки 172–218

```
174 Объявляет — uint32 TotalSizeOf = Used;
175 Объявляет — uint32 MaxAlignOf = 0;
176 Объявляет — uint32 CurSizeOf, CurAlignOf;
178 Объявляет — bool bAllExist = true;
179 Объявляет — int32 FirstNewEntry = Entries.Num();
181 Перебор — for (const FCameraVariableDefinition& VariableDefinition : AllocationInfo.VariableDefinitions)
183   Если (EntryLookup.Contains(VariableDefinition.VariableID))
185     Переходит к следующей итерации — continue;
188   Вызывает GetVariableTypeAllocationInfo(VariableDefinition.VariableType, VariableDefinition.BlendableStructType, CurSizeOf, CurAlignOf)
189   Объявляет — const uint32 NewEntryOffset = Align(TotalSizeOf, CurAlignOf);
190   Записывает в TotalSizeOf значение NewEntryOffset + CurSizeOf
191   Записывает в MaxAlignOf значение FMath::Max(MaxAlignOf, CurAlignOf)
193   Объявляет — FEntry NewEntry;
194   Вызывает CreateEntry(VariableDefinition, NewEntry)
195   Записывает в NewEntry.Offset значение NewEntryOffset
196   Вызывает Entries.Add(NewEntry)
197   Вызывает EntryLookup.Add(NewEntry.ID, Entries.Num() - 1)
199   Записывает в bAllExist значение false
202 Если (!bAllExist)
205   Записывает в Alignment значение FMath::Max(Alignment, MaxAlignOf)
207   Если (TotalSizeOf > Capacity)
209     Вызывает ReallocateBuffer(TotalSizeOf)
212   Записывает в Used значение TotalSizeOf
214   Вызывает InitializeEntries(FirstNewEntry)
217 Возвращает bAllExist
```

<a id="sym-104622"></a>

## UE::Cameras::FCameraVariableTable::CacheBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 220 · function

```
void UE::Cameras::FCameraVariableTable::CacheBlendableStructs()
```

AST · строки 220–230

```
222 Если (bCachedBlendableStructs)
224   Завершает вызов без значения
227 Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
228 Записывает в CachedBlendableStructs значение GameplayCamerasModule.GetBlendableStructs()
229 Записывает в bCachedBlendableStructs значение true
```

<a id="sym-104623"></a>

## UE::Cameras::FCameraVariableTable::GetBlendableStructInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 232 · function

```
FBlendableStructTypeErasedInterpolator UE::Cameras::FCameraVariableTable::GetBlendableStructInterpolator(const UScriptStruct * StructType)
```

AST · строки 232–244

```
234 Вызывает CacheBlendableStructs()
236 Перебор — for (const FBlendableStructInfo& Info : CachedBlendableStructs)
238   Если (Info.StructType == StructType)
240     Возвращает Info.Interpolator
243 Возвращает nullptr
```

<a id="sym-104624"></a>

## UE::Cameras::FCameraVariableTable::AddVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 246 · function

```
void UE::Cameras::FCameraVariableTable::AddVariable(const FCameraVariableDefinition & VariableDefinition)
```

AST · строки 246–273

```
248 Объявляет — uint32 SizeOf, AlignOf;
249 Вызывает GetVariableTypeAllocationInfo(VariableDefinition.VariableType, VariableDefinition.BlendableStructType, SizeOf, AlignOf)
251 Объявляет — uint8* VariablePtr = Align(Memory + Used, AlignOf);
252 Объявляет — uint32 NewUsed = (VariablePtr + SizeOf) - Memory;
254 Если (NewUsed > Capacity)
257   Записывает в Alignment значение FMath::Max(AlignOf, GDefaultAlignment)
259   Вызывает ReallocateBuffer(NewUsed)
261   Записывает в VariablePtr значение Align(Memory + Used, AlignOf)
264 Записывает в Used значение NewUsed
266 Объявляет — FEntry NewEntry;
267 Вызывает CreateEntry(VariableDefinition, NewEntry)
268 Записывает в NewEntry.Offset значение VariablePtr - Memory
269 Вызывает Entries.Add(NewEntry)
270 Вызывает EntryLookup.Add(VariableDefinition.VariableID, Entries.Num() - 1)
272 Вызывает InitializeEntries(Entries.Num() - 1)
```

<a id="sym-104625"></a>

## UE::Cameras::FCameraVariableTable::ReallocateBuffer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 275 · function

```
void UE::Cameras::FCameraVariableTable::ReallocateBuffer(uint32 MinRequired)
```

AST · строки 275–294

```
277 Объявляет — uint32 NewCapacity = Capacity <= 0 ? GDefaultCapacity : Capacity * 2;
278 Если (MinRequired > 0)
280   Записывает в NewCapacity значение FMath::Max(NewCapacity, MinRequired)
283 Объявляет — uint8* OldMemory = Memory;
284 Объявляет — uint8* NewMemory = reinterpret_cast<uint8*>(FMemory::Malloc(NewCapacity, Alignment));
286 Если (OldMemory)
288   Вызывает FMemory::Memmove(NewMemory, OldMemory, Capacity)
289   Вызывает FMemory::Free(OldMemory)
292 Записывает в Memory значение NewMemory
293 Записывает в Capacity значение NewCapacity
```

<a id="sym-104626"></a>

## UE::Cameras::FCameraVariableTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 296 · function

```
FCameraVariableTable::FEntry * UE::Cameras::FCameraVariableTable::FindEntry(FCameraVariableID VariableID)
```

AST · строки 296–300

```
298 Объявляет — const int32* IndexPtr = EntryLookup.Find(VariableID);
299 Возвращает IndexPtr ? &Entries[*IndexPtr] : nullptr
```

<a id="sym-104627"></a>

## UE::Cameras::FCameraVariableTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 302 · function

```
const FCameraVariableTable::FEntry * UE::Cameras::FCameraVariableTable::FindEntry(FCameraVariableID VariableID) const
```

AST · строки 302–306

```
304 Объявляет — const int32* IndexPtr = EntryLookup.Find(VariableID);
305 Возвращает IndexPtr ? &Entries[*IndexPtr] : nullptr
```

<a id="sym-104628"></a>

## UE::Cameras::FCameraVariableTable::GetVariableTypeAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 308 · function

```
bool UE::Cameras::FCameraVariableTable::GetVariableTypeAllocationInfo(ECameraVariableType VariableType,const UScriptStruct * StructType,uint32 & OutSizeOf,uint32 & OutAlignOf)
```

AST с фрагментами · строки 308–329

```
310 Выбор ветви — switch (VariableType)
312   Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ OutSizeOf = sizeof(ValueType);\ OutAlignOf = alignof(ValueType);\ return true;
317   Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
318   Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
319   Ветка ECameraVariableType::BlendableStruct
321     Вызывает check(StructType)
322     Объявляет — const UScriptStruct::ICppStructOps* StructOps = StructType->GetCppStructOps();
323     Записывает в OutSizeOf значение StructOps->GetSize()
324     Записывает в OutAlignOf значение StructOps->GetAlignment()
326     Возвращает true
328 Возвращает false
```

<a id="sym-104629"></a>

## UE::Cameras::FCameraVariableTable::ContainsValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 331 · function

```
bool UE::Cameras::FCameraVariableTable::ContainsValue(FCameraVariableID VariableID) const
```

Возвращает результат EntryLookup.Contains с аргументами VariableID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает EntryLookup.Contains(VariableID)
```

<a id="sym-104630"></a>

## UE::Cameras::FCameraVariableTable::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 336 · function

```
const uint8 * UE::Cameras::FCameraVariableTable::GetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,bool bOnlyIfWritten) const
```

AST · строки 336–345

```
342 Объявляет — const uint8* Value = TryGetValue(VariableID, ExpectedVariableType, ExpectedBlendableStructType, bOnlyIfWritten);
343 Вызывает ensureMsgf(Value, TEXT("Can't get camera variable (ID '%d') because it doesn't exist in the table."), VariableID.GetValue())
344 Возвращает Value
```

<a id="sym-104631"></a>

## UE::Cameras::FCameraVariableTable::TryGetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 347 · function

```
const uint8 * UE::Cameras::FCameraVariableTable::TryGetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,bool bOnlyIfWritten) const
```

AST · строки 347–364

```
353 Объявляет — const FEntry* Entry = FindEntry(VariableID);
354 Если (Entry)
356   Вызывает ensure(Entry->Type == ExpectedVariableType && Entry->StructType == ExpectedBlendableStructType)
357   Если (!bOnlyIfWritten || EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written))
359     Возвращает Memory + Entry->Offset
363 Возвращает nullptr
```

<a id="sym-104632"></a>

## UE::Cameras::FCameraVariableTable::TryGetMutableValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 366 · function

```
uint8 * UE::Cameras::FCameraVariableTable::TryGetMutableValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,bool bOnlyIfWritten)
```

AST · строки 366–383

```
372 Объявляет — FEntry* Entry = FindEntry(VariableID);
373 Если (Entry)
375   Вызывает ensure(Entry->Type == ExpectedVariableType && Entry->StructType == ExpectedBlendableStructType)
376   Если (!bOnlyIfWritten || EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written))
378     Возвращает Memory + Entry->Offset
382 Возвращает nullptr
```

<a id="sym-104633"></a>

## UE::Cameras::FCameraVariableTable::SetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 385 · function

```
void UE::Cameras::FCameraVariableTable::SetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,const uint8 * InRawValuePtr,bool bMarkAsWrittenThisFrame)
```

AST · строки 385–406

```
392 Объявляет — FEntry* Entry = FindEntry(VariableID);
393 Если (ensureMsgf(Entry, TEXT("Can't set camera variable (ID '%d') because it doesn't exist in the table."), VariableID.GetValue()))
395   Вызывает check(ExpectedVariableType == Entry->Type && ExpectedBlendableStructType == Entry->StructType)
396   Объявляет — uint32 SizeOf, AlignOf;
397   Вызывает GetVariableTypeAllocationInfo(Entry->Type, Entry->StructType, SizeOf, AlignOf)
398   Объявляет — uint8* ValuePtr = Memory + Entry->Offset;
399   Вызывает FMemory::Memcpy(ValuePtr, InRawValuePtr, SizeOf)
400   Обновляет Entry->Flags операцией |= с EEntryFlags::Written
401   Если (bMarkAsWrittenThisFrame)
403     Обновляет Entry->Flags операцией |= с EEntryFlags::WrittenThisFrame
```

<a id="sym-104634"></a>

## UE::Cameras::FCameraVariableTable::TrySetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 408 · function

```
bool UE::Cameras::FCameraVariableTable::TrySetValue(FCameraVariableID VariableID,ECameraVariableType ExpectedVariableType,const UScriptStruct * ExpectedBlendableStructType,const uint8 * InRawValuePtr,bool bMarkAsWrittenThisFrame)
```

AST · строки 408–430

```
415 Если (FEntry* Entry = FindEntry(VariableID))
417   Вызывает check(ExpectedVariableType == Entry->Type && ExpectedBlendableStructType == Entry->StructType)
418   Объявляет — uint32 SizeOf, AlignOf;
419   Вызывает GetVariableTypeAllocationInfo(Entry->Type, Entry->StructType, SizeOf, AlignOf)
420   Объявляет — uint8* ValuePtr = Memory + Entry->Offset;
421   Вызывает FMemory::Memcpy(ValuePtr, InRawValuePtr, SizeOf)
422   Обновляет Entry->Flags операцией |= с EEntryFlags::Written
423   Если (bMarkAsWrittenThisFrame)
425     Обновляет Entry->Flags операцией |= с EEntryFlags::WrittenThisFrame
427   Возвращает true
429 Возвращает false
```

<a id="sym-104635"></a>

## UE::Cameras::FCameraVariableTable::IsValueWritten

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 432 · function

```
bool UE::Cameras::FCameraVariableTable::IsValueWritten(FCameraVariableID VariableID) const
```

AST · строки 432–439

```
434 Если (const FEntry* Entry = FindEntry(VariableID))
436   Возвращает EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written)
438 Возвращает false
```

<a id="sym-104636"></a>

## UE::Cameras::FCameraVariableTable::UnsetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 441 · function

```
void UE::Cameras::FCameraVariableTable::UnsetValue(FCameraVariableID VariableID)
```

AST · строки 441–447

```
443 Если (FEntry* Entry = FindEntry(VariableID))
445   Вызывает EnumRemoveFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104637"></a>

## UE::Cameras::FCameraVariableTable::UnsetAllValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 449 · function

```
void UE::Cameras::FCameraVariableTable::UnsetAllValues()
```

AST · строки 449–455

```
451 Перебор — for (FEntry& Entry : Entries)
453   Вызывает EnumRemoveFlags(Entry.Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104638"></a>

## UE::Cameras::FCameraVariableTable::IsValueWrittenThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 457 · function

```
bool UE::Cameras::FCameraVariableTable::IsValueWrittenThisFrame(FCameraVariableID VariableID) const
```

AST · строки 457–464

```
459 Если (const FEntry* Entry = FindEntry(VariableID))
461   Возвращает EnumHasAnyFlags(Entry->Flags, EEntryFlags::WrittenThisFrame)
463 Возвращает false
```

<a id="sym-104639"></a>

## UE::Cameras::FCameraVariableTable::ClearAllWrittenThisFrameFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 466 · function

```
void UE::Cameras::FCameraVariableTable::ClearAllWrittenThisFrameFlags()
```

AST · строки 466–472

```
468 Перебор — for (FEntry& Entry : Entries)
470   Вызывает EnumRemoveFlags(Entry.Flags, EEntryFlags::WrittenThisFrame)
```

<a id="sym-104640"></a>

## UE::Cameras::FCameraVariableTable::AutoResetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 474 · function

```
void UE::Cameras::FCameraVariableTable::AutoResetValues()
```

AST · строки 474–483

```
476 Перебор — for (FEntry& Entry : Entries)
478   Если (EnumHasAnyFlags(Entry.Flags, EEntryFlags::AutoReset))
480     Вызывает EnumRemoveFlags(Entry.Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
```

<a id="sym-104641"></a>

## UE::Cameras::FCameraVariableTable::TryGetVariableDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 485 · function

```
bool UE::Cameras::FCameraVariableTable::TryGetVariableDefinition(FCameraVariableID VariableID,FCameraVariableDefinition & OutVariableDefinition) const
```

AST · строки 485–500

```
487 Если (const FEntry* Entry = FindEntry(VariableID))
489   Записывает в OutVariableDefinition.VariableID значение Entry->ID
490   Записывает в OutVariableDefinition.VariableType значение Entry->Type
491   Записывает в OutVariableDefinition.BlendableStructType значение Entry->StructType
492   Записывает в OutVariableDefinition.bIsPrivate значение EnumHasAnyFlags(Entry->Flags, EEntryFlags::Private)
493   Записывает в OutVariableDefinition.bIsInput значение EnumHasAnyFlags(Entry->Flags, EEntryFlags::Input)
494   Ветка препроцессора — #if WITH_EDITORONLY_DATA
495     Записывает в OutVariableDefinition.VariableName значение Entry->DebugName
497   Возвращает true
499 Возвращает false
```

<a id="sym-104642"></a>

## UE::Cameras::FCameraVariableTable::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 502 · function

```
void UE::Cameras::FCameraVariableTable::Serialize(FArchive & Ar)
```

AST · строки 502–550

```
504 Если (Ar.IsSaving())
506   Операция — Ar << Capacity
507   Операция — Ar << Used
508   Вызывает Ar.Serialize(Memory, Used)
510   Объявляет — int32 NumEntries = Entries.Num();
511   Операция — Ar << NumEntries
512   Вызывает Ar.Serialize(Entries.GetData(), Entries.Num() * sizeof(FEntry))
515 Если (Ar.IsLoading())
521   Объявляет — uint32 LoadedCapacity = 0;
522   Операция — Ar << LoadedCapacity
524   Объявляет — uint32 LoadedUsed = 0;
525   Операция — Ar << LoadedUsed
527   Вызывает ensureMsgf(LoadedCapacity <= Capacity, TEXT("Loading camera variable table data from a bigger, and probably different, table."))
530   Вызывает Ar.Serialize(Memory, LoadedUsed)
531   Записывает в Used значение LoadedUsed
535   Объявляет — int32 LoadedNumEntries = 0;
536   Операция — Ar << LoadedNumEntries
538   Вызывает ensureMsgf(LoadedNumEntries <= Entries.Num(), TEXT("Loading camera variable table entries from a bigger, and probably different, table."))
540   Вызывает Entries.SetNum(LoadedNumEntries, EAllowShrinking::No)
541   Вызывает Ar.Serialize(Entries.GetData(), LoadedNumEntries * sizeof(FEntry))
544   Вызывает EntryLookup.Reset()
545   Цикл — for (auto It = Entries.CreateConstIterator(); It; ++It)
547     Вызывает EntryLookup.Add(It->ID, It.GetIndex())
```

<a id="sym-104643"></a>

## UE::Cameras::FCameraVariableTable::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 552 · function

```
void UE::Cameras::FCameraVariableTable::OverrideAll(const FCameraVariableTable & OtherTable,bool bIncludePrivateValues)
```

AST · строки 552–557

```
554 Объявляет — const ECameraVariableTableFilter Filter = !bIncludePrivateValues ? ECameraVariableTableFilter::PublicOnly : ECameraVariableTableFilter::None;
556 Вызывает InternalOverride(OtherTable, Filter, nullptr, false, nullptr)
```

<a id="sym-104644"></a>

## UE::Cameras::FCameraVariableTable::Override

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 559 · function

```
void UE::Cameras::FCameraVariableTable::Override(const FCameraVariableTable & OtherTable,ECameraVariableTableFilter Filter)
```

Передаёт управление InternalOverride с аргументами OtherTable, Filter, nullptr, false, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает InternalOverride(OtherTable, Filter, nullptr, false, nullptr)
```

<a id="sym-104645"></a>

## UE::Cameras::FCameraVariableTable::Override

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 564 · function

```
void UE::Cameras::FCameraVariableTable::Override(const FCameraVariableTable & OtherTable,ECameraVariableTableFilter Filter,const FCameraVariableTableFlags & InMask,bool bInvertMask,FCameraVariableTableFlags & OutMask)
```

Передаёт управление InternalOverride с аргументами OtherTable, Filter, &InMask, bInvertMask, &OutMask. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает InternalOverride(OtherTable, Filter, &InMask, bInvertMask, &OutMask)
```

<a id="sym-104646"></a>

## UE::Cameras::FCameraVariableTable::InternalOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 569 · function

```
void UE::Cameras::FCameraVariableTable::InternalOverride(const FCameraVariableTable & OtherTable,ECameraVariableTableFilter Filter,const FCameraVariableTableFlags * InMask,bool bInvertMask,FCameraVariableTableFlags * OutMask)
```

AST · строки 569–654

```
571 Объявляет — using namespace UE::Cameras::Private;
573 Объявляет — const bool bPublicOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::PublicOnly);
574 Объявляет — const bool bInputOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::InputOnly);
575 Объявляет — const bool bKnownOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::KnownOnly);
576 Объявляет — const bool bChangedOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::ChangedOnly);
578 Перебор — for (const FEntry& OtherEntry : OtherTable.Entries)
581   Объявляет — const EEntryFlags OtherFlags = OtherEntry.Flags;
582   Если (EnumHasAnyFlags(OtherFlags, EEntryFlags::Written) && (!bPublicOnly || !EnumHasAnyFlags(OtherFlags, EEntryFlags::Private)) && (!bInputOnly || EnumHasAnyFlags(OtherFlags, EEntryFlags::Input)) && (!bChangedOnly || EnumHasAnyFlags(OtherFlags, EEntryFlags::WrittenThisFrame)) && IsVariableInMask(OtherEntry.ID, InMask, bInvertMask))
589     Объявляет — FEntry* ThisEntry = FindEntry(OtherEntry.ID);
590     Если (ThisEntry)
594       Ветка препроцессора — #if WITH_EDITORONLY_DATA
595         Вызывает ensureMsgf(ThisEntry->DebugName == OtherEntry.DebugName, TEXT("Camera variable name collision! Expected variable '%d' to be named '%s', but other table has '%s'!"), ThisEntry->ID.GetValue(), *ThisEntry->DebugName, *OtherEntry.DebugName)
600       Ветка препроцессора — #if WITH_EDITORONLY_DATA
601         Объявляет — const FString& DebugName = ThisEntry->DebugName;
602         Ветка препроцессора — #else
603           Объявляет — const FString& DebugName = GUnavailableVariableDebugName;
605       Если (!ensureMsgf(ThisEntry->Type == OtherEntry.Type && ThisEntry->StructType == OtherEntry.StructType, TEXT("Camera variable name collision! Expected '%d' (%s) to be of type '%s' but other table has type '%s'!"), ThisEntry->ID.GetValue(), *DebugName, *UEnum::GetValueAsString(ThisEntry->Type), *UEnum::GetValueAsString(OtherEntry.Type)))
611         Переходит к следующей итерации — continue;
614     Иначе
614       Если (!bKnownOnly)
617         Объявляет — FCameraVariableDefinition NewVariableDefinition;
618         Записывает в NewVariableDefinition.VariableID значение OtherEntry.ID
619         Записывает в NewVariableDefinition.VariableType значение OtherEntry.Type
620         Записывает в NewVariableDefinition.BlendableStructType значение OtherEntry.StructType
621         Записывает в NewVariableDefinition.bIsInput значение EnumHasAllFlags(OtherEntry.Flags, EEntryFlags::Input)
622         Ветка препроцессора — #if WITH_EDITORONLY_DATA
623           Записывает в NewVariableDefinition.VariableName значение OtherEntry.DebugName
625         Вызывает AddVariable(NewVariableDefinition)
627         Записывает в ThisEntry значение FindEntry(OtherEntry.ID)
629       Иначе
633         Переходит к следующей итерации — continue;
636     Если (ensure(ThisEntry))
638       Объявляет — uint32 ValueSize = 0, ValueAlignment = 0;
639       Вызывает GetVariableTypeAllocationInfo(ThisEntry->Type, ThisEntry->StructType, ValueSize, ValueAlignment)
640       Вызывает check(ValueSize != 0)
642       Объявляет — uint8* ThisValuePtr = Memory + ThisEntry->Offset;
643       Объявляет — const uint8* OtherValuePtr = OtherTable.Memory + OtherEntry.Offset;
644       Вызывает FMemory::Memcpy(ThisValuePtr, OtherValuePtr, ValueSize)
645       Вызывает EnumAddFlags(ThisEntry->Flags, EEntryFlags::Written | (OtherFlags & EEntryFlags::WrittenThisFrame))
647       Если (OutMask)
649         Вызывает OutMask->VariableIDs.Add(ThisEntry->ID)
```

<a id="sym-104647"></a>

## UE::Cameras::FCameraVariableTable::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 656 · function

```
void UE::Cameras::FCameraVariableTable::LerpAll(const FCameraVariableTable & ToTable,float Factor,bool bIncludePrivateValues)
```

AST · строки 656–661

```
658 Объявляет — const ECameraVariableTableFilter Filter = !bIncludePrivateValues ? ECameraVariableTableFilter::PublicOnly : ECameraVariableTableFilter::None;
660 Вызывает InternalLerp(ToTable, Filter, Factor, nullptr, false, nullptr)
```

<a id="sym-104648"></a>

## UE::Cameras::FCameraVariableTable::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 663 · function

```
void UE::Cameras::FCameraVariableTable::Lerp(const FCameraVariableTable & ToTable,ECameraVariableTableFilter Filter,float Factor)
```

Передаёт управление InternalLerp с аргументами ToTable, Filter, Factor, nullptr, false, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает InternalLerp(ToTable, Filter, Factor, nullptr, false, nullptr)
```

<a id="sym-104649"></a>

## UE::Cameras::FCameraVariableTable::Lerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 668 · function

```
void UE::Cameras::FCameraVariableTable::Lerp(const FCameraVariableTable & ToTable,ECameraVariableTableFilter Filter,float Factor,const FCameraVariableTableFlags & InMask,bool bInvertMask,FCameraVariableTableFlags & OutMask)
```

Передаёт управление InternalLerp с аргументами ToTable, Filter, Factor, &InMask, false, &OutMask. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает InternalLerp(ToTable, Filter, Factor, &InMask, false, &OutMask)
```

<a id="sym-104650"></a>

## UE::Cameras::FCameraVariableTable::InternalLerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTable.cpp, строка 673 · function

```
void UE::Cameras::FCameraVariableTable::InternalLerp(const FCameraVariableTable & ToTable,ECameraVariableTableFilter Filter,float Factor,const FCameraVariableTableFlags * InMask,bool bInvertMask,FCameraVariableTableFlags * OutMask)
```

AST с фрагментами · строки 673–792

```
675 Объявляет — using namespace UE::Cameras::Private;
677 Объявляет — const bool bPublicOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::PublicOnly);
678 Объявляет — const bool bInputOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::InputOnly);
679 Объявляет — const bool bKnownOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::KnownOnly);
680 Объявляет — const bool bChangedOnly = EnumHasAnyFlags(Filter, ECameraVariableTableFilter::ChangedOnly);
682 Перебор — for (const FEntry& ToEntry : ToTable.Entries)
685   Объявляет — const EEntryFlags ToFlags = ToEntry.Flags;
686   Если (EnumHasAnyFlags(ToFlags, EEntryFlags::Written) && (!bPublicOnly || !EnumHasAnyFlags(ToFlags, EEntryFlags::Private)) && (!bInputOnly || EnumHasAnyFlags(ToFlags, EEntryFlags::Input)) && (!bChangedOnly || EnumHasAnyFlags(ToFlags, EEntryFlags::WrittenThisFrame)) && IsVariableInMask(ToEntry.ID, InMask, bInvertMask))
693     Объявляет — FEntry* FromEntry = FindEntry(ToEntry.ID);
694     Если (FromEntry)
698       Ветка препроцессора — #if WITH_EDITORONLY_DATA
699         Вызывает ensureMsgf(FromEntry->DebugName == ToEntry.DebugName, TEXT("Camera variable name collision! Expected variable '%d' to be named '%s', but other table has '%s'!"), FromEntry->ID.GetValue(), *FromEntry->DebugName, *ToEntry.DebugName)
704       Ветка препроцессора — #if WITH_EDITORONLY_DATA
705         Объявляет — const FString& DebugName = FromEntry->DebugName;
706         Ветка препроцессора — #else
707           Объявляет — const FString& DebugName = GUnavailableVariableDebugName;
709       Если (!ensureMsgf(FromEntry->Type == ToEntry.Type, TEXT("Camera variable name collision! Expected '%d' (%s) to be of type '%s' but other table has type '%s'!"), FromEntry->ID.GetValue(), *DebugName, *UEnum::GetValueAsString(FromEntry->Type), *UEnum::GetValueAsString(ToEntry.Type)))
715         Переходит к следующей итерации — continue;
718       Объявляет — const EEntryFlags FromFlags = FromEntry->Flags;
719       Вызывает ensureMsgf(EnumHasAllFlags(FromFlags, EEntryFlags::Written), TEXT("Camera variable '%d' (%s) is LERP'ing from an uninitialized value!"), FromEntry->ID.GetValue(), *DebugName)
723       Объявляет — uint8* FromValuePtr = Memory + FromEntry->Offset;
724       Объявляет — const uint8* ToValuePtr = ToTable.Memory + ToEntry.Offset;
725       Выбор ветви — switch (FromEntry->Type)
727         Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ {\ ValueType& FromValue = *reinterpret_cast<ValueType*>(FromValuePtr);\ const ValueType& ToValue = *reinterpret_cast<const ValueType*>(ToValuePtr);\ ValueType InterpValue = TCameraVariableInterpolation<ValueType>::Interpolate(*FromEntry, FromValue, ToValue, Factor);\ FromValue = InterpValue;\ }\ break;
736         Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
737         Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
738         Ветка ECameraVariableType::BlendableStruct
740           Вызывает check(FromEntry->StructType)
741           Объявляет — FBlendableStructTypeErasedInterpolator Interpolator = GetBlendableStructInterpolator(FromEntry->StructType);
742           Если (ensure(Interpolator))
744             Вызывает Interpolator(FromValuePtr, ToValuePtr, Factor)
747           Выходит из ближайшего цикла или switch — break;
752       Вызывает EnumAddFlags(FromEntry->Flags, EEntryFlags::Written | (FromFlags & EEntryFlags::WrittenThisFrame) | (ToFlags & EEntryFlags::WrittenThisFrame))
754     Иначе
754       Если (!bKnownOnly)
757         Объявляет — FCameraVariableDefinition NewVariableDefinition;
758         Записывает в NewVariableDefinition.VariableID значение ToEntry.ID
759         Записывает в NewVariableDefinition.VariableType значение ToEntry.Type
760         Записывает в NewVariableDefinition.BlendableStructType значение ToEntry.StructType
761         Записывает в NewVariableDefinition.bIsInput значение EnumHasAllFlags(ToEntry.Flags, EEntryFlags::Input)
762         Ветка препроцессора — #if WITH_EDITORONLY_DATA
763           Записывает в NewVariableDefinition.VariableName значение ToEntry.DebugName
765         Вызывает AddVariable(NewVariableDefinition)
767         Записывает в FromEntry значение FindEntry(ToEntry.ID)
768         Вызывает check(FromEntry)
770         Объявляет — uint32 ValueSize = 0, ValueAlignment = 0;
771         Вызывает GetVariableTypeAllocationInfo(FromEntry->Type, FromEntry->StructType, ValueSize, ValueAlignment)
772         Вызывает check(ValueSize != 0)
774         Объявляет — uint8* FromValuePtr = Memory + FromEntry->Offset;
775         Объявляет — const uint8* ToValuePtr = ToTable.Memory + ToEntry.Offset;
776         Вызывает FMemory::Memcpy(FromValuePtr, ToValuePtr, ValueSize)
777         Вызывает EnumAddFlags(FromEntry->Flags, EEntryFlags::Written | (ToFlags & EEntryFlags::WrittenThisFrame))
779       Иначе
783         Переходит к следующей итерации — continue;
786     Если (OutMask)
788       Вызывает OutMask->VariableIDs.Add(FromEntry->ID)
```

<a id="sym-104651"></a>

## UE::Cameras::Private::GetKnownVariableDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTableAllocationInfo.cpp, строка 10 · function

```
void UE::Cameras::Private::GetKnownVariableDefinitions(const FCameraVariableTableAllocationInfo & AllocationInfo,TMap<FCameraVariableID,int32> & OutKnownIDs)
```

AST с фрагментами · строки 10–19

```
14 Цикл — for (auto It = AllocationInfo.VariableDefinitions.CreateConstIterator(); It; ++It)
16   Объявляет — const FCameraVariableDefinition& VariableDefinition(*It);
17   Вызывает OutKnownIDs.Add(VariableDefinition.VariableID, It.GetIndex())
```

<a id="sym-104652"></a>

## FCameraVariableTableAllocationInfo::Combine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTableAllocationInfo.cpp, строка 23 · function

```
void FCameraVariableTableAllocationInfo::Combine(const FCameraVariableTableAllocationInfo & OtherInfo)
```

AST · строки 23–41

```
25 Объявляет — TMap<FCameraVariableID, int32> KnownIDs;
26 Вызывает UE::Cameras::Private::GetKnownVariableDefinitions(*this, KnownIDs)
28 Перебор — for (const FCameraVariableDefinition& OtherVariableDefinition : OtherInfo.VariableDefinitions)
30   Объявляет — const int32 KnownIndex = KnownIDs.FindRef(OtherVariableDefinition.VariableID, INDEX_NONE);
31   Если (KnownIndex == INDEX_NONE)
33     Вызывает VariableDefinitions.Add(OtherVariableDefinition)
35   Иначе
37     Объявляет — const FCameraVariableDefinition& KnownVariableDefinition(VariableDefinitions[KnownIndex]);
38     Вызывает ensure(KnownVariableDefinition == OtherVariableDefinition)
```

<a id="sym-104653"></a>

## FCameraVariableTableAllocationInfo::Contains

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/CameraVariableTableAllocationInfo.cpp, строка 43 · function

```
bool FCameraVariableTableAllocationInfo::Contains(const FCameraVariableTableAllocationInfo & OtherInfo) const
```

AST · строки 43–58

```
45 Объявляет — TMap<FCameraVariableID, int32> KnownIDs;
46 Вызывает UE::Cameras::Private::GetKnownVariableDefinitions(*this, KnownIDs)
48 Перебор — for (const FCameraVariableDefinition& OtherVariableDefinition : OtherInfo.VariableDefinitions)
50   Объявляет — const int32 KnownIndex = KnownIDs.FindRef(OtherVariableDefinition.VariableID, INDEX_NONE);
51   Если (KnownIndex == INDEX_NONE)
53     Возвращает false
57 Возвращает true
```

<a id="sym-104654"></a>

## UE::Cameras::Private::CreateBlendStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 23 · function

```
TObjectPtr<UBlendStackCameraNode> UE::Cameras::Private::CreateBlendStack(UObject * This,const FObjectInitializer & ObjectInit,const FName & Name,ECameraBlendStackType BlendStackType,ECameraRigLayer Layer)
```

AST · строки 23–32

```
27 Объявляет — TObjectPtr<UBlendStackCameraNode> NewBlendStack = ObjectInit.CreateDefaultSubobject<UBlendStackCameraNode>( This, Name);
29 Записывает в NewBlendStack->BlendStackType значение BlendStackType
30 Записывает в NewBlendStack->Layer значение Layer
31 Возвращает NewBlendStack
```

<a id="sym-104655"></a>

## UDefaultRootCameraNode::UDefaultRootCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 36 · function

```
UDefaultRootCameraNode::UDefaultRootCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 36–45

```
37 Инициализирует — : Super(ObjectInit)
39 Объявляет — using namespace UE::Cameras::Private;
41 Записывает в BaseLayer значение CreateBlendStack(this, ObjectInit, TEXT("BaseLayer"), ECameraBlendStackType::AdditivePersistent, ECameraRigLayer::Base)
42 Записывает в MainLayer значение CreateBlendStack(this, ObjectInit, TEXT("MainLayer"), ECameraBlendStackType::IsolatedTransient, ECameraRigLayer::Main)
43 Записывает в GlobalLayer значение CreateBlendStack(this, ObjectInit, TEXT("GlobalLayer"), ECameraBlendStackType::AdditivePersistent, ECameraRigLayer::Global)
44 Записывает в VisualLayer значение CreateBlendStack(this, ObjectInit, TEXT("VisualLayer"), ECameraBlendStackType::AdditivePersistent, ECameraRigLayer::Visual)
```

<a id="sym-104656"></a>

## UDefaultRootCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 47 · function

```
FCameraNodeEvaluatorPtr UDefaultRootCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 47–51

```
49 Объявляет — using namespace UE::Cameras;
50 Возвращает Builder.BuildEvaluator<FDefaultRootCameraNodeEvaluator>()
```

<a id="sym-104657"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 56 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FDefaultRootCameraNodeEvaluator)
```

Границы Ctags · строки 56–65

```
60 Объявляет — const UDefaultRootCameraNode* Data = GetCameraNodeAs<UDefaultRootCameraNode>();
61 Записывает в BaseLayer значение BuildBlendStackEvaluator<FPersistentBlendStackCameraNodeEvaluator>(Params, Data->BaseLayer)
62 Записывает в MainLayer значение BuildBlendStackEvaluator<FTransientBlendStackCameraNodeEvaluator>(Params, Data->MainLayer)
63 Записывает в GlobalLayer значение BuildBlendStackEvaluator<FPersistentBlendStackCameraNodeEvaluator>(Params, Data->GlobalLayer)
64 Записывает в VisualLayer значение BuildBlendStackEvaluator<FPersistentBlendStackCameraNodeEvaluator>(Params, Data->VisualLayer)
```

<a id="sym-104658"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::BuildBlendStackEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 68 · function

```
EvaluatorType * UE::Cameras::FDefaultRootCameraNodeEvaluator::BuildBlendStackEvaluator(const FCameraNodeEvaluatorBuildParams & Params,UBlendStackCameraNode * BlendStackNode)
```

AST · строки 68–73

```
70 Объявляет — EvaluatorType* BlendStackEvaluator = Params.BuildEvaluatorAs<EvaluatorType>(BlendStackNode);
71 Вызывает BlendStackEvaluator->OnCameraRigEvent().AddRaw(this, &FDefaultRootCameraNodeEvaluator::OnBlendStackEvent)
72 Возвращает BlendStackEvaluator
```

<a id="sym-104659"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 75 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { BaseLayer, MainLayer, GlobalLayer, VisualLayer }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FCameraNodeEvaluatorChildrenView({ BaseLayer, MainLayer, GlobalLayer, VisualLayer })
```

<a id="sym-104660"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 80 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 80–85

```
82 Вызывает Super::OnInitialize(Params, OutResult)
84 Записывает в ParameterSetterService значение Params.Evaluator->FindEvaluationService<FCameraParameterSetterService>()
```

<a id="sym-104661"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 87 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 87–98

```
89 Вызывает BaseLayer->Run(Params, OutResult)
90 Вызывает MainLayer->Run(Params, OutResult)
91 Вызывает GlobalLayer->Run(Params, OutResult)
92 Вызывает SetPreVisualLayerResult(OutResult)
93 Если (Params.EvaluationType != ECameraNodeEvaluationType::IK && Params.EvaluationType != ECameraNodeEvaluationType::ViewRotationPreview)
96   Вызывает VisualLayer->Run(Params, OutResult)
```

<a id="sym-104662"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 100 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

Передаёт управление MainLayer->ExecuteOperation с аргументами Params, Operation. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает MainLayer->ExecuteOperation(Params, Operation)
```

<a id="sym-104663"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 105 · function

```
FCameraRigInstanceID UE::Cameras::FDefaultRootCameraNodeEvaluator::OnActivateCameraRig(const FActivateCameraRigParams & Params)
```

AST · строки 105–149

```
107 Если (Params.Layer == ECameraRigLayer::Main)
109   Вызывает ensure(Params.OrderKey == 0)
110   Объявляет — FBlendStackCameraPushParams PushParams;
111   Записывает в PushParams.EvaluationContext значение Params.EvaluationContext
112   Записывает в PushParams.CameraRig значение Params.CameraRig
113   Записывает в PushParams.TransitionOverride значение Params.TransitionOverride
114   Записывает в PushParams.bForcePush значение Params.bForceActivate
116   Объявляет — const FBlendStackEntryID EntryID = MainLayer->Push(PushParams);
117   Возвращает FCameraRigInstanceID::FromBlendStackEntryID(EntryID, ECameraRigLayer::Main)
119 Иначе
121   Объявляет — FPersistentBlendStackCameraNodeEvaluator* TargetLayer = nullptr;
122   Выбор ветви — switch (Params.Layer)
124     Ветка ECameraRigLayer::Base
125       Записывает в TargetLayer значение BaseLayer
126       Выходит из ближайшего цикла или switch — break;
127     Ветка ECameraRigLayer::Global
128       Записывает в TargetLayer значение GlobalLayer
129       Выходит из ближайшего цикла или switch — break;
130     Ветка ECameraRigLayer::Visual
131       Записывает в TargetLayer значение VisualLayer
132       Выходит из ближайшего цикла или switch — break;
134   Если (ensure(TargetLayer))
136     Объявляет — FBlendStackCameraInsertParams InsertParams;
137     Записывает в InsertParams.EvaluationContext значение Params.EvaluationContext
138     Записывает в InsertParams.CameraRig значение Params.CameraRig
139     Записывает в InsertParams.TransitionOverride значение Params.TransitionOverride
140     Записывает в InsertParams.StackOrder значение Params.OrderKey
141     Записывает в InsertParams.bForceInsert значение Params.bForceActivate
143     Объявляет — const FBlendStackEntryID EntryID = TargetLayer->Insert(InsertParams);
144     Возвращает FCameraRigInstanceID::FromBlendStackEntryID(EntryID, Params.Layer)
148 Возвращает FCameraRigInstanceID()
```

<a id="sym-104664"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 151 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateCameraRig(const FDeactivateCameraRigParams & Params)
```

AST · строки 151–188

```
153 Объявляет — ECameraRigLayer Layer = (Params.InstanceID.IsValid() ? Params.InstanceID.GetLayer() : Params.Layer);
154 Если (Layer == ECameraRigLayer::Main)
156   Объявляет — FBlendStackCameraFreezeParams FreezeParams;
157   Записывает в FreezeParams.EntryID значение Params.InstanceID.ToBlendStackEntryID()
158   Записывает в FreezeParams.CameraRig значение Params.CameraRig
159   Записывает в FreezeParams.EvaluationContext значение Params.EvaluationContext
160   Вызывает MainLayer->Freeze(FreezeParams)
162 Иначе
164   Объявляет — FPersistentBlendStackCameraNodeEvaluator* TargetLayer = nullptr;
165   Выбор ветви — switch (Layer)
167     Ветка ECameraRigLayer::Base
168       Записывает в TargetLayer значение BaseLayer
169       Выходит из ближайшего цикла или switch — break;
170     Ветка ECameraRigLayer::Global
171       Записывает в TargetLayer значение GlobalLayer
172       Выходит из ближайшего цикла или switch — break;
173     Ветка ECameraRigLayer::Visual
174       Записывает в TargetLayer значение VisualLayer
175       Выходит из ближайшего цикла или switch — break;
177   Если (ensure(TargetLayer))
179     Объявляет — FBlendStackCameraRemoveParams RemoveParams;
180     Записывает в RemoveParams.EntryID значение Params.InstanceID.ToBlendStackEntryID()
181     Записывает в RemoveParams.EvaluationContext значение Params.EvaluationContext
182     Записывает в RemoveParams.CameraRig значение Params.CameraRig
183     Записывает в RemoveParams.TransitionOverride значение Params.TransitionOverride
184     Записывает в RemoveParams.bRemoveImmediately значение Params.bDeactiveImmediately
185     Вызывает TargetLayer->Remove(RemoveParams)
```

<a id="sym-104665"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateAllCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 190 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnDeactivateAllCameraRigs(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

AST · строки 190–196

```
192 Вызывает BaseLayer->RemoveAll(InContext, bImmediately)
193 Вызывает MainLayer->FreezeAll(InContext)
194 Вызывает GlobalLayer->RemoveAll(InContext, bImmediately)
195 Вызывает VisualLayer->RemoveAll(InContext, bImmediately)
```

<a id="sym-104666"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 198 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigInfo(FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

AST · строки 198–201

```
200 Записывает в OutCameraRigInfo значение MainLayer->GetActiveCameraRigEvaluationInfo()
```

<a id="sym-104667"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnHasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 203 · function

```
bool UE::Cameras::FDefaultRootCameraNodeEvaluator::OnHasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

Возвращает результат MainLayer->HasAnyRunningCameraRig с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает MainLayer->HasAnyRunningCameraRig(InContext)
```

<a id="sym-104668"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 208 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetCameraRigInfo(const FCameraRigInstanceID InstanceID,FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

AST · строки 208–227

```
210 Объявляет — FPersistentBlendStackCameraNodeEvaluator* TargetLayer = nullptr;
211 Выбор ветви — switch (InstanceID.GetLayer())
213   Ветка ECameraRigLayer::Base
214     Записывает в TargetLayer значение BaseLayer
215     Выходит из ближайшего цикла или switch — break;
216   Ветка ECameraRigLayer::Global
217     Записывает в TargetLayer значение GlobalLayer
218     Выходит из ближайшего цикла или switch — break;
219   Ветка ECameraRigLayer::Visual
220     Записывает в TargetLayer значение VisualLayer
221     Выходит из ближайшего цикла или switch — break;
223 Если (ensure(TargetLayer))
225   Записывает в OutCameraRigInfo значение TargetLayer->GetCameraRigEvaluationInfo(InstanceID.ToBlendStackEntryID())
```

<a id="sym-104669"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetBlendedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 229 · function

```
const FCameraVariableTable * UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetBlendedParameters() const
```

AST · строки 229–232

```
231 Возвращает &MainLayer->GetBlendedParameters()
```

<a id="sym-104670"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuildSingleCameraRigHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 234 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBuildSingleCameraRigHierarchy(const FSingleCameraRigHierarchyBuildParams & Params,FCameraNodeEvaluatorHierarchy & OutHierarchy)
```

AST · строки 234–241

```
236 Вызывает OutHierarchy.Build(BaseLayer)
238 Вызывает OutHierarchy.AppendTagged(Params.CameraRigRangeName, Params.CameraRigInfo.RootEvaluator)
240 Вызывает OutHierarchy.Append(GlobalLayer)
```

<a id="sym-104671"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRunSingleCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 243 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnRunSingleCameraRig(const FSingleCameraRigEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST с фрагментами · строки 243–300

```
245 Вызывает ensure(Params.EvaluationParams.EvaluationContext == Params.CameraRigInfo.EvaluationContext)
246 Объявляет — TSharedPtr<const FCameraEvaluationContext> EvaluationContext = Params.EvaluationParams.EvaluationContext;
248 Вызывает BaseLayer->Run(Params.EvaluationParams, OutResult)
250 Объявляет — FCameraNodeEvaluator* RootEvaluator = Params.CameraRigInfo.RootEvaluator;
255 Объявляет — const FCameraNodeEvaluationResult& InitialResult(EvaluationContext->GetInitialResult());
256 Вызывает OutResult.VariableTable.OverrideAll(InitialResult.VariableTable, true)
257 Вызывает OutResult.ContextDataTable.OverrideAll(InitialResult.ContextDataTable)
259 Если (Params.EvaluationParams.bIsActiveCameraRig)
261   Объявляет — const FCameraNodeEvaluationResult* ActiveOnlyResult = EvaluationContext->GetConditionalResult(ECameraEvaluationDataCondition::ActiveCameraRig);
262   Если (ActiveOnlyResult)
264     Вызывает OutResult.VariableTable.OverrideAll(ActiveOnlyResult->VariableTable, true)
265     Вызывает OutResult.ContextDataTable.OverrideAll(ActiveOnlyResult->ContextDataTable)
269 Если (ParameterSetterService)
271   Вызывает ParameterSetterService->ApplyCameraVariableSetters(OutResult.VariableTable)
274 Объявляет — const FCameraNodeEvaluationResult* CameraRigResult = Params.CameraRigInfo.LastResult;
275 Объявляет — FCameraBlendedParameterUpdateParams InputParams(Params.EvaluationParams, CameraRigResult->CameraPose);
276 Объявляет — FCameraBlendedParameterUpdateResult InputResult(OutResult.VariableTable);
278 Объявляет — FCameraNodeEvaluatorHierarchy Hierarchy(RootEvaluator);
279 Вызывает Hierarchy.CallUpdateParameters(InputParams, InputResult)
285 Объявляет — const FCameraNodeEvaluationResult& InitialResult(EvaluationContext->GetInitialResult());
286 Вызывает OutResult.CameraPose.OverrideChanged(InitialResult.CameraPose)
287 Записывает в OutResult.bIsCameraCut значение (OutResult.bIsCameraCut || InitialResult.bIsCameraCut)
288 Записывает в OutResult.bIsValid значение true
290 Если (RootEvaluator)
292   Вызывает RootEvaluator->Run(Params.EvaluationParams, OutResult)
296 Вызывает GlobalLayer->Run(Params.EvaluationParams, OutResult)
299 Записывает в OutResult.bIsValid значение true
```

<a id="sym-104672"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 302 · function

```
TSharedPtr<FCameraActionScope> UE::Cameras::FDefaultRootCameraNodeEvaluator::OnGetActiveCameraRigActionScope(bool bCreateIfNeeded)
```

Возвращает результат MainLayer->GetActiveCameraRigActionScope с аргументами bCreateIfNeeded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает MainLayer->GetActiveCameraRigActionScope(bCreateIfNeeded)
```

<a id="sym-104673"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBlendStackEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 307 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluator::OnBlendStackEvent(const FBlendStackCameraRigEvent & InEvent)
```

AST · строки 307–345

```
309 Если (InEvent.EventType == EBlendStackCameraRigEventType::Pushed || InEvent.EventType == EBlendStackCameraRigEventType::Popped)
312   Объявляет — FRootCameraNodeCameraRigEvent RootEvent;
313   Записывает в RootEvent.CameraRigInfo значение InEvent.CameraRigInfo
314   Записывает в RootEvent.Transition значение InEvent.Transition
316   Выбор ветви — switch (InEvent.EventType)
318     Ветка EBlendStackCameraRigEventType::Pushed
319       Записывает в RootEvent.EventType значение ERootCameraNodeCameraRigEventType::Activated
320       Выходит из ближайшего цикла или switch — break;
321     Ветка EBlendStackCameraRigEventType::Popped
322       Записывает в RootEvent.EventType значение ERootCameraNodeCameraRigEventType::Deactivated
323       Выходит из ближайшего цикла или switch — break;
326   Если (InEvent.BlendStackEvaluator == BaseLayer)
328     Записывает в RootEvent.EventLayer значение ECameraRigLayer::Base
330   Иначе
330     Если (InEvent.BlendStackEvaluator == MainLayer)
332       Записывает в RootEvent.EventLayer значение ECameraRigLayer::Main
334     Иначе
334       Если (InEvent.BlendStackEvaluator == GlobalLayer)
336         Записывает в RootEvent.EventLayer значение ECameraRigLayer::Global
338       Иначе
338         Если (InEvent.BlendStackEvaluator == VisualLayer)
340           Записывает в RootEvent.EventLayer значение ECameraRigLayer::Visual
343   Вызывает BroadcastCameraRigEvent(RootEvent)
```

<a id="sym-104674"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_END

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 350 · function

```
,FDefaultRootCameraNodeEvaluatorDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_END()
```

Границы Ctags · строки 350–366

```
357 Объявляет — FBlendStacksCameraDebugBlock& DebugBlock = Builder.BuildDebugBlock<FBlendStacksCameraDebugBlock>();
359 Вызывает DebugBlock.AddBlendStack(TEXT("Base Layer"), BaseLayer->BuildDetailedDebugBlock(Params, FColorList::Grey, FColorList::LightGrey, Builder))
360 Вызывает DebugBlock.AddBlendStack(TEXT("Main Layer"), MainLayer->BuildDetailedDebugBlock(Params, FColorList::LightBlue, FColorList::SlateBlue, Builder))
361 Вызывает DebugBlock.AddBlendStack(TEXT("Global Layer"), GlobalLayer->BuildDetailedDebugBlock(Params, FColorList::Orange, FColorList::OrangeRed, Builder))
362 Вызывает DebugBlock.AddBlendStack(TEXT("Visual Layer"), VisualLayer->BuildDetailedDebugBlock(Params, FColorList::Pink, FColorList::NeonPink, Builder))
365 Вызывает Builder.GetRootDebugBlock().AddChild(&DebugBlock)
```

<a id="sym-104675"></a>

## UE::Cameras::FDefaultRootCameraNodeEvaluatorDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/DefaultRootCameraNode.cpp, строка 368 · function

```
void UE::Cameras::FDefaultRootCameraNodeEvaluatorDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 368–370

```
369 Пустое тело функции.
```

<a id="sym-104676"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 16 · function

```
void UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter(FName ParameterName,ECameraVariableType VariableType,const UScriptStruct * BlendableStructType,const uint8 * DefaultValue,FCameraVariableID * OverrideVariableID,UCameraVariableAsset * OverrideVariable)
```

Передаёт управление BlendableParameters.Add с аргументами { ParameterName, VariableType, BlendableStructType, DefaultValue, OverrideVariableID, OverrideVariable }. Сам вызов записан как отдельная инструкция.

AST · строки 16–25

```
24 Вызывает BlendableParameters.Add({ ParameterName, VariableType, BlendableStructType, DefaultValue, OverrideVariableID, OverrideVariable })
```

<a id="sym-104677"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 27 · function

```
void UE::Cameras::FCameraNodeParameterInfos::AddBlendableParameter(FCustomCameraNodeBlendableParameter & Parameter,const uint8 * DefaultValue)
```

Передаёт управление AddBlendableParameter с аргументами  Parameter.ParameterName, Parameter.VariableType, Parameter.BlendableStructType, DefaultValue, &Parameter.OverrideVariableID, Parameter.OverrideVariable. Сам вызов записан как отдельная инструкция.

AST · строки 27–36

```
29 Вызывает AddBlendableParameter( Parameter.ParameterName, Parameter.VariableType, Parameter.BlendableStructType, DefaultValue, &Parameter.OverrideVariableID, Parameter.OverrideVariable)
```

<a id="sym-104678"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 38 · function

```
void UE::Cameras::FCameraNodeParameterInfos::AddDataParameter(FName ParameterName,ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,const uint8 * DefaultValue,FCameraContextDataID * OverrideDataID)
```

Передаёт управление DataParameters.Add с аргументами { ParameterName, DataType, DataContainerType, DataTypeObject, DefaultValue, OverrideDataID }. Сам вызов записан как отдельная инструкция.

AST · строки 38–47

```
46 Вызывает DataParameters.Add({ ParameterName, DataType, DataContainerType, DataTypeObject, DefaultValue, OverrideDataID })
```

<a id="sym-104679"></a>

## UE::Cameras::FCameraNodeParameterInfos::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 49 · function

```
void UE::Cameras::FCameraNodeParameterInfos::AddDataParameter(FCustomCameraNodeDataParameter & Parameter,const uint8 * DefaultValue)
```

Передаёт управление AddDataParameter с аргументами  Parameter.ParameterName, Parameter.DataType, Parameter.DataContainerType, Parameter.DataTypeObject, DefaultValue, &Parameter.OverrideDataID. Сам вызов записан как отдельная инструкция.

AST · строки 49–58

```
51 Вызывает AddDataParameter( Parameter.ParameterName, Parameter.DataType, Parameter.DataContainerType, Parameter.DataTypeObject, DefaultValue, &Parameter.OverrideDataID)
```

<a id="sym-104680"></a>

## UE::Cameras::FCameraNodeParameterInfos::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 60 · function

```
void UE::Cameras::FCameraNodeParameterInfos::Reset()
```

AST · строки 60–64

```
62 Вызывает BlendableParameters.Reset()
63 Вызывает DataParameters.Reset()
```

<a id="sym-104681"></a>

## UE::Cameras::FCameraNodeParameterInfos::FindBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 66 · function

```
const FCameraNodeBlendableParameterInfo * UE::Cameras::FCameraNodeParameterInfos::FindBlendableParameter(FName ParameterName) const
```

AST · строки 66–76

```
68 Перебор — for (const FBlendableParameterInfo& BlendableParameter : BlendableParameters)
70   Если (BlendableParameter.ParameterName == ParameterName)
72     Возвращает &BlendableParameter
75 Возвращает nullptr
```

<a id="sym-104682"></a>

## UE::Cameras::FCameraNodeParameterInfos::FindDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 78 · function

```
const FCameraNodeDataParameterInfo * UE::Cameras::FCameraNodeParameterInfos::FindDataParameter(FName ParameterName) const
```

AST · строки 78–88

```
80 Перебор — for (const FDataParameterInfo& DataParameter : DataParameters)
82   Если (DataParameter.ParameterName == ParameterName)
84     Возвращает &DataParameter
87 Возвращает nullptr
```

<a id="sym-104683"></a>

## UE::Cameras::FCameraNodeParameterInfos::BuildFrom

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 90 · function

```
void UE::Cameras::FCameraNodeParameterInfos::BuildFrom(UCameraNode * InCameraNode)
```

AST с фрагментами · строки 90–313

```
92 Вызывает Reset()
94 Если (!ensure(InCameraNode))
96   Завершает вызов без значения
99 Объявляет — UClass* CameraNodeClass = InCameraNode->GetClass();
101 Цикл — for (TFieldIterator<FProperty> It(CameraNodeClass); It; ++It)
103   Операция — FProperty* Property(*It)
106   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
108     Объявляет — bool bIsCameraParameterProperty = true;
109     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ if (StructProperty->Struct == F##ValueName##CameraParameter::StaticStruct())\ {\ auto* CameraParameterPtr = StructProperty->ContainerPtrToValuePtr<F##ValueName##CameraParameter>(InCameraNode);\ AddBlendableParameter(\ StructProperty->GetFName(),\ ECameraVariableType::ValueName,\ nullptr,\ reinterpret_cast<uint8*>(&CameraParameterPtr->Value),\ &CameraParameterPtr->VariableID,\ CameraParameterPtr->Variable);\ }\ else if (StructProperty->Struct == F##ValueName##CameraVariableReference::StaticStruct())\ {\ auto* VariableReferencePtr = StructProperty->ContainerPtrToValuePtr<F##ValueName##CameraVariableReference>(InCameraNode);\ AddBlendableParameter(\ StructProperty->GetFName(),\ ECameraVariableType::ValueName,\ nullptr,\ nullptr,\ &VariableReferencePtr->VariableID,\ VariableReferencePtr->Variable);\ }\ else
133     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
134     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
137     Записывает в bIsCameraParameterProperty значение false
140     Если (bIsCameraParameterProperty)
142       Переходит к следующей итерации — continue;
147   Объявляет — const FName BlendableIDPropertyName = FName(It->GetName() + TEXT("BlendableID"));
148   Объявляет — FStructProperty* BlendableIDStructProperty = CastField<FStructProperty>(CameraNodeClass->FindPropertyByName(BlendableIDPropertyName));
149   Если (BlendableIDStructProperty && BlendableIDStructProperty->Struct == FCameraVariableID::StaticStruct())
151     Объявляет — bool bIsCameraParameterProperty = true;
152     Объявляет — ECameraVariableType VariableType = ECameraVariableType::Boolean;
153     Объявляет — UScriptStruct* VariableTypeObject = nullptr;
154     Если (Property->IsA<FBoolProperty>())
156       Записывает в VariableType значение ECameraVariableType::Boolean
158     Иначе
158       Если (Property->IsA<FIntProperty>())
160         Записывает в VariableType значение ECameraVariableType::Integer32
162       Иначе
162         Если (Property->IsA<FFloatProperty>())
164           Записывает в VariableType значение ECameraVariableType::Float
166         Иначе
166           Если (Property->IsA<FDoubleProperty>())
168             Записывает в VariableType значение ECameraVariableType::Double
170           Иначе
170             Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
172               Если (StructProperty->Struct == TVariantStructure<FVector2f>::Get())
174                 Записывает в VariableType значение ECameraVariableType::Vector2f
176               Иначе
176                 Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get())
178                   Записывает в VariableType значение ECameraVariableType::Vector2d
180                 Иначе
180                   Если (StructProperty->Struct == TVariantStructure<FVector3f>::Get())
182                     Записывает в VariableType значение ECameraVariableType::Vector3f
184                   Иначе
184                     Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
186                       Записывает в VariableType значение ECameraVariableType::Vector3d
188                     Иначе
188                       Если (StructProperty->Struct == TVariantStructure<FVector4f>::Get())
190                         Записывает в VariableType значение ECameraVariableType::Vector4f
192                       Иначе
192                         Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
194                           Записывает в VariableType значение ECameraVariableType::Vector4d
196                         Иначе
196                           Если (StructProperty->Struct == TVariantStructure<FRotator3f>::Get())
198                             Записывает в VariableType значение ECameraVariableType::Rotator3f
200                           Иначе
200                             Если (StructProperty->Struct == TBaseStructure<FRotator>::Get())
202                               Записывает в VariableType значение ECameraVariableType::Rotator3d
204                             Иначе
204                               Если (StructProperty->Struct == TVariantStructure<FTransform3f>::Get())
206                                 Записывает в VariableType значение ECameraVariableType::Transform3f
208                               Иначе
208                                 Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
210                                   Записывает в VariableType значение ECameraVariableType::Transform3d
212                                 Иначе
215                                   Записывает в VariableType значение ECameraVariableType::BlendableStruct
216                                   Записывает в VariableTypeObject значение StructProperty->Struct
219             Иначе
221               Записывает в bIsCameraParameterProperty значение false
224     Если (bIsCameraParameterProperty)
226       Объявляет — void* DefaultValue = Property->ContainerPtrToValuePtr<void>(InCameraNode);
227       Объявляет — FCameraVariableID* BlendableID = BlendableIDStructProperty->ContainerPtrToValuePtr<FCameraVariableID>(InCameraNode);
228       Вызывает AddBlendableParameter( Property->GetFName(), VariableType, VariableTypeObject, static_cast<uint8*>(DefaultValue), BlendableID, nullptr)
235       Переходит к следующей итерации — continue;
240   Объявляет — const FName DataIDPropertyName = FName(It->GetName() + TEXT("DataID"));
241   Объявляет — FStructProperty* DataIDStructProperty = CastField<FStructProperty>(CameraNodeClass->FindPropertyByName(DataIDPropertyName));
242   Если (DataIDStructProperty && DataIDStructProperty->Struct == FCameraContextDataID::StaticStruct())
244     Объявляет — bool bIsDataProperty = true;
245     Объявляет — ECameraContextDataType DataPropertyType = ECameraContextDataType::Name;
246     Объявляет — ECameraContextDataContainerType DataPropertyContainerType = ECameraContextDataContainerType::None;
247     Объявляет — UObject* DataPropertyTypeObject = nullptr;
249     Объявляет — bool bHasDataPropertyContainer = false;
250     Объявляет — FProperty* ActualProperty = Property;
251     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
253       Записывает в bHasDataPropertyContainer значение true
254       Записывает в ActualProperty значение ArrayProperty->Inner
255       Записывает в DataPropertyContainerType значение ECameraContextDataContainerType::Array
258     Если (ActualProperty->IsA<FNameProperty>())
260       Записывает в DataPropertyType значение ECameraContextDataType::Name
262     Иначе
262       Если (ActualProperty->IsA<FStrProperty>())
264         Записывает в DataPropertyType значение ECameraContextDataType::String
266       Иначе
266         Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(ActualProperty))
268           Записывает в DataPropertyType значение ECameraContextDataType::Enum
269           Записывает в DataPropertyTypeObject значение EnumProperty->GetEnum()
271         Иначе
271           Если (FStructProperty* StructProperty = CastField<FStructProperty>(ActualProperty))
273             Записывает в DataPropertyType значение ECameraContextDataType::Struct
274             Записывает в DataPropertyTypeObject значение StructProperty->Struct
276           Иначе
276             Если (FClassProperty* ClassProperty = CastField<FClassProperty>(ActualProperty))
278               Записывает в DataPropertyType значение ECameraContextDataType::Class
279               Записывает в DataPropertyTypeObject значение ClassProperty->MetaClass
281             Иначе
281               Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ActualProperty))
283                 Записывает в DataPropertyType значение ECameraContextDataType::Object
284                 Записывает в DataPropertyTypeObject значение ObjectProperty->PropertyClass
286               Иначе
288                 Записывает в bIsDataProperty значение false
291     Если (bIsDataProperty)
293       Объявляет — void* DefaultValue = !bHasDataPropertyContainer ? Property->ContainerPtrToValuePtr<void>(InCameraNode) : nullptr;
295       Объявляет — FCameraContextDataID* DataID = DataIDStructProperty->ContainerPtrToValuePtr<FCameraContextDataID>(InCameraNode);
296       Вызывает AddDataParameter( Property->GetFName(), DataPropertyType, DataPropertyContainerType, DataPropertyTypeObject, static_cast<uint8*>(DefaultValue), DataID)
303       Переходит к следующей итерации — continue;
309 Если (ICustomCameraNodeParameterProvider* CustomParameterProvider = Cast<ICustomCameraNodeParameterProvider>(InCameraNode))
311   Вызывает CustomParameterProvider->GetCustomCameraNodeParameters(*this)
```

<a id="sym-104684"></a>

## ICustomCameraNodeParameterProvider::OnCustomCameraNodeParametersChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ICustomCameraNodeParameterProvider.cpp, строка 317 · function

```
void ICustomCameraNodeParameterProvider::OnCustomCameraNodeParametersChanged(const UCameraNode * ThisAsCameraNode) const
```

AST · строки 317–322

```
319 Объявляет — using namespace UE::Cameras;
321 Вызывает FGameplayCamerasDelegates::OnCustomCameraNodeParametersChanged().Broadcast(ThisAsCameraNode)
```

<a id="sym-104685"></a>

## UObjectTreeGraphComment::UObjectTreeGraphComment

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ObjectTreeGraphComment.cpp, строка 7 · function

```
UObjectTreeGraphComment::UObjectTreeGraphComment(const FObjectInitializer & ObjInit)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjInit)
9 Пустое тело функции.
```

<a id="sym-104686"></a>

## UObjectTreeGraphComment::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ObjectTreeGraphComment.cpp, строка 14 · function

```
void UObjectTreeGraphComment::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

AST · строки 14–18

```
16 Записывает в NodePosX значение GraphNodePos.X
17 Записывает в NodePosY значение GraphNodePos.Y
```

<a id="sym-104687"></a>

## UObjectTreeGraphComment::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ObjectTreeGraphComment.cpp, строка 20 · function

```
void UObjectTreeGraphComment::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

AST · строки 20–26

```
22 Вызывает Modify(bMarkDirty)
24 Записывает в GraphNodePos.X значение NodePosX
25 Записывает в GraphNodePos.Y значение NodePosY
```

<a id="sym-104688"></a>

## UObjectTreeGraphComment::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ObjectTreeGraphComment.cpp, строка 28 · function

```
void UObjectTreeGraphComment::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

AST · строки 28–31

```
30 Записывает в OutName значение FText::FromString(CommentText)
```

<a id="sym-104689"></a>

## UObjectTreeGraphComment::OnRenameGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ObjectTreeGraphComment.cpp, строка 33 · function

```
void UObjectTreeGraphComment::OnRenameGraphNode(FName InGraphName,const FString & NewName)
```

AST · строки 33–38

```
35 Вызывает Modify()
37 Записывает в CommentText значение NewName
```

<a id="sym-104690"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 18 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FPersistentBlendStackCameraNodeEvaluator)
```

Границы Ctags · строки 18–88

```
23 Если (!Params.bForceInsert)
25   Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
27     Объявляет — const FCameraRigEntry& Entry(Entries[Index]);
28     Объявляет — const FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[Index]);
30     Если (!Entry.Flags.bIsFrozen && Entry.CameraRig == Params.CameraRig && Entry.EvaluationContext == Params.EvaluationContext && EntryExtraInfo.StackOrder == Params.StackOrder)
35       Возвращает FBlendStackEntryID()
40 Объявляет — UObject* Outer = const_cast<UObject*>((UObject*)GetCameraNode());
41 Объявляет — UBlendStackRootCameraNode* EntryRootNode = NewObject<UBlendStackRootCameraNode>(Outer, NAME_None);
43 Записывает в EntryRootNode->RootNode значение Params.CameraRig->RootNode
46 Объявляет — UBlendCameraNode* ModeBlend = nullptr;
47 Если (const UCameraRigTransition* Transition = FindEnterTransition(Params))
49   Записывает в ModeBlend значение Transition->Blend
51 Если (!ModeBlend)
53   Записывает в ModeBlend значение NewObject<UPopBlendCameraNode>(EntryRootNode, NAME_None)
55 Записывает в EntryRootNode->Blend значение ModeBlend
58 Объявляет — FCameraRigEntry NewEntry;
59 Вызывает InitializeEntry( NewEntry, Params.CameraRig, Params.EvaluationContext, EntryRootNode, false)
66 Объявляет — FCameraRigEntryExtraInfo NewExtraInfo;
67 Записывает в NewExtraInfo.StackOrder значение Params.StackOrder
68 Записывает в NewExtraInfo.BlendStatus значение EBlendStatus::BlendIn
70 Ветка препроцессора — #if WITH_EDITOR
71   Вызывает AddPackageListeners(NewEntry)
74 Объявляет — const FBlendStackEntryID AddedEntryID(NewEntry.EntryID);
76 Вызывает ensure(Entries.Num() == EntryExtraInfos.Num())
78 Объявляет — const int32 AddedIndex = Algo::UpperBoundBy(EntryExtraInfos, Params.StackOrder, &FCameraRigEntryExtraInfo::StackOrder);
79 Вызывает Entries.Insert(MoveTemp(NewEntry), AddedIndex)
80 Вызывает EntryExtraInfos.Insert(MoveTemp(NewExtraInfo), AddedIndex)
82 Если (OnCameraRigEventDelegate.IsBound())
84   Вызывает BroadcastCameraRigEvent(EBlendStackCameraRigEventType::Pushed, Entries[AddedIndex], nullptr)
87 Возвращает AddedEntryID
```

<a id="sym-104691"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::Remove

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 90 · function

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::Remove(const FBlendStackCameraRemoveParams & Params)
```

AST · строки 90–121

```
92 Объявляет — TArray<int32, TInlineAllocator<4>> EntriesToRemove;
94 Если (Params.EntryID.IsValid())
97   Объявляет — const int32 EntryIndex = IndexOfEntry(Params.EntryID);
98   Если (EntryIndex != INDEX_NONE)
100     Вызывает EntriesToRemove.Add(EntryIndex)
103 Иначе
106   Цикл — for (int32 Index = Entries.Num() - 1; Index >= 0; --Index)
108     Объявляет — FCameraRigEntry& Entry(Entries[Index]);
109     Если (Entry.CameraRig == Params.CameraRig && Entry.EvaluationContext == Params.EvaluationContext)
112       Вызывает EntriesToRemove.Add(Index)
117 Перебор — for (int32 Index : EntriesToRemove)
119   Вызывает RemoveEntry(Index, Params.TransitionOverride, Params.bRemoveImmediately)
```

<a id="sym-104692"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 123 · function

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveAll(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

AST · строки 123–139

```
125 Объявляет — TArray<int32, TInlineAllocator<4>> EntriesToRemove;
126 Цикл — for (int32 Index = Entries.Num() - 1; Index >= 0; --Index)
128   Объявляет — FCameraRigEntry& Entry(Entries[Index]);
129   Если (Entry.EvaluationContext == InContext)
131     Вызывает EntriesToRemove.Add(Index)
135 Перебор — for (int32 Index : EntriesToRemove)
137   Вызывает RemoveEntry(Index, nullptr, bImmediately)
```

<a id="sym-104693"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 141 · function

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::RemoveEntry(int32 EntryIndex,const UCameraRigTransition * TransitionOverride,bool bImmediately)
```

AST · строки 141–207

```
143 Вызывает ensure(Entries.IsValidIndex(EntryIndex))
147 Если (bImmediately)
149   Вызывает PopEntry(EntryIndex)
150   Вызывает EntryExtraInfos.RemoveAt(EntryIndex)
152 Иначе
154   Объявляет — FCameraRigEntry& Entry(Entries[EntryIndex]);
155   Объявляет — FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[EntryIndex]);
156   Объявляет — const UCameraRigTransition* Transition = FindExitTransition(Entry, TransitionOverride);
157   Если (Transition && Transition->Blend)
160     Если (EntryExtraInfo.BlendStatus != EBlendStatus::BlendOut)
162       Объявляет — FCameraNodeEvaluatorBuilder BlendOutBuilder(Entry.EvaluatorStorage);
163       Объявляет — FCameraNodeEvaluatorBuildParams BlendOutBuildParams(BlendOutBuilder);
164       Объявляет — FBlendCameraNodeEvaluator* BlendOutEvaluator = BlendOutBuildParams.BuildEvaluatorAs<FBlendCameraNodeEvaluator>(Transition->Blend);
166       Объявляет — FCameraNodeEvaluatorInitializeParams BlendOutInitParams;
167       Записывает в BlendOutInitParams.Evaluator значение OwningEvaluator
168       Записывает в BlendOutInitParams.EvaluationContext значение Entry.EvaluationContext.Pin()
169       Записывает в BlendOutInitParams.Layer значение Layer
170       Вызывает BlendOutEvaluator->Initialize(BlendOutInitParams, Entry.Result)
175       Если (!BlendOutEvaluator->SetReversed(true))
177         Записывает в BlendOutEvaluator значение Entry.EvaluatorStorage.BuildEvaluator<FReverseBlendCameraNodeEvaluator>(BlendOutEvaluator)
179       Если (EntryExtraInfo.BlendStatus == EBlendStatus::BlendIn)
181         Объявляет — FBlendCameraNodeEvaluator* OngoingBlend = Entry.RootEvaluator->GetBlendEvaluator();
183         Объявляет — FCameraNodeBlendInterruptionParams InterruptionParams;
184         Записывает в InterruptionParams.InterruptedBlend значение OngoingBlend
185         Если (!BlendOutEvaluator->InitializeFromInterruption(InterruptionParams))
187           Записывает в BlendOutEvaluator значение Entry.EvaluatorStorage.BuildEvaluator<FInterruptedBlendCameraNodeEvaluator>(BlendOutEvaluator, OngoingBlend)
192       Вызывает Entry.RootEvaluator->SetBlendEvaluator(BlendOutEvaluator)
194       Записывает в EntryExtraInfo.BlendStatus значение EBlendStatus::BlendOut
195       Записывает в EntryExtraInfo.bIsBlendFinished значение false
196       Записывает в EntryExtraInfo.bIsBlendFull значение false
200   Иначе
203     Вызывает PopEntry(EntryIndex)
204     Вызывает EntryExtraInfos.RemoveAt(EntryIndex)
```

<a id="sym-104694"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 209 · function

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 209–222

```
211 Вызывает ensure(Entries.Num() == EntryExtraInfos.Num())
214 Объявляет — TArray<FResolvedEntry> ResolvedEntries;
215 Вызывает ResolveEntries(Params, ResolvedEntries)
218 Вызывает InternalUpdate(ResolvedEntries, Params, OutResult)
221 Вызывает OnRunFinished(OutResult)
```

<a id="sym-104695"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::InternalUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 224 · function

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::InternalUpdate(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST с фрагментами · строки 224–354

```
226 Объявляет — TArray<int32, TInlineAllocator<4>> EntriesToRemove;
228 Перебор — for (FResolvedEntry& ResolvedEntry : ResolvedEntries)
230   Операция — FCameraRigEntry& Entry(ResolvedEntry.Entry)
231   Объявляет — FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[ResolvedEntry.EntryIndex]);
233   Если (!Entry.Flags.bIsFrozen && ResolvedEntry.Context.IsValid())
235     Объявляет — FCameraNodeEvaluationParams CurParams(Params);
236     Записывает в CurParams.EvaluationContext значение ResolvedEntry.Context
237     Записывает в CurParams.bIsFirstFrame значение Entry.Flags.bIsFirstFrame
239     Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
243     Вызывает CurResult.Reset()
246     Записывает в CurResult.CameraPose значение OutResult.CameraPose
247     Вызывает CurResult.VariableTable.OverrideAll(OutResult.VariableTable)
248     Вызывает CurResult.CameraRigJoints.OverrideAll(OutResult.CameraRigJoints)
249     Вызывает CurResult.PostProcessSettings.OverrideAll(OutResult.PostProcessSettings)
255     Объявляет — const FCameraNodeEvaluationResult& ContextResult(Entry.ContextResult);
256     Вызывает CurResult.VariableTable.OverrideAll(ContextResult.VariableTable, true)
257     Вызывает CurResult.ContextDataTable.OverrideAll(ContextResult.ContextDataTable)
260     Записывает в CurResult.bIsCameraCut значение OutResult.bIsCameraCut || ContextResult.bIsCameraCut || Entry.Flags.bForceCameraCut
261     Записывает в CurResult.bIsValid значение true
266     Объявляет — FCameraBlendedParameterUpdateParams InputParams(CurParams, CurResult.CameraPose);
267     Объявляет — FCameraBlendedParameterUpdateResult InputResult(CurResult.VariableTable);
269     Вызывает Entry.EvaluatorHierarchy.ForEachEvaluator(ECameraNodeEvaluatorFlags::NeedsParameterUpdate, [&InputParams, &InputResult](FCameraNodeEvaluator* ParameterEvaluator) { ParameterEvaluator->UpdateParameters(InputParams, InputResult); })
277     Объявляет — FBlendCameraNodeEvaluator* EntryBlendEvaluator = Entry.RootEvaluator->GetBlendEvaluator();
278     Если (EntryBlendEvaluator)
280       Вызывает EntryBlendEvaluator->Run(CurParams, CurResult)
284     Если (EntryBlendEvaluator)
286       Объявляет — FCameraNodePreBlendParams PreBlendParams(CurParams, CurResult.CameraPose, CurResult.VariableTable);
287       Записывает в PreBlendParams.VariableTableFilter значение ECameraVariableTableFilter::InputOnly
289       Объявляет — FCameraNodePreBlendResult PreBlendResult(OutResult.VariableTable);
291       Вызывает EntryBlendEvaluator->BlendParameters(PreBlendParams, PreBlendResult)
293     Иначе
295       Вызывает OutResult.VariableTable.Override(CurResult.VariableTable, ECameraVariableTableFilter::InputOnly)
299     Объявляет — FCameraNodeEvaluator* RootEvaluator = Entry.RootEvaluator->GetRootEvaluator();
300     Если (RootEvaluator)
302       Вызывает RootEvaluator->Run(CurParams, CurResult)
306     Если (EntryBlendEvaluator)
308       Объявляет — FCameraNodeBlendParams BlendParams(CurParams, CurResult);
309       Объявляет — FCameraNodeBlendResult BlendResult(OutResult);
311       Вызывает EntryBlendEvaluator->BlendResults(BlendParams, BlendResult)
313       Записывает в EntryExtraInfo.bIsBlendFinished значение BlendResult.bIsBlendFinished
314       Записывает в EntryExtraInfo.bIsBlendFull значение BlendResult.bIsBlendFull
316     Иначе
318       Вызывает OutResult.OverrideAll(CurResult)
322     Если (EntryExtraInfo.BlendStatus == EBlendStatus::BlendIn)
324       Если (EntryExtraInfo.bIsBlendFull && EntryExtraInfo.bIsBlendFinished)
326         Записывает в EntryExtraInfo.BlendStatus значение EBlendStatus::None
329     Иначе
329       Если (EntryExtraInfo.BlendStatus == EBlendStatus::BlendOut)
331         Если (EntryExtraInfo.bIsBlendFull && EntryExtraInfo.bIsBlendFinished)
333           Вызывает EntriesToRemove.Add(ResolvedEntry.EntryIndex)
337   Иначе
339     Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
341     Вызывает OutResult.VariableTable.Override(CurResult.VariableTable, ECameraVariableTableFilter::None)
342     Вызывает OutResult.OverrideAll(CurResult)
346 Если (!Params.IsStatelessEvaluation())
348   Цикл — for (int32 Index = EntriesToRemove.Num() - 1; Index >= 0; --Index)
350     Вызывает PopEntry(EntriesToRemove[Index])
351     Вызывает EntryExtraInfos.RemoveAt(EntriesToRemove[Index])
```

<a id="sym-104696"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::InternalUpdate::__anone539be850102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 271 · function

```
UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::InternalUpdate::__anone539be850102(FCameraNodeEvaluator* ParameterEvaluator)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [&InputParams, &InputResult]
272 Вызывает ParameterEvaluator->UpdateParameters(InputParams, InputResult)
```

<a id="sym-104697"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 356 · function

```
const UCameraRigTransition * UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindEnterTransition(const FBlendStackCameraInsertParams & Params) const
```

AST · строки 356–369

```
359 Если (Params.TransitionOverride)
361   Возвращает Params.TransitionOverride
365 Возвращает FCameraRigTransitionFinder::FindTransition( Params.CameraRig->EnterTransitions, nullptr, nullptr, nullptr, false, Params.EvaluationContext, Params.CameraRig, nullptr)
```

<a id="sym-104698"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 371 · function

```
const UCameraRigTransition * UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::FindExitTransition(const FCameraRigEntry & Entry,const UCameraRigTransition * TransitionOverride) const
```

AST · строки 371–384

```
374 Если (TransitionOverride)
376   Возвращает TransitionOverride
380 Возвращает FCameraRigTransitionFinder::FindTransition( Entry.CameraRig->ExitTransitions, Entry.EvaluationContext.Pin(), Entry.CameraRig, nullptr, Entry.Flags.bIsFrozen, nullptr, nullptr, nullptr)
```

<a id="sym-104699"></a>

## UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnEntryReinitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PersistentBlendStackCameraNode.cpp, строка 388 · function

```
void UE::Cameras::FPersistentBlendStackCameraNodeEvaluator::OnEntryReinitialized(int32 EntryIndex)
```

AST · строки 388–403

```
390 Если (!ensure(EntryExtraInfos.IsValidIndex(EntryIndex)))
392   Завершает вызов без значения
395 Объявляет — FCameraRigEntryExtraInfo& ExtraInfo = EntryExtraInfos[EntryIndex];
399 Записывает в ExtraInfo.bIsBlendFull значение true
400 Записывает в ExtraInfo.bIsBlendFinished значение true
401 Записывает в ExtraInfo.BlendStatus значение EBlendStatus::None
```

<a id="sym-104700"></a>

## UE::Cameras::FPostProcessSettingsCollection::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 16 · function

```
void UE::Cameras::FPostProcessSettingsCollection::Reset()
```

AST · строки 16–23

```
18 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
19   Записывает в PostProcessSettings значение FPostProcessSettings::GetDefault()
20   Ветка препроцессора — #else
21     Записывает в PostProcessSettings значение FPostProcessSettings()
```

<a id="sym-104701"></a>

## UE::Cameras::FPostProcessSettingsCollection::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 25 · function

```
void UE::Cameras::FPostProcessSettingsCollection::OverrideAll(const FPostProcessSettingsCollection & OtherCollection)
```

Выполняет присваивание PostProcessSettings из OtherCollection.PostProcessSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в PostProcessSettings значение OtherCollection.PostProcessSettings
```

<a id="sym-104702"></a>

## UE::Cameras::FPostProcessSettingsCollection::OverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 30 · function

```
void UE::Cameras::FPostProcessSettingsCollection::OverrideChanged(const FPostProcessSettingsCollection & OtherCollection)
```

Передаёт управление OverrideChanged с аргументами OtherCollection.PostProcessSettings. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает OverrideChanged(OtherCollection.PostProcessSettings)
```

<a id="sym-104703"></a>

## UE::Cameras::FPostProcessSettingsCollection::OverrideChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 35 · function

```
void UE::Cameras::FPostProcessSettingsCollection::OverrideChanged(const FPostProcessSettings & OtherPostProcessSettings)
```

AST · строки 35–41

```
37 Объявляет — FPostProcessSettings& ThisPP = PostProcessSettings;
38 Объявляет — const FPostProcessSettings& OtherPP = OtherPostProcessSettings;
40 Вызывает FPostProcessUtils::OverridePostProcessSettings(ThisPP, OtherPP)
```

<a id="sym-104704"></a>

## UE::Cameras::FPostProcessSettingsCollection::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 43 · function

```
void UE::Cameras::FPostProcessSettingsCollection::LerpAll(const FPostProcessSettingsCollection & ToCollection,float BlendFactor)
```

Передаёт управление LerpAll с аргументами ToCollection.PostProcessSettings, BlendFactor. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает LerpAll(ToCollection.PostProcessSettings, BlendFactor)
```

<a id="sym-104705"></a>

## UE::Cameras::FPostProcessSettingsCollection::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 48 · function

```
void UE::Cameras::FPostProcessSettingsCollection::LerpAll(const FPostProcessSettings & ToPostProcessSettings,float BlendFactor)
```

Передаёт управление InternalLerp с аргументами ToPostProcessSettings, BlendFactor. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает InternalLerp(ToPostProcessSettings, BlendFactor)
```

<a id="sym-104706"></a>

## UE::Cameras::FPostProcessSettingsCollection::InternalLerp

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 53 · function

```
void UE::Cameras::FPostProcessSettingsCollection::InternalLerp(const FPostProcessSettings & ToPostProcessSettings,float BlendFactor)
```

AST · строки 53–59

```
55 Объявляет — FPostProcessSettings& ThisPP = PostProcessSettings;
56 Объявляет — const FPostProcessSettings& ToPP = ToPostProcessSettings;
58 Вызывает FPostProcessUtils::BlendPostProcessSettings(ThisPP, ToPP, BlendFactor)
```

<a id="sym-104707"></a>

## UE::Cameras::FPostProcessSettingsCollection::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/PostProcessSettingsCollection.cpp, строка 61 · function

```
void UE::Cameras::FPostProcessSettingsCollection::Serialize(FArchive & Ar)
```

AST · строки 61–70

```
63 Объявляет — UScriptStruct* PostProcessSettingsStruct = FPostProcessSettings::StaticStruct();
64 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
65   Вызывает PostProcessSettingsStruct->SerializeItem(Ar, &PostProcessSettings, &FPostProcessSettings::GetDefault())
66   Ветка препроцессора — #else
67     Объявляет — FPostProcessSettings DefaultSettings;
68     Вызывает PostProcessSettingsStruct->SerializeItem(Ar, &PostProcessSettings, &DefaultSettings)
```

<a id="sym-104708"></a>

## UE::Cameras::FRootCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 15 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Выполняет присваивание OwningEvaluator из Params.Evaluator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в OwningEvaluator значение Params.Evaluator
```

<a id="sym-104709"></a>

## UE::Cameras::FRootCameraNodeEvaluator::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 20 · function

```
FCameraRigInstanceID UE::Cameras::FRootCameraNodeEvaluator::ActivateCameraRig(const FActivateCameraRigParams & Params)
```

Возвращает результат OnActivateCameraRig с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает OnActivateCameraRig(Params)
```

<a id="sym-104710"></a>

## UE::Cameras::FRootCameraNodeEvaluator::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 25 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::DeactivateCameraRig(const FDeactivateCameraRigParams & Params)
```

Передаёт управление OnDeactivateCameraRig с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает OnDeactivateCameraRig(Params)
```

<a id="sym-104711"></a>

## UE::Cameras::FRootCameraNodeEvaluator::DeactivateAllCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 30 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::DeactivateAllCameraRigs(TSharedPtr<const FCameraEvaluationContext> InContext,bool bImmediately)
```

Передаёт управление OnDeactivateAllCameraRigs с аргументами InContext, bImmediately. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает OnDeactivateAllCameraRigs(InContext, bImmediately)
```

<a id="sym-104712"></a>

## UE::Cameras::FRootCameraNodeEvaluator::ExecuteCameraDirectorRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 35 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::ExecuteCameraDirectorRequest(const FCameraRigActivationDeactivationRequest & Request)
```

AST · строки 35–58

```
37 Если (Request.RequestType == ECameraRigActivationDeactivationRequestType::Activate)
39   Объявляет — FActivateCameraRigParams CameraRigParams;
40   Записывает в CameraRigParams.EvaluationContext значение Request.EvaluationContext
41   Записывает в CameraRigParams.CameraRig значение Request.CameraRig
42   Записывает в CameraRigParams.Layer значение Request.Layer
43   Записывает в CameraRigParams.OrderKey значение Request.OrderKey
44   Записывает в CameraRigParams.TransitionOverride значение Request.TransitionOverride
45   Записывает в CameraRigParams.bForceActivate значение Request.bForceActivateDeactivate
46   Вызывает ActivateCameraRig(CameraRigParams)
48 Иначе
48   Если (Request.RequestType == ECameraRigActivationDeactivationRequestType::Deactivate)
50     Объявляет — FDeactivateCameraRigParams CameraRigParams;
51     Записывает в CameraRigParams.EvaluationContext значение Request.EvaluationContext
52     Записывает в CameraRigParams.CameraRig значение Request.CameraRig
53     Записывает в CameraRigParams.Layer значение Request.Layer
54     Записывает в CameraRigParams.TransitionOverride значение Request.TransitionOverride
55     Записывает в CameraRigParams.bDeactiveImmediately значение Request.bForceActivateDeactivate
56     Вызывает DeactivateCameraRig(CameraRigParams)
```

<a id="sym-104713"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 60 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigInfo(FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

Передаёт управление OnGetActiveCameraRigInfo с аргументами OutCameraRigInfo. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OnGetActiveCameraRigInfo(OutCameraRigInfo)
```

<a id="sym-104714"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetCameraRigInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 65 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::GetCameraRigInfo(const FCameraRigInstanceID InstanceID,FCameraRigEvaluationInfo & OutCameraRigInfo) const
```

Передаёт управление OnGetCameraRigInfo с аргументами InstanceID, OutCameraRigInfo. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает OnGetCameraRigInfo(InstanceID, OutCameraRigInfo)
```

<a id="sym-104715"></a>

## UE::Cameras::FRootCameraNodeEvaluator::HasAnyActiveCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 70 · function

```
bool UE::Cameras::FRootCameraNodeEvaluator::HasAnyActiveCameraRig() const
```

AST · строки 70–75

```
72 Объявляет — FCameraRigEvaluationInfo RigInfo;
73 Вызывает GetActiveCameraRigInfo(RigInfo)
74 Возвращает RigInfo.RootEvaluator != nullptr
```

<a id="sym-104716"></a>

## UE::Cameras::FRootCameraNodeEvaluator::HasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 77 · function

```
bool UE::Cameras::FRootCameraNodeEvaluator::HasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

Возвращает результат OnHasAnyRunningCameraRig с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает OnHasAnyRunningCameraRig(InContext)
```

<a id="sym-104717"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetBlendedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 82 · function

```
const FCameraVariableTable * UE::Cameras::FRootCameraNodeEvaluator::GetBlendedParameters() const
```

Возвращает результат OnGetBlendedParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает OnGetBlendedParameters()
```

<a id="sym-104718"></a>

## UE::Cameras::FRootCameraNodeEvaluator::BuildSingleCameraRigHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 87 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::BuildSingleCameraRigHierarchy(const FSingleCameraRigHierarchyBuildParams & Params,FCameraNodeEvaluatorHierarchy & OutHierarchy)
```

Передаёт управление OnBuildSingleCameraRigHierarchy с аргументами Params, OutHierarchy. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает OnBuildSingleCameraRigHierarchy(Params, OutHierarchy)
```

<a id="sym-104719"></a>

## UE::Cameras::FRootCameraNodeEvaluator::RunSingleCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 92 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::RunSingleCameraRig(const FSingleCameraRigEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 92–101

```
98 Вызывает OutResult.VariableTable.AutoResetValues()
100 Вызывает OnRunSingleCameraRig(Params, OutResult)
```

<a id="sym-104720"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 103 · function

```
TSharedPtr<FCameraActionScope> UE::Cameras::FRootCameraNodeEvaluator::GetActiveCameraRigActionScope(bool bCreateIfNeeded)
```

Возвращает результат OnGetActiveCameraRigActionScope с аргументами bCreateIfNeeded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает OnGetActiveCameraRigActionScope(bCreateIfNeeded)
```

<a id="sym-104721"></a>

## UE::Cameras::FRootCameraNodeEvaluator::GetPreVisualLayerResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 108 · function

```
const FCameraNodeEvaluationResult & UE::Cameras::FRootCameraNodeEvaluator::GetPreVisualLayerResult() const
```

Границы Ctags · строки 108–111

```
110 Возвращает PreVisualResult
```

<a id="sym-104722"></a>

## UE::Cameras::FRootCameraNodeEvaluator::SetPreVisualLayerResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 113 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::SetPreVisualLayerResult(const FCameraNodeEvaluationResult & InResult)
```

Передаёт управление PreVisualResult.OverrideAll с аргументами InResult, true. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает PreVisualResult.OverrideAll(InResult, true)
```

<a id="sym-104723"></a>

## UE::Cameras::FRootCameraNodeEvaluator::BroadcastCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/RootCameraNode.cpp, строка 118 · function

```
void UE::Cameras::FRootCameraNodeEvaluator::BroadcastCameraRigEvent(const FRootCameraNodeCameraRigEvent & InEvent) const
```

Передаёт управление OnCameraRigEventDelegate.Broadcast с аргументами InEvent. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает OnCameraRigEventDelegate.Broadcast(InEvent)
```

<a id="sym-104724"></a>

## UE::Cameras::FCameraNodeShakeDelta::Combine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ShakeCameraNode.cpp, строка 15 · function

```
void UE::Cameras::FCameraNodeShakeDelta::Combine(const FCameraNodeShakeDelta & Other,float OtherScale)
```

AST · строки 15–20

```
17 Обновляет Location операцией += с OtherScale * Other.Location
18 Обновляет Rotation операцией += с OtherScale * Other.Rotation
19 Обновляет FieldOfView операцией += с OtherScale * Other.FieldOfView
```

<a id="sym-104725"></a>

## UE::Cameras::FCameraNodeShakeResult::ApplyDelta

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ShakeCameraNode.cpp, строка 22 · function

```
void UE::Cameras::FCameraNodeShakeResult::ApplyDelta(const FCameraNodeShakeParams & Params)
```

AST · строки 22–79

```
24 Объявляет — FVector3d FinalDeltaLocation = ShakeDelta.Location;
25 Объявляет — FRotator3d FinalDeltaRotation = ShakeDelta.Rotation;
26 Объявляет — float FinalDeltaFieldOfView = ShakeDelta.FieldOfView;
29 Если (Params.ShakeScale != 1.f)
31   Обновляет FinalDeltaLocation операцией *= с Params.ShakeScale
32   Обновляет FinalDeltaRotation операцией *= с Params.ShakeScale
33   Обновляет FinalDeltaFieldOfView операцией *= с Params.ShakeScale
39 Если (!FinalDeltaRotation.IsZero() && (!GEngine->XRSystem.IsValid() || !GEngine->XRSystem->IsHeadTrackingAllowed()))
42   Объявляет — const float NormalizedInputPitch = FRotator::NormalizeAxis(ShakenResult.CameraPose.GetRotation().Pitch);
43   Объявляет — const float NormalizedOutputPitchOffset = FRotator::NormalizeAxis(FinalDeltaRotation.Pitch);
44   Записывает в FinalDeltaRotation.Pitch значение FMath::ClampAngle(NormalizedInputPitch + NormalizedOutputPitchOffset, -89.9f, 89.9f) - NormalizedInputPitch
48 Объявляет — FCameraPose& CameraPose = ShakenResult.CameraPose;
49 Объявляет — const FRotationMatrix CameraRotation(CameraPose.GetRotation());
50 Если (Params.PlaySpace == ECameraShakePlaySpace::CameraLocal)
53   Объявляет — const FVector3d ShakenPoseLocation = CameraPose.GetLocation() + CameraRotation.TransformVector(FinalDeltaLocation);
54   Вызывает CameraPose.SetLocation(ShakenPoseLocation)
56   Объявляет — const FRotator3d ShakenPoseRotation = (FRotationMatrix(FinalDeltaRotation) * CameraRotation).Rotator();
57   Вызывает CameraPose.SetRotation(ShakenPoseRotation)
59 Иначе
59   Если (Params.PlaySpace == ECameraShakePlaySpace::UserDefined)
61     Объявляет — const FMatrix& UserPlaySpaceMatrix = Params.UserPlaySpaceMatrix;
63     Объявляет — const FVector3d ShakenPoseLocation = CameraPose.GetLocation() + UserPlaySpaceMatrix.TransformVector(FinalDeltaLocation);
64     Вызывает CameraPose.SetLocation(ShakenPoseLocation)
66     Объявляет — const FMatrix WorldDeltaRotation = UserPlaySpaceMatrix.Inverse() * FRotationMatrix(FinalDeltaRotation) * UserPlaySpaceMatrix;
67     Объявляет — const FMatrix LocalDeltaRotation = CameraRotation.Inverse() * WorldDeltaRotation;
68     Объявляет — const FRotator3d ShakenPoseRotation = (LocalDeltaRotation * CameraRotation).Rotator();
69     Вызывает CameraPose.SetRotation(ShakenPoseRotation)
73 Если (FinalDeltaFieldOfView != 0.f)
75   Объявляет — const double EffectiveFieldOfView = CameraPose.GetEffectiveFieldOfView();
76   Вызывает CameraPose.SetFieldOfView(EffectiveFieldOfView + FinalDeltaFieldOfView)
77   Вызывает CameraPose.SetFocalLength(-1.f)
```

<a id="sym-104726"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ShakeCameraNode.cpp, строка 81 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FShakeCameraNodeEvaluator)
```

Передаёт управление OnShakeResult с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 81–86

```
85 Вызывает OnShakeResult(Params, OutResult)
```

<a id="sym-104727"></a>

## UE::Cameras::FShakeCameraNodeEvaluator::RestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/ShakeCameraNode.cpp, строка 88 · function

```
void UE::Cameras::FShakeCameraNodeEvaluator::RestartShake(const FCameraNodeShakeRestartParams & Params)
```

Передаёт управление OnRestartShake с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает OnRestartShake(Params)
```

<a id="sym-104728"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 26 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FTransientBlendStackCameraNodeEvaluator)
```

Границы Ctags · строки 26–78

```
30 Объявляет — bool bSearchedForTransition = false;
31 Объявляет — const UCameraRigTransition* Transition = nullptr;
33 Если (!Entries.IsEmpty())
35   Операция — FCameraRigEntry& TopEntry(Entries.Top())
36   Если (!TopEntry.Flags.bIsFrozen && TopEntry.EvaluationContext == Params.EvaluationContext)
41     Если (!Params.bForcePush && TopEntry.CameraRig == Params.CameraRig)
43       Возвращает FBlendStackEntryID()
47     Объявляет — const ECameraRigMergingEligibility Eligibility = TopEntry.RootEvaluator->CompareCameraRigForMerging(Params.CameraRig);
49     Если (!Params.bForcePush && Eligibility == ECameraRigMergingEligibility::Active)
52       Возвращает FBlendStackEntryID()
55     Если (Eligibility == ECameraRigMergingEligibility::EligibleForMerge)
59       Записывает в bSearchedForTransition значение true
60       Записывает в Transition значение FindTransition(Params)
62       Если (Transition && Transition->bAllowCameraRigMerging)
64         Возвращает PushMergedEntry(Params, Transition)
71 Если (!bSearchedForTransition)
73   Записывает в bSearchedForTransition значение true
74   Записывает в Transition значение FindTransition(Params)
77 Возвращает PushNewEntry(Params, Transition)
```

<a id="sym-104729"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushNewEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 80 · function

```
FBlendStackEntryID UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushNewEntry(const FBlendStackCameraPushParams & Params,const UCameraRigTransition * Transition)
```

AST · строки 80–144

```
83 Если (Transition && Transition->bFreezePreviousCameraRigs)
85   Перебор — for (FCameraRigEntry& Entry : Entries)
87     Вызывает FreezeEntry(Entry)
95 Объявляет — const UCameraRigTransition* UsedTransition = nullptr;
96 Объявляет — UObject* Outer = const_cast<UObject*>((UObject*)GetCameraNode());
97 Объявляет — UBlendStackRootCameraNode* EntryRootNode = NewObject<UBlendStackRootCameraNode>(Outer, NAME_None);
99 Записывает в EntryRootNode->RootNode значение Params.CameraRig->RootNode
103 Объявляет — UBlendCameraNode* ModeBlend = nullptr;
104 Если (Transition)
106   Записывает в ModeBlend значение Transition->Blend
107   Записывает в UsedTransition значение Transition
109 Если (!ModeBlend)
111   Записывает в ModeBlend значение NewObject<UPopBlendCameraNode>(EntryRootNode, NAME_None)
113 Записывает в EntryRootNode->Blend значение ModeBlend
117 Объявляет — FCameraRigEntry NewEntry;
118 Вызывает InitializeEntry( NewEntry, Params.CameraRig, Params.EvaluationContext, EntryRootNode, true)
125 Ветка препроцессора — #if WITH_EDITOR
128   Вызывает AddPackageListeners(NewEntry)
131 Объявляет — const FBlendStackEntryID AddedEntryID(NewEntry.EntryID);
135 Вызывает Entries.Add(MoveTemp(NewEntry))
136 Вызывает EntryExtraInfos.Emplace()
138 Если (OnCameraRigEventDelegate.IsBound())
140   Вызывает BroadcastCameraRigEvent(EBlendStackCameraRigEventType::Pushed, Entries.Last(), UsedTransition)
143 Возвращает AddedEntryID
```

<a id="sym-104730"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushMergedEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 146 · function

```
FBlendStackEntryID UE::Cameras::FTransientBlendStackCameraNodeEvaluator::PushMergedEntry(const FBlendStackCameraPushParams & PushParams,const UCameraRigTransition * Transition)
```

AST · строки 146–187

```
149 Если (Transition && Transition->bFreezePreviousCameraRigs)
151   Цикл — for (int32 Index = 0; Index < Entries.Num() - 1; ++Index)
153     Объявляет — FCameraRigEntry& Entry = Entries[Index];
154     Вызывает FreezeEntry(Entry)
158 Объявляет — const UBlendCameraNode* Blend = Transition ? Transition->Blend.Get() : nullptr;
160 Объявляет — FCameraRigEntry& TopEntry = Entries.Top();
161 Объявляет — FCameraNodeEvaluatorBuilder Builder(TopEntry.EvaluatorStorage);
162 Объявляет — FCameraNodeEvaluatorBuildParams BuildParams(Builder);
164 Объявляет — FCameraNodeEvaluatorInitializeParams InitParams;
165 Записывает в InitParams.Evaluator значение OwningEvaluator
166 Записывает в InitParams.EvaluationContext значение TopEntry.EvaluationContext.Pin()
167 Записывает в InitParams.Layer значение Layer
169 Вызывает TopEntry.RootEvaluator->MergeCameraRig(BuildParams, InitParams, TopEntry.Result, PushParams.CameraRig, Blend)
173 Вызывает TopEntry.EvaluatorHierarchy.Build(TopEntry.RootEvaluator)
176 Ветка препроцессора — #if WITH_EDITOR
177   Вызывает RemoveListenedPackages(TopEntry)
180 Записывает в TopEntry.CameraRig значение PushParams.CameraRig
182 Ветка препроцессора — #if WITH_EDITOR
183   Вызывает AddPackageListeners(TopEntry)
186 Возвращает TopEntry.EntryID
```

<a id="sym-104731"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::Freeze

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 189 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::Freeze(const FBlendStackCameraFreezeParams & Params)
```

AST · строки 189–213

```
191 Если (Params.EntryID.IsValid())
194   Объявляет — const int32 EntryIndex = IndexOfEntry(Params.EntryID);
195   Если (EntryIndex != INDEX_NONE)
197     Вызывает FreezeEntry(Entries[EntryIndex])
200 Иначе
203   Перебор — for (FCameraRigEntry& Entry : Entries)
205     Если (!Entry.Flags.bIsFrozen && Entry.CameraRig == Params.CameraRig && Entry.EvaluationContext == Params.EvaluationContext)
209       Вызывает FreezeEntry(Entry)
```

<a id="sym-104732"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FreezeAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 215 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FreezeAll(TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 215–224

```
217 Перебор — for (FCameraRigEntry& Entry : Entries)
219   Если (!Entry.Flags.bIsFrozen && Entry.EvaluationContext == EvaluationContext)
221     Вызывает FreezeEntry(Entry)
```

<a id="sym-104733"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::GetActiveCameraRigActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 226 · function

```
TSharedPtr<FCameraActionScope> UE::Cameras::FTransientBlendStackCameraNodeEvaluator::GetActiveCameraRigActionScope(bool bCreateIfNeeded)
```

AST · строки 226–241

```
228 Если (!EntryExtraInfos.IsEmpty())
230   Объявляет — FCameraRigEntryExtraInfo& ActiveEntryExtraInfo = EntryExtraInfos.Last();
231   Если (bCreateIfNeeded && !ActiveEntryExtraInfo.ActionScope.IsValid())
233     Записывает в ActiveEntryExtraInfo.ActionScope значение MakeShared<FCameraActionScope>()
235     Объявляет — FCameraRigEvaluationInfo CameraRigInfo = GetActiveCameraRigEvaluationInfo();
236     Вызывает ActiveEntryExtraInfo.ActionScope->Initialize(CameraRigInfo)
238   Возвращает ActiveEntryExtraInfo.ActionScope
240 Возвращает nullptr
```

<a id="sym-104734"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 243 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 243–248

```
245 Вызывает Super::OnInitialize(Params, OutResult)
247 Записывает в ParameterSetterService значение Params.Evaluator->FindEvaluationService<FCameraParameterSetterService>()
```

<a id="sym-104735"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 250 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 250–276

```
252 Вызывает ensure(Entries.Num() == EntryExtraInfos.Num())
255 Объявляет — TArray<FResolvedEntry> ResolvedEntries;
256 Вызывает ResolveEntries(Params, ResolvedEntries)
259 Вызывает InternalPreBlendPrepare(ResolvedEntries, Params, OutResult)
262 Вызывает InternalPreBlendExecute(ResolvedEntries, Params, OutResult)
266 Вызывает InternalUpdate(ResolvedEntries, Params, OutResult)
271 Вызывает InternalPostBlendExecute(ResolvedEntries, Params, OutResult)
274 Вызывает OnRunFinished(OutResult)
275 Вызывает InternalRunFinished(OutResult)
```

<a id="sym-104736"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendPrepare

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 278 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendPrepare(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST с фрагментами · строки 278–346

```
280 Объявляет — constexpr ECameraVariableTableFilter VariableTableFilter = ECameraVariableTableFilter::ChangedOnly;
281 Объявляет — constexpr ECameraContextDataTableFilter ContextDataTableFilter = ECameraContextDataTableFilter::ChangedOnly;
283 Перебор — for (FResolvedEntry& ResolvedEntry : ResolvedEntries)
285   Операция — FCameraRigEntry& Entry(ResolvedEntry.Entry)
286   Объявляет — FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[ResolvedEntry.EntryIndex]);
288   Если (UNLIKELY(Entry.Flags.bIsFrozen || !ResolvedEntry.Context.IsValid()))
290     Переходит к следующей итерации — continue;
293   Объявляет — FCameraNodeEvaluationParams CurParams(Params);
294   Записывает в CurParams.EvaluationContext значение ResolvedEntry.Context
295   Записывает в CurParams.bIsFirstFrame значение Entry.Flags.bIsFirstFrame
296   Записывает в CurParams.bIsActiveCameraRig значение ResolvedEntry.bIsActiveEntry
298   Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
301   Вызывает CurResult.VariableTable.OverrideAll(OutResult.VariableTable)
304   Объявляет — const FCameraNodeEvaluationResult& ContextResult(Entry.ContextResult);
305   Вызывает CurResult.VariableTable.OverrideAll(ContextResult.VariableTable, true)
306   Вызывает CurResult.ContextDataTable.OverrideAll(ContextResult.ContextDataTable)
309   Если (ParameterSetterService)
311     Вызывает ParameterSetterService->ApplyCameraVariableSetters(CurResult.VariableTable)
315   Если (!EntryExtraInfo.bInputRunThisFrame)
317     Объявляет — bool bHasPreBlendedParameters = false;
318     Объявляет — FCameraBlendedParameterUpdateParams InputParams(CurParams, CurResult.CameraPose);
319     Объявляет — FCameraBlendedParameterUpdateResult InputResult(CurResult.VariableTable);
321     Вызывает Entry.EvaluatorHierarchy.ForEachEvaluator(ECameraNodeEvaluatorFlags::NeedsParameterUpdate, [&bHasPreBlendedParameters, &InputParams, &InputResult](FCameraNodeEvaluator* ParameterEvaluator) { ParameterEvaluator->UpdateParameters(InputParams, InputResult); bHasPreBlendedParameters = true; })
328     Записывает в EntryExtraInfo.bHasPreBlendedParameters значение bHasPreBlendedParameters
329     Записывает в EntryExtraInfo.bInputRunThisFrame значение true
335   Если (!EntryExtraInfo.bBlendRunThisFrame)
337     Объявляет — FBlendCameraNodeEvaluator* EntryBlendEvaluator = Entry.RootEvaluator->GetBlendEvaluator();
338     Если (EntryBlendEvaluator)
340       Вызывает EntryBlendEvaluator->Run(CurParams, CurResult)
343     Записывает в EntryExtraInfo.bBlendRunThisFrame значение true
```

<a id="sym-104737"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendPrepare::__anon375aae6c0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 323 · function

```
UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendPrepare::__anon375aae6c0102(FCameraNodeEvaluator* ParameterEvaluator)
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — [&bHasPreBlendedParameters, &InputParams, &InputResult]
324 Вызывает ParameterEvaluator->UpdateParameters(InputParams, InputResult)
325 Записывает в bHasPreBlendedParameters значение true
```

<a id="sym-104738"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendExecute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 348 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendExecute(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 348–405

```
353 Вызывает PreBlendVariableTable.ClearAllWrittenThisFrameFlags()
355 Если (!Algo::AnyOf(EntryExtraInfos, [](const FCameraRigEntryExtraInfo& Item) { return Item.bHasPreBlendedParameters; }))
357   Завершает вызов без значения
360 Объявляет — constexpr ECameraVariableTableFilter VariableTableFilter = ECameraVariableTableFilter::InputOnly;
362 Перебор — for (FResolvedEntry& ResolvedEntry : ResolvedEntries)
364   Операция — FCameraRigEntry& Entry(ResolvedEntry.Entry)
365   Объявляет — FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[ResolvedEntry.EntryIndex]);
367   Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
371   Объявляет — FCameraNodeEvaluationParams CurParams(Params);
372   Записывает в CurParams.EvaluationContext значение ResolvedEntry.Context
373   Записывает в CurParams.bIsFirstFrame значение Entry.Flags.bIsFirstFrame
375   Объявляет — FCameraNodePreBlendParams PreBlendParams(CurParams, CurResult.CameraPose, CurResult.VariableTable);
376   Записывает в PreBlendParams.VariableTableFilter значение VariableTableFilter
378   Объявляет — FCameraNodePreBlendResult PreBlendResult(PreBlendVariableTable);
380   Объявляет — FBlendCameraNodeEvaluator* EntryBlendEvaluator = Entry.RootEvaluator ? Entry.RootEvaluator->GetBlendEvaluator() : nullptr;
381   Если (EntryBlendEvaluator)
383     Вызывает EntryBlendEvaluator->BlendParameters(PreBlendParams, PreBlendResult)
384     Записывает в EntryExtraInfo.bIsPreBlendFull значение (PreBlendResult.bIsBlendFinished && PreBlendResult.bIsBlendFull)
386   Иначе
388     Вызывает PreBlendVariableTable.Override(CurResult.VariableTable, PreBlendParams.VariableTableFilter)
389     Записывает в EntryExtraInfo.bIsPreBlendFull значение true
396 Перебор — for (FResolvedEntry& ResolvedEntry : ResolvedEntries)
398   Операция — FCameraRigEntry& Entry(ResolvedEntry.Entry)
399   Если (!Entry.Flags.bIsFrozen && ResolvedEntry.Context.IsValid())
401     Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
402     Вызывает CurResult.VariableTable.Override(PreBlendVariableTable, ECameraVariableTableFilter::KnownOnly)
```

<a id="sym-104739"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendExecute::__anon375aae6c0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 355 · function

```
UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPreBlendExecute::__anon375aae6c0202(const FCameraRigEntryExtraInfo& Item)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — []
355 Возвращает Item.bHasPreBlendedParameters
```

<a id="sym-104740"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 407 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalUpdate(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST с фрагментами · строки 407–461

```
409 Перебор — for (FResolvedEntry& ResolvedEntry : ResolvedEntries)
411   Операция — FCameraRigEntry& Entry(ResolvedEntry.Entry)
412   Объявляет — FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[ResolvedEntry.EntryIndex]);
414   Если (UNLIKELY(Entry.Flags.bIsFrozen || !ResolvedEntry.Context.IsValid()))
416     Переходит к следующей итерации — continue;
419   Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
421   Объявляет — FCameraNodeEvaluationParams CurParams(Params);
422   Записывает в CurParams.EvaluationContext значение ResolvedEntry.Context
423   Записывает в CurParams.bIsFirstFrame значение Entry.Flags.bIsFirstFrame
424   Записывает в CurParams.bIsActiveCameraRig значение ResolvedEntry.bIsActiveEntry
427   Вызывает CurResult.Reset()
428   Записывает в CurResult.CameraPose значение OutResult.CameraPose
429   Вызывает CurResult.CameraRigJoints.OverrideAll(OutResult.CameraRigJoints)
430   Вызывает CurResult.PostProcessSettings.OverrideAll(OutResult.PostProcessSettings)
433   Объявляет — const FCameraNodeEvaluationResult& ContextResult(Entry.ContextResult);
434   Вызывает CurResult.CameraPose.OverrideChanged(ContextResult.CameraPose)
435   Записывает в CurResult.bIsCameraCut значение OutResult.bIsCameraCut || ContextResult.bIsCameraCut || Entry.Flags.bForceCameraCut
437   Записывает в CurResult.bIsValid значение true
439   Ветка препроцессора — #if WITH_EDITOR || UE_GAMEPLAY_CAMERAS_DEBUG
440     Вызывает CurResult.AddCameraPoseTrailPointIfNeeded(ContextResult.CameraPose.GetLocation())
443   Объявляет — const bool bHasActionScope = EntryExtraInfo.ActionScope.IsValid();
444   Если (bHasActionScope)
446     Вызывает EntryExtraInfo.ActionScope->PreScopeRun(CurParams, CurResult)
450   Объявляет — FCameraNodeEvaluator* RootEvaluator = Entry.RootEvaluator->GetRootEvaluator();
451   Если (RootEvaluator)
453     Вызывает RootEvaluator->Run(CurParams, CurResult)
456   Если (bHasActionScope)
458     Вызывает EntryExtraInfo.ActionScope->PostScopeRun(CurParams, CurResult)
```

<a id="sym-104741"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPostBlendExecute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 463 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalPostBlendExecute(TArrayView<FResolvedEntry> ResolvedEntries,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 463–505

```
465 Объявляет — int32 PopEntriesBelow = INDEX_NONE;
466 Перебор — for (FResolvedEntry& ResolvedEntry : ResolvedEntries)
468   Операция — FCameraRigEntry& Entry(ResolvedEntry.Entry)
469   Объявляет — FCameraRigEntryExtraInfo& EntryExtraInfo(EntryExtraInfos[ResolvedEntry.EntryIndex]);
471   Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
473   Объявляет — FCameraNodeEvaluationParams CurParams(Params);
474   Записывает в CurParams.EvaluationContext значение ResolvedEntry.Context
475   Записывает в CurParams.bIsFirstFrame значение Entry.Flags.bIsFirstFrame
476   Объявляет — FCameraNodeBlendParams BlendParams(CurParams, CurResult);
478   Объявляет — FCameraNodeBlendResult BlendResult(OutResult);
480   Объявляет — FBlendCameraNodeEvaluator* EntryBlendEvaluator = Entry.RootEvaluator ? Entry.RootEvaluator->GetBlendEvaluator() : nullptr;
481   Если (EntryBlendEvaluator)
483     Вызывает EntryBlendEvaluator->BlendResults(BlendParams, BlendResult)
485     Если (BlendResult.bIsBlendFull && BlendResult.bIsBlendFinished)
487       Записывает в PopEntriesBelow значение ResolvedEntry.EntryIndex
490   Иначе
492     Вызывает OutResult.OverrideAll(CurResult)
494     Записывает в PopEntriesBelow значение ResolvedEntry.EntryIndex
499 Если (!Params.IsStatelessEvaluation() && PopEntriesBelow != INDEX_NONE)
501   Вызывает PopEntries(PopEntriesBelow)
503   Вызывает EntryExtraInfos.RemoveAt(0, PopEntriesBelow)
```

<a id="sym-104742"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalRunFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 507 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::InternalRunFinished(FCameraNodeEvaluationResult & OutResult)
```

AST · строки 507–516

```
509 Перебор — for (FCameraRigEntryExtraInfo& ExtraInfo : EntryExtraInfos)
511   Записывает в ExtraInfo.bInputRunThisFrame значение false
512   Записывает в ExtraInfo.bBlendRunThisFrame значение false
513   Записывает в ExtraInfo.bHasPreBlendedParameters значение false
514   Записывает в ExtraInfo.bIsPreBlendFull значение false
```

<a id="sym-104743"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 518 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 518–535

```
520 Вызывает Super::OnSerialize(Params, Ar)
522 Перебор — for (FCameraRigEntryExtraInfo& ExtraInfo : EntryExtraInfos)
524   Если (ExtraInfo.ActionScope)
526     Объявляет — FCameraActionEvaluatorSerializeParams ActionScopeParams;
527     Вызывает ExtraInfo.ActionScope->Serialize(ActionScopeParams, Ar)
530   Операция — Ar << ExtraInfo.bInputRunThisFrame
531   Операция — Ar << ExtraInfo.bBlendRunThisFrame
532   Операция — Ar << ExtraInfo.bHasPreBlendedParameters
533   Операция — Ar << ExtraInfo.bIsPreBlendFull
```

<a id="sym-104744"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 537 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 537–548

```
539 Вызывает Super::OnAddReferencedObjects(Collector)
541 Перебор — for (FCameraRigEntryExtraInfo& ExtraInfo : EntryExtraInfos)
543   Если (ExtraInfo.ActionScope)
545     Вызывает ExtraInfo.ActionScope->AddReferencedObjects(Collector)
```

<a id="sym-104745"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FindTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 550 · function

```
const UCameraRigTransition * UE::Cameras::FTransientBlendStackCameraNodeEvaluator::FindTransition(const FBlendStackCameraPushParams & Params) const
```

AST · строки 550–663

```
553 Если (Params.TransitionOverride)
555   Возвращает Params.TransitionOverride
562 Если (!Entries.IsEmpty())
565   Объявляет — TSharedPtr<const FCameraEvaluationContext> ToContext = Params.EvaluationContext;
566   Объявляет — const UCameraAsset* ToCameraAsset = ToContext ? ToContext->GetCameraAsset() : nullptr;
569   Объявляет — const FCameraRigEntry& TopEntry = Entries.Top();
570   Объявляет — TSharedPtr<const FCameraEvaluationContext> FromContext = TopEntry.EvaluationContext.Pin();
571   Объявляет — const UCameraAsset* FromCameraAsset = FromContext ? FromContext->GetCameraAsset() : nullptr;
575   Объявляет — TArray<const UCameraRigAsset*> ToCombinedCameraRigs;
576   Вызывает UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs(Params.CameraRig, ToCombinedCameraRigs)
578   Объявляет — TArray<const UCameraRigAsset*> FromCombinedCameraRigs;
579   Вызывает UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs(TopEntry.CameraRig, FromCombinedCameraRigs)
581   Объявляет — const bool bFromFrozen = TopEntry.Flags.bIsFrozen;
582   Объявляет — const UCameraRigTransition* TransitionToUse = nullptr;
585   Перебор — for (const UCameraRigAsset* FromCameraRig : FromCombinedCameraRigs)
587     Если (!FromCameraRig->ExitTransitions.IsEmpty())
590       Перебор — for (const UCameraRigAsset* ToCameraRig : ToCombinedCameraRigs)
592         Записывает в TransitionToUse значение FCameraRigTransitionFinder::FindTransition( FromCameraRig->ExitTransitions, FromContext, FromCameraRig, FromCameraAsset, bFromFrozen, ToContext, ToCameraRig, ToCameraAsset)
596         Если (TransitionToUse)
598           Возвращает TransitionToUse
603   Перебор — for (const UCameraRigAsset* FromCameraRig : FromCombinedCameraRigs)
605     Если (FromCameraAsset && !FromCameraAsset->GetExitTransitions().IsEmpty())
608       Перебор — for (const UCameraRigAsset* ToCameraRig : ToCombinedCameraRigs)
610         Записывает в TransitionToUse значение FCameraRigTransitionFinder::FindTransition( FromCameraAsset->GetExitTransitions(), FromContext, FromCameraRig, FromCameraAsset, bFromFrozen, ToContext, ToCameraRig, ToCameraAsset)
614         Если (TransitionToUse)
616           Возвращает TransitionToUse
623   Перебор — for (const UCameraRigAsset* ToCameraRig : ToCombinedCameraRigs)
625     Если (!ToCameraRig->EnterTransitions.IsEmpty())
628       Перебор — for (const UCameraRigAsset* FromCameraRig : FromCombinedCameraRigs)
630         Записывает в TransitionToUse значение FCameraRigTransitionFinder::FindTransition( ToCameraRig->EnterTransitions, FromContext, FromCameraRig, FromCameraAsset, bFromFrozen, ToContext, ToCameraRig, ToCameraAsset)
634         Если (TransitionToUse)
636           Возвращает TransitionToUse
641   Перебор — for (const UCameraRigAsset* ToCameraRig : ToCombinedCameraRigs)
643     Если (ToCameraAsset && !ToCameraAsset->GetEnterTransitions().IsEmpty())
646       Перебор — for (const UCameraRigAsset* FromCameraRig : FromCombinedCameraRigs)
648         Записывает в TransitionToUse значение FCameraRigTransitionFinder::FindTransition( ToCameraAsset->GetEnterTransitions(), FromContext, FromCameraRig, FromCameraAsset, bFromFrozen, ToContext, ToCameraRig, ToCameraAsset)
652         Если (TransitionToUse)
654           Возвращает TransitionToUse
662 Возвращает nullptr
```

<a id="sym-104746"></a>

## UE::Cameras::FActionScopesCameraDebugBlock::FActionScopesCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 673 · prototype

```
UE::Cameras::FActionScopesCameraDebugBlock::FActionScopesCameraDebugBlock()
```

Явное объявление · строки 673–673

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-104747"></a>

## UE::Cameras::FActionScopesCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 678 · prototype

```
void UE::Cameras::FActionScopesCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-104748"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 681 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 681–694

```
683 Вызывает Super::OnBuildDebugBlocks(Params, Builder)
685 Объявляет — FActionScopesCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FActionScopesCameraDebugBlock>();
687 Перебор — for (const FCameraRigEntryExtraInfo& EntryExtraInfo : EntryExtraInfos)
689   Если (EntryExtraInfo.ActionScope.IsValid())
691     Вызывает EntryExtraInfo.ActionScope->BuildDebugBlocks(Params, Builder)
```

<a id="sym-104749"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 696 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FActionScopesCameraDebugBlock)
```

Границы Ctags · строки 696–700

```
699 Пустое тело функции.
```

<a id="sym-104750"></a>

## UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnEntryReinitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/TransientBlendStackCameraNode.cpp, строка 706 · function

```
void UE::Cameras::FTransientBlendStackCameraNodeEvaluator::OnEntryReinitialized(int32 EntryIndex)
```

AST · строки 706–712

```
710 Объявляет — FCameraVariableTableAllocationInfo EmptyAllocationInfo;
711 Вызывает PreBlendVariableTable.Initialize(EmptyAllocationInfo)
```

<a id="sym-104751"></a>

## FCameraRotatorCurve::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Curves/CameraRotatorCurve.cpp, строка 9 · function

```
FRotator FCameraRotatorCurve::GetValue(float InTime) const
```

AST · строки 9–16

```
11 Объявляет — FRotator Result;
12 Записывает в Result.Pitch значение Curves[0].Eval(InTime)
13 Записывает в Result.Yaw значение Curves[1].Eval(InTime)
14 Записывает в Result.Roll значение Curves[2].Eval(InTime)
15 Возвращает Result
```

<a id="sym-104752"></a>

## FCameraRotatorCurve::HasAnyData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Curves/CameraRotatorCurve.cpp, строка 18 · function

```
bool FCameraRotatorCurve::HasAnyData() const
```

AST · строки 18–21

```
20 Возвращает Curves[0].HasAnyData() || Curves[1].HasAnyData() || Curves[2].HasAnyData()
```

<a id="sym-104753"></a>

## FCameraSingleCurve::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Curves/CameraSingleCurve.cpp, строка 7 · function

```
float FCameraSingleCurve::GetValue(float InTime) const
```

Возвращает результат Curve.Eval с аргументами InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Curve.Eval(InTime)
```

<a id="sym-104754"></a>

## FCameraSingleCurve::HasAnyData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Curves/CameraSingleCurve.cpp, строка 12 · function

```
bool FCameraSingleCurve::HasAnyData() const
```

Возвращает результат Curve.HasAnyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Curve.HasAnyData()
```

<a id="sym-104755"></a>

## FCameraVectorCurve::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Curves/CameraVectorCurve.cpp, строка 7 · function

```
FVector FCameraVectorCurve::GetValue(float InTime) const
```

AST · строки 7–14

```
9 Объявляет — FVector Result;
10 Записывает в Result.X значение Curves[0].Eval(InTime)
11 Записывает в Result.Y значение Curves[1].Eval(InTime)
12 Записывает в Result.Z значение Curves[2].Eval(InTime)
13 Возвращает Result
```

<a id="sym-104756"></a>

## FCameraVectorCurve::HasAnyData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Curves/CameraVectorCurve.cpp, строка 16 · function

```
bool FCameraVectorCurve::HasAnyData() const
```

AST · строки 16–19

```
18 Возвращает Curves[0].HasAnyData() || Curves[1].HasAnyData() || Curves[2].HasAnyData()
```

<a id="sym-104757"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/BlendStacksCameraDebugBlock.cpp, строка 22 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FBlendStacksCameraDebugBlock)
```

Границы Ctags · строки 22–26

```
25 Пустое тело функции.
```

<a id="sym-104758"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::AddBlendStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/BlendStacksCameraDebugBlock.cpp, строка 28 · function

```
void UE::Cameras::FBlendStacksCameraDebugBlock::AddBlendStack(const FString & InBlendStackName,FBlendStackCameraDebugBlock * InDebugBlock)
```

AST · строки 28–32

```
30 Вызывает BlendStackNames.Add(InBlendStackName)
31 Вызывает AddChild(InDebugBlock)
```

<a id="sym-104759"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/BlendStacksCameraDebugBlock.cpp, строка 34 · function

```
void UE::Cameras::FBlendStacksCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 34–78

```
36 Если (!Params.IsCategoryActive(FCameraDebugCategories::BlendStacks))
38   Вызывает Renderer.SkipAllBlocks()
39   Завершает вызов без значения
42 Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
44 Вызывает Renderer.SetTextColor(Colors.Title)
45 Вызывает Renderer.AddText(TEXT("Blend Stacks\n\n"))
46 Вызывает Renderer.SetTextColor(Colors.Default)
48 Объявляет — TArrayView<FCameraDebugBlock*> BlendStackBlocks(GetChildren());
50 Объявляет — const int32 MaxNum = FMath::Max(BlendStackBlocks.Num(), BlendStackNames.Num());
52 Цикл — for (int32 Index = 0; Index < MaxNum; ++Index)
54   Объявляет — const FString CurrentName = BlendStackNames.IsValidIndex(Index) ? BlendStackNames[Index] : TEXT("<unnamed blend stack>");
56   Вызывает Renderer.AddText(CurrentName)
57   Вызывает Renderer.NewLine()
59   Объявляет — const bool bDoDebugDraw = ( GGameplayCamerasDebugBlendStacksFilter.IsEmpty() || CurrentName.Contains(GGameplayCamerasDebugBlendStacksFilter));
62   Если (bDoDebugDraw)
64     Если (BlendStackBlocks.IsValidIndex(Index))
66       Объявляет — FCameraDebugBlock* BlendStackBlock = BlendStackBlocks[Index];
67       Вызывает BlendStackBlock->DebugDraw(Params, Renderer)
69     Иначе
71       Вызывает Renderer.AddText(TEXT("<missing blend stack>"))
77 Вызывает Renderer.SkipAllBlocks()
```

<a id="sym-104760"></a>

## UE::Cameras::FBlendStacksCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/BlendStacksCameraDebugBlock.cpp, строка 80 · function

```
void UE::Cameras::FBlendStacksCameraDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 80–83

```
82 Операция — Ar << BlendStackNames
```

<a id="sym-104761"></a>

## UE::Cameras::FCameraDebugBlockDrawParams::IsCategoryActive

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlock.cpp, строка 12 · function

```
bool UE::Cameras::FCameraDebugBlockDrawParams::IsCategoryActive(const FString & InCategory) const
```

Возвращает результат ActiveCategories.Contains с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает ActiveCategories.Contains(InCategory)
```

<a id="sym-104762"></a>

## UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlock.cpp, строка 17 · function

```
UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI(FCameraDebugBlock)
```

Передаёт управление Attachments.Add с аргументами InAttachment. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 17–22

```
21 Вызывает Attachments.Add(InAttachment)
```

<a id="sym-104763"></a>

## UE::Cameras::FCameraDebugBlock::AddChild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlock.cpp, строка 24 · function

```
void UE::Cameras::FCameraDebugBlock::AddChild(FCameraDebugBlock * InChild)
```

Передаёт управление Children.Add с аргументами InChild. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Children.Add(InChild)
```

<a id="sym-104764"></a>

## UE::Cameras::FCameraDebugBlock::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlock.cpp, строка 30 · function

```
void UE::Cameras::FCameraDebugBlock::DebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 30–69

```
32 Вызывает Renderer.ResetVisitFlags()
34 Вызывает OnDebugDraw(Params, Renderer)
36 Объявляет — ECameraDebugDrawVisitFlags VisitFlags = Renderer.GetVisitFlags();
39 Если (!EnumHasAnyFlags(VisitFlags, ECameraDebugDrawVisitFlags::SkipAttachedBlocks) && !Attachments.IsEmpty())
41   Перебор — for (FCameraDebugBlock* Attachment : Attachments)
43     Вызывает Attachment->DebugDraw(Params, Renderer)
52 Если (!EnumHasAnyFlags(VisitFlags, ECameraDebugDrawVisitFlags::SkipChildrenBlocks) && !Children.IsEmpty())
54   Вызывает Renderer.AddIndent()
56   Перебор — for (FCameraDebugBlock* Child : Children)
58     Вызывает Child->DebugDraw(Params, Renderer)
61   Вызывает Renderer.RemoveIndent()
63 Иначе
65   Вызывает Renderer.NewLine(true)
68 Вызывает OnPostDebugDraw(Params, Renderer)
```

<a id="sym-104765"></a>

## UE::Cameras::FCameraDebugBlock::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlock.cpp, строка 71 · function

```
void UE::Cameras::FCameraDebugBlock::Serialize(FArchive & Ar)
```

Передаёт управление OnSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает OnSerialize(Ar)
```

<a id="sym-104766"></a>

## UE::Cameras::FCameraDebugBlockBuilder::FCameraDebugBlockBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 13 · function

```
UE::Cameras::FCameraDebugBlockBuilder::FCameraDebugBlockBuilder(FCameraDebugBlockStorage & InStorage,FRootCameraDebugBlock & InRootBlock)
```

AST · строки 13–19

```
14 Инициализирует — : Storage(InStorage) , RootBlock(InRootBlock)
18 Вызывает CurrentHierarchy.Add(&InRootBlock)
```

<a id="sym-104767"></a>

## UE::Cameras::FCameraDebugBlockBuilder::OnAttachDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 21 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::OnAttachDebugBlock(FCameraDebugBlock * InNewBlock)
```

AST · строки 21–27

```
23 Если (ensureMsgf(CurrentHierarchy.Num() > 0, TEXT("Can't attach block, no current block defined!")))
25   Вызывает CurrentHierarchy.Last()->Attach(InNewBlock)
```

<a id="sym-104768"></a>

## UE::Cameras::FCameraDebugBlockBuilder::OnStartChildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 29 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::OnStartChildDebugBlock(FCameraDebugBlock * InNewBlock)
```

AST · строки 29–36

```
31 Если (ensureMsgf(CurrentHierarchy.Num() > 0, TEXT("Can't add child block, no current block defined!")))
33   Вызывает CurrentHierarchy.Last()->AddChild(InNewBlock)
35 Вызывает CurrentHierarchy.Add(InNewBlock)
```

<a id="sym-104769"></a>

## UE::Cameras::FCameraDebugBlockBuilder::EndChildDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 38 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::EndChildDebugBlock()
```

AST · строки 38–44

```
40 Если (ensureMsgf(CurrentHierarchy.Num() > 0, TEXT("Can't end block, no current block defined!")))
42   Вызывает CurrentHierarchy.Pop()
```

<a id="sym-104770"></a>

## UE::Cameras::FCameraDebugBlockBuilder::SkipChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 46 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::SkipChildren()
```

AST · строки 46–49

```
48 Обновляет VisitFlags операцией |= с ECameraDebugBlockBuildVisitFlags::SkipChildren
```

<a id="sym-104771"></a>

## UE::Cameras::FCameraDebugBlockBuilder::ResetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 51 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::ResetVisitFlags()
```

Выполняет присваивание VisitFlags из ECameraDebugBlockBuildVisitFlags::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в VisitFlags значение ECameraDebugBlockBuildVisitFlags::None
```

<a id="sym-104772"></a>

## UE::Cameras::FCameraDebugBlockBuilder::StartParentDebugBlockOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 56 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::StartParentDebugBlockOverride(FCameraDebugBlock & InNewParent)
```

AST · строки 56–63

```
58 Если (ensureMsgf(HierarchyOverrideStart == INDEX_NONE, TEXT("Can't override parenting, an override is already in progress.")))
60   Записывает в HierarchyOverrideStart значение CurrentHierarchy.Num()
61   Вызывает CurrentHierarchy.Add(&InNewParent)
```

<a id="sym-104773"></a>

## UE::Cameras::FCameraDebugBlockBuilder::EndParentDebugBlockOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockBuilder.cpp, строка 65 · function

```
void UE::Cameras::FCameraDebugBlockBuilder::EndParentDebugBlockOverride()
```

AST · строки 65–79

```
67 Если (ensureMsgf(HierarchyOverrideStart != INDEX_NONE, TEXT("No parenting override active.")))
69   Вызывает ensureMsgf( HierarchyOverrideStart == CurrentHierarchy.Num() - 1, TEXT("Mismatch between expected parenting override and actual hierarchy level. " "Did you forget to end some child blocks?"))
73   Цикл с условием — while (CurrentHierarchy.Num() > HierarchyOverrideStart)
75     Вызывает CurrentHierarchy.Pop()
77   Записывает в HierarchyOverrideStart значение INDEX_NONE
```

<a id="sym-104774"></a>

## UE::Cameras::FCameraDebugBlockStorage::DestroyDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugBlockStorage.cpp, строка 10 · function

```
void UE::Cameras::FCameraDebugBlockStorage::DestroyDebugBlocks(bool bFreeAllocations)
```

Передаёт управление Super::DestroyObjects с аргументами bFreeAllocations. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Super::DestroyObjects(bFreeAllocations)
```

<a id="sym-104775"></a>

## UE::Cameras::FCameraDebugClockDrawParams::FCameraDebugClockDrawParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 32 · function

```
UE::Cameras::FCameraDebugClockDrawParams::FCameraDebugClockDrawParams()
```

AST · строки 32–39

```
34 Объявляет — const FCameraDebugColors& ColorScheme = FCameraDebugColors::Get();
35 Записывает в ClockBackgroundColor значение ColorScheme.Background.WithAlpha((uint8)(GGameplayCamerasDebugBackgroundOpacity * 255))
36 Записывает в ClockNameColor значение ColorScheme.Title
37 Записывает в ClockFaceColor значение ColorScheme.Passive
38 Записывает в ClockValueLineColor значение ColorScheme.Warning
```

<a id="sym-104776"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::FCameraDebugClockRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 44 · function

```
UE::Cameras::Internal::FCameraDebugClockRenderer::FCameraDebugClockRenderer(FCanvas * InCanvas,const FCameraDebugClockDrawParams & InDrawParams)
```

AST · строки 44–48

```
45 Инициализирует — : Canvas(InCanvas) , DrawParams(InDrawParams)
47 Пустое тело функции.
```

<a id="sym-104777"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawVectorClock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 50 · function

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawVectorClock(const FVector2d & Value,double MaxLength) const
```

AST · строки 50–68

```
52 Вызывает DrawFrame()
54 Вызывает DrawCurrentValue(FText::Format(LOCTEXT("CurrentValueFmt", "{0}"), FText::FromString(Value.ToString())))
56 Объявляет — double ClockRadius;
57 Объявляет — FVector2f ClockCenter;
58 Вызывает GetClockFaceParams(ClockCenter, ClockRadius)
60 Объявляет — const double ValueToPixels = MaxLength != 0 ? ClockRadius / MaxLength : 1.f;
61 Объявляет — FVector2f ScreenValue(Value * ValueToPixels);
62 Записывает в ScreenValue.Y значение -ScreenValue.Y
64 Объявляет — FCanvasLineItem ValueLineItem(FVector2D(ClockCenter), FVector2D(ClockCenter + ScreenValue));
65 Вызывает ValueLineItem.SetColor(DrawParams.ClockValueLineColor)
66 Записывает в ValueLineItem.LineThickness значение GGameplayCamerasDebugClockArrowThickness
67 Вызывает Canvas->DrawItem(ValueLineItem)
```

<a id="sym-104778"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawAngleClock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 70 · function

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawAngleClock(double Angle) const
```

AST · строки 70–87

```
72 Вызывает DrawFrame()
74 Вызывает DrawCurrentValue(FText::Format(LOCTEXT("CurrentValueFmt", "{0}"), Angle))
76 Объявляет — double ClockRadius;
77 Объявляет — FVector2f ClockCenter;
78 Вызывает GetClockFaceParams(ClockCenter, ClockRadius)
80 Объявляет — FVector2f ScreenValue(ClockRadius * FMath::Cos(Angle), ClockRadius * FMath::Sin(Angle));
81 Записывает в ScreenValue.Y значение -ScreenValue.Y
83 Объявляет — FCanvasLineItem ValueLineItem(FVector2D(ClockCenter), FVector2D(ClockCenter + ScreenValue));
84 Вызывает ValueLineItem.SetColor(DrawParams.ClockValueLineColor)
85 Записывает в ValueLineItem.LineThickness значение 3.f
86 Вызывает Canvas->DrawItem(ValueLineItem)
```

<a id="sym-104779"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 89 · function

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawFrame() const
```

AST · строки 89–142

```
93 Объявляет — FCanvasTileItem TileItem( FVector2D(DrawParams.ClockPosition), FVector2D(DrawParams.ClockSize), DrawParams.ClockBackgroundColor);
97 Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
98 Вызывает Canvas->DrawItem(TileItem)
102 Если (!DrawParams.ClockName.IsEmpty())
104   Объявляет — UFont* SmallFont = GEngine->GetSmallFont();
105   Объявляет — const float MaxSmallFontCharHeight = SmallFont->GetMaxCharHeight();
107   Объявляет — const FVector2f ClockNamePosition(DrawParams.ClockPosition + FVector2f( GGameplayCamerasDebugClockPadding, DrawParams.ClockSize.Y - GGameplayCamerasDebugClockPadding - MaxSmallFontCharHeight));
111   Объявляет — FCanvasTextItem ClockNameItem( FVector2D(ClockNamePosition), DrawParams.ClockName, SmallFont, DrawParams.ClockNameColor);
116   Вызывает Canvas->DrawItem(ClockNameItem)
120 Объявляет — double ClockRadius;
121 Объявляет — FVector2f ClockCenter;
122 Вызывает GetClockFaceParams(ClockCenter, ClockRadius)
124 Объявляет — const int32 NumSides = FMath::Max(20, (int)ClockRadius / 25);
125 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
126 Объявляет — const FVector2f AxisX(1.f, 0.f);
127 Объявляет — const FVector2f AxisY(0.f, -1.f);
128 Объявляет — FVector2f LastVertex = ClockCenter + AxisX * ClockRadius;
130 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
132   Объявляет — const float CurAngle = AngleDelta * (SideIndex + 1);
133   Объявляет — const FVector2f Vertex = ClockCenter + (AxisX * FMath::Cos(CurAngle) + AxisY * FMath::Sin(CurAngle)) * ClockRadius;
135   Объявляет — FCanvasLineItem LineItem{ FVector2D(LastVertex), FVector2D(Vertex) };
136   Вызывает LineItem.SetColor(DrawParams.ClockFaceColor)
137   Вызывает Canvas->DrawItem(LineItem)
139   Записывает в LastVertex значение Vertex
```

<a id="sym-104780"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::DrawCurrentValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 144 · function

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::DrawCurrentValue(const FText & CurrentValueStr) const
```

AST · строки 144–156

```
146 Объявляет — UFont* TinyFont = GEngine->GetTinyFont();
147 Объявляет — const float MaxTinyFontCharHeight = TinyFont->GetMaxCharHeight();
149 Объявляет — const FVector2f CurrentValuePosition = DrawParams.ClockPosition + FVector2f(GGameplayCamerasDebugClockPadding);
150 Объявляет — FCanvasTextItem TextItem( FVector2D(CurrentValuePosition), CurrentValueStr, TinyFont, DrawParams.ClockValueLineColor);
155 Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-104781"></a>

## UE::Cameras::Internal::FCameraDebugClockRenderer::GetClockFaceParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 158 · function

```
void UE::Cameras::Internal::FCameraDebugClockRenderer::GetClockFaceParams(FVector2f & OutClockCenter,double & OutClockRadius) const
```

AST · строки 158–168

```
160 Объявляет — UFont* SmallFont = GEngine->GetSmallFont();
161 Объявляет — const float MaxSmallFontCharHeight = SmallFont->GetMaxCharHeight();
162 Объявляет — const double ClockAreaHeight = DrawParams.ClockSize.Y - 3 * GGameplayCamerasDebugClockPadding - MaxSmallFontCharHeight;
164 Записывает в OutClockRadius значение (FMath::Min(DrawParams.ClockSize.X, DrawParams.ClockSize.Y) - 2 * GGameplayCamerasDebugClockPadding) / 2.f
165 Записывает в OutClockCenter значение DrawParams.ClockPosition + FVector2f( GGameplayCamerasDebugClockPadding + OutClockRadius, GGameplayCamerasDebugClockPadding + ClockAreaHeight / 2.f)
```

<a id="sym-104782"></a>

## UE::Cameras::FCameraDebugClock::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 172 · function

```
void UE::Cameras::FCameraDebugClock::Update(double InAngle)
```

AST · строки 172–175

```
174 Записывает в Value значение FVariant(TInPlaceType<FAngleValue>(), FAngleValue{ InAngle })
```

<a id="sym-104783"></a>

## UE::Cameras::FCameraDebugClock::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 177 · function

```
void UE::Cameras::FCameraDebugClock::Update(const FVector2d & InValue)
```

AST · строки 177–185

```
179 Если (Value.IsType<FVectorValue>())
181   Объявляет — const FVectorValue PreviousValue = Value.Get<FVectorValue>();
182   Объявляет — const double NextMaxLength = FMath::Max(PreviousValue.CurrentMaxLength, InValue.Length());
183   Записывает в Value значение FVariant(TInPlaceType<FVectorValue>(), FVectorValue{ InValue, NextMaxLength })
```

<a id="sym-104784"></a>

## UE::Cameras::FCameraDebugClock::Draw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 187 · function

```
void UE::Cameras::FCameraDebugClock::Draw(FCanvas * Canvas,const FCameraDebugClockDrawParams & DrawParams)
```

AST · строки 187–207

```
189 Объявляет — using namespace Internal;
191 Объявляет — FCameraDebugClockRenderer Renderer(Canvas, DrawParams);
192 Выбор ветви — switch (Value.GetIndex())
194   Ветка FVariant::IndexOfType<FVectorValue>()
196     Объявляет — const FVectorValue& VectorValue = Value.Get<FVectorValue>();
197     Вызывает Renderer.DrawVectorClock(VectorValue.Vector, VectorValue.CurrentMaxLength)
199     Выходит из ближайшего цикла или switch — break;
200   Ветка FVariant::IndexOfType<FAngleValue>()
202     Объявляет — const FAngleValue& AngleValue = Value.Get<FAngleValue>();
203     Вызывает Renderer.DrawAngleClock(AngleValue.Angle)
205     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-104785"></a>

## UE::Cameras::FCameraDebugClock::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugClock.cpp, строка 209 · function

```
void UE::Cameras::FCameraDebugClock::Serialize(FArchive & Ar)
```

AST · строки 209–212

```
211 Операция — Ar << Value
```

<a id="sym-104786"></a>

## UE::Cameras::FCameraDebugColors::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 17 · function

```
const FCameraDebugColors & UE::Cameras::FCameraDebugColors::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает CurrentColorScheme
```

<a id="sym-104787"></a>

## UE::Cameras::FCameraDebugColors::GetName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 22 · function

```
const FString & UE::Cameras::FCameraDebugColors::GetName()
```

Границы Ctags · строки 22–25

```
24 Возвращает CurrentColorSchemeName
```

<a id="sym-104788"></a>

## UE::Cameras::FCameraDebugColors::Set

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 27 · function

```
void UE::Cameras::FCameraDebugColors::Set(const FString & InColorSchemeName)
```

AST · строки 27–39

```
29 Если (InColorSchemeName != CurrentColorSchemeName)
31   Объявляет — const FCameraDebugColors* ColorScheme = ColorSchemes.Find(InColorSchemeName);
32   Если (ensureMsgf(ColorScheme, TEXT("No such color scheme: %s"), *InColorSchemeName))
34     Записывает в CurrentColorSchemeName значение InColorSchemeName
35     Записывает в CurrentColorScheme значение *ColorScheme
36     Вызывает UpdateColorMap(CurrentColorScheme)
```

<a id="sym-104789"></a>

## UE::Cameras::FCameraDebugColors::Set

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 41 · function

```
void UE::Cameras::FCameraDebugColors::Set(const FCameraDebugColors & InColorScheme)
```

AST · строки 41–46

```
43 Записывает в CurrentColorSchemeName значение TEXT("<Custom>")
44 Записывает в CurrentColorScheme значение InColorScheme
45 Вызывает UpdateColorMap(CurrentColorScheme)
```

<a id="sym-104790"></a>

## UE::Cameras::FCameraDebugColors::RegisterColorScheme

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 48 · function

```
void UE::Cameras::FCameraDebugColors::RegisterColorScheme(const FString & InColorSchemeName,const FCameraDebugColors & InColorScheme)
```

Передаёт управление ColorSchemes.Add с аргументами InColorSchemeName, InColorScheme. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ColorSchemes.Add(InColorSchemeName, InColorScheme)
```

<a id="sym-104791"></a>

## UE::Cameras::FCameraDebugColors::GetColorSchemeNames

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 53 · function

```
void UE::Cameras::FCameraDebugColors::GetColorSchemeNames(TArray<FString> & OutColorSchemeNames)
```

Передаёт управление ColorSchemes.GetKeys с аргументами OutColorSchemeNames. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ColorSchemes.GetKeys(OutColorSchemeNames)
```

<a id="sym-104792"></a>

## UE::Cameras::FCameraDebugColors::UpdateColorMap

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 58 · function

```
void UE::Cameras::FCameraDebugColors::UpdateColorMap(const FCameraDebugColors & Instance)
```

AST · строки 58–72

```
60 Вызывает ColorMap.Reset()
61 Вызывает ColorMap.Add(TEXT("cam_title"), Instance.Title)
62 Вызывает ColorMap.Add(TEXT("cam_default"), Instance.Default)
63 Вызывает ColorMap.Add(TEXT("cam_passive"), Instance.Passive)
64 Вызывает ColorMap.Add(TEXT("cam_verypassive"), Instance.VeryPassive)
65 Вызывает ColorMap.Add(TEXT("cam_highlighted"), Instance.Hightlighted)
66 Вызывает ColorMap.Add(TEXT("cam_notice"), Instance.Notice)
67 Вызывает ColorMap.Add(TEXT("cam_notice2"), Instance.Notice2)
68 Вызывает ColorMap.Add(TEXT("cam_good"), Instance.Good)
69 Вызывает ColorMap.Add(TEXT("cam_warning"), Instance.Warning)
70 Вызывает ColorMap.Add(TEXT("cam_error"), Instance.Error)
71 Вызывает ColorMap.Add(TEXT("cam_background"), Instance.Background)
```

<a id="sym-104793"></a>

## UE::Cameras::FCameraDebugColors::GetFColorByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 74 · function

```
TOptional<FColor> UE::Cameras::FCameraDebugColors::GetFColorByName(const FString & InColorName)
```

AST · строки 74–85

```
76 Если (ColorMap.IsEmpty())
78   Вызывает UpdateColorMap(FCameraDebugColors::Get())
80 Если (const FColor* Color = ColorMap.Find(InColorName))
82   Возвращает TOptional<FColor>(*Color)
84 Возвращает TOptional<FColor>()
```

<a id="sym-104794"></a>

## UE::Cameras::FCameraDebugColors::RegisterBuiltinColorSchemes

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 87 · function

```
void UE::Cameras::FCameraDebugColors::RegisterBuiltinColorSchemes()
```

AST · строки 87–160

```
110 Объявляет — const FColor Base03( 0, 43, 54);
111 Объявляет — const FColor Base02( 7, 54, 66);
112 Объявляет — const FColor Base01( 88, 110, 117);
113 Объявляет — const FColor Base00( 101, 123, 131);
114 Объявляет — const FColor Base0( 131, 148, 150);
115 Объявляет — const FColor Base1( 147, 161, 161);
116 Объявляет — const FColor Base2( 238, 232, 213);
117 Объявляет — const FColor Base3( 253, 246, 227);
118 Объявляет — const FColor Yellow( 181, 137, 0);
119 Объявляет — const FColor Orange( 203, 75, 22);
120 Объявляет — const FColor Red( 220, 50, 47);
121 Объявляет — const FColor Magenta(211, 54, 130);
122 Объявляет — const FColor Violet( 108, 113, 196);
123 Объявляет — const FColor Blue( 38, 139, 210);
124 Объявляет — const FColor Cyan( 42, 161, 152);
125 Объявляет — const FColor Green( 133, 153, 0);
127 Объявляет — FCameraDebugColors SolarizedDark;
128 Записывает в SolarizedDark.Title значение Blue
129 Записывает в SolarizedDark.Default значение Base2
130 Записывает в SolarizedDark.Passive значение Base1
131 Записывает в SolarizedDark.VeryPassive значение Base0
132 Записывает в SolarizedDark.Hightlighted значение Base3
133 Записывает в SolarizedDark.Notice значение Cyan
134 Записывает в SolarizedDark.Notice2 значение Magenta
135 Записывает в SolarizedDark.Good значение Green
136 Записывает в SolarizedDark.Warning значение Yellow
137 Записывает в SolarizedDark.Error значение Red
138 Записывает в SolarizedDark.Background значение Base03
140 Вызывает RegisterColorScheme(TEXT("SolarizedDark"), SolarizedDark)
143 Объявляет — FCameraDebugColors SolarizedLight;
144 Записывает в SolarizedLight.Title значение Blue
145 Записывает в SolarizedLight.Default значение Base01
146 Записывает в SolarizedLight.Passive значение Base00
147 Записывает в SolarizedLight.VeryPassive значение Base0
148 Записывает в SolarizedLight.Hightlighted значение Base03
149 Записывает в SolarizedLight.Notice значение Cyan
150 Записывает в SolarizedLight.Notice2 значение Magenta
151 Записывает в SolarizedLight.Good значение Green
152 Записывает в SolarizedLight.Warning значение Yellow
153 Записывает в SolarizedLight.Error значение Red
154 Записывает в SolarizedLight.Background значение Base3
156 Вызывает RegisterColorScheme(TEXT("SolarizedLight"), SolarizedLight)
159 Вызывает Set(TEXT("SolarizedDark"))
```

<a id="sym-104795"></a>

## UE::Cameras::LerpLinearColorUsingHSV

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugColors.cpp, строка 162 · function

```
FLinearColor UE::Cameras::LerpLinearColorUsingHSV(const FLinearColor & Start,const FLinearColor & End,int32 Increment,int32 TotalIncrements)
```

AST · строки 162–175

```
166 Если (TotalIncrements == 1)
168   Возвращает End
170 Иначе
172   Объявляет — const float Alpha = (float)Increment / (float)(TotalIncrements - 1);
173   Возвращает FLinearColor::LerpUsingHSV(Start, End, Alpha)
```

<a id="sym-104796"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::FCameraDebugGraphDrawParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 29 · function

```
UE::Cameras::FCameraDebugGraphDrawParams::FCameraDebugGraphDrawParams()
```

AST · строки 29–37

```
30 Инициализирует — : HistoryTime(0.f)
32 Объявляет — const FCameraDebugColors& ColorScheme = FCameraDebugColors::Get();
33 Записывает в GraphBackgroundColor значение ColorScheme.Background.WithAlpha((uint8)(GGameplayCamerasDebugBackgroundOpacity * 255))
34 Записывает в GraphNameColor значение ColorScheme.Title
35 Записывает в GraphLineColors значение { ColorScheme.Notice }
```

<a id="sym-104797"></a>

## UE::Cameras::FCameraDebugGraphDrawParams::GetDefaultMaxHistoryTime

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 39 · function

```
float UE::Cameras::FCameraDebugGraphDrawParams::GetDefaultMaxHistoryTime()
```

AST · строки 39–42

```
41 Возвращает GGameplayCamerasDebugGraphDefaultHistoryTime
```

<a id="sym-104798"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::FCameraDebugGraphRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 47 · function

```
UE::Cameras::Internal::FCameraDebugGraphRenderer::FCameraDebugGraphRenderer(FCanvas * InCanvas,const FCameraDebugGraphDrawParams & InDrawParams)
```

AST · строки 47–51

```
48 Инициализирует — : Canvas(InCanvas) , DrawParams(InDrawParams)
50 Пустое тело функции.
```

<a id="sym-104799"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawEmptyFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 53 · function

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawEmptyFrame() const
```

Передаёт управление DrawFrameImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает DrawFrameImpl()
```

<a id="sym-104800"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 58 · function

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrame(TArrayView<float> CurrentValues) const
```

AST · строки 58–79

```
60 Вызывает DrawFrameImpl()
63 Объявляет — UFont* TinyFont = GEngine->GetTinyFont();
64 Объявляет — const float MaxTinyFontCharHeight = TinyFont->GetMaxCharHeight();
66 Объявляет — FVector2f CurrentValuePosition = DrawParams.GraphPosition + FVector2f(GGameplayCamerasDebugGraphPadding, GGameplayCamerasDebugGraphPadding);
68 Цикл — for (int32 Index = 0; Index < CurrentValues.Num(); ++Index)
70   Объявляет — FCanvasTextItem TextItem( FVector2D(CurrentValuePosition), FText::Format(LOCTEXT("CurrentValueFmt", "{0}"), CurrentValues[Index]), TinyFont, DrawParams.GraphLineColors[Index]);
75   Вызывает Canvas->DrawItem(TextItem)
77   Обновляет CurrentValuePosition.Y операцией += с MaxTinyFontCharHeight + 2.f
```

<a id="sym-104801"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrameImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 81 · function

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawFrameImpl() const
```

AST · строки 81–107

```
85 Объявляет — FCanvasTileItem TileItem( FVector2D(DrawParams.GraphPosition), FVector2D(DrawParams.GraphSize), DrawParams.GraphBackgroundColor);
89 Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
90 Вызывает Canvas->DrawItem(TileItem)
94 Если (!DrawParams.GraphName.IsEmpty())
96   Объявляет — UFont* SmallFont = GEngine->GetSmallFont();
97   Объявляет — const float MaxSmallFontCharHeight = SmallFont->GetMaxCharHeight();
99   Объявляет — const FVector2D GraphNamePosition( DrawParams.GraphPosition + FVector2f( GGameplayCamerasDebugGraphPadding, DrawParams.GraphSize.Y - GGameplayCamerasDebugGraphPadding - MaxSmallFontCharHeight));
104   Объявляет — FCanvasTextItem GraphNameItem(GraphNamePosition, DrawParams.GraphName, SmallFont, DrawParams.GraphNameColor);
105   Вызывает Canvas->DrawItem(GraphNameItem)
```

<a id="sym-104802"></a>

## UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawGraphLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugGraph.cpp, строка 109 · function

```
void UE::Cameras::Internal::FCameraDebugGraphRenderer::DrawGraphLine(const FLineDrawParams & LineDrawParams,TStridedView<float> Times,TStridedView<float> Values) const
```

AST · строки 109–182

```
111 Объявляет — UFont* SmallFont = GEngine->GetSmallFont();
112 Объявляет — const float MaxSmallFontCharHeight = SmallFont->GetMaxCharHeight();
115 Объявляет — const FVector2D GraphAreaSize( DrawParams.GraphSize.X - 2 * GGameplayCamerasDebugGraphPadding, DrawParams.GraphSize.Y - 3 * GGameplayCamerasDebugGraphPadding - MaxSmallFontCharHeight);
118 Объявляет — const FVector2D GraphAreaPosition(DrawParams.GraphPosition + FVector2f(GGameplayCamerasDebugGraphPadding));
119 Объявляет — const double GraphAreaRight = GraphAreaPosition.X + GraphAreaSize.X;
120 Объявляет — const double GraphAreaBottom = GraphAreaPosition.Y + GraphAreaSize.Y;
124 Объявляет — float HistoryTime = DrawParams.HistoryTime;
125 Если (HistoryTime <= 0)
127   Записывает в HistoryTime значение FCameraDebugGraphDrawParams::GetDefaultMaxHistoryTime()
129 Объявляет — const float TimeToPixels = GraphAreaSize.X / HistoryTime;
130 Объявляет — const float LatestTime = Times[Times.Num() - 1];
134 Объявляет — float ValueRange = LineDrawParams.MaxValue - LineDrawParams.MinValue;
135 Если (ValueRange <= 0)
137   Записывает в ValueRange значение 1.f
139 Объявляет — const float ValueToPixels = GraphAreaSize.Y / ValueRange;
140 Объявляет — const float LowestValue = LineDrawParams.MinValue;
145 Объявляет — const int32 Num = FMath::Min(Times.Num(), Values.Num());
146 Цикл — for (int32 Index = Num - 1; Index > 0; --Index)
148   Объявляет — const float NextTime = Times[Index];
149   Объявляет — const float PrevTime = Times[Index - 1];
151   Объявляет — const float NextValue = Values[Index];
152   Объявляет — const float PrevValue = Values[Index - 1];
154   Объявляет — const FVector2D NextGraphPoint( GraphAreaRight - (LatestTime - NextTime) * TimeToPixels, GraphAreaBottom + (LowestValue - NextValue) * ValueToPixels);
157   Объявляет — const FVector2D PrevGraphPoint( GraphAreaRight - (LatestTime - PrevTime) * TimeToPixels, GraphAreaBottom + (LowestValue - PrevValue) * ValueToPixels);
161   Если (PrevGraphPoint.X >= GraphAreaPosition.X)
163     Объявляет — FCanvasLineItem LineItem(NextGraphPoint, PrevGraphPoint);
164     Вызывает LineItem.SetColor(LineDrawParams.LineColor)
165     Вызывает Canvas->DrawItem(LineItem)
167   Иначе
169     Объявляет — const float SegmentTimeRange = (NextGraphPoint.X - PrevGraphPoint.X);
170     Если (SegmentTimeRange > 0)
172       Объявляет — const float Factor = (GraphAreaPosition.X - PrevGraphPoint.X) / SegmentTimeRange;
173       Объявляет — const FVector2D EdgePoint = FMath::Lerp(PrevGraphPoint, NextGraphPoint, Factor);
175       Объявляет — FCanvasLineItem LineItem(NextGraphPoint, EdgePoint);
176       Вызывает LineItem.SetColor(LineDrawParams.LineColor)
177       Вызывает Canvas->DrawItem(LineItem)
179     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-104803"></a>

## UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 116 · function

```
UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer(UWorld * InWorld,UCanvas * InCanvasObject,bool bInIsExternalRendering)
```

AST · строки 116–127

```
118 Объявляет — FCanvas* InCanvas = nullptr;
119 Объявляет — const FSceneView* InSceneView = nullptr;
120 Если (InCanvasObject)
122   Записывает в InCanvas значение InCanvasObject->Canvas
123   Записывает в InSceneView значение InCanvasObject->SceneView
126 Вызывает Initialize(InWorld, InSceneView, InCanvas, bInIsExternalRendering)
```

<a id="sym-104804"></a>

## UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 129 · function

```
UE::Cameras::FCameraDebugRenderer::FCameraDebugRenderer(UWorld * InWorld,const FSceneView * InSceneView,FCanvas * InCanvas,bool bInIsExternalRendering)
```

Передаёт управление Initialize с аргументами InWorld, InSceneView, InCanvas, bInIsExternalRendering. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Initialize(InWorld, InSceneView, InCanvas, bInIsExternalRendering)
```

<a id="sym-104805"></a>

## UE::Cameras::FCameraDebugRenderer::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 134 · function

```
void UE::Cameras::FCameraDebugRenderer::Initialize(UWorld * InWorld,const FSceneView * InSceneView,FCanvas * InCanvas,bool bInIsExternalRendering)
```

AST · строки 134–167

```
136 Записывает в World значение InWorld
137 Записывает в bIsExternalRendering значение bInIsExternalRendering
138 Записывает в DrawColor значение FColor::White
140 Записывает в RenderFont значение GEngine->GetSmallFont()
141 Записывает в MaxCharHeight значение RenderFont->GetMaxCharHeight()
143 Записывает в NextDrawPosition значение FVector2f{ (float)GGameplayCamerasDebugLeftMargin, (float)GGameplayCamerasDebugTopMargin }
145 Записывает в NextCardPosition значение FVector2f::ZeroVector
146 Записывает в NextCardColumn значение 0
148 Записывает в CanvasSize значение FVector2D(EForceInit::ForceInit)
150 Если (InSceneView && InCanvas)
152   Записывает в SceneView значение InSceneView
153   Записывает в Canvas значение InCanvas
155   Объявляет — FIntRect ViewRect = InCanvas->GetViewRect();
156   Если (ViewRect.Width() == 0 || ViewRect.Height() == 0)
158     Записывает в ViewRect значение InSceneView->UnconstrainedViewRect
161   Записывает в CanvasSize значение FVector2d(ViewRect.Width(), ViewRect.Height()) / InCanvas->GetDPIScale()
163   Записывает в NextCardPosition значение FVector2f{ (float)CanvasSize.X - (float)GGameplayCamerasDebugCardWidth - (float)GGameplayCamerasDebugRightMargin, (float)GGameplayCamerasDebugTopMargin }
```

<a id="sym-104806"></a>

## UE::Cameras::FCameraDebugRenderer::~FCameraDebugRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 169 · function

```
UE::Cameras::FCameraDebugRenderer::~FCameraDebugRenderer()
```

Передаёт управление FlushText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает FlushText()
```

<a id="sym-104807"></a>

## UE::Cameras::FCameraDebugRenderer::BeginDrawing

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 174 · function

```
void UE::Cameras::FCameraDebugRenderer::BeginDrawing()
```

Передаёт управление FCameraDebugColors::Set с аргументами GGameplayCamerasDebugColorScheme. Сам вызов записан как отдельная инструкция.

AST · строки 174–178

```
177 Вызывает FCameraDebugColors::Set(GGameplayCamerasDebugColorScheme)
```

<a id="sym-104808"></a>

## UE::Cameras::FCameraDebugRenderer::EndDrawing

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 180 · function

```
void UE::Cameras::FCameraDebugRenderer::EndDrawing()
```

AST · строки 180–187

```
183 Если (GGameplayCamerasDebugDrawBackground)
185   Вызывает DrawTextBackgroundTile(GGameplayCamerasDebugBackgroundOpacity)
```

<a id="sym-104809"></a>

## UE::Cameras::FCameraDebugRenderer::AddText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 189 · function

```
void UE::Cameras::FCameraDebugRenderer::AddText(const FString & InString)
```

Передаёт управление AddTextImpl с аргументами *InString. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает AddTextImpl(*InString)
```

<a id="sym-104810"></a>

## UE::Cameras::FCameraDebugRenderer::AddText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 194 · function

```
void UE::Cameras::FCameraDebugRenderer::AddText(const TCHAR * Fmt,...)
```

AST · строки 194–200

```
196 Объявляет — va_list Args;
197 Вызывает va_start(Args, Fmt)
198 Вызывает AddTextFmtImpl(Fmt, Args)
199 Вызывает va_end(Args)
```

<a id="sym-104811"></a>

## UE::Cameras::FCameraDebugRenderer::AddTextFmtImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 202 · function

```
void UE::Cameras::FCameraDebugRenderer::AddTextFmtImpl(const TCHAR * Fmt,va_list Args)
```

AST · строки 202–208

```
204 Вызывает Formatter.Reset()
205 Вызывает Formatter.AppendV(Fmt, Args)
206 Объявляет — const TCHAR* Message = Formatter.ToString();
207 Вызывает AddTextImpl(Message)
```

<a id="sym-104812"></a>

## UE::Cameras::FCameraDebugRenderer::AddTextImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 210 · function

```
void UE::Cameras::FCameraDebugRenderer::AddTextImpl(const TCHAR * Buffer)
```

Передаёт управление LineBuilder.Append с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает LineBuilder.Append(Buffer)
```

<a id="sym-104813"></a>

## UE::Cameras::FCameraDebugRenderer::NewLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 215 · function

```
bool UE::Cameras::FCameraDebugRenderer::NewLine(bool bSkipIfEmptyLine)
```

AST · строки 215–228

```
217 Вызывает FlushText()
219 Объявляет — const float IndentMargin = GetIndentMargin();
220 Объявляет — const bool bIsLineEmpty = FMath::IsNearlyEqual(NextDrawPosition.X, IndentMargin);
221 Если (!bIsLineEmpty || !bSkipIfEmptyLine)
223   Записывает в NextDrawPosition.X значение IndentMargin
224   Обновляет NextDrawPosition.Y операцией += с MaxCharHeight
225   Возвращает true
227 Возвращает false
```

<a id="sym-104814"></a>

## UE::Cameras::FCameraDebugRenderer::GetTextColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 230 · function

```
FColor UE::Cameras::FCameraDebugRenderer::GetTextColor() const
```

AST · строки 230–233

```
232 Возвращает DrawColor
```

<a id="sym-104815"></a>

## UE::Cameras::FCameraDebugRenderer::SetTextColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 235 · function

```
FColor UE::Cameras::FCameraDebugRenderer::SetTextColor(const FColor & Color)
```

AST · строки 235–241

```
237 Вызывает FlushText()
238 Объявляет — FColor ReturnColor = DrawColor;
239 Записывает в DrawColor значение Color
240 Возвращает ReturnColor
```

<a id="sym-104816"></a>

## UE::Cameras::FCameraDebugRenderer::GetIndentMargin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 243 · function

```
float UE::Cameras::FCameraDebugRenderer::GetIndentMargin() const
```

AST · строки 243–246

```
245 Возвращает (float)(GGameplayCamerasDebugLeftMargin + IndentLevel * GGameplayCamerasDebugIndent)
```

<a id="sym-104817"></a>

## UE::Cameras::FCameraDebugRenderer::FlushText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 248 · function

```
void UE::Cameras::FCameraDebugRenderer::FlushText()
```

AST · строки 248–266

```
250 Если (LineBuilder.Len() > 0)
252   Объявляет — int32 ViewHeight = CanvasSize.Y;
253   Если (NextDrawPosition.Y < ViewHeight)
255     Объявляет — FDebugTextRenderer TextRenderer(Canvas, DrawColor, RenderFont);
256     Записывает в TextRenderer.LeftMargin значение GetIndentMargin()
257     Вызывает TextRenderer.RenderText(NextDrawPosition, LineBuilder.ToView())
259     Записывает в NextDrawPosition значение TextRenderer.GetEndDrawPosition()
260     Записывает в RightMargin значение FMath::Max(RightMargin, TextRenderer.GetRightMargin())
264   Вызывает LineBuilder.Reset()
```

<a id="sym-104818"></a>

## UE::Cameras::FCameraDebugRenderer::AddIndent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 268 · function

```
void UE::Cameras::FCameraDebugRenderer::AddIndent()
```

AST · строки 268–280

```
272 Вызывает NewLine(true)
274 Операция — ++IndentLevel
279 Записывает в NextDrawPosition.X значение GetIndentMargin()
```

<a id="sym-104819"></a>

## UE::Cameras::FCameraDebugRenderer::RemoveIndent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 282 · function

```
void UE::Cameras::FCameraDebugRenderer::RemoveIndent()
```

AST · строки 282–295

```
286 Вызывает NewLine(true)
288 Если (ensureMsgf(IndentLevel > 0, TEXT("Can't go into negative indenting!")))
290   Операция — --IndentLevel
293   Записывает в NextDrawPosition.X значение GetIndentMargin()
```

<a id="sym-104820"></a>

## UE::Cameras::FCameraDebugRenderer::DrawTextBackgroundTile

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 297 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawTextBackgroundTile(float Opacity)
```

AST · строки 297–321

```
299 Объявляет — const float IndentMargin = GetIndentMargin();
300 Объявляет — const bool bIsLastLineEmpty = FMath::IsNearlyEqual(NextDrawPosition.X, IndentMargin);
301 Объявляет — const float TextBottom = bIsLastLineEmpty ? NextDrawPosition.Y : NextDrawPosition.Y + MaxCharHeight;
303 Объявляет — const float InnerMargin = GGameplayCamerasDebugInnerMargin;
304 Объявляет — const FVector2D TopLeft(GGameplayCamerasDebugLeftMargin - InnerMargin, GGameplayCamerasDebugTopMargin - InnerMargin);
305 Объявляет — const FVector2D BottomRight(RightMargin + InnerMargin, TextBottom + InnerMargin);
306 Объявляет — const FVector2D TileSize(BottomRight.X - TopLeft.X, BottomRight.Y - TopLeft.Y);
308 Объявляет — const FColor BackgroundColor = FCameraDebugColors::Get().Background.WithAlpha((uint8)(Opacity * 255));
311 Если (Canvas && TextBottom > GGameplayCamerasDebugTopMargin)
313   Вызывает Canvas->PushDepthSortKey(GGameplayCamerasDebugBackgroundDepthSortKey)
315   Объявляет — FCanvasTileItem BackgroundTile(TopLeft, TileSize, BackgroundColor);
316   Записывает в BackgroundTile.BlendMode значение SE_BLEND_Translucent
317   Вызывает Canvas->DrawItem(BackgroundTile)
319   Вызывает Canvas->PopDepthSortKey()
```

<a id="sym-104821"></a>

## UE::Cameras::FCameraDebugRenderer::DrawClock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 323 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawClock(FCameraDebugClock & InClock,const FText & InClockName)
```

AST · строки 323–330

```
325 Объявляет — FCameraDebugClockDrawParams DrawParams;
326 Записывает в DrawParams.ClockName значение InClockName
327 Записывает в DrawParams.ClockPosition значение GetNextCardPosition()
328 Записывает в DrawParams.ClockSize значение FVector2f(GGameplayCamerasDebugCardWidth, GGameplayCamerasDebugCardHeight)
329 Вызывает InClock.Draw(Canvas, DrawParams)
```

<a id="sym-104822"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 332 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawCameraPose(const FCameraPose & InCameraPose,const FLinearColor & LineColor,float CameraSize)
```

AST · строки 332–339

```
334 Объявляет — const FTransform3d Transform = InCameraPose.GetTransform();
335 Объявляет — const float EffectiveFieldOfView = InCameraPose.GetEffectiveFieldOfView();
336 Объявляет — const float AspectRatio = InCameraPose.GetSensorAspectRatio();
337 Объявляет — const double TargetDistance = InCameraPose.GetTargetDistance();
338 Вызывает DrawCamera(Transform, EffectiveFieldOfView, AspectRatio, TargetDistance, LineColor, CameraSize, 1.f)
```

<a id="sym-104823"></a>

## UE::Cameras::FCameraDebugRenderer::GetNextCardPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 341 · function

```
FVector2f UE::Cameras::FCameraDebugRenderer::GetNextCardPosition()
```

AST · строки 341–361

```
343 Объявляет — const FVector2f Result(NextCardPosition);
345 Операция — ++NextCardColumn
346 Если (NextCardColumn >= GGameplayCamerasDebugMaxCardColumns)
350   Записывает в NextCardColumn значение 0
351   Записывает в NextCardPosition.X значение CanvasSize.X - (float)GGameplayCamerasDebugCardWidth - (float)GGameplayCamerasDebugRightMargin
352   Обновляет NextCardPosition.Y операцией += с GGameplayCamerasDebugCardHeight + GGameplayCamerasDebugCardGap
354 Иначе
357   Обновляет NextCardPosition.X операцией -= с (float)GGameplayCamerasDebugCardWidth + (float)GGameplayCamerasDebugCardGap
360 Возвращает Result
```

<a id="sym-104824"></a>

## UE::Cameras::FCameraDebugRenderer::GetNextDrawGraphParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 363 · function

```
void UE::Cameras::FCameraDebugRenderer::GetNextDrawGraphParams(FCameraDebugGraphDrawParams & OutDrawParams,const FText & InGraphName)
```

AST · строки 363–368

```
365 Записывает в OutDrawParams.GraphName значение InGraphName
366 Записывает в OutDrawParams.GraphPosition значение GetNextCardPosition()
367 Записывает в OutDrawParams.GraphSize значение FVector2f(GGameplayCamerasDebugCardWidth, GGameplayCamerasDebugCardHeight)
```

<a id="sym-104825"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DPointCross

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 370 · function

```
void UE::Cameras::FCameraDebugRenderer::Draw2DPointCross(const FVector2D & Location,float CrossSize,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 370–386

```
372 Если (Canvas)
374   Объявляет — const float HalfCrossSize = CrossSize / 2.f;
376   Объявляет — FCanvasLineItem Horizontal(Location - FVector2D(HalfCrossSize, 0), Location + FVector2D(HalfCrossSize, 0));
377   Вызывает Horizontal.SetColor(LineColor)
378   Записывает в Horizontal.LineThickness значение LineThickness
379   Вызывает Canvas->DrawItem(Horizontal)
381   Объявляет — FCanvasLineItem Vertical(Location - FVector2D(0, HalfCrossSize), Location + FVector2D(0, HalfCrossSize));
382   Вызывает Vertical.SetColor(LineColor)
383   Записывает в Vertical.LineThickness значение LineThickness
384   Вызывает Canvas->DrawItem(Vertical)
```

<a id="sym-104826"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 388 · function

```
void UE::Cameras::FCameraDebugRenderer::Draw2DLine(const FVector2D & Start,const FVector2D & End,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 388–397

```
390 Если (Canvas)
392   Объявляет — FCanvasLineItem LineItem(Start, End);
393   Вызывает LineItem.SetColor(LineColor)
394   Записывает в LineItem.LineThickness значение LineThickness
395   Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-104827"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 399 · function

```
void UE::Cameras::FCameraDebugRenderer::Draw2DBox(const FBox2D & Box,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 399–408

```
401 Если (Canvas)
403   Объявляет — FCanvasBoxItem BoxItem(Box.Min, Box.GetSize());
404   Вызывает BoxItem.SetColor(LineColor)
405   Записывает в BoxItem.LineThickness значение LineThickness
406   Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-104828"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 410 · function

```
void UE::Cameras::FCameraDebugRenderer::Draw2DBox(const FVector2D & BoxPosition,const FVector2D & BoxSize,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 410–419

```
412 Если (Canvas)
414   Объявляет — FCanvasBoxItem BoxItem(BoxPosition, BoxSize);
415   Вызывает BoxItem.SetColor(LineColor)
416   Записывает в BoxItem.LineThickness значение LineThickness
417   Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-104829"></a>

## UE::Cameras::FCameraDebugRenderer::Draw2DCircle

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 421 · function

```
void UE::Cameras::FCameraDebugRenderer::Draw2DCircle(const FVector2D & Center,float Radius,const FLinearColor & LineColor,float LineThickness,int32 NumSides)
```

AST · строки 421–440

```
423 Если (NumSides <= 0)
425   Записывает в NumSides значение FMath::Max(6, (int)Radius / 25)
428 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
429 Объявляет — const FVector2D AxisX(1.f, 0.f);
430 Объявляет — const FVector2D AxisY(0.f, -1.f);
431 Объявляет — FVector2D LastVertex = Center + AxisX * Radius;
433 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
435   Объявляет — const float CurAngle = AngleDelta * (SideIndex + 1);
436   Объявляет — const FVector2D Vertex = Center + (AxisX * FMath::Cos(CurAngle) + AxisY * FMath::Sin(CurAngle)) * Radius;
437   Вызывает Draw2DLine(LastVertex, Vertex, LineColor, LineThickness)
438   Записывает в LastVertex значение Vertex
```

<a id="sym-104830"></a>

## UE::Cameras::FCameraDebugRenderer::DrawPoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 442 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawPoint(const FVector3d & Location,float PointSize,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 442–448

```
444 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
446   Вызывает LineBatcher->DrawPoint(Location, LineColor, PointSize, SDPG_Foreground)
```

<a id="sym-104831"></a>

## UE::Cameras::FCameraDebugRenderer::DrawLine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 450 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawLine(const FVector3d & Start,const FVector3d & End,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 450–456

```
452 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
454   Вызывает LineBatcher->DrawLine(Start, End, LineColor, SDPG_Foreground, LineThickness)
```

<a id="sym-104832"></a>

## UE::Cameras::FCameraDebugRenderer::DrawBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 458 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawBox(const FVector3d & Center,const FVector3d & Size,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 458–464

```
460 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
462   Вызывает LineBatcher->DrawBox(Center, Size, LineColor, 0.f, SDPG_Foreground, LineThickness)
```

<a id="sym-104833"></a>

## UE::Cameras::FCameraDebugRenderer::DrawBox

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 466 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawBox(const FTransform3d & Transform,const FVector3d & Size,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 466–508

```
468 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
471   Объявляет — FVector3d TopCorners[4] = { FVector3d(Size.X, Size.Y, Size.Z), FVector3d(-Size.X, Size.Y, Size.Z), FVector3d(-Size.X, -Size.Y, Size.Z), FVector3d(Size.X, -Size.Y, Size.Z) };
477   Объявляет — FVector3d BottomCorners[4] = { FVector3d(Size.X, Size.Y, -Size.Z), FVector3d(-Size.X, Size.Y, -Size.Z), FVector3d(-Size.X, -Size.Y, -Size.Z), FVector3d(Size.X, -Size.Y, -Size.Z) };
483   Цикл — for (int32 Index = 0; Index < 4; ++Index)
485     Записывает в TopCorners[Index] значение Transform.TransformVectorNoScale(TopCorners[Index])
486     Записывает в BottomCorners[Index] значение Transform.TransformVectorNoScale(BottomCorners[Index])
489   Объявляет — TArray<FBatchedLine> Lines;
490   Объявляет — const FVector3d Center = Transform.GetLocation();
493   Цикл — for (int32 Index = 0; Index < 4; ++Index)
495     Вызывает Lines.Emplace( Center + TopCorners[Index], Center + TopCorners[(Index + 1) % 4], LineColor, 0.f, LineThickness, SDPG_Foreground)
498     Вызывает Lines.Emplace( Center + BottomCorners[Index], Center + BottomCorners[(Index + 1) % 4], LineColor, 0.f, LineThickness, SDPG_Foreground)
501     Вызывает Lines.Emplace( Center + TopCorners[Index], Center + BottomCorners[Index], LineColor, 0.f, LineThickness, SDPG_Foreground)
506   Вызывает LineBatcher->DrawLines(Lines)
```

<a id="sym-104834"></a>

## UE::Cameras::FCameraDebugRenderer::DrawSphere

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 510 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawSphere(const FVector3d & Center,float Radius,int32 Segments,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 510–516

```
512 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
514   Вызывает LineBatcher->DrawSphere(Center, Radius, Segments, LineColor, 0.f, SDPG_Foreground, LineThickness)
```

<a id="sym-104835"></a>

## UE::Cameras::FCameraDebugRenderer::DrawDirectionalArrow

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 518 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawDirectionalArrow(const FVector3d & Start,const FVector3d & End,float ArrowSize,const FLinearColor & LineColor,float LineThickness)
```

AST · строки 518–524

```
520 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
522   Вызывает LineBatcher->DrawDirectionalArrow(Start, End, ArrowSize, LineColor, 0.f, SDPG_Foreground, LineThickness)
```

<a id="sym-104836"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 526 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawCamera(const FTransform3d & Transform,float HorizontalFieldOfView,float AspectRatio,float TargetDistance,const FLinearColor & LineColor,float CameraSize,float LineThickness)
```

AST · строки 526–588

```
528 Если (AspectRatio <= 0.f)
530   Записывает в AspectRatio значение 1.f
532 Если (CameraSize <= 0.f)
534   Записывает в CameraSize значение GGameplayCamerasDebugDefaultCameraSize
537 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
541   Объявляет — const float TanHalfHFOV = FMath::Tan(FMath::DegreesToRadians(HorizontalFieldOfView / 2.f));
542   Объявляет — const float BaseHalfWidth = TanHalfHFOV * CameraSize;
543   Объявляет — const float BaseHalfHeight = BaseHalfWidth / AspectRatio;
545   Объявляет — const FVector3d ForwardDir(FVector3d::ForwardVector);
546   Объявляет — const FVector3d UpDir(FVector3d::UpVector);
547   Объявляет — const FVector3d RightDir(FVector3d::RightVector);
550   Объявляет — FVector3d BaseCorners[4];
551   Записывает в BaseCorners[0] значение (ForwardDir * CameraSize) + (UpDir * BaseHalfHeight) + (RightDir * BaseHalfWidth)
552   Записывает в BaseCorners[1] значение (ForwardDir * CameraSize) - (UpDir * BaseHalfHeight) + (RightDir * BaseHalfWidth)
553   Записывает в BaseCorners[2] значение (ForwardDir * CameraSize) - (UpDir * BaseHalfHeight) - (RightDir * BaseHalfWidth)
554   Записывает в BaseCorners[3] значение (ForwardDir * CameraSize) + (UpDir * BaseHalfHeight) - (RightDir * BaseHalfWidth)
556   Объявляет — const FVector3d Location = Transform.GetLocation();
557   Перебор — for (FVector3d& BaseCorner : BaseCorners)
559     Записывает в BaseCorner значение Location + Transform.TransformVectorNoScale(BaseCorner)
562   Объявляет — TArray<FBatchedLine> BatchedLines;
564   Вызывает BatchedLines.Emplace(Location, BaseCorners[0], LineColor, 0.f, LineThickness, SDPG_Foreground)
565   Вызывает BatchedLines.Emplace(Location, BaseCorners[1], LineColor, 0.f, LineThickness, SDPG_Foreground)
566   Вызывает BatchedLines.Emplace(Location, BaseCorners[2], LineColor, 0.f, LineThickness, SDPG_Foreground)
567   Вызывает BatchedLines.Emplace(Location, BaseCorners[3], LineColor, 0.f, LineThickness, SDPG_Foreground)
569   Вызывает BatchedLines.Emplace(BaseCorners[0], BaseCorners[1], LineColor, 0.f, LineThickness, SDPG_Foreground)
570   Вызывает BatchedLines.Emplace(BaseCorners[1], BaseCorners[2], LineColor, 0.f, LineThickness, SDPG_Foreground)
571   Вызывает BatchedLines.Emplace(BaseCorners[2], BaseCorners[3], LineColor, 0.f, LineThickness, SDPG_Foreground)
572   Вызывает BatchedLines.Emplace(BaseCorners[3], BaseCorners[0], LineColor, 0.f, LineThickness, SDPG_Foreground)
574   Вызывает BatchedLines.Emplace(BaseCorners[0], BaseCorners[2], LineColor, 0.f, LineThickness, SDPG_Foreground)
575   Вызывает BatchedLines.Emplace(BaseCorners[1], BaseCorners[3], LineColor, 0.f, LineThickness, SDPG_Foreground)
578   Если (TargetDistance > 0.f)
580     Объявляет — const FVector3d AimDir = Transform.GetRotation().GetForwardVector();
581     Вызывает BatchedLines.Emplace( Location + AimDir * CameraSize, Location + AimDir * TargetDistance, LineColor, 0.f, LineThickness, SDPG_Foreground)
586   Вызывает LineBatcher->DrawLines(BatchedLines)
```

<a id="sym-104837"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 590 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem(const FVector3d & Location,const FRotator3d & Rotation,float AxesLength)
```

AST · строки 590–618

```
592 Если (ULineBatchComponent* LineBatcher = GetDebugLineBatcher())
594   Если (AxesLength <= 0.f)
596     Записывает в AxesLength значение GGameplayCamerasDebugDefaultCoordinateSystemAxesLength
599   Вызывает LineBatcher->DrawLine( Location, Location + Rotation.RotateVector(FVector3d::ForwardVector * AxesLength), FLinearColor::Red, SDPG_Foreground, 0.f)
605   Вызывает LineBatcher->DrawLine( Location, Location + Rotation.RotateVector(FVector3d::RightVector * AxesLength), FLinearColor::Green, SDPG_Foreground, 0.f)
611   Вызывает LineBatcher->DrawLine( Location, Location + Rotation.RotateVector(FVector3d::UpVector * AxesLength), FLinearColor::Blue, SDPG_Foreground, 0.f)
```

<a id="sym-104838"></a>

## UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 620 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawCoordinateSystem(const FTransform3d & Transform,float AxesLength)
```

AST · строки 620–623

```
622 Вызывает DrawCoordinateSystem(Transform.GetLocation(), Transform.GetRotation().Rotator(), AxesLength)
```

<a id="sym-104839"></a>

## UE::Cameras::FCameraDebugRenderer::DrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 625 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawText(const FVector3d & WorldPosition,const FString & Text,const FLinearColor & TextColor,UFont * TextFont,float TextScale)
```

Передаёт управление DrawText с аргументами WorldPosition, FVector2d::ZeroVector, Text, TextColor, TextFont, TextScale. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает DrawText(WorldPosition, FVector2d::ZeroVector, Text, TextColor, TextFont, TextScale)
```

<a id="sym-104840"></a>

## UE::Cameras::FCameraDebugRenderer::DrawTextView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 630 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawTextView(const FVector3d & WorldPosition,FStringView Text,const FLinearColor & TextColor,UFont * TextFont,float TextScale)
```

Передаёт управление DrawTextView с аргументами WorldPosition, FVector2d::ZeroVector, Text, TextColor, TextFont, TextScale. Сам вызов записан как отдельная инструкция.

AST · строки 630–633

```
632 Вызывает DrawTextView(WorldPosition, FVector2d::ZeroVector, Text, TextColor, TextFont, TextScale)
```

<a id="sym-104841"></a>

## UE::Cameras::FCameraDebugRenderer::DrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 635 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawText(const FVector3d & WorldPosition,const FVector2d & ScreenOffset,const FString & Text,const FLinearColor & TextColor,UFont * TextFont,float TextScale)
```

AST · строки 635–661

```
637 Если (Canvas && SceneView)
639   Объявляет — UFont* ActualTextFont = TextFont ? TextFont : GEngine->GetSmallFont();
641   Объявляет — FVector2d PixelOffset(FVector2d::ZeroVector);
642   Если (ScreenOffset.X != 0.0 || ScreenOffset.Y != 0.0)
644     Объявляет — const double ScreenWidth = SceneView->UnscaledViewRect.Width();
645     Объявляет — const double ScreenHeight = SceneView->UnscaledViewRect.Height();
646     Записывает в PixelOffset значение FVector2d(ScreenOffset.X / ScreenWidth, ScreenOffset.Y / ScreenHeight)
649   Объявляет — FVector2d PixelPosition;
650   Вызывает SceneView->WorldToPixel(WorldPosition, PixelPosition)
652   Объявляет — FCanvasTextItem TextItem( FVector2D(PixelPosition.X + PixelOffset.X, PixelPosition.Y + PixelOffset.Y), FText::FromString(Text), ActualTextFont, TextColor);
657   Записывает в TextItem.BlendMode значение SE_BLEND_Translucent
658   Записывает в TextItem.Scale значение FVector2D(TextScale, TextScale)
659   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-104842"></a>

## UE::Cameras::FCameraDebugRenderer::DrawTextView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 663 · function

```
void UE::Cameras::FCameraDebugRenderer::DrawTextView(const FVector3d & WorldPosition,const FVector2d & ScreenOffset,FStringView Text,const FLinearColor & TextColor,UFont * TextFont,float TextScale)
```

AST · строки 663–689

```
665 Если (Canvas && SceneView)
667   Объявляет — UFont* ActualTextFont = TextFont ? TextFont : GEngine->GetSmallFont();
669   Объявляет — FVector2d PixelOffset(FVector2d::ZeroVector);
670   Если (ScreenOffset.X != 0.0 || ScreenOffset.Y != 0.0)
672     Объявляет — const double ScreenWidth = SceneView->UnscaledViewRect.Width();
673     Объявляет — const double ScreenHeight = SceneView->UnscaledViewRect.Height();
674     Записывает в PixelOffset значение FVector2d(ScreenOffset.X / ScreenWidth, ScreenOffset.Y / ScreenHeight)
677   Объявляет — FVector2d PixelPosition;
678   Вызывает SceneView->WorldToPixel(WorldPosition, PixelPosition)
680   Объявляет — FCanvasTextStringViewItem TextItem( FVector2D(PixelPosition.X + PixelOffset.X, PixelPosition.Y + PixelOffset.Y), Text, ActualTextFont, TextColor);
685   Записывает в TextItem.BlendMode значение SE_BLEND_Translucent
686   Записывает в TextItem.Scale значение FVector2D(TextScale, TextScale)
687   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-104843"></a>

## UE::Cameras::FCameraDebugRenderer::GetDebugLineBatcher

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 691 · function

```
ULineBatchComponent * UE::Cameras::FCameraDebugRenderer::GetDebugLineBatcher() const
```

AST · строки 691–698

```
693 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
694   Возвращает World ? World->GetLineBatcher(UWorld::ELineBatcherType::Foreground) : nullptr
695   Ветка препроцессора — #else
696     Возвращает World ? World->ForegroundLineBatcher : nullptr
```

<a id="sym-104844"></a>

## UE::Cameras::FCameraDebugRenderer::SkipAttachedBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 700 · function

```
void UE::Cameras::FCameraDebugRenderer::SkipAttachedBlocks()
```

AST · строки 700–703

```
702 Обновляет VisitFlags операцией |= с ECameraDebugDrawVisitFlags::SkipAttachedBlocks
```

<a id="sym-104845"></a>

## UE::Cameras::FCameraDebugRenderer::SkipChildrenBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 705 · function

```
void UE::Cameras::FCameraDebugRenderer::SkipChildrenBlocks()
```

AST · строки 705–708

```
707 Обновляет VisitFlags операцией |= с ECameraDebugDrawVisitFlags::SkipChildrenBlocks
```

<a id="sym-104846"></a>

## UE::Cameras::FCameraDebugRenderer::SkipAllBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 710 · function

```
void UE::Cameras::FCameraDebugRenderer::SkipAllBlocks()
```

AST · строки 710–713

```
712 Обновляет VisitFlags операцией |= с (ECameraDebugDrawVisitFlags::SkipAttachedBlocks | ECameraDebugDrawVisitFlags::SkipChildrenBlocks)
```

<a id="sym-104847"></a>

## UE::Cameras::FCameraDebugRenderer::GetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 715 · function

```
ECameraDebugDrawVisitFlags UE::Cameras::FCameraDebugRenderer::GetVisitFlags() const
```

AST · строки 715–718

```
717 Возвращает VisitFlags
```

<a id="sym-104848"></a>

## UE::Cameras::FCameraDebugRenderer::ResetVisitFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDebugRenderer.cpp, строка 720 · function

```
void UE::Cameras::FCameraDebugRenderer::ResetVisitFlags()
```

Выполняет присваивание VisitFlags из ECameraDebugDrawVisitFlags::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 720–723

```
722 Записывает в VisitFlags значение ECameraDebugDrawVisitFlags::None
```

<a id="sym-104849"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDirectorDebugBlock.cpp, строка 47 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraDirectorDebugBlock)
```

Границы Ctags · строки 47–95

```
51 Если (Context)
53   Объявляет — const FCameraObjectTypeRegistry& TypeRegistry = FCameraObjectTypeRegistry::Get();
54   Объявляет — const FName ContextTypeName = TypeRegistry.GetTypeNameSafe(Context->GetTypeID());
56   Объявляет — const UObject* ContextOwner = Context->GetOwner();
57   Объявляет — const FCameraDirectorEvaluator* DirectorEvaluator = Context->GetDirectorEvaluator();
58   Объявляет — const UCameraDirector* CameraDirector = DirectorEvaluator->GetCameraDirector();
60   Записывает в ContextClassName значение ContextTypeName
61   Записывает в OwnerName значение *GetPathNameSafe(ContextOwner)
62   Записывает в OwnerClassName значение ContextOwner ? ContextOwner->GetClass()->GetFName() : NAME_None
63   Записывает в CameraAssetName значение GetNameSafe(Context->GetCameraAsset())
64   Записывает в CameraDirectorClassName значение GetFNameSafe(CameraDirector)
65   Записывает в InitialContextTransform значение Context->GetInitialResult().CameraPose.GetTransform()
66   Записывает в bIsValid значение true
68   Объявляет — const FCameraNodeEvaluationResult& InitialResult = Context->GetInitialResult();
69   Объявляет — FCameraNodeEvaluationResultDebugBlock& ResultBlock = Builder.BuildDebugBlock<FCameraNodeEvaluationResultDebugBlock>();
70   Вызывает ResultBlock.Initialize(InitialResult, Builder)
71   Вызывает AddChild(&ResultBlock)
73   Вызывает ResultBlock.GetCameraPoseDebugBlock() ->WithShowUnchangedCVar(TEXT("GameplayCameras.Debug.ContextInitialResult.ShowUnchanged"))
75   Вызывает ResultBlock.GetVariableTableDebugBlock() ->WithShowVariableIDsCVar(TEXT("GameplayCameras.Debug.ContextInitialResult.ShowVariableIDs"))
77   Вызывает ResultBlock.GetContextDataTableDebugBlock() ->WithShowDataIDsCVar(TEXT("GameplayCameras.Debug.ContextInitialResult.ShowDataIDs"))
81   Объявляет — TArrayView<const TSharedPtr<FCameraEvaluationContext>> ChildrenContexts = Context->GetChildrenContexts();
82   Если (ChildrenContexts.Num() > 0)
84     Объявляет — FCameraDirectorTreeDebugBlock& ChildBlock = Builder.StartChildDebugBlock<FCameraDirectorTreeDebugBlock>();
86     Вызывает ChildBlock.Initialize(ChildrenContexts, Builder)
88     Вызывает Builder.EndChildDebugBlock()
91 Иначе
93   Записывает в bIsValid значение false
```

<a id="sym-104850"></a>

## UE::Cameras::FCameraDirectorDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDirectorDebugBlock.cpp, строка 97 · function

```
void UE::Cameras::FCameraDirectorDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 97–127

```
100 Если (bIsValid)
102   Вызывает Renderer.AddText(TEXT("{cam_passive}[%s]{cam_default}"), *CameraDirectorClassName.ToString())
103   Вызывает Renderer.AddIndent()
105   Вызывает Renderer.AddText(TEXT("Context {cam_passive}[%s]{cam_default}\n"), *ContextClassName.ToString())
107   Вызывает Renderer.AddText(TEXT("Owned by {cam_passive}[%s]{cam_default}\n"), *OwnerClassName.ToString())
108   Вызывает Renderer.AddIndent()
110   Вызывает Renderer.AddText(*OwnerName)
112   Вызывает Renderer.RemoveIndent()
114   Вызывает Renderer.AddText(TEXT("{cam_passive}From camera asset {cam_notice}%s{cam_default}\n"), *CameraAssetName)
116   Вызывает Renderer.RemoveIndent()
118   Если (Renderer.IsExternalRendering() && GGameplayCamerasDebugContextInitialResultShowCoordinateSystem)
120     Вызывает Renderer.DrawCoordinateSystem(InitialContextTransform)
123 Иначе
125   Вызывает Renderer.AddText(TEXT("{cam_error}Invalid context!{cam_default}\n"))
```

<a id="sym-104851"></a>

## UE::Cameras::FCameraDirectorDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDirectorDebugBlock.cpp, строка 129 · function

```
void UE::Cameras::FCameraDirectorDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 129–138

```
131 Операция — Ar << ContextClassName
132 Операция — Ar << OwnerClassName
133 Операция — Ar << OwnerName
134 Операция — Ar << CameraAssetName
135 Операция — Ar << CameraDirectorClassName
136 Операция — Ar << InitialContextTransform
137 Операция — Ar << bIsValid
```

<a id="sym-104852"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDirectorTreeDebugBlock.cpp, строка 19 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraDirectorTreeDebugBlock)
```

Границы Ctags с фрагментами · строки 19–35

```
23 Объявляет — const int32 NumContexts = ContextStack.NumContexts();
24 Цикл — for (int32 Index = 0; Index < NumContexts; ++Index)
26   Объявляет — const FCameraEvaluationContextStack::FContextEntry& Entry(ContextStack.Entries[Index]);
27   Объявляет — TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin();
29   Объявляет — FCameraDirectorDebugBlock& Child = Builder.StartChildDebugBlock<FCameraDirectorDebugBlock>();
31   Вызывает Child.Initialize(Context, Builder)
33   Вызывает Builder.EndChildDebugBlock()
```

<a id="sym-104853"></a>

## UE::Cameras::FCameraDirectorTreeDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDirectorTreeDebugBlock.cpp, строка 37 · function

```
void UE::Cameras::FCameraDirectorTreeDebugBlock::Initialize(TArrayView<const TSharedPtr<FCameraEvaluationContext>> Contexts,FCameraDebugBlockBuilder & Builder)
```

AST · строки 37–47

```
39 Перебор — for (TSharedPtr<FCameraEvaluationContext> Context : Contexts)
41   Объявляет — FCameraDirectorDebugBlock& Child = Builder.StartChildDebugBlock<FCameraDirectorDebugBlock>();
43   Вызывает Child.Initialize(Context, Builder)
45   Вызывает Builder.EndChildDebugBlock()
```

<a id="sym-104854"></a>

## UE::Cameras::FCameraDirectorTreeDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraDirectorTreeDebugBlock.cpp, строка 49 · function

```
void UE::Cameras::FCameraDirectorTreeDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 49–104

```
51 Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
55 Вызывает Renderer.SetTextColor(Colors.Notice)
56 Вызывает Renderer.AddText("Inactive Directors\n")
57 Вызывает Renderer.SetTextColor(Colors.Default)
58 Вызывает Renderer.AddIndent()
60 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
62 Объявляет — const int32 NumInactiveDirectors = ChildrenView.Num() - 1;
64 Цикл — for (int32 Index = 0; Index < ChildrenView.Num(); ++Index)
66   Объявляет — FLinearColor CameraPoseLineColor(FColorList::SlateBlue);
71   Если (Index == ChildrenView.Num() - 1)
73     Вызывает Renderer.RemoveIndent()
75     Вызывает Renderer.SetTextColor(Colors.Notice)
76     Вызывает Renderer.AddText("Active Director\n")
77     Вызывает Renderer.SetTextColor(Colors.Default)
79     Вызывает Renderer.AddIndent()
81   Иначе
83     Записывает в CameraPoseLineColor значение LerpLinearColorUsingHSV( FColorList::DimGrey, FColorList::LightGrey, Index, NumInactiveDirectors)
87   Объявляет — FString PoseLabel(LexToString(Index));
88   Объявляет — FScopedGlobalCameraPoseRenderingParams ScopedPoseParams(PoseLabel, CameraPoseLineColor);
90   Вызывает Renderer.AddText(TEXT("{cam_passive}[%d]{cam_default} "), Index + 1)
92   Если (FCameraDirectorDebugBlock* EntryDebugBlock = ChildrenView[Index]->CastThisChecked<FCameraDirectorDebugBlock>())
94     Вызывает EntryDebugBlock->DebugDraw(Params, Renderer)
97   Вызывает Renderer.NewLine()
100 Вызывает Renderer.RemoveIndent()
101 Вызывает Renderer.SetTextColor(Colors.Default)
103 Вызывает Renderer.SkipAllBlocks()
```

<a id="sym-104855"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraEvaluationServiceDebugBlock.cpp, строка 14 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraEvaluationServiceDebugBlock)
```

Границы Ctags · строки 14–18

```
17 Пустое тело функции.
```

<a id="sym-104856"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::FCameraEvaluationServiceDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraEvaluationServiceDebugBlock.cpp, строка 20 · function

```
UE::Cameras::FCameraEvaluationServiceDebugBlock::FCameraEvaluationServiceDebugBlock(TSharedPtr<const FCameraEvaluationService> InEvaluationService)
```

AST · строки 20–25

```
22 Объявляет — FCameraObjectTypeID TypeID = InEvaluationService->GetTypeID();
23 Объявляет — const FCameraObjectTypeInfo* TypeInfo = FCameraObjectTypeRegistry::Get().GetTypeInfo(TypeID);
24 Записывает в ServiceClassName значение TypeInfo ? TypeInfo->TypeName.ToString() : TEXT("<no type info>")
```

<a id="sym-104857"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraEvaluationServiceDebugBlock.cpp, строка 27 · function

```
void UE::Cameras::FCameraEvaluationServiceDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 27–30

```
29 Вызывает Renderer.AddText(TEXT("{cam_passive}[%s]{cam_default} "), *ServiceClassName)
```

<a id="sym-104858"></a>

## UE::Cameras::FCameraEvaluationServiceDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraEvaluationServiceDebugBlock.cpp, строка 32 · function

```
void UE::Cameras::FCameraEvaluationServiceDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 32–35

```
34 Операция — Ar << ServiceClassName
```

<a id="sym-104859"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 23 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraNodeEvaluationResultDebugBlock)
```

Границы Ctags · строки 23–27

```
26 Пустое тело функции.
```

<a id="sym-104860"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 29 · function

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize(const FCameraNodeEvaluationResult & InResult,FCameraDebugBlockBuilder & Builder)
```

AST · строки 29–39

```
31 Записывает в bIsCameraCut значение InResult.bIsCameraCut
32 Записывает в bIsValid значение InResult.bIsValid
34 Вызывает AddChild(&Builder.BuildDebugBlock<FCameraPoseDebugBlock>(InResult.CameraPose))
35 Вызывает AddChild(&Builder.BuildDebugBlock<FVariableTableDebugBlock>(InResult.VariableTable))
36 Вызывает AddChild(&Builder.BuildDebugBlock<FContextDataTableDebugBlock>(InResult.ContextDataTable))
37 Вызывает AddChild(&Builder.BuildDebugBlock<FPostProcessSettingsDebugBlock>(InResult.PostProcessSettings))
38 Вызывает AddChild(&Builder.BuildDebugBlock<FCameraRigJointsDebugBlock>(InResult.CameraRigJoints, InResult.VariableTable))
```

<a id="sym-104861"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 41 · function

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::Initialize(const FCameraSystemEvaluationResult & InResult,FCameraDebugBlockBuilder & Builder)
```

AST · строки 41–51

```
43 Записывает в bIsCameraCut значение InResult.bIsCameraCut
44 Записывает в bIsValid значение InResult.bIsValid
46 Вызывает AddChild(&Builder.BuildDebugBlock<FCameraPoseDebugBlock>(InResult.CameraPose))
47 Вызывает AddChild(&Builder.BuildDebugBlock<FVariableTableDebugBlock>(InResult.VariableTable))
48 Вызывает AddChild(&Builder.BuildDebugBlock<FContextDataTableDebugBlock>(InResult.ContextDataTable))
49 Вызывает AddChild(&Builder.BuildDebugBlock<FPostProcessSettingsDebugBlock>(InResult.PostProcessSettings))
```

<a id="sym-104862"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetCameraPoseDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 53 · function

```
FCameraPoseDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetCameraPoseDebugBlock()
```

AST · строки 53–61

```
55 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
56 Если (ChildrenView.IsValidIndex(0))
58   Возвращает ChildrenView[0]->CastThis<FCameraPoseDebugBlock>()
60 Возвращает nullptr
```

<a id="sym-104863"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetVariableTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 63 · function

```
FVariableTableDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetVariableTableDebugBlock()
```

AST · строки 63–71

```
65 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
66 Если (ChildrenView.IsValidIndex(1))
68   Возвращает ChildrenView[1]->CastThis<FVariableTableDebugBlock>()
70 Возвращает nullptr
```

<a id="sym-104864"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetContextDataTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 73 · function

```
FContextDataTableDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetContextDataTableDebugBlock()
```

AST · строки 73–81

```
75 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
76 Если (ChildrenView.IsValidIndex(2))
78   Возвращает ChildrenView[2]->CastThis<FContextDataTableDebugBlock>()
80 Возвращает nullptr
```

<a id="sym-104865"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetPostProcessSettingsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 83 · function

```
FPostProcessSettingsDebugBlock * UE::Cameras::FCameraNodeEvaluationResultDebugBlock::GetPostProcessSettingsDebugBlock()
```

AST · строки 83–91

```
85 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
86 Если (ChildrenView.IsValidIndex(3))
88   Возвращает ChildrenView[3]->CastThis<FPostProcessSettingsDebugBlock>()
90 Возвращает nullptr
```

<a id="sym-104866"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 93 · function

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 93–158

```
95 Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
97 Если (bIsValid)
99   Вызывает Renderer.AddText(TEXT("Valid: {cam_good}YES"))
101 Иначе
103   Вызывает Renderer.AddText(TEXT("Valid: {cam_error}NO"))
106 Если (bIsCameraCut)
108   Вызывает Renderer.AddText(TEXT("  {cam_warning}IsCameraCut"))
111 Вызывает Renderer.NewLine()
112 Вызывает Renderer.SetTextColor(Colors.Default)
114 Объявляет — TArrayView<FCameraDebugBlock*> ChildrenView(GetChildren());
115 Если (ChildrenView.IsValidIndex(0))
117   Вызывает Renderer.AddText(TEXT("{cam_title}Camera Pose:"))
118   Вызывает Renderer.AddIndent()
119   Вызывает Renderer.SetTextColor(Colors.Default)
120   Вызывает ChildrenView[0]->DebugDraw(Params, Renderer)
121   Вызывает Renderer.RemoveIndent()
123 Если (ChildrenView.IsValidIndex(1))
125   Вызывает Renderer.AddText(TEXT("{cam_title}Variable Table:"))
126   Вызывает Renderer.AddIndent()
127   Вызывает Renderer.SetTextColor(Colors.Default)
128   Вызывает ChildrenView[1]->DebugDraw(Params, Renderer)
129   Вызывает Renderer.RemoveIndent()
131 Если (ChildrenView.IsValidIndex(2))
133   Вызывает Renderer.AddText(TEXT("{cam_title}Context Data Table:"))
134   Вызывает Renderer.AddIndent()
135   Вызывает Renderer.SetTextColor(Colors.Default)
136   Вызывает ChildrenView[2]->DebugDraw(Params, Renderer)
137   Вызывает Renderer.RemoveIndent()
139 Если (ChildrenView.IsValidIndex(3))
141   Вызывает Renderer.AddText(TEXT("{cam_title}Post-Process Settings:"))
142   Вызывает Renderer.AddIndent()
143   Вызывает Renderer.SetTextColor(Colors.Default)
144   Вызывает ChildrenView[3]->DebugDraw(Params, Renderer)
145   Вызывает Renderer.RemoveIndent()
147 Если (ChildrenView.IsValidIndex(4))
149   Вызывает Renderer.AddText(TEXT("{cam_title}Camera Rig Joints:"))
150   Вызывает Renderer.AddIndent()
151   Вызывает Renderer.SetTextColor(Colors.Default)
152   Вызывает ChildrenView[4]->DebugDraw(Params, Renderer)
153   Вызывает Renderer.RemoveIndent()
157 Вызывает Renderer.SkipAllBlocks()
```

<a id="sym-104867"></a>

## UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluationResultDebugBlock.cpp, строка 160 · function

```
void UE::Cameras::FCameraNodeEvaluationResultDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 160–164

```
162 Операция — Ar << bIsCameraCut
163 Операция — Ar << bIsValid
```

<a id="sym-104868"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluatorDebugBlock.cpp, строка 20 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraNodeEvaluatorDebugBlock)
```

Границы Ctags · строки 20–24

```
23 Пустое тело функции.
```

<a id="sym-104869"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::FCameraNodeEvaluatorDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluatorDebugBlock.cpp, строка 26 · function

```
UE::Cameras::FCameraNodeEvaluatorDebugBlock::FCameraNodeEvaluatorDebugBlock(TObjectPtr<const UCameraNode> InCameraNode)
```

AST · строки 26–29

```
28 Записывает в NodeClassName значение (InCameraNode ? InCameraNode->GetClass()->GetName() : TEXT("<no node>"))
```

<a id="sym-104870"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluatorDebugBlock.cpp, строка 31 · function

```
void UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 31–46

```
35 Объявляет — const bool bDoDebugDraw = ( GGameplayCamerasDebugNodeTreeFilter.IsEmpty() || NodeClassName.Contains(GGameplayCamerasDebugNodeTreeFilter));
38 Если (bDoDebugDraw)
40   Вызывает Renderer.AddText(TEXT("{cam_passive}[%s]{cam_default} "), *NodeClassName)
42 Иначе
44   Вызывает Renderer.SkipAttachedBlocks()
```

<a id="sym-104871"></a>

## UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraNodeEvaluatorDebugBlock.cpp, строка 48 · function

```
void UE::Cameras::FCameraNodeEvaluatorDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 48–51

```
50 Операция — Ar << NodeClassName
```

<a id="sym-104872"></a>

## UE::Cameras::Private::DebugDrawCameraPoseField

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 28 · function

```
void UE::Cameras::Private::DebugDrawCameraPoseField(FCameraDebugRenderer & Renderer,const TCHAR * FieldName,typename TCallTraits<FieldType>::ParamType FieldValue,const FColor & Color)
```

AST · строки 28–32

```
30 Вызывает Renderer.SetTextColor(Color)
31 Вызывает Renderer.AddText(TEXT("%s  : %s\n"), FieldName, *ToDebugString(FieldValue))
```

<a id="sym-104873"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 36 · prototype

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraPoseDebugBlock)
```

[Одноимённые определения макроса](macros.md#macro-1928)

<a id="sym-104874"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 41 · function

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams(const FString & Label)
```

AST · строки 41–44

```
42 Инициализирует — : FScopedGlobalCameraPoseRenderingParams(Label, FCameraPoseDebugBlock::GlobalCameraPoseLineColor)
43 Пустое тело функции.
```

<a id="sym-104875"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 46 · function

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams(const FLinearColor & LineColor)
```

AST · строки 46–49

```
47 Инициализирует — : FScopedGlobalCameraPoseRenderingParams(FCameraPoseDebugBlock::GlobalCameraPoseLabel, LineColor)
48 Пустое тело функции.
```

<a id="sym-104876"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 51 · function

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::FScopedGlobalCameraPoseRenderingParams(const FString & Label,const FLinearColor & LineColor)
```

AST · строки 51–58

```
53 Записывает в PreviousLabel значение FCameraPoseDebugBlock::GlobalCameraPoseLabel
54 Записывает в PreviousLineColor значение FCameraPoseDebugBlock::GlobalCameraPoseLineColor
56 Записывает в FCameraPoseDebugBlock::GlobalCameraPoseLabel значение Label
57 Записывает в FCameraPoseDebugBlock::GlobalCameraPoseLineColor значение LineColor
```

<a id="sym-104877"></a>

## UE::Cameras::FScopedGlobalCameraPoseRenderingParams::~FScopedGlobalCameraPoseRenderingParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 60 · function

```
UE::Cameras::FScopedGlobalCameraPoseRenderingParams::~FScopedGlobalCameraPoseRenderingParams()
```

AST · строки 60–64

```
62 Записывает в FCameraPoseDebugBlock::GlobalCameraPoseLabel значение PreviousLabel
63 Записывает в FCameraPoseDebugBlock::GlobalCameraPoseLineColor значение PreviousLineColor
```

<a id="sym-104878"></a>

## UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 66 · function

```
UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-104879"></a>

## UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 70 · function

```
UE::Cameras::FCameraPoseDebugBlock::FCameraPoseDebugBlock(const FCameraPose & InCameraPose)
```

AST · строки 70–73

```
71 Инициализирует — : CameraPose(InCameraPose)
72 Пустое тело функции.
```

<a id="sym-104880"></a>

## UE::Cameras::FCameraPoseDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 75 · function

```
void UE::Cameras::FCameraPoseDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST с фрагментами · строки 75–124

```
77 Если (bDrawText)
79   Объявляет — bool bShowUnchanged = false;
80   Если (!ShowUnchangedCVarName.IsEmpty())
82     Объявляет — IConsoleVariable* ShowUnchangedCVar = IConsoleManager::Get().FindConsoleVariable(*ShowUnchangedCVarName, false);
83     Если (ensureMsgf(ShowUnchangedCVar, TEXT("No such console variable: %s"), *ShowUnchangedCVarName))
85       Записывает в bShowUnchanged значение ShowUnchangedCVar->GetBool()
89   Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
90   Объявляет — const FColor ChangedColor = Colors.Default;
91   Объявляет — const FColor UnchangedColor = Colors.Passive;
93   Объявляет — const FCameraPoseFlags& ChangedFlags = CameraPose.GetChangedFlags();
95   Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ if (bShowUnchanged || ChangedFlags.PropName)\ {\ const FColor& PropColor = ChangedFlags.PropName ? ChangedColor : UnchangedColor;\ Private::DebugDrawCameraPoseField<PropType>(Renderer, TEXT(#PropName), CameraPose.Get##PropName(), PropColor);\ }
101   Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
102   Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
104   Вызывает Renderer.SetTextColor(Colors.Default)
105   Вызывает Renderer.AddText(TEXT("Effective FOV  : %f\n"), CameraPose.GetEffectiveFieldOfView())
106   Вызывает Renderer.AddText(TEXT("Effective Aspect Ratio  : %f\n"), CameraPose.GetSensorAspectRatio())
109 Если (bDrawInExternalRendering && Renderer.IsExternalRendering())
111   Вызывает Renderer.DrawCameraPose(CameraPose, GlobalCameraPoseLineColor)
113   Если (!GlobalCameraPoseLabel.IsEmpty())
115     Объявляет — const FVector3d TextWorldOffset(0, 0, GGameplayCamerasDebugCameraPoseLabelWorldOffset);
116     Объявляет — UFont* LargeFont = GEngine->GetLargeFont();
117     Вызывает Renderer.DrawText( CameraPose.GetLocation() + TextWorldOffset, GlobalCameraPoseLabel, GlobalCameraPoseLineColor, LargeFont)
```

<a id="sym-104881"></a>

## UE::Cameras::FCameraPoseDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseDebugBlock.cpp, строка 126 · function

```
void UE::Cameras::FCameraPoseDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 126–132

```
128 Вызывает FCameraPose::SerializeWithFlags(Ar, CameraPose)
129 Операция — Ar << ShowUnchangedCVarName
130 Операция — Ar << bDrawText
131 Операция — Ar << bDrawInExternalRendering
```

<a id="sym-104882"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseLocationTrailDebugBlock.cpp, строка 13 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraPoseLocationTrailDebugBlock)
```

Границы Ctags · строки 13–17

```
16 Пустое тело функции.
```

<a id="sym-104883"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::FCameraPoseLocationTrailDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseLocationTrailDebugBlock.cpp, строка 19 · function

```
UE::Cameras::FCameraPoseLocationTrailDebugBlock::FCameraPoseLocationTrailDebugBlock(const FCameraNodeEvaluationResult & InResult)
```

AST · строки 19–22

```
21 Записывает в Trail значение InResult.GetCameraPoseLocationTrail()
```

<a id="sym-104884"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseLocationTrailDebugBlock.cpp, строка 24 · function

```
void UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 24–30

```
26 Если (Renderer.IsExternalRendering())
28   Вызывает DrawCameraPoseLocationTrail(Renderer)
```

<a id="sym-104885"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::DrawCameraPoseLocationTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseLocationTrailDebugBlock.cpp, строка 32 · function

```
void UE::Cameras::FCameraPoseLocationTrailDebugBlock::DrawCameraPoseLocationTrail(FCameraDebugRenderer & Renderer) const
```

AST · строки 32–45

```
34 Объявляет — const FLinearColor TrailColor(FColorList::LightBlue);
35 Цикл — for (int32 Index = 1; Index < Trail.Num(); ++Index)
37   Объявляет — const FVector3d& PrevPoint(Trail[Index - 1]);
38   Объявляет — const FVector3d& NextPoint(Trail[Index]);
40   Если (!PrevPoint.IsZero() && FVector3d::Distance(PrevPoint, NextPoint) > UE_SMALL_NUMBER)
42     Вызывает Renderer.DrawLine(PrevPoint, NextPoint, TrailColor, 0.3f)
```

<a id="sym-104886"></a>

## UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraPoseLocationTrailDebugBlock.cpp, строка 47 · function

```
void UE::Cameras::FCameraPoseLocationTrailDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 47–50

```
49 Операция — Ar << Trail
```

<a id="sym-104887"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraRigJointsDebugBlock.cpp, строка 14 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraRigJointsDebugBlock)
```

Границы Ctags · строки 14–18

```
17 Пустое тело функции.
```

<a id="sym-104888"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::FCameraRigJointsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraRigJointsDebugBlock.cpp, строка 20 · function

```
UE::Cameras::FCameraRigJointsDebugBlock::FCameraRigJointsDebugBlock(const FCameraRigJoints & InCameraRigJoints,const FCameraVariableTable & InVariableTable)
```

AST · строки 20–43

```
22 Перебор — for (const FCameraRigJoint& Joint : InCameraRigJoints.GetJoints())
24   Объявляет — FEntry Entry;
25   Записывает в Entry.Location значение Joint.Transform.GetLocation()
26   Записывает в Entry.Rotation значение Joint.Transform.Rotator()
27   Записывает в Entry.VariableID значение Joint.VariableID
29   Ветка препроцессора — #if WITH_EDITORONLY_DATA
30     Объявляет — FCameraVariableDefinition VariableDefinition;
31     Если (InVariableTable.TryGetVariableDefinition(Joint.VariableID, VariableDefinition))
33       Записывает в Entry.VariableName значение VariableDefinition.VariableName
35     Иначе
37       Записывает в Entry.VariableName значение TEXT("<Unknown>")
39     Ветка препроцессора — #else
40       Записывает в Entry.VariableName значение TEXT("<Unknown>")
```

<a id="sym-104889"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraRigJointsDebugBlock.cpp, строка 45 · function

```
void UE::Cameras::FCameraRigJointsDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 45–63

```
47 Вызывает Renderer.AddText(TEXT("%d joints"), Entries.Num())
48 Вызывает Renderer.AddIndent()
50 Перебор — for (const FEntry& Entry : Entries)
52   Вызывает Renderer.AddText( TEXT("location {cam_notice}%s{cam_default}  " "rotation {cam_notice}%s{cam_default}  " "variable {cam_notice2}%s{cam_passive} [%d]{cam_default}"), *Entry.Location.ToString(), *Entry.Rotation.ToString(), *Entry.VariableName, Entry.VariableID.GetValue())
62 Вызывает Renderer.RemoveIndent()
```

<a id="sym-104890"></a>

## UE::Cameras::FCameraRigJointsDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraRigJointsDebugBlock.cpp, строка 65 · function

```
void UE::Cameras::FCameraRigJointsDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 65–68

```
67 Операция — Ar << Entries
```

<a id="sym-104891"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraRigJointsDebugBlock.cpp, строка 70 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraRigJointsDebugBlock::FEntry & Entry)
```

Границы Ctags · строки 70–77

```
72 Операция — Ar << Entry.Location
73 Операция — Ar << Entry.Rotation
74 Операция — Ar << Entry.VariableID
75 Операция — Ar << Entry.VariableName
76 Возвращает Ar
```

<a id="sym-104892"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemDebugRegistry.cpp, строка 13 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraSystemDebugID & InDebugID)
```

Границы Ctags · строки 13–17

```
15 Операция — Ar << InDebugID.Value
16 Возвращает Ar
```

<a id="sym-104893"></a>

## UE::Cameras::FCameraSystemDebugRegistry::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemDebugRegistry.cpp, строка 19 · function

```
FCameraSystemDebugRegistry & UE::Cameras::FCameraSystemDebugRegistry::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FCameraSystemDebugRegistry Instance;
22 Возвращает Instance
```

<a id="sym-104894"></a>

## UE::Cameras::FCameraSystemDebugRegistry::RegisterCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemDebugRegistry.cpp, строка 25 · function

```
FCameraSystemDebugID UE::Cameras::FCameraSystemDebugRegistry::RegisterCameraSystemEvaluator(TSharedRef<FCameraSystemEvaluator> InEvaluator)
```

AST · строки 25–31

```
27 Объявляет — const FString OwnerName = GetNameSafe(InEvaluator->GetOwner());
28 Объявляет — FEntry NewEntry{ InEvaluator, OwnerName };
29 Объявляет — const int32 NewIndex = Entries.Add(NewEntry);
30 Возвращает FCameraSystemDebugID(NewIndex + 1)
```

<a id="sym-104895"></a>

## UE::Cameras::FCameraSystemDebugRegistry::UnregisterCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemDebugRegistry.cpp, строка 33 · function

```
void UE::Cameras::FCameraSystemDebugRegistry::UnregisterCameraSystemEvaluator(FCameraSystemDebugID InDebugID)
```

AST · строки 33–39

```
35 Если (ensure(InDebugID.IsValid() && !InDebugID.IsAny() && !InDebugID.IsAuto()))
37   Вызывает Entries.RemoveAt(InDebugID.Value - 1)
```

<a id="sym-104896"></a>

## UE::Cameras::FCameraSystemDebugRegistry::GetRegisteredCameraSystemEvaluators

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemDebugRegistry.cpp, строка 41 · function

```
void UE::Cameras::FCameraSystemDebugRegistry::GetRegisteredCameraSystemEvaluators(FRegisteredCameraSystems & OutEvaluators) const
```

AST с фрагментами · строки 41–51

```
43 Цикл — for (auto It = Entries.CreateConstIterator(); It; ++It)
45   Объявляет — const FEntry& Entry(*It);
46   Если (TSharedPtr<FCameraSystemEvaluator> Evaluator = Entry.WeakEvaluator.Pin())
48     Вызывает OutEvaluators.Add(Evaluator)
```

<a id="sym-104897"></a>

## UE::Cameras::FCameraSystemDebugRegistry::NumRegisteredCameraSystemEvaluators

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemDebugRegistry.cpp, строка 53 · function

```
int32 UE::Cameras::FCameraSystemDebugRegistry::NumRegisteredCameraSystemEvaluators() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Entries.Num()
```

<a id="sym-104898"></a>

## UE::Cameras::FCameraDebugBlockWriter::FCameraDebugBlockWriter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 66 · function

```
UE::Cameras::FCameraDebugBlockWriter::FCameraDebugBlockWriter(FBufferArchive & InArchive)
```

AST · строки 66–69

```
67 Инициализирует — : Archive(InArchive) , TypeRegistry(FCameraObjectTypeRegistry::Get())
69 Пустое тело функции.
```

<a id="sym-104899"></a>

## UE::Cameras::FCameraDebugBlockWriter::Write

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 71 · function

```
void UE::Cameras::FCameraDebugBlockWriter::Write(FCameraDebugBlock & InRootDebugBlock)
```

AST · строки 71–92

```
73 Вызывает check(Archive.IsSaving())
75 Операция — Archive << TokenBufferStart
76 Операция — Archive << TokenSerializerVersion
78 Записывает в NextBlockIndex значение 0
79 Вызывает BlockIndices.Add(&InRootDebugBlock, NextBlockIndex++)
81 Объявляет — TArray<FCameraDebugBlock*> WriteStack;
82 Вызывает WriteStack.Add(&InRootDebugBlock)
83 Цикл с условием — while (!WriteStack.IsEmpty())
85   Операция — FCameraDebugBlock* CurBlock(WriteStack.Pop())
86   Вызывает WriteImpl(CurBlock, WriteStack)
89 Операция — Archive << TokenBufferEnd
91 Вызывает ensure(BlockIndices.IsEmpty())
```

<a id="sym-104900"></a>

## UE::Cameras::FCameraDebugBlockWriter::WriteImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 96 · function

```
void UE::Cameras::FCameraDebugBlockWriter::WriteImpl(FCameraDebugBlock * InBlock,TArray<FCameraDebugBlock * > & InWriteStack)
```

AST · строки 96–136

```
98 Операция — Archive << TokenBlockStart
100 Объявляет — int32 BlockIndex = BlockIndices.FindChecked(InBlock);
101 Операция — Archive << BlockIndex
102 Вызывает BlockIndices.Remove(InBlock)
107 Объявляет — FCameraObjectTypeID BlockTypeID = InBlock->GetTypeID();
108 Объявляет — const FCameraObjectTypeInfo* BlockTypeInfo = TypeRegistry.GetTypeInfo(BlockTypeID);
109 Вызывает check(BlockTypeInfo)
110 Объявляет — FName BlockTypeName = BlockTypeInfo->TypeName;
111 Операция — Archive << BlockTypeName
113 Вызывает InBlock->Serialize(Archive)
115 Операция — Archive << TokenRelatedIndices
117 Объявляет — TArray<int32> AttachmentIndices;
118 Перебор — for (FCameraDebugBlock* Attachment : InBlock->GetAttachments())
120   Объявляет — int32 AttachmentIndex = BlockIndices.Add(Attachment, NextBlockIndex++);
121   Вызывает AttachmentIndices.Add(AttachmentIndex)
122   Вызывает InWriteStack.Add(Attachment)
124 Операция — Archive << AttachmentIndices
126 Объявляет — TArray<int32> ChildrenIndices;
127 Перебор — for (FCameraDebugBlock* Child : InBlock->GetChildren())
129   Объявляет — int32 ChildIndex = BlockIndices.Add(Child, NextBlockIndex++);
130   Вызывает ChildrenIndices.Add(ChildIndex)
131   Вызывает InWriteStack.Add(Child)
133 Операция — Archive << ChildrenIndices
135 Операция — Archive << TokenBlockEnd
```

<a id="sym-104901"></a>

## UE::Cameras::FCameraDebugBlockReader::FCameraDebugBlockReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 151 · function

```
UE::Cameras::FCameraDebugBlockReader::FCameraDebugBlockReader(FArchive & InArchive,FCameraDebugBlockStorage & InStorage)
```

AST · строки 151–156

```
152 Инициализирует — : Archive(InArchive) , Storage(InStorage) , TypeRegistry(FCameraObjectTypeRegistry::Get())
155 Пустое тело функции.
```

<a id="sym-104902"></a>

## UE::Cameras::FCameraDebugBlockReader::Read

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 158 · function

```
FCameraDebugBlock * UE::Cameras::FCameraDebugBlockReader::Read()
```

AST · строки 158–192

```
160 Вызывает check(Archive.IsLoading())
162 Объявляет — uint8 Token;
164 Операция — Archive << Token
165 Вызывает check(Token == TokenBufferStart)
166 Операция — Archive << Token
167 Вызывает check(Token == TokenSerializerVersion)
169 Объявляет — bool bIsRootBlock = true;
170 Цикл с условием — while (true)
172   Операция — Archive << Token
173   Если (Token == TokenBufferEnd)
175     Выходит из ближайшего цикла или switch — break;
177   Иначе
177     Если (Token == TokenBlockStart)
179       Вызывает ReadImpl()
181     Иначе
183       Вызывает ensure(false)
184       Выходит из ближайшего цикла или switch — break;
188 Вызывает SetupRelatedBlocks()
190 Вызывает ensure(BlocksByIndex.IsValidIndex(0))
191 Возвращает BlocksByIndex[0]
```

<a id="sym-104903"></a>

## UE::Cameras::FCameraDebugBlockReader::ReadImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 196 · function

```
void UE::Cameras::FCameraDebugBlockReader::ReadImpl()
```

AST · строки 196–234

```
198 Объявляет — int32 BlockIndex;
199 Операция — Archive << BlockIndex
201 Объявляет — FName BlockTypeName;
202 Операция — Archive << BlockTypeName
203 Вызывает check(BlockTypeName != NAME_None)
205 Объявляет — FCameraObjectTypeID BlockTypeID = TypeRegistry.FindTypeByName(BlockTypeName);
206 Вызывает check(BlockTypeID.IsValid())
207 Объявляет — const FCameraObjectTypeInfo* BlockTypeInfo = TypeRegistry.GetTypeInfo(BlockTypeID);
208 Вызывает check(BlockTypeInfo)
210 Объявляет — void* NewBlockPtr = Storage.BuildDebugBlockUninitialized(BlockTypeInfo->Sizeof, BlockTypeInfo->Alignof);
211 Вызывает check(NewBlockPtr)
212 Вызывает BlockTypeInfo->Constructor(NewBlockPtr)
216 Объявляет — FCameraDebugBlock* NewBlock = reinterpret_cast<FCameraDebugBlock*>(NewBlockPtr);
218 Вызывает NewBlock->Serialize(Archive)
220 Объявляет — uint8 Token;
222 Операция — Archive << Token
223 Вызывает check(Token == TokenRelatedIndices)
225 Объявляет — FRelatedIndices CurRelatedIndices;
226 Операция — Archive << CurRelatedIndices.AttachmentIndices
227 Операция — Archive << CurRelatedIndices.ChildrenIndices
228 Вызывает RelatedIndices.Add(NewBlock, MoveTemp(CurRelatedIndices))
230 Операция — Archive << Token
231 Вызывает check(Token == TokenBlockEnd)
233 Вызывает BlocksByIndex.Insert(BlockIndex, NewBlock)
```

<a id="sym-104904"></a>

## UE::Cameras::FCameraDebugBlockReader::SetupRelatedBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 236 · function

```
void UE::Cameras::FCameraDebugBlockReader::SetupRelatedBlocks()
```

AST · строки 236–256

```
238 Перебор — for (const TPair<FCameraDebugBlock*, FRelatedIndices>& Pair : RelatedIndices)
240   Объявляет — FCameraDebugBlock* CurBlock = Pair.Key;
242   Перебор — for (uint32 AttachmentIndex : Pair.Value.AttachmentIndices)
244     Вызывает check(BlocksByIndex.IsValidIndex(AttachmentIndex))
245     Объявляет — FCameraDebugBlock* AttachedBlock = BlocksByIndex[AttachmentIndex];
246     Вызывает CurBlock->Attach(AttachedBlock)
249   Перебор — for (uint32 ChildIndex : Pair.Value.ChildrenIndices)
251     Вызывает check(BlocksByIndex.IsValidIndex(ChildIndex))
252     Объявляет — FCameraDebugBlock* ChildBlock = BlocksByIndex[ChildIndex];
253     Вызывает CurBlock->AddChild(ChildBlock)
```

<a id="sym-104905"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 279 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::operator <<(UObject * & Res)
```

Возвращает результат SaveObjectPtrImpl с аргументами Res. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 279–279

```
279 Возвращает SaveObjectPtrImpl(Res)
```

<a id="sym-104906"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 280 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 280–280

```
280 Возвращает SaveObjectPtrImpl(Value.Get())
```

<a id="sym-104907"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 281 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 281–281

```
281 Возвращает SaveObjectPtrImpl(Value.Get())
```

<a id="sym-104908"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 282 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 282–282

```
282 Возвращает SaveObjectPtrImpl(Value.Get())
```

<a id="sym-104909"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 283 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 283–283

```
283 Возвращает SaveObjectPtrImpl(Value.ResolveObject())
```

<a id="sym-104910"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 284 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 284–284

```
284 Возвращает SaveObjectPtrImpl(Value.Get())
```

<a id="sym-104911"></a>

## UE::Cameras::FCameraDebugBlockWriterArchive::SaveObjectPtrImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 288 · function

```
FArchive & UE::Cameras::FCameraDebugBlockWriterArchive::SaveObjectPtrImpl(UObject * Obj)
```

Границы Ctags · строки 288–300

```
290 Если (ensure(IsSaving()))
293   Объявляет — FString ResClassName = Obj ? Obj->GetClass()->GetName() : FString();
294   Операция — *this << ResClassName
296   Объявляет — FObjectKey ResKey(Obj);
297   Операция — *this << ResKey
299 Возвращает *this
```

<a id="sym-104912"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::FCameraDebugBlockReaderArchive

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 307 · function

```
UE::Cameras::FCameraDebugBlockReaderArchive::FCameraDebugBlockReaderArchive(const TArray<uint8> & InBytes)
```

AST · строки 307–309

```
308 Инициализирует — : FMemoryReader(InBytes)
309 Пустое тело функции.
```

<a id="sym-104913"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 312 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::operator <<(UObject * & Res)
```

Возвращает результат LoadObjectPtrImpl с аргументами Res. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–312

```
312 Возвращает LoadObjectPtrImpl(Res)
```

<a id="sym-104914"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 313 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат LoadObjectPtrImpl2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 313–313

```
313 Возвращает LoadObjectPtrImpl2(Value)
```

<a id="sym-104915"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 314 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::operator <<(FObjectPtr & Value)
```

Возвращает результат LoadObjectPtrImpl2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–314

```
314 Возвращает LoadObjectPtrImpl2(Value)
```

<a id="sym-104916"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 315 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат LoadObjectPtrImpl2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–315

```
315 Возвращает LoadObjectPtrImpl2(Value)
```

<a id="sym-104917"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 316 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::operator <<(FSoftObjectPath & Value)
```

Возвращает результат LoadObjectPtrImpl2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–316

```
316 Возвращает LoadObjectPtrImpl2(Value)
```

<a id="sym-104918"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 317 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат LoadObjectPtrImpl2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 317–317

```
317 Возвращает LoadObjectPtrImpl2(Value)
```

<a id="sym-104919"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::LoadObjectPtrImpl2

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 322 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::LoadObjectPtrImpl2(PtrType & Value)
```

Границы Ctags · строки 322–328

```
324 Объявляет — UObject* Res = nullptr;
325 Вызывает LoadObjectPtrImpl(Res)
326 Записывает в Value значение PtrType(Res)
327 Возвращает *this
```

<a id="sym-104920"></a>

## UE::Cameras::FCameraDebugBlockReaderArchive::LoadObjectPtrImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 330 · function

```
FArchive & UE::Cameras::FCameraDebugBlockReaderArchive::LoadObjectPtrImpl(UObject * & Res)
```

Границы Ctags · строки 330–376

```
332 Если (ensure(IsLoading()))
354   Объявляет — FString ResClassName;
355   Операция — *this << ResClassName
357   Объявляет — FObjectKey ResKey;
358   Операция — *this << ResKey
360   Если (UObject* LoadedRes = ResKey.ResolveObjectPtr())
362     Если (ResClassName == LoadedRes->GetClass()->GetName())
364       Записывает в Res значение LoadedRes
367   Иначе
369     Если (ResClassName.IsEmpty())
371       Записывает в Res значение nullptr
375 Возвращает *this
```

<a id="sym-104921"></a>

## UE::Cameras::FCameraSystemTrace::IsTraceEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 385 · function

```
bool UE::Cameras::FCameraSystemTrace::IsTraceEnabled()
```

AST · строки 385–388

```
387 Возвращает GGameplayCamerasDebugTrace || UE_TRACE_CHANNELEXPR_IS_ENABLED(CameraSystemChannel)
```

<a id="sym-104922"></a>

## UE::Cameras::FCameraSystemTrace::TraceEvaluation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 390 · function

```
void UE::Cameras::FCameraSystemTrace::TraceEvaluation(UWorld * InWorld,const FCameraSystemEvaluationResult & InResult,FRootCameraDebugBlock & InRootDebugBlock)
```

AST · строки 390–414

```
392 Если (!IsTraceEnabled())
394   Завершает вызов без значения
397 Объявляет — FCameraDebugBlockWriterArchive BufferArchive;
398 Объявляет — FCameraDebugBlockWriter Writer(BufferArchive);
399 Вызывает Writer.Write(InRootDebugBlock)
402 Операция — UE_TRACE_LOG(CameraSystem, CameraSystemEvaluation, CameraSystemChannel) << CameraSystemEvaluation.Cycle(FPlatformTime::Cycles64()) << CameraSystemEvaluation.RecordingTime(FObjectTrace::GetWorldElapsedTime(InWorld)) << CameraSystemEvaluation.CameraSystemDebugID(InRootDebugBlock.GetDebugID().GetValue()) << CameraSystemEvaluation.EvaluatedLocationX(InResult.CameraPose.GetLocation().X) << CameraSystemEvaluation.EvaluatedLocationY(InResult.CameraPose.GetLocation().Y) << CameraSystemEvaluation.EvaluatedLocationZ(InResult.CameraPose.GetLocation().Z) << CameraSystemEvaluation.EvaluatedRotationYaw(InResult.CameraPose.GetRotation().Yaw) << CameraSystemEvaluation.EvaluatedRotationPitch(InResult.CameraPose.GetRotation().Pitch) << CameraSystemEvaluation.EvaluatedRotationRoll(InResult.CameraPose.GetRotation().Roll) << CameraSystemEvaluation.EvaluatedFieldOfView(InResult.CameraPose.GetEffectiveFieldOfView()) << CameraSystemEvaluation.SerializedBlocks(BufferArchive.GetData(), BufferArchive.Num())
```

<a id="sym-104923"></a>

## UE::Cameras::FCameraSystemTrace::ReadEvaluationTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CameraSystemTrace.cpp, строка 416 · function

```
FCameraDebugBlock * UE::Cameras::FCameraSystemTrace::ReadEvaluationTrace(TArray<uint8> InSerializedBlocks,FCameraDebugBlockStorage & InStorage)
```

AST · строки 416–421

```
418 Объявляет — FCameraDebugBlockReaderArchive MemoryArchive(InSerializedBlocks);
419 Объявляет — FCameraDebugBlockReader Reader(MemoryArchive, InStorage);
420 Возвращает Reader.Read()
```

<a id="sym-104924"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CategoryTitleDebugBlock.cpp, строка 12 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCategoryTitleDebugBlock)
```

Границы Ctags · строки 12–16

```
15 Пустое тело функции.
```

<a id="sym-104925"></a>

## UE::Cameras::FCategoryTitleDebugBlock::FCategoryTitleDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CategoryTitleDebugBlock.cpp, строка 18 · function

```
UE::Cameras::FCategoryTitleDebugBlock::FCategoryTitleDebugBlock(const FString & InCategory,const FString & InTitle)
```

AST · строки 18–22

```
19 Инициализирует — : Category(InCategory) , Title(InTitle)
21 Пустое тело функции.
```

<a id="sym-104926"></a>

## UE::Cameras::FCategoryTitleDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CategoryTitleDebugBlock.cpp, строка 24 · function

```
void UE::Cameras::FCategoryTitleDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 24–44

```
26 Если (Params.IsCategoryActive(Category))
28   Если (!Title.IsEmpty())
30     Вызывает Renderer.AddText(TEXT("{cam_title}%s{cam_default}\n"), *Title)
33 Иначе
35   Если (bSkipAttachedBlocksIfInactive)
37     Вызывает Renderer.SkipAttachedBlocks()
39   Если (bSkipChildrenBlocksIfInactive)
41     Вызывает Renderer.SkipChildrenBlocks()
```

<a id="sym-104927"></a>

## UE::Cameras::FCategoryTitleDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/CategoryTitleDebugBlock.cpp, строка 46 · function

```
void UE::Cameras::FCategoryTitleDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 46–53

```
48 Операция — Ar << Category
49 Операция — Ar << Title
51 Операция — Ar << bSkipAttachedBlocksIfInactive
52 Операция — Ar << bSkipChildrenBlocksIfInactive
```

<a id="sym-104928"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 17 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FContextDataTableDebugBlock)
```

Границы Ctags · строки 17–21

```
20 Пустое тело функции.
```

<a id="sym-104929"></a>

## UE::Cameras::FContextDataTableDebugBlock::FContextDataTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 23 · function

```
UE::Cameras::FContextDataTableDebugBlock::FContextDataTableDebugBlock(const FCameraContextDataTable & InContextDataTable)
```

Передаёт управление Initialize с аргументами InContextDataTable. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Initialize(InContextDataTable)
```

<a id="sym-104930"></a>

## UE::Cameras::FContextDataTableDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 28 · function

```
void UE::Cameras::FContextDataTableDebugBlock::Initialize(const FCameraContextDataTable & InContextDataTable)
```

AST · строки 28–56

```
30 Перебор — for (const FCameraContextDataTable::FEntry& Entry : InContextDataTable.Entries)
32   Объявляет — FString EntryName;
33   Ветка препроцессора — #if WITH_EDITORONLY_DATA
34     Записывает в EntryName значение Entry.DebugName
37   Объявляет — FName EntryTypeName;
38   Если (Entry.TypeObject)
40     Записывает в EntryTypeName значение Entry.TypeObject->GetFName()
43   Объявляет — const uint8* EntryData = InContextDataTable.Memory + Entry.Offset;
44   Объявляет — FString EntryValueStr = GetDebugValueString(Entry.Type, Entry.ContainerType, Entry.TypeObject, EntryData);
46   Объявляет — FEntryDebugInfo EntryDebugInfo{ Entry.ID.GetValue(), EntryName, EntryTypeName, EntryValueStr};
47   Записывает в EntryDebugInfo.bWritten значение EnumHasAnyFlags(Entry.Flags, FCameraContextDataTable::EEntryFlags::Written)
48   Записывает в EntryDebugInfo.bWrittenThisFrame значение EnumHasAnyFlags(Entry.Flags, FCameraContextDataTable::EEntryFlags::WrittenThisFrame)
49   Вызывает Entries.Add(EntryDebugInfo)
52 Вызывает Entries.StableSort([](const FEntryDebugInfo& A, const FEntryDebugInfo& B) -> bool { return A.Name.Compare(B.Name) < 0; })
```

<a id="sym-104931"></a>

## UE::Cameras::FContextDataTableDebugBlock::Initialize::__anonbed4b9a10102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 53 · function

```
bool UE::Cameras::FContextDataTableDebugBlock::Initialize::__anonbed4b9a10102(const FEntryDebugInfo& A, const FEntryDebugInfo& B)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает A.Name.Compare(B.Name) < 0
```

<a id="sym-104932"></a>

## UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 58 · function

```
FString UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,const uint8 * DataPtr)
```

AST · строки 58–80

```
64 Если (DataContainerType == ECameraContextDataContainerType::None)
66   Возвращает GetDebugValueString(DataType, DataTypeObject, DataPtr)
68 Иначе
68   Если (DataContainerType == ECameraContextDataContainerType::Array)
70     Объявляет — FString ArrayStr;
71     Объявляет — FCameraContextDataTable::FArrayEntryHelper Helper(DataType, DataTypeObject, const_cast<uint8*>(DataPtr));
72     Цикл — for (int32 Index = 0; Index < Helper.Num(); ++Index)
74       Объявляет — const uint8* ElementPtr = Helper.GetRawPtr(Index);
75       Обновляет ArrayStr операцией += с FString::Printf(TEXT("[%d] %s\n"), Index, *GetDebugValueString(DataType, DataTypeObject, ElementPtr))
77     Возвращает ArrayStr
79 Возвращает FString()
```

<a id="sym-104933"></a>

## UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 82 · function

```
FString UE::Cameras::FContextDataTableDebugBlock::GetDebugValueString(ECameraContextDataType DataType,const UObject * DataTypeObject,const uint8 * DataPtr)
```

AST · строки 82–120

```
87 Объявляет — FString EntryValueStr;
88 Выбор ветви — switch (DataType)
90   Ветка ECameraContextDataType::Name
91     Записывает в EntryValueStr значение reinterpret_cast<const FName*>(DataPtr)->ToString()
92     Выходит из ближайшего цикла или switch — break;
93   Ветка ECameraContextDataType::String
94     Записывает в EntryValueStr значение *reinterpret_cast<const FString*>(DataPtr)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка ECameraContextDataType::Enum
98     Объявляет — const UEnum* EnumType = CastChecked<const UEnum>(DataTypeObject);
99     Записывает в EntryValueStr значение EnumType->GetNameStringByValue((int64)*reinterpret_cast<const uint8*>(DataPtr))
101     Выходит из ближайшего цикла или switch — break;
102   Ветка ECameraContextDataType::Struct
104     Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(DataTypeObject);
105     Объявляет — const int32 ExportFlags = PPF_Delimited | PPF_IncludeTransient | PPF_ExternalEditor;
106     Вызывает StructType->ExportText(EntryValueStr, DataPtr, nullptr, nullptr, ExportFlags, nullptr)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка ECameraContextDataType::Object
110     Записывает в EntryValueStr значение reinterpret_cast<const TObjectPtr<UObject>*>(DataPtr)->GetPathName()
111     Выходит из ближайшего цикла или switch — break;
112   Ветка ECameraContextDataType::Class
113     Записывает в EntryValueStr значение reinterpret_cast<const TObjectPtr<UClass>*>(DataPtr)->GetPathName()
114     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает ensure(false)
117     Выходит из ближайшего цикла или switch — break;
119 Возвращает EntryValueStr
```

<a id="sym-104934"></a>

## UE::Cameras::FContextDataTableDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 122 · function

```
void UE::Cameras::FContextDataTableDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 122–179

```
124 Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
126 Ветка препроцессора — #if WITH_EDITORONLY_DATA
127   Объявляет — bool bShowDataIDs = false;
128   Если (!ShowDataIDsCVarName.IsEmpty())
130     Объявляет — IConsoleVariable* ShowDataIDsCVar = IConsoleManager::Get().FindConsoleVariable(*ShowDataIDsCVarName, false);
131     Если (ensureMsgf(ShowDataIDsCVar, TEXT("No such console variable: %s"), *ShowDataIDsCVarName))
133       Записывает в bShowDataIDs значение ShowDataIDsCVar->GetBool()
138 Перебор — for (const FEntryDebugInfo& Entry : Entries)
140   Ветка препроцессора — #if WITH_EDITORONLY_DATA
141     Если (bShowDataIDs)
143       Вызывает Renderer.AddText(TEXT("{cam_passive}[%d]{cam_default} "), Entry.ID)
146     Если (!Entry.Name.IsEmpty())
148       Вызывает Renderer.AddText(TEXT("%s [%s] "), *Entry.Name, *Entry.TypeName.ToString())
150     Иначе
152       Вызывает Renderer.AddText(TEXT("<no name data> [%s] "), *Entry.TypeName.ToString())
154     Ветка препроцессора — #else
155       Вызывает Renderer.AddText(TEXT("[%d] <no name data> : "), Entry.ID)
158   Если (Entry.bWritten)
160     Если (Entry.bWrittenThisFrame)
162       Вызывает Renderer.AddText(TEXT(" {cam_passive}[WrittenThisFrame]"))
164     Вызывает Renderer.NewLine()
166     Вызывает Renderer.AddIndent()
168     Вызывает Renderer.AddText(Entry.Value)
170     Вызывает Renderer.RemoveIndent()
172   Иначе
174     Вызывает Renderer.AddText("{cam_warning}[Uninitialized]\n")
177   Вызывает Renderer.SetTextColor(Colors.Default)
```

<a id="sym-104935"></a>

## UE::Cameras::FContextDataTableDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 181 · function

```
void UE::Cameras::FContextDataTableDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 181–185

```
183 Операция — Ar << Entries
184 Операция — Ar << ShowDataIDsCVarName
```

<a id="sym-104936"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ContextDataTableDebugBlock.cpp, строка 187 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FContextDataTableDebugBlock::FEntryDebugInfo & EntryDebugInfo)
```

Границы Ctags · строки 187–195

```
189 Операция — Ar << EntryDebugInfo.Name
190 Операция — Ar << EntryDebugInfo.TypeName
191 Операция — Ar << EntryDebugInfo.Value
192 Операция — Ar << EntryDebugInfo.bWritten
193 Операция — Ar << EntryDebugInfo.bWrittenThisFrame
194 Возвращает Ar
```

<a id="sym-104937"></a>

## UE::Cameras::FDebugTextDrawCommand::Execute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 15 · function

```
void UE::Cameras::FDebugTextDrawCommand::Execute(FCanvas * Canvas,const FColor & DrawColor,const UFont * Font,FVector2f & InOutDrawPosition) const
```

AST · строки 15–26

```
18 Объявляет — const FText Text(FText::FromStringView(TextView));
20 Объявляет — FCanvasTextItem TextItem(FVector2D(InOutDrawPosition), Text, Font, DrawColor);
21 Записывает в TextItem.BlendMode значение SE_BLEND_Translucent
22 Вызывает Canvas->DrawItem(TextItem)
24 Объявляет — const float TextWidth = FDebugTextRenderer::GetStringViewSize(Font, TextView);
25 Обновляет InOutDrawPosition.X операцией += с TextWidth
```

<a id="sym-104938"></a>

## UE::Cameras::FDebugTextNewLineCommand::Execute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 28 · function

```
void UE::Cameras::FDebugTextNewLineCommand::Execute(FVector2f & InOutDrawPosition) const
```

AST · строки 28–32

```
30 Записывает в InOutDrawPosition.X значение LeftMargin
31 Обновляет InOutDrawPosition.Y операцией += с LineSpacing
```

<a id="sym-104939"></a>

## UE::Cameras::FDebugTextSetColorCommand::Execute

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 34 · function

```
void UE::Cameras::FDebugTextSetColorCommand::Execute(FColor * OutDrawColor) const
```

AST · строки 34–37

```
36 Записывает в *OutDrawColor значение DrawColor
```

<a id="sym-104940"></a>

## UE::Cameras::FDebugTextRenderer::FDebugTextRenderer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 39 · function

```
UE::Cameras::FDebugTextRenderer::FDebugTextRenderer(FCanvas * InCanvas,const FColor & InDrawColor,const UFont * InFont)
```

AST · строки 39–46

```
40 Инициализирует — : Canvas(InCanvas) , DrawColor(InDrawColor) , Font(InFont)
44 Записывает в LineSpacing значение InFont->GetMaxCharHeight()
45 Записывает в LeftMargin значение 0
```

<a id="sym-104941"></a>

## UE::Cameras::FDebugTextRenderer::RenderText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 48 · function

```
void UE::Cameras::FDebugTextRenderer::RenderText(float StartingDrawY,const TStringView<TCHAR> TextView)
```

AST · строки 48–51

```
50 Вызывает RenderText(FVector2f(LeftMargin, StartingDrawY), TextView)
```

<a id="sym-104942"></a>

## UE::Cameras::FDebugTextRenderer::RenderText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 53 · function

```
void UE::Cameras::FDebugTextRenderer::RenderText(FVector2f StartingDrawPosition,const TStringView<TCHAR> TextView)
```

AST · строки 53–60

```
55 Объявляет — FDebugTextCommandArray Commands;
56 Вызывает ParseText(TextView, Commands)
58 Записывает в NextDrawPosition значение StartingDrawPosition
59 Вызывает ExecuteCommands(Commands)
```

<a id="sym-104943"></a>

## UE::Cameras::FDebugTextRenderer::ParseText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 62 · function

```
void UE::Cameras::FDebugTextRenderer::ParseText(const TStringView<TCHAR> TextView,FDebugTextCommandArray & OutCommands)
```

AST · строки 62–132

```
64 Объявляет — const TCHAR* const Begin = TextView.GetData();
65 Объявляет — const TCHAR* const End = Begin + TextView.Len();
67 Объявляет — const TCHAR* RangeStart = TextView.GetData();
68 Объявляет — const TCHAR* RangeCur = RangeStart;
71 Объявляет — bool bIsInToken = false;
72 Цикл с условием — while (true)
74   Объявляет — const bool bIsEOF = (RangeCur == End || *RangeCur == '\0');
75   Объявляет — const bool bIsNL = !bIsEOF && (*RangeCur == '\n');
76   Если (!bIsInToken)
81     Если (bIsEOF || bIsNL)
84       Объявляет — const bool bAddNewLine = bIsNL || (bIsEOF && bEndWithNewLine);
85       Вызывает AddDrawCommand(RangeStart, RangeCur, bAddNewLine, OutCommands)
86       Если (bIsEOF)
88         Выходит из ближайшего цикла или switch — break;
90       Иначе
92         Операция — ++RangeCur
93         Записывает в RangeStart значение RangeCur
96     Иначе
96       Если (*RangeCur == '{')
99         Вызывает AddDrawCommand(RangeStart, RangeCur, false, OutCommands)
100         Операция — ++RangeCur
101         Записывает в RangeStart значение RangeCur
102         Записывает в bIsInToken значение true
104       Иначе
106         Операция — ++RangeCur
109   Иначе
111     Если (*RangeCur == '}')
114       Вызывает AddTokenCommand(RangeStart, RangeCur, OutCommands)
115       Операция — ++RangeCur
116       Записывает в RangeStart значение RangeCur
117       Записывает в bIsInToken значение false
119     Иначе
119       Если (bIsEOF || bIsNL)
122         Объявляет — const bool bAddNewLine = bIsNL || (bIsEOF && bEndWithNewLine);
123         Вызывает AddDrawCommand(RangeStart, RangeCur, bAddNewLine, OutCommands)
124         Выходит из ближайшего цикла или switch — break;
126       Иначе
128         Операция — ++RangeCur
```

<a id="sym-104944"></a>

## UE::Cameras::FDebugTextRenderer::ExecuteCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 134 · function

```
void UE::Cameras::FDebugTextRenderer::ExecuteCommands(FDebugTextCommandArray & Commands)
```

AST · строки 134–159

```
136 Объявляет — FColor OriginalDrawColor = DrawColor;
138 Перебор — for (FDebugTextCommand& Command : Commands)
140   Выбор ветви — switch (Command.GetIndex())
142     Ветка FDebugTextCommand::IndexOfType<FDebugTextDrawCommand>()
143       Вызывает Command.Get<FDebugTextDrawCommand>().Execute(Canvas, DrawColor, Font, NextDrawPosition)
144       Вызывает UpdateRightMargin()
145       Выходит из ближайшего цикла или switch — break;
146     Ветка FDebugTextCommand::IndexOfType<FDebugTextNewLineCommand>()
147       Вызывает Command.Get<FDebugTextNewLineCommand>().Execute(NextDrawPosition)
148       Выходит из ближайшего цикла или switch — break;
149     Ветка FDebugTextCommand::IndexOfType<FDebugTextSetColorCommand>()
150       Вызывает Command.Get<FDebugTextSetColorCommand>().Execute(&DrawColor)
151       Выходит из ближайшего цикла или switch — break;
152     Ветка default
153       Вызывает ensureMsgf(false, TEXT("Unsupported command type!"))
154       Выходит из ближайшего цикла или switch — break;
158 Записывает в DrawColor значение OriginalDrawColor
```

<a id="sym-104945"></a>

## UE::Cameras::FDebugTextRenderer::UpdateRightMargin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 161 · function

```
void UE::Cameras::FDebugTextRenderer::UpdateRightMargin()
```

AST · строки 161–164

```
163 Записывает в RightMargin значение FMath::Max(RightMargin, NextDrawPosition.X)
```

<a id="sym-104946"></a>

## UE::Cameras::FDebugTextRenderer::ExecuteCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 166 · function

```
void UE::Cameras::FDebugTextRenderer::ExecuteCommands(float StartingDrawY,FDebugTextCommandArray & Commands)
```

AST · строки 166–169

```
168 Вызывает ExecuteCommands(FVector2f(LeftMargin, StartingDrawY), Commands)
```

<a id="sym-104947"></a>

## UE::Cameras::FDebugTextRenderer::ExecuteCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 171 · function

```
void UE::Cameras::FDebugTextRenderer::ExecuteCommands(FVector2f StartingDrawPosition,FDebugTextCommandArray & Commands)
```

AST · строки 171–175

```
173 Записывает в NextDrawPosition значение StartingDrawPosition
174 Вызывает ExecuteCommands(Commands)
```

<a id="sym-104948"></a>

## UE::Cameras::FDebugTextRenderer::AddDrawCommand

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 177 · function

```
void UE::Cameras::FDebugTextRenderer::AddDrawCommand(const TCHAR * RangeStart,const TCHAR * RangeEnd,bool bNewLine,FDebugTextCommandArray & OutCommands)
```

AST · строки 177–190

```
179 Объявляет — TStringView<TCHAR> CmdTextView(RangeStart, RangeEnd - RangeStart);
180 Если (!CmdTextView.IsEmpty())
182   Вызывает OutCommands.Emplace(TInPlaceType<FDebugTextDrawCommand>(), FDebugTextDrawCommand{ CmdTextView })
186 Если (bNewLine)
188   Вызывает OutCommands.Emplace(TInPlaceType<FDebugTextNewLineCommand>(), FDebugTextNewLineCommand{ LineSpacing, LeftMargin })
```

<a id="sym-104949"></a>

## UE::Cameras::FDebugTextRenderer::AddTokenCommand

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 192 · function

```
void UE::Cameras::FDebugTextRenderer::AddTokenCommand(const TCHAR * RangeStart,const TCHAR * RangeEnd,FDebugTextCommandArray & OutCommands)
```

AST · строки 192–198

```
194 Объявляет — TStringView<TCHAR> TokenView(RangeStart, RangeEnd - RangeStart);
196 Объявляет — FColor NewDrawColor = InterpretColor(FString(TokenView));
197 Вызывает OutCommands.Emplace(TInPlaceType<FDebugTextSetColorCommand>(), FDebugTextSetColorCommand{ NewDrawColor })
```

<a id="sym-104950"></a>

## UE::Cameras::FDebugTextRenderer::InterpretColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 200 · function

```
FColor UE::Cameras::FDebugTextRenderer::InterpretColor(const FString & ColorName)
```

AST · строки 200–219

```
202 Объявляет — TOptional<FColor> CameraDebugColor = FCameraDebugColors::GetFColorByName(ColorName);
203 Если (CameraDebugColor.IsSet())
205   Возвращает CameraDebugColor.GetValue()
208 Объявляет — const bool bIsColorName = GColorList.IsValidColorName(*ColorName);
209 Если (bIsColorName)
211   Возвращает GColorList.GetFColorByName(*ColorName)
213 Иначе
215   Объявляет — FColor OutColor;
216   Вызывает OutColor.InitFromString(ColorName)
217   Возвращает OutColor
```

<a id="sym-104951"></a>

## UE::Cameras::FDebugTextRenderer::GetStringViewSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/DebugTextRenderer.cpp, строка 221 · function

```
float UE::Cameras::FDebugTextRenderer::GetStringViewSize(const UFont * Font,TStringView<TCHAR> TextView)
```

AST · строки 221–241

```
223 Объявляет — float TotalWidth = 0.0f;
224 Объявляет — TCHAR PrevChar = '\0';
225 Перебор — for (TCHAR Char : TextView)
227   Объявляет — float TmpWidth, TmpHeight;
228   Вызывает Font->GetCharSize(Char, TmpWidth, TmpHeight)
230   Объявляет — int8 CharKerning = 0;
231   Если (PrevChar != '\0')
233     Записывает в CharKerning значение Font->GetCharKerning(PrevChar, Char)
236   Обновляет TotalWidth операцией += с TmpWidth + CharKerning
237   Записывает в PrevChar значение Char
240 Возвращает FMath::CeilToInt(TotalWidth)
```

<a id="sym-104952"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PlayerControllersDebugBlock.cpp, строка 18 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FPlayerControllersDebugBlock)
```

Границы Ctags · строки 18–22

```
21 Пустое тело функции.
```

<a id="sym-104953"></a>

## UE::Cameras::FPlayerControllersDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PlayerControllersDebugBlock.cpp, строка 24 · function

```
void UE::Cameras::FPlayerControllersDebugBlock::Initialize(UWorld * World)
```

AST · строки 24–85

```
26 Если (!World)
28   Завершает вызов без значения
31 Записывает в bHadValidWorld значение true
33 Цикл — for (auto It = World->GetPlayerControllerIterator(); It; ++It)
35   Объявляет — APlayerController* PlayerController = It->Get();
36   Если (!PlayerController)
38     Переходит к следующей итерации — continue;
40   Если (!PlayerController->IsLocalPlayerController())
42     Переходит к следующей итерации — continue;
45   Объявляет — APlayerCameraManager* CameraManager = PlayerController->PlayerCameraManager;
46   Если (!CameraManager)
48     Переходит к следующей итерации — continue;
51   Объявляет — AActor* ActiveViewTarget = CameraManager->GetViewTarget();
52   Объявляет — const FMinimalViewInfo& ViewTargetPOV = CameraManager->GetCameraCacheView();
54   Объявляет — FPlayerControllerDebugInfo PlayerControllerInfo;
55   Записывает в PlayerControllerInfo.PlayerControllerName значение *GetNameSafe(PlayerController)
56   Записывает в PlayerControllerInfo.CameraManagerName значение *GetNameSafe(CameraManager)
58   Объявляет — int32 ViewportSizeX = 0, ViewportSizeY = 0;
59   Вызывает PlayerController->GetViewportSize(ViewportSizeX, ViewportSizeY)
60   Записывает в PlayerControllerInfo.ViewportSize значение FIntPoint(ViewportSizeX, ViewportSizeY)
62   Записывает в PlayerControllerInfo.bHasDefaultAspectRatioAxisConstraint значение false
63   Если (const ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer())
65     Записывает в PlayerControllerInfo.LocalPlayerName значение LocalPlayer->GetName()
66     Записывает в PlayerControllerInfo.DefaultAspectRatioAxisConstraint значение LocalPlayer->AspectRatioAxisConstraint
67     Записывает в PlayerControllerInfo.bHasDefaultAspectRatioAxisConstraint значение true
70   Записывает в PlayerControllerInfo.ViewTargetName значение *GetNameSafe(ActiveViewTarget)
71   Записывает в PlayerControllerInfo.ViewTargetLocation значение ViewTargetPOV.Location
72   Записывает в PlayerControllerInfo.ViewTargetRotation значение ViewTargetPOV.Rotation
73   Записывает в PlayerControllerInfo.ViewTargetFOV значение ViewTargetPOV.FOV
74   Записывает в PlayerControllerInfo.ViewTargetAspectRatio значение ViewTargetPOV.AspectRatio
75   Записывает в PlayerControllerInfo.bViewTargetConstrainAspectRatio значение ViewTargetPOV.bConstrainAspectRatio
76   Записывает в PlayerControllerInfo.bViewTargetOverrideAspectRatioAxisConstraint значение false
77   Если (ViewTargetPOV.AspectRatioAxisConstraint.IsSet())
79     Записывает в PlayerControllerInfo.ViewTargetAspectRatioAxisConstraint значение ViewTargetPOV.AspectRatioAxisConstraint.GetValue()
80     Записывает в PlayerControllerInfo.bViewTargetOverrideAspectRatioAxisConstraint значение true
83   Вызывает PlayerControllers.Add(PlayerControllerInfo)
```

<a id="sym-104954"></a>

## UE::Cameras::FPlayerControllersDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PlayerControllersDebugBlock.cpp, строка 87 · function

```
void UE::Cameras::FPlayerControllersDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 87–142

```
89 Вызывает Renderer.AddText("{cam_title}Player Controllers:{cam_default}")
90 Вызывает Renderer.AddIndent()
92 Вызывает Renderer.AddText(TEXT("%d active local player controller(s)\n"), PlayerControllers.Num())
93 Если (bHadValidWorld)
95   Перебор — for (FPlayerControllerDebugInfo& PlayerController : PlayerControllers)
97     Вызывает Renderer.AddText(TEXT("- {cam_notice}%s{cam_default}"), *PlayerController.PlayerControllerName)
98     Вызывает Renderer.AddIndent()
100     Объявляет — const FIntPoint ViewportSize = PlayerController.ViewportSize;
101     Объявляет — const double AspectRatio = (ViewportSize.Y != 0 ? (double)ViewportSize.X / (double)ViewportSize.Y : 0.f);
102     Вызывает Renderer.AddText(TEXT("Local player: {cam_notice}%s{cam_default}\n"), *PlayerController.LocalPlayerName)
103     Вызывает Renderer.AddText(TEXT("Camera manager: {cam_notice}%s{cam_default}\n"), *PlayerController.CameraManagerName)
104     Вызывает Renderer.AddText(TEXT("Viewport: {cam_notice}%d x %d{cam_default} (aspect ratio %.3f)\n"), ViewportSize.X, ViewportSize.Y, AspectRatio)
105     Если (PlayerController.bHasDefaultAspectRatioAxisConstraint)
107       Вызывает Renderer.AddText(TEXT("DefaultAspectRatioAxisConstraint: {cam_notice}%s{cam_default}\n"), *ToDebugString(PlayerController.DefaultAspectRatioAxisConstraint))
109     Иначе
111       Вызывает Renderer.AddText(TEXT("DefaultAspectRatioAxisConstraint: <no local player>\n"))
114     Вызывает Renderer.AddText(TEXT("View target: {cam_notice}%s{cam_default}"), *PlayerController.ViewTargetName)
115     Вызывает Renderer.AddIndent()
117     Вызывает Renderer.AddText(TEXT("Location: %s\n"), *ToDebugString(PlayerController.ViewTargetLocation))
118     Вызывает Renderer.AddText(TEXT("Rotation: %s\n"), *ToDebugString(PlayerController.ViewTargetRotation))
119     Вызывает Renderer.AddText(TEXT("FOV: %s\n"), *ToDebugString(PlayerController.ViewTargetFOV))
120     Вызывает Renderer.AddText(TEXT("AspectRatio: %s\n"), *ToDebugString(PlayerController.ViewTargetAspectRatio))
121     Вызывает Renderer.AddText(TEXT("ConstrainAspectRatio: %s\n"), *ToDebugString(PlayerController.bViewTargetConstrainAspectRatio))
122     Если (PlayerController.bViewTargetOverrideAspectRatioAxisConstraint)
124       Вызывает Renderer.AddText(TEXT("AspectRatioAxisConstraint: %s\n"), *ToDebugString(PlayerController.ViewTargetAspectRatioAxisConstraint))
126     Иначе
128       Вызывает Renderer.AddText(TEXT("AspectRatioAxisConstraint: <no override>\n"))
131     Вызывает Renderer.RemoveIndent()
133     Вызывает Renderer.RemoveIndent()
136 Иначе
138   Вызывает Renderer.AddText(TEXT("<invalid world>"))
141 Вызывает Renderer.RemoveIndent()
```

<a id="sym-104955"></a>

## UE::Cameras::FPlayerControllersDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PlayerControllersDebugBlock.cpp, строка 144 · function

```
void UE::Cameras::FPlayerControllersDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 144–148

```
146 Операция — Ar << PlayerControllers
147 Операция — Ar << bHadValidWorld
```

<a id="sym-104956"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PlayerControllersDebugBlock.cpp, строка 150 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FPlayerControllersDebugBlock::FPlayerControllerDebugInfo & PlayerControllerInfo)
```

Границы Ctags · строки 150–165

```
152 Операция — Ar << PlayerControllerInfo.PlayerControllerName
153 Операция — Ar << PlayerControllerInfo.CameraManagerName
154 Операция — Ar << PlayerControllerInfo.ViewTargetName
155 Операция — Ar << PlayerControllerInfo.LocalPlayerName
156 Операция — Ar << PlayerControllerInfo.ViewportSize
157 Операция — Ar << PlayerControllerInfo.DefaultAspectRatioAxisConstraint
158 Операция — Ar << PlayerControllerInfo.ViewTargetLocation
159 Операция — Ar << PlayerControllerInfo.ViewTargetRotation
160 Операция — Ar << PlayerControllerInfo.ViewTargetFOV
161 Операция — Ar << PlayerControllerInfo.ViewTargetAspectRatio
162 Операция — Ar << PlayerControllerInfo.ViewTargetAspectRatioAxisConstraint
163 Операция — Ar << PlayerControllerInfo.bViewTargetConstrainAspectRatio
164 Возвращает Ar
```

<a id="sym-104957"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PostProcessSettingsDebugBlock.cpp, строка 21 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FPostProcessSettingsDebugBlock)
```

Границы Ctags · строки 21–25

```
24 Пустое тело функции.
```

<a id="sym-104958"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::FPostProcessSettingsDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PostProcessSettingsDebugBlock.cpp, строка 27 · function

```
UE::Cameras::FPostProcessSettingsDebugBlock::FPostProcessSettingsDebugBlock(const FPostProcessSettingsCollection & InPostProcessSettings)
```

AST · строки 27–30

```
28 Инициализирует — : PostProcessSettings(InPostProcessSettings)
29 Пустое тело функции.
```

<a id="sym-104959"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PostProcessSettingsDebugBlock.cpp, строка 32 · function

```
void UE::Cameras::FPostProcessSettingsDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST с фрагментами · строки 32–342

```
34 Объявляет — const FPostProcessSettings& PPS = PostProcessSettings.Get();
36 Операция — #define UE_DRAW_PP(Name)\ if (PPS.bOverride_##Name)\ {\ Renderer.AddText(TEXT("%s  : %s\n"), TEXT(#Name), *ToDebugString(PPS.Name));\ }
42 Операция — #define UE_DRAW_PP_NAME(Name)\ if (PPS.bOverride_##Name)\ {\ Renderer.AddText(TEXT("%s  : %s\n"), TEXT(#Name), *PPS.Name->GetName());\ }
49 Вызывает UE_DRAW_PP(TemperatureType)
50 Вызывает UE_DRAW_PP(WhiteTemp)
51 Вызывает UE_DRAW_PP(WhiteTint)
53 Вызывает UE_DRAW_PP(ColorSaturation)
54 Вызывает UE_DRAW_PP(ColorContrast)
55 Вызывает UE_DRAW_PP(ColorGamma)
56 Вызывает UE_DRAW_PP(ColorGain)
57 Вызывает UE_DRAW_PP(ColorOffset)
59 Вызывает UE_DRAW_PP(ColorSaturationShadows)
60 Вызывает UE_DRAW_PP(ColorContrastShadows)
61 Вызывает UE_DRAW_PP(ColorGammaShadows)
62 Вызывает UE_DRAW_PP(ColorGainShadows)
63 Вызывает UE_DRAW_PP(ColorOffsetShadows)
65 Вызывает UE_DRAW_PP(ColorSaturationMidtones)
66 Вызывает UE_DRAW_PP(ColorContrastMidtones)
67 Вызывает UE_DRAW_PP(ColorGammaMidtones)
68 Вызывает UE_DRAW_PP(ColorGainMidtones)
69 Вызывает UE_DRAW_PP(ColorOffsetMidtones)
71 Вызывает UE_DRAW_PP(ColorSaturationHighlights)
72 Вызывает UE_DRAW_PP(ColorContrastHighlights)
73 Вызывает UE_DRAW_PP(ColorGammaHighlights)
74 Вызывает UE_DRAW_PP(ColorGainHighlights)
75 Вызывает UE_DRAW_PP(ColorOffsetHighlights)
77 Вызывает UE_DRAW_PP(ColorCorrectionShadowsMax)
78 Вызывает UE_DRAW_PP(ColorCorrectionHighlightsMin)
79 Вызывает UE_DRAW_PP(ColorCorrectionHighlightsMax)
81 Вызывает UE_DRAW_PP(BlueCorrection)
82 Вызывает UE_DRAW_PP(ExpandGamut)
83 Вызывает UE_DRAW_PP(ToneCurveAmount)
85 Вызывает UE_DRAW_PP(FilmSlope)
86 Вызывает UE_DRAW_PP(FilmToe)
87 Вызывает UE_DRAW_PP(FilmShoulder)
88 Вызывает UE_DRAW_PP(FilmBlackClip)
89 Вызывает UE_DRAW_PP(FilmWhiteClip)
91 Вызывает UE_DRAW_PP(SceneColorTint)
92 Вызывает UE_DRAW_PP(SceneFringeIntensity)
93 Вызывает UE_DRAW_PP(ChromaticAberrationStartOffset)
94 Вызывает UE_DRAW_PP(BloomIntensity)
95 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
96   Вызывает UE_DRAW_PP(BloomGaussianIntensity)
98 Вызывает UE_DRAW_PP(BloomThreshold)
99 Вызывает UE_DRAW_PP(Bloom1Tint)
100 Вызывает UE_DRAW_PP(BloomSizeScale)
101 Вызывает UE_DRAW_PP(Bloom1Size)
102 Вызывает UE_DRAW_PP(Bloom2Tint)
103 Вызывает UE_DRAW_PP(Bloom2Size)
104 Вызывает UE_DRAW_PP(Bloom3Tint)
105 Вызывает UE_DRAW_PP(Bloom3Size)
106 Вызывает UE_DRAW_PP(Bloom4Tint)
107 Вызывает UE_DRAW_PP(Bloom4Size)
108 Вызывает UE_DRAW_PP(Bloom5Tint)
109 Вызывает UE_DRAW_PP(Bloom5Size)
110 Вызывает UE_DRAW_PP(Bloom6Tint)
111 Вызывает UE_DRAW_PP(Bloom6Size)
112 Вызывает UE_DRAW_PP(BloomDirtMaskIntensity)
113 Вызывает UE_DRAW_PP(BloomDirtMaskTint)
114 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
115   Вызывает UE_DRAW_PP(BloomConvolutionIntensity)
117 Вызывает UE_DRAW_PP(BloomConvolutionScatterDispersion)
118 Вызывает UE_DRAW_PP(BloomConvolutionSize)
119 Вызывает UE_DRAW_PP(BloomConvolutionCenterUV)
120 Вызывает UE_DRAW_PP(BloomConvolutionPreFilterMin)
121 Вызывает UE_DRAW_PP(BloomConvolutionPreFilterMax)
122 Вызывает UE_DRAW_PP(BloomConvolutionPreFilterMult)
123 Вызывает UE_DRAW_PP(AmbientCubemapIntensity)
124 Вызывает UE_DRAW_PP(AmbientCubemapTint)
125 Вызывает UE_DRAW_PP(CameraShutterSpeed)
126 Вызывает UE_DRAW_PP(CameraISO)
127 Вызывает UE_DRAW_PP(AutoExposureLowPercent)
128 Вызывает UE_DRAW_PP(AutoExposureHighPercent)
129 Вызывает UE_DRAW_PP(AutoExposureMinBrightness)
130 Вызывает UE_DRAW_PP(AutoExposureMaxBrightness)
131 Вызывает UE_DRAW_PP(AutoExposureSpeedUp)
132 Вызывает UE_DRAW_PP(AutoExposureSpeedDown)
133 Вызывает UE_DRAW_PP(AutoExposureBias)
134 Вызывает UE_DRAW_PP(HistogramLogMin)
135 Вызывает UE_DRAW_PP(HistogramLogMax)
136 Вызывает UE_DRAW_PP(LocalExposureMethod)
137 Вызывает UE_DRAW_PP(LocalExposureContrastScale_DEPRECATED)
138 Вызывает UE_DRAW_PP(LocalExposureHighlightContrastScale)
139 Вызывает UE_DRAW_PP(LocalExposureShadowContrastScale)
140 Вызывает UE_DRAW_PP(LocalExposureHighlightThreshold)
141 Вызывает UE_DRAW_PP(LocalExposureShadowThreshold)
142 Вызывает UE_DRAW_PP(LocalExposureDetailStrength)
143 Вызывает UE_DRAW_PP(LocalExposureBlurredLuminanceBlend)
144 Вызывает UE_DRAW_PP(LocalExposureBlurredLuminanceKernelSizePercent)
145 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
146   Вызывает UE_DRAW_PP(LocalExposureHighlightThresholdStrength)
147   Вызывает UE_DRAW_PP(LocalExposureShadowThresholdStrength)
149 Вызывает UE_DRAW_PP(LocalExposureMiddleGreyBias)
150 Вызывает UE_DRAW_PP(LensFlareIntensity)
151 Вызывает UE_DRAW_PP(LensFlareTint)
152 Вызывает UE_DRAW_PP(LensFlareBokehSize)
153 Вызывает UE_DRAW_PP(LensFlareThreshold)
154 Вызывает UE_DRAW_PP(VignetteIntensity)
155 Вызывает UE_DRAW_PP(VignetteType)
156 Вызывает UE_DRAW_PP(VignetteCenter)
157 Вызывает UE_DRAW_PP(VignetteColor)
158 Вызывает UE_DRAW_PP(VignetteSize)
159 Вызывает UE_DRAW_PP(VignetteSoftness)
160 Вызывает UE_DRAW_PP(Sharpen)
161 Вызывает UE_DRAW_PP(FilmGrainIntensity)
162 Вызывает UE_DRAW_PP(FilmGrainIntensityShadows)
163 Вызывает UE_DRAW_PP(FilmGrainIntensityMidtones)
164 Вызывает UE_DRAW_PP(FilmGrainIntensityHighlights)
165 Вызывает UE_DRAW_PP(FilmGrainShadowsMax)
166 Вызывает UE_DRAW_PP(FilmGrainHighlightsMin)
167 Вызывает UE_DRAW_PP(FilmGrainHighlightsMax)
168 Вызывает UE_DRAW_PP(FilmGrainScale)
169 Вызывает UE_DRAW_PP(AmbientOcclusionIntensity)
170 Вызывает UE_DRAW_PP(AmbientOcclusionStaticFraction)
171 Вызывает UE_DRAW_PP(AmbientOcclusionRadius)
172 Вызывает UE_DRAW_PP(AmbientOcclusionFadeDistance)
173 Вызывает UE_DRAW_PP(AmbientOcclusionFadeRadius)
174 Вызывает UE_DRAW_PP(AmbientOcclusionDistance_DEPRECATED)
175 Вызывает UE_DRAW_PP(AmbientOcclusionPower)
176 Вызывает UE_DRAW_PP(AmbientOcclusionBias)
177 Вызывает UE_DRAW_PP(AmbientOcclusionQuality)
178 Вызывает UE_DRAW_PP(AmbientOcclusionMipBlend)
179 Вызывает UE_DRAW_PP(AmbientOcclusionMipScale)
180 Вызывает UE_DRAW_PP(AmbientOcclusionMipThreshold)
181 Вызывает UE_DRAW_PP(AmbientOcclusionTemporalBlendWeight)
182 Вызывает UE_DRAW_PP(IndirectLightingColor)
183 Вызывает UE_DRAW_PP(IndirectLightingIntensity)
184 Вызывает UE_DRAW_PP(DepthOfFieldEnabled)
185 Вызывает UE_DRAW_PP(DepthOfFieldFocalDistance)
186 Вызывает UE_DRAW_PP(DepthOfFieldFstop)
187 Вызывает UE_DRAW_PP(DepthOfFieldMinFstop)
188 Вызывает UE_DRAW_PP(DepthOfFieldSensorWidth)
189 Вызывает UE_DRAW_PP(DepthOfFieldSqueezeFactor)
190 Вызывает UE_DRAW_PP(DepthOfFieldDepthBlurRadius)
191 Вызывает UE_DRAW_PP(DepthOfFieldUseHairDepth)
192 Вызывает UE_DRAW_PP(DepthOfFieldDepthBlurAmount)
193 Вызывает UE_DRAW_PP(DepthOfFieldFocalRegion)
194 Вызывает UE_DRAW_PP(DepthOfFieldNearTransitionRegion)
195 Вызывает UE_DRAW_PP(DepthOfFieldFarTransitionRegion)
196 Вызывает UE_DRAW_PP(DepthOfFieldScale)
197 Вызывает UE_DRAW_PP(DepthOfFieldNearBlurSize)
198 Вызывает UE_DRAW_PP(DepthOfFieldFarBlurSize)
199 Вызывает UE_DRAW_PP(DepthOfFieldOcclusion)
200 Вызывает UE_DRAW_PP(DepthOfFieldSkyFocusDistance)
201 Вызывает UE_DRAW_PP(DepthOfFieldVignetteSize)
202 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
203   Вызывает UE_DRAW_PP(DepthOfFieldAspectRatioScalar)
204   Вызывает UE_DRAW_PP(DepthOfFieldPetzvalBokeh)
205   Вызывает UE_DRAW_PP(DepthOfFieldPetzvalBokehFalloff)
206   Вызывает UE_DRAW_PP(DepthOfFieldPetzvalExclusionBoxExtents)
207   Вызывает UE_DRAW_PP(DepthOfFieldPetzvalExclusionBoxRadius)
208   Вызывает UE_DRAW_PP(DepthOfFieldBarrelRadius)
209   Вызывает UE_DRAW_PP(DepthOfFieldBarrelLength)
210   Если (PPS.bOverride_DepthOfFieldMatteBoxFlags)
212     Вызывает Renderer.AddText(TEXT("DepthOfFieldMatteBoxFlags  : "))
213     Цикл — for (uint32 Index = 0; Index < UE_ARRAY_COUNT(PPS.DepthOfFieldMatteBoxFlags); ++Index)
215       Объявляет — const FMatteBoxFlag& Flag = PPS.DepthOfFieldMatteBoxFlags[Index];
216       Вызывает Renderer.AddText(TEXT(" %f;%f;%f"), Flag.Pitch, Flag.Roll, Flag.Length)
218     Вызывает Renderer.AddText(TEXT("\n"))
222 Вызывает UE_DRAW_PP(MotionBlurAmount)
223 Вызывает UE_DRAW_PP(MotionBlurMax)
224 Вызывает UE_DRAW_PP(MotionBlurPerObjectSize)
225 Вызывает UE_DRAW_PP(ScreenSpaceReflectionQuality)
226 Вызывает UE_DRAW_PP(ScreenSpaceReflectionIntensity)
227 Вызывает UE_DRAW_PP(ScreenSpaceReflectionMaxRoughness)
229 Вызывает UE_DRAW_PP(TranslucencyType)
230 Вызывает UE_DRAW_PP(RayTracingTranslucencyMaxRoughness)
231 Вызывает UE_DRAW_PP(RayTracingTranslucencyRefractionRays)
232 Вызывает UE_DRAW_PP(RayTracingTranslucencySamplesPerPixel)
233 Вызывает UE_DRAW_PP(RayTracingTranslucencyShadows)
234 Вызывает UE_DRAW_PP(RayTracingTranslucencyRefraction)
236 Вызывает UE_DRAW_PP(DynamicGlobalIlluminationMethod)
237 Вызывает UE_DRAW_PP(LumenSurfaceCacheResolution)
238 Вызывает UE_DRAW_PP(LumenSceneLightingQuality)
239 Вызывает UE_DRAW_PP(LumenSceneDetail)
240 Вызывает UE_DRAW_PP(LumenSceneViewDistance)
241 Вызывает UE_DRAW_PP(LumenSceneLightingUpdateSpeed)
242 Вызывает UE_DRAW_PP(LumenFinalGatherQuality)
243 Вызывает UE_DRAW_PP(LumenFinalGatherLightingUpdateSpeed)
244 Вызывает UE_DRAW_PP(LumenFinalGatherScreenTraces)
245 Вызывает UE_DRAW_PP(LumenMaxTraceDistance)
247 Вызывает UE_DRAW_PP(LumenDiffuseColorBoost)
248 Вызывает UE_DRAW_PP(LumenAmbientOcclusionIntensity)
249 Вызывает UE_DRAW_PP(LumenSkylightLeaking)
250 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
251   Вызывает UE_DRAW_PP(LumenSkylightLeakingTint)
253 Вызывает UE_DRAW_PP(LumenFullSkylightLeakingDistance)
255 Вызывает UE_DRAW_PP(LumenRayLightingMode)
256 Вызывает UE_DRAW_PP(LumenReflectionsScreenTraces)
257 Вызывает UE_DRAW_PP(LumenFrontLayerTranslucencyReflections)
258 Вызывает UE_DRAW_PP(LumenMaxRoughnessToTraceReflections)
259 Вызывает UE_DRAW_PP(LumenMaxReflectionBounces)
260 Вызывает UE_DRAW_PP(LumenMaxRefractionBounces)
261 Вызывает UE_DRAW_PP(ReflectionMethod)
262 Вызывает UE_DRAW_PP(LumenReflectionQuality)
263 Вызывает UE_DRAW_PP(RayTracingAO)
264 Вызывает UE_DRAW_PP(RayTracingAOSamplesPerPixel)
265 Вызывает UE_DRAW_PP(RayTracingAOIntensity)
266 Вызывает UE_DRAW_PP(RayTracingAORadius)
268 Вызывает UE_DRAW_PP(PathTracingMaxBounces)
269 Вызывает UE_DRAW_PP(PathTracingSamplesPerPixel)
270 Вызывает UE_DRAW_PP(PathTracingMaxPathIntensity)
271 Вызывает UE_DRAW_PP(PathTracingEnableEmissiveMaterials)
272 Вызывает UE_DRAW_PP(PathTracingEnableReferenceDOF)
273 Вызывает UE_DRAW_PP(PathTracingEnableReferenceAtmosphere)
274 Вызывает UE_DRAW_PP(PathTracingEnableDenoiser)
275 Вызывает UE_DRAW_PP(PathTracingIncludeEmissive)
276 Вызывает UE_DRAW_PP(PathTracingIncludeDiffuse)
277 Вызывает UE_DRAW_PP(PathTracingIncludeIndirectDiffuse)
278 Вызывает UE_DRAW_PP(PathTracingIncludeSpecular)
279 Вызывает UE_DRAW_PP(PathTracingIncludeIndirectSpecular)
280 Вызывает UE_DRAW_PP(PathTracingIncludeVolume)
281 Вызывает UE_DRAW_PP(PathTracingIncludeIndirectVolume)
283 Вызывает UE_DRAW_PP(DepthOfFieldBladeCount)
286 Если (PPS.AmbientCubemap)
288   Вызывает Renderer.AddText(TEXT("AmbientCubemap  : %s\n"), *PPS.AmbientCubemap->GetName())
291 Вызывает UE_DRAW_PP(ColorGradingIntensity)
293 Вызывает UE_DRAW_PP_NAME(ColorGradingLUT)
294 Вызывает UE_DRAW_PP_NAME(BloomDirtMask)
295 Вызывает UE_DRAW_PP(BloomMethod)
296 Вызывает UE_DRAW_PP_NAME(BloomConvolutionTexture)
297 Вызывает UE_DRAW_PP_NAME(FilmGrainTexture)
299 Вызывает UE_DRAW_PP(BloomConvolutionBufferScale)
301 Вызывает UE_DRAW_PP_NAME(AutoExposureBiasCurve)
302 Вызывает UE_DRAW_PP_NAME(AutoExposureMeterMask)
303 Вызывает UE_DRAW_PP_NAME(LocalExposureHighlightContrastCurve)
304 Вызывает UE_DRAW_PP_NAME(LocalExposureShadowContrastCurve)
305 Вызывает UE_DRAW_PP_NAME(LensFlareBokehShape)
307 Если (PPS.bOverride_LensFlareTints)
309   Вызывает Renderer.AddText(TEXT("LensFlareTints  :"))
310   Цикл — for (uint32 i = 0; i < 8; ++i)
312     Вызывает Renderer.AddText(TEXT(" %s"), *ToDebugString(PPS.LensFlareTints[i]))
314   Вызывает Renderer.AddText(TEXT("\n"))
317 Если (PPS.bOverride_MobileHQGaussian)
319   Вызывает Renderer.AddText(TEXT("MobileHQGaussian  : %s\n"), *ToDebugString(PPS.bMobileHQGaussian))
322 Вызывает UE_DRAW_PP(AutoExposureMethod)
323 Вызывает UE_DRAW_PP(AmbientOcclusionRadiusInWS)
324 Вызывает UE_DRAW_PP(MotionBlurTargetFPS)
325 Вызывает UE_DRAW_PP(AutoExposureApplyPhysicalCameraExposure)
326 Вызывает UE_DRAW_PP(UserFlags)
328 Если (PPS.WeightedBlendables.Array.Num() > 0)
330   Вызывает Renderer.AddText(TEXT("WeightedBlendables  :"))
331   Цикл — for (int32 Index = 0; Index < PPS.WeightedBlendables.Array.Num(); ++Index)
333     Объявляет — const FWeightedBlendable& Blendable = PPS.WeightedBlendables.Array[Index];
334     Вызывает Renderer.AddText(TEXT(" [%d] %s (%d%%)"), Index, *GetNameSafe(Blendable.Object), (int32)(Blendable.Weight * 100.f))
336   Вызывает Renderer.AddText(TEXT("\n"))
340 Операция — #undef UE_DRAW_PP
341 Операция — #undef UE_DRAW_PP_NAME
```

<a id="sym-104960"></a>

## UE::Cameras::FPostProcessSettingsDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/PostProcessSettingsDebugBlock.cpp, строка 344 · function

```
void UE::Cameras::FPostProcessSettingsDebugBlock::OnSerialize(FArchive & Ar)
```

Передаёт управление PostProcessSettings.Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает PostProcessSettings.Serialize(Ar)
```

<a id="sym-104961"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/RootCameraDebugBlock.cpp, строка 65 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FRootCameraDebugBlock)
```

Границы Ctags · строки 65–148

```
69 Вызывает ensureMsgf(GetChildren().IsEmpty() && GetAttachments().IsEmpty(), TEXT("This root debug block has already been initialized!"))
71 Записывает в DebugID значение CameraSystem.GetDebugID()
74 Объявляет — FCategoryTitleDebugBlock& DirectorTreeCategory = Builder.StartChildDebugBlock<FCategoryTitleDebugBlock>();
76 Записывает в DirectorTreeCategory.Title значение TEXT("Camera Directors")
77 Записывает в DirectorTreeCategory.Category значение FCameraDebugCategories::DirectorTree
79 Объявляет — const FCameraEvaluationContextStack& ContextStack = CameraSystem.GetEvaluationContextStack();
80 Объявляет — FCameraDirectorTreeDebugBlock& DirectorTreeDebugBlock = Builder.StartChildDebugBlock<FCameraDirectorTreeDebugBlock>();
81 Вызывает DirectorTreeDebugBlock.Initialize(ContextStack, Builder)
82 Вызывает Builder.EndChildDebugBlock()
84 Вызывает Builder.EndChildDebugBlock()
87 Объявляет — FCategoryTitleDebugBlock& NodeTreeCategory = Builder.StartChildDebugBlock<FCategoryTitleDebugBlock>();
89 Записывает в NodeTreeCategory.Title значение TEXT("Camera Nodes")
90 Записывает в NodeTreeCategory.Category значение FCameraDebugCategories::NodeTree
92 Если (FRootCameraNodeEvaluator* RootNodeEvaluator = CameraSystem.GetRootNodeEvaluator())
94   Вызывает RootNodeEvaluator->BuildDebugBlocks(Params, Builder)
98 Вызывает NodeTreeCategory.AddChild( &Builder.BuildDebugBlock<FCameraPoseDebugBlock>(CameraSystem.GetEvaluatedResult().CameraPose) .ShouldDrawText(false))
102 Вызывает Builder.EndChildDebugBlock()
105 Объявляет — FCategoryTitleDebugBlock& ServicesCategory = Builder.StartChildDebugBlock<FCategoryTitleDebugBlock>();
107 Записывает в ServicesCategory.Title значение TEXT("Services")
108 Записывает в ServicesCategory.Category значение FCameraDebugCategories::Services
110 Объявляет — TArray<TSharedPtr<FCameraEvaluationService>> EvaluationServices;
111 Вызывает CameraSystem.GetEvaluationServices(EvaluationServices)
112 Перебор — for (TSharedPtr<FCameraEvaluationService> EvaluationService : EvaluationServices)
114   Объявляет — FCameraEvaluationServiceDebugBlock& ServiceDebugBlock = Builder.StartChildDebugBlock<FCameraEvaluationServiceDebugBlock>(EvaluationService);
116   Вызывает EvaluationService->BuildDebugBlocks(Params, Builder)
118   Вызывает Builder.EndChildDebugBlock()
121 Вызывает Builder.EndChildDebugBlock()
124 Объявляет — FCategoryTitleDebugBlock& PoseStatsCategory = Builder.StartChildDebugBlock<FCategoryTitleDebugBlock>();
126 Записывает в PoseStatsCategory.Title значение TEXT("Evaluated Camera")
127 Записывает в PoseStatsCategory.Category значение FCameraDebugCategories::PoseStats
129 Объявляет — FCameraNodeEvaluationResultDebugBlock& ResultDebugBlock = Builder.BuildDebugBlock<FCameraNodeEvaluationResultDebugBlock>();
130 Вызывает PoseStatsCategory.AddChild(&ResultDebugBlock)
132 Вызывает ResultDebugBlock.Initialize(CameraSystem.GetEvaluatedResult(), Builder)
133 Вызывает ResultDebugBlock.GetCameraPoseDebugBlock()->WithShowUnchangedCVar(TEXT("GameplayCameras.Debug.PoseStats.ShowUnchanged"))
134 Вызывает ResultDebugBlock.GetVariableTableDebugBlock()->WithShowVariableIDsCVar(TEXT("GameplayCameras.Debug.PoseStats.ShowVariableIDs"))
135 Вызывает ResultDebugBlock.GetContextDataTableDebugBlock()->WithShowDataIDsCVar(TEXT("GameplayCameras.Debug.PoseStats.ShowDataIDs"))
137 Объявляет — FPlayerControllersDebugBlock& PlayerControllersDebugBlock = Builder.BuildDebugBlock<FPlayerControllersDebugBlock>();
138 Вызывает PoseStatsCategory.AddChild(&PlayerControllersDebugBlock)
140 Объявляет — UObject* CameraSystemOwner = CameraSystem.GetOwner();
141 Вызывает PlayerControllersDebugBlock.Initialize(CameraSystemOwner ? CameraSystemOwner->GetWorld() : nullptr)
144 Вызывает Builder.EndChildDebugBlock()
147 Вызывает AddChild(&Builder.BuildDebugBlock<FViewfinderDebugBlock>())
```

<a id="sym-104962"></a>

## UE::Cameras::FRootCameraDebugBlock::RootDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/RootCameraDebugBlock.cpp, строка 150 · function

```
void UE::Cameras::FRootCameraDebugBlock::RootDebugDraw(const FRootCameraDebugDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 150–171

```
152 Если (!ShouldDebugDraw(DebugID, Params.bFromDefaultCameraSystem))
154   Завершает вызов без значения
158 Объявляет — FCameraDebugBlockDrawParams DrawParams;
160 Объявляет — TArray<FStringView, TInlineAllocator<4>> ActiveCategories;
161 Вызывает UE::String::ParseTokens(GGameplayCamerasDebugCategories, ',', ActiveCategories)
162 Перебор — for (FStringView CategoryView : ActiveCategories)
164   Вызывает DrawParams.ActiveCategories.Add(FString(CategoryView))
168 Вызывает Renderer.BeginDrawing()
169 Вызывает FCameraDebugBlock::DebugDraw(DrawParams, Renderer)
170 Вызывает Renderer.EndDrawing()
```

<a id="sym-104963"></a>

## UE::Cameras::FRootCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/RootCameraDebugBlock.cpp, строка 173 · function

```
void UE::Cameras::FRootCameraDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 173–176

```
175 Операция — Ar << DebugID
```

<a id="sym-104964"></a>

## UE::Cameras::FRootCameraDebugBlock::ShouldDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/RootCameraDebugBlock.cpp, строка 178 · function

```
bool UE::Cameras::FRootCameraDebugBlock::ShouldDebugDraw(FCameraSystemDebugID InDebugID,bool bIsDefaultCameraSystem)
```

AST · строки 178–196

```
180 Если (!GGameplayCamerasDebugEnable)
182   Возвращает false
185 Объявляет — const FCameraSystemDebugID WantedDebugID(GGameplayCamerasDebugSystemID);
186 Объявляет — const int32 NumCameraSystems = FCameraSystemDebugRegistry::Get().NumRegisteredCameraSystemEvaluators();
192 Объявляет — const bool bDoDebugDraw = (WantedDebugID == InDebugID) || WantedDebugID.IsAny() || (WantedDebugID.IsAuto() && (bIsDefaultCameraSystem || NumCameraSystems == 1));
195 Возвращает bDoDebugDraw
```

<a id="sym-104965"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 16 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FVariableTableDebugBlock)
```

Границы Ctags · строки 16–20

```
19 Пустое тело функции.
```

<a id="sym-104966"></a>

## UE::Cameras::FVariableTableDebugBlock::FVariableTableDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 22 · function

```
UE::Cameras::FVariableTableDebugBlock::FVariableTableDebugBlock(const FCameraVariableTable & InVariableTable)
```

Передаёт управление Initialize с аргументами InVariableTable. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Initialize(InVariableTable)
```

<a id="sym-104967"></a>

## UE::Cameras::FVariableTableDebugBlock::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 27 · function

```
void UE::Cameras::FVariableTableDebugBlock::Initialize(const FCameraVariableTable & InVariableTable)
```

AST с фрагментами · строки 27–77

```
29 Перебор — for (const FCameraVariableTable::FEntry& Entry : InVariableTable.Entries)
31   Объявляет — FString EntryName;
32   Ветка препроцессора — #if WITH_EDITORONLY_DATA
33     Записывает в EntryName значение Entry.DebugName
36   Объявляет — FString EntryValueStr;
37   Объявляет — const uint8* RawValuePtr = InVariableTable.Memory + Entry.Offset;
39   Выбор ветви — switch (Entry.Type)
41     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ if (EnumHasAnyFlags(Entry.Flags, FCameraVariableTable::EEntryFlags::Written))\ {\ const ValueType* EntryValue = reinterpret_cast<const ValueType*>(RawValuePtr);\ EntryValueStr = ToDebugString(*EntryValue);\ }\ break;
49     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
50     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
51     Ветка ECameraVariableType::BlendableStruct
52       Если (EnumHasAnyFlags(Entry.Flags, FCameraVariableTable::EEntryFlags::Written))
54         Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(Entry.StructType);
55         Объявляет — const int32 ExportFlags = PPF_Delimited | PPF_IncludeTransient | PPF_ExternalEditor;
56         Вызывает StructType->ExportText(EntryValueStr, RawValuePtr, nullptr, nullptr, ExportFlags, nullptr)
58       Выходит из ближайшего цикла или switch — break;
61   Объявляет — FEntryDebugInfo EntryDebugInfo{ Entry.ID.GetValue(), EntryName, EntryValueStr };
62   Записывает в EntryDebugInfo.bIsInput значение EnumHasAnyFlags(Entry.Flags, FCameraVariableTable::EEntryFlags::Input)
63   Записывает в EntryDebugInfo.bIsPrivate значение EnumHasAnyFlags(Entry.Flags, FCameraVariableTable::EEntryFlags::Private)
64   Записывает в EntryDebugInfo.bWritten значение EnumHasAnyFlags(Entry.Flags, FCameraVariableTable::EEntryFlags::Written)
65   Записывает в EntryDebugInfo.bWrittenThisFrame значение EnumHasAnyFlags(Entry.Flags, FCameraVariableTable::EEntryFlags::WrittenThisFrame)
66   Вызывает Entries.Add(EntryDebugInfo)
69 Вызывает Entries.StableSort([](const FEntryDebugInfo& A, const FEntryDebugInfo& B) -> bool { if (!A.Name.IsEmpty() || !B.Name.IsEmpty()) { return A.Name.Compare(B.Name) < 0; } return A.ID < B.ID; })
```

<a id="sym-104968"></a>

## UE::Cameras::FVariableTableDebugBlock::Initialize::__anonff7b09680102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 70 · function

```
bool UE::Cameras::FVariableTableDebugBlock::Initialize::__anonff7b09680102(const FEntryDebugInfo& A, const FEntryDebugInfo& B)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — []
71 Если (!A.Name.IsEmpty() || !B.Name.IsEmpty())
73   Возвращает A.Name.Compare(B.Name) < 0
75 Возвращает A.ID < B.ID
```

<a id="sym-104969"></a>

## UE::Cameras::FVariableTableDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 79 · function

```
void UE::Cameras::FVariableTableDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 79–142

```
81 Ветка препроцессора — #if WITH_EDITORONLY_DATA
82   Объявляет — bool bShowVariableIDs = false;
83   Если (!ShowVariableIDsCVarName.IsEmpty())
85     Объявляет — IConsoleVariable* ShowVariableIDsCVar = IConsoleManager::Get().FindConsoleVariable(*ShowVariableIDsCVarName, false);
86     Если (ensureMsgf(ShowVariableIDsCVar, TEXT("No such console variable: %s"), *ShowVariableIDsCVarName))
88       Записывает в bShowVariableIDs значение ShowVariableIDsCVar->GetBool()
93 Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
95 Перебор — for (const FEntryDebugInfo& Entry : Entries)
97   Ветка препроцессора — #if WITH_EDITORONLY_DATA
98     Если (bShowVariableIDs)
100       Вызывает Renderer.AddText(TEXT("{cam_passive}[%d]{cam_default} "), Entry.ID)
103     Если (!Entry.Name.IsEmpty())
105       Вызывает Renderer.AddText(TEXT("%s : "), *Entry.Name)
107     Иначе
109       Вызывает Renderer.AddText(TEXT("<no name data> : "), Entry.ID)
111     Ветка препроцессора — #else
112       Вызывает Renderer.AddText(TEXT("[%d] <no name data> : "), Entry.ID)
115   Если (Entry.bWritten)
117     Вызывает Renderer.AddText(Entry.Value)
118     Вызывает Renderer.AddText(TEXT(" "))
119     Если (Entry.bWrittenThisFrame)
121       Вызывает Renderer.AddText(TEXT("{cam_passive}[WrittenThisFrame]"))
124   Иначе
126     Вызывает Renderer.AddText("{cam_warning}[Uninitialized]")
129   Если (Entry.bIsInput)
131     Вызывает Renderer.AddText("{cam_notice2}[Input]")
134   Если (Entry.bIsPrivate)
136     Вызывает Renderer.AddText("{cam_notice2}[Private]")
139   Вызывает Renderer.NewLine()
140   Вызывает Renderer.SetTextColor(Colors.Default)
```

<a id="sym-104970"></a>

## UE::Cameras::FVariableTableDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 144 · function

```
void UE::Cameras::FVariableTableDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 144–148

```
146 Операция — Ar << Entries
147 Операция — Ar << ShowVariableIDsCVarName
```

<a id="sym-104971"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/VariableTableDebugBlock.cpp, строка 150 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FVariableTableDebugBlock::FEntryDebugInfo & EntryDebugInfo)
```

Границы Ctags · строки 150–160

```
152 Операция — Ar << EntryDebugInfo.ID
153 Операция — Ar << EntryDebugInfo.Name
154 Операция — Ar << EntryDebugInfo.Value
155 Операция — Ar << EntryDebugInfo.bIsInput
156 Операция — Ar << EntryDebugInfo.bIsPrivate
157 Операция — Ar << EntryDebugInfo.bWritten
158 Операция — Ar << EntryDebugInfo.bWrittenThisFrame
159 Возвращает Ar
```

<a id="sym-104972"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ViewfinderDebugBlock.cpp, строка 13 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FViewfinderDebugBlock)
```

Границы Ctags · строки 13–17

```
16 Пустое тело функции.
```

<a id="sym-104973"></a>

## UE::Cameras::FViewfinderDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ViewfinderDebugBlock.cpp, строка 19 · function

```
void UE::Cameras::FViewfinderDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 19–25

```
21 Если (Params.IsCategoryActive(FCameraDebugCategories::Viewfinder))
23   Вызывает FViewfinderRenderer::DrawViewfinder(Renderer, FViewfinderDrawElements::All)
```

<a id="sym-104974"></a>

## UE::Cameras::FViewfinderRenderer::DrawViewfinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ViewfinderRenderer.cpp, строка 39 · function

```
void UE::Cameras::FViewfinderRenderer::DrawViewfinder(FCameraDebugRenderer & Renderer,FViewfinderDrawElements Elements)
```

AST · строки 39–107

```
41 Объявляет — FCanvas* Canvas = Renderer.GetCanvas();
43 Объявляет — const FVector2D CanvasSize = Renderer.GetCanvasSize();
44 Объявляет — const float CanvasSizeX = CanvasSize.X;
45 Объявляет — const float CanvasSizeY = CanvasSize.Y;
47 Объявляет — const FVector2d CanvasCenter(CanvasSizeX / 2.f, CanvasSizeY / 2.f);
49 Если (EnumHasAnyFlags(Elements, FViewfinderDrawElements::FocusReticle))
52   Объявляет — const float ReticleRadius = CanvasSizeY * GGameplayCamerasDebugViewfinderReticleSizeFactor / 2.f;
53   Объявляет — const float ReticleInnerRadiusFactor = GGameplayCamerasDebugViewfinderReticleInnerSizeFactor;
54   Объявляет — const int32 ReticleNumSides = GGameplayCamerasDebugViewfinderReticleNumSides;
55   Объявляет — const FColor ReticleColor = FCameraDebugColors::Get().Passive;
58   Вызывает Renderer.Draw2DCircle(CanvasCenter, ReticleRadius, ReticleColor, 1.f, ReticleNumSides)
60   Объявляет — const float ReticleInnerRadius = ReticleRadius * ReticleInnerRadiusFactor;
61   Объявляет — const int32 ReticleInnerNumSides = (int32)(ReticleNumSides * ReticleInnerRadiusFactor);
62   Вызывает Renderer.Draw2DCircle(CanvasCenter, ReticleInnerRadius, ReticleColor, 1.f, ReticleInnerNumSides)
64   Вызывает Renderer.Draw2DLine( CanvasCenter - FVector2D(ReticleInnerRadius, 0), CanvasCenter + FVector2D(ReticleInnerRadius, 0), ReticleColor)
69 Если (EnumHasAnyFlags(Elements, FViewfinderDrawElements::RuleOfThirds))
72   Объявляет — const FColor GuideColor = FCameraDebugColors::Get().VeryPassive;
73   Объявляет — const float GuidesGap = CanvasSizeY * GGameplayCamerasDebugViewfinderGuidesGapFactor;
74   Объявляет — const FVector2D OneThird(CanvasSizeX / 3.f, CanvasSizeY / 3.f);
75   Объявляет — const FVector2D TwoThirds(CanvasSizeX / 1.5f, CanvasSizeY / 1.5f);
76   Объявляет — const FColor LineColor = FCameraDebugColors::Get().Passive;
79   Вызывает Renderer.Draw2DLine( FVector2D(OneThird.X, 0), FVector2D(OneThird.X, OneThird.Y - GuidesGap), LineColor, 2.f)
82   Вызывает Renderer.Draw2DLine( FVector2D(TwoThirds.X, 0), FVector2D(TwoThirds.X, OneThird.Y - GuidesGap), LineColor, 2.f)
86   Вызывает Renderer.Draw2DLine( FVector2D(OneThird.X, TwoThirds.Y + GuidesGap), FVector2D(OneThird.X, CanvasSizeY), LineColor, 2.f)
89   Вызывает Renderer.Draw2DLine( FVector2D(TwoThirds.X, TwoThirds.Y + GuidesGap), FVector2D(TwoThirds.X, CanvasSizeY), LineColor, 2.f)
93   Вызывает Renderer.Draw2DLine( FVector2D(0, OneThird.Y), FVector2D(OneThird.X - GuidesGap, OneThird.Y), LineColor, 2.f)
96   Вызывает Renderer.Draw2DLine( FVector2D(0, TwoThirds.Y), FVector2D(OneThird.X - GuidesGap, TwoThirds.Y), LineColor, 2.f)
100   Вызывает Renderer.Draw2DLine( FVector2D(TwoThirds.X + GuidesGap, OneThird.Y), FVector2D(CanvasSizeX, OneThird.Y), LineColor, 2.f)
103   Вызывает Renderer.Draw2DLine( FVector2D(TwoThirds.X + GuidesGap, TwoThirds.Y), FVector2D(CanvasSizeX, TwoThirds.Y), LineColor, 2.f)
```

<a id="sym-104975"></a>

## UE::Cameras::FViewfinderRenderer::DrawViewfinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Debug/ViewfinderRenderer.h, строка 30 · prototype

```
void UE::Cameras::FViewfinderRenderer::DrawViewfinder(FCameraDebugRenderer & Renderer,FViewfinderDrawElements Elements)
```

[Разбор связанной реализации](symbols-0105.md#sym-104974)

<a id="sym-104976"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::~FBlueprintCameraDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 36 · prototype

```
UE::Cameras::FBlueprintCameraDirectorEvaluator::~FBlueprintCameraDirectorEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-104977"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 40 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnInitialize(const FCameraDirectorInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104985)

<a id="sym-104978"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnActivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 41 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnActivate(const FCameraDirectorActivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104986)

<a id="sym-104979"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnDeactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 42 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnDeactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104987)

<a id="sym-104980"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 43 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104988)

<a id="sym-104981"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 44 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

[Разбор связанной реализации](symbols-0105.md#sym-104989)

<a id="sym-104982"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 45 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRemoveChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

[Разбор связанной реализации](symbols-0105.md#sym-104990)

<a id="sym-104983"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 46 · prototype

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104991)

<a id="sym-104984"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 55 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR(FBlueprintCameraDirectorEvaluator)
```

Границы Ctags · строки 55–63

```
59 Если (EvaluatorBlueprint)
61   Вызывает EvaluatorBlueprint->NativeAbandonCameraDirector()
```

<a id="sym-104985"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 65 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnInitialize(const FCameraDirectorInitializeParams & Params)
```

AST · строки 65–89

```
67 Объявляет — const UBlueprintCameraDirector* Blueprint = GetCameraDirectorAs<UBlueprintCameraDirector>();
68 Если (!ensure(Blueprint))
70   Завершает вызов без значения
73 Объявляет — const UCameraAsset* CameraAsset = Params.OwnerContext->GetCameraAsset();
74 Если (!ensure(CameraAsset))
76   Завершает вызов без значения
79 Если (Blueprint->CameraDirectorEvaluatorClass)
81   Объявляет — UObject* Outer = Params.OwnerContext->GetOwner();
82   Записывает в EvaluatorBlueprint значение NewObject<UBlueprintCameraDirectorEvaluator>(Outer, Blueprint->CameraDirectorEvaluatorClass)
83   Вызывает EvaluatorBlueprint->NativeInitializeCameraDirector(this, Params)
85 Иначе
87   Вызывает UE_LOGF(LogCameraSystem, Error, "No Blueprint class set on camera director for '%ls'.", *CameraAsset->GetPathName())
```

<a id="sym-104986"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnActivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 91 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnActivate(const FCameraDirectorActivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 91–106

```
93 Записывает в OwningEvaluator значение Params.Evaluator
95 Если (EvaluatorBlueprint)
97   Вызывает EvaluatorBlueprint->NativeActivateCameraDirector(Params)
99   Объявляет — const FCameraDirectorEvaluationResult& BlueprintResult = EvaluatorBlueprint->GetEvaluationResult();
100   Записывает в OutResult значение BlueprintResult
102 Иначе
104   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate Blueprint camera director, no Blueprint class was set!")
```

<a id="sym-104987"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnDeactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 108 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnDeactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 108–122

```
111 Объявляет — UObject* ContextOwner = GetEvaluationContext()->GetOwner();
112 Объявляет — const bool bIsValid = (EvaluatorBlueprint && ContextOwner && !ContextOwner->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed));
113 Если (bIsValid)
115   Вызывает EvaluatorBlueprint->NativeDeactivateCameraDirector(Params)
117   Объявляет — const FCameraDirectorEvaluationResult& BlueprintResult = EvaluatorBlueprint->GetEvaluationResult();
118   Записывает в OutResult значение BlueprintResult
121 Записывает в OwningEvaluator значение nullptr
```

<a id="sym-104988"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 124 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 124–133

```
126 Если (EvaluatorBlueprint)
128   Вызывает EvaluatorBlueprint->NativeRunCameraDirector(Params)
130   Объявляет — const FCameraDirectorEvaluationResult& BlueprintResult = EvaluatorBlueprint->GetEvaluationResult();
131   Записывает в OutResult значение BlueprintResult
```

<a id="sym-104989"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 135 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

AST · строки 135–146

```
137 Если (EvaluatorBlueprint)
139   Объявляет — UObject* ChildContextOwner = Params.ChildContext->GetOwner();
140   Объявляет — const bool bAdded = EvaluatorBlueprint->NativeAddChildEvaluationContext(ChildContextOwner);
141   Если (bAdded)
143     Записывает в Result.Result значение EChildContextManipulationResult::Success
```

<a id="sym-104990"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 148 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnRemoveChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

AST · строки 148–160

```
150 Если (EvaluatorBlueprint)
152   Объявляет — UObject* ChildContextOwner = Params.ChildContext->GetOwner();
153   Объявляет — const bool bRemoved = EvaluatorBlueprint->NativeRemoveChildEvaluationContext(ChildContextOwner);
155   Если (bRemoved)
157     Записывает в Result.Result значение EChildContextManipulationResult::Success
```

<a id="sym-104991"></a>

## UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 162 · function

```
void UE::Cameras::FBlueprintCameraDirectorEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами EvaluatorBlueprint. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает Collector.AddReferencedObject(EvaluatorBlueprint)
```

<a id="sym-104992"></a>

## UBlueprintCameraDirectorEvaluator::RunChildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 169 · function

```
bool UBlueprintCameraDirectorEvaluator::RunChildCameraDirector(float DeltaTime,FName ChildSlotName)
```

AST · строки 169–198

```
171 Объявляет — using namespace UE::Cameras;
173 Объявляет — const int32 ChildIndex = ChildrenContextSlotNames.Find(ChildSlotName);
174 Объявляет — TArrayView<const TSharedPtr<FCameraEvaluationContext>> ChildrenContexts = EvaluationContext->GetChildrenContexts();
176 Если (ChildIndex >= 0 && ensure(ChildrenContexts.IsValidIndex(ChildIndex)))
178   Объявляет — TSharedPtr<const FCameraEvaluationContext> ChildContext = ChildrenContexts[ChildIndex];
180   Если (FCameraDirectorEvaluator* ChildDirectorEvaluator = ChildContext->GetDirectorEvaluator())
182     Объявляет — FCameraDirectorEvaluationParams ChildParams;
183     Записывает в ChildParams.DeltaTime значение DeltaTime
185     Объявляет — FCameraDirectorEvaluationResult ChildResult;
187     Вызывает ChildDirectorEvaluator->Run(ChildParams, ChildResult)
189     Если (!ChildResult.Requests.IsEmpty())
191       Записывает в EvaluationResult значение ChildResult
192       Возвращает true
197 Возвращает false
```

<a id="sym-104993"></a>

## UBlueprintCameraDirectorEvaluator::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 200 · function

```
void UBlueprintCameraDirectorEvaluator::ActivatePersistentBaseCameraRig(UCameraRigAsset * CameraRigPrefab)
```

AST · строки 200–207

```
202 Объявляет — using namespace UE::Cameras;
203 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigPrefab);
204 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Activate
205 Записывает в Request.Layer значение ECameraRigLayer::Base
206 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-104994"></a>

## UBlueprintCameraDirectorEvaluator::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 209 · function

```
void UBlueprintCameraDirectorEvaluator::ActivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRigPrefab)
```

AST · строки 209–216

```
211 Объявляет — using namespace UE::Cameras;
212 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigPrefab);
213 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Activate
214 Записывает в Request.Layer значение ECameraRigLayer::Global
215 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-104995"></a>

## UBlueprintCameraDirectorEvaluator::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 218 · function

```
void UBlueprintCameraDirectorEvaluator::ActivatePersistentVisualCameraRig(UCameraRigAsset * CameraRigPrefab)
```

AST · строки 218–225

```
220 Объявляет — using namespace UE::Cameras;
221 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigPrefab);
222 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Activate
223 Записывает в Request.Layer значение ECameraRigLayer::Visual
224 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-104996"></a>

## UBlueprintCameraDirectorEvaluator::DeactivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 227 · function

```
void UBlueprintCameraDirectorEvaluator::DeactivatePersistentBaseCameraRig(UCameraRigAsset * CameraRigPrefab)
```

AST · строки 227–234

```
229 Объявляет — using namespace UE::Cameras;
230 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigPrefab);
231 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Deactivate
232 Записывает в Request.Layer значение ECameraRigLayer::Base
233 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-104997"></a>

## UBlueprintCameraDirectorEvaluator::DeactivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 236 · function

```
void UBlueprintCameraDirectorEvaluator::DeactivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRigPrefab)
```

AST · строки 236–243

```
238 Объявляет — using namespace UE::Cameras;
239 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigPrefab);
240 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Deactivate
241 Записывает в Request.Layer значение ECameraRigLayer::Global
242 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-104998"></a>

## UBlueprintCameraDirectorEvaluator::DeactivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 245 · function

```
void UBlueprintCameraDirectorEvaluator::DeactivatePersistentVisualCameraRig(UCameraRigAsset * CameraRigPrefab)
```

AST · строки 245–252

```
247 Объявляет — using namespace UE::Cameras;
248 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigPrefab);
249 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Deactivate
250 Записывает в Request.Layer значение ECameraRigLayer::Visual
251 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-104999"></a>

## UBlueprintCameraDirectorEvaluator::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 254 · function

```
void UBlueprintCameraDirectorEvaluator::ActivateCameraRig(UCameraRigAsset * CameraRig,bool bForceNewInstance)
```

AST · строки 254–262

```
256 Объявляет — using namespace UE::Cameras;
257 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRig);
258 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Activate
259 Записывает в Request.Layer значение ECameraRigLayer::Main
260 Записывает в Request.bForceActivateDeactivate значение bForceNewInstance
261 Вызывает EvaluationResult.Requests.Add(Request)
```

<a id="sym-105000"></a>

## UBlueprintCameraDirectorEvaluator::ActivateCameraRigViaProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 264 · function

```
void UBlueprintCameraDirectorEvaluator::ActivateCameraRigViaProxy(UCameraRigProxyAsset * CameraRigProxy,bool bForceNewInstance)
```

AST · строки 264–272

```
266 Объявляет — using namespace UE::Cameras;
267 Объявляет — FCameraRigActivationDeactivationRequest Request(EvaluationContext, CameraRigProxy);
268 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Activate
269 Записывает в Request.Layer значение ECameraRigLayer::Main
270 Записывает в Request.bForceActivateDeactivate значение bForceNewInstance
271 Вызывает EvaluationResult.Requests.Add(Request)
```

