# Записи 999001–1000000

[По модулям](README.md) · [Предыдущий том](symbols-0999.md) · [Следующий том](symbols-1001.md)

<a id="sym-999001"></a>

## FLookAtEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 17 · prototype

```
ECoordSystem FLookAtEditMode::GetWidgetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998992)

<a id="sym-999002"></a>

## FLookAtEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 18 · prototype

```
UE::Widget::EWidgetMode FLookAtEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998993)

<a id="sym-999003"></a>

## FLookAtEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 19 · prototype

```
bool FLookAtEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998994)

<a id="sym-999004"></a>

## FLookAtEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 20 · prototype

```
FName FLookAtEditMode::GetSelectedBone() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998995)

<a id="sym-999005"></a>

## FLookAtEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 21 · prototype

```
void FLookAtEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-0999.md#sym-998997)

<a id="sym-999006"></a>

## FLookAtEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 22 · prototype

```
bool FLookAtEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998996)

<a id="sym-999007"></a>

## FModifyBoneEditMode::FModifyBoneEditMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 27 · function

```
FModifyBoneEditMode::FModifyBoneEditMode()
```

Выполняет присваивание CurWidgetMode из UE::Widget::WM_Rotate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в CurWidgetMode значение UE::Widget::WM_Rotate
```

<a id="sym-999008"></a>

## FModifyBoneEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 32 · function

```
void FModifyBoneEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 32–38

```
34 Записывает в RuntimeNode значение static_cast<FAnimNode_ModifyBone*>(InRuntimeNode)
35 Записывает в GraphNode значение CastChecked<UAnimGraphNode_ModifyBone>(InEditorNode)
37 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-999009"></a>

## FModifyBoneEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 40 · function

```
void FModifyBoneEditMode::ExitMode()
```

AST · строки 40–46

```
42 Записывает в RuntimeNode значение nullptr
43 Записывает в GraphNode значение nullptr
45 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-999010"></a>

## FModifyBoneEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 48 · function

```
ECoordSystem FModifyBoneEditMode::GetWidgetCoordinateSystem() const
```

AST · строки 48–76

```
50 Объявляет — EBoneControlSpace Space = BCS_BoneSpace;
51 Выбор ветви — switch (CurWidgetMode)
53   Ветка UE::Widget::WM_Rotate
54     Записывает в Space значение GraphNode->Node.RotationSpace
55     Выходит из ближайшего цикла или switch — break;
56   Ветка UE::Widget::WM_Translate
57     Записывает в Space значение GraphNode->Node.TranslationSpace
58     Выходит из ближайшего цикла или switch — break;
59   Ветка UE::Widget::WM_Scale
60     Записывает в Space значение GraphNode->Node.ScaleSpace
61     Выходит из ближайшего цикла или switch — break;
64 Выбор ветви — switch (Space)
66   Ветка default
67   Ветка BCS_ParentBoneSpace
69     Возвращает COORD_World
70   Ветка BCS_BoneSpace
71     Возвращает COORD_Local
72   Ветка BCS_ComponentSpace
73   Ветка BCS_WorldSpace
74     Возвращает COORD_World
```

<a id="sym-999011"></a>

## FModifyBoneEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 78 · function

```
FVector FModifyBoneEditMode::GetWidgetLocation() const
```

AST · строки 78–118

```
80 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
81 Объявляет — USkeleton* Skeleton = SkelComp->GetSkeletalMeshAsset()->GetSkeleton();
82 Объявляет — FVector WidgetLoc = FVector::ZeroVector;
85 Если (CurWidgetMode == UE::Widget::WM_Translate)
87   Объявляет — FCSPose<FCompactHeapPose>& MeshBases = RuntimeNode->ForwardedPose;
88   Записывает в WidgetLoc значение ConvertWidgetLocation(SkelComp, MeshBases, GraphNode->Node.BoneToModify.BoneName, GraphNode->GetNodeValue(TEXT("Translation"), GraphNode->Node.Translation), GraphNode->Node.TranslationSpace)
90   Если (MeshBases.GetPose().IsValid() && GraphNode->Node.TranslationMode == BMM_Additive)
92     Если (GraphNode->Node.TranslationSpace == EBoneControlSpace::BCS_WorldSpace || GraphNode->Node.TranslationSpace == EBoneControlSpace::BCS_ComponentSpace)
95       Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(SkelComp->GetBoneIndex(GraphNode->Node.BoneToModify.BoneName));
96       Объявляет — const FCompactPoseBoneIndex BoneIndex = MeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(MeshBoneIndex);
98       Если (BoneIndex != INDEX_NONE)
100         Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
101         Обновляет WidgetLoc операцией += с BoneTM.GetLocation()
106 Иначе
108   Объявляет — int32 MeshBoneIndex = SkelComp->GetBoneIndex(GraphNode->Node.BoneToModify.BoneName);
110   Если (MeshBoneIndex != INDEX_NONE)
112     Объявляет — const FTransform BoneTM = SkelComp->GetBoneTransform(MeshBoneIndex);
113     Записывает в WidgetLoc значение BoneTM.GetLocation()
117 Возвращает WidgetLoc
```

<a id="sym-999012"></a>

## FModifyBoneEditMode::GetBoneModificationMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 120 · function

```
EBoneModificationMode FModifyBoneEditMode::GetBoneModificationMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 120–148

```
122 Выбор ветви — switch (InWidgetMode)
124   Ветка UE::Widget::WM_Translate
125     Если (!GraphNode->IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Translation)))
127       Возвращает GraphNode->Node.TranslationMode
129     Выходит из ближайшего цикла или switch — break;
130   Ветка UE::Widget::WM_Rotate
131     Если (!GraphNode->IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Rotation)))
133       Возвращает GraphNode->Node.RotationMode
135     Выходит из ближайшего цикла или switch — break;
136   Ветка UE::Widget::WM_Scale
137     Если (!GraphNode->IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Scale)))
139       Возвращает GraphNode->Node.ScaleMode
141     Выходит из ближайшего цикла или switch — break;
142   Ветка UE::Widget::WM_TranslateRotateZ
143   Ветка UE::Widget::WM_2D
144     Выходит из ближайшего цикла или switch — break;
147 Возвращает EBoneModificationMode::BMM_Ignore
```

<a id="sym-999013"></a>

## FModifyBoneEditMode::GetNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 150 · function

```
UE::Widget::EWidgetMode FModifyBoneEditMode::GetNextWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 150–167

```
152 Объявляет — UE::Widget::EWidgetMode InMode = InWidgetMode;
153 Выбор ветви — switch (InMode)
155   Ветка UE::Widget::WM_Translate
156     Возвращает UE::Widget::WM_Rotate
157   Ветка UE::Widget::WM_Rotate
158     Возвращает UE::Widget::WM_Scale
159   Ветка UE::Widget::WM_Scale
160     Возвращает UE::Widget::WM_Translate
161   Ветка UE::Widget::WM_TranslateRotateZ
162   Ветка UE::Widget::WM_2D
163     Выходит из ближайшего цикла или switch — break;
166 Возвращает UE::Widget::WM_None
```

<a id="sym-999014"></a>

## FModifyBoneEditMode::FindValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 169 · function

```
UE::Widget::EWidgetMode FModifyBoneEditMode::FindValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 169–193

```
171 Объявляет — UE::Widget::EWidgetMode InMode = InWidgetMode;
172 Объявляет — UE::Widget::EWidgetMode ValidMode = InMode;
173 Если (InMode == UE::Widget::WM_None)
175   Записывает в ValidMode значение UE::Widget::WM_Rotate
179 Цикл — for (int32 Index = 0; Index < 3; Index++)
181   Если (GetBoneModificationMode(ValidMode) != BMM_Ignore)
183     Возвращает ValidMode
186   Записывает в ValidMode значение GetNextWidgetMode(ValidMode)
190 Записывает в ValidMode значение UE::Widget::WM_None
192 Возвращает ValidMode
```

<a id="sym-999015"></a>

## FModifyBoneEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 195 · function

```
UE::Widget::EWidgetMode FModifyBoneEditMode::GetWidgetMode() const
```

AST · строки 195–206

```
197 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
198 Объявляет — int32 BoneIndex = SkelComp->GetBoneIndex(GraphNode->Node.BoneToModify.BoneName);
199 Если (BoneIndex != INDEX_NONE)
201   Записывает в CurWidgetMode значение FindValidWidgetMode(CurWidgetMode)
202   Возвращает CurWidgetMode
205 Возвращает UE::Widget::WM_None
```

<a id="sym-999016"></a>

## FModifyBoneEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 208 · function

```
UE::Widget::EWidgetMode FModifyBoneEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode InCurWidgetMode)
```

AST · строки 208–214

```
210 Объявляет — UE::Widget::EWidgetMode NextWidgetMode = GetNextWidgetMode(InCurWidgetMode);
211 Записывает в CurWidgetMode значение FindValidWidgetMode(NextWidgetMode)
213 Возвращает CurWidgetMode
```

<a id="sym-999017"></a>

## FModifyBoneEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 216 · function

```
bool FModifyBoneEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 216–226

```
219 Если (FindValidWidgetMode(InWidgetMode) == InWidgetMode)
221   Записывает в CurWidgetMode значение InWidgetMode
222   Возвращает true
225 Возвращает false
```

<a id="sym-999018"></a>

## FModifyBoneEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 228 · function

```
bool FModifyBoneEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 228–231

```
230 Возвращает FindValidWidgetMode(InWidgetMode) == InWidgetMode
```

<a id="sym-999019"></a>

## FModifyBoneEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 233 · function

```
FName FModifyBoneEditMode::GetSelectedBone() const
```

AST · строки 233–236

```
235 Возвращает GraphNode->Node.BoneToModify.BoneName
```

<a id="sym-999020"></a>

## FModifyBoneEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 238 · function

```
void FModifyBoneEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 238–250

```
240 Если (GraphNode->Node.TranslationMode != EBoneModificationMode::BMM_Ignore)
242   Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
243   Объявляет — FVector Offset = ConvertCSVectorToBoneSpace(SkelComp, InTranslation, RuntimeNode->ForwardedPose, GraphNode->Node.BoneToModify.BoneName, GraphNode->Node.TranslationSpace);
245   Обновляет RuntimeNode->Translation операцией += с Offset
247   Записывает в GraphNode->Node.Translation значение RuntimeNode->Translation
248   Вызывает GraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Translation), RuntimeNode->Translation)
```

<a id="sym-999021"></a>

## FModifyBoneEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 252 · function

```
void FModifyBoneEditMode::DoRotation(FRotator & InRotation)
```

AST · строки 252–265

```
254 Если (GraphNode->Node.RotationMode != EBoneModificationMode::BMM_Ignore)
256   Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
257   Объявляет — FQuat DeltaQuat = ConvertCSRotationToBoneSpace(SkelComp, InRotation, RuntimeNode->ForwardedPose, GraphNode->Node.BoneToModify.BoneName, GraphNode->Node.RotationSpace);
259   Объявляет — FQuat PrevQuat(RuntimeNode->Rotation);
260   Объявляет — FQuat NewQuat = DeltaQuat * PrevQuat;
261   Записывает в RuntimeNode->Rotation значение NewQuat.Rotator()
262   Записывает в GraphNode->Node.Rotation значение RuntimeNode->Rotation
263   Вызывает GraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Rotation), RuntimeNode->Rotation)
```

<a id="sym-999022"></a>

## FModifyBoneEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 267 · function

```
void FModifyBoneEditMode::DoScale(FVector & InScale)
```

AST · строки 267–276

```
269 Если (GraphNode->Node.ScaleMode != EBoneModificationMode::BMM_Ignore)
271   Объявляет — FVector Offset = InScale;
272   Обновляет RuntimeNode->Scale операцией += с Offset
273   Записывает в GraphNode->Node.Scale значение RuntimeNode->Scale
274   Вызывает GraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Scale), RuntimeNode->Scale)
```

<a id="sym-999023"></a>

## FModifyBoneEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.cpp, строка 278 · function

```
bool FModifyBoneEditMode::ShouldDrawWidget() const
```

AST · строки 278–297

```
281 Если (CurWidgetMode == UE::Widget::WM_Translate && GraphNode->IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Translation)))
283   Возвращает false
286 Если (CurWidgetMode == UE::Widget::WM_Rotate && GraphNode->IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Rotation)))
288   Возвращает false
291 Если (CurWidgetMode == UE::Widget::WM_Scale && GraphNode->IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Scale)))
293   Возвращает false
296 Возвращает true
```

<a id="sym-999024"></a>

## FModifyBoneEditMode::FModifyBoneEditMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 15 · prototype

```
FModifyBoneEditMode::FModifyBoneEditMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999007)

<a id="sym-999025"></a>

## FModifyBoneEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 18 · prototype

```
void FModifyBoneEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999008)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-999026"></a>

## FModifyBoneEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 19 · prototype

```
void FModifyBoneEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999009)

<a id="sym-999027"></a>

## FModifyBoneEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 20 · prototype

```
ECoordSystem FModifyBoneEditMode::GetWidgetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999010)

<a id="sym-999028"></a>

## FModifyBoneEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 21 · prototype

```
FVector FModifyBoneEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999011)

<a id="sym-999029"></a>

## FModifyBoneEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 22 · prototype

```
UE::Widget::EWidgetMode FModifyBoneEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999015)

<a id="sym-999030"></a>

## FModifyBoneEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 23 · prototype

```
UE::Widget::EWidgetMode FModifyBoneEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode InCurWidgetMode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999016)

<a id="sym-999031"></a>

## FModifyBoneEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 24 · prototype

```
bool FModifyBoneEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999017)

<a id="sym-999032"></a>

## FModifyBoneEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 25 · prototype

```
bool FModifyBoneEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999018)

<a id="sym-999033"></a>

## FModifyBoneEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 26 · prototype

```
FName FModifyBoneEditMode::GetSelectedBone() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999019)

<a id="sym-999034"></a>

## FModifyBoneEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 27 · prototype

```
void FModifyBoneEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-1000.md#sym-999020)

<a id="sym-999035"></a>

## FModifyBoneEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 28 · prototype

```
void FModifyBoneEditMode::DoRotation(FRotator & InRotation)
```

[Разбор связанной реализации](symbols-1000.md#sym-999021)

<a id="sym-999036"></a>

## FModifyBoneEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 29 · prototype

```
void FModifyBoneEditMode::DoScale(FVector & InScale)
```

[Разбор связанной реализации](symbols-1000.md#sym-999022)

<a id="sym-999037"></a>

## FModifyBoneEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 30 · prototype

```
bool FModifyBoneEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999023)

<a id="sym-999038"></a>

## FModifyBoneEditMode::FindValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 34 · prototype

```
UE::Widget::EWidgetMode FModifyBoneEditMode::FindValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999014)

Комментарий исходника

```
methods to find a valid widget mode for gizmo because doesn't need to show gizmo when the mode is "Ignore"
```

<a id="sym-999039"></a>

## FModifyBoneEditMode::GetBoneModificationMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 35 · prototype

```
EBoneModificationMode FModifyBoneEditMode::GetBoneModificationMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999012)

<a id="sym-999040"></a>

## FModifyBoneEditMode::GetNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ModifyBoneEditMode.h, строка 36 · prototype

```
UE::Widget::EWidgetMode FModifyBoneEditMode::GetNextWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999013)

<a id="sym-999041"></a>

## FObserveBoneEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 23 · function

```
void FObserveBoneEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 23–29

```
25 Записывает в RuntimeNode значение static_cast<FAnimNode_ObserveBone*>(InRuntimeNode)
26 Записывает в GraphNode значение CastChecked<UAnimGraphNode_ObserveBone>(InEditorNode)
28 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-999042"></a>

## FObserveBoneEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 31 · function

```
void FObserveBoneEditMode::ExitMode()
```

AST · строки 31–37

```
33 Записывает в RuntimeNode значение nullptr
34 Записывает в GraphNode значение nullptr
36 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-999043"></a>

## FObserveBoneEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 39 · function

```
ECoordSystem FObserveBoneEditMode::GetWidgetCoordinateSystem() const
```

AST · строки 39–53

```
41 Выбор ветви — switch (GraphNode->Node.DisplaySpace)
43   Ветка default
44   Ветка BCS_ParentBoneSpace
46     Возвращает COORD_World
47   Ветка BCS_BoneSpace
48     Возвращает COORD_Local
49   Ветка BCS_ComponentSpace
50   Ветка BCS_WorldSpace
51     Возвращает COORD_World
```

<a id="sym-999044"></a>

## FObserveBoneEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 55 · function

```
FVector FObserveBoneEditMode::GetWidgetLocation() const
```

AST · строки 55–70

```
57 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
58 Объявляет — USkeleton* Skeleton = SkelComp->GetSkeletalMeshAsset()->GetSkeleton();
59 Объявляет — FVector WidgetLoc = FVector::ZeroVector;
61 Объявляет — int32 MeshBoneIndex = SkelComp->GetBoneIndex(GraphNode->Node.BoneToObserve.BoneName);
63 Если (MeshBoneIndex != INDEX_NONE)
65   Объявляет — const FTransform BoneTM = SkelComp->GetBoneTransform(MeshBoneIndex);
66   Записывает в WidgetLoc значение BoneTM.GetLocation()
69 Возвращает WidgetLoc
```

<a id="sym-999045"></a>

## FObserveBoneEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 72 · function

```
UE::Widget::EWidgetMode FObserveBoneEditMode::GetWidgetMode() const
```

AST · строки 72–75

```
74 Возвращает UE::Widget::WM_Translate
```

<a id="sym-999046"></a>

## FObserveBoneEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 77 · function

```
bool FObserveBoneEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

Результат определяет оператор == для левого операнда InWidgetMode и правого операнда UE::Widget::WM_Translate.

AST · строки 77–80

```
79 Возвращает InWidgetMode == UE::Widget::WM_Translate
```

<a id="sym-999047"></a>

## FObserveBoneEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.cpp, строка 82 · function

```
FName FObserveBoneEditMode::GetSelectedBone() const
```

AST · строки 82–85

```
84 Возвращает GraphNode->Node.BoneToObserve.BoneName
```

<a id="sym-999048"></a>

## FObserveBoneEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 14 · prototype

```
void FObserveBoneEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999041)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-999049"></a>

## FObserveBoneEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 15 · prototype

```
void FObserveBoneEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999042)

<a id="sym-999050"></a>

## FObserveBoneEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 16 · prototype

```
ECoordSystem FObserveBoneEditMode::GetWidgetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999043)

<a id="sym-999051"></a>

## FObserveBoneEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 17 · prototype

```
FVector FObserveBoneEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999044)

<a id="sym-999052"></a>

## FObserveBoneEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 18 · prototype

```
UE::Widget::EWidgetMode FObserveBoneEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999045)

<a id="sym-999053"></a>

## FObserveBoneEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 19 · prototype

```
bool FObserveBoneEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999046)

<a id="sym-999054"></a>

## FObserveBoneEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/ObserveBoneEditMode.h, строка 20 · prototype

```
FName FObserveBoneEditMode::GetSelectedBone() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999047)

<a id="sym-999055"></a>

## FPoseDriverEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 37 · function

```
void FPoseDriverEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 37–43

```
39 Записывает в RuntimeNode значение static_cast<FAnimNode_PoseDriver*>(InRuntimeNode)
40 Записывает в GraphNode значение CastChecked<UAnimGraphNode_PoseDriver>(InEditorNode)
42 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-999056"></a>

## FPoseDriverEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 45 · function

```
void FPoseDriverEditMode::ExitMode()
```

AST · строки 45–51

```
47 Записывает в RuntimeNode значение nullptr
48 Записывает в GraphNode значение nullptr
50 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-999057"></a>

## HPDTargetHitProxy::DECLARE_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 56 · prototype

```
HPDTargetHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-999058"></a>

## HPDTargetHitProxy::HPDTargetHitProxy

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 60 · function

```
HPDTargetHitProxy::HPDTargetHitProxy(int32 InTargetIndex)
```

AST · строки 60–64

```
61 Инициализирует — : HHitProxy(HPP_World) , TargetIndex(InTargetIndex)
63 Пустое тело функции.
```

<a id="sym-999059"></a>

## HPDTargetHitProxy::GetMouseCursor

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 67 · function

```
EMouseCursor::Type HPDTargetHitProxy::GetMouseCursor()
```

AST · строки 67–67

```
67 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-999060"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 71 · function

```
IMPLEMENT_HIT_PROXY(HPDTargetHitProxy,HHitProxy)
```

Границы Ctags · строки 71–277

```
76 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
79 Записывает в GraphNode->LastPreviewComponent значение SkelComp
81 Объявляет — static const float DrawLineWidth = 0.1f;
82 Объявляет — static const float DrawPosSize = 2.f;
83 Объявляет — const float DrawAxisLength = GraphNode->AxisLength;
84 Объявляет — const int32 DrawConeSubdivision = GraphNode->ConeSubdivision;
85 Объявляет — const bool bDrawDebugCones = GraphNode->bDrawDebugCones;
88 Если (SkelComp->AnimScriptInstance)
90   Объявляет — const FBoneContainer& RequiredBones = SkelComp->AnimScriptInstance->GetRequiredBones();
92   Объявляет — TArray<FRBFTarget> RBFTargets;
93   Вызывает RuntimeNode->GetRBFTargets(RBFTargets, &RequiredBones)
96   Цикл — for (int32 SourceIdx=0; SourceIdx< RuntimeNode->SourceBones.Num(); SourceIdx++)
98     Объявляет — const FBoneReference& SourceBoneRef = RuntimeNode->SourceBones[SourceIdx];
101     Объявляет — int32 BoneIndex = SkelComp->GetBoneIndex(SourceBoneRef.BoneName);
102     Если (BoneIndex != INDEX_NONE)
105       Объявляет — const FTransform BoneWorldTM = SkelComp->GetBoneTransform(BoneIndex);
106       Объявляет — const FVector BonePos = BoneWorldTM.GetLocation();
109       Объявляет — FTransform EvalSpaceTM = SkelComp->GetComponentToWorld();
112       Объявляет — const int32 EvalSpaceBoneIndex = SkelComp->GetBoneIndex(RuntimeNode->EvalSpaceBone.BoneName);
113       Объявляет — const FName ParentBoneName = SkelComp->GetParentBone(SourceBoneRef.BoneName);
114       Объявляет — const int32 ParentBoneIndex = SkelComp->GetBoneIndex(ParentBoneName);
115       Если (EvalSpaceBoneIndex != INDEX_NONE)
117         Записывает в EvalSpaceTM значение SkelComp->GetBoneTransform(EvalSpaceBoneIndex)
120       Иначе
120         Если (ParentBoneIndex != INDEX_NONE)
122           Записывает в EvalSpaceTM значение SkelComp->GetBoneTransform(ParentBoneIndex)
126       Если (RuntimeNode->SourceBoneTMs.IsValidIndex(SourceIdx))
128         Объявляет — const FTransform SourceBoneTM = RuntimeNode->SourceBoneTMs[SourceIdx];
131         Если (RuntimeNode->DriveSource == EPoseDriverSource::Rotation)
133           Объявляет — FVector LocalTwistVec = SourceBoneTM.TransformVectorNoScale(RuntimeNode->RBFParams.GetTwistAxisVector());
134           Объявляет — FVector WorldTwistVec = EvalSpaceTM.TransformVectorNoScale(LocalTwistVec);
135           Вызывает PDI->DrawLine(BonePos, BonePos + (WorldTwistVec*DrawAxisLength), FLinearColor::Green, SDPG_Foreground, DrawLineWidth)
138           Если (bDrawDebugCones)
140             Если (RuntimeNode->RBFParams.NormalizeMethod == ERBFNormalizeMethod::NormalizeWithinMedian)
142               Объявляет — const FVector& MedianRot = RuntimeNode->RBFParams.MedianReference;
143               Записывает в LocalTwistVec значение FRotator(MedianRot.X, MedianRot.Y, MedianRot.Z).RotateVector(RuntimeNode->RBFParams.GetTwistAxisVector())
144               Записывает в WorldTwistVec значение EvalSpaceTM.TransformVectorNoScale(LocalTwistVec)
146               Объявляет — const FVector LocalSwingVec = FVector::CrossProduct(LocalTwistVec, FVector(1, 1, 1));
147               Объявляет — FVector WorldSwingVec = EvalSpaceTM.TransformVectorNoScale(LocalSwingVec);
148               Вызывает WorldSwingVec.Normalize()
150               Объявляет — const FQuat WorldTwistQ(WorldTwistVec, UE_PI * 2.0f / float(DrawConeSubdivision));
151               Объявляет — const FQuat WorldSwingMinQ(WorldSwingVec, FMath::DegreesToRadians(RuntimeNode->RBFParams.MedianMin));
152               Объявляет — const FQuat WorldSwingMaxQ(WorldSwingVec, FMath::DegreesToRadians(RuntimeNode->RBFParams.MedianMax));
154               Объявляет — const FVector FirstMinPositionOnCircle = WorldSwingMinQ.RotateVector(WorldTwistVec * DrawAxisLength);
155               Объявляет — const FVector FirstMaxPositionOnCircle = WorldSwingMaxQ.RotateVector(WorldTwistVec * DrawAxisLength);
156               Объявляет — FVector LastMinPositionOnCircle = FirstMinPositionOnCircle;
157               Объявляет — FVector LastMaxPositionOnCircle = FirstMaxPositionOnCircle;
159               Объявляет — const FLinearColor MinColor = FLinearColor::Yellow;
160               Объявляет — const FLinearColor MaxColor = MinColor.Desaturate(0.5);
162               Цикл — for (int32 i = 0; i < DrawConeSubdivision; i++)
164                 Объявляет — FVector NextMinPositionOnCircle = WorldTwistQ.RotateVector(LastMinPositionOnCircle);
165                 Объявляет — FVector NextMaxPositionOnCircle = WorldTwistQ.RotateVector(LastMaxPositionOnCircle);
166                 Вызывает PDI->DrawLine(BonePos, BonePos + NextMinPositionOnCircle, MinColor, SDPG_Foreground, DrawLineWidth)
167                 Вызывает PDI->DrawLine(BonePos, BonePos + NextMaxPositionOnCircle, MaxColor, SDPG_Foreground, DrawLineWidth)
168                 Вызывает PDI->DrawLine(BonePos + LastMinPositionOnCircle, BonePos + NextMinPositionOnCircle, MinColor, SDPG_Foreground, DrawLineWidth)
169                 Вызывает PDI->DrawLine(BonePos + LastMaxPositionOnCircle, BonePos + NextMaxPositionOnCircle, MaxColor, SDPG_Foreground, DrawLineWidth)
170                 Вызывает PDI->DrawLine(BonePos + NextMinPositionOnCircle, BonePos + NextMaxPositionOnCircle, MaxColor, SDPG_Foreground, DrawLineWidth)
172                 Записывает в LastMinPositionOnCircle значение NextMinPositionOnCircle
173                 Записывает в LastMaxPositionOnCircle значение NextMaxPositionOnCircle
175               Вызывает PDI->DrawLine(BonePos + LastMinPositionOnCircle, BonePos + FirstMinPositionOnCircle, MinColor, SDPG_Foreground, DrawLineWidth)
176               Вызывает PDI->DrawLine(BonePos + LastMaxPositionOnCircle, BonePos + FirstMaxPositionOnCircle, MaxColor, SDPG_Foreground, DrawLineWidth)
181         Иначе
181           Если (RuntimeNode->DriveSource == EPoseDriverSource::Translation)
183             Объявляет — const FVector LocalPos = SourceBoneTM.GetTranslation();
184             Объявляет — FVector WorldPos = EvalSpaceTM.TransformPosition(LocalPos);
185             Вызывает DrawWireDiamond(PDI, FTranslationMatrix(WorldPos), DrawPosSize, FLinearColor::Green, SDPG_Foreground)
188             Если (RuntimeNode->RBFParams.NormalizeMethod == ERBFNormalizeMethod::NormalizeWithinMedian)
190               Записывает в WorldPos значение EvalSpaceTM.TransformPosition(RuntimeNode->RBFParams.MedianReference)
192               Объявляет — FLinearColor MinColor = FLinearColor::Yellow;
193               Объявляет — FLinearColor MaxColor = MinColor.Desaturate(0.5);
195               Вызывает DrawWireDiamond(PDI, FTranslationMatrix(WorldPos), RuntimeNode->RBFParams.MedianMin, MinColor, SDPG_Foreground)
196               Вызывает DrawWireDiamond(PDI, FTranslationMatrix(WorldPos), RuntimeNode->RBFParams.MedianMax, MaxColor, SDPG_Foreground)
201         Объявляет — float TotalWeight = 0.f;
202         Объявляет — TArray<float> PerTargetWeights;
203         Вызывает PerTargetWeights.AddZeroed(RuntimeNode->PoseTargets.Num())
204         Перебор — for (const FRBFOutputWeight& Weight : RuntimeNode->OutputWeights)
206           Обновляет TotalWeight операцией += с Weight.TargetWeight
207           Записывает в PerTargetWeights[Weight.TargetIndex] значение Weight.TargetWeight
211         Цикл — for (int32 TargetIdx = 0; TargetIdx < RuntimeNode->PoseTargets.Num(); TargetIdx++)
214           Объявляет — const FPoseDriverTarget& PoseTarget = RuntimeNode->PoseTargets[TargetIdx];
215           Объявляет — const FRBFTarget& RBFTarget = RBFTargets[TargetIdx];
218           Если (PoseTarget.bIsHidden)
220             Переходит к следующей итерации — continue;
223           Если (bDrawDebugCones && PoseTarget.BoneTransforms.IsValidIndex(SourceIdx))
225             Объявляет — const FPoseDriverTransform& TargetTM = PoseTarget.BoneTransforms[SourceIdx];
227             Объявляет — const bool bSelected = (GraphNode->SelectedTargetIndex == TargetIdx);
228             Объявляет — const float AxisLength = bSelected ? (DrawAxisLength * 1.5f) : DrawAxisLength;
229             Объявляет — const float LineWidth = bSelected ? (DrawLineWidth * 3.f) : DrawLineWidth;
230             Объявляет — const float Radius = RuntimeNode->GetRadiusForTarget(RBFTarget);
232             Объявляет — const FLinearColor Color = TotalWeight <= 0.f ? FLinearColor::Black : GraphNode->GetColorFromWeight(PerTargetWeights[TargetIdx]);
234             Вызывает PDI->SetHitProxy(new HPDTargetHitProxy(TargetIdx))
237             Если (RuntimeNode->DriveSource == EPoseDriverSource::Rotation)
239               Объявляет — const FVector LocalTwistVec = TargetTM.TargetRotation.RotateVector(RuntimeNode->RBFParams.GetTwistAxisVector());
240               Объявляет — const FVector WorldTwistVec = EvalSpaceTM.TransformVectorNoScale(LocalTwistVec);
242               Объявляет — const FVector LocalSwingVec = FVector::CrossProduct(LocalTwistVec, FVector(1, 1, 1));
243               Объявляет — FVector WorldSwingVec = EvalSpaceTM.TransformVectorNoScale(LocalSwingVec);
244               Вызывает WorldSwingVec.Normalize()
246               Объявляет — const FQuat WorldTwistQ(WorldTwistVec, UE_PI * 2.0f / float(DrawConeSubdivision));
247               Объявляет — const FQuat WorldSwingQ(WorldSwingVec, FMath::DegreesToRadians(Radius));
249               Объявляет — const FVector FirstPositionOnCircle = WorldSwingQ.RotateVector(WorldTwistVec * DrawAxisLength);
250               Объявляет — FVector LastPositionOnCircle = FirstPositionOnCircle;
252               Цикл — for (int32 i = 0; i < DrawConeSubdivision; i++)
254                 Объявляет — const FVector NextPositionOnCircle = WorldTwistQ.RotateVector(LastPositionOnCircle);
255                 Вызывает PDI->DrawLine(BonePos, BonePos + NextPositionOnCircle, Color, SDPG_Foreground, DrawLineWidth)
256                 Вызывает PDI->DrawLine(BonePos + LastPositionOnCircle, BonePos + NextPositionOnCircle, Color, SDPG_Foreground, DrawLineWidth)
258                 Записывает в LastPositionOnCircle значение NextPositionOnCircle
260               Вызывает PDI->DrawLine(BonePos + LastPositionOnCircle, BonePos + FirstPositionOnCircle, Color, SDPG_Foreground, DrawLineWidth)
263             Иначе
263               Если (RuntimeNode->DriveSource == EPoseDriverSource::Translation)
265                 Объявляет — const FVector LocalPos = TargetTM.TargetTranslation;
266                 Объявляет — const FVector WorldPos = EvalSpaceTM.TransformPosition(LocalPos);
267                 Вызывает DrawWireDiamond(PDI, FTranslationMatrix(WorldPos), Radius, Color, SDPG_Foreground, LineWidth)
270             Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-999061"></a>

## FPoseDriverEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.cpp, строка 279 · function

```
bool FPoseDriverEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 279–292

```
281 Объявляет — bool bResult = FAnimNodeEditMode::HandleClick(InViewportClient, HitProxy, Click);
283 Если (HitProxy != nullptr && HitProxy->IsA(HPDTargetHitProxy::StaticGetType()))
285   Объявляет — const HPDTargetHitProxy* TargetHitProxy = static_cast<HPDTargetHitProxy*>(HitProxy);
286   Записывает в GraphNode->SelectedTargetIndex значение TargetHitProxy->TargetIndex
287   Вызывает GraphNode->SelectedTargetChangeDelegate.Broadcast()
288   Записывает в bResult значение true
291 Возвращает bResult
```

<a id="sym-999062"></a>

## FPoseDriverEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.h, строка 18 · prototype

```
void FPoseDriverEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999055)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-999063"></a>

## FPoseDriverEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.h, строка 19 · prototype

```
void FPoseDriverEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999056)

<a id="sym-999064"></a>

## FPoseDriverEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.h, строка 22 · prototype

```
void FPoseDriverEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

Комментарий исходника

```
FEdMode interface
```

<a id="sym-999065"></a>

## FPoseDriverEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/PoseDriverEditMode.h, строка 23 · prototype

```
bool FPoseDriverEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1000.md#sym-999061)

<a id="sym-999066"></a>

## FSplineIKEditMode::FSplineIKEditMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 36 · function

```
FSplineIKEditMode::FSplineIKEditMode()
```

AST · строки 36–42

```
37 Инициализирует — : SplineIKRuntimeNode(nullptr) , SplineIKGraphNode(nullptr) , SelectedSplinePoint(0) , WidgetMode(UE::Widget::WM_None)
41 Пустое тело функции.
```

<a id="sym-999067"></a>

## FSplineIKEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 44 · function

```
void FSplineIKEditMode::EnterMode(UAnimGraphNode_Base * InEditorNode,FAnimNode_Base * InRuntimeNode)
```

AST · строки 44–52

```
46 Записывает в SplineIKRuntimeNode значение static_cast<FAnimNode_SplineIK*>(InRuntimeNode)
47 Записывает в SplineIKGraphNode значение CastChecked<UAnimGraphNode_SplineIK>(InEditorNode)
49 Записывает в WidgetMode значение FindValidWidgetMode(UE::Widget::WM_None)
51 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-999068"></a>

## FSplineIKEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 54 · function

```
void FSplineIKEditMode::ExitMode()
```

AST · строки 54–60

```
56 Записывает в SplineIKGraphNode значение nullptr
57 Записывает в SplineIKRuntimeNode значение nullptr
59 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-999069"></a>

## FSplineIKEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 62 · function

```
ECoordSystem FSplineIKEditMode::GetWidgetCoordinateSystem() const
```

AST · строки 62–65

```
64 Возвращает COORD_Local
```

<a id="sym-999070"></a>

## HSplineHandleHitProxy::DECLARE_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 69 · prototype

```
HSplineHandleHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-999071"></a>

## HSplineHandleHitProxy::HSplineHandleHitProxy

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 73 · function

```
HSplineHandleHitProxy::HSplineHandleHitProxy(int32 InSplineHandleIndex)
```

AST · строки 73–77

```
74 Инициализирует — : HHitProxy(HPP_World) , SplineHandleIndex(InSplineHandleIndex)
76 Пустое тело функции.
```

<a id="sym-999072"></a>

## HSplineHandleHitProxy::GetMouseCursor

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 80 · function

```
EMouseCursor::Type HSplineHandleHitProxy::GetMouseCursor()
```

AST · строки 80–80

```
80 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-999073"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 84 · function

```
IMPLEMENT_HIT_PROXY(HSplineHandleHitProxy,HHitProxy)
```

Границы Ctags · строки 84–104

```
88 Объявляет — UDebugSkelMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
90 Вызывает USplineComponent::Draw(PDI, View, SplineIKRuntimeNode->GetTransformedSplineCurves().Position, SkelComp->GetComponentTransform().ToMatrixWithScale(), FLinearColor::Yellow, SDPG_Foreground)
92 Цикл — for (int32 SplineHandleIndex = 0; SplineHandleIndex < SplineIKRuntimeNode->GetNumControlPoints(); SplineHandleIndex++)
94   Объявляет — const FMaterialRenderProxy* SphereMaterialProxy = SelectedSplinePoint == SplineHandleIndex ? GEngine->ArrowMaterialYellow->GetRenderProxy() : GEngine->ArrowMaterial->GetRenderProxy();
96   Вызывает PDI->SetHitProxy(new HSplineHandleHitProxy(SplineHandleIndex))
97   Объявляет — FTransform StartTransform = SplineIKRuntimeNode->GetTransformedSplinePoint(SplineHandleIndex);
98   Объявляет — const double Scale = View->WorldToScreen(StartTransform.GetLocation()).W * (4.0 / View->UnscaledViewRect.Width() / View->ViewMatrices.GetViewToClip().M[0][0]);
99   Вызывает DrawSphere(PDI, StartTransform.GetLocation(), FRotator::ZeroRotator, FVector(4.0) * Scale, 64, 64, SphereMaterialProxy, SDPG_Foreground)
100   Вызывает DrawCoordinateSystem(PDI, StartTransform.GetLocation(), StartTransform.GetRotation().Rotator(), static_cast<float>(30.0 * Scale), SDPG_Foreground)
103 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-999074"></a>

## FSplineIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 106 · function

```
FVector FSplineIKEditMode::GetWidgetLocation() const
```

AST · строки 106–117

```
108 Если (SelectedSplinePoint != INDEX_NONE)
110   Объявляет — FVector Location = SplineIKRuntimeNode->GetTransformedSplinePoint(SelectedSplinePoint).GetLocation();
112   Объявляет — UDebugSkelMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
113   Возвращает SkelComp->GetComponentTransform().TransformPosition(Location)
116 Возвращает FVector::ZeroVector
```

<a id="sym-999075"></a>

## FSplineIKEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 119 · function

```
UE::Widget::EWidgetMode FSplineIKEditMode::GetWidgetMode() const
```

AST · строки 119–122

```
121 Возвращает WidgetMode
```

<a id="sym-999076"></a>

## FSplineIKEditMode::IsModeValid

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 124 · function

```
bool FSplineIKEditMode::IsModeValid(UE::Widget::EWidgetMode InWidgetMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–128

```
127 Возвращает true
```

<a id="sym-999077"></a>

## FSplineIKEditMode::GetNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 131 · function

```
UE::Widget::EWidgetMode FSplineIKEditMode::GetNextWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 131–148

```
133 Объявляет — UE::Widget::EWidgetMode InMode = InWidgetMode;
134 Выбор ветви — switch (InMode)
136   Ветка UE::Widget::WM_Translate
137     Возвращает UE::Widget::WM_Rotate
138   Ветка UE::Widget::WM_Rotate
139     Возвращает UE::Widget::WM_Scale
140   Ветка UE::Widget::WM_Scale
141     Возвращает UE::Widget::WM_Translate
142   Ветка UE::Widget::WM_TranslateRotateZ
143   Ветка UE::Widget::WM_2D
144     Выходит из ближайшего цикла или switch — break;
147 Возвращает UE::Widget::WM_None
```

<a id="sym-999078"></a>

## FSplineIKEditMode::FindValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 150 · function

```
UE::Widget::EWidgetMode FSplineIKEditMode::FindValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 150–175

```
152 Объявляет — UE::Widget::EWidgetMode InMode = InWidgetMode;
153 Объявляет — UE::Widget::EWidgetMode ValidMode = InMode;
154 Если (InMode == UE::Widget::WM_None)
157   Записывает в ValidMode значение UE::Widget::WM_Translate
161 Цикл — for (int32 Index = 0; Index < 3; Index++)
163   Если (IsModeValid(ValidMode))
165     Возвращает ValidMode
168   Записывает в ValidMode значение GetNextWidgetMode(ValidMode)
172 Записывает в ValidMode значение UE::Widget::WM_None
174 Возвращает ValidMode
```

<a id="sym-999079"></a>

## FSplineIKEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 177 · function

```
UE::Widget::EWidgetMode FSplineIKEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode CurWidgetMode)
```

AST · строки 177–183

```
179 Объявляет — UE::Widget::EWidgetMode NextWidgetMode = GetNextWidgetMode(CurWidgetMode);
180 Записывает в WidgetMode значение FindValidWidgetMode(NextWidgetMode)
182 Возвращает WidgetMode
```

<a id="sym-999080"></a>

## FSplineIKEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 185 · function

```
bool FSplineIKEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 185–189

```
187 Записывает в WidgetMode значение InWidgetMode
188 Возвращает true
```

<a id="sym-999081"></a>

## FSplineIKEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 191 · function

```
bool FSplineIKEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 191–194

```
193 Возвращает FindValidWidgetMode(InWidgetMode) == InWidgetMode
```

<a id="sym-999082"></a>

## FSplineIKEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 196 · function

```
FName FSplineIKEditMode::GetSelectedBone() const
```

AST · строки 196–199

```
198 Возвращает NAME_None
```

<a id="sym-999083"></a>

## FSplineIKEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 201 · function

```
bool FSplineIKEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 201–213

```
203 Объявляет — bool bResult = FAnimNodeEditMode::HandleClick(InViewportClient, HitProxy, Click);
205 Если (HitProxy != nullptr && HitProxy->IsA(HSplineHandleHitProxy::StaticGetType()))
207   Объявляет — HSplineHandleHitProxy* HandleHitProxy = static_cast<HSplineHandleHitProxy*>(HitProxy);
208   Записывает в SelectedSplinePoint значение HandleHitProxy->SplineHandleIndex
209   Записывает в bResult значение true
212 Возвращает bResult
```

<a id="sym-999084"></a>

## FSplineIKEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 215 · function

```
bool FSplineIKEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 215–231

```
217 Объявляет — UDebugSkelMeshComponent* SkelMeshComp = GetAnimPreviewScene().GetPreviewMeshComponent();
218 Если (SkelMeshComp)
220   Если (SelectedSplinePoint != INDEX_NONE)
222     Объявляет — FTransform Transform = SplineIKRuntimeNode->GetTransformedSplinePoint(SelectedSplinePoint);
223     Объявляет — FTransform WorldTransform = Transform * SkelMeshComp->GetComponentTransform();
224     Записывает в InMatrix значение WorldTransform.ToMatrixNoScale().RemoveTranslation()
227   Возвращает true
230 Возвращает false
```

<a id="sym-999085"></a>

## FSplineIKEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 233 · function

```
void FSplineIKEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 233–241

```
235 Если (SelectedSplinePoint != INDEX_NONE)
237   Объявляет — FVector NewLocation = SplineIKRuntimeNode->GetControlPoint(SelectedSplinePoint).GetLocation() + InTranslation;
238   Вызывает SplineIKRuntimeNode->SetControlPointLocation(SelectedSplinePoint, NewLocation)
239   Вызывает SplineIKGraphNode->Node.SetControlPointLocation(SelectedSplinePoint, NewLocation)
```

<a id="sym-999086"></a>

## FSplineIKEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 243 · function

```
void FSplineIKEditMode::DoRotation(FRotator & InRot)
```

AST · строки 243–251

```
245 Если (SelectedSplinePoint != INDEX_NONE)
247   Объявляет — FQuat NewRotation = SplineIKRuntimeNode->GetControlPoint(SelectedSplinePoint).GetRotation() * InRot.Quaternion();
248   Вызывает SplineIKRuntimeNode->SetControlPointRotation(SelectedSplinePoint, NewRotation)
249   Вызывает SplineIKGraphNode->Node.SetControlPointRotation(SelectedSplinePoint, NewRotation)
```

<a id="sym-999087"></a>

## FSplineIKEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.cpp, строка 253 · function

```
void FSplineIKEditMode::DoScale(FVector & InScale)
```

AST · строки 253–261

```
255 Если (SelectedSplinePoint != INDEX_NONE)
257   Объявляет — FVector NewScale = SplineIKRuntimeNode->GetControlPoint(SelectedSplinePoint).GetScale3D() + InScale;
258   Вызывает SplineIKRuntimeNode->SetControlPointScale(SelectedSplinePoint, NewScale)
259   Вызывает SplineIKGraphNode->Node.SetControlPointScale(SelectedSplinePoint, NewScale)
```

<a id="sym-999088"></a>

## FSplineIKEditMode::FSplineIKEditMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 24 · prototype

```
FSplineIKEditMode::FSplineIKEditMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999066)

<a id="sym-999089"></a>

## FSplineIKEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 27 · prototype

```
void FSplineIKEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999067)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-999090"></a>

## FSplineIKEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 28 · prototype

```
void FSplineIKEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999068)

<a id="sym-999091"></a>

## FSplineIKEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 29 · prototype

```
ECoordSystem FSplineIKEditMode::GetWidgetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999069)

<a id="sym-999092"></a>

## FSplineIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 30 · prototype

```
FVector FSplineIKEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999074)

<a id="sym-999093"></a>

## FSplineIKEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 31 · prototype

```
UE::Widget::EWidgetMode FSplineIKEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999075)

<a id="sym-999094"></a>

## FSplineIKEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 32 · prototype

```
UE::Widget::EWidgetMode FSplineIKEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode CurWidgetMode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999079)

<a id="sym-999095"></a>

## FSplineIKEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 33 · prototype

```
bool FSplineIKEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999080)

<a id="sym-999096"></a>

## FSplineIKEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 34 · prototype

```
bool FSplineIKEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999081)

<a id="sym-999097"></a>

## FSplineIKEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 35 · prototype

```
FName FSplineIKEditMode::GetSelectedBone() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999082)

<a id="sym-999098"></a>

## FSplineIKEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 36 · prototype

```
bool FSplineIKEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1000.md#sym-999084)

<a id="sym-999099"></a>

## FSplineIKEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 37 · prototype

```
void FSplineIKEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-1000.md#sym-999085)

<a id="sym-999100"></a>

## FSplineIKEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 38 · prototype

```
void FSplineIKEditMode::DoRotation(FRotator & InRot)
```

[Разбор связанной реализации](symbols-1000.md#sym-999086)

<a id="sym-999101"></a>

## FSplineIKEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 39 · prototype

```
void FSplineIKEditMode::DoScale(FVector & InScale)
```

[Разбор связанной реализации](symbols-1000.md#sym-999087)

<a id="sym-999102"></a>

## FSplineIKEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 42 · prototype

```
void FSplineIKEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

Комментарий исходника

```
FEdMode interface
```

<a id="sym-999103"></a>

## FSplineIKEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 43 · prototype

```
bool FSplineIKEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1000.md#sym-999083)

<a id="sym-999104"></a>

## FSplineIKEditMode::IsModeValid

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 47 · prototype

```
bool FSplineIKEditMode::IsModeValid(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999076)

Комментарий исходника

```
Mode helper functions
```

<a id="sym-999105"></a>

## FSplineIKEditMode::GetNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 48 · prototype

```
UE::Widget::EWidgetMode FSplineIKEditMode::GetNextWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999077)

<a id="sym-999106"></a>

## FSplineIKEditMode::FindValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/SplineIKEditMode.h, строка 49 · prototype

```
UE::Widget::EWidgetMode FSplineIKEditMode::FindValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999078)

<a id="sym-999107"></a>

## HTwoBoneIKProxy::DECLARE_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 37 · prototype

```
HTwoBoneIKProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-999108"></a>

## HTwoBoneIKProxy::HTwoBoneIKProxy

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 39 · function

```
HTwoBoneIKProxy::HTwoBoneIKProxy(FTwoBoneIKEditMode::BoneSelectModeType InBoneSelectMode)
```

AST · строки 39–42

```
40 Инициализирует — : HHitProxy(HPP_Wireframe) , BoneSelectMode(InBoneSelectMode)
42 Пустое тело функции.
```

<a id="sym-999109"></a>

## HTwoBoneIKProxy::GetMouseCursor

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 44 · function

```
EMouseCursor::Type HTwoBoneIKProxy::GetMouseCursor()
```

AST · строки 44–47

```
46 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-999110"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 52 · prototype

```
IMPLEMENT_HIT_PROXY(HTwoBoneIKProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-999111"></a>

## FTwoBoneIKEditMode::FTwoBoneIKEditMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 54 · function

```
FTwoBoneIKEditMode::FTwoBoneIKEditMode()
```

AST · строки 54–60

```
55 Инициализирует — : TwoBoneIKRuntimeNode(nullptr) , TwoBoneIKGraphNode(nullptr) , BoneSelectMode(BSM_EndEffector) , PreviousBoneSpace(BCS_BoneSpace)
59 Пустое тело функции.
```

<a id="sym-999112"></a>

## FTwoBoneIKEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 63 · function

```
void FTwoBoneIKEditMode::EnterMode(UAnimGraphNode_Base * InEditorNode,FAnimNode_Base * InRuntimeNode)
```

AST · строки 63–71

```
65 Записывает в TwoBoneIKRuntimeNode значение static_cast<FAnimNode_TwoBoneIK*>(InRuntimeNode)
66 Записывает в TwoBoneIKGraphNode значение CastChecked<UAnimGraphNode_TwoBoneIK>(InEditorNode)
68 Записывает в PreviousBoneSpace значение TwoBoneIKGraphNode->Node.EffectorLocationSpace
70 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-999113"></a>

## FTwoBoneIKEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 73 · function

```
void FTwoBoneIKEditMode::ExitMode()
```

AST · строки 73–79

```
75 Записывает в TwoBoneIKGraphNode значение nullptr
76 Записывает в TwoBoneIKRuntimeNode значение nullptr
78 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-999114"></a>

## FTwoBoneIKEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 82 · function

```
void FTwoBoneIKEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 82–97

```
84 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetAnimPreviewScene().GetPreviewMeshComponent();
85 Если (SkelMeshComp && SkelMeshComp->GetSkeletalMeshAsset() && SkelMeshComp->GetSkeletalMeshAsset()->GetSkeleton())
87   Объявляет — USkeleton* Skeleton = SkelMeshComp->GetSkeletalMeshAsset()->GetSkeleton();
89   Вызывает PDI->SetHitProxy(new HTwoBoneIKProxy(BSM_EndEffector))
90   Вызывает DrawTargetLocation(PDI, BSM_EndEffector, FColor(255, 128, 128), FColor(180, 128, 128))
91   Вызывает PDI->SetHitProxy(new HTwoBoneIKProxy(BSM_JointTarget))
92   Вызывает DrawTargetLocation(PDI, BSM_JointTarget, FColor(128, 255, 128), FColor(128, 180, 128))
93   Вызывает PDI->SetHitProxy(nullptr)
96 Вызывает FAnimNodeEditMode::Render(View, Viewport, PDI)
```

<a id="sym-999115"></a>

## FTwoBoneIKEditMode::DrawTargetLocation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 99 · function

```
void FTwoBoneIKEditMode::DrawTargetLocation(FPrimitiveDrawInterface * PDI,BoneSelectModeType InBoneSelectMode,const FColor & TargetColor,const FColor & BoneColor) const
```

AST · строки 99–117

```
101 Объявляет — EBoneControlSpace SpaceBase;
102 Если (InBoneSelectMode == BSM_EndEffector)
104   Записывает в SpaceBase значение TwoBoneIKRuntimeNode->EffectorLocationSpace
106 Иначе
108   Записывает в SpaceBase значение TwoBoneIKRuntimeNode->JointTargetLocationSpace
111 Объявляет — const bool bInBoneSpace = (SpaceBase == BCS_ParentBoneSpace) || (SpaceBase == BCS_BoneSpace);
112 Объявляет — FVector Location = GetWidgetLocation(InBoneSelectMode);
113 Объявляет — FMatrix Matrix = FTransform(Location).ToMatrixNoScale();
115 Вызывает DrawCoordinateSystem( PDI, Location, FRotator::ZeroRotator, 20.f, SDPG_Foreground )
116 Вызывает DrawWireDiamond( PDI, Matrix, 4.f, bInBoneSpace ? BoneColor : TargetColor, SDPG_Foreground )
```

<a id="sym-999116"></a>

## FTwoBoneIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 119 · function

```
FVector FTwoBoneIKEditMode::GetWidgetLocation(BoneSelectModeType InBoneSelectMode) const
```

AST · строки 119–149

```
121 Объявляет — EBoneControlSpace Space;
122 Объявляет — FVector Location;
123 Объявляет — FBoneSocketTarget Target;
125 Если (InBoneSelectMode == BSM_EndEffector)
127   Записывает в Space значение TwoBoneIKRuntimeNode->EffectorLocationSpace
128   Записывает в Location значение TwoBoneIKRuntimeNode->EffectorLocation
129   Записывает в Target значение TwoBoneIKRuntimeNode->EffectorTarget
131 Иначе
133   Записывает в Space значение TwoBoneIKRuntimeNode->JointTargetLocationSpace
134   Записывает в Location значение TwoBoneIKRuntimeNode->JointTargetLocation
135   Записывает в Target значение TwoBoneIKRuntimeNode->JointTarget
138 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
141 Если (TwoBoneIKRuntimeNode->ForwardedPose.GetPose().GetNumBones() > 0)
143   Возвращает ConvertWidgetLocation(SkelComp, TwoBoneIKRuntimeNode->ForwardedPose, Target, Location, Space)
145 Иначе
147   Возвращает SkelComp->GetComponentTransform().GetLocation()
```

<a id="sym-999117"></a>

## FTwoBoneIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 151 · function

```
FVector FTwoBoneIKEditMode::GetWidgetLocation() const
```

Возвращает результат GetWidgetLocation с аргументами BoneSelectMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает GetWidgetLocation(BoneSelectMode)
```

<a id="sym-999118"></a>

## FTwoBoneIKEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 156 · function

```
UE::Widget::EWidgetMode FTwoBoneIKEditMode::GetWidgetMode() const
```

AST · строки 156–166

```
158 Объявляет — int32 BoneIndex = GetAnimPreviewScene().GetPreviewMeshComponent()->GetBoneIndex(TwoBoneIKGraphNode->Node.IKBone.BoneName);
160 Если (BoneIndex != INDEX_NONE)
162   Возвращает UE::Widget::WM_Translate
165 Возвращает UE::Widget::WM_None
```

<a id="sym-999119"></a>

## FTwoBoneIKEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 168 · function

```
bool FTwoBoneIKEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

Результат определяет оператор == для левого операнда InWidgetMode и правого операнда UE::Widget::WM_Translate.

AST · строки 168–171

```
170 Возвращает InWidgetMode == UE::Widget::WM_Translate
```

<a id="sym-999120"></a>

## FTwoBoneIKEditMode::GetSelectedTarget

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 173 · function

```
FBoneSocketTarget FTwoBoneIKEditMode::GetSelectedTarget() const
```

AST · строки 173–195

```
176 Если (BoneSelectMode == BSM_EndEffector)
178   Если (TwoBoneIKRuntimeNode->EffectorLocationSpace == EBoneControlSpace::BCS_BoneSpace || TwoBoneIKRuntimeNode->EffectorLocationSpace == EBoneControlSpace::BCS_ParentBoneSpace)
181     Возвращает TwoBoneIKRuntimeNode->EffectorTarget
185 Иначе
185   Если (BoneSelectMode == BSM_JointTarget)
187     Если (TwoBoneIKRuntimeNode->JointTargetLocationSpace == EBoneControlSpace::BCS_BoneSpace || TwoBoneIKRuntimeNode->JointTargetLocationSpace == EBoneControlSpace::BCS_ParentBoneSpace)
190       Возвращает TwoBoneIKRuntimeNode->JointTarget
194 Возвращает FBoneSocketTarget()
```

<a id="sym-999121"></a>

## FTwoBoneIKEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 197 · function

```
bool FTwoBoneIKEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 197–209

```
199 Объявляет — bool bResult = FAnimNodeEditMode::HandleClick(InViewportClient, HitProxy, Click);
201 Если (HitProxy != nullptr && HitProxy->IsA(HTwoBoneIKProxy::StaticGetType()))
203   Объявляет — HTwoBoneIKProxy* TwoBoneIKHitProxy = static_cast<HTwoBoneIKProxy*>(HitProxy);
204   Записывает в BoneSelectMode значение TwoBoneIKHitProxy->BoneSelectMode
205   Записывает в bResult значение true
208 Возвращает bResult
```

<a id="sym-999122"></a>

## FTwoBoneIKEditMode::Tick

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 211 · function

```
void FTwoBoneIKEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 211–217

```
213 Вызывает FAnimNodeEditMode::Tick(ViewportClient, DeltaTime)
216 Записывает в PreviousBoneSpace значение TwoBoneIKGraphNode->Node.EffectorLocationSpace
```

<a id="sym-999123"></a>

## FTwoBoneIKEditMode::OnExternalNodePropertyChange

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 219 · function

```
void FTwoBoneIKEditMode::OnExternalNodePropertyChange(FPropertyChangedEvent & InPropertyEvent)
```

AST · строки 219–222

```
220 Пустое тело функции.
```

<a id="sym-999124"></a>

## FTwoBoneIKEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.cpp, строка 224 · function

```
void FTwoBoneIKEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 224–244

```
226 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
228 Если (BoneSelectMode == BSM_EndEffector)
230   Объявляет — FVector Offset = ConvertCSVectorToBoneSpace(SkelComp, InTranslation, TwoBoneIKRuntimeNode->ForwardedPose, GetSelectedTarget(), TwoBoneIKGraphNode->Node.EffectorLocationSpace);
232   Обновляет TwoBoneIKRuntimeNode->EffectorLocation операцией += с Offset
233   Записывает в TwoBoneIKGraphNode->Node.EffectorLocation значение TwoBoneIKRuntimeNode->EffectorLocation
234   Вызывает TwoBoneIKGraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, EffectorLocation), TwoBoneIKRuntimeNode->EffectorLocation)
236 Иначе
236   Если (BoneSelectMode == BSM_JointTarget)
238     Объявляет — FVector Offset = ConvertCSVectorToBoneSpace(SkelComp, InTranslation, TwoBoneIKRuntimeNode->ForwardedPose, GetSelectedTarget(), TwoBoneIKGraphNode->Node.JointTargetLocationSpace);
240     Обновляет TwoBoneIKRuntimeNode->JointTargetLocation операцией += с Offset
241     Записывает в TwoBoneIKGraphNode->Node.JointTargetLocation значение TwoBoneIKRuntimeNode->JointTargetLocation
242     Вызывает TwoBoneIKGraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, JointTargetLocation), TwoBoneIKRuntimeNode->JointTargetLocation)
```

<a id="sym-999125"></a>

## FTwoBoneIKEditMode::FTwoBoneIKEditMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 33 · prototype

```
FTwoBoneIKEditMode::FTwoBoneIKEditMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999111)

<a id="sym-999126"></a>

## FTwoBoneIKEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 36 · prototype

```
void FTwoBoneIKEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-1000.md#sym-999112)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-999127"></a>

## FTwoBoneIKEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 37 · prototype

```
void FTwoBoneIKEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-1000.md#sym-999113)

<a id="sym-999128"></a>

## FTwoBoneIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 38 · prototype

```
FVector FTwoBoneIKEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999117)

<a id="sym-999129"></a>

## FTwoBoneIKEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 39 · prototype

```
UE::Widget::EWidgetMode FTwoBoneIKEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999118)

<a id="sym-999130"></a>

## FTwoBoneIKEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 40 · prototype

```
bool FTwoBoneIKEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999119)

<a id="sym-999131"></a>

## FTwoBoneIKEditMode::GetSelectedTarget

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 41 · prototype

```
FBoneSocketTarget FTwoBoneIKEditMode::GetSelectedTarget() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999120)

<a id="sym-999132"></a>

## FTwoBoneIKEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 42 · prototype

```
void FTwoBoneIKEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-1000.md#sym-999124)

<a id="sym-999133"></a>

## FTwoBoneIKEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 45 · prototype

```
void FTwoBoneIKEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1000.md#sym-999114)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-999134"></a>

## FTwoBoneIKEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 46 · prototype

```
bool FTwoBoneIKEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1000.md#sym-999121)

<a id="sym-999135"></a>

## FTwoBoneIKEditMode::Tick

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 47 · prototype

```
void FTwoBoneIKEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1000.md#sym-999122)

<a id="sym-999136"></a>

## FTwoBoneIKEditMode::OnExternalNodePropertyChange

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 50 · prototype

```
void FTwoBoneIKEditMode::OnExternalNodePropertyChange(FPropertyChangedEvent & InPropertyEvent)
```

[Разбор связанной реализации](symbols-1000.md#sym-999123)

<a id="sym-999137"></a>

## FTwoBoneIKEditMode::DrawTargetLocation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 55 · prototype

```
void FTwoBoneIKEditMode::DrawTargetLocation(FPrimitiveDrawInterface * PDI,BoneSelectModeType InBoneSelectMode,const FColor & TargetColor,const FColor & BoneColor) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999115)

Комментарий исходника

```
Helper function for Render()
```

<a id="sym-999138"></a>

## FTwoBoneIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/TwoBoneIKEditMode.h, строка 58 · prototype

```
FVector FTwoBoneIKEditMode::GetWidgetLocation(BoneSelectModeType InBoneSelectMode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999116)

Комментарий исходника

```
Helper funciton for GetWidgetLocation() and joint rendering
```

<a id="sym-999139"></a>

## UK2Node_AnimGetter::PostLoad

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 47 · function

```
void UK2Node_AnimGetter::PostLoad()
```

AST · строки 47–55

```
49 Вызывает Super::PostLoad()
51 Если (!HasAnyFlags(RF_ClassDefaultObject))
53   Вызывает RegisterDelegates()
```

<a id="sym-999140"></a>

## UK2Node_AnimGetter::PostPlacedNewNode

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 57 · function

```
void UK2Node_AnimGetter::PostPlacedNewNode()
```

AST · строки 57–62

```
59 Вызывает Super::PostPlacedNewNode()
61 Вызывает RegisterDelegates()
```

<a id="sym-999141"></a>

## UK2Node_AnimGetter::RegisterDelegates

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 64 · function

```
void UK2Node_AnimGetter::RegisterDelegates()
```

AST · строки 64–76

```
66 Если (!HasAnyFlags(RF_Transient) && HasValidBlueprint())
68   Если (UAnimBlueprint* ABP = CastChecked<UAnimBlueprint>(GetBlueprint()))
70     Записывает в GraphRenameHandle значение ABP->OnGraphRenamedEvent().AddLambda([this](UEdGraph*, FName, FName) { UpdateCachedTitle(); })
```

<a id="sym-999142"></a>

## UK2Node_AnimGetter::RegisterDelegates::__anond230432e0102

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 71 · function

```
UK2Node_AnimGetter::RegisterDelegates::__anond230432e0102(UEdGraph*, FName, FName)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Вызывает UpdateCachedTitle()
```

<a id="sym-999143"></a>

## UK2Node_AnimGetter::UnregisterDelegates

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 78 · function

```
void UK2Node_AnimGetter::UnregisterDelegates()
```

AST · строки 78–87

```
80 Если (!HasAnyFlags(RF_Transient) && HasValidBlueprint())
82   Если (UAnimBlueprint* ABP = CastChecked<UAnimBlueprint>(GetBlueprint()))
84     Вызывает ABP->OnGraphRenamedEvent().Remove(GraphRenameHandle)
```

<a id="sym-999144"></a>

## UK2Node_AnimGetter::BeginDestroy

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 89 · function

```
void UK2Node_AnimGetter::BeginDestroy()
```

AST · строки 89–94

```
91 Вызывает Super::BeginDestroy()
93 Вызывает UnregisterDelegates()
```

<a id="sym-999145"></a>

## UK2Node_AnimGetter::Serialize

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 96 · function

```
void UK2Node_AnimGetter::Serialize(FArchive & Ar)
```

AST · строки 96–105

```
98 Вызывает Super::Serialize(Ar)
99 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
101 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::FixBrokenStateMachineReferencesInTransitionGetters)
103   Вызывает RestoreStateMachineNode()
```

<a id="sym-999146"></a>

## UK2Node_AnimGetter::PostPasteNode

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 107 · function

```
void UK2Node_AnimGetter::PostPasteNode()
```

AST · строки 107–115

```
109 Вызывает Super::PostPasteNode()
111 Записывает в SourceAnimBlueprint значение Cast<UAnimBlueprint>(GetBlueprint())
112 Вызывает RestoreStateMachineState()
113 Вызывает RestoreStateMachineNode()
114 Вызывает UpdateCachedTitle()
```

<a id="sym-999147"></a>

## UK2Node_AnimGetter::AllocateDefaultPins

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 117 · function

```
void UK2Node_AnimGetter::AllocateDefaultPins()
```

AST · строки 117–144

```
119 Вызывает Super::AllocateDefaultPins()
121 Объявляет — TArray<UEdGraphPin*> PinsToHide;
122 Объявляет — TArray<FString> PinNames;
126 Вызывает PinNames.Add(TEXT("CurrentTime"))
127 Вызывает PinNames.Add(TEXT("AssetPlayerIndex"))
128 Вызывает PinNames.Add(TEXT("MachineIndex"))
129 Вызывает PinNames.Add(TEXT("StateIndex"))
130 Вызывает PinNames.Add(TEXT("TransitionIndex"))
132 Перебор — for(FString& PinName : PinNames)
134   Если (UEdGraphPin* FoundPin = FindPin(PinName))
136     Вызывает PinsToHide.Add(FoundPin)
140 Перебор — for(UEdGraphPin* Pin : PinsToHide)
142   Записывает в Pin->bHidden значение true
```

<a id="sym-999148"></a>

## UK2Node_AnimGetter::GetNodeTitle

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 146 · function

```
FText UK2Node_AnimGetter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 146–149

```
148 Возвращает CachedTitle
```

<a id="sym-999149"></a>

## UK2Node_AnimGetter::CanCreateUnderSpecifiedSchema

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 151 · function

```
bool UK2Node_AnimGetter::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 151–154

```
153 Возвращает Cast<UAnimationGraphSchema>(Schema) != NULL || Cast<UAnimationTransitionSchema>(Schema) != NULL
```

<a id="sym-999150"></a>

## UK2Node_AnimGetter::GetMenuActions

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 156 · function

```
void UK2Node_AnimGetter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 156–314

```
159 Объявляет — UClass* ActionKey = GetClass();
160 Объявляет — const UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(ActionRegistrar.GetActionKeyFilter());
161 Если (AnimBlueprint && ActionRegistrar.IsOpenForRegistration(AnimBlueprint))
163   Объявляет — UClass* BPClass = *AnimBlueprint->ParentClass;
164   Цикл с условием — while(BPClass && !BPClass->HasAnyClassFlags(CLASS_Native))
166     Записывает в BPClass значение BPClass->GetSuperClass()
169   Если (BPClass)
171     Объявляет — TArray<UFunction*> AnimGetters;
172     Цикл — for(TFieldIterator<UFunction> FuncIter(BPClass) ; FuncIter ; ++FuncIter)
174       Объявляет — UFunction* Func = *FuncIter;
176       Если (Func->HasMetaData(TEXT("AnimGetter")) && Func->HasAnyFunctionFlags(FUNC_Native))
178         Вызывает AnimGetters.Add(Func)
182     Объявляет — auto UiSpecOverride = [](const FBlueprintActionContext& /*Context*/, const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, FText Title) { UiSpecOut->MenuName = Title; };
187     Объявляет — TArray<UAnimGraphNode_AssetPlayerBase*> AssetPlayerNodes;
188     Объявляет — TArray<UAnimGraphNode_StateMachine*> MachineNodes;
189     Объявляет — TArray<UAnimStateNode*> StateNodes;
190     Объявляет — TArray<UAnimStateTransitionNode*> TransitionNodes;
191     Объявляет — TArray<UAnimStateAliasNode*> AliasNodes;
193     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, AssetPlayerNodes)
194     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, MachineNodes)
195     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, StateNodes)
196     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, TransitionNodes)
197     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, AliasNodes)
199     Перебор — for(UFunction* Getter : AnimGetters)
201       Объявляет — FNodeSpawnData Params;
202       Записывает в Params.AnimInstanceClass значение BPClass
203       Записывает в Params.Getter значение Getter
204       Записывает в Params.SourceBlueprint значение AnimBlueprint
205       Записывает в Params.GetterContextString значение Getter->GetMetaData(TEXT("GetterContext"))
207       Если (GetterRequiresParameter(Getter, TEXT("AssetPlayerIndex")))
209         Перебор — for(UAnimGraphNode_Base* AssetNode : AssetPlayerNodes)
212           Если (UAnimationAsset* NodeAsset = AssetNode->GetAnimationAsset())
214             Записывает в Params.SourceNode значение AssetNode
215             Вызывает UpdateCachedTitle(Params)
217             Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UK2Node_AnimGetter::StaticClass(), /*AssetNode->GetGraph()*/nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateUObject(const_cast<UK2Node_AnimGetter*>(this), &UK2Node_AnimGetter::PostSpawnNodeSetup, Params));
218             Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, Params.CachedTitle)
219             Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, Spawner)
223       Иначе
223         Если (GetterRequiresParameter(Getter, TEXT("MachineIndex")))
225           Если (GetterRequiresParameter(Getter, TEXT("StateIndex")))
227             Перебор — for(UAnimStateNode* StateNode : StateNodes)
230               Объявляет — UAnimationStateMachineGraph* Graph = Cast<UAnimationStateMachineGraph>(StateNode->GetOuter());
231               Если (Graph)
233                 Если (UAnimGraphNode_StateMachine* MachineNode = Cast<UAnimGraphNode_StateMachine>(Graph->GetOuter()))
235                   Записывает в Params.SourceNode значение MachineNode
239               Записывает в Params.SourceStateNode значение StateNode
240               Вызывает UpdateCachedTitle(Params)
242               Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UK2Node_AnimGetter::StaticClass(), /*StateNode->GetGraph()*/nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateUObject(const_cast<UK2Node_AnimGetter*>(this), &UK2Node_AnimGetter::PostSpawnNodeSetup, Params));
243               Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, Params.CachedTitle)
244               Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, Spawner)
247             Перебор — for (UAnimStateAliasNode* AliasNode : AliasNodes)
250               Объявляет — UAnimationStateMachineGraph* Graph = Cast<UAnimationStateMachineGraph>(AliasNode->GetOuter());
251               Если (Graph)
253                 Если (UAnimGraphNode_StateMachine* MachineNode = Cast<UAnimGraphNode_StateMachine>(Graph->GetOuter()))
255                   Записывает в Params.SourceNode значение MachineNode
259               Записывает в Params.SourceStateNode значение AliasNode
260               Вызывает UpdateCachedTitle(Params)
262               Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UK2Node_AnimGetter::StaticClass(), /*AliasNode->GetGraph()*/nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateUObject(const_cast<UK2Node_AnimGetter*>(this), &UK2Node_AnimGetter::PostSpawnNodeSetup, Params));
263               Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, Params.CachedTitle)
264               Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, Spawner)
267           Иначе
267             Если (GetterRequiresParameter(Getter, TEXT("TransitionIndex")))
269               Перебор — for(UAnimStateTransitionNode* TransitionNode : TransitionNodes)
271                 Объявляет — UAnimationStateMachineGraph* Graph = Cast<UAnimationStateMachineGraph>(TransitionNode->GetOuter());
272                 Если (Graph)
274                   Если (UAnimGraphNode_StateMachine* MachineNode = Cast<UAnimGraphNode_StateMachine>(Graph->GetOuter()))
276                     Записывает в Params.SourceNode значение MachineNode
280                 Записывает в Params.SourceStateNode значение TransitionNode
281                 Вызывает UpdateCachedTitle(Params)
283                 Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UK2Node_AnimGetter::StaticClass(), /*TransitionNode->GetGraph()*/nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateUObject(const_cast<UK2Node_AnimGetter*>(this), &UK2Node_AnimGetter::PostSpawnNodeSetup, Params));
284                 Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, Params.CachedTitle)
285                 Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, Spawner)
288             Иначе
291               Перебор — for(UAnimGraphNode_StateMachine* MachineNode : MachineNodes)
293                 Записывает в Params.SourceNode значение MachineNode
294                 Вызывает UpdateCachedTitle(Params)
296                 Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UK2Node_AnimGetter::StaticClass(), /*MachineNode*/nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateUObject(const_cast<UK2Node_AnimGetter*>(this), &UK2Node_AnimGetter::PostSpawnNodeSetup, Params));
297                 Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, Params.CachedTitle)
298                 Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, Spawner)
302         Иначе
305           Вызывает UpdateCachedTitle(Params)
307           Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UK2Node_AnimGetter::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateUObject(const_cast<UK2Node_AnimGetter*>(this), &UK2Node_AnimGetter::PostSpawnNodeSetup, Params));
308           Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, Params.CachedTitle)
309           Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, Spawner)
```

<a id="sym-999151"></a>

## UK2Node_AnimGetter::GetMenuActions::__anond230432e0202

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 183 · function

```
UK2Node_AnimGetter::GetMenuActions::__anond230432e0202(const FBlueprintActionContext& , const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, FText Title)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Записывает в UiSpecOut->MenuName значение Title
```

<a id="sym-999152"></a>

## UK2Node_AnimGetter::ValidateNodeDuringCompilation

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 316 · function

```
void UK2Node_AnimGetter::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 316–329

```
318 Объявляет — const bool bAssetPlayerIndexRequired = GetterRequiresParameter(GetTargetFunction(), TEXT("AssetPlayerIndex"));
319 Объявляет — const bool bMachineIndexRequired = GetterRequiresParameter(GetTargetFunction(), TEXT("MachineIndex"));
320 Объявляет — const bool bTransitionIndexRequired = GetterRequiresParameter(GetTargetFunction(), TEXT("TransitionIndex"));
321 Объявляет — const bool bStateIndexRequired = GetterRequiresParameter(GetTargetFunction(), TEXT("StateIndex"));
323 Объявляет — const bool bSourceNodeRequired = bAssetPlayerIndexRequired || bMachineIndexRequired || bTransitionIndexRequired || bStateIndexRequired;
325 Если (bSourceNodeRequired && SourceNode == nullptr)
327   Вызывает MessageLog.Error(TEXT("@@ contains invalid data. Please delete and recreate the node."), this)
```

<a id="sym-999153"></a>

## UK2Node_AnimGetter::IsActionFilteredOut

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 331 · function

```
bool UK2Node_AnimGetter::IsActionFilteredOut(FBlueprintActionFilter const & Filter)
```

AST · строки 331–443

```
333 Если (Filter.Context.Graphs.Num() > 0)
335   Объявляет — UEdGraph* CurrGraph = Filter.Context.Graphs[0];
337   Если (CurrGraph && Filter.Context.Blueprints.Num() > 0)
339     Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Filter.Context.Blueprints[0]);
340     Вызывает check(AnimBlueprint)
342     Если (SourceAnimBlueprint == AnimBlueprint)
345       Объявляет — UClass* NativeInstanceClass = AnimBlueprint->ParentClass;
346       Цикл с условием — while(NativeInstanceClass && !NativeInstanceClass->HasAnyClassFlags(CLASS_Native))
348         Записывает в NativeInstanceClass значение NativeInstanceClass->GetSuperClass()
351       Если (GetterClass != NativeInstanceClass)
354         Возвращает true
357       Объявляет — const UEdGraphSchema* Schema = CurrGraph->GetSchema();
360       Если (!IsContextValidForSchema(Schema))
362         Возвращает true
365       Если (Cast<UAnimationTransitionSchema>(Schema) || Cast<UAnimationCustomTransitionSchema>(Schema))
367         Если (!SourceNode && !SourceStateNode)
370           Возвращает false
374         Если (SourceNode)
376           Если (UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(CurrGraph->GetOuter()))
378             Если (SourceStateNode)
380               Если (UAnimStateTransitionNode* SourceTransitionNode = Cast<UAnimStateTransitionNode>(SourceStateNode))
383                 Если (SourceTransitionNode == TransitionNode)
385                   Возвращает false
388               Иначе
388                 Если (UAnimStateNode* PreviousStateNode = Cast<UAnimStateNode>(TransitionNode->GetPreviousState()))
391                   Если (SourceStateNode == PreviousStateNode)
393                     Возвращает false
396                 Иначе
396                   Если (UAnimStateAliasNode* PreviousAliasNode = Cast<UAnimStateAliasNode>(TransitionNode->GetPreviousState()))
399                     Если (SourceStateNode == PreviousAliasNode)
401                       Возвращает false
405             Иначе
405               Если (UAnimGraphNode_StateMachine* MachineNode = Cast<UAnimGraphNode_StateMachine>(SourceNode))
408                 Возвращает false
410               Иначе
410                 Если (UAnimStateNode* PrevStateNode = Cast<UAnimStateNode>(TransitionNode->GetPreviousState()))
413                   Если (SourceNode && SourceNode->GetGraph() == PrevStateNode->BoundGraph)
415                     Возвращает false
421       Иначе
421         Если (Cast<UAnimationGraphSchema>(Schema))
424           Если (SourceStateNode)
426             Перебор — for(UBlueprint* Blueprint : Filter.Context.Blueprints)
428               Объявляет — TArray<UAnimStateNode*> StateNodes;
429               Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(Blueprint, StateNodes)
431               Если (StateNodes.Contains(SourceStateNode))
433                 Возвращает false
442 Возвращает true
```

<a id="sym-999154"></a>

## UK2Node_AnimGetter::RestoreStateMachineState

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 445 · function

```
void UK2Node_AnimGetter::RestoreStateMachineState()
```

AST · строки 445–457

```
447 Если (SourceStateNode)
449   Если (UAnimationTransitionGraph* TransitionGraph = Cast<UAnimationTransitionGraph>(GetOuter()))
451     Если (UAnimStateTransitionNode* StateTransitionNode = Cast<UAnimStateTransitionNode>(TransitionGraph->GetOuter()))
453       Записывает в SourceStateNode значение StateTransitionNode->GetPreviousState()
```

<a id="sym-999155"></a>

## UK2Node_AnimGetter::RestoreStateMachineNode

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 459 · function

```
void UK2Node_AnimGetter::RestoreStateMachineNode()
```

AST · строки 459–472

```
461 Если (SourceStateNode)
463   Объявляет — UAnimationStateMachineGraph* Graph = Cast<UAnimationStateMachineGraph>(SourceStateNode->GetOuter());
464   Если (Graph)
466     Если (UAnimGraphNode_StateMachine* MachineNode = Cast<UAnimGraphNode_StateMachine>(Graph->GetOuter()))
468       Записывает в SourceNode значение MachineNode
```

<a id="sym-999156"></a>

## UK2Node_AnimGetter::GetterRequiresParameter

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 474 · function

```
bool UK2Node_AnimGetter::GetterRequiresParameter(const UFunction * Getter,FString ParamName)
```

AST · строки 474–490

```
476 Объявляет — bool bRequiresParameter = false;
478 Цикл — for(TFieldIterator<FProperty> PropIt(Getter); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
480   Объявляет — FProperty* Prop = *PropIt;
482   Если (Prop->GetName() == ParamName)
484     Записывает в bRequiresParameter значение true
485     Выходит из ближайшего цикла или switch — break;
489 Возвращает bRequiresParameter
```

<a id="sym-999157"></a>

## UK2Node_AnimGetter::PostSpawnNodeSetup

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 493 · function

```
void UK2Node_AnimGetter::PostSpawnNodeSetup(UEdGraphNode * NewNode,bool bIsTemplateNode,FNodeSpawnData SpawnData)
```

AST · строки 493–506

```
495 Объявляет — UK2Node_AnimGetter* TypedNode = CastChecked<UK2Node_AnimGetter>(NewNode);
498 Записывает в TypedNode->SourceNode значение SpawnData.SourceNode
499 Записывает в TypedNode->SourceStateNode значение SpawnData.SourceStateNode
500 Записывает в TypedNode->GetterClass значение SpawnData.AnimInstanceClass
501 Записывает в TypedNode->SourceAnimBlueprint значение SpawnData.SourceBlueprint
502 Вызывает TypedNode->SetFromFunction((UFunction*)SpawnData.Getter)
503 Записывает в TypedNode->CachedTitle значение SpawnData.CachedTitle
505 Вызывает SpawnData.GetterContextString.ParseIntoArray(TypedNode->Contexts, TEXT("|"), 1)
```

<a id="sym-999158"></a>

## UK2Node_AnimGetter::IsContextValidForSchema

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 508 · function

```
bool UK2Node_AnimGetter::IsContextValidForSchema(const UEdGraphSchema * Schema) const
```

AST · строки 508–533

```
510 Если (Contexts.Num() == 0)
513   Возвращает true
516 Объявляет — const FString& Context = Contexts[0];
518 Объявляет — UClass* ClassToCheck = nullptr;
519 Если (Context == TEXT("CustomBlend"))
521   Записывает в ClassToCheck значение UAnimationCustomTransitionSchema::StaticClass()
523 Иначе
523   Если (Context == TEXT("Transition"))
525     Записывает в ClassToCheck значение UAnimationTransitionSchema::StaticClass()
527   Иначе
527     Если (Context == TEXT("AnimGraph"))
529       Записывает в ClassToCheck значение UAnimationGraphSchema::StaticClass()
532 Возвращает Schema->GetClass() == ClassToCheck
```

<a id="sym-999159"></a>

## UK2Node_AnimGetter::UpdateCachedTitle

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 535 · function

```
void UK2Node_AnimGetter::UpdateCachedTitle(FNodeSpawnData & SpawnData)
```

AST · строки 535–538

```
537 Записывает в SpawnData.CachedTitle значение GenerateTitle((UFunction*)SpawnData.Getter, SpawnData.SourceStateNode, SpawnData.SourceNode)
```

<a id="sym-999160"></a>

## UK2Node_AnimGetter::GenerateTitle

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 540 · function

```
FText UK2Node_AnimGetter::GenerateTitle(UFunction * Getter,UAnimStateNodeBase * SourceStateNode,UAnimGraphNode_Base * SourceNode)
```

AST · строки 540–579

```
542 Объявляет — static const FText InvalidNodeTitle = LOCTEXT("NodeTitleInvalid", "{0} (Invalid node)");
544 Если (GetterRequiresParameter(Getter, TEXT("AssetPlayerIndex")))
546   Если (!SourceNode)
548     Возвращает FText::Format(InvalidNodeTitle, Getter->GetDisplayNameText())
551   Если (UAnimationAsset* NodeAsset = SourceNode->GetAnimationAsset())
553     Возвращает FText::Format(LOCTEXT("NodeTitle", "{0} ({1})"), Getter->GetDisplayNameText(), FText::FromString(*NodeAsset->GetName()))
556 Иначе
556   Если (GetterRequiresParameter(Getter, TEXT("MachineIndex")))
558     Если (GetterRequiresParameter(Getter, TEXT("StateIndex")) || GetterRequiresParameter(Getter, TEXT("TransitionIndex")))
560       Если (!SourceStateNode)
562         Возвращает FText::Format(InvalidNodeTitle, Getter->GetDisplayNameText())
564       Возвращает FText::Format(LOCTEXT("NodeTitle", "{0} ({1})"), Getter->GetDisplayNameText(), SourceStateNode->GetNodeTitle(ENodeTitleType::ListView))
566     Иначе
568       Если (!SourceNode)
570         Возвращает FText::Format(InvalidNodeTitle, Getter->GetDisplayNameText())
573       Возвращает FText::Format(LOCTEXT("NodeTitle", "{0} ({1})"), Getter->GetDisplayNameText(), SourceNode->GetNodeTitle(ENodeTitleType::ListView))
578 Возвращает Getter->GetDisplayNameText()
```

<a id="sym-999161"></a>

## UK2Node_AnimGetter::UpdateCachedTitle

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 581 · function

```
void UK2Node_AnimGetter::UpdateCachedTitle()
```

AST · строки 581–593

```
584 Если (!ensureMsgf(HasValidBlueprint(), TEXT("UK2Node_AnimGetter::UpdateCachedTitle(): Attempting to update cached title for [%s] without a valid Blueprint owner (this is unexpected)."), *GetFullName()))
586   Завершает вызов без значения
589 Если (UFunction* Function = GetTargetFunction())
591   Записывает в CachedTitle значение GenerateTitle(Function, SourceStateNode, SourceNode)
```

<a id="sym-999162"></a>

## FNodeSpawnData::FNodeSpawnData

Source/Editor/AnimGraph/Private/K2Node_AnimGetter.cpp, строка 595 · function

```
FNodeSpawnData::FNodeSpawnData()
```

AST · строки 595–603

```
596 Инициализирует — : SourceNode(nullptr) , SourceStateNode(nullptr) , AnimInstanceClass(nullptr) , SourceBlueprint(nullptr) , Getter(nullptr)
601 Пустое тело функции.
```

<a id="sym-999163"></a>

## UK2Node_AnimNodeReference::ExpandNode

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 42 · function

```
void UK2Node_AnimNodeReference::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 42–61

```
45 Объявляет — UK2Node_CallFunction* CallFunctionNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, InSourceGraph);
46 Вызывает CallFunctionNode->SetFromFunction(GetDefault<UAnimExecutionContextLibrary>()->FindFunctionChecked(GET_FUNCTION_NAME_CHECKED(UAnimExecutionContextLibrary, GetAnimNodeReference)))
47 Вызывает CallFunctionNode->AllocateDefaultPins()
49 Объявляет — UEdGraphPin* ValuePin = FindPinChecked(TEXT("Value"), EGPD_Output);
51 Если (UEdGraphPin* ReturnValuePin = CallFunctionNode->FindPin(TEXT("ReturnValue"), EGPD_Output))
53   Вызывает InCompilerContext.MovePinLinksToIntermediate(*ValuePin, *ReturnValuePin)
56 Объявляет — UAnimBlueprintExtension_Tag* Extension = UAnimBlueprintExtension::FindExtension<UAnimBlueprintExtension_Tag>(Cast<UAnimBlueprint>(GetBlueprint()));
57 Если (Extension)
59   Вызывает Extension->RequestTaggedNode(this, Tag, CallFunctionNode)
```

<a id="sym-999164"></a>

## UK2Node_AnimNodeReference::AllocateDefaultPins

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 63 · function

```
void UK2Node_AnimNodeReference::AllocateDefaultPins()
```

AST · строки 63–70

```
65 Объявляет — FEdGraphPinType PinType;
66 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
67 Записывает в PinType.PinSubCategoryObject значение FAnimNodeReference::StaticStruct()
69 Вызывает CreatePin(EGPD_Output, PinType, TEXT("Value"))
```

<a id="sym-999165"></a>

## UK2Node_AnimNodeReference::GetLabelText

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 72 · function

```
FText UK2Node_AnimNodeReference::GetLabelText() const
```

Возвращает результат FText::FromName с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FText::FromName(Tag)
```

<a id="sym-999166"></a>

## UK2Node_AnimNodeReference::GetNodeTitle

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 77 · function

```
FText UK2Node_AnimNodeReference::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 77–80

```
79 Возвращает FText::Format(LOCTEXT("NodeTitleFormat", "Node Reference: {0}"), FText::FromName(Tag))
```

<a id="sym-999167"></a>

## UK2Node_AnimNodeReference::AddSearchMetaDataInfo

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 82 · function

```
void UK2Node_AnimNodeReference::AddSearchMetaDataInfo(TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 82–90

```
84 Вызывает Super::AddSearchMetaDataInfo(OutTaggedMetaData)
86 Если (Tag != NAME_None)
88   Вызывает OutTaggedMetaData.Emplace(LOCTEXT("Tag", "Tag"), FText::FromName(Tag))
```

<a id="sym-999168"></a>

## UK2Node_AnimNodeReference::GetMenuActions

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 92 · function

```
void UK2Node_AnimNodeReference::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 92–117

```
94 Объявляет — UClass* NodeClass = GetClass();
95 Объявляет — const UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(ActionRegistrar.GetActionKeyFilter());
96 Если (AnimBlueprint && ActionRegistrar.IsOpenForRegistration(AnimBlueprint))
99   Объявляет — TArray<UAnimGraphNode_Base*> AnimGraphNodes;
100   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, AnimGraphNodes)
102   Перебор — for(UAnimGraphNode_Base* AnimGraphNodeToReference : AnimGraphNodes)
104     Если (AnimGraphNodeToReference->GetTag() != NAME_None)
106       Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass);
107       Вызывает check(NodeSpawner)
108       Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda([WeakAnimGraphNodeToReference = TWeakObjectPtr<UAnimGraphNode_Base>(AnimGraphNodeToReference)](UEdGraphNode* InNode, bool bInIsTemplate) { UK2Node_AnimNodeReference* AnimNodeReference = CastChecked<UK2Node_AnimNodeReference>(InNode); AnimNodeReference->Tag = WeakAnimGraphNodeToReference->GetTag(); })
113       Вызывает ActionRegistrar.AddBlueprintAction(AnimBlueprint, NodeSpawner)
```

<a id="sym-999169"></a>

## UK2Node_AnimNodeReference::GetMenuActions::__anon93550b980102

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 109 · function

```
UK2Node_AnimNodeReference::GetMenuActions::__anon93550b980102(UEdGraphNode* InNode, bool bInIsTemplate)
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [WeakAnimGraphNodeToReference = TWeakObjectPtr<UAnimGraphNode_Base>(AnimGraphNodeToReference)]
110 Объявляет — UK2Node_AnimNodeReference* AnimNodeReference = CastChecked<UK2Node_AnimNodeReference>(InNode);
111 Записывает в AnimNodeReference->Tag значение WeakAnimGraphNodeToReference->GetTag()
```

<a id="sym-999170"></a>

## UK2Node_AnimNodeReference::IsActionFilteredOut

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 119 · function

```
bool UK2Node_AnimNodeReference::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 119–141

```
121 Объявляет — bool bIsFilteredOut = false;
122 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
124 Если (Tag != NAME_None)
126   Перебор — for (UBlueprint* Blueprint : FilterContext.Blueprints)
128     Если (!Blueprint->IsA<UAnimBlueprint>())
131       Записывает в bIsFilteredOut значение true
132       Выходит из ближайшего цикла или switch — break;
136 Иначе
138   Записывает в bIsFilteredOut значение true
140 Возвращает bIsFilteredOut
```

<a id="sym-999171"></a>

## UK2Node_AnimNodeReference::GetMenuCategory

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 143 · function

```
FText UK2Node_AnimNodeReference::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Variables. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Variables)
```

<a id="sym-999172"></a>

## UK2Node_AnimNodeReference::IsCompatibleWithGraph

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 148 · function

```
bool UK2Node_AnimNodeReference::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

AST · строки 148–151

```
150 Возвращает Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph)) != nullptr
```

<a id="sym-999173"></a>

## UK2Node_AnimNodeReference::GetTooltipText

Source/Editor/AnimGraph/Private/K2Node_AnimNodeReference.cpp, строка 153 · function

```
FText UK2Node_AnimNodeReference::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeReferenceTooltip", "Gets a reference to an anim graph node in this Animation Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает LOCTEXT("NodeReferenceTooltip", "Gets a reference to an anim graph node in this Animation Blueprint")
```

<a id="sym-999174"></a>

## UK2Node_PlayMontage::UK2Node_PlayMontage

Source/Editor/AnimGraph/Private/K2Node_PlayMontage.cpp, строка 18 · function

```
UK2Node_PlayMontage::UK2Node_PlayMontage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UPlayMontageCallbackProxy, CreateProxyObjectForPlayMontage)
22 Записывает в ProxyFactoryClass значение UPlayMontageCallbackProxy::StaticClass()
23 Записывает в ProxyClass значение UPlayMontageCallbackProxy::StaticClass()
```

<a id="sym-999175"></a>

## UK2Node_PlayMontage::GetTooltipText

Source/Editor/AnimGraph/Private/K2Node_PlayMontage.cpp, строка 26 · function

```
FText UK2Node_PlayMontage::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "K2Node_PlayMontage_Tooltip", "Plays a Montage on a SkeletalMeshComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("K2Node_PlayMontage_Tooltip", "Plays a Montage on a SkeletalMeshComponent")
```

<a id="sym-999176"></a>

## UK2Node_PlayMontage::GetNodeTitle

Source/Editor/AnimGraph/Private/K2Node_PlayMontage.cpp, строка 31 · function

```
FText UK2Node_PlayMontage::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "PlayMontage", "Play Montage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("PlayMontage", "Play Montage")
```

<a id="sym-999177"></a>

## UK2Node_PlayMontage::GetMenuCategory

Source/Editor/AnimGraph/Private/K2Node_PlayMontage.cpp, строка 36 · function

```
FText UK2Node_PlayMontage::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PlayMontageCategory", "Animation|Montage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("PlayMontageCategory", "Animation|Montage")
```

<a id="sym-999178"></a>

## UK2Node_PlayMontage::GetPinHoverText

Source/Editor/AnimGraph/Private/K2Node_PlayMontage.cpp, строка 41 · function

```
void UK2Node_PlayMontage::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 41–58

```
43 Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
45 Объявляет — static const FName NAME_OnNotifyBegin = FName(TEXT("OnNotifyBegin"));
46 Объявляет — static const FName NAME_OnNotifyEnd = FName(TEXT("OnNotifyEnd"));
48 Если (Pin.PinName == NAME_OnNotifyBegin)
50   Объявляет — FText ToolTipText = LOCTEXT("K2Node_PlayMontage_OnNotifyBegin_Tooltip", "Event called when using a PlayMontageNotify or PlayMontageNotifyWindow Notify in a Montage.");
51   Записывает в HoverTextOut значение FString::Printf(TEXT("%s\n%s"), *ToolTipText.ToString(), *HoverTextOut)
53 Иначе
53   Если (Pin.PinName == NAME_OnNotifyEnd)
55     Объявляет — FText ToolTipText = LOCTEXT("K2Node_PlayMontage_OnNotifyEnd_Tooltip", "Event called when using a PlayMontageNotifyWindow Notify in a Montage.");
56     Записывает в HoverTextOut значение FString::Printf(TEXT("%s\n%s"), *ToolTipText.ToString(), *HoverTextOut)
```

<a id="sym-999179"></a>

## UK2Node_TransitionRuleGetter::UK2Node_TransitionRuleGetter

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 45 · function

```
UK2Node_TransitionRuleGetter::UK2Node_TransitionRuleGetter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–48

```
46 Инициализирует — : Super(ObjectInitializer)
47 Пустое тело функции.
```

<a id="sym-999180"></a>

## UK2Node_TransitionRuleGetter::AllocateDefaultPins

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 50 · function

```
void UK2Node_TransitionRuleGetter::AllocateDefaultPins()
```

AST · строки 50–60

```
52 Объявляет — UEdGraphPin* OutputPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Float, TEXT("Output"));
54 Записывает в OutputPin->PinFriendlyName значение GetFriendlyName(GetterType)
56 Вызывает PreloadObject(AssociatedAnimAssetPlayerNode)
57 Вызывает PreloadObject(AssociatedStateNode)
59 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-999181"></a>

## UK2Node_TransitionRuleGetter::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 62 · function

```
void UK2Node_TransitionRuleGetter::PreloadRequiredAssets()
```

AST · строки 62–67

```
64 Вызывает PreloadObject(AssociatedAnimAssetPlayerNode)
65 Вызывает PreloadObject(AssociatedStateNode)
66 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-999182"></a>

## UK2Node_TransitionRuleGetter::GetFriendlyName

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 69 · function

```
FText UK2Node_TransitionRuleGetter::GetFriendlyName(ETransitionGetter::Type TypeID)
```

AST · строки 69–107

```
71 Объявляет — FText FriendlyName;
72 Выбор ветви — switch (TypeID)
74   Ветка ETransitionGetter::AnimationAsset_GetCurrentTime
75     Записывает в FriendlyName значение LOCTEXT("AnimationAssetTimeElapsed", "CurrentTime")
76     Выходит из ближайшего цикла или switch — break;
77   Ветка ETransitionGetter::AnimationAsset_GetLength
78     Записывает в FriendlyName значение LOCTEXT("AnimationAssetSequenceLength", "Length")
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ETransitionGetter::AnimationAsset_GetCurrentTimeFraction
81     Записывает в FriendlyName значение LOCTEXT("AnimationAssetFractionalTimeElapsed", "CurrentTime (ratio)")
82     Выходит из ближайшего цикла или switch — break;
83   Ветка ETransitionGetter::AnimationAsset_GetTimeFromEnd
84     Записывает в FriendlyName значение LOCTEXT("AnimationAssetTimeRemaining", "TimeRemaining")
85     Выходит из ближайшего цикла или switch — break;
86   Ветка ETransitionGetter::AnimationAsset_GetTimeFromEndFraction
87     Записывает в FriendlyName значение LOCTEXT("AnimationAssetFractionalTimeRemaining", "TimeRemaining (ratio)")
88     Выходит из ближайшего цикла или switch — break;
89   Ветка ETransitionGetter::CurrentState_ElapsedTime
90     Записывает в FriendlyName значение LOCTEXT("CurrentStateElapsedTime", "Elapsed State Time")
91     Выходит из ближайшего цикла или switch — break;
92   Ветка ETransitionGetter::CurrentState_GetBlendWeight
93     Записывает в FriendlyName значение LOCTEXT("CurrentStateBlendWeight", "State's Blend Weight")
94     Выходит из ближайшего цикла или switch — break;
95   Ветка ETransitionGetter::ArbitraryState_GetBlendWeight
96     Записывает в FriendlyName значение LOCTEXT("ArbitraryStateBlendWeight", "BlendWeight")
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ETransitionGetter::CurrentTransitionDuration
99     Записывает в FriendlyName значение LOCTEXT("CrossfadeDuration", "Crossfade Duration")
100     Выходит из ближайшего цикла или switch — break;
101   Ветка default
102     Вызывает ensure(false)
103     Выходит из ближайшего цикла или switch — break;
106 Возвращает FriendlyName
```

<a id="sym-999183"></a>

## UK2Node_TransitionRuleGetter::GetNodeTitle

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 109 · function

```
FText UK2Node_TransitionRuleGetter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 109–156

```
115 Если (AssociatedAnimAssetPlayerNode != NULL)
117   Объявляет — UAnimationAsset* BoundAsset = AssociatedAnimAssetPlayerNode->GetAnimationAsset();
118   Если (BoundAsset)
120     Объявляет — FFormatNamedArguments Args;
121     Вызывает Args.Add(TEXT("BoundAsset"), FText::FromString(BoundAsset->GetName()))
122     Возвращает FText::Format(LOCTEXT("AnimationAssetInfoGetterTitle", "{BoundAsset} Asset"), Args)
124   Иначе
126     Возвращает LOCTEXT("AnimationAssetInfoGetterTitle_None", "Animation Asset")
129 Иначе
129   Если (AssociatedStateNode != NULL)
131     Если (UAnimStateNode* State = AssociatedStateNode)
133       Объявляет — const FString OwnerName = State->GetOuter()->GetName();
135       Объявляет — FFormatNamedArguments Args;
136       Вызывает Args.Add(TEXT("OwnerName"), FText::FromString(OwnerName))
137       Вызывает Args.Add(TEXT("StateName"), FText::FromString(State->GetStateName()))
138       Возвращает FText::Format(LOCTEXT("StateInfoGetterTitle", "{OwnerName}.{StateName} State"), Args)
140     Иначе
142       Возвращает LOCTEXT("StateInfoGetterTitle_None", "State")
145   Иначе
145     Если (GetterType == ETransitionGetter::CurrentTransitionDuration)
147       Возвращает LOCTEXT("TransitionDuration", "Transition")
149     Иначе
149       Если (GetterType == ETransitionGetter::CurrentState_ElapsedTime || GetterType == ETransitionGetter::CurrentState_GetBlendWeight)
152         Возвращает LOCTEXT("CurrentState", "Current State")
155 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-999184"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 158 · function

```
void UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const UAnimBlueprint * AnimBlueprint,UAnimStateNode * StateNode) const
```

AST · строки 158–179

```
160 Объявляет — auto UiSpecOverride = [](const FBlueprintActionContext& /*Context*/, const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, UAnimStateNode* AnimStateNode) { const FString OwnerName = AnimStateNode->GetOuter()->GetName(); UiSpecOut->MenuName = FText::Format(LOCTEXT("TransitionRuleGetterTitle", "Current {0} for state '{1}.{2}'"), UK2Node_TransitionRuleGetter::GetFriendlyName(ETransitionGetter::ArbitraryState_GetBlendWeight), FText::FromString(OwnerName), FText::FromString(AnimStateNode->GetStateName())); };
169 Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, UAnimStateNode* AnimStateNode) { UK2Node_TransitionRuleGetter* NewNodeTyped = CastChecked<UK2Node_TransitionRuleGetter>(NewNode); NewNodeTyped->AssociatedStateNode = AnimStateNode; NewNodeTyped->GetterType = ETransitionGetter::ArbitraryState_GetBlendWeight; };
176 Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create( UK2Node_TransitionRuleGetter::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, StateNode) );
177 Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, StateNode)
178 Вызывает ActionRegistrar.AddBlueprintAction( AnimBlueprint, Spawner )
```

<a id="sym-999185"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions::__anon99cb5f0c0102

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 161 · function

```
UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions::__anon99cb5f0c0102(const FBlueprintActionContext& , const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, UAnimStateNode* AnimStateNode)
```

Лямбда AST · строки 161–167

```
160 Захват лямбды — []
162 Объявляет — const FString OwnerName = AnimStateNode->GetOuter()->GetName();
163 Записывает в UiSpecOut->MenuName значение FText::Format(LOCTEXT("TransitionRuleGetterTitle", "Current {0} for state '{1}.{2}'"), UK2Node_TransitionRuleGetter::GetFriendlyName(ETransitionGetter::ArbitraryState_GetBlendWeight), FText::FromString(OwnerName), FText::FromString(AnimStateNode->GetStateName()))
```

<a id="sym-999186"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions::__anon99cb5f0c0202

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 170 · function

```
UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions::__anon99cb5f0c0202(UEdGraphNode* NewNode, bool , UAnimStateNode* AnimStateNode)
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — []
171 Объявляет — UK2Node_TransitionRuleGetter* NewNodeTyped = CastChecked<UK2Node_TransitionRuleGetter>(NewNode);
172 Записывает в NewNodeTyped->AssociatedStateNode значение AnimStateNode
173 Записывает в NewNodeTyped->GetterType значение ETransitionGetter::ArbitraryState_GetBlendWeight
```

<a id="sym-999187"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 181 · function

```
void UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const UAnimBlueprint * AnimBlueprint,UAnimStateNode * StateNode) const
```

AST · строки 181–241

```
186 Объявляет — ETransitionGetter::Type SequenceSpecificGetters[] = { ETransitionGetter::AnimationAsset_GetCurrentTime, ETransitionGetter::AnimationAsset_GetLength, ETransitionGetter::AnimationAsset_GetCurrentTimeFraction, ETransitionGetter::AnimationAsset_GetTimeFromEnd, ETransitionGetter::AnimationAsset_GetTimeFromEndFraction };
196 Объявляет — TArray<UK2Node*> AssetPlayers;
197 Вызывает StateNode->BoundGraph->GetNodesOfClassEx<UAnimGraphNode_Base, UK2Node>(/*out*/ AssetPlayers)
199 Цикл — for (int32 TypeIndex = 0; TypeIndex < UE_ARRAY_COUNT(SequenceSpecificGetters); ++TypeIndex)
201   Цикл — for (auto NodeIt = AssetPlayers.CreateConstIterator(); NodeIt; ++NodeIt)
203     Объявляет — UAnimGraphNode_Base* AnimNode = CastChecked<UAnimGraphNode_Base>(*NodeIt);
205     Если (AnimNode->DoesSupportTimeForTransitionGetter())
207       Объявляет — UAnimationAsset * AnimAsset = AnimNode->GetAnimationAsset();
208       Если (AnimAsset)
210         Объявляет — auto UiSpecOverride = [](const FBlueprintActionContext& /*Context*/, const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, FString AssetName, TEnumAsByte<ETransitionGetter::Type> InGetterType) { UiSpecOut->Category = LOCTEXT("AssetPlayer", "Asset Player"); FFormatNamedArguments Args; Args.Add(TEXT("NodeName"), UK2Node_TransitionRuleGetter::GetFriendlyName(InGetterType)); Args.Add(TEXT("AssetName"), FText::FromString(AssetName)); FText Title = FText::Format(LOCTEXT("TransitionFor", "{NodeName} for '{AssetName}'"), Args); UiSpecOut->MenuName = Title; };
221         Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, UAnimGraphNode_Base* InAssociatedAnimAssetPlayerNode, TEnumAsByte<ETransitionGetter::Type> InGetterType) { UK2Node_TransitionRuleGetter* NewNodeTyped = CastChecked<UK2Node_TransitionRuleGetter>(NewNode); NewNodeTyped->AssociatedAnimAssetPlayerNode = InAssociatedAnimAssetPlayerNode; NewNodeTyped->GetterType = InGetterType; };
229         Объявляет — UAnimGraphNode_Base* AssociatedAnimNode = AnimNode;
230         Объявляет — const FString AssetName = AnimAsset->GetName();
232         Объявляет — TEnumAsByte<ETransitionGetter::Type> TransitionGetterType = SequenceSpecificGetters[TypeIndex];
234         Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create( UK2Node_TransitionRuleGetter::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, AssociatedAnimNode, TransitionGetterType) );
235         Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, AssetName, TransitionGetterType)
236         Вызывает ActionRegistrar.AddBlueprintAction( AnimBlueprint, Spawner )
```

<a id="sym-999188"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions::__anon99cb5f0c0302

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 211 · function

```
UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions::__anon99cb5f0c0302(const FBlueprintActionContext& , const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, FString AssetName, TEnumAsByte<ETransitionGetter::Type> InGetterType)
```

Лямбда AST · строки 211–219

```
210 Захват лямбды — []
212 Записывает в UiSpecOut->Category значение LOCTEXT("AssetPlayer", "Asset Player")
214 Объявляет — FFormatNamedArguments Args;
215 Вызывает Args.Add(TEXT("NodeName"), UK2Node_TransitionRuleGetter::GetFriendlyName(InGetterType))
216 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(AssetName))
217 Объявляет — FText Title = FText::Format(LOCTEXT("TransitionFor", "{NodeName} for '{AssetName}'"), Args);
218 Записывает в UiSpecOut->MenuName значение Title
```

<a id="sym-999189"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions::__anon99cb5f0c0402

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 222 · function

```
UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions::__anon99cb5f0c0402(UEdGraphNode* NewNode, bool , UAnimGraphNode_Base* InAssociatedAnimAssetPlayerNode, TEnumAsByte<ETransitionGetter::Type> InGetterType)
```

Лямбда AST · строки 222–226

```
221 Захват лямбды — []
223 Объявляет — UK2Node_TransitionRuleGetter* NewNodeTyped = CastChecked<UK2Node_TransitionRuleGetter>(NewNode);
224 Записывает в NewNodeTyped->AssociatedAnimAssetPlayerNode значение InAssociatedAnimAssetPlayerNode
225 Записывает в NewNodeTyped->GetterType значение InGetterType
```

<a id="sym-999190"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificMenuActions

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 243 · function

```
void UK2Node_TransitionRuleGetter::GetStateSpecificMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const UAnimBlueprint * AnimBlueprint) const
```

AST · строки 243–256

```
245 Объявляет — TArray<UAnimStateNode*> States;
246 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(AnimBlueprint, /*out*/ States)
249 Цикл — for (auto StateIt = States.CreateIterator(); StateIt; ++StateIt)
251   Объявляет — UAnimStateNode* StateNode = *StateIt;
253   Вызывает GetStateSpecificAnimGraphSchemaMenuActions(ActionRegistrar, AnimBlueprint, StateNode)
254   Вызывает GetStateSpecificAnimTransitionSchemaMenuActions(ActionRegistrar, AnimBlueprint, StateNode)
```

<a id="sym-999191"></a>

## UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 258 · function

```
void UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 258–299

```
264 Объявляет — UClass* ActionKey = GetClass();
269 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
272   Объявляет — ETransitionGetter::Type NonSpecificGetters[] = { ETransitionGetter::CurrentTransitionDuration, ETransitionGetter::CurrentState_ElapsedTime, ETransitionGetter::CurrentState_GetBlendWeight };
279   Цикл — for (int32 TypeIndex = 0; TypeIndex < UE_ARRAY_COUNT(NonSpecificGetters); ++TypeIndex)
281     Объявляет — auto UiSpecOverride = [](const FBlueprintActionContext& /*Context*/, const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, TEnumAsByte<ETransitionGetter::Type> InGetterType) { UiSpecOut->Category = LOCTEXT("Transition", "Transition"); UiSpecOut->MenuName = UK2Node_TransitionRuleGetter::GetFriendlyName(InGetterType); };
287     Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TEnumAsByte<ETransitionGetter::Type> InGetterType) { UK2Node_TransitionRuleGetter* NewNodeTyped = CastChecked<UK2Node_TransitionRuleGetter>(NewNode); NewNodeTyped->GetterType = InGetterType; };
293     Объявляет — TEnumAsByte<ETransitionGetter::Type> TransitionGetterType = NonSpecificGetters[TypeIndex];
294     Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create( UK2Node_TransitionRuleGetter::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, TransitionGetterType) );
295     Записывает в Spawner->DynamicUiSignatureGetter значение UBlueprintNodeSpawner::FUiSpecOverrideDelegate::CreateStatic(UiSpecOverride, TransitionGetterType)
296     Вызывает ActionRegistrar.AddBlueprintAction( ActionKey, Spawner )
```

<a id="sym-999192"></a>

## UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions::__anon99cb5f0c0502

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 282 · function

```
UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions::__anon99cb5f0c0502(const FBlueprintActionContext& , const IBlueprintNodeBinder::FBindingSet& Bindings, FBlueprintActionUiSpec* UiSpecOut, TEnumAsByte<ETransitionGetter::Type> InGetterType)
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — []
283 Записывает в UiSpecOut->Category значение LOCTEXT("Transition", "Transition")
284 Записывает в UiSpecOut->MenuName значение UK2Node_TransitionRuleGetter::GetFriendlyName(InGetterType)
```

<a id="sym-999193"></a>

## UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions::__anon99cb5f0c0602

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 288 · function

```
UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions::__anon99cb5f0c0602(UEdGraphNode* NewNode, bool , TEnumAsByte<ETransitionGetter::Type> InGetterType)
```

Лямбда AST · строки 288–291

```
287 Захват лямбды — []
289 Объявляет — UK2Node_TransitionRuleGetter* NewNodeTyped = CastChecked<UK2Node_TransitionRuleGetter>(NewNode);
290 Записывает в NewNodeTyped->GetterType значение InGetterType
```

<a id="sym-999194"></a>

## UK2Node_TransitionRuleGetter::GetMenuActions

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 301 · function

```
void UK2Node_TransitionRuleGetter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 301–304

```
302 Пустое тело функции.
```

<a id="sym-999195"></a>

## UK2Node_TransitionRuleGetter::GetTooltipText

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 306 · function

```
FText UK2Node_TransitionRuleGetter::GetTooltipText() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::FullTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает GetNodeTitle(ENodeTitleType::FullTitle)
```

<a id="sym-999196"></a>

## UK2Node_TransitionRuleGetter::CanCreateUnderSpecifiedSchema

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 311 · function

```
bool UK2Node_TransitionRuleGetter::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 311–314

```
313 Возвращает Cast<UAnimationGraphSchema>(Schema) != NULL || Cast<UAnimationTransitionSchema>(Schema) != NULL
```

<a id="sym-999197"></a>

## GetTransitionNodeFromGraph

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 316 · function

```
UAnimStateTransitionNode * GetTransitionNodeFromGraph(const FAnimBlueprintDebugData & DebugData,const UEdGraph * Graph)
```

AST · строки 316–329

```
318 Если (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionGraphToNodeMap.Find(Graph))
320   Возвращает TransNodePtr->Get()
323 Если (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionBlendGraphToNodeMap.Find(Graph))
325   Возвращает TransNodePtr->Get()
328 Возвращает NULL
```

<a id="sym-999198"></a>

## UK2Node_TransitionRuleGetter::IsActionFilteredOut

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 331 · function

```
bool UK2Node_TransitionRuleGetter::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 331–408

```
333 Если (Filter.Context.Graphs.Num())
335   Объявляет — const UEdGraphSchema* Schema = Filter.Context.Graphs[0]->GetSchema();
336   Если (Cast<UAnimationGraphSchema>(Schema))
338     Если (GetterType == ETransitionGetter::ArbitraryState_GetBlendWeight)
341       Если ( AssociatedStateNode )
343         Перебор — for( auto Blueprint : Filter.Context.Blueprints )
345           Объявляет — TArray<UAnimStateNode*> States;
346           Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(Blueprint, /*out*/ States)
348           Если ( !States.Contains( AssociatedStateNode ) )
350             Возвращает true
353         Возвращает false
356     Возвращает true
358   Иначе
358     Если (Cast<UAnimationTransitionSchema>(Schema))
361       Если ( AssociatedStateNode == nullptr && AssociatedAnimAssetPlayerNode == nullptr)
363         Возвращает false
365       Иначе
365         Если (AssociatedAnimAssetPlayerNode)
367           Если (Filter.Context.Blueprints.Num())
369             Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Filter.Context.Blueprints[0]);
370             Вызывает check(AnimBlueprint)
372             Если (UAnimBlueprintGeneratedClass* AnimBlueprintClass = AnimBlueprint->GetAnimBlueprintSkeletonClass())
375               Объявляет — auto GetTransitionNodeFromGraphLambda = [](const FAnimBlueprintDebugData& DebugData, const UEdGraph* Graph) -> UAnimStateTransitionNode* { if (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionGraphToNodeMap.Find(Graph)) { return TransNodePtr->Get(); } if (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionBlendGraphToNodeMap.Find(Graph)) { return TransNodePtr->Get(); } return NULL; };
391               Если (UAnimStateTransitionNode* TransNode = GetTransitionNodeFromGraph(AnimBlueprintClass->GetAnimBlueprintDebugData(), Filter.Context.Graphs[0]))
393                 Если (UAnimStateNode* SourceStateNode = Cast<UAnimStateNode>(TransNode->GetPreviousState()))
396                   Если (AssociatedAnimAssetPlayerNode->GetGraph() == SourceStateNode->BoundGraph)
398                     Возвращает false
407 Возвращает true
```

<a id="sym-999199"></a>

## UK2Node_TransitionRuleGetter::IsActionFilteredOut::__anon99cb5f0c0702

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 376 · function

```
UAnimStateTransitionNode * UK2Node_TransitionRuleGetter::IsActionFilteredOut::__anon99cb5f0c0702(const FAnimBlueprintDebugData& DebugData, const UEdGraph* Graph)
```

Лямбда AST · строки 376–388

```
375 Захват лямбды — []
377 Если (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionGraphToNodeMap.Find(Graph))
379   Возвращает TransNodePtr->Get()
382 Если (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionBlendGraphToNodeMap.Find(Graph))
384   Возвращает TransNodePtr->Get()
387 Возвращает NULL
```

<a id="sym-999200"></a>

## UK2Node_TransitionRuleGetter::GetOutputPin

Source/Editor/AnimGraph/Private/K2Node_TransitionRuleGetter.cpp, строка 410 · function

```
UEdGraphPin * UK2Node_TransitionRuleGetter::GetOutputPin() const
```

AST · строки 410–413

```
412 Возвращает FindPinChecked(TEXT("Output"))
```

<a id="sym-999201"></a>

## FSoloToggleButton::SLATE_BEGIN_ARGS

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 78 · function

```
FSoloToggleButton::SLATE_BEGIN_ARGS(FSoloToggleButton)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-999202"></a>

## FSoloToggleButton::SLATE_EVENT

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 80 · function

```
FSoloToggleButton::SLATE_EVENT(FSimpleDelegate,OnSoloStartAction)
```

Границы Ctags · строки 80–104

```
87 Записывает в OnSoloStartAction значение InArgs._OnSoloStartAction
88 Записывает в OnSoloEndAction значение InArgs._OnSoloEndAction
89 Записывает в SoloState значение InArgs._SoloState
91 Вызывает SButton::Construct( SButton::FArguments() .Text(FText::FromString(TEXT("S"))) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .OnPressed(this, &FSoloToggleButton::OnButtonPressed) .OnReleased(this, &FSoloToggleButton::OnButtonReleased) .IsFocusable(false) )
103 Вызывает SetAppearPressed(SoloState)
```

<a id="sym-999203"></a>

## FSoloToggleButton::OnMouseButtonDoubleClick

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 106 · function

```
FReply FSoloToggleButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 106–110

```
108 Вызывает OnSoloStartAction.ExecuteIfBound()
109 Возвращает FReply::Handled()
```

<a id="sym-999204"></a>

## FSoloToggleButton::OnButtonPressed

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 113 · function

```
void FSoloToggleButton::OnButtonPressed()
```

Передаёт управление OnSoloStartAction.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает OnSoloStartAction.ExecuteIfBound()
```

<a id="sym-999205"></a>

## FSoloToggleButton::OnButtonReleased

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 118 · function

```
void FSoloToggleButton::OnButtonReleased()
```

Передаёт управление OnSoloEndAction.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает OnSoloEndAction.ExecuteIfBound()
```

<a id="sym-999206"></a>

## SPDD_TargetRow::Construct

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 129 · function

```
void SPDD_TargetRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 129–157

```
131 Записывает в TargetInfoPtr значение InArgs._TargetInfo
132 Записывает в PoseDriverDetailsPtr значение InArgs._PoseDriverDetails
134 Если (DistanceMethodOptions.Num() == 0)
136   Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/AnimGraphRuntime.ERBFDistanceMethod"));
137   Цикл — for (int32 i = 0; i < Enum->NumEnums() - 1; i++)
139     Вызывает DistanceMethodOptions.Add(MakeShareable(new FString(Enum->GetDisplayNameTextByIndex(i).ToString())))
143 Если (FunctionTypeOptions.Num() == 0)
145   Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/AnimGraphRuntime.ERBFFunctionType"));
146   Цикл — for (int32 i = 0; i < Enum->NumEnums() - 1; i++)
148     Вызывает FunctionTypeOptions.Add(MakeShareable(new FString(Enum->GetDisplayNameTextByIndex(i).ToString())))
153 Объявляет — TSharedPtr<FPDD_TargetInfo> TargetInfo = TargetInfoPtr.Pin();
154 Вызывает TargetInfo->ExpandTargetDelegate.AddSP(this, &SPDD_TargetRow::ExpandTargetInfo)
156 Вызывает SMultiColumnTableRow< TSharedPtr<FPDD_TargetInfo> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-999207"></a>

## SPDD_TargetRow::GenerateWidgetForColumn

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 159 · function

```
TSharedRef<SWidget> SPDD_TargetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 159–502

```
161 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
163 Объявляет — TSharedPtr<SVerticalBox> TargetEntryVertBox;
165 Объявляет — TSharedRef<SWidget> RowWidget = SNew(SBox) .Padding(2.f) [ SNew(SBorder) .Padding(0.f) .ForegroundColor(FLinearColor::White) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(ExpandArea, SExpandableArea) .Padding(0.f) .InitiallyCollapsed(true) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f)) .OnAreaExpansionChanged(this, &SPDD_TargetRow::OnTargetExpansionChanged) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SPDD_TargetRow::GetTargetTitleText) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(0,3) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(150.f) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateLambda([this] { return 1.f - this->GetTargetWeight(); }))) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .FillWidth(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateLambda([this] { return this->GetTargetWeight(); }))) [ SNew(SImage) .ColorAndOpacity(this, &SPDD_TargetRow::GetWeightBarColor) .Image(FAppStyle::GetBrush("WhiteBrush")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3, 0)) [ SNew(SBox) .MinDesiredWidth(40.f) .MaxDesiredWidth(40.f) .Content() [ SNew(STextBlock) .Text(this, &SPDD_TargetRow::GetTargetWeightText) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3, 0, 6, 0)) [ SNew(FSoloToggleButton) .SoloState(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return this->IsSoloTarget(); }))) .OnSoloStartAction(FSimpleDelegate::CreateSP(this, &SPDD_TargetRow::SoloTargetStart)) .OnSoloEndAction(FSimpleDelegate::CreateSP(this, &SPDD_TargetRow::SoloTargetEnd)) .ToolTipText(LOCTEXT("SoloTarget", "Hold to solo temporarily. Doube-click to keep solo enabled.")) ] + SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &SPDD_TargetRow::RemoveTarget), LOCTEXT("RemoveTarget", "Remove Target")) ] ] .BodyContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(TargetEntryVertBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0, 0, 3, 0)) [ SNew(STextBlock) .Text(LOCTEXT("Scale", "Scale:")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(150.f) .Content() [ SNew(SNumericEntryBox<float>) .MinSliderValue(0.f) .MaxSliderValue(1.f) .Value(this, &SPDD_TargetRow::GetScale) .OnValueChanged(this, &SPDD_TargetRow::SetScale) .AllowSpin(true) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(STextBlock) .Text(LOCTEXT("DrivenName","Drive:")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSearchableComboBox) .OptionsSource(&PoseDriverDetails->DrivenNameOptions) .OnGenerateWidget(this, &SPDD_TargetRow::MakeDrivenNameWidget) .OnSelectionChanged(this, &SPDD_TargetRow::OnDrivenNameChanged) .Content() [ SNew(STextBlock) .Text(this, &SPDD_TargetRow::GetDrivenNameText) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(STextBlock) .Text(LOCTEXT("IsHidden", "Hidden:")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return IsHidden() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SPDD_TargetRow::OnIsHiddenChanged) .Padding(FMargin(4.0f, 0.0f)) .ToolTipText(LOCTEXT("IsHiddenToolTip", "Define if this target should be hidden from debug drawing.")) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(STextBlock) .Text(LOCTEXT("Override", "Override:")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(SSearchableComboBox) .OptionsSource(&DistanceMethodOptions) .OnGenerateWidget(this, &SPDD_TargetRow::MakeDrivenNameWidget) .OnSelectionChanged(this, &SPDD_TargetRow::OnDistanceMethodChanged) .IsEnabled_Lambda([this]() { return IsOverrideEnabled(); }) .Content() [ SNew(STextBlock) .Text(this, &SPDD_TargetRow::GetDistanceMethodAsText) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(SSearchableComboBox) .Visibility_Lambda([this]() { return IsCustomCurveEnabled() ? EVisibility::Collapsed : EVisibility::Visible; }) .OptionsSource(&FunctionTypeOptions) .OnGenerateWidget(this, &SPDD_TargetRow::MakeDrivenNameWidget) .OnSelectionChanged(this, &SPDD_TargetRow::OnFunctionTypeChanged) .IsEnabled_Lambda([this]() { return IsOverrideEnabled(); }) .Content() [ SNew(STextBlock) .Text(this, &SPDD_TargetRow::GetFunctionTypeAsText) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CustomCurve", "Curve:")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return IsCustomCurveEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SPDD_TargetRow::OnApplyCustomCurveChanged) .Padding(FMargin(4.0f, 0.0f)) .ToolTipText(LOCTEXT("CustomCurveTooltip", "Define a custom response curve for this target.")) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Fill) [ SNew(SBox) .Visibility_Lambda([this]() { return IsCustomCurveEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsEnabled_Lambda([this]() { return IsOverrideEnabled(); }) .Content() [ SAssignNew(CurveEditor, SCurveEditor) .ViewMinInput(0.f) .ViewMaxInput(1.f) .ViewMinOutput(0.f) .ViewMaxOutput(1.f) .TimelineLength(1.f) .DesiredSize(FVector2D(512, 128)) .HideUI(true) ] ] ] ] ] ];
450 Вызывает CurveEditor->SetCurveOwner(this)
453 Объявляет — int32 NumSourceBones = PoseDriverDetails->GetFirstSelectedPoseDriver()->Node.SourceBones.Num();
455 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumSourceBones; BoneIndex++)
457   Операция — TargetEntryVertBox->AddSlot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Fill) [ SNew(SBox) .MaxDesiredWidth(800.f) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SPDD_TargetRow::GetTransRotWidgetIndex) +SWidgetSwitcher::Slot() [ SNew(SVectorInputBox) .AllowSpin(true) .X(this, &SPDD_TargetRow::GetTranslation, BoneIndex, EAxis::X) .OnXChanged(this, &SPDD_TargetRow::SetTranslation, BoneIndex, EAxis::X) .Y(this, &SPDD_TargetRow::GetTranslation, BoneIndex, EAxis::Y) .OnYChanged(this, &SPDD_TargetRow::SetTranslation, BoneIndex, EAxis::Y) .Z(this, &SPDD_TargetRow::GetTranslation, BoneIndex, EAxis::Z) .OnZChanged(this, &SPDD_TargetRow::SetTranslation, BoneIndex, EAxis::Z) ] + SWidgetSwitcher::Slot() [ SNew(SRotatorInputBox) .Roll(this, &SPDD_TargetRow::GetRotation, BoneIndex, EAxis::X) .OnRollChanged(this, &SPDD_TargetRow::SetRotation, BoneIndex, EAxis::X) .Pitch(this, &SPDD_TargetRow::GetRotation, BoneIndex, EAxis::Y) .OnPitchChanged(this, &SPDD_TargetRow::SetRotation, BoneIndex, EAxis::Y) .Yaw(this, &SPDD_TargetRow::GetRotation, BoneIndex, EAxis::Z) .OnYawChanged(this, &SPDD_TargetRow::SetRotation, BoneIndex, EAxis::Z) ] ] ] ]
501 Возвращает RowWidget
```

<a id="sym-999208"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650102

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 207 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650102
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [this]
207 Возвращает 1.f - this->GetTargetWeight()
```

<a id="sym-999209"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650202

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 213 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650202
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [this]
213 Возвращает this->GetTargetWeight()
```

<a id="sym-999210"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650302

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 242 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650302
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает this->IsSoloTarget()
```

<a id="sym-999211"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650402

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 332 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650402()
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Возвращает IsHidden() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-999212"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650502

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 371 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650502()
```

Лямбда AST · строки 371–371

```
371 Захват лямбды — [this]
371 Возвращает IsOverrideEnabled()
```

<a id="sym-999213"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650602

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 385 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650602()
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this]
385 Возвращает IsCustomCurveEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-999214"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650702

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 389 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650702()
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [this]
389 Возвращает IsOverrideEnabled()
```

<a id="sym-999215"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650802

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 412 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650802()
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — [this]
412 Возвращает IsCustomCurveEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-999216"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650902

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 431 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650902()
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [this]
431 Возвращает IsCustomCurveEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-999217"></a>

## SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650a02

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 432 · function

```
SPDD_TargetRow::GenerateWidgetForColumn::__anon4fafe3650a02()
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — [this]
432 Возвращает IsOverrideEnabled()
```

<a id="sym-999218"></a>

## SPDD_TargetRow::GetTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 504 · function

```
FPoseDriverTarget * SPDD_TargetRow::GetTarget() const
```

AST · строки 504–515

```
506 Объявляет — FPoseDriverTarget* Target = nullptr;
508 Объявляет — UAnimGraphNode_PoseDriver* Driver = GetPoseDriverGraphNode();
509 Если (Driver)
511   Записывает в Target значение &(Driver->Node.PoseTargets[GetTargetIndex()])
514 Возвращает Target
```

<a id="sym-999219"></a>

## SPDD_TargetRow::GetPoseDriverGraphNode

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 517 · function

```
UAnimGraphNode_PoseDriver * SPDD_TargetRow::GetPoseDriverGraphNode() const
```

AST · строки 517–527

```
519 Объявляет — UAnimGraphNode_PoseDriver* Driver = nullptr;
520 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
521 Если (PoseDriverDetails.IsValid())
523   Записывает в Driver значение PoseDriverDetails->GetFirstSelectedPoseDriver()
526 Возвращает Driver
```

<a id="sym-999220"></a>

## SPDD_TargetRow::IsEditingRotation

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 529 · function

```
bool SPDD_TargetRow::IsEditingRotation() const
```

AST · строки 529–537

```
531 Объявляет — UAnimGraphNode_PoseDriver* Driver = GetPoseDriverGraphNode();
532 Если (Driver)
534   Возвращает (Driver->Node.DriveSource == EPoseDriverSource::Rotation)
536 Возвращает false
```

<a id="sym-999221"></a>

## SPDD_TargetRow::NotifyTargetChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 539 · function

```
void SPDD_TargetRow::NotifyTargetChanged()
```

AST · строки 539–546

```
541 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
542 Если (PoseDriverDetails.IsValid())
544   Вызывает PoseDriverDetails->NodePropHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-999222"></a>

## SPDD_TargetRow::GetTargetIndex

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 548 · function

```
int32 SPDD_TargetRow::GetTargetIndex() const
```

AST · строки 548–552

```
550 Объявляет — TSharedPtr<FPDD_TargetInfo> TargetInfo = TargetInfoPtr.Pin();
551 Возвращает TargetInfo->TargetIndex
```

<a id="sym-999223"></a>

## SPDD_TargetRow::IsOverrideEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 554 · function

```
bool SPDD_TargetRow::IsOverrideEnabled() const
```

AST · строки 554–564

```
556 Объявляет — bool bOverrideEnabled = true;
557 Объявляет — UAnimGraphNode_PoseDriver* Driver = GetPoseDriverGraphNode();
558 Если (Driver)
560   Записывает в bOverrideEnabled значение Driver->Node.RBFParams.SolverType == ERBFSolverType::Additive
563 Возвращает bOverrideEnabled
```

<a id="sym-999224"></a>

## SPDD_TargetRow::GetTargetWeight

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 566 · function

```
float SPDD_TargetRow::GetTargetWeight() const
```

AST · строки 566–588

```
568 Объявляет — float OutWeight = 0.f;
570 Объявляет — UAnimGraphNode_PoseDriver* Driver = GetPoseDriverGraphNode();
571 Если (Driver)
573   Объявляет — FAnimNode_PoseDriver* PreviewNode = Driver->GetPreviewPoseDriverNode();
574   Если (PreviewNode)
576     Перебор — for (const FRBFOutputWeight& Weight : PreviewNode->OutputWeights)
578       Если (Weight.TargetIndex == GetTargetIndex())
580         Записывает в OutWeight значение Weight.TargetWeight
587 Возвращает OutWeight
```

<a id="sym-999225"></a>

## SPDD_TargetRow::GetTransRotWidgetIndex

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 591 · function

```
int32 SPDD_TargetRow::GetTransRotWidgetIndex() const
```

AST · строки 591–594

```
593 Возвращает IsEditingRotation() ? 1 : 0
```

<a id="sym-999226"></a>

## SPDD_TargetRow::GetTranslation

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 597 · function

```
TOptional<float> SPDD_TargetRow::GetTranslation(int32 BoneIndex,EAxis::Type Axis) const
```

AST · строки 597–607

```
599 Объявляет — float Translation = 0.f;
600 Объявляет — const FPoseDriverTarget* Target = GetTarget();
601 Если (Target && Target->BoneTransforms.IsValidIndex(BoneIndex))
603   Записывает в Translation значение static_cast<float>(Target->BoneTransforms[BoneIndex].TargetTranslation.GetComponentForAxis(Axis))
606 Возвращает Translation
```

<a id="sym-999227"></a>

## SPDD_TargetRow::GetRotation

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 609 · function

```
TOptional<float> SPDD_TargetRow::GetRotation(int32 BoneIndex,EAxis::Type Axis) const
```

AST · строки 609–619

```
611 Объявляет — float Rotation = 0.f;
612 Объявляет — const FPoseDriverTarget* Target = GetTarget();
613 Если (Target && Target->BoneTransforms.IsValidIndex(BoneIndex))
615   Записывает в Rotation значение static_cast<float>(Target->BoneTransforms[BoneIndex].TargetRotation.GetComponentForAxis(Axis))
618 Возвращает Rotation
```

<a id="sym-999228"></a>

## SPDD_TargetRow::GetScale

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 621 · function

```
TOptional<float> SPDD_TargetRow::GetScale() const
```

AST · строки 621–625

```
623 Объявляет — const FPoseDriverTarget* Target = GetTarget();
624 Возвращает (Target) ? Target->TargetScale : 0.f
```

<a id="sym-999229"></a>

## SPDD_TargetRow::IsCustomCurveEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 627 · function

```
bool SPDD_TargetRow::IsCustomCurveEnabled() const
```

AST · строки 627–631

```
629 Объявляет — FPoseDriverTarget* Target = GetTarget();
630 Возвращает (Target && Target->bApplyCustomCurve)
```

<a id="sym-999230"></a>

## SPDD_TargetRow::OnApplyCustomCurveChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 634 · function

```
void SPDD_TargetRow::OnApplyCustomCurveChanged(const ECheckBoxState NewCheckState)
```

AST · строки 634–652

```
636 Объявляет — FPoseDriverTarget* Target = GetTarget();
637 Если (Target)
639   Записывает в Target->bApplyCustomCurve значение (NewCheckState == ECheckBoxState::Checked)
642   Если (Target->bApplyCustomCurve && Target->CustomCurve.GetNumKeys() == 0)
644     Вызывает Target->CustomCurve.AddKey(0.f, 0.f)
645     Вызывает Target->CustomCurve.AddKey(1.f, 1.f)
646     Вызывает CurveEditor->ZoomToFitHorizontal(true)
650   Вызывает NotifyTargetChanged()
```

<a id="sym-999231"></a>

## SPDD_TargetRow::IsHidden

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 654 · function

```
bool SPDD_TargetRow::IsHidden() const
```

AST · строки 654–662

```
656 Объявляет — FPoseDriverTarget* Target = GetTarget();
657 Если (Target)
659   Возвращает Target->bIsHidden
661 Возвращает false
```

<a id="sym-999232"></a>

## SPDD_TargetRow::OnIsHiddenChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 665 · function

```
void SPDD_TargetRow::OnIsHiddenChanged(const ECheckBoxState NewCheckState)
```

AST · строки 665–673

```
667 Объявляет — FPoseDriverTarget* Target = GetTarget();
668 Если (Target)
670   Записывает в Target->bIsHidden значение (NewCheckState == ECheckBoxState::Checked)
671   Вызывает NotifyTargetChanged()
```

<a id="sym-999233"></a>

## SPDD_TargetRow::GetDistanceMethodAsText

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 675 · function

```
FText SPDD_TargetRow::GetDistanceMethodAsText() const
```

AST · строки 675–683

```
677 Объявляет — const FPoseDriverTarget* Target = GetTarget();
678 Если (Target)
680   Возвращает FText::FromString(*DistanceMethodOptions[(int32)Target->DistanceMethod])
682 Возвращает FText()
```

<a id="sym-999234"></a>

## SPDD_TargetRow::OnDistanceMethodChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 685 · function

```
void SPDD_TargetRow::OnDistanceMethodChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectionType)
```

AST · строки 685–700

```
687 Объявляет — FPoseDriverTarget* Target = GetTarget();
688 Если (Target)
690   Цикл — for (int32 i = 0; i < DistanceMethodOptions.Num(); i++)
692     Если (InItem->Compare(*DistanceMethodOptions[i]) == 0)
694       Записывает в Target->DistanceMethod значение (ERBFDistanceMethod)i
695       Вызывает NotifyTargetChanged()
696       Завершает вызов без значения
```

<a id="sym-999235"></a>

## SPDD_TargetRow::GetFunctionTypeAsText

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 702 · function

```
FText SPDD_TargetRow::GetFunctionTypeAsText() const
```

AST · строки 702–710

```
704 Объявляет — const FPoseDriverTarget* Target = GetTarget();
705 Если (Target)
707   Возвращает FText::FromString(*FunctionTypeOptions[(int32)Target->FunctionType])
709 Возвращает FText()
```

<a id="sym-999236"></a>

## SPDD_TargetRow::OnFunctionTypeChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 712 · function

```
void SPDD_TargetRow::OnFunctionTypeChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectionType)
```

AST · строки 712–727

```
714 Объявляет — FPoseDriverTarget* Target = GetTarget();
715 Если (Target)
717   Цикл — for (int32 i = 0; i < FunctionTypeOptions.Num(); i++)
719     Если (InItem->Compare(*FunctionTypeOptions[i]) == 0)
721       Записывает в Target->FunctionType значение (ERBFFunctionType)i
722       Вызывает NotifyTargetChanged()
723       Завершает вызов без значения
```

<a id="sym-999237"></a>

## SPDD_TargetRow::GetDrivenNameText

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 729 · function

```
FText SPDD_TargetRow::GetDrivenNameText() const
```

AST · строки 729–733

```
731 Объявляет — FPoseDriverTarget* Target = GetTarget();
732 Возвращает (Target) ? FText::FromName(Target->DrivenName) : FText::GetEmpty()
```

<a id="sym-999238"></a>

## SPDD_TargetRow::OnDrivenNameChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 735 · function

```
void SPDD_TargetRow::OnDrivenNameChanged(TSharedPtr<FString> NewName,ESelectInfo::Type SelectInfo)
```

AST · строки 735–743

```
737 Объявляет — FPoseDriverTarget* Target = GetTarget();
738 Если (Target && SelectInfo != ESelectInfo::Direct)
740   Записывает в Target->DrivenName значение FName(*NewName.Get())
741   Вызывает NotifyTargetChanged()
```

<a id="sym-999239"></a>

## SPDD_TargetRow::MakeDrivenNameWidget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 745 · function

```
TSharedRef<SWidget> SPDD_TargetRow::MakeDrivenNameWidget(TSharedPtr<FString> InItem)
```

AST · строки 745–750

```
747 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-999240"></a>

## SPDD_TargetRow::GetTargetTitleText

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 752 · function

```
FText SPDD_TargetRow::GetTargetTitleText() const
```

AST · строки 752–758

```
754 Объявляет — FPoseDriverTarget* Target = GetTarget();
755 Объявляет — FString DrivenName = (Target) ? Target->DrivenName.ToString() : TEXT("");
756 Объявляет — FString Title = FString::Printf(TEXT("%d - %s"), GetTargetIndex(), *DrivenName);
757 Возвращает FText::FromString(Title)
```

<a id="sym-999241"></a>

## SPDD_TargetRow::GetTargetWeightText

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 760 · function

```
FText SPDD_TargetRow::GetTargetWeightText() const
```

AST · строки 760–764

```
762 Объявляет — FString Title = FString::Printf(TEXT("%2.1f"), GetTargetWeight() * 100.f);
763 Возвращает FText::FromString(Title)
```

<a id="sym-999242"></a>

## SPDD_TargetRow::GetWeightBarColor

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 766 · function

```
FSlateColor SPDD_TargetRow::GetWeightBarColor() const
```

AST · строки 766–774

```
768 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetPoseDriverGraphNode();
769 Если (PoseDriver)
771   Возвращает PoseDriver->GetColorFromWeight(GetTargetWeight())
773 Возвращает FLinearColor::Black
```

<a id="sym-999243"></a>

## SPDD_TargetRow::SetTranslation

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 776 · function

```
void SPDD_TargetRow::SetTranslation(float NewTrans,int32 BoneIndex,EAxis::Type Axis)
```

AST · строки 776–785

```
778 Объявляет — FPoseDriverTarget* Target = GetTarget();
779 Если (Target && Target->BoneTransforms.IsValidIndex(BoneIndex))
781   Вызывает Target->BoneTransforms[BoneIndex].TargetTranslation.SetComponentForAxis(Axis, NewTrans)
784 Вызывает NotifyTargetChanged()
```

<a id="sym-999244"></a>

## SPDD_TargetRow::SetRotation

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 787 · function

```
void SPDD_TargetRow::SetRotation(float NewRot,int32 BoneIndex,EAxis::Type Axis)
```

AST · строки 787–796

```
789 Объявляет — FPoseDriverTarget* Target = GetTarget();
790 Если (Target && Target->BoneTransforms.IsValidIndex(BoneIndex))
792   Вызывает Target->BoneTransforms[BoneIndex].TargetRotation.SetComponentForAxis(Axis, NewRot)
795 Вызывает NotifyTargetChanged()
```

<a id="sym-999245"></a>

## SPDD_TargetRow::SetScale

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 798 · function

```
void SPDD_TargetRow::SetScale(float NewScale)
```

AST · строки 798–806

```
800 Объявляет — FPoseDriverTarget* Target = GetTarget();
801 Если (Target)
803   Записывает в Target->TargetScale значение NewScale
804   Вызывает NotifyTargetChanged()
```

<a id="sym-999246"></a>

## SPDD_TargetRow::SetDrivenNameText

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 808 · function

```
void SPDD_TargetRow::SetDrivenNameText(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 808–816

```
810 Объявляет — FPoseDriverTarget* Target = GetTarget();
811 Если (Target)
813   Записывает в Target->DrivenName значение FName(*NewText.ToString())
814   Вызывает NotifyTargetChanged()
```

<a id="sym-999247"></a>

## SPDD_TargetRow::RemoveTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 820 · function

```
void SPDD_TargetRow::RemoveTarget()
```

AST · строки 820–827

```
822 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
823 Если (PoseDriverDetails.IsValid())
825   Вызывает PoseDriverDetails->RemoveTarget(GetTargetIndex())
```

<a id="sym-999248"></a>

## SPDD_TargetRow::SoloTargetStart

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 829 · function

```
void SPDD_TargetRow::SoloTargetStart()
```

AST · строки 829–836

```
831 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
832 Если (PoseDriverDetails.IsValid())
834   Вызывает PoseDriverDetails->SetSoloTarget(GetTargetIndex())
```

<a id="sym-999249"></a>

## SPDD_TargetRow::SoloTargetEnd

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 838 · function

```
void SPDD_TargetRow::SoloTargetEnd()
```

AST · строки 838–845

```
840 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
841 Если (PoseDriverDetails.IsValid())
843   Вызывает PoseDriverDetails->SetSoloTarget(INDEX_NONE)
```

<a id="sym-999250"></a>

## SPDD_TargetRow::IsSoloTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 847 · function

```
bool SPDD_TargetRow::IsSoloTarget() const
```

AST · строки 847–856

```
849 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
850 Если (PoseDriverDetails.IsValid())
852   Возвращает PoseDriverDetails->GetSoloTarget() == GetTargetIndex()
855 Возвращает false
```

<a id="sym-999251"></a>

## SPDD_TargetRow::ExpandTargetInfo

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 858 · function

```
void SPDD_TargetRow::ExpandTargetInfo()
```

Передаёт управление ExpandArea->SetExpanded с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 858–861

```
860 Вызывает ExpandArea->SetExpanded(true)
```

<a id="sym-999252"></a>

## SPDD_TargetRow::OnTargetExpansionChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 863 · function

```
void SPDD_TargetRow::OnTargetExpansionChanged(bool bExpanded)
```

AST · строки 863–870

```
865 Объявляет — TSharedPtr<FPoseDriverDetails> PoseDriverDetails = PoseDriverDetailsPtr.Pin();
866 Если (PoseDriverDetails.IsValid())
868   Вызывает PoseDriverDetails->SelectTarget(GetTargetIndex(), false)
```

<a id="sym-999253"></a>

## SPDD_TargetRow::GetCurves

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 874 · function

```
TArray<FRichCurveEditInfoConst> SPDD_TargetRow::GetCurves() const
```

AST · строки 874–885

```
876 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
878 Объявляет — FPoseDriverTarget* Target = GetTarget();
879 Если (Target)
881   Вызывает Curves.Add(&(Target->CustomCurve))
884 Возвращает Curves
```

<a id="sym-999254"></a>

## SPDD_TargetRow::GetCurves

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 887 · function

```
void SPDD_TargetRow::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 887–893

```
889 Если (FPoseDriverTarget* Target = GetTarget())
891   Вызывает Curves.Add(&(Target->CustomCurve))
```

<a id="sym-999255"></a>

## SPDD_TargetRow::GetCurves

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 895 · function

```
TArray<FRichCurveEditInfo> SPDD_TargetRow::GetCurves()
```

AST · строки 895–906

```
897 Объявляет — TArray<FRichCurveEditInfo> Curves;
899 Объявляет — FPoseDriverTarget* Target = GetTarget();
900 Если (Target)
902   Вызывает Curves.Add(&(Target->CustomCurve))
905 Возвращает Curves
```

<a id="sym-999256"></a>

## SPDD_TargetRow::ModifyOwner

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 908 · function

```
void SPDD_TargetRow::ModifyOwner()
```

AST · строки 908–915

```
910 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetPoseDriverGraphNode();
911 Если (PoseDriver)
913   Вызывает PoseDriver->Modify()
```

<a id="sym-999257"></a>

## SPDD_TargetRow::GetOwners

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 917 · function

```
TArray<const UObject * > SPDD_TargetRow::GetOwners() const
```

AST · строки 917–928

```
919 Объявляет — TArray<const UObject*> Owners;
921 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetPoseDriverGraphNode();
922 Если (PoseDriver)
924   Вызывает Owners.Add(GetPoseDriverGraphNode())
927 Возвращает Owners
```

<a id="sym-999258"></a>

## SPDD_TargetRow::MakeTransactional

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 930 · function

```
void SPDD_TargetRow::MakeTransactional()
```

AST · строки 930–937

```
932 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetPoseDriverGraphNode();
933 Если (PoseDriver)
935   Вызывает PoseDriver->SetFlags(PoseDriver->GetFlags() | RF_Transactional)
```

<a id="sym-999259"></a>

## SPDD_TargetRow::IsValidCurve

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 939 · function

```
bool SPDD_TargetRow::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 939–950

```
941 Объявляет — FPoseDriverTarget* Target = GetTarget();
942 Если (Target)
944   Возвращает CurveInfo.CurveToEdit == &(Target->CustomCurve)
946 Иначе
948   Возвращает false
```

<a id="sym-999260"></a>

## SPDD_TargetRow::OnCurveChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 952 · function

```
void SPDD_TargetRow::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

Передаёт управление NotifyTargetChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 952–955

```
954 Вызывает NotifyTargetChanged()
```

<a id="sym-999261"></a>

## FPoseDriverDetails::MakeInstance

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 959 · function

```
TSharedRef<IDetailCustomization> FPoseDriverDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPoseDriverDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–962

```
961 Возвращает MakeShareable(new FPoseDriverDetails)
```

<a id="sym-999262"></a>

## FPoseDriverDetails::GetToolsMenuContent

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 964 · function

```
TSharedRef<SWidget> FPoseDriverDetails::GetToolsMenuContent()
```

AST · строки 964–989

```
966 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
968 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyFromPoseAsset", "Copy All From PoseAsset"), LOCTEXT("CopyFromPoseAssetTooltip", "Copy target positions from PoseAsset. Will overwrite any existing targets."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FPoseDriverDetails::ClickedOnCopyFromPoseAsset), FCanExecuteAction::CreateRaw(this, &FPoseDriverDetails::CopyFromPoseAssetIsEnabled) ) )
978 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoTargetScale", "Auto Scale"), LOCTEXT("AutoTargetScaleTooltip", "Automatically set all Scale factors, based on distance to nearest neighbour targets."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FPoseDriverDetails::ClickedOnAutoScaleFactors), FCanExecuteAction::CreateRaw(this, &FPoseDriverDetails::AutoScaleFactorsIsEnabled) ) )
988 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-999263"></a>

## FPoseDriverDetails::GetToolsForegroundColor

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 991 · function

```
FSlateColor FPoseDriverDetails::GetToolsForegroundColor() const
```

AST · строки 991–997

```
993 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
994 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
996 Возвращает ToolsButton->IsHovered() ? FAppStyle::GetSlateColor(InvertedForegroundName) : FAppStyle::GetSlateColor(DefaultForegroundName)
```

<a id="sym-999264"></a>

## FPoseDriverDetails::CustomizeDetails

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 999 · function

```
void FPoseDriverDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 999–1141

```
1001 Объявляет — IDetailCategoryBuilder& PoseTargetsCategory = DetailBuilder.EditCategory("PoseTargets");
1004 Записывает в NodePropHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_PoseDriver, Node))
1007 Объявляет — TSharedRef<IPropertyHandle> PoseAssetPropHandle = DetailBuilder.GetProperty("Node.PoseAsset");
1008 Вызывает PoseAssetPropHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FPoseDriverDetails::OnPoseAssetChanged))
1011 Объявляет — TSharedRef<IPropertyHandle> SourceBonesPropHandle = DetailBuilder.GetProperty("Node.SourceBones");
1012 Вызывает SourceBonesPropHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FPoseDriverDetails::OnSourceBonesChanged))
1015 Записывает в SelectedObjectsList значение DetailBuilder.GetSelectedObjects()
1018 Вызывает UpdateDrivenNameOptions()
1020 Объявляет — TSharedPtr<IPropertyHandle> PoseTargetsProperty = DetailBuilder.GetProperty("Node.PoseTargets", UAnimGraphNode_PoseDriver::StaticClass());
1022 Вызывает PoseTargetsProperty->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FPoseDriverDetails::UpdateTargetInfosList))
1024 Объявляет — IDetailPropertyRow& PoseTargetsRow = PoseTargetsCategory.AddProperty(PoseTargetsProperty);
1025 Вызывает PoseTargetsRow.ShowPropertyButtons(false)
1026 Объявляет — FDetailWidgetRow& PoseTargetRowWidget = PoseTargetsRow.CustomWidget();
1028 Объявляет — TSharedRef<SWidget> PoseTargetsHeaderWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .OnClicked(this, &FPoseDriverDetails::ClickedAddTarget) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 0, 0)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("AddTarget", "Add Target")) .ShadowOffset(FVector2D(1, 1)) ] ] ];
1066 Вызывает PoseTargetsCategory.HeaderContent(PoseTargetsHeaderWidget)
1068 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
1070 Операция — PoseTargetRowWidget.WholeRowContent() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(TargetListWidget, SPDD_TargetListType) .ListItemsSource(&TargetInfos) .OnGenerateRow(this, &FPoseDriverDetails::GenerateTargetRow) .SelectionMode(ESelectionMode::SingleToggle) .OnSelectionChanged(this, &FPoseDriverDetails::OnTargetSelectionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(ColumnId_Target) ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6, 0, 3, 0)) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return IsSoloDrivenOnly() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &FPoseDriverDetails::OnSoloDrivenOnlyChanged) .Padding(FMargin(4.0f, 0.0f)) .ToolTipText(LOCTEXT("SoloDrivenOnlyHelp", "Only solo the driven poses or curves and leave the source joint(s) in place.")) [ SNew(STextBlock) .Text(LOCTEXT("SoloDrivenOnly", "Solo Driven Pose/Curve Only")) ] ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(2, 2) .AutoWidth() [ SAssignNew(ToolsButton, SComboButton) .ContentPadding(3.f) .ForegroundColor(this, &FPoseDriverDetails::GetToolsForegroundColor) .ButtonStyle(FAppStyle::Get(), "ToggleButton") // Use the tool bar item style for this button .OnGetMenuContent(this, &FPoseDriverDetails::GetToolsMenuContent) .ButtonContent() [ SNew(STextBlock).Text(LOCTEXT("ViewButton", "Tools ")) ] ] ] ]
1136 Вызывает UpdateTargetInfosList()
1138 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1140 Вызывает PoseDriver->SelectedTargetChangeDelegate.AddSP(this, &FPoseDriverDetails::SelectedTargetChanged)
```

<a id="sym-999265"></a>

## FPoseDriverDetails::CustomizeDetails::__anon4fafe3650b02

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1102 · function

```
FPoseDriverDetails::CustomizeDetails::__anon4fafe3650b02()
```

Лямбда AST · строки 1102–1102

```
1102 Захват лямбды — [this]
1102 Возвращает IsSoloDrivenOnly() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-999266"></a>

## FPoseDriverDetails::SelectedTargetChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1143 · function

```
void FPoseDriverDetails::SelectedTargetChanged()
```

AST · строки 1143–1150

```
1145 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1146 Если (PoseDriver)
1148   Вызывает SelectTarget(PoseDriver->SelectedTargetIndex, true)
```

<a id="sym-999267"></a>

## FPoseDriverDetails::GenerateTargetRow

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1152 · function

```
TSharedRef<ITableRow> FPoseDriverDetails::GenerateTargetRow(TSharedPtr<FPDD_TargetInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1152–1160

```
1154 Вызывает check(InInfo.IsValid())
1156 Возвращает SNew(SPDD_TargetRow, OwnerTable) .TargetInfo(InInfo) .PoseDriverDetails(SharedThis(this))
```

<a id="sym-999268"></a>

## FPoseDriverDetails::OnTargetSelectionChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1162 · function

```
void FPoseDriverDetails::OnTargetSelectionChanged(TSharedPtr<FPDD_TargetInfo> InInfo,ESelectInfo::Type SelectInfo)
```

AST · строки 1162–1176

```
1164 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1165 Если (PoseDriver)
1167   Если (InInfo.IsValid())
1169     Записывает в PoseDriver->SelectedTargetIndex значение InInfo->TargetIndex
1171   Иначе
1173     Записывает в PoseDriver->SelectedTargetIndex значение INDEX_NONE
```

<a id="sym-999269"></a>

## FPoseDriverDetails::OnPoseAssetChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1178 · function

```
void FPoseDriverDetails::OnPoseAssetChanged()
```

Передаёт управление UpdateDrivenNameOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1178–1181

```
1180 Вызывает UpdateDrivenNameOptions()
```

<a id="sym-999270"></a>

## FPoseDriverDetails::OnSourceBonesChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1183 · function

```
void FPoseDriverDetails::OnSourceBonesChanged()
```

AST · строки 1183–1195

```
1185 Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjectsList)
1187   Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = Cast<UAnimGraphNode_PoseDriver>(Object.Get());
1188   Если (PoseDriver)
1190     Вызывает PoseDriver->ReserveTargetTransforms()
1194 Вызывает UpdateTargetInfosList()
```

<a id="sym-999271"></a>

## FPoseDriverDetails::OnSoloDrivenOnlyChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1197 · function

```
void FPoseDriverDetails::OnSoloDrivenOnlyChanged(const ECheckBoxState NewCheckState)
```

AST · строки 1197–1210

```
1199 Объявляет — bool bDrivenOnly = (NewCheckState == ECheckBoxState::Checked);
1201 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1202 Если (PoseDriver&& PoseDriver->Node.bSoloDrivenOnly != bDrivenOnly)
1204   Записывает в PoseDriver->Node.bSoloDrivenOnly значение bDrivenOnly
1208   Вызывает NodePropHandle->NotifyPostChange(EPropertyChangeType::Interactive)
```

<a id="sym-999272"></a>

## FPoseDriverDetails::GetFirstSelectedPoseDriver

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1212 · function

```
UAnimGraphNode_PoseDriver * FPoseDriverDetails::GetFirstSelectedPoseDriver() const
```

AST · строки 1212–1224

```
1214 Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjectsList)
1216   Объявляет — UAnimGraphNode_PoseDriver* TestPoseDriver = Cast<UAnimGraphNode_PoseDriver>(Object.Get());
1217   Если (TestPoseDriver != nullptr && !TestPoseDriver->IsTemplate())
1219     Возвращает TestPoseDriver
1223 Возвращает nullptr
```

<a id="sym-999273"></a>

## FPoseDriverDetails::UpdateTargetInfosList

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1226 · function

```
void FPoseDriverDetails::UpdateTargetInfosList()
```

AST · строки 1226–1243

```
1228 Вызывает TargetInfos.Empty()
1230 Если (SelectedObjectsList.Num() == 1)
1232   Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1233   Если (PoseDriver)
1235     Цикл — for (int32 i = 0; i < PoseDriver->Node.PoseTargets.Num(); i++)
1237       Вызывает TargetInfos.Add( FPDD_TargetInfo::Make(i) )
1242 Вызывает TargetListWidget->RequestListRefresh()
```

<a id="sym-999274"></a>

## FPoseDriverDetails::UpdateDrivenNameOptions

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1245 · function

```
void FPoseDriverDetails::UpdateDrivenNameOptions()
```

AST · строки 1245–1283

```
1247 Вызывает DrivenNameOptions.Empty()
1249 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1250 Если (PoseDriver)
1253   Вызывает DrivenNameOptions.Add(MakeShareable(new FString()))
1256   Если (PoseDriver->Node.DriveOutput == EPoseDriverOutput::DriveCurves)
1258     Объявляет — USkeleton* Skeleton = PoseDriver->GetAnimBlueprint()->TargetSkeleton;
1259     Если (Skeleton)
1261       Объявляет — TArray<FName> NameArray;
1262       Вызывает Skeleton->GetCurveMetaDataNames(NameArray)
1263       Вызывает NameArray.Sort(FNameLexicalLess())
1265       Перебор — for (const FName& CurveName : NameArray)
1267         Вызывает DrivenNameOptions.Add(MakeShareable(new FString(CurveName.ToString())))
1272   Иначе
1274     Если (PoseDriver->Node.PoseAsset)
1276       Перебор — for (const FName& Name : PoseDriver->Node.PoseAsset->GetPoseFNames())
1278         Вызывает DrivenNameOptions.Add(MakeShareable(new FString(Name.ToString())))
```

<a id="sym-999275"></a>

## FPoseDriverDetails::ClickedOnCopyFromPoseAsset

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1286 · function

```
void FPoseDriverDetails::ClickedOnCopyFromPoseAsset()
```

AST · строки 1286–1301

```
1288 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1289 Если (PoseDriver)
1291   Вызывает PoseDriver->CopyTargetsFromPoseAsset()
1294   Объявляет — float MaxDist;
1295   Вызывает PoseDriver->AutoSetTargetScales(MaxDist)
1296   Записывает в PoseDriver->Node.RBFParams.Radius значение 0.5f * MaxDist
1298   Вызывает UpdateTargetInfosList()
1299   Вызывает NodePropHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-999276"></a>

## FPoseDriverDetails::CopyFromPoseAssetIsEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1303 · function

```
bool FPoseDriverDetails::CopyFromPoseAssetIsEnabled() const
```

AST · строки 1303–1307

```
1305 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1306 Возвращает (PoseDriver && PoseDriver->Node.PoseAsset)
```

<a id="sym-999277"></a>

## FPoseDriverDetails::ClickedOnAutoScaleFactors

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1310 · function

```
void FPoseDriverDetails::ClickedOnAutoScaleFactors()
```

AST · строки 1310–1320

```
1312 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1313 Если (PoseDriver)
1315   Объявляет — float MaxDist;
1316   Вызывает PoseDriver->AutoSetTargetScales(MaxDist)
1317   Записывает в PoseDriver->Node.RBFParams.Radius значение 0.5f * MaxDist
1318   Вызывает NodePropHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-999278"></a>

## FPoseDriverDetails::AutoScaleFactorsIsEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1322 · function

```
bool FPoseDriverDetails::AutoScaleFactorsIsEnabled() const
```

AST · строки 1322–1326

```
1324 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1325 Возвращает (PoseDriver && PoseDriver->Node.PoseTargets.Num() > 1)
```

<a id="sym-999279"></a>

## FPoseDriverDetails::ClickedAddTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1328 · function

```
FReply FPoseDriverDetails::ClickedAddTarget()
```

AST · строки 1328–1338

```
1330 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1331 Если (PoseDriver)
1333   Вызывает PoseDriver->AddNewTarget()
1334   Вызывает UpdateTargetInfosList()
1335   Вызывает NodePropHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
1337 Возвращает FReply::Handled()
```

<a id="sym-999280"></a>

## FPoseDriverDetails::RemoveTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1340 · function

```
void FPoseDriverDetails::RemoveTarget(int32 TargetIndex)
```

AST · строки 1340–1349

```
1342 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1343 Если (PoseDriver && PoseDriver->Node.PoseTargets.IsValidIndex(TargetIndex))
1345   Вызывает PoseDriver->Node.PoseTargets.RemoveAt(TargetIndex)
1346   Вызывает UpdateTargetInfosList()
1347   Вызывает NodePropHandle->NotifyPostChange(EPropertyChangeType::ArrayRemove)
```

<a id="sym-999281"></a>

## FPoseDriverDetails::SetSoloTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1351 · function

```
void FPoseDriverDetails::SetSoloTarget(int32 TargetIndex)
```

AST · строки 1351–1371

```
1353 Объявляет — UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1354 Если (PoseDriver)
1356   Объявляет — FAnimNode_PoseDriver& Node = PoseDriver->Node;
1358   Если (PoseDriver->Node.PoseTargets.IsValidIndex(TargetIndex))
1360     Записывает в Node.SoloTargetIndex значение TargetIndex
1362   Иначе
1364     Записывает в Node.SoloTargetIndex значение INDEX_NONE
1369   Вызывает NodePropHandle->NotifyPostChange(EPropertyChangeType::Interactive)
```

<a id="sym-999282"></a>

## FPoseDriverDetails::GetSoloTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1373 · function

```
int32 FPoseDriverDetails::GetSoloTarget() const
```

AST · строки 1373–1382

```
1375 Объявляет — const UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1376 Если (PoseDriver)
1378   Возвращает PoseDriver->Node.SoloTargetIndex
1381 Возвращает INDEX_NONE
```

<a id="sym-999283"></a>

## FPoseDriverDetails::IsSoloDrivenOnly

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1384 · function

```
bool FPoseDriverDetails::IsSoloDrivenOnly() const
```

AST · строки 1384–1389

```
1386 Объявляет — const UAnimGraphNode_PoseDriver* PoseDriver = GetFirstSelectedPoseDriver();
1388 Возвращает PoseDriver ? PoseDriver->Node.bSoloDrivenOnly : true
```

<a id="sym-999284"></a>

## FPoseDriverDetails::SelectTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.cpp, строка 1391 · function

```
void FPoseDriverDetails::SelectTarget(int32 TargetIndex,bool bExpandTarget)
```

AST · строки 1391–1402

```
1393 Если (TargetInfos.IsValidIndex(TargetIndex))
1395   Вызывает TargetListWidget->SetSelection(TargetInfos[TargetIndex])
1397   Если (bExpandTarget)
1399     Вызывает TargetInfos[TargetIndex]->ExpandTargetDelegate.Broadcast()
```

<a id="sym-999285"></a>

## FPDD_TargetInfo::Make

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 52 · function

```
TSharedRef<FPDD_TargetInfo> FPDD_TargetInfo::Make(int32 InTargetIndex)
```

AST · строки 52–55

```
54 Возвращает MakeShareable(new FPDD_TargetInfo(InTargetIndex))
```

<a id="sym-999286"></a>

## FPDD_TargetInfo::FPDD_TargetInfo

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 62 · function

```
FPDD_TargetInfo::FPDD_TargetInfo(int32 InTargetIndex)
```

AST · строки 62–64

```
63 Инициализирует — : TargetIndex(InTargetIndex)
64 Пустое тело функции.
```

<a id="sym-999287"></a>

## SPDD_TargetRow::SLATE_BEGIN_ARGS

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 77 · function

```
SPDD_TargetRow::SLATE_BEGIN_ARGS(SPDD_TargetRow)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-999288"></a>

## SPDD_TargetRow::SLATE_ARGUMENT

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 78 · prototype

```
SPDD_TargetRow::SLATE_ARGUMENT(TWeakPtr<FPDD_TargetInfo>,TargetInfo)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-999289"></a>

## SPDD_TargetRow::GenerateWidgetForColumn

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 84 · prototype

```
TSharedRef<SWidget> SPDD_TargetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1000.md#sym-999207)

<a id="sym-999290"></a>

## SPDD_TargetRow::GetTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 87 · prototype

```
FPoseDriverTarget * SPDD_TargetRow::GetTarget() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999218)

Комментарий исходника

```
Return underlying FPoseDriverTarget this widget represents
```

<a id="sym-999291"></a>

## SPDD_TargetRow::GetPoseDriverGraphNode

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 89 · prototype

```
UAnimGraphNode_PoseDriver * SPDD_TargetRow::GetPoseDriverGraphNode() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999219)

Комментарий исходника

```
Get the pose drive node we are editing
```

<a id="sym-999292"></a>

## SPDD_TargetRow::IsEditingRotation

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 91 · prototype

```
bool SPDD_TargetRow::IsEditingRotation() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999220)

Комментарий исходника

```
If we are editing rotation or translation
```

<a id="sym-999293"></a>

## SPDD_TargetRow::NotifyTargetChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 93 · prototype

```
void SPDD_TargetRow::NotifyTargetChanged()
```

[Разбор связанной реализации](symbols-1000.md#sym-999221)

Комментарий исходника

```
Call when target is modified, so change is propagated to preview instance
```

<a id="sym-999294"></a>

## SPDD_TargetRow::GetTargetWeight

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 95 · prototype

```
float SPDD_TargetRow::GetTargetWeight() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999224)

Комментарий исходника

```
Get current weight of this target in preview
```

<a id="sym-999295"></a>

## SPDD_TargetRow::GetTargetIndex

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 98 · prototype

```
int32 SPDD_TargetRow::GetTargetIndex() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999222)

Комментарий исходника

```
Get index of target this represents on pose driver
```

<a id="sym-999296"></a>

## SPDD_TargetRow::IsOverrideEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 101 · prototype

```
bool SPDD_TargetRow::IsOverrideEnabled() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999223)

Комментарий исходника

```
If we should enable the display of override controls
```

<a id="sym-999297"></a>

## SPDD_TargetRow::GetTransRotWidgetIndex

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 103 · prototype

```
int32 SPDD_TargetRow::GetTransRotWidgetIndex() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999225)

<a id="sym-999298"></a>

## SPDD_TargetRow::GetTranslation

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 104 · prototype

```
TOptional<float> SPDD_TargetRow::GetTranslation(int32 BoneIndex,EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999226)

<a id="sym-999299"></a>

## SPDD_TargetRow::GetRotation

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 105 · prototype

```
TOptional<float> SPDD_TargetRow::GetRotation(int32 BoneIndex,EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999227)

<a id="sym-999300"></a>

## SPDD_TargetRow::GetScale

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 106 · prototype

```
TOptional<float> SPDD_TargetRow::GetScale() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999228)

<a id="sym-999301"></a>

## SPDD_TargetRow::GetTargetTitleText

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 107 · prototype

```
FText SPDD_TargetRow::GetTargetTitleText() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999240)

<a id="sym-999302"></a>

## SPDD_TargetRow::GetTargetWeightText

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 108 · prototype

```
FText SPDD_TargetRow::GetTargetWeightText() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999241)

<a id="sym-999303"></a>

## SPDD_TargetRow::GetWeightBarColor

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 109 · prototype

```
FSlateColor SPDD_TargetRow::GetWeightBarColor() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999242)

<a id="sym-999304"></a>

## SPDD_TargetRow::SetTranslation

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 111 · prototype

```
void SPDD_TargetRow::SetTranslation(float NewTrans,int32 BoneIndex,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1000.md#sym-999243)

<a id="sym-999305"></a>

## SPDD_TargetRow::SetRotation

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 112 · prototype

```
void SPDD_TargetRow::SetRotation(float NewRot,int32 BoneIndex,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1000.md#sym-999244)

<a id="sym-999306"></a>

## SPDD_TargetRow::SetScale

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 113 · prototype

```
void SPDD_TargetRow::SetScale(float NewScale)
```

[Разбор связанной реализации](symbols-1000.md#sym-999245)

<a id="sym-999307"></a>

## SPDD_TargetRow::SetDrivenNameText

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 114 · prototype

```
void SPDD_TargetRow::SetDrivenNameText(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1000.md#sym-999246)

<a id="sym-999308"></a>

## SPDD_TargetRow::ExpandTargetInfo

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 116 · prototype

```
void SPDD_TargetRow::ExpandTargetInfo()
```

[Разбор связанной реализации](symbols-1000.md#sym-999251)

<a id="sym-999309"></a>

## SPDD_TargetRow::OnTargetExpansionChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 117 · prototype

```
void SPDD_TargetRow::OnTargetExpansionChanged(bool bExpanded)
```

[Разбор связанной реализации](symbols-1000.md#sym-999252)

<a id="sym-999310"></a>

## SPDD_TargetRow::GetDrivenNameText

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 118 · prototype

```
FText SPDD_TargetRow::GetDrivenNameText() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999237)

<a id="sym-999311"></a>

## SPDD_TargetRow::OnDrivenNameChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 119 · prototype

```
void SPDD_TargetRow::OnDrivenNameChanged(TSharedPtr<FString> NewName,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1000.md#sym-999238)

<a id="sym-999312"></a>

## SPDD_TargetRow::MakeDrivenNameWidget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 120 · prototype

```
TSharedRef<SWidget> SPDD_TargetRow::MakeDrivenNameWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1000.md#sym-999239)

<a id="sym-999313"></a>

## SPDD_TargetRow::IsCustomCurveEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 122 · prototype

```
bool SPDD_TargetRow::IsCustomCurveEnabled() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999229)

<a id="sym-999314"></a>

## SPDD_TargetRow::OnApplyCustomCurveChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 123 · prototype

```
void SPDD_TargetRow::OnApplyCustomCurveChanged(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-1000.md#sym-999230)

<a id="sym-999315"></a>

## SPDD_TargetRow::IsHidden

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 125 · prototype

```
bool SPDD_TargetRow::IsHidden() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999231)

<a id="sym-999316"></a>

## SPDD_TargetRow::OnIsHiddenChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 126 · prototype

```
void SPDD_TargetRow::OnIsHiddenChanged(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-1000.md#sym-999232)

<a id="sym-999317"></a>

## SPDD_TargetRow::GetDistanceMethodAsText

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 128 · prototype

```
FText SPDD_TargetRow::GetDistanceMethodAsText() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999233)

<a id="sym-999318"></a>

## SPDD_TargetRow::OnDistanceMethodChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 129 · prototype

```
void SPDD_TargetRow::OnDistanceMethodChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1000.md#sym-999234)

<a id="sym-999319"></a>

## SPDD_TargetRow::GetFunctionTypeAsText

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 130 · prototype

```
FText SPDD_TargetRow::GetFunctionTypeAsText() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999235)

<a id="sym-999320"></a>

## SPDD_TargetRow::OnFunctionTypeChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 131 · prototype

```
void SPDD_TargetRow::OnFunctionTypeChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1000.md#sym-999236)

<a id="sym-999321"></a>

## SPDD_TargetRow::RemoveTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 134 · prototype

```
void SPDD_TargetRow::RemoveTarget()
```

[Разбор связанной реализации](symbols-1000.md#sym-999247)

Комментарий исходника

```
Remove this target from
```

<a id="sym-999322"></a>

## SPDD_TargetRow::SoloTargetStart

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 136 · prototype

```
void SPDD_TargetRow::SoloTargetStart()
```

[Разбор связанной реализации](symbols-1000.md#sym-999248)

<a id="sym-999323"></a>

## SPDD_TargetRow::SoloTargetEnd

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 137 · prototype

```
void SPDD_TargetRow::SoloTargetEnd()
```

[Разбор связанной реализации](symbols-1000.md#sym-999249)

<a id="sym-999324"></a>

## SPDD_TargetRow::IsSoloTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 140 · prototype

```
bool SPDD_TargetRow::IsSoloTarget() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999250)

Комментарий исходника

```
Returns true if the target is currently set to solo.
```

<a id="sym-999325"></a>

## SPDD_TargetRow::GetCurves

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 144 · prototype

```
TArray<FRichCurveEditInfoConst> SPDD_TargetRow::GetCurves() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999253)

Комментарий исходника

```
FCurveOwnerInterface interface
```

<a id="sym-999326"></a>

## SPDD_TargetRow::GetCurves

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 145 · prototype

```
void SPDD_TargetRow::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999254)

<a id="sym-999327"></a>

## SPDD_TargetRow::GetCurves

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 146 · prototype

```
TArray<FRichCurveEditInfo> SPDD_TargetRow::GetCurves()
```

[Разбор связанной реализации](symbols-1000.md#sym-999255)

<a id="sym-999328"></a>

## SPDD_TargetRow::ModifyOwner

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 147 · prototype

```
void SPDD_TargetRow::ModifyOwner()
```

[Разбор связанной реализации](symbols-1000.md#sym-999256)

<a id="sym-999329"></a>

## SPDD_TargetRow::GetOwners

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 148 · prototype

```
TArray<const UObject * > SPDD_TargetRow::GetOwners() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999257)

<a id="sym-999330"></a>

## SPDD_TargetRow::MakeTransactional

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 149 · prototype

```
void SPDD_TargetRow::MakeTransactional()
```

[Разбор связанной реализации](symbols-1000.md#sym-999258)

<a id="sym-999331"></a>

## SPDD_TargetRow::OnCurveChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 150 · prototype

```
void SPDD_TargetRow::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1000.md#sym-999260)

<a id="sym-999332"></a>

## SPDD_TargetRow::IsValidCurve

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 151 · prototype

```
bool SPDD_TargetRow::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1000.md#sym-999259)

<a id="sym-999333"></a>

## FPoseDriverDetails::MakeInstance

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 175 · prototype

```
TSharedRef<IDetailCustomization> FPoseDriverDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1000.md#sym-999261)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-999334"></a>

## FPoseDriverDetails::CustomizeDetails

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 178 · prototype

```
void FPoseDriverDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1000.md#sym-999264)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-999335"></a>

## FPoseDriverDetails::ClickedOnCopyFromPoseAsset

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 181 · prototype

```
void FPoseDriverDetails::ClickedOnCopyFromPoseAsset()
```

[Разбор связанной реализации](symbols-1000.md#sym-999275)

<a id="sym-999336"></a>

## FPoseDriverDetails::CopyFromPoseAssetIsEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 182 · prototype

```
bool FPoseDriverDetails::CopyFromPoseAssetIsEnabled() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999276)

<a id="sym-999337"></a>

## FPoseDriverDetails::ClickedOnAutoScaleFactors

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 183 · prototype

```
void FPoseDriverDetails::ClickedOnAutoScaleFactors()
```

[Разбор связанной реализации](symbols-1000.md#sym-999277)

<a id="sym-999338"></a>

## FPoseDriverDetails::AutoScaleFactorsIsEnabled

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 184 · prototype

```
bool FPoseDriverDetails::AutoScaleFactorsIsEnabled() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999278)

<a id="sym-999339"></a>

## FPoseDriverDetails::ClickedAddTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 185 · prototype

```
FReply FPoseDriverDetails::ClickedAddTarget()
```

[Разбор связанной реализации](symbols-1000.md#sym-999279)

<a id="sym-999340"></a>

## FPoseDriverDetails::GenerateTargetRow

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 186 · prototype

```
TSharedRef<ITableRow> FPoseDriverDetails::GenerateTargetRow(TSharedPtr<FPDD_TargetInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1000.md#sym-999267)

<a id="sym-999341"></a>

## FPoseDriverDetails::OnTargetSelectionChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 187 · prototype

```
void FPoseDriverDetails::OnTargetSelectionChanged(TSharedPtr<FPDD_TargetInfo> InInfo,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1000.md#sym-999268)

<a id="sym-999342"></a>

## FPoseDriverDetails::OnPoseAssetChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 188 · prototype

```
void FPoseDriverDetails::OnPoseAssetChanged()
```

[Разбор связанной реализации](symbols-1000.md#sym-999269)

<a id="sym-999343"></a>

## FPoseDriverDetails::OnSourceBonesChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 189 · prototype

```
void FPoseDriverDetails::OnSourceBonesChanged()
```

[Разбор связанной реализации](symbols-1000.md#sym-999270)

<a id="sym-999344"></a>

## FPoseDriverDetails::OnSoloDrivenOnlyChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 190 · prototype

```
void FPoseDriverDetails::OnSoloDrivenOnlyChanged(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-1000.md#sym-999271)

<a id="sym-999345"></a>

## FPoseDriverDetails::SelectedTargetChanged

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 191 · prototype

```
void FPoseDriverDetails::SelectedTargetChanged()
```

[Разбор связанной реализации](symbols-1000.md#sym-999266)

<a id="sym-999346"></a>

## FPoseDriverDetails::GetToolsMenuContent

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 194 · prototype

```
TSharedRef<SWidget> FPoseDriverDetails::GetToolsMenuContent()
```

[Разбор связанной реализации](symbols-1000.md#sym-999262)

Комментарий исходника

```
Get tools popup menu content
```

<a id="sym-999347"></a>

## FPoseDriverDetails::GetToolsForegroundColor

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 195 · prototype

```
FSlateColor FPoseDriverDetails::GetToolsForegroundColor() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999263)

<a id="sym-999348"></a>

## FPoseDriverDetails::RemoveTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 198 · prototype

```
void FPoseDriverDetails::RemoveTarget(int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1000.md#sym-999280)

Комментарий исходника

```
Remove a target from node
```

<a id="sym-999349"></a>

## FPoseDriverDetails::SetSoloTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 203 · prototype

```
void FPoseDriverDetails::SetSoloTarget(int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1000.md#sym-999281)

Комментарий исходника

```
Set this target to show at 100% and others at 0% until the next compile, unless
it is already a solo target, in which case it will get un-soloed and the normal weight
computation applies.
```

<a id="sym-999350"></a>

## FPoseDriverDetails::GetSoloTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 206 · prototype

```
int32 FPoseDriverDetails::GetSoloTarget() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999282)

Комментарий исходника

```
Returns the current solo target index, or INDEX_NONE if no target is set to solo
```

<a id="sym-999351"></a>

## FPoseDriverDetails::IsSoloDrivenOnly

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 209 · prototype

```
bool FPoseDriverDetails::IsSoloDrivenOnly() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999283)

Комментарий исходника

```
Returns true if the solo is for driven poses/curves only.
```

<a id="sym-999352"></a>

## FPoseDriverDetails::SelectTarget

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 212 · prototype

```
void FPoseDriverDetails::SelectTarget(int32 TargetIndex,bool bExpandTarget)
```

[Разбор связанной реализации](symbols-1000.md#sym-999284)

Комментарий исходника

```
Set the currently selected Target
```

<a id="sym-999353"></a>

## FPoseDriverDetails::GetFirstSelectedPoseDriver

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 215 · prototype

```
UAnimGraphNode_PoseDriver * FPoseDriverDetails::GetFirstSelectedPoseDriver() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999272)

Комментарий исходника

```
Util to get the first selected PoseDriver node
```

<a id="sym-999354"></a>

## FPoseDriverDetails::UpdateTargetInfosList

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 218 · prototype

```
void FPoseDriverDetails::UpdateTargetInfosList()
```

[Разбор связанной реализации](symbols-1000.md#sym-999273)

Комментарий исходника

```
Refresh list of TargetInfos, mirroring PoseTargets list on node
```

<a id="sym-999355"></a>

## FPoseDriverDetails::UpdateDrivenNameOptions

Source/Editor/AnimGraph/Private/PoseDriverDetails.h, строка 221 · prototype

```
void FPoseDriverDetails::UpdateDrivenNameOptions()
```

[Разбор связанной реализации](symbols-1000.md#sym-999274)

Комментарий исходника

```
Update list of options for targets to drive (use by combo box)
```

<a id="sym-999356"></a>

## FPropertyAccessAnimBlueprintBinding::CanBindToContext

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 22 · function

```
bool FPropertyAccessAnimBlueprintBinding::CanBindToContext(const FContext & InContext) const
```

AST · строки 22–30

```
24 Если (InContext.Blueprint)
26   Возвращает InContext.Blueprint->IsA<UAnimBlueprint>()
29 Возвращает false
```

<a id="sym-999357"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 32 · function

```
TSharedPtr<FExtender> FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender(const FContext & InContext,const FBindingMenuArgs & InArgs) const
```

AST · строки 32–107

```
34 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
35 Вызывает Extender->AddMenuExtension("BindingActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([InArgs](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection("CallSite", LOCTEXT("CallSite", "Call Site")); { InMenuBuilder.AddSubMenu( LOCTEXT("CallSite", "Call Site"), LOCTEXT("CallSiteTooltip", "Choose when this property access value will be called & cached for later use when this graph is executed."), FNewMenuDelegate::CreateLambda([InArgs](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.BeginSection("CallSiteSubMenu", LOCTEXT("CallSite", "Call Site")); { auto AddContextEntry = [InArgs, &InSubMenuBuilder](const FName& InContextId, const FText& InLabel, const FText& InToolTip) { InSubMenuBuilder.AddMenuEntry( InLabel, InToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([InArgs, InContextId]() { FScopedTransaction Transaction(LOCTEXT("SetCallSiteTransaction", "Set Call Site")); InArgs.OnSetPropertyAccessContextId.ExecuteIfBound(InContextId); }), FCanExecuteAction::CreateLambda([InArgs, InContextId]() { if(InArgs.OnCanSetPropertyAccessContextId.IsBound()) { return InArgs.OnCanSetPropertyAccessContextId.Execute(InContextId); } return false; }), FIsActionChecked::CreateLambda([InArgs, InContextId]() { const FName CurrentId = InArgs.OnGetPropertyAccessContextId.IsBound() ? InArgs.OnGetPropertyAccessContextId.Execute() : NAME_None; return CurrentId == InContextId; })), NAME_None, EUserInterfaceActionType::RadioButton ); }; AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Automatic, LOCTEXT("CallSiteAutomatic", "Automatic"), LOCTEXT("CallSiteAutomatic_ToolTip", "Automatically determine the call site for this property access based on context and thread safety")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_UnBatched_ThreadSafe, LOCTEXT("CallSiteThreadSafe", "Thread Safe"), LOCTEXT("CallSiteThreadSafe_ToolTip", "Can safely be executed on worker threads")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_GameThreadPreEventGraph, LOCTEXT("CallSiteGameThreadPreEventGraph", "Game Thread (Pre-Event Graph)"), LOCTEXT("CallSiteGameThreadPreEventGraph_ToolTip", "Executed on the game thread before the event graph is run")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_GameThreadPostEventGraph, LOCTEXT("CallSiteGameThreadPostEventGraph", "Game Thread (Post-Event Graph)"), LOCTEXT("CallSiteGameThreadPostEventGraph_ToolTip", "Executed on the game thread after the event graph is run")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_WorkerThreadPreEventGraph, LOCTEXT("CallSiteWorkerThreadPreEventGraph", "Worker Thread (Pre-Event Graph)"), LOCTEXT("CallSiteWorkerThreadPreEventGraph_ToolTip", "Executed on a worker thread before the thread safe event graph is run")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_WorkerThreadPostEventGraph, LOCTEXT("CallSiteWorkerThreadPostEventGraph", "Worker Thread (Post-Event Graph)"), LOCTEXT("CallSiteWorkerThreadPostEventGraph_ToolTip", "Executed on a worker thread after the thread safe event graph is run")); } InSubMenuBuilder.EndSection(); }) ); } InMenuBuilder.EndSection(); }))
106 Возвращает Extender
```

<a id="sym-999358"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 36 · function

```
FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 36–105

```
35 Захват лямбды — [InArgs]
37 Вызывает InMenuBuilder.BeginSection("CallSite", LOCTEXT("CallSite", "Call Site"))
39 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("CallSite", "Call Site"), LOCTEXT("CallSiteTooltip", "Choose when this property access value will be called & cached for later use when this graph is executed."), FNewMenuDelegate::CreateLambda([InArgs](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.BeginSection("CallSiteSubMenu", LOCTEXT("CallSite", "Call Site")); { auto AddContextEntry = [InArgs, &InSubMenuBuilder](const FName& InContextId, const FText& InLabel, const FText& InToolTip) { InSubMenuBuilder.AddMenuEntry( InLabel, InToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([InArgs, InContextId]() { FScopedTransaction Transaction(LOCTEXT("SetCallSiteTransaction", "Set Call Site")); InArgs.OnSetPropertyAccessContextId.ExecuteIfBound(InContextId); }), FCanExecuteAction::CreateLambda([InArgs, InContextId]() { if(InArgs.OnCanSetPropertyAccessContextId.IsBound()) { return InArgs.OnCanSetPropertyAccessContextId.Execute(InContextId); } return false; }), FIsActionChecked::CreateLambda([InArgs, InContextId]() { const FName CurrentId = InArgs.OnGetPropertyAccessContextId.IsBound() ? InArgs.OnGetPropertyAccessContextId.Execute() : NAME_None; return CurrentId == InContextId; })), NAME_None, EUserInterfaceActionType::RadioButton ); }; AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Automatic, LOCTEXT("CallSiteAutomatic", "Automatic"), LOCTEXT("CallSiteAutomatic_ToolTip", "Automatically determine the call site for this property access based on context and thread safety")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_UnBatched_ThreadSafe, LOCTEXT("CallSiteThreadSafe", "Thread Safe"), LOCTEXT("CallSiteThreadSafe_ToolTip", "Can safely be executed on worker threads")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_GameThreadPreEventGraph, LOCTEXT("CallSiteGameThreadPreEventGraph", "Game Thread (Pre-Event Graph)"), LOCTEXT("CallSiteGameThreadPreEventGraph_ToolTip", "Executed on the game thread before the event graph is run")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_GameThreadPostEventGraph, LOCTEXT("CallSiteGameThreadPostEventGraph", "Game Thread (Post-Event Graph)"), LOCTEXT("CallSiteGameThreadPostEventGraph_ToolTip", "Executed on the game thread after the event graph is run")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_WorkerThreadPreEventGraph, LOCTEXT("CallSiteWorkerThreadPreEventGraph", "Worker Thread (Pre-Event Graph)"), LOCTEXT("CallSiteWorkerThreadPreEventGraph_ToolTip", "Executed on a worker thread before the thread safe event graph is run")); AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_WorkerThreadPostEventGraph, LOCTEXT("CallSiteWorkerThreadPostEventGraph", "Worker Thread (Post-Event Graph)"), LOCTEXT("CallSiteWorkerThreadPostEventGraph_ToolTip", "Executed on a worker thread after the thread safe event graph is run")); } InSubMenuBuilder.EndSection(); }) )
104 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-999359"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 43 · function

```
FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 43–101

```
42 Захват лямбды — [InArgs]
44 Вызывает InSubMenuBuilder.BeginSection("CallSiteSubMenu", LOCTEXT("CallSite", "Call Site"))
46 Объявляет — auto AddContextEntry = [InArgs, &InSubMenuBuilder](const FName& InContextId, const FText& InLabel, const FText& InToolTip) { InSubMenuBuilder.AddMenuEntry( InLabel, InToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([InArgs, InContextId]() { FScopedTransaction Transaction(LOCTEXT("SetCallSiteTransaction", "Set Call Site")); InArgs.OnSetPropertyAccessContextId.ExecuteIfBound(InContextId); }), FCanExecuteAction::CreateLambda([InArgs, InContextId]() { if(InArgs.OnCanSetPropertyAccessContextId.IsBound()) { return InArgs.OnCanSetPropertyAccessContextId.Execute(InContextId); } return false; }), FIsActionChecked::CreateLambda([InArgs, InContextId]() { const FName CurrentId = InArgs.OnGetPropertyAccessContextId.IsBound() ? InArgs.OnGetPropertyAccessContextId.Execute() : NAME_None; return CurrentId == InContextId; })), NAME_None, EUserInterfaceActionType::RadioButton ); };
76 Вызывает AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Automatic, LOCTEXT("CallSiteAutomatic", "Automatic"), LOCTEXT("CallSiteAutomatic_ToolTip", "Automatically determine the call site for this property access based on context and thread safety"))
80 Вызывает AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_UnBatched_ThreadSafe, LOCTEXT("CallSiteThreadSafe", "Thread Safe"), LOCTEXT("CallSiteThreadSafe_ToolTip", "Can safely be executed on worker threads"))
84 Вызывает AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_GameThreadPreEventGraph, LOCTEXT("CallSiteGameThreadPreEventGraph", "Game Thread (Pre-Event Graph)"), LOCTEXT("CallSiteGameThreadPreEventGraph_ToolTip", "Executed on the game thread before the event graph is run"))
88 Вызывает AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_GameThreadPostEventGraph, LOCTEXT("CallSiteGameThreadPostEventGraph", "Game Thread (Post-Event Graph)"), LOCTEXT("CallSiteGameThreadPostEventGraph_ToolTip", "Executed on the game thread after the event graph is run"))
92 Вызывает AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_WorkerThreadPreEventGraph, LOCTEXT("CallSiteWorkerThreadPreEventGraph", "Worker Thread (Pre-Event Graph)"), LOCTEXT("CallSiteWorkerThreadPreEventGraph_ToolTip", "Executed on a worker thread before the thread safe event graph is run"))
96 Вызывает AddContextEntry(UAnimBlueprintExtension_PropertyAccess::ContextId_Batched_WorkerThreadPostEventGraph, LOCTEXT("CallSiteWorkerThreadPostEventGraph", "Worker Thread (Post-Event Graph)"), LOCTEXT("CallSiteWorkerThreadPostEventGraph_ToolTip", "Executed on a worker thread after the thread safe event graph is run"))
100 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-999360"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 47 · function

```
FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302(const FName& InContextId, const FText& InLabel, const FText& InToolTip)
```

Лямбда AST · строки 47–74

```
46 Захват лямбды — [InArgs, &InSubMenuBuilder]
48 Вызывает InSubMenuBuilder.AddMenuEntry( InLabel, InToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([InArgs, InContextId]() { FScopedTransaction Transaction(LOCTEXT("SetCallSiteTransaction", "Set Call Site")); InArgs.OnSetPropertyAccessContextId.ExecuteIfBound(InContextId); }), FCanExecuteAction::CreateLambda([InArgs, InContextId]() { if(InArgs.OnCanSetPropertyAccessContextId.IsBound()) { return InArgs.OnCanSetPropertyAccessContextId.Execute(InContextId); } return false; }), FIsActionChecked::CreateLambda([InArgs, InContextId]() { const FName CurrentId = InArgs.OnGetPropertyAccessContextId.IsBound() ? InArgs.OnGetPropertyAccessContextId.Execute() : NAME_None; return CurrentId == InContextId; })), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-999361"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302::__anon231a1ae80402

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 54 · function

```
FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302::__anon231a1ae80402()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [InArgs, InContextId]
55 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCallSiteTransaction", "Set Call Site"));
56 Вызывает InArgs.OnSetPropertyAccessContextId.ExecuteIfBound(InContextId)
```

<a id="sym-999362"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302::__anon231a1ae80502

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 59 · function

```
FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302::__anon231a1ae80502()
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [InArgs, InContextId]
60 Если (InArgs.OnCanSetPropertyAccessContextId.IsBound())
62   Возвращает InArgs.OnCanSetPropertyAccessContextId.Execute(InContextId)
64 Возвращает false
```

<a id="sym-999363"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302::__anon231a1ae80602

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.cpp, строка 67 · function

```
FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender::__anon231a1ae80102::__anon231a1ae80202::__anon231a1ae80302::__anon231a1ae80602()
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [InArgs, InContextId]
68 Объявляет — const FName CurrentId = InArgs.OnGetPropertyAccessContextId.IsBound() ? InArgs.OnGetPropertyAccessContextId.Execute() : NAME_None;
69 Возвращает CurrentId == InContextId
```

<a id="sym-999364"></a>

## FPropertyAccessAnimBlueprintBinding::CanBindToContext

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.h, строка 14 · prototype

```
bool FPropertyAccessAnimBlueprintBinding::CanBindToContext(const FContext & InContext) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999356)

Комментарий исходника

```
IPropertyAccessBlueprintBinding interface
```

<a id="sym-999365"></a>

## FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender

Source/Editor/AnimGraph/Private/PropertyAccessAnimBlueprintBinding.h, строка 15 · prototype

```
TSharedPtr<FExtender> FPropertyAccessAnimBlueprintBinding::MakeBindingMenuExtender(const FContext & InContext,const FBindingMenuArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999357)

<a id="sym-999366"></a>

## UAnimBlueprintExtension::RequestExtension

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 32 · function

```
ExtensionType * UAnimBlueprintExtension::RequestExtension(UAnimBlueprint * InAnimBlueprint)
```

AST · строки 32–35

```
34 Возвращает CastChecked<ExtensionType>(RequestExtension(InAnimBlueprint, ExtensionType::StaticClass()))
```

<a id="sym-999367"></a>

## UAnimBlueprintExtension::RequestExtension

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 38 · prototype

```
UE_API UAnimBlueprintExtension * UAnimBlueprintExtension::RequestExtension(UAnimBlueprint * InAnimBlueprint,TSubclassOf<UAnimBlueprintExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-0998.md#sym-997044)

Комментарий исходника

```
Request an anim blueprint extension for an anim blueprint. It is illegal to perform this operation once compilation has commenced, use GetExtension instead.
```

<a id="sym-999368"></a>

## UAnimBlueprintExtension::GetExtension

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 42 · function

```
ExtensionType * UAnimBlueprintExtension::GetExtension(UAnimBlueprint * InAnimBlueprint)
```

AST · строки 42–45

```
44 Возвращает CastChecked<ExtensionType>(GetExtension(InAnimBlueprint, ExtensionType::StaticClass()))
```

<a id="sym-999369"></a>

## UAnimBlueprintExtension::FindExtension

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 49 · function

```
ExtensionType * UAnimBlueprintExtension::FindExtension(UAnimBlueprint * InAnimBlueprint)
```

AST · строки 49–52

```
51 Возвращает Cast<ExtensionType>(GetExtension(InAnimBlueprint, ExtensionType::StaticClass()))
```

<a id="sym-999370"></a>

## UAnimBlueprintExtension::GetExtension

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 55 · prototype

```
UE_API UAnimBlueprintExtension * UAnimBlueprintExtension::GetExtension(UAnimBlueprint * InAnimBlueprint,TSubclassOf<UAnimBlueprintExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-0998.md#sym-997045)

Комментарий исходника

```
Get an already-requested an anim blueprint extension for an anim blueprint.
```

<a id="sym-999371"></a>

## UAnimBlueprintExtension::ForEachExtension

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 58 · prototype

```
UE_API void UAnimBlueprintExtension::ForEachExtension(UAnimBlueprint * InAnimBlueprint,TFunctionRef<void (UAnimBlueprintExtension *)> InFunction)
```

[Разбор связанной реализации](symbols-0998.md#sym-997050)

Комментарий исходника

```
Iterate over all registered UAnimBlueprintExtensions in an anim BP
```

<a id="sym-999372"></a>

## UAnimBlueprintExtension::GetExtensions

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 61 · prototype

```
UE_API TArray<UAnimBlueprintExtension * > UAnimBlueprintExtension::GetExtensions(UAnimBlueprint * InAnimBlueprint)
```

[Разбор связанной реализации](symbols-0998.md#sym-997046)

Комментарий исходника

```
Get all subsystems currently present on an anim blueprint
```

<a id="sym-999373"></a>

## UAnimBlueprintExtension::RequestExtensionsForNode

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 64 · prototype

```
UE_API void UAnimBlueprintExtension::RequestExtensionsForNode(UAnimGraphNode_Base * InAnimGraphNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997047)

Комментарий исходника

```
Request all extensions that a node needs
```

<a id="sym-999374"></a>

## UAnimBlueprintExtension::RefreshExtensions

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 67 · prototype

```
UE_API void UAnimBlueprintExtension::RefreshExtensions(UAnimBlueprint * InAnimBlueprint)
```

[Разбор связанной реализации](symbols-0998.md#sym-997048)

Комментарий исходника

```
Refresh all extensions according to nodes present in an anim BP
```

<a id="sym-999375"></a>

## UAnimBlueprintExtension::GetInstanceDataType

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 70 · prototype

```
UE_API const UScriptStruct * UAnimBlueprintExtension::GetInstanceDataType() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997051)

Комментарий исходника

```
Get the structure that will be added to any BP-derived UAnimInstance
```

<a id="sym-999376"></a>

## UAnimBlueprintExtension::GetClassDataType

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 73 · prototype

```
UE_API const UScriptStruct * UAnimBlueprintExtension::GetClassDataType() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997052)

Комментарий исходника

```
Get the structure that will be added to any anim BP class
```

<a id="sym-999377"></a>

## UAnimBlueprintExtension::GetInstanceDataProperty

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 76 · prototype

```
UE_API const FStructProperty * UAnimBlueprintExtension::GetInstanceDataProperty() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997053)

Комментарий исходника

```
Get the property of the instance data
```

<a id="sym-999378"></a>

## UAnimBlueprintExtension::GetClassDataProperty

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 79 · prototype

```
UE_API const FStructProperty * UAnimBlueprintExtension::GetClassDataProperty() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997054)

Комментарий исходника

```
Get the property of the class data
```

<a id="sym-999379"></a>

## UAnimBlueprintExtension::GetClassData

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 83 · function

```
ClassDataType & UAnimBlueprintExtension::GetClassData()
```

Границы Ctags · строки 83–86

```
85 Возвращает *static_cast<ClassDataType*>(GetClassDataInternal())
```

<a id="sym-999380"></a>

## UAnimBlueprintExtension::GetInstanceData

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 90 · function

```
InstanceDataType & UAnimBlueprintExtension::GetInstanceData()
```

Границы Ctags · строки 90–93

```
92 Возвращает *static_cast<InstanceDataType*>(GetInstanceDataInternal())
```

<a id="sym-999381"></a>

## UAnimBlueprintExtension::GetAnimBlueprint

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 97 · prototype

```
UE_API UAnimBlueprint * UAnimBlueprintExtension::GetAnimBlueprint() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997055)

Комментарий исходника

```
Get the anim blueprint that hosts this extension
```

<a id="sym-999382"></a>

## UAnimBlueprintExtension::HandleBeginCompilation

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 106 · function

```
void UAnimBlueprintExtension::HandleBeginCompilation(IAnimBlueprintCompilerCreationContext & InCreationContext)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-999383"></a>

## UAnimBlueprintExtension::HandleStartCompilingClass

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 114 · function

```
void UAnimBlueprintExtension::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-999384"></a>

## UAnimBlueprintExtension::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 122 · function

```
void UAnimBlueprintExtension::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-999385"></a>

## UAnimBlueprintExtension::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 130 · function

```
void UAnimBlueprintExtension::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-999386"></a>

## UAnimBlueprintExtension::HandlePostExpansionStep

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 138 · function

```
void UAnimBlueprintExtension::HandlePostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-999387"></a>

## UAnimBlueprintExtension::HandleFinishCompilingClass

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 146 · function

```
void UAnimBlueprintExtension::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-999388"></a>

## UAnimBlueprintExtension::HandleCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 154 · function

```
void UAnimBlueprintExtension::HandleCopyTermDefaultsToDefaultObject(UObject * InDefaultObject,IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-999389"></a>

## UAnimBlueprintExtension::HandleCopyTermDefaultsToSparseClassData

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 162 · function

```
void UAnimBlueprintExtension::HandleCopyTermDefaultsToSparseClassData(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-999390"></a>

## UAnimBlueprintExtension::HandleEndCompilation

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 165 · function

```
void UAnimBlueprintExtension::HandleEndCompilation()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-999391"></a>

## UAnimBlueprintExtension::BeginCompilation

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 172 · prototype

```
UE_API void UAnimBlueprintExtension::BeginCompilation(IAnimBlueprintCompilerCreationContext & InCreationContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997058)

Комментарий исходника

```
Called when a compiler context is created for the anim blueprint
@param	InCreationContext	The compiler context for the current compilation
```

<a id="sym-999392"></a>

## UAnimBlueprintExtension::StartCompilingClass

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 180 · prototype

```
UE_API void UAnimBlueprintExtension::StartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997059)

Комментарий исходника

```
Called when the class starts compiling. The class may be new or recycled.
@param	InClass			The class that is being compiled. This could be a newly created class or a recycled class
@param	InCompilerContext	The compiler context for the current compilation
@param	OutCompiledData	The compiled data that this handler can write to
```

<a id="sym-999393"></a>

## UAnimBlueprintExtension::PreProcessAnimationNodes

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 188 · prototype

```
UE_API void UAnimBlueprintExtension::PreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997060)

Комментарий исходника

```
Called before all animation nodes are processed
@param	InAnimNodes		The set of anim nodes that should be processed. Note that these nodes have not yet been pruned for connectivity
@param	InCompilerContext	The compiler context for the current compilation
@param	OutCompiledData	The compiled data that this handler can write to
```

<a id="sym-999394"></a>

## UAnimBlueprintExtension::PostProcessAnimationNodes

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 196 · prototype

```
UE_API void UAnimBlueprintExtension::PostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997061)

Комментарий исходника

```
Called after all animation nodes are processed
@param	InAnimNodes		The set of anim nodes that were processed. Note that these nodes were not pruned for connectivity (they will be the same set passed to PreProcessAnimationNodes)
@param	InCompilerContext	The compiler context for the current compilation
@param	OutCompiledData	The compiled data that this handler can write to
```

<a id="sym-999395"></a>

## UAnimBlueprintExtension::PostExpansionStep

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 204 · prototype

```
UE_API void UAnimBlueprintExtension::PostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997063)

Комментарий исходника

```
Called post graph expansion
@param	InGraph		The graph that was just expanded
@param	InCompilerContext	The compiler context for the current compilation
@param	OutCompiledData	The compiled data that this handler can write to
```

<a id="sym-999396"></a>

## UAnimBlueprintExtension::FinishCompilingClass

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 212 · prototype

```
UE_API void UAnimBlueprintExtension::FinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997062)

Комментарий исходника

```
Called when the class has finished compiling
@param	InClass			The class that was compiled
@param	InCompilerContext	The compiler context for the current compilation
@param	OutCompiledData	The compiled data that this handler can write to
```

<a id="sym-999397"></a>

## UAnimBlueprintExtension::CopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 220 · prototype

```
UE_API void UAnimBlueprintExtension::CopyTermDefaultsToDefaultObject(UObject * InDefaultObject,IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997064)

Комментарий исходника

```
Called when data is being copied to the CDO
@param	InDefaultObject		The CDO for the just-compiled class
@param	InCompilerContext	The compiler context for the current compilation
@param	InPerExtensionContext	The extension context for the current compilation
```

<a id="sym-999398"></a>

## UAnimBlueprintExtension::CopyTermDefaultsToSparseClassData

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 228 · prototype

```
UE_API void UAnimBlueprintExtension::CopyTermDefaultsToSparseClassData(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997065)

Комментарий исходника

```
Called when data is being copied to the sparse class data
@param	InDefaultObject		The CDO for the just-compiled class
@param	InCompilerContext	The compiler context for the current compilation
@param	InPerExtensionContext	The extension context for the current compilation
```

<a id="sym-999399"></a>

## UAnimBlueprintExtension::EndCompilation

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 231 · prototype

```
UE_API void UAnimBlueprintExtension::EndCompilation()
```

[Разбор связанной реализации](symbols-0998.md#sym-997066)

Комментарий исходника

```
Called when a compiler context is destroyed for the anim blueprint. Can be used to clean up resources.
```

<a id="sym-999400"></a>

## UAnimBlueprintExtension::GetClassDataInternal

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 234 · prototype

```
UE_API void * UAnimBlueprintExtension::GetClassDataInternal()
```

[Разбор связанной реализации](symbols-0998.md#sym-997056)

Комментарий исходника

```
Get the defaults that will be held on the class
```

<a id="sym-999401"></a>

## UAnimBlueprintExtension::GetInstanceDataInternal

Source/Editor/AnimGraph/Public/AnimBlueprintExtension.h, строка 237 · prototype

```
UE_API void * UAnimBlueprintExtension::GetInstanceDataInternal()
```

[Разбор связанной реализации](symbols-0998.md#sym-997057)

Комментарий исходника

```
Get the defaults that will be held on the instance
```

<a id="sym-999402"></a>

## UAnimBlueprintExtension_PropertyAccess::AddCopy

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 68 · prototype

```
UE_API FPropertyAccessHandle UAnimBlueprintExtension_PropertyAccess::AddCopy(TArrayView<FString> InSourcePath,TArrayView<FString> InDestPath,const FName & InContextId,UObject * InObject=nullptr)
```

[Разбор связанной реализации](symbols-0998.md#sym-997141)

Комментарий исходника

```
Add a copy to the property access library we are compiling
@return an integer handle to the pending copy. This can be resolved to a true copy index by calling GetCompiledHandle
```

<a id="sym-999403"></a>

## UAnimBlueprintExtension_PropertyAccess::AddAccess

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 72 · prototype

```
UE_API FPropertyAccessHandle UAnimBlueprintExtension_PropertyAccess::AddAccess(TArrayView<FString> InPath,UObject * InObject=nullptr)
```

[Разбор связанной реализации](symbols-0998.md#sym-997142)

Комментарий исходника

```
Add an access to the property access library we are compiling
@return an integer handle to the pending access. This can be resolved to a true access index by calling GetCompiledHandle
```

<a id="sym-999404"></a>

## UAnimBlueprintExtension_PropertyAccess::OnPreLibraryCompiled

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 75 · function

```
FSimpleMulticastDelegate & UAnimBlueprintExtension_PropertyAccess::OnPreLibraryCompiled()
```

Границы Ctags · строки 75–75

```
75 Возвращает OnPreLibraryCompiledDelegate
```

<a id="sym-999405"></a>

## UAnimBlueprintExtension_PropertyAccess::OnPostLibraryCompiled

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 78 · function

```
FOnPostLibraryCompiled & UAnimBlueprintExtension_PropertyAccess::OnPostLibraryCompiled()
```

Границы Ctags · строки 78–78

```
78 Возвращает OnPostLibraryCompiledDelegate
```

<a id="sym-999406"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandle

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 81 · prototype

```
UE_API FCompiledPropertyAccessHandle UAnimBlueprintExtension_PropertyAccess::GetCompiledHandle(FPropertyAccessHandle InHandle) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997147)

Комментарий исходника

```
Maps the initial copy handle to a true handle, post compilation
```

<a id="sym-999407"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleAccessType

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 84 · prototype

```
UE_API EPropertyAccessCopyType UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleAccessType(FPropertyAccessHandle InHandle) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997148)

Комментарий исходника

```
Get the access type for the specified handle
```

<a id="sym-999408"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 87 · prototype

```
UE_API void UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess(FKismetCompilerContext & InCompilerContext,TArrayView<FString> InSourcePath,UEdGraph * InParentGraph,UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997152)

Комментарий исходника

```
Expands a property access path to a pure chain of BP nodes
```

<a id="sym-999409"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 90 · prototype

```
UE_API FText UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext(FCompiledPropertyAccessHandle InHandle)
```

[Разбор связанной реализации](symbols-0998.md#sym-997149)

Комментарий исходника

```
Maps a compiled handle back to a human-readable context
```

<a id="sym-999410"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 93 · prototype

```
UE_API FText UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc(FCompiledPropertyAccessHandle InHandle)
```

[Разбор связанной реализации](symbols-0998.md#sym-997150)

Комментарий исходника

```
Maps a compiled handle back to a human-readable context description
```

<a id="sym-999411"></a>

## UAnimBlueprintExtension_PropertyAccess::ContextRequiresCachedVariable

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 96 · prototype

```
UE_API bool UAnimBlueprintExtension_PropertyAccess::ContextRequiresCachedVariable(FName InName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997151)

Комментарий исходника

```
Whether a context name requires an auto-generated variable to be cached for an access
```

<a id="sym-999412"></a>

## UAnimBlueprintExtension_PropertyAccess::HandleStartCompilingClass

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 100 · prototype

```
UE_API void UAnimBlueprintExtension_PropertyAccess::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997143)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-999413"></a>

## UAnimBlueprintExtension_PropertyAccess::HandleFinishCompilingClass

Source/Editor/AnimGraph/Public/AnimBlueprintExtension_PropertyAccess.h, строка 101 · prototype

```
UE_API void UAnimBlueprintExtension_PropertyAccess::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997145)

<a id="sym-999414"></a>

## FAnimBPCompileValidationParams::FAnimBPCompileValidationParams

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 25 · function

```
FAnimBPCompileValidationParams::FAnimBPCompileValidationParams(const class UAnimInstance * const InDefaultAnimInstance,const class UAnimBlueprintGeneratedClass * const InNewAnimBlueprintClass,FCompilerResultsLog & InMessageLog,const TMap<FProperty *,class UAnimGraphNode_Base * > & InAllocatedNodePropertiesToNodes)
```

AST · строки 25–36

```
32 Инициализирует — : DefaultAnimInstance(InDefaultAnimInstance) , NewAnimBlueprintClass(InNewAnimBlueprintClass) , MessageLog(InMessageLog) , AllocatedNodePropertiesToNodes(InAllocatedNodePropertiesToNodes)
36 Пустое тело функции.
```

<a id="sym-999415"></a>

## UAnimBlueprintPostCompileValidation::DoPostCompileValidation

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 46 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::DoPostCompileValidation(FAnimBPCompileValidationParams & InParams) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997233)

<a id="sym-999416"></a>

## UAnimBlueprintPostCompileValidation::PCV_PreloadObject

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 49 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_PreloadObject(const UObject * const ReferencedObject)
```

[Разбор связанной реализации](symbols-0998.md#sym-997234)

<a id="sym-999417"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 51 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences(TArray<const UAnimSequence * > & OutAnimSequences,const UAnimSequenceBase * const InAnimSequenceBase)
```

[Разбор связанной реализации](symbols-0998.md#sym-997238)

<a id="sym-999418"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 52 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences(TArray<const UAnimSequence * > & OutAnimSequences,const class UBlendSpace * const InBlendSpace)
```

[Разбор связанной реализации](symbols-0998.md#sym-997239)

<a id="sym-999419"></a>

## UAnimBlueprintPostCompileValidation::FPCV_GatherParams::FPCV_GatherParams

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 62 · function

```
UAnimBlueprintPostCompileValidation::FPCV_GatherParams::FPCV_GatherParams(bool InbFilterBySyncGroup=false,int32 InSyncGroupIndex=INDEX_NONE,bool InbFilterByLoopingCondition=false,bool InbLoopingCondition=false)
```

AST · строки 62–73

```
69 Инициализирует — : bFilterBySyncGroup(InbFilterBySyncGroup) , SyncGroupName(NAME_None) , bFilterByLoopingCondition(InbFilterByLoopingCondition) , bLoopingCondition(InbLoopingCondition)
73 Пустое тело функции.
```

<a id="sym-999420"></a>

## UAnimBlueprintPostCompileValidation::FPCV_GatherParams::FPCV_GatherParams

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 75 · function

```
UAnimBlueprintPostCompileValidation::FPCV_GatherParams::FPCV_GatherParams(bool InbFilterBySyncGroup=false,FName InSyncGroupName=NAME_None,bool InbFilterByLoopingCondition=false,bool InbLoopingCondition=false)
```

AST · строки 75–86

```
82 Инициализирует — : bFilterBySyncGroup(InbFilterBySyncGroup) , SyncGroupName(InSyncGroupName) , bFilterByLoopingCondition(InbFilterByLoopingCondition) , bLoopingCondition(InbLoopingCondition)
86 Пустое тело функции.
```

<a id="sym-999421"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromGraph

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 89 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromGraph(TArray<const UAnimSequence * > & OutAnimSequences,FAnimBPCompileValidationParams & PCV_Params,const FPCV_GatherParams & GatherParams)
```

[Разбор связанной реализации](symbols-0998.md#sym-997240)

<a id="sym-999422"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherBlendSpacesFromGraph

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 90 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherBlendSpacesFromGraph(TArray<const class UBlendSpace * > & OutBlendSpaces,FAnimBPCompileValidationParams & PCV_Params)
```

[Разбор связанной реализации](symbols-0998.md#sym-997241)

<a id="sym-999423"></a>

## UAnimBlueprintPostCompileValidation::FPCV_ReferencedAnimSequence::FPCV_ReferencedAnimSequence

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 97 · function

```
UAnimBlueprintPostCompileValidation::FPCV_ReferencedAnimSequence::FPCV_ReferencedAnimSequence(const UAnimSequence * InAnimSequence,const UObject * InReferencer)
```

AST · строки 97–104

```
102 Инициализирует — : AnimSequence(InAnimSequence) , Referencer(InReferencer)
104 Пустое тело функции.
```

<a id="sym-999424"></a>

## UAnimBlueprintPostCompileValidation::FPCV_PropertyAndValue::FPCV_PropertyAndValue

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 112 · function

```
UAnimBlueprintPostCompileValidation::FPCV_PropertyAndValue::FPCV_PropertyAndValue(const FProperty * InProperty,const void * InValue)
```

AST · строки 112–119

```
117 Инициализирует — : Property(InProperty) , Value(InValue)
119 Пустое тело функции.
```

<a id="sym-999425"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAllReferencedAnimSequences

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 122 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherAllReferencedAnimSequences(TArray<FPCV_ReferencedAnimSequence> & OutRefAnimSequences,FAnimBPCompileValidationParams & PCV_Params)
```

[Разбор связанной реализации](symbols-0998.md#sym-997235)

<a id="sym-999426"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromStruct

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 123 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromStruct(TArray<FPCV_ReferencedAnimSequence> & OutRefAnimSequences,FAnimBPCompileValidationParams & PCV_Params,const UStruct * InStruct,const void * InData,TArray<FPCV_PropertyAndValue> InPropertyCallChain)
```

[Разбор связанной реализации](symbols-0998.md#sym-997236)

<a id="sym-999427"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromProperty

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 124 · prototype

```
UE_API void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromProperty(TArray<FPCV_ReferencedAnimSequence> & OutRefAnimSequences,FAnimBPCompileValidationParams & PCV_Params,const FProperty * InProperty,const void * InData,TArray<FPCV_PropertyAndValue> InPropertyCallChain)
```

[Разбор связанной реализации](symbols-0998.md#sym-997237)

<a id="sym-999428"></a>

## UAnimBlueprintPostCompileValidation::NeedsLoadForClient

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 127 · function

```
bool UAnimBlueprintPostCompileValidation::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-999429"></a>

## UAnimBlueprintPostCompileValidation::NeedsLoadForServer

Source/Editor/AnimGraph/Public/AnimBlueprintPostCompileValidation.h, строка 128 · function

```
bool UAnimBlueprintPostCompileValidation::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-999430"></a>

## FAnimGraphAttributeDesc::FAnimGraphAttributeDesc

Source/Editor/AnimGraph/Public/AnimGraphAttributes.h, строка 52 · prototype

```
FAnimGraphAttributeDesc::FAnimGraphAttributeDesc()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-999431"></a>

## FAnimGraphAttributeDesc::FAnimGraphAttributeDesc

Source/Editor/AnimGraph/Public/AnimGraphAttributes.h, строка 54 · function

```
FAnimGraphAttributeDesc::FAnimGraphAttributeDesc(FName InName,EAnimGraphAttributeBlend InBlend,FSlateBrush InIcon=FSlateBrush (),FText InDisplayName=FText (),FText InToolTipText=FText (),FSlateColor InColor=FSlateColor::UseSubduedForeground (),EAnimGraphAttributesDisplayMode InDisplayMode=EAnimGraphAttributesDisplayMode::Automatic,int32 InSortOrder=INDEX_NONE)
```

AST · строки 54–64

```
55 Инициализирует — : Name(InName) , Icon(InIcon) , DisplayName(InDisplayName.IsEmpty() ? FText::FromName(InName) : InDisplayName) , ToolTipText(InToolTipText.IsEmpty() ? FText::FromName(InName) : InToolTipText) , Color(InColor) , DisplayMode(InDisplayMode) , Blend(InBlend) , SortOrder(InSortOrder)
63 Пустое тело функции.
```

<a id="sym-999432"></a>

## UAnimGraphAttributes::Register

Source/Editor/AnimGraph/Public/AnimGraphAttributes.h, строка 101 · prototype

```
UE_API void UAnimGraphAttributes::Register(const FAnimGraphAttributeDesc & InDesc)
```

[Разбор связанной реализации](symbols-0998.md#sym-997247)

Комментарий исходника

```
Register an anim graph attribute
```

<a id="sym-999433"></a>

## UAnimGraphAttributes::FindAttributeDesc

Source/Editor/AnimGraph/Public/AnimGraphAttributes.h, строка 106 · prototype

```
UE_API const FAnimGraphAttributeDesc * UAnimGraphAttributes::FindAttributeDesc(FName InName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997248)

Комментарий исходника

```
Get a previously registered attribute desc
@param	InName	The name of a previously registered attribute
@return nullptr if no desc is registered with the specified name
```

<a id="sym-999434"></a>

## UAnimGraphAttributes::ForEachAttribute

Source/Editor/AnimGraph/Public/AnimGraphAttributes.h, строка 110 · prototype

```
UE_API void UAnimGraphAttributes::ForEachAttribute(TFunctionRef<void (const FAnimGraphAttributeDesc &)> InFunction) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997249)

Комментарий исходника

```
Iterate over all attributes that are registered
@param	InFunction	FUnction receiving the various attribute descriptors
```

<a id="sym-999435"></a>

## UAnimGraphAttributes::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphAttributes.h, строка 114 · prototype

```
UE_API void UAnimGraphAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997250)

Комментарий исходника

```
UObject interface
```

<a id="sym-999436"></a>

## FAnimGraphCommands::FAnimGraphCommands

Source/Editor/AnimGraph/Public/AnimGraphCommands.h, строка 22 · function

```
FAnimGraphCommands::FAnimGraphCommands()
```

AST · строки 22–25

```
23 Инициализирует — : TCommands<FAnimGraphCommands>(TEXT("AnimGraph"), NSLOCTEXT("Contexts", "AnimGraphCommands", "Anim Graph Commands"), NAME_None, FAppStyle::GetAppStyleSetName())
24 Пустое тело функции.
```

<a id="sym-999437"></a>

## FAnimGraphCommands::RegisterCommands

Source/Editor/AnimGraph/Public/AnimGraphCommands.h, строка 27 · prototype

```
void FAnimGraphCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-999438"></a>

## FAnimGraphNodeAlphaOptions::HandleCustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNodeAlphaOptions.h, строка 43 · function

```
void FAnimGraphNodeAlphaOptions::HandleCustomizePinData(const AnimNodeType & InAnimNode,UEdGraphPin * InPin)
```

AST · строки 43–69

```
45 Если (InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, Alpha))
47   Записывает в InPin->bHidden значение (InAnimNode.AlphaInputType != EAnimAlphaInputType::Float)
49   Если (!InPin->bHidden)
51     Записывает в InPin->PinFriendlyName значение InAnimNode.AlphaScaleBias.GetFriendlyName(InAnimNode.AlphaScaleBiasClamp.GetFriendlyName(InPin->PinFriendlyName))
55 Если (InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, bAlphaBoolEnabled))
57   Записывает в InPin->bHidden значение (InAnimNode.AlphaInputType != EAnimAlphaInputType::Bool)
60 Если (InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, AlphaCurveName))
62   Записывает в InPin->bHidden значение (InAnimNode.AlphaInputType != EAnimAlphaInputType::Curve)
64   Если (!InPin->bHidden)
66     Записывает в InPin->PinFriendlyName значение InAnimNode.AlphaScaleBiasClamp.GetFriendlyName(InPin->PinFriendlyName)
```

<a id="sym-999439"></a>

## FAnimGraphNodeAlphaOptions::HandlePostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNodeAlphaOptions.h, строка 73 · function

```
void FAnimGraphNodeAlphaOptions::HandlePostEditChangeProperty(const AnimNodeType & InAnimNode,UAnimGraphNode_Base * InNode,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 73–133

```
75 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
78 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, AlphaScaleBias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
91   Вызывает InNode->ReconstructNode()
94 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, AlphaInputType))
96   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AnimGraphNodeAlphaOptions", "ChangeAlphaInputType", "Change Alpha Input Type"));
97   Вызывает InNode->Modify()
100   Цикл — for (int32 PinIndex = 0; PinIndex < InNode->Pins.Num(); ++PinIndex)
102     Объявляет — UEdGraphPin* Pin = InNode->Pins[PinIndex];
103     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, Alpha))
105       Если (InAnimNode.AlphaInputType != EAnimAlphaInputType::Float)
107         Вызывает Pin->BreakAllPinLinks()
108         Вызывает InNode->RemoveBindings(Pin->PinName)
111     Иначе
111       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, bAlphaBoolEnabled))
113         Если (InAnimNode.AlphaInputType != EAnimAlphaInputType::Bool)
115           Вызывает Pin->BreakAllPinLinks()
116           Вызывает InNode->RemoveBindings(Pin->PinName)
119       Иначе
119         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(AnimNodeType, AlphaCurveName))
121           Если (InAnimNode.AlphaInputType != EAnimAlphaInputType::Curve)
123             Вызывает Pin->BreakAllPinLinks()
124             Вызывает InNode->RemoveBindings(Pin->PinName)
129   Вызывает InNode->ReconstructNode()
131   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(InNode->GetBlueprint())
```

<a id="sym-999440"></a>

## FAnimGraphNodeAlphaOptions::HandleCustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNodeAlphaOptions.h, строка 137 · function

```
void FAnimGraphNodeAlphaOptions::HandleCustomizeDetails(const AnimNodeType & InAnimNode,TSharedRef<IPropertyHandle> InNodeHandle,IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 137–161

```
139 Если (InAnimNode.AlphaInputType != EAnimAlphaInputType::Bool)
141   Вызывает InDetailBuilder.HideProperty(InNodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(AnimNodeType, bAlphaBoolEnabled)))
142   Вызывает InDetailBuilder.HideProperty(InNodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(AnimNodeType, AlphaBoolBlend)))
145 Если (InAnimNode.AlphaInputType != EAnimAlphaInputType::Float)
147   Вызывает InDetailBuilder.HideProperty(InNodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(AnimNodeType, Alpha)))
148   Вызывает InDetailBuilder.HideProperty(InNodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(AnimNodeType, AlphaScaleBias)))
151 Если (InAnimNode.AlphaInputType != EAnimAlphaInputType::Curve)
153   Вызывает InDetailBuilder.HideProperty(InNodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(AnimNodeType, AlphaCurveName)))
156 Если ((InAnimNode.AlphaInputType != EAnimAlphaInputType::Float) && (InAnimNode.AlphaInputType != EAnimAlphaInputType::Curve))
159   Вызывает InDetailBuilder.HideProperty(InNodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(AnimNodeType, AlphaScaleBiasClamp)))
```

<a id="sym-999441"></a>

## IAnimGraphNodeCustomizationInterface::GetTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNodeCustomizationInterface.h, строка 24 · prototype

```
FLinearColor IAnimGraphNodeCustomizationInterface::GetTitleColor() const
```

Явное объявление · строки 24–24

```
24 Событие IAnimGraphNodeCustomizationInterface::GetTitleColor допускает переопределение в Blueprint. Нативная точка реализации — GetTitleColor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1000.md#sym-999442)

<a id="sym-999442"></a>

## IAnimGraphNodeCustomizationInterface::GetTitleColor_Implementation

Source/Editor/AnimGraph/Public/AnimGraphNodeCustomizationInterface.h, строка 25 · function

```
FLinearColor IAnimGraphNodeCustomizationInterface::GetTitleColor_Implementation() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.2f, 0.8f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FLinearColor(0.2f, 0.2f, 0.8f)
```

<a id="sym-999443"></a>

## UAnimGraphNode_AimOffsetLookAt::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 24 · prototype

```
FText UAnimGraphNode_AimOffsetLookAt::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997345)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999444"></a>

## UAnimGraphNode_AimOffsetLookAt::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 25 · prototype

```
FText UAnimGraphNode_AimOffsetLookAt::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997346)

<a id="sym-999445"></a>

## UAnimGraphNode_AimOffsetLookAt::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 29 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997352)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999446"></a>

## UAnimGraphNode_AimOffsetLookAt::GetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 30 · function

```
UAnimationAsset * UAnimGraphNode_AimOffsetLookAt::GetAnimationAsset() const
```

Возвращает результат Node.GetBlendSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Node.GetBlendSpace()
```

<a id="sym-999447"></a>

## UAnimGraphNode_AimOffsetLookAt::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 31 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997354)

<a id="sym-999448"></a>

## UAnimGraphNode_AimOffsetLookAt::ReplaceReferredAnimations

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 32 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

[Разбор связанной реализации](symbols-0998.md#sym-997355)

<a id="sym-999449"></a>

## UAnimGraphNode_AimOffsetLookAt::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 33 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997356)

<a id="sym-999450"></a>

## UAnimGraphNode_AimOffsetLookAt::GetNodeContextMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 37 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997353)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999451"></a>

## UAnimGraphNode_AimOffsetLookAt::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 38 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997347)

<a id="sym-999452"></a>

## UAnimGraphNode_AimOffsetLookAt::GetSignature

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 39 · prototype

```
FBlueprintNodeSignature UAnimGraphNode_AimOffsetLookAt::GetSignature() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997350)

<a id="sym-999453"></a>

## UAnimGraphNode_AimOffsetLookAt::SetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AimOffsetLookAt.h, строка 43 · prototype

```
void UAnimGraphNode_AimOffsetLookAt::SetAnimationAsset(UAnimationAsset * Asset)
```

[Разбор связанной реализации](symbols-0998.md#sym-997351)

Комментарий исходника

```
UAnimGraphNode_AssetPlayerBase interface
```

<a id="sym-999454"></a>

## UAnimGraphNode_AnimDynamics::PostLoad

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 67 · prototype

```
void UAnimGraphNode_AnimDynamics::PostLoad()
```

[Разбор связанной реализации](symbols-0998.md#sym-997368)

<a id="sym-999455"></a>

## UAnimGraphNode_AnimDynamics::ResetButtonClicked

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 69 · prototype

```
FReply UAnimGraphNode_AnimDynamics::ResetButtonClicked(IDetailLayoutBuilder * DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997371)

<a id="sym-999456"></a>

## UAnimGraphNode_AnimDynamics::ResetSim

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 70 · prototype

```
void UAnimGraphNode_AnimDynamics::ResetSim()
```

[Разбор связанной реализации](symbols-0998.md#sym-997369)

<a id="sym-999457"></a>

## UAnimGraphNode_AnimDynamics::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 73 · prototype

```
void UAnimGraphNode_AnimDynamics::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997372)

Комментарий исходника

```
UObject
```

<a id="sym-999458"></a>

## UAnimGraphNode_AnimDynamics::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 76 · prototype

```
FText UAnimGraphNode_AnimDynamics::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997365)

Комментарий исходника

```
UEdGraphNode_Base
```

<a id="sym-999459"></a>

## UAnimGraphNode_AnimDynamics::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 77 · prototype

```
FText UAnimGraphNode_AnimDynamics::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997357)

<a id="sym-999460"></a>

## UAnimGraphNode_AnimDynamics::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 78 · prototype

```
FString UAnimGraphNode_AnimDynamics::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997358)

<a id="sym-999461"></a>

## UAnimGraphNode_AnimDynamics::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 81 · prototype

```
void UAnimGraphNode_AnimDynamics::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997362)

Комментарий исходника

```
UAnimGraphNode_Base
```

<a id="sym-999462"></a>

## UAnimGraphNode_AnimDynamics::GetEditorMode

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 82 · prototype

```
FEditorModeID UAnimGraphNode_AnimDynamics::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997364)

<a id="sym-999463"></a>

## UAnimGraphNode_AnimDynamics::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 83 · prototype

```
void UAnimGraphNode_AnimDynamics::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997361)

<a id="sym-999464"></a>

## UAnimGraphNode_AnimDynamics::GetOnScreenDebugInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 86 · prototype

```
void UAnimGraphNode_AnimDynamics::GetOnScreenDebugInfo(TArray<FText> & DebugInfo,FAnimNode_Base * RuntimeAnimNode,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997359)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase
```

<a id="sym-999465"></a>

## UAnimGraphNode_AnimDynamics::GetPreviewDynamicsNode

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 88 · prototype

```
FAnimNode_AnimDynamics * UAnimGraphNode_AnimDynamics::GetPreviewDynamicsNode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997370)

<a id="sym-999466"></a>

## UAnimGraphNode_AnimDynamics::IsPreviewLiveActive

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 89 · function

```
bool UAnimGraphNode_AnimDynamics::IsPreviewLiveActive() const
```

AST · строки 89–89

```
89 Возвращает bPreviewLive
```

<a id="sym-999467"></a>

## UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 92 · prototype

```
void UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

[Разбор связанной реализации](symbols-0998.md#sym-997373)

Комментарий исходника

```
UI callbacks for customising the physics bodies array in the details panel.
```

<a id="sym-999468"></a>

## UAnimGraphNode_AnimDynamics::BodyDefinitionUINameString

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 93 · prototype

```
FText UAnimGraphNode_AnimDynamics::BodyDefinitionUINameString(const uint32 BodyIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997376)

<a id="sym-999469"></a>

## UAnimGraphNode_AnimDynamics::UpdatePreviewDynamicsNode

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 95 · prototype

```
void UAnimGraphNode_AnimDynamics::UpdatePreviewDynamicsNode(const int32 PhysicsBodyIndex)
```

[Разбор связанной реализации](symbols-0998.md#sym-997363)

<a id="sym-999470"></a>

## UAnimGraphNode_AnimDynamics::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 99 · prototype

```
FText UAnimGraphNode_AnimDynamics::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997360)

<a id="sym-999471"></a>

## UAnimGraphNode_AnimDynamics::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 101 · prototype

```
void UAnimGraphNode_AnimDynamics::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997367)

<a id="sym-999472"></a>

## UAnimGraphNode_AnimDynamics::DrawLinearLimits

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 103 · prototype

```
void UAnimGraphNode_AnimDynamics::DrawLinearLimits(FPrimitiveDrawInterface * PDI,FTransform ShapeTransform,const FAnimNode_AnimDynamics & NodeToVisualise) const
```

Реализация для этой записи пока не установлена.

<a id="sym-999473"></a>

## UAnimGraphNode_AnimDynamics::DrawAngularLimits

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 104 · prototype

```
void UAnimGraphNode_AnimDynamics::DrawAngularLimits(FPrimitiveDrawInterface * PDI,FTransform JointTransform,const FAnimNode_AnimDynamics & NodeToVisualize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-999474"></a>

## UAnimGraphNode_AnimDynamics::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 107 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_AnimDynamics::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 107–107

```
107 Возвращает &Node
```

<a id="sym-999475"></a>

## UAnimGraphNode_AnimDynamics::GetSkeleton

Source/Editor/AnimGraph/Public/AnimGraphNode_AnimDynamics.h, строка 110 · prototype

```
USkeleton * UAnimGraphNode_AnimDynamics::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997366)

<a id="sym-999476"></a>

## UAnimGraphNode_ApplyAdditive::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 20 · prototype

```
void UAnimGraphNode_ApplyAdditive::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997379)

Комментарий исходника

```
UObject interface
```

<a id="sym-999477"></a>

## UAnimGraphNode_ApplyAdditive::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 24 · prototype

```
FText UAnimGraphNode_ApplyAdditive::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997380)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999478"></a>

## UAnimGraphNode_ApplyAdditive::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 25 · prototype

```
FText UAnimGraphNode_ApplyAdditive::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997381)

<a id="sym-999479"></a>

## UAnimGraphNode_ApplyAdditive::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 26 · prototype

```
FLinearColor UAnimGraphNode_ApplyAdditive::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997378)

<a id="sym-999480"></a>

## UAnimGraphNode_ApplyAdditive::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 27 · prototype

```
void UAnimGraphNode_ApplyAdditive::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997383)

<a id="sym-999481"></a>

## UAnimGraphNode_ApplyAdditive::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 31 · prototype

```
void UAnimGraphNode_ApplyAdditive::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997382)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999482"></a>

## UAnimGraphNode_ApplyAdditive::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 32 · prototype

```
void UAnimGraphNode_ApplyAdditive::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997384)

<a id="sym-999483"></a>

## UAnimGraphNode_ApplyAdditive::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 33 · prototype

```
FString UAnimGraphNode_ApplyAdditive::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997385)

<a id="sym-999484"></a>

## UAnimGraphNode_ApplyAdditive::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyAdditive.h, строка 34 · prototype

```
void UAnimGraphNode_ApplyAdditive::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997386)

<a id="sym-999485"></a>

## UAnimGraphNode_ApplyLimits::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 21 · prototype

```
void UAnimGraphNode_ApplyLimits::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997393)

Комментарий исходника

```
UObject interface
```

<a id="sym-999486"></a>

## UAnimGraphNode_ApplyLimits::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 24 · prototype

```
FText UAnimGraphNode_ApplyLimits::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997390)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999487"></a>

## UAnimGraphNode_ApplyLimits::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 25 · prototype

```
FText UAnimGraphNode_ApplyLimits::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997389)

<a id="sym-999488"></a>

## UAnimGraphNode_ApplyLimits::DrawAngularLimits

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 30 · prototype

```
void UAnimGraphNode_ApplyLimits::DrawAngularLimits(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp,const FAnimNode_ApplyLimits & NodeToVisualize) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997392)

<a id="sym-999489"></a>

## UAnimGraphNode_ApplyLimits::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 33 · prototype

```
FText UAnimGraphNode_ApplyLimits::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997388)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999490"></a>

## UAnimGraphNode_ApplyLimits::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 34 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_ApplyLimits::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 34–34

```
34 Возвращает &Node
```

<a id="sym-999491"></a>

## UAnimGraphNode_ApplyLimits::Draw

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyLimits.h, строка 35 · prototype

```
void UAnimGraphNode_ApplyLimits::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997391)

<a id="sym-999492"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 20 · prototype

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997396)

Комментарий исходника

```
UObject interface
```

<a id="sym-999493"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 24 · prototype

```
FText UAnimGraphNode_ApplyMeshSpaceAdditive::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997397)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999494"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 25 · prototype

```
FText UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997398)

<a id="sym-999495"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 26 · prototype

```
FLinearColor UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997395)

<a id="sym-999496"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 27 · prototype

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997401)

<a id="sym-999497"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 31 · prototype

```
FString UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997402)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999498"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 32 · prototype

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997399)

<a id="sym-999499"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 33 · prototype

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997400)

<a id="sym-999500"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_ApplyMeshSpaceAdditive.h, строка 34 · prototype

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997403)

<a id="sym-999501"></a>

## GetNodeClassForAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 15 · prototype

```
UClass * GetNodeClassForAsset(const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0998.md#sym-997414)

Комментарий исходника

```
Get the default anim node class for playing a particular asset
```

<a id="sym-999502"></a>

## SupportNodeClassForAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 18 · prototype

```
bool SupportNodeClassForAsset(const UClass * AssetClass,UClass * NodeClass)
```

[Разбор связанной реализации](symbols-0998.md#sym-997415)

Комментарий исходника

```
See if a particular anim NodeClass can play a particular anim AssetClass
```

<a id="sym-999503"></a>

## UAnimGraphNode_AssetPlayerBase::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 31 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997404)

Комментарий исходника

```
UObject interface
```

<a id="sym-999504"></a>

## UAnimGraphNode_AssetPlayerBase::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 32 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997405)

<a id="sym-999505"></a>

## UAnimGraphNode_AssetPlayerBase::PinConnectionListChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 35 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997406)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999506"></a>

## UAnimGraphNode_AssetPlayerBase::PinDefaultValueChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 36 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997407)

<a id="sym-999507"></a>

## UAnimGraphNode_AssetPlayerBase::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 37 · prototype

```
UE_API FText UAnimGraphNode_AssetPlayerBase::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997408)

<a id="sym-999508"></a>

## UAnimGraphNode_AssetPlayerBase::IsActionFilteredOut

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 40 · prototype

```
UE_API bool UAnimGraphNode_AssetPlayerBase::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-0998.md#sym-997422)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999509"></a>

## UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 43 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997409)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999510"></a>

## UAnimGraphNode_AssetPlayerBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 44 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997413)

<a id="sym-999511"></a>

## UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 45 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997412)

<a id="sym-999512"></a>

## UAnimGraphNode_AssetPlayerBase::SetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 46 · function

```
void UAnimGraphNode_AssetPlayerBase::SetAnimationAsset(UAnimationAsset * Asset)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает check(false)
```

<a id="sym-999513"></a>

## UAnimGraphNode_AssetPlayerBase::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 49 · function

```
void UAnimGraphNode_AssetPlayerBase::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-999514"></a>

## UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 52 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper(FBlueprintActionDatabaseRegistrar & InActionRegistrar,TSubclassOf<UAnimGraphNode_Base> InNodeClass,const TArray<TSubclassOf<UObject>> & InAssetTypes,const TArray<TSubclassOf<UObject>> & InExcludedAssetTypes,const TFunctionRef<FText (const FAssetData &,UClass *)> & InMenuNameFunction,const TFunctionRef<FText (const FAssetData &,UClass *)> & InMenuTooltipFunction,const TFunction<void (UEdGraphNode *,bool,const FAssetData)> & InSetupNewNodeFromAssetFunction,const TFunction<void (UEdGraphNode *,bool,TSubclassOf<UObject>)> & InSetupNewNodeFromClassFunction={},const TFunction<FText (const FAssetData &)> & InMenuCategoryFunction=nullptr)
```

[Разбор связанной реализации](symbols-0998.md#sym-997417)

Комментарий исходника

```
Helper function to gather menu actions from specific asset types supported by this node
```

<a id="sym-999515"></a>

## UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilationHelper

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 64 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilationHelper(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog,UAnimationAsset * InAsset,TSubclassOf<UAnimationAsset> InAssetType,UEdGraphPin * InExposedPin,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997426)

Комментарий исходника

```
Helper function to validate player nodes
```

<a id="sym-999516"></a>

## UAnimGraphNode_AssetPlayerBase::PreloadRequiredAssetsHelper

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 67 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::PreloadRequiredAssetsHelper(UAnimationAsset * InAsset,UEdGraphPin * InExposedPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997427)

Комментарий исходника

```
Helper function to preload required assets (including those referenced on pins)
```

<a id="sym-999517"></a>

## UAnimGraphNode_AssetPlayerBase::GetNodeTitleHelper

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 71 · prototype

```
UE_API FText UAnimGraphNode_AssetPlayerBase::GetNodeTitleHelper(ENodeTitleType::Type InTitleType,UEdGraphPin * InAssetPin,const FText & InAssetDesc,const TFunction<FText (UAnimationAsset *)> InPostFixFunctionRef=nullptr) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997423)

Комментарий исходника

```
Helper functions to build a title for an asset player node
```

<a id="sym-999518"></a>

## UAnimGraphNode_AssetPlayerBase::GetNodeTitleForAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 72 · prototype

```
UE_API FText UAnimGraphNode_AssetPlayerBase::GetNodeTitleForAsset(ENodeTitleType::Type InTitleType,UAnimationAsset * InAsset,const FText & InAssetDesc,const TFunction<FText (UAnimationAsset *)> InPostFixFunctionRef=nullptr) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997424)

<a id="sym-999519"></a>

## UAnimGraphNode_AssetPlayerBase::AddSyncGroupToNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 73 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::AddSyncGroupToNodeTitle(ENodeTitleType::Type InTitleType,FText & InOutTitle) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997425)

<a id="sym-999520"></a>

## UAnimGraphNode_AssetPlayerBase::SetupNewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_AssetPlayerBase.h, строка 76 · prototype

```
UE_API void UAnimGraphNode_AssetPlayerBase::SetupNewNode(UEdGraphNode * InNewNode,bool bInIsTemplateNode,const FAssetData InAssetData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997416)

Комментарий исходника

```
Default setup function that can be used with GetMenuActionsHalper
```

<a id="sym-999521"></a>

## FPoseLinkMappingRecord::MakeFromArrayEntry

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 41 · function

```
FPoseLinkMappingRecord FPoseLinkMappingRecord::MakeFromArrayEntry(UAnimGraphNode_Base * LinkingNode,UAnimGraphNode_Base * LinkedNode,FArrayProperty * ArrayProperty,int32 ArrayIndex)
```

AST · строки 41–52

```
43 Вызывает checkSlow(CastFieldChecked<FStructProperty>(ArrayProperty->Inner)->Struct->IsChildOf(FPoseLinkBase::StaticStruct()))
45 Объявляет — FPoseLinkMappingRecord Result;
46 Записывает в Result.LinkingNode значение LinkingNode
47 Записывает в Result.LinkedNode значение LinkedNode
48 Записывает в Result.ChildProperty значение ArrayProperty
49 Записывает в Result.ChildPropertyIndex значение ArrayIndex
51 Возвращает Result
```

<a id="sym-999522"></a>

## FPoseLinkMappingRecord::MakeFromMember

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 54 · function

```
FPoseLinkMappingRecord FPoseLinkMappingRecord::MakeFromMember(UAnimGraphNode_Base * LinkingNode,UAnimGraphNode_Base * LinkedNode,FStructProperty * MemberProperty)
```

AST · строки 54–65

```
56 Вызывает checkSlow(MemberProperty->Struct->IsChildOf(FPoseLinkBase::StaticStruct()))
58 Объявляет — FPoseLinkMappingRecord Result;
59 Записывает в Result.LinkingNode значение LinkingNode
60 Записывает в Result.LinkedNode значение LinkedNode
61 Записывает в Result.ChildProperty значение MemberProperty
62 Записывает в Result.ChildPropertyIndex значение INDEX_NONE
64 Возвращает Result
```

<a id="sym-999523"></a>

## FPoseLinkMappingRecord::MakeInvalid

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 67 · function

```
FPoseLinkMappingRecord FPoseLinkMappingRecord::MakeInvalid()
```

AST · строки 67–71

```
69 Объявляет — FPoseLinkMappingRecord Result;
70 Возвращает Result
```

<a id="sym-999524"></a>

## FPoseLinkMappingRecord::IsValid

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 73 · function

```
bool FPoseLinkMappingRecord::IsValid() const
```

Результат определяет оператор != для левого операнда LinkedNode и правого операнда nullptr.

AST · строки 73–76

```
75 Возвращает LinkedNode != nullptr
```

<a id="sym-999525"></a>

## FPoseLinkMappingRecord::GetLinkedNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 78 · function

```
UAnimGraphNode_Base * FPoseLinkMappingRecord::GetLinkedNode() const
```

AST · строки 78–81

```
80 Возвращает LinkedNode
```

<a id="sym-999526"></a>

## FPoseLinkMappingRecord::GetLinkingNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 83 · function

```
UAnimGraphNode_Base * FPoseLinkMappingRecord::GetLinkingNode() const
```

AST · строки 83–86

```
85 Возвращает LinkingNode
```

<a id="sym-999527"></a>

## FPoseLinkMappingRecord::PatchLinkIndex

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 88 · prototype

```
void FPoseLinkMappingRecord::PatchLinkIndex(uint8 * DestinationPtr,int32 LinkID,int32 SourceLinkID) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998195)

<a id="sym-999528"></a>

## FPoseLinkMappingRecord::FPoseLinkMappingRecord

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 90 · function

```
FPoseLinkMappingRecord::FPoseLinkMappingRecord()
```

AST · строки 90–96

```
91 Инициализирует — : LinkedNode(nullptr) , LinkingNode(nullptr) , ChildProperty(nullptr) , ChildPropertyIndex(INDEX_NONE)
95 Пустое тело функции.
```

<a id="sym-999529"></a>

## FAnimGraphNodePropertyBinding::FAnimGraphNodePropertyBinding

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 142 · prototype

```
FAnimGraphNodePropertyBinding::FAnimGraphNodePropertyBinding()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-999530"></a>

## UAnimGraphNode_Base::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 241 · prototype

```
UE_API void UAnimGraphNode_Base::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997432)

Комментарий исходника

```
UObject interface
```

<a id="sym-999531"></a>

## UAnimGraphNode_Base::PreEditChange

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 242 · prototype

```
UE_API void UAnimGraphNode_Base::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0998.md#sym-997430)

<a id="sym-999532"></a>

## UAnimGraphNode_Base::PostEditUndo

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 243 · prototype

```
UE_API void UAnimGraphNode_Base::PostEditUndo()
```

[Разбор связанной реализации](symbols-0998.md#sym-997431)

<a id="sym-999533"></a>

## UAnimGraphNode_Base::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 244 · prototype

```
UE_API void UAnimGraphNode_Base::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997434)

<a id="sym-999534"></a>

## UAnimGraphNode_Base::AllocateDefaultPins

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 248 · prototype

```
UE_API void UAnimGraphNode_Base::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0998.md#sym-997446)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999535"></a>

## UAnimGraphNode_Base::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 249 · prototype

```
UE_API FLinearColor UAnimGraphNode_Base::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997451)

<a id="sym-999536"></a>

## UAnimGraphNode_Base::GetDocumentationLink

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 250 · prototype

```
UE_API FString UAnimGraphNode_Base::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997464)

<a id="sym-999537"></a>

## UAnimGraphNode_Base::GetPinHoverText

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 251 · prototype

```
UE_API void UAnimGraphNode_Base::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997465)

<a id="sym-999538"></a>

## UAnimGraphNode_Base::ShowPaletteIconOnNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 252 · function

```
bool UAnimGraphNode_Base::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–252

```
252 Возвращает false
```

<a id="sym-999539"></a>

## UAnimGraphNode_Base::PinDefaultValueChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 253 · prototype

```
UE_API void UAnimGraphNode_Base::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997475)

<a id="sym-999540"></a>

## UAnimGraphNode_Base::GetPinMetaData

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 254 · prototype

```
UE_API FString UAnimGraphNode_Base::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-0998.md#sym-997476)

<a id="sym-999541"></a>

## UAnimGraphNode_Base::AddSearchMetaDataInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 255 · prototype

```
UE_API void UAnimGraphNode_Base::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997477)

<a id="sym-999542"></a>

## UAnimGraphNode_Base::AddPinSearchMetaDataInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 256 · prototype

```
UE_API void UAnimGraphNode_Base::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997479)

<a id="sym-999543"></a>

## UAnimGraphNode_Base::PinConnectionListChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 257 · prototype

```
UE_API void UAnimGraphNode_Base::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997494)

<a id="sym-999544"></a>

## UAnimGraphNode_Base::AutowireNewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 258 · prototype

```
UE_API void UAnimGraphNode_Base::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997495)

<a id="sym-999545"></a>

## UAnimGraphNode_Base::PostPlacedNewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 259 · prototype

```
UE_API void UAnimGraphNode_Base::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997436)

<a id="sym-999546"></a>

## UAnimGraphNode_Base::PostPasteNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 260 · prototype

```
UE_API void UAnimGraphNode_Base::PostPasteNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997437)

<a id="sym-999547"></a>

## UAnimGraphNode_Base::DestroyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 261 · prototype

```
UE_API void UAnimGraphNode_Base::DestroyNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997438)

<a id="sym-999548"></a>

## UAnimGraphNode_Base::ReconstructNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 265 · prototype

```
UE_API void UAnimGraphNode_Base::ReconstructNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997447)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999549"></a>

## UAnimGraphNode_Base::NodeCausesStructuralBlueprintChange

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 266 · function

```
bool UAnimGraphNode_Base::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 266–266

```
266 Возвращает true
```

<a id="sym-999550"></a>

## UAnimGraphNode_Base::ShouldShowNodeProperties

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 267 · function

```
bool UAnimGraphNode_Base::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-999551"></a>

## UAnimGraphNode_Base::CanPlaceBreakpoints

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 268 · function

```
bool UAnimGraphNode_Base::CanPlaceBreakpoints() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-999552"></a>

## UAnimGraphNode_Base::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 269 · prototype

```
UE_API void UAnimGraphNode_Base::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997448)

<a id="sym-999553"></a>

## UAnimGraphNode_Base::CanCreateUnderSpecifiedSchema

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 270 · prototype

```
UE_API bool UAnimGraphNode_Base::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997463)

<a id="sym-999554"></a>

## UAnimGraphNode_Base::GetNodeAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 271 · prototype

```
UE_API void UAnimGraphNode_Base::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997456)

<a id="sym-999555"></a>

## UAnimGraphNode_Base::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 272 · prototype

```
UE_API void UAnimGraphNode_Base::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997457)

<a id="sym-999556"></a>

## UAnimGraphNode_Base::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 273 · prototype

```
UE_API FText UAnimGraphNode_Base::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997458)

<a id="sym-999557"></a>

## UAnimGraphNode_Base::ExpandNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 274 · prototype

```
UE_API void UAnimGraphNode_Base::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0998.md#sym-997429)

<a id="sym-999558"></a>

## UAnimGraphNode_Base::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 277 · function

```
UObject * UAnimGraphNode_Base::GetJumpTargetForDoubleClick() const
```

Возвращает результат GetAnimationAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает GetAnimationAsset()
```

<a id="sym-999559"></a>

## UAnimGraphNode_Base::CanJumpToDefinition

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 278 · prototype

```
UE_API bool UAnimGraphNode_Base::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997449)

<a id="sym-999560"></a>

## UAnimGraphNode_Base::JumpToDefinition

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 279 · prototype

```
UE_API void UAnimGraphNode_Base::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997450)

<a id="sym-999561"></a>

## UAnimGraphNode_Base::HandleVariableRenamed

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 280 · prototype

```
UE_API void UAnimGraphNode_Base::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997499)

<a id="sym-999562"></a>

## UAnimGraphNode_Base::HandleFunctionRenamed

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 281 · prototype

```
UE_API void UAnimGraphNode_Base::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997500)

<a id="sym-999563"></a>

## UAnimGraphNode_Base::ReplaceReferences

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 282 · prototype

```
UE_API void UAnimGraphNode_Base::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

[Разбор связанной реализации](symbols-0998.md#sym-997501)

<a id="sym-999564"></a>

## UAnimGraphNode_Base::ReferencesVariable

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 283 · prototype

```
UE_API bool UAnimGraphNode_Base::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997502)

<a id="sym-999565"></a>

## UAnimGraphNode_Base::ReferencesFunction

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 284 · prototype

```
UE_API bool UAnimGraphNode_Base::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997503)

<a id="sym-999566"></a>

## UAnimGraphNode_Base::IsPoseWatchable

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 290 · function

```
bool UAnimGraphNode_Base::IsPoseWatchable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 290–290

```
290 Возвращает true
```

<a id="sym-999567"></a>

## UAnimGraphNode_Base::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 293 · prototype

```
UE_API FString UAnimGraphNode_Base::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997455)

Комментарий исходника

```
Gets the menu category this node belongs in
```

<a id="sym-999568"></a>

## UAnimGraphNode_Base::IsSinkNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 296 · function

```
bool UAnimGraphNode_Base::IsSinkNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–296

```
296 Возвращает false
```

<a id="sym-999569"></a>

## UAnimGraphNode_Base::CreateOutputPins

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 299 · prototype

```
UE_API void UAnimGraphNode_Base::CreateOutputPins()
```

[Разбор связанной реализации](symbols-0998.md#sym-997439)

Комментарий исходника

```
Create any output pins necessary for this node
```

<a id="sym-999570"></a>

## UAnimGraphNode_Base::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 302 · function

```
void UAnimGraphNode_Base::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-999571"></a>

## UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 305 · prototype

```
UE_API void UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997442)

Комментарий исходника

```
Gives each visual node a chance to do final validation before it's node is harvested for use at runtime
```

<a id="sym-999572"></a>

## UAnimGraphNode_Base::ValidateAnimNodePostCompile

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 308 · function

```
void UAnimGraphNode_Base::ValidateAnimNodePostCompile(FCompilerResultsLog & MessageLog,UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-999573"></a>

## UAnimGraphNode_Base::UsingCopyPoseFromMesh

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 311 · function

```
bool UAnimGraphNode_Base::UsingCopyPoseFromMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 311–311

```
311 Возвращает false
```

<a id="sym-999574"></a>

## UAnimGraphNode_Base::BakeDataDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 314 · function

```
void UAnimGraphNode_Base::BakeDataDuringCompilation(FCompilerResultsLog & MessageLog)
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-999575"></a>

## UAnimGraphNode_Base::PostProcessPinName

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 317 · prototype

```
UE_API void UAnimGraphNode_Base::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997462)

Комментарий исходника

```
Give the node a chance to change the display name of a pin
```

<a id="sym-999576"></a>

## UAnimGraphNode_Base::GetAnimBlueprint

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 320 · function

```
UAnimBlueprint * UAnimGraphNode_Base::GetAnimBlueprint() const
```

AST · строки 320–320

```
320 Возвращает CastChecked<UAnimBlueprint>(GetBlueprint())
```

<a id="sym-999577"></a>

## UAnimGraphNode_Base::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 323 · function

```
void UAnimGraphNode_Base::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimAssets) const
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-999578"></a>

## UAnimGraphNode_Base::ReplaceReferredAnimations

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 326 · function

```
void UAnimGraphNode_Base::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Границы Ctags · строки 326–326

```
326 Пустое тело функции.
```

<a id="sym-999579"></a>

## UAnimGraphNode_Base::HandleAnimReferenceCollection

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 329 · prototype

```
UE_API void UAnimGraphNode_Base::HandleAnimReferenceCollection(UAnimationAsset * AnimAsset,TArray<UAnimationAsset * > & AnimationAssets) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997467)

Комментарий исходника

```
Helper function for GetAllAnimationSequencesReferred
```

<a id="sym-999580"></a>

## UAnimGraphNode_Base::HandleAnimReferenceReplacement

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 333 · prototype

```
void UAnimGraphNode_Base::HandleAnimReferenceReplacement(AssetType * & OriginalAsset,const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

[Разбор связанной реализации](symbols-1000.md#sym-999655)

Комментарий исходника

```
Helper function for ReplaceReferredAnimations
```

<a id="sym-999581"></a>

## UAnimGraphNode_Base::HandleAnimReferenceReplacement

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 335 · prototype

```
void UAnimGraphNode_Base::HandleAnimReferenceReplacement(TObjectPtr<AssetType> & OriginalAsset,const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

[Разбор связанной реализации](symbols-1000.md#sym-999656)

<a id="sym-999582"></a>

## UAnimGraphNode_Base::OnNodeSelected

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 344 · prototype

```
UE_API void UAnimGraphNode_Base::OnNodeSelected(bool bInIsSelected,class FEditorModeTools & InModeTools,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997468)

Комментарий исходника

```
Selection notification callback.
If a node needs to handle viewport input etc. then it should push an editor mode here.
@param	bInIsSelected	Whether we selected or deselected the node
@param	InModeTools		The mode tools. Use this to push the editor mode if required.
@param	InRuntimeNode	The runtime node to go with this skeletal control. This may be NULL in some cases when bInIsSelected is false.
```

<a id="sym-999583"></a>

## UAnimGraphNode_Base::OnPoseWatchChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 347 · prototype

```
UE_API void UAnimGraphNode_Base::OnPoseWatchChanged(const bool IsPoseWatchEnabled,TObjectPtr<class UPoseWatch> InPoseWatch,FEditorModeTools & InModeTools,FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997469)

Комментарий исходника

```
Pose Watch change notification callback. Should be called every time a pose watch on this node is created or destroyed.
```

<a id="sym-999584"></a>

## UAnimGraphNode_Base::GetEditorMode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 353 · prototype

```
UE_API FEditorModeID UAnimGraphNode_Base::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997470)

Комментарий исходника

```
Override this function to push an editor mode when this node is selected
@return the editor mode to use when this node is selected
```

<a id="sym-999585"></a>

## UAnimGraphNode_Base::Draw

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 356 · function

```
void UAnimGraphNode_Base::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-999586"></a>

## UAnimGraphNode_Base::Draw

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 362 · prototype

```
UE_API void UAnimGraphNode_Base::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp,const bool bIsSelected,const bool bIsPoseWatchEnabled) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997471)

Комментарий исходника

```
Draw function called on nodes that are selected and / or have a pose watch enabled.
Default implementation calls the basic draw function for selected nodes and does nothing for pose watched nodes. Nodes
that should render something when a pose watch is enabled but they are not selected should override this function.
```

<a id="sym-999587"></a>

## UAnimGraphNode_Base::DrawCanvas

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 365 · function

```
void UAnimGraphNode_Base::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-999588"></a>

## UAnimGraphNode_Base::GetOnScreenDebugInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 369 · function

```
void UAnimGraphNode_Base::GetOnScreenDebugInfo(TArray<FText> & DebugInfo,FAnimNode_Base * RuntimeAnimNode,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-999589"></a>

## UAnimGraphNode_Base::CopyPinDefaultsToNodeData

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 372 · function

```
void UAnimGraphNode_Base::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

AST · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-999590"></a>

## UAnimGraphNode_Base::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 375 · function

```
void UAnimGraphNode_Base::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-999591"></a>

## UAnimGraphNode_Base::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 380 · function

```
bool UAnimGraphNode_Base::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 380–380

```
380 Возвращает false
```

<a id="sym-999592"></a>

## UAnimGraphNode_Base::GetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 381 · function

```
UAnimationAsset * UAnimGraphNode_Base::GetAnimationAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 381–381

```
381 Возвращает nullptr
```

<a id="sym-999593"></a>

## UAnimGraphNode_Base::GetAnimationAssetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 382 · function

```
TSubclassOf<UAnimationAsset> UAnimGraphNode_Base::GetAnimationAssetClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 382–382

```
382 Возвращает nullptr
```

<a id="sym-999594"></a>

## UAnimGraphNode_Base::GetTimePropertyName

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 383 · function

```
const TCHAR * UAnimGraphNode_Base::GetTimePropertyName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 383–383

```
383 Возвращает nullptr
```

<a id="sym-999595"></a>

## UAnimGraphNode_Base::GetTimePropertyStruct

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 384 · function

```
UScriptStruct * UAnimGraphNode_Base::GetTimePropertyStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 384–384

```
384 Возвращает nullptr
```

<a id="sym-999596"></a>

## UAnimGraphNode_Base::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 388 · function

```
void UAnimGraphNode_Base::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-999597"></a>

## UAnimGraphNode_Base::FindDebugAnimNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 391 · prototype

```
UE_API FAnimNode_Base * UAnimGraphNode_Base::FindDebugAnimNode(USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997472)

Комментарий исходника

```
Try to find the preview node instance for this anim graph node
```

<a id="sym-999598"></a>

## UAnimGraphNode_Base::GetActiveInstanceNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 394 · function

```
NodeType * UAnimGraphNode_Base::GetActiveInstanceNode(UObject * AnimInstanceObject) const
```

AST · строки 394–407

```
396 Если (!AnimInstanceObject)
398   Возвращает nullptr
401 Если (UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstanceObject->GetClass()))
403   Возвращает AnimClass->GetPropertyInstance<NodeType>(AnimInstanceObject, NodeGuid)
406 Возвращает nullptr
```

<a id="sym-999599"></a>

## UAnimGraphNode_Base::SupportsAssetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 413 · prototype

```
UE_API EAnimAssetHandlerType UAnimGraphNode_Base::SupportsAssetClass(const UClass * AssetClass) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997474)

Комментарий исходника

```
Returns whether this node supports the supplied asset class
@param	bPrimaryAssetHandler	Is this the 'primary' handler for this asset (the node that should be created when asset is dropped)
```

<a id="sym-999600"></a>

## UAnimGraphNode_Base::DECLARE_EVENT_OneParam

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 417 · prototype

```
UAnimGraphNode_Base::DECLARE_EVENT_OneParam(UAnimGraphNode_Base,FOnNodePropertyChangedEvent,FPropertyChangedEvent &)
```

Явное объявление · строки 417–417

```
Объявляет событие. Аргументы объявления — (UAnimGraphNode_Base,FOnNodePropertyChangedEvent,FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-999601"></a>

## UAnimGraphNode_Base::OnNodePropertyChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 418 · function

```
FOnNodePropertyChangedEvent & UAnimGraphNode_Base::OnNodePropertyChanged()
```

Границы Ctags · строки 418–418

```
418 Возвращает PropertyChangeEvent
```

<a id="sym-999602"></a>

## UAnimGraphNode_Base::DECLARE_EVENT_TwoParams

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 421 · prototype

```
UAnimGraphNode_Base::DECLARE_EVENT_TwoParams(UAnimGraphNode_Base,FPinVisibilityChangedEvent,bool,int32)
```

Явное объявление · строки 421–421

```
Объявляет событие. Аргументы объявления — (UAnimGraphNode_Base,FPinVisibilityChangedEvent,bool,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-999603"></a>

## UAnimGraphNode_Base::OnPinVisibilityChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 422 · function

```
FPinVisibilityChangedEvent & UAnimGraphNode_Base::OnPinVisibilityChanged()
```

Границы Ctags · строки 422–422

```
422 Возвращает PinVisibilityChangedEvent
```

<a id="sym-999604"></a>

## UAnimGraphNode_Base::IsPinExposedAndLinked

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 430 · prototype

```
UE_API bool UAnimGraphNode_Base::IsPinExposedAndLinked(const FString & InPinName,const EEdGraphPinDirection Direction=EGPD_MAX) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997480)

Комментарий исходника

```
Helper function to check whether a pin is valid and linked to something else in the graph
@param	InPinName		The name of the pin @see UEdGraphNode::FindPin
@param	InPinDirection	The direction of the pin we are looking for. If this is EGPD_MAX, all directions are considered
@return true if the pin is present and connected
```

<a id="sym-999605"></a>

## UAnimGraphNode_Base::IsPinExposedAndBound

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 438 · prototype

```
UE_API bool UAnimGraphNode_Base::IsPinExposedAndBound(const FString & InPinName,const EEdGraphPinDirection InDirection=EGPD_MAX) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997481)

Комментарий исходника

```
Helper function to check whether a pin is valid and bound via property access
@param	InPinName		The name of the pin @see UEdGraphNode::FindPin
@param	InPinDirection	The direction of the pin we are looking for. If this is EGPD_MAX, all directions are considered
@return true if the pin is present and bound
```

<a id="sym-999606"></a>

## UAnimGraphNode_Base::IsPinUnlinkedUnboundAndUnset

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 446 · prototype

```
UE_API bool UAnimGraphNode_Base::IsPinUnlinkedUnboundAndUnset(const FString & InPinName,const EEdGraphPinDirection InDirection) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997482)

Комментарий исходника

```
Helper function to check whether a pin is not linked, not bound via property access and still has its default value
@param	InPinName		The name of the pin @see UEdGraphNode::FindPin
@param	InPinDirection	The direction of the pin we are looking for. If this is EGPD_MAX, all directions are considered
@return true if the pin is unlinked, unbound and still has its default value
```

<a id="sym-999607"></a>

## UAnimGraphNode_Base::DECLARE_EVENT

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 450 · prototype

```
UAnimGraphNode_Base::DECLARE_EVENT(UAnimGraphNode_Base,FOnNodeTitleChangedEvent)
```

Явное объявление · строки 450–450

```
Объявляет событие. Аргументы объявления — (UAnimGraphNode_Base,FOnNodeTitleChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-999608"></a>

## UAnimGraphNode_Base::OnNodeTitleChangedEvent

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 451 · function

```
FOnNodeTitleChangedEvent & UAnimGraphNode_Base::OnNodeTitleChangedEvent()
```

Границы Ctags · строки 451–451

```
451 Возвращает NodeTitleChangedEvent
```

<a id="sym-999609"></a>

## UAnimGraphNode_Base::GetInputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 456 · function

```
void UAnimGraphNode_Base::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-999610"></a>

## UAnimGraphNode_Base::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 459 · function

```
void UAnimGraphNode_Base::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 459–459

```
459 Пустое тело функции.
```

<a id="sym-999611"></a>

## UAnimGraphNode_Base::ShouldShowAttributesOnPins

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 462 · function

```
bool UAnimGraphNode_Base::ShouldShowAttributesOnPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 462–462

```
462 Возвращает true
```

<a id="sym-999612"></a>

## UAnimGraphNode_Base::GetProxyNodeForAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 467 · function

```
const UAnimGraphNode_Base * UAnimGraphNode_Base::GetProxyNodeForAttributes() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 467–467

```
467 Возвращает this
```

<a id="sym-999613"></a>

## UAnimGraphNode_Base::SetPinVisibility

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 470 · prototype

```
UE_API void UAnimGraphNode_Base::SetPinVisibility(bool bInVisible,int32 InOptionalPinIndex)
```

[Разбор связанной реализации](symbols-0998.md#sym-997433)

Комментарий исходника

```
Sets the visibility of the specified pin, reconstructs the node if it changes
```

<a id="sym-999614"></a>

## UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::FAnimPropertyBindingWidgetArgs

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 475 · function

```
UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::FAnimPropertyBindingWidgetArgs(const TArray<UAnimGraphNode_Base * > & InNodes,FProperty * InPinProperty,FName InPinName,FName InBindingName,int32 InOptionalPinIndex)
```

AST · строки 475–484

```
476 Инициализирует — : Nodes(InNodes) , PinProperty(InPinProperty) , PinName(InPinName) , BindingName(InBindingName) , OptionalPinIndex(InOptionalPinIndex) , bOnGraphNode(true) , bPropertyIsOnFNode(true)
483 Пустое тело функции.
```

<a id="sym-999615"></a>

## UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::DECLARE_DELEGATE_TwoParams

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 508 · prototype

```
UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::DECLARE_DELEGATE_TwoParams(FOnGetOptionalPins,UAnimGraphNode_Base *,TArrayView<FOptionalPinFromProperty> &)
```

Явное объявление · строки 508–508

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetOptionalPins,UAnimGraphNode_Base *,TArrayView<FOptionalPinFromProperty> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-999616"></a>

## UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::DECLARE_DELEGATE_ThreeParams

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 512 · prototype

```
UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::DECLARE_DELEGATE_ThreeParams(FOnSetPinVisibility,UAnimGraphNode_Base *,bool,int32)
```

Явное объявление · строки 512–512

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetPinVisibility,UAnimGraphNode_Base *,bool,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-999617"></a>

## UAnimGraphNode_Base::MakePropertyBindingWidget

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 520 · prototype

```
UE_API TSharedRef<SWidget> UAnimGraphNode_Base::MakePropertyBindingWidget(const FAnimPropertyBindingWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0998.md#sym-997498)

Комментарий исходника

```
Make a property binding widget to edit the bindings of the passed-in nodes
```

<a id="sym-999618"></a>

## UAnimGraphNode_Base::GetPinProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 523 · prototype

```
UE_API FProperty * UAnimGraphNode_Base::GetPinProperty(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997492)

Комментарий исходника

```
Get the property corresponding to a pin. For array element pins returns the outer array property. Returns null if a property cannot be found.
```

<a id="sym-999619"></a>

## UAnimGraphNode_Base::GetPinProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 524 · prototype

```
UE_API FProperty * UAnimGraphNode_Base::GetPinProperty(FName InPinName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997493)

<a id="sym-999620"></a>

## UAnimGraphNode_Base::IsPinBindable

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 527 · prototype

```
UE_API bool UAnimGraphNode_Base::IsPinBindable(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997483)

Комментарий исходника

```
Check whether the named pin is bindable
```

<a id="sym-999621"></a>

## UAnimGraphNode_Base::GetTag

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 530 · function

```
FName UAnimGraphNode_Base::GetTag() const
```

AST · строки 530–530

```
530 Возвращает Tag
```

<a id="sym-999622"></a>

## UAnimGraphNode_Base::SetTag

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 533 · prototype

```
UE_API void UAnimGraphNode_Base::SetTag(FName InTag)
```

[Разбор связанной реализации](symbols-0998.md#sym-997491)

Комментарий исходника

```
Set the tag for this node
```

<a id="sym-999623"></a>

## UAnimGraphNode_Base::GetDebuggedAnimNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 537 · function

```
FAnimNode_Base * UAnimGraphNode_Base::GetDebuggedAnimNode() const
```

AST · строки 537–537

```
537 Возвращает GetDebuggedAnimNode<FAnimNode_Base>()
```

<a id="sym-999624"></a>

## UAnimGraphNode_Base::GetDebuggedAnimNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 541 · prototype

```
TNodeType * UAnimGraphNode_Base::GetDebuggedAnimNode() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999657)

Комментарий исходника

```
Get the currently-debugged runtime anim node of a specified type (in the anim BP debugger that this node is currently being edited in)
@return nullptr if the node cannot be found
```

<a id="sym-999625"></a>

## UAnimGraphNode_Base::PostEditRefreshDebuggedComponent

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 546 · prototype

```
UE_API void UAnimGraphNode_Base::PostEditRefreshDebuggedComponent()
```

[Разбор связанной реализации](symbols-0998.md#sym-997504)

Комментарий исходника

```
Refreshes the debugged component post-edit.
This is required to see changes as the component may be either an editor-only component that is not ticking,
or in a paused PIE world
```

<a id="sym-999626"></a>

## UAnimGraphNode_Base::GetBoundFunctionsInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 550 · prototype

```
UE_API void UAnimGraphNode_Base::GetBoundFunctionsInfo(TArray<TPair<FName,FName>> & InOutBindingsInfo)
```

[Разбор связанной реализации](symbols-0998.md#sym-997441)

Комментарий исходника

```
Gets editor information for all the bound anim node functions (category metadata string, member variable's name)
Used by SAnimGraphNode to display all bound functions of an anim node.
```

<a id="sym-999627"></a>

## UAnimGraphNode_Base::IsPotentiallyBoundFunction

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 553 · prototype

```
UE_API bool UAnimGraphNode_Base::IsPotentiallyBoundFunction(const FMemberReference & FunctionReference)
```

[Разбор связанной реализации](symbols-0998.md#sym-997506)

Комментарий исходника

```
Check if a specified function reference appears to be valid by inspecting only the validity of the name and guid
```

<a id="sym-999628"></a>

## UAnimGraphNode_Base::HasBinding

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 556 · prototype

```
UE_API bool UAnimGraphNode_Base::HasBinding(FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997487)

Комментарий исходника

```
Check whether the specified property is bound via PropertyBindings
```

<a id="sym-999629"></a>

## UAnimGraphNode_Base::RedirectBinding

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 559 · prototype

```
UE_API bool UAnimGraphNode_Base::RedirectBinding(FName OldPropertyBindingName,FName NewPropertyBindingName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997488)

Комментарий исходника

```
Update the property binding name
```

<a id="sym-999630"></a>

## UAnimGraphNode_Base::GetBinding

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 562 · function

```
const UAnimGraphNodeBinding * UAnimGraphNode_Base::GetBinding() const
```

AST · строки 562–562

```
562 Возвращает Binding
```

<a id="sym-999631"></a>

## UAnimGraphNode_Base::GetMutableBinding

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 565 · function

```
UAnimGraphNodeBinding * UAnimGraphNode_Base::GetMutableBinding()
```

AST · строки 565–565

```
565 Возвращает Binding
```

<a id="sym-999632"></a>

## UAnimGraphNode_Base::RemoveBindings

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 568 · prototype

```
UE_API void UAnimGraphNode_Base::RemoveBindings(FName InBindingName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997490)

Комментарий исходника

```
Remove any bindings for the specified name
```

<a id="sym-999633"></a>

## UAnimGraphNode_Base::GetFNodeType

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 571 · prototype

```
UE_API UScriptStruct * UAnimGraphNode_Base::GetFNodeType() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997452)

Комментарий исходника

```
Gets the animation FNode type represented by this ed graph node
```

<a id="sym-999634"></a>

## UAnimGraphNode_Base::GetFNodeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 574 · prototype

```
UE_API FStructProperty * UAnimGraphNode_Base::GetFNodeProperty() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997453)

Комментарий исходника

```
Gets the animation FNode property represented by this ed graph node
```

<a id="sym-999635"></a>

## UAnimGraphNode_Base::GetFNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 577 · prototype

```
UE_API FAnimNode_Base * UAnimGraphNode_Base::GetFNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997454)

Комментарий исходника

```
Get the runtime anim node that we template
```

<a id="sym-999636"></a>

## UAnimGraphNode_Base::SetTagInternal

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 588 · function

```
void UAnimGraphNode_Base::SetTagInternal(FName InTag)
```

Выполняет присваивание Tag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 588–588

```
588 Записывает в Tag значение InTag
```

<a id="sym-999637"></a>

## UAnimGraphNode_Base::GetRequiredExtensions

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 591 · function

```
void UAnimGraphNode_Base::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 591–591

```
591 Пустое тело функции.
```

<a id="sym-999638"></a>

## UAnimGraphNode_Base::CreatePinsForPoseLink

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 596 · prototype

```
UE_API void UAnimGraphNode_Base::CreatePinsForPoseLink(FProperty * PoseProperty,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0998.md#sym-997461)

Комментарий исходника

```
This will be called when a pose link is found, and can be called with PoseProperty being either of:
- an array property (ArrayIndex >= 0)
- a single pose property (ArrayIndex == INDEX_NONE)
```

<a id="sym-999639"></a>

## UAnimGraphNode_Base::GetLinkIDLocation

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 599 · prototype

```
UE_API FPoseLinkMappingRecord UAnimGraphNode_Base::GetLinkIDLocation(const UScriptStruct * NodeType,UEdGraphPin * InputLinkPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997460)

<a id="sym-999640"></a>

## UAnimGraphNode_Base::GetPinAssociatedProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 602 · prototype

```
UE_API void UAnimGraphNode_Base::GetPinAssociatedProperty(const UScriptStruct * NodeType,const UEdGraphPin * InputPin,FProperty * & OutProperty,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997459)

Комментарий исходника

```
Get the property (and possibly array index) associated with the supplied pin
```

<a id="sym-999641"></a>

## UAnimGraphNode_Base::ProcessDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 605 · prototype

```
UE_API void UAnimGraphNode_Base::ProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997466)

Комментарий исходника

```
Process this node's data during compilation
```

<a id="sym-999642"></a>

## UAnimGraphNode_Base::OnProcessDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 608 · function

```
void UAnimGraphNode_Base::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 608–608

```
608 Пустое тело функции.
```

<a id="sym-999643"></a>

## UAnimGraphNode_Base::CopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 611 · prototype

```
UE_API void UAnimGraphNode_Base::CopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997443)

Комментарий исходника

```
Copy this node's data during the last phase of compilation where term defaults are copied to the new CDO
```

<a id="sym-999644"></a>

## UAnimGraphNode_Base::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 615 · function

```
void UAnimGraphNode_Base::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 615–615

```
615 Пустое тело функции.
```

<a id="sym-999645"></a>

## UAnimGraphNode_Base::OverrideAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 618 · prototype

```
UE_API void UAnimGraphNode_Base::OverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997444)

Комментарий исходника

```
Called to override the assets held on a runtime anim node. Implements per-node logic for child anim blueprints.
```

<a id="sym-999646"></a>

## UAnimGraphNode_Base::OnOverrideAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 621 · function

```
void UAnimGraphNode_Base::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 621–621

```
621 Пустое тело функции.
```

<a id="sym-999647"></a>

## UAnimGraphNode_Base::ShouldCreateStructEvalHandlers

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 624 · function

```
bool UAnimGraphNode_Base::ShouldCreateStructEvalHandlers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 624–624

```
624 Возвращает true
```

<a id="sym-999648"></a>

## UAnimGraphNode_Base::InternalPinCreation

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 627 · prototype

```
UE_API void UAnimGraphNode_Base::InternalPinCreation(TArray<UEdGraphPin * > * OldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997445)

Комментарий исходника

```
Allocates or reallocates pins
```

<a id="sym-999649"></a>

## UAnimGraphNode_Base::CreateCustomPins

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 632 · function

```
void UAnimGraphNode_Base::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

AST · строки 632–632

```
632 Пустое тело функции.
```

<a id="sym-999650"></a>

## UAnimGraphNode_Base::GetPinBindingInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 640 · prototype

```
UE_API bool UAnimGraphNode_Base::GetPinBindingInfo(FName InPinName,FName & OutBindingName,FProperty * & OutPinProperty,int32 & OutOptionalPinIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997485)

Комментарий исходника

```
Get the pin binding info for the supplied pin
@param	InPinName	The name of the pin
@param	OutBindingName	The name of the binding that this pin represents (for array pins the binding name includes the array index as e.g. Binding_1)
@param	OutPinProperty	The property that the binding represents
@param	OutOptionalPinIndex	The optional pin index (index into the ShowPinForProperties array)
@return false if the pin cannot be bound
```

<a id="sym-999651"></a>

## UAnimGraphNode_Base::RecalculateBindingType

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 649 · prototype

```
UE_API void UAnimGraphNode_Base::RecalculateBindingType(FAnimGraphNodePropertyBinding & InBinding)
```

Комментарий исходника

```
Helper function used to refresh the type of a binding
```

<a id="sym-999652"></a>

## UAnimGraphNode_Base::GetObjectBeingDebugged

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 652 · prototype

```
UE_API UObject * UAnimGraphNode_Base::GetObjectBeingDebugged() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997505)

Комментарий исходника

```
@return the current object being debugged from the blueprint for this node. Can be nullptr.
```

<a id="sym-999653"></a>

## UAnimGraphNode_Base::ValidateFunctionRef

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 655 · prototype

```
UE_API void UAnimGraphNode_Base::ValidateFunctionRef(FName InPropertyName,const FMemberReference & InRef,const FText & InFunctionName,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997440)

Комментарий исходника

```
Helper function used to validate anim node function references
```

<a id="sym-999654"></a>

## UAnimGraphNode_Base::EnsureBindingsArePresent

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 658 · prototype

```
UE_API void UAnimGraphNode_Base::EnsureBindingsArePresent()
```

[Разбор связанной реализации](symbols-0998.md#sym-997435)

Комментарий исходника

```
Create the bindings subobject if required
```

<a id="sym-999655"></a>

## UAnimGraphNode_Base::HandleAnimReferenceReplacement

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 666 · function

```
void UAnimGraphNode_Base::HandleAnimReferenceReplacement(AssetType * & OriginalAsset,const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

AST · строки 666–675

```
668 Объявляет — AssetType* CacheOriginalAsset = OriginalAsset;
669 Записывает в OriginalAsset значение nullptr
671 Если (UAnimationAsset* const* ReplacementAsset = AnimAssetReplacementMap.Find(CacheOriginalAsset))
673   Записывает в OriginalAsset значение Cast<AssetType>(*ReplacementAsset)
```

<a id="sym-999656"></a>

## UAnimGraphNode_Base::HandleAnimReferenceReplacement

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 678 · function

```
void UAnimGraphNode_Base::HandleAnimReferenceReplacement(TObjectPtr<AssetType> & OriginalAsset,const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

AST · строки 678–681

```
680 Вызывает HandleAnimReferenceReplacement(static_cast<AssetType*&>(OriginalAsset), AnimAssetReplacementMap)
```

<a id="sym-999657"></a>

## UAnimGraphNode_Base::GetDebuggedAnimNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Base.h, строка 683 · function

```
TNodeType * UAnimGraphNode_Base::GetDebuggedAnimNode() const
```

AST · строки 683–694

```
685 Если (UObject* ActiveObject = GetObjectBeingDebugged())
687   Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>((UObject*)ActiveObject->GetClass()))
689     Возвращает Class->GetPropertyInstance<TNodeType>(ActiveObject, this)
693 Возвращает nullptr
```

<a id="sym-999658"></a>

## UAnimGraphNode_BlendBoneByChannel::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendBoneByChannel.h, строка 20 · prototype

```
FLinearColor UAnimGraphNode_BlendBoneByChannel::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997509)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-999659"></a>

## UAnimGraphNode_BlendBoneByChannel::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendBoneByChannel.h, строка 21 · prototype

```
FText UAnimGraphNode_BlendBoneByChannel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997510)

<a id="sym-999660"></a>

## UAnimGraphNode_BlendBoneByChannel::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendBoneByChannel.h, строка 22 · prototype

```
FText UAnimGraphNode_BlendBoneByChannel::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997511)

<a id="sym-999661"></a>

## UAnimGraphNode_BlendBoneByChannel::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendBoneByChannel.h, строка 26 · prototype

```
FString UAnimGraphNode_BlendBoneByChannel::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997508)

Комментарий исходника

```
~ Begin UAnimGraphNode_Base Interface
```

<a id="sym-999662"></a>

## UAnimGraphNode_BlendListBase::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 17 · prototype

```
UE_API void UAnimGraphNode_BlendListBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997513)

<a id="sym-999663"></a>

## UAnimGraphNode_BlendListBase::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 20 · prototype

```
UE_API FLinearColor UAnimGraphNode_BlendListBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997514)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999664"></a>

## UAnimGraphNode_BlendListBase::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 21 · prototype

```
UE_API void UAnimGraphNode_BlendListBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997515)

<a id="sym-999665"></a>

## UAnimGraphNode_BlendListBase::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 22 · prototype

```
UE_API void UAnimGraphNode_BlendListBase::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997518)

<a id="sym-999666"></a>

## UAnimGraphNode_BlendListBase::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 26 · prototype

```
UE_API FString UAnimGraphNode_BlendListBase::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997516)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999667"></a>

## UAnimGraphNode_BlendListBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 27 · prototype

```
UE_API void UAnimGraphNode_BlendListBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997519)

<a id="sym-999668"></a>

## UAnimGraphNode_BlendListBase::RemovePinsFromOldPins

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListBase.h, строка 32 · prototype

```
UE_API void UAnimGraphNode_BlendListBase::RemovePinsFromOldPins(TArray<UEdGraphPin * > & OldPins,int32 RemovedArrayIndex)
```

[Разбор связанной реализации](symbols-0998.md#sym-997517)

Комментарий исходника

```
removes removed pins and adjusts array indices of remained pins
```

<a id="sym-999669"></a>

## UAnimGraphNode_BlendListByBool::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByBool.h, строка 20 · prototype

```
FText UAnimGraphNode_BlendListByBool::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997522)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999670"></a>

## UAnimGraphNode_BlendListByBool::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByBool.h, строка 21 · prototype

```
FText UAnimGraphNode_BlendListByBool::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997521)

<a id="sym-999671"></a>

## UAnimGraphNode_BlendListByBool::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByBool.h, строка 25 · prototype

```
void UAnimGraphNode_BlendListByBool::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997523)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999672"></a>

## UAnimGraphNode_BlendListByEnum::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 32 · prototype

```
FText UAnimGraphNode_BlendListByEnum::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997526)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999673"></a>

## UAnimGraphNode_BlendListByEnum::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 33 · prototype

```
FText UAnimGraphNode_BlendListByEnum::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997527)

<a id="sym-999674"></a>

## UAnimGraphNode_BlendListByEnum::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 34 · prototype

```
void UAnimGraphNode_BlendListByEnum::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997536)

<a id="sym-999675"></a>

## UAnimGraphNode_BlendListByEnum::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 35 · prototype

```
FText UAnimGraphNode_BlendListByEnum::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997525)

<a id="sym-999676"></a>

## UAnimGraphNode_BlendListByEnum::GetNodeContextMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 39 · prototype

```
void UAnimGraphNode_BlendListByEnum::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997531)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999677"></a>

## UAnimGraphNode_BlendListByEnum::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 43 · prototype

```
void UAnimGraphNode_BlendListByEnum::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997528)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999678"></a>

## UAnimGraphNode_BlendListByEnum::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 44 · prototype

```
void UAnimGraphNode_BlendListByEnum::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997535)

<a id="sym-999679"></a>

## UAnimGraphNode_BlendListByEnum::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 45 · prototype

```
void UAnimGraphNode_BlendListByEnum::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997537)

<a id="sym-999680"></a>

## UAnimGraphNode_BlendListByEnum::BakeDataDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 46 · prototype

```
void UAnimGraphNode_BlendListByEnum::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997539)

<a id="sym-999681"></a>

## UAnimGraphNode_BlendListByEnum::PreloadRequiredAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 47 · prototype

```
void UAnimGraphNode_BlendListByEnum::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0998.md#sym-997538)

<a id="sym-999682"></a>

## UAnimGraphNode_BlendListByEnum::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 48 · prototype

```
void UAnimGraphNode_BlendListByEnum::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997541)

<a id="sym-999683"></a>

## UAnimGraphNode_BlendListByEnum::RemovePinFromBlendList

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 52 · prototype

```
void UAnimGraphNode_BlendListByEnum::RemovePinFromBlendList(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997533)

Комментарий исходника

```
@TODO: Generalize this behavior (returning a list of actions/delegates maybe?)
```

<a id="sym-999684"></a>

## UAnimGraphNode_BlendListByEnum::GetEnum

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 55 · function

```
class:UEnum * UAnimGraphNode_BlendListByEnum::GetEnum() const
```

AST · строки 55–55

```
55 Возвращает BoundEnum
```

<a id="sym-999685"></a>

## UAnimGraphNode_BlendListByEnum::ReloadEnum

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 56 · prototype

```
void UAnimGraphNode_BlendListByEnum::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0998.md#sym-997540)

<a id="sym-999686"></a>

## UAnimGraphNode_BlendListByEnum::ShouldBeReconstructedAfterEnumChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 57 · function

```
bool UAnimGraphNode_BlendListByEnum::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-999687"></a>

## UAnimGraphNode_BlendListByEnum::ExposeEnumElementAsPin

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 61 · prototype

```
void UAnimGraphNode_BlendListByEnum::ExposeEnumElementAsPin(FName EnumElementName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997532)

Комментарий исходника

```
Exposes a pin corresponding to the specified element name
```

<a id="sym-999688"></a>

## UAnimGraphNode_BlendListByEnum::GetPinInformation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 64 · prototype

```
void UAnimGraphNode_BlendListByEnum::GetPinInformation(const FString & InPinName,int32 & Out_PinIndex,bool & Out_bIsPosePin,bool & Out_bIsTimePin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997534)

Комментарий исходника

```
Gets information about the specified pin.  If both bIsPosePin and bIsTimePin are false, the index is meaningless
```

<a id="sym-999689"></a>

## UAnimGraphNode_BlendListByEnum::ClearEnum

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 67 · prototype

```
void UAnimGraphNode_BlendListByEnum::ClearEnum()
```

[Разбор связанной реализации](symbols-0998.md#sym-997547)

<a id="sym-999690"></a>

## UAnimGraphNode_BlendListByEnum::RefreshAvailableEnums

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByEnum.h, строка 69 · prototype

```
void UAnimGraphNode_BlendListByEnum::RefreshAvailableEnums()
```

[Разбор связанной реализации](symbols-0998.md#sym-997546)

<a id="sym-999691"></a>

## UAnimGraphNode_BlendListByInt::AddPinToBlendList

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByInt.h, строка 21 · prototype

```
void UAnimGraphNode_BlendListByInt::AddPinToBlendList()
```

[Разбор связанной реализации](symbols-0998.md#sym-997552)

Комментарий исходника

```
Adds a new pose pin
@TODO: Generalize this behavior (returning a list of actions/delegates maybe?)
```

<a id="sym-999692"></a>

## UAnimGraphNode_BlendListByInt::RemovePinFromBlendList

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByInt.h, строка 22 · prototype

```
void UAnimGraphNode_BlendListByInt::RemovePinFromBlendList(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997553)

<a id="sym-999693"></a>

## UAnimGraphNode_BlendListByInt::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByInt.h, строка 25 · prototype

```
FText UAnimGraphNode_BlendListByInt::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997549)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999694"></a>

## UAnimGraphNode_BlendListByInt::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByInt.h, строка 26 · prototype

```
FText UAnimGraphNode_BlendListByInt::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997550)

<a id="sym-999695"></a>

## UAnimGraphNode_BlendListByInt::PostPlacedNewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByInt.h, строка 27 · prototype

```
void UAnimGraphNode_BlendListByInt::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997551)

<a id="sym-999696"></a>

## UAnimGraphNode_BlendListByInt::GetNodeContextMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendListByInt.h, строка 31 · prototype

```
void UAnimGraphNode_BlendListByInt::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997554)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999697"></a>

## UAnimGraphNode_BlendSpaceBase::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 17 · prototype

```
FLinearColor UAnimGraphNode_BlendSpaceBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997556)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999698"></a>

## UAnimGraphNode_BlendSpaceBase::GetIconAndTint

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 18 · prototype

```
FSlateIcon UAnimGraphNode_BlendSpaceBase::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997557)

<a id="sym-999699"></a>

## UAnimGraphNode_BlendSpaceBase::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 19 · prototype

```
FText UAnimGraphNode_BlendSpaceBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997563)

<a id="sym-999700"></a>

## UAnimGraphNode_BlendSpaceBase::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 23 · prototype

```
void UAnimGraphNode_BlendSpaceBase::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997558)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999701"></a>

## UAnimGraphNode_BlendSpaceBase::PreloadRequiredAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 24 · prototype

```
void UAnimGraphNode_BlendSpaceBase::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0998.md#sym-997559)

<a id="sym-999702"></a>

## UAnimGraphNode_BlendSpaceBase::PostProcessPinName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 25 · prototype

```
void UAnimGraphNode_BlendSpaceBase::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997560)

<a id="sym-999703"></a>

## UAnimGraphNode_BlendSpaceBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 26 · prototype

```
void UAnimGraphNode_BlendSpaceBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997561)

<a id="sym-999704"></a>

## UAnimGraphNode_BlendSpaceBase::GetAnimationAssetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 27 · function

```
TSubclassOf<UAnimationAsset> UAnimGraphNode_BlendSpaceBase::GetAnimationAssetClass() const
```

Возвращает результат UBlendSpace::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает UBlendSpace::StaticClass()
```

<a id="sym-999705"></a>

## UAnimGraphNode_BlendSpaceBase::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 28 · prototype

```
void UAnimGraphNode_BlendSpaceBase::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997562)

<a id="sym-999706"></a>

## UAnimGraphNode_BlendSpaceBase::GetBlendSpace

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 32 · function

```
UBlendSpace * UAnimGraphNode_BlendSpaceBase::GetBlendSpace() const
```

AST · строки 32–32

```
32 Возвращает Cast<UBlendSpace>(GetAnimationAsset())
```

<a id="sym-999707"></a>

## UAnimGraphNode_BlendSpaceBase::IsAimOffsetBlendSpace

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceBase.h, строка 35 · prototype

```
bool UAnimGraphNode_BlendSpaceBase::IsAimOffsetBlendSpace(const UClass * BlendSpaceClass)
```

[Разбор связанной реализации](symbols-0998.md#sym-997564)

Комментарий исходника

```
Util to determine is an asset class is an aim offset
```

<a id="sym-999708"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 23 · prototype

```
FText UAnimGraphNode_BlendSpaceEvaluator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997566)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999709"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 24 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997568)

<a id="sym-999710"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 25 · prototype

```
FText UAnimGraphNode_BlendSpaceEvaluator::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997567)

<a id="sym-999711"></a>

## UAnimGraphNode_BlendSpaceEvaluator::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 29 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997572)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999712"></a>

## UAnimGraphNode_BlendSpaceEvaluator::BakeDataDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 30 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997573)

<a id="sym-999713"></a>

## UAnimGraphNode_BlendSpaceEvaluator::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 32 · prototype

```
bool UAnimGraphNode_BlendSpaceEvaluator::DoesSupportTimeForTransitionGetter() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997578)

Комментарий исходника

```
Interface to support transition getter
```

<a id="sym-999714"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 33 · prototype

```
UAnimationAsset * UAnimGraphNode_BlendSpaceEvaluator::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997579)

<a id="sym-999715"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 34 · prototype

```
const TCHAR * UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyName() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997580)

<a id="sym-999716"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyStruct

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 35 · prototype

```
UScriptStruct * UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyStruct() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997581)

<a id="sym-999717"></a>

## UAnimGraphNode_BlendSpaceEvaluator::SupportsAssetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 36 · prototype

```
EAnimAssetHandlerType UAnimGraphNode_BlendSpaceEvaluator::SupportsAssetClass(const UClass * AssetClass) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997582)

<a id="sym-999718"></a>

## UAnimGraphNode_BlendSpaceEvaluator::OnOverrideAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 37 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997577)

<a id="sym-999719"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetNodeContextMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 41 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997574)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999720"></a>

## UAnimGraphNode_BlendSpaceEvaluator::SetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 45 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::SetAnimationAsset(UAnimationAsset * Asset)
```

[Разбор связанной реализации](symbols-0998.md#sym-997575)

Комментарий исходника

```
UAnimGraphNode_AssetPlayerBase interface
```

<a id="sym-999721"></a>

## UAnimGraphNode_BlendSpaceEvaluator::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 46 · prototype

```
void UAnimGraphNode_BlendSpaceEvaluator::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

[Разбор связанной реализации](symbols-0998.md#sym-997576)

<a id="sym-999722"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetNodeTitleForBlendSpace

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceEvaluator.h, строка 50 · prototype

```
FText UAnimGraphNode_BlendSpaceEvaluator::GetNodeTitleForBlendSpace(ENodeTitleType::Type TitleType,UBlendSpace * InBlendSpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-999723"></a>

## UAnimGraphNode_BlendSpaceGraph::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraph.h, строка 25 · prototype

```
UE_API FText UAnimGraphNode_BlendSpaceGraph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997583)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999724"></a>

## UAnimGraphNode_BlendSpaceGraph::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraph.h, строка 28 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraph::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997584)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999725"></a>

## UAnimGraphNode_BlendSpaceGraph::BakeDataDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraph.h, строка 31 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraph::BakeDataDuringCompilation(FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997589)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999726"></a>

## UAnimGraphNode_BlendSpaceGraphBase::UAnimGraphNode_BlendSpaceGraphBase

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 26 · prototype

```
UE_API UAnimGraphNode_BlendSpaceGraphBase::UAnimGraphNode_BlendSpaceGraphBase()
```

[Разбор связанной реализации](symbols-0998.md#sym-997590)

<a id="sym-999727"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetGraphs

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 29 · function

```
TArrayView<UEdGraph * const> UAnimGraphNode_BlendSpaceGraphBase::GetGraphs() const
```

AST · строки 29–29

```
29 Возвращает Graphs
```

<a id="sym-999728"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceGraph

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 32 · function

```
UBlendSpaceGraph * UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceGraph() const
```

AST · строки 32–32

```
32 Возвращает BlendSpaceGraph
```

<a id="sym-999729"></a>

## UAnimGraphNode_BlendSpaceGraphBase::AddGraph

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 35 · prototype

```
UE_API UAnimationBlendSpaceSampleGraph * UAnimGraphNode_BlendSpaceGraphBase::AddGraph(FName InSampleName,UAnimSequence * InSequence)
```

[Разбор связанной реализации](symbols-0998.md#sym-997618)

Комментарий исходника

```
Adds a new graph to the internal array
```

<a id="sym-999730"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetSampleIndex

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 38 · prototype

```
UE_API int32 UAnimGraphNode_BlendSpaceGraphBase::GetSampleIndex(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997617)

Комментарий исходника

```
Returns the sample index associated with the graph, or -1 if not found
```

<a id="sym-999731"></a>

## UAnimGraphNode_BlendSpaceGraphBase::RemoveGraph

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 41 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::RemoveGraph(int32 InSampleIndex)
```

[Разбор связанной реализации](symbols-0998.md#sym-997620)

Комментарий исходника

```
Removes the graph at the specified index
```

<a id="sym-999732"></a>

## UAnimGraphNode_BlendSpaceGraphBase::ReplaceGraph

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 44 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::ReplaceGraph(int32 InSampleIndex,UAnimSequence * InSequence)
```

[Разбор связанной реализации](symbols-0998.md#sym-997621)

Комментарий исходника

```
Replaces the graph at the specified index
```

<a id="sym-999733"></a>

## UAnimGraphNode_BlendSpaceGraphBase::SetupFromAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 47 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::SetupFromAsset(const FAssetData & InAssetData,bool bInIsTemplateNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997600)

Комментарий исходника

```
Setup this node from the specified asset
```

<a id="sym-999734"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PostPlacedNewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 50 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997614)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999735"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetSyncGroupName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 53 · prototype

```
UE_API FName UAnimGraphNode_BlendSpaceGraphBase::GetSyncGroupName() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997622)

Комментарий исходника

```
@return the sync group name assigned to this node
```

<a id="sym-999736"></a>

## UAnimGraphNode_BlendSpaceGraphBase::SetSyncGroupName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 56 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::SetSyncGroupName(FName InName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997623)

Комментарий исходника

```
Set the sync group name assigned to this node
```

<a id="sym-999737"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceGraphName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 60 · prototype

```
UE_API FString UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceGraphName() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997611)

Комментарий исходника

```
Get the name of the blendspace graph
```

<a id="sym-999738"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 63 · prototype

```
UE_API FString UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceName() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997612)

Комментарий исходника

```
Get the name of the blendspace
```

<a id="sym-999739"></a>

## UAnimGraphNode_BlendSpaceGraphBase::SetupFromClass

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 66 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::SetupFromClass(TSubclassOf<UBlendSpace> InBlendSpaceClass,bool bInIsTemplateNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997601)

Комментарий исходника

```
Setup this node from the specified class
```

<a id="sym-999740"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 89 · prototype

```
UE_API FText UAnimGraphNode_BlendSpaceGraphBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997591)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999741"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 90 · prototype

```
UE_API FLinearColor UAnimGraphNode_BlendSpaceGraphBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997592)

<a id="sym-999742"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetIconAndTint

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 91 · prototype

```
UE_API FSlateIcon UAnimGraphNode_BlendSpaceGraphBase::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997593)

<a id="sym-999743"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 92 · prototype

```
UE_API FText UAnimGraphNode_BlendSpaceGraphBase::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997594)

<a id="sym-999744"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 93 · prototype

```
UE_API UObject * UAnimGraphNode_BlendSpaceGraphBase::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997602)

<a id="sym-999745"></a>

## UAnimGraphNode_BlendSpaceGraphBase::JumpToDefinition

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 94 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997603)

<a id="sym-999746"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetSubGraphs

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 95 · prototype

```
UE_API TArray<UEdGraph * > UAnimGraphNode_BlendSpaceGraphBase::GetSubGraphs() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997605)

<a id="sym-999747"></a>

## UAnimGraphNode_BlendSpaceGraphBase::DestroyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 96 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::DestroyNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997606)

<a id="sym-999748"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnRenameNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 97 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997610)

<a id="sym-999749"></a>

## UAnimGraphNode_BlendSpaceGraphBase::MakeNameValidator

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 98 · prototype

```
UE_API TSharedPtr<INameValidatorInterface> UAnimGraphNode_BlendSpaceGraphBase::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997608)

<a id="sym-999750"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PostPasteNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 99 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::PostPasteNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997613)

<a id="sym-999751"></a>

## UAnimGraphNode_BlendSpaceGraphBase::CustomizePinData

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 100 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997615)

<a id="sym-999752"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PostProcessPinName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 101 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997616)

<a id="sym-999753"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 104 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997596)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999754"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 105 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997599)

<a id="sym-999755"></a>

## UAnimGraphNode_BlendSpaceGraphBase::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 106 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997604)

<a id="sym-999756"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetInputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 107 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997624)

<a id="sym-999757"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetRequiredExtensions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 108 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997625)

<a id="sym-999758"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PreloadRequiredAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 111 · prototype

```
UE_API void UAnimGraphNode_BlendSpaceGraphBase::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0998.md#sym-997607)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999759"></a>

## UAnimGraphNode_BlendSpaceGraphBase::IsActionFilteredOut

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 112 · prototype

```
UE_API bool UAnimGraphNode_BlendSpaceGraphBase::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-0998.md#sym-997626)

<a id="sym-999760"></a>

## UAnimGraphNode_BlendSpaceGraphBase::ExpandGraphAndProcessNodes

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 115 · prototype

```
UE_API UAnimGraphNode_Base * UAnimGraphNode_BlendSpaceGraphBase::ExpandGraphAndProcessNodes(UEdGraph * SourceGraph,UAnimGraphNode_Base * SourceRootNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997595)

Комментарий исходника

```
Helper function for compilation
```

<a id="sym-999761"></a>

## UAnimGraphNode_BlendSpaceGraphBase::AddGraphInternal

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceGraphBase.h, строка 118 · prototype

```
UE_API UAnimationBlendSpaceSampleGraph * UAnimGraphNode_BlendSpaceGraphBase::AddGraphInternal(FName InSampleName,UAnimSequence * InSequence)
```

[Разбор связанной реализации](symbols-0998.md#sym-997619)

Комментарий исходника

```
Helper function for AddGraph/ReplaceGraph - builds the new graph but doesn't add it to Graphs array.
```

<a id="sym-999762"></a>

## UAnimGraphNode_BlendSpacePlayer::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 24 · prototype

```
FText UAnimGraphNode_BlendSpacePlayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997628)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999763"></a>

## UAnimGraphNode_BlendSpacePlayer::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 28 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997629)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999764"></a>

## UAnimGraphNode_BlendSpacePlayer::BakeDataDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 29 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997630)

<a id="sym-999765"></a>

## UAnimGraphNode_BlendSpacePlayer::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 30 · prototype

```
bool UAnimGraphNode_BlendSpacePlayer::DoesSupportTimeForTransitionGetter() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997642)

<a id="sym-999766"></a>

## UAnimGraphNode_BlendSpacePlayer::GetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 31 · prototype

```
UAnimationAsset * UAnimGraphNode_BlendSpacePlayer::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997643)

<a id="sym-999767"></a>

## UAnimGraphNode_BlendSpacePlayer::GetTimePropertyName

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 32 · prototype

```
const TCHAR * UAnimGraphNode_BlendSpacePlayer::GetTimePropertyName() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997644)

<a id="sym-999768"></a>

## UAnimGraphNode_BlendSpacePlayer::GetTimePropertyStruct

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 33 · prototype

```
UScriptStruct * UAnimGraphNode_BlendSpacePlayer::GetTimePropertyStruct() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997645)

<a id="sym-999769"></a>

## UAnimGraphNode_BlendSpacePlayer::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 34 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997640)

<a id="sym-999770"></a>

## UAnimGraphNode_BlendSpacePlayer::ReplaceReferredAnimations

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 35 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

[Разбор связанной реализации](symbols-0998.md#sym-997641)

<a id="sym-999771"></a>

## UAnimGraphNode_BlendSpacePlayer::SupportsAssetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 36 · prototype

```
EAnimAssetHandlerType UAnimGraphNode_BlendSpacePlayer::SupportsAssetClass(const UClass * AssetClass) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997646)

<a id="sym-999772"></a>

## UAnimGraphNode_BlendSpacePlayer::OnOverrideAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 37 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997639)

<a id="sym-999773"></a>

## UAnimGraphNode_BlendSpacePlayer::GetNodeContextMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 41 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997631)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999774"></a>

## UAnimGraphNode_BlendSpacePlayer::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 42 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997632)

<a id="sym-999775"></a>

## UAnimGraphNode_BlendSpacePlayer::GetSignature

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 43 · prototype

```
FBlueprintNodeSignature UAnimGraphNode_BlendSpacePlayer::GetSignature() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997636)

<a id="sym-999776"></a>

## UAnimGraphNode_BlendSpacePlayer::SetAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 47 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::SetAnimationAsset(UAnimationAsset * Asset)
```

[Разбор связанной реализации](symbols-0998.md#sym-997637)

Комментарий исходника

```
UAnimGraphNode_AssetPlayerBase interface
```

<a id="sym-999777"></a>

## UAnimGraphNode_BlendSpacePlayer::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpacePlayer.h, строка 48 · prototype

```
void UAnimGraphNode_BlendSpacePlayer::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

[Разбор связанной реализации](symbols-0998.md#sym-997638)

<a id="sym-999778"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 20 · prototype

```
FLinearColor UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997647)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-999779"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 21 · prototype

```
FText UAnimGraphNode_BlendSpaceSampleResult::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997649)

<a id="sym-999780"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 22 · prototype

```
FText UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997648)

<a id="sym-999781"></a>

## UAnimGraphNode_BlendSpaceSampleResult::CanUserDeleteNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 23 · function

```
bool UAnimGraphNode_BlendSpaceSampleResult::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-999782"></a>

## UAnimGraphNode_BlendSpaceSampleResult::CanDuplicateNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 24 · function

```
bool UAnimGraphNode_BlendSpaceSampleResult::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-999783"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 25 · prototype

```
void UAnimGraphNode_BlendSpaceSampleResult::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997650)

<a id="sym-999784"></a>

## UAnimGraphNode_BlendSpaceSampleResult::IsNodeRootSet

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 26 · function

```
bool UAnimGraphNode_BlendSpaceSampleResult::IsNodeRootSet() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-999785"></a>

## UAnimGraphNode_BlendSpaceSampleResult::IsSinkNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 30 · function

```
bool UAnimGraphNode_BlendSpaceSampleResult::IsSinkNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-999786"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetInputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 31 · prototype

```
void UAnimGraphNode_BlendSpaceSampleResult::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997651)

<a id="sym-999787"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetProxyNodeForAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_BlendSpaceSampleResult.h, строка 32 · prototype

```
UAnimGraphNode_Base * UAnimGraphNode_BlendSpaceSampleResult::GetProxyNodeForAttributes() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997652)

<a id="sym-999788"></a>

## UAnimGraphNode_BoneDrivenController::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 35 · prototype

```
UE_API void UAnimGraphNode_BoneDrivenController::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997654)

Комментарий исходника

```
UObject interface
```

<a id="sym-999789"></a>

## UAnimGraphNode_BoneDrivenController::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 39 · prototype

```
UE_API FText UAnimGraphNode_BoneDrivenController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997656)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999790"></a>

## UAnimGraphNode_BoneDrivenController::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 40 · prototype

```
UE_API FText UAnimGraphNode_BoneDrivenController::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997655)

<a id="sym-999791"></a>

## UAnimGraphNode_BoneDrivenController::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 44 · prototype

```
UE_API void UAnimGraphNode_BoneDrivenController::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997659)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999792"></a>

## UAnimGraphNode_BoneDrivenController::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 45 · prototype

```
UE_API void UAnimGraphNode_BoneDrivenController::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997662)

<a id="sym-999793"></a>

## UAnimGraphNode_BoneDrivenController::Draw

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 49 · prototype

```
UE_API void UAnimGraphNode_BoneDrivenController::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997658)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999794"></a>

## UAnimGraphNode_BoneDrivenController::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 55 · prototype

```
UE_API FText UAnimGraphNode_BoneDrivenController::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997657)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase protected interface
```

<a id="sym-999795"></a>

## UAnimGraphNode_BoneDrivenController::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 56 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_BoneDrivenController::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 56–56

```
56 Возвращает &Node
```

<a id="sym-999796"></a>

## UAnimGraphNode_BoneDrivenController::AreNonCurveMappingValuesVisible

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 60 · prototype

```
UE_API EVisibility UAnimGraphNode_BoneDrivenController::AreNonCurveMappingValuesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997664)

Комментарий исходника

```
Should non-curve mapping values be shown (multiplier, range)?
```

<a id="sym-999797"></a>

## UAnimGraphNode_BoneDrivenController::AreRemappingValuesVisible

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 61 · prototype

```
UE_API EVisibility UAnimGraphNode_BoneDrivenController::AreRemappingValuesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997665)

<a id="sym-999798"></a>

## UAnimGraphNode_BoneDrivenController::AreTargetBonePropertiesVisible

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 64 · prototype

```
UE_API EVisibility UAnimGraphNode_BoneDrivenController::AreTargetBonePropertiesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997666)

Комментарий исходника

```
Should destination bone or morph target properties be visible
```

<a id="sym-999799"></a>

## UAnimGraphNode_BoneDrivenController::AreTargetCurvePropertiesVisible

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 65 · prototype

```
UE_API EVisibility UAnimGraphNode_BoneDrivenController::AreTargetCurvePropertiesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997667)

<a id="sym-999800"></a>

## UAnimGraphNode_BoneDrivenController::AddTripletPropertyRow

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 67 · prototype

```
UE_API void UAnimGraphNode_BoneDrivenController::AddTripletPropertyRow(const FText & Name,const FText & Tooltip,IDetailCategoryBuilder & Category,TSharedRef<IPropertyHandle> PropertyHandle,const FName XPropertyName,const FName YPropertyName,const FName ZPropertyName,TAttribute<EVisibility> VisibilityAttribute)
```

[Разбор связанной реализации](symbols-0998.md#sym-997660)

<a id="sym-999801"></a>

## UAnimGraphNode_BoneDrivenController::AddRangePropertyRow

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 68 · prototype

```
UE_API void UAnimGraphNode_BoneDrivenController::AddRangePropertyRow(const FText & Name,const FText & Tooltip,IDetailCategoryBuilder & Category,TSharedRef<IPropertyHandle> PropertyHandle,const FName MinPropertyName,const FName MaxPropertyName,TAttribute<EVisibility> VisibilityAttribute)
```

[Разбор связанной реализации](symbols-0998.md#sym-997661)

<a id="sym-999802"></a>

## UAnimGraphNode_BoneDrivenController::ComponentTypeToText

Source/Editor/AnimGraph/Public/AnimGraphNode_BoneDrivenController.h, строка 69 · prototype

```
UE_API FText UAnimGraphNode_BoneDrivenController::ComponentTypeToText(EComponentType::Type Component)
```

[Разбор связанной реализации](symbols-0998.md#sym-997663)

<a id="sym-999803"></a>

## UAnimGraphNode_CCDIK::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_CCDIK.h, строка 20 · prototype

```
FText UAnimGraphNode_CCDIK::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997670)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999804"></a>

## UAnimGraphNode_CCDIK::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_CCDIK.h, строка 24 · prototype

```
void UAnimGraphNode_CCDIK::CopyNodeDataToPreviewNode(FAnimNode_Base * AnimNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997671)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999805"></a>

## UAnimGraphNode_CCDIK::GetEditorMode

Source/Editor/AnimGraph/Public/AnimGraphNode_CCDIK.h, строка 25 · prototype

```
FEditorModeID UAnimGraphNode_CCDIK::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997672)

<a id="sym-999806"></a>

## UAnimGraphNode_CCDIK::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_CCDIK.h, строка 29 · prototype

```
void UAnimGraphNode_CCDIK::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997673)

Комментарий исходника

```
UObject interface
```

<a id="sym-999807"></a>

## UAnimGraphNode_CCDIK::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_CCDIK.h, строка 33 · prototype

```
FText UAnimGraphNode_CCDIK::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997669)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999808"></a>

## UAnimGraphNode_CCDIK::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_CCDIK.h, строка 34 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_CCDIK::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 34–34

```
34 Возвращает &Node
```

<a id="sym-999809"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_ComponentToLocalSpace.h, строка 20 · prototype

```
FLinearColor UAnimGraphNode_ComponentToLocalSpace::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997724)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999810"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_ComponentToLocalSpace.h, строка 21 · prototype

```
FText UAnimGraphNode_ComponentToLocalSpace::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997725)

<a id="sym-999811"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_ComponentToLocalSpace.h, строка 22 · prototype

```
FText UAnimGraphNode_ComponentToLocalSpace::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997726)

<a id="sym-999812"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_ComponentToLocalSpace.h, строка 23 · prototype

```
FText UAnimGraphNode_ComponentToLocalSpace::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997727)

<a id="sym-999813"></a>

## UAnimGraphNode_ComponentToLocalSpace::PostProcessPinName

Source/Editor/AnimGraph/Public/AnimGraphNode_ComponentToLocalSpace.h, строка 27 · prototype

```
void UAnimGraphNode_ComponentToLocalSpace::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997728)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999814"></a>

## UAnimGraphNode_Constraint::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 22 · prototype

```
UE_API FText UAnimGraphNode_Constraint::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997734)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999815"></a>

## UAnimGraphNode_Constraint::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 23 · prototype

```
UE_API FText UAnimGraphNode_Constraint::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997733)

<a id="sym-999816"></a>

## UAnimGraphNode_Constraint::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 27 · prototype

```
UE_API void UAnimGraphNode_Constraint::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997737)

Комментарий исходника

```
UObject interface
```

<a id="sym-999817"></a>

## UAnimGraphNode_Constraint::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 32 · prototype

```
UE_API void UAnimGraphNode_Constraint::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997731)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999818"></a>

## UAnimGraphNode_Constraint::PostProcessPinName

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 33 · prototype

```
UE_API void UAnimGraphNode_Constraint::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997738)

<a id="sym-999819"></a>

## UAnimGraphNode_Constraint::Draw

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 37 · prototype

```
UE_API void UAnimGraphNode_Constraint::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997736)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999820"></a>

## UAnimGraphNode_Constraint::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 38 · prototype

```
UE_API FText UAnimGraphNode_Constraint::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997732)

<a id="sym-999821"></a>

## UAnimGraphNode_Constraint::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Constraint.h, строка 39 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_Constraint::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 39–39

```
39 Возвращает &Node
```

<a id="sym-999822"></a>

## UAnimGraphNode_CopyBone::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBone.h, строка 22 · prototype

```
FText UAnimGraphNode_CopyBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997742)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999823"></a>

## UAnimGraphNode_CopyBone::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBone.h, строка 23 · prototype

```
FText UAnimGraphNode_CopyBone::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997741)

<a id="sym-999824"></a>

## UAnimGraphNode_CopyBone::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBone.h, строка 28 · prototype

```
FText UAnimGraphNode_CopyBone::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997740)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999825"></a>

## UAnimGraphNode_CopyBone::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBone.h, строка 29 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_CopyBone::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 29–29

```
29 Возвращает &Node
```

<a id="sym-999826"></a>

## UAnimGraphNode_CopyBoneDelta::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBoneDelta.h, строка 22 · prototype

```
FText UAnimGraphNode_CopyBoneDelta::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997746)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999827"></a>

## UAnimGraphNode_CopyBoneDelta::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBoneDelta.h, строка 23 · prototype

```
FText UAnimGraphNode_CopyBoneDelta::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997744)

<a id="sym-999828"></a>

## UAnimGraphNode_CopyBoneDelta::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBoneDelta.h, строка 29 · prototype

```
FText UAnimGraphNode_CopyBoneDelta::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997745)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999829"></a>

## UAnimGraphNode_CopyBoneDelta::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyBoneDelta.h, строка 31 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_CopyBoneDelta::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 31–34

```
33 Возвращает &Node
```

<a id="sym-999830"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyPoseFromMesh.h, строка 21 · prototype

```
FText UAnimGraphNode_CopyPoseFromMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997749)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999831"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyPoseFromMesh.h, строка 22 · prototype

```
FText UAnimGraphNode_CopyPoseFromMesh::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997748)

<a id="sym-999832"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyPoseFromMesh.h, строка 23 · prototype

```
FText UAnimGraphNode_CopyPoseFromMesh::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997750)

<a id="sym-999833"></a>

## UAnimGraphNode_CopyPoseFromMesh::UsingCopyPoseFromMesh

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyPoseFromMesh.h, строка 27 · function

```
bool UAnimGraphNode_CopyPoseFromMesh::UsingCopyPoseFromMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-999834"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_CopyPoseFromMesh.h, строка 28 · prototype

```
void UAnimGraphNode_CopyPoseFromMesh::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997751)

<a id="sym-999835"></a>

## UAnimGraphNode_CurveSource::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_CurveSource.h, строка 22 · prototype

```
FText UAnimGraphNode_CurveSource::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997753)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999836"></a>

## UAnimGraphNode_CurveSource::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_CurveSource.h, строка 23 · prototype

```
FText UAnimGraphNode_CurveSource::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997754)

<a id="sym-999837"></a>

## UAnimGraphNode_CurveSource::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_CurveSource.h, строка 27 · prototype

```
FString UAnimGraphNode_CurveSource::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997752)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999838"></a>

## UAnimGraphNode_CurveSource::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_CurveSource.h, строка 28 · prototype

```
void UAnimGraphNode_CurveSource::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997755)

<a id="sym-999839"></a>

## UAnimGraphNode_CustomProperty::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 28 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997756)

Комментарий исходника

```
UObject interface
```

<a id="sym-999840"></a>

## UAnimGraphNode_CustomProperty::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 29 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997757)

<a id="sym-999841"></a>

## UAnimGraphNode_CustomProperty::PostDuplicate

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 30 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0998.md#sym-997784)

<a id="sym-999842"></a>

## UAnimGraphNode_CustomProperty::CreateClassVariablesFromBlueprint

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 33 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::CreateClassVariablesFromBlueprint(IAnimBlueprintVariableCreationContext & InCreationContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997758)

Комментарий исходника

```
IClassVariableCreator interface
```

<a id="sym-999843"></a>

## UAnimGraphNode_CustomProperty::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 36 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997761)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-999844"></a>

## UAnimGraphNode_CustomProperty::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 37 · prototype

```
UE_API UObject * UAnimGraphNode_CustomProperty::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997768)

<a id="sym-999845"></a>

## UAnimGraphNode_CustomProperty::HasExternalDependencies

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 38 · prototype

```
UE_API bool UAnimGraphNode_CustomProperty::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997769)

<a id="sym-999846"></a>

## UAnimGraphNode_CustomProperty::PinConnectionListChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 39 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997783)

<a id="sym-999847"></a>

## UAnimGraphNode_CustomProperty::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 43 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997770)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999848"></a>

## UAnimGraphNode_CustomProperty::OnProcessDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 44 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997759)

<a id="sym-999849"></a>

## UAnimGraphNode_CustomProperty::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 45 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997760)

<a id="sym-999850"></a>

## UAnimGraphNode_CustomProperty::CreateCustomPins

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 46 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997771)

<a id="sym-999851"></a>

## UAnimGraphNode_CustomProperty::GetPinProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 47 · prototype

```
UE_API FProperty * UAnimGraphNode_CustomProperty::GetPinProperty(FName InPinName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997772)

<a id="sym-999852"></a>

## UAnimGraphNode_CustomProperty::IsPinBindable

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 48 · prototype

```
UE_API bool UAnimGraphNode_CustomProperty::IsPinBindable(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997773)

<a id="sym-999853"></a>

## UAnimGraphNode_CustomProperty::GetPinBindingInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 49 · prototype

```
UE_API bool UAnimGraphNode_CustomProperty::GetPinBindingInfo(FName InPinName,FName & OutBindingName,FProperty * & OutPinProperty,int32 & OutOptionalPinIndex) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997775)

<a id="sym-999854"></a>

## UAnimGraphNode_CustomProperty::HasBinding

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 50 · prototype

```
UE_API bool UAnimGraphNode_CustomProperty::HasBinding(FName InBindingName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997777)

<a id="sym-999855"></a>

## UAnimGraphNode_CustomProperty::GetInstancePinProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 53 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::GetInstancePinProperty(const IAnimBlueprintCompilationContext & InCompilationContext,UEdGraphPin * InInputPin,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-0998.md#sym-997762)

Комментарий исходника

```
Gets the property on InOwnerInstanceClass that corresponds to InInputPin
```

<a id="sym-999856"></a>

## UAnimGraphNode_CustomProperty::GetPinTargetVariableName

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 55 · prototype

```
UE_API FString UAnimGraphNode_CustomProperty::GetPinTargetVariableName(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997763)

Комментарий исходника

```
Gets the unique name for the property linked to a given pin
```

<a id="sym-999857"></a>

## UAnimGraphNode_CustomProperty::GetPinTargetVariableName

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 57 · prototype

```
UE_API FString UAnimGraphNode_CustomProperty::GetPinTargetVariableName(FName InPinName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997764)

Комментарий исходника

```
Gets the unique name for the property linked to a given pin name
```

<a id="sym-999858"></a>

## UAnimGraphNode_CustomProperty::GetTargetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 59 · prototype

```
UE_API UClass * UAnimGraphNode_CustomProperty::GetTargetClass() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997779)

Комментарий исходника

```
Gets Target Class this properties to link
```

<a id="sym-999859"></a>

## UAnimGraphNode_CustomProperty::GetTargetStruct

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 60 · function

```
UStruct * UAnimGraphNode_CustomProperty::GetTargetStruct() const
```

Возвращает результат GetTargetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает GetTargetClass()
```

<a id="sym-999860"></a>

## UAnimGraphNode_CustomProperty::AddSourceTargetProperties

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 62 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::AddSourceTargetProperties(const FName & InSourcePropertyName,const FName & InTargetPropertyName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997778)

Комментарий исходника

```
Add Source and Target Properties - Check FAnimNode_CustomProperty
```

<a id="sym-999861"></a>

## UAnimGraphNode_CustomProperty::GetTargetSkeletonClass

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 64 · prototype

```
UE_API UClass * UAnimGraphNode_CustomProperty::GetTargetSkeletonClass() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997780)

Комментарий исходника

```
Helper used to get the skeleton class we are targeting
```

<a id="sym-999862"></a>

## UAnimGraphNode_CustomProperty::GetTargetSkeletonStruct

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 65 · function

```
UStruct * UAnimGraphNode_CustomProperty::GetTargetSkeletonStruct() const
```

Возвращает результат GetTargetSkeletonClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает GetTargetSkeletonClass()
```

<a id="sym-999863"></a>

## UAnimGraphNode_CustomProperty::OnStructuralPropertyChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 69 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::OnStructuralPropertyChanged(IDetailLayoutBuilder * DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997781)

Комментарий исходника

```
----- UI CALLBACKS ----- //
User changed the instance class etc.
```

<a id="sym-999864"></a>

## UAnimGraphNode_CustomProperty::OnInstanceClassChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 71 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::OnInstanceClassChanged(IDetailLayoutBuilder * DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997767)

Комментарий исходника

```
User changed the instance class
```

<a id="sym-999865"></a>

## UAnimGraphNode_CustomProperty::GetPropertyTypeText

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 93 · prototype

```
UE_API FText UAnimGraphNode_CustomProperty::GetPropertyTypeText(FProperty * Property)
```

[Разбор связанной реализации](symbols-0998.md#sym-997766)

Комментарий исходника

```
Gets a property's type as FText (for UI)
```

<a id="sym-999866"></a>

## UAnimGraphNode_CustomProperty::GetCustomPropertyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 96 · prototype

```
FAnimNode_CustomProperty * UAnimGraphNode_CustomProperty::GetCustomPropertyNode()
```

Явное объявление · строки 96–96

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-999867"></a>

## UAnimGraphNode_CustomProperty::GetCustomPropertyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 97 · prototype

```
const FAnimNode_CustomProperty * UAnimGraphNode_CustomProperty::GetCustomPropertyNode() const
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-999868"></a>

## UAnimGraphNode_CustomProperty::IsStructuralProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 100 · function

```
bool UAnimGraphNode_CustomProperty::IsStructuralProperty(FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-999869"></a>

## UAnimGraphNode_CustomProperty::NeedsToSpecifyValidTargetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 103 · function

```
bool UAnimGraphNode_CustomProperty::NeedsToSpecifyValidTargetClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-999870"></a>

## UAnimGraphNode_CustomProperty::SetCustomPinVisibility

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 106 · prototype

```
UE_API void UAnimGraphNode_CustomProperty::SetCustomPinVisibility(bool bInVisible,int32 InOptionalPinIndex)
```

[Разбор связанной реализации](symbols-0998.md#sym-997782)

Комментарий исходника

```
Sets the visibility of the specified pin, reconstructs the node if it changes
```

<a id="sym-999871"></a>

## UAnimGraphNode_CustomProperty::GetPinTargetVariableNameBase

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomProperty.h, строка 109 · prototype

```
UE_API FString UAnimGraphNode_CustomProperty::GetPinTargetVariableNameBase(FName InPinName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997765)

Комментарий исходника

```
Helper function for GetPinTargetVariableName
```

<a id="sym-999872"></a>

## UAnimGraphNode_CustomTransitionResult::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomTransitionResult.h, строка 16 · prototype

```
FLinearColor UAnimGraphNode_CustomTransitionResult::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997787)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999873"></a>

## UAnimGraphNode_CustomTransitionResult::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomTransitionResult.h, строка 17 · prototype

```
FText UAnimGraphNode_CustomTransitionResult::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997788)

<a id="sym-999874"></a>

## UAnimGraphNode_CustomTransitionResult::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_CustomTransitionResult.h, строка 18 · prototype

```
FText UAnimGraphNode_CustomTransitionResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997789)

<a id="sym-999875"></a>

## UAnimGraphNode_DeadBlending::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 20 · prototype

```
void UAnimGraphNode_DeadBlending::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997790)

Комментарий исходника

```
UObject interface
```

<a id="sym-999876"></a>

## UAnimGraphNode_DeadBlending::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 23 · prototype

```
FLinearColor UAnimGraphNode_DeadBlending::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997791)

<a id="sym-999877"></a>

## UAnimGraphNode_DeadBlending::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 24 · prototype

```
FText UAnimGraphNode_DeadBlending::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997792)

<a id="sym-999878"></a>

## UAnimGraphNode_DeadBlending::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 25 · prototype

```
FText UAnimGraphNode_DeadBlending::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997793)

<a id="sym-999879"></a>

## UAnimGraphNode_DeadBlending::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 26 · prototype

```
FText UAnimGraphNode_DeadBlending::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997794)

<a id="sym-999880"></a>

## UAnimGraphNode_DeadBlending::GetInputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 27 · prototype

```
void UAnimGraphNode_DeadBlending::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997795)

<a id="sym-999881"></a>

## UAnimGraphNode_DeadBlending::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_DeadBlending.h, строка 28 · prototype

```
void UAnimGraphNode_DeadBlending::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997796)

<a id="sym-999882"></a>

## UAnimGraphNode_Fabrik::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 25 · prototype

```
void UAnimGraphNode_Fabrik::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997803)

Комментарий исходника

```
UObject interface
```

<a id="sym-999883"></a>

## UAnimGraphNode_Fabrik::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 29 · prototype

```
FText UAnimGraphNode_Fabrik::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997800)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999884"></a>

## UAnimGraphNode_Fabrik::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 33 · prototype

```
void UAnimGraphNode_Fabrik::CopyNodeDataToPreviewNode(FAnimNode_Base * AnimNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997801)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999885"></a>

## UAnimGraphNode_Fabrik::GetEditorMode

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 34 · prototype

```
FEditorModeID UAnimGraphNode_Fabrik::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997802)

<a id="sym-999886"></a>

## UAnimGraphNode_Fabrik::Draw

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 35 · prototype

```
void UAnimGraphNode_Fabrik::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997799)

<a id="sym-999887"></a>

## UAnimGraphNode_Fabrik::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 40 · prototype

```
FText UAnimGraphNode_Fabrik::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997798)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999888"></a>

## UAnimGraphNode_Fabrik::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_Fabrik.h, строка 41 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_Fabrik::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 41–41

```
41 Возвращает &Node
```

<a id="sym-999889"></a>

## UAnimGraphNode_HandIKRetargeting::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_HandIKRetargeting.h, строка 21 · prototype

```
FText UAnimGraphNode_HandIKRetargeting::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997807)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999890"></a>

## UAnimGraphNode_HandIKRetargeting::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_HandIKRetargeting.h, строка 22 · prototype

```
FText UAnimGraphNode_HandIKRetargeting::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997806)

<a id="sym-999891"></a>

## UAnimGraphNode_HandIKRetargeting::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_HandIKRetargeting.h, строка 27 · prototype

```
FText UAnimGraphNode_HandIKRetargeting::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997805)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999892"></a>

## UAnimGraphNode_HandIKRetargeting::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_HandIKRetargeting.h, строка 28 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_HandIKRetargeting::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 28–28

```
28 Возвращает &Node
```

<a id="sym-999893"></a>

## UAnimGraphNode_IdentityPose::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_IdentityPose.h, строка 16 · prototype

```
FText UAnimGraphNode_IdentityPose::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997809)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999894"></a>

## UAnimGraphNode_IdentityPose::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_IdentityPose.h, строка 17 · prototype

```
FText UAnimGraphNode_IdentityPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997810)

<a id="sym-999895"></a>

## UAnimGraphNode_Inertialization::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_Inertialization.h, строка 19 · prototype

```
FLinearColor UAnimGraphNode_Inertialization::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997811)

<a id="sym-999896"></a>

## UAnimGraphNode_Inertialization::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_Inertialization.h, строка 20 · prototype

```
FText UAnimGraphNode_Inertialization::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997812)

<a id="sym-999897"></a>

## UAnimGraphNode_Inertialization::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_Inertialization.h, строка 21 · prototype

```
FText UAnimGraphNode_Inertialization::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997813)

<a id="sym-999898"></a>

## UAnimGraphNode_Inertialization::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_Inertialization.h, строка 22 · prototype

```
FText UAnimGraphNode_Inertialization::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997814)

<a id="sym-999899"></a>

## UAnimGraphNode_Inertialization::GetInputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_Inertialization.h, строка 23 · prototype

```
void UAnimGraphNode_Inertialization::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997815)

<a id="sym-999900"></a>

## UAnimGraphNode_Inertialization::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_Inertialization.h, строка 24 · prototype

```
void UAnimGraphNode_Inertialization::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997816)

<a id="sym-999901"></a>

## UAnimGraphNode_LayeredBoneBlend::AddPinToBlendByFilter

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 21 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::AddPinToBlendByFilter()
```

[Разбор связанной реализации](symbols-0998.md#sym-997825)

Комментарий исходника

```
Adds a new pose pin
@TODO: Generalize this behavior (returning a list of actions/delegates maybe?)
```

<a id="sym-999902"></a>

## UAnimGraphNode_LayeredBoneBlend::RemovePinFromBlendByFilter

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 22 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::RemovePinFromBlendByFilter(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997826)

<a id="sym-999903"></a>

## UAnimGraphNode_LayeredBoneBlend::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 25 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997829)

Комментарий исходника

```
UObject interface
```

<a id="sym-999904"></a>

## UAnimGraphNode_LayeredBoneBlend::PostLoad

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 26 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::PostLoad()
```

[Разбор связанной реализации](symbols-0998.md#sym-997830)

<a id="sym-999905"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 30 · prototype

```
FLinearColor UAnimGraphNode_LayeredBoneBlend::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997818)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999906"></a>

## UAnimGraphNode_LayeredBoneBlend::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 31 · prototype

```
FText UAnimGraphNode_LayeredBoneBlend::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997819)

<a id="sym-999907"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 32 · prototype

```
FText UAnimGraphNode_LayeredBoneBlend::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997820)

<a id="sym-999908"></a>

## UAnimGraphNode_LayeredBoneBlend::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 33 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997821)

<a id="sym-999909"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeContextMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 37 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997827)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999910"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 41 · prototype

```
FString UAnimGraphNode_LayeredBoneBlend::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997822)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999911"></a>

## UAnimGraphNode_LayeredBoneBlend::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 42 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997823)

<a id="sym-999912"></a>

## UAnimGraphNode_LayeredBoneBlend::PreloadRequiredAssets

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 43 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0998.md#sym-997824)

<a id="sym-999913"></a>

## UAnimGraphNode_LayeredBoneBlend::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_LayeredBoneBlend.h, строка 48 · prototype

```
void UAnimGraphNode_LayeredBoneBlend::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997828)

Комментарий исходника

```
Gives each visual node a chance to validate that they are still valid in the context of the compiled class, giving a last shot at error or warning generation after primary compilation is finished
```

<a id="sym-999914"></a>

## UAnimGraphNode_LegIK::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_LegIK.h, строка 22 · prototype

```
FText UAnimGraphNode_LegIK::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997834)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-999915"></a>

## UAnimGraphNode_LegIK::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_LegIK.h, строка 23 · prototype

```
FText UAnimGraphNode_LegIK::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997833)

<a id="sym-999916"></a>

## UAnimGraphNode_LegIK::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_LegIK.h, строка 24 · prototype

```
void UAnimGraphNode_LegIK::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997835)

<a id="sym-999917"></a>

## UAnimGraphNode_LegIK::GetControllerDescription

Source/Editor/AnimGraph/Public/AnimGraphNode_LegIK.h, строка 32 · prototype

```
FText UAnimGraphNode_LegIK::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997832)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-999918"></a>

## UAnimGraphNode_LegIK::GetNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LegIK.h, строка 33 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_LegIK::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 33–33

```
33 Возвращает &Node
```

<a id="sym-999919"></a>

## UAnimGraphNode_LinkedAnimGraph::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 24 · prototype

```
void UAnimGraphNode_LinkedAnimGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997845)

Комментарий исходника

```
Begin UObject
```

<a id="sym-999920"></a>

## UAnimGraphNode_LinkedAnimGraph::PostPasteNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 27 · prototype

```
void UAnimGraphNode_LinkedAnimGraph::PostPasteNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997836)

Комментарий исходника

```
Begin UEdGraphNode
```

<a id="sym-999921"></a>

## UAnimGraphNode_LinkedAnimGraph::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 30 · prototype

```
void UAnimGraphNode_LinkedAnimGraph::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997839)

Комментарий исходника

```
Begin UK2Node
```

<a id="sym-999922"></a>

## UAnimGraphNode_LinkedAnimGraph::IsActionFilteredOut

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 31 · prototype

```
bool UAnimGraphNode_LinkedAnimGraph::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-0998.md#sym-997844)

<a id="sym-999923"></a>

## UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 34 · prototype

```
FAnimNode_CustomProperty * UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997846)

Комментарий исходника

```
Begin UAnimGraphNode_CustomProperty
```

<a id="sym-999924"></a>

## UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 35 · prototype

```
const FAnimNode_CustomProperty * UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997847)

<a id="sym-999925"></a>

## UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 38 · prototype

```
FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997848)

Комментарий исходника

```
Begin UAnimGraphNode_LinkedAnimGraphBase
```

<a id="sym-999926"></a>

## UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 39 · prototype

```
const FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997849)

<a id="sym-999927"></a>

## UAnimGraphNode_LinkedAnimGraph::GetExternalGraphs

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 42 · prototype

```
TArray<UEdGraph * > UAnimGraphNode_LinkedAnimGraph::GetExternalGraphs() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997837)

Комментарий исходника

```
IK2Node_ExternalGraphInterface interface
```

<a id="sym-999928"></a>

## UAnimGraphNode_LinkedAnimGraph::SetupFromAsset

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraph.h, строка 46 · prototype

```
void UAnimGraphNode_LinkedAnimGraph::SetupFromAsset(const FAssetData & InAssetData,bool bInIsTemplateNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997838)

Комментарий исходника

```
Setup the node from a specified anim BP
```

<a id="sym-999929"></a>

## UAnimGraphNode_LinkedAnimGraphBase::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 28 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997850)

Комментарий исходника

```
UObject interface
```

<a id="sym-999930"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 31 · prototype

```
FLinearColor UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997852)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-999931"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetIconAndTint

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 32 · prototype

```
FSlateIcon UAnimGraphNode_LinkedAnimGraphBase::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997853)

<a id="sym-999932"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 33 · prototype

```
FText UAnimGraphNode_LinkedAnimGraphBase::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997854)

<a id="sym-999933"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetMenuCategory

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 34 · prototype

```
FText UAnimGraphNode_LinkedAnimGraphBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997855)

<a id="sym-999934"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 35 · prototype

```
FText UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997856)

<a id="sym-999935"></a>

## UAnimGraphNode_LinkedAnimGraphBase::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 36 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997857)

<a id="sym-999936"></a>

## UAnimGraphNode_LinkedAnimGraphBase::CreateOutputPins

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 37 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::CreateOutputPins()
```

[Разбор связанной реализации](symbols-0998.md#sym-997858)

<a id="sym-999937"></a>

## UAnimGraphNode_LinkedAnimGraphBase::PostEditChangeProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 38 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0998.md#sym-997860)

<a id="sym-999938"></a>

## UAnimGraphNode_LinkedAnimGraphBase::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 39 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997863)

<a id="sym-999939"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetLinkIDLocation

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 43 · prototype

```
FPoseLinkMappingRecord UAnimGraphNode_LinkedAnimGraphBase::GetLinkIDLocation(const UScriptStruct * NodeType,UEdGraphPin * SourcePin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997870)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999940"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 44 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997871)

<a id="sym-999941"></a>

## UAnimGraphNode_LinkedAnimGraphBase::ShouldShowAttributesOnPins

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 45 · function

```
bool UAnimGraphNode_LinkedAnimGraphBase::ShouldShowAttributesOnPins() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-999942"></a>

## UAnimGraphNode_LinkedAnimGraphBase::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 46 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997873)

<a id="sym-999943"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetRequiredExtensions

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 47 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997874)

<a id="sym-999944"></a>

## UAnimGraphNode_LinkedAnimGraphBase::IsStructuralProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 50 · prototype

```
bool UAnimGraphNode_LinkedAnimGraphBase::IsStructuralProperty(FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997865)

Комментарий исходника

```
UAnimGraphNode_CustomProperty interface
```

<a id="sym-999945"></a>

## UAnimGraphNode_LinkedAnimGraphBase::NeedsToSpecifyValidTargetClass

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 51 · function

```
bool UAnimGraphNode_LinkedAnimGraphBase::NeedsToSpecifyValidTargetClass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-999946"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 54 · prototype

```
FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimGraphBase::GetLinkedAnimGraphNode()
```

Явное объявление · строки 54–54

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-999947"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 55 · prototype

```
const FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimGraphBase::GetLinkedAnimGraphNode() const
```

Явное объявление · строки 55–55

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-999948"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetEventNodeAction

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 58 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UAnimGraphNode_LinkedAnimGraphBase::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-0998.md#sym-997875)

Комментарий исходника

```
IK2Node_EventNodeInterface interface
```

<a id="sym-999949"></a>

## UAnimGraphNode_LinkedAnimGraphBase::AllocatePoseLinks

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 64 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::AllocatePoseLinks()
```

[Разбор связанной реализации](symbols-0998.md#sym-997851)

Комментарий исходника

```
Called pre-compilation to allocate pose links
```

<a id="sym-999950"></a>

## UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 67 · prototype

```
bool UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop()
```

[Разбор связанной реализации](symbols-0998.md#sym-997861)

Комментарий исходника

```
Finds out whether there is a loop in the graph formed by linked instances from this node
```

<a id="sym-999951"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GenerateExposedPinsDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 70 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::GenerateExposedPinsDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997864)

Комментарий исходника

```
Generates widgets for exposing/hiding Pins for this node using the provided detail builder
```

<a id="sym-999952"></a>

## UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop_Recursive

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 76 · prototype

```
bool UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop_Recursive(UAnimGraphNode_LinkedAnimGraphBase * CurrNode,TArray<FGuid> & VisitedNodes,TArray<FGuid> & NodeStack)
```

[Разбор связанной реализации](symbols-0998.md#sym-997862)

Комментарий исходника

```
Finds out whether there is a loop in the graph formed by linked instances from CurrNode, used by HasInstanceLoop. VisitedNodes and NodeStack are required
to track the graph links
VisitedNodes - Node we have searched the links of, so we don't do it twice
NodeStack - The currently considered chain of nodes. If a loop is detected this will contain the chain that causes the loop
```

<a id="sym-999953"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetCurrentInstanceBlueprintPath

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 81 · prototype

```
FString UAnimGraphNode_LinkedAnimGraphBase::GetCurrentInstanceBlueprintPath() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997866)

Комментарий исходника

```
Gets path to the currently selected instance class' blueprint
```

<a id="sym-999954"></a>

## UAnimGraphNode_LinkedAnimGraphBase::OnShouldFilterInstanceBlueprint

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 83 · prototype

```
bool UAnimGraphNode_LinkedAnimGraphBase::OnShouldFilterInstanceBlueprint(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997867)

Комментарий исходника

```
Filter callback for blueprints (only accept matching skeletons/interfaces)
```

<a id="sym-999955"></a>

## UAnimGraphNode_LinkedAnimGraphBase::OnSetInstanceBlueprint

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 85 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::OnSetInstanceBlueprint(const FAssetData & AssetData,IDetailLayoutBuilder * InDetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997868)

Комментарий исходника

```
Instance blueprint was changed by user
```

<a id="sym-999956"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetDefaultNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 88 · prototype

```
FLinearColor UAnimGraphNode_LinkedAnimGraphBase::GetDefaultNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997869)

<a id="sym-999957"></a>

## UAnimGraphNode_LinkedAnimGraphBase::HandleFunctionReferenceChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 91 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::HandleFunctionReferenceChanged(FName InNewName)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-999958"></a>

## UAnimGraphNode_LinkedAnimGraphBase::IterateFunctionParameters

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimGraphBase.h, строка 94 · prototype

```
void UAnimGraphNode_LinkedAnimGraphBase::IterateFunctionParameters(UFunction * InFunction,TFunctionRef<void (const FName &,const FEdGraphPinType &)> InFunc) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997876)

Комментарий исходника

```
Helper func for generating pins
```

<a id="sym-999959"></a>

## UAnimGraphNode_LinkedAnimLayer::Serialize

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 33 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0998.md#sym-997878)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-999960"></a>

## UAnimGraphNode_LinkedAnimLayer::GetTooltipText

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 36 · prototype

```
FText UAnimGraphNode_LinkedAnimLayer::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997881)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-999961"></a>

## UAnimGraphNode_LinkedAnimLayer::GetIconAndTint

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 37 · prototype

```
FSlateIcon UAnimGraphNode_LinkedAnimLayer::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997880)

<a id="sym-999962"></a>

## UAnimGraphNode_LinkedAnimLayer::GetNodeTitle

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 38 · prototype

```
FText UAnimGraphNode_LinkedAnimLayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997883)

<a id="sym-999963"></a>

## UAnimGraphNode_LinkedAnimLayer::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 39 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997884)

<a id="sym-999964"></a>

## UAnimGraphNode_LinkedAnimLayer::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 40 · prototype

```
UObject * UAnimGraphNode_LinkedAnimLayer::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997892)

<a id="sym-999965"></a>

## UAnimGraphNode_LinkedAnimLayer::JumpToDefinition

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 41 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997893)

<a id="sym-999966"></a>

## UAnimGraphNode_LinkedAnimLayer::HasExternalDependencies

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 42 · prototype

```
bool UAnimGraphNode_LinkedAnimLayer::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997894)

<a id="sym-999967"></a>

## UAnimGraphNode_LinkedAnimLayer::ReconstructNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 43 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::ReconstructNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997879)

<a id="sym-999968"></a>

## UAnimGraphNode_LinkedAnimLayer::GetMenuActions

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 47 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997921)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-999969"></a>

## UAnimGraphNode_LinkedAnimLayer::IsActionFilteredOut

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 48 · prototype

```
bool UAnimGraphNode_LinkedAnimLayer::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-0998.md#sym-997925)

<a id="sym-999970"></a>

## UAnimGraphNode_LinkedAnimLayer::CustomizeDetails

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 51 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997895)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999971"></a>

## UAnimGraphNode_LinkedAnimLayer::UpdateGuidForLayer

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 54 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::UpdateGuidForLayer()
```

[Разбор связанной реализации](symbols-0998.md#sym-997911)

Комментарий исходника

```
Optionally updates layer GUID if it is invalid
```

<a id="sym-999972"></a>

## UAnimGraphNode_LinkedAnimLayer::SetLayerName

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 57 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::SetLayerName(FName InName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997912)

Комментарий исходника

```
Sets the name of the layer we refer to
```

<a id="sym-999973"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLayerName

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 60 · prototype

```
FName UAnimGraphNode_LinkedAnimLayer::GetLayerName() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997913)

Комментарий исходника

```
Gets the name of the layer we refer to
```

<a id="sym-999974"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkTarget

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 63 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::GetLinkTarget(UObject * & OutTargetGraph,UBlueprint * & OutTargetBlueprint) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997888)

<a id="sym-999975"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLayerNames

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 67 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::GetLayerNames(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

[Разбор связанной реализации](symbols-0998.md#sym-997905)

Комментарий исходника

```
----- UI CALLBACKS ----- //
Handlers for layer combo
```

<a id="sym-999976"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLayerNameString

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 68 · prototype

```
FString UAnimGraphNode_LinkedAnimLayer::GetLayerNameString() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997906)

<a id="sym-999977"></a>

## UAnimGraphNode_LinkedAnimLayer::OnLayerChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 69 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::OnLayerChanged(IDetailLayoutBuilder * DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997915)

<a id="sym-999978"></a>

## UAnimGraphNode_LinkedAnimLayer::HasAvailableLayers

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 70 · prototype

```
bool UAnimGraphNode_LinkedAnimLayer::HasAvailableLayers() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997916)

<a id="sym-999979"></a>

## UAnimGraphNode_LinkedAnimLayer::HasValidNonSelfLayer

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 71 · prototype

```
bool UAnimGraphNode_LinkedAnimLayer::HasValidNonSelfLayer() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997917)

<a id="sym-999980"></a>

## UAnimGraphNode_LinkedAnimLayer::HandleSetObjectBeingDebugged

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 72 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::HandleSetObjectBeingDebugged(UObject * InDebugObj)
```

[Разбор связанной реализации](symbols-0998.md#sym-997918)

<a id="sym-999981"></a>

## UAnimGraphNode_LinkedAnimLayer::HandleInstanceChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 73 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::HandleInstanceChanged()
```

[Разбор связанной реализации](symbols-0998.md#sym-997919)

<a id="sym-999982"></a>

## UAnimGraphNode_LinkedAnimLayer::GetPinProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 77 · prototype

```
FProperty * UAnimGraphNode_LinkedAnimLayer::GetPinProperty(FName InPinName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997904)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-999983"></a>

## UAnimGraphNode_LinkedAnimLayer::CreateCustomPins

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 78 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997902)

<a id="sym-999984"></a>

## UAnimGraphNode_LinkedAnimLayer::GetCustomPropertyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 81 · function

```
FAnimNode_CustomProperty * UAnimGraphNode_LinkedAnimLayer::GetCustomPropertyNode()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 81–81

```
81 Возвращает &Node
```

<a id="sym-999985"></a>

## UAnimGraphNode_LinkedAnimLayer::GetCustomPropertyNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 82 · function

```
const FAnimNode_CustomProperty * UAnimGraphNode_LinkedAnimLayer::GetCustomPropertyNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 82–82

```
82 Возвращает &Node
```

<a id="sym-999986"></a>

## UAnimGraphNode_LinkedAnimLayer::GetTargetSkeletonClass

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 83 · prototype

```
UClass * UAnimGraphNode_LinkedAnimLayer::GetTargetSkeletonClass() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997909)

<a id="sym-999987"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 86 · prototype

```
FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode()
```

[Разбор связанной реализации](symbols-0998.md#sym-997926)

Комментарий исходника

```
Begin UAnimGraphNode_LinkedAnimGraphBase
```

<a id="sym-999988"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 87 · prototype

```
const FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997927)

<a id="sym-999989"></a>

## UAnimGraphNode_LinkedAnimLayer::OnShouldFilterInstanceBlueprint

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 88 · prototype

```
bool UAnimGraphNode_LinkedAnimLayer::OnShouldFilterInstanceBlueprint(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997900)

<a id="sym-999990"></a>

## UAnimGraphNode_LinkedAnimLayer::GetCurrentInstanceBlueprintPath

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 89 · prototype

```
FString UAnimGraphNode_LinkedAnimLayer::GetCurrentInstanceBlueprintPath() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997901)

<a id="sym-999991"></a>

## UAnimGraphNode_LinkedAnimLayer::IsStructuralProperty

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 90 · prototype

```
bool UAnimGraphNode_LinkedAnimLayer::IsStructuralProperty(FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997907)

<a id="sym-999992"></a>

## UAnimGraphNode_LinkedAnimLayer::GetDefaultNodeTitleColor

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 91 · prototype

```
FLinearColor UAnimGraphNode_LinkedAnimLayer::GetDefaultNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997908)

<a id="sym-999993"></a>

## UAnimGraphNode_LinkedAnimLayer::HandleFunctionReferenceChanged

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 92 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::HandleFunctionReferenceChanged(FName InNewName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997928)

<a id="sym-999994"></a>

## UAnimGraphNode_LinkedAnimLayer::GetInterfaceForLayer

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 97 · prototype

```
TSubclassOf<UInterface> UAnimGraphNode_LinkedAnimLayer::GetInterfaceForLayer() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997910)

Комментарий исходника

```
Helper function to get the interface currently in use by the selected layer
```

<a id="sym-999995"></a>

## UAnimGraphNode_LinkedAnimLayer::GetGuidForLayer

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 100 · prototype

```
FGuid UAnimGraphNode_LinkedAnimLayer::GetGuidForLayer() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997914)

Комментарий исходника

```
Helper function to get the interface graph GUID currently in use by the selected layer
```

<a id="sym-999996"></a>

## UAnimGraphNode_LinkedAnimLayer::GetPreviewNode

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 103 · prototype

```
FAnimNode_LinkedAnimLayer * UAnimGraphNode_LinkedAnimLayer::GetPreviewNode() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997882)

Комментарий исходника

```
Get the preview node, if any, when instanced in an animation blueprint and debugged
```

<a id="sym-999997"></a>

## UAnimGraphNode_LinkedAnimLayer::SetupFromLayerId

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 106 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::SetupFromLayerId(FName InLayerId)
```

[Разбор связанной реализации](symbols-0998.md#sym-997920)

Комментарий исходника

```
Helper function to setup a newly spawned node
```

<a id="sym-999998"></a>

## UAnimGraphNode_LinkedAnimLayer::ValidateCircularRefAndNesting

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedAnimLayer.h, строка 109 · prototype

```
void UAnimGraphNode_LinkedAnimLayer::ValidateCircularRefAndNesting(const UEdGraph * CurrentGraph,const TArray<UEdGraph * > & AllGraphs,TArray<const UEdGraph * > GraphStack,bool bWithinLinkedLayerGraph,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0998.md#sym-997886)

Комментарий исходника

```
Used during compilation to check if the blueprint structure causes any circular references or nested linked layer nodes
```

<a id="sym-999999"></a>

## FAnimBlueprintFunctionPinInfo::FAnimBlueprintFunctionPinInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedInputPose.h, строка 24 · function

```
FAnimBlueprintFunctionPinInfo::FAnimBlueprintFunctionPinInfo()
```

AST · строки 24–28

```
25 Инициализирует — : Name(NAME_None)
27 Вызывает Type.ResetToDefaults()
```

<a id="sym-1000000"></a>

## FAnimBlueprintFunctionPinInfo::FAnimBlueprintFunctionPinInfo

Source/Editor/AnimGraph/Public/AnimGraphNode_LinkedInputPose.h, строка 30 · function

```
FAnimBlueprintFunctionPinInfo::FAnimBlueprintFunctionPinInfo(const FName & InName,const FEdGraphPinType & InType)
```

AST · строки 30–34

```
31 Инициализирует — : Name(InName) , Type(InType)
33 Пустое тело функции.
```

