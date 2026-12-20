# Записи 38001–39000

[По модулям](README.md) · [Предыдущий том](symbols-0038.md) · [Следующий том](symbols-0040.md)

<a id="sym-38001"></a>

## FRigUnit_SetRelativeTranslationForItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetRelativeTransform.cpp, строка 110 · function

```
bool FRigUnit_SetRelativeTranslationForItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 110–130

```
112 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
113 Если (Hierarchy == nullptr)
115   Возвращает false
118 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetRelativeTranslationForItem, Value))
120   Объявляет — const FTransform ParentTransform = Hierarchy->GetGlobalTransform(Parent, false);
121   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
122   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Value), false)
123   Если (!InInfo->bInitialized)
125     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Value), true)
127   Возвращает true
129 Возвращает FRigUnitMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38002"></a>

## FRigUnit_SetRelativeTranslationForItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetRelativeTransform.cpp, строка 132 · function

```
bool FRigUnit_SetRelativeTranslationForItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 132–146

```
134 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
135 Если (Hierarchy == nullptr)
137   Возвращает false
140 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetRelativeTranslationForItem, Value))
142   Записывает в Value значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetTranslation()
143   Возвращает true
145 Возвращает FRigUnitMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38003"></a>

## FRigUnit_SetRelativeRotationForItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetRelativeTransform.cpp, строка 148 · function

```
bool FRigUnit_SetRelativeRotationForItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 148–169

```
150 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
151 Если (Hierarchy == nullptr)
153   Возвращает false
156 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetRelativeRotationForItem, Value))
158   Объявляет — FTransform ParentTransform = Hierarchy->GetGlobalTransform(Parent, false);
159   Вызывает ParentTransform.SetTranslation(Hierarchy->GetGlobalTransform(Child).GetTranslation())
160   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
161   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Value), false)
162   Если (!InInfo->bInitialized)
164     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Value), true)
166   Возвращает true
168 Возвращает FRigUnitMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38004"></a>

## FRigUnit_SetRelativeRotationForItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetRelativeTransform.cpp, строка 171 · function

```
bool FRigUnit_SetRelativeRotationForItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 171–185

```
173 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
174 Если (Hierarchy == nullptr)
176   Возвращает false
179 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetRelativeRotationForItem, Value))
181   Записывает в Value значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetRotation()
182   Возвращает true
184 Возвращает FRigUnitMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38005"></a>

## FRigUnit_SetSpaceInitialTransform_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetSpaceInitialTransform.cpp, строка 10 · function

```
FRigUnit_SetSpaceInitialTransform_Execute()
```

AST с фрагментами · строки 10–33

```
12 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
14 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
15 Если (Hierarchy)
17   Объявляет — const FRigElementKey SpaceKey(SpaceName, ERigElementType::Null);
18   Если (!CachedSpaceIndex.UpdateCache(SpaceKey, Hierarchy))
20     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Space '%s' is not valid."), *SpaceName.ToString())
21     Завершает вызов без значения
24   Объявляет — FTransform InitialTransform = Transform;
25   Если (Space == ERigVMTransformSpace::GlobalSpace)
27     Объявляет — const FTransform ParentTransform = Hierarchy->GetParentTransformByIndex(CachedSpaceIndex, true);
28     Записывает в InitialTransform значение InitialTransform.GetRelativeTransform(ParentTransform)
31   Вызывает Hierarchy->SetInitialLocalTransform(CachedSpaceIndex, InitialTransform)
```

<a id="sym-38006"></a>

## FRigUnit_SetSpaceInitialTransform::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetSpaceInitialTransform.cpp, строка 35 · function

```
FRigVMStructUpgradeInfo FRigUnit_SetSpaceInitialTransform::GetUpgradeInfo() const
```

AST · строки 35–47

```
37 Объявляет — FRigUnit_SetTransform NewNode;
38 Записывает в NewNode.Item значение FRigElementKey(SpaceName, ERigElementType::Null)
39 Записывает в NewNode.Space значение Space
40 Записывает в NewNode.Value значение Transform
41 Записывает в NewNode.bInitial значение true
43 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
44 Вызывает Info.AddRemappedPin(TEXT("SpaceName"), TEXT("Item.Name"))
45 Вызывает Info.AddRemappedPin(TEXT("Transform"), TEXT("Value"))
46 Возвращает Info
```

<a id="sym-38007"></a>

## FRigUnit_SetSpaceTransform_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetSpaceTransform.cpp, строка 10 · function

```
FRigUnit_SetSpaceTransform_Execute()
```

AST с фрагментами · строки 10–55

```
12 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
13 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
14 Если (Hierarchy)
16   Объявляет — const FRigElementKey SpaceKey(Space, ERigElementType::Null);
18   Если (CachedSpaceIndex.UpdateCache(SpaceKey, Hierarchy))
20     Выбор ветви — switch (SpaceType)
22       Ветка ERigVMTransformSpace::GlobalSpace
24         Если (FMath::IsNearlyEqual(Weight, 1.f))
26           Вызывает Hierarchy->SetGlobalTransform(CachedSpaceIndex, Transform, true)
28         Иначе
30           Объявляет — const FTransform PreviousTransform = Hierarchy->GetGlobalTransform(CachedSpaceIndex);
31           Вызывает Hierarchy->SetGlobalTransform(CachedSpaceIndex, FControlRigMathLibrary::LerpTransform(PreviousTransform, Transform, FMath::Clamp<float>(Weight, 0.f, 1.f)), true)
33         Выходит из ближайшего цикла или switch — break;
35       Ветка ERigVMTransformSpace::LocalSpace
37         Если (FMath::IsNearlyEqual(Weight, 1.f))
39           Вызывает Hierarchy->SetLocalTransform(CachedSpaceIndex, Transform, true)
41         Иначе
43           Объявляет — const FTransform PreviousTransform = Hierarchy->GetLocalTransform(CachedSpaceIndex);
44           Вызывает Hierarchy->SetLocalTransform(CachedSpaceIndex, FControlRigMathLibrary::LerpTransform(PreviousTransform, Transform, FMath::Clamp<float>(Weight, 0.f, 1.f)), true)
46         Выходит из ближайшего цикла или switch — break;
48       Ветка default
50         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-38008"></a>

## FRigUnit_SetSpaceTransform::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetSpaceTransform.cpp, строка 57 · function

```
FRigVMStructUpgradeInfo FRigUnit_SetSpaceTransform::GetUpgradeInfo() const
```

AST · строки 57–70

```
59 Объявляет — FRigUnit_SetTransform NewNode;
60 Записывает в NewNode.Item значение FRigElementKey(Space, ERigElementType::Null)
61 Записывает в NewNode.Space значение SpaceType
62 Записывает в NewNode.Value значение Transform
63 Записывает в NewNode.Weight значение Weight
65 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
66 Вызывает Info.AddRemappedPin(TEXT("Space"), TEXT("Item.Name"))
67 Вызывает Info.AddRemappedPin(TEXT("SpaceType"), TEXT("Space"))
68 Вызывает Info.AddRemappedPin(TEXT("Transform"), TEXT("Value"))
69 Возвращает Info
```

<a id="sym-38009"></a>

## FRigUnit_SetTransform::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 13 · function

```
FString FRigUnit_SetTransform::GetUnitLabel() const
```

AST · строки 13–18

```
15 Объявляет — FString Initial = bInitial ? TEXT(" Initial") : FString();
16 Объявляет — FString Type = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)Item.Type).ToString();
17 Возвращает FString::Printf(TEXT("Set Transform - %s%s"), *Type, *Initial)
```

<a id="sym-38010"></a>

## FRigUnit_SetTransform::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 22 · function

```
bool FRigUnit_SetTransform::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 22–49

```
24 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
25 Если (Hierarchy == nullptr)
27   Возвращает false
30 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetTransform, Value))
32   Если (Space == ERigVMTransformSpace::LocalSpace)
34     Объявляет — const FTransform ParentTransform = Hierarchy->GetParentTransform(Item, false);
35     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
37   Иначе
39     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, FTransform::Identity, false)
41   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Value, false)
42   Если (!InInfo->bInitialized)
44     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Value, true)
46   Возвращает true
48 Возвращает FRigUnitMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38011"></a>

## FRigUnit_SetTransform::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 51 · function

```
bool FRigUnit_SetTransform::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 51–72

```
53 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
54 Если (Hierarchy == nullptr)
56   Возвращает false
59 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetTransform, Value))
61   Если (Space == ERigVMTransformSpace::LocalSpace)
63     Записывает в Value значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false)
65   Иначе
67     Записывает в Value значение Hierarchy->GetGlobalTransform(InInfo->ControlKey, false)
69   Возвращает true
71 Возвращает FRigUnitMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38012"></a>

## FRigUnit_SetTransform_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 76 · function

```
FRigUnit_SetTransform_Execute()
```

AST с фрагментами · строки 76–171

```
78 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
80 Если (Weight < SMALL_NUMBER)
82   Завершает вызов без значения
85 Если (URigHierarchy* Hierarchy = ExecuteContext.Hierarchy)
87   Если (!CachedIndex.UpdateCache(Item, Hierarchy))
89     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Item '%s' is not valid."), *Item.ToString())
91   Иначе
93     Ветка препроцессора — #if WITH_EDITOR
94       Если (bInitial)
97         Если (!ExecuteContext.IsRunningAConstructionEvent())
99           Вызывает UE_CONTROLRIG_RIGUNIT_LOG_MESSAGE(TEXT("Changing initial transforms during %s is not recommended."), *ExecuteContext.GetEventName().ToString())
105     Если (bInitial && (CachedIndex.GetKey().Type == ERigElementType::Control))
107       Объявляет — FTransform TransformMutable = Value;
108       Вызывает FRigUnit_SetControlOffset::StaticExecute(ExecuteContext, CachedIndex.GetKey().Name, TransformMutable, Space, CachedIndex)
110       Если (ExecuteContext.IsRunningAConstructionEvent())
112         Вызывает Hierarchy->SetLocalTransformByIndex(CachedIndex, FTransform::Identity, true, bPropagateToChildren)
113         Вызывает Hierarchy->SetLocalTransformByIndex(CachedIndex, FTransform::Identity, false, bPropagateToChildren)
115       Завершает вызов без значения
118     Объявляет — FTransform WeightedTransform = Value;
119     Если (Weight < 1.f - SMALL_NUMBER)
121       Объявляет — FTransform PreviousTransform = WeightedTransform;
122       Выбор ветви — switch (Space)
124         Ветка ERigVMTransformSpace::GlobalSpace
126           Записывает в PreviousTransform значение Hierarchy->GetGlobalTransformByIndex(CachedIndex, bInitial)
127           Выходит из ближайшего цикла или switch — break;
129         Ветка ERigVMTransformSpace::LocalSpace
131           Записывает в PreviousTransform значение Hierarchy->GetLocalTransformByIndex(CachedIndex, bInitial)
132           Выходит из ближайшего цикла или switch — break;
134         Ветка default
136           Выходит из ближайшего цикла или switch — break;
139       Записывает в WeightedTransform значение FControlRigMathLibrary::LerpTransform(PreviousTransform, WeightedTransform, Weight)
142     Выбор ветви — switch (Space)
144       Ветка ERigVMTransformSpace::GlobalSpace
146         Вызывает Hierarchy->SetGlobalTransformByIndex(CachedIndex, WeightedTransform, bInitial, bPropagateToChildren)
148         Если (bInitial && ExecuteContext.IsRunningAConstructionEvent())
150           Вызывает Hierarchy->SetGlobalTransformByIndex(CachedIndex, WeightedTransform, false, bPropagateToChildren)
152         Выходит из ближайшего цикла или switch — break;
154       Ветка ERigVMTransformSpace::LocalSpace
156         Вызывает Hierarchy->SetLocalTransformByIndex(CachedIndex, WeightedTransform, bInitial, bPropagateToChildren)
158         Если (bInitial && ExecuteContext.IsRunningAConstructionEvent())
160           Вызывает Hierarchy->SetLocalTransformByIndex(CachedIndex, WeightedTransform, false, bPropagateToChildren)
162         Выходит из ближайшего цикла или switch — break;
164       Ветка default
166         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-38013"></a>

## FRigUnit_SetTranslation::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 173 · function

```
FString FRigUnit_SetTranslation::GetUnitLabel() const
```

AST · строки 173–177

```
175 Объявляет — FString Type = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)Item.Type).ToString();
176 Возвращает FString::Printf(TEXT("Set Translation - %s"), *Type)
```

<a id="sym-38014"></a>

## FRigUnit_SetTranslation::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 181 · function

```
bool FRigUnit_SetTranslation::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 181–210

```
183 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
184 Если (Hierarchy == nullptr)
186   Возвращает false
189 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetTranslation, Value))
191   Если (Space == ERigVMTransformSpace::LocalSpace)
193     Объявляет — const FTransform ParentTransform = Hierarchy->GetParentTransform(Item, false);
194     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
196   Иначе
198     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, FTransform::Identity, false)
200   Объявляет — FTransform Transform = FTransform::Identity;
201   Вызывает Transform.SetTranslation(Value)
202   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Transform, false)
203   Если (!InInfo->bInitialized)
205     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Transform, true)
207   Возвращает true
209 Возвращает FRigUnitMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38015"></a>

## FRigUnit_SetTranslation::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 212 · function

```
bool FRigUnit_SetTranslation::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 212–233

```
214 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
215 Если (Hierarchy == nullptr)
217   Возвращает false
220 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetTranslation, Value))
222   Если (Space == ERigVMTransformSpace::LocalSpace)
224     Записывает в Value значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetTranslation()
226   Иначе
228     Записывает в Value значение Hierarchy->GetGlobalTransform(InInfo->ControlKey, false).GetTranslation()
230   Возвращает true
232 Возвращает FRigUnitMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38016"></a>

## FRigUnit_SetTranslation_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 237 · function

```
FRigUnit_SetTranslation_Execute()
```

AST · строки 237–243

```
239 Объявляет — FTransform Transform = FTransform::Identity;
240 Вызывает FRigUnit_GetTransform::StaticExecute(ExecuteContext, Item, Space, bInitial, Transform, CachedIndex)
241 Вызывает Transform.SetLocation(Value)
242 Вызывает FRigUnit_SetTransform::StaticExecute(ExecuteContext, Item, Space, bInitial, Transform, Weight, bPropagateToChildren, CachedIndex)
```

<a id="sym-38017"></a>

## FRigUnit_SetRotation::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 245 · function

```
FString FRigUnit_SetRotation::GetUnitLabel() const
```

AST · строки 245–249

```
247 Объявляет — FString Type = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)Item.Type).ToString();
248 Возвращает FString::Printf(TEXT("Set Rotation - %s"), *Type)
```

<a id="sym-38018"></a>

## FRigUnit_SetRotation::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 253 · function

```
bool FRigUnit_SetRotation::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 253–284

```
255 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
256 Если (Hierarchy == nullptr)
258   Возвращает false
261 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetRotation, Value))
263   Если (Space == ERigVMTransformSpace::LocalSpace)
265     Объявляет — const FTransform ParentTransform = Hierarchy->GetParentTransform(Item, false);
266     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
268   Иначе
270     Объявляет — FTransform OffsetTransform = FTransform::Identity;
271     Вызывает OffsetTransform.SetTranslation(Hierarchy->GetGlobalTransform(Item, false).GetTranslation())
272     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, false)
274   Объявляет — FTransform Transform = FTransform::Identity;
275   Вызывает Transform.SetRotation(Value)
276   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Transform, false)
277   Если (!InInfo->bInitialized)
279     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Transform, true)
281   Возвращает true
283 Возвращает FRigUnitMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38019"></a>

## FRigUnit_SetRotation::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 286 · function

```
bool FRigUnit_SetRotation::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 286–307

```
288 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
289 Если (Hierarchy == nullptr)
291   Возвращает false
294 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetRotation, Value))
296   Если (Space == ERigVMTransformSpace::LocalSpace)
298     Записывает в Value значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetRotation()
300   Иначе
302     Записывает в Value значение Hierarchy->GetGlobalTransform(InInfo->ControlKey, false).GetRotation()
304   Возвращает true
306 Возвращает FRigUnitMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38020"></a>

## FRigUnit_SetRotation_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 311 · function

```
FRigUnit_SetRotation_Execute()
```

AST · строки 311–317

```
313 Объявляет — FTransform Transform = FTransform::Identity;
314 Вызывает FRigUnit_GetTransform::StaticExecute(ExecuteContext, Item, Space, bInitial, Transform, CachedIndex)
315 Вызывает Transform.SetRotation(Value)
316 Вызывает FRigUnit_SetTransform::StaticExecute(ExecuteContext, Item, Space, bInitial, Transform, Weight, bPropagateToChildren, CachedIndex)
```

<a id="sym-38021"></a>

## FRigUnit_SetScale::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 319 · function

```
FString FRigUnit_SetScale::GetUnitLabel() const
```

AST · строки 319–323

```
321 Объявляет — FString Type = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)Item.Type).ToString();
322 Возвращает FString::Printf(TEXT("Set Scale - %s"), *Type)
```

<a id="sym-38022"></a>

## FRigUnit_SetScale::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 327 · function

```
bool FRigUnit_SetScale::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 327–358

```
329 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
330 Если (Hierarchy == nullptr)
332   Возвращает false
335 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetScale, Scale))
337   Если (Space == ERigVMTransformSpace::LocalSpace)
339     Объявляет — const FTransform ParentTransform = Hierarchy->GetParentTransform(Item, false);
340     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
342   Иначе
344     Объявляет — FTransform OffsetTransform = FTransform::Identity;
345     Вызывает OffsetTransform.SetTranslation(Hierarchy->GetGlobalTransform(Item, false).GetTranslation())
346     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, false)
348   Объявляет — FTransform Transform = FTransform::Identity;
349   Вызывает Transform.SetScale3D(Scale)
350   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Transform, false)
351   Если (!InInfo->bInitialized)
353     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, Transform, true)
355   Возвращает true
357 Возвращает FRigUnitMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38023"></a>

## FRigUnit_SetScale::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 360 · function

```
bool FRigUnit_SetScale::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 360–381

```
362 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
363 Если (Hierarchy == nullptr)
365   Возвращает false
368 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetScale, Scale))
370   Если (Space == ERigVMTransformSpace::LocalSpace)
372     Записывает в Scale значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetScale3D()
374   Иначе
376     Записывает в Scale значение Hierarchy->GetGlobalTransform(InInfo->ControlKey, false).GetScale3D()
378   Возвращает true
380 Возвращает FRigUnitMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38024"></a>

## FRigUnit_SetScale_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 385 · function

```
FRigUnit_SetScale_Execute()
```

AST · строки 385–391

```
387 Объявляет — FTransform Transform = FTransform::Identity;
388 Вызывает FRigUnit_GetTransform::StaticExecute(ExecuteContext, Item, Space, bInitial, Transform, CachedIndex)
389 Вызывает Transform.SetScale3D(Scale)
390 Вызывает FRigUnit_SetTransform::StaticExecute(ExecuteContext, Item, Space, bInitial, Transform, Weight, bPropagateToChildren, CachedIndex)
```

<a id="sym-38025"></a>

## FRigUnit_SetTransformArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 394 · function

```
FRigUnit_SetTransformArray_Execute()
```

Передаёт управление FRigUnit_SetTransformItemArray::StaticExecute с аргументами ExecuteContext, Items.Keys, Space, bInitial, Transforms, Weight, bPropagateToChildren, CachedIndex. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает FRigUnit_SetTransformItemArray::StaticExecute(ExecuteContext, Items.Keys, Space, bInitial, Transforms, Weight, bPropagateToChildren, CachedIndex)
```

<a id="sym-38026"></a>

## FRigUnit_SetTransformArray::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 399 · function

```
FRigVMStructUpgradeInfo FRigUnit_SetTransformArray::GetUpgradeInfo() const
```

AST · строки 399–410

```
401 Объявляет — FRigUnit_SetTransformItemArray NewNode;
402 Записывает в NewNode.Items значение Items.GetKeys()
403 Записывает в NewNode.Space значение Space
404 Записывает в NewNode.bInitial значение bInitial
405 Записывает в NewNode.Transforms значение Transforms
406 Записывает в NewNode.Weight значение Weight
407 Записывает в NewNode.bPropagateToChildren значение bPropagateToChildren
409 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38027"></a>

## FRigUnit_SetTransformItemArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_SetTransform.cpp, строка 412 · function

```
FRigUnit_SetTransformItemArray_Execute()
```

AST с фрагментами · строки 412–432

```
414 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
416 Если (CachedIndex.Num() != Items.Num())
418   Вызывает CachedIndex.Reset()
419   Вызывает CachedIndex.SetNum(Items.Num())
422 Если (Transforms.Num() != Items.Num())
424   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("The number of transforms (%d) doesn't match the size of the collection (%d)."), Transforms.Num(), Items.Num())
425   Завершает вызов без значения
428 Цикл — for(int32 Index=0;Index<Items.Num();Index++)
430   Вызывает FRigUnit_SetTransform::StaticExecute(ExecuteContext, Items[Index], Space, bInitial, Transforms[Index], Weight, bPropagateToChildren, CachedIndex[Index])
```

<a id="sym-38028"></a>

## FRigUnit_UnsetCurveValue_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_UnsetCurveValue.cpp, строка 8 · function

```
FRigUnit_UnsetCurveValue_Execute()
```

AST с фрагментами · строки 8–20

```
10 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
11 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
12 Если (Hierarchy)
14   Объявляет — const FRigElementKey Key(Curve, ERigElementType::Curve);
15   Если (CachedCurveIndex.UpdateCache(Key, Hierarchy))
17     Вызывает Hierarchy->UnsetCurveValueByIndex(CachedCurveIndex)
```

<a id="sym-38029"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_UnsetCurveValue.cpp, строка 25 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_UnsetCurveValue)
```

AST · строки 25–36

```
27 Объявляет — const FRigElementKey Curve = Controller->AddCurve(TEXT("Curve"), 0.f);
29 Вызывает Hierarchy->ResetCurveValues()
30 Записывает в Unit.Curve значение TEXT("Curve")
31 Вызывает Execute()
33 Вызывает AddErrorIfFalse(!Hierarchy->IsCurveValueSet(Curve), TEXT("unexpected value"))
35 Возвращает true
```

<a id="sym-38030"></a>

## FRigUnit_ToWorldSpace_Transform_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_WorldSpace.cpp, строка 8 · function

```
FRigUnit_ToWorldSpace_Transform_Execute()
```

AST с фрагментами · строки 8–12

```
10 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией World = с ExecuteContext.ToWorldSpace(Value)
```

<a id="sym-38031"></a>

## FRigUnit_ToRigSpace_Transform_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_WorldSpace.cpp, строка 14 · function

```
FRigUnit_ToRigSpace_Transform_Execute()
```

AST с фрагментами · строки 14–18

```
16 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией Global = с ExecuteContext.ToVMSpace(Value)
```

<a id="sym-38032"></a>

## FRigUnit_ToWorldSpace_Location_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_WorldSpace.cpp, строка 20 · function

```
FRigUnit_ToWorldSpace_Location_Execute()
```

AST с фрагментами · строки 20–24

```
22 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией World = с ExecuteContext.ToWorldSpace(Value)
```

<a id="sym-38033"></a>

## FRigUnit_ToRigSpace_Location_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_WorldSpace.cpp, строка 26 · function

```
FRigUnit_ToRigSpace_Location_Execute()
```

AST с фрагментами · строки 26–30

```
28 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией Global = с ExecuteContext.ToVMSpace(Value)
```

<a id="sym-38034"></a>

## FRigUnit_ToWorldSpace_Rotation_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_WorldSpace.cpp, строка 32 · function

```
FRigUnit_ToWorldSpace_Rotation_Execute()
```

AST с фрагментами · строки 32–36

```
34 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией World = с ExecuteContext.ToWorldSpace(Value)
```

<a id="sym-38035"></a>

## FRigUnit_ToRigSpace_Rotation_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Hierarchy/RigUnit_WorldSpace.cpp, строка 38 · function

```
FRigUnit_ToRigSpace_Rotation_Execute()
```

AST с фрагментами · строки 38–42

```
40 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией Global = с ExecuteContext.ToVMSpace(Value)
```

<a id="sym-38036"></a>

## FRigUnit_BoneHarmonics_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.cpp, строка 10 · function

```
FRigUnit_BoneHarmonics_Execute()
```

AST · строки 10–35

```
12 Объявляет — TArray<FRigUnit_Harmonics_TargetItem> Targets;
13 Цикл — for(int32 BoneIndex = 0;BoneIndex<Bones.Num();BoneIndex++)
15   Объявляет — FRigUnit_Harmonics_TargetItem Target;
16   Записывает в Target.Item значение FRigElementKey(Bones[BoneIndex].Bone, ERigElementType::Bone)
17   Записывает в Target.Ratio значение Bones[BoneIndex].Ratio
18   Вызывает Targets.Add(Target)
22 Вызывает FRigUnit_ItemHarmonics::StaticExecute( ExecuteContext, Targets, WaveSpeed, WaveFrequency, WaveAmplitude, WaveOffset, WaveNoise, WaveEase, WaveMinimum, WaveMaximum, RotationOrder, WorkData)
```

<a id="sym-38037"></a>

## FRigUnit_BoneHarmonics::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.cpp, строка 37 · function

```
FRigVMStructUpgradeInfo FRigUnit_BoneHarmonics::GetUpgradeInfo() const
```

AST · строки 37–67

```
39 Объявляет — FRigUnit_ItemHarmonics NewNode;
41 Цикл — for(int32 BoneIndex = 0;BoneIndex<Bones.Num();BoneIndex++)
43   Объявляет — FRigUnit_Harmonics_TargetItem Target;
44   Записывает в Target.Item значение FRigElementKey(Bones[BoneIndex].Bone, ERigElementType::Bone)
45   Записывает в Target.Ratio значение Bones[BoneIndex].Ratio
46   Вызывает NewNode.Targets.Add(Target)
49 Записывает в NewNode.WaveSpeed значение WaveSpeed
50 Записывает в NewNode.WaveFrequency значение WaveFrequency
51 Записывает в NewNode.WaveAmplitude значение WaveAmplitude
52 Записывает в NewNode.WaveOffset значение WaveOffset
53 Записывает в NewNode.WaveNoise значение WaveNoise
54 Записывает в NewNode.WaveEase значение WaveEase
55 Записывает в NewNode.WaveMinimum значение WaveMinimum
56 Записывает в NewNode.WaveMaximum значение WaveMaximum
57 Записывает в NewNode.RotationOrder значение RotationOrder
59 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
60 Цикл — for(int32 BoneIndex = 0;BoneIndex<Bones.Num();BoneIndex++)
62   Вызывает Info.AddRemappedPin( FString::Printf(TEXT("Bones.%d.Bone"), BoneIndex), FString::Printf(TEXT("Targets.%d.Item.Name"), BoneIndex))
66 Возвращает Info
```

<a id="sym-38038"></a>

## FRigUnit_ItemHarmonics_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.cpp, строка 69 · function

```
FRigUnit_ItemHarmonics_Execute()
```

AST с фрагментами · строки 69–131

```
71 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
72 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
73 Если (Hierarchy == nullptr)
75   Завершает вызов без значения
78 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
79 Объявляет — FVector& WaveTime = WorkData.WaveTime;
81 Если (CachedItems.Num() != Targets.Num())
83   Вызывает CachedItems.Reset(Targets.Num())
85   Записывает в WaveTime значение FVector::ZeroVector
87   Если (CachedItems.IsEmpty())
88     Цикл — for (int32 ItemIndex = 0; ItemIndex < Targets.Num(); ItemIndex++)
90       Объявляет — FCachedRigElement CachedItem(Targets[ItemIndex].Item, Hierarchy);
91       Если (!CachedItem.IsValid())
93         Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Item not found."))
95       Вызывает CachedItems.Add(CachedItem)
99 Цикл — for (int32 ItemIndex = 0; ItemIndex < CachedItems.Num(); ItemIndex++)
101   Если (CachedItems[ItemIndex].IsValid())
103     Объявляет — float Ease = FMath::Clamp<float>(Targets[ItemIndex].Ratio, 0.f, 1.f);
104     Записывает в Ease значение FControlRigMathLibrary::EaseFloat(Ease, WaveEase)
105     Записывает в Ease значение FMath::Lerp<float>(WaveMinimum, WaveMaximum, Ease)
107     Объявляет — FVector U = WaveTime + WaveFrequency * Targets[ItemIndex].Ratio;
109     Объявляет — FVector Noise;
110     Записывает в Noise.X значение FMath::PerlinNoise1D(U.X + 132.4f)
111     Записывает в Noise.Y значение FMath::PerlinNoise1D(U.Y + 9.2f)
112     Записывает в Noise.Z значение FMath::PerlinNoise1D(U.Z + 217.9f)
113     Записывает в Noise значение Noise * WaveNoise * 2.f
114     Записывает в U значение U + Noise
116     Объявляет — FVector Angles;
117     Записывает в Angles.X значение FMath::Sin(U.X + WaveOffset.X)
118     Записывает в Angles.Y значение FMath::Sin(U.Y + WaveOffset.Y)
119     Записывает в Angles.Z значение FMath::Sin(U.Z + WaveOffset.Z)
120     Записывает в Angles значение Angles * WaveAmplitude * Ease
122     Объявляет — FQuat Rotation = AnimationCore::QuatFromEuler(Angles, RotationOrder);
124     Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(CachedItems[ItemIndex]);
125     Вызывает Transform.SetRotation(Transform.GetRotation() * Rotation)
126     Вызывает Hierarchy->SetGlobalTransform(CachedItems[ItemIndex], Transform)
130 Обновляет WaveTime операцией += с WaveSpeed * ExecuteContext.GetDeltaTime()
```

<a id="sym-38039"></a>

## FRigUnit_ChainHarmonics_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.cpp, строка 9 · function

```
FRigUnit_ChainHarmonics_Execute()
```

AST · строки 9–22

```
11 Вызывает FRigUnit_ChainHarmonicsPerItem::StaticExecute( ExecuteContext, FRigElementKey(ChainRoot, ERigElementType::Bone), Speed, Reach, Wave, WaveCurve, Pendulum, bDrawDebug, DrawWorldOffset, WorkData)
```

<a id="sym-38040"></a>

## FRigUnit_ChainHarmonics::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.cpp, строка 24 · function

```
FRigVMStructUpgradeInfo FRigUnit_ChainHarmonics::GetUpgradeInfo() const
```

AST · строки 24–39

```
26 Объявляет — FRigUnit_ChainHarmonicsPerItem NewNode;
27 Записывает в NewNode.ChainRoot значение FRigElementKey(ChainRoot, ERigElementType::Bone)
28 Записывает в NewNode.Speed значение Speed
29 Записывает в NewNode.Reach значение Reach
30 Записывает в NewNode.Wave значение Wave
31 Записывает в NewNode.WaveCurve значение WaveCurve
32 Записывает в NewNode.Pendulum значение Pendulum
33 Записывает в NewNode.bDrawDebug значение bDrawDebug
34 Записывает в NewNode.DrawWorldOffset значение DrawWorldOffset
36 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
37 Вызывает Info.AddRemappedPin(TEXT("ChainRoot"), TEXT("ChainRoot.Name"))
38 Возвращает Info
```

<a id="sym-38041"></a>

## FRigUnit_ChainHarmonicsPerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.cpp, строка 41 · function

```
FRigUnit_ChainHarmonicsPerItem_Execute()
```

AST с фрагментами · строки 41–232

```
43 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
44 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
45 Если (Hierarchy == nullptr)
47   Завершает вызов без значения
50 Объявляет — FVector& Time = WorkData.Time;
51 Объявляет — TArray<FCachedRigElement>& Items = WorkData.Items;
52 Объявляет — TArray<float>& Ratio = WorkData.Ratio;
53 Объявляет — TArray<FVector>& LocalTip = WorkData.LocalTip;
54 Объявляет — TArray<FVector>& PendulumTip = WorkData.PendulumTip;
55 Объявляет — TArray<FVector>& PendulumPosition = WorkData.PendulumPosition;
56 Объявляет — TArray<FVector>& PendulumVelocity = WorkData.PendulumVelocity;
57 Объявляет — TArray<FVector>& HierarchyLine = WorkData.HierarchyLine;
58 Объявляет — TArray<FVector>& VelocityLines = WorkData.VelocityLines;
60 Если (Items.Num() == 0)
62   Если (!ChainRoot.IsValid())
64     Завершает вызов без значения
67   Вызывает Items.Add(FCachedRigElement(ChainRoot, Hierarchy))
69   Объявляет — TArray<FRigElementKey> Children = Hierarchy->GetChildren(Items.Last().GetKey());
70   Цикл с условием — while (Children.Num() > 0)
72     Вызывает Items.Add(FCachedRigElement(Children[0], Hierarchy))
73     Записывает в Children значение Hierarchy->GetChildren(Children[0])
76   Если (Items.Num() < 2)
78     Вызывает Items.Reset()
79     Завершает вызов без значения
82   Вызывает Ratio.SetNumZeroed(Items.Num())
83   Вызывает LocalTip.SetNumZeroed(Items.Num())
84   Вызывает PendulumTip.SetNumZeroed(Items.Num())
85   Вызывает PendulumPosition.SetNumZeroed(Items.Num())
86   Вызывает PendulumVelocity.SetNumZeroed(Items.Num())
87   Вызывает VelocityLines.SetNumZeroed(Items.Num() * 2)
89   Цикл — for (int32 Index = 0; Index < Items.Num(); Index++)
91     Записывает в Ratio[Index] значение float(Index) / float(Items.Num() - 1)
92     Записывает в LocalTip[Index] значение Hierarchy->GetLocalTransform(Items[Index]).GetLocation()
93     Записывает в PendulumPosition[Index] значение Hierarchy->GetGlobalTransform(Items[Index]).GetLocation()
96   Цикл — for (int32 Index = 0; Index < Items.Num() - 1; Index++)
98     Записывает в PendulumTip[Index] значение LocalTip[Index + 1]
100   Записывает в PendulumTip[PendulumTip.Num() - 1] значение PendulumTip[PendulumTip.Num() - 2]
102   Цикл — for (int32 Index = 0; Index < Items.Num(); Index++)
104     Записывает в PendulumPosition[Index] значение Hierarchy->GetGlobalTransform(Items[Index]).TransformPosition(PendulumTip[Index])
108 Если (Items.Num() < 2)
110   Завершает вызов без значения
113 Объявляет — FTransform ParentTransform = FTransform::Identity;
114 Объявляет — FRigElementKey ParentKey = Hierarchy->GetFirstParent(Items[0].GetKey());
115 Если (ParentKey.IsValid())
117   Записывает в ParentTransform значение Hierarchy->GetGlobalTransform(ParentKey)
120 Цикл — for (int32 Index = 0;Index < Items.Num(); Index++)
122   Объявляет — FTransform GlobalTransform = Hierarchy->GetLocalTransform(Items[Index]) * ParentTransform;
123   Объявляет — FQuat Rotation = GlobalTransform.GetRotation();
125   Если (Reach.bEnabled)
127     Объявляет — float Ease = FMath::Lerp<float>(Reach.ReachMinimum, Reach.ReachMaximum, Ratio[Index]);
127     Операция — ;
128     Записывает в Ease значение FControlRigMathLibrary::EaseFloat(Ease, Reach.ReachEase)
130     Объявляет — FVector Axis = Reach.ReachAxis;
131     Записывает в Axis значение ParentTransform.TransformVectorNoScale(Axis)
133     Объявляет — FVector ReachDirection = (Reach.ReachTarget - GlobalTransform.GetLocation()).GetSafeNormal();
134     Записывает в ReachDirection значение FMath::Lerp<FVector>(Axis, ReachDirection, Ease)
136     Объявляет — FQuat ReachRotation = FControlRigMathLibrary::FindQuatBetweenVectors(Axis, ReachDirection);
137     Записывает в Rotation значение (ReachRotation * Rotation).GetNormalized()
140   Если (Wave.bEnabled)
142     Объявляет — float Ease = FMath::Lerp<float>(Wave.WaveMinimum, Wave.WaveMaximum, Ratio[Index]);
142     Операция — ;
143     Записывает в Ease значение FControlRigMathLibrary::EaseFloat(Ease, Wave.WaveEase)
145     Объявляет — float Curve = WaveCurve.GetRichCurveConst()->Eval(Ratio[Index], 1.f);
147     Объявляет — FVector U = Time + Wave.WaveFrequency * Ratio[Index];
149     Объявляет — FVector Noise;
150     Записывает в Noise.X значение FMath::PerlinNoise1D(U.X + 132.4f)
151     Записывает в Noise.Y значение FMath::PerlinNoise1D(U.Y + 9.2f)
152     Записывает в Noise.Z значение FMath::PerlinNoise1D(U.Z + 217.9f)
153     Записывает в Noise значение Noise * Wave.WaveNoise * 2.f
154     Записывает в U значение U + Noise
156     Объявляет — FVector Angles;
157     Записывает в Angles.X значение FMath::Sin(U.X + Wave.WaveOffset.X)
158     Записывает в Angles.Y значение FMath::Sin(U.Y + Wave.WaveOffset.Y)
159     Записывает в Angles.Z значение FMath::Sin(U.Z + Wave.WaveOffset.Z)
160     Записывает в Angles значение Angles * Wave.WaveAmplitude * Ease * Curve
162     Записывает в Rotation значение Rotation * FQuat(FVector(1.f, 0.f, 0.f), Angles.X)
163     Записывает в Rotation значение Rotation * FQuat(FVector(0.f, 1.f, 0.f), Angles.Y)
164     Записывает в Rotation значение Rotation * FQuat(FVector(0.f, 0.f, 1.f), Angles.Z)
165     Записывает в Rotation значение Rotation.GetNormalized()
168   Если (Pendulum.bEnabled)
170     Объявляет — FQuat NonSimulatedRotation = Rotation;
172     Объявляет — float Ease = FMath::Lerp<float>(Pendulum.PendulumMinimum, Pendulum.PendulumMaximum, Ratio[Index]);
172     Операция — ;
173     Записывает в Ease значение FControlRigMathLibrary::EaseFloat(Ease, Pendulum.PendulumEase)
175     Объявляет — FVector Stiffness = LocalTip[Index];
176     Объявляет — FVector Upvector = Pendulum.UnwindAxis;
177     Объявляет — float Length = Stiffness.Size();
178     Записывает в Stiffness значение ParentTransform.TransformVectorNoScale(Stiffness)
179     Записывает в Upvector значение ParentTransform.TransformVectorNoScale(Upvector)
181     Объявляет — FVector Velocity = Pendulum.PendulumGravity;
182     Обновляет Velocity операцией += с Stiffness * Pendulum.PendulumStiffness
184     Если (ExecuteContext.GetDeltaTime() > 0.f)
186       Записывает в PendulumVelocity[Index] значение FMath::Lerp<FVector>(PendulumVelocity[Index], Velocity, FMath::Clamp<float>(Pendulum.PendulumBlend, 0.f, 0.999f))
187       Записывает в PendulumVelocity[Index] значение PendulumVelocity[Index] * Pendulum.PendulumDrag
189       Объявляет — FVector PrevPosition = PendulumPosition[Index];
190       Записывает в PendulumPosition[Index] значение PendulumPosition[Index] + PendulumVelocity[Index] * ExecuteContext.GetDeltaTime()
191       Записывает в PendulumPosition[Index] значение GlobalTransform.GetLocation() + (PendulumPosition[Index] - GlobalTransform.GetLocation()).GetSafeNormal() * Length
192       Записывает в PendulumVelocity[Index] значение (PendulumPosition[Index] - PrevPosition) / ExecuteContext.GetDeltaTime()
195     Записывает в VelocityLines[Index * 2 + 0] значение PendulumPosition[Index]
196     Записывает в VelocityLines[Index * 2 + 1] значение PendulumPosition[Index] + PendulumVelocity[Index] * 0.1f
198     Объявляет — FQuat PendulumRotation = FControlRigMathLibrary::FindQuatBetweenVectors(Rotation.RotateVector(LocalTip[Index]), PendulumPosition[Index] - GlobalTransform.GetLocation());
199     Записывает в Rotation значение (PendulumRotation * Rotation).GetNormalized()
201     Объявляет — float Unwind = FMath::Lerp<float>(Pendulum.UnwindMinimum, Pendulum.UnwindMaximum, Ratio[Index]);
202     Объявляет — FVector CurrentUpvector = Rotation.RotateVector(Pendulum.UnwindAxis);
203     Записывает в CurrentUpvector значение CurrentUpvector - FVector::DotProduct(CurrentUpvector, Rotation.RotateVector(LocalTip[Index]).GetSafeNormal())
204     Записывает в CurrentUpvector значение FMath::Lerp<FVector>(Upvector, CurrentUpvector, Unwind)
205     Объявляет — FQuat UnwindRotation = FControlRigMathLibrary::FindQuatBetweenVectors(CurrentUpvector, Upvector);
206     Записывает в Rotation значение (UnwindRotation * Rotation).GetNormalized()
208     Записывает в Rotation значение FQuat::Slerp(NonSimulatedRotation, Rotation, FMath::Clamp<float>(Ease, 0.f, 1.f))
211   Вызывает GlobalTransform.SetRotation(Rotation)
212   Вызывает Hierarchy->SetGlobalTransform(Items[Index], GlobalTransform)
213   Записывает в ParentTransform значение GlobalTransform
216 Записывает в Time значение Time + Speed * ExecuteContext.GetDeltaTime()
218 Если (ExecuteContext.GetDrawInterface() != nullptr && bDrawDebug)
220   Вызывает HierarchyLine.SetNum(Items.Num())
221   Цикл — for (int32 Index = 0; Index < Items.Num(); Index++)
223     Записывает в HierarchyLine[Index] значение Hierarchy->GetGlobalTransform(Items[Index]).GetLocation()
226   Вызывает ExecuteContext.GetDrawInterface()->DrawLineStrip(DrawWorldOffset, HierarchyLine, FLinearColor::Yellow, 0.f)
227   Вызывает ExecuteContext.GetDrawInterface()->DrawLines(DrawWorldOffset, VelocityLines, FLinearColor(0.3f, 0.3f, 1.f), 0.f)
228   Вызывает ExecuteContext.GetDrawInterface()->DrawPoints(DrawWorldOffset, PendulumPosition, 3.f, FLinearColor::Blue)
229   Завершает вызов без значения
```

<a id="sym-38042"></a>

## FRigUnit_AimBoneMath_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 10 · function

```
FRigUnit_AimBoneMath_Execute()
```

AST с фрагментами · строки 10–159

```
12 Обновляет DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() операцией Result = с InputTransform
16 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
17 Если (Hierarchy == nullptr)
19   Завершает вызов без значения
22 Если (!bIsInitialized)
24   Вызывает PrimaryCachedSpace.Reset()
25   Вызывает SecondaryCachedSpace.Reset()
26   Записывает в bIsInitialized значение true
29 Если ((Weight <= SMALL_NUMBER) || (Primary.Weight <= SMALL_NUMBER && Secondary.Weight <= SMALL_NUMBER))
31   Завершает вызов без значения
34 Если (Primary.Weight > SMALL_NUMBER)
36   Объявляет — FVector Target = Primary.Target;
38   Если (PrimaryCachedSpace.UpdateCache(Primary.Space, Hierarchy))
40     Объявляет — FTransform Space = Hierarchy->GetGlobalTransform(PrimaryCachedSpace);
41     Если (Primary.Kind == EControlRigVectorKind::Direction)
43       Записывает в Target значение Space.TransformVectorNoScale(Target)
45     Иначе
47       Записывает в Target значение Space.TransformPositionNoScale(Target)
51   Если (ExecuteContext.GetDrawInterface() != nullptr && DebugSettings.bEnabled)
53     Объявляет — const FLinearColor Color = FLinearColor(0.f, 1.f, 1.f, 1.f);
54     Если (Primary.Kind == EControlRigVectorKind::Direction)
56       Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, Result.GetLocation(), Result.GetLocation() + Target * DebugSettings.Scale, Color)
58     Иначе
60       Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, Result.GetLocation(), Target, Color)
61       Вызывает ExecuteContext.GetDrawInterface()->DrawBox(DebugSettings.WorldOffset, FTransform(FQuat::Identity, Target, FVector(1.f, 1.f, 1.f) * DebugSettings.Scale * 0.1f), Color)
65   Если (Primary.Kind == EControlRigVectorKind::Location)
67     Записывает в Target значение Target - Result.GetLocation()
70   Если (!Target.IsNearlyZero() && !Primary.Axis.IsNearlyZero())
72     Записывает в Target значение Target.GetSafeNormal()
73     Объявляет — FVector Axis = Result.TransformVectorNoScale(Primary.Axis).GetSafeNormal();
74     Объявляет — float T = Primary.Weight * Weight;
75     Если (T < 1.f - SMALL_NUMBER)
77       Записывает в Target значение FMath::Lerp<FVector>(Axis, Target, T).GetSafeNormal()
79     Объявляет — FQuat Rotation = FControlRigMathLibrary::FindQuatBetweenVectors(Axis, Target);
80     Вызывает Result.SetRotation((Rotation * Result.GetRotation()).GetNormalized())
82   Иначе
84     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Invalid primary target."))
88 Если (Secondary.Weight > SMALL_NUMBER)
90   Объявляет — FVector Target = Secondary.Target;
92   Если (SecondaryCachedSpace.UpdateCache(Secondary.Space, Hierarchy))
94     Объявляет — FTransform Space = Hierarchy->GetGlobalTransform(SecondaryCachedSpace);
95     Если (Secondary.Kind == EControlRigVectorKind::Direction)
97       Записывает в Target значение Space.TransformVectorNoScale(Target)
99     Иначе
101       Записывает в Target значение Space.TransformPositionNoScale(Target)
105   Если (ExecuteContext.GetDrawInterface() != nullptr && DebugSettings.bEnabled)
107     Объявляет — const FLinearColor Color = FLinearColor(0.f, 0.2f, 1.f, 1.f);
108     Если (Secondary.Kind == EControlRigVectorKind::Direction)
110       Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, Result.GetLocation(), Result.GetLocation() + Target * DebugSettings.Scale, Color)
112     Иначе
114       Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, Result.GetLocation(), Target, Color)
115       Вызывает ExecuteContext.GetDrawInterface()->DrawBox(DebugSettings.WorldOffset, FTransform(FQuat::Identity, Target, FVector(1.f, 1.f, 1.f) * DebugSettings.Scale * 0.1f), Color)
119   Если (Secondary.Kind == EControlRigVectorKind::Location)
121     Записывает в Target значение Target - Result.GetLocation()
124   Объявляет — FVector PrimaryAxis = Primary.Axis;
125   Если (!PrimaryAxis.IsNearlyZero())
127     Записывает в PrimaryAxis значение Result.TransformVectorNoScale(Primary.Axis).GetSafeNormal()
128     Записывает в Target значение Target - FVector::DotProduct(Target, PrimaryAxis) * PrimaryAxis
131   Если (!Target.IsNearlyZero() && !Secondary.Axis.IsNearlyZero())
133     Записывает в Target значение Target.GetSafeNormal()
135     Объявляет — FVector Axis = Result.TransformVectorNoScale(Secondary.Axis).GetSafeNormal();
136     Объявляет — float T = Secondary.Weight * Weight;
137     Если (T < 1.f - SMALL_NUMBER)
139       Записывает в Target значение FMath::Lerp<FVector>(Axis, Target, T).GetSafeNormal()
142     Объявляет — FQuat Rotation;
143     Если (FVector::DotProduct(Axis,Target) + 1.f < SMALL_NUMBER && !PrimaryAxis.IsNearlyZero())
146       Записывает в Rotation значение FQuat(PrimaryAxis, PI)
148     Иначе
150       Записывает в Rotation значение FControlRigMathLibrary::FindQuatBetweenVectors(Axis, Target)
152     Вызывает Result.SetRotation((Rotation * Result.GetRotation()).GetNormalized())
154   Иначе
156     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Invalid secondary target."))
```

<a id="sym-38043"></a>

## FRigUnit_AimBone_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 161 · function

```
FRigUnit_AimBone_Execute()
```

AST · строки 161–188

```
163 Объявляет — FRigUnit_AimItem_Target PrimaryTargetItem;
164 Записывает в PrimaryTargetItem.Weight значение Primary.Weight
165 Записывает в PrimaryTargetItem.Axis значение Primary.Axis
166 Записывает в PrimaryTargetItem.Target значение Primary.Target
167 Записывает в PrimaryTargetItem.Kind значение Primary.Kind
168 Записывает в PrimaryTargetItem.Space значение FRigElementKey(Primary.Space, ERigElementType::Bone)
170 Объявляет — FRigUnit_AimItem_Target SecondaryTargetItem;
171 Записывает в SecondaryTargetItem.Weight значение Secondary.Weight
172 Записывает в SecondaryTargetItem.Axis значение Secondary.Axis
173 Записывает в SecondaryTargetItem.Target значение Secondary.Target
174 Записывает в SecondaryTargetItem.Kind значение Secondary.Kind
175 Записывает в SecondaryTargetItem.Space значение FRigElementKey(Secondary.Space, ERigElementType::Bone)
177 Вызывает FRigUnit_AimItem::StaticExecute( ExecuteContext, FRigElementKey(Bone, ERigElementType::Bone), PrimaryTargetItem, SecondaryTargetItem, Weight, DebugSettings, CachedBoneIndex, PrimaryCachedSpace, SecondaryCachedSpace, bIsInitialized)
```

<a id="sym-38044"></a>

## FRigUnit_AimBone::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 190 · function

```
FRigVMStructUpgradeInfo FRigUnit_AimBone::GetUpgradeInfo() const
```

AST · строки 190–212

```
192 Объявляет — FRigUnit_AimItem NewNode;
193 Записывает в NewNode.Item значение FRigElementKey(Bone, ERigElementType::Bone)
194 Записывает в NewNode.Primary.Weight значение Primary.Weight
195 Записывает в NewNode.Primary.Axis значение Primary.Axis
196 Записывает в NewNode.Primary.Target значение Primary.Target
197 Записывает в NewNode.Primary.Kind значение Primary.Kind
198 Записывает в NewNode.Primary.Space значение FRigElementKey(Primary.Space, ERigElementType::Bone)
199 Записывает в NewNode.Secondary.Weight значение Secondary.Weight
200 Записывает в NewNode.Secondary.Axis значение Secondary.Axis
201 Записывает в NewNode.Secondary.Target значение Secondary.Target
202 Записывает в NewNode.Secondary.Kind значение Secondary.Kind
203 Записывает в NewNode.Secondary.Space значение FRigElementKey(Secondary.Space, ERigElementType::Bone)
204 Записывает в NewNode.Weight значение Weight
205 Записывает в NewNode.DebugSettings значение DebugSettings
207 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
208 Вызывает Info.AddRemappedPin(TEXT("Bone"), TEXT("Item.Name"))
209 Вызывает Info.AddRemappedPin(TEXT("Primary.Space"), TEXT("Primary.Space.Name"))
210 Вызывает Info.AddRemappedPin(TEXT("Secondary.Space"), TEXT("Secondary.Space.Name"))
211 Возвращает Info
```

<a id="sym-38045"></a>

## FRigUnit_AimItem::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 216 · function

```
bool FRigUnit_AimItem::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

AST · строки 216–225

```
218 Объявляет — static TArray<FRigDirectManipulationTarget> Targets = { { TEXT("Primary Target"), ERigControlType::Position }, { TEXT("Secondary Target"), ERigControlType::Position }, { TEXT("Resulting Transform"), ERigControlType::EulerTransform } };
223 Вызывает InOutTargets.Append(Targets)
224 Возвращает true
```

<a id="sym-38046"></a>

## FRigUnit_AimItem::GetPinsForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 227 · function

```
TArray<const URigVMPin * > FRigUnit_AimItem::GetPinsForDirectManipulation(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

AST · строки 227–253

```
229 Если (InTarget.Name == TEXT("Primary Target"))
231   Возвращает { InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Primary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Kind)), InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Primary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Target)), }
236 Если (InTarget.Name == TEXT("Secondary Target"))
238   Возвращает { InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Secondary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Kind)), InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Secondary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Target)), }
243 Если (InTarget.Name == TEXT("Resulting Transform"))
245   Возвращает { InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Primary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Target)), InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Secondary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Target)), InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Primary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Kind)), InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem, Secondary))->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AimItem_Target, Kind)), }
252 Возвращает FRigUnit_HighlevelBaseMutable::GetPinsForDirectManipulation(InNode, InTarget)
```

<a id="sym-38047"></a>

## FRigUnit_AimItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 255 · function

```
bool FRigUnit_AimItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 255–317

```
257 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
258 Если (Hierarchy == nullptr)
260   Возвращает false
263 Если (InInfo->Target.Name == TEXT("Primary Target"))
265   Объявляет — const FTransform ParentTransform = Hierarchy->GetGlobalTransform(Primary.Space, false);
266   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
267   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Primary.Target), false)
268   Если (!InInfo->bInitialized)
270     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Primary.Target), true)
272   Возвращает true
274 Если (InInfo->Target.Name == TEXT("Secondary Target"))
276   Объявляет — const FTransform ParentTransform = Hierarchy->GetGlobalTransform(Secondary.Space, false);
277   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
278   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Secondary.Target), false)
279   Если (!InInfo->bInitialized)
281     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(Primary.Target), true)
283   Возвращает true
285 Если (InInfo->Target.Name == TEXT("Resulting Transform"))
288   Вызывает Execute(InContext)
290   Объявляет — const FTransform ItemTransform = Hierarchy->GetGlobalTransform(CachedItem);
292   Если (!InInfo->bInitialized)
294     Записывает в InInfo->OffsetTransform значение ItemTransform
296     Объявляет — const FTransform PrimaryParentTransform = Hierarchy->GetGlobalTransform(Primary.Space, false);
297     Объявляет — const FTransform SecondaryParentTransform = Hierarchy->GetGlobalTransform(Secondary.Space, false);
298     Записывает в InInfo->Transforms значение { FTransform(Primary.Target), FTransform(Secondary.Target) }
299     Записывает в InInfo->Transforms[0] значение InInfo->Transforms[0] * PrimaryParentTransform
300     Записывает в InInfo->Transforms[1] значение InInfo->Transforms[1] * SecondaryParentTransform
301     Записывает в InInfo->Transforms[0] значение InInfo->Transforms[0].GetRelativeTransform(ItemTransform)
302     Записывает в InInfo->Transforms[1] значение InInfo->Transforms[1].GetRelativeTransform(ItemTransform)
303     Вызывает InInfo->Transforms[0].NormalizeRotation()
304     Вызывает InInfo->Transforms[1].NormalizeRotation()
306     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, InInfo->OffsetTransform, false)
307     Вызывает Hierarchy->SetGlobalTransform(InInfo->ControlKey, FTransform::Identity, false)
308     Вызывает Hierarchy->SetGlobalTransform(InInfo->ControlKey, FTransform::Identity, true)
310   Иначе
312     Вызывает Hierarchy->SetGlobalTransform(InInfo->ControlKey, ItemTransform, false)
314   Возвращает true
316 Возвращает FRigUnit_HighlevelBaseMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38048"></a>

## FRigUnit_AimItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 319 · function

```
bool FRigUnit_AimItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 319–353

```
321 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
322 Если (Hierarchy == nullptr)
324   Возвращает false
327 Если (InInfo->Target.Name == TEXT("Primary Target"))
329   Записывает в Primary.Kind значение EControlRigVectorKind::Location
330   Записывает в Primary.Target значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetTranslation()
331   Возвращает true
333 Если (InInfo->Target.Name == TEXT("Secondary Target"))
335   Записывает в Primary.Kind значение EControlRigVectorKind::Location
336   Записывает в Secondary.Target значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetTranslation()
337   Возвращает true
339 Если (InInfo->Target.Name == TEXT("Resulting Transform"))
341   Записывает в Primary.Kind значение EControlRigVectorKind::Location
342   Записывает в Secondary.Kind значение EControlRigVectorKind::Location
343   Объявляет — const FTransform ControlTransform = Hierarchy->GetGlobalTransform(InInfo->ControlKey);
344   Объявляет — const FTransform GlobalPrimaryTransform = InInfo->Transforms[0] * ControlTransform;
345   Объявляет — const FTransform GlobalSecondaryTransform = InInfo->Transforms[1] * ControlTransform;
346   Объявляет — const FTransform LocalPrimaryTransform = GlobalPrimaryTransform.GetRelativeTransform(Hierarchy->GetGlobalTransform(Primary.Space));
347   Объявляет — const FTransform LocalSecondaryTransform = GlobalSecondaryTransform.GetRelativeTransform(Hierarchy->GetGlobalTransform(Secondary.Space));
348   Записывает в Primary.Target значение LocalPrimaryTransform.GetTranslation()
349   Записывает в Secondary.Target значение LocalSecondaryTransform.GetTranslation()
350   Возвращает true
352 Возвращает FRigUnit_HighlevelBaseMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38049"></a>

## FRigUnit_AimItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 357 · function

```
FRigUnit_AimItem_Execute()
```

AST с фрагментами · строки 357–400

```
359 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
360 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
361 Если (Hierarchy == nullptr)
363   Завершает вызов без значения
366 Если (!bIsInitialized)
368   Вызывает CachedItem.Reset()
369   Вызывает PrimaryCachedSpace.Reset()
370   Вызывает SecondaryCachedSpace.Reset()
371   Записывает в bIsInitialized значение true
374 Если (!CachedItem.UpdateCache(Item, Hierarchy))
376   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Item not found '%s'."), *Item.ToString())
377   Завершает вызов без значения
380 Если ((Weight <= SMALL_NUMBER) || (Primary.Weight <= SMALL_NUMBER && Secondary.Weight <= SMALL_NUMBER))
382   Завершает вызов без значения
385 Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(CachedItem);
387 Вызывает FRigUnit_AimBoneMath::StaticExecute( ExecuteContext, Transform, Primary, Secondary, Weight, Transform, DebugSettings, PrimaryCachedSpace, SecondaryCachedSpace, bIsInitialized)
399 Вызывает Hierarchy->SetGlobalTransform(CachedItem, Transform)
```

<a id="sym-38050"></a>

## FRigUnit_AimConstraintLocalSpaceOffset_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 403 · function

```
FRigUnit_AimConstraintLocalSpaceOffset_Execute()
```

AST с фрагментами · строки 403–670

```
405 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
407 Если (Weight < KINDA_SMALL_NUMBER)
409   Завершает вызов без значения
412 Если (!bIsInitialized)
414   Вызывает WorldUpSpaceCache.Reset()
415   Вызывает ChildCache.Reset()
416   Вызывает ParentCaches.Reset()
417   Записывает в bIsInitialized значение true
420 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
421 Если (Hierarchy)
423   Вызывает WorldUpSpaceCache.UpdateCache(WorldUp.Space, Hierarchy)
425   Если (!ChildCache.UpdateCache(Child, Hierarchy))
427     Завершает вызов без значения
430   Если (ParentCaches.Num() != Parents.Num())
432     Вызывает ParentCaches.SetNumZeroed(Parents.Num())
435   Объявляет — float OverallWeight = 0;
436   Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
438     Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
439     Если (!ParentCaches[ParentIndex].UpdateCache(Parent.Item, Hierarchy))
441       Переходит к следующей итерации — continue;
444     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
445     Если (ClampedWeight < KINDA_SMALL_NUMBER)
447       Переходит к следующей итерации — continue;
450     Обновляет OverallWeight операцией += с ClampedWeight
453   Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
455   Если (OverallWeight > KINDA_SMALL_NUMBER)
457     Объявляет — FTransform AdditionalOffsetTransform;
459     Объявляет — const bool bChildIsControl = Child.Type == ERigElementType::Control;
460     Если (bChildIsControl)
462       Если (FRigControlElement* ChildAsControlElement = Hierarchy->Get<FRigControlElement>(ChildCache))
464         Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::InitialLocal)
468     Объявляет — FQuat OffsetRotation = FQuat::Identity;
469     Если (bMaintainOffset)
471       Объявляет — FVector MixedInitialGlobalPosition = FVector::ZeroVector;
473       Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
475         Если (!ParentCaches[ParentIndex].IsValid())
477           Переходит к следующей итерации — continue;
480         Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
482         Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
483         Если (ClampedWeight < KINDA_SMALL_NUMBER)
485           Переходит к следующей итерации — continue;
488         Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
490         Объявляет — FTransform ParentInitialGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], true);
492         Обновляет MixedInitialGlobalPosition операцией += с ParentInitialGlobalTransform.GetLocation() * NormalizedWeight
496       Объявляет — FRigUnit_AimItem_Target Primary;
497       Записывает в Primary.Axis значение AimAxis
498       Записывает в Primary.Target значение MixedInitialGlobalPosition
499       Записывает в Primary.Kind значение EControlRigVectorKind::Location
500       Записывает в Primary.Space значение FRigElementKey()
501       Объявляет — FCachedRigElement PrimaryCachedSpace;
504       Объявляет — FRigUnit_AimItem_Target Secondary;
505       Записывает в Secondary.Axis значение UpAxis
507       Объявляет — FVector InitialWorldSpaceUp = WorldUp.Target;
509       Объявляет — FTransform SpaceInitialTransform = Hierarchy->GetInitialGlobalTransform(WorldUpSpaceCache);
510       Если (Secondary.Kind == EControlRigVectorKind::Direction)
512         Записывает в InitialWorldSpaceUp значение SpaceInitialTransform.TransformVectorNoScale(InitialWorldSpaceUp)
514       Иначе
516         Записывает в InitialWorldSpaceUp значение SpaceInitialTransform.TransformPositionNoScale(InitialWorldSpaceUp)
519       Записывает в Secondary.Target значение InitialWorldSpaceUp
520       Записывает в Secondary.Kind значение WorldUp.Kind
523       Записывает в Secondary.Space значение FRigElementKey()
524       Объявляет — FCachedRigElement SecondaryCachedSpace;
527       Объявляет — FTransform ChildInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(ChildCache);
528       Объявляет — FTransform InitialAimResult = ChildInitialGlobalTransform;
529       Объявляет — FRigUnit_AimBone_DebugSettings DummyDebugSettings;
530       Вызывает FRigUnit_AimBoneMath::StaticExecute( ExecuteContext, ChildInitialGlobalTransform, // optional Primary, Secondary, Weight, InitialAimResult, DummyDebugSettings, PrimaryCachedSpace, SecondaryCachedSpace, bIsInitialized)
542       Объявляет — FTransform ChildParentInitialGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, true);
543       Объявляет — FQuat MixedInitialLocalRotation = ChildParentInitialGlobalTransform.GetRotation().Inverse() * InitialAimResult.GetRotation();
545       Объявляет — FTransform ChildInitialLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, true);
548       Если (bChildIsControl)
550         Обновляет ChildInitialLocalTransform операцией *= с AdditionalOffsetTransform
553       Объявляет — FQuat ChildInitialLocalRotation = ChildInitialLocalTransform.GetRotation();
555       Записывает в OffsetRotation значение MixedInitialLocalRotation.Inverse() * ChildInitialLocalRotation
558     Объявляет — FVector MixedGlobalPosition = FVector::ZeroVector;
560     Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
562       Если (!ParentCaches[ParentIndex].IsValid())
564         Переходит к следующей итерации — continue;
567       Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
569       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
570       Если (ClampedWeight < KINDA_SMALL_NUMBER)
572         Переходит к следующей итерации — continue;
575       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
577       Объявляет — FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], false);
578       Обновляет MixedGlobalPosition операцией += с ParentCurrentGlobalTransform.GetLocation() * NormalizedWeight
582     Объявляет — FRigUnit_AimItem_Target Primary;
583     Записывает в Primary.Axis значение AimAxis
584     Записывает в Primary.Target значение MixedGlobalPosition
585     Записывает в Primary.Kind значение EControlRigVectorKind::Location
586     Записывает в Primary.Space значение FRigElementKey()
587     Объявляет — FCachedRigElement PrimaryCachedSpace;
591     Объявляет — FRigUnit_AimItem_Target Secondary;
592     Записывает в Secondary.Axis значение UpAxis
593     Записывает в Secondary.Target значение WorldUp.Target
594     Записывает в Secondary.Kind значение WorldUp.Kind
595     Записывает в Secondary.Space значение WorldUp.Space
597     Объявляет — FTransform ChildGlobalTransform = Hierarchy->GetGlobalTransform(ChildCache);
598     Объявляет — FTransform AimResult = ChildGlobalTransform;
599     Вызывает FRigUnit_AimBoneMath::StaticExecute( ExecuteContext, ChildGlobalTransform, // optional Primary, Secondary, Weight, AimResult, AdvancedSettings.DebugSettings, PrimaryCachedSpace, WorldUpSpaceCache, bIsInitialized)
612     Объявляет — FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, false);
613     Объявляет — FQuat MixedLocalRotation = ChildParentGlobalTransform.GetRotation().Inverse() * AimResult.GetRotation();
615     Если (bMaintainOffset)
617       Записывает в MixedLocalRotation значение MixedLocalRotation * OffsetRotation
620     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, false);
623     Если (bChildIsControl)
625       Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
628     Объявляет — FQuat FilteredMixedLocalRotation = MixedLocalRotation;
630     Если (!Filter.HasNoEffect())
632       Объявляет — FVector MixedEulerRotation = AnimationCore::EulerFromQuat(MixedLocalRotation, AdvancedSettings.RotationOrderForFilter);
634       Объявляет — FVector MixedEulerRotation2 = FControlRigMathLibrary::GetEquivalentEulerAngle(MixedEulerRotation, AdvancedSettings.RotationOrderForFilter);
636       Объявляет — FQuat ChildRotation = ChildCurrentLocalTransform.GetRotation();
637       Объявляет — FVector ChildEulerRotation = AnimationCore::EulerFromQuat(ChildRotation, AdvancedSettings.RotationOrderForFilter);
639       Объявляет — FVector ClosestMixedEulerRotation = FControlRigMathLibrary::ChooseBetterEulerAngleForAxisFilter(ChildEulerRotation, MixedEulerRotation, MixedEulerRotation2 );
641       Объявляет — FVector FilteredMixedEulerRotation;
642       Записывает в FilteredMixedEulerRotation.X значение Filter.bX ? ClosestMixedEulerRotation.X : ChildEulerRotation.X
643       Записывает в FilteredMixedEulerRotation.Y значение Filter.bY ? ClosestMixedEulerRotation.Y : ChildEulerRotation.Y
644       Записывает в FilteredMixedEulerRotation.Z значение Filter.bZ ? ClosestMixedEulerRotation.Z : ChildEulerRotation.Z
646       Записывает в FilteredMixedLocalRotation значение AnimationCore::QuatFromEuler(FilteredMixedEulerRotation, AdvancedSettings.RotationOrderForFilter)
649     Объявляет — FTransform FilteredMixedLocalTransform = ChildCurrentLocalTransform;
651     Вызывает FilteredMixedLocalTransform.SetRotation(FilteredMixedLocalRotation)
653     Объявляет — FTransform FinalLocalTransform = FilteredMixedLocalTransform;
655     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
657       Записывает в FinalLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, FinalLocalTransform, Weight)
660     Если (Child.Type == ERigElementType::Control)
663       Записывает в FinalLocalTransform значение FinalLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
664       Вызывает FinalLocalTransform.NormalizeRotation()
667     Вызывает Hierarchy->SetLocalTransform(ChildCache, FinalLocalTransform)
```

<a id="sym-38051"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_AimBone.cpp, строка 675 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_AimConstraintLocalSpaceOffset)
```

AST · строки 675–714

```
680 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
681 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform(FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
682 Объявляет — const FRigElementKey ChildTarget = Controller->AddBone(TEXT("ChildTarget"), FRigElementKey(TEXT("Child"), ERigElementType::Bone), FTransform(FVector(0.f, 10.f, 0.f)), false, ERigBoneType::User);
684 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform(FVector(10.f, 10.f, 10.f)), true, ERigBoneType::User);
685 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform(FVector(-10.f,10.f, 10.f)), true, ERigBoneType::User);
687 Записывает в Unit.AimAxis значение FVector(0,1, 0)
688 Записывает в Unit.UpAxis значение FVector(0, 0,1)
690 Записывает в Unit.Child значение Child
692 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
693 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
695 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
696 Записывает в Unit.bMaintainOffset значение false
698 Вызывает Execute()
699 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(1).GetTranslation().Equals(FVector(0 , 10.f * FMath::Cos(PI / 4), 10.f * FMath::Sin(PI / 4)), 0.01f), TEXT("unexpected translation for maintain offset off"))
702 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
703 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(FVector(10.f, 10.f, 20.f)))
704 Вызывает Hierarchy->SetGlobalTransform(3, FTransform(FVector(-10.f, 10.f, 20.f)))
705 Записывает в Unit.bMaintainOffset значение true
707 Вызывает Execute()
708 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(1).GetTranslation().Equals(FVector(0 , 9.487f, 3.162f), 0.01f), TEXT("unexpected translation for maintain offset on"))
713 Возвращает true
```

<a id="sym-38052"></a>

## FRigUnit_CCDIK_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_CCDIK.cpp, строка 9 · function

```
FRigUnit_CCDIK_Execute()
```

AST · строки 9–44

```
11 Объявляет — FRigElementKeyCollection Items;
12 Если (WorkData.CachedItems.Num() == 0)
14   Записывает в Items значение FRigElementKeyCollection::MakeFromChain( ExecuteContext.Hierarchy, FRigElementKey(StartBone, ERigElementType::Bone), FRigElementKey(EffectorBone, ERigElementType::Bone), false /* reverse */ )
23 Объявляет — TArray<FRigUnit_CCDIK_RotationLimitPerItem> RotationLimitsPerItem;
24 Цикл — for (int32 RotationLimitIndex = 0; RotationLimitIndex < RotationLimits.Num(); RotationLimitIndex++)
26   Объявляет — FRigUnit_CCDIK_RotationLimitPerItem RotationLimitPerItem;
27   Записывает в RotationLimitPerItem.Item значение FRigElementKey(RotationLimits[RotationLimitIndex].Bone, ERigElementType::Bone)
28   Записывает в RotationLimitPerItem.Limit значение RotationLimits[RotationLimitIndex].Limit
29   Вызывает RotationLimitsPerItem.Add(RotationLimitPerItem)
32 Вызывает FRigUnit_CCDIKPerItem::StaticExecute( ExecuteContext, Items, EffectorTransform, Precision, Weight, MaxIterations, bStartFromTail, BaseRotationLimit, RotationLimitsPerItem, bPropagateToChildren, WorkData)
```

<a id="sym-38053"></a>

## FRigUnit_CCDIK::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_CCDIK.cpp, строка 46 · function

```
FRigVMStructUpgradeInfo FRigUnit_CCDIK::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–50

```
49 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38054"></a>

## FRigUnit_CCDIKPerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_CCDIK.cpp, строка 52 · function

```
FRigUnit_CCDIKPerItem_Execute()
```

Передаёт управление FRigUnit_CCDIKItemArray::StaticExecute с аргументами ExecuteContext, Items.Keys, EffectorTransform, Precision, Weight, MaxIterations, bStartFromTail, BaseRotationLimit, RotationLimits, bPropagateToChildren, WorkData. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает FRigUnit_CCDIKItemArray::StaticExecute(ExecuteContext, Items.Keys, EffectorTransform, Precision, Weight, MaxIterations, bStartFromTail, BaseRotationLimit, RotationLimits, bPropagateToChildren, WorkData)
```

<a id="sym-38055"></a>

## FRigUnit_CCDIKPerItem::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_CCDIK.cpp, строка 57 · function

```
FRigVMStructUpgradeInfo FRigUnit_CCDIKPerItem::GetUpgradeInfo() const
```

AST · строки 57–71

```
59 Объявляет — FRigUnit_CCDIKItemArray NewNode;
60 Записывает в NewNode.Items значение Items.Keys
61 Записывает в NewNode.EffectorTransform значение EffectorTransform
62 Записывает в NewNode.Precision значение Precision
63 Записывает в NewNode.Weight значение Weight
64 Записывает в NewNode.MaxIterations значение MaxIterations
65 Записывает в NewNode.bStartFromTail значение bStartFromTail
66 Записывает в NewNode.BaseRotationLimit значение BaseRotationLimit
67 Записывает в NewNode.RotationLimits значение RotationLimits
68 Записывает в NewNode.bPropagateToChildren значение bPropagateToChildren
70 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38056"></a>

## FRigUnit_CCDIKItemArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_CCDIK.cpp, строка 73 · function

```
FRigUnit_CCDIKItemArray_Execute()
```

AST с фрагментами · строки 73–187

```
75 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
76 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
77 Если (Hierarchy == nullptr)
79   Завершает вызов без значения
82 Объявляет — TArray<FCCDIKChainLink>& Chain = WorkData.Chain;
83 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
84 Объявляет — TArray<int32>& RotationLimitIndex = WorkData.RotationLimitIndex;
85 Объявляет — TArray<float>& RotationLimitsPerItem = WorkData.RotationLimitsPerItem;
86 Объявляет — FCachedRigElement& CachedEffector = WorkData.CachedEffector;
88 Если ((RotationLimits.Num() != RotationLimitIndex.Num()) && (RotationLimitIndex.Num() > 0))
91   Вызывает CachedItems.Reset()
92   Вызывает RotationLimitIndex.Reset()
93   Вызывает RotationLimitsPerItem.Reset()
94   Вызывает CachedEffector.Reset()
97 Если (CachedItems.Num() == 0 && Items.Num() > 0)
99   Вызывает CachedItems.Add(FCachedRigElement(Hierarchy->GetFirstParent(Items[0]), Hierarchy))
101   Перебор — for (FRigElementKey Item : Items)
103     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
106   Записывает в CachedEffector значение CachedItems.Last()
107   Вызывает Chain.Reserve(CachedItems.Num())
109   Вызывает RotationLimitsPerItem.SetNumUninitialized(CachedItems.Num())
110   Перебор — for (const FRigUnit_CCDIK_RotationLimitPerItem& RotationLimit : RotationLimits)
112     Объявляет — FCachedRigElement BoneIndex(RotationLimit.Item, Hierarchy);
113     Объявляет — int32 BoneIndexInLookup = CachedItems.Find(BoneIndex);
114     Вызывает RotationLimitIndex.Add(BoneIndexInLookup)
117   Если (CachedItems.Num() < 2)
119     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("No bones found."))
123 Если (CachedItems.Num() > 1)
126   Вызывает Chain.Reset()
128   Цикл — for (int32 ChainIndex = 0; ChainIndex < CachedItems.Num(); ChainIndex++)
130     Объявляет — const FTransform& GlobalTransform = Hierarchy->GetGlobalTransform(CachedItems[ChainIndex]);
131     Объявляет — const FTransform& LocalTransform = Hierarchy->GetLocalTransform(CachedItems[ChainIndex]);
132     Вызывает Chain.Add(FCCDIKChainLink(GlobalTransform, LocalTransform, ChainIndex))
135   Перебор — for (float& Limit : RotationLimitsPerItem)
137     Записывает в Limit значение BaseRotationLimit
140   Цикл — for (int32 LimitIndex = 0; LimitIndex < RotationLimitIndex.Num(); LimitIndex++)
142     Если (RotationLimitIndex[LimitIndex] != INDEX_NONE)
144       Записывает в RotationLimitsPerItem[RotationLimitIndex[LimitIndex]] значение RotationLimits[LimitIndex].Limit
148   Объявляет — bool bBoneLocationUpdated = AnimationCore::SolveCCDIK(Chain, EffectorTransform.GetLocation(), Precision, MaxIterations, bStartFromTail, RotationLimits.Num() > 0, RotationLimitsPerItem);
151   Если (bBoneLocationUpdated)
153     Если (FMath::IsNearlyEqual(Weight, 1.f))
155       Цикл — for (int32 LinkIndex = 0; LinkIndex < CachedItems.Num(); LinkIndex++)
157         Объявляет — const FCCDIKChainLink& CurrentLink = Chain[LinkIndex];
158         Вызывает Hierarchy->SetGlobalTransform(CachedItems[LinkIndex], CurrentLink.Transform, bPropagateToChildren)
161     Иначе
163       Объявляет — float T = FMath::Clamp<float>(Weight, 0.f, 1.f);
165       Цикл — for (int32 LinkIndex = 0; LinkIndex < CachedItems.Num(); LinkIndex++)
167         Объявляет — const FCCDIKChainLink& CurrentLink = Chain[LinkIndex];
168         Объявляет — FTransform PreviousXfo = Hierarchy->GetGlobalTransform(CachedItems[LinkIndex]);
169         Объявляет — FTransform Xfo = FControlRigMathLibrary::LerpTransform(PreviousXfo, CurrentLink.Transform, T);
170         Вызывает Hierarchy->SetGlobalTransform(CachedItems[LinkIndex], Xfo, bPropagateToChildren)
175   Если (FMath::IsNearlyEqual(Weight, 1.f))
177     Вызывает Hierarchy->SetGlobalTransform(CachedEffector, EffectorTransform, bPropagateToChildren)
179   Иначе
181     Объявляет — float T = FMath::Clamp<float>(Weight, 0.f, 1.f);
182     Объявляет — FTransform PreviousXfo = Hierarchy->GetGlobalTransform(CachedEffector);
183     Объявляет — FTransform Xfo = FControlRigMathLibrary::LerpTransform(PreviousXfo, EffectorTransform, T);
184     Вызывает Hierarchy->SetGlobalTransform(CachedEffector, Xfo, bPropagateToChildren)
```

<a id="sym-38057"></a>

## FRigUnit_ChainInfo_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ChainInfo.cpp, строка 9 · function

```
FRigUnit_ChainInfo_Execute()
```

AST · строки 9–198

```
11 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
12 Если (Hierarchy == nullptr)
14   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("No hierarchy found in control rig."))
15   Завершает вызов без значения
18 Если (Items.Num() < 2)
20   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Must use at least two items in Items input list."))
21   Завершает вызов без значения
24 Если (CachedElements.Num() != Items.Num())
26   Вызывает CachedElements.Reset()
27   Вызывает CachedElements.SetNum(Items.Num())
31 Записывает в ChainLength значение 0.f
32 Объявляет — float InitialChainLength = 0.f;
33 Объявляет — TArray<FRigUnit_ChainInfo_Segment> Segments;
34 Вызывает Segments.SetNumZeroed(CachedElements.Num() - 1)
37 Цикл — for (int32 Index = 0; Index < Segments.Num(); Index++)
39   Объявляет — FRigUnit_ChainInfo_Segment& Segment = Segments[Index];
41   Если (Index == 0)
43     Если (!CachedElements[Index].UpdateCache(Items[Index], Hierarchy))
45       Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Item '%s' is not valid."), *Items[Index].ToString())
48   Записывает в Segment.StartItem значение CachedElements[Index]
49   Записывает в Segment.StartItemIndex значение Index
51   Если (!CachedElements[Index + 1].UpdateCache(Items[Index + 1], Hierarchy))
53     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Item '%s' is not valid."), *Items[Index + 1].ToString())
55   Записывает в Segment.EndItem значение CachedElements[Index + 1]
56   Записывает в Segment.EndItemIndex значение Index + 1
59   Если (bCalculateStretch || bInitial)
61     Объявляет — const FVector InitialPositionA = Hierarchy->GetInitialGlobalTransform(Segment.EndItem).GetLocation();
62     Объявляет — const FVector InitialPositionB = Hierarchy->GetInitialGlobalTransform(Segment.StartItem).GetLocation();
63     Объявляет — const FVector InitialSegmentVector = InitialPositionA - InitialPositionB;
64     Записывает в Segment.InitialLength значение InitialSegmentVector.Size()
65     Записывает в Segment.InitialCumLength значение InitialChainLength + Segment.InitialLength
66     Записывает в InitialChainLength значение Segment.InitialCumLength
70   Если (bInitial)
72     Записывает в Segment.Length значение Segment.InitialLength
74   Иначе
76     Объявляет — const FVector PositionA = Hierarchy->GetGlobalTransform(Segment.EndItem).GetLocation();
77     Объявляет — const FVector PositionB = Hierarchy->GetGlobalTransform(Segment.StartItem).GetLocation();
78     Объявляет — const FVector SegmentVector = PositionA - PositionB;
79     Записывает в Segment.Length значение SegmentVector.Size()
82   Записывает в Segment.CumLength значение ChainLength + Segment.Length
83   Записывает в ChainLength значение Segment.CumLength
87 Записывает в ParamLength значение Param * ChainLength
90 Записывает в SegmentInfo.SegmentIndex значение 0
91 Объявляет — int StartSegmentIndex = 0;
92 Объявляет — int EndSegmentIndex = Segments.Num() - 1;
94 Цикл с условием — while (StartSegmentIndex != EndSegmentIndex)
96   Объявляет — int SearchIndex = StartSegmentIndex + ((EndSegmentIndex - StartSegmentIndex) / 2);
97   Если (ParamLength < Segments[SearchIndex].CumLength)
99     Если (SearchIndex == 0)
101       Записывает в SegmentInfo.SegmentIndex значение SearchIndex
102       Выходит из ближайшего цикла или switch — break;
104     Записывает в EndSegmentIndex значение SearchIndex
106   Иначе
106     Если (ParamLength >= Segments[SearchIndex].CumLength)
108       Если (Segments[SearchIndex].CumLength == ParamLength || SearchIndex + 1 == EndSegmentIndex)
110         Записывает в SegmentInfo.SegmentIndex значение SearchIndex + 1
111         Выходит из ближайшего цикла или switch — break;
113       Записывает в StartSegmentIndex значение SearchIndex
117 Объявляет — const FRigUnit_ChainInfo_Segment& CurrentSegment = Segments[SegmentInfo.SegmentIndex];
119 Записывает в SegmentInfo.SegmentStartItem значение CurrentSegment.StartItem.GetKey()
120 Записывает в SegmentInfo.SegmentStartItemIndex значение CurrentSegment.StartItemIndex
121 Записывает в SegmentInfo.SegmentEndItem значение CurrentSegment.EndItem.GetKey()
122 Записывает в SegmentInfo.SegmentEndItemIndex значение CurrentSegment.EndItemIndex
125 Если (SegmentInfo.SegmentIndex == 0)
127   Записывает в SegmentInfo.SegmentParamLength значение ParamLength
129 Иначе
131   Записывает в SegmentInfo.SegmentParamLength значение ParamLength - Segments[SegmentInfo.SegmentIndex - 1].CumLength
133 Записывает в SegmentInfo.SegmentLength значение CurrentSegment.Length
136 Если (SegmentInfo.SegmentLength != 0.f)
138   Записывает в SegmentInfo.SegmentParam значение SegmentInfo.SegmentParamLength / SegmentInfo.SegmentLength
141 Если (bCalculateStretch)
144   Если (InitialChainLength != 0.f)
146     Записывает в ChainStretchFactor значение ChainLength / InitialChainLength
149   Если (CurrentSegment.InitialLength != 0.f)
151     Записывает в SegmentInfo.SegmentStretchFactor значение CurrentSegment.Length / CurrentSegment.InitialLength
156 Объявляет — FTransform StartTransform;
157 Объявляет — FTransform EndTransform;
158 Если (bInitial)
160   Записывает в StartTransform значение Hierarchy->GetInitialGlobalTransform(SegmentInfo.SegmentStartItem)
161   Записывает в EndTransform значение Hierarchy->GetInitialGlobalTransform(SegmentInfo.SegmentEndItem)
163 Иначе
165   Записывает в StartTransform значение Hierarchy->GetGlobalTransform(SegmentInfo.SegmentStartItem)
166   Записывает в EndTransform значение Hierarchy->GetGlobalTransform(SegmentInfo.SegmentEndItem)
168 Записывает в InterpolatedTransform значение FControlRigMathLibrary::LerpTransform(StartTransform, EndTransform, SegmentInfo.SegmentParam)
171 Если (bDebug)
172   Объявляет — FRigVMDebugDrawSettings DebugDrawSettings;
175   Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(FTransform::Identity, InterpolatedTransform, DebugScale, 0.f, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
182   Вызывает StartTransform.SetScale3D(StartTransform.GetScale3D() * DebugScale)
183   Вызывает ExecuteContext.GetDrawInterface()->DrawBox(FTransform::Identity, StartTransform, FLinearColor::Green, 0.f, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
190   Вызывает EndTransform.SetScale3D(EndTransform.GetScale3D() * DebugScale)
191   Вызывает ExecuteContext.GetDrawInterface()->DrawBox(FTransform::Identity, EndTransform, FLinearColor::Red, 0.f, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-38058"></a>

## FRigUnit_DistributeRotation_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 10 · function

```
FRigUnit_DistributeRotation_Execute()
```

AST · строки 10–59

```
12 Объявляет — TArray<FRigElementKey> Items;
14 Если (WorkData.CachedItems.Num() == 0)
16   Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
17   Если (Hierarchy == nullptr)
19     Завершает вызов без значения
22   Объявляет — int32 EndBoneIndex = Hierarchy->GetIndex(FRigElementKey(EndBone, ERigElementType::Bone));
23   Если (EndBoneIndex != INDEX_NONE)
25     Объявляет — int32 StartBoneIndex = Hierarchy->GetIndex(FRigElementKey(StartBone, ERigElementType::Bone));
26     Если (StartBoneIndex == EndBoneIndex)
28       Завершает вызов без значения
31     Цикл с условием — while (EndBoneIndex != INDEX_NONE)
33       Вызывает Items.Add(Hierarchy->GetKey(EndBoneIndex))
34       Если (EndBoneIndex == StartBoneIndex)
36         Выходит из ближайшего цикла или switch — break;
38       Записывает в EndBoneIndex значение Hierarchy->GetFirstParent(EndBoneIndex)
42   Вызывает Algo::Reverse(Items)
44 Иначе
46   Перебор — for(const FCachedRigElement& CachedItem : WorkData.CachedItems)
48     Вызывает Items.Add(CachedItem.GetKey())
52 Вызывает FRigUnit_DistributeRotationForCollection::StaticExecute( ExecuteContext, Items, Rotations, RotationEaseType, Weight, WorkData)
```

<a id="sym-38059"></a>

## FRigUnit_DistributeRotation::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 61 · function

```
FRigVMStructUpgradeInfo FRigUnit_DistributeRotation::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–65

```
64 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38060"></a>

## FRigUnit_DistributeRotationForCollection_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 67 · function

```
FRigUnit_DistributeRotationForCollection_Execute()
```

Передаёт управление FRigUnit_DistributeRotationForItemArray::StaticExecute с аргументами ExecuteContext, Items.Keys, Rotations, RotationEaseType, Weight, WorkData. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает FRigUnit_DistributeRotationForItemArray::StaticExecute(ExecuteContext, Items.Keys, Rotations, RotationEaseType, Weight, WorkData)
```

<a id="sym-38061"></a>

## FRigUnit_DistributeRotationForCollection::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 72 · function

```
FRigVMStructUpgradeInfo FRigUnit_DistributeRotationForCollection::GetUpgradeInfo() const
```

AST · строки 72–81

```
74 Объявляет — FRigUnit_DistributeRotationForItemArray NewNode;
75 Записывает в NewNode.Items значение Items.Keys
76 Записывает в NewNode.Rotations значение Rotations
77 Записывает в NewNode.RotationEaseType значение RotationEaseType
78 Записывает в NewNode.Weight значение Weight
80 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38062"></a>

## FRigUnit_DistributeRotationForItemArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 83 · function

```
FRigUnit_DistributeRotationForItemArray_Execute()
```

AST с фрагментами · строки 83–270

```
85 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
86 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
87 Если (Hierarchy == nullptr)
89   Завершает вызов без значения
92 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
93 Объявляет — TArray<int32>& ItemRotationA = WorkData.ItemRotationA;
94 Объявляет — TArray<int32>& ItemRotationB = WorkData.ItemRotationB;
95 Объявляет — TArray<float>& ItemRotationT = WorkData.ItemRotationT;
96 Объявляет — TArray<FTransform>& ItemLocalTransforms = WorkData.ItemLocalTransforms;
98 Если (CachedItems.Num() == Items.Num())
100   Цикл — for (int32 ItemIndex = 0; ItemIndex < Items.Num(); ItemIndex++)
102     Если (CachedItems[ItemIndex].GetKey() != Items[ItemIndex])
104       Вызывает CachedItems.Reset()
105       Выходит из ближайшего цикла или switch — break;
110 Если (CachedItems.Num() > 0 && CachedItems.Num() != Items.Num())
112   Вызывает CachedItems.Reset()
113   Вызывает ItemRotationA.Reset()
114   Вызывает ItemRotationB.Reset()
115   Вызывает ItemRotationT.Reset()
116   Вызывает ItemLocalTransforms.Reset()
119 Если (CachedItems.Num() == 0)
121   Если (Items.Num() < 2)
123     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough items. You need at least two!"))
124     Завершает вызов без значения
127   Цикл — for (int32 ItemIndex = 0; ItemIndex < Items.Num(); ItemIndex++)
129     Вызывает CachedItems.Add(FCachedRigElement(Items[ItemIndex], Hierarchy))
132   Вызывает ItemRotationA.SetNumZeroed(CachedItems.Num())
133   Вызывает ItemRotationB.SetNumZeroed(CachedItems.Num())
134   Вызывает ItemRotationT.SetNumZeroed(CachedItems.Num())
135   Вызывает ItemLocalTransforms.SetNumZeroed(CachedItems.Num())
137   Если (Rotations.Num() < 2)
139     Завершает вызов без значения
142   Объявляет — TArray<float> RotationRatios;
143   Объявляет — TArray<int32> RotationIndices;
145   Перебор — for (const FRigUnit_DistributeRotation_Rotation& Rotation : Rotations)
147     Вызывает RotationIndices.Add(RotationIndices.Num())
148     Вызывает RotationRatios.Add(FMath::Clamp<float>(Rotation.Ratio, 0.f, 1.f))
151   Объявляет — TLess<> Predicate;
152   Объявляет — auto Projection = [RotationRatios](int32 Val) -> float { return RotationRatios[Val]; };
156   Вызывает Algo::SortBy(RotationIndices, Projection, Predicate)
158   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
160     Объявляет — float T = 0.f;
161     Если (CachedItems.Num() > 1)
163       Записывает в T значение float(Index) / float(CachedItems.Num() - 1)
166     Если (T <= RotationRatios[RotationIndices[0]])
168       Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = RotationIndices[0]
169       Записывает в ItemRotationT[Index] значение 0.f
171     Иначе
171       Если (T >= RotationRatios[RotationIndices.Last()])
173         Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = RotationIndices.Last()
174         Записывает в ItemRotationT[Index] значение 0.f
176       Иначе
178         Цикл — for (int32 RotationIndex = 1; RotationIndex < RotationIndices.Num(); RotationIndex++)
180           Объявляет — int32 A = RotationIndices[RotationIndex - 1];
181           Объявляет — int32 B = RotationIndices[RotationIndex];
183           Если (FMath::IsNearlyEqual(Rotations[A].Ratio, T))
185             Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = A
186             Записывает в ItemRotationT[Index] значение 0.f
187             Выходит из ближайшего цикла или switch — break;
189           Иначе
189             Если (FMath::IsNearlyEqual(Rotations[B].Ratio, T))
191               Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = B
192               Записывает в ItemRotationT[Index] значение 0.f
193               Выходит из ближайшего цикла или switch — break;
195             Иначе
195               Если (Rotations[B].Ratio > T)
197                 Если (FMath::IsNearlyEqual(RotationRatios[A], RotationRatios[B]))
199                   Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = A
200                   Записывает в ItemRotationT[Index] значение 0.f
202                 Иначе
204                   Записывает в ItemRotationA[Index] значение A
205                   Записывает в ItemRotationB[Index] значение B
206                   Записывает в ItemRotationT[Index] значение (T - RotationRatios[A]) / (RotationRatios[B] - RotationRatios[A])
207                   Записывает в ItemRotationT[Index] значение FControlRigMathLibrary::EaseFloat(ItemRotationT[Index], RotationEaseType)
209                 Выходит из ближайшего цикла или switch — break;
216 Если (CachedItems.Num() < 2 || Rotations.Num() == 0)
218   Завершает вызов без значения
221 Если (!CachedItems[0].IsValid())
223   Завершает вызов без значения
226 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
228   Если (CachedItems[Index].IsValid())
230     Записывает в ItemLocalTransforms[Index] значение Hierarchy->GetLocalTransform(CachedItems[Index])
232   Иначе
234     Записывает в ItemLocalTransforms[Index] значение FTransform::Identity
238 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
240   Если (ItemRotationA[Index] >= Rotations.Num() || ItemRotationB[Index] >= Rotations.Num())
243     Переходит к следующей итерации — continue;
246   Объявляет — FQuat Rotation = Rotations[ItemRotationA[Index]].Rotation.GetNormalized();
247   Объявляет — FQuat RotationB = Rotations[ItemRotationB[Index]].Rotation.GetNormalized();
248   Если (ItemRotationA[Index] != ItemRotationB[Index])
250     Если (ItemRotationT[Index] > 1.f - SMALL_NUMBER)
252       Записывает в Rotation значение RotationB
254     Иначе
254       Если (ItemRotationT[Index] > SMALL_NUMBER)
256         Записывает в Rotation значение FQuat::Slerp(Rotation, RotationB, ItemRotationT[Index]).GetNormalized()
260   Объявляет — FTransform Transform = ItemLocalTransforms[Index];
262   Записывает в Rotation значение FQuat::Slerp(Transform.GetRotation(), Transform.GetRotation() * Rotation, FMath::Clamp<float>(Weight, 0.f, 1.f))
263   Вызывает Transform.SetRotation(Rotation)
265   Если (CachedItems[Index].IsValid())
267     Вызывает Hierarchy->SetLocalTransform(CachedItems[Index], Transform)
```

<a id="sym-38063"></a>

## FRigUnit_DistributeRotationForItemArray_Execute::__anona234778b0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 153 · function

```
float FRigUnit_DistributeRotationForItemArray_Execute::__anona234778b0102(int32 Val)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [RotationRatios]
154 Возвращает RotationRatios[Val]
```

<a id="sym-38064"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.cpp, строка 275 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_DistributeRotation)
```

AST · строки 275–328

```
277 Объявляет — const FRigElementKey Root = Controller->AddBone(TEXT("Root"), FRigElementKey(), FTransform(FVector(1.f, 0.f, 0.f)), true, ERigBoneType::User);
278 Объявляет — const FRigElementKey BoneA = Controller->AddBone(TEXT("BoneA"), Root, FTransform(FVector(2.f, 0.f, 0.f)), true, ERigBoneType::User);
279 Объявляет — const FRigElementKey BoneB = Controller->AddBone(TEXT("BoneB"), BoneA, FTransform(FVector(2.f, 0.f, 0.f)), true, ERigBoneType::User);
280 Объявляет — const FRigElementKey BoneC = Controller->AddBone(TEXT("BoneC"), BoneB, FTransform(FVector(2.f, 0.f, 0.f)), true, ERigBoneType::User);
281 Объявляет — const FRigElementKey BoneD = Controller->AddBone(TEXT("BoneD"), BoneC, FTransform(FVector(2.f, 0.f, 0.f)), true, ERigBoneType::User);
283 Записывает в Unit.StartBone значение TEXT("Root")
284 Записывает в Unit.EndBone значение TEXT("BoneD")
285 Объявляет — FRigUnit_DistributeRotation_Rotation Rotation;
287 Записывает в Rotation.Rotation значение FQuat::Identity
288 Записывает в Rotation.Ratio значение 0.f
289 Вызывает Unit.Rotations.Add(Rotation)
290 Записывает в Rotation.Rotation значение FQuat::Identity
291 Записывает в Rotation.Ratio значение 1.f
292 Вызывает Unit.Rotations.Add(Rotation)
293 Записывает в Rotation.Rotation значение AnimationCore::QuatFromEuler(FVector(0.f, 90.f, 0.f), EEulerRotationOrder::XYZ)
294 Записывает в Rotation.Ratio значение 0.5f
295 Вызывает Unit.Rotations.Add(Rotation)
297 Вызывает Execute()
299 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationA[0] == 0, TEXT("unexpected bone a"))
300 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationB[0] == 0, TEXT("unexpected bone b"))
301 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.WorkData.ItemRotationT[0], 0.f, 0.001f), TEXT("unexpected bone t"))
302 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationA[1] == 0, TEXT("unexpected bone a"))
303 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationB[1] == 2, TEXT("unexpected bone b"))
304 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.WorkData.ItemRotationT[1], 0.5f, 0.001f), TEXT("unexpected bone t"))
305 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationA[2] == 2, TEXT("unexpected bone a"))
306 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationB[2] == 2, TEXT("unexpected bone b"))
307 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.WorkData.ItemRotationT[2], 0.f, 0.001f), TEXT("unexpected bone t"))
308 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationA[3] == 2, TEXT("unexpected bone a"))
309 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationB[3] == 1, TEXT("unexpected bone b"))
310 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.WorkData.ItemRotationT[3], 0.5f, 0.001f), TEXT("unexpected bone t"))
311 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationA[4] == 1, TEXT("unexpected bone a"))
312 Вызывает AddErrorIfFalse(Unit.WorkData.ItemRotationB[4] == 1, TEXT("unexpected bone b"))
313 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.WorkData.ItemRotationT[4], 0.0f, 0.001f), TEXT("unexpected bone t"))
315 Объявляет — FVector Euler = FVector::ZeroVector;
316 Записывает в Euler значение AnimationCore::EulerFromQuat(Hierarchy->GetLocalTransform(0).GetRotation(), EEulerRotationOrder::XYZ)
317 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual((double)Euler.Y, 0.0, 0.1), TEXT("unexpected rotation Y"))
318 Записывает в Euler значение AnimationCore::EulerFromQuat(Hierarchy->GetLocalTransform(1).GetRotation(), EEulerRotationOrder::XYZ)
319 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual((double)Euler.Y, 45.0, 0.1), TEXT("unexpected rotation Y"))
320 Записывает в Euler значение AnimationCore::EulerFromQuat(Hierarchy->GetLocalTransform(2).GetRotation(), EEulerRotationOrder::XYZ)
321 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual((double)Euler.Y, 90.0, 0.1), TEXT("unexpected rotation Y"))
322 Записывает в Euler значение AnimationCore::EulerFromQuat(Hierarchy->GetLocalTransform(3).GetRotation(), EEulerRotationOrder::XYZ)
323 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual((double)Euler.Y, 45.0, 0.1), TEXT("unexpected rotation Y"))
324 Записывает в Euler значение AnimationCore::EulerFromQuat(Hierarchy->GetLocalTransform(4).GetRotation(), EEulerRotationOrder::XYZ)
325 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual((double)Euler.Y, 0.0, 0.1), TEXT("unexpected rotation Y"))
327 Возвращает true
```

<a id="sym-38065"></a>

## FRigUnit_FABRIK_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FABRIK.cpp, строка 9 · function

```
FRigUnit_FABRIK_Execute()
```

AST · строки 9–32

```
11 Объявляет — FRigElementKeyCollection Items;
12 Если (WorkData.CachedItems.Num() == 0)
14   Записывает в Items значение FRigElementKeyCollection::MakeFromChain( ExecuteContext.Hierarchy, FRigElementKey(StartBone, ERigElementType::Bone), FRigElementKey(EffectorBone, ERigElementType::Bone), false /* reverse */ )
22 Вызывает FRigUnit_FABRIKPerItem::StaticExecute( ExecuteContext, Items, EffectorTransform, Precision, Weight, bPropagateToChildren, MaxIterations, WorkData, bSetEffectorTransform)
```

<a id="sym-38066"></a>

## FRigUnit_FABRIK::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FABRIK.cpp, строка 34 · function

```
FRigVMStructUpgradeInfo FRigUnit_FABRIK::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–38

```
37 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38067"></a>

## FRigUnit_FABRIKPerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FABRIK.cpp, строка 40 · function

```
FRigUnit_FABRIKPerItem_Execute()
```

Передаёт управление FRigUnit_FABRIKItemArray::StaticExecute с аргументами ExecuteContext, Items.Keys, EffectorTransform, Precision, Weight, bPropagateToChildren, MaxIterations, WorkData, bSetEffectorTransform. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FRigUnit_FABRIKItemArray::StaticExecute(ExecuteContext, Items.Keys, EffectorTransform, Precision, Weight, bPropagateToChildren, MaxIterations, WorkData, bSetEffectorTransform)
```

<a id="sym-38068"></a>

## FRigUnit_FABRIKPerItem::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FABRIK.cpp, строка 45 · function

```
FRigVMStructUpgradeInfo FRigUnit_FABRIKPerItem::GetUpgradeInfo() const
```

AST · строки 45–56

```
47 Объявляет — FRigUnit_FABRIKItemArray NewNode;
48 Записывает в NewNode.Items значение Items.Keys
49 Записывает в NewNode.EffectorTransform значение EffectorTransform
50 Записывает в NewNode.Precision значение Precision
51 Записывает в NewNode.Weight значение Weight
52 Записывает в NewNode.bPropagateToChildren значение bPropagateToChildren
53 Записывает в NewNode.MaxIterations значение MaxIterations
55 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38069"></a>

## FRigUnit_FABRIKItemArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FABRIK.cpp, строка 58 · function

```
FRigUnit_FABRIKItemArray_Execute()
```

AST с фрагментами · строки 58–191

```
60 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
61 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
62 Если (Hierarchy == nullptr)
64   Завершает вызов без значения
67 Объявляет — TArray<FFABRIKChainLink>& Chain = WorkData.Chain;
68 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
69 Объявляет — FCachedRigElement& CachedEffector = WorkData.CachedEffector;
71 Если (CachedItems.Num() == 0 && Items.Num() > 0)
73   Перебор — for (FRigElementKey Item : Items)
75     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
78   Записывает в CachedEffector значение CachedItems.Last()
81 Если (CachedItems.Num() > 0)
84   Вызывает Chain.Reset()
86   Объявляет — TArray<FTransform> Transforms;
87   Вызывает Transforms.AddDefaulted(CachedItems.Num())
89   Объявляет — float MaximumReach = 0.f;
90   Объявляет — int32 const NumChainLinks = CachedItems.Num();
91   Объявляет — const FCachedRigElement& RootIndex = CachedItems[0];
92   Вызывает Chain.Add(FFABRIKChainLink(Hierarchy->GetGlobalTransform(RootIndex).GetLocation(), 0.f, 0, 0))
93   Записывает в Transforms[0] значение Hierarchy->GetGlobalTransform(RootIndex)
96   Цикл — for (int32 ChainIndex = 1; ChainIndex < CachedItems.Num() ; ChainIndex++)
98     Объявляет — const FTransform& BoneTransform = Hierarchy->GetGlobalTransform(CachedItems[ChainIndex]);
99     Объявляет — const FTransform& ParentTransform = Hierarchy->GetGlobalTransform(CachedItems[ChainIndex - 1]);
102     Объявляет — float const BoneLength = FVector::Dist(BoneTransform.GetLocation(), ParentTransform.GetLocation());
104     Объявляет — const int32 TransformIndex = Chain.Num();
105     Вызывает Chain.Add(FFABRIKChainLink(BoneTransform.GetLocation(), BoneLength, ChainIndex, TransformIndex))
106     Обновляет MaximumReach операцией += с BoneLength
108     Записывает в Transforms[TransformIndex] значение BoneTransform
112   Объявляет — bool bBoneLocationUpdated = AnimationCore::SolveFabrik(Chain, EffectorTransform.GetLocation(), MaximumReach, Precision, MaxIterations);
114   Если (bBoneLocationUpdated)
117     Цикл — for (int32 LinkIndex = 0; LinkIndex < NumChainLinks - 1; LinkIndex++)
119       Объявляет — const FFABRIKChainLink& CurrentLink = Chain[LinkIndex];
120       Объявляет — const FFABRIKChainLink& ChildLink = Chain[LinkIndex + 1];
121       Объявляет — const FCachedRigElement& CurrentItem = CachedItems[CurrentLink.BoneIndex];
122       Объявляет — const FCachedRigElement& ChildItem = CachedItems[ChildLink.BoneIndex];
125       Объявляет — FVector const OldDir = (Hierarchy->GetGlobalTransform(ChildItem).GetLocation() - Hierarchy->GetGlobalTransform(CurrentItem).GetLocation()).GetUnsafeNormal();
128       Объявляет — FVector const NewDir = (ChildLink.Position - CurrentLink.Position).GetUnsafeNormal();
131       Объявляет — FVector const RotationAxis = FVector::CrossProduct(OldDir, NewDir).GetSafeNormal();
132       Объявляет — float const RotationAngle = FMath::Acos(FVector::DotProduct(OldDir, NewDir));
133       Объявляет — FQuat const DeltaRotation = FQuat(RotationAxis, RotationAngle);
135       Вызывает checkSlow(DeltaRotation.IsNormalized())
138       Объявляет — FTransform& CurrentBoneTransform = Transforms[CurrentLink.TransformIndex];
139       Вызывает CurrentBoneTransform.SetRotation(DeltaRotation * CurrentBoneTransform.GetRotation())
140       Вызывает CurrentBoneTransform.NormalizeRotation()
141       Вызывает CurrentBoneTransform.SetTranslation(CurrentLink.Position)
145     Объявляет — const FFABRIKChainLink & CurrentLink = Chain[NumChainLinks - 1];
146     Объявляет — const FCachedRigElement& CurrentItem = CachedItems[CurrentLink.BoneIndex];
148     Объявляет — FTransform& CurrentBoneTransform = Transforms[CurrentLink.TransformIndex];
149     Вызывает CurrentBoneTransform.SetTranslation(CurrentLink.Position)
150     Вызывает CurrentBoneTransform.SetRotation(Hierarchy->GetGlobalTransform(CurrentItem).GetRotation())
152     Если (FMath::IsNearlyEqual(Weight, 1.f))
154       Цикл — for (int32 LinkIndex = 0; LinkIndex < NumChainLinks; LinkIndex++)
156         Объявляет — FFABRIKChainLink const & LocalLink = Chain[LinkIndex];
157         Объявляет — const FCachedRigElement& LocalItem = CachedItems[LocalLink.BoneIndex];
158         Вызывает Hierarchy->SetGlobalTransform(LocalItem, Transforms[LocalLink.TransformIndex], bPropagateToChildren)
161     Иначе
163       Объявляет — float T = FMath::Clamp<float>(Weight, 0.f, 1.f);
165       Цикл — for (int32 LinkIndex = 0; LinkIndex < NumChainLinks; LinkIndex++)
167         Объявляет — FFABRIKChainLink const & LocalLink = Chain[LinkIndex];
168         Объявляет — const FCachedRigElement& LocalItem = CachedItems[LocalLink.BoneIndex];
169         Объявляет — FTransform PreviousXfo = Hierarchy->GetGlobalTransform(LocalItem);
170         Объявляет — FTransform Xfo = FControlRigMathLibrary::LerpTransform(PreviousXfo, Transforms[LocalLink.TransformIndex], T);
171         Вызывает Hierarchy->SetGlobalTransform(LocalItem, Xfo, bPropagateToChildren)
176   Если (bSetEffectorTransform)
178     Если (FMath::IsNearlyEqual(Weight, 1.f))
180       Вызывает Hierarchy->SetGlobalTransform(CachedEffector, EffectorTransform, bPropagateToChildren)
182     Иначе
184       Объявляет — float T = FMath::Clamp<float>(Weight, 0.f, 1.f);
185       Объявляет — FTransform PreviousXfo = Hierarchy->GetGlobalTransform(CachedEffector);
186       Объявляет — FTransform Xfo = FControlRigMathLibrary::LerpTransform(PreviousXfo, EffectorTransform, T);
187       Вызывает Hierarchy->SetGlobalTransform(CachedEffector, Xfo, bPropagateToChildren)
```

<a id="sym-38070"></a>

## FRigUnit_FitChainToCurve_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 10 · function

```
FRigUnit_FitChainToCurve_Execute()
```

AST · строки 10–40

```
12 Объявляет — FRigElementKeyCollection Items;
13 Если (WorkData.CachedItems.Num() == 0)
15   Записывает в Items значение FRigElementKeyCollection::MakeFromChain( ExecuteContext.Hierarchy, FRigElementKey(StartBone, ERigElementType::Bone), FRigElementKey(EndBone, ERigElementType::Bone), false /* reverse */ )
23 Вызывает FRigUnit_FitChainToCurvePerItem::StaticExecute( ExecuteContext, Items, Bezier, Alignment, Minimum, Maximum, SamplingPrecision, PrimaryAxis, SecondaryAxis, PoleVectorPosition, Rotations, RotationEaseType, Weight, bPropagateToChildren, DebugSettings, WorkData)
```

<a id="sym-38071"></a>

## FRigUnit_FitChainToCurve::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 42 · function

```
FRigVMStructUpgradeInfo FRigUnit_FitChainToCurve::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–46

```
45 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38072"></a>

## FRigUnit_FitChainToCurvePerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 48 · function

```
FRigUnit_FitChainToCurvePerItem_Execute()
```

Передаёт управление FRigUnit_FitChainToCurveItemArray::StaticExecute с аргументами  ExecuteContext, Items.Keys, Bezier, Alignment, Minimum, Maximum, SamplingPrecision, PrimaryAxis, SecondaryAxis, PoleVectorPosition, Rotations, RotationEaseType, Weight, bPropagateToChildren, DebugSettings, WorkData. Сам вызов записан как отдельная инструкция.

AST · строки 48–67

```
50 Вызывает FRigUnit_FitChainToCurveItemArray::StaticExecute( ExecuteContext, Items.Keys, Bezier, Alignment, Minimum, Maximum, SamplingPrecision, PrimaryAxis, SecondaryAxis, PoleVectorPosition, Rotations, RotationEaseType, Weight, bPropagateToChildren, DebugSettings, WorkData)
```

<a id="sym-38073"></a>

## FRigUnit_FitChainToCurvePerItem::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 69 · function

```
FRigVMStructUpgradeInfo FRigUnit_FitChainToCurvePerItem::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38074"></a>

## FRigUnit_FitChainToCurveItemArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 75 · function

```
FRigUnit_FitChainToCurveItemArray_Execute()
```

AST с фрагментами · строки 75–457

```
77 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
79 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
80 Если (Hierarchy == nullptr)
82   Завершает вызов без значения
85 Объявляет — float& ChainLength = WorkData.ChainLength;
86 Объявляет — TArray<FVector>& ItemPositions = WorkData.ItemPositions;
87 Объявляет — TArray<float>& ItemSegments = WorkData.ItemSegments;
88 Объявляет — TArray<FVector>& CurvePositions = WorkData.CurvePositions;
89 Объявляет — TArray<float>& CurveSegments = WorkData.CurveSegments;
90 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
91 Объявляет — TArray<int32>& ItemRotationA = WorkData.ItemRotationA;
92 Объявляет — TArray<int32>& ItemRotationB = WorkData.ItemRotationB;
93 Объявляет — TArray<float>& ItemRotationT = WorkData.ItemRotationT;
94 Объявляет — TArray<FTransform>& ItemLocalTransforms = WorkData.ItemLocalTransforms;
96 Если (CachedItems.Num() == 0 && Items.Num() > 1)
98   Вызывает CurvePositions.Reset()
99   Вызывает ItemPositions.Reset()
100   Вызывает ItemSegments.Reset()
101   Вызывает CurveSegments.Reset()
102   Вызывает ItemRotationA.Reset()
103   Вызывает ItemRotationB.Reset()
104   Вызывает ItemRotationT.Reset()
105   Вызывает ItemLocalTransforms.Reset()
106   Записывает в ChainLength значение 0.f
108   Перебор — for (FRigElementKey Item : Items)
110     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
113   Если (CachedItems.Num() < 2)
115     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough bones. You need at least two in the chain!"))
116     Завершает вызов без значения
119   Вызывает ItemPositions.SetNumZeroed(CachedItems.Num())
120   Вызывает ItemSegments.SetNumZeroed(CachedItems.Num())
121   Записывает в ItemSegments[0] значение 0
122   Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
124     Объявляет — FVector A = Hierarchy->GetGlobalTransform(CachedItems[Index - 1]).GetLocation();
125     Объявляет — FVector B = Hierarchy->GetGlobalTransform(CachedItems[Index]).GetLocation();
126     Записывает в ItemSegments[Index] значение (A - B).Size()
127     Обновляет ChainLength операцией += с ItemSegments[Index]
130   Вызывает ItemRotationA.SetNumZeroed(CachedItems.Num())
131   Вызывает ItemRotationB.SetNumZeroed(CachedItems.Num())
132   Вызывает ItemRotationT.SetNumZeroed(CachedItems.Num())
133   Вызывает ItemLocalTransforms.SetNumZeroed(CachedItems.Num())
135   Если (Rotations.Num() > 1)
137     Объявляет — TArray<float> RotationRatios;
138     Объявляет — TArray<int32> RotationIndices;
140     Перебор — for (const FRigUnit_FitChainToCurve_Rotation& Rotation : Rotations)
142       Вызывает RotationIndices.Add(RotationIndices.Num())
143       Вызывает RotationRatios.Add(FMath::Clamp<float>(Rotation.Ratio, 0.f, 1.f))
146     Объявляет — TLess<> Predicate;
147     Объявляет — auto Projection = [RotationRatios](int32 Val) -> float { return RotationRatios[Val]; };
151     Вызывает Algo::SortBy(RotationIndices, Projection, Predicate)
153     Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
155       Объявляет — float T = 0.f;
156       Если (CachedItems.Num() > 1)
158         Записывает в T значение float(Index) / float(CachedItems.Num() - 1)
161       Если (T <= RotationRatios[RotationIndices[0]])
163         Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = RotationIndices[0]
164         Записывает в ItemRotationT[Index] значение 0.f
166       Иначе
166         Если (T >= RotationRatios[RotationIndices.Last()])
168           Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = RotationIndices.Last()
169           Записывает в ItemRotationT[Index] значение 0.f
171         Иначе
173           Цикл — for (int32 RotationIndex = 1; RotationIndex < RotationIndices.Num(); RotationIndex++)
175             Объявляет — int32 A = RotationIndices[RotationIndex - 1];
176             Объявляет — int32 B = RotationIndices[RotationIndex];
178             Если (FMath::IsNearlyEqual(Rotations[A].Ratio, T))
180               Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = A
181               Записывает в ItemRotationT[Index] значение 0.f
182               Выходит из ближайшего цикла или switch — break;
184             Иначе
184               Если (FMath::IsNearlyEqual(Rotations[B].Ratio, T))
186                 Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = B
187                 Записывает в ItemRotationT[Index] значение 0.f
188                 Выходит из ближайшего цикла или switch — break;
190               Иначе
190                 Если (Rotations[B].Ratio > T)
192                   Если (FMath::IsNearlyEqual(RotationRatios[A], RotationRatios[B]))
194                     Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = A
195                     Записывает в ItemRotationT[Index] значение 0.f
197                   Иначе
199                     Записывает в ItemRotationA[Index] значение A
200                     Записывает в ItemRotationB[Index] значение B
201                     Записывает в ItemRotationT[Index] значение (T - RotationRatios[A]) / (RotationRatios[B] - RotationRatios[A])
202                     Записывает в ItemRotationT[Index] значение FControlRigMathLibrary::EaseFloat(ItemRotationT[Index], RotationEaseType)
204                   Выходит из ближайшего цикла или switch — break;
212 Если (CachedItems.Num() < 2)
214   Завершает вызов без значения
217 Объявляет — int32 Samples = FMath::Clamp<int32>(SamplingPrecision, 4, 64);
218 Если (CurvePositions.Num() != Samples)
220   Вызывает CurvePositions.SetNum(Samples + 1)
221   Вызывает CurveSegments.SetNum(Samples + 1)
224 Объявляет — FVector StartTangent = FVector::ZeroVector;
225 Объявляет — FVector EndTangent = FVector::ZeroVector;
227 Объявляет — float CurveLength = 0.f;
228 Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples; SampleIndex++)
230   Объявляет — float T = float(SampleIndex) / float(Samples - 1);
231   Записывает в T значение FMath::Lerp<float>(Minimum, Maximum, T)
233   Объявляет — FVector Tangent;
234   Вызывает FControlRigMathLibrary::FourPointBezier(Bezier, T, CurvePositions[SampleIndex], Tangent)
235   Если (SampleIndex == 0)
237     Записывает в StartTangent значение Tangent
239   Иначе
239     Если (SampleIndex == Samples - 1)
241       Записывает в EndTangent значение Tangent
244   Если (SampleIndex > 0)
246     Записывает в CurveSegments[SampleIndex] значение (CurvePositions[SampleIndex] - CurvePositions[SampleIndex - 1]).Size()
247     Обновляет CurveLength операцией += с CurveSegments[SampleIndex]
249   Иначе
251     Записывает в CurveSegments[SampleIndex] значение 0.f
255 Записывает в CurvePositions[Samples] значение CurvePositions[Samples - 1] + EndTangent * ChainLength
256 Записывает в CurveSegments[Samples] значение ChainLength
258 Если (ChainLength < SMALL_NUMBER)
260   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("The chain has no length - all of the bones are in the sample place!"))
261   Завершает вызов без значения
264 Если (CurveLength < SMALL_NUMBER)
266   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("The curve has no length - all of the points are in the sample place!"))
267   Завершает вызов без значения
270 Объявляет — int32 CurveIndex = 1;
271 Записывает в ItemPositions[0] значение CurvePositions[0]
273 Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
275   Объявляет — const FVector& LastPosition = ItemPositions[Index - 1];
277   Объявляет — float BoneLength = ItemSegments[Index];
278   Выбор ветви — switch (Alignment)
280     Ветка EControlRigCurveAlignment::Front
282       Выходит из ближайшего цикла или switch — break;
284     Ветка EControlRigCurveAlignment::Stretched
286       Записывает в BoneLength значение BoneLength * CurveLength / ChainLength
287       Выходит из ближайшего цикла или switch — break;
291   Объявляет — FVector A = FVector::ZeroVector;
292   Объявляет — FVector B = FVector::ZeroVector;
293   Записывает в A значение CurvePositions[CurveIndex - 1]
294   Записывает в B значение CurvePositions[CurveIndex]
296   Объявляет — float DistanceA = (LastPosition - A).Size();
297   Объявляет — float DistanceB = (LastPosition - B).Size();
299   Если (DistanceB > BoneLength)
301     Объявляет — float Ratio = BoneLength / DistanceB;
302     Записывает в ItemPositions[Index] значение FMath::Lerp<FVector>(LastPosition, B, Ratio)
303     Переходит к следующей итерации — continue;
306   Цикл с условием — while (CurveIndex < CurvePositions.Num() - 1)
308     Операция — CurveIndex++
309     Записывает в A значение B
310     Записывает в B значение CurvePositions[CurveIndex]
311     Записывает в DistanceA значение DistanceB
312     Записывает в DistanceB значение (B - LastPosition).Size()
314     Если ((DistanceA < BoneLength) != (DistanceB < BoneLength))
316       Выходит из ближайшего цикла или switch — break;
320   Если (DistanceB < DistanceA)
322     Объявляет — FVector TempV = A;
323     Записывает в A значение B
324     Записывает в B значение TempV
325     Объявляет — float TempF = DistanceA;
326     Записывает в DistanceA значение DistanceB
327     Записывает в DistanceB значение TempF
330   Если (FMath::IsNearlyEqual(DistanceA, DistanceB))
332     Записывает в ItemPositions[Index] значение A
333     Переходит к следующей итерации — continue;
336   Объявляет — float Ratio = (BoneLength - DistanceA) / (DistanceB - DistanceA);
337   Записывает в ItemPositions[Index] значение FMath::Lerp<FVector>(A, B, Ratio)
340 Объявляет — TArray<FTransform> BoneGlobalTransforms;
341 Если (Weight < 1.f - SMALL_NUMBER)
343   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
345     Вызывает BoneGlobalTransforms.Add(Hierarchy->GetGlobalTransform(CachedItems[Index]))
349 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
351   Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(CachedItems[Index]);
353   Вызывает Transform.SetTranslation(ItemPositions[Index])
355   Объявляет — FVector Target = FVector::ZeroVector;
356   Если (Index < CachedItems.Num() - 1)
358     Записывает в Target значение ItemPositions[Index + 1] - ItemPositions[Index]
360   Иначе
362     Записывает в Target значение ItemPositions.Last() - ItemPositions[ItemPositions.Num() - 2]
365   Если (!Target.IsNearlyZero() && !PrimaryAxis.IsNearlyZero())
367     Записывает в Target значение Target.GetSafeNormal()
368     Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis).GetSafeNormal();
369     Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(Axis, Target);
370     Вызывает Transform.SetRotation((Rotation * Transform.GetRotation()).GetNormalized())
373   Записывает в Target значение PoleVectorPosition - ItemPositions[Index]
374   Если (!SecondaryAxis.IsNearlyZero())
376     Если (!PrimaryAxis.IsNearlyZero())
378       Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis).GetSafeNormal();
379       Записывает в Target значение Target - FVector::DotProduct(Target, Axis) * Axis
382     Если (!Target.IsNearlyZero() && !SecondaryAxis.IsNearlyZero())
384       Записывает в Target значение Target.GetSafeNormal()
385       Объявляет — FVector Axis = Transform.TransformVectorNoScale(SecondaryAxis).GetSafeNormal();
386       Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(Axis, Target);
387       Вызывает Transform.SetRotation((Rotation * Transform.GetRotation()).GetNormalized())
391   Если (Weight >= 1.f - SMALL_NUMBER)
393     Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], Transform, bPropagateToChildren && Rotations.Num() == 0)
395   Иначе
397     Записывает в Transform значение FControlRigMathLibrary::LerpTransform(BoneGlobalTransforms[Index], Transform, FMath::Clamp<float>(Weight, 0.f, 1.f))
398     Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], Transform, bPropagateToChildren && Rotations.Num() == 0)
402 Если (Rotations.Num() > 0)
404   Объявляет — FTransform BaseTransform = FTransform::Identity;
405   Объявляет — FRigElementKey ParentKey = Hierarchy->GetFirstParent(CachedItems[0].GetKey());
406   Если (ParentKey.IsValid())
408     Записывает в BaseTransform значение Hierarchy->GetGlobalTransform(ParentKey)
411   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
413     Записывает в ItemLocalTransforms[Index] значение Hierarchy->GetLocalTransform(CachedItems[Index])
416   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
418     Если (ItemRotationA[Index] >= Rotations.Num() || ItemRotationB[Index] >= Rotations.Num())
421       Переходит к следующей итерации — continue;
424     Объявляет — FQuat Rotation = Rotations[ItemRotationA[Index]].Rotation;
425     Объявляет — FQuat RotationB = Rotations[ItemRotationB[Index]].Rotation;
426     Если (ItemRotationA[Index] != ItemRotationB[Index])
428       Если (ItemRotationT[Index] > 1.f - SMALL_NUMBER)
430         Записывает в Rotation значение RotationB
432       Иначе
432         Если (ItemRotationT[Index] > SMALL_NUMBER)
434           Записывает в Rotation значение FQuat::Slerp(Rotation, RotationB, ItemRotationT[Index]).GetNormalized()
438     Записывает в BaseTransform значение ItemLocalTransforms[Index] * BaseTransform
439     Записывает в Rotation значение FQuat::Slerp(BaseTransform.GetRotation(), BaseTransform.GetRotation() * Rotation, FMath::Clamp<float>(Weight, 0.f, 1.f))
440     Вызывает BaseTransform.SetRotation(Rotation)
441     Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], BaseTransform, bPropagateToChildren)
445 Если (ExecuteContext.GetDrawInterface() != nullptr && DebugSettings.bEnabled)
447   Вызывает FRigUnit_DebugBezierItemSpace::DrawBezier(ExecuteContext, DebugSettings.WorldOffset, Bezier, 0.f, 1.f, DebugSettings.CurveColor, DebugSettings.Scale, 64)
448   Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(DebugSettings.WorldOffset, Bezier.A, DebugSettings.Scale * 6, DebugSettings.CurveColor)
449   Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(DebugSettings.WorldOffset, Bezier.B, DebugSettings.Scale * 6, DebugSettings.CurveColor)
450   Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(DebugSettings.WorldOffset, Bezier.C, DebugSettings.Scale * 6, DebugSettings.CurveColor)
451   Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(DebugSettings.WorldOffset, Bezier.D, DebugSettings.Scale * 6, DebugSettings.CurveColor)
452   Вызывает ExecuteContext.GetDrawInterface()->DrawLineStrip(DebugSettings.WorldOffset, CurvePositions, DebugSettings.SegmentsColor, DebugSettings.Scale)
453   Вызывает ExecuteContext.GetDrawInterface()->DrawPoints(DebugSettings.WorldOffset, CurvePositions, DebugSettings.Scale * 4.f, DebugSettings.SegmentsColor)
```

<a id="sym-38075"></a>

## FRigUnit_FitChainToCurveItemArray_Execute::__anonc0c97dea0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 148 · function

```
float FRigUnit_FitChainToCurveItemArray_Execute::__anonc0c97dea0102(int32 Val)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [RotationRatios]
149 Возвращает RotationRatios[Val]
```

<a id="sym-38076"></a>

## FRigUnit_FitChainToCurveItemArray::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.cpp, строка 459 · function

```
FRigVMStructUpgradeInfo FRigUnit_FitChainToCurveItemArray::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–463

```
462 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38077"></a>

## FRigUnit_ModifyBoneTransforms_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.cpp, строка 8 · function

```
FRigUnit_ModifyBoneTransforms_Execute()
```

AST · строки 8–27

```
10 Объявляет — TArray<FRigUnit_ModifyTransforms_PerItem, TInlineAllocator<4>> ItemsToModify;
11 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneToModify.Num(); BoneIndex++)
13   Объявляет — FRigUnit_ModifyTransforms_PerItem ItemToModify;
14   Записывает в ItemToModify.Item значение FRigElementKey(BoneToModify[BoneIndex].Bone, ERigElementType::Bone)
15   Записывает в ItemToModify.Transform значение BoneToModify[BoneIndex].Transform
16   Вызывает ItemsToModify.Add(ItemToModify)
19 Вызывает FRigUnit_ModifyTransforms::StaticExecute( ExecuteContext, ItemsToModify, Weight, WeightMinimum, WeightMaximum, Mode, WorkData)
```

<a id="sym-38078"></a>

## FRigUnit_ModifyBoneTransforms::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.cpp, строка 29 · function

```
FRigVMStructUpgradeInfo FRigUnit_ModifyBoneTransforms::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–33

```
32 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38079"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.cpp, строка 38 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_ModifyBoneTransforms)
```

AST · строки 38–87

```
40 Объявляет — const FRigElementKey Root = Controller->AddBone(TEXT("Root"), FRigElementKey(), FTransform(FVector(1.f, 0.f, 0.f)), true, ERigBoneType::User);
41 Объявляет — const FRigElementKey BoneA = Controller->AddBone(TEXT("BoneA"), Root, FTransform(FVector(1.f, 2.f, 3.f)), true, ERigBoneType::User);
42 Объявляет — const FRigElementKey BoneB = Controller->AddBone(TEXT("BoneB"), Root, FTransform(FVector(5.f, 6.f, 7.f)), true, ERigBoneType::User);
44 Вызывает Unit.BoneToModify.SetNumZeroed(2)
45 Записывает в Unit.BoneToModify[0].Bone значение TEXT("BoneA")
46 Записывает в Unit.BoneToModify[1].Bone значение TEXT("BoneB")
47 Записывает в Unit.BoneToModify[0].Transform значение Unit.BoneToModify[1].Transform = FTransform(FVector(10.f, 11.f, 12.f))
49 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
50 Записывает в Unit.Mode значение EControlRigModifyBoneMode::AdditiveLocal
51 Вызывает Execute()
52 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(0).GetTranslation() - FVector(1.f, 0.f, 0.f)).IsNearlyZero(), TEXT("unexpected transform"))
53 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(1).GetTranslation() - FVector(11.f, 13.f, 15.f)).IsNearlyZero(), TEXT("unexpected transform"))
54 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(2).GetTranslation() - FVector(15.f, 17.f, 19.f)).IsNearlyZero(), TEXT("unexpected transform"))
56 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
57 Записывает в Unit.Mode значение EControlRigModifyBoneMode::AdditiveGlobal
58 Вызывает Execute()
59 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(0).GetTranslation() - FVector(1.f, 0.f, 0.f)).IsNearlyZero(), TEXT("unexpected transform"))
60 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(1).GetTranslation() - FVector(11.f, 13.f, 15.f)).IsNearlyZero(), TEXT("unexpected transform"))
61 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(2).GetTranslation() - FVector(15.f, 17.f, 19.f)).IsNearlyZero(), TEXT("unexpected transform"))
63 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
64 Записывает в Unit.Mode значение EControlRigModifyBoneMode::OverrideLocal
65 Вызывает Execute()
66 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(0).GetTranslation() - FVector(1.f, 0.f, 0.f)).IsNearlyZero(), TEXT("unexpected transform"))
67 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(1).GetTranslation() - FVector(11.f, 11.f, 12.f)).IsNearlyZero(), TEXT("unexpected transform"))
68 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(2).GetTranslation() - FVector(11.f, 11.f, 12.f)).IsNearlyZero(), TEXT("unexpected transform"))
70 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
71 Записывает в Unit.Mode значение EControlRigModifyBoneMode::OverrideGlobal
72 Вызывает Execute()
73 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(0).GetTranslation() - FVector(1.f, 0.f, 0.f)).IsNearlyZero(), TEXT("unexpected transform"))
74 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(1).GetTranslation() - FVector(10.f, 11.f, 12.f)).IsNearlyZero(), TEXT("unexpected transform"))
75 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(2).GetTranslation() - FVector(10.f, 11.f, 12.f)).IsNearlyZero(), TEXT("unexpected transform"))
77 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
78 Записывает в Unit.Mode значение EControlRigModifyBoneMode::AdditiveLocal
79 Записывает в Unit.Weight значение 0.5f
80 Вызывает Execute()
81 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(0).GetTranslation() - FVector(1.f, 0.f, 0.f)).IsNearlyZero(), TEXT("unexpected transform"))
82 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(1).GetTranslation() - FVector(6.f, 7.5f, 9.f)).IsNearlyZero(), TEXT("unexpected transform"))
83 Вызывает AddErrorIfFalse((Hierarchy->GetGlobalTransform(2).GetTranslation() - FVector(10.f, 11.5f, 13.f)).IsNearlyZero(), TEXT("unexpected transform"))
86 Возвращает true
```

<a id="sym-38080"></a>

## FRigUnit_ModifyTransforms_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.cpp, строка 9 · function

```
FRigUnit_ModifyTransforms_Execute()
```

AST с фрагментами · строки 9–111

```
11 Операция — DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems
15 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
16 Если (Hierarchy)
18   Если (CachedItems.Num() == 0)
20     Вызывает CachedItems.SetNum(ItemToModify.Num())
23   Объявляет — float Minimum = FMath::Min<float>(WeightMinimum, WeightMaximum);
24   Объявляет — float Maximum = FMath::Max<float>(WeightMinimum, WeightMaximum);
26   Если (Weight <= Minimum + SMALL_NUMBER || FMath::IsNearlyEqual(Minimum, Maximum))
28     Завершает вызов без значения
31   Если (CachedItems.Num() == ItemToModify.Num())
33     Объявляет — float T = FMath::Clamp<float>((Weight - Minimum) / (Maximum - Minimum), 0.f, 1.f);
34     Объявляет — bool bNeedsBlend = T < 1.f - SMALL_NUMBER;
36     Объявляет — int32 EntryIndex = 0;
37     Перебор — for (const FRigUnit_ModifyTransforms_PerItem& Entry : ItemToModify)
39       Объявляет — FCachedRigElement& CachedItem = CachedItems[EntryIndex];
40       Если (!CachedItem.UpdateCache(Entry.Item, Hierarchy))
42         Переходит к следующей итерации — continue;
45       Объявляет — FTransform Transform = Entry.Transform;
47       Выбор ветви — switch (Mode)
49         Ветка EControlRigModifyBoneMode::OverrideLocal
51           Если (bNeedsBlend)
53             Записывает в Transform значение FControlRigMathLibrary::LerpTransform(Hierarchy->GetLocalTransform(CachedItem), Transform, T)
55           Вызывает Hierarchy->SetLocalTransform(CachedItem, Transform, true)
56           Выходит из ближайшего цикла или switch — break;
58         Ветка EControlRigModifyBoneMode::OverrideGlobal
60           Если (bNeedsBlend)
62             Записывает в Transform значение FControlRigMathLibrary::LerpTransform(Hierarchy->GetGlobalTransform(CachedItem), Transform, T)
64           Вызывает Hierarchy->SetGlobalTransform(CachedItem, Transform, true)
65           Выходит из ближайшего цикла или switch — break;
67         Ветка EControlRigModifyBoneMode::AdditiveLocal
69           Если (bNeedsBlend)
71             Записывает в Transform значение FControlRigMathLibrary::LerpTransform(FTransform::Identity, Transform, T)
74           Объявляет — FRigTransformElement* TransformElement = const_cast<FRigTransformElement*>(Cast<FRigTransformElement>(CachedItem.GetElement()));
75           Если (TransformElement == nullptr)
77             Завершает вызов без значения
81           Объявляет — ERigTransformType::Type TransformTypeToUse = ERigTransformType::CurrentLocal;
82           Если (TransformElement->GetDirtyState().IsDirty(ERigTransformType::CurrentLocal))
84             Вызывает check(!TransformElement->GetDirtyState().IsDirty(ERigTransformType::CurrentGlobal))
85             Записывает в TransformTypeToUse значение ERigTransformType::CurrentGlobal
88           Записывает в Transform значение Transform * Hierarchy->GetTransform(TransformElement, TransformTypeToUse)
89           Вызывает Hierarchy->SetTransform(TransformElement, Transform, TransformTypeToUse, true)
90           Выходит из ближайшего цикла или switch — break;
92         Ветка EControlRigModifyBoneMode::AdditiveGlobal
94           Если (bNeedsBlend)
96             Записывает в Transform значение FControlRigMathLibrary::LerpTransform(FTransform::Identity, Transform, T)
98           Записывает в Transform значение Hierarchy->GetGlobalTransform(CachedItem) * Transform
99           Вызывает Hierarchy->SetGlobalTransform(CachedItem, Transform, true)
100           Выходит из ближайшего цикла или switch — break;
102         Ветка default
104           Выходит из ближайшего цикла или switch — break;
107       Операция — EntryIndex++
```

<a id="sym-38081"></a>

## FRigUnit_ModifyTransforms::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.cpp, строка 115 · function

```
bool FRigUnit_ModifyTransforms::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

AST · строки 115–127

```
117 Перебор — for(const FRigUnit_ModifyTransforms_PerItem& ItemInfo : ItemToModify)
119   Если (ItemInfo.Item.IsValid())
121     Объявляет — static const UEnum* TypeEnum = StaticEnum<ERigElementType>();
122     Объявляет — const FString Prefix = TypeEnum->GetDisplayNameTextByValue((int64)ItemInfo.Item.Type).ToString();
123     Вызывает InOutTargets.Emplace(FString::Printf(TEXT("%s %s"), *Prefix, *ItemInfo.Item.Name.ToString()), ERigControlType::EulerTransform)
126 Возвращает !InOutTargets.IsEmpty()
```

<a id="sym-38082"></a>

## FRigUnit_ModifyTransforms::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.cpp, строка 129 · function

```
bool FRigUnit_ModifyTransforms::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 129–181

```
131 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
132 Если (Hierarchy == nullptr)
134   Возвращает false
137 Объявляет — const int32 Index = GetIndexFromTarget(InInfo->Target.Name);
138 Если (ItemToModify.IsValidIndex(Index))
140   Если (!InInfo->bInitialized)
142     Записывает в InInfo->OffsetTransform значение FTransform::Identity
144     Объявляет — const FRigElementKey FirstParent = Hierarchy->GetFirstParent(ItemToModify[Index].Item);
146     Выбор ветви — switch(Mode)
148       Ветка EControlRigModifyBoneMode::AdditiveLocal
151         Записывает в InInfo->OffsetTransform значение ItemToModify[Index].Transform.Inverse() * Hierarchy->GetGlobalTransform(ItemToModify[Index].Item)
152         Выходит из ближайшего цикла или switch — break;
154       Ветка EControlRigModifyBoneMode::OverrideLocal
157         Записывает в InInfo->OffsetTransform значение Hierarchy->GetGlobalTransform(FirstParent)
158         Выходит из ближайшего цикла или switch — break;
160       Ветка EControlRigModifyBoneMode::AdditiveGlobal
161       Ветка EControlRigModifyBoneMode::OverrideGlobal
162       Ветка default
166         Выходит из ближайшего цикла или switch — break;
172   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, InInfo->OffsetTransform, false)
173   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, ItemToModify[Index].Transform, false)
174   Если (!InInfo->bInitialized)
176     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, ItemToModify[Index].Transform, true)
178   Возвращает true
180 Возвращает false
```

<a id="sym-38083"></a>

## FRigUnit_ModifyTransforms::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.cpp, строка 183 · function

```
bool FRigUnit_ModifyTransforms::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 183–198

```
185 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
186 Если (Hierarchy == nullptr)
188   Возвращает false
191 Объявляет — const int32 Index = GetIndexFromTarget(InInfo->Target.Name);
192 Если (ItemToModify.IsValidIndex(Index))
194   Записывает в ItemToModify[Index].Transform значение Hierarchy->GetLocalTransform(InInfo->ControlKey)
194   Операция — ;
195   Возвращает true
197 Возвращает false
```

<a id="sym-38084"></a>

## FRigUnit_ModifyTransforms::GetPinsForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.cpp, строка 200 · function

```
TArray<const URigVMPin * > FRigUnit_ModifyTransforms::GetPinsForDirectManipulation(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

AST · строки 200–218

```
202 Объявляет — TArray<const URigVMPin*> AffectedPins;
203 Объявляет — const int32 Index = GetIndexFromTarget(InTarget.Name);
204 Если (ItemToModify.IsValidIndex(Index))
206   Если (const URigVMPin* ItemToModifyArrayPin = InNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_ModifyTransforms, ItemToModify)))
208     Если (const URigVMPin* ItemToModifyElementPin = ItemToModifyArrayPin->FindSubPin(FString::FromInt(Index)))
210       Если (const URigVMPin* TransformPin = ItemToModifyElementPin->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_ModifyTransforms_PerItem, Transform)))
212         Вызывает AffectedPins.Add(TransformPin)
217 Возвращает AffectedPins
```

<a id="sym-38085"></a>

## FRigUnit_ModifyTransforms::GetIndexFromTarget

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.cpp, строка 220 · function

```
int32 FRigUnit_ModifyTransforms::GetIndexFromTarget(const FString & InTarget) const
```

AST · строки 220–255

```
222 Объявляет — FString Left, Right;
223 Если (InTarget.Split(TEXT(" "), &Left, &Right))
225   Объявляет — static const UEnum* TypeEnum = StaticEnum<ERigElementType>();
226   Объявляет — static TArray<FString> DisplayNames;
227   Если (DisplayNames.IsEmpty())
229     Объявляет — const UEnum* ElementTypeEnum = StaticEnum<ERigElementType>();
230     Цикл — for(int64 Index = 0; ; Index++)
232       Если ((ERigElementType)ElementTypeEnum->GetValueByIndex(Index) == ERigElementType::All)
234         Выходит из ближайшего цикла или switch — break;
236       Вызывает DisplayNames.Add(TypeEnum->GetDisplayNameTextByValue(Index).ToString())
240   Объявляет — const int32 TypeIndex = DisplayNames.Find(Left);
241   Если (TypeIndex != INDEX_NONE)
243     Объявляет — const ERigElementType ElementType = (ERigElementType)TypeIndex;
244     Объявляет — const FName ElementName(*Right);
245     Цикл — for(int32 Index = 0; Index < ItemToModify.Num(); Index++)
247       Если (ItemToModify[Index].Item == FRigElementKey(ElementName, ElementType))
249         Возвращает Index
254 Возвращает INDEX_NONE
```

<a id="sym-38086"></a>

## MultiFABRIK::ForwardReach

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 19 · function

```
bool MultiFABRIK::ForwardReach(TArray<FFABRIKChainLink> & InOutChain,const FVector & TargetPosition,float Precision)
```

AST · строки 19–45

```
21 Объявляет — bool bBoneLocationUpdated = false;
22 Объявляет — int32 const NumChainLinks = InOutChain.Num();
23 Объявляет — int32 const TipBoneLinkIndex = NumChainLinks - 1;
26 Объявляет — float Slop = FVector::DistSquared(InOutChain[TipBoneLinkIndex].Position, TargetPosition);
27 Если (Slop > Precision*Precision)
30   Записывает в InOutChain[TipBoneLinkIndex].Position значение TargetPosition
33   Цикл — for (int32 LinkIndex = TipBoneLinkIndex - 1; LinkIndex >= 0; LinkIndex--)
35     Объявляет — FFABRIKChainLink & CurrentLink = InOutChain[LinkIndex];
36     Объявляет — FFABRIKChainLink const & ChildLink = InOutChain[LinkIndex + 1];
38     Записывает в CurrentLink.Position значение ChildLink.Position + (CurrentLink.Position - ChildLink.Position).GetUnsafeNormal() * ChildLink.Length
41   Записывает в bBoneLocationUpdated значение true
44 Возвращает bBoneLocationUpdated
```

<a id="sym-38087"></a>

## MultiFABRIK::BackwardReach

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 48 · function

```
bool MultiFABRIK::BackwardReach(TArray<FFABRIKChainLink> & InOutChain)
```

AST · строки 48–64

```
50 Объявляет — bool bBoneLocationUpdated = false;
51 Объявляет — int32 const NumChainLinks = InOutChain.Num();
55 Цикл — for (int32 LinkIndex = 1; LinkIndex < NumChainLinks; LinkIndex++)
57   Объявляет — FFABRIKChainLink const & ParentLink = InOutChain[LinkIndex - 1];
58   Объявляет — FFABRIKChainLink & CurrentLink = InOutChain[LinkIndex];
60   Записывает в CurrentLink.Position значение ParentLink.Position + (CurrentLink.Position - ParentLink.Position).GetUnsafeNormal() * CurrentLink.Length
63 Возвращает true
```

<a id="sym-38088"></a>

## MultiFABRIK::UpdateTransfomRecusively

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 67 · function

```
void MultiFABRIK::UpdateTransfomRecusively(FRigUnit_MultiFABRIK_ChainGroup & InOutCurrentGroup,TArray<FRigUnit_MultiFABRIK_BoneWorkingData> & InBoneTree)
```

AST · строки 67–86

```
69 Объявляет — float MaxLength = 0.f;
70 Цикл — for (int32 LinkIndex = 0; LinkIndex < InOutCurrentGroup.Chain.Link.Num(); ++LinkIndex)
72   Объявляет — FFABRIKChainLink& Link = InOutCurrentGroup.Chain.Link[LinkIndex];
73   Записывает в Link.Position значение InBoneTree[Link.TransformIndex].Location
74   Записывает в Link.Length значение InBoneTree[Link.TransformIndex].BoneLength
75   Обновляет MaxLength операцией += с Link.Length
78 Записывает в InOutCurrentGroup.Chain.MaxLength значение MaxLength
80 Цикл — for (int32 ChildIndex = 0; ChildIndex < InOutCurrentGroup.Children.Num(); ++ChildIndex)
82   Вызывает UpdateTransfomRecusively(InOutCurrentGroup.Children[ChildIndex], InBoneTree)
```

<a id="sym-38089"></a>

## MultiFABRIK::SolveForwardRecursively

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 89 · function

```
void MultiFABRIK::SolveForwardRecursively(FRigUnit_MultiFABRIK_ChainGroup & InOutCurrentGroup,TArray<FRigUnit_MultiFABRIK_BoneWorkingData> & InBoneTree,const TArrayView<const FRigUnit_MultiFABRIK_EndEffector> & InEffectors,float InPrecision)
```

AST · строки 89–130

```
91 Объявляет — const int32 ChildNum = InOutCurrentGroup.Children.Num();
93 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildNum; ++ChildIndex)
95   Вызывает SolveForwardRecursively(InOutCurrentGroup.Children[ChildIndex], InBoneTree, InEffectors, InPrecision)
98 Объявляет — FRigUnit_MultiFABRIK_Chain& Chain = InOutCurrentGroup.Chain;
102 Если (Chain.EffectorArrayIndex != INDEX_NONE)
105   Записывает в Chain.EffectorLocation значение InEffectors[Chain.EffectorArrayIndex].Location
107 Иначе
107   Если (ensure(ChildNum > 1))
112     Объявляет — FVector BasePosition = FVector::ZeroVector;
113     Цикл — for (int32 ChildIndex = 0; ChildIndex < InOutCurrentGroup.Children.Num(); ++ChildIndex)
115       Обновляет BasePosition операцией += с InOutCurrentGroup.Children[ChildIndex].Chain.Link[0].Position
118     Записывает в Chain.EffectorLocation значение BasePosition / ChildNum
122 Вызывает ForwardReach(Chain.Link, Chain.EffectorLocation, InPrecision)
125 Цикл — for (int32 LinkId = 1; LinkId < Chain.Link.Num(); ++LinkId)
127   Объявляет — FFABRIKChainLink& Link = Chain.Link[LinkId];
128   Записывает в InBoneTree[Link.TransformIndex].Location значение Link.Position
```

<a id="sym-38090"></a>

## MultiFABRIK::SolveBackwardRecursively

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 133 · function

```
void MultiFABRIK::SolveBackwardRecursively(FRigUnit_MultiFABRIK_ChainGroup & InOutCurrentGroup,TArray<FRigUnit_MultiFABRIK_BoneWorkingData> & InBoneTree,float InPrecision)
```

AST · строки 133–162

```
135 Объявляет — FRigUnit_MultiFABRIK_Chain& Chain = InOutCurrentGroup.Chain;
138 Цикл — for (int32 LinkId = 0; LinkId < Chain.Link.Num(); ++LinkId)
140   Объявляет — FFABRIKChainLink& Link = Chain.Link[LinkId];
141   Записывает в Link.Position значение InBoneTree[Link.TransformIndex].Location
146 Вызывает ensure(Chain.Link.Num() >= 1)
147 Вызывает BackwardReach(Chain.Link)
150 Цикл — for (int32 LinkId = 1; LinkId < Chain.Link.Num(); ++LinkId)
152   Объявляет — FFABRIKChainLink& Link = Chain.Link[LinkId];
153   Записывает в InBoneTree[Link.TransformIndex].Location значение Link.Position
156 Объявляет — const int32 ChildNum = InOutCurrentGroup.Children.Num();
158 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildNum; ++ChildIndex)
160   Вызывает SolveBackwardRecursively(InOutCurrentGroup.Children[ChildIndex], InBoneTree, InPrecision)
```

<a id="sym-38091"></a>

## MultiFABRIK::AddNewLinkRecursive

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 165 · function

```
void MultiFABRIK::AddNewLinkRecursive(FChainNode * Current,FRigUnit_MultiFABRIK_ChainGroup & InOutCurrentGroup,TArray<FRigUnit_MultiFABRIK_BoneWorkingData> & InBoneTree,TArray<int32> & InEffectorIndices)
```

AST · строки 165–196

```
167 Если (ensure(Current))
169   Объявляет — FFABRIKChainLink NewLink;
170   Записывает в NewLink.BoneIndex значение InBoneTree[Current->BoneTreeIndex].BoneIndex
171   Записывает в NewLink.TransformIndex значение Current->BoneTreeIndex
172   Вызывает InOutCurrentGroup.Chain.Link.Add(NewLink)
174   Если (Current->Children.Num() > 1)
176     Вызывает InOutCurrentGroup.Children.AddDefaulted(Current->Children.Num())
177     Цикл — for (int32 ChildIndex = 0; ChildIndex < Current->Children.Num(); ++ChildIndex)
180       Вызывает InOutCurrentGroup.Children[ChildIndex].Chain.Link.Add(NewLink)
181       Записывает в InOutCurrentGroup.Children[ChildIndex].RootBoneTreeIndex значение Current->BoneTreeIndex
182       Вызывает AddNewLinkRecursive(Current->Children[ChildIndex], InOutCurrentGroup.Children[ChildIndex], InBoneTree, InEffectorIndices)
185   Иначе
185     Если (Current->Children.Num() == 1)
187       Вызывает AddNewLinkRecursive(Current->Children[0], InOutCurrentGroup, InBoneTree, InEffectorIndices)
189     Иначе
193       Записывает в InOutCurrentGroup.Chain.EffectorArrayIndex значение InEffectorIndices.Find(NewLink.BoneIndex)
```

<a id="sym-38092"></a>

## MultiFABRIK::RecalculateRotationBasedOnDirection

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 199 · function

```
void MultiFABRIK::RecalculateRotationBasedOnDirection(const FVector & OldDir,const FVector & NewDir,FTransform & OutCurrentTransform)
```

AST · строки 199–210

```
202 Объявляет — FVector const RotationAxis = FVector::CrossProduct(OldDir, NewDir).GetSafeNormal();
203 Объявляет — float const RotationAngle = FMath::Acos(FVector::DotProduct(OldDir, NewDir));
204 Объявляет — FQuat const DeltaRotation = FQuat(RotationAxis, RotationAngle);
206 Вызывает ensure(DeltaRotation.IsNormalized())
208 Вызывает OutCurrentTransform.SetRotation(DeltaRotation * OutCurrentTransform.GetRotation())
209 Вызывает OutCurrentTransform.NormalizeRotation()
```

<a id="sym-38093"></a>

## FRigUnit_MultiFABRIK_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 217 · function

```
FRigUnit_MultiFABRIK_Execute()
```

AST с фрагментами · строки 217–470

```
219 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
220 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
221 Если (Hierarchy == nullptr)
223   Завершает вызов без значения
227 Объявляет — FRigUnit_MultiFABRIK_ChainGroup& ChainGroup = WorkData.ChainGroup;
228 Объявляет — TArray<FRigUnit_MultiFABRIK_BoneWorkingData>& BoneTree = WorkData.BoneTree;
229 Объявляет — TArray<FCachedRigElement>& EffectorIndices = WorkData.EffectorBoneIndices;
231 Если (!bIsInitialized)
233   Вызывает EffectorIndices.Reset()
234   Вызывает BoneTree.Reset()
235   Вызывает ChainGroup.Reset()
236   Записывает в bIsInitialized значение true
239 Если (BoneTree.Num() == 0)
242   Объявляет — const FRigElementKey RootKey(RootBone, ERigElementType::Bone);
243   Объявляет — const int32 RootBoneIndex = Hierarchy->GetIndex(RootKey);
244   Если (RootBoneIndex != INDEX_NONE)
247     Цикл — for (int32 Index = 0; Index < Effectors.Num(); ++Index)
249       Объявляет — const FRigElementKey EffectorKey(Effectors[Index].Bone, ERigElementType::Bone);
250       Вызывает EffectorIndices.Add(FCachedRigElement(EffectorKey, Hierarchy))
254     Операция — struct FLocalBoneData { FName BoneName; int32 BoneIndex; FName ParentBoneName; int32 ParentIndex; FLocalBoneData(const FName& InBoneName, int32 InBoneIndex, const FName& InParentBoneName, int32 InParentIndex) : BoneName(InBoneName) , BoneIndex(InBoneIndex) , ParentBoneName(InParentBoneName) , ParentIndex(InParentIndex) {} FLocalBoneData(URigHierarchy* InHierarchy, int32 InBoneIndex) : BoneName(NAME_None) , BoneIndex(InBoneIndex) , ParentBoneName(NAME_None) , ParentIndex(INDEX_NONE) { FRigBaseElement* BoneElement = InHierarchy->Get(InBoneIndex); BoneName = BoneElement->GetFName(); BoneIndex = BoneElement->GetIndex(); if(FRigBaseElement* ParentBoneElement = InHierarchy->GetFirstParent(BoneElement)) { ParentBoneName = ParentBoneElement->GetFName(); ParentIndex = ParentBoneElement->GetIndex(); } } }
287     Объявляет — TMap<FName, int32> ExistingBoneList;
290     Цикл — for (int32 Index = 0; Index < EffectorIndices.Num(); ++Index)
292       Объявляет — const int32 EffectorIndex = EffectorIndices[Index];
293       Если (EffectorIndex != INDEX_NONE)
295         Объявляет — TArray<FLocalBoneData> BoneList;
297         Объявляет — int32 CurrentIndex = EffectorIndex;
298         Тело цикла — do
300           Вызывает BoneList.Insert(FLocalBoneData(Hierarchy, CurrentIndex), 0)
301           Записывает в CurrentIndex значение Hierarchy->GetIndex(Hierarchy->GetFirstParent(Hierarchy->GetKey(CurrentIndex)))
298         Условие продолжения — (CurrentIndex != RootBoneIndex && CurrentIndex != INDEX_NONE)
305         Если (CurrentIndex == RootBoneIndex)
308           Вызывает BoneList.Insert(FLocalBoneData(Hierarchy, RootBoneIndex), 0)
311           Перебор — for (const FLocalBoneData& Bone : BoneList)
314             Объявляет — int32* FoundIndex = ExistingBoneList.Find(Bone.BoneName);
315             Объявляет — int32 TreeIndex = INDEX_NONE;
316             Объявляет — FRigUnit_MultiFABRIK_BoneWorkingData* Data = nullptr;
317             Если (FoundIndex == nullptr)
319               Записывает в TreeIndex значение BoneTree.AddDefaulted()
320               Записывает в Data значение &BoneTree[TreeIndex]
322               Записывает в Data->BoneName значение Bone.BoneName
323               Записывает в Data->BoneIndex значение FCachedRigElement(FRigElementKey(Bone.BoneName, ERigElementType::Bone), Hierarchy)
324               Записывает в Data->ParentIndex значение FCachedRigElement(FRigElementKey(Bone.ParentBoneName, ERigElementType::Bone), Hierarchy)
327               Если (Data->ParentIndex.IsValid())
330                 Записывает в Data->BoneLength значение Hierarchy->GetLocalTransform(Data->BoneIndex).GetTranslation().Size()
332               Иначе
334                 Записывает в Data->BoneLength значение 0.f
338               Объявляет — int32* FoundParent = ExistingBoneList.Find(Bone.ParentBoneName);
339               Если (FoundParent)
341                 Записывает в Data->ParentTreeIndex значение *FoundParent
344               Вызывает ExistingBoneList.Add(Data->BoneName, TreeIndex)
346             Иначе
348               Записывает в TreeIndex значение *FoundIndex
349               Записывает в Data значение &BoneTree[TreeIndex]
352             Если (Data->ParentTreeIndex != INDEX_NONE)
355               Вызывает BoneTree[Data->ParentTreeIndex].ChildrenTreeIndices.AddUnique(TreeIndex)
363     Объявляет — TArray<MultiFABRIK::FChainNode> ChainNodes;
366     Вызывает ChainNodes.AddZeroed(BoneTree.Num())
367     Цикл — for (int32 Index = 0; Index < BoneTree.Num(); ++Index)
369       Объявляет — const int32 ParentTreeIndex = BoneTree[Index].ParentTreeIndex;
370       Записывает в ChainNodes[Index].Parent значение (ParentTreeIndex != INDEX_NONE)? &ChainNodes[ParentTreeIndex] : nullptr
371       Записывает в ChainNodes[Index].BoneTreeIndex значение Index
375     Цикл — for (int32 Index = 0; Index < BoneTree.Num(); ++Index)
377       Если (BoneTree[Index].ChildrenTreeIndices.Num() > 0)
379         Вызывает ChainNodes[Index].Children.AddZeroed(BoneTree[Index].ChildrenTreeIndices.Num())
381         Цикл — for (int32 ChildIndex = 0; ChildIndex < BoneTree[Index].ChildrenTreeIndices.Num(); ++ChildIndex)
383           Объявляет — const int32 ChildTreeIndex = BoneTree[Index].ChildrenTreeIndices[ChildIndex];
384           Записывает в ChainNodes[Index].Children[ChildIndex] значение (ChildTreeIndex != INDEX_NONE) ? &ChainNodes[ChildTreeIndex] : nullptr
392     Если (ChainNodes.Num() > 0)
394       Записывает в ChainGroup.RootBoneTreeIndex значение 0
399       Объявляет — TArray<int32> ResolvedEffectorIndices;
400       Вызывает ResolvedEffectorIndices.Reserve(EffectorIndices.Num())
401       Перебор — for (FCachedRigElement& EffectorIndex : EffectorIndices)
403         Вызывает ResolvedEffectorIndices.Add(EffectorIndex)
405       Вызывает MultiFABRIK::AddNewLinkRecursive(&ChainNodes[0], ChainGroup, BoneTree, ResolvedEffectorIndices)
410 Если (BoneTree.Num() > 0)
413   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneTree.Num(); ++BoneIndex)
416     Записывает в BoneTree[BoneIndex].Location значение Hierarchy->GetGlobalTransform(BoneTree[BoneIndex].BoneIndex).GetLocation()
419   Объявляет — FVector RootLocation = BoneTree[0].Location;
423   Объявляет — const TArrayView<const FRigUnit_MultiFABRIK_EndEffector> EffectorsView(Effectors.GetData(), Effectors.Num());
424   Цикл — for (int32 IterIndex = 0; IterIndex < MaxIterations; ++IterIndex)
427     Вызывает MultiFABRIK::UpdateTransfomRecusively(ChainGroup, BoneTree)
428     Вызывает MultiFABRIK::SolveForwardRecursively(ChainGroup, BoneTree, EffectorsView, Precision)
431     Записывает в BoneTree[0].Location значение RootLocation
434     Вызывает MultiFABRIK::SolveBackwardRecursively(ChainGroup, BoneTree, Precision)
437   Объявляет — TArray<FTransform> NewTransforms;
440   Объявляет — const int32 NumBones = BoneTree.Num();
441   Вызывает NewTransforms.AddUninitialized(NumBones)
442   Записывает в NewTransforms[0] значение Hierarchy->GetGlobalTransform(BoneTree[0].BoneIndex)
445   Цикл — for (int32 BoneIndex = 1; BoneIndex < NumBones; ++BoneIndex)
448     Записывает в NewTransforms[BoneIndex] значение Hierarchy->GetGlobalTransform(BoneTree[BoneIndex].BoneIndex)
449     Объявляет — FTransform ParentTransform = Hierarchy->GetGlobalTransform(BoneTree[BoneIndex].ParentIndex);
450     Объявляет — FVector NewParentLocation = BoneTree[BoneTree[BoneIndex].ParentTreeIndex].Location;
453     Объявляет — const FVector OldDir = (NewTransforms[BoneIndex].GetLocation()-ParentTransform.GetLocation()).GetUnsafeNormal();
456     Объявляет — const FVector NewDir = (BoneTree[BoneIndex].Location - NewParentLocation).GetUnsafeNormal();
458     Вызывает NewTransforms[BoneIndex].SetLocation(BoneTree[BoneIndex].Location)
459     Вызывает MultiFABRIK::RecalculateRotationBasedOnDirection(OldDir, NewDir, NewTransforms[BoneTree[BoneIndex].ParentTreeIndex])
463   Цикл — for (int32 BoneIndex = 1; BoneIndex < NumBones; ++BoneIndex)
467     Вызывает Hierarchy->SetGlobalTransform(BoneTree[BoneIndex].BoneIndex, NewTransforms[BoneIndex], bPropagateToChildren)
```

<a id="sym-38094"></a>

## FRigUnit_MultiFABRIK_Execute::FLocalBoneData::FLocalBoneData

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 261 · function

```
FRigUnit_MultiFABRIK_Execute::FLocalBoneData::FLocalBoneData(const FName & InBoneName,int32 InBoneIndex,const FName & InParentBoneName,int32 InParentIndex)
```

AST · строки 261–266

```
262 Инициализирует — : BoneName(InBoneName) , BoneIndex(InBoneIndex) , ParentBoneName(InParentBoneName) , ParentIndex(InParentIndex)
266 Пустое тело функции.
```

<a id="sym-38095"></a>

## FRigUnit_MultiFABRIK_Execute::FLocalBoneData::FLocalBoneData

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 268 · function

```
FRigUnit_MultiFABRIK_Execute::FLocalBoneData::FLocalBoneData(URigHierarchy * InHierarchy,int32 InBoneIndex)
```

AST · строки 268–283

```
269 Инициализирует — : BoneName(NAME_None) , BoneIndex(InBoneIndex) , ParentBoneName(NAME_None) , ParentIndex(INDEX_NONE)
274 Объявляет — FRigBaseElement* BoneElement = InHierarchy->Get(InBoneIndex);
275 Записывает в BoneName значение BoneElement->GetFName()
276 Записывает в BoneIndex значение BoneElement->GetIndex()
278 Если (FRigBaseElement* ParentBoneElement = InHierarchy->GetFirstParent(BoneElement))
280   Записывает в ParentBoneName значение ParentBoneElement->GetFName()
281   Записывает в ParentIndex значение ParentBoneElement->GetIndex()
```

<a id="sym-38096"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.cpp, строка 475 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_MultiFABRIK)
```

AST · строки 475–515

```
477 Объявляет — const FRigElementKey Root = Controller->AddBone(TEXT("Root"), FRigElementKey(), FTransform(FVector(1.f, 0.f, 0.f)), true, ERigBoneType::User);
478 Объявляет — const FRigElementKey Chain1_0 = Controller->AddBone(TEXT("Chain1_0"), Root, FTransform(FVector(1.f, 2.f, 0.f)), true, ERigBoneType::User);
479 Объявляет — const FRigElementKey Chain1_1 = Controller->AddBone(TEXT("Chain1_1"), Chain1_0, FTransform(FVector(3.f, 2.f, 0.f)), true, ERigBoneType::User);
480 Объявляет — const FRigElementKey Chain2_0 = Controller->AddBone(TEXT("Chain2_0"), Root, FTransform(FVector(-2.f, 0.f, 0.f)), true, ERigBoneType::User);
481 Объявляет — const FRigElementKey Chain2_1 = Controller->AddBone(TEXT("Chain2_1"), Chain2_0, FTransform(FVector(-2.f, 3.f, 0.f)), true, ERigBoneType::User);
485 Вызывает Execute()
487 Записывает в Unit.RootBone значение TEXT("Root")
488 Вызывает Unit.Effectors.AddDefaulted(2)
491 Вызывает InitAndExecute()
494 Записывает в Unit.Effectors[0].Bone значение TEXT("Chain1_1")
495 Записывает в Unit.Effectors[0].Location значение FVector(3.f, 2.f, 0.f)
496 Записывает в Unit.Effectors[1].Bone значение TEXT("Chain2_1")
497 Записывает в Unit.Effectors[1].Location значение FVector(-2.f, 3.f, 0.f)
498 Записывает в Unit.bPropagateToChildren значение true
500 Вызывает InitAndExecute()
501 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(Chain1_1).GetTranslation().Equals(FVector(3.f, 2.f, 0.f)), TEXT("unexpected transform"))
502 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(Chain2_1).GetTranslation().Equals(FVector(-2.f, 3.f, 0.f)), TEXT("unexpected transform"))
505 Записывает в Unit.Effectors[0].Bone значение TEXT("Chain1_1")
506 Записывает в Unit.Effectors[0].Location значение FVector(4.f, 0.f, 0.f)
507 Записывает в Unit.Effectors[1].Bone значение TEXT("Chain2_1")
508 Записывает в Unit.Effectors[1].Location значение FVector(0.f, -5.f, 0.f)
509 Записывает в Unit.bPropagateToChildren значение true
511 Вызывает InitAndExecute()
512 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(Chain1_1).GetTranslation().Equals(FVector(4.f, 0.f, 0.f), 0.1f), TEXT("unexpected transform"))
513 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(Chain2_1).GetTranslation().Equals(FVector(0.f, -5.f, 0.f), 0.1f), TEXT("unexpected transform"))
514 Возвращает true
```

<a id="sym-38097"></a>

## FRigUnit_SlideChain_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SlideChain.cpp, строка 9 · function

```
FRigUnit_SlideChain_Execute()
```

AST · строки 9–28

```
11 Объявляет — FRigElementKeyCollection Items;
12 Если (WorkData.CachedItems.Num() == 0)
14   Записывает в Items значение FRigElementKeyCollection::MakeFromChain( ExecuteContext.Hierarchy, FRigElementKey(StartBone, ERigElementType::Bone), FRigElementKey(EndBone, ERigElementType::Bone), false /* reverse */ )
22 Вызывает FRigUnit_SlideChainPerItem::StaticExecute( ExecuteContext, Items, SlideAmount, bPropagateToChildren, WorkData)
```

<a id="sym-38098"></a>

## FRigUnit_SlideChain::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SlideChain.cpp, строка 30 · function

```
FRigVMStructUpgradeInfo FRigUnit_SlideChain::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–34

```
33 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38099"></a>

## FRigUnit_SlideChainPerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SlideChain.cpp, строка 36 · function

```
FRigUnit_SlideChainPerItem_Execute()
```

Передаёт управление FRigUnit_SlideChainItemArray::StaticExecute с аргументами ExecuteContext, Items.Keys, SlideAmount, bPropagateToChildren, WorkData. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FRigUnit_SlideChainItemArray::StaticExecute(ExecuteContext, Items.Keys, SlideAmount, bPropagateToChildren, WorkData)
```

<a id="sym-38100"></a>

## FRigUnit_SlideChainPerItem::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SlideChain.cpp, строка 41 · function

```
FRigVMStructUpgradeInfo FRigUnit_SlideChainPerItem::GetUpgradeInfo() const
```

AST · строки 41–49

```
43 Объявляет — FRigUnit_SlideChainItemArray NewNode;
44 Записывает в NewNode.Items значение Items.Keys
45 Записывает в NewNode.SlideAmount значение SlideAmount
46 Записывает в NewNode.bPropagateToChildren значение bPropagateToChildren
48 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38101"></a>

## FRigUnit_SlideChainItemArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SlideChain.cpp, строка 51 · function

```
FRigUnit_SlideChainItemArray_Execute()
```

AST · строки 51–163

```
53 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
54 Если (Hierarchy == nullptr)
56   Завершает вызов без значения
59 Объявляет — float& ChainLength = WorkData.ChainLength;
60 Объявляет — TArray<float>& ItemSegments = WorkData.ItemSegments;
61 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
62 Объявляет — TArray<FTransform>& Transforms = WorkData.Transforms;
63 Объявляет — TArray<FTransform>& BlendedTransforms = WorkData.BlendedTransforms;
65 Если (CachedItems.Num() == 0 && Items.Num() > 1)
67   Вызывает ItemSegments.Reset()
68   Вызывает Transforms.Reset()
69   Вызывает BlendedTransforms.Reset()
70   Записывает в ChainLength значение 0.f
72   Перебор — for (FRigElementKey Item : Items)
74     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
77   Если (CachedItems.Num() < 2)
79     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough bones. You need at least two in the chain!"))
80     Завершает вызов без значения
83   Вызывает ItemSegments.SetNumZeroed(CachedItems.Num())
84   Записывает в ItemSegments[0] значение 0
85   Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
87     Объявляет — FVector A = Hierarchy->GetGlobalTransform(CachedItems[Index - 1]).GetLocation();
88     Объявляет — FVector B = Hierarchy->GetGlobalTransform(CachedItems[Index]).GetLocation();
89     Записывает в ItemSegments[Index] значение (A - B).Size()
90     Обновляет ChainLength операцией += с ItemSegments[Index]
93   Вызывает Transforms.SetNum(CachedItems.Num())
94   Вызывает BlendedTransforms.SetNum(CachedItems.Num())
97 Если (CachedItems.Num() < 2 || ChainLength < SMALL_NUMBER)
99   Завершает вызов без значения
102 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
104   Записывает в Transforms[Index] значение Hierarchy->GetGlobalTransform(CachedItems[Index])
107 Цикл — for (int32 Index = 0; Index < Transforms.Num(); Index++)
109   Объявляет — int32 TargetIndex = Index;
110   Объявляет — float Ratio = 0.f;
111   Объявляет — float SlidePerBone = -SlideAmount * ChainLength;
113   Если (SlidePerBone > 0)
115     Цикл с условием — while (SlidePerBone > SMALL_NUMBER && TargetIndex < Transforms.Num() - 1)
117       Операция — TargetIndex++
118       Обновляет SlidePerBone операцией -= с ItemSegments[TargetIndex]
121   Иначе
123     Цикл с условием — while (SlidePerBone < -SMALL_NUMBER && TargetIndex > 0)
125       Обновляет SlidePerBone операцией += с ItemSegments[TargetIndex]
126       Операция — TargetIndex--
130   Если (TargetIndex < Transforms.Num() - 1)
132     Если (ItemSegments[TargetIndex + 1] > SMALL_NUMBER)
134       Если (SlideAmount < -SMALL_NUMBER)
136         Записывает в Ratio значение FMath::Clamp<float>(1.f - FMath::Abs<float>(SlidePerBone / ItemSegments[TargetIndex + 1]), 0.f, 1.f)
138       Иначе
140         Записывает в Ratio значение FMath::Clamp<float>(SlidePerBone / ItemSegments[TargetIndex + 1], 0.f, 1.f)
145   Записывает в BlendedTransforms[Index] значение Transforms[TargetIndex]
146   Если (TargetIndex < Transforms.Num() - 1 && Ratio > SMALL_NUMBER && Ratio < 1.f - SMALL_NUMBER)
148     Записывает в BlendedTransforms[Index] значение FControlRigMathLibrary::LerpTransform(BlendedTransforms[Index], Transforms[TargetIndex + 1], Ratio)
152 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
154   Если (Index < CachedItems.Num() - 1)
156     Объявляет — FVector CurrentX = BlendedTransforms[Index].GetRotation().GetAxisX();
157     Объявляет — FVector DesiredX = BlendedTransforms[Index + 1].GetLocation() - BlendedTransforms[Index].GetLocation();
158     Объявляет — FQuat OffsetQuat = FQuat::FindBetweenVectors(CurrentX, DesiredX);
159     Вызывает BlendedTransforms[Index].SetRotation(OffsetQuat * BlendedTransforms[Index].GetRotation())
161   Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], BlendedTransforms[Index], bPropagateToChildren)
```

<a id="sym-38102"></a>

## FRigUnit_SphericalPoseReader_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 9 · function

```
FRigUnit_SphericalPoseReader_Execute()
```

AST с фрагментами · строки 9–133

```
11 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
13 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
14 Если (Hierarchy == nullptr)
16   Завершает вызов без значения
19 Если (!DriverCache.UpdateCache(DriverItem, Hierarchy))
21   Завершает вызов без значения
25 Вызывает RemapAndConvertInputs( InnerRegion, OuterRegion, ActiveRegionSize, ActiveRegionScaleFactors, FalloffSize, FalloffRegionScaleFactors, FlipWidthScaling, FlipHeightScaling)
36 Вызывает OptionalParentCache.UpdateCache(OptionalParentItem, Hierarchy)
37 Объявляет — FRigElementKey ParentElementKey = OptionalParentCache.IsValid() ? OptionalParentCache.GetKey() : Hierarchy->GetFirstParent(DriverCache.GetKey());
38 Объявляет — FTransform GlobalDriverParentTransform = Hierarchy->GetGlobalTransform(ParentElementKey, false);
41 Если (!bCachedInitTransforms || // haven't cached yet? !CachedRotationOffset.Equals(RotationOffset) || // rotation offset modified CachedParentElementKey != ParentElementKey)
45   Записывает в bCachedInitTransforms значение true
46   Записывает в CachedRotationOffset значение RotationOffset
47   Записывает в CachedParentElementKey значение ParentElementKey
49   Объявляет — FTransform GlobalDriverParentTransformInitInverse;
50   Если (OptionalParentCache.IsValid())
52     Записывает в GlobalDriverParentTransformInitInverse значение Hierarchy->GetGlobalTransformByIndex(OptionalParentCache, true).Inverse()
53   Иначе
56     Записывает в GlobalDriverParentTransformInitInverse значение Hierarchy->GetParentTransformByIndex(DriverCache, true).Inverse()
60   Объявляет — const FTransform GlobalDriverTransformInit = Hierarchy->GetGlobalTransformByIndex(DriverCache, true);
61   Записывает в LocalDriverTransformInit значение GlobalDriverTransformInit * GlobalDriverParentTransformInitInverse
63   Объявляет — FQuat RotationOffsetQuat = FQuat::MakeFromEuler(RotationOffset);
64   Вызывает LocalDriverTransformInit.SetRotation(LocalDriverTransformInit.GetRotation() * RotationOffsetQuat)
68 Объявляет — const FTransform GlobalDriverTransform = Hierarchy->GetGlobalTransformByIndex(DriverCache);
69 Объявляет — FTransform WorldOffset = LocalDriverTransformInit * GlobalDriverParentTransform;
70 Вызывает WorldOffset.SetLocation(GlobalDriverTransform.GetLocation())
73 Объявляет — const FVector CurrentGlobalDriverAxis = GlobalDriverTransform.GetRotation().RotateVector(DriverAxis);
74 Записывает в DriverNormal значение WorldOffset.InverseTransformVectorNoScale(CurrentGlobalDriverAxis).GetSafeNormal()
81 Объявляет — float DriverDotZAxis = FVector::DotProduct(DriverNormal, FVector::ZAxisVector);
82 Если (FMath::IsNearlyEqual(DriverDotZAxis, -1.0f, KINDA_SMALL_NUMBER))
85   Записывает в OutputParam значение 0.0f
86   Вызывает Debug.DrawDebug(WorldOffset, ExecuteContext.GetDrawInterface(), InnerRegion, OuterRegion, DriverNormal, Driver2D, OutputParam)
87   Завершает вызов без значения
91 Объявляет — const float AngleFromForward = FMath::Acos(DriverDotZAxis);
92 Объявляет — const float Mag = RemapRange(AngleFromForward, 0.0f, PI, 0.0f, 1.0f);
93 Если (FMath::IsNearlyZero(Mag))
97   Записывает в OutputParam значение 1.0f
98   Вызывает Debug.DrawDebug(WorldOffset, ExecuteContext.GetDrawInterface(), InnerRegion, OuterRegion, DriverNormal, Driver2D, OutputParam)
99   Завершает вызов без значения
103 Записывает в Driver2D значение DriverNormal
104 Если (Mag > SMALL_NUMBER)
106   Записывает в Driver2D.Z значение 0.0f
107   Вызывает Driver2D.Normalize()
108   Обновляет Driver2D операцией *= с Mag
110 Записывает в Driver2D.Z значение -1.0f
112 Объявляет — const float PointX = Driver2D.X;
113 Объявляет — const float PointY = Driver2D.Y;
115 Объявляет — float EllipseWidth;
116 Объявляет — float EllipseHeight;
119 Вызывает InnerRegion.GetEllipseWidthAndHeight(PointX, PointY, EllipseWidth, EllipseHeight)
120 Объявляет — FEllipseQuery InnerEllipseResults;
121 Вызывает DistanceToEllipse(PointX, PointY, EllipseWidth, EllipseHeight, InnerEllipseResults)
124 Вызывает OuterRegion.GetEllipseWidthAndHeight(PointX, PointY, EllipseWidth, EllipseHeight)
125 Объявляет — FEllipseQuery OuterEllipseResults;
126 Вызывает DistanceToEllipse(PointX, PointY, EllipseWidth, EllipseHeight, OuterEllipseResults)
129 Записывает в OutputParam значение CalcOutputParam(InnerEllipseResults, OuterEllipseResults)
132 Вызывает Debug.DrawDebug(WorldOffset, ExecuteContext.GetDrawInterface(), InnerRegion, OuterRegion, DriverNormal, Driver2D, OutputParam)
```

<a id="sym-38103"></a>

## FRigUnit_SphericalPoseReader::RemapAndConvertInputs

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 135 · function

```
void FRigUnit_SphericalPoseReader::RemapAndConvertInputs(FSphericalRegion & InnerRegion,FSphericalRegion & OuterRegion,const float ActiveRegionSize,const FRegionScaleFactors & ActiveRegionScaleFactors,const float FalloffSize,const FRegionScaleFactors & FalloffRegionScaleFactors,const bool FlipWidth,const bool FlipHeight)
```

AST · строки 135–183

```
146 Объявляет — float RegionAngle = ActiveRegionSize * 180.0f;
147 Записывает в RegionAngle значение FMath::Min(FMath::Max(0.5f, RegionAngle), 178.0f)
149 Записывает в InnerRegion.RegionAngleRadians значение FMath::DegreesToRadians(RegionAngle)
150 Записывает в InnerRegion.ScaleFactors значение ActiveRegionScaleFactors
153 Объявляет — float FalloffAngle = FalloffSize * 180.0f;
154 Записывает в FalloffAngle значение FMath::Min(FMath::Max(RegionAngle+1.0f, FalloffAngle), 179.0f)
155 Записывает в OuterRegion.RegionAngleRadians значение FMath::DegreesToRadians(FalloffAngle)
158 Объявляет — const float InvOuterAngleRadians = 1.0f / OuterRegion.RegionAngleRadians;
160 Объявляет — const float PosWidthMin = (InnerRegion.RegionAngleRadians * ActiveRegionScaleFactors.PositiveWidth) * InvOuterAngleRadians;
161 Записывает в OuterRegion.ScaleFactors.PositiveWidth значение FMath::Lerp(PosWidthMin, 1.0f, FalloffRegionScaleFactors.PositiveWidth)
163 Объявляет — const float NegWidthMin = (InnerRegion.RegionAngleRadians * ActiveRegionScaleFactors.NegativeWidth) * InvOuterAngleRadians;
164 Записывает в OuterRegion.ScaleFactors.NegativeWidth значение FMath::Lerp(NegWidthMin, 1.0f, FalloffRegionScaleFactors.NegativeWidth)
166 Объявляет — const float PosHeightMin = (InnerRegion.RegionAngleRadians * ActiveRegionScaleFactors.PositiveHeight) * InvOuterAngleRadians;
167 Записывает в OuterRegion.ScaleFactors.PositiveHeight значение FMath::Lerp(PosHeightMin, 1.0f, FalloffRegionScaleFactors.PositiveHeight)
169 Объявляет — const float NegHeightMin = (InnerRegion.RegionAngleRadians * ActiveRegionScaleFactors.NegativeHeight) * InvOuterAngleRadians;
170 Записывает в OuterRegion.ScaleFactors.NegativeHeight значение FMath::Lerp(NegHeightMin, 1.0f, FalloffRegionScaleFactors.NegativeHeight)
173 Если (FlipWidth)
175   Вызывает Swap(InnerRegion.ScaleFactors.PositiveWidth, InnerRegion.ScaleFactors.NegativeWidth)
176   Вызывает Swap(OuterRegion.ScaleFactors.PositiveWidth, OuterRegion.ScaleFactors.NegativeWidth)
178 Если (FlipHeight)
180   Вызывает Swap(InnerRegion.ScaleFactors.PositiveHeight, InnerRegion.ScaleFactors.NegativeHeight)
181   Вызывает Swap(OuterRegion.ScaleFactors.PositiveHeight, OuterRegion.ScaleFactors.NegativeHeight)
```

<a id="sym-38104"></a>

## FRigUnit_SphericalPoseReader::CalcOutputParam

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 185 · function

```
float FRigUnit_SphericalPoseReader::CalcOutputParam(const FEllipseQuery & InnerEllipseResults,const FEllipseQuery & OuterEllipseResults)
```

AST · строки 185–209

```
189 Если (InnerEllipseResults.IsInside)
191   Возвращает 1.0f
194 Если (!OuterEllipseResults.IsInside)
196   Возвращает 0.0f
200 Объявляет — const float DistanceToOuter = FMath::Sqrt(OuterEllipseResults.DistSq);
201 Объявляет — const float DistanceToInner = FMath::Sqrt(InnerEllipseResults.DistSq);
202 Объявляет — const float TotalDistance = DistanceToInner + DistanceToOuter;
203 Если (TotalDistance < 0.0001f)
205   Возвращает 0.0f
208 Возвращает 1.0f - (DistanceToInner / TotalDistance)
```

<a id="sym-38105"></a>

## FRigUnit_SphericalPoseReader::DistanceToEllipse

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 211 · function

```
void FRigUnit_SphericalPoseReader::DistanceToEllipse(const float InX,const float InY,const float SizeX,const float SizeY,FEllipseQuery & OutEllipseQuery)
```

AST · строки 211–275

```
219 Если (SizeX <= KINDA_SMALL_NUMBER || SizeY <= KINDA_SMALL_NUMBER)
221   Записывает в OutEllipseQuery.ClosestX значение 0.0f
222   Записывает в OutEllipseQuery.ClosestY значение 0.0f
223   Записывает в OutEllipseQuery.DistSq значение FMath::Pow(InX, 2.f) + FMath::Pow(InY, 2.f)
224   Записывает в OutEllipseQuery.IsInside значение OutEllipseQuery.DistSq <= KINDA_SMALL_NUMBER
225   Завершает вызов без значения
228 Объявляет — const float PX = FMath::Abs(InX);
229 Объявляет — const float PY = FMath::Abs(InY);
231 Объявляет — const float SizeXSq = SizeX * SizeX;
232 Объявляет — const float SizeYSq = SizeY * SizeY;
234 Объявляет — const float InvSizeX = 1.0f / SizeX;
235 Объявляет — const float InvSizeY = 1.0f / SizeY;
237 Объявляет — float TX = 0.70710678118f;
238 Объявляет — float TY = 0.70710678118f;
240 Объявляет — const int Iterations = 2;
241 Цикл — for (int i=0; i<Iterations; ++i)
243   Объявляет — const float ScaledX = SizeX * TX;
244   Объявляет — const float ScaledY = SizeY * TY;
246   Объявляет — const float EX = (SizeXSq - SizeYSq) * (TX * TX * TX) * InvSizeX;
247   Объявляет — const float EY = (SizeYSq - SizeXSq) * (TY * TY * TY) * InvSizeY;
249   Объявляет — const float RX = ScaledX - EX;
250   Объявляет — const float RY = ScaledY - EY;
252   Объявляет — const float QX = PX - EX;
253   Объявляет — const float QY = PY - EY;
255   Объявляет — const float R = FMath::Sqrt(RX * RX + RY * RY);
256   Объявляет — const float Q = FMath::Sqrt(QY * QY + QX * QX);
258   Записывает в TX значение FMath::Min(1.f, FMath::Max(0.f, (QX * R / Q + EX) * InvSizeX))
259   Записывает в TY значение FMath::Min(1.f, FMath::Max(0.f, (QY * R / Q + EY) * InvSizeY))
261   Объявляет — const float InvT = 1.0f / FMath::Sqrt(TX * TX + TY * TY);
263   Обновляет TX операцией *= с InvT
264   Обновляет TY операцией *= с InvT
267 Записывает в OutEllipseQuery.ClosestX значение SizeX * (InX < 0 ? -TX : TX)
268 Записывает в OutEllipseQuery.ClosestY значение SizeY * (InY < 0 ? -TY : TY)
269 Объявляет — const float ToClosestX = OutEllipseQuery.ClosestX - InX;
270 Объявляет — const float ToClosestY = OutEllipseQuery.ClosestY - InY;
271 Записывает в OutEllipseQuery.DistSq значение FMath::Pow(ToClosestX, 2.f) + FMath::Pow(ToClosestY, 2.f)
272 Объявляет — const float CenterToClosestDistSq = FMath::Pow(OutEllipseQuery.ClosestX, 2.f) + FMath::Pow(OutEllipseQuery.ClosestY, 2.f);
273 Объявляет — const float CenterToInputDistSq = FMath::Pow(InX, 2.f) + FMath::Pow(InY, 2.f);
274 Записывает в OutEllipseQuery.IsInside значение CenterToClosestDistSq > CenterToInputDistSq
```

<a id="sym-38106"></a>

## FRigUnit_SphericalPoseReader::RemapRange

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 277 · function

```
float FRigUnit_SphericalPoseReader::RemapRange(const float T,const float AStart,const float AEnd,const float BStart,const float BEnd)
```

AST · строки 277–286

```
284 Вызывает check(FMath::Abs(AEnd - AStart) > 0.0f)
285 Возвращает BStart + (T - AStart) * (BEnd - BStart) / (AEnd - AStart)
```

<a id="sym-38107"></a>

## FRigUnit_SphericalPoseReader::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 300 · function

```
bool FRigUnit_SphericalPoseReader::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

AST · строки 300–327

```
307 Объявляет — static const FString RotationOffsetName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, RotationOffset);
308 Объявляет — static const FString ActiveRegionSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, ActiveRegionSize);
309 Объявляет — static const FString FalloffSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, FalloffSize);
313 Вызывает InOutTargets.Reset()
314 Вызывает InOutTargets.Add({RotationOffsetName, ERigControlType::Rotator})
315 Вызывает InOutTargets.Add({ActiveRegionSizeName, ERigControlType::Scale})
316 Вызывает InOutTargets.Add({FalloffSizeName, ERigControlType::Scale})
317 Вызывает InOutTargets.Add({SPR_PosWidthTarget, ERigControlType::Float})
318 Вызывает InOutTargets.Add({SPR_PosHeightTarget, ERigControlType::Float})
319 Вызывает InOutTargets.Add({SPR_NegWidthTarget, ERigControlType::Float})
320 Вызывает InOutTargets.Add({SPR_NegHeightTarget, ERigControlType::Float})
321 Вызывает InOutTargets.Add({SPR_FallPosWidthTarget, ERigControlType::Float})
322 Вызывает InOutTargets.Add({SPR_FallPosHeightTarget, ERigControlType::Float})
323 Вызывает InOutTargets.Add({SPR_FallNegWidthTarget, ERigControlType::Float})
324 Вызывает InOutTargets.Add({SPR_FallNegHeightTarget, ERigControlType::Float})
326 Возвращает true
```

<a id="sym-38108"></a>

## FRigUnit_SphericalPoseReader::ConfigureDirectManipulationControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 329 · function

```
void FRigUnit_SphericalPoseReader::ConfigureDirectManipulationControl(const URigVMUnitNode * InNode,TSharedPtr<FRigDirectManipulationInfo> InInfo,FRigControlSettings & InOutSettings,FRigControlValue & InOutValue) const
```

AST · строки 329–355

```
335 Если (InInfo->Target.Name.StartsWith(TEXT("ActiveRegionScaleFactors."), ESearchCase::CaseSensitive) || InInfo->Target.Name.StartsWith(TEXT("FalloffRegionScaleFactors."), ESearchCase::CaseSensitive))
338   Записывает в InOutSettings.ControlType значение ERigControlType::Float
339   Записывает в InOutSettings.PrimaryAxis значение ERigControlAxis::X
340   Записывает в InOutValue значение FRigControlValue::Make(1.0f)
341   Завершает вызов без значения
344 Объявляет — static const FString ActiveRegionSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, ActiveRegionSize);
345 Объявляет — static const FString FalloffSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, FalloffSize);
346 Если (InInfo->Target.Name.Equals(ActiveRegionSizeName, ESearchCase::CaseSensitive) || InInfo->Target.Name.Equals(FalloffSizeName, ESearchCase::CaseSensitive))
349   Записывает в InOutSettings.ControlType значение ERigControlType::Scale
350   Записывает в InOutValue значение FRigControlValue::Make(FVector::OneVector)
351   Завершает вызов без значения
354 Вызывает FRigUnit::ConfigureDirectManipulationControl(InNode, InInfo, InOutSettings, InOutValue)
```

<a id="sym-38109"></a>

## FRigUnit_SphericalPoseReader::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 357 · function

```
bool FRigUnit_SphericalPoseReader::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 357–630

```
363 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
364 Объявляет — const FRigUnit_SphericalPoseReader* PoseReader = reinterpret_cast<const FRigUnit_SphericalPoseReader*>(InInstance->GetStructMemory());
368 Если (!PoseReader->DriverCache.IsValid())
370   Возвращает FRigUnit::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
373 Объявляет — static const FString RotationOffsetName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, RotationOffset);
374 Если (InInfo->Target.Name.Equals(RotationOffsetName, ESearchCase::CaseSensitive))
376   Объявляет — const FQuat CurrentOffsetQuat = FQuat::MakeFromEuler(PoseReader->RotationOffset);
380   Объявляет — FTransform BaseLocalTransform = PoseReader->LocalDriverTransformInit;
381   Вызывает BaseLocalTransform.SetRotation(PoseReader->LocalDriverTransformInit.GetRotation() * CurrentOffsetQuat.Inverse())
383   Объявляет — const FRigElementKey ParentKey = PoseReader->OptionalParentCache.IsValid() ? PoseReader->OptionalParentCache.GetKey() : Hierarchy->GetFirstParent(PoseReader->DriverCache.GetKey());
386   Объявляет — FTransform OffsetTransform = BaseLocalTransform * Hierarchy->GetGlobalTransform(ParentKey, false);
387   Вызывает OffsetTransform.SetLocation(Hierarchy->GetGlobalTransformByIndex(PoseReader->DriverCache).GetLocation())
390   Объявляет — const FTransform LocalRotTransform(CurrentOffsetQuat);
391   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, false)
392   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalRotTransform, false)
393   Если (!InInfo->bInitialized)
395     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, true)
396     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalRotTransform, true)
398   Возвращает true
401 Если (InInfo->Target.Name.StartsWith(TEXT("ActiveRegionScaleFactors."), ESearchCase::CaseSensitive))
410   Объявляет — const FRigElementKey ParentKey = PoseReader->OptionalParentCache.IsValid() ? PoseReader->OptionalParentCache.GetKey() : Hierarchy->GetFirstParent(PoseReader->DriverCache.GetKey());
413   Объявляет — FTransform OffsetTransform = PoseReader->LocalDriverTransformInit * Hierarchy->GetGlobalTransform(ParentKey, false);
414   Вызывает OffsetTransform.SetLocation(Hierarchy->GetGlobalTransformByIndex(PoseReader->DriverCache).GetLocation())
419   Объявляет — const FQuat PosWidthRot = PoseReader->FlipWidthScaling ? FQuat(FVector::ZAxisVector, PI) : FQuat::Identity;
420   Объявляет — const FQuat NegWidthRot = PoseReader->FlipWidthScaling ? FQuat::Identity : FQuat(FVector::ZAxisVector, PI);
421   Объявляет — const FQuat PosHeightRot = PoseReader->FlipHeightScaling ? FQuat(FVector::ZAxisVector, -PI * 0.5f) : FQuat(FVector::ZAxisVector, PI * 0.5f);
422   Объявляет — const FQuat NegHeightRot = PoseReader->FlipHeightScaling ? FQuat(FVector::ZAxisVector, PI * 0.5f) : FQuat(FVector::ZAxisVector, -PI * 0.5f);
424   Объявляет — float FieldValue = 1.0f;
425   Объявляет — FQuat QuadrantRot = FQuat::Identity;
426   Объявляет — const FString& TargetName = InInfo->Target.Name;
427   Если (TargetName.Equals(SPR_PosWidthTarget, ESearchCase::CaseSensitive))
429     Записывает в FieldValue значение PoseReader->ActiveRegionScaleFactors.PositiveWidth
430     Записывает в QuadrantRot значение PosWidthRot
432   Иначе
432     Если (TargetName.Equals(SPR_NegWidthTarget, ESearchCase::CaseSensitive))
434       Записывает в FieldValue значение PoseReader->ActiveRegionScaleFactors.NegativeWidth
435       Записывает в QuadrantRot значение NegWidthRot
437     Иначе
437       Если (TargetName.Equals(SPR_PosHeightTarget, ESearchCase::CaseSensitive))
439         Записывает в FieldValue значение PoseReader->ActiveRegionScaleFactors.PositiveHeight
440         Записывает в QuadrantRot значение PosHeightRot
442       Иначе
442         Если (TargetName.Equals(SPR_NegHeightTarget, ESearchCase::CaseSensitive))
444           Записывает в FieldValue значение PoseReader->ActiveRegionScaleFactors.NegativeHeight
445           Записывает в QuadrantRot значение NegHeightRot
451   Объявляет — FRegionScaleFactors EffectiveScaleFactors = PoseReader->ActiveRegionScaleFactors;
452   Если (PoseReader->FlipWidthScaling)
453     Вызывает Swap(EffectiveScaleFactors.PositiveWidth, EffectiveScaleFactors.NegativeWidth)
454   Если (PoseReader->FlipHeightScaling)
455     Вызывает Swap(EffectiveScaleFactors.PositiveHeight, EffectiveScaleFactors.NegativeHeight)
457   Объявляет — const float RegionAngleRadians = FMath::DegreesToRadians(FMath::Clamp(PoseReader->ActiveRegionSize * 180.0f, 0.5f, 178.0f));
458   Объявляет — FSphericalRegion TempRegion;
459   Записывает в TempRegion.RegionAngleRadians значение RegionAngleRadians
460   Записывает в TempRegion.ScaleFactors значение EffectiveScaleFactors
465   Записывает в TempRegion.ScaleFactors.PositiveWidth значение FMath::Max(TempRegion.ScaleFactors.PositiveWidth, 0.001f)
466   Записывает в TempRegion.ScaleFactors.NegativeWidth значение FMath::Max(TempRegion.ScaleFactors.NegativeWidth, 0.001f)
467   Записывает в TempRegion.ScaleFactors.PositiveHeight значение FMath::Max(TempRegion.ScaleFactors.PositiveHeight, 0.001f)
468   Записывает в TempRegion.ScaleFactors.NegativeHeight значение FMath::Max(TempRegion.ScaleFactors.NegativeHeight, 0.001f)
471   Объявляет — const FVector SpinDir = QuadrantRot * FVector::XAxisVector;
472   Объявляет — const float SpinAngle = FMath::Atan2(SpinDir.Y, SpinDir.X);
474   Объявляет — const FVector Pole3D = FSphericalPoseReaderDebugSettings::SphericalCoordinatesToNormal( FSphericalPoseReaderDebugSettings::CalcSphericalCoordinates(SpinAngle, TempRegion));
476   Объявляет — const FVector PoleWorld = OffsetTransform.TransformPosition(Pole3D * PoseReader->Debug.DebugScale);
481   Объявляет — const FVector TangentInSphereSpace = (Pole3D * Pole3D.Z - FVector::ZAxisVector).GetSafeNormal();
483   Объявляет — const FVector TangentWorldDir = OffsetTransform.GetRotation().RotateVector(TangentInSphereSpace);
484   Объявляет — const FQuat TangentRot = FQuat::FindBetweenNormals(FVector::XAxisVector, TangentInSphereSpace);
485   Вызывает OffsetTransform.SetRotation(OffsetTransform.GetRotation() * TangentRot)
489   Объявляет — const float SensitivityScale = RegionAngleRadians * PoseReader->Debug.DebugScale;
494   Вызывает OffsetTransform.SetLocation(PoleWorld - FieldValue * SensitivityScale * TangentWorldDir)
496   Объявляет — const FTransform LocalTranslateTransform(FQuat::Identity, FVector(FieldValue * SensitivityScale, 0.0f, 0.0f));
498   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, false)
499   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalTranslateTransform, false)
500   Если (!InInfo->bInitialized)
502     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, true)
503     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalTranslateTransform, true)
505   Возвращает true
508 Если (InInfo->Target.Name.StartsWith(TEXT("FalloffRegionScaleFactors."), ESearchCase::CaseSensitive))
510   Объявляет — const FRigElementKey ParentKey = PoseReader->OptionalParentCache.IsValid() ? PoseReader->OptionalParentCache.GetKey() : Hierarchy->GetFirstParent(PoseReader->DriverCache.GetKey());
513   Объявляет — FTransform OffsetTransform = PoseReader->LocalDriverTransformInit * Hierarchy->GetGlobalTransform(ParentKey, false);
514   Вызывает OffsetTransform.SetLocation(Hierarchy->GetGlobalTransformByIndex(PoseReader->DriverCache).GetLocation())
516   Объявляет — const FQuat PosWidthRot = PoseReader->FlipWidthScaling ? FQuat(FVector::ZAxisVector, PI) : FQuat::Identity;
517   Объявляет — const FQuat NegWidthRot = PoseReader->FlipWidthScaling ? FQuat::Identity : FQuat(FVector::ZAxisVector, PI);
518   Объявляет — const FQuat PosHeightRot = PoseReader->FlipHeightScaling ? FQuat(FVector::ZAxisVector, -PI * 0.5f) : FQuat(FVector::ZAxisVector, PI * 0.5f);
519   Объявляет — const FQuat NegHeightRot = PoseReader->FlipHeightScaling ? FQuat(FVector::ZAxisVector, PI * 0.5f) : FQuat(FVector::ZAxisVector, -PI * 0.5f);
521   Объявляет — float FieldValue = 1.0f;
522   Объявляет — FQuat QuadrantRot = FQuat::Identity;
523   Объявляет — const FString& TargetName = InInfo->Target.Name;
524   Если (TargetName.Equals(SPR_FallPosWidthTarget, ESearchCase::CaseSensitive))
526     Записывает в FieldValue значение PoseReader->FalloffRegionScaleFactors.PositiveWidth
527     Записывает в QuadrantRot значение PosWidthRot
529   Иначе
529     Если (TargetName.Equals(SPR_FallNegWidthTarget, ESearchCase::CaseSensitive))
531       Записывает в FieldValue значение PoseReader->FalloffRegionScaleFactors.NegativeWidth
532       Записывает в QuadrantRot значение NegWidthRot
534     Иначе
534       Если (TargetName.Equals(SPR_FallPosHeightTarget, ESearchCase::CaseSensitive))
536         Записывает в FieldValue значение PoseReader->FalloffRegionScaleFactors.PositiveHeight
537         Записывает в QuadrantRot значение PosHeightRot
539       Иначе
539         Если (TargetName.Equals(SPR_FallNegHeightTarget, ESearchCase::CaseSensitive))
541           Записывает в FieldValue значение PoseReader->FalloffRegionScaleFactors.NegativeHeight
542           Записывает в QuadrantRot значение NegHeightRot
546   Объявляет — const float RegionAngleDeg = FMath::Clamp(PoseReader->ActiveRegionSize * 180.0f, 0.5f, 178.0f);
547   Объявляет — const float RegionAngleRadians = FMath::DegreesToRadians(RegionAngleDeg);
548   Объявляет — const float FalloffAngleRadians = FMath::DegreesToRadians( FMath::Clamp(FMath::Max(PoseReader->FalloffSize * 180.0f, RegionAngleDeg + 1.0f), 0.5f, 179.0f));
554   Объявляет — const float InvFalloffAngle = 1.0f / FalloffAngleRadians;
555   Объявляет — FRegionScaleFactors EffectiveScaleFactors;
556   Записывает в EffectiveScaleFactors.PositiveWidth значение FMath::Lerp((RegionAngleRadians * PoseReader->ActiveRegionScaleFactors.PositiveWidth) * InvFalloffAngle, 1.0f, PoseReader->FalloffRegionScaleFactors.PositiveWidth)
557   Записывает в EffectiveScaleFactors.NegativeWidth значение FMath::Lerp((RegionAngleRadians * PoseReader->ActiveRegionScaleFactors.NegativeWidth) * InvFalloffAngle, 1.0f, PoseReader->FalloffRegionScaleFactors.NegativeWidth)
558   Записывает в EffectiveScaleFactors.PositiveHeight значение FMath::Lerp((RegionAngleRadians * PoseReader->ActiveRegionScaleFactors.PositiveHeight) * InvFalloffAngle, 1.0f, PoseReader->FalloffRegionScaleFactors.PositiveHeight)
559   Записывает в EffectiveScaleFactors.NegativeHeight значение FMath::Lerp((RegionAngleRadians * PoseReader->ActiveRegionScaleFactors.NegativeHeight) * InvFalloffAngle, 1.0f, PoseReader->FalloffRegionScaleFactors.NegativeHeight)
560   Если (PoseReader->FlipWidthScaling)
561     Вызывает Swap(EffectiveScaleFactors.PositiveWidth, EffectiveScaleFactors.NegativeWidth)
562   Если (PoseReader->FlipHeightScaling)
563     Вызывает Swap(EffectiveScaleFactors.PositiveHeight, EffectiveScaleFactors.NegativeHeight)
565   Объявляет — FSphericalRegion TempRegion;
566   Записывает в TempRegion.RegionAngleRadians значение FalloffAngleRadians
567   Записывает в TempRegion.ScaleFactors значение EffectiveScaleFactors
569   Записывает в TempRegion.ScaleFactors.PositiveWidth значение FMath::Max(TempRegion.ScaleFactors.PositiveWidth, 0.001f)
570   Записывает в TempRegion.ScaleFactors.NegativeWidth значение FMath::Max(TempRegion.ScaleFactors.NegativeWidth, 0.001f)
571   Записывает в TempRegion.ScaleFactors.PositiveHeight значение FMath::Max(TempRegion.ScaleFactors.PositiveHeight, 0.001f)
572   Записывает в TempRegion.ScaleFactors.NegativeHeight значение FMath::Max(TempRegion.ScaleFactors.NegativeHeight, 0.001f)
574   Объявляет — const FVector SpinDir = QuadrantRot * FVector::XAxisVector;
575   Объявляет — const float SpinAngle = FMath::Atan2(SpinDir.Y, SpinDir.X);
576   Объявляет — const FVector Pole3D = FSphericalPoseReaderDebugSettings::SphericalCoordinatesToNormal( FSphericalPoseReaderDebugSettings::CalcSphericalCoordinates(SpinAngle, TempRegion));
578   Объявляет — const FVector PoleWorld = OffsetTransform.TransformPosition(Pole3D * PoseReader->Debug.DebugScale);
580   Объявляет — const FVector TangentInSphereSpace = (Pole3D * Pole3D.Z - FVector::ZAxisVector).GetSafeNormal();
581   Объявляет — const FVector TangentWorldDir = OffsetTransform.GetRotation().RotateVector(TangentInSphereSpace);
582   Объявляет — const FQuat TangentRot = FQuat::FindBetweenNormals(FVector::XAxisVector, TangentInSphereSpace);
583   Вызывает OffsetTransform.SetRotation(OffsetTransform.GetRotation() * TangentRot)
585   Объявляет — const float SensitivityScale = FalloffAngleRadians * PoseReader->Debug.DebugScale;
586   Вызывает OffsetTransform.SetLocation(PoleWorld - FieldValue * SensitivityScale * TangentWorldDir)
588   Объявляет — const FTransform LocalTranslateTransform(FQuat::Identity, FVector(FieldValue * SensitivityScale, 0.0f, 0.0f));
589   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, false)
590   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalTranslateTransform, false)
591   Если (!InInfo->bInitialized)
593     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, true)
594     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalTranslateTransform, true)
596   Возвращает true
599 Объявляет — static const FString ActiveRegionSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, ActiveRegionSize);
600 Объявляет — static const FString FalloffSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, FalloffSize);
601 Объявляет — const bool bIsActiveSize = InInfo->Target.Name.Equals(ActiveRegionSizeName, ESearchCase::CaseSensitive);
602 Объявляет — const bool bIsFalloffSize = InInfo->Target.Name.Equals(FalloffSizeName, ESearchCase::CaseSensitive);
603 Если (bIsActiveSize || bIsFalloffSize)
605   Объявляет — const FRigElementKey ParentKey = PoseReader->OptionalParentCache.IsValid() ? PoseReader->OptionalParentCache.GetKey() : Hierarchy->GetFirstParent(PoseReader->DriverCache.GetKey());
608   Объявляет — FTransform OffsetTransform = PoseReader->LocalDriverTransformInit * Hierarchy->GetGlobalTransform(ParentKey, false);
609   Вызывает OffsetTransform.SetLocation(Hierarchy->GetGlobalTransformByIndex(PoseReader->DriverCache).GetLocation())
612   Объявляет — const float FieldValue = bIsActiveSize ? PoseReader->ActiveRegionSize : PoseReader->FalloffSize;
613   Объявляет — const FVector NorthPoleWorld = OffsetTransform.TransformPosition(FVector::ZAxisVector * PoseReader->Debug.DebugScale);
614   Вызывает OffsetTransform.SetLocation(NorthPoleWorld)
617   Объявляет — FTransform LocalScaleTransform = FTransform::Identity;
618   Вызывает LocalScaleTransform.SetScale3D(FVector(FieldValue, 1.0f, 1.0f))
619   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, false)
620   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalScaleTransform, false)
621   Если (!InInfo->bInitialized)
623     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, OffsetTransform, true)
624     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, LocalScaleTransform, true)
626   Возвращает true
629 Возвращает FRigUnit::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38110"></a>

## FRigUnit_SphericalPoseReader::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.cpp, строка 632 · function

```
bool FRigUnit_SphericalPoseReader::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 632–702

```
638 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
639 Объявляет — FRigUnit_SphericalPoseReader* PoseReader = reinterpret_cast<FRigUnit_SphericalPoseReader*>(InInstance->GetStructMemory());
641 Объявляет — static const FString RotationOffsetName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, RotationOffset);
642 Если (InInfo->Target.Name.Equals(RotationOffsetName, ESearchCase::CaseSensitive))
644   Записывает в PoseReader->RotationOffset значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetRotation().Euler()
645   Возвращает true
649 Объявляет — const FString& TargetName = InInfo->Target.Name;
650 Если (TargetName.StartsWith(TEXT("ActiveRegionScaleFactors."), ESearchCase::CaseSensitive))
652   Объявляет — const float RegionAngleRadians = FMath::DegreesToRadians(FMath::Clamp(PoseReader->ActiveRegionSize * 180.0f, 0.5f, 178.0f));
653   Объявляет — const float SensitivityScale = RegionAngleRadians * PoseReader->Debug.DebugScale;
654   Объявляет — const float InvSensitivity = (SensitivityScale > SMALL_NUMBER) ? (1.0f / SensitivityScale) : 1.0f;
655   Объявляет — const float NewValue = FMath::Clamp(Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetLocation().X * InvSensitivity, 0.0f, 1.0f);
657   Если (TargetName.Equals(SPR_PosWidthTarget, ESearchCase::CaseSensitive))
658     Записывает в PoseReader->ActiveRegionScaleFactors.PositiveWidth значение NewValue
659   Иначе
659     Если (TargetName.Equals(SPR_NegWidthTarget, ESearchCase::CaseSensitive))
660       Записывает в PoseReader->ActiveRegionScaleFactors.NegativeWidth значение NewValue
661     Иначе
661       Если (TargetName.Equals(SPR_PosHeightTarget, ESearchCase::CaseSensitive))
662         Записывает в PoseReader->ActiveRegionScaleFactors.PositiveHeight значение NewValue
663       Иначе
663         Если (TargetName.Equals(SPR_NegHeightTarget, ESearchCase::CaseSensitive))
664           Записывает в PoseReader->ActiveRegionScaleFactors.NegativeHeight значение NewValue
665   Возвращает true
667 Если (TargetName.StartsWith(TEXT("FalloffRegionScaleFactors."), ESearchCase::CaseSensitive))
669   Объявляет — const float RegionAngleDeg = FMath::Clamp(PoseReader->ActiveRegionSize * 180.0f, 0.5f, 178.0f);
670   Объявляет — const float FalloffAngleRadians = FMath::DegreesToRadians( FMath::Clamp(FMath::Max(PoseReader->FalloffSize * 180.0f, RegionAngleDeg + 1.0f), 0.5f, 179.0f));
672   Объявляет — const float SensitivityScale = FalloffAngleRadians * PoseReader->Debug.DebugScale;
673   Объявляет — const float InvSensitivity = (SensitivityScale > SMALL_NUMBER) ? (1.0f / SensitivityScale) : 1.0f;
674   Объявляет — const float NewValue = FMath::Clamp(Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetLocation().X * InvSensitivity, 0.0f, 1.0f);
676   Если (TargetName.Equals(SPR_FallPosWidthTarget, ESearchCase::CaseSensitive))
677     Записывает в PoseReader->FalloffRegionScaleFactors.PositiveWidth значение NewValue
678   Иначе
678     Если (TargetName.Equals(SPR_FallNegWidthTarget, ESearchCase::CaseSensitive))
679       Записывает в PoseReader->FalloffRegionScaleFactors.NegativeWidth значение NewValue
680     Иначе
680       Если (TargetName.Equals(SPR_FallPosHeightTarget, ESearchCase::CaseSensitive))
681         Записывает в PoseReader->FalloffRegionScaleFactors.PositiveHeight значение NewValue
682       Иначе
682         Если (TargetName.Equals(SPR_FallNegHeightTarget, ESearchCase::CaseSensitive))
683           Записывает в PoseReader->FalloffRegionScaleFactors.NegativeHeight значение NewValue
684   Возвращает true
688 Объявляет — static const FString ActiveRegionSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, ActiveRegionSize);
689 Объявляет — static const FString FalloffSizeName = GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SphericalPoseReader, FalloffSize);
690 Если (TargetName.Equals(ActiveRegionSizeName, ESearchCase::CaseSensitive))
692   Записывает в PoseReader->ActiveRegionSize значение FMath::Clamp(Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetScale3D().X, 0.0f, 1.0f)
693   Возвращает true
695 Если (TargetName.Equals(FalloffSizeName, ESearchCase::CaseSensitive))
697   Записывает в PoseReader->FalloffSize значение FMath::Clamp(Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetScale3D().X, 0.0f, 1.0f)
698   Возвращает true
701 Возвращает FRigUnit::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38111"></a>

## FRigUnit_SpringIK::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SpringIK.cpp, строка 10 · function

```
bool FRigUnit_SpringIK::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 10–31

```
12 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
13 Если (Hierarchy == nullptr)
15   Возвращает false
18 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SpringIK, PoleVector))
20   Объявляет — const FRigElementKey PoleVectorSpaceKey(PoleVectorSpace, ERigElementType::Bone);
21   Объявляет — const FTransform ParentTransform = Hierarchy->GetGlobalTransform(PoleVectorSpaceKey, false);
22   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
23   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(PoleVector), false)
24   Если (!InInfo->bInitialized)
26     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(PoleVector), true)
28   Возвращает true
30 Возвращает FRigUnit_HighlevelBaseMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38112"></a>

## FRigUnit_SpringIK::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SpringIK.cpp, строка 33 · function

```
bool FRigUnit_SpringIK::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 33–47

```
35 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
36 Если (Hierarchy == nullptr)
38   Возвращает false
41 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SpringIK, PoleVector))
43   Записывает в PoleVector значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetTranslation()
44   Возвращает true
46 Возвращает FRigUnit_HighlevelBaseMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38113"></a>

## FRigUnit_SpringIK_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_SpringIK.cpp, строка 51 · function

```
FRigUnit_SpringIK_Execute()
```

AST с фрагментами · строки 51–353

```
53 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
54 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
55 Если (Hierarchy == nullptr)
57   Завершает вызов без значения
60 Объявляет — TArray<FCachedRigElement>& CachedBones = WorkData.CachedBones;
61 Объявляет — FCachedRigElement& CachedPoleVector = WorkData.CachedPoleVector;
62 Объявляет — TArray<FTransform>& Transforms = WorkData.Transforms;
63 Объявляет — FCRSimPointContainer& Simulation = WorkData.Simulation;
65 Если (CachedBones.Num() == 0)
67   Вызывает Simulation.Reset()
68   Записывает в Simulation.TimeStep значение 1.f / 60.f
70   Объявляет — int32 EndBoneIndex = Hierarchy->GetIndex(FRigElementKey(EndBone, ERigElementType::Bone));
71   Если (EndBoneIndex != INDEX_NONE)
73     Объявляет — int32 StartBoneIndex = Hierarchy->GetIndex(FRigElementKey(StartBone, ERigElementType::Bone));
74     Если (StartBoneIndex == EndBoneIndex)
76       Завершает вызов без значения
79     Цикл с условием — while (EndBoneIndex != INDEX_NONE)
81       Объявляет — const FRigElementKey Key = Hierarchy->GetKey(EndBoneIndex);
82       Вызывает CachedBones.Add(FCachedRigElement(Key, Hierarchy))
83       Если (EndBoneIndex == StartBoneIndex)
85         Выходит из ближайшего цикла или switch — break;
87       Записывает в EndBoneIndex значение Hierarchy->GetIndex(Hierarchy->GetFirstParent(Key))
91   Если (CachedBones.Num() < 3)
93     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough bones. You need at least three in the chain!"))
94     Завершает вызов без значения
97   Вызывает Algo::Reverse(CachedBones)
99   Цикл — for (int32 PointIndex = 0; PointIndex < CachedBones.Num() - 1; PointIndex++)
101     Вызывает Simulation.Points.Add(FRigVMSimPoint())
103     Объявляет — FTransform A = Hierarchy->GetInitialGlobalTransform(CachedBones[PointIndex]);
104     Объявляет — FTransform B = Hierarchy->GetInitialGlobalTransform(CachedBones[PointIndex + 1]);
106     Объявляет — FCRSimLinearSpring Spring;
107     Записывает в Spring.SubjectA значение PointIndex
108     Записывает в Spring.SubjectB значение PointIndex + 1
109     Записывает в Spring.Equilibrium значение (A.GetLocation() - B.GetLocation()).Size()
110     Записывает в Spring.Coefficient значение HierarchyStrength
111     Вызывает Simulation.Springs.Add(Spring)
114     Если (PointIndex > 1 && RootStrength > SMALL_NUMBER && HierarchyStrength > SMALL_NUMBER)
116       Записывает в B значение Hierarchy->GetInitialGlobalTransform(CachedBones[0])
117       Записывает в Spring.SubjectA значение PointIndex
118       Записывает в Spring.SubjectB значение 0
119       Записывает в Spring.Equilibrium значение FMath::Lerp<float>(0.f, (A.GetLocation() - B.GetLocation()).Size(), FMath::Clamp<float>(RootRatio, 0.f, 1.f))
120       Записывает в Spring.Coefficient значение RootStrength
121       Вызывает Simulation.Springs.Add(Spring)
125     Если (PointIndex > 0 && PointIndex < CachedBones.Num() - 2 && EffectorStrength > SMALL_NUMBER && HierarchyStrength > SMALL_NUMBER)
127       Записывает в B значение Hierarchy->GetInitialGlobalTransform(CachedBones[CachedBones.Num() - 1])
128       Записывает в Spring.SubjectA значение PointIndex
129       Записывает в Spring.SubjectB значение CachedBones.Num() - 1
130       Записывает в Spring.Equilibrium значение FMath::Lerp<float>(0.f, (A.GetLocation() - B.GetLocation()).Size(), FMath::Clamp<float>(EffectorRatio, 0.f, 1.f))
131       Записывает в Spring.Coefficient значение EffectorStrength
132       Вызывает Simulation.Springs.Add(Spring)
135   Вызывает Simulation.Points.Add(FRigVMSimPoint())
137   Записывает в Simulation.Points[0].Mass значение 0.f
138   Записывает в Simulation.Points.Last().Mass значение 0.f
141   Цикл — for (int32 PointIndex = 0; PointIndex < CachedBones.Num(); PointIndex++)
143     Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(CachedBones[PointIndex]);
144     Записывает в Simulation.Points[PointIndex].LinearDamping значение Damping
145     Записывает в Simulation.Points[PointIndex].Position значение Transform.GetLocation()
147     Если (Simulation.Points[PointIndex].Mass > SMALL_NUMBER)
149       Объявляет — FCRSimPointConstraint Constraint;
150       Записывает в Constraint.Type значение ECRSimConstraintType::Plane
151       Записывает в Constraint.SubjectA значение Constraint.SubjectB = PointIndex
152       Вызывает Simulation.Constraints.Add(Constraint)
156   Объявляет — const FRigElementKey CachedPoleVectorKey(PoleVectorSpace, ERigElementType::Bone);
157   Записывает в CachedPoleVector значение FCachedRigElement(CachedPoleVectorKey, Hierarchy)
160 Если (CachedBones.Num() < 3)
162   Завершает вызов без значения
165 Если (!bLiveSimulation)
167   Вызывает Simulation.ResetTime()
170 Вызывает Transforms.Reset()
171 Цикл — for (int32 PointIndex = 0; PointIndex < CachedBones.Num(); PointIndex++)
173   Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(CachedBones[PointIndex]);
174   Вызывает Transforms.Add(Transform)
175   Если (Simulation.Points[PointIndex].Mass < SMALL_NUMBER || !bLiveSimulation)
177     Записывает в Simulation.Points[PointIndex].LinearDamping значение Damping
178     Записывает в Simulation.Points[PointIndex].Position значение Transform.GetLocation()
182 Объявляет — FVector PoleTarget = PoleVector;
183 Если (CachedPoleVector.IsValid())
185   Объявляет — const FTransform PoleVectorSpaceTransform = Hierarchy->GetGlobalTransform(CachedPoleVector);
186   Если (PoleVectorKind == EControlRigVectorKind::Direction)
188     Записывает в PoleTarget значение PoleVectorSpaceTransform.TransformVectorNoScale(PoleTarget)
190   Иначе
192     Записывает в PoleTarget значение PoleVectorSpaceTransform.TransformPositionNoScale(PoleTarget)
196 Объявляет — const FVector FirstPoint = Simulation.Points[0].Position;
197 Объявляет — const FVector SecondPoint = Simulation.Points[1].Position;
198 Объявляет — const FVector ThirdPoint = Simulation.Points[2].Position;
199 Объявляет — const FVector LastPoint = Simulation.Points.Last().Position;
200 Объявляет — FVector CenterPoint = (FirstPoint + LastPoint) * 0.5f;
202 Если (PoleVectorKind == EControlRigVectorKind::Direction)
204   Записывает в PoleTarget значение PoleTarget + CenterPoint
207 Объявляет — FQuat PreRotation = FQuat::Identity;
208 Объявляет — FVector PlaneNormal = FVector::CrossProduct(PoleTarget - LastPoint, PoleTarget - FirstPoint);
209 Если (!PlaneNormal.IsNearlyZero())
212   Записывает в PlaneNormal значение PlaneNormal.GetSafeNormal()
213   Перебор — for (FCRSimPointConstraint& Constraint : Simulation.Constraints)
215     Если (Constraint.Type == ECRSimConstraintType::Plane)
217       Записывает в Constraint.DataA значение PoleTarget
218       Записывает в Constraint.DataB значение PlaneNormal
223   Объявляет — FVector RotationAxis = FirstPoint - LastPoint;
224   Если (!RotationAxis.IsNearlyZero())
226     Записывает в RotationAxis значение RotationAxis.GetSafeNormal()
227     Объявляет — FVector CurrentPole = SecondPoint - (FirstPoint + ThirdPoint) * 0.5f;
228     Объявляет — FVector DesiredPole = PoleTarget - CenterPoint;
230     Если (bFlipPolePlane)
232       Записывает в CurrentPole значение -CurrentPole
235     Обновляет CurrentPole операцией -= с FVector::DotProduct(CurrentPole, RotationAxis) * RotationAxis
236     Обновляет DesiredPole операцией -= с FVector::DotProduct(DesiredPole, RotationAxis) * RotationAxis
237     Записывает в CurrentPole значение CurrentPole.GetSafeNormal()
238     Записывает в DesiredPole значение DesiredPole.GetSafeNormal()
240     Если (!CurrentPole.IsNearlyZero() && !DesiredPole.IsNearlyZero())
242       Записывает в PreRotation значение FQuat::FindBetweenNormals(CurrentPole, DesiredPole)
243       Цикл — for (int32 PointIndex = 1; PointIndex < CachedBones.Num() - 1; PointIndex++)
245         Если (Simulation.Points[PointIndex].Mass > SMALL_NUMBER)
247           Записывает в Simulation.Points[PointIndex].Position значение CenterPoint + PreRotation.RotateVector(Simulation.Points[PointIndex].Position - CenterPoint)
254 Вызывает Simulation.StepSemiExplicitEuler((bLiveSimulation ? ExecuteContext.GetDeltaTime() : Simulation.TimeStep) * (float)FMath::Clamp<int32>(Iterations, 1, 32))
256 Объявляет — FVector AccumulatedTarget = FVector::ZeroVector;
257 Объявляет — FVector LastPrimaryTarget = FVector::ZeroVector;
258 Цикл — for (int32 PointIndex = 0; PointIndex < CachedBones.Num(); PointIndex++)
260   Объявляет — FTransform& Transform = Transforms[PointIndex];
262   Если (Simulation.Points[PointIndex].Mass > SMALL_NUMBER)
264     Вызывает Transform.SetLocation(Simulation.GetPointInterpolated(PointIndex).Position)
267   Если (PointIndex != CachedBones.Num() - 1)
269     Вызывает Transform.SetRotation(PreRotation * Transform.GetRotation())
271     Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis);
272     Объявляет — FVector Target1 = Simulation.GetPointInterpolated(PointIndex + 1).Position - Transform.GetLocation();
273     Если (!Target1.IsNearlyZero() && !Axis.IsNearlyZero())
275       Записывает в Target1 значение Target1.GetSafeNormal()
276       Объявляет — FQuat Rotation1 = FQuat::FindBetweenNormals(Axis, Target1);
277       Вызывает Transform.SetRotation((Rotation1 * Transform.GetRotation()).GetNormalized())
279       Если (PointIndex == 0)
281         Записывает в AccumulatedTarget значение PoleTarget - Transform.GetLocation()
283       Иначе
285         Объявляет — FQuat TargetRotation = FQuat::FindBetweenNormals(LastPrimaryTarget, Target1);
286         Записывает в AccumulatedTarget значение TargetRotation.RotateVector(AccumulatedTarget)
288       Записывает в Axis значение Transform.TransformVectorNoScale(SecondaryAxis)
289       Если (!AccumulatedTarget.IsNearlyZero() && !Axis.IsNearlyZero())
291         Записывает в AccumulatedTarget значение AccumulatedTarget - FVector::DotProduct(AccumulatedTarget, Target1) * Target1
292         Записывает в AccumulatedTarget значение AccumulatedTarget.GetSafeNormal()
294         Объявляет — FQuat Rotation2 = FQuat::FindBetweenNormals(Axis, AccumulatedTarget);
295         Вызывает Transform.SetRotation((Rotation2 * Transform.GetRotation()).GetNormalized())
298       Записывает в LastPrimaryTarget значение Target1
302   Если (bLimitLocalPosition)
304     Объявляет — int32 ParentIndex = Hierarchy->GetIndex(Hierarchy->GetFirstParent(CachedBones[PointIndex].GetKey()));
305     Если (ParentIndex != INDEX_NONE)
307       Объявляет — FTransform InitialTransform = Hierarchy->GetInitialGlobalTransform(CachedBones[PointIndex]);
308       Объявляет — FTransform ParentInitialTransform = Hierarchy->GetInitialGlobalTransform(ParentIndex);
309       Объявляет — FTransform ParentTransform = Hierarchy->GetGlobalTransform(ParentIndex);
310       Объявляет — float ExpectedDistance = (InitialTransform.GetLocation() - ParentInitialTransform.GetLocation()).Size();
311       Если (ExpectedDistance > SMALL_NUMBER && PointIndex < CachedBones.Num() - 1)
313         Объявляет — FVector Direction = Transform.GetLocation() - ParentTransform.GetLocation();
314         Если (!Direction.IsNearlyZero())
316           Вызывает Transform.SetLocation(ParentTransform.GetLocation() + Direction.GetSafeNormal() * ExpectedDistance)
321       Если (PointIndex == CachedBones.Num() - 2)
323         Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis);
324         Объявляет — FVector Target = Simulation.GetPointInterpolated(PointIndex + 1).Position - Transform.GetLocation();
325         Если (!Target.IsNearlyZero() && !Axis.IsNearlyZero())
327           Записывает в Target значение Target.GetSafeNormal()
328           Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(Axis, Target);
329           Вызывает Transform.SetRotation((Rotation * Transform.GetRotation()).GetNormalized())
333       Если (ExpectedDistance > SMALL_NUMBER && PointIndex == CachedBones.Num() - 1)
335         Объявляет — FVector Direction = Transform.GetLocation() - ParentTransform.GetLocation();
336         Если (!Direction.IsNearlyZero())
338           Вызывает Transform.SetLocation(ParentTransform.GetLocation() + Direction.GetSafeNormal() * ExpectedDistance)
344   Вызывает Hierarchy->SetGlobalTransform(CachedBones[PointIndex], Transform, bPropagateToChildren)
347 Если (ExecuteContext.GetDrawInterface() != nullptr && DebugSettings.bEnabled)
349   Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, PoleTarget, FirstPoint, DebugSettings.Color, 0.f)
350   Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, PoleTarget, LastPoint, DebugSettings.Color, 0.f)
351   Вызывает ExecuteContext.GetDrawInterface()->DrawBox(DebugSettings.WorldOffset, FTransform(FQuat::Identity, PoleTarget, FVector::OneVector * DebugSettings.Scale * 10.f), DebugSettings.Color)
```

<a id="sym-38114"></a>

## FRigUnit_TransformConstraint_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 11 · function

```
FRigUnit_TransformConstraint_Execute()
```

AST · строки 11–22

```
13 Вызывает FRigUnit_TransformConstraintPerItem::StaticExecute( ExecuteContext, FRigElementKey(Bone, ERigElementType::Bone), BaseTransformSpace, BaseTransform, FRigElementKey(BaseBone, ERigElementType::Bone), Targets, bUseInitialTransforms, WorkData)
```

<a id="sym-38115"></a>

## FRigUnit_TransformConstraint::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 24 · function

```
FRigVMStructUpgradeInfo FRigUnit_TransformConstraint::GetUpgradeInfo() const
```

AST · строки 24–38

```
26 Объявляет — FRigUnit_TransformConstraintPerItem NewNode;
27 Записывает в NewNode.Item значение FRigElementKey(Bone, ERigElementType::Bone)
28 Записывает в NewNode.BaseTransformSpace значение BaseTransformSpace
29 Записывает в NewNode.BaseTransform значение BaseTransform
30 Записывает в NewNode.BaseItem значение FRigElementKey(BaseBone, ERigElementType::Bone)
31 Записывает в NewNode.Targets значение Targets
32 Записывает в NewNode.bUseInitialTransforms значение bUseInitialTransforms
34 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
35 Вызывает Info.AddRemappedPin(TEXT("Bone"), TEXT("Item.Name"))
36 Вызывает Info.AddRemappedPin(TEXT("BaseBone"), TEXT("BaseItem.Name"))
37 Возвращает Info
```

<a id="sym-38116"></a>

## FRigUnit_TransformConstraintPerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 40 · function

```
FRigUnit_TransformConstraintPerItem_Execute()
```

AST с фрагментами · строки 40–151

```
42 Операция — DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT() TArray<FConstraintData>& ConstraintData = WorkData.ConstraintData
45 Объявляет — TMap<int32, int32>& ConstraintDataToTargets = WorkData.ConstraintDataToTargets;
47 Объявляет — auto SetupConstraintData = [&]() { ConstraintData.Reset(); ConstraintDataToTargets.Reset(); URigHierarchy* Hierarchy = ExecuteContext.Hierarchy; if(Hierarchy) { if (Item.IsValid()) { const int32 TargetNum = Targets.Num(); if (TargetNum > 0) { const FTransform SourceTransform = bUseInitialTransforms ? Hierarchy->GetGlobalTransform(Item, true) : Hierarchy->GetGlobalTransform(Item, false); FTransform InputBaseTransform = bUseInitialTransforms ? UtilityHelpers::GetBaseTransformByMode( BaseTransformSpace, [Hierarchy](const FRigElementKey& Item) { return Hierarchy->GetGlobalTransform(Item, true); }, Hierarchy->GetFirstParent(Item), BaseItem, BaseTransform ) : UtilityHelpers::GetBaseTransformByMode( BaseTransformSpace, [Hierarchy](const FRigElementKey& Item) { return Hierarchy->GetGlobalTransform(Item, false); }, Hierarchy->GetFirstParent(Item), BaseItem, BaseTransform ); const TArrayView<const FConstraintTarget> TargetsView(Targets.GetData(), Targets.Num()); for (int32 TargetIndex = 0; TargetIndex < TargetNum; ++TargetIndex) { // talk to Rob about the implication of support both of this const bool bTranslationFilterValid = Targets[TargetIndex].Filter.TranslationFilter.IsValid(); const bool bRotationFilterValid = Targets[TargetIndex].Filter.RotationFilter.IsValid(); const bool bScaleFilterValid = Targets[TargetIndex].Filter.ScaleFilter.IsValid(); if (bTranslationFilterValid && bRotationFilterValid && bScaleFilterValid) { AddConstraintData(TargetsView, ETransformConstraintType::Parent, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets); } else { if (bTranslationFilterValid) { AddConstraintData(TargetsView, ETransformConstraintType::Translation, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets); } if (bRotationFilterValid) { AddConstraintData(TargetsView, ETransformConstraintType::Rotation, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets); } if (bScaleFilterValid) { AddConstraintData(TargetsView, ETransformConstraintType::Scale, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets); } } } } } } };
114 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
115 Если (Hierarchy)
117   Если ((ConstraintData.Num() != Targets.Num()))
119     Вызывает SetupConstraintData()
122   Если (Item.IsValid())
124     Объявляет — const int32 TargetNum = Targets.Num();
125     Если (TargetNum > 0 && ConstraintData.Num() > 0)
127       Цикл — for (int32 ConstraintIndex= 0; ConstraintIndex< ConstraintData.Num(); ++ConstraintIndex)
130         Объявляет — const int32* TargetIndexPtr = ConstraintDataToTargets.Find(ConstraintIndex);
131         Если (TargetIndexPtr)
133           Объявляет — const int32 TargetIndex = *TargetIndexPtr;
134           Записывает в ConstraintData[ConstraintIndex].CurrentTransform значение Targets[TargetIndex].Transform
135           Записывает в ConstraintData[ConstraintIndex].Weight значение Targets[TargetIndex].Weight
139       Объявляет — FTransform InputBaseTransform = UtilityHelpers::GetBaseTransformByMode(BaseTransformSpace, [Hierarchy](const FRigElementKey& Item) { return Hierarchy->GetGlobalTransform(Item); }, Hierarchy->GetFirstParent(Item), BaseItem, BaseTransform);
142       Объявляет — FTransform SourceTransform = Hierarchy->GetGlobalTransform(Item);
145       Объявляет — FTransform ConstrainedTransform = AnimationCore::SolveConstraints(SourceTransform, InputBaseTransform, ConstraintData);
147       Вызывает Hierarchy->SetGlobalTransform(Item, ConstrainedTransform)
```

<a id="sym-38117"></a>

## FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 48 · function

```
FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0102()
```

Лямбда AST · строки 48–112

```
47 Захват лямбды — [&]
49 Вызывает ConstraintData.Reset()
50 Вызывает ConstraintDataToTargets.Reset()
52 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
53 Если (Hierarchy)
55   Если (Item.IsValid())
57     Объявляет — const int32 TargetNum = Targets.Num();
58     Если (TargetNum > 0)
60       Объявляет — const FTransform SourceTransform = bUseInitialTransforms ? Hierarchy->GetGlobalTransform(Item, true) : Hierarchy->GetGlobalTransform(Item, false);
61       Объявляет — FTransform InputBaseTransform = bUseInitialTransforms ? UtilityHelpers::GetBaseTransformByMode( BaseTransformSpace, [Hierarchy](const FRigElementKey& Item) { return Hierarchy->GetGlobalTransform(Item, true); }, Hierarchy->GetFirstParent(Item), BaseItem, BaseTransform ) : UtilityHelpers::GetBaseTransformByMode( BaseTransformSpace, [Hierarchy](const FRigElementKey& Item) { return Hierarchy->GetGlobalTransform(Item, false); }, Hierarchy->GetFirstParent(Item), BaseItem, BaseTransform );
79       Объявляет — const TArrayView<const FConstraintTarget> TargetsView(Targets.GetData(), Targets.Num());
80       Цикл — for (int32 TargetIndex = 0; TargetIndex < TargetNum; ++TargetIndex)
83         Объявляет — const bool bTranslationFilterValid = Targets[TargetIndex].Filter.TranslationFilter.IsValid();
84         Объявляет — const bool bRotationFilterValid = Targets[TargetIndex].Filter.RotationFilter.IsValid();
85         Объявляет — const bool bScaleFilterValid = Targets[TargetIndex].Filter.ScaleFilter.IsValid();
87         Если (bTranslationFilterValid && bRotationFilterValid && bScaleFilterValid)
89           Вызывает AddConstraintData(TargetsView, ETransformConstraintType::Parent, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets)
91         Иначе
93           Если (bTranslationFilterValid)
95             Вызывает AddConstraintData(TargetsView, ETransformConstraintType::Translation, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets)
98           Если (bRotationFilterValid)
100             Вызывает AddConstraintData(TargetsView, ETransformConstraintType::Rotation, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets)
103           Если (bScaleFilterValid)
105             Вызывает AddConstraintData(TargetsView, ETransformConstraintType::Scale, TargetIndex, SourceTransform, InputBaseTransform, ConstraintData, ConstraintDataToTargets)
```

<a id="sym-38118"></a>

## FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0102::__anon5a11df1d0202

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 65 · function

```
FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0102::__anon5a11df1d0202(const FRigElementKey& Item)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [Hierarchy]
65 Возвращает Hierarchy->GetGlobalTransform(Item, true)
```

<a id="sym-38119"></a>

## FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0102::__anon5a11df1d0302

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 72 · function

```
FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0102::__anon5a11df1d0302(const FRigElementKey& Item)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [Hierarchy]
72 Возвращает Hierarchy->GetGlobalTransform(Item, false)
```

<a id="sym-38120"></a>

## FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0402

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 139 · function

```
FRigUnit_TransformConstraintPerItem_Execute::__anon5a11df1d0402(const FRigElementKey& Item)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [Hierarchy]
139 Возвращает Hierarchy->GetGlobalTransform(Item)
```

<a id="sym-38121"></a>

## FRigUnit_TransformConstraintPerItem::AddConstraintData

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 153 · function

```
void FRigUnit_TransformConstraintPerItem::AddConstraintData(const TArrayView<const FConstraintTarget> & Targets,ETransformConstraintType ConstraintType,const int32 TargetIndex,const FTransform & SourceTransform,const FTransform & InBaseTransform,TArray<FConstraintData> & OutConstraintData,TMap<int32,int32> & OutConstraintDataToTargets)
```

AST · строки 153–170

```
155 Объявляет — const FConstraintTarget& Target = Targets[TargetIndex];
157 Объявляет — int32 NewIndex = OutConstraintData.AddDefaulted();
158 Вызывает check(NewIndex != INDEX_NONE)
159 Объявляет — FConstraintData& NewData = OutConstraintData[NewIndex];
160 Записывает в NewData.Constraint значение FTransformConstraintDescription(ConstraintType)
161 Записывает в NewData.bMaintainOffset значение Target.bMaintainOffset
162 Записывает в NewData.Weight значение Target.Weight
164 Если (Target.bMaintainOffset)
166   Вызывает NewData.SaveInverseOffset(SourceTransform, Target.Transform, InBaseTransform)
169 Вызывает OutConstraintDataToTargets.Add(NewIndex, TargetIndex)
```

<a id="sym-38122"></a>

## FRigUnit_TransformConstraintPerItem::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 172 · function

```
FRigVMStructUpgradeInfo FRigUnit_TransformConstraintPerItem::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–176

```
175 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38123"></a>

## FRigUnit_ParentConstraint_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 178 · function

```
FRigUnit_ParentConstraint_Execute()
```

AST · строки 178–369

```
180 Если (Weight < KINDA_SMALL_NUMBER)
182   Завершает вызов без значения
185 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
186 Если (Hierarchy)
188   Если (!ChildCache.UpdateCache(Child, Hierarchy))
190     Завершает вызов без значения
193   Если (ParentCaches.Num() != Parents.Num())
195     Вызывает ParentCaches.SetNumZeroed(Parents.Num())
198   Объявляет — const bool bChildIsControl = Child.Type == ERigElementType::Control;
201   Объявляет — float OverallWeight = 0;
202   Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
204     Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
205     Если (!ParentCaches[ParentIndex].UpdateCache(Parent.Item, Hierarchy))
207       Переходит к следующей итерации — continue;
210     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
211     Если (ClampedWeight < KINDA_SMALL_NUMBER)
213       Переходит к следующей итерации — continue;
216     Обновляет OverallWeight операцией += с ClampedWeight
219   Если (OverallWeight > KINDA_SMALL_NUMBER)
221     Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
223     Объявляет — FTransform MixedGlobalTransform;
226     Вызывает MixedGlobalTransform.SetLocation(FVector::ZeroVector)
227     Вызывает MixedGlobalTransform.SetRotation(FQuat(0.f, 0.f, 0.f, 0.f))
228     Вызывает MixedGlobalTransform.SetScale3D(FVector::ZeroVector)
230     Объявляет — float AccumulatedWeight = 0.0f;
232     Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
234       Если (!ParentCaches[ParentIndex].IsValid())
236         Переходит к следующей итерации — continue;
239       Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
241       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
242       Если (ClampedWeight < KINDA_SMALL_NUMBER)
244         Переходит к следующей итерации — continue;
247       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
248       Обновляет AccumulatedWeight операцией += с NormalizedWeight
250       Объявляет — FTransform OffsetParentTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], false);
252       Если (bMaintainOffset)
254         Объявляет — const FTransform ChildInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(ChildCache);
255         Объявляет — const FTransform ParentInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(ParentCaches[ParentIndex]);
258         Объявляет — const FTransform OffsetTransform = ChildInitialGlobalTransform.GetRelativeTransform(ParentInitialGlobalTransform);
260         Записывает в OffsetParentTransform значение OffsetTransform * OffsetParentTransform
261         Вызывает OffsetParentTransform.NormalizeRotation()
265       Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Average)
268         Вызывает MixedGlobalTransform.AccumulateWithShortestRotation(OffsetParentTransform, ScalarRegister(NormalizedWeight))
270       Иначе
270         Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Shortest)
272           Объявляет — FQuat MixedGlobalQuat = MixedGlobalTransform.GetRotation();
274           Если (MixedGlobalQuat == FQuat(0.0f, 0.0f, 0.0f, 0.0f))
276             Записывает в MixedGlobalTransform значение OffsetParentTransform
278           Иначе
280             Объявляет — const float Alpha = NormalizedWeight / AccumulatedWeight;
281             Объявляет — const FQuat OffsetParentQuat = OffsetParentTransform.GetRotation();
283             Вызывает MixedGlobalTransform.LerpTranslationScale3D(MixedGlobalTransform, OffsetParentTransform, ScalarRegister(Alpha))
284             Записывает в MixedGlobalQuat значение FQuat::Slerp(MixedGlobalQuat, OffsetParentQuat, NormalizedWeight)
285             Вызывает MixedGlobalTransform.SetRotation(MixedGlobalQuat)
288         Иначе
291           Вызывает ensure(false)
292           Записывает в MixedGlobalTransform значение Hierarchy->GetGlobalTransformByIndex(ChildCache, false)
293           Выходит из ближайшего цикла или switch — break;
297     Вызывает MixedGlobalTransform.NormalizeRotation()
300     Объявляет — const FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, false);
301     Объявляет — FTransform MixedLocalTransform = MixedGlobalTransform.GetRelativeTransform(ChildParentGlobalTransform);
302     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, false);
305     Объявляет — FTransform AdditionalOffsetTransform;
307     Если (bChildIsControl)
309       Если (FRigControlElement* ChildAsControlElement = Hierarchy->Get<FRigControlElement>(ChildCache))
311         Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::CurrentLocal)
313         Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
317     Если (!Filter.TranslationFilter.HasNoEffect())
319       Объявляет — const FVector ChildTranslation = ChildCurrentLocalTransform.GetTranslation();
320       Объявляет — FVector MixedTranslation = MixedLocalTransform.GetTranslation();
321       Записывает в MixedTranslation.X значение Filter.TranslationFilter.bX ? MixedTranslation.X : ChildTranslation.X
322       Записывает в MixedTranslation.Y значение Filter.TranslationFilter.bY ? MixedTranslation.Y : ChildTranslation.Y
323       Записывает в MixedTranslation.Z значение Filter.TranslationFilter.bZ ? MixedTranslation.Z : ChildTranslation.Z
324       Вызывает MixedLocalTransform.SetTranslation(MixedTranslation)
327     Если (!Filter.RotationFilter.HasNoEffect())
329       Объявляет — const FQuat ChildRotation = ChildCurrentLocalTransform.GetRotation();
330       Объявляет — const FVector ChildEulerRotation = AnimationCore::EulerFromQuat(ChildRotation, AdvancedSettings.RotationOrderForFilter);
331       Объявляет — const FQuat MixedRotation = MixedLocalTransform.GetRotation();
332       Объявляет — FVector MixedEulerRotation = AnimationCore::EulerFromQuat(MixedRotation, AdvancedSettings.RotationOrderForFilter);
333       Записывает в MixedEulerRotation.X значение Filter.RotationFilter.bX ? MixedEulerRotation.X: ChildEulerRotation.X
334       Записывает в MixedEulerRotation.Y значение Filter.RotationFilter.bY ? MixedEulerRotation.Y : ChildEulerRotation.Y
335       Записывает в MixedEulerRotation.Z значение Filter.RotationFilter.bZ ? MixedEulerRotation.Z : ChildEulerRotation.Z
336       Вызывает MixedLocalTransform.SetRotation(AnimationCore::QuatFromEuler(MixedEulerRotation, AdvancedSettings.RotationOrderForFilter))
337       Вызывает MixedLocalTransform.NormalizeRotation()
340     Если (!Filter.ScaleFilter.HasNoEffect())
342       Объявляет — const FVector ChildScale = ChildCurrentLocalTransform.GetScale3D();
343       Объявляет — FVector MixedScale = MixedLocalTransform.GetScale3D();
344       Записывает в MixedScale.X значение Filter.ScaleFilter.bX ? MixedScale.X : ChildScale.X
345       Записывает в MixedScale.Y значение Filter.ScaleFilter.bY ? MixedScale.Y : ChildScale.Y
346       Записывает в MixedScale.Z значение Filter.ScaleFilter.bZ ? MixedScale.Z : ChildScale.Z
347       Вызывает MixedLocalTransform.SetScale3D(MixedScale)
350     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
352       Записывает в MixedLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, MixedLocalTransform, Weight)
353       Если (!bChildIsControl)
355         Вызывает MixedLocalTransform.NormalizeRotation()
359     Если (bChildIsControl)
362       Записывает в MixedLocalTransform значение MixedLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
363       Вызывает MixedLocalTransform.NormalizeRotation()
366     Вызывает Hierarchy->SetLocalTransformByIndex(ChildCache, MixedLocalTransform)
```

<a id="sym-38124"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 374 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_ParentConstraint)
```

AST · строки 374–437

```
377 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
378 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-10, -10, -10), Order), FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
379 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(30, -30, -30), Order), FVector(20.f, 20.f, 20.f)), true, ERigBoneType::User);
380 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-40, -40, 40), Order), FVector(40.f, 40.f, 40.f)), true, ERigBoneType::User);
381 Объявляет — const FRigElementKey Parent3 = Controller->AddBone(TEXT("Parent3"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-50, 50, -50), Order), FVector(60.f, 60.f, 60.f)), true, ERigBoneType::User);
382 Объявляет — const FRigElementKey Parent4 = Controller->AddBone(TEXT("Parent4"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(60, 60, 60), Order), FVector(80.f, 80.f, 80.f)), true, ERigBoneType::User);
384 Записывает в Unit.Child значение Child
386 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
387 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
388 Вызывает Unit.Parents.Add(FConstraintParent(Parent3, 1.0))
389 Вызывает Unit.Parents.Add(FConstraintParent(Parent4, 1.0))
391 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
392 Записывает в Unit.bMaintainOffset значение false
393 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
395 Вызывает Execute()
396 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetTranslation().Equals(FVector(50.f, 50.f, 50.f)), TEXT("unexpected translation for average interpolation type"))
398 Объявляет — FQuat Result = Hierarchy->GetGlobalTransform(0).GetRotation();
399 Объявляет — FQuat Expected = AnimationCore::QuatFromEuler( FVector(-0.852f, 15.189f, -0.572f), Order);
400 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for average interpolation type"))
402 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
403 Записывает в Unit.bMaintainOffset значение false
404 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
405 Вызывает Execute()
407 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
408 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(16.74f, 8.865f, -5.562f), Order)
409 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for shortest interpolation type"))
412 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
413 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100, 100, -100), Order), FVector(-40.f, -40.f, -40.f)))
414 Записывает в Unit.bMaintainOffset значение true
415 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
417 Вызывает Execute()
418 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetTranslation().Equals(FVector(-8.66f, 7.01f, -13.0f), 0.02f), TEXT("unexpected translation for maintain offset and average interpolation type"))
421 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
422 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(5.408f, -5.679f, -34.44f), Order)
423 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for maintain offset and average interpolation type"))
426 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
427 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100.0f, 100.0f, -100.0f), Order), FVector(-40.f, -40.f, -40.f)))
428 Записывает в Unit.bMaintainOffset значение true
429 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
431 Вызывает Execute()
432 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
433 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(-1.209f, -8.332f, -25.022f), Order)
434 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for maintain offset and shortest interpolation type"))
436 Возвращает true
```

<a id="sym-38125"></a>

## FRigUnit_ParentConstraintMath_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 441 · function

```
FRigUnit_ParentConstraintMath_Execute()
```

AST · строки 441–552

```
443 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
444 Если (Hierarchy)
447   Если (ParentCaches.Num() != Parents.Num())
449     Вызывает ParentCaches.SetNumZeroed(Parents.Num())
453   Объявляет — float OverallWeight = 0;
454   Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
456     Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
457     Если (!ParentCaches[ParentIndex].UpdateCache(Parent.Item, Hierarchy))
459       Переходит к следующей итерации — continue;
462     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
463     Если (ClampedWeight < KINDA_SMALL_NUMBER)
465       Переходит к следующей итерации — continue;
468     Обновляет OverallWeight операцией += с ClampedWeight
471   Если (OverallWeight > KINDA_SMALL_NUMBER)
473     Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
475     Объявляет — FTransform MixedGlobalTransform;
478     Вызывает MixedGlobalTransform.SetLocation(FVector::ZeroVector)
479     Вызывает MixedGlobalTransform.SetRotation(FQuat(0.f, 0.f, 0.f, 0.f))
480     Вызывает MixedGlobalTransform.SetScale3D(FVector::ZeroVector)
482     Объявляет — float AccumulatedWeight = 0.0f;
484     Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
486       Если (!ParentCaches[ParentIndex].IsValid())
488         Переходит к следующей итерации — continue;
491       Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
493       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
494       Если (ClampedWeight < KINDA_SMALL_NUMBER)
496         Переходит к следующей итерации — continue;
499       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
500       Обновляет AccumulatedWeight операцией += с NormalizedWeight
502       Объявляет — FTransform OffsetParentTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], false);
505       Объявляет — const FTransform ChildInitialGlobalTransform = Input;
506       Объявляет — const FTransform ParentInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(ParentCaches[ParentIndex]);
509       Объявляет — const FTransform OffsetTransform = ChildInitialGlobalTransform.GetRelativeTransform(ParentInitialGlobalTransform);
511       Записывает в OffsetParentTransform значение OffsetTransform * OffsetParentTransform
512       Вызывает OffsetParentTransform.NormalizeRotation()
515       Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Average)
518         Вызывает MixedGlobalTransform.AccumulateWithShortestRotation(OffsetParentTransform, ScalarRegister(NormalizedWeight))
520       Иначе
520         Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Shortest)
522           Объявляет — FQuat MixedGlobalQuat = MixedGlobalTransform.GetRotation();
524           Если (MixedGlobalQuat == FQuat(0.0f, 0.0f, 0.0f, 0.0f))
526             Записывает в MixedGlobalTransform значение OffsetParentTransform
528           Иначе
530             Объявляет — const float Alpha = NormalizedWeight / AccumulatedWeight;
531             Объявляет — const FQuat OffsetParentQuat = OffsetParentTransform.GetRotation();
533             Вызывает MixedGlobalTransform.LerpTranslationScale3D(MixedGlobalTransform, OffsetParentTransform, ScalarRegister(Alpha))
534             Записывает в MixedGlobalQuat значение FQuat::Slerp(MixedGlobalQuat, OffsetParentQuat, NormalizedWeight)
535             Вызывает MixedGlobalTransform.SetRotation(MixedGlobalQuat)
538         Иначе
541           Вызывает ensure(false)
542           Записывает в MixedGlobalTransform значение Input
543           Выходит из ближайшего цикла или switch — break;
547     Вызывает MixedGlobalTransform.NormalizeRotation()
549     Записывает в Output значение MixedGlobalTransform
```

<a id="sym-38126"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 557 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_ParentConstraintMath)
```

AST · строки 557–601

```
560 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
561 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-10, -10, -10), Order), FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
562 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(30, -30, -30), Order), FVector(20.f, 20.f, 20.f)), true, ERigBoneType::User);
563 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-40, -40, 40), Order), FVector(40.f, 40.f, 40.f)), true, ERigBoneType::User);
564 Объявляет — const FRigElementKey Parent3 = Controller->AddBone(TEXT("Parent3"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-50, 50, -50), Order), FVector(60.f, 60.f, 60.f)), true, ERigBoneType::User);
565 Объявляет — const FRigElementKey Parent4 = Controller->AddBone(TEXT("Parent4"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(60, 60, 60), Order), FVector(80.f, 80.f, 80.f)), true, ERigBoneType::User);
567 Записывает в ExecuteContext.Hierarchy значение Hierarchy.Get()
568 Записывает в Unit.Input значение Hierarchy->GetInitialGlobalTransform(Child)
570 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
571 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
572 Вызывает Unit.Parents.Add(FConstraintParent(Parent3, 1.0))
573 Вызывает Unit.Parents.Add(FConstraintParent(Parent4, 1.0))
575 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
576 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
578 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
579 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100, 100, -100), Order), FVector(-40.f, -40.f, -40.f)))
580 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
582 Вызывает Execute()
583 Вызывает AddErrorIfFalse(Unit.Output.GetTranslation().Equals(FVector(-8.66f, 7.01f, -13.0f), 0.02f), TEXT("unexpected translation for average interpolation type"))
586 Объявляет — FQuat Result = Unit.Output.GetRotation();
587 Объявляет — FQuat Expected = AnimationCore::QuatFromEuler( FVector(5.408f, -5.679f, -34.44f), Order);
588 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for average interpolation type"))
591 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
592 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100.0f, 100.0f, -100.0f), Order), FVector(-40.f, -40.f, -40.f)))
593 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
595 Вызывает Execute()
596 Записывает в Result значение Unit.Output.GetRotation()
597 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(-1.209f, -8.332f, -25.022f), Order)
598 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for shortest interpolation type"))
600 Возвращает true
```

<a id="sym-38127"></a>

## FRigUnit_PositionConstraint_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 605 · function

```
FRigUnit_PositionConstraint_Execute()
```

AST · строки 605–723

```
607 Если (Weight < KINDA_SMALL_NUMBER)
609   Завершает вызов без значения
612 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
613 Если (Hierarchy)
615   Если (!Child.IsValid())
617     Завершает вызов без значения
620   Объявляет — FTransform ChildInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(Child);
622   Объявляет — float OverallWeight = 0;
623   Перебор — for (const FConstraintParent& Parent : Parents)
625     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
627     Если (ClampedWeight < KINDA_SMALL_NUMBER)
629       Переходит к следующей итерации — continue;
632     Если (!Parent.Item.IsValid())
634       Переходит к следующей итерации — continue;
637     Обновляет OverallWeight операцией += с ClampedWeight
640   Если (OverallWeight > KINDA_SMALL_NUMBER)
642     Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
644     Объявляет — FVector MixedGlobalPosition = FVector::ZeroVector;
646     Перебор — for (const FConstraintParent& Parent : Parents)
648       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
650       Если (ClampedWeight < KINDA_SMALL_NUMBER)
652         Переходит к следующей итерации — continue;
655       Если (!Parent.Item.IsValid())
657         Переходит к следующей итерации — continue;
660       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
662       Объявляет — FVector OffsetPosition = FVector::ZeroVector;
663       Объявляет — FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransform(Parent.Item, false);
665       Если (bMaintainOffset)
667         Объявляет — FTransform ParentInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(Parent.Item);
668         Записывает в OffsetPosition значение ChildInitialGlobalTransform.GetLocation() - ParentInitialGlobalTransform.GetLocation()
671       Объявляет — FVector OffsetParentPosition = OffsetPosition + ParentCurrentGlobalTransform.GetLocation();
673       Обновляет MixedGlobalPosition операцией += с OffsetParentPosition * NormalizedWeight
677     Объявляет — FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransform(Child, false);
678     Объявляет — FVector MixedPosition = ChildParentGlobalTransform.Inverse().TransformPosition(MixedGlobalPosition);
680     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransform(Child);
683     Объявляет — FTransform AdditionalOffsetTransform = FTransform::Identity;
685     Если (Child.Type == ERigElementType::Control)
687       Если (FRigControlElement* ChildAsControlElement = Hierarchy->Find<FRigControlElement>(Child))
689         Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::CurrentLocal)
691         Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
695     Объявляет — FVector ChildPosition = ChildCurrentLocalTransform.GetTranslation();
697     Объявляет — FVector FilteredPosition;
698     Записывает в FilteredPosition.X значение Filter.bX ? MixedPosition.X : ChildPosition.X
699     Записывает в FilteredPosition.Y значение Filter.bY ? MixedPosition.Y : ChildPosition.Y
700     Записывает в FilteredPosition.Z значение Filter.bZ ? MixedPosition.Z : ChildPosition.Z
702     Объявляет — FTransform FilteredMixedLocalTransform = ChildCurrentLocalTransform;
704     Вызывает FilteredMixedLocalTransform.SetTranslation(FilteredPosition)
706     Объявляет — FTransform FinalLocalTransform = FilteredMixedLocalTransform;
708     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
710       Записывает в FinalLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, FinalLocalTransform, Weight)
713     Если (Child.Type == ERigElementType::Control)
716       Записывает в FinalLocalTransform значение FinalLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
717       Вызывает FinalLocalTransform.NormalizeRotation()
720     Вызывает Hierarchy->SetLocalTransform(Child, FinalLocalTransform)
```

<a id="sym-38128"></a>

## FRigUnit_PositionConstraint::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 725 · function

```
FRigVMStructUpgradeInfo FRigUnit_PositionConstraint::GetUpgradeInfo() const
```

AST · строки 725–735

```
727 Объявляет — FRigUnit_PositionConstraintLocalSpaceOffset NewNode;
728 Записывает в NewNode.Child значение Child
729 Записывает в NewNode.bMaintainOffset значение bMaintainOffset
730 Записывает в NewNode.Filter значение Filter
731 Записывает в NewNode.Parents значение Parents
732 Записывает в NewNode.Weight значение Weight
734 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38129"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 740 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_PositionConstraint)
```

AST · строки 740–771

```
743 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
744 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform(FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
745 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform(FVector(20.f, 20.f, 20.f)), true, ERigBoneType::User);
746 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform(FVector(40.f, 40.f, 40.f)), true, ERigBoneType::User);
747 Объявляет — const FRigElementKey Parent3 = Controller->AddBone(TEXT("Parent3"), FRigElementKey(), FTransform(FVector(60.f, 60.f, 60.f)), true, ERigBoneType::User);
749 Записывает в Unit.Child значение Child
751 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
752 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
753 Вызывает Unit.Parents.Add(FConstraintParent(Parent3, 1.0))
755 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
756 Записывает в Unit.bMaintainOffset значение false
758 Вызывает Execute()
759 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetTranslation().Equals(FVector(40.f, 40.f, 40.f)), TEXT("unexpected translation for maintain offset off"))
762 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
763 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(FVector(-40.f, -40.f, -40.f)))
764 Записывает в Unit.bMaintainOffset значение true
766 Вызывает Execute()
767 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetTranslation().Equals(FVector(-26.67f, -26.67f, -26.67f), 0.01f), TEXT("unexpected translation for maintain offset on"))
770 Возвращает true
```

<a id="sym-38130"></a>

## FRigUnit_PositionConstraintLocalSpaceOffset_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 775 · function

```
FRigUnit_PositionConstraintLocalSpaceOffset_Execute()
```

AST · строки 775–937

```
777 Если (Weight < KINDA_SMALL_NUMBER)
779   Завершает вызов без значения
782 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
783 Если (Hierarchy)
785   Если (!ChildCache.UpdateCache(Child, Hierarchy))
787     Завершает вызов без значения
790   Если (ParentCaches.Num() != Parents.Num())
792     Вызывает ParentCaches.SetNumZeroed(Parents.Num())
795   Объявляет — float OverallWeight = 0;
796   Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
798     Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
799     Если (!ParentCaches[ParentIndex].UpdateCache(Parent.Item, Hierarchy))
801       Переходит к следующей итерации — continue;
804     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
805     Если (ClampedWeight < KINDA_SMALL_NUMBER)
807       Переходит к следующей итерации — continue;
810     Обновляет OverallWeight операцией += с ClampedWeight
813   Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
815   Если (OverallWeight > KINDA_SMALL_NUMBER)
817     Объявляет — FTransform AdditionalOffsetTransform;
819     Объявляет — const bool bChildIsControl = Child.Type == ERigElementType::Control;
820     Если (bChildIsControl)
822       Если (FRigControlElement* ChildAsControlElement = Hierarchy->Get<FRigControlElement>(ChildCache))
824         Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::InitialLocal)
828     Объявляет — FVector OffsetPosition = FVector::ZeroVector;
829     Если (bMaintainOffset)
831       Объявляет — FVector MixedInitialGlobalPosition = FVector::ZeroVector;
833       Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
835         Если (!ParentCaches[ParentIndex].IsValid())
837           Переходит к следующей итерации — continue;
840         Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
842         Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
843         Если (ClampedWeight < KINDA_SMALL_NUMBER)
845           Переходит к следующей итерации — continue;
848         Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
850         Объявляет — FTransform ParentInitialGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], true);
852         Обновляет MixedInitialGlobalPosition операцией += с ParentInitialGlobalTransform.GetLocation() * NormalizedWeight
855       Объявляет — const FTransform ChildParentInitialGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, true);
856       Объявляет — FVector MixedInitialLocalPosition = ChildParentInitialGlobalTransform.Inverse().TransformPosition(MixedInitialGlobalPosition);
858       Объявляет — FTransform ChildInitialLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, true);
861       Если (bChildIsControl)
863         Обновляет ChildInitialLocalTransform операцией *= с AdditionalOffsetTransform
868       Записывает в OffsetPosition значение ChildInitialLocalTransform.GetLocation() - MixedInitialLocalPosition
871     Объявляет — FVector MixedGlobalPosition = FVector::ZeroVector;
873     Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
875       Если (!ParentCaches[ParentIndex].IsValid())
877         Переходит к следующей итерации — continue;
880       Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
882       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
883       Если (ClampedWeight < KINDA_SMALL_NUMBER)
885         Переходит к следующей итерации — continue;
888       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
890       Объявляет — const FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], false);
891       Обновляет MixedGlobalPosition операцией += с ParentCurrentGlobalTransform.GetLocation() * NormalizedWeight
895     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransform(Child);
898     Если (bChildIsControl)
900       Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
903     Объявляет — FTransform MixedTransform = ChildCurrentLocalTransform;
905     Объявляет — const FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, false);
906     Объявляет — FVector MixedPosition = ChildParentGlobalTransform.InverseTransformPosition(MixedGlobalPosition);
907     Если (bMaintainOffset)
909       Записывает в MixedPosition значение MixedPosition + OffsetPosition
912     Если (!Filter.HasNoEffect())
914       Объявляет — FVector ChildPosition = ChildCurrentLocalTransform.GetTranslation();
915       Записывает в MixedPosition.X значение Filter.bX ? MixedPosition.X : ChildPosition.X
916       Записывает в MixedPosition.Y значение Filter.bY ? MixedPosition.Y : ChildPosition.Y
917       Записывает в MixedPosition.Z значение Filter.bZ ? MixedPosition.Z : ChildPosition.Z
920     Вызывает MixedTransform.SetTranslation(MixedPosition)
922     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
924       Записывает в MixedTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, MixedTransform, Weight)
927     Если (Child.Type == ERigElementType::Control)
930       Записывает в MixedTransform значение MixedTransform.GetRelativeTransform(AdditionalOffsetTransform)
931       Вызывает MixedTransform.NormalizeRotation()
934     Вызывает Hierarchy->SetLocalTransformByIndex(ChildCache, MixedTransform)
```

<a id="sym-38131"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 942 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_PositionConstraintLocalSpaceOffset)
```

AST · строки 942–1002

```
947 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
948 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform(FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
949 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform(FVector(20.f, 20.f, 20.f)), true, ERigBoneType::User);
950 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform(FVector(40.f, 40.f, 40.f)), true, ERigBoneType::User);
951 Объявляет — const FRigElementKey Parent3 = Controller->AddBone(TEXT("Parent3"), FRigElementKey(), FTransform(FVector(60.f, 60.f, 60.f)), true, ERigBoneType::User);
953 Записывает в Unit.Child значение Child
955 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
956 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
957 Вызывает Unit.Parents.Add(FConstraintParent(Parent3, 1.0))
959 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
960 Записывает в Unit.bMaintainOffset значение false
962 Вызывает Execute()
963 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetTranslation().Equals(FVector(40.f, 40.f, 40.f)), TEXT("unexpected translation for maintain offset off"))
966 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
967 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(FVector(-40.f, -40.f, -40.f)))
968 Записывает в Unit.bMaintainOffset значение true
970 Вызывает Execute()
971 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetTranslation().Equals(FVector(-26.67f, -26.67f, -26.67f), 0.01f), TEXT("unexpected translation for maintain offset on"))
978 Вызывает Unit.Parents.Reset()
980 Вызывает Controller->GetHierarchy()->Reset()
981 Объявляет — const FRigElementKey Thigh = Controller->AddBone(TEXT("Thigh"), FRigElementKey(), FTransform(FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
982 Объявляет — const FRigElementKey Knee = Controller->AddBone(TEXT("Knee"), FRigElementKey(TEXT("Thigh"), ERigElementType::Bone), FTransform(FVector(10.f, 0.f, -50.f)), true, ERigBoneType::User);
983 Объявляет — const FRigElementKey Corrective = Controller->AddBone(TEXT("Corrective"), FRigElementKey(TEXT("Knee"), ERigElementType::Bone), FTransform(FVector(-50.f, 0.f, 0.f)), false, ERigBoneType::User);
985 Записывает в Unit.Child значение Corrective
987 Вызывает Unit.Parents.Add(FConstraintParent(Knee, 1.0))
988 Вызывает Unit.Parents.Add(FConstraintParent(Thigh, 1.0))
989 Записывает в Unit.bMaintainOffset значение true
992 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
993 Вызывает Hierarchy->SetLocalTransform(1, FTransform(AnimationCore::QuatFromEuler( FVector(0, 45, 0), Order), FVector(10.f,0.f,-50.f)))
997 Вызывает Execute()
998 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(2).GetTranslation().Equals(FVector(-44.5f, 0.f, -10.86f), 0.1f), TEXT("unexpected translation for local space offset test"))
1001 Возвращает true
```

<a id="sym-38132"></a>

## FRigUnit_RotationConstraint_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1005 · function

```
FRigUnit_RotationConstraint_Execute()
```

AST · строки 1005–1163

```
1007 Если (Weight < KINDA_SMALL_NUMBER)
1009   Завершает вызов без значения
1012 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
1013 Если (Hierarchy)
1015   Если (!Child.IsValid())
1017     Завершает вызов без значения
1020   Объявляет — FTransform ChildInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(Child);
1021   Объявляет — FTransform ChildCurrentGlobalTransform = Hierarchy->GetGlobalTransform(Child, false);
1023   Объявляет — float OverallWeight = 0;
1024   Перебор — for (const FConstraintParent& Parent : Parents)
1026     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
1028     Если (ClampedWeight < KINDA_SMALL_NUMBER)
1030       Переходит к следующей итерации — continue;
1033     Если (!Parent.Item.IsValid())
1035       Переходит к следующей итерации — continue;
1038     Обновляет OverallWeight операцией += с ClampedWeight
1041   Если (OverallWeight > KINDA_SMALL_NUMBER)
1043     Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
1045     Объявляет — FQuat MixedGlobalRotation = FQuat(0,0,0,0);
1047     Перебор — for (const FConstraintParent& Parent : Parents)
1049       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
1051       Если (ClampedWeight < KINDA_SMALL_NUMBER)
1053         Переходит к следующей итерации — continue;
1056       Если (!Parent.Item.IsValid())
1058         Переходит к следующей итерации — continue;
1061       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
1063       Объявляет — FQuat OffsetRotation = FQuat::Identity;
1064       Объявляет — FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransform(Parent.Item, false);
1066       Если (bMaintainOffset)
1068         Объявляет — FTransform ParentInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(Parent.Item);
1069         Записывает в OffsetRotation значение ParentInitialGlobalTransform.GetRotation().Inverse() * ChildInitialGlobalTransform.GetRotation()
1070         Вызывает OffsetRotation.Normalize()
1073       Объявляет — FQuat OffsetParentRotation = ParentCurrentGlobalTransform.GetRotation() * OffsetRotation;
1076       Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Average)
1079         Объявляет — FQuat WeightedOffsetParentRotation = OffsetParentRotation * NormalizedWeight;
1082         Если ((WeightedOffsetParentRotation | MixedGlobalRotation) < 0.f)
1084           Обновляет MixedGlobalRotation операцией -= с WeightedOffsetParentRotation
1086         Иначе
1088           Обновляет MixedGlobalRotation операцией += с WeightedOffsetParentRotation
1091       Иначе
1091         Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Shortest)
1093           Если (MixedGlobalRotation == FQuat(0.0f, 0.0f, 0.0f, 0.0f))
1095             Записывает в MixedGlobalRotation значение OffsetParentRotation
1097           Иначе
1099             Записывает в MixedGlobalRotation значение FQuat::Slerp(MixedGlobalRotation, OffsetParentRotation, NormalizedWeight)
1102         Иначе
1105           Вызывает ensure(false)
1106           Записывает в MixedGlobalRotation значение ChildCurrentGlobalTransform.GetRotation()
1107           Выходит из ближайшего цикла или switch — break;
1111     Вызывает MixedGlobalRotation.Normalize()
1114     Объявляет — FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransform(Child, false);
1115     Объявляет — FQuat MixedLocalRotation = ChildParentGlobalTransform.GetRotation().Inverse() * MixedGlobalRotation;
1116     Объявляет — FVector MixedEulerRotation = AnimationCore::EulerFromQuat(MixedLocalRotation, AdvancedSettings.RotationOrderForFilter);
1118     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransform(Child, false);
1121     Объявляет — FTransform AdditionalOffsetTransform = FTransform::Identity;
1123     Если (Child.Type == ERigElementType::Control)
1125       Если (FRigControlElement* ChildAsControlElement = Hierarchy->Find<FRigControlElement>(Child))
1127         Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::CurrentLocal)
1129         Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
1133     Объявляет — FQuat ChildRotation = ChildCurrentLocalTransform.GetRotation();
1135     Объявляет — FVector ChildEulerRotation = AnimationCore::EulerFromQuat(ChildRotation, AdvancedSettings.RotationOrderForFilter);
1137     Объявляет — FVector FilteredEulerRotation;
1138     Записывает в FilteredEulerRotation.X значение Filter.bX ? MixedEulerRotation.X : ChildEulerRotation.X
1139     Записывает в FilteredEulerRotation.Y значение Filter.bY ? MixedEulerRotation.Y : ChildEulerRotation.Y
1140     Записывает в FilteredEulerRotation.Z значение Filter.bZ ? MixedEulerRotation.Z : ChildEulerRotation.Z
1142     Объявляет — FTransform FilteredMixedLocalTransform = ChildCurrentLocalTransform;
1144     Вызывает FilteredMixedLocalTransform.SetRotation(AnimationCore::QuatFromEuler(FilteredEulerRotation, AdvancedSettings.RotationOrderForFilter))
1146     Объявляет — FTransform FinalLocalTransform = FilteredMixedLocalTransform;
1148     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
1150       Записывает в FinalLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, FinalLocalTransform, Weight)
1153     Если (Child.Type == ERigElementType::Control)
1156       Записывает в FinalLocalTransform значение FinalLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
1157       Вызывает FinalLocalTransform.NormalizeRotation()
1160     Вызывает Hierarchy->SetLocalTransform(Child, FinalLocalTransform)
```

<a id="sym-38133"></a>

## FRigUnit_RotationConstraint::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1165 · function

```
FRigVMStructUpgradeInfo FRigUnit_RotationConstraint::GetUpgradeInfo() const
```

AST · строки 1165–1176

```
1167 Объявляет — FRigUnit_RotationConstraintLocalSpaceOffset NewNode;
1168 Записывает в NewNode.Child значение Child
1169 Записывает в NewNode.bMaintainOffset значение bMaintainOffset
1170 Записывает в NewNode.Filter значение Filter
1171 Записывает в NewNode.Parents значение Parents
1172 Записывает в NewNode.AdvancedSettings значение AdvancedSettings
1173 Записывает в NewNode.Weight значение Weight
1175 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38134"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1181 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_RotationConstraint)
```

AST · строки 1181–1245

```
1186 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
1187 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-10, -10, -10), Order), FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
1188 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(30, -30, -30), Order), FVector(20.f, 20.f, 20.f)), true, ERigBoneType::User);
1189 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-40, -40, 40), Order), FVector(40.f, 40.f, 40.f)), true, ERigBoneType::User);
1190 Объявляет — const FRigElementKey Parent3 = Controller->AddBone(TEXT("Parent3"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-50, 50, -50), Order), FVector(60.f, 60.f, 60.f)), true, ERigBoneType::User);
1191 Объявляет — const FRigElementKey Parent4 = Controller->AddBone(TEXT("Parent4"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(60, 60, 60), Order), FVector(80.f, 80.f, 80.f)), true, ERigBoneType::User);
1193 Записывает в Unit.Child значение Child
1195 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
1196 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
1197 Вызывает Unit.Parents.Add(FConstraintParent(Parent3, 1.0))
1198 Вызывает Unit.Parents.Add(FConstraintParent(Parent4, 1.0))
1200 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1201 Записывает в Unit.bMaintainOffset значение false
1202 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
1204 Вызывает Execute()
1206 Объявляет — FQuat Result = Hierarchy->GetGlobalTransform(0).GetRotation();
1207 Объявляет — FQuat Expected = AnimationCore::QuatFromEuler( FVector(-0.853f, 15.189f, -0.572f), Order);
1208 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for average interpolation type"))
1210 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1211 Записывает в Unit.bMaintainOffset значение false
1212 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
1214 Вызывает Execute()
1216 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
1217 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(16.74f, 8.865f, -5.562f), Order)
1218 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for shortest interpolation type"))
1221 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1222 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100, 100, -100), Order), FVector(-40.f, -40.f, -40.f)))
1223 Записывает в Unit.bMaintainOffset значение true
1224 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
1226 Вызывает Execute()
1228 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
1229 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(5.408f, -5.679f, -34.44f), Order)
1230 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for maintain offset and average interpolation type"))
1233 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1234 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100.0f, 100.0f, -100.0f), Order), FVector(-40.f, -40.f, -40.f)))
1235 Записывает в Unit.bMaintainOffset значение true
1236 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
1238 Вызывает Execute()
1240 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
1241 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(-1.209f, -8.332f, -25.022f), Order)
1242 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for maintain offset and shortest interpolation type"))
1244 Возвращает true
```

<a id="sym-38135"></a>

## FRigUnit_RotationConstraintLocalSpaceOffset_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1248 · function

```
FRigUnit_RotationConstraintLocalSpaceOffset_Execute()
```

AST · строки 1248–1493

```
1250 Если (Weight < KINDA_SMALL_NUMBER)
1252   Завершает вызов без значения
1255 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
1256 Если (Hierarchy)
1258   Если (!ChildCache.UpdateCache(Child, Hierarchy))
1260     Завершает вызов без значения
1263   Если (ParentCaches.Num() != Parents.Num())
1265     Вызывает ParentCaches.SetNumZeroed(Parents.Num())
1268   Объявляет — FTransform ChildInitialLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, true);
1271   Объявляет — FTransform AdditionalOffsetTransform;
1273   Объявляет — const bool bChildIsControl = Child.Type == ERigElementType::Control;
1274   Если (bChildIsControl)
1276     Если (FRigControlElement* ChildAsControlElement = Hierarchy->Get<FRigControlElement>(ChildCache))
1278       Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::CurrentLocal)
1281       Обновляет ChildInitialLocalTransform операцией *= с AdditionalOffsetTransform
1285   Объявляет — float OverallWeight = 0;
1286   Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
1288     Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
1289     Если (!ParentCaches[ParentIndex].UpdateCache(Parent.Item, Hierarchy))
1291       Переходит к следующей итерации — continue;
1294     Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
1295     Если (ClampedWeight < KINDA_SMALL_NUMBER)
1297       Переходит к следующей итерации — continue;
1300     Обновляет OverallWeight операцией += с ClampedWeight
1303   Объявляет — const float WeightNormalizer = 1.0f / OverallWeight;
1305   Если (OverallWeight > KINDA_SMALL_NUMBER)
1307     Объявляет — FQuat OffsetRotation = FQuat::Identity;
1309     Если (bMaintainOffset)
1311       Объявляет — FQuat MixedInitialGlobalRotation = FQuat(0,0,0,0);
1313       Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
1315         Если (!ParentCaches[ParentIndex].IsValid())
1317           Переходит к следующей итерации — continue;
1320         Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
1322         Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
1323         Если (ClampedWeight < KINDA_SMALL_NUMBER)
1325           Переходит к следующей итерации — continue;
1328         Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
1330         Объявляет — FTransform ParentInitialGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], true);
1331         Объявляет — FQuat ParentInitialGlobalRotation = ParentInitialGlobalTransform.GetRotation();
1334         Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Average)
1337           Объявляет — FQuat WeightedInitialParentRotation = ParentInitialGlobalRotation * NormalizedWeight;
1340           Если ((WeightedInitialParentRotation | MixedInitialGlobalRotation) < 0.f)
1342             Обновляет MixedInitialGlobalRotation операцией -= с WeightedInitialParentRotation
1344           Иначе
1346             Обновляет MixedInitialGlobalRotation операцией += с WeightedInitialParentRotation
1349         Иначе
1349           Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Shortest)
1351             Если (MixedInitialGlobalRotation == FQuat(0.0f, 0.0f, 0.0f, 0.0f))
1353               Записывает в MixedInitialGlobalRotation значение ParentInitialGlobalRotation
1355             Иначе
1357               Записывает в MixedInitialGlobalRotation значение FQuat::Slerp(MixedInitialGlobalRotation, ParentInitialGlobalRotation, NormalizedWeight)
1360           Иначе
1363             Вызывает ensure(false)
1364             Объявляет — FTransform ChildInitialGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ChildCache, true);
1365             Записывает в MixedInitialGlobalRotation значение ChildInitialGlobalTransform.GetRotation()
1366             Выходит из ближайшего цикла или switch — break;
1370       Вызывает MixedInitialGlobalRotation.Normalize()
1374       Объявляет — const FTransform ChildParentInitialGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, true);
1375       Объявляет — const FQuat MixedInitialLocalRotation = ChildParentInitialGlobalTransform.GetRotation().Inverse() * MixedInitialGlobalRotation;
1376       Объявляет — const FQuat ChildInitialLocalRotation = ChildInitialLocalTransform.GetRotation();
1378       Записывает в OffsetRotation значение MixedInitialLocalRotation.Inverse() * ChildInitialLocalRotation
1381     Объявляет — FQuat MixedGlobalRotation = FQuat(0,0,0,0);
1383     Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
1385       Если (!ParentCaches[ParentIndex].IsValid())
1387         Переходит к следующей итерации — continue;
1390       Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
1392       Объявляет — const float ClampedWeight = FMath::Max(Parent.Weight, 0.f);
1393       Если (ClampedWeight < KINDA_SMALL_NUMBER)
1395         Переходит к следующей итерации — continue;
1398       Объявляет — const float NormalizedWeight = ClampedWeight * WeightNormalizer;
1400       Объявляет — FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], false);
1401       Объявляет — FQuat ParentCurrentGlobalRotation = ParentCurrentGlobalTransform.GetRotation();
1404       Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Average)
1407         Объявляет — FQuat WeightedParentRotation = ParentCurrentGlobalRotation * NormalizedWeight;
1410         Если ((WeightedParentRotation | MixedGlobalRotation) < 0.f)
1412           Обновляет MixedGlobalRotation операцией -= с WeightedParentRotation
1414         Иначе
1416           Обновляет MixedGlobalRotation операцией += с WeightedParentRotation
1419       Иначе
1419         Если (AdvancedSettings.InterpolationType == EConstraintInterpType::Shortest)
1421           Если (MixedGlobalRotation == FQuat(0.0f, 0.0f, 0.0f, 0.0f))
1423             Записывает в MixedGlobalRotation значение ParentCurrentGlobalRotation
1425           Иначе
1427             Записывает в MixedGlobalRotation значение FQuat::Slerp(MixedGlobalRotation, ParentCurrentGlobalRotation, NormalizedWeight)
1430         Иначе
1433           Вызывает ensure(false)
1434           Объявляет — FTransform ChildCurrentGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ChildCache, false);
1435           Записывает в MixedGlobalRotation значение ChildCurrentGlobalTransform.GetRotation()
1436           Выходит из ближайшего цикла или switch — break;
1440     Вызывает MixedGlobalRotation.Normalize()
1442     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, false);
1445     Если (bChildIsControl)
1448       Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
1452     Объявляет — FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, false);
1453     Объявляет — FQuat MixedLocalRotation = ChildParentGlobalTransform.GetRotation().Inverse() * MixedGlobalRotation;
1454     Объявляет — FTransform MixedLocalTransform = ChildCurrentLocalTransform;
1456     Если (bMaintainOffset)
1458       Записывает в MixedLocalRotation значение MixedLocalRotation * OffsetRotation
1461     Если (!Filter.HasNoEffect())
1463       Объявляет — FVector MixedEulerRotation = AnimationCore::EulerFromQuat(MixedLocalRotation, AdvancedSettings.RotationOrderForFilter);
1465       Объявляет — const FQuat ChildRotation = ChildCurrentLocalTransform.GetRotation();
1466       Объявляет — const FVector ChildEulerRotation = AnimationCore::EulerFromQuat(ChildRotation, AdvancedSettings.RotationOrderForFilter);
1468       Записывает в MixedEulerRotation.X значение Filter.bX ? MixedEulerRotation.X : ChildEulerRotation.X
1469       Записывает в MixedEulerRotation.Y значение Filter.bY ? MixedEulerRotation.Y : ChildEulerRotation.Y
1470       Записывает в MixedEulerRotation.Z значение Filter.bZ ? MixedEulerRotation.Z : ChildEulerRotation.Z
1471       Вызывает MixedLocalTransform.SetRotation(AnimationCore::QuatFromEuler(MixedEulerRotation, AdvancedSettings.RotationOrderForFilter))
1473     Иначе
1475       Вызывает MixedLocalTransform.SetRotation(MixedLocalRotation)
1478     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
1480       Записывает в MixedLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, MixedLocalTransform, Weight)
1483     Если (bChildIsControl)
1486       Записывает в MixedLocalTransform значение MixedLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
1487       Вызывает MixedLocalTransform.NormalizeRotation()
1490     Вызывает Hierarchy->SetLocalTransformByIndex(ChildCache, MixedLocalTransform)
```

<a id="sym-38136"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1498 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_RotationConstraintLocalSpaceOffset)
```

AST · строки 1498–1615

```
1505 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
1506 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-10, -10, -10), Order), FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
1507 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(30, -30, -30), Order), FVector(20.f, 20.f, 20.f)), true, ERigBoneType::User);
1508 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-40, -40, 40), Order), FVector(40.f, 40.f, 40.f)), true, ERigBoneType::User);
1509 Объявляет — const FRigElementKey Parent3 = Controller->AddBone(TEXT("Parent3"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(-50, 50, -50), Order), FVector(60.f, 60.f, 60.f)), true, ERigBoneType::User);
1510 Объявляет — const FRigElementKey Parent4 = Controller->AddBone(TEXT("Parent4"), FRigElementKey(), FTransform( AnimationCore::QuatFromEuler( FVector(60, 60, 60), Order), FVector(80.f, 80.f, 80.f)), true, ERigBoneType::User);
1512 Записывает в Unit.Child значение Child
1514 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
1515 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
1516 Вызывает Unit.Parents.Add(FConstraintParent(Parent3, 1.0))
1517 Вызывает Unit.Parents.Add(FConstraintParent(Parent4, 1.0))
1519 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1520 Записывает в Unit.bMaintainOffset значение false
1521 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
1523 Вызывает Execute()
1525 Объявляет — FQuat Result = Hierarchy->GetGlobalTransform(0).GetRotation();
1526 Объявляет — FQuat Expected = AnimationCore::QuatFromEuler( FVector(-0.853f, 15.189f, -0.572f), Order);
1527 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for average interpolation type"))
1529 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1530 Записывает в Unit.bMaintainOffset значение false
1531 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
1533 Вызывает Execute()
1535 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
1536 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(16.74f, 8.865f, -5.562f), Order)
1537 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.001f), TEXT("unexpected rotation for shortest interpolation type"))
1540 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1541 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100, 100, -100), Order), FVector(-40.f, -40.f, -40.f)))
1542 Записывает в Unit.bMaintainOffset значение true
1543 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Average
1545 Вызывает Execute()
1547 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
1548 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(-0.61f, 8.524f, -45.755f), Order)
1549 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.1f), TEXT("unexpected rotation for maintain offset and average interpolation type"))
1552 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1553 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(AnimationCore::QuatFromEuler( FVector(100.0f, 100.0f, -100.0f), Order), FVector(-40.f, -40.f, -40.f)))
1554 Записывает в Unit.bMaintainOffset значение true
1555 Записывает в Unit.AdvancedSettings.InterpolationType значение EConstraintInterpType::Shortest
1557 Вызывает Execute()
1559 Записывает в Result значение Hierarchy->GetGlobalTransform(0).GetRotation()
1560 Записывает в Expected значение AnimationCore::QuatFromEuler( FVector(-9.143, -4.997f, -38.156f), Order)
1561 Вызывает AddErrorIfFalse(Result.Equals(Expected, 0.1f), TEXT("unexpected rotation for maintain offset and shortest interpolation type"))
1566 Вызывает Unit.Parents.Reset()
1568 Вызывает Controller->GetHierarchy()->Reset()
1571 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
1573 Объявляет — const FRigElementKey Root = Controller->AddBone(TEXT("Root"), FRigElementKey(), FTransform(FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
1574 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(TEXT("Root"), ERigElementType::Bone), FTransform(AnimationCore::QuatFromEuler(FVector(90,0,0), Order), FVector(0.f, 0.f, 50.f)), false, ERigBoneType::User);
1576 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(TEXT("Root"), ERigElementType::Bone), FTransform(AnimationCore::QuatFromEuler(FVector(0,0,-45), Order), FVector(0.f, 100.f, 0.f)), false, ERigBoneType::User);
1578 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(TEXT("Parent2"), ERigElementType::Bone), FTransform(AnimationCore::QuatFromEuler(FVector(0,0,-45), Order), FVector(0.f, 0.f, 50.f)), false, ERigBoneType::User);
1581 Записывает в Unit.Child значение Child
1583 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
1584 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
1587 Записывает в Unit.bMaintainOffset значение false
1588 Вызывает Execute()
1589 Объявляет — FQuat Rotation = Hierarchy->GetLocalTransform(3).GetRotation();
1590 Объявляет — FVector EulerRotation = AnimationCore::EulerFromQuat(Rotation, Order);
1591 Вызывает AddErrorIfFalse(EulerRotation.Equals(FVector(41.12f, 10.18f, 22.18f), 0.1f), TEXT("unexpected rotation for local space offset test 1"))
1595 Записывает в Unit.bMaintainOffset значение true
1596 Вызывает Execute()
1597 Объявляет — FQuat Rotation = Hierarchy->GetLocalTransform(3).GetRotation();
1598 Объявляет — FVector EulerRotation = AnimationCore::EulerFromQuat(Rotation, Order);
1599 Вызывает AddErrorIfFalse(EulerRotation.Equals(FVector(0.f, 0.f, -45.f), 0.1f), TEXT("unexpected rotation for local space offset test 2"))
1603 Вызывает Hierarchy->SetLocalTransform(1, FTransform(AnimationCore::QuatFromEuler( FVector(120, 40, 20), Order), FVector(0.f,0.f,50.f)))
1607 Записывает в Unit.bMaintainOffset значение true
1608 Вызывает Execute()
1609 Объявляет — FQuat Rotation = Hierarchy->GetLocalTransform(3).GetRotation();
1610 Объявляет — FVector EulerRotation = AnimationCore::EulerFromQuat(Rotation, Order);
1611 Вызывает AddErrorIfFalse(EulerRotation.Equals(FVector(0.583f, 30.506f, -53.959f), 0.1f), TEXT("unexpected rotation for local space offset test 3"))
1614 Возвращает true
```

<a id="sym-38137"></a>

## FRigUnit_ScaleConstraint_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1618 · function

```
FRigUnit_ScaleConstraint_Execute()
```

AST · строки 1618–1774

```
1620 Объявляет — TFunction<FVector (const FVector&)> GetNonZeroScale([ExecuteContext](const FVector& InScale) { FVector NonZeroScale = InScale; bool bDetectedZeroScale = false; if (FMath::Abs(NonZeroScale.X) < KINDA_SMALL_NUMBER) { NonZeroScale.X = KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.X); bDetectedZeroScale = true; } if (FMath::Abs(NonZeroScale.Y) < KINDA_SMALL_NUMBER) { NonZeroScale.Y = KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Y); bDetectedZeroScale = true; } if (FMath::Abs(NonZeroScale.Z) < KINDA_SMALL_NUMBER) { NonZeroScale.Z = KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Z); bDetectedZeroScale = true; } if (bDetectedZeroScale) { UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Scale value: (%f, %f, %f) contains value too close to 0 to use with scale constraint."), InScale.X, InScale.Y, InScale.Z); } return NonZeroScale; });
1649 Если (Weight < KINDA_SMALL_NUMBER)
1651   Завершает вызов без значения
1654 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
1655 Если (Hierarchy)
1657   Если (!Child.IsValid())
1659     Завершает вызов без значения
1662   Объявляет — FTransform ChildInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(Child);
1664   Объявляет — FVector::FReal OverallWeight = 0;
1665   Перебор — for (const FConstraintParent& Parent : Parents)
1667     Объявляет — const FVector::FReal ClampedWeight = FMath::Max<FVector::FReal>(Parent.Weight, 0.f);
1669     Если (ClampedWeight < KINDA_SMALL_NUMBER)
1671       Переходит к следующей итерации — continue;
1674     Если (!Parent.Item.IsValid())
1676       Переходит к следующей итерации — continue;
1679     Обновляет OverallWeight операцией += с ClampedWeight
1682   Если (OverallWeight > KINDA_SMALL_NUMBER)
1684     Объявляет — const FVector::FReal WeightNormalizer = 1.0f / OverallWeight;
1686     Объявляет — FVector MixedGlobalScale = FVector::OneVector;
1688     Перебор — for (const FConstraintParent& Parent : Parents)
1690       Объявляет — const FVector::FReal ClampedWeight = FMath::Max<FVector::FReal>(Parent.Weight, 0.f);
1692       Если (ClampedWeight < KINDA_SMALL_NUMBER)
1694         Переходит к следующей итерации — continue;
1697       Если (!Parent.Item.IsValid())
1699         Переходит к следующей итерации — continue;
1702       Объявляет — const FVector::FReal NormalizedWeight = ClampedWeight * WeightNormalizer;
1704       Объявляет — FVector OffsetScale = FVector::OneVector;
1705       Объявляет — FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransform(Parent.Item, false);
1707       Если (bMaintainOffset)
1709         Объявляет — FTransform ParentInitialGlobalTransform = Hierarchy->GetInitialGlobalTransform(Parent.Item);
1711         Объявляет — FVector ParentInitialGlobalScale = ParentInitialGlobalTransform.GetScale3D();
1713         Записывает в OffsetScale значение ChildInitialGlobalTransform.GetScale3D() / GetNonZeroScale(ParentInitialGlobalScale)
1716       Объявляет — FVector OffsetParentScale = ParentCurrentGlobalTransform.GetScale3D() * OffsetScale;
1718       Объявляет — FVector WeightedOffsetParentScale;
1719       Записывает в WeightedOffsetParentScale.X значение FMath::Pow(OffsetParentScale.X, NormalizedWeight)
1720       Записывает в WeightedOffsetParentScale.Y значение FMath::Pow(OffsetParentScale.Y, NormalizedWeight)
1721       Записывает в WeightedOffsetParentScale.Z значение FMath::Pow(OffsetParentScale.Z, NormalizedWeight)
1723       Обновляет MixedGlobalScale операцией *= с WeightedOffsetParentScale
1727     Объявляет — FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransform(Child, false);
1728     Объявляет — FVector ChildParentGlobalScale = ChildParentGlobalTransform.GetScale3D();
1729     Объявляет — FVector MixedLocalScale = MixedGlobalScale / GetNonZeroScale(ChildParentGlobalScale);
1731     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransform(Child, false);
1734     Объявляет — FTransform AdditionalOffsetTransform = FTransform::Identity;
1736     Если (Child.Type == ERigElementType::Control)
1738       Если (FRigControlElement* ChildAsControlElement = Hierarchy->Find<FRigControlElement>(Child))
1740         Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::CurrentLocal)
1742         Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
1746     Объявляет — FVector ChildLocalScale = ChildCurrentLocalTransform.GetScale3D();
1748     Объявляет — FVector FilteredLocalScale;
1749     Записывает в FilteredLocalScale.X значение Filter.bX ? MixedLocalScale.X : ChildLocalScale.X
1750     Записывает в FilteredLocalScale.Y значение Filter.bY ? MixedLocalScale.Y : ChildLocalScale.Y
1751     Записывает в FilteredLocalScale.Z значение Filter.bZ ? MixedLocalScale.Z : ChildLocalScale.Z
1753     Объявляет — FTransform FilteredMixedLocalTransform = ChildCurrentLocalTransform;
1755     Вызывает FilteredMixedLocalTransform.SetScale3D(FilteredLocalScale)
1757     Объявляет — FTransform FinalLocalTransform = FilteredMixedLocalTransform;
1759     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
1761       Записывает в FinalLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, FinalLocalTransform, Weight)
1764     Если (Child.Type == ERigElementType::Control)
1767       Записывает в FinalLocalTransform значение FinalLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
1768       Вызывает FinalLocalTransform.NormalizeRotation()
1771     Вызывает Hierarchy->SetLocalTransform(Child, FinalLocalTransform)
```

<a id="sym-38138"></a>

## FRigUnit_ScaleConstraint_Execute::__anon5a11df1d0502

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1621 · function

```
FRigUnit_ScaleConstraint_Execute::__anon5a11df1d0502(const FVector& InScale)
```

Лямбда AST · строки 1621–1647

```
1620 Захват лямбды — [ExecuteContext]
1622 Объявляет — FVector NonZeroScale = InScale;
1624 Объявляет — bool bDetectedZeroScale = false;
1625 Если (FMath::Abs(NonZeroScale.X) < KINDA_SMALL_NUMBER)
1627   Записывает в NonZeroScale.X значение KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.X)
1628   Записывает в bDetectedZeroScale значение true
1630 Если (FMath::Abs(NonZeroScale.Y) < KINDA_SMALL_NUMBER)
1632   Записывает в NonZeroScale.Y значение KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Y)
1633   Записывает в bDetectedZeroScale значение true
1635 Если (FMath::Abs(NonZeroScale.Z) < KINDA_SMALL_NUMBER)
1637   Записывает в NonZeroScale.Z значение KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Z)
1638   Записывает в bDetectedZeroScale значение true
1641 Если (bDetectedZeroScale)
1643   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Scale value: (%f, %f, %f) contains value too close to 0 to use with scale constraint."), InScale.X, InScale.Y, InScale.Z)
1646 Возвращает NonZeroScale
```

<a id="sym-38139"></a>

## FRigUnit_ScaleConstraint::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1776 · function

```
FRigVMStructUpgradeInfo FRigUnit_ScaleConstraint::GetUpgradeInfo() const
```

AST · строки 1776–1786

```
1778 Объявляет — FRigUnit_ScaleConstraintLocalSpaceOffset NewNode;
1779 Записывает в NewNode.Child значение Child
1780 Записывает в NewNode.bMaintainOffset значение bMaintainOffset
1781 Записывает в NewNode.Filter значение Filter
1782 Записывает в NewNode.Parents значение Parents
1783 Записывает в NewNode.Weight значение Weight
1785 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-38140"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1791 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_ScaleConstraint)
```

AST · строки 1791–1819

```
1794 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
1795 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector), true, ERigBoneType::User);
1796 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform(FQuat::Identity, FVector::ZeroVector, FVector(4,4,4)), true, ERigBoneType::User);
1797 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform(FQuat::Identity, FVector::ZeroVector, FVector(1,1,1)), true, ERigBoneType::User);
1799 Записывает в Unit.Child значение Child
1801 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
1802 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
1804 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1805 Записывает в Unit.bMaintainOffset значение false
1807 Вызывает Execute()
1808 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetScale3D().Equals(FVector(2,2,2)), TEXT("unexpected scale for maintain offset off"))
1810 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1811 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(FQuat::Identity, FVector::ZeroVector, FVector(0.5, 0.5, 0.5)))
1812 Записывает в Unit.bMaintainOffset значение true
1814 Вызывает Execute()
1815 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetScale3D().Equals(FVector(0.707, 0.707f, 0.707f), 0.001f), TEXT("unexpected scale for maintain offset on"))
1818 Возвращает true
```

<a id="sym-38141"></a>

## FRigUnit_ScaleConstraintLocalSpaceOffset_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1823 · function

```
FRigUnit_ScaleConstraintLocalSpaceOffset_Execute()
```

AST · строки 1823–2029

```
1825 Объявляет — TFunction<FVector (const FVector&)> GetNonZeroScale([ExecuteContext](const FVector& InScale) { FVector NonZeroScale = InScale; bool bDetectedZeroScale = false; if (FMath::Abs(NonZeroScale.X) < KINDA_SMALL_NUMBER) { NonZeroScale.X = KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.X); bDetectedZeroScale = true; } if (FMath::Abs(NonZeroScale.Y) < KINDA_SMALL_NUMBER) { NonZeroScale.Y = KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Y); bDetectedZeroScale = true; } if (FMath::Abs(NonZeroScale.Z) < KINDA_SMALL_NUMBER) { NonZeroScale.Z = KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Z); bDetectedZeroScale = true; } if (bDetectedZeroScale) { UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Scale value: (%f, %f, %f) contains value too close to 0 to use with scale constraint."), InScale.X, InScale.Y, InScale.Z); } return NonZeroScale; });
1854 Если (Weight < KINDA_SMALL_NUMBER)
1856   Завершает вызов без значения
1859 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
1860 Если (Hierarchy)
1862   Если (!ChildCache.UpdateCache(Child, Hierarchy))
1864     Завершает вызов без значения
1867   Если (ParentCaches.Num() != Parents.Num())
1869     Вызывает ParentCaches.SetNumZeroed(Parents.Num())
1872   Объявляет — FTransform ChildInitialLocalTransform = Hierarchy->GetLocalTransformByIndex(ChildCache, true);
1873   Объявляет — FTransform AdditionalOffsetTransform;
1876   Объявляет — const bool bChildIsControl = Child.Type == ERigElementType::Control;
1877   Если (Child.Type == ERigElementType::Control)
1879     Если (FRigControlElement* ChildAsControlElement = Hierarchy->Get<FRigControlElement>(ChildCache))
1881       Записывает в AdditionalOffsetTransform значение Hierarchy->GetControlOffsetTransform(ChildAsControlElement, ERigTransformType::CurrentLocal)
1884       Обновляет ChildInitialLocalTransform операцией *= с AdditionalOffsetTransform
1887   Объявляет — FVector::FReal OverallWeight = 0;
1888   Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
1890     Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
1891     Если (!ParentCaches[ParentIndex].UpdateCache(Parent.Item, Hierarchy))
1893       Переходит к следующей итерации — continue;
1896     Объявляет — const FVector::FReal ClampedWeight = FMath::Max<FVector::FReal>(Parent.Weight, 0.f);
1897     Если (ClampedWeight < KINDA_SMALL_NUMBER)
1899       Переходит к следующей итерации — continue;
1902     Обновляет OverallWeight операцией += с ClampedWeight
1905   Объявляет — const FVector::FReal WeightNormalizer = 1.0f / OverallWeight;
1907   Если (OverallWeight > KINDA_SMALL_NUMBER)
1909     Объявляет — FVector OffsetScale = FVector::OneVector;
1910     Если (bMaintainOffset)
1912       Объявляет — FVector MixedInitialGlobalScale = FVector::OneVector;
1914       Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
1916         Если (!ParentCaches[ParentIndex].IsValid())
1918           Переходит к следующей итерации — continue;
1921         Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
1923         Объявляет — const FVector::FReal ClampedWeight = FMath::Max<FVector::FReal>(Parent.Weight, 0.f);
1924         Если (ClampedWeight < KINDA_SMALL_NUMBER)
1926           Переходит к следующей итерации — continue;
1929         Если (!Parent.Item.IsValid())
1931           Переходит к следующей итерации — continue;
1934         Объявляет — const FVector::FReal NormalizedWeight = ClampedWeight * WeightNormalizer;
1936         Объявляет — const FTransform ParentInitialGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], true);
1937         Объявляет — const FVector ParentInitialGlobalScale = ParentInitialGlobalTransform.GetScale3D();
1939         Объявляет — FVector WeightedInitialParentGlobalScale;
1940         Записывает в WeightedInitialParentGlobalScale.X значение FMath::Pow(ParentInitialGlobalScale.X, NormalizedWeight)
1941         Записывает в WeightedInitialParentGlobalScale.Y значение FMath::Pow(ParentInitialGlobalScale.Y, NormalizedWeight)
1942         Записывает в WeightedInitialParentGlobalScale.Z значение FMath::Pow(ParentInitialGlobalScale.Z, NormalizedWeight)
1944         Обновляет MixedInitialGlobalScale операцией *= с WeightedInitialParentGlobalScale
1948       Объявляет — const FTransform ChildParentInitialGlobalTransform = Hierarchy->GetParentTransformByIndex(ChildCache, true);
1949       Объявляет — const FVector ChildParentInitialGlobalScale = ChildParentInitialGlobalTransform.GetScale3D();
1950       Объявляет — const FVector MixedInitialLocalScale = MixedInitialGlobalScale / GetNonZeroScale(ChildParentInitialGlobalScale);
1952       Записывает в OffsetScale значение ChildInitialLocalTransform.GetScale3D() / GetNonZeroScale(MixedInitialLocalScale)
1956     Объявляет — FVector MixedGlobalScale = FVector::OneVector;
1958     Цикл — for (int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
1960       Если (!ParentCaches[ParentIndex].IsValid())
1962         Переходит к следующей итерации — continue;
1965       Объявляет — const FConstraintParent& Parent = Parents[ParentIndex];
1967       Объявляет — const FVector::FReal ClampedWeight = FMath::Max<FVector::FReal>(Parent.Weight, 0.f);
1968       Если (ClampedWeight < KINDA_SMALL_NUMBER)
1970         Переходит к следующей итерации — continue;
1973       Объявляет — const FVector::FReal NormalizedWeight = ClampedWeight * WeightNormalizer;
1975       Объявляет — FTransform ParentCurrentGlobalTransform = Hierarchy->GetGlobalTransformByIndex(ParentCaches[ParentIndex], false);
1976       Объявляет — FVector ParentCurrentGlobalScale = ParentCurrentGlobalTransform.GetScale3D();
1978       Объявляет — FVector WeightedParentGlobalScale;
1979       Записывает в WeightedParentGlobalScale.X значение FMath::Pow(ParentCurrentGlobalScale.X, NormalizedWeight)
1980       Записывает в WeightedParentGlobalScale.Y значение FMath::Pow(ParentCurrentGlobalScale.Y, NormalizedWeight)
1981       Записывает в WeightedParentGlobalScale.Z значение FMath::Pow(ParentCurrentGlobalScale.Z, NormalizedWeight)
1983       Обновляет MixedGlobalScale операцией *= с WeightedParentGlobalScale
1987     Объявляет — FTransform ChildParentGlobalTransform = Hierarchy->GetParentTransform(Child, false);
1988     Объявляет — FVector ChildParentGlobalScale = ChildParentGlobalTransform.GetScale3D();
1989     Объявляет — FVector MixedLocalScale = MixedGlobalScale / GetNonZeroScale(ChildParentGlobalScale);
1990     Если (bMaintainOffset)
1992       Записывает в MixedLocalScale значение MixedLocalScale * OffsetScale
1995     Объявляет — FTransform ChildCurrentLocalTransform = Hierarchy->GetLocalTransform(Child, false);
1998     Если (bChildIsControl)
2001       Обновляет ChildCurrentLocalTransform операцией *= с AdditionalOffsetTransform
2004     Объявляет — FTransform MixedLocalTransform = ChildCurrentLocalTransform;
2005     Если (!Filter.HasNoEffect())
2007       Объявляет — const FVector ChildLocalScale = ChildCurrentLocalTransform.GetScale3D();
2008       Записывает в MixedLocalScale.X значение Filter.bX ? MixedLocalScale.X : ChildLocalScale.X
2009       Записывает в MixedLocalScale.Y значение Filter.bY ? MixedLocalScale.Y : ChildLocalScale.Y
2010       Записывает в MixedLocalScale.Z значение Filter.bZ ? MixedLocalScale.Z : ChildLocalScale.Z
2012     Вызывает MixedLocalTransform.SetScale3D(MixedLocalScale)
2014     Если (Weight < 1.0f - KINDA_SMALL_NUMBER)
2016       Записывает в MixedLocalTransform значение FControlRigMathLibrary::LerpTransform(ChildCurrentLocalTransform, MixedLocalTransform, Weight)
2019     Если (bChildIsControl)
2022       Записывает в MixedLocalTransform значение MixedLocalTransform.GetRelativeTransform(AdditionalOffsetTransform)
2023       Вызывает MixedLocalTransform.NormalizeRotation()
2026     Вызывает Hierarchy->SetLocalTransform(Child, MixedLocalTransform)
```

<a id="sym-38142"></a>

## FRigUnit_ScaleConstraintLocalSpaceOffset_Execute::__anon5a11df1d0602

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 1826 · function

```
FRigUnit_ScaleConstraintLocalSpaceOffset_Execute::__anon5a11df1d0602(const FVector& InScale)
```

Лямбда AST · строки 1826–1852

```
1825 Захват лямбды — [ExecuteContext]
1827 Объявляет — FVector NonZeroScale = InScale;
1829 Объявляет — bool bDetectedZeroScale = false;
1830 Если (FMath::Abs(NonZeroScale.X) < KINDA_SMALL_NUMBER)
1832   Записывает в NonZeroScale.X значение KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.X)
1833   Записывает в bDetectedZeroScale значение true
1835 Если (FMath::Abs(NonZeroScale.Y) < KINDA_SMALL_NUMBER)
1837   Записывает в NonZeroScale.Y значение KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Y)
1838   Записывает в bDetectedZeroScale значение true
1840 Если (FMath::Abs(NonZeroScale.Z) < KINDA_SMALL_NUMBER)
1842   Записывает в NonZeroScale.Z значение KINDA_SMALL_NUMBER * FMath::Sign(NonZeroScale.Z)
1843   Записывает в bDetectedZeroScale значение true
1846 Если (bDetectedZeroScale)
1848   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Scale value: (%f, %f, %f) contains value too close to 0 to use with scale constraint."), InScale.X, InScale.Y, InScale.Z)
1851 Возвращает NonZeroScale
```

<a id="sym-38143"></a>

## IMPLEMENT_RIGUNIT_AUTOMATION_TEST

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.cpp, строка 2034 · function

```
IMPLEMENT_RIGUNIT_AUTOMATION_TEST(FRigUnit_ScaleConstraintLocalSpaceOffset)
```

AST · строки 2034–2120

```
2039 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
2040 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(), FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector), true, ERigBoneType::User);
2041 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(), FTransform(FQuat::Identity, FVector::ZeroVector, FVector(4,4,4)), true, ERigBoneType::User);
2042 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(), FTransform(FQuat::Identity, FVector::ZeroVector, FVector(1,1,1)), true, ERigBoneType::User);
2044 Записывает в Unit.Child значение Child
2046 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
2047 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
2049 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
2050 Записывает в Unit.bMaintainOffset значение false
2052 Вызывает Execute()
2053 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetScale3D().Equals(FVector(2,2,2)), TEXT("unexpected scale for maintain offset off"))
2055 Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
2056 Вызывает Hierarchy->SetGlobalTransform(2, FTransform(FQuat::Identity, FVector::ZeroVector, FVector(0.5, 0.5, 0.5)))
2057 Записывает в Unit.bMaintainOffset значение true
2059 Вызывает Execute()
2060 Вызывает AddErrorIfFalse(Hierarchy->GetGlobalTransform(0).GetScale3D().Equals(FVector(0.707, 0.707f, 0.707f), 0.001f), TEXT("unexpected scale for maintain offset on"))
2066 Вызывает Unit.Parents.Reset()
2068 Вызывает Controller->GetHierarchy()->Reset()
2071 Объявляет — EEulerRotationOrder Order = EEulerRotationOrder::XZY;
2073 Объявляет — const FRigElementKey Root = Controller->AddBone(TEXT("Root"), FRigElementKey(), FTransform(FVector(0.f, 0.f, 0.f)), true, ERigBoneType::User);
2074 Объявляет — const FRigElementKey Parent1 = Controller->AddBone(TEXT("Parent1"), FRigElementKey(TEXT("Root"), ERigElementType::Bone), FTransform(AnimationCore::QuatFromEuler(FVector(0,0,0), Order), FVector(0.f, 0.f, 50.f), FVector(4,5,6)), false, ERigBoneType::User);
2077 Объявляет — const FRigElementKey Parent2 = Controller->AddBone(TEXT("Parent2"), FRigElementKey(TEXT("Root"), ERigElementType::Bone), FTransform(AnimationCore::QuatFromEuler(FVector(0,0,0), Order), FVector(0.f, 100.f, 0.f), FVector(1,2,3)), false, ERigBoneType::User);
2080 Объявляет — const FRigElementKey Child = Controller->AddBone(TEXT("Child"), FRigElementKey(TEXT("Parent2"), ERigElementType::Bone), FTransform(AnimationCore::QuatFromEuler(FVector(0,0,0), Order), FVector(0.f, 0.f, 50.f)), false, ERigBoneType::User);
2084 Записывает в Unit.Child значение Child
2086 Вызывает Unit.Parents.Add(FConstraintParent(Parent1, 1.0))
2087 Вызывает Unit.Parents.Add(FConstraintParent(Parent2, 1.0))
2090 Записывает в Unit.bMaintainOffset значение false
2091 Вызывает Execute()
2092 Объявляет — FVector Scale = Hierarchy->GetLocalTransform(3).GetScale3D();
2093 Вызывает AddErrorIfFalse(Scale.Equals(FVector(2.f, 1.58f, 1.414f), 0.1f), TEXT("unexpected scale for local space offset test 1"))
2097 Записывает в Unit.bMaintainOffset значение true
2098 Вызывает Execute()
2099 Объявляет — FVector Scale = Hierarchy->GetLocalTransform(3).GetScale3D();
2100 Вызывает AddErrorIfFalse(Scale.Equals(FVector(1.f, 1.f, 1.f), 0.1f), TEXT("unexpected scale for local space offset test 2"))
2104 Вызывает Hierarchy->SetLocalTransform(1, FTransform(AnimationCore::QuatFromEuler( FVector(0, 0, 0), Order), FVector(0.f,0.f,50.f), FVector(4,10,6)))
2109 Записывает в Unit.bMaintainOffset значение true
2110 Вызывает Execute()
2111 Объявляет — FVector Scale = Hierarchy->GetLocalTransform(3).GetScale3D();
2112 Вызывает AddErrorIfFalse(Scale.Equals(FVector(1.0f, 1.414f, 1.0f), 0.1f), TEXT("unexpected scale for local space offset test 3"))
2119 Возвращает true
```

<a id="sym-38144"></a>

## FRigUnit_TwistBones_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwistBones.cpp, строка 9 · function

```
FRigUnit_TwistBones_Execute()
```

AST · строки 9–31

```
11 Объявляет — FRigElementKeyCollection Items;
12 Если (WorkData.CachedItems.Num() == 0)
14   Записывает в Items значение FRigElementKeyCollection::MakeFromChain( ExecuteContext.Hierarchy, FRigElementKey(StartBone, ERigElementType::Bone), FRigElementKey(EndBone, ERigElementType::Bone), false /* reverse */ )
22 Вызывает FRigUnit_TwistBonesPerItem::StaticExecute( ExecuteContext, Items, TwistAxis, PoleAxis, TwistEaseType, Weight, bPropagateToChildren, WorkData)
```

<a id="sym-38145"></a>

## FRigUnit_TwistBones::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwistBones.cpp, строка 33 · function

```
FRigVMStructUpgradeInfo FRigUnit_TwistBones::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38146"></a>

## FRigUnit_TwistBonesPerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwistBones.cpp, строка 39 · function

```
FRigUnit_TwistBonesPerItem_Execute()
```

AST с фрагментами · строки 39–134

```
41 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
42 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
43 Если (Hierarchy == nullptr)
45   Завершает вызов без значения
48 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
49 Объявляет — TArray<float>& ItemRatios = WorkData.ItemRatios;
50 Объявляет — TArray<FTransform>& ItemTransforms = WorkData.ItemTransforms;
52 Если (CachedItems.Num() == 0 && Items.Num() > 0)
54   Вызывает ItemRatios.Reset()
55   Вызывает ItemTransforms.Reset()
57   Перебор — for (FRigElementKey Item : Items)
59     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
62   Если (CachedItems.Num() < 3)
64     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough items. You need at least three in the chain!"))
65     Завершает вызов без значения
68   Вызывает ItemRatios.AddZeroed(CachedItems.Num())
69   Вызывает ItemTransforms.AddUninitialized(CachedItems.Num())
72 Если (CachedItems.Num() < 3 || ItemRatios.Num() == 0 || ItemTransforms.Num() == 0)
74   Завершает вызов без значения
77 Если (TwistAxis.IsNearlyZero())
79   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Twist Axis is not set."))
80   Завершает вызов без значения
83 Если (PoleAxis.IsNearlyZero())
85   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Pole Axis is not set."))
86   Завершает вызов без значения
89 Записывает в ItemTransforms[0] значение Hierarchy->GetGlobalTransform(CachedItems[0])
90 Записывает в ItemRatios[0] значение 0.f
92 Объявляет — FVector LastPosition = ItemTransforms[0].GetLocation();
93 Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
95   Записывает в ItemTransforms[Index] значение Hierarchy->GetGlobalTransform(CachedItems[Index])
96   Объявляет — FVector Position = ItemTransforms[Index].GetLocation();
97   Объявляет — float Distance = (LastPosition - Position).Size();
98   Записывает в ItemRatios[Index] значение ItemRatios[Index - 1] + Distance
99   Записывает в LastPosition значение Position
102 Если (ItemRatios.Last() <= SMALL_NUMBER)
104   Завершает вызов без значения
107 Цикл — for (int32 Index = 1; Index < ItemRatios.Num(); Index++)
109   Записывает в ItemRatios[Index] значение ItemRatios[Index] / ItemRatios.Last()
110   Записывает в ItemRatios[Index] значение FControlRigMathLibrary::EaseFloat(ItemRatios[Index], TwistEaseType)
113 Объявляет — FVector TwistAxisN = TwistAxis.GetSafeNormal();
114 Объявляет — FVector PoleAxisN = PoleAxis.GetSafeNormal();
115 Объявляет — FQuat DiffTwistQuat = ItemTransforms.Last().GetRelativeTransform(ItemTransforms[0]).GetRotation();
117 Цикл — for (int32 Index = 1; Index < ItemRatios.Num() - 1; Index++)
119   Объявляет — FVector CurrentTwistVector = ItemTransforms[Index].TransformVectorNoScale(TwistAxisN);
120   Объявляет — FVector CurrentPoleVector = ItemTransforms[Index].TransformVectorNoScale(PoleAxisN);
122   Объявляет — FQuat TwistQuat = FQuat::Slerp(FQuat::Identity, DiffTwistQuat, ItemRatios[Index]);
123   Записывает в TwistQuat значение ItemTransforms[0].GetRotation() * TwistQuat
124   Объявляет — FVector DesiredPoleVector = TwistQuat.GetNormalized().RotateVector(PoleAxisN);
126   Записывает в DesiredPoleVector значение DesiredPoleVector - FVector::DotProduct(CurrentTwistVector, DesiredPoleVector) * CurrentTwistVector
128   Объявляет — FQuat OffsetQuat = FQuat::FindBetweenVectors(CurrentPoleVector, DesiredPoleVector).GetNormalized();
130   Записывает в OffsetQuat значение FQuat::Slerp(ItemTransforms[Index].GetRotation(), OffsetQuat * ItemTransforms[Index].GetRotation(), FMath::Clamp<float>(Weight, 0.f, 1.f))
131   Вызывает ItemTransforms[Index].SetRotation(OffsetQuat)
132   Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], ItemTransforms[Index], bPropagateToChildren)
```

<a id="sym-38147"></a>

## FRigUnit_TwistBonesPerItem::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwistBones.cpp, строка 136 · function

```
FRigVMStructUpgradeInfo FRigUnit_TwistBonesPerItem::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–140

```
139 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38148"></a>

## FRigUnit_TwoBoneIKSimple_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 10 · function

```
FRigUnit_TwoBoneIKSimple_Execute()
```

AST · строки 10–36

```
12 Вызывает FRigUnit_TwoBoneIKSimplePerItem::StaticExecute( ExecuteContext, FRigElementKey(BoneA, ERigElementType::Bone), FRigElementKey(BoneB, ERigElementType::Bone), FRigElementKey(EffectorBone, ERigElementType::Bone), Effector, PrimaryAxis, SecondaryAxis, SecondaryAxisWeight, PoleVector, PoleVectorKind, FRigElementKey(PoleVectorSpace, ERigElementType::Bone), bEnableStretch, StretchStartRatio, StretchMaximumRatio, Weight, BoneALength, BoneBLength, bPropagateToChildren, DebugSettings, CachedBoneAIndex, CachedBoneBIndex, CachedEffectorBoneIndex, CachedPoleVectorSpaceIndex)
```

<a id="sym-38149"></a>

## FRigUnit_TwoBoneIKSimple::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 38 · function

```
FRigVMStructUpgradeInfo FRigUnit_TwoBoneIKSimple::GetUpgradeInfo() const
```

AST · строки 38–67

```
40 Объявляет — FRigUnit_TwoBoneIKSimplePerItem NewNode;
41 Записывает в NewNode.ItemA значение FRigElementKey(BoneA, ERigElementType::Bone)
42 Записывает в NewNode.ItemB значение FRigElementKey(BoneB, ERigElementType::Bone)
43 Записывает в NewNode.EffectorItem значение FRigElementKey(EffectorBone, ERigElementType::Bone)
44 Записывает в NewNode.Effector значение Effector
45 Записывает в NewNode.PrimaryAxis значение PrimaryAxis
46 Записывает в NewNode.SecondaryAxis значение SecondaryAxis
47 Записывает в NewNode.SecondaryAxisWeight значение SecondaryAxisWeight
48 Записывает в NewNode.PoleVector значение PoleVector
49 Записывает в NewNode.PoleVectorKind значение PoleVectorKind
50 Записывает в NewNode.PoleVectorSpace значение FRigElementKey(PoleVectorSpace, ERigElementType::Bone)
51 Записывает в NewNode.bEnableStretch значение bEnableStretch
52 Записывает в NewNode.StretchStartRatio значение StretchStartRatio
53 Записывает в NewNode.StretchMaximumRatio значение StretchMaximumRatio
54 Записывает в NewNode.Weight значение Weight
55 Записывает в NewNode.ItemALength значение BoneALength
56 Записывает в NewNode.ItemBLength значение BoneBLength
57 Записывает в NewNode.bPropagateToChildren значение bPropagateToChildren
58 Записывает в NewNode.DebugSettings значение DebugSettings
60 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
61 Вызывает Info.AddRemappedPin(TEXT("BoneA"), TEXT("ItemA.Name"))
62 Вызывает Info.AddRemappedPin(TEXT("BoneB"), TEXT("ItemB.Name"))
63 Вызывает Info.AddRemappedPin(TEXT("EffectorBone"), TEXT("EffectorItem.Name"))
64 Вызывает Info.AddRemappedPin(TEXT("BoneALength"), TEXT("ItemALength"))
65 Вызывает Info.AddRemappedPin(TEXT("BoneBLength"), TEXT("ItemBLength"))
66 Возвращает Info
```

<a id="sym-38150"></a>

## FRigUnit_TwoBoneIKSimplePerItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 71 · function

```
bool FRigUnit_TwoBoneIKSimplePerItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 71–91

```
73 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
74 Если (Hierarchy == nullptr)
76   Возвращает false
79 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_TwoBoneIKSimplePerItem, PoleVector))
81   Объявляет — const FTransform ParentTransform = Hierarchy->GetParentTransform(PoleVectorSpace, false);
82   Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, ParentTransform, false)
83   Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(PoleVector), false)
84   Если (!InInfo->bInitialized)
86     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(PoleVector), true)
88   Возвращает true
90 Возвращает FRigUnit_HighlevelBaseMutable::UpdateHierarchyForDirectManipulation(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38151"></a>

## FRigUnit_TwoBoneIKSimplePerItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 93 · function

```
bool FRigUnit_TwoBoneIKSimplePerItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 93–107

```
95 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
96 Если (Hierarchy == nullptr)
98   Возвращает false
101 Если (InInfo->Target.Name == GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_TwoBoneIKSimplePerItem, PoleVector))
103   Записывает в PoleVector значение Hierarchy->GetLocalTransform(InInfo->ControlKey, false).GetTranslation()
104   Возвращает true
106 Возвращает FRigUnit_HighlevelBaseMutable::UpdateDirectManipulationFromHierarchy(InNode, InInstance, InContext, InInfo)
```

<a id="sym-38152"></a>

## FRigUnit_TwoBoneIKSimplePerItem_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 111 · function

```
FRigUnit_TwoBoneIKSimplePerItem_Execute()
```

AST с фрагментами · строки 111–220

```
113 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
114 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
115 Если (Hierarchy == nullptr)
117   Завершает вызов без значения
120 Если (!CachedItemAIndex.UpdateCache(ItemA, Hierarchy) || !CachedItemBIndex.UpdateCache(ItemB, Hierarchy))
123   Завершает вызов без значения
126 Вызывает CachedEffectorItemIndex.UpdateCache(EffectorItem, Hierarchy)
127 Вызывает CachedPoleVectorSpaceIndex.UpdateCache(PoleVectorSpace, Hierarchy)
129 Если (Weight <= SMALL_NUMBER)
131   Завершает вызов без значения
134 Объявляет — FVector PoleTarget = PoleVector;
135 Если (CachedPoleVectorSpaceIndex.IsValid())
137   Объявляет — const FTransform PoleVectorSpaceTransform = Hierarchy->GetGlobalTransform(CachedPoleVectorSpaceIndex);
138   Если (PoleVectorKind == EControlRigVectorKind::Direction)
140     Записывает в PoleTarget значение PoleVectorSpaceTransform.TransformVectorNoScale(PoleTarget)
142   Иначе
144     Записывает в PoleTarget значение PoleVectorSpaceTransform.TransformPositionNoScale(PoleTarget)
148 Объявляет — FTransform TransformA = Hierarchy->GetGlobalTransform(CachedItemAIndex);
149 Объявляет — FTransform TransformB = TransformA;
150 Вызывает TransformB.SetLocation(Hierarchy->GetGlobalTransform(CachedItemBIndex).GetLocation())
151 Объявляет — FTransform TransformC = Effector;
153 Объявляет — float LengthA = ItemALength;
154 Объявляет — float LengthB = ItemBLength;
156 Если (LengthA < SMALL_NUMBER)
158   Объявляет — FTransform InitialTransformA = Hierarchy->GetInitialGlobalTransform(CachedItemAIndex);
159   Объявляет — FVector Scale = FVector::OneVector;
160   Если (InitialTransformA.GetScale3D().SizeSquared() > SMALL_NUMBER)
162     Записывает в Scale значение TransformA.GetScale3D() / InitialTransformA.GetScale3D()
164   Объявляет — FVector Diff = InitialTransformA.GetLocation() - Hierarchy->GetInitialGlobalTransform(CachedItemBIndex).GetLocation();
165   Записывает в Diff значение Diff * Scale
166   Записывает в LengthA значение Diff.Size()
169 Если (LengthB < SMALL_NUMBER && CachedEffectorItemIndex != INDEX_NONE)
171   Объявляет — FTransform InitialTransformB = Hierarchy->GetInitialGlobalTransform(CachedItemBIndex);
172   Объявляет — FVector Scale = FVector::OneVector;
173   Если (InitialTransformB.GetScale3D().SizeSquared() > SMALL_NUMBER)
175     Записывает в Scale значение TransformB.GetScale3D() / InitialTransformB.GetScale3D()
177   Объявляет — FVector Diff = InitialTransformB.GetLocation() - Hierarchy->GetInitialGlobalTransform(CachedEffectorItemIndex).GetLocation();
178   Записывает в Diff значение Diff * Scale
179   Записывает в LengthB значение Diff.Size()
182 Если (LengthA < SMALL_NUMBER || LengthB < SMALL_NUMBER)
184   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Item Lengths are not provided.\nEither set item length(s) or set effector item."))
185   Завершает вызов без значения
188 Вызывает FControlRigMathLibrary::SolveBasicTwoBoneIK(TransformA, TransformB, TransformC, PoleTarget, PrimaryAxis, SecondaryAxis, SecondaryAxisWeight, LengthA, LengthB, bEnableStretch, StretchStartRatio, StretchMaximumRatio)
190 Если (ExecuteContext.GetDrawInterface() != nullptr && DebugSettings.bEnabled)
192   Объявляет — const FLinearColor Dark = FLinearColor(0.f, 0.2f, 1.f, 1.f);
193   Объявляет — const FLinearColor Bright = FLinearColor(0.f, 1.f, 1.f, 1.f);
194   Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, TransformA.GetLocation(), TransformB.GetLocation(), Dark)
195   Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, TransformB.GetLocation(), TransformC.GetLocation(), Dark)
196   Вызывает ExecuteContext.GetDrawInterface()->DrawLine(DebugSettings.WorldOffset, TransformB.GetLocation(), PoleTarget, Bright)
197   Вызывает ExecuteContext.GetDrawInterface()->DrawBox(DebugSettings.WorldOffset, FTransform(FQuat::Identity, PoleTarget, FVector(1.f, 1.f, 1.f) * DebugSettings.Scale * 0.1f), Bright)
200 Если (Weight < 1.0f - SMALL_NUMBER)
202   Объявляет — FVector PositionB = TransformA.InverseTransformPosition(TransformB.GetLocation());
203   Объявляет — FVector PositionC = TransformB.InverseTransformPosition(TransformC.GetLocation());
204   Вызывает TransformA.SetRotation(FQuat::Slerp(Hierarchy->GetGlobalTransform(CachedItemAIndex).GetRotation(), TransformA.GetRotation(), Weight))
205   Вызывает TransformB.SetRotation(FQuat::Slerp(Hierarchy->GetGlobalTransform(CachedItemBIndex).GetRotation(), TransformB.GetRotation(), Weight))
206   Если (CachedEffectorItemIndex != INDEX_NONE)
208     Вызывает TransformC.SetRotation(FQuat::Slerp(Hierarchy->GetGlobalTransform(CachedEffectorItemIndex).GetRotation(), TransformC.GetRotation(), Weight))
210   Вызывает TransformB.SetLocation(TransformA.TransformPosition(PositionB))
211   Вызывает TransformC.SetLocation(TransformB.TransformPosition(PositionC))
214 Вызывает Hierarchy->SetGlobalTransform(CachedItemAIndex, TransformA, bPropagateToChildren)
215 Вызывает Hierarchy->SetGlobalTransform(CachedItemBIndex, TransformB, bPropagateToChildren)
216 Если (CachedEffectorItemIndex != INDEX_NONE)
218   Вызывает Hierarchy->SetGlobalTransform(CachedEffectorItemIndex, TransformC, bPropagateToChildren)
```

<a id="sym-38153"></a>

## FRigUnit_TwoBoneIKSimpleVectors_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 222 · function

```
FRigUnit_TwoBoneIKSimpleVectors_Execute()
```

Передаёт управление AnimationCore::SolveTwoBoneIK с аргументами Root, Elbow, Effector, PoleVector, Effector, Elbow, Effector, BoneALength, BoneBLength, bEnableStretch, StretchStartRatio, StretchMaximumRatio. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает AnimationCore::SolveTwoBoneIK(Root, Elbow, Effector, PoleVector, Effector, Elbow, Effector, BoneALength, BoneBLength, bEnableStretch, StretchStartRatio, StretchMaximumRatio)
```

<a id="sym-38154"></a>

## FRigUnit_TwoBoneIKSimpleTransforms_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.cpp, строка 227 · function

```
FRigUnit_TwoBoneIKSimpleTransforms_Execute()
```

Передаёт управление FControlRigMathLibrary::SolveBasicTwoBoneIK с аргументами Root, Elbow, Effector, PoleVector, PrimaryAxis, SecondaryAxis, SecondaryAxisWeight, BoneALength, BoneBLength, bEnableStretch, StretchStartRatio, StretchMaximumRatio. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает FControlRigMathLibrary::SolveBasicTwoBoneIK(Root, Elbow, Effector, PoleVector, PrimaryAxis, SecondaryAxis, SecondaryAxisWeight, BoneALength, BoneBLength, bEnableStretch, StretchStartRatio, StretchMaximumRatio)
```

<a id="sym-38155"></a>

## FRigUnit_GetCandidates_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 9 · function

```
FRigUnit_GetCandidates_Execute()
```

AST с фрагментами · строки 9–26

```
11 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
14 Если (ExecuteContext.GetEventName() != FRigUnit_ConnectorExecution::EventName)
16   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Can only use GetCandidates during %s event."), *FRigUnit_ConnectorExecution::EventName.ToString())
17   Завершает вызов без значения
20 Вызывает Candidates.Reset()
21 Вызывает Algo::Transform(ExecuteContext.UnitContext.ConnectionResolve.Matches, Candidates, [](const FRigElementResolveResult& Match) { return Match.GetKey(); })
25 Записывает в Connector значение ExecuteContext.UnitContext.ConnectionResolve.Connector
```

<a id="sym-38156"></a>

## FRigUnit_GetCandidates_Execute::__anon790d420f0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 22 · function

```
FRigUnit_GetCandidates_Execute::__anon790d420f0102(const FRigElementResolveResult& Match)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает Match.GetKey()
```

<a id="sym-38157"></a>

## FRigUnit_DiscardMatches_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 28 · function

```
FRigUnit_DiscardMatches_Execute()
```

AST с фрагментами · строки 28–62

```
30 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
33 Если (ExecuteContext.GetEventName() != FRigUnit_ConnectorExecution::EventName)
35   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Can only use DiscardMatches during %s event."), *FRigUnit_ConnectorExecution::EventName.ToString())
36   Завершает вызов без значения
40 Объявляет — TArray<FRigElementKey> FilterExcluded = Excluded.FilterByPredicate([ExecuteContext](const FRigElementKey& Exclude) { return !ExecuteContext.UnitContext.ConnectionResolve.Excluded.ContainsByPredicate([Exclude](const FRigElementResolveResult& Existing) { return Existing.GetKey() == Exclude; }); });
49 Перебор — for (FRigElementKey& Exclude : FilterExcluded)
51   Объявляет — int32 Index = ExecuteContext.UnitContext.ConnectionResolve.Matches.IndexOfByPredicate([Exclude](const FRigElementResolveResult& Match) { return Exclude == Match.GetKey(); });
55   Если (Index != INDEX_NONE)
57     Вызывает ExecuteContext.UnitContext.ConnectionResolve.Matches.RemoveAt(Index)
60   Вызывает ExecuteContext.UnitContext.ConnectionResolve.Excluded.Add(FRigElementResolveResult(Exclude, ERigElementResolveState::InvalidTarget, FText::FromString(Message)))
```

<a id="sym-38158"></a>

## FRigUnit_DiscardMatches_Execute::__anon790d420f0202

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 41 · function

```
FRigUnit_DiscardMatches_Execute::__anon790d420f0202(const FRigElementKey& Exclude)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [ExecuteContext]
42 Возвращает !ExecuteContext.UnitContext.ConnectionResolve.Excluded.ContainsByPredicate([Exclude](const FRigElementResolveResult& Existing) { return Existing.GetKey() == Exclude; })
```

<a id="sym-38159"></a>

## FRigUnit_DiscardMatches_Execute::__anon790d420f0202::__anon790d420f0302

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 43 · function

```
FRigUnit_DiscardMatches_Execute::__anon790d420f0202::__anon790d420f0302(const FRigElementResolveResult& Existing)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [Exclude]
44 Возвращает Existing.GetKey() == Exclude
```

<a id="sym-38160"></a>

## FRigUnit_DiscardMatches_Execute::__anon790d420f0402

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 52 · function

```
FRigUnit_DiscardMatches_Execute::__anon790d420f0402(const FRigElementResolveResult& Match)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [Exclude]
53 Возвращает Exclude == Match.GetKey()
```

<a id="sym-38161"></a>

## FRigUnit_SetDefaultMatch_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 64 · function

```
FRigUnit_SetDefaultMatch_Execute()
```

AST с фрагментами · строки 64–94

```
66 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
69 Если (ExecuteContext.GetEventName() != FRigUnit_ConnectorExecution::EventName)
71   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Can only use SetDefaultMatch during %s event."), *FRigUnit_ConnectorExecution::EventName.ToString())
72   Завершает вызов без значения
75 Объявляет — FModularRigResolveResult& Resolve = ExecuteContext.UnitContext.ConnectionResolve;
78 Объявляет — FRigElementResolveResult* OldDefault = const_cast<FRigElementResolveResult*>(Resolve.GetDefaultMatch());
79 Если (OldDefault)
81   Вызывает OldDefault->SetPossibleTarget()
85 Объявляет — FRigElementResolveResult* NewDefault = const_cast<FRigElementResolveResult*>(Resolve.FindMatch(Default));
86 Если (NewDefault)
88   Вызывает NewDefault->SetDefaultTarget()
90 Иначе
92   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Cannot set default match %s because it is not part of %s matches."), *Default.ToString(), *Resolve.GetConnectorKey().ToString())
```

<a id="sym-38162"></a>

## FRigUnit_SetDefaultMatchArray_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectionCandidates.cpp, строка 96 · function

```
FRigUnit_SetDefaultMatchArray_Execute()
```

AST с фрагментами · строки 96–128

```
98 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
101 Если (ExecuteContext.GetEventName() != FRigUnit_ConnectorExecution::EventName)
103   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Can only use SetDefaultMatchForArray during %s event."), *FRigUnit_ConnectorExecution::EventName.ToString())
104   Завершает вызов без значения
107 Объявляет — FModularRigResolveResult& Resolve = ExecuteContext.UnitContext.ConnectionResolve;
110 Объявляет — TArray<FRigElementResolveResult*> NewDefaults;
111 Перебор — for (const FRigElementKey& DefaultEntry : Default)
113   Если (FRigElementResolveResult* OldDefault = const_cast<FRigElementResolveResult*>(Resolve.GetDefaultMatch()))
115     Вызывает OldDefault->SetPossibleTarget()
118   Если (FRigElementResolveResult* NewDefault = const_cast<FRigElementResolveResult*>(Resolve.FindMatch(DefaultEntry)))
120     Вызывает NewDefault->SetDefaultTarget()
122   Иначе
124     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Cannot set default match for %s because it is not part of %s matches."), *DefaultEntry.ToString(), *Resolve.GetConnectorKey().ToString())
125     Завершает вызов без значения
```

<a id="sym-38163"></a>

## FRigUnit_ConnectorExecution_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Modules/RigUnit_ConnectorExecution.cpp, строка 8 · function

```
FRigUnit_ConnectorExecution_Execute()
```

AST с фрагментами · строки 8–12

```
10 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
11 Вызывает ExecuteContext.SetEventName(FRigUnit_ConnectorExecution::EventName)
```

<a id="sym-38164"></a>

## FRigDispatchFactory::GetArgumentDefaultValue

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigDispatchFactory.cpp, строка 9 · function

```
FString FRigDispatchFactory::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 9–22

```
11 Если (InTypeIndex == FRigVMRegistry::Get().GetTypeIndex<FEulerTransform>())
13   Объявляет — static FString DefaultValueString = GetDefaultValueForStruct(FEulerTransform::Identity);
14   Возвращает DefaultValueString
16 Если (InTypeIndex == FRigVMRegistry::Get().GetTypeIndex<FRigElementKey>())
18   Объявляет — static FString DefaultValueString = GetDefaultValueForStruct(FRigElementKey(NAME_None, ERigElementType::Bone));
19   Возвращает DefaultValueString
21 Возвращает FRigVMDispatchFactory::GetArgumentDefaultValue(InArgumentName, InTypeIndex)
```

<a id="sym-38165"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRigUnit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-38166"></a>

## FRigUnit::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 13 · function

```
bool FRigUnit::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

AST · строки 13–31

```
15 Объявляет — const UScriptStruct* ScriptStruct = InNode->GetScriptStruct();
16 Если (ScriptStruct == nullptr)
18   Если (OutFailureReason)
20     Записывает в *OutFailureReason значение TEXT("Node is not resolved yet.")
22   Возвращает false
25 Перебор — for(const URigVMPin* Pin : InNode->GetPins())
27   Операция — (void)AddDirectManipulationTarget_Internal(InOutTargets, Pin, ScriptStruct)
30 Возвращает true
```

<a id="sym-38167"></a>

## FRigUnit::AddDirectManipulationTarget_Internal

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 33 · function

```
bool FRigUnit::AddDirectManipulationTarget_Internal(TArray<FRigDirectManipulationTarget> & InOutTargets,const URigVMPin * InPin,const UScriptStruct * InScriptStruct)
```

AST · строки 33–76

```
35 Вызывает check(InPin)
37 Если (InPin->GetDirection() == ERigVMPinDirection::Input || InPin->GetDirection() == ERigVMPinDirection::IO || InPin->GetDirection() == ERigVMPinDirection::Visible)
41   Если (!InPin->IsArray() && ( InPin->GetCPPTypeObject() == TBaseStructure<FTransform>::Get() || InPin->GetCPPTypeObject() == TBaseStructure<FEulerTransform>::Get() || InPin->GetCPPTypeObject() == TBaseStructure<FVector>::Get() || InPin->GetCPPTypeObject() == TBaseStructure<FQuat>::Get() ))
48     Если (const URigVMPin* ParentPin = InPin->GetParentPin())
50       Если (ParentPin->GetCPPTypeObject() == TBaseStructure<FTransform>::Get() || ParentPin->GetCPPTypeObject() == TBaseStructure<FEulerTransform>::Get())
53         Возвращает false
57     Объявляет — ERigControlType ControlType = ERigControlType::EulerTransform;
58     Если (InPin->GetCPPTypeObject() == TBaseStructure<FVector>::Get())
60       Записывает в ControlType значение ERigControlType::Position
62     Иначе
62       Если (InPin->GetCPPTypeObject() == TBaseStructure<FQuat>::Get())
64         Записывает в ControlType значение ERigControlType::Rotator
66     Вызывает InOutTargets.AddUnique({InPin->GetSegmentPath(true), ControlType})
69   Перебор — for(const URigVMPin* SubPin : InPin->GetSubPins())
71     Вызывает AddDirectManipulationTarget_Internal(InOutTargets, SubPin, InScriptStruct)
75 Возвращает false
```

<a id="sym-38168"></a>

## FRigUnit::FindStructPropertyAndTargetMemory

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 78 · function

```
TTuple<const FStructProperty *,uint8 * > FRigUnit::FindStructPropertyAndTargetMemory(TSharedPtr<FStructOnScope> InInstance,const UScriptStruct * InStruct,const FString & InPinPath)
```

AST · строки 78–124

```
81 Объявляет — FString PinPath = InPinPath;
82 Записывает в PinPath значение PinPath.Replace(TEXT("["), TEXT("."))
83 Записывает в PinPath значение PinPath.Replace(TEXT("]"), TEXT("."))
84 Записывает в PinPath значение PinPath.Replace(TEXT(".."), TEXT("."))
85 Вызывает PinPath.TrimCharInline('.', nullptr)
87 Объявляет — FString Left, Right;
88 Если (!PinPath.Split(TEXT("."), &Left, &Right))
90   Записывает в Left значение PinPath
91   Вызывает Right.Reset()
94 Объявляет — const FProperty* Property = InStruct->FindPropertyByName(*Left);
95 Если (Property == nullptr)
97   Возвращает {nullptr, nullptr}
100 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
101 Если (StructProperty == nullptr)
103   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
105     Записывает в StructProperty значение CastField<FStructProperty>(ArrayProperty->Inner)
108     Вызывает check(!Right.IsEmpty())
111 Если (StructProperty == nullptr)
113   Возвращает {nullptr, nullptr}
116 Объявляет — uint8* Memory = Property->ContainerPtrToValuePtr<uint8>(InInstance->GetStructMemory());
117 Если (!Right.IsEmpty())
119   Объявляет — const FRigVMPropertyPath PropertyPath(Property, Right);
120   Записывает в Memory значение PropertyPath.GetData<uint8>(Memory, Property)
123 Возвращает {StructProperty, Memory}
```

<a id="sym-38169"></a>

## FRigUnit::ConfigureDirectManipulationControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 126 · function

```
void FRigUnit::ConfigureDirectManipulationControl(const URigVMUnitNode * InNode,TSharedPtr<FRigDirectManipulationInfo> InInfo,FRigControlSettings & InOutSettings,FRigControlValue & InOutValue) const
```

AST · строки 126–143

```
128 Если (InInfo->Target.ControlType == ERigControlType::Transform)
130   Записывает в InOutSettings.ControlType значение ERigControlType::EulerTransform
131   Записывает в InOutValue значение FRigControlValue::Make<FEulerTransform>(FEulerTransform::Identity)
133 Иначе
133   Если (InInfo->Target.ControlType == ERigControlType::Position)
135     Записывает в InOutSettings.ControlType значение ERigControlType::Position
136     Записывает в InOutValue значение FRigControlValue::Make<FVector>(FVector::ZeroVector)
138   Иначе
138     Если (InInfo->Target.ControlType == ERigControlType::Rotator)
140       Записывает в InOutSettings.ControlType значение ERigControlType::Rotator
141       Записывает в InOutValue значение FRigControlValue::Make<FRotator>(FRotator::ZeroRotator)
```

<a id="sym-38170"></a>

## FRigUnit::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 145 · function

```
bool FRigUnit::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 145–242

```
147 Объявляет — const UScriptStruct* Struct = InNode->GetScriptStruct();
148 Вызывает check(Struct)
149 Вызывает check(InInstance.IsValid() && InInstance->IsValid())
150 Вызывает check(InInstance->GetStruct() == Struct)
152 Если (!InInfo.IsValid())
154   Возвращает false
157 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
158 Если (Hierarchy == nullptr)
160   Возвращает false
164 Если (Struct == FRigVMFunction_MathTransformMakeAbsolute::StaticStruct())
166   Если (InInfo->Target.Name.Equals(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_MathTransformMakeAbsolute, Local), ESearchCase::CaseSensitive))
168     Объявляет — const FRigVMFunction_MathTransformMakeAbsolute* MakeAbsolute = reinterpret_cast<const FRigVMFunction_MathTransformMakeAbsolute*>(InInstance->GetStructMemory());
170     Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, MakeAbsolute->Parent, false)
171     Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, MakeAbsolute->Local, false)
173     Если (!InInfo->bInitialized)
175       Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, MakeAbsolute->Local, true)
177     Возвращает true
180 Иначе
180   Если (Struct == FRigVMFunction_MathVectorMakeAbsolute::StaticStruct())
182     Если (InInfo->Target.Name.Equals(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_MathVectorMakeAbsolute, Global), ESearchCase::CaseSensitive))
184       Объявляет — const FRigVMFunction_MathVectorMakeAbsolute* MakeAbsolute = reinterpret_cast<const FRigVMFunction_MathVectorMakeAbsolute*>(InInstance->GetStructMemory());
186       Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, FTransform(MakeAbsolute->Parent), false)
187       Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(MakeAbsolute->Local), false)
189       Если (!InInfo->bInitialized)
191         Вызывает Hierarchy->SetLocalTransform(InInfo->ControlKey, FTransform(MakeAbsolute->Local), true)
193       Возвращает true
197 Объявляет — TTuple<const FStructProperty*, uint8*> StructPropertyAndTargetMemory = FindStructPropertyAndTargetMemory(InInstance, Struct, InInfo->Target.Name);
200 Объявляет — const FStructProperty* StructProperty = StructPropertyAndTargetMemory.Get<0>();
201 Объявляет — const uint8* Memory = StructPropertyAndTargetMemory.Get<1>();
202 Если (StructProperty == nullptr || Memory == nullptr)
204   Возвращает false
207 Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(InInfo->ControlKey, false);
209 Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
211   Объявляет — const FTransform& Result = *(const FTransform*)Memory;
212   Записывает в Transform значение Result
214 Иначе
214   Если (StructProperty->Struct == TBaseStructure<FEulerTransform>::Get())
216     Объявляет — const FEulerTransform& Result = *(const FEulerTransform*)Memory;
217     Записывает в Transform значение Result.ToFTransform()
219   Иначе
219     Если (StructProperty->Struct == TBaseStructure<FQuat>::Get())
221       Объявляет — const FQuat& Result = *(const FQuat*)Memory;
222       Вызывает Transform.SetRotation(Result)
224     Иначе
224       Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
226         Объявляет — const FVector& Result = *(const FVector*)Memory;
227         Вызывает Transform.SetTranslation(Result)
229       Иначе
231         Возвращает false
234 Вызывает Hierarchy->SetControlOffsetTransform(InInfo->ControlKey, FTransform::Identity, false)
235 Вызывает Hierarchy->SetGlobalTransform(InInfo->ControlKey, Transform, false)
237 Если (!InInfo->bInitialized)
239   Вызывает Hierarchy->SetGlobalTransform(InInfo->ControlKey, Transform, true)
241 Возвращает true
```

<a id="sym-38171"></a>

## FRigUnit::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 244 · function

```
bool FRigUnit::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 244–322

```
246 Объявляет — const UScriptStruct* Struct = InNode->GetScriptStruct();
247 Вызывает check(Struct)
248 Вызывает check(InInstance.IsValid() && InInstance->IsValid())
249 Вызывает check(InInstance->GetStruct() == Struct)
251 Если (!InInfo.IsValid())
253   Возвращает false
256 Объявляет — URigHierarchy* Hierarchy = InContext.Hierarchy;
257 Если (Hierarchy == nullptr)
259   Возвращает false
262 Объявляет — const FTransform Transform = Hierarchy->GetLocalTransform(InInfo->ControlKey, false);
265 Если (Struct == FRigVMFunction_MathTransformMakeAbsolute::StaticStruct())
267   Если (InInfo->Target.Name.Equals(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_MathTransformMakeAbsolute, Local), ESearchCase::CaseSensitive))
269     Объявляет — FRigVMFunction_MathTransformMakeAbsolute* MakeAbsolute = reinterpret_cast<FRigVMFunction_MathTransformMakeAbsolute*>(InInstance->GetStructMemory());
271     Записывает в MakeAbsolute->Local значение Transform
272     Возвращает true
275 Если (Struct == FRigVMFunction_MathVectorMakeAbsolute::StaticStruct())
277   Если (InInfo->Target.Name.Equals(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_MathVectorMakeAbsolute, Local), ESearchCase::CaseSensitive))
279     Объявляет — FRigVMFunction_MathVectorMakeAbsolute* MakeAbsolute = reinterpret_cast<FRigVMFunction_MathVectorMakeAbsolute*>(InInstance->GetStructMemory());
281     Записывает в MakeAbsolute->Local значение Transform.GetTranslation()
282     Возвращает true
286 Объявляет — TTuple<const FStructProperty*, uint8*> StructPropertyAndTargetMemory = FindStructPropertyAndTargetMemory(InInstance, Struct, InInfo->Target.Name);
289 Объявляет — const FStructProperty* StructProperty = StructPropertyAndTargetMemory.Get<0>();
290 Объявляет — uint8* Memory = StructPropertyAndTargetMemory.Get<1>();
291 Если (StructProperty == nullptr || Memory == nullptr)
293   Возвращает false
296 Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
298   Объявляет — FTransform& Result = *(FTransform*)Memory;
299   Записывает в Result значение Transform
301 Иначе
301   Если (StructProperty->Struct == TBaseStructure<FEulerTransform>::Get())
303     Объявляет — FEulerTransform& Result = *(FEulerTransform*)Memory;
304     Записывает в Result значение FEulerTransform(Transform)
306   Иначе
306     Если (StructProperty->Struct == TBaseStructure<FQuat>::Get())
308       Объявляет — FQuat& Result = *(FQuat*)Memory;
309       Записывает в Result значение Transform.GetRotation()
311     Иначе
311       Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
313         Объявляет — FVector& Result = *(FVector*)Memory;
314         Записывает в Result значение Transform.GetTranslation()
316       Иначе
318         Возвращает false
321 Возвращает true
```

<a id="sym-38172"></a>

## FRigUnit::GetPinsForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 324 · function

```
TArray<const URigVMPin * > FRigUnit::GetPinsForDirectManipulation(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

AST · строки 324–333

```
327 Объявляет — TArray<const URigVMPin*> Pins;
328 Если (const URigVMPin* Pin = InNode->FindPin(InTarget.Name))
330   Вызывает Pins.Add(Pin)
332 Возвращает Pins
```

<a id="sym-38173"></a>

## FRigUnit::PerformDebugDrawingForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnit.cpp, строка 335 · function

```
void FRigUnit::PerformDebugDrawingForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo) const
```

AST · строки 335–353

```
337 Объявляет — FRigVMDrawInterface* DrawInterface = InContext.GetDrawInterface();
338 Если (DrawInterface == nullptr)
340   Завершает вызов без значения
343 Если (FRigControlElement* Control = InContext.Hierarchy->Find<FRigControlElement>(InInfo->ControlKey))
345   Объявляет — const FTransform Transform = InContext.Hierarchy->GetLocalTransform(InInfo->ControlKey, false);
346   Объявляет — const FVector Location = Transform.GetTranslation();
347   Если (!Location.IsNearlyZero())
349     Объявляет — const FTransform OffsetTransform = InContext.Hierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentGlobal);
350     Вызывает DrawInterface->DrawLine(OffsetTransform, FVector::ZeroVector, Location, FLinearColor::Green)
```

<a id="sym-38174"></a>

## FControlRigExecuteContext::IsRunningAConstructionEvent

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 10 · function

```
bool FControlRigExecuteContext::IsRunningAConstructionEvent() const
```

AST · строки 10–14

```
12 Возвращает GetEventName() == FRigUnit_PrepareForExecution::EventName || GetEventName() == FRigUnit_PostPrepareForExecution::EventName
```

<a id="sym-38175"></a>

## FControlRigExecuteContext::GetElementModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 16 · function

```
const FString & FControlRigExecuteContext::GetElementModulePrefix(ERigMetaDataNameSpace InNameSpaceType) const
```

Границы Ctags · строки 16–73

```
18 Если (IsRigModule())
22   Выбор ветви — switch(InNameSpaceType)
24     Ветка ERigMetaDataNameSpace::Self
26       Возвращает GetRigModulePrefix()
28     Ветка ERigMetaDataNameSpace::Parent
30       Возвращает GetRigParentModulePrefix()
32     Ветка ERigMetaDataNameSpace::Root
34       Возвращает GetRigRootModulePrefix()
36     Ветка default
38       Выходит из ближайшего цикла или switch — break;
42 Иначе
46   Выбор ветви — switch(InNameSpaceType)
48     Ветка ERigMetaDataNameSpace::Self
52       Выходит из ближайшего цикла или switch — break;
54     Ветка ERigMetaDataNameSpace::Parent
56       Объявляет — static const FString ParentNameSpace = TEXT("Parent/");
57       Возвращает ParentNameSpace
59     Ветка ERigMetaDataNameSpace::Root
61       Объявляет — static const FString RootNameSpace = TEXT("Root/");
62       Возвращает RootNameSpace
64     Ветка default
66       Выходит из ближайшего цикла или switch — break;
71 Объявляет — static const FString EmptyPrefix;
72 Возвращает EmptyPrefix
```

<a id="sym-38176"></a>

## FControlRigExecuteContext::GetRigModuleInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 75 · function

```
const FRigModuleInstance * FControlRigExecuteContext::GetRigModuleInstance(ERigMetaDataNameSpace InNameSpaceType) const
```

AST · строки 75–102

```
77 Если (RigModuleInstance)
79   Выбор ветви — switch(InNameSpaceType)
81     Ветка ERigMetaDataNameSpace::Self
83       Возвращает RigModuleInstance
85     Ветка ERigMetaDataNameSpace::Parent
87       Возвращает RigModuleInstance->GetParentModule()
89     Ветка ERigMetaDataNameSpace::Root
91       Возвращает RigModuleInstance->GetRootModule()
93     Ветка ERigMetaDataNameSpace::None
94     Ветка default
96       Выходит из ближайшего цикла или switch — break;
101 Возвращает nullptr
```

<a id="sym-38177"></a>

## FControlRigExecuteContext::AdaptMetadataName

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 104 · function

```
FName FControlRigExecuteContext::AdaptMetadataName(ERigMetaDataNameSpace InNameSpaceType,const FName & InMetadataName) const
```

AST · строки 104–164

```
107 Объявляет — const bool bUseNameSpace = InNameSpaceType != ERigMetaDataNameSpace::None;
108 Если (bUseNameSpace && !InMetadataName.IsNone())
114   Объявляет — const FString MetadataNameString = InMetadataName.ToString();
115   Объявляет — int32 Index = INDEX_NONE;
116   Если (MetadataNameString.FindChar(FRigHierarchyModulePath::ModuleNameSuffixChar, Index))
118     Возвращает InMetadataName
121   Если (IsRigModule())
125     Выбор ветви — switch(InNameSpaceType)
127       Ветка ERigMetaDataNameSpace::Self
128       Ветка ERigMetaDataNameSpace::Parent
129       Ветка ERigMetaDataNameSpace::Root
131         Возвращает *(GetElementModulePrefix(InNameSpaceType) + MetadataNameString)
133       Ветка default
135         Выходит из ближайшего цикла или switch — break;
139   Иначе
143     Выбор ветви — switch(InNameSpaceType)
145       Ветка ERigMetaDataNameSpace::Self
149         Выходит из ближайшего цикла или switch — break;
151       Ветка ERigMetaDataNameSpace::Parent
152       Ветка ERigMetaDataNameSpace::Root
154         Возвращает *(GetElementModulePrefix(InNameSpaceType) + MetadataNameString)
156       Ветка default
158         Выходит из ближайшего цикла или switch — break;
163 Возвращает InMetadataName
```

<a id="sym-38178"></a>

## FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 166 · function

```
FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard(FControlRigExecuteContext & InContext,const UControlRig * InControlRig)
```

AST · строки 166–191

```
167 Инициализирует — : Context(InContext) , PreviousRigModulePrefix(InContext.RigModulePrefix) , PreviousRigParentModulePrefix(InContext.RigParentModulePrefix) , PreviousRigRootModulePrefix(InContext.RigRootModulePrefix) , PreviousRigModulePrefixHash(InContext.RigModulePrefixHash)
173 Записывает в Context.RigModulePrefix значение InControlRig->GetRigModulePrefix()
174 Записывает в Context.RigParentModulePrefix значение Context.RigModulePrefix
175 Записывает в Context.RigRootModulePrefix значение Context.RigModulePrefix
176 Если (UModularRig* ModularRig = Cast<UModularRig>(InControlRig->GetParentRig()))
178   Если (const FRigModuleInstance* Module = ModularRig->FindModule(InControlRig->GetFName()))
180     Если (const FRigModuleInstance* ParentModule = Module->GetParentModule())
182       Записывает в Context.RigParentModulePrefix значение ParentModule->GetModulePrefix()
184     Если (const FRigModuleInstance* RootModule = Module->GetRootModule())
186       Записывает в Context.RigRootModulePrefix значение RootModule->GetModulePrefix()
190 Записывает в Context.RigModulePrefixHash значение GetTypeHash(Context.RigModulePrefix)
```

<a id="sym-38179"></a>

## FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 193 · function

```
FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard(FControlRigExecuteContext & InContext,const FString & InNewModulePrefix,const FString & InNewParentModulePrefix,const FString & InNewRootModulePrefix)
```

AST · строки 193–204

```
194 Инициализирует — : Context(InContext) , PreviousRigModulePrefix(InContext.RigModulePrefix) , PreviousRigParentModulePrefix(InContext.RigParentModulePrefix) , PreviousRigRootModulePrefix(InContext.RigRootModulePrefix) , PreviousRigModulePrefixHash(InContext.RigModulePrefixHash)
200 Записывает в Context.RigModulePrefix значение InNewModulePrefix
201 Записывает в Context.RigParentModulePrefix значение InNewParentModulePrefix
202 Записывает в Context.RigRootModulePrefix значение InNewRootModulePrefix
203 Записывает в Context.RigModulePrefixHash значение GetTypeHash(Context.RigModulePrefix)
```

<a id="sym-38180"></a>

## FControlRigExecuteContextRigModuleGuard::~FControlRigExecuteContextRigModuleGuard

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/RigUnitContext.cpp, строка 206 · function

```
FControlRigExecuteContextRigModuleGuard::~FControlRigExecuteContextRigModuleGuard()
```

AST · строки 206–212

```
208 Записывает в Context.RigModulePrefix значение PreviousRigModulePrefix
209 Записывает в Context.RigParentModulePrefix значение PreviousRigParentModulePrefix
210 Записывает в Context.RigRootModulePrefix значение PreviousRigRootModulePrefix
211 Записывает в Context.RigModulePrefixHash значение PreviousRigModulePrefixHash
```

<a id="sym-38181"></a>

## FRigUnit_PointSimulation_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_PointSimulation.cpp, строка 8 · function

```
FRigUnit_PointSimulation_Execute()
```

Передаёт управление DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT без аргументов. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 8–11

```
10 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
```

<a id="sym-38182"></a>

## FRigUnit_PointSimulation::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_PointSimulation.cpp, строка 13 · function

```
FRigVMStructUpgradeInfo FRigUnit_PointSimulation::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–17

```
16 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38183"></a>

## FRigUnit_SpringInterp_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 16 · function

```
FRigUnit_SpringInterp_Execute()
```

AST с фрагментами · строки 16–31

```
18 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
21 Объявляет — float RemainingTime = FMath::Min(ExecuteContext.GetDeltaTime(), RigUnitSpringInterpConstants::MaxTimeStep);
23 Записывает в Result значение Current
24 Цикл с условием — while (RemainingTime >= RigUnitSpringInterpConstants::FixedTimeStep)
26   Записывает в Result значение UKismetMathLibrary::FloatSpringInterp(Result, Target, SpringState, Stiffness, CriticalDamping, RigUnitSpringInterpConstants::FixedTimeStep, Mass)
27   Обновляет RemainingTime операцией -= с RigUnitSpringInterpConstants::FixedTimeStep
30 Записывает в Result значение UKismetMathLibrary::FloatSpringInterp(Result, Target, SpringState, Stiffness, CriticalDamping, RemainingTime, Mass)
```

<a id="sym-38184"></a>

## FRigUnit_SpringInterp::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 33 · function

```
FRigVMStructUpgradeInfo FRigUnit_SpringInterp::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38185"></a>

## FRigUnit_SpringInterpVector_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 39 · function

```
FRigUnit_SpringInterpVector_Execute()
```

AST с фрагментами · строки 39–54

```
41 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
44 Объявляет — float RemainingTime = FMath::Min(ExecuteContext.GetDeltaTime(), RigUnitSpringInterpConstants::MaxTimeStep);
46 Записывает в Result значение Current
47 Цикл с условием — while (RemainingTime >= RigUnitSpringInterpConstants::FixedTimeStep)
49   Записывает в Result значение UKismetMathLibrary::VectorSpringInterp(Result, Target, SpringState, Stiffness, CriticalDamping, RigUnitSpringInterpConstants::FixedTimeStep, Mass)
50   Обновляет RemainingTime операцией -= с RigUnitSpringInterpConstants::FixedTimeStep
53 Записывает в Result значение UKismetMathLibrary::VectorSpringInterp(Result, Target, SpringState, Stiffness, CriticalDamping, RemainingTime, Mass)
```

<a id="sym-38186"></a>

## FRigUnit_SpringInterpVector::GetUpgradeInfo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 56 · function

```
FRigVMStructUpgradeInfo FRigUnit_SpringInterpVector::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–60

```
59 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-38187"></a>

## FRigUnit_SpringInterpV2_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 62 · function

```
FRigUnit_SpringInterpV2_Execute()
```

AST с фрагментами · строки 62–85

```
64 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
67 Объявляет — float AngularFrequency = Strength * 2.0f * PI;
68 Объявляет — float Stiffness = AngularFrequency * AngularFrequency;
69 Объявляет — float AdjustedTarget = Target;
70 Если (!FMath::IsNearlyZero(Stiffness))
72   Обновляет AdjustedTarget операцией += с Force / (Stiffness * RigUnitSpringInterpConstants::Mass)
74 Иначе
76   Обновляет SpringState.Velocity операцией += с Force * (ExecuteContext.GetDeltaTime() / RigUnitSpringInterpConstants::Mass)
78 Записывает в SimulatedResult значение UKismetMathLibrary::FloatSpringInterp( bUseCurrentInput ? Current : SimulatedResult, AdjustedTarget, SpringState, Stiffness, CriticalDamping, ExecuteContext.GetDeltaTime(), RigUnitSpringInterpConstants::Mass, TargetVelocityAmount, false, 0.0f, 0.0f, !bUseCurrentInput || bInitializeFromTarget)
83 Записывает в Result значение SimulatedResult
84 Записывает в Velocity значение SpringState.Velocity
```

<a id="sym-38188"></a>

## FRigUnit_SpringInterpVectorV2_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 87 · function

```
FRigUnit_SpringInterpVectorV2_Execute()
```

AST с фрагментами · строки 87–108

```
89 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
92 Объявляет — float AngularFrequency = Strength * 2.0f * PI;
93 Объявляет — float Stiffness = AngularFrequency * AngularFrequency;
94 Объявляет — FVector AdjustedTarget = Target;
95 Если (!FMath::IsNearlyZero(Stiffness))
97   Обновляет AdjustedTarget операцией += с Force / (Stiffness * RigUnitSpringInterpConstants::Mass)
99 Иначе
101   Обновляет SpringState.Velocity операцией += с Force * (ExecuteContext.GetDeltaTime() / RigUnitSpringInterpConstants::Mass)
103 Записывает в SimulatedResult значение UKismetMathLibrary::VectorSpringInterp( bUseCurrentInput ? Current : SimulatedResult, AdjustedTarget, SpringState, Stiffness, CriticalDamping, ExecuteContext.GetDeltaTime(), RigUnitSpringInterpConstants::Mass, TargetVelocityAmount, false, FVector(), FVector(), !bUseCurrentInput || bInitializeFromTarget)
107 Записывает в Result значение SimulatedResult
```

<a id="sym-38189"></a>

## FRigUnit_SpringInterpQuaternionV2_Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/Units/Simulation/RigUnit_SpringInterp.cpp, строка 110 · function

```
FRigUnit_SpringInterpQuaternionV2_Execute()
```

AST с фрагментами · строки 110–124

```
112 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
115 Объявляет — float AngularFrequency = Strength * 2.0f * PI;
116 Объявляет — float Stiffness = AngularFrequency * AngularFrequency;
117 Обновляет SpringState.AngularVelocity операцией += с Torque * (ExecuteContext.GetDeltaTime() / RigUnitSpringInterpConstants::Mass)
118 Записывает в SimulatedResult значение UKismetMathLibrary::QuaternionSpringInterp( bUseCurrentInput ? Current : SimulatedResult, Target, SpringState, Stiffness, CriticalDamping, ExecuteContext.GetDeltaTime(), RigUnitSpringInterpConstants::Mass, TargetVelocityAmount, !bUseCurrentInput || bInitializeFromTarget)
122 Записывает в Result значение SimulatedResult
123 Записывает в AngularVelocity значение SpringState.AngularVelocity
```

<a id="sym-38190"></a>

## UControlRigNumericalValidationPass::UControlRigNumericalValidationPass

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.cpp, строка 11 · function

```
UControlRigNumericalValidationPass::UControlRigNumericalValidationPass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjectInitializer) , bCheckControls(true) , bCheckBones(true) , bCheckCurves(true) , TranslationPrecision(0.01f) , RotationPrecision(0.01f) , ScalePrecision(0.001f) , CurvePrecision(0.01f)
20 Пустое тело функции.
```

<a id="sym-38191"></a>

## UControlRigNumericalValidationPass::OnSubjectChanged

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.cpp, строка 23 · function

```
void UControlRigNumericalValidationPass::OnSubjectChanged(UControlRig * InControlRig,FControlRigValidationContext * InContext)
```

AST · строки 23–37

```
25 Вызывает Pose.Reset()
27 Объявляет — TArray<FName> EventNames = InControlRig->GetEventQueue();
28 Если (EventNames.Num() == 2)
30   Записывает в EventNameA значение EventNames[0]
31   Записывает в EventNameB значение EventNames[1]
33 Иначе
35   Записывает в EventNameA значение EventNameB = NAME_None
```

<a id="sym-38192"></a>

## UControlRigNumericalValidationPass::OnInitialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.cpp, строка 39 · function

```
void UControlRigNumericalValidationPass::OnInitialize(UControlRig * InControlRig,FControlRigValidationContext * InContext)
```

Передаёт управление OnSubjectChanged с аргументами InControlRig, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает OnSubjectChanged(InControlRig, InContext)
```

<a id="sym-38193"></a>

## UControlRigNumericalValidationPass::OnEvent

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.cpp, строка 44 · function

```
void UControlRigNumericalValidationPass::OnEvent(UControlRig * InControlRig,const FName & InEventName,FControlRigValidationContext * InContext)
```

AST · строки 44–169

```
46 Если (InEventName == EventNameA)
48   Записывает в Pose значение InControlRig->GetHierarchy()->GetPose()
50 Иначе
50   Если (InEventName == EventNameB)
52     Перебор — for(FRigPoseElement& PoseElement : Pose)
54       Если (!PoseElement.Index.UpdateCache(InControlRig->GetHierarchy()))
56         Переходит к следующей итерации — continue;
59       Объявляет — FRigElementKey Key = PoseElement.Index.GetKey();
60       Объявляет — int32 ElementIndex = PoseElement.Index.GetIndex();
62       Если (Key.Type == ERigElementType::Control)
64         Если (!bCheckControls)
66           Переходит к следующей итерации — continue;
69       Иначе
69         Если (Key.Type == ERigElementType::Bone)
71           Если (!bCheckBones)
73             Переходит к следующей итерации — continue;
76         Иначе
76           Если (Key.Type != ERigElementType::Curve)
78             Переходит к следующей итерации — continue;
81       Если (Key.Type == ERigElementType::Curve)
83         Объявляет — float A = PoseElement.CurveValue;
84         Объявляет — float B = InControlRig->GetHierarchy()->GetCurveValue(ElementIndex);
86         Если (FMath::Abs(A - B) > CurvePrecision + SMALL_NUMBER)
88           Объявляет — FString EventNameADisplayString = InContext->GetDisplayNameForEvent(EventNameA);
89           Объявляет — FString EventNameBDisplayString = InContext->GetDisplayNameForEvent(EventNameB);
90           Объявляет — FString Message = FString::Printf(TEXT("Values don't match between %s and %s."), *EventNameADisplayString, *EventNameBDisplayString);
91           Вызывает InContext->Report(EMessageSeverity::Warning, Key, Message)
93         Переходит к следующей итерации — continue;
96       Объявляет — FTransform A = PoseElement.GlobalTransform;
97       Объявляет — FTransform B = InControlRig->GetHierarchy()->GetGlobalTransform(PoseElement.Index);
99       Объявляет — FQuat RotA = A.GetRotation().GetNormalized();
100       Объявляет — FQuat RotB = B.GetRotation().GetNormalized();
102       Объявляет — bool bPosesMatch = true;
103       Если (FMath::Abs(A.GetLocation().X - B.GetLocation().X) > TranslationPrecision + SMALL_NUMBER)
105         Записывает в bPosesMatch значение false
107       Если (FMath::Abs(A.GetLocation().Y - B.GetLocation().Y) > TranslationPrecision + SMALL_NUMBER)
109         Записывает в bPosesMatch значение false
111       Если (FMath::Abs(A.GetLocation().Z - B.GetLocation().Z) > TranslationPrecision + SMALL_NUMBER)
113         Записывает в bPosesMatch значение false
115       Если (FMath::Abs(RotA.GetAngle() - RotB.GetAngle()) > RotationPrecision + SMALL_NUMBER)
117         Записывает в bPosesMatch значение false
119       Если (FMath::Abs(RotA.GetAngle()) > SMALL_NUMBER || FMath::Abs(RotB.GetAngle()) > SMALL_NUMBER)
121         Если (FMath::Abs(RotA.GetRotationAxis().X - RotB.GetRotationAxis().X) > RotationPrecision + SMALL_NUMBER)
123           Записывает в bPosesMatch значение false
125         Если (FMath::Abs(RotA.GetRotationAxis().Y - RotB.GetRotationAxis().Y) > RotationPrecision + SMALL_NUMBER)
127           Записывает в bPosesMatch значение false
129         Если (FMath::Abs(RotA.GetRotationAxis().Z - RotB.GetRotationAxis().Z) > RotationPrecision + SMALL_NUMBER)
131           Записывает в bPosesMatch значение false
134       Если (FMath::Abs(A.GetScale3D().X - B.GetScale3D().X) > TranslationPrecision + SMALL_NUMBER)
136         Записывает в bPosesMatch значение false
138       Если (FMath::Abs(A.GetScale3D().Y - B.GetScale3D().Y) > TranslationPrecision + SMALL_NUMBER)
140         Записывает в bPosesMatch значение false
142       Если (FMath::Abs(A.GetScale3D().Z - B.GetScale3D().Z) > TranslationPrecision + SMALL_NUMBER)
144         Записывает в bPosesMatch значение false
147       Если (!bPosesMatch)
149         Объявляет — FString EventNameADisplayString = InContext->GetDisplayNameForEvent(EventNameA);
150         Объявляет — FString EventNameBDisplayString = InContext->GetDisplayNameForEvent(EventNameB);
151         Объявляет — FString Message = FString::Printf(TEXT("Poses don't match between %s and %s."), *EventNameADisplayString, *EventNameBDisplayString);
152         Вызывает InContext->Report(EMessageSeverity::Warning, Key, Message)
154         Если (InControlRig->GetHierarchy()->IsSelected(Key))
156           Если (FRigVMDrawInterface* DrawInterface = InContext->GetDrawInterface())
158             Вызывает DrawInterface->DrawAxes(FTransform::Identity, A, 50.f)
159             Вызывает DrawInterface->DrawAxes(FTransform::Identity, B, 50.f)
165   Иначе
167     Вызывает InContext->Report(EMessageSeverity::Info, TEXT("Numerical validation only works when running 'Backwards and Forwards'"))
```

<a id="sym-38194"></a>

## UControlRigNumericalValidationPass::OnSubjectChanged

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.h, строка 20 · prototype

```
UE_API void UControlRigNumericalValidationPass::OnSubjectChanged(UControlRig * InControlRig,FControlRigValidationContext * InContext)
```

[Разбор связанной реализации](symbols-0039.md#sym-38191)

Комментарий исходника

```
UControlRigValidationPass interface
```

<a id="sym-38195"></a>

## UControlRigNumericalValidationPass::OnInitialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.h, строка 21 · prototype

```
UE_API void UControlRigNumericalValidationPass::OnInitialize(UControlRig * InControlRig,FControlRigValidationContext * InContext)
```

[Разбор связанной реализации](symbols-0039.md#sym-38192)

<a id="sym-38196"></a>

## UControlRigNumericalValidationPass::OnEvent

Plugins/Animation/ControlRig/Source/ControlRig/Private/Validation/ControlRigNumericalValidationPass.h, строка 22 · prototype

```
UE_API void UControlRigNumericalValidationPass::OnEvent(UControlRig * InControlRig,const FName & InEventName,FControlRigValidationContext * InContext)
```

[Разбор связанной реализации](symbols-0039.md#sym-38193)

<a id="sym-38197"></a>

## FAnimNode_ControlRig::FAnimNode_ControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 27 · prototype

```
UE_API FAnimNode_ControlRig::FAnimNode_ControlRig()
```

[Разбор связанной реализации](symbols-0035.md#sym-34629)

<a id="sym-38198"></a>

## FAnimNode_ControlRig::~FAnimNode_ControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 28 · prototype

```
UE_API FAnimNode_ControlRig::~FAnimNode_ControlRig()
```

[Разбор связанной реализации](symbols-0035.md#sym-34630)

<a id="sym-38199"></a>

## FAnimNode_ControlRig::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 30 · function

```
UControlRig * FAnimNode_ControlRig::GetControlRig() const
```

AST · строки 30–30

```
30 Возвращает ControlRig
```

<a id="sym-38200"></a>

## FAnimNode_ControlRig::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 33 · function

```
TSubclassOf<UControlRig> FAnimNode_ControlRig::GetControlRigClass() const
```

Возвращает результат ControlRigAssetReference.GetBlueprintClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает ControlRigAssetReference.GetBlueprintClass()
```

<a id="sym-38201"></a>

## FAnimNode_ControlRig::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 34 · function

```
FControlRigAssetStrongReference FAnimNode_ControlRig::GetControlRigAssetReference() const
```

AST · строки 34–34

```
34 Возвращает ControlRigAssetReference
```

<a id="sym-38202"></a>

## FAnimNode_ControlRig::OnInitializeAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 37 · prototype

```
UE_API void FAnimNode_ControlRig::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0035.md#sym-34632)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-38203"></a>

## FAnimNode_ControlRig::Initialize_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 38 · prototype

```
UE_API void FAnimNode_ControlRig::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34635)

<a id="sym-38204"></a>

## FAnimNode_ControlRig::GatherDebugData

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 39 · prototype

```
UE_API void FAnimNode_ControlRig::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34633)

<a id="sym-38205"></a>

## FAnimNode_ControlRig::Update_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 40 · prototype

```
UE_API void FAnimNode_ControlRig::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34634)

<a id="sym-38206"></a>

## FAnimNode_ControlRig::CacheBones_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 41 · prototype

```
UE_API void FAnimNode_ControlRig::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34636)

<a id="sym-38207"></a>

## FAnimNode_ControlRig::Evaluate_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 42 · prototype

```
UE_API void FAnimNode_ControlRig::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34637)

<a id="sym-38208"></a>

## FAnimNode_ControlRig::GetLODThreshold

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 43 · function

```
int32 FAnimNode_ControlRig::GetLODThreshold() const
```

AST · строки 43–43

```
43 Возвращает LODThreshold
```

<a id="sym-38209"></a>

## FAnimNode_ControlRig::InitializeProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 48 · prototype

```
UE_API void FAnimNode_ControlRig::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34647)

<a id="sym-38210"></a>

## FAnimNode_ControlRig::InitializeProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 49 · prototype

```
UE_API void FAnimNode_ControlRig::InitializeProperties(const UObject * InSourceInstance,FControlRigAssetStrongReference InTargetReference)
```

[Разбор связанной реализации](symbols-0035.md#sym-34648)

<a id="sym-38211"></a>

## FAnimNode_ControlRig::PropagateInputProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 50 · prototype

```
UE_API void FAnimNode_ControlRig::PropagateInputProperties(const UObject * InSourceInstance)
```

[Разбор связанной реализации](symbols-0035.md#sym-34649)

<a id="sym-38212"></a>

## FAnimNode_ControlRig::SetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 51 · prototype

```
UE_API void FAnimNode_ControlRig::SetControlRigClass(TSubclassOf<UControlRig> InControlRigClass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34643)

<a id="sym-38213"></a>

## FAnimNode_ControlRig::HandleOnInitialized_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 54 · prototype

```
UE_API void FAnimNode_ControlRig::HandleOnInitialized_AnyThread(URigVMHost *,const FName &)
```

[Разбор связанной реализации](symbols-0035.md#sym-34631)

<a id="sym-38214"></a>

## FAnimNode_ControlRig::HandleObjectsReinstanced_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 56 · prototype

```
UE_API void FAnimNode_ControlRig::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0035.md#sym-34650)

<a id="sym-38215"></a>

## FAnimNode_ControlRig::GetTargetClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 132 · prototype

```
UE_API UClass * FAnimNode_ControlRig::GetTargetClass() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34639)

<a id="sym-38216"></a>

## FAnimNode_ControlRig::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 133 · prototype

```
UE_API FControlRigAssetStrongReference FAnimNode_ControlRig::GetTargetAssetReference() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34640)

<a id="sym-38217"></a>

## FAnimNode_ControlRig::UpdateInput

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 134 · prototype

```
UE_API void FAnimNode_ControlRig::UpdateInput(UControlRig * InControlRig,FPoseContext & InOutput)
```

[Разбор связанной реализации](symbols-0035.md#sym-34641)

<a id="sym-38218"></a>

## FAnimNode_ControlRig::UpdateOutput

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 135 · prototype

```
UE_API void FAnimNode_ControlRig::UpdateOutput(UControlRig * InControlRig,FPoseContext & InOutput)
```

[Разбор связанной реализации](symbols-0035.md#sym-34642)

<a id="sym-38219"></a>

## FAnimNode_ControlRig::UpdateControlRigIfNeeded

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 137 · prototype

```
UE_API bool FAnimNode_ControlRig::UpdateControlRigIfNeeded(const UAnimInstance * InAnimInstance,const FBoneContainer & InRequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34644)

<a id="sym-38220"></a>

## FAnimNode_ControlRig::PostSerialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig.h, строка 143 · prototype

```
UE_API void FAnimNode_ControlRig::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34638)

<a id="sym-38221"></a>

## FControlRigAnimNodeEventName::FControlRigAnimNodeEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 29 · function

```
FControlRigAnimNodeEventName::FControlRigAnimNodeEventName()
```

AST · строки 29–31

```
30 Инициализирует — : EventName(NAME_None)
31 Пустое тело функции.
```

<a id="sym-38222"></a>

## FAnimNode_ControlRigBase::FAnimNode_ControlRigBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 46 · prototype

```
UE_API FAnimNode_ControlRigBase::FAnimNode_ControlRigBase()
```

[Разбор связанной реализации](symbols-0035.md#sym-34651)

<a id="sym-38223"></a>

## FAnimNode_ControlRigBase::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 49 · prototype

```
UControlRig * FAnimNode_ControlRigBase::GetControlRig() const
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-38224"></a>

## FAnimNode_ControlRigBase::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 52 · prototype

```
TSubclassOf<UControlRig> FAnimNode_ControlRigBase::GetControlRigClass() const
```

Явное объявление · строки 52–52

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-38225"></a>

## FAnimNode_ControlRigBase::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 53 · prototype

```
FControlRigAssetStrongReference FAnimNode_ControlRigBase::GetControlRigAssetReference() const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-38226"></a>

## FAnimNode_ControlRigBase::OnInitializeAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 56 · prototype

```
UE_API void FAnimNode_ControlRigBase::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0035.md#sym-34652)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-38227"></a>

## FAnimNode_ControlRigBase::NeedsOnInitializeAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 57 · function

```
bool FAnimNode_ControlRigBase::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-38228"></a>

## FAnimNode_ControlRigBase::Initialize_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 58 · prototype

```
UE_API void FAnimNode_ControlRigBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34653)

<a id="sym-38229"></a>

## FAnimNode_ControlRigBase::GatherDebugData

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 59 · prototype

```
UE_API void FAnimNode_ControlRigBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34654)

<a id="sym-38230"></a>

## FAnimNode_ControlRigBase::Update_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 60 · prototype

```
UE_API void FAnimNode_ControlRigBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34655)

<a id="sym-38231"></a>

## FAnimNode_ControlRigBase::Evaluate_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 61 · prototype

```
UE_API void FAnimNode_ControlRigBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34659)

<a id="sym-38232"></a>

## FAnimNode_ControlRigBase::CacheBones_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 62 · prototype

```
UE_API void FAnimNode_ControlRigBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34666)

<a id="sym-38233"></a>

## FAnimNode_ControlRigBase::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 141 · prototype

```
UE_API bool FAnimNode_ControlRigBase::CanExecute()
```

[Разбор связанной реализации](symbols-0035.md#sym-34656)

<a id="sym-38234"></a>

## FAnimNode_ControlRigBase::UpdateInput

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 144 · prototype

```
UE_API void FAnimNode_ControlRigBase::UpdateInput(UControlRig * ControlRig,FPoseContext & InOutput)
```

[Разбор связанной реализации](symbols-0035.md#sym-34657)

Комментарий исходника

```
update input/output to control rig
```

<a id="sym-38235"></a>

## FAnimNode_ControlRigBase::UpdateOutput

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 145 · prototype

```
UE_API void FAnimNode_ControlRigBase::UpdateOutput(UControlRig * ControlRig,FPoseContext & InOutput)
```

[Разбор связанной реализации](symbols-0035.md#sym-34658)

<a id="sym-38236"></a>

## FAnimNode_ControlRigBase::GetTargetClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 147 · prototype

```
UE_API UClass * FAnimNode_ControlRigBase::GetTargetClass() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34667)

<a id="sym-38237"></a>

## FAnimNode_ControlRigBase::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 148 · prototype

```
UE_API FControlRigAssetStrongReference FAnimNode_ControlRigBase::GetTargetAssetReference() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34668)

<a id="sym-38238"></a>

## FAnimNode_ControlRigBase::ExecuteControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 151 · prototype

```
UE_API void FAnimNode_ControlRigBase::ExecuteControlRig(FPoseContext & InOutput)
```

[Разбор связанной реализации](symbols-0035.md#sym-34660)

Комментарий исходника

```
execute control rig on the input pose and outputs the result
```

<a id="sym-38239"></a>

## FAnimNode_ControlRigBase::ExecuteConstructionIfNeeded

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 152 · prototype

```
UE_API void FAnimNode_ControlRigBase::ExecuteConstructionIfNeeded()
```

[Разбор связанной реализации](symbols-0035.md#sym-34662)

<a id="sym-38240"></a>

## FAnimNode_ControlRigBase::QueueControlRigDrawInstructions

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 154 · prototype

```
UE_API void FAnimNode_ControlRigBase::QueueControlRigDrawInstructions(UControlRig * ControlRig,FAnimInstanceProxy * Proxy) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34669)

<a id="sym-38241"></a>

## FAnimNode_ControlRigBase::GetAssetUserData

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 156 · function

```
TArray<TObjectPtr<UAssetUserData>> FAnimNode_ControlRigBase::GetAssetUserData() const
```

AST · строки 156–156

```
156 Возвращает AssetUserData
```

<a id="sym-38242"></a>

## FAnimNode_ControlRigBase::UpdateGetAssetUserDataDelegate

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRigBase.h, строка 157 · prototype

```
UE_API void FAnimNode_ControlRigBase::UpdateGetAssetUserDataDelegate(UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34670)

<a id="sym-38243"></a>

## FAnimNode_ControlRig_ExternalSource::FAnimNode_ControlRig_ExternalSource

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_ExternalSource.h, строка 18 · prototype

```
UE_API FAnimNode_ControlRig_ExternalSource::FAnimNode_ControlRig_ExternalSource()
```

[Разбор связанной реализации](symbols-0035.md#sym-34672)

<a id="sym-38244"></a>

## FAnimNode_ControlRig_ExternalSource::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_ExternalSource.h, строка 20 · prototype

```
UE_API void FAnimNode_ControlRig_ExternalSource::SetControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0035.md#sym-34673)

<a id="sym-38245"></a>

## FAnimNode_ControlRig_ExternalSource::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_ExternalSource.h, строка 21 · prototype

```
UE_API UControlRig * FAnimNode_ControlRig_ExternalSource::GetControlRig() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34674)

<a id="sym-38246"></a>

## FAnimNode_ControlRig_ExternalSource::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_ExternalSource.h, строка 23 · prototype

```
UE_API TSubclassOf<UControlRig> FAnimNode_ControlRig_ExternalSource::GetControlRigClass() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34675)

<a id="sym-38247"></a>

## FAnimNode_ControlRig_ExternalSource::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_ExternalSource.h, строка 24 · prototype

```
UE_API FControlRigAssetStrongReference FAnimNode_ControlRig_ExternalSource::GetControlRigAssetReference() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34676)

<a id="sym-38248"></a>

## FAnimNode_ControlRig_ExternalSource::Initialize_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_ExternalSource.h, строка 25 · prototype

```
UE_API void FAnimNode_ControlRig_ExternalSource::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34677)

<a id="sym-38249"></a>

## UAnimNodeControlRigLibrary::ConvertToControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_Library.h, строка 30 · prototype

```
FControlRigReference UAnimNodeControlRigLibrary::ConvertToControlRig(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-0035.md#sym-34678)

Комментарий исходника

```
Get a control rig context from an anim node context
```

<a id="sym-38250"></a>

## UAnimNodeControlRigLibrary::ConvertToControlRigPure

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_Library.h, строка 34 · function

```
void UAnimNodeControlRigLibrary::ConvertToControlRigPure(const FAnimNodeReference & Node,FControlRigReference & ControlRig,bool & Result)
```

AST · строки 34–39

```
36 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
37 Записывает в ControlRig значение ConvertToControlRig(Node, ConversionResult)
38 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-38251"></a>

## UAnimNodeControlRigLibrary::SetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/AnimNode_ControlRig_Library.h, строка 43 · prototype

```
FControlRigReference UAnimNodeControlRigLibrary::SetControlRigClass(const FControlRigReference & Node,TSubclassOf<UControlRig> ControlRigClass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34679)

Комментарий исходника

```
Set the control rig class on the node
```

<a id="sym-38252"></a>

## FControlEvaluationGraphBinding::HandleControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 26 · prototype

```
UE_API void FControlEvaluationGraphBinding::HandleControlModified(UControlRig * InControlRig,FRigControlElement * InControl,const FRigControlModifiedContext & InContext)
```

[Разбор связанной реализации](symbols-0035.md#sym-34746)

<a id="sym-38253"></a>

## UTransformableControlHandle::~UTransformableControlHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 44 · prototype

```
UE_API UTransformableControlHandle::~UTransformableControlHandle()
```

[Разбор связанной реализации](symbols-0035.md#sym-34700)

<a id="sym-38254"></a>

## UTransformableControlHandle::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 46 · prototype

```
UE_API void UTransformableControlHandle::PostLoad()
```

[Разбор связанной реализации](symbols-0035.md#sym-34701)

<a id="sym-38255"></a>

## UTransformableControlHandle::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 49 · prototype

```
UE_API bool UTransformableControlHandle::IsValid(const bool bDeepCheck=true) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34702)

Комментарий исходника

```
Sanity check to ensure that ControlRig and ControlName are safe to use.
```

<a id="sym-38256"></a>

## UTransformableControlHandle::SetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 52 · prototype

```
UE_API void UTransformableControlHandle::SetGlobalTransform(const FTransform & InGlobal) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34705)

Комментарий исходника

```
Sets the global transform of the control.
```

<a id="sym-38257"></a>

## UTransformableControlHandle::SetLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 54 · prototype

```
UE_API void UTransformableControlHandle::SetLocalTransform(const FTransform & InLocal) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34706)

Комментарий исходника

```
Sets the local transform of the control.
```

<a id="sym-38258"></a>

## UTransformableControlHandle::GetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 56 · prototype

```
UE_API FTransform UTransformableControlHandle::GetGlobalTransform() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34707)

Комментарий исходника

```
Gets the global transform of the control.
```

<a id="sym-38259"></a>

## UTransformableControlHandle::GetLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 58 · prototype

```
UE_API FTransform UTransformableControlHandle::GetLocalTransform() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34708)

Комментарий исходника

```
Sets the local transform of the control.
```

<a id="sym-38260"></a>

## UTransformableControlHandle::GetPrerequisiteObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 61 · prototype

```
UE_API UObject * UTransformableControlHandle::GetPrerequisiteObject() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34709)

Комментарий исходника

```
Returns the target object containing the tick function (e.i. SkeletalComponent bound to ControlRig).
```

<a id="sym-38261"></a>

## UTransformableControlHandle::GetTickFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 63 · prototype

```
UE_API FTickFunction * UTransformableControlHandle::GetTickFunction() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34710)

Комментарий исходника

```
Returns ths SkeletalComponent tick function.
```

<a id="sym-38262"></a>

## UTransformableControlHandle::ComputeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 66 · prototype

```
UE_API uint32 UTransformableControlHandle::ComputeHash(const UControlRig * InControlRig,const FName & InControlName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34711)

Комментарий исходника

```
Generates a hash value based on ControlRig and ControlName.
```

<a id="sym-38263"></a>

## UTransformableControlHandle::GetHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 67 · prototype

```
UE_API uint32 UTransformableControlHandle::GetHash() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34712)

<a id="sym-38264"></a>

## UTransformableControlHandle::GetTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 70 · prototype

```
UE_API TWeakObjectPtr<UObject> UTransformableControlHandle::GetTarget() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34713)

Комментарий исходника

```
Returns the underlying targeted object.
```

<a id="sym-38265"></a>

## UTransformableControlHandle::GetFloatChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 73 · prototype

```
UE_API TArrayView<FMovieSceneFloatChannel * > UTransformableControlHandle::GetFloatChannels(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34736)

Комментарий исходника

```
Get the array of float channels for the specified section
```

<a id="sym-38266"></a>

## UTransformableControlHandle::GetDoubleChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 75 · prototype

```
UE_API TArrayView<FMovieSceneDoubleChannel * > UTransformableControlHandle::GetDoubleChannels(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34737)

Комментарий исходника

```
Get the array of double channels for the specified section
```

<a id="sym-38267"></a>

## UTransformableControlHandle::AddTransformKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 76 · prototype

```
UE_API bool UTransformableControlHandle::AddTransformKeys(const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InTransforms,const EMovieSceneTransformChannel & InChannels,const FFrameRate & InTickResolution,UMovieSceneSection * InSection,const bool bLocal=true) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34738)

<a id="sym-38268"></a>

## UTransformableControlHandle::ResolveBoundObjects

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 84 · prototype

```
UE_API void UTransformableControlHandle::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject=nullptr)
```

[Разбор связанной реализации](symbols-0035.md#sym-34740)

Комментарий исходника

```
Resolve the bound objects so that any object it references are resolved and correctly set up
```

<a id="sym-38269"></a>

## UTransformableControlHandle::Duplicate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 87 · prototype

```
UE_API UTransformableHandle * UTransformableControlHandle::Duplicate(UObject * NewOuter) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34741)

Комментарий исходника

```
Make a duplicate of myself with this outer
```

<a id="sym-38270"></a>

## UTransformableControlHandle::TickTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 90 · prototype

```
UE_API void UTransformableControlHandle::TickTarget() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34704)

Комментарий исходника

```
Tick any skeletal mesh related to the bound component.
```

<a id="sym-38271"></a>

## UTransformableControlHandle::PreEvaluate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 97 · prototype

```
UE_API void UTransformableControlHandle::PreEvaluate(const bool bTick=false) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34703)

Комментарий исходника

```
Perform any pre-evaluation of the handle to ensure that the transform data is up to date.
@param bTick to force any pre-evaluation ticking. The rig will still be pre-evaluated even
if bTick is false (it just won't tick the bound skeletal meshes) Default is false.
```

<a id="sym-38272"></a>

## UTransformableControlHandle::UnregisterDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 100 · prototype

```
UE_API void UTransformableControlHandle::UnregisterDelegates() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34727)

Комментарий исходника

```
Registers/Unregisters useful delegates to track changes in the control's transform.
```

<a id="sym-38273"></a>

## UTransformableControlHandle::RegisterDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 101 · prototype

```
UE_API void UTransformableControlHandle::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0035.md#sym-34728)

<a id="sym-38274"></a>

## UTransformableControlHandle::HasDirectDependencyWith

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 104 · prototype

```
UE_API bool UTransformableControlHandle::HasDirectDependencyWith(const UTransformableHandle & InOther) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34719)

Комментарий исходника

```
Check for direct dependencies (ie hierarchy + skeletal mesh) with InOther.
```

<a id="sym-38275"></a>

## UTransformableControlHandle::HasIndirectDependencyWith

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 107 · prototype

```
UE_API bool UTransformableControlHandle::HasIndirectDependencyWith(const UTransformableHandle & InOther) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34717)

Комментарий исходника

```
Check for indirect dependencies with InOther.
```

<a id="sym-38276"></a>

## UTransformableControlHandle::GetPrimaryPrerequisite

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 110 · prototype

```
UE_API FTickPrerequisite UTransformableControlHandle::GetPrimaryPrerequisite(const bool bAllowThis=true) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34723)

Комментарий исходника

```
Look for a possible tick function that can be used as a prerequisite.
```

<a id="sym-38277"></a>

## UTransformableControlHandle::GetLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 114 · prototype

```
UE_API FString UTransformableControlHandle::GetLabel() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34742)

Комментарий исходника

```
Returns labels used for UI.
```

<a id="sym-38278"></a>

## UTransformableControlHandle::GetFullLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 115 · prototype

```
UE_API FString UTransformableControlHandle::GetFullLabel() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34743)

<a id="sym-38279"></a>

## UTransformableControlHandle::OnControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 127 · prototype

```
UE_API void UTransformableControlHandle::OnControlModified(UControlRig * InControlRig,FRigControlElement * InControl,const FRigControlModifiedContext & InContext)
```

[Разбор связанной реализации](symbols-0035.md#sym-34730)

Комментарий исходника

```
@todo document
```

<a id="sym-38280"></a>

## UTransformableControlHandle::UpdateControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 133 · prototype

```
UE_API void UTransformableControlHandle::UpdateControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0035.md#sym-34733)

Комментарий исходника

```
Updates the control rig to InControlRig if different and updates the delegates bindings accordingly.
```

<a id="sym-38281"></a>

## UTransformableControlHandle::GetBoundComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 138 · prototype

```
USceneComponent * UTransformableControlHandle::GetBoundComponent() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34714)

Комментарий исходника

```
Returns the component bounded to ControlRig.
```

<a id="sym-38282"></a>

## UTransformableControlHandle::GetSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 139 · prototype

```
USkeletalMeshComponent * UTransformableControlHandle::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34715)

<a id="sym-38283"></a>

## UTransformableControlHandle::GetControlRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 140 · prototype

```
UControlRigComponent * UTransformableControlHandle::GetControlRigComponent() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34716)

<a id="sym-38284"></a>

## UTransformableControlHandle::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 143 · prototype

```
void UTransformableControlHandle::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0035.md#sym-34729)

Комментарий исходника

```
Handles notifications coming from the ControlRig's hierarchy
```

<a id="sym-38285"></a>

## UTransformableControlHandle::OnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 148 · prototype

```
void UTransformableControlHandle::OnControlRigBound(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0035.md#sym-34734)

<a id="sym-38286"></a>

## UTransformableControlHandle::OnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 149 · prototype

```
void UTransformableControlHandle::OnObjectBoundToControlRig(UObject * InObject)
```

[Разбор связанной реализации](symbols-0035.md#sym-34735)

<a id="sym-38287"></a>

## UTransformableControlHandle::GetEvaluationBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 151 · prototype

```
FControlEvaluationGraphBinding & UTransformableControlHandle::GetEvaluationBinding()
```

[Разбор связанной реализации](symbols-0035.md#sym-34745)

<a id="sym-38288"></a>

## UTransformableControlHandle::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 155 · prototype

```
void UTransformableControlHandle::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0035.md#sym-34744)

Комментарий исходника

```
Tracks if the control rig that this handle wraps has been replaced. (see FCoreUObjectDelegates::FOnObjectsReplaced for more info).
```

<a id="sym-38289"></a>

## UTransformableControlHandle::GetControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 159 · prototype

```
FRigControlElement * UTransformableControlHandle::GetControlElement() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34724)

Комментарий исходника

```
Returns the control that this handle wraps.
```

<a id="sym-38290"></a>

## UTransformableControlHandle::GetEvaluationTask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Constraints/ControlRigTransformableHandle.h, строка 162 · prototype

```
const UE::Anim::FAnimationEvaluationTask & UTransformableControlHandle::GetEvaluationTask() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34725)

Комментарий исходника

```
Returns an post-evaluation task that can be added to the animation evaluator.
```

<a id="sym-38291"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 57 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-38292"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 59 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FControlRigOverrideAssetsChanged,UControlRig *)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigOverrideAssetsChanged,UControlRig *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-38293"></a>

## UControlRig::DECLARE_EVENT_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 73 · prototype

```
UControlRig::DECLARE_EVENT_ThreeParams(UControlRig,FFilterControlEvent,UControlRig *,FRigControlElement *,FRigControlValue &)
```

Явное объявление · строки 73–73

```
Объявляет событие. Аргументы объявления — (UControlRig,FFilterControlEvent,UControlRig *,FRigControlElement *,FRigControlValue &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-38294"></a>

## UControlRig::DECLARE_EVENT_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 76 · prototype

```
UControlRig::DECLARE_EVENT_ThreeParams(UControlRig,FControlModifiedEvent,UControlRig *,FRigControlElement *,const FRigControlModifiedContext &)
```

Явное объявление · строки 76–76

```
Объявляет событие. Аргументы объявления — (UControlRig,FControlModifiedEvent,UControlRig *,FRigControlElement *,const FRigControlModifiedContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-38295"></a>

## UControlRig::DECLARE_EVENT_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 79 · prototype

```
UControlRig::DECLARE_EVENT_ThreeParams(UControlRig,FControlSelectedEvent,UControlRig *,FRigControlElement *,bool)
```

Явное объявление · строки 79–79

```
Объявляет событие. Аргументы объявления — (UControlRig,FControlSelectedEvent,UControlRig *,FRigControlElement *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-38296"></a>

## UControlRig::DECLARE_EVENT_TwoParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 82 · prototype

```
UControlRig::DECLARE_EVENT_TwoParams(UControlRig,FControlUndoBracketEvent,UControlRig *,bool)
```

Явное объявление · строки 82–82

```
Объявляет событие. Аргументы объявления — (UControlRig,FControlUndoBracketEvent,UControlRig *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-38297"></a>

## UControlRig::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 85 · prototype

```
UControlRig::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams(FOnControlSelectedBP,UControlRig,OnControlSelected_BP,UControlRig *,Rig,const FRigControlElement &,Control,bool,bSelected)
```

[Одноимённые определения макроса](macros.md#macro-299)

Комментарий исходника

```
To support Blueprints/scripting, we need a different delegate type (a 'Dynamic' delegate) which supports looser style UFunction binding (using names).
```

<a id="sym-38298"></a>

## UControlRig::DECLARE_EVENT_OneParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 88 · prototype

```
UControlRig::DECLARE_EVENT_OneParam(UControlRig,FControlRigBoundEvent,UControlRig *)
```

Явное объявление · строки 88–88

```
Объявляет событие. Аргументы объявления — (UControlRig,FControlRigBoundEvent,UControlRig *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-38299"></a>

## UControlRig::FindControlRigs

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 93 · prototype

```
TArray<UControlRig * > UControlRig::FindControlRigs(UObject * Outer,TSubclassOf<UControlRig> OptionalClass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34797)

<a id="sym-38300"></a>

## UControlRig::GetWorld

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 97 · prototype

```
UWorld * UControlRig::GetWorld() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34763)

<a id="sym-38301"></a>

## UControlRig::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 98 · prototype

```
void UControlRig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34798)

<a id="sym-38302"></a>

## UControlRig::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 99 · prototype

```
void UControlRig::PostLoad()
```

[Разбор связанной реализации](symbols-0035.md#sym-34799)

<a id="sym-38303"></a>

## UControlRig::GetPublicContextStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 100 · function

```
UScriptStruct * UControlRig::GetPublicContextStruct() const
```

Возвращает результат FControlRigExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает FControlRigExecuteContext::StaticStruct()
```

<a id="sym-38304"></a>

## UControlRig::GetAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 102 · prototype

```
FControlRigAssetStrongReference UControlRig::GetAssetReference() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34800)

<a id="sym-38305"></a>

## UControlRig::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 105 · prototype

```
const FRigModuleSettings & UControlRig::GetRigModuleSettings() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34801)

Комментарий исходника

```
Returns the settings of the module this instance belongs to
```

<a id="sym-38306"></a>

## UControlRig::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 108 · prototype

```
bool UControlRig::IsRigModule() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34802)

Комментарий исходника

```
Returns true if the rig is defined as a rig module
```

<a id="sym-38307"></a>

## UControlRig::IsRigModuleInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 112 · prototype

```
bool UControlRig::IsRigModuleInstance() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34803)

Комментарий исходника

```
Returns true if this rig is an instance module. Rigs may be a module but not instance
when being interacted with the asset editor
```

<a id="sym-38308"></a>

## UControlRig::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 115 · prototype

```
bool UControlRig::IsModularRig() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34804)

Комментарий исходника

```
Returns true if this rig is a modular rig (of class UModularRig)
```

<a id="sym-38309"></a>

## UControlRig::IsStandaloneRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 118 · prototype

```
bool UControlRig::IsStandaloneRig() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34805)

Комментарий исходника

```
Returns true if this is a standalone rig (of class UControlRig and not modular)
```

<a id="sym-38310"></a>

## UControlRig::IsNativeRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 121 · prototype

```
bool UControlRig::IsNativeRig() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34806)

Комментарий исходника

```
Returns true if this is a native rig (implemented in C++)
```

<a id="sym-38311"></a>

## UControlRig::GetParentRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 124 · prototype

```
UControlRig * UControlRig::GetParentRig() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34807)

Комментарий исходника

```
Returns the parent rig hosting this module instance
```

<a id="sym-38312"></a>

## UControlRig::GetRigModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 127 · prototype

```
const FString & UControlRig::GetRigModulePrefix() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34808)

Комментарий исходника

```
Returns the module prefix of this module (for example Arm/ )
```

<a id="sym-38313"></a>

## UControlRig::GetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 130 · prototype

```
FRigElementKeyRedirector & UControlRig::GetElementKeyRedirector()
```

[Разбор связанной реализации](symbols-0035.md#sym-34809)

Комментарий исходника

```
Returns the redirector from key to key for this rig
```

<a id="sym-38314"></a>

## UControlRig::GetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 131 · function

```
FRigElementKeyRedirector UControlRig::GetElementKeyRedirector() const
```

AST · строки 131–131

```
131 Возвращает ElementKeyRedirector
```

<a id="sym-38315"></a>

## UControlRig::SetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 134 · prototype

```
void UControlRig::SetElementKeyRedirector(const FRigElementKeyRedirector InElementRedirector)
```

[Разбор связанной реализации](symbols-0035.md#sym-34810)

Комментарий исходника

```
Returns the redirector from key to key for this rig
```

<a id="sym-38316"></a>

## UControlRig::CreateTransformableControlHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 139 · prototype

```
UTransformableControlHandle * UControlRig::CreateTransformableControlHandle(const FName & ControlName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34882)

Комментарий исходника

```
Creates a transformable control handle for the specified control to be used by the constraints system. Should use the UObject from 
ConstraintsScriptingLibrary::GetManager(UWorld* InWorld)
```

<a id="sym-38317"></a>

## UControlRig::GetCategory

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 144 · prototype

```
FText UControlRig::GetCategory() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34780)

Комментарий исходника

```
Get the category of this ControlRig (for display in menus)
```

<a id="sym-38318"></a>

## UControlRig::GetToolTipText

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 147 · prototype

```
FText UControlRig::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34781)

Комментарий исходника

```
Get the tooltip text to display for this node (displayed in graphs and from context menus)
```

<a id="sym-38319"></a>

## UControlRig::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 151 · prototype

```
void UControlRig::Initialize(bool bInitRigUnits=true)
```

[Разбор связанной реализации](symbols-0035.md#sym-34764)

Комментарий исходника

```
Initialize things for the ControlRig
```

<a id="sym-38320"></a>

## UControlRig::InitializeVM

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 154 · prototype

```
bool UControlRig::InitializeVM(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34768)

Комментарий исходника

```
Initialize the VM
```

<a id="sym-38321"></a>

## UControlRig::InitializeVMs

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 156 · function

```
void UControlRig::InitializeVMs(bool bInitRigUnits=true)
```

Передаёт управление Super::Initialize с аргументами bInitRigUnits. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает Super::Initialize(bInitRigUnits)
```

<a id="sym-38322"></a>

## UControlRig::InitializeVMs

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 157 · function

```
bool UControlRig::InitializeVMs(const FName & InEventName)
```

Возвращает результат Super::InitializeVM с аргументами InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает Super::InitializeVM(InEventName)
```

<a id="sym-38323"></a>

## UControlRig::Evaluate_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 167 · prototype

```
void UControlRig::Evaluate_AnyThread()
```

[Разбор связанной реализации](symbols-0035.md#sym-34770)

Комментарий исходника

```
Evaluates the ControlRig
```

<a id="sym-38324"></a>

## UControlRig::EvaluateSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 170 · prototype

```
bool UControlRig::EvaluateSkeletalMeshComponent(double InDeltaTime)
```

[Разбор связанной реализации](symbols-0035.md#sym-34772)

Комментарий исходника

```
Ticks animation of the skeletal mesh component bound to this control rig
```

<a id="sym-38325"></a>

## UControlRig::ResetControlValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 173 · prototype

```
void UControlRig::ResetControlValues()
```

[Разбор связанной реализации](symbols-0035.md#sym-34773)

Комментарий исходника

```
Removes any stored additive control values
```

<a id="sym-38326"></a>

## UControlRig::ClearPoseBeforeBackwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 177 · prototype

```
void UControlRig::ClearPoseBeforeBackwardsSolve()
```

[Разбор связанной реализации](symbols-0035.md#sym-34774)

Комментарий исходника

```
Resets the stored pose coming from the anim sequence.
This usually indicates a new pose should be stored.
```

<a id="sym-38327"></a>

## UControlRig::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 181 · prototype

```
TArray<FRigControlElement * > UControlRig::InvertInputPose(const TArray<FRigElementKey> & InElements=TArray<FRigElementKey> (),EControlRigSetKey InSetKey=EControlRigSetKey::Never)
```

[Разбор связанной реализации](symbols-0035.md#sym-34775)

Комментарий исходника

```
Returns the array of control elements that were modified
```

<a id="sym-38328"></a>

## UControlRig::GetControlsAfterBackwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 184 · function

```
const FRigPose & UControlRig::GetControlsAfterBackwardsSolve() const
```

Границы Ctags · строки 184–184

```
184 Возвращает ControlsAfterBackwardsSolve
```

<a id="sym-38329"></a>

## UControlRig::SetObjectBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 187 · function

```
void UControlRig::SetObjectBinding(TSharedPtr<IControlRigObjectBinding> InObjectBinding)
```

AST · строки 187–191

```
189 Записывает в ObjectBinding значение InObjectBinding
190 Вызывает OnControlRigBound.Broadcast(this)
```

<a id="sym-38330"></a>

## UControlRig::GetObjectBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 193 · function

```
TSharedPtr<IControlRigObjectBinding> UControlRig::GetObjectBinding() const
```

AST · строки 193–196

```
195 Возвращает ObjectBinding
```

<a id="sym-38331"></a>

## UControlRig::GetHostingActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 200 · prototype

```
AActor * UControlRig::GetHostingActor() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34779)

Комментарий исходника

```
Find the actor the rig is bound to, if any
```

<a id="sym-38332"></a>

## UControlRig::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 203 · function

```
URigHierarchy * UControlRig::GetHierarchy()
```

AST · строки 203–206

```
205 Возвращает DynamicHierarchy
```

<a id="sym-38333"></a>

## UControlRig::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 208 · function

```
URigHierarchy * UControlRig::GetHierarchy() const
```

AST · строки 208–211

```
210 Возвращает DynamicHierarchy
```

<a id="sym-38334"></a>

## UControlRig::PostReinstanceCallback

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 216 · prototype

```
void UControlRig::PostReinstanceCallback(const UControlRig * Old)
```

[Разбор связанной реализации](symbols-0035.md#sym-34796)

Комментарий исходника

```
called after post reinstance when compilng blueprint by Sequencer
```

<a id="sym-38335"></a>

## UControlRig::ResetRecordedTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 219 · prototype

```
void UControlRig::ResetRecordedTransforms(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34750)

Комментарий исходника

```
resets the recorded transform changes
```

<a id="sym-38336"></a>

## UControlRig::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 224 · prototype

```
void UControlRig::BeginDestroy()
```

[Разбор связанной реализации](symbols-0035.md#sym-34751)

Комментарий исходника

```
BEGIN UObject interface
```

<a id="sym-38337"></a>

## UControlRig::OnBeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 230 · function

```
FMeshDeformerBeginDestroyEvent & UControlRig::OnBeginDestroy()
```

Границы Ctags · строки 230–230

```
230 Возвращает BeginDestroyEvent
```

<a id="sym-38338"></a>

## UControlRig::NumOverrideAssets

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 233 · prototype

```
int32 UControlRig::NumOverrideAssets() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34752)

<a id="sym-38339"></a>

## UControlRig::GetLastOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 241 · prototype

```
const UControlRigOverrideAsset * UControlRig::GetLastOverrideAsset() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34753)

Комментарий исходника

```
The active override asset is the last one linked to this control rig,
which can be used to record changes.
It needs to be the last once since they get applied in order, and if two
override assets override the same property the last one is the one that will win.
```

<a id="sym-38340"></a>

## UControlRig::GetLastOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 242 · prototype

```
UControlRigOverrideAsset * UControlRig::GetLastOverrideAsset()
```

[Разбор связанной реализации](symbols-0035.md#sym-34754)

<a id="sym-38341"></a>

## UControlRig::GetOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 243 · prototype

```
const UControlRigOverrideAsset * UControlRig::GetOverrideAsset(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34755)

<a id="sym-38342"></a>

## UControlRig::GetOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 244 · prototype

```
UControlRigOverrideAsset * UControlRig::GetOverrideAsset(int32 InIndex)
```

[Разбор связанной реализации](symbols-0035.md#sym-34756)

<a id="sym-38343"></a>

## UControlRig::LinkOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 245 · prototype

```
int32 UControlRig::LinkOverrideAsset(UControlRigOverrideAsset * InOverrideAsset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34757)

<a id="sym-38344"></a>

## UControlRig::UnlinkOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 246 · prototype

```
bool UControlRig::UnlinkOverrideAsset(UControlRigOverrideAsset * InContainer)
```

[Разбор связанной реализации](symbols-0035.md#sym-34758)

<a id="sym-38345"></a>

## UControlRig::UnlinkAllOverrideAssets

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 247 · prototype

```
bool UControlRig::UnlinkAllOverrideAssets()
```

[Разбор связанной реализации](symbols-0035.md#sym-34759)

<a id="sym-38346"></a>

## UControlRig::IsLinkedToOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 248 · prototype

```
bool UControlRig::IsLinkedToOverrideAsset(const UControlRigOverrideAsset * InOverrideAsset) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34760)

<a id="sym-38347"></a>

## UControlRig::OnOverrideAssetsChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 249 · function

```
FControlRigOverrideAssetsChanged & UControlRig::OnOverrideAssetsChanged()
```

Границы Ctags · строки 249–249

```
249 Возвращает OverrideAssetsChangedDelegate
```

<a id="sym-38348"></a>

## UControlRig::SetSuspendOverrideAssetChangedDelegate

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 250 · function

```
void UControlRig::SetSuspendOverrideAssetChangedDelegate(bool bSuspended)
```

Выполняет присваивание bSuspendOverrideAssetChangedDelegate из bSuspended. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в bSuspendOverrideAssetChangedDelegate значение bSuspended
```

<a id="sym-38349"></a>

## UControlRig::ApplyElementOverrides

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 257 · prototype

```
void UControlRig::ApplyElementOverrides()
```

[Разбор связанной реализации](symbols-0035.md#sym-34761)

<a id="sym-38350"></a>

## UControlRig::HandleOverrideChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 258 · prototype

```
void UControlRig::HandleOverrideChanged(const UControlRigOverrideAsset * InOverrideAsset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34762)

<a id="sym-38351"></a>

## UControlRig::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 276 · prototype

```
bool UControlRig::CanExecute() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34783)

<a id="sym-38352"></a>

## UControlRig::Execute

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 277 · prototype

```
bool UControlRig::Execute(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34784)

<a id="sym-38353"></a>

## UControlRig::Execute_Internal

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 278 · prototype

```
bool UControlRig::Execute_Internal(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34787)

<a id="sym-38354"></a>

## UControlRig::RequestInit

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 279 · prototype

```
void UControlRig::RequestInit()
```

[Разбор связанной реализации](symbols-0035.md#sym-34788)

<a id="sym-38355"></a>

## UControlRig::RequestInitVMs

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 280 · function

```
void UControlRig::RequestInitVMs()
```

Передаёт управление Super::RequestInit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–280

```
280 Вызывает Super::RequestInit()
```

<a id="sym-38356"></a>

## UControlRig::NeedsInstanceInitialization

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 290 · function

```
bool UControlRig::NeedsInstanceInitialization() const
```

AST · строки 290–290

```
290 Возвращает bNeedsInstanceInitialization
```

<a id="sym-38357"></a>

## UControlRig::ClearInstanceInitializationPending

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 291 · function

```
void UControlRig::ClearInstanceInitializationPending()
```

Выполняет присваивание bNeedsInstanceInitialization из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–291

```
291 Записывает в bNeedsInstanceInitialization значение false
```

<a id="sym-38358"></a>

## UControlRig::SupportsEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 293 · function

```
bool UControlRig::SupportsEvent(const FName & InEventName) const
```

Возвращает результат Super::SupportsEvent с аргументами InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает Super::SupportsEvent(InEventName)
```

<a id="sym-38359"></a>

## UControlRig::GetSupportedEvents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 294 · function

```
const TArray<FName> & UControlRig::GetSupportedEvents() const
```

Возвращает результат Super::GetSupportedEvents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 294–294

```
294 Возвращает Super::GetSupportedEvents()
```

<a id="sym-38360"></a>

## UControlRig::SupportsEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 297 · function

```
bool UControlRig::SupportsEvent() const
```

Возвращает результат SupportsEvent с аргументами T::EventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает SupportsEvent(T::EventName)
```

<a id="sym-38361"></a>

## UControlRig::AllConnectorsAreResolved

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 302 · prototype

```
bool UControlRig::AllConnectorsAreResolved(FString * OutFailureReason=nullptr,FRigElementKey * OutConnector=nullptr) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34782)

<a id="sym-38362"></a>

## UControlRig::RequestConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 306 · prototype

```
void UControlRig::RequestConstruction()
```

[Разбор связанной реализации](symbols-0035.md#sym-34789)

Комментарий исходника

```
Requests to perform construction during the next execution
```

<a id="sym-38363"></a>

## UControlRig::IsConstructionRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 308 · prototype

```
bool UControlRig::IsConstructionRequired() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34790)

<a id="sym-38364"></a>

## UControlRig::SupportsBackwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 312 · prototype

```
bool UControlRig::SupportsBackwardsSolve() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34791)

Комментарий исходника

```
Contains a backwards solve event
```

<a id="sym-38365"></a>

## UControlRig::AdaptEventQueueForEvaluate

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 314 · prototype

```
void UControlRig::AdaptEventQueueForEvaluate(TArray<FName> & InOutEventQueueToRun)
```

[Разбор связанной реализации](symbols-0035.md#sym-34792)

<a id="sym-38366"></a>

## UControlRig::GetMappableNodeData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 317 · prototype

```
void UControlRig::GetMappableNodeData(TArray<FName> & OutNames,TArray<FNodeItem> & OutNodeItems) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34793)

Комментарий исходника

```
INodeMappingInterface implementation
```

<a id="sym-38367"></a>

## UControlRig::GetDataSourceRegistry

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 320 · prototype

```
UAnimationDataSourceRegistry * UControlRig::GetDataSourceRegistry()
```

[Разбор связанной реализации](symbols-0035.md#sym-34795)

Комментарий исходника

```
Data Source Registry Getter
```

<a id="sym-38368"></a>

## UControlRig::AvailableControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 322 · prototype

```
TArray<FRigControlElement * > UControlRig::AvailableControls() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34811)

<a id="sym-38369"></a>

## UControlRig::FindControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 323 · prototype

```
FRigControlElement * UControlRig::FindControl(const FName & InControlName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34812)

<a id="sym-38370"></a>

## UControlRig::ShouldApplyLimits

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 324 · function

```
bool UControlRig::ShouldApplyLimits() const
```

AST · строки 324–324

```
324 Возвращает !IsConstructionModeEnabled()
```

<a id="sym-38371"></a>

## UControlRig::IsConstructionModeEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 325 · prototype

```
bool UControlRig::IsConstructionModeEnabled() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34813)

<a id="sym-38372"></a>

## UControlRig::SetupControlFromGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 326 · prototype

```
FTransform UControlRig::SetupControlFromGlobalTransform(const FName & InControlName,const FTransform & InGlobalTransform)
```

[Разбор связанной реализации](symbols-0035.md#sym-34814)

<a id="sym-38373"></a>

## UControlRig::GetControlGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 327 · prototype

```
FTransform UControlRig::GetControlGlobalTransform(const FName & InControlName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34819)

<a id="sym-38374"></a>

## UControlRig::SetControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 331 · function

```
void UControlRig::SetControlValue(const FName & InControlName,T InValue,bool bNotify=true,const FRigControlModifiedContext & Context=FRigControlModifiedContext (),bool bSetupUndo=true,bool bPrintPythonCommnds=false,bool bFixEulerFlips=false)
```

AST · строки 331–335

```
334 Вызывает SetControlValueImpl(InControlName, FRigControlValue::Make<T>(InValue), bNotify, Context, bSetupUndo, bPrintPythonCommnds, bFixEulerFlips)
```

<a id="sym-38375"></a>

## UControlRig::GetControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 338 · function

```
FRigControlValue UControlRig::GetControlValue(const FName & InControlName) const
```

AST · строки 338–349

```
340 Объявляет — const FRigElementKey Key(InControlName, ERigElementType::Control);
341 Если (FRigBaseElement* Element = DynamicHierarchy->Find(Key))
343   Если (FRigControlElement* ControlElement = Cast<FRigControlElement>(Element))
345     Возвращает GetControlValue(ControlElement, ERigControlValueType::Current)
348 Возвращает DynamicHierarchy->GetControlValue(Key)
```

<a id="sym-38376"></a>

## UControlRig::GetControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 351 · prototype

```
FRigControlValue UControlRig::GetControlValue(FRigControlElement * InControl,const ERigControlValueType & InValueType) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34820)

<a id="sym-38377"></a>

## UControlRig::SetControlValueImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 354 · prototype

```
void UControlRig::SetControlValueImpl(const FName & InControlName,const FRigControlValue & InValue,bool bNotify=true,const FRigControlModifiedContext & Context=FRigControlModifiedContext (),bool bSetupUndo=true,bool bPrintPythonCommnds=false,bool bFixEulerFlips=false)
```

[Разбор связанной реализации](symbols-0035.md#sym-34821)

Комментарий исходника

```
Sets the relative value of a Control
```

<a id="sym-38378"></a>

## UControlRig::SwitchToParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 357 · prototype

```
void UControlRig::SwitchToParent(const FRigElementKey & InElementKey,const FRigElementKey & InNewParentKey,bool bInitial,bool bAffectChildren)
```

[Разбор связанной реализации](symbols-0035.md#sym-34822)

<a id="sym-38379"></a>

## UControlRig::GetInitialLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 359 · function

```
FTransform UControlRig::GetInitialLocalTransform(const FRigElementKey & InKey)
```

AST · строки 359–367

```
361 Если (bIsAdditive)
364   Возвращает FTransform::Identity
366 Возвращает GetHierarchy()->GetInitialLocalTransform(InKey)
```

<a id="sym-38380"></a>

## UControlRig::SetControlGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 369 · prototype

```
bool UControlRig::SetControlGlobalTransform(const FName & InControlName,const FTransform & InGlobalTransform,bool bNotify=true,const FRigControlModifiedContext & Context=FRigControlModifiedContext (),bool bSetupUndo=true,bool bPrintPythonCommands=false,bool bFixEulerFlips=false)
```

[Разбор связанной реализации](symbols-0035.md#sym-34823)

<a id="sym-38381"></a>

## UControlRig::GetControlValueFromGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 371 · prototype

```
FRigControlValue UControlRig::GetControlValueFromGlobalTransform(const FName & InControlName,const FTransform & InGlobalTransform,ERigTransformType::Type InTransformType)
```

[Разбор связанной реализации](symbols-0035.md#sym-34824)

<a id="sym-38382"></a>

## UControlRig::SetControlLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 373 · prototype

```
void UControlRig::SetControlLocalTransform(const FName & InControlName,const FTransform & InLocalTransform,bool bNotify=true,const FRigControlModifiedContext & Context=FRigControlModifiedContext (),bool bSetupUndo=true,bool bFixEulerFlips=false)
```

[Разбор связанной реализации](symbols-0035.md#sym-34825)

<a id="sym-38383"></a>

## UControlRig::GetControlLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 374 · prototype

```
FTransform UControlRig::GetControlLocalTransform(const FName & InControlName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34826)

<a id="sym-38384"></a>

## UControlRig::GetControlSpecifiedEulerAngle

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 376 · prototype

```
FVector UControlRig::GetControlSpecifiedEulerAngle(const FRigControlElement * InControlElement,bool bIsInitial=false) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34827)

<a id="sym-38385"></a>

## UControlRig::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 378 · prototype

```
const TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRig::GetShapeLibraries() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34828)

<a id="sym-38386"></a>

## UControlRig::GetShapeLibraryNameMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 379 · function

```
const TMap<FString,FString> & UControlRig::GetShapeLibraryNameMap() const
```

Границы Ctags · строки 379–379

```
379 Возвращает ShapeLibraryNameMap
```

<a id="sym-38387"></a>

## UControlRig::CreateRigControlsForCurveContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 380 · prototype

```
void UControlRig::CreateRigControlsForCurveContainer()
```

[Разбор связанной реализации](symbols-0035.md#sym-34815)

<a id="sym-38388"></a>

## UControlRig::GetControlsInOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 381 · prototype

```
void UControlRig::GetControlsInOrder(TArray<FRigControlElement * > & SortedControls) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34859)

<a id="sym-38389"></a>

## UControlRig::SelectControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 390 · prototype

```
void UControlRig::SelectControl(const FName & InControlName,bool bSelect=true,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0035.md#sym-34829)

Комментарий исходника

```
Selects or deselects an element in the hierarchy
@param InControlName The key of the element to select
@param bSelect If set to false the element will be deselected
@param bSetupUndo If set to true the stack will record the change for undo / redo
```

<a id="sym-38390"></a>

## UControlRig::ClearControlSelection

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 393 · prototype

```
bool UControlRig::ClearControlSelection(bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0035.md#sym-34830)

Комментарий исходника

```
@param bSetupUndo If set to true the stack will record the change for undo / redo
```

<a id="sym-38391"></a>

## UControlRig::CurrentControlSelection

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 395 · prototype

```
TArray<FName> UControlRig::CurrentControlSelection() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34832)

<a id="sym-38392"></a>

## UControlRig::IsControlSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 397 · prototype

```
bool UControlRig::IsControlSelected(const FName & InControlName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34833)

<a id="sym-38393"></a>

## UControlRig::GetSortedControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 399 · prototype

```
TArray<FName> UControlRig::GetSortedControls() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34831)

<a id="sym-38394"></a>

## UControlRig::ManipulationEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 403 · function

```
bool UControlRig::ManipulationEnabled() const
```

AST · строки 403–406

```
405 Возвращает bManipulationEnabled
```

<a id="sym-38395"></a>

## UControlRig::SetManipulationEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 409 · function

```
bool UControlRig::SetManipulationEnabled(bool Enabled=true)
```

AST · строки 409–417

```
411 Если (bManipulationEnabled == Enabled)
413   Возвращает false
415 Записывает в bManipulationEnabled значение Enabled
416 Возвращает true
```

<a id="sym-38396"></a>

## UControlRig::ControlFilter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 421 · function

```
FFilterControlEvent & UControlRig::ControlFilter()
```

Границы Ctags · строки 421–421

```
421 Возвращает OnFilterControl
```

<a id="sym-38397"></a>

## UControlRig::ControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 425 · function

```
FControlModifiedEvent & UControlRig::ControlModified()
```

Границы Ctags · строки 425–425

```
425 Возвращает OnControlModified
```

<a id="sym-38398"></a>

## UControlRig::ControlSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 429 · function

```
FControlSelectedEvent & UControlRig::ControlSelected()
```

Границы Ctags · строки 429–429

```
429 Возвращает OnControlSelected
```

<a id="sym-38399"></a>

## UControlRig::ControlUndoBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 433 · function

```
FControlUndoBracketEvent & UControlRig::ControlUndoBracket()
```

Границы Ctags · строки 433–433

```
433 Возвращает OnControlUndoBracket
```

<a id="sym-38400"></a>

## UControlRig::ControlRigBound

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 435 · function

```
FControlRigBoundEvent & UControlRig::ControlRigBound()
```

Границы Ctags · строки 435–435

```
435 Возвращает OnControlRigBound
```

<a id="sym-38401"></a>

## UControlRig::IsCurveControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 437 · prototype

```
bool UControlRig::IsCurveControl(const FRigControlElement * InControlElement) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34818)

<a id="sym-38402"></a>

## UControlRig::DECLARE_EVENT_TwoParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 439 · prototype

```
UControlRig::DECLARE_EVENT_TwoParams(UControlRig,FControlRigExecuteEvent,class UControlRig *,const FName &)
```

Явное объявление · строки 439–439

```
Объявляет событие. Аргументы объявления — (UControlRig,FControlRigExecuteEvent,class UControlRig *,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-38403"></a>

## UControlRig::OnPreConstructionForUI_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 441 · function

```
FControlRigExecuteEvent & UControlRig::OnPreConstructionForUI_AnyThread()
```

Границы Ctags · строки 441–441

```
441 Возвращает PreConstructionForUIEvent
```

<a id="sym-38404"></a>

## UControlRig::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 443 · function

```
FControlRigExecuteEvent & UControlRig::OnPreConstruction_AnyThread()
```

Границы Ctags · строки 443–443

```
443 Возвращает PreConstructionEvent
```

<a id="sym-38405"></a>

## UControlRig::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 444 · function

```
FControlRigExecuteEvent & UControlRig::OnPostConstruction_AnyThread()
```

Границы Ctags · строки 444–444

```
444 Возвращает PostConstructionEvent
```

<a id="sym-38406"></a>

## UControlRig::OnPreForwardsSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 445 · function

```
FControlRigExecuteEvent & UControlRig::OnPreForwardsSolve_AnyThread()
```

Границы Ctags · строки 445–445

```
445 Возвращает PreForwardsSolveEvent
```

<a id="sym-38407"></a>

## UControlRig::OnPostForwardsSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 446 · function

```
FControlRigExecuteEvent & UControlRig::OnPostForwardsSolve_AnyThread()
```

Границы Ctags · строки 446–446

```
446 Возвращает PostForwardsSolveEvent
```

<a id="sym-38408"></a>

## UControlRig::OnPreAdditiveValuesApplication_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 447 · function

```
FControlRigExecuteEvent & UControlRig::OnPreAdditiveValuesApplication_AnyThread()
```

Границы Ctags · строки 447–447

```
447 Возвращает PreAdditiveValuesApplicationEvent
```

<a id="sym-38409"></a>

## UControlRig::OnRigEvent_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 448 · function

```
FRigEventDelegate & UControlRig::OnRigEvent_AnyThread()
```

Границы Ctags · строки 448–448

```
448 Возвращает RigEventDelegate
```

<a id="sym-38410"></a>

## UControlRig::SetBoneInitialTransformsFromAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 452 · prototype

```
void UControlRig::SetBoneInitialTransformsFromAnimInstance(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0035.md#sym-34867)

Комментарий исходника

```
Setup the initial transform / ref pose of the bones based upon an anim instance
This uses the current refpose instead of the RefSkeleton pose.
```

<a id="sym-38411"></a>

## UControlRig::SetBoneInitialTransformsFromAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 456 · prototype

```
void UControlRig::SetBoneInitialTransformsFromAnimInstanceProxy(const FAnimInstanceProxy * InAnimInstanceProxy)
```

[Разбор связанной реализации](symbols-0035.md#sym-34868)

Комментарий исходника

```
Setup the initial transform / ref pose of the bones based upon an anim instance proxy
This uses the current refpose instead of the RefSkeleton pose.
```

<a id="sym-38412"></a>

## UControlRig::SetBoneInitialTransformsFromSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 460 · prototype

```
void UControlRig::SetBoneInitialTransformsFromSkeletalMeshComponent(USkeletalMeshComponent * InSkelMeshComp,bool bUseAnimInstance=false)
```

[Разбор связанной реализации](symbols-0035.md#sym-34869)

Комментарий исходника

```
Setup the initial transform / ref pose of the bones based upon skeletal mesh component (ref skeleton)
This uses the RefSkeleton pose instead of the current refpose (or vice versae is bUseAnimInstance == true)
```

<a id="sym-38413"></a>

## UControlRig::SetBoneInitialTransformsFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 464 · prototype

```
void UControlRig::SetBoneInitialTransformsFromSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0035.md#sym-34870)

Комментарий исходника

```
Setup the initial transforms / ref pose of the bones based on a skeletal mesh
This uses the RefSkeleton pose instead of the current refpose.
```

<a id="sym-38414"></a>

## UControlRig::SetBoneInitialTransformsFromRefSkeleton

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 468 · prototype

```
void UControlRig::SetBoneInitialTransformsFromRefSkeleton(const FReferenceSkeleton & InReferenceSkeleton)
```

[Разбор связанной реализации](symbols-0035.md#sym-34871)

Комментарий исходника

```
Setup the initial transforms / ref pose of the bones based on a reference skeleton
This uses the RefSkeleton pose instead of the current refpose.
```

<a id="sym-38415"></a>

## UControlRig::SetBoneInitialTransformsFromCompactPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 472 · prototype

```
void UControlRig::SetBoneInitialTransformsFromCompactPose(FCompactPose * InCompactPose)
```

[Разбор связанной реализации](symbols-0035.md#sym-34873)

<a id="sym-38416"></a>

## UControlRig::GetControlCustomization

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 476 · prototype

```
const FRigControlElementCustomization * UControlRig::GetControlCustomization(const FRigElementKey & InControl) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34875)

<a id="sym-38417"></a>

## UControlRig::SetControlCustomization

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 477 · prototype

```
void UControlRig::SetControlCustomization(const FRigElementKey & InControl,const FRigControlElementCustomization & InCustomization)
```

[Разбор связанной реализации](symbols-0035.md#sym-34876)

<a id="sym-38418"></a>

## UControlRig::PostInitInstanceIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 479 · prototype

```
void UControlRig::PostInitInstanceIfRequired()
```

[Разбор связанной реализации](symbols-0035.md#sym-34877)

<a id="sym-38419"></a>

## UControlRig::DeclareConstructClasses

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 481 · prototype

```
void UControlRig::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34878)

<a id="sym-38420"></a>

## UControlRig::GetOwningSceneComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 484 · prototype

```
USceneComponent * UControlRig::GetOwningSceneComponent()
```

[Разбор связанной реализации](symbols-0035.md#sym-34879)

<a id="sym-38421"></a>

## UControlRig::SetDynamicHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 486 · prototype

```
void UControlRig::SetDynamicHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

[Разбор связанной реализации](symbols-0035.md#sym-34881)

<a id="sym-38422"></a>

## UControlRig::PostInitInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 490 · prototype

```
void UControlRig::PostInitInstance(URigVMHost * InCDO)
```

[Разбор связанной реализации](symbols-0035.md#sym-34880)

<a id="sym-38423"></a>

## UControlRig::HandleOnControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 523 · prototype

```
void UControlRig::HandleOnControlModified(UControlRig * Subject,FRigControlElement * Control,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34817)

<a id="sym-38424"></a>

## UControlRig::FAnimAttributeContainerPtrScope::FAnimAttributeContainerPtrScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 530 · prototype

```
UControlRig::FAnimAttributeContainerPtrScope::FAnimAttributeContainerPtrScope(UControlRig * InControlRig,UE::Anim::FMeshAttributeContainer & InExternalContainer)
```

[Разбор связанной реализации](symbols-0035.md#sym-34777)

<a id="sym-38425"></a>

## UControlRig::FAnimAttributeContainerPtrScope::~FAnimAttributeContainerPtrScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 531 · prototype

```
UControlRig::FAnimAttributeContainerPtrScope::~FAnimAttributeContainerPtrScope()
```

[Разбор связанной реализации](symbols-0035.md#sym-34778)

<a id="sym-38426"></a>

## UControlRig::SetEnableAnimAttributeTrace

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 543 · function

```
void UControlRig::SetEnableAnimAttributeTrace(bool bInEnable)
```

Выполняет присваивание bEnableAnimAttributeTrace из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 543–546

```
545 Записывает в bEnableAnimAttributeTrace значение bInEnable
```

<a id="sym-38427"></a>

## UControlRig::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 577 · prototype

```
void UControlRig::HandleHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0035.md#sym-34839)

Комментарий исходника

```
Handle changes within the hierarchy
```

<a id="sym-38428"></a>

## UControlRig::EmitPostConstructionEventFinished

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 581 · prototype

```
void UControlRig::EmitPostConstructionEventFinished()
```

[Разбор связанной реализации](symbols-0035.md#sym-34834)

<a id="sym-38429"></a>

## UControlRig::SendSelectionBeforeInitNotifications

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 582 · prototype

```
void UControlRig::SendSelectionBeforeInitNotifications()
```

[Разбор связанной реализации](symbols-0035.md#sym-34835)

<a id="sym-38430"></a>

## UControlRig::GetBoundOuterForTrace

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 593 · prototype

```
UObject * UControlRig::GetBoundOuterForTrace() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34836)

<a id="sym-38431"></a>

## UControlRig::TraceExecuteData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 596 · prototype

```
void UControlRig::TraceExecuteData(FRigVMTraceArchiveWriter & InArchive) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34837)

<a id="sym-38432"></a>

## UControlRig::LoadTracedExecuteData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 597 · prototype

```
void UControlRig::LoadTracedExecuteData(FRigVMTraceArchiveReader & InArchive)
```

[Разбор связанной реализации](symbols-0035.md#sym-34838)

<a id="sym-38433"></a>

## UControlRig::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 603 · prototype

```
FName UControlRig::AddTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

[Разбор связанной реализации](symbols-0035.md#sym-34841)

Комментарий исходника

```
Add a transient / temporary control used to interact with a node
```

<a id="sym-38434"></a>

## UControlRig::SetTransientControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 606 · prototype

```
bool UControlRig::SetTransientControlValue(const URigVMUnitNode * InNode,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0035.md#sym-34842)

Комментарий исходника

```
Sets the value of a transient control based on a node
```

<a id="sym-38435"></a>

## UControlRig::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 609 · prototype

```
FName UControlRig::RemoveTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

[Разбор связанной реализации](symbols-0035.md#sym-34843)

Комментарий исходника

```
Remove a transient / temporary control used to interact with a node
```

<a id="sym-38436"></a>

## UControlRig::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 611 · prototype

```
FName UControlRig::AddTransientControl(const FRigElementKey & InElement)
```

[Разбор связанной реализации](symbols-0035.md#sym-34845)

<a id="sym-38437"></a>

## UControlRig::SetTransientControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 614 · prototype

```
bool UControlRig::SetTransientControlValue(const FRigElementKey & InElement)
```

[Разбор связанной реализации](symbols-0035.md#sym-34846)

Комментарий исходника

```
Sets the value of a transient control based on a bone
```

<a id="sym-38438"></a>

## UControlRig::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 617 · prototype

```
FName UControlRig::RemoveTransientControl(const FRigElementKey & InElement)
```

[Разбор связанной реализации](symbols-0035.md#sym-34847)

Комментарий исходника

```
Remove a transient / temporary control used to interact with a bone
```

<a id="sym-38439"></a>

## UControlRig::GetNameForTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 619 · prototype

```
FName UControlRig::GetNameForTransientControl(const FRigElementKey & InElement)
```

[Разбор связанной реализации](symbols-0035.md#sym-34853)

<a id="sym-38440"></a>

## UControlRig::GetNameForTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 620 · prototype

```
FName UControlRig::GetNameForTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34848)

<a id="sym-38441"></a>

## UControlRig::GetNodeNameFromTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 621 · prototype

```
FString UControlRig::GetNodeNameFromTransientControl(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0035.md#sym-34849)

<a id="sym-38442"></a>

## UControlRig::GetTargetFromTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 622 · prototype

```
FString UControlRig::GetTargetFromTransientControl(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0035.md#sym-34850)

<a id="sym-38443"></a>

## UControlRig::GetRigUnitManipulationInfoForTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 623 · prototype

```
TSharedPtr<FRigDirectManipulationInfo> UControlRig::GetRigUnitManipulationInfoForTransientControl(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0035.md#sym-34851)

<a id="sym-38444"></a>

## UControlRig::GetElementKeyFromTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 625 · prototype

```
FRigElementKey UControlRig::GetElementKeyFromTransientControl(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0035.md#sym-34854)

<a id="sym-38445"></a>

## UControlRig::CanAddTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 626 · prototype

```
bool UControlRig::CanAddTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget,FString * OutFailureReason)
```

[Разбор связанной реализации](symbols-0035.md#sym-34840)

<a id="sym-38446"></a>

## UControlRig::ClearTransientControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 629 · prototype

```
void UControlRig::ClearTransientControls()
```

[Разбор связанной реализации](symbols-0035.md#sym-34855)

Комментарий исходника

```
Removes all  transient / temporary control used to interact with pins
```

<a id="sym-38447"></a>

## UControlRig::ApplyTransformOverrideForUserCreatedBones

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 638 · prototype

```
void UControlRig::ApplyTransformOverrideForUserCreatedBones()
```

[Разбор связанной реализации](symbols-0035.md#sym-34856)

<a id="sym-38448"></a>

## UControlRig::ApplySelectionPoseForConstructionMode

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 639 · prototype

```
void UControlRig::ApplySelectionPoseForConstructionMode(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34857)

<a id="sym-38449"></a>

## UControlRig::HandleHierarchyEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 645 · prototype

```
void UControlRig::HandleHierarchyEvent(URigHierarchy * InHierarchy,const FRigEventContext & InEvent)
```

[Разбор связанной реализации](symbols-0035.md#sym-34858)

<a id="sym-38450"></a>

## UControlRig::RestoreShapeLibrariesFromCDO

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 648 · prototype

```
void UControlRig::RestoreShapeLibrariesFromCDO()
```

[Разбор связанной реализации](symbols-0035.md#sym-34765)

<a id="sym-38451"></a>

## UControlRig::OnAddShapeLibrary

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 649 · prototype

```
void UControlRig::OnAddShapeLibrary(const FControlRigExecuteContext * InContext,const FString & InLibraryName,UControlRigShapeLibrary * InShapeLibrary,bool bLogResults)
```

[Разбор связанной реализации](symbols-0035.md#sym-34766)

<a id="sym-38452"></a>

## UControlRig::OnShapeExists

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 650 · prototype

```
bool UControlRig::OnShapeExists(const FName & InShapeName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34767)

<a id="sym-38453"></a>

## UControlRig::InitializeVMsFromCDO

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 651 · function

```
void UControlRig::InitializeVMsFromCDO()
```

Передаёт управление Super::InitializeFromCDO без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 651–651

```
651 Вызывает Super::InitializeFromCDO()
```

<a id="sym-38454"></a>

## UControlRig::InitializeFromCDO

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 652 · prototype

```
void UControlRig::InitializeFromCDO()
```

[Разбор связанной реализации](symbols-0035.md#sym-34776)

<a id="sym-38455"></a>

## UControlRig::FindInfluenceMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 658 · prototype

```
const FRigInfluenceMap * UControlRig::FindInfluenceMap(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34860)

<a id="sym-38456"></a>

## UControlRig::PreEditChange

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 669 · prototype

```
void UControlRig::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0035.md#sym-34861)

<a id="sym-38457"></a>

## UControlRig::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 670 · prototype

```
void UControlRig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0035.md#sym-34863)

<a id="sym-38458"></a>

## UControlRig::GetDebugBoneRadiusMultiplier

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 673 · function

```
float UControlRig::GetDebugBoneRadiusMultiplier() const
```

AST · строки 673–673

```
673 Возвращает DebugBoneRadiusMultiplier
```

<a id="sym-38459"></a>

## UControlRig::GetRigUnitInstanceFromScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 674 · prototype

```
FRigUnit * UControlRig::GetRigUnitInstanceFromScope(TSharedPtr<FStructOnScope> InScope)
```

[Разбор связанной реализации](symbols-0035.md#sym-34864)

<a id="sym-38460"></a>

## UControlRig::GetAssetUserDataArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 678 · prototype

```
const TArray<UAssetUserData * > * UControlRig::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34865)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-38461"></a>

## UControlRig::DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 686 · prototype

```
UControlRig::DECLARE_DELEGATE_RetVal(TArray<TObjectPtr<UAssetUserData>>,FGetExternalAssetUserData)
```

Явное объявление · строки 686–686

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<TObjectPtr<UAssetUserData>>,FGetExternalAssetUserData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-38462"></a>

## UControlRig::CopyPoseFromOtherRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 691 · prototype

```
void UControlRig::CopyPoseFromOtherRig(UControlRig * Subject)
```

[Разбор связанной реализации](symbols-0035.md#sym-34866)

<a id="sym-38463"></a>

## UControlRig::GetResetCurrentTransformsAfterConstructionGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 694 · function

```
TGuardValue<bool> UControlRig::GetResetCurrentTransformsAfterConstructionGuard(bool bNewValue)
```

AST · строки 694–697

```
696 Возвращает TGuardValue<bool> (bResetCurrentTransformsAfterConstruction, bNewValue)
```

<a id="sym-38464"></a>

## UControlRig::IsRunningPreConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 724 · function

```
bool UControlRig::IsRunningPreConstruction() const
```

Результат определяет оператор > для левого операнда PreConstructionBracket и правого операнда 0.

AST · строки 724–727

```
726 Возвращает PreConstructionBracket > 0
```

<a id="sym-38465"></a>

## UControlRig::IsRunningPostConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 729 · function

```
bool UControlRig::IsRunningPostConstruction() const
```

Результат определяет оператор > для левого операнда PostConstructionBracket и правого операнда 0.

AST · строки 729–732

```
731 Возвращает PostConstructionBracket > 0
```

<a id="sym-38466"></a>

## UControlRig::IsInteracting

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 734 · function

```
bool UControlRig::IsInteracting() const
```

Результат определяет оператор > для левого операнда InteractionBracket и правого операнда 0.

AST · строки 734–737

```
736 Возвращает InteractionBracket > 0
```

<a id="sym-38467"></a>

## UControlRig::GetInteractionType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 739 · function

```
uint8 UControlRig::GetInteractionType() const
```

AST · строки 739–742

```
741 Возвращает InteractionType
```

<a id="sym-38468"></a>

## UControlRig::IsSyncingWithOtherRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 744 · function

```
bool UControlRig::IsSyncingWithOtherRig() const
```

Результат определяет оператор > для левого операнда InterRigSyncBracket и правого операнда 0.

AST · строки 744–747

```
746 Возвращает InterRigSyncBracket > 0
```

<a id="sym-38469"></a>

## UControlRig::OnHierarchyTransformUndoRedoWeak

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 751 · function

```
void UControlRig::OnHierarchyTransformUndoRedoWeak(URigHierarchy * InHierarchy,const FRigElementKey & InKey,ERigTransformType::Type InTransformType,const FTransform & InTransform,bool bIsUndo,TWeakObjectPtr<UControlRig> WeakThis)
```

AST · строки 751–757

```
753 Если (WeakThis.IsValid() && InHierarchy != nullptr)
755   Вызывает WeakThis->OnHierarchyTransformUndoRedo(InHierarchy, InKey, InTransformType, InTransform, bIsUndo)
```

<a id="sym-38470"></a>

## UControlRig::OnHierarchyTransformUndoRedo

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 760 · prototype

```
void UControlRig::OnHierarchyTransformUndoRedo(URigHierarchy * InHierarchy,const FRigElementKey & InKey,ERigTransformType::Type InTransformType,const FTransform & InTransform,bool bIsUndo)
```

[Разбор связанной реализации](symbols-0035.md#sym-34884)

<a id="sym-38471"></a>

## UControlRig::GenerateRequiredPluginsData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 775 · prototype

```
void UControlRig::GenerateRequiredPluginsData(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34885)

<a id="sym-38472"></a>

## UControlRig::GetPhysicsSimulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 825 · function

```
FRigPhysicsSimulationBase * UControlRig::GetPhysicsSimulation(const FRigComponentKey & InComponentKey)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 825–825

```
825 Возвращает nullptr
```

<a id="sym-38473"></a>

## UControlRig::GetPhysicsSimulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 828 · function

```
const FRigPhysicsSimulationBase * UControlRig::GetPhysicsSimulation(const FRigComponentKey & InComponentKey) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 828–828

```
828 Возвращает nullptr
```

<a id="sym-38474"></a>

## UControlRig::RegisterPhysicsSimulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 831 · function

```
bool UControlRig::RegisterPhysicsSimulation(TSharedPtr<FRigPhysicsSimulationBase> PhysicsSimulation,const FRigComponentKey & InComponentKey)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 831–832

```
832 Возвращает false
```

<a id="sym-38475"></a>

## UControlRig::ToggleControlsVisible

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 836 · function

```
void UControlRig::ToggleControlsVisible()
```

AST · строки 836–836

```
836 Записывает в bControlsVisible значение !bControlsVisible
```

<a id="sym-38476"></a>

## UControlRig::SetControlsVisible

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 837 · function

```
void UControlRig::SetControlsVisible(const bool bIsVisible)
```

Выполняет присваивание bControlsVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 837–837

```
837 Записывает в bControlsVisible значение bIsVisible
```

<a id="sym-38477"></a>

## UControlRig::GetControlsVisible

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 838 · function

```
bool UControlRig::GetControlsVisible() const
```

AST · строки 838–838

```
838 Возвращает bControlsVisible
```

<a id="sym-38478"></a>

## UControlRig::IsAdditive

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 842 · function

```
bool UControlRig::IsAdditive() const
```

AST · строки 842–842

```
842 Возвращает bIsAdditive
```

<a id="sym-38479"></a>

## UControlRig::SetIsAdditive

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 843 · function

```
void UControlRig::SetIsAdditive(const bool bInIsAdditive)
```

AST · строки 843–850

```
845 Записывает в bIsAdditive значение bInIsAdditive
846 Если (URigHierarchy* Hierarchy = GetHierarchy())
848   Записывает в Hierarchy->bUsePreferredEulerAngles значение !bIsAdditive
```

<a id="sym-38480"></a>

## UControlRig::FPoseScope::FPoseScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 859 · prototype

```
UControlRig::FPoseScope::FPoseScope(UControlRig * InControlRig,ERigElementType InFilter=ERigElementType::All,const TArray<FRigElementKey> & InElements=TArray<FRigElementKey> (),const ERigTransformType::Type InTransformType=ERigTransformType::CurrentLocal)
```

[Разбор связанной реализации](symbols-0035.md#sym-34886)

<a id="sym-38481"></a>

## UControlRig::FPoseScope::~FPoseScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 861 · prototype

```
UControlRig::FPoseScope::~FPoseScope()
```

[Разбор связанной реализации](symbols-0035.md#sym-34887)

<a id="sym-38482"></a>

## UControlRig::FTransientControlScope::FTransientControlScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 885 · prototype

```
UControlRig::FTransientControlScope::FTransientControlScope(TObjectPtr<URigHierarchy> InHierarchy)
```

[Разбор связанной реализации](symbols-0035.md#sym-34888)

<a id="sym-38483"></a>

## UControlRig::FTransientControlScope::~FTransientControlScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 886 · prototype

```
UControlRig::FTransientControlScope::~FTransientControlScope()
```

[Разбор связанной реализации](symbols-0035.md#sym-34889)

<a id="sym-38484"></a>

## UControlRig::FTransientControlPoseScope::FTransientControlPoseScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 911 · function

```
UControlRig::FTransientControlPoseScope::FTransientControlPoseScope(TObjectPtr<UControlRig> InControlRig)
```

AST · строки 911–926

```
913 Записывает в ControlRig значение InControlRig
915 Объявляет — TArray<FRigControlElement*> TransientControls = ControlRig->GetHierarchy()->GetTransientControls();
916 Объявляет — TArray<FRigElementKey> Keys;
917 Перебор — for(FRigControlElement* TransientControl : TransientControls)
919   Вызывает Keys.Add(TransientControl->GetKey())
922 Если (Keys.Num() > 0)
924   Записывает в CachedPose значение ControlRig->GetHierarchy()->GetPose(false, ERigElementType::Control, TArrayView<FRigElementKey>(Keys))
```

<a id="sym-38485"></a>

## UControlRig::FTransientControlPoseScope::~FTransientControlPoseScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 927 · function

```
UControlRig::FTransientControlPoseScope::~FTransientControlPoseScope()
```

AST · строки 927–935

```
929 Вызывает check(ControlRig)
931 Если (CachedPose.Num() > 0)
933   Вызывает ControlRig->GetHierarchy()->SetPose(CachedPose)
```

<a id="sym-38486"></a>

## UControlRig::GetInteractionRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 953 · function

```
UControlRig * UControlRig::GetInteractionRig() const
```

AST · строки 953–960

```
955 Ветка препроцессора — #if WITH_EDITORONLY_DATA
956   Возвращает InteractionRig_DEPRECATED
957   Ветка препроцессора — #else
958     Возвращает nullptr
```

<a id="sym-38487"></a>

## UControlRig::SetInteractionRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 964 · function

```
void UControlRig::SetInteractionRig(UControlRig * InInteractionRig)
```

AST · строки 964–964

```
964 Пустое тело функции.
```

<a id="sym-38488"></a>

## UControlRig::GetInteractionRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 968 · function

```
TSubclassOf<UControlRig> UControlRig::GetInteractionRigClass() const
```

AST · строки 968–975

```
970 Ветка препроцессора — #if WITH_EDITORONLY_DATA
971   Возвращает InteractionRigClass_DEPRECATED
972   Ветка препроцессора — #else
973     Возвращает nullptr
```

<a id="sym-38489"></a>

## UControlRig::SetInteractionRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 979 · function

```
void UControlRig::SetInteractionRigClass(TSubclassOf<UControlRig> InInteractionRigClass)
```

AST · строки 979–979

```
979 Пустое тело функции.
```

<a id="sym-38490"></a>

## UControlRig::GetShapeLibraryHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 981 · prototype

```
uint32 UControlRig::GetShapeLibraryHash() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34890)

<a id="sym-38491"></a>

## UControlRig::GetReplayTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 993 · prototype

```
int32 UControlRig::GetReplayTimeIndex() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34891)

<a id="sym-38492"></a>

## UControlRig::SetReplayTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 994 · prototype

```
void UControlRig::SetReplayTimeIndex(int32 InReplayTimeIndex)
```

[Разбор связанной реализации](symbols-0035.md#sym-34892)

<a id="sym-38493"></a>

## UControlRig::DisableReplay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 995 · prototype

```
void UControlRig::DisableReplay()
```

[Разбор связанной реализации](symbols-0035.md#sym-34893)

<a id="sym-38494"></a>

## UControlRig::IsReplayEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 996 · prototype

```
bool UControlRig::IsReplayEnabled() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34894)

<a id="sym-38495"></a>

## UControlRig::SetReplay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 997 · prototype

```
void UControlRig::SetReplay(UControlRigReplay * InReplay)
```

[Разбор связанной реализации](symbols-0035.md#sym-34895)

<a id="sym-38496"></a>

## UControlRig::SetContainsSimulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1004 · function

```
void UControlRig::SetContainsSimulation()
```

Выполняет присваивание bContainsSimulation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1004–1004

```
1004 Записывает в bContainsSimulation значение true
```

<a id="sym-38497"></a>

## UControlRig::ContainsSimulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1005 · function

```
bool UControlRig::ContainsSimulation() const
```

AST · строки 1005–1005

```
1005 Возвращает bContainsSimulation
```

<a id="sym-38498"></a>

## FControlRigBracketScope::FControlRigBracketScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1048 · function

```
FControlRigBracketScope::FControlRigBracketScope(int32 & InBracket)
```

AST · строки 1048–1052

```
1049 Инициализирует — : Bracket(InBracket)
1051 Операция — Bracket++
```

<a id="sym-38499"></a>

## FControlRigBracketScope::~FControlRigBracketScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1054 · function

```
FControlRigBracketScope::~FControlRigBracketScope()
```

AST · строки 1054–1057

```
1056 Операция — Bracket--
```

<a id="sym-38500"></a>

## FControlRigInteractionScope::FControlRigInteractionScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1068 · function

```
FControlRigInteractionScope::FControlRigInteractionScope(UControlRig * InControlRig)
```

AST · строки 1068–1074

```
1069 Инициализирует — : ControlRig(InControlRig) , InteractionBracketScope(InControlRig->InteractionBracket) , SyncBracketScope(InControlRig->InterRigSyncBracket)
1073 Вызывает InControlRig->GetHierarchy()->StartInteraction()
```

<a id="sym-38501"></a>

## FControlRigInteractionScope::FControlRigInteractionScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1076 · function

```
FControlRigInteractionScope::FControlRigInteractionScope(UControlRig * InControlRig,const FRigElementKey & InKey,EControlRigInteractionType InInteractionType=EControlRigInteractionType::All)
```

AST · строки 1076–1089

```
1081 Инициализирует — : ControlRig(InControlRig) , InteractionBracketScope(InControlRig->InteractionBracket) , SyncBracketScope(InControlRig->InterRigSyncBracket)
1085 Записывает в InControlRig->ElementsBeingInteracted значение { InKey }
1086 Записывает в InControlRig->InteractionType значение (uint8)InInteractionType
1087 Записывает в InControlRig->bInteractionJustBegan значение true
1088 Вызывает InControlRig->GetHierarchy()->StartInteraction()
```

<a id="sym-38502"></a>

## FControlRigInteractionScope::FControlRigInteractionScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1091 · function

```
FControlRigInteractionScope::FControlRigInteractionScope(UControlRig * InControlRig,TArray<FRigElementKey> InKeys,EControlRigInteractionType InInteractionType=EControlRigInteractionType::All)
```

AST · строки 1091–1104

```
1096 Инициализирует — : ControlRig(InControlRig) , InteractionBracketScope(InControlRig->InteractionBracket) , SyncBracketScope(InControlRig->InterRigSyncBracket)
1100 Записывает в InControlRig->ElementsBeingInteracted значение MoveTemp(InKeys)
1101 Записывает в InControlRig->InteractionType значение (uint8)InInteractionType
1102 Записывает в InControlRig->bInteractionJustBegan значение true
1103 Вызывает InControlRig->GetHierarchy()->StartInteraction()
```

<a id="sym-38503"></a>

## FControlRigInteractionScope::~FControlRigInteractionScope

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1106 · function

```
FControlRigInteractionScope::~FControlRigInteractionScope()
```

AST · строки 1106–1115

```
1108 Если (ensure(ControlRig.IsValid()))
1110   Вызывает ControlRig->GetHierarchy()->EndInteraction()
1111   Записывает в ControlRig->InteractionType значение (uint8)EControlRigInteractionType::None
1112   Записывает в ControlRig->bInteractionJustBegan значение false
1113   Вызывает ControlRig->ElementsBeingInteracted.Reset()
```

<a id="sym-38504"></a>

## FControlRigInteractionScope::GetElementsBeingInteracted

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1117 · function

```
const TArray<FRigElementKey> & FControlRigInteractionScope::GetElementsBeingInteracted() const
```

Границы Ctags · строки 1117–1126

```
1119 Если (ensure(ControlRig.IsValid()))
1121   Возвращает ControlRig->ElementsBeingInteracted
1124 Объявляет — static const TArray<FRigElementKey> DummyElements;
1125 Возвращает DummyElements
```

<a id="sym-38505"></a>

## FControlRigInteractionScope::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRig.h, строка 1128 · function

```
UControlRig * FControlRigInteractionScope::GetControlRig() const
```

Возвращает результат ControlRig.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1131

```
1130 Возвращает ControlRig.Get()
```

<a id="sym-38506"></a>

## FControlRigAnimInstanceProxy::FControlRigAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 21 · function

```
FControlRigAnimInstanceProxy::FControlRigAnimInstanceProxy()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-38507"></a>

## FControlRigAnimInstanceProxy::FControlRigAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 25 · function

```
FControlRigAnimInstanceProxy::FControlRigAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 25–28

```
26 Инициализирует — : FAnimInstanceProxy(InAnimInstance)
27 Пустое тело функции.
```

<a id="sym-38508"></a>

## FControlRigAnimInstanceProxy::~FControlRigAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 30 · prototype

```
UE_API FControlRigAnimInstanceProxy::~FControlRigAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0035.md#sym-34899)

<a id="sym-38509"></a>

## FControlRigAnimInstanceProxy::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 33 · prototype

```
UE_API void FControlRigAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0035.md#sym-34896)

Комментарий исходника

```
FAnimInstanceProxy interface
```

<a id="sym-38510"></a>

## FControlRigAnimInstanceProxy::Evaluate

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 34 · prototype

```
UE_API bool FControlRigAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34897)

<a id="sym-38511"></a>

## FControlRigAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 35 · prototype

```
UE_API void FControlRigAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-0035.md#sym-34898)

<a id="sym-38512"></a>

## UControlRigAnimInstance::GetControlRigProxyOnGameThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 47 · function

```
FControlRigAnimInstanceProxy * UControlRigAnimInstance::GetControlRigProxyOnGameThread()
```

AST · строки 47–47

```
47 Возвращает &GetProxyOnGameThread <FControlRigAnimInstanceProxy>()
```

<a id="sym-38513"></a>

## UControlRigAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAnimInstance.h, строка 52 · prototype

```
UE_API FAnimInstanceProxy * UControlRigAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0035.md#sym-34901)

Комментарий исходника

```
UAnimInstance interface
```

<a id="sym-38514"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 34 · function

```
FControlRigAssetStrongReference::FControlRigAssetStrongReference()
```

AST · строки 34–36

```
35 Инициализирует — : BlueprintRigClass(nullptr), ControlRigAsset(nullptr)
36 Пустое тело функции.
```

<a id="sym-38515"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 38 · prototype

```
UE_API FControlRigAssetStrongReference::FControlRigAssetStrongReference(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34902)

<a id="sym-38516"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 39 · prototype

```
UE_API FControlRigAssetStrongReference::FControlRigAssetStrongReference(TSubclassOf<UControlRig> InClass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34903)

<a id="sym-38517"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 40 · prototype

```
UE_API FControlRigAssetStrongReference::FControlRigAssetStrongReference(TObjectPtr<UControlRigRuntimeAsset> InRuntimeAsset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34904)

<a id="sym-38518"></a>

## FControlRigAssetStrongReference::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 42 · function

```
void FControlRigAssetStrongReference::Set(TSubclassOf<UControlRig> InClass)
```

AST · строки 42–42

```
42 Записывает в BlueprintRigClass значение InClass
42 Записывает в ControlRigAsset значение nullptr
```

<a id="sym-38519"></a>

## FControlRigAssetStrongReference::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 43 · function

```
void FControlRigAssetStrongReference::Set(TObjectPtr<UControlRigRuntimeAsset> InAsset)
```

AST · строки 43–43

```
43 Записывает в ControlRigAsset значение InAsset
43 Записывает в BlueprintRigClass значение nullptr
```

<a id="sym-38520"></a>

## FControlRigAssetStrongReference::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 45 · prototype

```
UE_API void FControlRigAssetStrongReference::Reset()
```

[Разбор связанной реализации](symbols-0035.md#sym-34905)

<a id="sym-38521"></a>

## FControlRigAssetStrongReference::GetBlueprintClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 47 · function

```
TSubclassOf<UControlRig> FControlRigAssetStrongReference::GetBlueprintClass() const
```

AST · строки 47–47

```
47 Возвращает BlueprintRigClass
```

<a id="sym-38522"></a>

## FControlRigAssetStrongReference::GetControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 48 · function

```
TObjectPtr<UControlRigRuntimeAsset> FControlRigAssetStrongReference::GetControlRigAsset() const
```

AST · строки 48–48

```
48 Возвращает ControlRigAsset
```

<a id="sym-38523"></a>

## FControlRigAssetStrongReference::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 50 · prototype

```
UE_API bool FControlRigAssetStrongReference::operator ==(const FControlRigAssetStrongReference & InOtherValue) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34906)

<a id="sym-38524"></a>

## FControlRigAssetStrongReference::CreateInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 52 · prototype

```
UE_API UControlRig * FControlRigAssetStrongReference::CreateInstance(UObject * InOuter,FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34928)

<a id="sym-38525"></a>

## FControlRigAssetStrongReference::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 54 · prototype

```
UE_API bool FControlRigAssetStrongReference::IsValid() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34907)

<a id="sym-38526"></a>

## FControlRigAssetStrongReference::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 55 · prototype

```
UE_API FString FControlRigAssetStrongReference::GetName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34908)

<a id="sym-38527"></a>

## FControlRigAssetStrongReference::GetPathName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 56 · prototype

```
UE_API FString FControlRigAssetStrongReference::GetPathName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34909)

<a id="sym-38528"></a>

## FControlRigAssetStrongReference::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 57 · prototype

```
UE_API UObject * FControlRigAssetStrongReference::Get() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34910)

<a id="sym-38529"></a>

## FControlRigAssetStrongReference::GetVariablesStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 58 · prototype

```
UE_API UStruct * FControlRigAssetStrongReference::GetVariablesStruct() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34924)

<a id="sym-38530"></a>

## FControlRigAssetStrongReference::GetVariablesMemory

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 59 · prototype

```
UE_API uint8 * FControlRigAssetStrongReference::GetVariablesMemory() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34925)

<a id="sym-38531"></a>

## FControlRigAssetStrongReference::GetEditorAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 61 · prototype

```
UE_API UObject * FControlRigAssetStrongReference::GetEditorAsset() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34926)

<a id="sym-38532"></a>

## FControlRigAssetStrongReference::IsSourceOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 63 · prototype

```
UE_API bool FControlRigAssetStrongReference::IsSourceOf(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34927)

<a id="sym-38533"></a>

## FControlRigAssetStrongReference::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 65 · prototype

```
UE_API bool FControlRigAssetStrongReference::IsRigModule() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34911)

<a id="sym-38534"></a>

## FControlRigAssetStrongReference::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 66 · prototype

```
UE_API bool FControlRigAssetStrongReference::IsModularRig() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34912)

<a id="sym-38535"></a>

## FControlRigAssetStrongReference::GetRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 67 · prototype

```
UE_API UClass * FControlRigAssetStrongReference::GetRigClass() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34913)

<a id="sym-38536"></a>

## FControlRigAssetStrongReference::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 68 · prototype

```
UE_API const FRigModuleSettings & FControlRigAssetStrongReference::GetRigModuleSettings() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34914)

<a id="sym-38537"></a>

## FControlRigAssetStrongReference::GetSupportedEvents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 69 · prototype

```
UE_API const TArray<FName> & FControlRigAssetStrongReference::GetSupportedEvents() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34915)

<a id="sym-38538"></a>

## FControlRigAssetStrongReference::GetExternalVariables

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 70 · prototype

```
UE_API TArray<FRigVMExternalVariable> FControlRigAssetStrongReference::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34916)

<a id="sym-38539"></a>

## FControlRigAssetStrongReference::GetRigVMExtendedExecuteContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 71 · prototype

```
UE_API FRigVMExtendedExecuteContext & FControlRigAssetStrongReference::GetRigVMExtendedExecuteContext() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34917)

<a id="sym-38540"></a>

## FControlRigAssetStrongReference::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 72 · prototype

```
UE_API const FModularRigModel & FControlRigAssetStrongReference::GetModularRigModel() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34918)

<a id="sym-38541"></a>

## FControlRigAssetStrongReference::GetDefaultHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 73 · prototype

```
UE_API URigHierarchy * FControlRigAssetStrongReference::GetDefaultHierarchy() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34919)

<a id="sym-38542"></a>

## FControlRigAssetStrongReference::IsNative

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 74 · prototype

```
UE_API bool FControlRigAssetStrongReference::IsNative() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34920)

<a id="sym-38543"></a>

## FControlRigAssetStrongReference::ForEachVariableProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 75 · prototype

```
UE_API void FControlRigAssetStrongReference::ForEachVariableProperty(TFunction<bool (const FProperty *)> PerVariableProperty)
```

[Разбор связанной реализации](symbols-0035.md#sym-34921)

<a id="sym-38544"></a>

## FControlRigAssetStrongReference::FindVariablePropertyByName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 76 · prototype

```
UE_API const FProperty * FControlRigAssetStrongReference::FindVariablePropertyByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34922)

<a id="sym-38545"></a>

## FControlRigAssetStrongReference::GetVariant

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 77 · prototype

```
UE_API FRigVMVariant FControlRigAssetStrongReference::GetVariant() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34923)

<a id="sym-38546"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 98 · function

```
FControlRigAssetSoftReference::FControlRigAssetSoftReference()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-38547"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 100 · prototype

```
UE_API FControlRigAssetSoftReference::FControlRigAssetSoftReference(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34930)

<a id="sym-38548"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 101 · prototype

```
UE_API FControlRigAssetSoftReference::FControlRigAssetSoftReference(TSoftClassPtr<UControlRig> InClass)
```

[Разбор связанной реализации](symbols-0035.md#sym-34931)

<a id="sym-38549"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 102 · prototype

```
UE_API FControlRigAssetSoftReference::FControlRigAssetSoftReference(TSoftObjectPtr<UControlRigRuntimeAsset> InRuntimeAsset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34932)

<a id="sym-38550"></a>

## FControlRigAssetSoftReference::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 104 · function

```
void FControlRigAssetSoftReference::Set(TSoftClassPtr<UControlRig> InClass)
```

AST · строки 104–104

```
104 Записывает в BlueprintRigClass значение InClass
104 Вызывает ControlRigAsset.Reset()
```

<a id="sym-38551"></a>

## FControlRigAssetSoftReference::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 105 · function

```
void FControlRigAssetSoftReference::Set(TSoftObjectPtr<UControlRigRuntimeAsset> InAsset)
```

AST · строки 105–105

```
105 Записывает в ControlRigAsset значение InAsset
105 Вызывает BlueprintRigClass.Reset()
```

<a id="sym-38552"></a>

## FControlRigAssetSoftReference::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 107 · prototype

```
UE_API bool FControlRigAssetSoftReference::operator ==(const FControlRigAssetSoftReference & InOtherValue) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34933)

<a id="sym-38553"></a>

## FControlRigAssetSoftReference::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 109 · prototype

```
UE_API bool FControlRigAssetSoftReference::IsValid() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34934)

<a id="sym-38554"></a>

## FControlRigAssetSoftReference::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 110 · prototype

```
UE_API UObject * FControlRigAssetSoftReference::Get() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34940)

<a id="sym-38555"></a>

## FControlRigAssetSoftReference::LoadSynchronous

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 111 · prototype

```
UE_API UObject * FControlRigAssetSoftReference::LoadSynchronous(bool bForceLoad=false) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34941)

<a id="sym-38556"></a>

## FControlRigAssetSoftReference::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 112 · prototype

```
UE_API FString FControlRigAssetSoftReference::GetName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34935)

<a id="sym-38557"></a>

## FControlRigAssetSoftReference::GetPathName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 113 · prototype

```
UE_API FString FControlRigAssetSoftReference::GetPathName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34936)

<a id="sym-38558"></a>

## FControlRigAssetSoftReference::ToSoftObjectPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 114 · prototype

```
UE_API FSoftObjectPath FControlRigAssetSoftReference::ToSoftObjectPath() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34939)

<a id="sym-38559"></a>

## FControlRigAssetSoftReference::GetVariant

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 115 · prototype

```
UE_API FRigVMVariant FControlRigAssetSoftReference::GetVariant() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34937)

<a id="sym-38560"></a>

## FControlRigAssetSoftReference::LoadStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetReference.h, строка 117 · prototype

```
UE_API FControlRigAssetStrongReference FControlRigAssetSoftReference::LoadStrongReference(bool bForceLoad=false) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34938)

<a id="sym-38561"></a>

## UControlRigShapeLibraryLink::GetShapeLibrary

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 26 · function

```
TSoftObjectPtr<UControlRigShapeLibrary> UControlRigShapeLibraryLink::GetShapeLibrary() const
```

AST · строки 26–26

```
26 Возвращает ShapeLibrary
```

<a id="sym-38562"></a>

## UControlRigShapeLibraryLink::SetShapeLibrary

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 29 · prototype

```
UE_API void UControlRigShapeLibraryLink::SetShapeLibrary(TSoftObjectPtr<UControlRigShapeLibrary> InShapeLibrary)
```

[Разбор связанной реализации](symbols-0035.md#sym-34943)

<a id="sym-38563"></a>

## UControlRigShapeLibraryLink::GetUserData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 31 · prototype

```
UE_API const FUserData * UControlRigShapeLibraryLink::GetUserData(const FString & InPath,FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-38564"></a>

## UControlRigShapeLibraryLink::GetUserDataArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 32 · prototype

```
UE_API const TArray<const FUserData * > & UControlRigShapeLibraryLink::GetUserDataArray(const FString & InParentPath=FString (),FString * OutErrorMessage=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-38565"></a>

## UControlRigShapeLibraryLink::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 34 · prototype

```
UE_API void UControlRigShapeLibraryLink::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34946)

<a id="sym-38566"></a>

## UControlRigShapeLibraryLink::IsPostLoadThreadSafe

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 36 · function

```
bool UControlRigShapeLibraryLink::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-38567"></a>

## UControlRigShapeLibraryLink::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 37 · prototype

```
UE_API void UControlRigShapeLibraryLink::PostLoad()
```

[Разбор связанной реализации](symbols-0035.md#sym-34947)

<a id="sym-38568"></a>

## UControlRigShapeLibraryLink::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 38 · prototype

```
UE_API void UControlRigShapeLibraryLink::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0035.md#sym-34948)

<a id="sym-38569"></a>

## UControlRigShapeLibraryLink::UpdateShapeLibraryCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigAssetUserData.h, строка 40 · prototype

```
UE_API void UControlRigShapeLibraryLink::UpdateShapeLibraryCache() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34949)

<a id="sym-38570"></a>

## UControlRigBlueprintGeneratedClass::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 24 · prototype

```
UE_API void UControlRigBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34951)

Комментарий исходника

```
UObject interface
```

<a id="sym-38571"></a>

## UControlRigBlueprintGeneratedClass::IsControlRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 62 · prototype

```
UE_API bool UControlRigBlueprintGeneratedClass::IsControlRigModule() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34952)

<a id="sym-38572"></a>

## UControlRigBlueprintGeneratedClass::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 65 · prototype

```
UE_API FControlRigAssetStrongReference UControlRigBlueprintGeneratedClass::GetControlRigAssetReference()
```

[Разбор связанной реализации](symbols-0035.md#sym-34953)

Комментарий исходника

```
IControlRigRuntimeAssetInterface implementation
```

<a id="sym-38573"></a>

## UControlRigBlueprintGeneratedClass::GetRigVMHostClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 66 · prototype

```
UE_API UClass * UControlRigBlueprintGeneratedClass::GetRigVMHostClass() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34954)

<a id="sym-38574"></a>

## UControlRigBlueprintGeneratedClass::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 67 · prototype

```
UE_API URigHierarchy * UControlRigBlueprintGeneratedClass::GetHierarchy()
```

[Разбор связанной реализации](symbols-0035.md#sym-34961)

<a id="sym-38575"></a>

## UControlRigBlueprintGeneratedClass::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 68 · prototype

```
UE_API void UControlRigBlueprintGeneratedClass::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

[Разбор связанной реализации](symbols-0035.md#sym-34962)

<a id="sym-38576"></a>

## UControlRigBlueprintGeneratedClass::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 69 · prototype

```
UE_API FModularRigSettings & UControlRigBlueprintGeneratedClass::GetModularRigSettings()
```

[Разбор связанной реализации](symbols-0035.md#sym-34963)

<a id="sym-38577"></a>

## UControlRigBlueprintGeneratedClass::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 70 · prototype

```
UE_API FRigHierarchySettings & UControlRigBlueprintGeneratedClass::GetHierarchySettings()
```

[Разбор связанной реализации](symbols-0035.md#sym-34964)

<a id="sym-38578"></a>

## UControlRigBlueprintGeneratedClass::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 71 · function

```
FRigModuleSettings & UControlRigBlueprintGeneratedClass::GetRigModuleSettings()
```

Границы Ctags · строки 71–71

```
71 Возвращает RigModuleSettings
```

<a id="sym-38579"></a>

## UControlRigBlueprintGeneratedClass::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 72 · function

```
TArray<FModuleReferenceData> & UControlRigBlueprintGeneratedClass::GetModuleReferenceData()
```

Границы Ctags · строки 72–72

```
72 Возвращает ModuleReferenceData
```

<a id="sym-38580"></a>

## UControlRigBlueprintGeneratedClass::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 73 · prototype

```
UE_API FRigInfluenceMapPerEvent & UControlRigBlueprintGeneratedClass::GetInfluences()
```

[Разбор связанной реализации](symbols-0035.md#sym-34965)

<a id="sym-38581"></a>

## UControlRigBlueprintGeneratedClass::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 74 · prototype

```
UE_API FModularRigModel & UControlRigBlueprintGeneratedClass::GetModularRigModel()
```

[Разбор связанной реализации](symbols-0035.md#sym-34966)

<a id="sym-38582"></a>

## UControlRigBlueprintGeneratedClass::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 75 · function

```
void UControlRigBlueprintGeneratedClass::SetControlRigType(EControlRigType & InType)
```

Выполняет присваивание ControlRigType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в ControlRigType значение InType
```

<a id="sym-38583"></a>

## UControlRigBlueprintGeneratedClass::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 76 · function

```
EControlRigType UControlRigBlueprintGeneratedClass::GetControlRigType() const
```

AST · строки 76–76

```
76 Возвращает ControlRigType
```

<a id="sym-38584"></a>

## UControlRigBlueprintGeneratedClass::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 77 · function

```
void UControlRigBlueprintGeneratedClass::SetItemTypeDisplayName(FName & InName)
```

Выполняет присваивание ItemTypeDisplayName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в ItemTypeDisplayName значение InName
```

<a id="sym-38585"></a>

## UControlRigBlueprintGeneratedClass::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 78 · function

```
FName UControlRigBlueprintGeneratedClass::GetItemTypeDisplayName() const
```

AST · строки 78–78

```
78 Возвращает ItemTypeDisplayName
```

<a id="sym-38586"></a>

## UControlRigBlueprintGeneratedClass::GetSupportsInversion

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 79 · function

```
bool & UControlRigBlueprintGeneratedClass::GetSupportsInversion()
```

Границы Ctags · строки 79–79

```
79 Возвращает bSupportsInversion
```

<a id="sym-38587"></a>

## UControlRigBlueprintGeneratedClass::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 80 · function

```
bool & UControlRigBlueprintGeneratedClass::GetSupportsControls()
```

Границы Ctags · строки 80–80

```
80 Возвращает bSupportsControls
```

<a id="sym-38588"></a>

## UControlRigBlueprintGeneratedClass::GetExposesAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 81 · function

```
bool & UControlRigBlueprintGeneratedClass::GetExposesAnimatableControls()
```

Границы Ctags · строки 81–81

```
81 Возвращает bExposesAnimatableControls
```

<a id="sym-38589"></a>

## UControlRigBlueprintGeneratedClass::GetAllowMultipleInstances

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 82 · function

```
bool & UControlRigBlueprintGeneratedClass::GetAllowMultipleInstances()
```

Границы Ctags · строки 82–82

```
82 Возвращает bAllowMultipleInstances
```

<a id="sym-38590"></a>

## UControlRigBlueprintGeneratedClass::GetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 83 · prototype

```
UE_API FRigElementKeyRedirector & UControlRigBlueprintGeneratedClass::GetElementKeyRedirector()
```

[Разбор связанной реализации](symbols-0035.md#sym-34955)

<a id="sym-38591"></a>

## UControlRigBlueprintGeneratedClass::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 84 · prototype

```
UE_API TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRigBlueprintGeneratedClass::GetShapeLibraries()
```

[Разбор связанной реализации](symbols-0035.md#sym-34956)

<a id="sym-38592"></a>

## UControlRigBlueprintGeneratedClass::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 85 · prototype

```
UE_API TMap<FRigElementKey,FRigElementKeyCollection> & UControlRigBlueprintGeneratedClass::GetArrayConnectionMap()
```

[Разбор связанной реализации](symbols-0035.md#sym-34957)

<a id="sym-38593"></a>

## UControlRigBlueprintGeneratedClass::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 86 · prototype

```
UE_API TSoftObjectPtr<UObject> & UControlRigBlueprintGeneratedClass::GetSourceCurveImport()
```

[Разбор связанной реализации](symbols-0035.md#sym-34958)

<a id="sym-38594"></a>

## UControlRigBlueprintGeneratedClass::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 87 · prototype

```
UE_API TSoftObjectPtr<UObject> & UControlRigBlueprintGeneratedClass::GetSourceHierarchyImport()
```

[Разбор связанной реализации](symbols-0035.md#sym-34959)

<a id="sym-38595"></a>

## UControlRigBlueprintGeneratedClass::GetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 88 · function

```
TSoftObjectPtr<USkeletalMesh> UControlRigBlueprintGeneratedClass::GetPreviewSkeletalMesh() const
```

AST · строки 88–88

```
88 Возвращает Cast<USkeletalMesh>(PreviewSkeletalMesh.ResolveObject())
```

<a id="sym-38596"></a>

## UControlRigBlueprintGeneratedClass::SetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 89 · function

```
void UControlRigBlueprintGeneratedClass::SetPreviewSkeletalMesh(TSoftObjectPtr<USkeletalMesh> InMesh)
```

AST · строки 89–89

```
89 Записывает в PreviewSkeletalMesh значение InMesh.Get()
```

<a id="sym-38597"></a>

## UControlRigBlueprintGeneratedClass::GetCDO

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigBlueprintGeneratedClass.h, строка 93 · prototype

```
UControlRig * UControlRigBlueprintGeneratedClass::GetCDO() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34960)

Комментарий исходника

```
Helper to get CDO
```

<a id="sym-38598"></a>

## FControlRigComponentMappedElement::FControlRigComponentMappedElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 54 · function

```
FControlRigComponentMappedElement::FControlRigComponentMappedElement()
```

AST · строки 54–68

```
55 Инициализирует — : ComponentReference(FSoftComponentReference()) , TransformIndex(INDEX_NONE) , TransformName(NAME_None) , ElementType(ERigElementType::Bone) , ElementName(NAME_None) , Direction(EControlRigComponentMapDirection::Output) , Offset(FTransform::Identity) , Weight(1.f) , Space(EControlRigComponentSpace::WorldSpace) , SceneComponent(nullptr) , ElementIndex(INDEX_NONE) , SubIndex(INDEX_NONE)
67 Пустое тело функции.
```

<a id="sym-38599"></a>

## FControlRigComponentMappedElement::GetAnimProxyOnGameThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 117 · prototype

```
FControlRigAnimInstanceProxy * FControlRigComponentMappedElement::GetAnimProxyOnGameThread() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34967)

<a id="sym-38600"></a>

## FControlRigComponentMappedComponent::FControlRigComponentMappedComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 125 · function

```
FControlRigComponentMappedComponent::FControlRigComponentMappedComponent()
```

AST · строки 125–130

```
126 Инициализирует — : Component(nullptr) , ElementName(NAME_None) , ElementType(ERigElementType::Bone) , Direction(EControlRigComponentMapDirection::Output)
130 Пустое тело функции.
```

<a id="sym-38601"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 171 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FControlRigComponentDelegate,UControlRigComponent *,Component)
```

Явное объявление · строки 171–171

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigComponentDelegate,UControlRigComponent *,Component). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-38602"></a>

## UControlRigComponent::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 214 · prototype

```
void UControlRigComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0035.md#sym-34969)

<a id="sym-38603"></a>

## UControlRigComponent::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 215 · prototype

```
void UControlRigComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0035.md#sym-34970)

<a id="sym-38604"></a>

## UControlRigComponent::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 218 · prototype

```
void UControlRigComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0035.md#sym-34971)

<a id="sym-38605"></a>

## UControlRigComponent::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 220 · prototype

```
void UControlRigComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34972)

<a id="sym-38606"></a>

## UControlRigComponent::OnRegister

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 224 · prototype

```
void UControlRigComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0035.md#sym-34973)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-38607"></a>

## UControlRigComponent::OnUnregister

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 225 · prototype

```
void UControlRigComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0035.md#sym-34974)

<a id="sym-38608"></a>

## UControlRigComponent::TickComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 226 · prototype

```
void UControlRigComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0035.md#sym-34975)

<a id="sym-38609"></a>

## UControlRigComponent::CreateSceneProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 230 · prototype

```
FPrimitiveSceneProxy * UControlRigComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0035.md#sym-34976)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-38610"></a>

## UControlRigComponent::CalcBounds

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 231 · prototype

```
FBoxSphereBounds UControlRigComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34977)

<a id="sym-38611"></a>

## UControlRigComponent::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 236 · prototype

```
UControlRig * UControlRigComponent::GetControlRig()
```

[Разбор связанной реализации](symbols-0035.md#sym-34979)

Комментарий исходника

```
Get the ControlRig hosted by this component
```

<a id="sym-38612"></a>

## UControlRigComponent::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 240 · prototype

```
bool UControlRigComponent::CanExecute()
```

[Разбор связанной реализации](symbols-0035.md#sym-34980)

Комментарий исходника

```
Returns true if the Component can execute its Control Rig
```

<a id="sym-38613"></a>

## UControlRigComponent::GetAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 244 · prototype

```
float UControlRigComponent::GetAbsoluteTime() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34981)

Комментарий исходника

```
Get the ControlRig's local time in seconds since its last initialize
```

<a id="sym-38614"></a>

## UControlRigComponent::OnPreInitialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 247 · prototype

```
void UControlRigComponent::OnPreInitialize(UControlRigComponent * Component)
```

Явное объявление · строки 247–247

```
247 Событие UControlRigComponent::OnPreInitialize допускает переопределение в Blueprint. Нативная точка реализации — OnPreInitialize_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0035.md#sym-34982)

<a id="sym-38615"></a>

## UControlRigComponent::OnPostInitialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 250 · prototype

```
void UControlRigComponent::OnPostInitialize(UControlRigComponent * Component)
```

Явное объявление · строки 250–250

```
250 Событие UControlRigComponent::OnPostInitialize допускает переопределение в Blueprint. Нативная точка реализации — OnPostInitialize_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0035.md#sym-34983)

<a id="sym-38616"></a>

## UControlRigComponent::OnPreConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 253 · prototype

```
void UControlRigComponent::OnPreConstruction(UControlRigComponent * Component)
```

Явное объявление · строки 253–253

```
253 Событие UControlRigComponent::OnPreConstruction допускает переопределение в Blueprint. Нативная точка реализации — OnPreConstruction_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0035.md#sym-34984)

<a id="sym-38617"></a>

## UControlRigComponent::OnPostConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 256 · prototype

```
void UControlRigComponent::OnPostConstruction(UControlRigComponent * Component)
```

Явное объявление · строки 256–256

```
256 Событие UControlRigComponent::OnPostConstruction допускает переопределение в Blueprint. Нативная точка реализации — OnPostConstruction_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0035.md#sym-34985)

<a id="sym-38618"></a>

## UControlRigComponent::OnPreForwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 259 · prototype

```
void UControlRigComponent::OnPreForwardsSolve(UControlRigComponent * Component)
```

Явное объявление · строки 259–259

```
259 Событие UControlRigComponent::OnPreForwardsSolve допускает переопределение в Blueprint. Нативная точка реализации — OnPreForwardsSolve_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0035.md#sym-34986)

<a id="sym-38619"></a>

## UControlRigComponent::OnPostForwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 262 · prototype

```
void UControlRigComponent::OnPostForwardsSolve(UControlRigComponent * Component)
```

Явное объявление · строки 262–262

```
262 Событие UControlRigComponent::OnPostForwardsSolve допускает переопределение в Blueprint. Нативная точка реализации — OnPostForwardsSolve_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0035.md#sym-34987)

<a id="sym-38620"></a>

## UControlRigComponent::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 266 · prototype

```
void UControlRigComponent::Initialize()
```

[Разбор связанной реализации](symbols-0035.md#sym-34988)

Комментарий исходника

```
Initializes the rig's memory and calls the construction event
```

<a id="sym-38621"></a>

## UControlRigComponent::Update

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 270 · prototype

```
void UControlRigComponent::Update(float DeltaTime=0.f)
```

[Разбор связанной реализации](symbols-0035.md#sym-34989)

Комментарий исходника

```
Updates and ticks the rig.
```

<a id="sym-38622"></a>

## UControlRigComponent::ClearMappedElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 280 · prototype

```
void UControlRigComponent::ClearMappedElements()
```

[Разбор связанной реализации](symbols-0035.md#sym-34992)

Комментарий исходника

```
Removes all mapped elements from the component
```

<a id="sym-38623"></a>

## UControlRigComponent::SetMappedElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 284 · prototype

```
void UControlRigComponent::SetMappedElements(TArray<FControlRigComponentMappedElement> NewMappedElements)
```

[Разбор связанной реализации](symbols-0035.md#sym-34993)

Комментарий исходника

```
Replaces the mapped elements on the component with the provided array, should not be used before OnPreInitialize Event
```

<a id="sym-38624"></a>

## UControlRigComponent::AddMappedElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 288 · prototype

```
void UControlRigComponent::AddMappedElements(TArray<FControlRigComponentMappedElement> NewMappedElements)
```

[Разбор связанной реализации](symbols-0035.md#sym-34994)

Комментарий исходника

```
Adds the provided mapped elements to the component, should not be used before OnPreInitialize Event
```

<a id="sym-38625"></a>

## UControlRigComponent::AddMappedComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 292 · prototype

```
void UControlRigComponent::AddMappedComponents(TArray<FControlRigComponentMappedComponent> Components)
```

[Разбор связанной реализации](symbols-0035.md#sym-34995)

Комментарий исходника

```
Adds a series of mapped bones to the rig, should not be used before OnPreInitialize Event
```

<a id="sym-38626"></a>

## UControlRigComponent::AddMappedSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 296 · prototype

```
void UControlRigComponent::AddMappedSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,TArray<FControlRigComponentMappedBone> Bones,TArray<FControlRigComponentMappedCurve> Curves,const EControlRigComponentMapDirection InDirection=EControlRigComponentMapDirection::Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34996)

Комментарий исходника

```
Adds a series of mapped bones to the rig, should not be used before OnPreInitialize Event
```

<a id="sym-38627"></a>

## UControlRigComponent::AddMappedCompleteSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 300 · prototype

```
void UControlRigComponent::AddMappedCompleteSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,const EControlRigComponentMapDirection InDirection=EControlRigComponentMapDirection::Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34999)

Комментарий исходника

```
Adds all matching bones to the rig, should not be used before OnPreInitialize Event
```

<a id="sym-38628"></a>

## UControlRigComponent::SetBoneInitialTransformsFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 304 · prototype

```
void UControlRigComponent::SetBoneInitialTransformsFromSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0035.md#sym-35000)

Комментарий исходника

```
Setup the initial transforms / ref pose of the bones based on a skeletal mesh
```

<a id="sym-38629"></a>

## UControlRigComponent::GetElementNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 353 · prototype

```
TArray<FName> UControlRigComponent::GetElementNames(ERigElementType ElementType=ERigElementType::Bone)
```

[Разбор связанной реализации](symbols-0035.md#sym-34990)

Комментарий исходника

```
Returns all of the names for a given element type (Bone, Control, etc)
@param ElementType The type of elements to return the names for

@return all of the names for a given element type (Bone, Control, etc)
```

<a id="sym-38630"></a>

## UControlRigComponent::DoesElementExist

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 363 · prototype

```
bool UControlRigComponent::DoesElementExist(FName Name,ERigElementType ElementType=ERigElementType::Bone)
```

[Разбор связанной реализации](symbols-0035.md#sym-34991)

Комментарий исходника

```
Returns true if an element given a type and name exists in the rig
@param Name The name for the element to look up
@param ElementType The type of element to look up

@return true if the element exists
```

<a id="sym-38631"></a>

## UControlRigComponent::GetBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 373 · prototype

```
FTransform UControlRigComponent::GetBoneTransform(FName BoneName,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35001)

Комментарий исходника

```
Returns the transform of the bone in the requested space 
@param BoneName The name of the bone to retrieve the transform for
@param Space The space to retrieve the transform in

@return the transform of the bone in the requested space
```

<a id="sym-38632"></a>

## UControlRigComponent::GetInitialBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 383 · prototype

```
FTransform UControlRigComponent::GetInitialBoneTransform(FName BoneName,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35002)

Комментарий исходника

```
Returns the initial transform of the bone in the requested space 
@param BoneName The name of the bone to retrieve the transform for
@param Space The space to retrieve the transform in

@return the initial transform of the bone in the requested space
```

<a id="sym-38633"></a>

## UControlRigComponent::SetBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 393 · prototype

```
void UControlRigComponent::SetBoneTransform(FName BoneName,FTransform Transform,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace,float Weight=1.f,bool bPropagateToChildren=true)
```

[Разбор связанной реализации](symbols-0036.md#sym-35003)

Комментарий исходника

```
Sets the transform of the bone in the requested space 
@param BoneName The name of the bone to set the transform for
@param Space The space to set the transform in
@param Weight The weight of how much the change should be applied (0.0 to 1.0)
@param bPropagateToChildren If true the child bones will be moved together with the affected bone
```

<a id="sym-38634"></a>

## UControlRigComponent::SetInitialBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 403 · prototype

```
void UControlRigComponent::SetInitialBoneTransform(FName BoneName,FTransform InitialTransform,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace,bool bPropagateToChildren=false)
```

[Разбор связанной реализации](symbols-0036.md#sym-35004)

Комментарий исходника

```
Sets the initial transform of the bone in the requested space 
@param BoneName The name of the bone to set the transform for
@param InitialTransform The initial transform to set for the bone
@param Space The space to set the transform in
@param bPropagateToChildren If true the child bones will be moved together with the affected bone
```

<a id="sym-38635"></a>

## UControlRigComponent::GetControlBool

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 412 · prototype

```
bool UControlRigComponent::GetControlBool(FName ControlName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35005)

Комментарий исходника

```
Returns the value of a bool control 
@param ControlName The name of the control to retrieve the value for

@return The bool value of the control
```

<a id="sym-38636"></a>

## UControlRigComponent::GetControlFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 421 · prototype

```
float UControlRigComponent::GetControlFloat(FName ControlName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35006)

Комментарий исходника

```
Returns the value of a float control 
@param ControlName The name of the control to retrieve the value for

@return The float value of the control
```

<a id="sym-38637"></a>

## UControlRigComponent::GetControlInt

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 430 · prototype

```
int32 UControlRigComponent::GetControlInt(FName ControlName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35007)

Комментарий исходника

```
Returns the value of an integer control 
@param ControlName The name of the control to retrieve the value for

@return The int32 value of the control
```

<a id="sym-38638"></a>

## UControlRigComponent::GetControlVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 439 · prototype

```
FVector2D UControlRigComponent::GetControlVector2D(FName ControlName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35008)

Комментарий исходника

```
Returns the value of a Vector3D control 
@param ControlName The name of the control to retrieve the value for

@return The Vector3D value of the control
```

<a id="sym-38639"></a>

## UControlRigComponent::GetControlPosition

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 449 · prototype

```
FVector UControlRigComponent::GetControlPosition(FName ControlName,EControlRigComponentSpace Space=EControlRigComponentSpace::LocalSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35009)

Комментарий исходника

```
Returns the value of a position control 
@param ControlName The name of the control to retrieve the value for
@param Space The space to retrieve the control's value in

@return The position value of the control
```

<a id="sym-38640"></a>

## UControlRigComponent::GetControlRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 459 · prototype

```
FRotator UControlRigComponent::GetControlRotator(FName ControlName,EControlRigComponentSpace Space=EControlRigComponentSpace::LocalSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35010)

Комментарий исходника

```
Returns the value of a rotator control 
@param ControlName The name of the control to retrieve the value for
@param Space The space to retrieve the control's value in

@return The rotator value of the control
```

<a id="sym-38641"></a>

## UControlRigComponent::GetControlScale

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 469 · prototype

```
FVector UControlRigComponent::GetControlScale(FName ControlName,EControlRigComponentSpace Space=EControlRigComponentSpace::LocalSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35011)

Комментарий исходника

```
Returns the value of a scale control 
@param ControlName The name of the control to retrieve the value for
@param Space The space to retrieve the control's value in

@return The scale value of the control
```

<a id="sym-38642"></a>

## UControlRigComponent::GetControlTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 479 · prototype

```
FTransform UControlRigComponent::GetControlTransform(FName ControlName,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35012)

Комментарий исходника

```
Returns the value of a transform control 
@param ControlName The name of the control to retrieve the value for
@param Space The space to retrieve the control's value in

@return The transform value of the control
```

<a id="sym-38643"></a>

## UControlRigComponent::SetControlBool

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 487 · prototype

```
void UControlRigComponent::SetControlBool(FName ControlName,bool Value)
```

[Разбор связанной реализации](symbols-0036.md#sym-35013)

Комментарий исходника

```
Sets the value of a bool control 
@param ControlName The name of the control to set
@param Value The new value for the control
```

<a id="sym-38644"></a>

## UControlRigComponent::SetControlFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 495 · prototype

```
void UControlRigComponent::SetControlFloat(FName ControlName,float Value)
```

[Разбор связанной реализации](symbols-0036.md#sym-35014)

Комментарий исходника

```
Sets the value of a float control 
@param ControlName The name of the control to set
@param Value The new value for the control
```

<a id="sym-38645"></a>

## UControlRigComponent::SetControlInt

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 503 · prototype

```
void UControlRigComponent::SetControlInt(FName ControlName,int32 Value)
```

[Разбор связанной реализации](symbols-0036.md#sym-35015)

Комментарий исходника

```
Sets the value of an integer control 
@param ControlName The name of the control to set
@param Value The new value for the control
```

<a id="sym-38646"></a>

## UControlRigComponent::SetControlVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 511 · prototype

```
void UControlRigComponent::SetControlVector2D(FName ControlName,FVector2D Value)
```

[Разбор связанной реализации](symbols-0036.md#sym-35016)

Комментарий исходника

```
Sets the value of a vector2D control 
@param ControlName The name of the control to set
@param Value The new value for the control
```

<a id="sym-38647"></a>

## UControlRigComponent::SetControlPosition

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 520 · prototype

```
void UControlRigComponent::SetControlPosition(FName ControlName,FVector Value,EControlRigComponentSpace Space=EControlRigComponentSpace::LocalSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35017)

Комментарий исходника

```
Sets the value of a position control 
@param ControlName The name of the control to set
@param Value The new value for the control
@param Space The space to set the value in
```

<a id="sym-38648"></a>

## UControlRigComponent::SetControlRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 529 · prototype

```
void UControlRigComponent::SetControlRotator(FName ControlName,FRotator Value,EControlRigComponentSpace Space=EControlRigComponentSpace::LocalSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35018)

Комментарий исходника

```
Sets the value of a rotator control 
@param ControlName The name of the control to set
@param Value The new value for the control
@param Space The space to set the value in
```

<a id="sym-38649"></a>

## UControlRigComponent::SetControlScale

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 538 · prototype

```
void UControlRigComponent::SetControlScale(FName ControlName,FVector Value,EControlRigComponentSpace Space=EControlRigComponentSpace::LocalSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35019)

Комментарий исходника

```
Sets the value of a scale control 
@param ControlName The name of the control to set
@param Value The new value for the control
@param Space The space to set the value in
```

<a id="sym-38650"></a>

## UControlRigComponent::SetControlTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 547 · prototype

```
void UControlRigComponent::SetControlTransform(FName ControlName,FTransform Value,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35020)

Комментарий исходника

```
Sets the value of a transform control 
@param ControlName The name of the control to set
@param Value The new value for the control
@param Space The space to set the value in
```

<a id="sym-38651"></a>

## UControlRigComponent::GetControlOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 558 · prototype

```
FTransform UControlRigComponent::GetControlOffset(FName ControlName,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35021)

Комментарий исходника

```
Returns the offset transform of a control 
@param ControlName The name of the control to retrieve the offset transform for
@param Space The space to retrieve the offset transform in

@return The offset transform of a control
```

<a id="sym-38652"></a>

## UControlRigComponent::SetControlOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 567 · prototype

```
void UControlRigComponent::SetControlOffset(FName ControlName,FTransform OffsetTransform,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35022)

Комментарий исходника

```
Sets the offset transform of a control 
@param ControlName The name of the control to set
@param OffsetTransform The new offset trasnform for the control
@param Space The space to set the offset transform in
```

<a id="sym-38653"></a>

## UControlRigComponent::GetSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 577 · prototype

```
FTransform UControlRigComponent::GetSpaceTransform(FName SpaceName,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35023)

Комментарий исходника

```
Returns the transform of the space in the requested space 
@param SpaceName The name of the space to retrieve the transform for
@param Space The space to retrieve the transform in

@return the transform of the space in the requested space
```

<a id="sym-38654"></a>

## UControlRigComponent::GetInitialSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 587 · prototype

```
FTransform UControlRigComponent::GetInitialSpaceTransform(FName SpaceName,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35024)

Комментарий исходника

```
Returns the initial transform of the space in the requested space 
@param SpaceName The name of the space to retrieve the transform for
@param Space The space to retrieve the transform in

@return the initial transform of the space in the requested space
```

<a id="sym-38655"></a>

## UControlRigComponent::SetInitialSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 595 · prototype

```
void UControlRigComponent::SetInitialSpaceTransform(FName SpaceName,FTransform InitialTransform,EControlRigComponentSpace Space=EControlRigComponentSpace::RigSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35025)

Комментарий исходника

```
Sets the transform of the space in the requested space 
@param SpaceName The name of the space to set the transform for
@param Space The space to set the transform in
```

<a id="sym-38656"></a>

## UControlRigComponent::DECLARE_EVENT_OneParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 597 · prototype

```
UControlRigComponent::DECLARE_EVENT_OneParam(UControlRigComponent,FControlRigComponentEvent,class UControlRigComponent *)
```

Явное объявление · строки 597–597

```
Объявляет событие. Аргументы объявления — (UControlRigComponent,FControlRigComponentEvent,class UControlRigComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-38657"></a>

## UControlRigComponent::OnControlRigCreated

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 598 · function

```
FControlRigComponentEvent & UControlRigComponent::OnControlRigCreated()
```

Границы Ctags · строки 598–598

```
598 Возвращает ControlRigCreatedEvent
```

<a id="sym-38658"></a>

## UControlRigComponent::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 601 · prototype

```
void UControlRigComponent::SetControlRig(UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0036.md#sym-35027)

<a id="sym-38659"></a>

## UControlRigComponent::SetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 604 · prototype

```
void UControlRigComponent::SetControlRigClass(TSubclassOf<UControlRig> InControlRigClass)
```

[Разбор связанной реализации](symbols-0036.md#sym-35028)

<a id="sym-38660"></a>

## UControlRigComponent::SetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 607 · prototype

```
void UControlRigComponent::SetControlRigAssetReference(FControlRigAssetStrongReference InControlRigAssetReference)
```

[Разбор связанной реализации](symbols-0036.md#sym-35029)

<a id="sym-38661"></a>

## UControlRigComponent::SetObjectBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 610 · prototype

```
void UControlRigComponent::SetObjectBinding(UObject * InObjectToBind)
```

[Разбор связанной реализации](symbols-0036.md#sym-35030)

<a id="sym-38662"></a>

## UControlRigComponent::FCachedSkeletalMeshComponentSettings::FCachedSkeletalMeshComponentSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 620 · function

```
UControlRigComponent::FCachedSkeletalMeshComponentSettings::FCachedSkeletalMeshComponentSettings()
```

AST · строки 620–624

```
622 Записывает в AnimInstanceClass значение AnimClass = nullptr
623 Записывает в bCanEverTick значение false
```

<a id="sym-38663"></a>

## UControlRigComponent::FCachedSkeletalMeshComponentSettings::FCachedSkeletalMeshComponentSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 626 · function

```
UControlRigComponent::FCachedSkeletalMeshComponentSettings::FCachedSkeletalMeshComponentSettings(USkeletalMeshComponent * InComponent)
```

AST · строки 626–635

```
628 Записывает в AnimInstanceClass значение nullptr
629 Если (UAnimInstance* AnimInstance = InComponent->GetAnimInstance())
631   Записывает в AnimInstanceClass значение AnimInstance->GetClass()
633 Записывает в AnimClass значение InComponent->GetAnimClass()
634 Записывает в bCanEverTick значение InComponent->PrimaryComponentTick.bCanEverTick
```

<a id="sym-38664"></a>

## UControlRigComponent::FCachedSkeletalMeshComponentSettings::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 637 · function

```
void UControlRigComponent::FCachedSkeletalMeshComponentSettings::Apply(USkeletalMeshComponent * InComponent)
```

AST · строки 637–641

```
639 Вызывает InComponent->SetAnimInstanceClass(AnimInstanceClass)
640 Записывает в InComponent->PrimaryComponentTick.bCanEverTick значение bCanEverTick
```

<a id="sym-38665"></a>

## UControlRigComponent::SetupControlRigIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 644 · prototype

```
UControlRig * UControlRigComponent::SetupControlRigIfRequired()
```

[Разбор связанной реализации](symbols-0036.md#sym-35026)

<a id="sym-38666"></a>

## UControlRigComponent::ValidateMappingData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 645 · prototype

```
void UControlRigComponent::ValidateMappingData()
```

[Разбор связанной реализации](symbols-0036.md#sym-35031)

<a id="sym-38667"></a>

## UControlRigComponent::TransferInputs

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 646 · prototype

```
void UControlRigComponent::TransferInputs()
```

[Разбор связанной реализации](symbols-0036.md#sym-35032)

<a id="sym-38668"></a>

## UControlRigComponent::TransferOutputs

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 647 · prototype

```
void UControlRigComponent::TransferOutputs()
```

[Разбор связанной реализации](symbols-0036.md#sym-35033)

<a id="sym-38669"></a>

## UControlRigComponent::GetComponentNameWithinActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 648 · prototype

```
FName UControlRigComponent::GetComponentNameWithinActor(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35034)

<a id="sym-38670"></a>

## UControlRigComponent::HandleControlRigInitializedEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 650 · prototype

```
void UControlRigComponent::HandleControlRigInitializedEvent(URigVMHost * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35035)

<a id="sym-38671"></a>

## UControlRigComponent::HandleControlRigPreConstructionEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 651 · prototype

```
void UControlRigComponent::HandleControlRigPreConstructionEvent(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35036)

<a id="sym-38672"></a>

## UControlRigComponent::HandleControlRigPostConstructionEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 652 · prototype

```
void UControlRigComponent::HandleControlRigPostConstructionEvent(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35037)

<a id="sym-38673"></a>

## UControlRigComponent::HandleControlRigPreForwardsSolveEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 653 · prototype

```
void UControlRigComponent::HandleControlRigPreForwardsSolveEvent(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35038)

<a id="sym-38674"></a>

## UControlRigComponent::HandleControlRigPostForwardsSolveEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 654 · prototype

```
void UControlRigComponent::HandleControlRigPostForwardsSolveEvent(UControlRig * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35039)

<a id="sym-38675"></a>

## UControlRigComponent::HandleControlRigExecutedEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 655 · prototype

```
void UControlRigComponent::HandleControlRigExecutedEvent(URigVMHost * InControlRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35040)

<a id="sym-38676"></a>

## UControlRigComponent::ConvertTransformToRigSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 657 · prototype

```
void UControlRigComponent::ConvertTransformToRigSpace(FTransform & InOutTransform,EControlRigComponentSpace FromSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35041)

<a id="sym-38677"></a>

## UControlRigComponent::ConvertTransformFromRigSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 658 · prototype

```
void UControlRigComponent::ConvertTransformFromRigSpace(FTransform & InOutTransform,EControlRigComponentSpace ToSpace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35042)

<a id="sym-38678"></a>

## UControlRigComponent::EnsureCalledOutsideOfBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 660 · prototype

```
bool UControlRigComponent::EnsureCalledOutsideOfBracket(const TCHAR * InCallingFunctionName=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35043)

<a id="sym-38679"></a>

## UControlRigComponent::ReportError

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 661 · prototype

```
void UControlRigComponent::ReportError(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0036.md#sym-35044)

<a id="sym-38680"></a>

## UControlRigComponent::HasTickDependency

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 665 · prototype

```
bool UControlRigComponent::HasTickDependency(const UObject * InDependent,const UObject * InDependency,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35045)

<a id="sym-38681"></a>

## UControlRigComponent::AllowsTickDependency

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 666 · prototype

```
bool UControlRigComponent::AllowsTickDependency(const UObject * InDependent,const UObject * InDependency,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35047)

<a id="sym-38682"></a>

## UControlRigComponent::HasTickDependency_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 670 · prototype

```
bool UControlRigComponent::HasTickDependency_Impl(const UObject * InDependent,const UObject * InDependency,TSet<const UObject * > & InOutVisited,FString * OutErrorMessage)
```

[Разбор связанной реализации](symbols-0036.md#sym-35046)

<a id="sym-38683"></a>

## FControlRigSceneProxy::GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 703 · prototype

```
SIZE_T FControlRigSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35049)

<a id="sym-38684"></a>

## FControlRigSceneProxy::FControlRigSceneProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 704 · prototype

```
FControlRigSceneProxy::FControlRigSceneProxy(const UControlRigComponent * InComponent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35048)

<a id="sym-38685"></a>

## FControlRigSceneProxy::GetDynamicMeshElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 706 · prototype

```
void FControlRigSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35050)

<a id="sym-38686"></a>

## FControlRigSceneProxy::GetViewRelevance

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 713 · prototype

```
FPrimitiveViewRelevance FControlRigSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35052)

Комментарий исходника

```
Returns a struct that describes to the renderer when to draw this proxy.
@param		Scene view to use to determine our relevence.
 @return		View relevance struct
```

<a id="sym-38687"></a>

## FControlRigSceneProxy::GetMemoryFootprint

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 714 · prototype

```
uint32 FControlRigSceneProxy::GetMemoryFootprint(void) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35053)

<a id="sym-38688"></a>

## FControlRigSceneProxy::GetAllocatedSize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigComponent.h, строка 715 · prototype

```
uint32 FControlRigSceneProxy::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35054)

<a id="sym-38689"></a>

## AControlRigControlActor::AControlRigControlActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 26 · prototype

```
UE_API AControlRigControlActor::AControlRigControlActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0036.md#sym-35055)

<a id="sym-38690"></a>

## AControlRigControlActor::~AControlRigControlActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 27 · prototype

```
UE_API AControlRigControlActor::~AControlRigControlActor()
```

[Разбор связанной реализации](symbols-0036.md#sym-35056)

<a id="sym-38691"></a>

## AControlRigControlActor::Tick

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 29 · prototype

```
UE_API void AControlRigControlActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0036.md#sym-35060)

Комментарий исходника

```
AACtor overrides
```

<a id="sym-38692"></a>

## AControlRigControlActor::BeginPlay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 30 · function

```
void AControlRigControlActor::BeginPlay()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает Clear()
```

<a id="sym-38693"></a>

## AControlRigControlActor::EndPlay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 31 · prototype

```
UE_API void AControlRigControlActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0036.md#sym-35063)

<a id="sym-38694"></a>

## AControlRigControlActor::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 32 · prototype

```
UE_API void AControlRigControlActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0036.md#sym-35064)

<a id="sym-38695"></a>

## AControlRigControlActor::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 35 · prototype

```
UE_API void AControlRigControlActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35059)

<a id="sym-38696"></a>

## AControlRigControlActor::ShouldTickIfViewportsOnly

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 36 · function

```
bool AControlRigControlActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-38697"></a>

## AControlRigControlActor::IsSelectable

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 37 · function

```
bool AControlRigControlActor::IsSelectable() const
```

AST · строки 37–37

```
37 Возвращает bIsSelectable
```

<a id="sym-38698"></a>

## AControlRigControlActor::ResetControlActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 62 · prototype

```
UE_API void AControlRigControlActor::ResetControlActor()
```

[Разбор связанной реализации](symbols-0036.md#sym-35062)

<a id="sym-38699"></a>

## AControlRigControlActor::Clear

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 65 · prototype

```
UE_API void AControlRigControlActor::Clear()
```

[Разбор связанной реализации](symbols-0036.md#sym-35061)

<a id="sym-38700"></a>

## AControlRigControlActor::Refresh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 68 · prototype

```
UE_API void AControlRigControlActor::Refresh()
```

[Разбор связанной реализации](symbols-0036.md#sym-35065)

<a id="sym-38701"></a>

## AControlRigControlActor::RemoveUnbindDelegate

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 94 · prototype

```
UE_API void AControlRigControlActor::RemoveUnbindDelegate() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35057)

<a id="sym-38702"></a>

## AControlRigControlActor::HandleControlRigUnbind

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigControlActor.h, строка 96 · prototype

```
UE_API void AControlRigControlActor::HandleControlRigUnbind()
```

[Разбор связанной реализации](symbols-0036.md#sym-35058)

<a id="sym-38703"></a>

## FControlShapeActorCreationParam::FControlShapeActorCreationParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 24 · function

```
FControlShapeActorCreationParam::FControlShapeActorCreationParam()
```

AST · строки 24–41

```
25 Инициализирует — : ManipObj(nullptr) , ControlRigIndex(INDEX_NONE) , ControlRig(nullptr) , ControlName(NAME_None) , ShapeName(NAME_None) , SpawnTransform(FTransform::Identity) , ShapeTransform(FTransform::Identity) , MeshTransform(FTransform::Identity) , Material(nullptr) , ColorParameterName(NAME_None) , Color(FLinearColor::Red) , bSelectable(true) , HoveredParameterName(NAME_None) , HoveredColorParameterName(NAME_None) , HoveredColor(1.f,1.f,0.f, 0.25f)
40 Пустое тело функции.
```

<a id="sym-38704"></a>

## AControlRigShapeActor::AControlRigShapeActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 78 · prototype

```
UE_API AControlRigShapeActor::AControlRigShapeActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0036.md#sym-35068)

<a id="sym-38705"></a>

## AControlRigShapeActor::SetEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 114 · function

```
void AControlRigShapeActor::SetEnabled(bool bInEnabled)
```

Передаёт управление SetSelectable с аргументами bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает SetSelectable(bInEnabled)
```

<a id="sym-38706"></a>

## AControlRigShapeActor::IsEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 118 · function

```
bool AControlRigShapeActor::IsEnabled() const
```

Возвращает результат IsSelectable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает IsSelectable()
```

<a id="sym-38707"></a>

## AControlRigShapeActor::SetSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 122 · prototype

```
UE_API void AControlRigShapeActor::SetSelected(bool bInSelected)
```

[Разбор связанной реализации](symbols-0036.md#sym-35074)

Комментарий исходника

```
Set the control to be selected/unselected
```

<a id="sym-38708"></a>

## AControlRigShapeActor::IsSelectedInEditor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 126 · prototype

```
UE_API bool AControlRigShapeActor::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35075)

Комментарий исходника

```
Get whether the control is selected/unselected
```

<a id="sym-38709"></a>

## AControlRigShapeActor::IsSelectable

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 129 · prototype

```
UE_API bool AControlRigShapeActor::IsSelectable() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35076)

Комментарий исходника

```
Get wether the control is selectable/unselectable
```

<a id="sym-38710"></a>

## AControlRigShapeActor::SetSelectable

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 133 · prototype

```
UE_API void AControlRigShapeActor::SetSelectable(bool bInSelectable)
```

[Разбор связанной реализации](symbols-0036.md#sym-35077)

Комментарий исходника

```
Set the control to be selected/unselected
```

<a id="sym-38711"></a>

## AControlRigShapeActor::SetHovered

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 137 · prototype

```
UE_API void AControlRigShapeActor::SetHovered(bool bInHovered)
```

[Разбор связанной реализации](symbols-0036.md#sym-35078)

Комментарий исходника

```
Set the control to be hovered
```

<a id="sym-38712"></a>

## AControlRigShapeActor::IsHovered

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 141 · prototype

```
UE_API bool AControlRigShapeActor::IsHovered() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35079)

Комментарий исходника

```
Get whether the control is hovered
```

<a id="sym-38713"></a>

## AControlRigShapeActor::SetHoveredColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 144 · prototype

```
UE_API void AControlRigShapeActor::SetHoveredColor(const FLinearColor & InColor,const bool bForce=false)
```

[Разбор связанной реализации](symbols-0036.md#sym-35080)

Комментарий исходника

```
changes the hovered color
```

<a id="sym-38714"></a>

## AControlRigShapeActor::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 147 · function

```
FRigElementKey AControlRigShapeActor::GetElementKey() const
```

Возвращает результат FRigElementKey с аргументами ControlName, ERigElementType::Control. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает FRigElementKey(ControlName, ERigElementType::Control)
```

<a id="sym-38715"></a>

## AControlRigShapeActor::TickControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 150 · function

```
void AControlRigShapeActor::TickControl()
```

Границы Ctags · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-38716"></a>

## AControlRigShapeActor::SetShapeColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 153 · prototype

```
UE_API void AControlRigShapeActor::SetShapeColor(const FLinearColor & InColor,const bool bForce=false)
```

[Разбор связанной реализации](symbols-0036.md#sym-35081)

Комментарий исходника

```
changes the shape color
```

<a id="sym-38717"></a>

## AControlRigShapeActor::OnTransformChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 157 · prototype

```
UE_API void AControlRigShapeActor::OnTransformChanged(const FTransform & NewTransform)
```

Явное объявление · строки 157–157

```
157 Объявляет событие AControlRigShapeActor::OnTransformChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-38718"></a>

## AControlRigShapeActor::OnEnabledChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 161 · prototype

```
UE_API void AControlRigShapeActor::OnEnabledChanged(bool bIsEnabled)
```

Явное объявление · строки 161–161

```
161 Объявляет событие AControlRigShapeActor::OnEnabledChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-38719"></a>

## AControlRigShapeActor::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 165 · prototype

```
UE_API void AControlRigShapeActor::OnSelectionChanged(bool bIsSelected)
```

Явное объявление · строки 165–165

```
165 Объявляет событие AControlRigShapeActor::OnSelectionChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-38720"></a>

## AControlRigShapeActor::OnHoveredChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 169 · prototype

```
UE_API void AControlRigShapeActor::OnHoveredChanged(bool bIsSelected)
```

Явное объявление · строки 169–169

```
169 Объявляет событие AControlRigShapeActor::OnHoveredChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-38721"></a>

## AControlRigShapeActor::OnManipulatingChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 173 · prototype

```
UE_API void AControlRigShapeActor::OnManipulatingChanged(bool bIsManipulating)
```

Явное объявление · строки 173–173

```
173 Объявляет событие AControlRigShapeActor::OnManipulatingChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-38722"></a>

## AControlRigShapeActor::SetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 178 · prototype

```
UE_API void AControlRigShapeActor::SetGlobalTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0036.md#sym-35089)

Комментарий исходника

```
this returns root component transform based on attach
when there is no attach, it is based on 0
```

<a id="sym-38723"></a>

## AControlRigShapeActor::GetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 181 · prototype

```
UE_API FTransform AControlRigShapeActor::GetGlobalTransform() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35090)

<a id="sym-38724"></a>

## AControlRigShapeActor::UpdateControlSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 184 · prototype

```
UE_API bool AControlRigShapeActor::UpdateControlSettings(ERigHierarchyNotification InNotif,UControlRig * InControlRig,const FRigControlElement * InControlElement,bool bHideManipulators,bool bIsInLevelEditor)
```

[Разбор связанной реализации](symbols-0036.md#sym-35082)

Комментарий исходника

```
try to update the actor with the latest settings
```

<a id="sym-38725"></a>

## AControlRigShapeActor::GetProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 205 · function

```
ComponentType * AControlRigShapeActor::GetProxyComponent(UObject * InShapeProxy,EProxyUpdateType * OutUpdate=nullptr)
```

AST · строки 205–213

```
207 Объявляет — const EProxyUpdateType& ProxyUpdate = EnsureProxyComponent(InShapeProxy);
208 Если (OutUpdate)
210   Записывает в (*OutUpdate) значение ProxyUpdate
212 Возвращает Cast<ComponentType>(ProxyComponent.Get())
```

<a id="sym-38726"></a>

## AControlRigShapeActor::EnsureProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 236 · prototype

```
UE_API EProxyUpdateType AControlRigShapeActor::EnsureProxyComponent(UObject * InShapeProxy)
```

[Разбор связанной реализации](symbols-0036.md#sym-35069)

Комментарий исходника

```
Create or update a shape proxy component given the provided shape proxy object.
If the shape proxy object is not supported, the current proxy component will be removed.
```

<a id="sym-38727"></a>

## AControlRigShapeActor::RemoveProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 239 · prototype

```
EProxyUpdateType AControlRigShapeActor::RemoveProxyComponent()
```

[Разбор связанной реализации](symbols-0036.md#sym-35070)

Комментарий исходника

```
Removes the current shape proxy component.
```

<a id="sym-38728"></a>

## AControlRigShapeActor::AllocateProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 242 · prototype

```
EProxyUpdateType AControlRigShapeActor::AllocateProxyComponent(UObject * InShapeProxy)
```

[Разбор связанной реализации](symbols-0036.md#sym-35071)

Комментарий исходника

```
Allocate a new shape proxy component.
```

<a id="sym-38729"></a>

## AControlRigShapeActor::UpdateProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 245 · prototype

```
EProxyUpdateType AControlRigShapeActor::UpdateProxyComponent(UObject * InShapeProxy) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35072)

Комментарий исходника

```
Updates the current shape proxy component.
```

<a id="sym-38730"></a>

## AControlRigShapeActor::GetProxyMaterial

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 248 · prototype

```
UMaterialInstanceDynamic * AControlRigShapeActor::GetProxyMaterial() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35073)

Комментарий исходника

```
Returns the first material instance of the proxy component.
```

<a id="sym-38731"></a>

## FControlRigShapeHelper::CreateShapeActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 256 · prototype

```
AControlRigShapeActor * FControlRigShapeHelper::CreateShapeActor(UWorld * InWorld,UStaticMesh * InStaticMesh,const FControlShapeActorCreationParam & CreationParam)
```

[Разбор связанной реализации](symbols-0036.md#sym-35084)

<a id="sym-38732"></a>

## FControlRigShapeHelper::CreateShapeActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 257 · prototype

```
AControlRigShapeActor * FControlRigShapeHelper::CreateShapeActor(UWorld * InWorld,TSubclassOf<AControlRigShapeActor> InClass,const FControlShapeActorCreationParam & CreationParam)
```

[Разбор связанной реализации](symbols-0036.md#sym-35085)

<a id="sym-38733"></a>

## FControlRigShapeHelper::CreateDefaultShapeActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 258 · prototype

```
AControlRigShapeActor * FControlRigShapeHelper::CreateDefaultShapeActor(UWorld * InWorld,const FControlShapeActorCreationParam & CreationParam)
```

[Разбор связанной реализации](symbols-0036.md#sym-35086)

<a id="sym-38734"></a>

## FControlRigShapeHelper::GetDefaultSpawnParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoActor.h, строка 260 · prototype

```
const FActorSpawnParameters & FControlRigShapeHelper::GetDefaultSpawnParameter()
```

[Разбор связанной реализации](symbols-0036.md#sym-35083)

<a id="sym-38735"></a>

## FControlRigShapeDefinition::FControlRigShapeDefinition

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 21 · function

```
GENERATED_USTRUCT_BODY () FControlRigShapeDefinition::FControlRigShapeDefinition()
```

AST · строки 21–25

```
23 Записывает в ShapeName значение TEXT("Default")
24 Записывает в Transform значение FTransform::Identity
```

<a id="sym-38736"></a>

## FControlRigShapeDefinition::GetShapeProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 46 · function

```
ProxyType * FControlRigShapeDefinition::GetShapeProxy(const bool bLoadPending=true) const
```

AST · строки 46–49

```
48 Возвращает Cast<ProxyType>(GetShapeProxyObject(bLoadPending))
```

<a id="sym-38737"></a>

## FControlRigShapeDefinition::GetShapeProxyObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 54 · prototype

```
UObject * FControlRigShapeDefinition::GetShapeProxyObject(const bool bLoadPending=true) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35098)

Комментарий исходника

```
Returns the shape proxy object. (forcing the loading of the soft object pointer if bLoadPending is true)
```

<a id="sym-38738"></a>

## UControlRigShapeLibrary::UControlRigShapeLibrary

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 64 · prototype

```
UControlRigShapeLibrary::UControlRigShapeLibrary()
```

[Разбор связанной реализации](symbols-0036.md#sym-35091)

<a id="sym-38739"></a>

## UControlRigShapeLibrary::GetShapeByName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 87 · prototype

```
const FControlRigShapeDefinition * UControlRigShapeLibrary::GetShapeByName(const FName & InName,bool bUseDefaultIfNotFound=false) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35094)

<a id="sym-38740"></a>

## UControlRigShapeLibrary::GetShapeByName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 88 · prototype

```
const FControlRigShapeDefinition * UControlRigShapeLibrary::GetShapeByName(const FName & InName,const TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & InShapeLibraries,const TMap<FString,FString> & InLibraryNameMap,bool bUseDefaultIfNotFound=true)
```

[Разбор связанной реализации](symbols-0036.md#sym-35095)

<a id="sym-38741"></a>

## UControlRigShapeLibrary::GetShapeName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 89 · prototype

```
const FString UControlRigShapeLibrary::GetShapeName(const UControlRigShapeLibrary * InShapeLibrary,bool bUseNameSpace,const TMap<FString,FString> & InLibraryNameMap,const FControlRigShapeDefinition & InShape)
```

[Разбор связанной реализации](symbols-0036.md#sym-35096)

<a id="sym-38742"></a>

## UControlRigShapeLibrary::PostEditChangeChainProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 94 · prototype

```
void UControlRigShapeLibrary::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35093)

Комментарий исходника

```
UObject interface
```

<a id="sym-38743"></a>

## UControlRigShapeLibrary::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 99 · prototype

```
void UControlRigShapeLibrary::PostLoad()
```

[Разбор связанной реализации](symbols-0036.md#sym-35092)

Комментарий исходника

```
UObject interface
```

<a id="sym-38744"></a>

## UControlRigShapeLibrary::GetUpdatedNameList

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 103 · prototype

```
const TArray<FName> UControlRigShapeLibrary::GetUpdatedNameList(bool bReset=false)
```

[Разбор связанной реализации](symbols-0036.md#sym-35097)

<a id="sym-38745"></a>

## FShapeProxyComponentProviderRegistry::~FShapeProxyComponentProviderRegistry

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 117 · prototype

```
FShapeProxyComponentProviderRegistry::~FShapeProxyComponentProviderRegistry()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-38746"></a>

## FShapeProxyComponentProviderRegistry::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 120 · prototype

```
FShapeProxyComponentProviderRegistry & FShapeProxyComponentProviderRegistry::Get()
```

[Разбор связанной реализации](symbols-0036.md#sym-35099)

Комментарий исходника

```
Get the singleton registry object.
```

<a id="sym-38747"></a>

## FShapeProxyComponentProviderRegistry::RegisterProvider

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 130 · function

```
void FShapeProxyComponentProviderRegistry::RegisterProvider(FCreateFunction && CreateFunction,FUpdateFunction && UpdateFunction)
```

AST · строки 130–140

```
132 Операция — static_assert(TIsDerivedFrom<ProxyType, UObject>::Value, "The template class ProxyType must be a subclass of UObject.");
135 Операция — static_assert(TIsDerivedFrom<ComponentType, UPrimitiveComponent>::Value, "The template class ComponentType must be a subclass of UPrimitiveComponent.");
138 Вызывает ShapeProxyToComponent.Emplace(ProxyType::StaticClass(), ComponentType::StaticClass())
139 Вызывает ProxyComponentFunctions.Emplace(ProxyType::StaticClass(), {MoveTemp(CreateFunction), MoveTemp(UpdateFunction)})
```

<a id="sym-38748"></a>

## FShapeProxyComponentProviderRegistry::IsShapeProxySupported

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 143 · prototype

```
bool FShapeProxyComponentProviderRegistry::IsShapeProxySupported(const UClass * InProxyClass) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35105)

Комментарий исходника

```
Whether this proxy class is supported to represent a control shape.
```

<a id="sym-38749"></a>

## FShapeProxyComponentProviderRegistry::GetProxyComponentClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 146 · prototype

```
const UClass * FShapeProxyComponentProviderRegistry::GetProxyComponentClass(const UClass * InProxyClass) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35106)

Комментарий исходника

```
Get the component class associated with this proxy class if any.
```

<a id="sym-38750"></a>

## FShapeProxyComponentProviderRegistry::GetNewProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 149 · prototype

```
UPrimitiveComponent * FShapeProxyComponentProviderRegistry::GetNewProxyComponent(UObject * InProxy,UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35107)

Комментарий исходника

```
Create a new component given the proxy object if supported.
```

<a id="sym-38751"></a>

## FShapeProxyComponentProviderRegistry::UpdateProxyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 152 · prototype

```
bool FShapeProxyComponentProviderRegistry::UpdateProxyComponent(UObject * InProxy,UObject * InComponent) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35108)

Комментарий исходника

```
Update the component with the proxy object if supported.
```

<a id="sym-38752"></a>

## FShapeProxyComponentProviderRegistry::RegisterDefaultProviders

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 155 · prototype

```
void FShapeProxyComponentProviderRegistry::RegisterDefaultProviders()
```

[Разбор связанной реализации](symbols-0036.md#sym-35100)

Комментарий исходника

```
Registers proxy objects supported by default (UStaticMesh and USkeletalMesh for now).
```

<a id="sym-38753"></a>

## FShapeProxyComponentProviderRegistry::FShapeProxyComponentProviderRegistry

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 158 · prototype

```
FShapeProxyComponentProviderRegistry::FShapeProxyComponentProviderRegistry()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-38754"></a>

## FShapeProxyComponentProviderRegistry::LogOnce

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 173 · prototype

```
void FShapeProxyComponentProviderRegistry::LogOnce(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35109)

<a id="sym-38755"></a>

## FShapeProxyComponentProviderRegistry::LogNull

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigGizmoLibrary.h, строка 174 · prototype

```
void FShapeProxyComponentProviderRegistry::LogNull()
```

[Разбор связанной реализации](symbols-0036.md#sym-35110)

<a id="sym-38756"></a>

## FControlRigObjectBinding::~FControlRigObjectBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 17 · prototype

```
UE_API FControlRigObjectBinding::~FControlRigObjectBinding()
```

[Разбор связанной реализации](symbols-0036.md#sym-35121)

<a id="sym-38757"></a>

## FControlRigObjectBinding::BindToObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 20 · prototype

```
UE_API void FControlRigObjectBinding::BindToObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0036.md#sym-35122)

Комментарий исходника

```
IControlRigObjectBinding interface
```

<a id="sym-38758"></a>

## FControlRigObjectBinding::UnbindFromObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 21 · prototype

```
UE_API void FControlRigObjectBinding::UnbindFromObject()
```

[Разбор связанной реализации](symbols-0036.md#sym-35123)

<a id="sym-38759"></a>

## FControlRigObjectBinding::OnControlRigBind

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 22 · function

```
FControlRigBind & FControlRigObjectBinding::OnControlRigBind()
```

Границы Ctags · строки 22–22

```
22 Возвращает ControlRigBind
```

<a id="sym-38760"></a>

## FControlRigObjectBinding::OnControlRigUnbind

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 23 · function

```
FControlRigUnbind & FControlRigObjectBinding::OnControlRigUnbind()
```

Границы Ctags · строки 23–23

```
23 Возвращает ControlRigUnbind
```

<a id="sym-38761"></a>

## FControlRigObjectBinding::IsBoundToObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 24 · prototype

```
UE_API bool FControlRigObjectBinding::IsBoundToObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35124)

<a id="sym-38762"></a>

## FControlRigObjectBinding::GetBoundObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 25 · prototype

```
UE_API UObject * FControlRigObjectBinding::GetBoundObject() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35125)

<a id="sym-38763"></a>

## FControlRigObjectBinding::GetHostingActor

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 26 · prototype

```
UE_API AActor * FControlRigObjectBinding::GetHostingActor() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35126)

<a id="sym-38764"></a>

## FControlRigObjectBinding::GetBindableObject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectBinding.h, строка 28 · prototype

```
UE_API UObject * FControlRigObjectBinding::GetBindableObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0036.md#sym-35127)

<a id="sym-38765"></a>

## FControlRigObjectVersion::FControlRigObjectVersion

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigObjectVersion.h, строка 154 · function

```
FControlRigObjectVersion::FControlRigObjectVersion()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-38766"></a>

## FControlRigOverrideValueErrorPipe::FControlRigOverrideValueErrorPipe

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 30 · function

```
FControlRigOverrideValueErrorPipe::FControlRigOverrideValueErrorPipe(ELogVerbosity::Type InMaxVerbosity=ELogVerbosity::Warning,TReportFunction InReportFunction=nullptr)
```

AST · строки 30–36

```
31 Инициализирует — : FOutputDevice() , NumErrors(0) , MaxVerbosity(InMaxVerbosity) , ReportFunction(InReportFunction)
35 Пустое тело функции.
```

<a id="sym-38767"></a>

## FControlRigOverrideValueErrorPipe::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 38 · function

```
void FControlRigOverrideValueErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 38–48

```
40 Если (Verbosity <= MaxVerbosity)
42   Операция — NumErrors++
43   Если (ReportFunction)
45     Вызывает ReportFunction(V, Verbosity)
```

<a id="sym-38768"></a>

## FControlRigOverrideValueErrorPipe::GetMaxVerbosity

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 50 · function

```
ELogVerbosity::Type FControlRigOverrideValueErrorPipe::GetMaxVerbosity() const
```

AST · строки 50–50

```
50 Возвращает MaxVerbosity
```

<a id="sym-38769"></a>

## FControlRigOverrideValueErrorPipe::GetNumErrors

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 51 · function

```
int32 FControlRigOverrideValueErrorPipe::GetNumErrors() const
```

AST · строки 51–51

```
51 Возвращает NumErrors
```

<a id="sym-38770"></a>

## FControlRigOverrideValue::FControlRigOverrideValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 78 · function

```
FControlRigOverrideValue::FControlRigOverrideValue()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-38771"></a>

## FControlRigOverrideValue::FControlRigOverrideValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 82 · prototype

```
UE_API FControlRigOverrideValue::FControlRigOverrideValue(const FString & InPath,const UStruct * InOwnerStruct,const void * InSubjectPtr,const FName & InSubjectKey=NAME_None)
```

[Разбор связанной реализации](symbols-0036.md#sym-35130)

Комментарий исходника

```
constructor given the path, the owning structure as well as the container
```

<a id="sym-38772"></a>

## FControlRigOverrideValue::FControlRigOverrideValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 85 · prototype

```
UE_API FControlRigOverrideValue::FControlRigOverrideValue(const FString & InPath,const UStruct * InOwnerStruct,const FString & InValueAsString,const FName & InSubjectKey=NAME_None,const FControlRigOverrideValueErrorPipe::TReportFunction & InReportFunction=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35131)

Комментарий исходника

```
constructor given the path, the owning structure as well as the value as string
```

<a id="sym-38773"></a>

## FControlRigOverrideValue::FControlRigOverrideValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 87 · prototype

```
UE_API FControlRigOverrideValue::FControlRigOverrideValue(const FControlRigOverrideValue & InOther)
```

[Разбор связанной реализации](symbols-0036.md#sym-35132)

<a id="sym-38774"></a>

## FControlRigOverrideValue::~FControlRigOverrideValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 89 · prototype

```
UE_API FControlRigOverrideValue::~FControlRigOverrideValue()
```

[Разбор связанной реализации](symbols-0036.md#sym-35133)

<a id="sym-38775"></a>

## FControlRigOverrideValue::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 91 · prototype

```
UE_API FControlRigOverrideValue & FControlRigOverrideValue::operator =(const FControlRigOverrideValue & InOther)
```

[Разбор связанной реализации](symbols-0036.md#sym-35134)

<a id="sym-38776"></a>

## FControlRigOverrideValue::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 93 · prototype

```
UE_API bool FControlRigOverrideValue::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0036.md#sym-35135)

<a id="sym-38777"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 95 · function

```
FArchive & operator <<(FArchive & Ar,FControlRigOverrideValue & P)
```

Границы Ctags · строки 95–99

```
97 Вызывает P.Serialize(Ar)
98 Возвращает Ar
```

<a id="sym-38778"></a>

## FControlRigOverrideValue::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 103 · prototype

```
UE_API bool FControlRigOverrideValue::IsValid() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35137)

Комментарий исходника

```
returns true if this value is valid - meaning if the property chain is valid
and the value has been set
```

<a id="sym-38779"></a>

## FControlRigOverrideValue::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 106 · prototype

```
UE_API void FControlRigOverrideValue::Reset()
```

[Разбор связанной реализации](symbols-0036.md#sym-35142)

Комментарий исходника

```
resets the contents of this value
```

<a id="sym-38780"></a>

## FControlRigOverrideValue::GetSubjectKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 109 · prototype

```
UE_API const FName & FControlRigOverrideValue::GetSubjectKey() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35143)

Комментарий исходника

```
returns the name of the subject
```

<a id="sym-38781"></a>

## FControlRigOverrideValue::GetPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 112 · prototype

```
UE_API const FString & FControlRigOverrideValue::GetPath() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35144)

Комментарий исходника

```
returns the path this value represents
```

<a id="sym-38782"></a>

## FControlRigOverrideValue::GetSerializedPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 115 · prototype

```
UE_API const FString & FControlRigOverrideValue::GetSerializedPath() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35145)

Комментарий исходника

```
returns the path this value was serialized with
```

<a id="sym-38783"></a>

## FControlRigOverrideValue::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 118 · prototype

```
UE_API void * FControlRigOverrideValue::GetData()
```

[Разбор связанной реализации](symbols-0036.md#sym-35159)

Комментарий исходника

```
returns the raw data of this value
```

<a id="sym-38784"></a>

## FControlRigOverrideValue::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 121 · prototype

```
UE_API const void * FControlRigOverrideValue::GetData() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35160)

Комментарий исходника

```
returns the raw data of this value
```

<a id="sym-38785"></a>

## FControlRigOverrideValue::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 125 · function

```
T * FControlRigOverrideValue::GetData()
```

AST · строки 125–128

```
127 Возвращает reinterpret_cast<T*>(GetData())
```

<a id="sym-38786"></a>

## FControlRigOverrideValue::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 132 · function

```
const T * FControlRigOverrideValue::GetData() const
```

AST · строки 132–135

```
134 Возвращает reinterpret_cast<const T*>(GetData())
```

<a id="sym-38787"></a>

## FControlRigOverrideValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 138 · prototype

```
UE_API const FString & FControlRigOverrideValue::ToString() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35172)

Комментарий исходника

```
returns the value of this override as a string (or an empty string)
```

<a id="sym-38788"></a>

## FControlRigOverrideValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 141 · prototype

```
UE_API bool FControlRigOverrideValue::SetFromString(const FString & InValue,const FControlRigOverrideValueErrorPipe::TReportFunction & InReportFunction=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35173)

Комментарий исходника

```
sets the contents of this value from string
```

<a id="sym-38789"></a>

## FControlRigOverrideValue::CopyToSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 144 · prototype

```
UE_API bool FControlRigOverrideValue::CopyToSubject(void * InSubjectPtr,const UStruct * InSubjectStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35178)

Комментарий исходника

```
copies the override value onto a container
```

<a id="sym-38790"></a>

## FControlRigOverrideValue::SetFromSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 147 · prototype

```
UE_API bool FControlRigOverrideValue::SetFromSubject(const void * InSubjectPtr,const UStruct * InSubjectStruct=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35179)

Комментарий исходника

```
copies the value from a container into this override value
```

<a id="sym-38791"></a>

## FControlRigOverrideValue::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 149 · prototype

```
UE_API bool FControlRigOverrideValue::operator ==(const FControlRigOverrideValue & InOtherValue) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35174)

<a id="sym-38792"></a>

## FControlRigOverrideValue::Identical

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 152 · prototype

```
UE_API bool FControlRigOverrideValue::Identical(const FControlRigOverrideValue & InOtherValue) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35175)

Комментарий исходника

```
returns true if the stored value matches the provided value
```

<a id="sym-38793"></a>

## FControlRigOverrideValue::IdenticalValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 155 · prototype

```
UE_API bool FControlRigOverrideValue::IdenticalValue(const void * InValuePtr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35176)

Комментарий исходника

```
returns true if the stored value matches the provided value memory
```

<a id="sym-38794"></a>

## FControlRigOverrideValue::IdenticalValueInSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 158 · prototype

```
UE_API bool FControlRigOverrideValue::IdenticalValueInSubject(const void * InSubjectPtr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35177)

Комментарий исходника

```
returns true if the stored value matches the provided value memory
```

<a id="sym-38795"></a>

## FControlRigOverrideValue::ToPropertyPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 162 · prototype

```
UE_API TSharedPtr<FPropertyPath> FControlRigOverrideValue::ToPropertyPath() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35221)

Комментарий исходника

```
helper conversion used mainly for user interface code
```

<a id="sym-38796"></a>

## FControlRigOverrideValue::GetRootProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 166 · prototype

```
UE_API const FProperty * FControlRigOverrideValue::GetRootProperty() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35147)

Комментарий исходника

```
returns the root property represented by this value
```

<a id="sym-38797"></a>

## FControlRigOverrideValue::GetLeafProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 169 · prototype

```
UE_API const FProperty * FControlRigOverrideValue::GetLeafProperty() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35153)

Комментарий исходника

```
returns the leaf property represented by this value (potentially leaf == root property)
```

<a id="sym-38798"></a>

## FControlRigOverrideValue::GetLeafProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 170 · prototype

```
UE_API FProperty * FControlRigOverrideValue::GetLeafProperty()
```

[Разбор связанной реализации](symbols-0036.md#sym-35154)

<a id="sym-38799"></a>

## FControlRigOverrideValue::GetNumProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 173 · prototype

```
int32 FControlRigOverrideValue::GetNumProperties() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35155)

Комментарий исходника

```
number of properties in the override
```

<a id="sym-38800"></a>

## FControlRigOverrideValue::GetProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 176 · prototype

```
const FProperty * FControlRigOverrideValue::GetProperty(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35156)

Комментарий исходника

```
returns a given property
```

<a id="sym-38801"></a>

## FControlRigOverrideValue::GetArrayIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 179 · prototype

```
int32 FControlRigOverrideValue::GetArrayIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35157)

Комментарий исходника

```
returns the array index for a given property
```

<a id="sym-38802"></a>

## FControlRigOverrideValue::ContainsProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 181 · prototype

```
bool FControlRigOverrideValue::ContainsProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35158)

<a id="sym-38803"></a>

## FControlRigOverrideValue::SubjectPtrToValuePtr

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 187 · prototype

```
UE_API uint8 * FControlRigOverrideValue::SubjectPtrToValuePtr(const void * InSubjectPtr,bool bResizeArrays) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35146)

Комментарий исходника

```
converts a memory pointer from the subject to the leaf property.
@param bResizeArrays If set to true the subject memory will be resized to fit the property chain
```

<a id="sym-38804"></a>

## FControlRigOverrideValue::FindProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 190 · prototype

```
UE_API FProperty * FControlRigOverrideValue::FindProperty(const UStruct * InStruct,const FString & InNameOrDisplayName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35148)

Комментарий исходника

```
helper method to look up a property under a structure
```

<a id="sym-38805"></a>

## FControlRigOverrideValue::AddStructReferencedObjects

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 194 · prototype

```
void FControlRigOverrideValue::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35151)

<a id="sym-38806"></a>

## FControlRigOverrideValue::GetPreloadDependencies

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 196 · prototype

```
UE_API void FControlRigOverrideValue::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0036.md#sym-35152)

<a id="sym-38807"></a>

## FControlRigOverrideValue::FindProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 200 · prototype

```
UE_API FProperty * FControlRigOverrideValue::FindProperty(const UStruct * InStruct,const FString & InNameOrDisplayName,bool & bWasRedirected)
```

[Разбор связанной реализации](symbols-0036.md#sym-35149)

<a id="sym-38808"></a>

## FControlRigOverrideValue::SetPropertiesFromPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 202 · prototype

```
UE_API bool FControlRigOverrideValue::SetPropertiesFromPath(const FString & InPath,const UStruct * InOwnerStruct)
```

[Разбор связанной реализации](symbols-0036.md#sym-35161)

<a id="sym-38809"></a>

## FControlRigOverrideValue::GetPathFromProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 203 · prototype

```
UE_API FString FControlRigOverrideValue::GetPathFromProperties() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35164)

<a id="sym-38810"></a>

## FControlRigOverrideValue::AllocateDataIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 204 · prototype

```
UE_API void * FControlRigOverrideValue::AllocateDataIfRequired()
```

[Разбор связанной реализации](symbols-0036.md#sym-35166)

<a id="sym-38811"></a>

## FControlRigOverrideValue::FreeDataIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 205 · prototype

```
UE_API void FControlRigOverrideValue::FreeDataIfRequired()
```

[Разбор связанной реализации](symbols-0036.md#sym-35167)

<a id="sym-38812"></a>

## FControlRigOverrideValue::AllocateDataIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 206 · prototype

```
UE_API void * FControlRigOverrideValue::AllocateDataIfRequired(TArray<uint8,TAlignedHeapAllocator<16>> & InOutDataArray,uint32 & InOutPropertyHash) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35168)

<a id="sym-38813"></a>

## FControlRigOverrideValue::FreeDataIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 207 · prototype

```
UE_API void FControlRigOverrideValue::FreeDataIfRequired(TArray<uint8,TAlignedHeapAllocator<16>> & InOutDataArray,uint32 & InOutPropertyHash) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35169)

<a id="sym-38814"></a>

## FControlRigOverrideValue::CopyValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 208 · prototype

```
UE_API void FControlRigOverrideValue::CopyValue(void * InDestPtr,const void * InSourcePtr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35170)

<a id="sym-38815"></a>

## FControlRigOverrideValue::UpdateHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 209 · prototype

```
UE_API void FControlRigOverrideValue::UpdateHash()
```

[Разбор связанной реализации](symbols-0036.md#sym-35171)

<a id="sym-38816"></a>

## FControlRigOverrideValue::IsDataValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 210 · prototype

```
UE_API bool FControlRigOverrideValue::IsDataValid() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35138)

<a id="sym-38817"></a>

## FControlRigOverrideValue::IsDataValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 211 · prototype

```
UE_API bool FControlRigOverrideValue::IsDataValid(const TArray<uint8,TAlignedHeapAllocator<16>> & InDataArray,const uint32 & InOutPropertyHash) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35139)

<a id="sym-38818"></a>

## FControlRigOverrideValue::GetPropertyHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 212 · prototype

```
UE_API uint32 FControlRigOverrideValue::GetPropertyHash() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35140)

<a id="sym-38819"></a>

## FControlRigOverrideValue::GetPropertyHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 213 · prototype

```
UE_API uint32 FControlRigOverrideValue::GetPropertyHash(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35141)

<a id="sym-38820"></a>

## FControlRigOverrideValue::InitFromLegacyString

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 216 · function

```
bool FControlRigOverrideValue::InitFromLegacyString(const FString & InLegacyString,const T & InDefault)
```

AST · строки 216–228

```
218 Объявляет — T Value = InDefault;
219 Если (Value.InitFromString(InLegacyString))
221   Объявляет — void* DataPtr = AllocateDataIfRequired();
222   Вызывает CopyValue(DataPtr, &Value)
223   Записывает в CachedStringValue значение InLegacyString
224   Вызывает UpdateHash()
225   Возвращает true
227 Возвращает false
```

<a id="sym-38821"></a>

## FControlRigOverrideValue::GetPathFromProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 242 · prototype

```
UE_API FString FControlRigOverrideValue::GetPathFromProperties(const TArray<FPropertyInfo> & InProperties)
```

[Разбор связанной реализации](symbols-0036.md#sym-35165)

<a id="sym-38822"></a>

## FControlRigOverrideContainer::FControlRigOverrideContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 276 · function

```
FControlRigOverrideContainer::FControlRigOverrideContainer()
```

AST · строки 276–278

```
277 Инициализирует — : bUsesKeyForSubject(true)
278 Пустое тело функции.
```

<a id="sym-38823"></a>

## FControlRigOverrideContainer::IsEmpty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 280 · function

```
bool FControlRigOverrideContainer::IsEmpty() const
```

Возвращает результат Values.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает Values.IsEmpty()
```

<a id="sym-38824"></a>

## FControlRigOverrideContainer::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 281 · function

```
int32 FControlRigOverrideContainer::Num() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает Values.Num()
```

<a id="sym-38825"></a>

## FControlRigOverrideContainer::IsValidIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 282 · function

```
bool FControlRigOverrideContainer::IsValidIndex(int32 InIndex) const
```

Возвращает результат Values.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает Values.IsValidIndex(InIndex)
```

<a id="sym-38826"></a>

## FControlRigOverrideContainer::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 283 · function

```
FControlRigOverrideValue & FControlRigOverrideContainer::operator [](int32 InIndex)
```

Возвращает результат индексирования Values значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 283–283

```
283 Возвращает Values[InIndex]
```

<a id="sym-38827"></a>

## FControlRigOverrideContainer::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 284 · function

```
const FControlRigOverrideValue & FControlRigOverrideContainer::operator [](int32 InIndex) const
```

Возвращает результат индексирования Values значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 284–284

```
284 Возвращает Values[InIndex]
```

<a id="sym-38828"></a>

## FControlRigOverrideContainer::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 285 · function

```
TArray<FControlRigOverrideValue>::RangedForIteratorType FControlRigOverrideContainer::begin()
```

Возвращает результат Values.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает Values.begin()
```

<a id="sym-38829"></a>

## FControlRigOverrideContainer::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 286 · function

```
TArray<FControlRigOverrideValue>::RangedForIteratorType FControlRigOverrideContainer::end()
```

Возвращает результат Values.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает Values.end()
```

<a id="sym-38830"></a>

## FControlRigOverrideContainer::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 287 · function

```
TArray<FControlRigOverrideValue>::RangedForConstIteratorType FControlRigOverrideContainer::begin() const
```

Возвращает результат Values.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает Values.begin()
```

<a id="sym-38831"></a>

## FControlRigOverrideContainer::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 288 · function

```
TArray<FControlRigOverrideValue>::RangedForConstIteratorType FControlRigOverrideContainer::end() const
```

Возвращает результат Values.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает Values.end()
```

<a id="sym-38832"></a>

## FControlRigOverrideContainer::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 290 · prototype

```
UE_API void FControlRigOverrideContainer::Reset()
```

[Разбор связанной реализации](symbols-0036.md#sym-35180)

<a id="sym-38833"></a>

## FControlRigOverrideContainer::Empty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 291 · prototype

```
UE_API void FControlRigOverrideContainer::Empty()
```

[Разбор связанной реализации](symbols-0036.md#sym-35181)

<a id="sym-38834"></a>

## FControlRigOverrideContainer::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 292 · prototype

```
UE_API void FControlRigOverrideContainer::Reserve(int32 InNum)
```

[Разбор связанной реализации](symbols-0036.md#sym-35182)

<a id="sym-38835"></a>

## FControlRigOverrideContainer::UsesKeyForSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 293 · prototype

```
UE_API bool FControlRigOverrideContainer::UsesKeyForSubject() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35183)

<a id="sym-38836"></a>

## FControlRigOverrideContainer::SetUsesKeyForSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 294 · prototype

```
UE_API void FControlRigOverrideContainer::SetUsesKeyForSubject(bool InUsesKeyForSubject)
```

[Разбор связанной реализации](symbols-0036.md#sym-35184)

<a id="sym-38837"></a>

## FControlRigOverrideContainer::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 296 · prototype

```
UE_API int32 FControlRigOverrideContainer::Add(const FControlRigOverrideValue & InValue)
```

[Разбор связанной реализации](symbols-0036.md#sym-35185)

<a id="sym-38838"></a>

## FControlRigOverrideContainer::FindOrAdd

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 297 · prototype

```
UE_API const FControlRigOverrideValue * FControlRigOverrideContainer::FindOrAdd(const FControlRigOverrideValue & InValue)
```

[Разбор связанной реализации](symbols-0036.md#sym-35186)

<a id="sym-38839"></a>

## FControlRigOverrideContainer::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 298 · prototype

```
UE_API bool FControlRigOverrideContainer::Remove(const FControlRigOverrideValue & InValue)
```

[Разбор связанной реализации](symbols-0036.md#sym-35187)

<a id="sym-38840"></a>

## FControlRigOverrideContainer::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 299 · prototype

```
UE_API bool FControlRigOverrideContainer::Remove(const FString & InPath,const FName & InSubjectKey=NAME_None)
```

[Разбор связанной реализации](symbols-0036.md#sym-35188)

<a id="sym-38841"></a>

## FControlRigOverrideContainer::RemoveAll

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 300 · prototype

```
UE_API bool FControlRigOverrideContainer::RemoveAll(const FName & InSubjectKey=NAME_None)
```

[Разбор связанной реализации](symbols-0036.md#sym-35189)

<a id="sym-38842"></a>

## FControlRigOverrideContainer::Emplace

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 302 · function

```
int32 FControlRigOverrideContainer::Emplace(const FString & InPath,const UStruct * InOwnerStruct,const void * InSubjectPtr,const FName & InSubjectKey=NAME_None)
```

AST · строки 302–306

```
304 Объявляет — const FControlRigOverrideValue Value(InPath, InOwnerStruct, InSubjectPtr, InSubjectKey);
305 Возвращает Add(Value)
```

<a id="sym-38843"></a>

## FControlRigOverrideContainer::Emplace

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 308 · function

```
int32 FControlRigOverrideContainer::Emplace(const FString & InPath,const UStruct * InOwnerStruct,const FString & InValueAsString,const FName & InSubjectKey=NAME_None)
```

AST · строки 308–312

```
310 Объявляет — const FControlRigOverrideValue Value(InPath, InOwnerStruct, InValueAsString, InSubjectKey);
311 Возвращает Add(Value)
```

<a id="sym-38844"></a>

## FControlRigOverrideContainer::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 314 · prototype

```
UE_API int32 FControlRigOverrideContainer::GetIndex(const FString & InPath,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35190)

<a id="sym-38845"></a>

## FControlRigOverrideContainer::GetIndicesForSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 315 · prototype

```
UE_API const TArray<int32> * FControlRigOverrideContainer::GetIndicesForSubject(const FName & InSubjectKey) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35191)

<a id="sym-38846"></a>

## FControlRigOverrideContainer::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 316 · prototype

```
UE_API const FControlRigOverrideValue * FControlRigOverrideContainer::Find(const FString & InPath,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35192)

<a id="sym-38847"></a>

## FControlRigOverrideContainer::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 317 · prototype

```
UE_API FControlRigOverrideValue * FControlRigOverrideContainer::Find(const FString & InPath,const FName & InSubjectKey=NAME_None)
```

[Разбор связанной реализации](symbols-0036.md#sym-35193)

<a id="sym-38848"></a>

## FControlRigOverrideContainer::FindChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 318 · prototype

```
UE_API const FControlRigOverrideValue & FControlRigOverrideContainer::FindChecked(const FString & InPath,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35194)

<a id="sym-38849"></a>

## FControlRigOverrideContainer::FindChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 319 · prototype

```
UE_API FControlRigOverrideValue & FControlRigOverrideContainer::FindChecked(const FString & InPath,const FName & InSubjectKey=NAME_None)
```

[Разбор связанной реализации](symbols-0036.md#sym-35195)

<a id="sym-38850"></a>

## FControlRigOverrideContainer::GenerateSubjectArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 321 · prototype

```
UE_API TArray<FName> FControlRigOverrideContainer::GenerateSubjectArray() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35196)

<a id="sym-38851"></a>

## FControlRigOverrideContainer::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 323 · prototype

```
UE_API bool FControlRigOverrideContainer::Contains(const FString & InPath,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35197)

<a id="sym-38852"></a>

## FControlRigOverrideContainer::ContainsParentPathOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 324 · prototype

```
UE_API bool FControlRigOverrideContainer::ContainsParentPathOf(const FString & InChildPath,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35198)

<a id="sym-38853"></a>

## FControlRigOverrideContainer::ContainsChildPathOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 325 · prototype

```
UE_API bool FControlRigOverrideContainer::ContainsChildPathOf(const FString & InParentPath,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35199)

<a id="sym-38854"></a>

## FControlRigOverrideContainer::ContainsAnyPathForSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 326 · prototype

```
UE_API bool FControlRigOverrideContainer::ContainsAnyPathForSubject(const FName & InSubjectKey) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35200)

<a id="sym-38855"></a>

## FControlRigOverrideContainer::ContainsPathForAnySubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 327 · prototype

```
UE_API bool FControlRigOverrideContainer::ContainsPathForAnySubject(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35201)

<a id="sym-38856"></a>

## FControlRigOverrideContainer::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 329 · prototype

```
UE_API bool FControlRigOverrideContainer::Contains(const FControlRigOverrideValue & InOverrideValue) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35202)

<a id="sym-38857"></a>

## FControlRigOverrideContainer::ContainsParentPathOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 330 · prototype

```
UE_API bool FControlRigOverrideContainer::ContainsParentPathOf(const FControlRigOverrideValue & InOverrideValue) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35203)

<a id="sym-38858"></a>

## FControlRigOverrideContainer::ContainsChildPathOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 331 · prototype

```
UE_API bool FControlRigOverrideContainer::ContainsChildPathOf(const FControlRigOverrideValue & InOverrideValue) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35204)

<a id="sym-38859"></a>

## FControlRigOverrideContainer::CopyToSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 334 · prototype

```
UE_API void FControlRigOverrideContainer::CopyToSubject(void * InSubjectPtr,const UStruct * InSubjectStruct=nullptr,const FName & InSubjectKey=NAME_None) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35205)

Комментарий исходника

```
copies the override values onto a subject.
```

<a id="sym-38860"></a>

## FControlRigOverrideContainer::SetFromSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 337 · prototype

```
UE_API void FControlRigOverrideContainer::SetFromSubject(const void * InSubjectPtr,const UStruct * InSubjectStruct=nullptr,const FName & InSubjectKey=NAME_None)
```

[Разбор связанной реализации](symbols-0036.md#sym-35206)

Комментарий исходника

```
copies the value from the subject into this container
```

<a id="sym-38861"></a>

## FControlRigOverrideContainer::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 339 · prototype

```
UE_API bool FControlRigOverrideContainer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0036.md#sym-35207)

<a id="sym-38862"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 341 · function

```
FArchive & operator <<(FArchive & Ar,FControlRigOverrideContainer & P)
```

Границы Ctags · строки 341–345

```
343 Вызывает P.Serialize(Ar)
344 Возвращает Ar
```

<a id="sym-38863"></a>

## FControlRigOverrideContainer::AddStructReferencedObjects

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 347 · prototype

```
void FControlRigOverrideContainer::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0036.md#sym-35216)

<a id="sym-38864"></a>

## FControlRigOverrideContainer::GetPreloadDependencies

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 349 · prototype

```
UE_API void FControlRigOverrideContainer::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0036.md#sym-35217)

<a id="sym-38865"></a>

## FControlRigOverrideContainer::Identical

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 351 · prototype

```
bool FControlRigOverrideContainer::Identical(const FControlRigOverrideContainer * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35218)

<a id="sym-38866"></a>

## FControlRigOverrideContainer::GetParentPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 356 · prototype

```
UE_API FString FControlRigOverrideContainer::GetParentPath(const FString & InChildPath)
```

[Разбор связанной реализации](symbols-0036.md#sym-35219)

Комментарий исходника

```
returns a parent path of a given child path, separators used are -> and [,
so parent of 'Values[1]->Flag' is 'Values[1]',
and parent of 'Values[1]' is 'Values'.
```

<a id="sym-38867"></a>

## FControlRigOverrideContainer::IsChildPathOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 359 · prototype

```
UE_API bool FControlRigOverrideContainer::IsChildPathOf(const FString & InChildPath,const FString & InParentPath)
```

[Разбор связанной реализации](symbols-0036.md#sym-35220)

Комментарий исходника

```
returns true if a given child path is a child of a given parent path
```

<a id="sym-38868"></a>

## FControlRigOverrideContainer::RebuildLookup

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 365 · prototype

```
UE_API void FControlRigOverrideContainer::RebuildLookup()
```

[Разбор связанной реализации](symbols-0036.md#sym-35210)

<a id="sym-38869"></a>

## FControlRigOverrideContainer::InvalidateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 366 · prototype

```
UE_API void FControlRigOverrideContainer::InvalidateCache() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35211)

<a id="sym-38870"></a>

## FControlRigOverrideContainer::GetLookupHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 368 · function

```
uint32 FControlRigOverrideContainer::GetLookupHash(const FString & InPath,const FName & InSubjectKey) const
```

AST · строки 368–374

```
370 Объявляет — const uint32 PathHash = CityHash32( (const char*)InPath.GetCharArray().GetData(), sizeof(InPath[0]) * InPath.GetCharArray().Num());
373 Возвращает HashCombineFast(GetTypeHash(InSubjectKey), PathHash)
```

<a id="sym-38871"></a>

## DECLARE_EVENT_OneParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 399 · prototype

```
DECLARE_EVENT_OneParam(UControlRigOverrideAsset,FControlRigOverrideChanged,const UControlRigOverrideAsset *)
```

Явное объявление · строки 399–399

```
Объявляет событие. Аргументы объявления — (UControlRigOverrideAsset,FControlRigOverrideChanged,const UControlRigOverrideAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-38872"></a>

## UControlRigOverrideAsset::PostTransacted

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 411 · prototype

```
UE_API void UControlRigOverrideAsset::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35212)

<a id="sym-38873"></a>

## UControlRigOverrideAsset::CreateOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 414 · prototype

```
UE_API UControlRigOverrideAsset * UControlRigOverrideAsset::CreateOverrideAsset(const FString & InLongName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35213)

<a id="sym-38874"></a>

## UControlRigOverrideAsset::CreateOverrideAssetInDeveloperFolder

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 415 · prototype

```
UE_API UControlRigOverrideAsset * UControlRigOverrideAsset::CreateOverrideAssetInDeveloperFolder(const UControlRig * InSubject)
```

[Разбор связанной реализации](symbols-0036.md#sym-35214)

<a id="sym-38875"></a>

## UControlRigOverrideAsset::OnChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 417 · function

```
FControlRigOverrideChanged & UControlRigOverrideAsset::OnChanged()
```

Границы Ctags · строки 417–417

```
417 Возвращает OverrideChangedDelegate
```

<a id="sym-38876"></a>

## UControlRigOverrideAsset::BroadcastChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 418 · prototype

```
UE_API void UControlRigOverrideAsset::BroadcastChanged()
```

[Разбор связанной реализации](symbols-0036.md#sym-35215)

<a id="sym-38877"></a>

## TControlRigOverrideHandle::TControlRigOverrideHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 429 · function

```
TControlRigOverrideHandle::TControlRigOverrideHandle(UControlRigOverrideAsset * InOverrideAsset,int32 InIndex)
```

AST · строки 429–441

```
430 Инициализирует — : WeakOverrideAsset(InOverrideAsset) , OverrideIndex(InIndex) , LeafProperty(nullptr)
434 Если (UControlRigOverrideAsset* OverrideAsset = GetOverrideAsset())
436   Если (OverrideAsset->Overrides.IsValidIndex(OverrideIndex))
438     Записывает в LeafProperty значение OverrideAsset->Overrides[OverrideIndex].GetLeafProperty()
```

<a id="sym-38878"></a>

## TControlRigOverrideHandle::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 443 · function

```
bool TControlRigOverrideHandle::IsValid() const
```

AST · строки 443–453

```
445 Если (UControlRigOverrideAsset* OverrideAsset = GetOverrideAsset())
447   Если (OverrideAsset->Overrides.IsValidIndex(OverrideIndex))
449     Возвращает OverrideAsset->Overrides[OverrideIndex].GetLeafProperty() == LeafProperty
452 Возвращает false
```

<a id="sym-38879"></a>

## TControlRigOverrideHandle::GetOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 455 · function

```
UControlRigOverrideAsset * TControlRigOverrideHandle::GetOverrideAsset() const
```

AST · строки 455–462

```
457 Если (WeakOverrideAsset.IsValid())
459   Возвращает WeakOverrideAsset.Get()
461 Возвращает nullptr
```

<a id="sym-38880"></a>

## TControlRigOverrideHandle::GetLeafProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 464 · function

```
const FProperty * TControlRigOverrideHandle::GetLeafProperty() const
```

AST · строки 464–467

```
466 Возвращает LeafProperty
```

<a id="sym-38881"></a>

## TControlRigOverrideHandle::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 469 · function

```
const T * TControlRigOverrideHandle::GetData() const
```

AST · строки 469–476

```
471 Если (!IsValid())
473   Возвращает nullptr
475 Возвращает GetOverrideAsset()->Overrides[OverrideIndex].template GetData<T>()
```

<a id="sym-38882"></a>

## TControlRigOverrideHandle::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigOverride.h, строка 478 · function

```
T * TControlRigOverrideHandle::GetData()
```

AST · строки 478–485

```
480 Если (!IsValid())
482   Возвращает nullptr
484 Возвращает GetOverrideAsset()->Overrides[OverrideIndex].template GetData<T>()
```

<a id="sym-38883"></a>

## FControlRigStats::FControlRigStats

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 19 · function

```
FControlRigStats::FControlRigStats()
```

AST · строки 19–23

```
20 Инициализирует — : Enabled(false)
21 Пустое тело функции.
```

<a id="sym-38884"></a>

## FControlRigStats::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 25 · prototype

```
UE_API FControlRigStats & FControlRigStats::Get()
```

[Разбор связанной реализации](symbols-0036.md#sym-35224)

<a id="sym-38885"></a>

## FControlRigStats::Clear

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 26 · prototype

```
UE_API void FControlRigStats::Clear()
```

[Разбор связанной реализации](symbols-0036.md#sym-35225)

<a id="sym-38886"></a>

## FControlRigStats::RetainCounter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 27 · prototype

```
UE_API double & FControlRigStats::RetainCounter(const TCHAR * Key)
```

[Разбор связанной реализации](symbols-0036.md#sym-35226)

<a id="sym-38887"></a>

## FControlRigStats::RetainCounter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 28 · prototype

```
UE_API double & FControlRigStats::RetainCounter(const FName & Key)
```

[Разбор связанной реализации](symbols-0036.md#sym-35227)

<a id="sym-38888"></a>

## FControlRigStats::ReleaseCounter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 29 · prototype

```
UE_API void FControlRigStats::ReleaseCounter()
```

[Разбор связанной реализации](symbols-0036.md#sym-35228)

<a id="sym-38889"></a>

## FControlRigStats::Dump

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 30 · prototype

```
UE_API void FControlRigStats::Dump()
```

[Разбор связанной реализации](symbols-0036.md#sym-35229)

<a id="sym-38890"></a>

## FControlRigSimpleScopeSecondsCounter::FControlRigSimpleScopeSecondsCounter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 36 · prototype

```
UE_API FControlRigSimpleScopeSecondsCounter::FControlRigSimpleScopeSecondsCounter(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35236)

<a id="sym-38891"></a>

## FControlRigSimpleScopeSecondsCounter::~FControlRigSimpleScopeSecondsCounter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigProfiling.h, строка 37 · prototype

```
UE_API FControlRigSimpleScopeSecondsCounter::~FControlRigSimpleScopeSecondsCounter()
```

[Разбор связанной реализации](symbols-0036.md#sym-35237)

<a id="sym-38892"></a>

## FControlRigReplayVariable::FControlRigReplayVariable

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 23 · function

```
GENERATED_USTRUCT_BODY () FControlRigReplayVariable::FControlRigReplayVariable()
```

AST · строки 23–28

```
25 Записывает в Name значение NAME_None
26 Записывает в CPPType значение NAME_None
27 Записывает в Value значение FString()
```

<a id="sym-38893"></a>

## FControlRigReplayTracks::~FControlRigReplayTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 57 · prototype

```
FControlRigReplayTracks::~FControlRigReplayTracks()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-38894"></a>

## FControlRigReplayTracks::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 59 · prototype

```
UE_API bool FControlRigReplayTracks::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0036.md#sym-35238)

<a id="sym-38895"></a>

## FControlRigReplayTracks::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 61 · prototype

```
UE_API void FControlRigReplayTracks::Reset()
```

[Разбор связанной реализации](symbols-0036.md#sym-35239)

<a id="sym-38896"></a>

## FControlRigReplayTracks::IsEmpty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 62 · prototype

```
UE_API bool FControlRigReplayTracks::IsEmpty() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35240)

<a id="sym-38897"></a>

## FControlRigReplayTracks::StoreRigVMEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 64 · prototype

```
UE_API void FControlRigReplayTracks::StoreRigVMEvent(const FName & InEvent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35241)

<a id="sym-38898"></a>

## FControlRigReplayTracks::GetRigVMEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 65 · prototype

```
UE_API FName FControlRigReplayTracks::GetRigVMEvent(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35242)

<a id="sym-38899"></a>

## FControlRigReplayTracks::StoreInteraction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 66 · prototype

```
UE_API void FControlRigReplayTracks::StoreInteraction(uint8 InInteractionMode,const TArray<FRigElementKey> & InElementsBeingInteracted)
```

[Разбор связанной реализации](symbols-0036.md#sym-35243)

<a id="sym-38900"></a>

## FControlRigReplayTracks::GetInteraction

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 67 · prototype

```
UE_API TTuple<uint8,TArray<FRigElementKey>> FControlRigReplayTracks::GetInteraction(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35244)

<a id="sym-38901"></a>

## FControlRigReplayTracks::StoreHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 69 · prototype

```
UE_API void FControlRigReplayTracks::StoreHierarchy(URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys=TArrayView<FRigElementKey> (),bool bStorePose=true,bool bStoreComponents=true,bool bStoreMetadata=true)
```

[Разбор связанной реализации](symbols-0036.md#sym-35245)

<a id="sym-38902"></a>

## FControlRigReplayTracks::RestoreHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 75 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreHierarchy(int32 InTimeIndex,URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys=TArrayView<FRigElementKey> (),TReportFunction InReportFunction=nullptr,bool bRestorePose=true,bool bRestoreComponents=true,bool bRestoreMetadata=true) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35247)

<a id="sym-38903"></a>

## FControlRigReplayTracks::StorePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 84 · prototype

```
UE_API void FControlRigReplayTracks::StorePose(URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys=TArrayView<FRigElementKey> ())
```

[Разбор связанной реализации](symbols-0036.md#sym-35249)

<a id="sym-38904"></a>

## FControlRigReplayTracks::RestorePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 87 · prototype

```
UE_API bool FControlRigReplayTracks::RestorePose(int32 InTimeIndex,URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys=TArrayView<FRigElementKey> (),TReportFunction InReportFunction=nullptr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35252)

<a id="sym-38905"></a>

## FControlRigReplayTracks::StoreComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 93 · prototype

```
UE_API void FControlRigReplayTracks::StoreComponents(URigHierarchy * InHierarchy,const TArrayView<FRigComponentKey> & InKeys=TArrayView<FRigComponentKey> ())
```

[Разбор связанной реализации](symbols-0036.md#sym-35255)

<a id="sym-38906"></a>

## FControlRigReplayTracks::RestoreComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 96 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreComponents(int32 InTimeIndex,URigHierarchy * InHierarchy,const TArrayView<FRigComponentKey> & InKeys=TArrayView<FRigComponentKey> (),TReportFunction InReportFunction=nullptr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35260)

<a id="sym-38907"></a>

## FControlRigReplayTracks::StoreMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 102 · prototype

```
UE_API void FControlRigReplayTracks::StoreMetaData(URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys=TArrayView<FRigElementKey> ())
```

[Разбор связанной реализации](symbols-0036.md#sym-35265)

<a id="sym-38908"></a>

## FControlRigReplayTracks::RestoreMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 105 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreMetaData(int32 InTimeIndex,URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys=TArrayView<FRigElementKey> (),TReportFunction InReportFunction=nullptr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35269)

<a id="sym-38909"></a>

## FControlRigReplayTracks::StoreVariables

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 111 · prototype

```
UE_API void FControlRigReplayTracks::StoreVariables(URigVMHost * InHost)
```

[Разбор связанной реализации](symbols-0036.md#sym-35274)

<a id="sym-38910"></a>

## FControlRigReplayTracks::RestoreVariables

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 112 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreVariables(int32 InTimeIndex,URigVMHost * InHost,TReportFunction InReportFunction=nullptr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35275)

<a id="sym-38911"></a>

## FControlRigReplayTracks::GetTrackName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 115 · prototype

```
UE_API const FName & FControlRigReplayTracks::GetTrackName(const FRigElementKey & InElementKey) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35281)

<a id="sym-38912"></a>

## FControlRigReplayTracks::GetTrackName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 116 · prototype

```
UE_API const FName & FControlRigReplayTracks::GetTrackName(const FRigComponentKey & InComponentKey) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35282)

<a id="sym-38913"></a>

## FControlRigReplayTracks::GetTrackName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 117 · prototype

```
UE_API const FName & FControlRigReplayTracks::GetTrackName(const FRigElementKey & InElementKey,const FName & InMetadataName) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35283)

<a id="sym-38914"></a>

## FControlRigReplayTracks::GetTrackName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 118 · prototype

```
UE_API const FName & FControlRigReplayTracks::GetTrackName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35284)

<a id="sym-38915"></a>

## FControlRigReplayTracks::GetTrackTypeFromMetadataType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 119 · prototype

```
UE_API FSampleTrackBase::ETrackType FControlRigReplayTracks::GetTrackTypeFromMetadataType(ERigMetadataType InMetadataType)
```

[Разбор связанной реализации](symbols-0036.md#sym-35285)

<a id="sym-38916"></a>

## FControlRigReplayTracks::GetMetadataTypeFromTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 120 · prototype

```
UE_API ERigMetadataType FControlRigReplayTracks::GetMetadataTypeFromTrackType(FSampleTrackBase::ETrackType InTrackType)
```

[Разбор связанной реализации](symbols-0036.md#sym-35286)

<a id="sym-38917"></a>

## FControlRigReplayTracks::GetTrackTypeFromProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 121 · prototype

```
UE_API FSampleTrackBase::ETrackType FControlRigReplayTracks::GetTrackTypeFromProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0036.md#sym-35287)

<a id="sym-38918"></a>

## FControlRigReplayTracks::GetElementKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 123 · prototype

```
UE_API const TArray<FRigElementKey> FControlRigReplayTracks::GetElementKeys() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35288)

<a id="sym-38919"></a>

## FControlRigReplayTracks::StorePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 125 · prototype

```
UE_API void FControlRigReplayTracks::StorePose(URigHierarchy * InHierarchy,FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0036.md#sym-35251)

<a id="sym-38920"></a>

## FControlRigReplayTracks::RestorePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 126 · prototype

```
UE_API bool FControlRigReplayTracks::RestorePose(int32 InTimeIndex,URigHierarchy * InHierarchy,FRigBaseElement * InElement,TReportFunction InReportFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35254)

<a id="sym-38921"></a>

## FControlRigReplayTracks::StoreComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 128 · prototype

```
UE_API void FControlRigReplayTracks::StoreComponents(URigHierarchy * InHierarchy,FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0036.md#sym-35257)

<a id="sym-38922"></a>

## FControlRigReplayTracks::RestoreComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 129 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreComponents(int32 InTimeIndex,URigHierarchy * InHierarchy,FRigBaseElement * InElement,TReportFunction InReportFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35262)

<a id="sym-38923"></a>

## FControlRigReplayTracks::StoreComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 131 · prototype

```
UE_API void FControlRigReplayTracks::StoreComponent(URigHierarchy * InHierarchy,FRigBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35259)

<a id="sym-38924"></a>

## FControlRigReplayTracks::RestoreComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 132 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreComponent(int32 InTimeIndex,URigHierarchy * InHierarchy,FRigBaseComponent * InComponent,TReportFunction InReportFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35264)

<a id="sym-38925"></a>

## FControlRigReplayTracks::StoreMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 134 · prototype

```
UE_API void FControlRigReplayTracks::StoreMetaData(URigHierarchy * InHierarchy,FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0036.md#sym-35267)

<a id="sym-38926"></a>

## FControlRigReplayTracks::RestoreMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 135 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreMetaData(int32 InTimeIndex,URigHierarchy * InHierarchy,FRigBaseElement * InElement,TReportFunction InReportFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35271)

<a id="sym-38927"></a>

## FControlRigReplayTracks::GetMetadataNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 136 · prototype

```
UE_API const TArray<FName> FControlRigReplayTracks::GetMetadataNames(int32 InTimeIndex,FSampleTrackIndex & OutSampleTrackIndex,const FRigElementKey & InElementKey,TReportFunction InReportFunction=nullptr) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35272)

<a id="sym-38928"></a>

## FControlRigReplayTracks::StoreMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 138 · prototype

```
UE_API void FControlRigReplayTracks::StoreMetaData(URigHierarchy * InHierarchy,FRigBaseElement * InElement,FRigBaseMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0036.md#sym-35268)

<a id="sym-38929"></a>

## FControlRigReplayTracks::RestoreMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 139 · prototype

```
UE_API bool FControlRigReplayTracks::RestoreMetaData(int32 InTimeIndex,URigHierarchy * InHierarchy,FRigBaseElement * InElement,const FName & InMetadataName,TReportFunction InReportFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35273)

<a id="sym-38930"></a>

## FControlRigReplayTracks::ForEachElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 141 · prototype

```
UE_API bool FControlRigReplayTracks::ForEachElement(URigHierarchy * InHierarchy,const TArrayView<FRigElementKey> & InKeys,TFunction<void (FRigBaseElement *,bool &)> InFunction)
```

[Разбор связанной реализации](symbols-0036.md#sym-35276)

<a id="sym-38931"></a>

## FControlRigReplayTracks::ForEachComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 142 · prototype

```
UE_API bool FControlRigReplayTracks::ForEachComponent(URigHierarchy * InHierarchy,const TArrayView<FRigComponentKey> & InKeys,TFunction<void (FRigBaseComponent *,bool &)> InFunction)
```

[Разбор связанной реализации](symbols-0036.md#sym-35278)

<a id="sym-38932"></a>

## FControlRigReplayTracks::FilterElementKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 144 · prototype

```
UE_API void FControlRigReplayTracks::FilterElementKeys(TArray<FRigElementKey> & InOutElementKeys)
```

[Разбор связанной реализации](symbols-0036.md#sym-35279)

<a id="sym-38933"></a>

## UControlRigReplay::UControlRigReplay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 185 · function

```
UControlRigReplay::UControlRigReplay()
```

AST · строки 185–198

```
186 Инициализирует — : Tolerance(0.001) , bValidateHierarchyTopology(true) , bValidatePose(true) , bValidateMetadata(true) , bValidateVariables(true) , EnableTest(true) , TimeAtStartOfRecording(0.0) , TimeOfLastFrame(0.0) , DesiredRecordingDuration(-1.0)
196 Записывает в InputTracks.bIsInput значение true
197 Записывает в OutputTracks.bIsInput значение false
```

<a id="sym-38934"></a>

## UControlRigReplay::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 200 · prototype

```
UE_API void UControlRigReplay::BeginDestroy()
```

[Разбор связанной реализации](symbols-0036.md#sym-35289)

<a id="sym-38935"></a>

## UControlRigReplay::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 202 · prototype

```
UE_API void UControlRigReplay::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0036.md#sym-35290)

<a id="sym-38936"></a>

## UControlRigReplay::CreateNewAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 205 · prototype

```
UE_API UControlRigReplay * UControlRigReplay::CreateNewAsset(FString InDesiredPackagePath,FString InBlueprintPathName,UClass * InAssetClass)
```

[Разбор связанной реализации](symbols-0036.md#sym-35291)

<a id="sym-38937"></a>

## UControlRigReplay::GetTimeRange

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 208 · prototype

```
UE_API FVector2D UControlRigReplay::GetTimeRange() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35292)

<a id="sym-38938"></a>

## UControlRigReplay::StartRecording

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 247 · prototype

```
UE_API bool UControlRigReplay::StartRecording(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0036.md#sym-35293)

<a id="sym-38939"></a>

## UControlRigReplay::StopRecording

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 250 · prototype

```
UE_API bool UControlRigReplay::StopRecording()
```

[Разбор связанной реализации](symbols-0036.md#sym-35297)

<a id="sym-38940"></a>

## UControlRigReplay::StartReplay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 253 · prototype

```
UE_API bool UControlRigReplay::StartReplay(UControlRig * InControlRig,EControlRigReplayPlaybackMode InMode=EControlRigReplayPlaybackMode::ReplayInputs)
```

[Разбор связанной реализации](symbols-0036.md#sym-35300)

<a id="sym-38941"></a>

## UControlRigReplay::StopReplay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 256 · prototype

```
UE_API bool UControlRigReplay::StopReplay()
```

[Разбор связанной реализации](symbols-0036.md#sym-35305)

<a id="sym-38942"></a>

## UControlRigReplay::PauseReplay

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 259 · prototype

```
UE_API bool UControlRigReplay::PauseReplay()
```

[Разбор связанной реализации](symbols-0036.md#sym-35306)

<a id="sym-38943"></a>

## UControlRigReplay::IsReplaying

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 262 · prototype

```
UE_API bool UControlRigReplay::IsReplaying() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35307)

<a id="sym-38944"></a>

## UControlRigReplay::IsPaused

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 265 · prototype

```
UE_API bool UControlRigReplay::IsPaused() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35308)

<a id="sym-38945"></a>

## UControlRigReplay::IsRecording

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 268 · prototype

```
UE_API bool UControlRigReplay::IsRecording() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35309)

<a id="sym-38946"></a>

## UControlRigReplay::GetPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 271 · prototype

```
UE_API EControlRigReplayPlaybackMode UControlRigReplay::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35298)

<a id="sym-38947"></a>

## UControlRigReplay::SetPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 274 · prototype

```
UE_API void UControlRigReplay::SetPlaybackMode(EControlRigReplayPlaybackMode InMode)
```

[Разбор связанной реализации](symbols-0036.md#sym-35299)

<a id="sym-38948"></a>

## UControlRigReplay::IsTestEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 276 · function

```
bool UControlRigReplay::IsTestEnabled() const
```

AST · строки 276–279

```
278 Возвращает EnableTest
```

<a id="sym-38949"></a>

## UControlRigReplay::IsValidForTesting

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 281 · prototype

```
UE_API bool UControlRigReplay::IsValidForTesting() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35310)

<a id="sym-38950"></a>

## UControlRigReplay::HasValidationErrors

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 282 · prototype

```
UE_API bool UControlRigReplay::HasValidationErrors() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35311)

<a id="sym-38951"></a>

## UControlRigReplay::GetValidationErrors

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 283 · prototype

```
UE_API const TArray<FString> & UControlRigReplay::GetValidationErrors() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35312)

<a id="sym-38952"></a>

## UControlRigReplay::PerformTest

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 285 · prototype

```
UE_API bool UControlRigReplay::PerformTest(UControlRig * InSubject,TFunction<void (EMessageSeverity::Type,const FString &)> InLogFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35313)

<a id="sym-38953"></a>

## UControlRigReplay::ValidateExpectedResults

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 286 · prototype

```
UE_API bool UControlRigReplay::ValidateExpectedResults(int32 InPlaybackTimeIndex,FSampleTrackIndex & OutSampleTrackIndex,UControlRig * InSubject,TFunction<void (EMessageSeverity::Type,const FString &)> InLogFunction) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35315)

<a id="sym-38954"></a>

## UControlRigReplay::ClearDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 294 · prototype

```
UE_API void UControlRigReplay::ClearDelegates(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0036.md#sym-35318)

<a id="sym-38955"></a>

## UControlRigReplay::HandlePreconstructionForTest

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigReplay.h, строка 296 · prototype

```
UE_API void UControlRigReplay::HandlePreconstructionForTest(UControlRig * InRig,const FName & InEventName) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35319)

<a id="sym-38956"></a>

## IControlRigRuntimeAssetInterface::GetInterfaceOuter

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 27 · prototype

```
UE_API TScriptInterface<IControlRigRuntimeAssetInterface> IControlRigRuntimeAssetInterface::GetInterfaceOuter(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0036.md#sym-35320)

<a id="sym-38957"></a>

## IControlRigRuntimeAssetInterface::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 29 · prototype

```
FControlRigAssetStrongReference IControlRigRuntimeAssetInterface::GetControlRigAssetReference()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38958"></a>

## IControlRigRuntimeAssetInterface::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 30 · prototype

```
URigHierarchy * IControlRigRuntimeAssetInterface::GetHierarchy()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38959"></a>

## IControlRigRuntimeAssetInterface::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 31 · prototype

```
void IControlRigRuntimeAssetInterface::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38960"></a>

## IControlRigRuntimeAssetInterface::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 32 · prototype

```
FModularRigSettings & IControlRigRuntimeAssetInterface::GetModularRigSettings()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38961"></a>

## IControlRigRuntimeAssetInterface::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 33 · prototype

```
FRigHierarchySettings & IControlRigRuntimeAssetInterface::GetHierarchySettings()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38962"></a>

## IControlRigRuntimeAssetInterface::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 34 · prototype

```
FRigModuleSettings & IControlRigRuntimeAssetInterface::GetRigModuleSettings()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38963"></a>

## IControlRigRuntimeAssetInterface::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 35 · prototype

```
TArray<FModuleReferenceData> & IControlRigRuntimeAssetInterface::GetModuleReferenceData()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38964"></a>

## IControlRigRuntimeAssetInterface::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 36 · prototype

```
TMap<FRigElementKey,FRigElementKeyCollection> & IControlRigRuntimeAssetInterface::GetArrayConnectionMap()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38965"></a>

## IControlRigRuntimeAssetInterface::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 37 · function

```
const TMap<FRigElementKey,FRigElementKeyCollection> & IControlRigRuntimeAssetInterface::GetArrayConnectionMap() const
```

Границы Ctags · строки 37–37

```
37 Возвращает const_cast<IControlRigRuntimeAssetInterface*>(this)->GetArrayConnectionMap()
```

<a id="sym-38966"></a>

## IControlRigRuntimeAssetInterface::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 38 · prototype

```
FRigInfluenceMapPerEvent & IControlRigRuntimeAssetInterface::GetInfluences()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38967"></a>

## IControlRigRuntimeAssetInterface::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 39 · prototype

```
FModularRigModel & IControlRigRuntimeAssetInterface::GetModularRigModel()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38968"></a>

## IControlRigRuntimeAssetInterface::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 40 · function

```
const FModularRigModel & IControlRigRuntimeAssetInterface::GetModularRigModel() const
```

Границы Ctags · строки 40–40

```
40 Возвращает const_cast<IControlRigRuntimeAssetInterface*>(this)->GetModularRigModel()
```

<a id="sym-38969"></a>

## IControlRigRuntimeAssetInterface::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 41 · prototype

```
void IControlRigRuntimeAssetInterface::SetControlRigType(EControlRigType & InType)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38970"></a>

## IControlRigRuntimeAssetInterface::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 42 · prototype

```
EControlRigType IControlRigRuntimeAssetInterface::GetControlRigType() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38971"></a>

## IControlRigRuntimeAssetInterface::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 43 · prototype

```
void IControlRigRuntimeAssetInterface::SetItemTypeDisplayName(FName & InName)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38972"></a>

## IControlRigRuntimeAssetInterface::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 44 · prototype

```
FName IControlRigRuntimeAssetInterface::GetItemTypeDisplayName() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38973"></a>

## IControlRigRuntimeAssetInterface::GetSupportsInversion

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 45 · prototype

```
bool & IControlRigRuntimeAssetInterface::GetSupportsInversion()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38974"></a>

## IControlRigRuntimeAssetInterface::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 46 · prototype

```
bool & IControlRigRuntimeAssetInterface::GetSupportsControls()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38975"></a>

## IControlRigRuntimeAssetInterface::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 47 · prototype

```
TSoftObjectPtr<UObject> & IControlRigRuntimeAssetInterface::GetSourceHierarchyImport()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38976"></a>

## IControlRigRuntimeAssetInterface::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 48 · prototype

```
TSoftObjectPtr<UObject> & IControlRigRuntimeAssetInterface::GetSourceCurveImport()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38977"></a>

## IControlRigRuntimeAssetInterface::GetExposesAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 49 · prototype

```
bool & IControlRigRuntimeAssetInterface::GetExposesAnimatableControls()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38978"></a>

## IControlRigRuntimeAssetInterface::GetAllowMultipleInstances

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 50 · prototype

```
bool & IControlRigRuntimeAssetInterface::GetAllowMultipleInstances()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38979"></a>

## IControlRigRuntimeAssetInterface::GetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 51 · prototype

```
FRigElementKeyRedirector & IControlRigRuntimeAssetInterface::GetElementKeyRedirector()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38980"></a>

## IControlRigRuntimeAssetInterface::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 52 · prototype

```
TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & IControlRigRuntimeAssetInterface::GetShapeLibraries()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38981"></a>

## IControlRigRuntimeAssetInterface::GetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 53 · prototype

```
TSoftObjectPtr<USkeletalMesh> IControlRigRuntimeAssetInterface::GetPreviewSkeletalMesh() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38982"></a>

## IControlRigRuntimeAssetInterface::SetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 54 · prototype

```
void IControlRigRuntimeAssetInterface::SetPreviewSkeletalMesh(TSoftObjectPtr<USkeletalMesh> InMesh)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-38983"></a>

## UControlRigRuntimeAsset::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 66 · prototype

```
UE_API FControlRigAssetStrongReference UControlRigRuntimeAsset::GetControlRigAssetReference()
```

[Разбор связанной реализации](symbols-0036.md#sym-35321)

<a id="sym-38984"></a>

## UControlRigRuntimeAsset::GetRigVMHostClass

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 67 · prototype

```
UClass * UControlRigRuntimeAsset::GetRigVMHostClass() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35322)

<a id="sym-38985"></a>

## UControlRigRuntimeAsset::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 68 · function

```
bool UControlRigRuntimeAsset::IsRigModule() const
```

Результат определяет оператор == для левого операнда ControlRigType и правого операнда EControlRigType::RigModule.

AST · строки 68–68

```
68 Возвращает ControlRigType == EControlRigType::RigModule
```

<a id="sym-38986"></a>

## UControlRigRuntimeAsset::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 69 · function

```
bool UControlRigRuntimeAsset::IsModularRig() const
```

Результат определяет оператор == для левого операнда ControlRigType и правого операнда EControlRigType::ModularRig.

AST · строки 69–69

```
69 Возвращает ControlRigType == EControlRigType::ModularRig
```

<a id="sym-38987"></a>

## UControlRigRuntimeAsset::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 70 · function

```
FRigModuleSettings & UControlRigRuntimeAsset::GetRigModuleSettings()
```

Границы Ctags · строки 70–70

```
70 Возвращает RigModuleSettings
```

<a id="sym-38988"></a>

## UControlRigRuntimeAsset::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 71 · function

```
URigHierarchy * UControlRigRuntimeAsset::GetHierarchy()
```

AST · строки 71–71

```
71 Возвращает Hierarchy
```

<a id="sym-38989"></a>

## UControlRigRuntimeAsset::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 72 · function

```
void UControlRigRuntimeAsset::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

Выполняет присваивание Hierarchy из InHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в Hierarchy значение InHierarchy
```

<a id="sym-38990"></a>

## UControlRigRuntimeAsset::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 73 · function

```
FModularRigSettings & UControlRigRuntimeAsset::GetModularRigSettings()
```

Границы Ctags · строки 73–73

```
73 Возвращает ModularRigSettings
```

<a id="sym-38991"></a>

## UControlRigRuntimeAsset::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 74 · function

```
FRigHierarchySettings & UControlRigRuntimeAsset::GetHierarchySettings()
```

Границы Ctags · строки 74–74

```
74 Возвращает HierarchySettings
```

<a id="sym-38992"></a>

## UControlRigRuntimeAsset::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 75 · function

```
TArray<FModuleReferenceData> & UControlRigRuntimeAsset::GetModuleReferenceData()
```

Границы Ctags · строки 75–75

```
75 Возвращает ModuleReferenceData
```

<a id="sym-38993"></a>

## UControlRigRuntimeAsset::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 76 · function

```
TMap<FRigElementKey,FRigElementKeyCollection> & UControlRigRuntimeAsset::GetArrayConnectionMap()
```

Границы Ctags · строки 76–76

```
76 Возвращает ArrayConnectionMap
```

<a id="sym-38994"></a>

## UControlRigRuntimeAsset::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 77 · function

```
FRigInfluenceMapPerEvent & UControlRigRuntimeAsset::GetInfluences()
```

Границы Ctags · строки 77–77

```
77 Возвращает Influences
```

<a id="sym-38995"></a>

## UControlRigRuntimeAsset::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 78 · function

```
FModularRigModel & UControlRigRuntimeAsset::GetModularRigModel()
```

Границы Ctags · строки 78–78

```
78 Возвращает ModularRigModel
```

<a id="sym-38996"></a>

## UControlRigRuntimeAsset::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 79 · function

```
void UControlRigRuntimeAsset::SetControlRigType(EControlRigType & InType)
```

Выполняет присваивание ControlRigType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в ControlRigType значение InType
```

<a id="sym-38997"></a>

## UControlRigRuntimeAsset::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 80 · function

```
EControlRigType UControlRigRuntimeAsset::GetControlRigType() const
```

AST · строки 80–80

```
80 Возвращает ControlRigType
```

<a id="sym-38998"></a>

## UControlRigRuntimeAsset::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 81 · function

```
void UControlRigRuntimeAsset::SetItemTypeDisplayName(FName & InName)
```

Выполняет присваивание ItemTypeDisplayName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в ItemTypeDisplayName значение InName
```

<a id="sym-38999"></a>

## UControlRigRuntimeAsset::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 82 · function

```
FName UControlRigRuntimeAsset::GetItemTypeDisplayName() const
```

AST · строки 82–82

```
82 Возвращает ItemTypeDisplayName
```

<a id="sym-39000"></a>

## UControlRigRuntimeAsset::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/ControlRigRuntimeAsset.h, строка 83 · function

```
bool & UControlRigRuntimeAsset::GetSupportsControls()
```

Границы Ctags · строки 83–83

```
83 Возвращает bSupportsControls
```

