# Записи 1281001–1282000

[По модулям](README.md) · [Предыдущий том](symbols-1281.md) · [Следующий том](symbols-1283.md)

<a id="sym-1281001"></a>

## FNavigationRelevantData::IsPendingLazyModifiersGathering

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 116 · function

```
bool FNavigationRelevantData::IsPendingLazyModifiersGathering() const
```

AST · строки 116–116

```
116 Возвращает bPendingLazyModifiersGathering
```

<a id="sym-1281002"></a>

## FNavigationRelevantData::IsPendingChildLazyModifiersGathering

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 117 · function

```
bool FNavigationRelevantData::IsPendingChildLazyModifiersGathering() const
```

AST · строки 117–117

```
117 Возвращает bPendingChildLazyModifiersGathering
```

<a id="sym-1281003"></a>

## FNavigationRelevantData::NeedAnyPendingLazyModifiersGathering

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 118 · function

```
bool FNavigationRelevantData::NeedAnyPendingLazyModifiersGathering() const
```

AST · строки 118–118

```
118 Возвращает bPendingLazyModifiersGathering || bPendingChildLazyModifiersGathering
```

<a id="sym-1281004"></a>

## FNavigationRelevantData::SupportsGatheringGeometrySlices

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 119 · function

```
bool FNavigationRelevantData::SupportsGatheringGeometrySlices() const
```

AST · строки 119–119

```
119 Возвращает bSupportsGatheringGeometrySlices
```

<a id="sym-1281005"></a>

## FNavigationRelevantData::ShouldSkipDirtyAreaOnAddOrRemove

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 125 · function

```
bool FNavigationRelevantData::ShouldSkipDirtyAreaOnAddOrRemove() const
```

AST · строки 125–125

```
125 Возвращает bShouldSkipDirtyAreaOnAddOrRemove
```

<a id="sym-1281006"></a>

## FNavigationRelevantData::IsEmpty

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 127 · function

```
bool FNavigationRelevantData::IsEmpty() const
```

AST · строки 127–127

```
127 Возвращает !HasGeometry() && !HasModifiers()
```

<a id="sym-1281007"></a>

## FNavigationRelevantData::GetAllocatedSize

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 128 · function

```
SIZE_T FNavigationRelevantData::GetAllocatedSize() const
```

AST · строки 128–128

```
128 Возвращает CollisionData.GetAllocatedSize() + VoxelData.GetAllocatedSize() + Modifiers.GetAllocatedSize()
```

<a id="sym-1281008"></a>

## FNavigationRelevantData::GetGeometryAllocatedSize

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 129 · function

```
SIZE_T FNavigationRelevantData::GetGeometryAllocatedSize() const
```

AST · строки 129–129

```
129 Возвращает CollisionData.GetAllocatedSize() + VoxelData.GetAllocatedSize()
```

<a id="sym-1281009"></a>

## FNavigationRelevantData::GetDirtyFlag

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 130 · function

```
ENavigationDirtyFlag FNavigationRelevantData::GetDirtyFlag() const
```

AST · строки 130–145

```
132 Объявляет — const bool bSetGeometryFlag = HasGeometry() || IsPendingLazyGeometryGathering() || Modifiers.GetFillCollisionUnderneathForNavmesh() || Modifiers.GetMaskFillCollisionUnderneathForNavmesh() || (Modifiers.GetNavMeshResolution() != ENavigationDataResolution::Invalid);
136 Возвращает (bSetGeometryFlag ? ENavigationDirtyFlag::Geometry : ENavigationDirtyFlag::None) | ((HasDynamicModifiers() || NeedAnyPendingLazyModifiersGathering()) ? ENavigationDirtyFlag::DynamicModifier : ENavigationDirtyFlag::None) | (Modifiers.HasAgentHeightAdjust() ? ENavigationDirtyFlag::UseAgentHeight : ENavigationDirtyFlag::None)
```

<a id="sym-1281010"></a>

## FNavigationRelevantData::GetModifierForAgent

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 147 · prototype

```
FCompositeNavModifier FNavigationRelevantData::GetModifierForAgent(const FNavAgentProperties * NavAgent=nullptr) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311513)

<a id="sym-1281011"></a>

## FNavigationRelevantData::HasPerInstanceTransforms

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 149 · prototype

```
bool FNavigationRelevantData::HasPerInstanceTransforms() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311514)

<a id="sym-1281012"></a>

## FNavigationRelevantData::IsMatchingFilter

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 150 · prototype

```
bool FNavigationRelevantData::IsMatchingFilter(const FNavigationRelevantDataFilter & Filter) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311515)

<a id="sym-1281013"></a>

## FNavigationRelevantData::Shrink

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 151 · prototype

```
void FNavigationRelevantData::Shrink()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311516)

<a id="sym-1281014"></a>

## FNavigationRelevantData::IsCollisionDataValid

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 152 · prototype

```
bool FNavigationRelevantData::IsCollisionDataValid() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311517)

<a id="sym-1281015"></a>

## FNavigationRelevantData::ValidateAndShrink

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 154 · function

```
void FNavigationRelevantData::ValidateAndShrink()
```

AST · строки 154–164

```
156 Если (IsCollisionDataValid())
158   Вызывает Shrink()
160 Иначе
162   Вызывает CollisionData.Empty()
```

<a id="sym-1281016"></a>

## FNavigationRelevantData::GetOwner

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 167 · prototype

```
const UObject * FNavigationRelevantData::GetOwner() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311553)

<a id="sym-1281017"></a>

## FNavigationRelevantData::GetOwnerPtr

Source/Runtime/Engine/Classes/AI/Navigation/NavigationRelevantData.h, строка 170 · prototype

```
TWeakObjectPtr<UObject> FNavigationRelevantData::GetOwnerPtr() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311554)

<a id="sym-1281018"></a>

## FNavigationSystem::InvalidBoundingBox

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 38 · prototype

```
FBox FNavigationSystem::InvalidBoundingBox(ForceInit,UE::Math::TBoxConstInit{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1281019"></a>

## FNavigationSystem::IsValidLocation

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 42 · function

```
bool FNavigationSystem::IsValidLocation(const FVector & TestLocation)
```

Результат определяет оператор != для левого операнда TestLocation и правого операнда InvalidLocation.

AST · строки 42–45

```
44 Возвращает TestLocation != InvalidLocation
```

<a id="sym-1281020"></a>

## FNavigationSystem::BoxesAreSame

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 47 · function

```
bool FNavigationSystem::BoxesAreSame(const FBox & A,const FBox & B)
```

AST · строки 47–50

```
49 Возвращает FVector::PointsAreSame(A.Min, B.Min) && FVector::PointsAreSame(A.Max, B.Max)
```

<a id="sym-1281021"></a>

## FNavigationSystem::IsLevelVisibilityChanging

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 53 · prototype

```
bool FNavigationSystem::IsLevelVisibilityChanging(const UObject * Object)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311498)

Комментарий исходника

```
Returns true if the visibility of the owning level is currently changing (loading/unloading).
```

<a id="sym-1281022"></a>

## FNavigationSystem::IsInBaseNavmesh

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 56 · prototype

```
bool FNavigationSystem::IsInBaseNavmesh(const UObject * Object)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311499)

Комментарий исходника

```
Objects placed directly in the level and objects placed in the base navmesh data layers are in the base navmesh.
```

<a id="sym-1281023"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 90 · prototype

```
DECLARE_DELEGATE_TwoParams(FNavDataPerInstanceTransformDelegate,const FBox &,TArray<FTransform> &)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavDataPerInstanceTransformDelegate,const FBox &,TArray<FTransform> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281024"></a>

## FNavLinkAuxiliaryId::FNavLinkAuxiliaryId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 103 · prototype

```
FNavLinkAuxiliaryId::FNavLinkAuxiliaryId()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281025"></a>

## FNavLinkAuxiliaryId::GetId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 105 · function

```
uint64 FNavLinkAuxiliaryId::GetId() const
```

AST · строки 105–108

```
107 Возвращает Id
```

<a id="sym-1281026"></a>

## FNavLinkAuxiliaryId::operator ==

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 110 · function

```
bool FNavLinkAuxiliaryId::operator ==(const FNavLinkAuxiliaryId & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 110–110

```
110 Возвращает Id == Other.Id
```

<a id="sym-1281027"></a>

## FNavLinkAuxiliaryId::operator !=

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 111 · function

```
bool FNavLinkAuxiliaryId::operator !=(const FNavLinkAuxiliaryId & Other) const
```

AST с фрагментами · строки 111–111

```
111 Возвращает !this->operator==(Other)
```

<a id="sym-1281028"></a>

## FNavLinkAuxiliaryId::GenerateUniqueAuxiliaryId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 115 · prototype

```
FNavLinkAuxiliaryId FNavLinkAuxiliaryId::GenerateUniqueAuxiliaryId()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311541)

<a id="sym-1281029"></a>

## FNavLinkAuxiliaryId::GenerateUniqueAuxiliaryId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 120 · prototype

```
FNavLinkAuxiliaryId FNavLinkAuxiliaryId::GenerateUniqueAuxiliaryId(FStringView PathName)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311542)

Комментарий исходника

```
Helper function: returns unique Auxiliary ID for custom links.
```

<a id="sym-1281030"></a>

## FNavLinkAuxiliaryId::FNavLinkAuxiliaryId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 123 · function

```
FNavLinkAuxiliaryId::FNavLinkAuxiliaryId(uint64 InId)
```

AST · строки 123–125

```
124 Инициализирует — : Id(InId)
125 Пустое тело функции.
```

<a id="sym-1281031"></a>

## FNavLinkId::FNavLinkId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 146 · prototype

```
FNavLinkId::FNavLinkId()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281032"></a>

## FNavLinkId::FNavLinkId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 148 · function

```
FNavLinkId::FNavLinkId(uint64 InId)
```

AST · строки 148–150

```
149 Инициализирует — : Id(InId)
150 Пустое тело функции.
```

<a id="sym-1281033"></a>

## FNavLinkId::IsValid

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 152 · function

```
bool FNavLinkId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда InvalidLinkId.

AST · строки 152–155

```
154 Возвращает Id != InvalidLinkId
```

<a id="sym-1281034"></a>

## FNavLinkId::operator ==

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 157 · function

```
bool FNavLinkId::operator ==(const FNavLinkId & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 157–160

```
159 Возвращает Id == Other.Id
```

<a id="sym-1281035"></a>

## FNavLinkId::operator !=

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 163 · function

```
bool FNavLinkId::operator !=(const FNavLinkId & Other) const
```

AST с фрагментами · строки 163–166

```
165 Возвращает !this->operator==(Other)
```

<a id="sym-1281036"></a>

## FNavLinkId::GetId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 168 · function

```
uint64 FNavLinkId::GetId() const
```

AST · строки 168–171

```
170 Возвращает Id
```

<a id="sym-1281037"></a>

## FNavLinkId::SetId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 173 · function

```
void FNavLinkId::SetId(uint64 InId)
```

Выполняет присваивание Id из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в Id значение InId
```

<a id="sym-1281038"></a>

## FNavLinkId::IsLegacyId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 184 · function

```
bool FNavLinkId::IsLegacyId() const
```

AST · строки 184–187

```
186 Возвращает (Id & NavLinkIdBitMask) == 0
```

<a id="sym-1281039"></a>

## FNavLinkId::GenerateUniqueId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 192 · prototype

```
FNavLinkId FNavLinkId::GenerateUniqueId()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311543)

Комментарий исходника

```
Helper function: returns unique ID number for custom links.
```

<a id="sym-1281040"></a>

## FNavLinkId::GenerateUniqueId

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 197 · prototype

```
FNavLinkId FNavLinkId::GenerateUniqueId(FNavLinkAuxiliaryId AuxiliaryId,FGuid ActorInstanceGuid)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311544)

Комментарий исходника

```
Helper function: returns unique ID number for custom links.
```

<a id="sym-1281041"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 199 · function

```
uint32 GetTypeHash(FNavLinkId const & Value)
```

AST · строки 199–202

```
201 Возвращает GetTypeHash(Value.GetId())
```

<a id="sym-1281042"></a>

## FNavigationPortalEdge::FNavigationPortalEdge

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 225 · function

```
FNavigationPortalEdge::FNavigationPortalEdge()
```

AST · строки 225–226

```
225 Инициализирует — : Left(0.f), Right(0.f), ToRef(INVALID_NAVNODEREF)
226 Пустое тело функции.
```

<a id="sym-1281043"></a>

## FNavigationPortalEdge::FNavigationPortalEdge

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 228 · function

```
FNavigationPortalEdge::FNavigationPortalEdge(const FVector & InLeft,const FVector & InRight,NavNodeRef InToRef)
```

AST · строки 228–230

```
229 Инициализирует — : Left(InLeft), Right(InRight), ToRef(InToRef)
230 Пустое тело функции.
```

<a id="sym-1281044"></a>

## FNavigationPortalEdge::GetPoint

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 232 · function

```
FVector FNavigationPortalEdge::GetPoint(const int32 Index) const
```

AST · строки 232–236

```
234 Вызывает check(Index >= 0 && Index < 2)
235 Возвращает ((FVector*)&Left)[Index]
```

<a id="sym-1281045"></a>

## FNavigationPortalEdge::GetLength

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 238 · function

```
FVector::FReal FNavigationPortalEdge::GetLength() const
```

Возвращает результат FVector::Dist с аргументами Left, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает FVector::Dist(Left, Right)
```

<a id="sym-1281046"></a>

## FNavigationPortalEdge::GetMiddlePoint

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 240 · function

```
FVector FNavigationPortalEdge::GetMiddlePoint() const
```

AST · строки 240–240

```
240 Возвращает Left + (Right - Left) / 2
```

<a id="sym-1281047"></a>

## FNavLocation::FNavLocation

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 252 · function

```
FNavLocation::FNavLocation()
```

AST · строки 252–252

```
252 Инициализирует — : Location(FVector::ZeroVector), NodeRef(INVALID_NAVNODEREF)
252 Пустое тело функции.
```

<a id="sym-1281048"></a>

## FNavLocation::FNavLocation

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 253 · function

```
FNavLocation::FNavLocation(const FVector & InLocation,NavNodeRef InNodeRef=INVALID_NAVNODEREF)
```

AST · строки 253–254

```
254 Инициализирует — : Location(InLocation), NodeRef(InNodeRef)
254 Пустое тело функции.
```

<a id="sym-1281049"></a>

## FNavLocation::HasNodeRef

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 257 · function

```
bool FNavLocation::HasNodeRef() const
```

Результат определяет оператор != для левого операнда NodeRef и правого операнда INVALID_NAVNODEREF.

AST · строки 257–257

```
257 Возвращает NodeRef != INVALID_NAVNODEREF
```

<a id="sym-1281050"></a>

## FNavLocation::operator FVector

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 259 · function

```
FNavLocation::operator FVector() const
```

Границы Ctags · строки 259–259

```
259 Возвращает Location
```

<a id="sym-1281051"></a>

## FNavLocation::operator ==

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 261 · function

```
bool FNavLocation::operator ==(const FNavLocation & Other) const
```

AST · строки 261–264

```
263 Возвращает Location == Other.Location && NodeRef == Other.NodeRef
```

<a id="sym-1281052"></a>

## FNavPathPoint::FNavPathPoint

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 279 · function

```
FNavPathPoint::FNavPathPoint()
```

AST с фрагментами · строки 279–284

```
279 Инициализирует — : Flags(0)
281 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CustomLinkId = 0;
283 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1281053"></a>

## FNavPathPoint::FNavPathPoint

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 286 · function

```
FNavPathPoint::FNavPathPoint(const FVector & InLocation,NavNodeRef InNodeRef=INVALID_NAVNODEREF,uint32 InFlags=0)
```

AST с фрагментами · строки 286–292

```
287 Инициализирует — : FNavLocation(InLocation, InNodeRef), Flags(InFlags)
289 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CustomLinkId = 0;
291 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1281054"></a>

## FNavPathPoint::FNavPathPoint

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 295 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNavPathPoint::FNavPathPoint(const FNavPathPoint &)
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281055"></a>

## FNavPathPoint::FNavPathPoint

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 296 · prototype

```
FNavPathPoint::FNavPathPoint(FNavPathPoint && Other)
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281056"></a>

## FNavPathPoint::operator =

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 297 · prototype

```
FNavPathPoint & FNavPathPoint::operator =(const FNavPathPoint & Other)
```

Явное объявление · строки 297–297

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281057"></a>

## FNavPathPoint::operator =

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 298 · prototype

```
FNavPathPoint & FNavPathPoint::operator =(FNavPathPoint && Other)
```

Явное объявление · строки 298–298

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281058"></a>

## FNavPathPoint::operator ==

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 301 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FNavPathPoint::operator ==(const FNavPathPoint & Other) const
```

AST · строки 301–304

```
303 Возвращает Flags == Other.Flags && CustomNavLinkId == Other.CustomNavLinkId && FNavLocation::operator==(Other)
```

<a id="sym-1281059"></a>

## FNavPathType::FNavPathType

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 310 · function

```
FNavPathType::FNavPathType(const FNavPathType * Parent=nullptr)
```

AST · строки 310–310

```
310 Инициализирует — : Id(++NextUniqueId), ParentType(Parent)
310 Пустое тело функции.
```

<a id="sym-1281060"></a>

## FNavPathType::operator ==

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 312 · function

```
bool FNavPathType::operator ==(const FNavPathType & Other) const
```

AST · строки 312–315

```
314 Возвращает Id == Other.Id || (ParentType != nullptr && *ParentType == Other)
```

<a id="sym-1281061"></a>

## FNavPathType::IsA

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 317 · function

```
bool FNavPathType::IsA(const FNavPathType & Other) const
```

AST · строки 317–320

```
319 Возвращает (Id == Other.Id) || (ParentType && ParentType->IsA(Other))
```

<a id="sym-1281062"></a>

## FMovementProperties::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 382 · prototype

```
FMovementProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281063"></a>

## FMovementProperties::FMovementProperties

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 404 · function

```
FMovementProperties::FMovementProperties()
```

AST · строки 404–411

```
405 Инициализирует — : bCanCrouch(false) , bCanJump(false) , bCanWalk(false) , bCanSwim(false) , bCanFly(false)
410 Пустое тело функции.
```

<a id="sym-1281064"></a>

## FNavAgentProperties::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 447 · prototype

```
FNavAgentProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281065"></a>

## FNavAgentProperties::FNavAgentProperties

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 469 · function

```
FNavAgentProperties::FNavAgentProperties(float Radius=-1.f,float Height=-1.f)
```

AST · строки 469–471

```
470 Инициализирует — : AgentRadius(Radius), AgentHeight(Height), AgentStepHeight(-1), NavWalkingSearchHeightScale(0.5f)
471 Пустое тело функции.
```

<a id="sym-1281066"></a>

## FNavAgentProperties::FNavAgentProperties

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 473 · prototype

```
FNavAgentProperties::FNavAgentProperties(const FNavAgentProperties & Other)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311545)

<a id="sym-1281067"></a>

## FNavAgentProperties::operator =

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 474 · prototype

```
FNavAgentProperties & FNavAgentProperties::operator =(const FNavAgentProperties & Other)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311546)

<a id="sym-1281068"></a>

## FNavAgentProperties::UpdateWithCollisionComponent

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 476 · prototype

```
void FNavAgentProperties::UpdateWithCollisionComponent(class UShapeComponent * CollisionComponent)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311547)

<a id="sym-1281069"></a>

## FNavAgentProperties::IsValid

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 478 · function

```
bool FNavAgentProperties::IsValid() const
```

AST · строки 478–478

```
478 Возвращает AgentRadius >= 0.f && AgentHeight >= 0.f
```

<a id="sym-1281070"></a>

## FNavAgentProperties::HasStepHeightOverride

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 479 · function

```
bool FNavAgentProperties::HasStepHeightOverride() const
```

Результат определяет оператор >= для левого операнда AgentStepHeight и правого операнда 0.0f.

AST · строки 479–479

```
479 Возвращает AgentStepHeight >= 0.0f
```

<a id="sym-1281071"></a>

## FNavAgentProperties::IsNavDataMatching

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 481 · prototype

```
bool FNavAgentProperties::IsNavDataMatching(const FNavAgentProperties & Other) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311548)

<a id="sym-1281072"></a>

## FNavAgentProperties::IsEquivalent

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 483 · function

```
bool FNavAgentProperties::IsEquivalent(const FNavAgentProperties & Other,float Precision=5.f) const
```

AST · строки 483–491

```
485 Возвращает FGenericPlatformMath::Abs(AgentRadius - Other.AgentRadius) < Precision && FGenericPlatformMath::Abs(AgentHeight - Other.AgentHeight) < Precision && ((HasStepHeightOverride() == false) || (Other.HasStepHeightOverride() == false) || FGenericPlatformMath::Abs(AgentStepHeight - Other.AgentStepHeight) < Precision) && IsNavDataMatching(Other)
```

<a id="sym-1281073"></a>

## FNavAgentProperties::operator ==

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 493 · function

```
bool FNavAgentProperties::operator ==(const FNavAgentProperties & Other) const
```

Возвращает результат IsEquivalent с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает IsEquivalent(Other)
```

<a id="sym-1281074"></a>

## FNavAgentProperties::GetExtent

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 498 · function

```
FVector FNavAgentProperties::GetExtent() const
```

AST · строки 498–503

```
500 Возвращает IsValid() ? FVector(AgentRadius, AgentRadius, AgentHeight / 2) : INVALID_NAVEXTENT
```

<a id="sym-1281075"></a>

## FNavAgentProperties::SetPreferredNavData

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 505 · prototype

```
void FNavAgentProperties::SetPreferredNavData(TSubclassOf<AActor> NavDataClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311549)

<a id="sym-1281076"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 509 · function

```
uint32 GetTypeHash(const FNavAgentProperties & A)
```

AST · строки 509–512

```
511 Возвращает ((int16(A.AgentRadius) << 16) | int16(A.AgentHeight)) ^ int32(A.AgentStepHeight)
```

<a id="sym-1281077"></a>

## FNavDataConfig::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 519 · prototype

```
FNavDataConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281078"></a>

## FNavDataConfig::FNavDataConfig

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 539 · prototype

```
FNavDataConfig::FNavDataConfig(float Radius=FNavigationSystem::FallbackAgentRadius,float Height=FNavigationSystem::FallbackAgentHeight)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311500)

<a id="sym-1281079"></a>

## FNavDataConfig::FNavDataConfig

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 541 · prototype

```
FNavDataConfig::FNavDataConfig(const FNavDataConfig & Other)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311501)

<a id="sym-1281080"></a>

## FNavDataConfig::operator =

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 542 · prototype

```
FNavDataConfig & FNavDataConfig::operator =(const FNavDataConfig & Other)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311502)

<a id="sym-1281081"></a>

## FNavDataConfig::IsValid

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 544 · prototype

```
bool FNavDataConfig::IsValid() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311505)

<a id="sym-1281082"></a>

## FNavDataConfig::Invalidate

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 545 · prototype

```
void FNavDataConfig::Invalidate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311506)

<a id="sym-1281083"></a>

## FNavDataConfig::SetNavDataClass

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 547 · prototype

```
void FNavDataConfig::SetNavDataClass(UClass * InNavDataClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311503)

<a id="sym-1281084"></a>

## FNavDataConfig::SetNavDataClass

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 548 · prototype

```
void FNavDataConfig::SetNavDataClass(TSoftClassPtr<AActor> InNavDataClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311504)

<a id="sym-1281085"></a>

## FNavDataConfig::GetNavDataClass

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 551 · function

```
TSubclassOf<T> FNavDataConfig::GetNavDataClass() const
```

AST · строки 551–551

```
551 Возвращает TSubclassOf<T>(NavDataClass.Get())
```

<a id="sym-1281086"></a>

## FNavDataConfig::GetDescription

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 553 · prototype

```
FString FNavDataConfig::GetDescription() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311507)

<a id="sym-1281087"></a>

## FNavDataConfig::GetNavigationDataClassPropertyName

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 556 · function

```
FName FNavDataConfig::GetNavigationDataClassPropertyName()
```

AST · строки 556–560

```
558 Объявляет — static const FName NAME_NavigationDataClass = GET_MEMBER_NAME_CHECKED(FNavDataConfig, NavDataClass);
559 Возвращает NAME_NavigationDataClass
```

<a id="sym-1281088"></a>

## FNavigationProjectionWork::FNavigationProjectionWork

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 586 · function

```
FNavigationProjectionWork::FNavigationProjectionWork(const FVector & StartPoint,const FBox & CustomProjectionLimits=FBox (ForceInit))
```

AST · строки 586–588

```
587 Инициализирует — : Point(StartPoint), ProjectionLimit(CustomProjectionLimits), bHintProjection2D(false), bResult(false), bIsValid(true)
588 Пустое тело функции.
```

<a id="sym-1281089"></a>

## FNavigationProjectionWork::FNavigationProjectionWork

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 590 · function

```
FNavigationProjectionWork::FNavigationProjectionWork()
```

AST · строки 590–592

```
591 Инициализирует — : Point(FNavigationSystem::InvalidLocation), ProjectionLimit(ForceInit), bHintProjection2D(false), bResult(false), bIsValid(false)
592 Пустое тело функции.
```

<a id="sym-1281090"></a>

## FRayStartEnd::FRayStartEnd

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 599 · function

```
FRayStartEnd::FRayStartEnd(const FVector & InRayStart=FNavigationSystem::InvalidLocation,const FVector & InRayEnd=FNavigationSystem::InvalidLocation)
```

AST · строки 599–601

```
600 Инициализирует — : RayStart(InRayStart), RayEnd(InRayEnd)
601 Пустое тело функции.
```

<a id="sym-1281091"></a>

## FNavigationRaycastWork::FNavigationRaycastWork

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 613 · function

```
FNavigationRaycastWork::FNavigationRaycastWork(const FVector & InRayStart,const FVector & InRayEnd)
```

AST · строки 613–615

```
614 Инициализирует — : FRayStartEnd(InRayStart, InRayEnd), HitLocation(InRayEnd), bDidHit(false), bIsRayEndInCorridor(false)
615 Пустое тело функции.
```

<a id="sym-1281092"></a>

## FNavigationFindMoveAlongSurfaceWork::FNavigationFindMoveAlongSurfaceWork

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 632 · function

```
FNavigationFindMoveAlongSurfaceWork::FNavigationFindMoveAlongSurfaceWork(const FNavLocation & InStartLocation=FNavLocation (),const FVector & InDesiredEndLocation=FNavigationSystem::InvalidLocation)
```

AST · строки 632–634

```
633 Инициализирует — : StartLocation(InStartLocation), ResultNavLocation(), DesiredEndLocation(InDesiredEndLocation), bResult()
634 Пустое тело функции.
```

<a id="sym-1281093"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 657 · prototype

```
DECLARE_DELEGATE_ThreeParams(FNavPathQueryDelegate,uint32,ENavigationQueryResult::Type,FNavPathSharedPtr)
```

Явное объявление · строки 657–657

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavPathQueryDelegate,uint32,ENavigationQueryResult::Type,FNavPathSharedPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1281094"></a>

## NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ForAnyElementType

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 679 · function

```
NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ForAnyElementType()
```

AST · строки 679–683

```
680 Инициализирует — : AllocatedSize(0)
681 Пустое тело функции.
```

<a id="sym-1281095"></a>

## NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::~ForAnyElementType

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 686 · function

```
NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::~ForAnyElementType()
```

AST · строки 686–692

```
688 Если (AllocatedSize)
690   Вызывает DEC_DWORD_STAT_BY(STAT_NavigationMemory, AllocatedSize)
```

<a id="sym-1281096"></a>

## NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ResizeAllocation

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 694 · function

```
void NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ResizeAllocation(int32 PreviousNumElements,int32 NumElements,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

Передаёт управление ResizeAllocation с аргументами PreviousNumElements, NumElements, NumBytesPerElement. Сам вызов записан как отдельная инструкция.

AST · строки 694–699

```
698 Вызывает ResizeAllocation(PreviousNumElements, NumElements, NumBytesPerElement)
```

<a id="sym-1281097"></a>

## NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ResizeAllocation

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 701 · function

```
void NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ResizeAllocation(SizeType PreviousNumElements,SizeType NumElements,SIZE_T NumBytesPerElement)
```

AST · строки 701–708

```
703 Объявляет — const int64 NewSize = NumElements * NumBytesPerElement;
704 Вызывает INC_DWORD_STAT_BY(STAT_NavigationMemory, NewSize - AllocatedSize)
705 Записывает в AllocatedSize значение NewSize
707 Вызывает Super::ResizeAllocation(PreviousNumElements, NumElements, NumBytesPerElement)
```

<a id="sym-1281098"></a>

## NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ForAnyElementType

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 711 · prototype

```
NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1281099"></a>

## NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::operator =

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 712 · prototype

```
ForAnyElementType & NavMeshMemory::FNavigationMemoryStat::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1281100"></a>

## NavMeshMemory::FNavigationMemoryStat::ForElementType::GetAllocation

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 719 · function

```
ElementType * NavMeshMemory::FNavigationMemoryStat::ForElementType::GetAllocation() const
```

AST · строки 719–722

```
721 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1281101"></a>

## FNavHeightfieldSamples::FNavHeightfieldSamples

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 757 · prototype

```
FNavHeightfieldSamples::FNavHeightfieldSamples()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311536)

<a id="sym-1281102"></a>

## FNavHeightfieldSamples::GetResourceSizeEx

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 758 · prototype

```
void FNavHeightfieldSamples::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311537)

<a id="sym-1281103"></a>

## FNavHeightfieldSamples::Empty

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 760 · prototype

```
void FNavHeightfieldSamples::Empty()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311538)

<a id="sym-1281104"></a>

## FNavHeightfieldSamples::IsEmpty

Source/Runtime/Engine/Classes/AI/Navigation/NavigationTypes.h, строка 761 · function

```
bool FNavHeightfieldSamples::IsEmpty() const
```

AST · строки 761–761

```
761 Возвращает Heights.IsEmpty() && Holes.IsEmpty()
```

<a id="sym-1281105"></a>

## IPathFollowingAgentInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/AI/Navigation/PathFollowingAgentInterface.h, строка 19 · prototype

```
IPathFollowingAgentInterface::GENERATED_IINTERFACE_BODY()
```

Явное объявление · строки 19–19

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281106"></a>

## IPathFollowingAgentInterface::OnStartedFalling

Source/Runtime/Engine/Classes/AI/Navigation/PathFollowingAgentInterface.h, строка 25 · function

```
void IPathFollowingAgentInterface::OnStartedFalling()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1281107"></a>

## IPathFollowingAgentInterface::OnLanded

Source/Runtime/Engine/Classes/AI/Navigation/PathFollowingAgentInterface.h, строка 28 · function

```
void IPathFollowingAgentInterface::OnLanded()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1281108"></a>

## IPathFollowingAgentInterface::OnMoveBlockedBy

Source/Runtime/Engine/Classes/AI/Navigation/PathFollowingAgentInterface.h, строка 31 · function

```
void IPathFollowingAgentInterface::OnMoveBlockedBy(const FHitResult & BlockingImpact)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1281109"></a>

## IPathFollowingAgentInterface::IsFollowingNavLink

Source/Runtime/Engine/Classes/AI/Navigation/PathFollowingAgentInterface.h, строка 34 · function

```
bool IPathFollowingAgentInterface::IsFollowingNavLink() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1281110"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNavigation,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281111"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNavigationDataBuild,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281112"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNavigationHistory,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281113"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNavInvokers,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281114"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNavLink,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281115"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 30 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAStar,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281116"></a>

## FNavigationLockContext::FNavigationLockContext

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 61 · function

```
FNavigationLockContext::FNavigationLockContext(ENavigationLockReason::Type Reason=ENavigationLockReason::Unknown,bool bApplyLock=true)
```

AST · строки 61–68

```
62 Инициализирует — : MyWorld(NULL), LockReason((uint8)Reason), bSingleWorld(false), bIsLocked(false)
64 Если (bApplyLock)
66   Вызывает LockUpdates()
```

<a id="sym-1281117"></a>

## FNavigationLockContext::FNavigationLockContext

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 70 · function

```
FNavigationLockContext::FNavigationLockContext(UWorld * InWorld,ENavigationLockReason::Type Reason=ENavigationLockReason::Unknown,bool bApplyLock=true)
```

AST · строки 70–77

```
71 Инициализирует — : MyWorld(InWorld), LockReason((uint8)Reason), bSingleWorld(true), bIsLocked(false)
73 Если (bApplyLock)
75   Вызывает LockUpdates()
```

<a id="sym-1281118"></a>

## FNavigationLockContext::~FNavigationLockContext

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 79 · function

```
FNavigationLockContext::~FNavigationLockContext()
```

Передаёт управление UnlockUpdates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает UnlockUpdates()
```

<a id="sym-1281119"></a>

## FNavigationLockContext::LockUpdates

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 90 · prototype

```
void FNavigationLockContext::LockUpdates()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311652)

<a id="sym-1281120"></a>

## FNavigationLockContext::UnlockUpdates

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 91 · prototype

```
void FNavigationLockContext::UnlockUpdates()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311653)

<a id="sym-1281121"></a>

## FNavigationSystem::AddNavigationSystemToWorld

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 107 · prototype

```
void FNavigationSystem::AddNavigationSystemToWorld(UWorld & WorldOwner,const FNavigationSystemRunMode RunMode=FNavigationSystemRunMode::InvalidMode,UNavigationSystemConfig * NavigationSystemConfig=nullptr,const bool bInitializeForWorld=true,const bool bOverridePreviousNavSys=false)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311564)

Комментарий исходника

```
Creates an instance of NavigationSystem (class being specified by WorldSetting's NavigationSystemConfig)
A new instance will be created only if given WorldOwner doesn't have one yet.
The new instance will be assigned to the given WorldOwner (via SetNavigationSystem 
call) and depending on value of bInitializeForWorld the InitializeForWorld 
function will be called on the new NavigationSystem instance.
(@see UWorld.NavigationSystem)
@param RunMode if set to a valid value (other than FNavigationSystemRunMode::InvalidMode) 
	will also configure the created NavigationSystem instance for that mode
@param NavigationSystemConfig is used to pick the navigation system's class and set it up. If null
	then WorldOwner.WorldSettings.NavigationSystemConfig will be used
```

<a id="sym-1281122"></a>

## FNavigationSystem::DiscardNavigationDataChunks

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 110 · prototype

```
void FNavigationSystem::DiscardNavigationDataChunks(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311561)

Комментарий исходника

```
Discards all navigation data chunks in all sub-levels
```

<a id="sym-1281123"></a>

## FNavigationSystem::IsEditorRunMode

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 112 · prototype

```
bool FNavigationSystem::IsEditorRunMode(const FNavigationSystemRunMode Mode)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311563)

<a id="sym-1281124"></a>

## FNavigationSystem::GetCurrent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 115 · function

```
TNavSys * FNavigationSystem::GetCurrent(UWorld * World)
```

AST · строки 115–118

```
117 Возвращает World ? Cast<TNavSys>(World->GetNavigationSystem()) : (TNavSys*)nullptr
```

<a id="sym-1281125"></a>

## FNavigationSystem::GetCurrent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 121 · function

```
const TNavSys * FNavigationSystem::GetCurrent(const UWorld * World)
```

AST · строки 121–124

```
123 Возвращает World ? Cast<TNavSys>(World->GetNavigationSystem()) : (const TNavSys*)nullptr
```

<a id="sym-1281126"></a>

## FNavigationSystem::GetWorldFromContextObject

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 126 · prototype

```
UWorld * FNavigationSystem::GetWorldFromContextObject(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311651)

<a id="sym-1281127"></a>

## FNavigationSystem::GetCurrent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 129 · function

```
TNavSys * FNavigationSystem::GetCurrent(UObject * WorldContextObject)
```

AST · строки 129–133

```
131 Объявляет — UWorld* World = GetWorldFromContextObject(WorldContextObject);
132 Возвращает GetCurrent<TNavSys>(World)
```

<a id="sym-1281128"></a>

## FNavigationSystem::UpdateActorData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 135 · prototype

```
void FNavigationSystem::UpdateActorData(AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311615)

<a id="sym-1281129"></a>

## FNavigationSystem::UpdateComponentData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 136 · prototype

```
void FNavigationSystem::UpdateComponentData(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311616)

<a id="sym-1281130"></a>

## FNavigationSystem::UpdateActorAndComponentData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 137 · prototype

```
void FNavigationSystem::UpdateActorAndComponentData(AActor & Actor,bool bUpdateAttachedActors=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311617)

<a id="sym-1281131"></a>

## FNavigationSystem::UpdateComponentDataAfterMove

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 138 · prototype

```
void FNavigationSystem::UpdateComponentDataAfterMove(USceneComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311618)

<a id="sym-1281132"></a>

## FNavigationSystem::OnActorBoundsChanged

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 140 · prototype

```
void FNavigationSystem::OnActorBoundsChanged(AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311619)

Комментарий исходника

```
ENGINE_API bool HasComponentData(UActorComponent& Comp);
```

<a id="sym-1281133"></a>

## FNavigationSystem::OnPostEditActorMove

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 141 · prototype

```
void FNavigationSystem::OnPostEditActorMove(AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311620)

<a id="sym-1281134"></a>

## FNavigationSystem::OnComponentBoundsChanged

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 144 · prototype

```
void FNavigationSystem::OnComponentBoundsChanged(UActorComponent & Comp,const FBox & NewBounds,const FBox & DirtyArea)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311621)

<a id="sym-1281135"></a>

## FNavigationSystem::OnComponentTransformChanged

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 145 · prototype

```
void FNavigationSystem::OnComponentTransformChanged(USceneComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311622)

<a id="sym-1281136"></a>

## FNavigationSystem::OnActorRegistered

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 147 · prototype

```
void FNavigationSystem::OnActorRegistered(AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311623)

<a id="sym-1281137"></a>

## FNavigationSystem::OnActorUnregistered

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 148 · prototype

```
void FNavigationSystem::OnActorUnregistered(AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311624)

<a id="sym-1281138"></a>

## FNavigationSystem::OnComponentRegistered

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 150 · prototype

```
void FNavigationSystem::OnComponentRegistered(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311625)

<a id="sym-1281139"></a>

## FNavigationSystem::OnComponentUnregistered

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 151 · prototype

```
void FNavigationSystem::OnComponentUnregistered(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311626)

<a id="sym-1281140"></a>

## FNavigationSystem::RegisterComponent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 153 · prototype

```
void FNavigationSystem::RegisterComponent(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311627)

<a id="sym-1281141"></a>

## FNavigationSystem::UnregisterComponent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 154 · prototype

```
void FNavigationSystem::UnregisterComponent(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311628)

<a id="sym-1281142"></a>

## FNavigationSystem::RegisterNavRelevantObject

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 156 · prototype

```
void FNavigationSystem::RegisterNavRelevantObject(UObject & Object)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311611)

<a id="sym-1281143"></a>

## FNavigationSystem::UpdateNavRelevantObject

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 157 · prototype

```
void FNavigationSystem::UpdateNavRelevantObject(UObject & Object)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311612)

<a id="sym-1281144"></a>

## FNavigationSystem::UnregisterNavRelevantObject

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 158 · prototype

```
void FNavigationSystem::UnregisterNavRelevantObject(UObject & Object)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311613)

<a id="sym-1281145"></a>

## FNavigationSystem::OnObjectBoundsChanged

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 159 · prototype

```
void FNavigationSystem::OnObjectBoundsChanged(UObject & Object,const FBox & NewBounds,TConstArrayView<FBox> DirtyAreas)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311614)

<a id="sym-1281146"></a>

## FNavigationSystem::SupportsDynamicChanges

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 161 · prototype

```
bool FNavigationSystem::SupportsDynamicChanges(UWorld * World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311606)

<a id="sym-1281147"></a>

## FNavigationSystem::AddNavigationElement

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 162 · prototype

```
FNavigationElementHandle FNavigationSystem::AddNavigationElement(UWorld * World,FNavigationElement && Element)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311607)

<a id="sym-1281148"></a>

## FNavigationSystem::UpdateNavigationElement

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 163 · prototype

```
void FNavigationSystem::UpdateNavigationElement(UWorld * World,FNavigationElementHandle ElementHandle,FNavigationElement && Element)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311608)

<a id="sym-1281149"></a>

## FNavigationSystem::RemoveNavigationElement

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 164 · prototype

```
void FNavigationSystem::RemoveNavigationElement(UWorld * World,FNavigationElementHandle ElementHandle)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311609)

<a id="sym-1281150"></a>

## FNavigationSystem::OnNavigationElementBoundsChanged

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 165 · prototype

```
void FNavigationSystem::OnNavigationElementBoundsChanged(UWorld * World,FNavigationElementHandle ElementHandle,const FBox & NewBounds,TConstArrayView<FBox> DirtyAreas)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311610)

<a id="sym-1281151"></a>

## FNavigationSystem::RemoveActorData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 167 · prototype

```
void FNavigationSystem::RemoveActorData(AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311629)

<a id="sym-1281152"></a>

## FNavigationSystem::HasComponentData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 169 · prototype

```
bool FNavigationSystem::HasComponentData(UActorComponent & Comp)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311630)

<a id="sym-1281153"></a>

## FNavigationSystem::GetDefaultSupportedAgent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 171 · prototype

```
const FNavDataConfig & FNavigationSystem::GetDefaultSupportedAgent()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311631)

<a id="sym-1281154"></a>

## FNavigationSystem::GetBiggestSupportedAgent

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 172 · prototype

```
const FNavDataConfig & FNavigationSystem::GetBiggestSupportedAgent(const UWorld * World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311632)

<a id="sym-1281155"></a>

## FNavigationSystem::GetWorldPartitionNavigationDataBuilderOverlap

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 173 · prototype

```
double FNavigationSystem::GetWorldPartitionNavigationDataBuilderOverlap(const UWorld & World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311633)

<a id="sym-1281156"></a>

## FNavigationSystem::GetDefaultWalkableArea

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 175 · prototype

```
TSubclassOf<UNavAreaBase> FNavigationSystem::GetDefaultWalkableArea()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311634)

<a id="sym-1281157"></a>

## FNavigationSystem::GetDefaultObstacleArea

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 176 · prototype

```
TSubclassOf<UNavAreaBase> FNavigationSystem::GetDefaultObstacleArea()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311635)

<a id="sym-1281158"></a>

## FNavigationSystem::GetCoordTransform

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 180 · prototype

```
const FTransform & FNavigationSystem::GetCoordTransform(const ENavigationCoordSystem::Type FromCoordType,const ENavigationCoordSystem::Type ToCoordType)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311650)

Комментарий исходника

```
Retrieves the transform the Navigation System is using to convert coords
from FromCoordType to ToCoordType
```

<a id="sym-1281159"></a>

## FNavigationSystem::WantsComponentChangeNotifies

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 182 · prototype

```
bool FNavigationSystem::WantsComponentChangeNotifies()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311636)

<a id="sym-1281160"></a>

## FNavigationSystem::GetNavDataForActor

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 184 · prototype

```
INavigationDataInterface * FNavigationSystem::GetNavDataForActor(const AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311637)

<a id="sym-1281161"></a>

## FNavigationSystem::GetDefaultNavDataClass

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 185 · prototype

```
TSubclassOf<AActor> FNavigationSystem::GetDefaultNavDataClass()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311638)

<a id="sym-1281162"></a>

## FNavigationSystem::VerifyNavigationRenderingComponents

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 187 · prototype

```
void FNavigationSystem::VerifyNavigationRenderingComponents(UWorld & World,const bool bShow)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311639)

<a id="sym-1281163"></a>

## FNavigationSystem::Build

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 188 · prototype

```
void FNavigationSystem::Build(UWorld & World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311640)

<a id="sym-1281164"></a>

## FNavigationSystem::OnPIEStart

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 191 · prototype

```
void FNavigationSystem::OnPIEStart(UWorld & World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311644)

<a id="sym-1281165"></a>

## FNavigationSystem::OnPIEEnd

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 192 · prototype

```
void FNavigationSystem::OnPIEEnd(UWorld & World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311645)

<a id="sym-1281166"></a>

## FNavigationSystem::SetNavigationAutoUpdateEnabled

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 193 · prototype

```
void FNavigationSystem::SetNavigationAutoUpdateEnabled(const bool bNewEnable,UNavigationSystemBase * InNavigationSystem)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311646)

<a id="sym-1281167"></a>

## FNavigationSystem::UpdateLevelCollision

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 194 · prototype

```
void FNavigationSystem::UpdateLevelCollision(ULevel & Level)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311647)

<a id="sym-1281168"></a>

## FNavigationSystem::IsFollowingAPath

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 204 · prototype

```
bool FNavigationSystem::IsFollowingAPath(const AController & Controller)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311641)

Комментарий исходника

```
pathfollowing
```

<a id="sym-1281169"></a>

## FNavigationSystem::StopMovement

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 205 · prototype

```
void FNavigationSystem::StopMovement(const AController & Controller)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311642)

<a id="sym-1281170"></a>

## FNavigationSystem::FindPathFollowingAgentForActor

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 206 · prototype

```
IPathFollowingAgentInterface * FNavigationSystem::FindPathFollowingAgentForActor(const AActor & Actor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311643)

<a id="sym-1281171"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 208 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FSupportsDynamicChangesSignature,UWorld *)
```

Явное объявление · строки 208–208

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSupportsDynamicChangesSignature,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281172"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 209 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_TwoParams(FNavigationElementHandle,FAddNavigationElementSignature,UWorld *,FNavigationElement &&)
```

Явное объявление · строки 209–209

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavigationElementHandle,FAddNavigationElementSignature,UWorld *,FNavigationElement &&). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1281173"></a>

## FNavigationSystem::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 210 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_TwoParams(FRemoveNavigationElementSignature,UWorld *,FNavigationElementHandle)
```

Явное объявление · строки 210–210

```
Объявляет одноадресный делегат. Аргументы объявления — (FRemoveNavigationElementSignature,UWorld *,FNavigationElementHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281174"></a>

## FNavigationSystem::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 211 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_ThreeParams(FUpdateNavigationElementSignature,UWorld *,FNavigationElementHandle,FNavigationElement &&)
```

Явное объявление · строки 211–211

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateNavigationElementSignature,UWorld *,FNavigationElementHandle,FNavigationElement &&). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1281175"></a>

## FNavigationSystem::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 215 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_ThreeParams(FObjectBoundsChangedSignature,UObject &,const FBox &,TConstArrayView<FBox>)
```

Явное объявление · строки 215–215

```
Объявляет одноадресный делегат. Аргументы объявления — (FObjectBoundsChangedSignature,UObject &,const FBox &,TConstArrayView<FBox>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1281176"></a>

## FNavigationSystem::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 217 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_OneParam(FActorComponentBasedSignature,UActorComponent &)
```

Явное объявление · строки 217–217

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorComponentBasedSignature,UActorComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1281177"></a>

## FNavigationSystem::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 218 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_OneParam(FSceneComponentBasedSignature,USceneComponent &)
```

Явное объявление · строки 218–218

```
Объявляет одноадресный делегат. Аргументы объявления — (FSceneComponentBasedSignature,USceneComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1281178"></a>

## FNavigationSystem::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 219 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_OneParam(FWorldBasedSignature,UWorld &)
```

Явное объявление · строки 219–219

```
Объявляет одноадресный делегат. Аргументы объявления — (FWorldBasedSignature,UWorld &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1281179"></a>

## FNavigationSystem::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 220 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_OneParam(FLevelBasedSignature,ULevel &)
```

Явное объявление · строки 220–220

```
Объявляет одноадресный делегат. Аргументы объявления — (FLevelBasedSignature,ULevel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1281180"></a>

## FNavigationSystem::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 221 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_OneParam(FControllerBasedSignature,const AController &)
```

Явное объявление · строки 221–221

```
Объявляет одноадресный делегат. Аргументы объявления — (FControllerBasedSignature,const AController &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1281181"></a>

## FNavigationSystem::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 222 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_TwoParams(FNavigationAutoUpdateEnableSignature,const bool,UNavigationSystemBase *)
```

Явное объявление · строки 222–222

```
Объявляет одноадресный делегат. Аргументы объявления — (FNavigationAutoUpdateEnableSignature,const bool,UNavigationSystemBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281182"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 223 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FBoolControllerBasedSignature,const AController &)
```

Явное объявление · строки 223–223

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FBoolControllerBasedSignature,const AController &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281183"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 224 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FBoolActorComponentBasedSignature,UActorComponent &)
```

Явное объявление · строки 224–224

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FBoolActorComponentBasedSignature,UActorComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281184"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 225 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal(TSubclassOf<UNavAreaBase>,FNavAreaBasedSignature)
```

Явное объявление · строки 225–225

```
Объявляет одноадресный делегат. Аргументы объявления — (TSubclassOf<UNavAreaBase>,FNavAreaBasedSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1281185"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 226 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal(const FNavDataConfig &,FNavDataConfigBasedSignature)
```

Явное объявление · строки 226–226

```
Объявляет одноадресный делегат. Аргументы объявления — (const FNavDataConfig &,FNavDataConfigBasedSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1281186"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 227 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(const FNavDataConfig &,FNavDataConfigAndWorldSignature,const UWorld *)
```

Явное объявление · строки 227–227

```
Объявляет одноадресный делегат. Аргументы объявления — (const FNavDataConfig &,FNavDataConfigAndWorldSignature,const UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281187"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 228 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(double,FDoubleWorldBasedSignature,const UWorld &)
```

Явное объявление · строки 228–228

```
Объявляет одноадресный делегат. Аргументы объявления — (double,FDoubleWorldBasedSignature,const UWorld &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281188"></a>

## FNavigationSystem::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 229 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_TwoParams(FWorldByteBasedSignature,UWorld &,uint8)
```

Явное объявление · строки 229–229

```
Объявляет одноадресный делегат. Аргументы объявления — (FWorldByteBasedSignature,UWorld &,uint8). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281189"></a>

## FNavigationSystem::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 230 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_TwoParams(FActorBooleBasedSignature,AActor &,bool)
```

Явное объявление · строки 230–230

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorBooleBasedSignature,AActor &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281190"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 231 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(INavigationDataInterface *,FNavDataForPropsSignature,const FNavAgentProperties &)
```

Явное объявление · строки 231–231

```
Объявляет одноадресный делегат. Аргументы объявления — (INavigationDataInterface *,FNavDataForPropsSignature,const FNavAgentProperties &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281191"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 232 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal_OneParam(INavigationDataInterface *,FNavDataForActorSignature,const AActor &)
```

Явное объявление · строки 232–232

```
Объявляет одноадресный делегат. Аргументы объявления — (INavigationDataInterface *,FNavDataForActorSignature,const AActor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1281192"></a>

## FNavigationSystem::DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 233 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_RetVal(TSubclassOf<AActor>,FNavDataClassFetchSignature)
```

Явное объявление · строки 233–233

```
Объявляет одноадресный делегат. Аргументы объявления — (TSubclassOf<AActor>,FNavDataClassFetchSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1281193"></a>

## FNavigationSystem::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 234 · prototype

```
FNavigationSystem::DECLARE_DELEGATE_TwoParams(FWorldBoolBasedSignature,UWorld &,const bool)
```

Явное объявление · строки 234–234

```
Объявляет одноадресный делегат. Аргументы объявления — (FWorldBoolBasedSignature,UWorld &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281194"></a>

## FNavigationSystem::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 235 · prototype

```
FNavigationSystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNavigationInitSignature,const UNavigationSystemBase &)
```

Явное объявление · строки 235–235

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationInitSignature,const UNavigationSystemBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1281195"></a>

## FNavigationSystem::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 236 · prototype

```
FNavigationSystem::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNavAreaGenericEvent,const UWorld &,const UClass *)
```

Явное объявление · строки 236–236

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavAreaGenericEvent,const UWorld &,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281196"></a>

## UNavigationSystemBase::~UNavigationSystemBase

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 249 · prototype

```
UNavigationSystemBase::~UNavigationSystemBase()
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281197"></a>

## UNavigationSystemBase::Tick

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 251 · prototype

```
void UNavigationSystemBase::Tick(float DeltaSeconds)
```

Явное объявление · строки 251–251

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281198"></a>

## UNavigationSystemBase::CleanUp

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 252 · prototype

```
void UNavigationSystemBase::CleanUp(const FNavigationSystem::ECleanupMode Mode)
```

Явное объявление · строки 252–252

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281199"></a>

## UNavigationSystemBase::Configure

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 253 · prototype

```
void UNavigationSystemBase::Configure(const UNavigationSystemConfig & Config)
```

Явное объявление · строки 253–253

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281200"></a>

## UNavigationSystemBase::AppendConfig

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 255 · prototype

```
void UNavigationSystemBase::AppendConfig(const UNavigationSystemConfig & NewConfig)
```

Явное объявление · строки 255–255

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281201"></a>

## UNavigationSystemBase::OnInitializeActors

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 260 · function

```
void UNavigationSystemBase::OnInitializeActors()
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1281202"></a>

## UNavigationSystemBase::IsNavigationBuilt

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 262 · function

```
bool UNavigationSystemBase::IsNavigationBuilt(const AWorldSettings * Settings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–262

```
262 Возвращает false
```

<a id="sym-1281203"></a>

## UNavigationSystemBase::ApplyWorldOffset

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 264 · prototype

```
void UNavigationSystemBase::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

Явное объявление · строки 264–264

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281204"></a>

## UNavigationSystemBase::InitializeForWorld

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 266 · prototype

```
void UNavigationSystemBase::InitializeForWorld(UWorld & World,FNavigationSystemRunMode Mode)
```

Явное объявление · строки 266–266

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281205"></a>

## UNavigationSystemBase::GetMainNavData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 273 · function

```
INavigationDataInterface * UNavigationSystemBase::GetMainNavData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 273–273

```
273 Возвращает nullptr
```

<a id="sym-1281206"></a>

## UNavigationSystemBase::SetBuildBounds

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 275 · prototype

```
void UNavigationSystemBase::SetBuildBounds(const FBox & Bounds)
```

Явное объявление · строки 275–275

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281207"></a>

## UNavigationSystemBase::GetNavigableWorldBounds

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 277 · prototype

```
FBox UNavigationSystemBase::GetNavigableWorldBounds() const
```

Явное объявление · строки 277–277

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281208"></a>

## UNavigationSystemBase::ContainsNavData

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 279 · prototype

```
bool UNavigationSystemBase::ContainsNavData(const FBox & Bounds) const
```

Явное объявление · строки 279–279

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281209"></a>

## UNavigationSystemBase::ComputeNavDataBounds

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 280 · prototype

```
FBox UNavigationSystemBase::ComputeNavDataBounds() const
```

Явное объявление · строки 280–280

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281210"></a>

## UNavigationSystemBase::AddNavigationDataChunk

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 282 · function

```
void UNavigationSystemBase::AddNavigationDataChunk(class ANavigationDataChunkActor & DataChunkActor)
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-1281211"></a>

## UNavigationSystemBase::RemoveNavigationDataChunk

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 283 · function

```
void UNavigationSystemBase::RemoveNavigationDataChunk(class ANavigationDataChunkActor & DataChunkActor)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1281212"></a>

## UNavigationSystemBase::FillNavigationDataChunkActor

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 284 · function

```
void UNavigationSystemBase::FillNavigationDataChunkActor(const FBox & QueryBounds,class ANavigationDataChunkActor & DataChunkActor,FBox & OutTilesBounds)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1281213"></a>

## UNavigationSystemBase::IsWorldInitDone

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 286 · prototype

```
bool UNavigationSystemBase::IsWorldInitDone() const
```

Явное объявление · строки 286–286

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281214"></a>

## UNavigationSystemBase::ShouldCreateNavigationSystemInstance

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 293 · prototype

```
bool UNavigationSystemBase::ShouldCreateNavigationSystemInstance(const UWorld * World) const
```

Явное объявление · строки 293–293

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281215"></a>

## UNavigationSystemBase::OnNavigationInitStartStaticDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 295 · prototype

```
FNavigationSystem::FOnNavigationInitSignature & UNavigationSystemBase::OnNavigationInitStartStaticDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311689)

<a id="sym-1281216"></a>

## UNavigationSystemBase::OnNavigationInitDoneStaticDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 296 · prototype

```
FNavigationSystem::FOnNavigationInitSignature & UNavigationSystemBase::OnNavigationInitDoneStaticDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311690)

<a id="sym-1281217"></a>

## UNavigationSystemBase::OnNavAreaRegisteredDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 297 · prototype

```
FNavigationSystem::FOnNavAreaGenericEvent & UNavigationSystemBase::OnNavAreaRegisteredDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311691)

<a id="sym-1281218"></a>

## UNavigationSystemBase::OnNavAreaUnregisteredDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 298 · prototype

```
FNavigationSystem::FOnNavAreaGenericEvent & UNavigationSystemBase::OnNavAreaUnregisteredDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311692)

<a id="sym-1281219"></a>

## UNavigationSystemBase::SetCoordTransform

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 305 · prototype

```
void UNavigationSystemBase::SetCoordTransform(const ENavigationCoordSystem::Type FromCoordType,const ENavigationCoordSystem::Type ToCoordType,const FTransform & Transform,bool bAddInverse=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311654)

Комментарий исходника

```
Sets the Transform the Navigation System will use when converting from FromCoordType
to ToCoordType
@param bAddInverse if true (default) will also set coord transform in 
	the reverse order using Transform.Inverse()
```

<a id="sym-1281220"></a>

## UNavigationSystemBase::SetWantsComponentChangeNotifies

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 306 · prototype

```
void UNavigationSystemBase::SetWantsComponentChangeNotifies(const bool bEnable)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311655)

<a id="sym-1281221"></a>

## UNavigationSystemBase::SetDefaultWalkableArea

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 307 · prototype

```
void UNavigationSystemBase::SetDefaultWalkableArea(TSubclassOf<UNavAreaBase> InAreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311656)

<a id="sym-1281222"></a>

## UNavigationSystemBase::SetDefaultObstacleArea

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 308 · prototype

```
void UNavigationSystemBase::SetDefaultObstacleArea(TSubclassOf<UNavAreaBase> InAreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311657)

<a id="sym-1281223"></a>

## UNavigationSystemBase::ResetEventDelegates

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 310 · prototype

```
void UNavigationSystemBase::ResetEventDelegates()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311658)

<a id="sym-1281224"></a>

## UNavigationSystemBase::GetSupportsDynamicChangesDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 312 · prototype

```
FNavigationSystem::FSupportsDynamicChangesSignature & UNavigationSystemBase::GetSupportsDynamicChangesDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311659)

<a id="sym-1281225"></a>

## UNavigationSystemBase::GetAddNavigationElementDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 313 · prototype

```
FNavigationSystem::FAddNavigationElementSignature & UNavigationSystemBase::GetAddNavigationElementDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311660)

<a id="sym-1281226"></a>

## UNavigationSystemBase::GetUpdateNavigationElementDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 314 · prototype

```
FNavigationSystem::FUpdateNavigationElementSignature & UNavigationSystemBase::GetUpdateNavigationElementDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311661)

<a id="sym-1281227"></a>

## UNavigationSystemBase::GetRemoveNavigationElementDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 315 · prototype

```
FNavigationSystem::FRemoveNavigationElementSignature & UNavigationSystemBase::GetRemoveNavigationElementDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311662)

<a id="sym-1281228"></a>

## UNavigationSystemBase::GetUpdateNavigationElementBoundsDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 316 · prototype

```
FNavigationSystem::FUpdateNavigationElementBoundsSignature & UNavigationSystemBase::GetUpdateNavigationElementBoundsDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311663)

<a id="sym-1281229"></a>

## UNavigationSystemBase::RegisterNavRelevantObjectDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 318 · prototype

```
FNavigationSystem::FObjectBasedSignature & UNavigationSystemBase::RegisterNavRelevantObjectDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311664)

<a id="sym-1281230"></a>

## UNavigationSystemBase::UpdateNavRelevantObjectDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 319 · prototype

```
FNavigationSystem::FObjectBasedSignature & UNavigationSystemBase::UpdateNavRelevantObjectDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311665)

<a id="sym-1281231"></a>

## UNavigationSystemBase::UnregisterNavRelevantObjectDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 320 · prototype

```
FNavigationSystem::FObjectBasedSignature & UNavigationSystemBase::UnregisterNavRelevantObjectDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311666)

<a id="sym-1281232"></a>

## UNavigationSystemBase::OnObjectBoundsChangedDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 321 · prototype

```
FNavigationSystem::FObjectBoundsChangedSignature & UNavigationSystemBase::OnObjectBoundsChangedDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311667)

<a id="sym-1281233"></a>

## UNavigationSystemBase::UpdateActorDataDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 323 · prototype

```
FNavigationSystem::FActorBasedSignature & UNavigationSystemBase::UpdateActorDataDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311668)

<a id="sym-1281234"></a>

## UNavigationSystemBase::UpdateComponentDataDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 324 · prototype

```
FNavigationSystem::FActorComponentBasedSignature & UNavigationSystemBase::UpdateComponentDataDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311669)

<a id="sym-1281235"></a>

## UNavigationSystemBase::UpdateComponentDataAfterMoveDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 325 · prototype

```
FNavigationSystem::FSceneComponentBasedSignature & UNavigationSystemBase::UpdateComponentDataAfterMoveDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311670)

<a id="sym-1281236"></a>

## UNavigationSystemBase::OnActorBoundsChangedDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 326 · prototype

```
FNavigationSystem::FActorBasedSignature & UNavigationSystemBase::OnActorBoundsChangedDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311671)

<a id="sym-1281237"></a>

## UNavigationSystemBase::OnPostEditActorMoveDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 327 · prototype

```
FNavigationSystem::FActorBasedSignature & UNavigationSystemBase::OnPostEditActorMoveDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311672)

<a id="sym-1281238"></a>

## UNavigationSystemBase::OnComponentTransformChangedDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 328 · prototype

```
FNavigationSystem::FSceneComponentBasedSignature & UNavigationSystemBase::OnComponentTransformChangedDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311673)

<a id="sym-1281239"></a>

## UNavigationSystemBase::OnActorRegisteredDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 329 · prototype

```
FNavigationSystem::FActorBasedSignature & UNavigationSystemBase::OnActorRegisteredDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311674)

<a id="sym-1281240"></a>

## UNavigationSystemBase::OnActorUnregisteredDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 330 · prototype

```
FNavigationSystem::FActorBasedSignature & UNavigationSystemBase::OnActorUnregisteredDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311675)

<a id="sym-1281241"></a>

## UNavigationSystemBase::OnComponentRegisteredDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 331 · prototype

```
FNavigationSystem::FActorComponentBasedSignature & UNavigationSystemBase::OnComponentRegisteredDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311676)

<a id="sym-1281242"></a>

## UNavigationSystemBase::OnComponentUnregisteredDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 332 · prototype

```
FNavigationSystem::FActorComponentBasedSignature & UNavigationSystemBase::OnComponentUnregisteredDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311677)

<a id="sym-1281243"></a>

## UNavigationSystemBase::RegisterComponentDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 333 · prototype

```
FNavigationSystem::FActorComponentBasedSignature & UNavigationSystemBase::RegisterComponentDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311678)

<a id="sym-1281244"></a>

## UNavigationSystemBase::UnregisterComponentDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 334 · prototype

```
FNavigationSystem::FActorComponentBasedSignature & UNavigationSystemBase::UnregisterComponentDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311679)

<a id="sym-1281245"></a>

## UNavigationSystemBase::RemoveActorDataDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 335 · prototype

```
FNavigationSystem::FActorBasedSignature & UNavigationSystemBase::RemoveActorDataDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311680)

<a id="sym-1281246"></a>

## UNavigationSystemBase::HasComponentDataDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 336 · prototype

```
FNavigationSystem::FBoolActorComponentBasedSignature & UNavigationSystemBase::HasComponentDataDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311681)

<a id="sym-1281247"></a>

## UNavigationSystemBase::GetDefaultSupportedAgentDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 337 · prototype

```
FNavigationSystem::FNavDataConfigBasedSignature & UNavigationSystemBase::GetDefaultSupportedAgentDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311682)

<a id="sym-1281248"></a>

## UNavigationSystemBase::GetBiggestSupportedAgentDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 338 · prototype

```
FNavigationSystem::FNavDataConfigAndWorldSignature & UNavigationSystemBase::GetBiggestSupportedAgentDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311683)

<a id="sym-1281249"></a>

## UNavigationSystemBase::UpdateActorAndComponentDataDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 339 · prototype

```
FNavigationSystem::FActorBooleBasedSignature & UNavigationSystemBase::UpdateActorAndComponentDataDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311684)

<a id="sym-1281250"></a>

## UNavigationSystemBase::GetNavDataForActorDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 340 · prototype

```
FNavigationSystem::FNavDataForActorSignature & UNavigationSystemBase::GetNavDataForActorDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311685)

<a id="sym-1281251"></a>

## UNavigationSystemBase::GetDefaultNavDataClassDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 341 · prototype

```
FNavigationSystem::FNavDataClassFetchSignature & UNavigationSystemBase::GetDefaultNavDataClassDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311686)

<a id="sym-1281252"></a>

## UNavigationSystemBase::VerifyNavigationRenderingComponentsDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 342 · prototype

```
FNavigationSystem::FWorldBoolBasedSignature & UNavigationSystemBase::VerifyNavigationRenderingComponentsDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311687)

<a id="sym-1281253"></a>

## UNavigationSystemBase::BuildDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 343 · prototype

```
FNavigationSystem::FWorldBasedSignature & UNavigationSystemBase::BuildDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311688)

<a id="sym-1281254"></a>

## UNavigationSystemBase::OnComponentBoundsChangedDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 346 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNavigationSystem::FComponentBoundsChangeSignature & UNavigationSystemBase::OnComponentBoundsChangedDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311693)

<a id="sym-1281255"></a>

## UNavigationSystemBase::OnPIEStartDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 349 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FNavigationSystem::FWorldBasedSignature & UNavigationSystemBase::OnPIEStartDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311694)

<a id="sym-1281256"></a>

## UNavigationSystemBase::OnPIEEndDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 350 · prototype

```
FNavigationSystem::FWorldBasedSignature & UNavigationSystemBase::OnPIEEndDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311695)

<a id="sym-1281257"></a>

## UNavigationSystemBase::UpdateLevelCollisionDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 351 · prototype

```
FNavigationSystem::FLevelBasedSignature & UNavigationSystemBase::UpdateLevelCollisionDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311696)

<a id="sym-1281258"></a>

## UNavigationSystemBase::SetNavigationAutoUpdateEnableDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 352 · prototype

```
FNavigationSystem::FNavigationAutoUpdateEnableSignature & UNavigationSystemBase::SetNavigationAutoUpdateEnableDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311697)

<a id="sym-1281259"></a>

## UNavigationSystemBase::AddNavigationUpdateLockDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 353 · prototype

```
FNavigationSystem::FWorldByteBasedSignature & UNavigationSystemBase::AddNavigationUpdateLockDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311698)

<a id="sym-1281260"></a>

## UNavigationSystemBase::RemoveNavigationUpdateLockDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 354 · prototype

```
FNavigationSystem::FWorldByteBasedSignature & UNavigationSystemBase::RemoveNavigationUpdateLockDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311699)

<a id="sym-1281261"></a>

## UNavigationSystemBase::GetWorldPartitionNavigationDataBuilderOverlapDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 355 · prototype

```
FNavigationSystem::FDoubleWorldBasedSignature & UNavigationSystemBase::GetWorldPartitionNavigationDataBuilderOverlapDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311700)

<a id="sym-1281262"></a>

## IPathFollowingManagerInterface::StopMovementDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 363 · prototype

```
FNavigationSystem::FControllerBasedSignature & IPathFollowingManagerInterface::StopMovementDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311701)

<a id="sym-1281263"></a>

## IPathFollowingManagerInterface::IsFollowingAPathDelegate

Source/Runtime/Engine/Classes/AI/NavigationSystemBase.h, строка 364 · prototype

```
FNavigationSystem::FBoolControllerBasedSignature & IPathFollowingManagerInterface::IsFollowingAPathDelegate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311702)

<a id="sym-1281264"></a>

## UNavigationSystemConfig::UNavigationSystemConfig

Source/Runtime/Engine/Classes/AI/NavigationSystemConfig.h, строка 40 · prototype

```
UNavigationSystemConfig::UNavigationSystemConfig(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1312.md#sym-1311703)

<a id="sym-1281265"></a>

## UNavigationSystemConfig::CreateAndConfigureNavigationSystem

Source/Runtime/Engine/Classes/AI/NavigationSystemConfig.h, строка 42 · prototype

```
UNavigationSystemBase * UNavigationSystemConfig::CreateAndConfigureNavigationSystem(UWorld & World) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311705)

<a id="sym-1281266"></a>

## UNavigationSystemConfig::PostEditChangeProperty

Source/Runtime/Engine/Classes/AI/NavigationSystemConfig.h, строка 45 · prototype

```
void UNavigationSystemConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311706)

<a id="sym-1281267"></a>

## UNavigationSystemConfig::SetIsOverriden

Source/Runtime/Engine/Classes/AI/NavigationSystemConfig.h, строка 48 · function

```
void UNavigationSystemConfig::SetIsOverriden(const bool bInNewValue)
```

Выполняет присваивание bIsOverriden из bInNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bIsOverriden значение bInNewValue
```

<a id="sym-1281268"></a>

## UNavigationSystemConfig::GetDefaultConfigClass

Source/Runtime/Engine/Classes/AI/NavigationSystemConfig.h, строка 50 · prototype

```
TSubclassOf<UNavigationSystemConfig> UNavigationSystemConfig::GetDefaultConfigClass()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311704)

<a id="sym-1281269"></a>

## UNullNavSysConfig::UNullNavSysConfig

Source/Runtime/Engine/Classes/AI/NavigationSystemConfig.h, строка 58 · prototype

```
UNullNavSysConfig::UNullNavSysConfig(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1312.md#sym-1311707)

<a id="sym-1281270"></a>

## UAimOffsetBlendSpace::IsValidAdditiveType

Source/Runtime/Engine/Classes/Animation/AimOffsetBlendSpace.h, строка 24 · prototype

```
bool UAimOffsetBlendSpace::IsValidAdditiveType(EAdditiveAnimationType AdditiveType) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312673)

<a id="sym-1281271"></a>

## UAimOffsetBlendSpace::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/AimOffsetBlendSpace.h, строка 25 · prototype

```
bool UAimOffsetBlendSpace::IsValidAdditive() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312674)

<a id="sym-1281272"></a>

## UAimOffsetBlendSpace1D::IsValidAdditiveType

Source/Runtime/Engine/Classes/Animation/AimOffsetBlendSpace1D.h, строка 23 · prototype

```
bool UAimOffsetBlendSpace1D::IsValidAdditiveType(EAdditiveAnimationType AdditiveType) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312676)

<a id="sym-1281273"></a>

## UAimOffsetBlendSpace1D::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/AimOffsetBlendSpace1D.h, строка 24 · prototype

```
bool UAimOffsetBlendSpace1D::IsValidAdditive() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312677)

<a id="sym-1281274"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimBank,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1281275"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 47 · function

```
FArchive & operator <<(FArchive & Ar,FSkinnedAssetMapping & AssetMapping)
```

Границы Ctags · строки 47–54

```
49 Операция — Ar << AssetMapping.MeshGlobalRefPose
50 Операция — Ar << AssetMapping.PositionKeys
51 Операция — Ar << AssetMapping.RotationKeys
52 Операция — Ar << AssetMapping.BoneCount
53 Возвращает Ar
```

<a id="sym-1281276"></a>

## FAnimBankEntry::GetPlayLength

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 91 · function

```
float FAnimBankEntry::GetPlayLength() const
```

AST · строки 91–95

```
93 Объявляет — const float SampleInterval = 1.0f / ANIM_BANK_SAMPLE_RATE;
94 Возвращает float(FrameCount - 1) * SampleInterval
```

<a id="sym-1281277"></a>

## FAnimBankEntry::IsLooping

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 97 · function

```
bool FAnimBankEntry::IsLooping() const
```

AST · строки 97–100

```
99 Возвращает (Flags & ANIM_BANK_FLAG_LOOPING) != 0
```

<a id="sym-1281278"></a>

## FAnimBankEntry::IsAutoStart

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 102 · function

```
bool FAnimBankEntry::IsAutoStart() const
```

AST · строки 102–105

```
104 Возвращает (Flags & ANIM_BANK_FLAG_AUTOSTART) != 0
```

<a id="sym-1281279"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 108 · function

```
FArchive & operator <<(FArchive & Ar,FAnimBankEntry & BankEntry)
```

Границы Ctags · строки 108–120

```
110 Операция — Ar << BankEntry.PositionKeys
111 Операция — Ar << BankEntry.RotationKeys
112 Операция — Ar << BankEntry.ScalingKeys
113 Операция — Ar << BankEntry.SampledBounds
114 Операция — Ar << BankEntry.Position
115 Операция — Ar << BankEntry.PlayRate
116 Операция — Ar << BankEntry.FrameCount
117 Операция — Ar << BankEntry.KeyCount
118 Операция — Ar << BankEntry.Flags
119 Возвращает Ar
```

<a id="sym-1281280"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 128 · function

```
FArchive & operator <<(FArchive & Ar,FAnimBankData & BankData)
```

Границы Ctags · строки 128–133

```
130 Операция — Ar << BankData.Mapping
131 Операция — Ar << BankData.Entries
132 Возвращает Ar
```

<a id="sym-1281281"></a>

## FAnimBankSequence::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 138 · prototype

```
FAnimBankSequence::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281282"></a>

## FAnimBankSequence::FAnimBankSequence

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 163 · function

```
FAnimBankSequence::FAnimBankSequence()
```

AST · строки 163–171

```
165 Записывает в Sequence значение nullptr
166 Записывает в BoundsScale значение 1.0f
167 Записывает в PlayRate значение 1.0f
168 Записывает в bLooping значение true
169 Записывает в bAutoStart значение true
170 Записывает в Position значение 0.0f
```

<a id="sym-1281283"></a>

## FAnimBankSequence::ValidatePosition

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 173 · prototype

```
void FAnimBankSequence::ValidatePosition()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312774)

<a id="sym-1281284"></a>

## UAnimBank::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 183 · prototype

```
UAnimBank::DECLARE_MULTICAST_DELEGATE(FOnGPUDataChanged)
```

Явное объявление · строки 183–183

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGPUDataChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1281285"></a>

## UAnimBank::Serialize

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 196 · prototype

```
void UAnimBank::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312713)

<a id="sym-1281286"></a>

## UAnimBank::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 197 · prototype

```
void UAnimBank::PostLoad()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312714)

<a id="sym-1281287"></a>

## UAnimBank::PreSave

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 198 · prototype

```
void UAnimBank::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312715)

<a id="sym-1281288"></a>

## UAnimBank::BeginDestroy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 199 · prototype

```
void UAnimBank::BeginDestroy()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312716)

<a id="sym-1281289"></a>

## UAnimBank::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 200 · prototype

```
bool UAnimBank::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312717)

<a id="sym-1281290"></a>

## UAnimBank::NeedsLoadForTargetPlatform

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 201 · prototype

```
bool UAnimBank::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312718)

<a id="sym-1281291"></a>

## UAnimBank::GetResourceSizeEx

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 203 · prototype

```
void UAnimBank::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312719)

<a id="sym-1281292"></a>

## UAnimBank::InitResources

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 205 · prototype

```
void UAnimBank::InitResources()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312720)

<a id="sym-1281293"></a>

## UAnimBank::ReleaseResources

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 206 · prototype

```
void UAnimBank::ReleaseResources()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312721)

<a id="sym-1281294"></a>

## UAnimBank::GetData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 208 · function

```
const FAnimBankData & UAnimBank::GetData() const
```

Границы Ctags · строки 208–214

```
210 Ветка препроцессора — #if WITH_EDITOR
211   Вызывает ensure(!IsCompiling())
213 Возвращает Data
```

<a id="sym-1281295"></a>

## UAnimBank::GetSequencePlayLength

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 217 · prototype

```
float UAnimBank::GetSequencePlayLength(int32 SequenceIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312745)

<a id="sym-1281296"></a>

## UAnimBank::IsSequenceLooping

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 220 · prototype

```
bool UAnimBank::IsSequenceLooping(int32 SequenceIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312746)

<a id="sym-1281297"></a>

## UAnimBank::GetSequenceCount

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 223 · function

```
float UAnimBank::GetSequenceCount() const
```

AST · строки 223–230

```
225 Ветка препроцессора — #if WITH_EDITORONLY_DATA
226   Возвращает static_cast<float>(Sequences.Num())
227   Ветка препроцессора — #else
228     Возвращает static_cast<float>(GetData().Entries.Num())
```

<a id="sym-1281298"></a>

## UAnimBank::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 233 · prototype

```
void UAnimBank::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312722)

<a id="sym-1281299"></a>

## UAnimBank::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 234 · prototype

```
void UAnimBank::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312723)

<a id="sym-1281300"></a>

## UAnimBank::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 235 · prototype

```
bool UAnimBank::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312724)

<a id="sym-1281301"></a>

## UAnimBank::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 236 · prototype

```
void UAnimBank::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312725)

<a id="sym-1281302"></a>

## UAnimBank::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 238 · prototype

```
bool UAnimBank::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312726)

<a id="sym-1281303"></a>

## UAnimBank::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 239 · prototype

```
void UAnimBank::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312729)

<a id="sym-1281304"></a>

## UAnimBank::IsCompiling

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 242 · prototype

```
bool UAnimBank::IsCompiling() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312730)

Комментарий исходника

```
Returns whether or not the asset is currently being compiled
```

<a id="sym-1281305"></a>

## UAnimBank::TryCancelAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 247 · prototype

```
bool UAnimBank::TryCancelAsyncTasks()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312731)

Комментарий исходника

```
Try to cancel any pending async tasks.
 Returns true if there is no more async tasks pending, false otherwise.
```

<a id="sym-1281306"></a>

## UAnimBank::IsAsyncTaskComplete

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 250 · prototype

```
bool UAnimBank::IsAsyncTaskComplete() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312732)

Комментарий исходника

```
Returns false if there is currently an async task running
```

<a id="sym-1281307"></a>

## UAnimBank::WaitForAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 256 · prototype

```
bool UAnimBank::WaitForAsyncTasks(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312733)

Комментарий исходника

```
Wait until all async tasks are complete, up to a time limit
Returns true if all tasks are completed
```

<a id="sym-1281308"></a>

## UAnimBank::FinishAsyncTasks

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 259 · prototype

```
void UAnimBank::FinishAsyncTasks()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312734)

Комментарий исходника

```
Make sure all async tasks are completed before returning
```

<a id="sym-1281309"></a>

## UAnimBank::RegisterOnGPUDataChanged

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 262 · prototype

```
FDelegateHandle UAnimBank::RegisterOnGPUDataChanged(const FOnRebuild & Delegate)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312741)

<a id="sym-1281310"></a>

## UAnimBank::UnregisterOnGPUDataChanged

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 263 · prototype

```
void UAnimBank::UnregisterOnGPUDataChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312742)

<a id="sym-1281311"></a>

## UAnimBank::UnregisterOnGPUDataChanged

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 264 · prototype

```
void UAnimBank::UnregisterOnGPUDataChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312743)

<a id="sym-1281312"></a>

## UAnimBank::NotifyOnGPUDataChanged

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 265 · prototype

```
void UAnimBank::NotifyOnGPUDataChanged()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312744)

<a id="sym-1281313"></a>

## UAnimBank::Reschedule

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 271 · prototype

```
void UAnimBank::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312735)

<a id="sym-1281314"></a>

## UAnimBank::CreateDerivedDataKeyHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 273 · prototype

```
FIoHash UAnimBank::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312736)

<a id="sym-1281315"></a>

## UAnimBank::BeginCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 274 · prototype

```
FIoHash UAnimBank::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312737)

<a id="sym-1281316"></a>

## UAnimBank::PollCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 275 · prototype

```
bool UAnimBank::PollCacheDerivedData(const FIoHash & KeyHash) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312738)

<a id="sym-1281317"></a>

## UAnimBank::EndCacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 276 · prototype

```
void UAnimBank::EndCacheDerivedData(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312739)

<a id="sym-1281318"></a>

## UAnimBank::CacheDerivedData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 279 · prototype

```
FAnimBankData & UAnimBank::CacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312740)

Комментарий исходника

```
Synchronously cache and return derived data for the target platform.
```

<a id="sym-1281319"></a>

## UAnimBank::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 295 · prototype

```
UAnimBank::DECLARE_EVENT_OneParam(UAnimBank,FOnDependenciesChanged,UAnimBank *)
```

Явное объявление · строки 295–295

```
Объявляет событие. Аргументы объявления — (UAnimBank,FOnDependenciesChanged,UAnimBank *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1281320"></a>

## FAnimBankItem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 305 · prototype

```
FAnimBankItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281321"></a>

## FAnimBankItem::FAnimBankItem

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 313 · prototype

```
FAnimBankItem::FAnimBankItem()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312777)

<a id="sym-1281322"></a>

## FAnimBankItem::FAnimBankItem

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 314 · prototype

```
FAnimBankItem::FAnimBankItem(const FAnimBankItem & InBankItem)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312778)

<a id="sym-1281323"></a>

## FAnimBankItem::FAnimBankItem

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 315 · prototype

```
FAnimBankItem::FAnimBankItem(const FSoftAnimBankItem & InBankItem)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312779)

<a id="sym-1281324"></a>

## FAnimBankItem::operator !=

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 317 · prototype

```
bool FAnimBankItem::operator !=(const FAnimBankItem & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312780)

<a id="sym-1281325"></a>

## FAnimBankItem::operator ==

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 318 · prototype

```
bool FAnimBankItem::operator ==(const FAnimBankItem & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312781)

<a id="sym-1281326"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 321 · function

```
uint32 GetTypeHash(const FAnimBankItem & Key)
```

AST · строки 321–324

```
323 Возвращает HashCombine(GetTypeHash(Key.BankAsset.Get()), GetTypeHash(Key.SequenceIndex))
```

<a id="sym-1281327"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 326 · function

```
uint32 GetTypeHash(const TArray<FAnimBankItem> & InBankItems)
```

AST · строки 326–334

```
328 Объявляет — uint32 Hash = 0;
329 Перебор — for (const FAnimBankItem& BankItem : InBankItems)
331   Записывает в Hash значение HashCombine(Hash, GetTypeHash(BankItem))
333 Возвращает Hash
```

<a id="sym-1281328"></a>

## FSoftAnimBankItem::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 339 · prototype

```
FSoftAnimBankItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281329"></a>

## FSoftAnimBankItem::FSoftAnimBankItem

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 347 · prototype

```
FSoftAnimBankItem::FSoftAnimBankItem()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312782)

<a id="sym-1281330"></a>

## FSoftAnimBankItem::FSoftAnimBankItem

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 348 · prototype

```
FSoftAnimBankItem::FSoftAnimBankItem(const FSoftAnimBankItem & InBankItem)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312783)

<a id="sym-1281331"></a>

## FSoftAnimBankItem::FSoftAnimBankItem

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 349 · prototype

```
FSoftAnimBankItem::FSoftAnimBankItem(const FAnimBankItem & InBankItem)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312784)

<a id="sym-1281332"></a>

## FSoftAnimBankItem::operator !=

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 351 · prototype

```
bool FSoftAnimBankItem::operator !=(const FSoftAnimBankItem & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312785)

<a id="sym-1281333"></a>

## FSoftAnimBankItem::operator ==

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 352 · prototype

```
bool FSoftAnimBankItem::operator ==(const FSoftAnimBankItem & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312786)

<a id="sym-1281334"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 355 · function

```
uint32 GetTypeHash(const FSoftAnimBankItem & Key)
```

AST · строки 355–358

```
357 Возвращает HashCombine(GetTypeHash(Key.BankAsset.Get()), GetTypeHash(Key.SequenceIndex))
```

<a id="sym-1281335"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 360 · function

```
uint32 GetTypeHash(const TArray<FSoftAnimBankItem> & InBankItems)
```

AST · строки 360–368

```
362 Объявляет — uint32 Hash = 0;
363 Перебор — for (const FSoftAnimBankItem& BankItem : InBankItems)
365   Записывает в Hash значение HashCombine(Hash, GetTypeHash(BankItem))
367 Возвращает Hash
```

<a id="sym-1281336"></a>

## FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 374 · prototype

```
FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312787)

<a id="sym-1281337"></a>

## FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 375 · prototype

```
FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase(ENoInit)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312788)

<a id="sym-1281338"></a>

## FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 376 · prototype

```
FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase(const FSkinnedMeshComponentDescriptorBase &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312789)

<a id="sym-1281339"></a>

## FSkinnedMeshComponentDescriptorBase::~FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 377 · prototype

```
FSkinnedMeshComponentDescriptorBase::~FSkinnedMeshComponentDescriptorBase()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312790)

<a id="sym-1281340"></a>

## FSkinnedMeshComponentDescriptorBase::CreateComponent

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 379 · prototype

```
UInstancedSkinnedMeshComponent * FSkinnedMeshComponentDescriptorBase::CreateComponent(UObject * Outer,FName Name=NAME_None,EObjectFlags ObjectFlags=EObjectFlags::RF_NoFlags) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312791)

<a id="sym-1281341"></a>

## FSkinnedMeshComponentDescriptorBase::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 381 · prototype

```
void FSkinnedMeshComponentDescriptorBase::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312792)

<a id="sym-1281342"></a>

## FSkinnedMeshComponentDescriptorBase::InitComponent

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 382 · prototype

```
void FSkinnedMeshComponentDescriptorBase::InitComponent(UInstancedSkinnedMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312793)

<a id="sym-1281343"></a>

## FSkinnedMeshComponentDescriptorBase::operator !=

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 384 · prototype

```
bool FSkinnedMeshComponentDescriptorBase::operator !=(const FSkinnedMeshComponentDescriptorBase & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312794)

<a id="sym-1281344"></a>

## FSkinnedMeshComponentDescriptorBase::operator ==

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 385 · prototype

```
bool FSkinnedMeshComponentDescriptorBase::operator ==(const FSkinnedMeshComponentDescriptorBase & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312795)

<a id="sym-1281345"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 498 · prototype

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312796)

<a id="sym-1281346"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 499 · prototype

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor(ENoInit)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312797)

<a id="sym-1281347"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 500 · prototype

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor(const FSkinnedMeshComponentDescriptor &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312798)

<a id="sym-1281348"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 501 · prototype

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor(const FSoftSkinnedMeshComponentDescriptor &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312800)

<a id="sym-1281349"></a>

## FSkinnedMeshComponentDescriptor::~FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 502 · prototype

```
FSkinnedMeshComponentDescriptor::~FSkinnedMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312799)

<a id="sym-1281350"></a>

## FSkinnedMeshComponentDescriptor::CreateComponent

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 504 · prototype

```
UInstancedSkinnedMeshComponent * FSkinnedMeshComponentDescriptor::CreateComponent(UObject * Outer,FName Name=NAME_None,EObjectFlags ObjectFlags=EObjectFlags::RF_NoFlags) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312801)

<a id="sym-1281351"></a>

## FSkinnedMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 506 · prototype

```
void FSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312802)

<a id="sym-1281352"></a>

## FSkinnedMeshComponentDescriptor::ComputeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 507 · prototype

```
uint32 FSkinnedMeshComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312803)

<a id="sym-1281353"></a>

## FSkinnedMeshComponentDescriptor::InitComponent

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 508 · prototype

```
void FSkinnedMeshComponentDescriptor::InitComponent(UInstancedSkinnedMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312804)

<a id="sym-1281354"></a>

## FSkinnedMeshComponentDescriptor::PostLoadFixup

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 510 · prototype

```
void FSkinnedMeshComponentDescriptor::PostLoadFixup(UObject * Loader)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312805)

<a id="sym-1281355"></a>

## FSkinnedMeshComponentDescriptor::operator !=

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 512 · prototype

```
bool FSkinnedMeshComponentDescriptor::operator !=(const FSkinnedMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312806)

<a id="sym-1281356"></a>

## FSkinnedMeshComponentDescriptor::operator ==

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 513 · prototype

```
bool FSkinnedMeshComponentDescriptor::operator ==(const FSkinnedMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312807)

<a id="sym-1281357"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 515 · function

```
uint32 GetTypeHash(const FSkinnedMeshComponentDescriptor & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает Key.GetTypeHash()
```

<a id="sym-1281358"></a>

## FSkinnedMeshComponentDescriptor::GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 520 · function

```
uint32 FSkinnedMeshComponentDescriptor::GetTypeHash() const
```

AST · строки 520–527

```
522 Если (Hash == 0)
524   Вызывает ComputeHash()
526 Возвращает Hash
```

<a id="sym-1281359"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 542 · prototype

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312808)

<a id="sym-1281360"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 543 · prototype

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor(ENoInit)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312809)

<a id="sym-1281361"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 544 · prototype

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor(const FSkinnedMeshComponentDescriptor &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312812)

<a id="sym-1281362"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 545 · prototype

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor(const FSoftSkinnedMeshComponentDescriptor &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312810)

<a id="sym-1281363"></a>

## FSoftSkinnedMeshComponentDescriptor::~FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 546 · prototype

```
FSoftSkinnedMeshComponentDescriptor::~FSoftSkinnedMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312811)

<a id="sym-1281364"></a>

## FSoftSkinnedMeshComponentDescriptor::CreateComponent

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 548 · prototype

```
UInstancedSkinnedMeshComponent * FSoftSkinnedMeshComponentDescriptor::CreateComponent(UObject * Outer,FName Name=NAME_None,EObjectFlags ObjectFlags=EObjectFlags::RF_NoFlags) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312813)

<a id="sym-1281365"></a>

## FSoftSkinnedMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 550 · prototype

```
void FSoftSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312814)

<a id="sym-1281366"></a>

## FSoftSkinnedMeshComponentDescriptor::ComputeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 551 · prototype

```
uint32 FSoftSkinnedMeshComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312815)

<a id="sym-1281367"></a>

## FSoftSkinnedMeshComponentDescriptor::InitComponent

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 552 · prototype

```
void FSoftSkinnedMeshComponentDescriptor::InitComponent(UInstancedSkinnedMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312816)

<a id="sym-1281368"></a>

## FSoftSkinnedMeshComponentDescriptor::PostLoadFixup

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 554 · prototype

```
void FSoftSkinnedMeshComponentDescriptor::PostLoadFixup(UObject * Loader)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312817)

<a id="sym-1281369"></a>

## FSoftSkinnedMeshComponentDescriptor::operator !=

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 556 · prototype

```
bool FSoftSkinnedMeshComponentDescriptor::operator !=(const FSoftSkinnedMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312818)

<a id="sym-1281370"></a>

## FSoftSkinnedMeshComponentDescriptor::operator ==

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 557 · prototype

```
bool FSoftSkinnedMeshComponentDescriptor::operator ==(const FSoftSkinnedMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312819)

<a id="sym-1281371"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 559 · function

```
uint32 GetTypeHash(const FSoftSkinnedMeshComponentDescriptor & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает Key.GetTypeHash()
```

<a id="sym-1281372"></a>

## FSoftSkinnedMeshComponentDescriptor::GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 564 · function

```
uint32 FSoftSkinnedMeshComponentDescriptor::GetTypeHash() const
```

AST · строки 564–571

```
566 Если (Hash == 0)
568   Вызывает ComputeHash()
570 Возвращает Hash
```

<a id="sym-1281373"></a>

## FAnimBankTrackPackedData::Pack

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 590 · function

```
FAnimBankTrackPackedData FAnimBankTrackPackedData::Pack(FAnimSequenceTrackAutoPlayData AutoPlayData)
```

AST · строки 590–601

```
592 Объявляет — FAnimBankTrackPackedData Data;
593 Записывает в Data.ItemIndex значение AutoPlayData.SequenceIndex
594 Записывает в Data.bAutoPlay значение 1
595 Записывает в Data.LoopMode значение static_cast<uint32>(AutoPlayData.LoopMode)
596 Записывает в Data.bHasPreviousPosition значение true
597 Записывает в Data.Position значение AutoPlayData.Position
598 Записывает в Data.PreviousPosition значение AutoPlayData.Position
599 Записывает в Data.PlayRate значение AutoPlayData.PlayRate
600 Возвращает Data
```

<a id="sym-1281374"></a>

## FAnimBankTrackPackedData::IsAutoPlay

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 603 · function

```
bool FAnimBankTrackPackedData::IsAutoPlay() const
```

AST · строки 603–606

```
605 Возвращает bAutoPlay
```

<a id="sym-1281375"></a>

## FAnimBankTrackPackedData::UnpackAutoPlay

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 608 · function

```
FAnimSequenceTrackAutoPlayData FAnimBankTrackPackedData::UnpackAutoPlay() const
```

AST · строки 608–618

```
610 Вызывает check(IsAutoPlay())
612 Объявляет — FAnimSequenceTrackAutoPlayData Data;
613 Записывает в Data.SequenceIndex значение ItemIndex
614 Записывает в Data.Position значение Position
615 Записывает в Data.PlayRate значение PlayRate
616 Записывает в Data.LoopMode значение static_cast<EAnimSequenceTrackLoopMode>(LoopMode)
617 Возвращает Data
```

<a id="sym-1281376"></a>

## FAnimBankTrackPackedData::Pack

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 623 · function

```
FAnimBankTrackPackedData FAnimBankTrackPackedData::Pack(FAnimSequenceTrackManualData ManualData)
```

AST · строки 623–634

```
625 Объявляет — FAnimBankTrackPackedData Data;
626 Записывает в Data.ItemIndex значение ManualData.SequenceIndex
627 Записывает в Data.bAutoPlay значение 0
628 Записывает в Data.LoopMode значение 0
629 Записывает в Data.bHasPreviousPosition значение false
630 Записывает в Data.Position значение ManualData.Position
631 Записывает в Data.PreviousPosition значение ManualData.Position
632 Записывает в Data.PlayRate значение 0.0f
633 Возвращает Data
```

<a id="sym-1281377"></a>

## FAnimBankTrackPackedData::IsManual

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 636 · function

```
bool FAnimBankTrackPackedData::IsManual() const
```

Возвращает результат применения оператора ! к bAutoPlay.

AST · строки 636–639

```
638 Возвращает !bAutoPlay
```

<a id="sym-1281378"></a>

## FAnimBankTrackPackedData::UnpackManual

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 641 · function

```
FAnimSequenceTrackManualData FAnimBankTrackPackedData::UnpackManual() const
```

AST · строки 641–649

```
643 Вызывает check(IsManual())
645 Объявляет — FAnimSequenceTrackManualData Data;
646 Записывает в Data.SequenceIndex значение ItemIndex
647 Записывает в Data.Position значение Position
648 Возвращает Data
```

<a id="sym-1281379"></a>

## FAnimBankTrackPackedData::GetItemIndex

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 653 · function

```
int32 FAnimBankTrackPackedData::GetItemIndex() const
```

AST · строки 653–656

```
655 Возвращает ItemIndex
```

<a id="sym-1281380"></a>

## FAnimBankTrackPackedData::GetPosition

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 658 · function

```
float FAnimBankTrackPackedData::GetPosition() const
```

AST · строки 658–661

```
660 Возвращает Position
```

<a id="sym-1281381"></a>

## FAnimBankTrackPackedData::GetPreviousPosition

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 663 · function

```
float FAnimBankTrackPackedData::GetPreviousPosition() const
```

AST · строки 663–666

```
665 Возвращает PreviousPosition
```

<a id="sym-1281382"></a>

## FAnimBankTrackPackedData::HasPreviousPosition

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 668 · function

```
bool FAnimBankTrackPackedData::HasPreviousPosition() const
```

AST · строки 668–671

```
670 Возвращает bHasPreviousPosition
```

<a id="sym-1281383"></a>

## FAnimBankTrackPackedData::GetLoopMode

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 673 · function

```
EAnimSequenceTrackLoopMode FAnimBankTrackPackedData::GetLoopMode() const
```

AST · строки 673–676

```
675 Возвращает static_cast<EAnimSequenceTrackLoopMode>(LoopMode)
```

<a id="sym-1281384"></a>

## FAnimBankTrackPackedData::Update

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 678 · prototype

```
void FAnimBankTrackPackedData::Update(float SequenceLength,bool bLooping,float DeltaTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312748)

<a id="sym-1281385"></a>

## FAnimBankTrackPackedData::Wrap

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 680 · prototype

```
void FAnimBankTrackPackedData::Wrap(float SequenceLength,bool bLooping)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312749)

<a id="sym-1281386"></a>

## FAnimBankTrackPackedData::Serialize

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 682 · prototype

```
void FAnimBankTrackPackedData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312750)

<a id="sym-1281387"></a>

## FAnimBankTrackPackedData::SetData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 684 · function

```
void FAnimBankTrackPackedData::SetData(const FAnimBankTrackPackedData & RHS)
```

AST · строки 684–687

```
686 Записывает в *this значение RHS
```

<a id="sym-1281388"></a>

## operator <<

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 702 · function

```
FArchive & operator <<(FArchive & Ar,FAnimBankTrackPackedData & Data)
```

Границы Ctags · строки 702–706

```
704 Вызывает Data.Serialize(Ar)
705 Возвращает Ar
```

<a id="sym-1281389"></a>

## FAnimBankRenderData::~FAnimBankRenderData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 713 · prototype

```
FAnimBankRenderData::~FAnimBankRenderData()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312752)

<a id="sym-1281390"></a>

## FAnimBankRenderData::Patch

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 716 · prototype

```
void FAnimBankRenderData::Patch(FAnimBankTrackPool::FPatch && Patch)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312755)

<a id="sym-1281391"></a>

## FAnimBankRenderData::InsertProxy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 717 · prototype

```
void FAnimBankRenderData::InsertProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312753)

<a id="sym-1281392"></a>

## FAnimBankRenderData::RemoveProxy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 718 · prototype

```
void FAnimBankRenderData::RemoveProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312754)

<a id="sym-1281393"></a>

## FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 732 · prototype

```
FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy(TConstArrayView<FAnimBankItem> AnimBankItems,FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312757)

<a id="sym-1281394"></a>

## FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 733 · prototype

```
FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy(TConstArrayView<FAnimBankItem> AnimBankItems,FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy,FAnimBankRenderData & RenderData)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312758)

<a id="sym-1281395"></a>

## FAnimBankTransformProviderProxy::CreateRenderThreadResources

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 736 · prototype

```
void FAnimBankTransformProviderProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312759)

<a id="sym-1281396"></a>

## FAnimBankTransformProviderProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 737 · prototype

```
void FAnimBankTransformProviderProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312760)

<a id="sym-1281397"></a>

## FAnimBankTransformProviderProxy::GetTracks

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 739 · function

```
FAnimBankTrackPool & FAnimBankTransformProviderProxy::GetTracks()
```

Границы Ctags · строки 739–742

```
741 Возвращает *Tracks
```

<a id="sym-1281398"></a>

## FAnimBankTransformProviderProxy::GetAnimBankItems

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 744 · function

```
TConstArrayView<FAnimBankItem> FAnimBankTransformProviderProxy::GetAnimBankItems() const
```

AST · строки 744–747

```
746 Возвращает AnimBankItems
```

<a id="sym-1281399"></a>

## FAnimBankTransformProviderProxy::GetSceneExtensionProxy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 749 · function

```
const FInstancedSkinningSceneExtensionProxy * FAnimBankTransformProviderProxy::GetSceneExtensionProxy() const
```

AST · строки 749–752

```
751 Возвращает SceneExtensionProxy
```

<a id="sym-1281400"></a>

## IAnimBankTransformProvider::~IAnimBankTransformProvider

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 767 · prototype

```
IAnimBankTransformProvider::~IAnimBankTransformProvider()
```

Явное объявление · строки 767–767

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281401"></a>

## IAnimBankTransformProvider::RegisterAnimBank

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 769 · function

```
void IAnimBankTransformProvider::RegisterAnimBank(FAnimBankTransformProviderProxy * Proxy)
```

AST · строки 769–769

```
769 Пустое тело функции.
```

<a id="sym-1281402"></a>

## IAnimBankTransformProvider::UnregisterAnimBank

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 770 · function

```
void IAnimBankTransformProvider::UnregisterAnimBank(FAnimBankTransformProviderProxy * Proxy)
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1281403"></a>

## UAnimBankData::IsEnabled

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 779 · prototype

```
bool UAnimBankData::IsEnabled() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312761)

<a id="sym-1281404"></a>

## UAnimBankData::IsGpuOnly

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 780 · function

```
bool UAnimBankData::IsGpuOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 780–780

```
780 Возвращает true
```

<a id="sym-1281405"></a>

## UAnimBankData::GetTransformProviderID

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 781 · prototype

```
const FGuid & UAnimBankData::GetTransformProviderID() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312762)

<a id="sym-1281406"></a>

## UAnimBankData::GetUniqueAnimationCount

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 782 · prototype

```
uint32 UAnimBankData::GetUniqueAnimationCount() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312763)

<a id="sym-1281407"></a>

## UAnimBankData::UsesSkeletonBatching

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 783 · prototype

```
bool UAnimBankData::UsesSkeletonBatching() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312764)

<a id="sym-1281408"></a>

## UAnimBankData::HasAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 784 · prototype

```
bool UAnimBankData::HasAnimationBounds() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312765)

<a id="sym-1281409"></a>

## UAnimBankData::GetAnimationBounds

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 785 · prototype

```
bool UAnimBankData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312766)

<a id="sym-1281410"></a>

## UAnimBankData::GetSkinningDataOffset

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 786 · prototype

```
uint32 UAnimBankData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312767)

<a id="sym-1281411"></a>

## UAnimBankData::CreateRenderProxy

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 787 · prototype

```
FTransformProviderRenderProxy * UAnimBankData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312769)

<a id="sym-1281412"></a>

## UAnimBankData::IsCompiling

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 788 · prototype

```
bool UAnimBankData::IsCompiling() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312770)

<a id="sym-1281413"></a>

## UAnimBankData::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 791 · prototype

```
void UAnimBankData::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312771)

<a id="sym-1281414"></a>

## UAnimBankData::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 792 · prototype

```
bool UAnimBankData::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312772)

<a id="sym-1281415"></a>

## UAnimBankData::GetSequencePlayLength

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 801 · prototype

```
float UAnimBankData::GetSequencePlayLength(int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312773)

Комментарий исходника

```
Returns the play length for an anim bank item.
```

<a id="sym-1281416"></a>

## UAnimBankData::IsAnimBankValid

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 804 · prototype

```
bool UAnimBankData::IsAnimBankValid(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312768)

<a id="sym-1281417"></a>

## UE::AnimBank::ConvertLocalToGlobalSpaceTransforms

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 812 · prototype

```
void UE::AnimBank::ConvertLocalToGlobalSpaceTransforms(const FReferenceSkeleton & InRefSkeleton,const TArray<FTransform> & InLocalSpaceTransforms,TArray<FTransform> & OutGlobalSpaceTransforms)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312775)

Комментарий исходника

```
Convert a list of transforms from bone/local space to mesh/global space by walking through the
hierarchy of a reference skeleton.
```

<a id="sym-1281418"></a>

## UE::AnimBank::BuildSkinnedAssetMapping

Source/Runtime/Engine/Classes/Animation/AnimBank.h, строка 818 · prototype

```
void UE::AnimBank::BuildSkinnedAssetMapping(const USkinnedAsset & Asset,FSkinnedAssetMapping & Mapping)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312776)

<a id="sym-1281419"></a>

## FAnimGroupInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 25 · prototype

```
FAnimGroupInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281420"></a>

## FAnimGroupInfo::FAnimGroupInfo

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 33 · function

```
FAnimGroupInfo::FAnimGroupInfo()
```

AST · строки 33–36

```
34 Инициализирует — : Color(FLinearColor::White)
35 Пустое тело функции.
```

<a id="sym-1281421"></a>

## FAnimParentNodeAssetOverride::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 42 · prototype

```
FAnimParentNodeAssetOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281422"></a>

## FAnimParentNodeAssetOverride::FAnimParentNodeAssetOverride

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 49 · function

```
FAnimParentNodeAssetOverride::FAnimParentNodeAssetOverride(FGuid InGuid,UAnimationAsset * InNewAsset)
```

AST · строки 49–52

```
50 Инициализирует — : NewAsset(InNewAsset) , ParentNodeGuid(InGuid)
52 Пустое тело функции.
```

<a id="sym-1281423"></a>

## FAnimParentNodeAssetOverride::FAnimParentNodeAssetOverride

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 54 · function

```
FAnimParentNodeAssetOverride::FAnimParentNodeAssetOverride()
```

AST · строки 54–56

```
55 Инициализирует — : NewAsset(NULL)
56 Пустое тело функции.
```

<a id="sym-1281424"></a>

## FAnimParentNodeAssetOverride::operator ==

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 58 · function

```
bool FAnimParentNodeAssetOverride::operator ==(const FAnimParentNodeAssetOverride & Other)
```

Результат определяет оператор == для левого операнда ParentNodeGuid и правого операнда Other.ParentNodeGuid.

AST · строки 58–61

```
60 Возвращает ParentNodeGuid == Other.ParentNodeGuid
```

<a id="sym-1281425"></a>

## UAnimBlueprint::GetAnimBlueprintGeneratedClass

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 124 · prototype

```
class:UAnimBlueprintGeneratedClass * UAnimBlueprint::GetAnimBlueprintGeneratedClass() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312615)

Комментарий исходника

```
@todo document
```

<a id="sym-1281426"></a>

## UAnimBlueprint::GetAnimBlueprintSkeletonClass

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 127 · prototype

```
class:UAnimBlueprintGeneratedClass * UAnimBlueprint::GetAnimBlueprintSkeletonClass() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312616)

Комментарий исходника

```
@todo document
```

<a id="sym-1281427"></a>

## UAnimBlueprint::Serialize

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 129 · prototype

```
void UAnimBlueprint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312617)

<a id="sym-1281428"></a>

## UAnimBlueprint::GetBlueprintClass

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 133 · prototype

```
UClass * UAnimBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312618)

<a id="sym-1281429"></a>

## UAnimBlueprint::GetAssetOverrideForNode

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 138 · prototype

```
FAnimParentNodeAssetOverride * UAnimBlueprint::GetAssetOverrideForNode(FGuid NodeGuid,bool bIgnoreSelf=false) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312622)

Комментарий исходника

```
Inspects the hierarchy and looks for an override for the requested node GUID
@param NodeGuid - Guid of the node to search for
@param bIgnoreSelf - Ignore this blueprint and only search parents, handy for finding parent overrides
```

<a id="sym-1281430"></a>

## UAnimBlueprint::GetAssetOverrides

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 143 · prototype

```
bool UAnimBlueprint::GetAssetOverrides(TArray<FAnimParentNodeAssetOverride * > & OutOverrides)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312624)

Комментарий исходника

```
Inspects the hierarchy and builds a list of all asset overrides for this blueprint
@param OutOverrides - Array to fill with overrides
@return bool - Whether any overrides were found
```

<a id="sym-1281431"></a>

## UAnimBlueprint::SupportedByDefaultBlueprintFactory

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 146 · function

```
bool UAnimBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–149

```
148 Возвращает false
```

<a id="sym-1281432"></a>

## UAnimBlueprint::IsValidForBytecodeOnlyRecompile

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 151 · function

```
bool UAnimBlueprint::IsValidForBytecodeOnlyRecompile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1281433"></a>

## UAnimBlueprint::CanAlwaysRecompileWhilePlayingInEditor

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 152 · prototype

```
bool UAnimBlueprint::CanAlwaysRecompileWhilePlayingInEditor() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312628)

<a id="sym-1281434"></a>

## UAnimBlueprint::FindOrAddGroup

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 156 · prototype

```
int32 UAnimBlueprint::FindOrAddGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312619)

Комментарий исходника

```
Finds the index of the specified group, or creates a new entry for it (unless the name is NAME_None, which will return INDEX_NONE)
```

<a id="sym-1281435"></a>

## UAnimBlueprint::FindRootAnimBlueprint

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 159 · prototype

```
UAnimBlueprint * UAnimBlueprint::FindRootAnimBlueprint(const UAnimBlueprint * DerivedBlueprint)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312620)

Комментарий исходника

```
Returns the most base anim blueprint for a given blueprint (if it is inherited from another anim blueprint, returning null if only native / non-anim BP classes are it's parent)
```

<a id="sym-1281436"></a>

## UAnimBlueprint::GetParentAnimBlueprint

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 162 · prototype

```
UAnimBlueprint * UAnimBlueprint::GetParentAnimBlueprint(const UAnimBlueprint * DerivedBlueprint)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312621)

Комментарий исходника

```
Returns the parent anim blueprint for a given blueprint (if it is inherited from another anim blueprint, returning null if only native / non-anim BP classes are it's parent)
```

<a id="sym-1281437"></a>

## UAnimBlueprint::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 164 · prototype

```
UAnimBlueprint::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOverrideChangedMulticaster,FGuid,UAnimationAsset *)
```

Явное объявление · строки 164–164

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverrideChangedMulticaster,FGuid,UAnimationAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1281438"></a>

## UAnimBlueprint::RegisterOnOverrideChanged

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 168 · function

```
void UAnimBlueprint::RegisterOnOverrideChanged(const FOnOverrideChanged & Delegate)
```

Передаёт управление OnOverrideChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает OnOverrideChanged.Add(Delegate)
```

<a id="sym-1281439"></a>

## UAnimBlueprint::UnregisterOnOverrideChanged

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 173 · function

```
void UAnimBlueprint::UnregisterOnOverrideChanged(SWidget * Widget)
```

Передаёт управление OnOverrideChanged.RemoveAll с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает OnOverrideChanged.RemoveAll(Widget)
```

<a id="sym-1281440"></a>

## UAnimBlueprint::NotifyOverrideChange

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 178 · function

```
void UAnimBlueprint::NotifyOverrideChange(FAnimParentNodeAssetOverride & Override)
```

Передаёт управление OnOverrideChanged.Broadcast с аргументами Override.ParentNodeGuid, Override.NewAsset. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает OnOverrideChanged.Broadcast(Override.ParentNodeGuid, Override.NewAsset)
```

<a id="sym-1281441"></a>

## UAnimBlueprint::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 183 · prototype

```
void UAnimBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312626)

<a id="sym-1281442"></a>

## UAnimBlueprint::FindDiffs

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 184 · prototype

```
bool UAnimBlueprint::FindDiffs(const UBlueprint * OtherBlueprint,FDiffResults & Results) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312629)

<a id="sym-1281443"></a>

## UAnimBlueprint::SetObjectBeingDebugged

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 185 · prototype

```
void UAnimBlueprint::SetObjectBeingDebugged(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312630)

<a id="sym-1281444"></a>

## UAnimBlueprint::SupportsAnimLayers

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 186 · prototype

```
bool UAnimBlueprint::SupportsAnimLayers() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312632)

<a id="sym-1281445"></a>

## UAnimBlueprint::SupportsEventGraphs

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 187 · prototype

```
bool UAnimBlueprint::SupportsEventGraphs() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312631)

<a id="sym-1281446"></a>

## UAnimBlueprint::SupportsDelegates

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 188 · prototype

```
bool UAnimBlueprint::SupportsDelegates() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312633)

<a id="sym-1281447"></a>

## UAnimBlueprint::SupportsMacros

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 189 · prototype

```
bool UAnimBlueprint::SupportsMacros() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312634)

<a id="sym-1281448"></a>

## UAnimBlueprint::SupportsInputEvents

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 190 · prototype

```
bool UAnimBlueprint::SupportsInputEvents() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312635)

<a id="sym-1281449"></a>

## UAnimBlueprint::AllowFunctionOverride

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 191 · prototype

```
bool UAnimBlueprint::AllowFunctionOverride(const UFunction * const InFunction) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312636)

<a id="sym-1281450"></a>

## UAnimBlueprint::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 192 · prototype

```
void UAnimBlueprint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312637)

<a id="sym-1281451"></a>

## UAnimBlueprint::GetTypeActions

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 193 · prototype

```
void UAnimBlueprint::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312638)

<a id="sym-1281452"></a>

## UAnimBlueprint::GetInstanceActions

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 194 · prototype

```
void UAnimBlueprint::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312639)

<a id="sym-1281453"></a>

## UAnimBlueprint::SetPreviewMesh

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 203 · prototype

```
void UAnimBlueprint::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312642)

Комментарий исходника

```
IInterface_PreviewMeshProvider interface
```

<a id="sym-1281454"></a>

## UAnimBlueprint::GetPreviewMesh

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 204 · prototype

```
USkeletalMesh * UAnimBlueprint::GetPreviewMesh(bool bFindIfNotSet=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312640)

<a id="sym-1281455"></a>

## UAnimBlueprint::GetPreviewMesh

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 205 · prototype

```
USkeletalMesh * UAnimBlueprint::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312641)

<a id="sym-1281456"></a>

## UAnimBlueprint::SetPreviewAnimationBlueprint

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 208 · prototype

```
void UAnimBlueprint::SetPreviewAnimationBlueprint(UAnimBlueprint * InPreviewAnimationBlueprint)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312643)

Комментарий исходника

```
Preview anim blueprint support
```

<a id="sym-1281457"></a>

## UAnimBlueprint::GetPreviewAnimationBlueprint

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 209 · prototype

```
UAnimBlueprint * UAnimBlueprint::GetPreviewAnimationBlueprint() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312644)

<a id="sym-1281458"></a>

## UAnimBlueprint::SetPreviewAnimationBlueprintApplicationMethod

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 211 · prototype

```
void UAnimBlueprint::SetPreviewAnimationBlueprintApplicationMethod(EPreviewAnimationBlueprintApplicationMethod InMethod)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312645)

<a id="sym-1281459"></a>

## UAnimBlueprint::GetPreviewAnimationBlueprintApplicationMethod

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 212 · prototype

```
EPreviewAnimationBlueprintApplicationMethod UAnimBlueprint::GetPreviewAnimationBlueprintApplicationMethod() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312646)

<a id="sym-1281460"></a>

## UAnimBlueprint::SetPreviewAnimationBlueprintTag

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 214 · prototype

```
void UAnimBlueprint::SetPreviewAnimationBlueprintTag(FName InTag)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312647)

<a id="sym-1281461"></a>

## UAnimBlueprint::GetPreviewAnimationBlueprintTag

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 215 · prototype

```
FName UAnimBlueprint::GetPreviewAnimationBlueprintTag() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312648)

<a id="sym-1281462"></a>

## UAnimBlueprint::IsObjectBeingDebugged

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 219 · prototype

```
bool UAnimBlueprint::IsObjectBeingDebugged(const UObject * AnimInstance) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312649)

Комментарий исходника

```
Check if the anim instance is the active debug object for this anim BP
```

<a id="sym-1281463"></a>

## UAnimBlueprint::GetDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 222 · prototype

```
FAnimBlueprintDebugData * UAnimBlueprint::GetDebugData() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312650)

Комментарий исходника

```
Get the debug data for this anim BP
```

<a id="sym-1281464"></a>

## UAnimBlueprint::RequestRefreshExtensions

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 228 · function

```
void UAnimBlueprint::RequestRefreshExtensions()
```

Выполняет присваивание bRefreshExtensions из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в bRefreshExtensions значение true
```

<a id="sym-1281465"></a>

## UAnimBlueprint::IsCompatible

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 235 · prototype

```
bool UAnimBlueprint::IsCompatible(const UAnimBlueprint * InAnimBlueprint) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312651)

Комментарий исходника

```
Check if the anim BP is compatible with this one (for linked instancing). Checks target skeleton, template flags
blueprint type.
Note compatibility is directional - e.g. template anim BPs can be instanced within any 'regular' anim BP, but not
vice versa
@param	InAnimBlueprint		The anim blueprint to check for compatibility
```

<a id="sym-1281466"></a>

## UAnimBlueprint::IsCompatibleByAssetString

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 242 · prototype

```
bool UAnimBlueprint::IsCompatibleByAssetString(const FString & InSkeletonAsset,bool bInIsTemplate,bool bInIsInterface) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312652)

Комментарий исходника

```
Check if the asset path of a skeleton, template and interface flags are compatible with this anim blueprint
(for linked instancing)
@param	InSkeletonAsset		The asset path of the skeleton asset used by the anim blueprint
@param	bInIsTemplate		Whether the anim blueprint to check is a template
@param	bInIsInterface		Whether the anim blueprint to check is an interface
```

<a id="sym-1281467"></a>

## UAnimBlueprint::GetDefaultBindingClass

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 245 · function

```
UClass * UAnimBlueprint::GetDefaultBindingClass() const
```

AST · строки 245–245

```
245 Возвращает DefaultBindingClass
```

<a id="sym-1281468"></a>

## UAnimBlueprint::NotifyGraphRenamed

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 247 · prototype

```
void UAnimBlueprint::NotifyGraphRenamed(class UEdGraph * Graph,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312653)

<a id="sym-1281469"></a>

## UAnimBlueprint::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 251 · prototype

```
UAnimBlueprint::DECLARE_EVENT_ThreeParams(UAnimBlueprint,FOnGraphRenamedEvent,UEdGraph *,FName,FName)
```

Явное объявление · строки 251–251

```
Объявляет событие. Аргументы объявления — (UAnimBlueprint,FOnGraphRenamedEvent,UEdGraph *,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1281470"></a>

## UAnimBlueprint::OnGraphRenamedEvent

Source/Runtime/Engine/Classes/Animation/AnimBlueprint.h, строка 252 · function

```
FOnGraphRenamedEvent & UAnimBlueprint::OnGraphRenamedEvent()
```

Границы Ctags · строки 252–252

```
252 Возвращает GraphRenameEvent
```

<a id="sym-1281471"></a>

## FStateMachineStateDebugData::FStateMachineStateDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 41 · function

```
FStateMachineStateDebugData::FStateMachineStateDebugData()
```

AST · строки 41–47

```
42 Инициализирует — : StateMachineIndex(INDEX_NONE) , StateIndex(INDEX_NONE) , Weight(0.0f) , ElapsedTime(0.0f)
46 Пустое тело функции.
```

<a id="sym-1281472"></a>

## FStateMachineStateDebugData::FStateMachineStateDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 49 · function

```
FStateMachineStateDebugData::FStateMachineStateDebugData(int32 InStateMachineIndex,int32 InStateIndex,float InWeight,float InElapsedTime)
```

AST · строки 49–54

```
50 Инициализирует — : StateMachineIndex(InStateMachineIndex) , StateIndex(InStateIndex) , Weight(InWeight) , ElapsedTime(InElapsedTime)
54 Пустое тело функции.
```

<a id="sym-1281473"></a>

## FStateMachineDebugData::FStateMachineDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 76 · function

```
FStateMachineDebugData::FStateMachineDebugData()
```

AST · строки 76–78

```
77 Инициализирует — : MachineIndex(INDEX_NONE)
78 Пустое тело функции.
```

<a id="sym-1281474"></a>

## FStateMachineDebugData::FindNodeFromStateIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 103 · prototype

```
UEdGraphNode * FStateMachineDebugData::FindNodeFromStateIndex(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312874)

<a id="sym-1281475"></a>

## FStateMachineDebugData::FindNodeFromTransitionIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 104 · prototype

```
UEdGraphNode * FStateMachineDebugData::FindNodeFromTransitionIndex(int32 TransitionIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312875)

<a id="sym-1281476"></a>

## FAnimationFrameSnapshot::FAnimationFrameSnapshot

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 113 · function

```
GENERATED_USTRUCT_BODY () FAnimationFrameSnapshot::FAnimationFrameSnapshot()
```

Границы Ctags · строки 113–118

```
117 Пустое тело функции.
```

<a id="sym-1281477"></a>

## FAnimationFrameSnapshot::InitializeFromInstance

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 128 · prototype

```
void FAnimationFrameSnapshot::InitializeFromInstance(UAnimInstance * Instance)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312900)

<a id="sym-1281478"></a>

## FAnimationFrameSnapshot::CopyToInstance

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 129 · prototype

```
void FAnimationFrameSnapshot::CopyToInstance(UAnimInstance * Instance)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312901)

<a id="sym-1281479"></a>

## FAnimBlueprintDebugData_NodeVisit::FAnimBlueprintDebugData_NodeVisit

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 139 · function

```
FAnimBlueprintDebugData_NodeVisit::FAnimBlueprintDebugData_NodeVisit(int32 InSourceID,int32 InTargetID,float InWeight)
```

AST · строки 139–144

```
140 Инициализирует — : SourceID(InSourceID) , TargetID(InTargetID) , Weight(InWeight)
143 Пустое тело функции.
```

<a id="sym-1281480"></a>

## FAnimBlueprintDebugData_AttributeRecord::FAnimBlueprintDebugData_AttributeRecord

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 153 · function

```
FAnimBlueprintDebugData_AttributeRecord::FAnimBlueprintDebugData_AttributeRecord(int32 InOtherNode,FName InAttribute)
```

AST · строки 153–156

```
154 Инициализирует — : Attribute(InAttribute) , OtherNode(InOtherNode)
156 Пустое тело функции.
```

<a id="sym-1281481"></a>

## FAnimBlueprintDebugData::FAnimBlueprintDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 166 · function

```
GENERATED_USTRUCT_BODY () FAnimBlueprintDebugData::FAnimBlueprintDebugData()
```

Границы Ctags · строки 166–172

```
171 Пустое тело функции.
```

<a id="sym-1281482"></a>

## FAnimBlueprintDebugData::FNodeValue::FNodeValue

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 232 · function

```
FAnimBlueprintDebugData::FNodeValue::FNodeValue(const FString & InText,int32 InNodeID)
```

AST · строки 232–235

```
233 Инициализирует — : Text(InText) , NodeID(InNodeID)
235 Пустое тело функции.
```

<a id="sym-1281483"></a>

## FAnimBlueprintDebugData::FSequencePlayerRecord::FSequencePlayerRecord

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 244 · function

```
FAnimBlueprintDebugData::FSequencePlayerRecord::FSequencePlayerRecord(int32 InNodeID,float InPosition,float InLength,int32 InFrameCount)
```

AST · строки 244–249

```
245 Инициализирует — : NodeID(InNodeID) , Position(InPosition) , Length(InLength) , FrameCount(InFrameCount)
249 Пустое тело функции.
```

<a id="sym-1281484"></a>

## FAnimBlueprintDebugData::FBlendSpacePlayerRecord::FBlendSpacePlayerRecord

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 263 · function

```
FAnimBlueprintDebugData::FBlendSpacePlayerRecord::FBlendSpacePlayerRecord(int32 InNodeID,const UBlendSpace * InBlendSpace,const FVector & InPosition,const FVector & InFilteredPosition)
```

AST · строки 263–268

```
264 Инициализирует — : NodeID(InNodeID) , BlendSpace(InBlendSpace) , Position(InPosition) , FilteredPosition(InFilteredPosition)
268 Пустое тело функции.
```

<a id="sym-1281485"></a>

## FAnimBlueprintDebugData::~FAnimBlueprintDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 286 · function

```
FAnimBlueprintDebugData::~FAnimBlueprintDebugData()
```

AST · строки 286–293

```
288 Если (SnapshotBuffer != NULL)
290   Операция — delete SnapshotBuffer
292 Записывает в SnapshotBuffer значение NULL
```

<a id="sym-1281486"></a>

## FAnimBlueprintDebugData::IsReplayingSnapshot

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 297 · function

```
bool FAnimBlueprintDebugData::IsReplayingSnapshot() const
```

Результат определяет оператор != для левого операнда SnapshotIndex и правого операнда INDEX_NONE.

AST · строки 297–297

```
297 Возвращает SnapshotIndex != INDEX_NONE
```

<a id="sym-1281487"></a>

## FAnimBlueprintDebugData::TakeSnapshot

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 298 · prototype

```
void FAnimBlueprintDebugData::TakeSnapshot(UAnimInstance * Instance)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312876)

<a id="sym-1281488"></a>

## FAnimBlueprintDebugData::GetSnapshotLengthInSeconds

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 299 · prototype

```
float FAnimBlueprintDebugData::GetSnapshotLengthInSeconds()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312878)

<a id="sym-1281489"></a>

## FAnimBlueprintDebugData::GetSnapshotLengthInFrames

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 300 · prototype

```
int32 FAnimBlueprintDebugData::GetSnapshotLengthInFrames()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312879)

<a id="sym-1281490"></a>

## FAnimBlueprintDebugData::SetSnapshotIndexByTime

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 301 · prototype

```
void FAnimBlueprintDebugData::SetSnapshotIndexByTime(UAnimInstance * Instance,double TargetTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312881)

<a id="sym-1281491"></a>

## FAnimBlueprintDebugData::SetSnapshotIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 302 · prototype

```
void FAnimBlueprintDebugData::SetSnapshotIndex(UAnimInstance * Instance,int32 NewIndex)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312880)

<a id="sym-1281492"></a>

## FAnimBlueprintDebugData::ResetSnapshotBuffer

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 303 · prototype

```
void FAnimBlueprintDebugData::ResetSnapshotBuffer()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312877)

<a id="sym-1281493"></a>

## FAnimBlueprintDebugData::ResetNodeVisitSites

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 305 · prototype

```
void FAnimBlueprintDebugData::ResetNodeVisitSites()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312882)

<a id="sym-1281494"></a>

## FAnimBlueprintDebugData::RecordNodeVisit

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 306 · prototype

```
void FAnimBlueprintDebugData::RecordNodeVisit(int32 TargetNodeIndex,int32 SourceNodeIndex,float BlendWeight)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312883)

<a id="sym-1281495"></a>

## FAnimBlueprintDebugData::RecordNodeVisitArray

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 307 · prototype

```
void FAnimBlueprintDebugData::RecordNodeVisitArray(const TArray<FNodeVisit> & Nodes)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312884)

<a id="sym-1281496"></a>

## FAnimBlueprintDebugData::RecordNodeAttribute

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 308 · prototype

```
void FAnimBlueprintDebugData::RecordNodeAttribute(int32 TargetNodeIndex,int32 SourceNodeIndex,FName InAttribute)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312885)

<a id="sym-1281497"></a>

## FAnimBlueprintDebugData::RecordNodeAttributeMaps

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 309 · prototype

```
void FAnimBlueprintDebugData::RecordNodeAttributeMaps(const TMap<int32,TArray<FAttributeRecord>> & InInputAttributes,const TMap<int32,TArray<FAttributeRecord>> & InOutputAttributes)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312886)

<a id="sym-1281498"></a>

## FAnimBlueprintDebugData::RecordNodeSync

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 310 · prototype

```
void FAnimBlueprintDebugData::RecordNodeSync(int32 InSourceNodeIndex,FName InSyncGroup)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312887)

<a id="sym-1281499"></a>

## FAnimBlueprintDebugData::RecordNodeSyncsArray

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 311 · prototype

```
void FAnimBlueprintDebugData::RecordNodeSyncsArray(const TMap<int32,FName> & InNodeSyncs)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312888)

<a id="sym-1281500"></a>

## FAnimBlueprintDebugData::RecordStateData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 312 · prototype

```
void FAnimBlueprintDebugData::RecordStateData(int32 StateMachineIndex,int32 StateIndex,float Weight,float ElapsedTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312889)

<a id="sym-1281501"></a>

## FAnimBlueprintDebugData::RecordNodeValue

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 313 · prototype

```
void FAnimBlueprintDebugData::RecordNodeValue(int32 InNodeID,const FString & InText)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312890)

<a id="sym-1281502"></a>

## FAnimBlueprintDebugData::RecordSequencePlayer

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 314 · prototype

```
void FAnimBlueprintDebugData::RecordSequencePlayer(int32 InNodeID,float InPosition,float InLength,int32 InFrameCount)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312891)

<a id="sym-1281503"></a>

## FAnimBlueprintDebugData::RecordBlendSpacePlayer

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 315 · prototype

```
void FAnimBlueprintDebugData::RecordBlendSpacePlayer(int32 InNodeID,const UBlendSpace * InBlendSpace,const FVector & InPosition,const FVector & InFilteredPosition)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312892)

<a id="sym-1281504"></a>

## FAnimBlueprintDebugData::AddPoseWatch

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 317 · prototype

```
void FAnimBlueprintDebugData::AddPoseWatch(int32 NodeID,UPoseWatchPoseElement * const InPoseWatchPoseElement)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312893)

<a id="sym-1281505"></a>

## FAnimBlueprintDebugData::RemovePoseWatch

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 318 · prototype

```
void FAnimBlueprintDebugData::RemovePoseWatch(int32 NodeID)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312894)

<a id="sym-1281506"></a>

## FAnimBlueprintDebugData::ForEachActiveVisiblePoseWatchPoseElement

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 319 · prototype

```
void FAnimBlueprintDebugData::ForEachActiveVisiblePoseWatchPoseElement(const TFunctionRef<void (FAnimNodePoseWatch &)> & InFunction)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312895)

<a id="sym-1281507"></a>

## FAnimBlueprintDebugData::DisableAllPoseWatches

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 320 · prototype

```
void FAnimBlueprintDebugData::DisableAllPoseWatches()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312896)

<a id="sym-1281508"></a>

## FAnimBlueprintDebugData::GetNodeAttributes

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 322 · prototype

```
TArrayView<const FName> FAnimBlueprintDebugData::GetNodeAttributes(TWeakObjectPtr<UAnimGraphNode_Base> InAnimGraphNode) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312897)

<a id="sym-1281509"></a>

## UAnimBlueprintGeneratedStruct::IsAsset

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 361 · function

```
bool UAnimBlueprintGeneratedStruct::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 361–361

```
361 Возвращает false
```

<a id="sym-1281510"></a>

## UAnimBlueprintGeneratedClass::GetBakedStateMachines

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 450 · function

```
const TArray<FBakedAnimationStateMachine> & UAnimBlueprintGeneratedClass::GetBakedStateMachines() const
```

Границы Ctags · строки 450–450

```
450 Возвращает GetRootClass()->GetBakedStateMachines_Direct()
```

<a id="sym-1281511"></a>

## UAnimBlueprintGeneratedClass::GetTargetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 451 · function

```
USkeleton * UAnimBlueprintGeneratedClass::GetTargetSkeleton() const
```

AST · строки 451–451

```
451 Возвращает TargetSkeleton
```

<a id="sym-1281512"></a>

## UAnimBlueprintGeneratedClass::GetAnimNotifies

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 452 · function

```
const TArray<FAnimNotifyEvent> & UAnimBlueprintGeneratedClass::GetAnimNotifies() const
```

Границы Ctags · строки 452–452

```
452 Возвращает GetRootClass()->GetAnimNotifies_Direct()
```

<a id="sym-1281513"></a>

## UAnimBlueprintGeneratedClass::GetAnimNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 453 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetAnimNodeProperties() const
```

Границы Ctags · строки 453–453

```
453 Возвращает AnimNodeProperties
```

<a id="sym-1281514"></a>

## UAnimBlueprintGeneratedClass::GetLinkedAnimGraphNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 454 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetLinkedAnimGraphNodeProperties() const
```

Границы Ctags · строки 454–454

```
454 Возвращает LinkedAnimGraphNodeProperties
```

<a id="sym-1281515"></a>

## UAnimBlueprintGeneratedClass::GetLinkedAnimLayerNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 455 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetLinkedAnimLayerNodeProperties() const
```

Границы Ctags · строки 455–455

```
455 Возвращает LinkedAnimLayerNodeProperties
```

<a id="sym-1281516"></a>

## UAnimBlueprintGeneratedClass::GetPreUpdateNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 456 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetPreUpdateNodeProperties() const
```

Границы Ctags · строки 456–456

```
456 Возвращает PreUpdateNodeProperties
```

<a id="sym-1281517"></a>

## UAnimBlueprintGeneratedClass::GetDynamicResetNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 457 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetDynamicResetNodeProperties() const
```

Границы Ctags · строки 457–457

```
457 Возвращает DynamicResetNodeProperties
```

<a id="sym-1281518"></a>

## UAnimBlueprintGeneratedClass::GetStateMachineNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 458 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetStateMachineNodeProperties() const
```

Границы Ctags · строки 458–458

```
458 Возвращает StateMachineNodeProperties
```

<a id="sym-1281519"></a>

## UAnimBlueprintGeneratedClass::GetInitializationNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 459 · function

```
const TArray<FStructProperty * > & UAnimBlueprintGeneratedClass::GetInitializationNodeProperties() const
```

Границы Ctags · строки 459–459

```
459 Возвращает InitializationNodeProperties
```

<a id="sym-1281520"></a>

## UAnimBlueprintGeneratedClass::GetSyncGroupNames

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 460 · function

```
const TArray<FName> & UAnimBlueprintGeneratedClass::GetSyncGroupNames() const
```

Границы Ctags · строки 460–460

```
460 Возвращает GetRootClass()->GetSyncGroupNames_Direct()
```

<a id="sym-1281521"></a>

## UAnimBlueprintGeneratedClass::GetOrderedSavedPoseNodeIndicesMap

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 461 · function

```
const TMap<FName,FCachedPoseIndices> & UAnimBlueprintGeneratedClass::GetOrderedSavedPoseNodeIndicesMap() const
```

Границы Ctags · строки 461–461

```
461 Возвращает GetRootClass()->GetOrderedSavedPoseNodeIndicesMap_Direct()
```

<a id="sym-1281522"></a>

## UAnimBlueprintGeneratedClass::GetSyncGroupIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 462 · function

```
int32 UAnimBlueprintGeneratedClass::GetSyncGroupIndex(FName SyncGroupName) const
```

AST · строки 462–462

```
462 Возвращает GetSyncGroupNames().IndexOfByKey(SyncGroupName)
```

<a id="sym-1281523"></a>

## UAnimBlueprintGeneratedClass::GetAnimBlueprintFunctions

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 464 · function

```
const TArray<FAnimBlueprintFunction> & UAnimBlueprintGeneratedClass::GetAnimBlueprintFunctions() const
```

Границы Ctags · строки 464–464

```
464 Возвращает AnimBlueprintFunctions
```

<a id="sym-1281524"></a>

## UAnimBlueprintGeneratedClass::GetGraphAssetPlayerInformation

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 465 · function

```
const TMap<FName,FGraphAssetPlayerInformation> & UAnimBlueprintGeneratedClass::GetGraphAssetPlayerInformation() const
```

Границы Ctags · строки 465–465

```
465 Возвращает GetRootClass()->GetGraphAssetPlayerInformation_Direct()
```

<a id="sym-1281525"></a>

## UAnimBlueprintGeneratedClass::GetGraphBlendOptions

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 466 · function

```
const TMap<FName,FAnimGraphBlendOptions> & UAnimBlueprintGeneratedClass::GetGraphBlendOptions() const
```

Границы Ctags · строки 466–466

```
466 Возвращает GetRootClass()->GetGraphBlendOptions_Direct()
```

<a id="sym-1281526"></a>

## UAnimBlueprintGeneratedClass::GetBakedStateMachines_Direct

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 469 · function

```
const TArray<FBakedAnimationStateMachine> & UAnimBlueprintGeneratedClass::GetBakedStateMachines_Direct() const
```

Границы Ctags · строки 469–469

```
469 Возвращает BakedStateMachines
```

<a id="sym-1281527"></a>

## UAnimBlueprintGeneratedClass::GetAnimNotifies_Direct

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 470 · function

```
const TArray<FAnimNotifyEvent> & UAnimBlueprintGeneratedClass::GetAnimNotifies_Direct() const
```

Границы Ctags · строки 470–470

```
470 Возвращает AnimNotifies
```

<a id="sym-1281528"></a>

## UAnimBlueprintGeneratedClass::GetSyncGroupNames_Direct

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 471 · function

```
const TArray<FName> & UAnimBlueprintGeneratedClass::GetSyncGroupNames_Direct() const
```

Границы Ctags · строки 471–471

```
471 Возвращает SyncGroupNames
```

<a id="sym-1281529"></a>

## UAnimBlueprintGeneratedClass::GetOrderedSavedPoseNodeIndicesMap_Direct

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 472 · function

```
const TMap<FName,FCachedPoseIndices> & UAnimBlueprintGeneratedClass::GetOrderedSavedPoseNodeIndicesMap_Direct() const
```

Границы Ctags · строки 472–472

```
472 Возвращает OrderedSavedPoseIndicesMap
```

<a id="sym-1281530"></a>

## UAnimBlueprintGeneratedClass::GetGraphAssetPlayerInformation_Direct

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 473 · function

```
const TMap<FName,FGraphAssetPlayerInformation> & UAnimBlueprintGeneratedClass::GetGraphAssetPlayerInformation_Direct() const
```

Границы Ctags · строки 473–473

```
473 Возвращает GraphAssetPlayerInformation
```

<a id="sym-1281531"></a>

## UAnimBlueprintGeneratedClass::GetGraphBlendOptions_Direct

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 474 · function

```
const TMap<FName,FAnimGraphBlendOptions> & UAnimBlueprintGeneratedClass::GetGraphBlendOptions_Direct() const
```

Границы Ctags · строки 474–474

```
474 Возвращает GraphBlendOptions
```

<a id="sym-1281532"></a>

## UAnimBlueprintGeneratedClass::GetConstantNodeValueRaw

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 477 · prototype

```
const void * UAnimBlueprintGeneratedClass::GetConstantNodeValueRaw(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312903)

<a id="sym-1281533"></a>

## UAnimBlueprintGeneratedClass::GetMutableNodeValueRaw

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 478 · prototype

```
const void * UAnimBlueprintGeneratedClass::GetMutableNodeValueRaw(int32 InIndex,const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312904)

<a id="sym-1281534"></a>

## UAnimBlueprintGeneratedClass::GetMutableNodeData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 479 · prototype

```
const FAnimBlueprintMutableData * UAnimBlueprintGeneratedClass::GetMutableNodeData(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312906)

<a id="sym-1281535"></a>

## UAnimBlueprintGeneratedClass::GetMutableNodeData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 480 · prototype

```
FAnimBlueprintMutableData * UAnimBlueprintGeneratedClass::GetMutableNodeData(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312905)

<a id="sym-1281536"></a>

## UAnimBlueprintGeneratedClass::GetConstantNodeData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 481 · prototype

```
const void * UAnimBlueprintGeneratedClass::GetConstantNodeData() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312907)

<a id="sym-1281537"></a>

## UAnimBlueprintGeneratedClass::GetNodeData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 482 · function

```
TArrayView<const FAnimNodeData> UAnimBlueprintGeneratedClass::GetNodeData() const
```

AST · строки 482–482

```
482 Возвращает AnimNodeData
```

<a id="sym-1281538"></a>

## UAnimBlueprintGeneratedClass::GetAnimNodePropertyIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 484 · prototype

```
int32 UAnimBlueprintGeneratedClass::GetAnimNodePropertyIndex(const UScriptStruct * InNodeType,FName InPropertyName) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312934)

<a id="sym-1281539"></a>

## UAnimBlueprintGeneratedClass::GetAnimNodePropertyCount

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 485 · prototype

```
int32 UAnimBlueprintGeneratedClass::GetAnimNodePropertyCount(const UScriptStruct * InNodeType) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312935)

<a id="sym-1281540"></a>

## UAnimBlueprintGeneratedClass::ForEachSubsystem

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 487 · prototype

```
void UAnimBlueprintGeneratedClass::ForEachSubsystem(TFunctionRef<EAnimSubsystemEnumeration (const FAnimSubsystemContext &)> InFunction) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312908)

<a id="sym-1281541"></a>

## UAnimBlueprintGeneratedClass::ForEachSubsystem

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 488 · prototype

```
void UAnimBlueprintGeneratedClass::ForEachSubsystem(UObject * InObject,TFunctionRef<EAnimSubsystemEnumeration (const FAnimSubsystemInstanceContext &)> InFunction) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312909)

<a id="sym-1281542"></a>

## UAnimBlueprintGeneratedClass::FindSubsystem

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 489 · prototype

```
const FAnimSubsystem * UAnimBlueprintGeneratedClass::FindSubsystem(UScriptStruct * InSubsystemType) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312910)

<a id="sym-1281543"></a>

## UAnimBlueprintGeneratedClass::IsDataLayoutValid

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 492 · function

```
bool UAnimBlueprintGeneratedClass::IsDataLayoutValid() const
```

AST · строки 492–492

```
492 Возвращает bDataLayoutValid
```

<a id="sym-1281544"></a>

## UAnimBlueprintGeneratedClass::OnPostLoadDefaults

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 496 · prototype

```
void UAnimBlueprintGeneratedClass::OnPostLoadDefaults(UObject * Object)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312921)

Комментарий исходника

```
Called internally post-load defaults and by the compiler after compilation is completed
```

<a id="sym-1281545"></a>

## UAnimBlueprintGeneratedClass::InitializeAnimNodeData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 500 · prototype

```
void UAnimBlueprintGeneratedClass::InitializeAnimNodeData(UObject * DefaultObject,bool bForce) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312926)

Комментарий исходника

```
Called by the compiler to make sure that data tables are initialized. This is needed to patch the sparse class
data for child anim BP overrides
```

<a id="sym-1281546"></a>

## UAnimBlueprintGeneratedClass::VerifyNodeDataLayout

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 505 · prototype

```
bool UAnimBlueprintGeneratedClass::VerifyNodeDataLayout()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312938)

Комментарий исходника

```
Verify that the serialized NodeTypeMap can be used with the current set of native node data layouts
Sets internal bDataLayoutValid flag
```

<a id="sym-1281547"></a>

## UAnimBlueprintGeneratedClass::GetAnimBlueprintDebugData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 512 · function

```
FAnimBlueprintDebugData & UAnimBlueprintGeneratedClass::GetAnimBlueprintDebugData()
```

Границы Ctags · строки 512–515

```
514 Возвращает AnimBlueprintDebugData
```

<a id="sym-1281548"></a>

## UAnimBlueprintGeneratedClass::GetNodePropertyIndexFromHierarchy

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 518 · function

```
const int32 * UAnimBlueprintGeneratedClass::GetNodePropertyIndexFromHierarchy(const UAnimGraphNode_Base * Node)
```

AST · строки 518–536

```
520 Объявляет — TArray<const UBlueprintGeneratedClass*> BlueprintHierarchy;
521 Вызывает GetGeneratedClassesHierarchy(this, BlueprintHierarchy)
523 Перебор — for (const UBlueprintGeneratedClass* Blueprint : BlueprintHierarchy)
525   Если (const UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(Blueprint))
527     Объявляет — const int32* SearchIndex = AnimBlueprintClass->AnimBlueprintDebugData.NodePropertyToIndexMap.Find(Node);
528     Если (SearchIndex)
530       Возвращает SearchIndex
535 Возвращает NULL
```

<a id="sym-1281549"></a>

## UAnimBlueprintGeneratedClass::GetNodePropertyIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 539 · function

```
const int32 * UAnimBlueprintGeneratedClass::GetNodePropertyIndex(const UAnimGraphNode_Base * Node,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

AST · строки 539–542

```
541 Возвращает (SearchMode == EPropertySearchMode::OnlyThis) ? AnimBlueprintDebugData.NodePropertyToIndexMap.Find(Node) : GetNodePropertyIndexFromHierarchy<StructType>(Node)
```

<a id="sym-1281550"></a>

## UAnimBlueprintGeneratedClass::GetLinkIDForNode

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 545 · function

```
int32 UAnimBlueprintGeneratedClass::GetLinkIDForNode(const UAnimGraphNode_Base * Node,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

AST · строки 545–553

```
547 Объявляет — const int32* pIndex = GetNodePropertyIndex<StructType>(Node, SearchMode);
548 Если (pIndex)
550   Возвращает (AnimNodeProperties.Num() - 1 - *pIndex)
552 Возвращает -1
```

<a id="sym-1281551"></a>

## UAnimBlueprintGeneratedClass::GetPropertyForNode

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 556 · function

```
FStructProperty * UAnimBlueprintGeneratedClass::GetPropertyForNode(const UAnimGraphNode_Base * Node,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

AST · строки 556–571

```
558 Объявляет — const int32* pIndex = GetNodePropertyIndex<StructType>(Node, SearchMode);
559 Если (pIndex)
561   Если (FStructProperty* AnimationProperty = AnimNodeProperties[AnimNodeProperties.Num() - 1 - *pIndex])
563     Если (AnimationProperty->Struct->IsChildOf(StructType::StaticStruct()))
565       Возвращает AnimationProperty
570 Возвращает NULL
```

<a id="sym-1281552"></a>

## UAnimBlueprintGeneratedClass::GetPropertyInstance

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 574 · function

```
StructType * UAnimBlueprintGeneratedClass::GetPropertyInstance(UObject * Object,const UAnimGraphNode_Base * Node,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

AST · строки 574–583

```
576 Объявляет — FStructProperty* AnimationProperty = GetPropertyForNode<StructType>(Node);
577 Если (AnimationProperty)
579   Возвращает AnimationProperty->ContainerPtrToValuePtr<StructType>((void*)Object)
582 Возвращает NULL
```

<a id="sym-1281553"></a>

## UAnimBlueprintGeneratedClass::GetPropertyInstance

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 586 · function

```
StructType * UAnimBlueprintGeneratedClass::GetPropertyInstance(UObject * Object,FGuid NodeGuid,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

AST · строки 586–601

```
588 Объявляет — const int32* pIndex = GetNodePropertyIndexFromGuid(NodeGuid, SearchMode);
589 Если (pIndex)
591   Если (FStructProperty* AnimProperty = AnimNodeProperties[AnimNodeProperties.Num() - 1 - *pIndex])
593     Если (AnimProperty->Struct->IsChildOf(StructType::StaticStruct()))
595       Возвращает AnimProperty->ContainerPtrToValuePtr<StructType>((void*)Object)
600 Возвращает NULL
```

<a id="sym-1281554"></a>

## UAnimBlueprintGeneratedClass::GetPropertyInstanceChecked

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 604 · function

```
StructType & UAnimBlueprintGeneratedClass::GetPropertyInstanceChecked(UObject * Object,const UAnimGraphNode_Base * Node,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

Границы Ctags · строки 604–611

```
606 Объявляет — const int32 Index = AnimBlueprintDebugData.NodePropertyToIndexMap.FindChecked(Node);
607 Объявляет — FStructProperty* AnimationProperty = AnimNodeProperties[AnimNodeProperties.Num() - 1 - Index];
608 Вызывает check(AnimationProperty)
609 Вызывает check(AnimationProperty->Struct->IsChildOf(StructType::StaticStruct()))
610 Возвращает *AnimationProperty->ContainerPtrToValuePtr<StructType>((void*)Object)
```

<a id="sym-1281555"></a>

## UAnimBlueprintGeneratedClass::GetNodePropertyIndexFromGuid

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 614 · prototype

```
const int32 * UAnimBlueprintGeneratedClass::GetNodePropertyIndexFromGuid(FGuid Guid,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312930)

Комментарий исходника

```
Gets the property index from the original UAnimGraphNode's GUID. Does not remap to property order.
```

<a id="sym-1281556"></a>

## UAnimBlueprintGeneratedClass::GetNodeIndexFromGuid

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 617 · prototype

```
int32 UAnimBlueprintGeneratedClass::GetNodeIndexFromGuid(FGuid Guid,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312931)

Комментарий исходника

```
Gets the remapped property index from the original UAnimGraphNode's GUID. Can be used to index the AnimNodeProperties array.
```

<a id="sym-1281557"></a>

## UAnimBlueprintGeneratedClass::GetVisualNodeFromNodePropertyIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 619 · prototype

```
const UEdGraphNode * UAnimBlueprintGeneratedClass::GetVisualNodeFromNodePropertyIndex(int32 PropertyIndex,EPropertySearchMode::Type SearchMode=EPropertySearchMode::OnlyThis) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312932)

<a id="sym-1281558"></a>

## UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 623 · prototype

```
void UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes(UObject * DefaultObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312927)

Комментарий исходника

```
Called after Link to patch up references to the nodes in the CDO
```

<a id="sym-1281559"></a>

## UAnimBlueprintGeneratedClass::GenerateAnimationBlueprintFunctions

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 626 · prototype

```
void UAnimBlueprintGeneratedClass::GenerateAnimationBlueprintFunctions()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312925)

Комментарий исходника

```
Populates AnimBlueprintFunctions according to the UFunction(s) on this class
```

<a id="sym-1281560"></a>

## UAnimBlueprintGeneratedClass::BuildConstantProperties

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 629 · prototype

```
void UAnimBlueprintGeneratedClass::BuildConstantProperties()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312933)

Комментарий исходника

```
Build the properties that we cache for our constant data
```

<a id="sym-1281561"></a>

## UAnimBlueprintGeneratedClass::GetConstantsStructName

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 632 · prototype

```
FName UAnimBlueprintGeneratedClass::GetConstantsStructName()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312936)

Комментарий исходника

```
Get the fixed names of our generated structs
```

<a id="sym-1281562"></a>

## UAnimBlueprintGeneratedClass::GetMutablesStructName

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 633 · prototype

```
FName UAnimBlueprintGeneratedClass::GetMutablesStructName()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312937)

<a id="sym-1281563"></a>

## UAnimBlueprintGeneratedClass::HandleReinitializeObjectAfterCompile

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 636 · prototype

```
void UAnimBlueprintGeneratedClass::HandleReinitializeObjectAfterCompile(UObject * Object) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312917)

<a id="sym-1281564"></a>

## UAnimBlueprintGeneratedClass::PrepareToConformSparseClassData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 637 · prototype

```
void UAnimBlueprintGeneratedClass::PrepareToConformSparseClassData(UScriptStruct * SparseClassDataArchetypeStruct)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312918)

<a id="sym-1281565"></a>

## UAnimBlueprintGeneratedClass::ConformSparseClassData

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 638 · prototype

```
void UAnimBlueprintGeneratedClass::ConformSparseClassData(UObject * Object)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312919)

<a id="sym-1281566"></a>

## UAnimBlueprintGeneratedClass::Serialize

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 642 · prototype

```
void UAnimBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312912)

Комментарий исходника

```
UObject interface
```

<a id="sym-1281567"></a>

## UAnimBlueprintGeneratedClass::Link

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 646 · prototype

```
void UAnimBlueprintGeneratedClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312913)

Комментарий исходника

```
UStruct interface
```

<a id="sym-1281568"></a>

## UAnimBlueprintGeneratedClass::PurgeClass

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 650 · prototype

```
void UAnimBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312915)

Комментарий исходника

```
UClass interface
```

<a id="sym-1281569"></a>

## UAnimBlueprintGeneratedClass::GetPersistentUberGraphFrame

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 651 · prototype

```
uint8 * UAnimBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312916)

<a id="sym-1281570"></a>

## UAnimBlueprintGeneratedClass::PostLoadDefaultObject

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 652 · prototype

```
void UAnimBlueprintGeneratedClass::PostLoadDefaultObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312920)

<a id="sym-1281571"></a>

## UAnimBlueprintGeneratedClass::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 653 · prototype

```
void UAnimBlueprintGeneratedClass::PostLoad()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312923)

<a id="sym-1281572"></a>

## GetNodeFromPropertyIndex

Source/Runtime/Engine/Classes/Animation/AnimBlueprintGeneratedClass.h, строка 658 · function

```
NodeType * GetNodeFromPropertyIndex(UObject * AnimInstanceObject,const IAnimClassInterface * AnimBlueprintClass,int32 PropertyIndex)
```

AST · строки 658–668

```
660 Если (PropertyIndex != INDEX_NONE)
662   Объявляет — FStructProperty* NodeProperty = AnimBlueprintClass->GetAnimNodeProperties()[AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - PropertyIndex];
663   Вызывает check(NodeProperty->Struct == NodeType::StaticStruct())
664   Возвращает NodeProperty->ContainerPtrToValuePtr<NodeType>(AnimInstanceObject)
667 Возвращает NULL
```

<a id="sym-1281573"></a>

## UAnimBoneCompressionCodec::IsCodecValid

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 38 · function

```
bool UAnimBoneCompressionCodec::IsCodecValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1281574"></a>

## UAnimBoneCompressionCodec::IsHighFidelity

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 41 · function

```
bool UAnimBoneCompressionCodec::IsHighFidelity(const FCompressibleAnimData & CompressibleAnimData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1281575"></a>

## UAnimBoneCompressionCodec::Compress

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 44 · prototype

```
bool UAnimBoneCompressionCodec::Compress(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281576"></a>

## UAnimBoneCompressionCodec::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 57 · prototype

```
int64 UAnimBoneCompressionCodec::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312940)

Комментарий исходника

```
Estimates the peak memory usage in bytes needed to compress the given data with this codec.
This is used to make informed scheduling decisions during asset cooking. Estimates that are too low may cause
out-of-memory conditions. Estimates that are too high can unnecessarily limit the number of concurrent cook
processes.

Values below zero indicate that no estimate has been given and high memory usage is hence assumed.

@param AnimSequence	The Animation Sequence to estimate the memory usage for.
@returns Estimated peak memory usage in bytes. Values < 0 indicate maximum memory usage.
```

<a id="sym-1281577"></a>

## UAnimBoneCompressionCodec::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 63 · prototype

```
void UAnimBoneCompressionCodec::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312943)

Комментарий исходника

```
Called to generate a unique DDC key for this codec instance and input anim sequence and TargetPlatform
A suitable key should be generated from: the InstanceGuid, a codec version, and all relevant properties that drive the behavior.
```

<a id="sym-1281578"></a>

## UAnimBoneCompressionCodec::GetCodec

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 68 · prototype

```
UAnimBoneCompressionCodec * UAnimBoneCompressionCodec::GetCodec(const FString & DDCHandle)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312941)

Комментарий исходника

```
Allow us to convert DDC serialized path back into codec object
```

<a id="sym-1281579"></a>

## UAnimBoneCompressionCodec::GetCodecDDCHandle

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 71 · prototype

```
FString UAnimBoneCompressionCodec::GetCodecDDCHandle() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312942)

Комментарий исходника

```
Returns a unique path relative to the parent settings asset
```

<a id="sym-1281580"></a>

## UAnimBoneCompressionCodec::AllocateAnimData

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 74 · prototype

```
TUniquePtr<ICompressedAnimData> UAnimBoneCompressionCodec::AllocateAnimData() const
```

Явное объявление · строки 74–74

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281581"></a>

## UAnimBoneCompressionCodec::ByteSwapIn

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 83 · prototype

```
void UAnimBoneCompressionCodec::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281582"></a>

## UAnimBoneCompressionCodec::ByteSwapOut

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 92 · prototype

```
void UAnimBoneCompressionCodec::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

Явное объявление · строки 92–92

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281583"></a>

## UAnimBoneCompressionCodec::DecompressPose

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 99 · prototype

```
void UAnimBoneCompressionCodec::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

Явное объявление · строки 99–99

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281584"></a>

## UAnimBoneCompressionCodec::DecompressBone

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 102 · prototype

```
void UAnimBoneCompressionCodec::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

Явное объявление · строки 102–102

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281585"></a>

## UAnimBoneCompressionCodec::DecompressPose

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionCodec.h, строка 109 · prototype

```
void UAnimBoneCompressionCodec::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const UE::Anim::FAnimPoseDecompressionData & DecompressionData) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312944)

Комментарий исходника

```
Decompresses all the specified bone tracks.
The caller is responsible for pre-filling the output pose with sensible values (e.g. reference/bind/additive identity pose) as
the codec will only decompress and write out tracks that are contained in the compressed data.
```

<a id="sym-1281586"></a>

## UAnimBoneCompressionSettings::GetCodec

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 42 · prototype

```
UAnimBoneCompressionCodec * UAnimBoneCompressionSettings::GetCodec(const FString & DDCHandle)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312946)

Комментарий исходника

```
Allow us to convert DDC serialized path back into codec object
```

<a id="sym-1281587"></a>

## UAnimBoneCompressionSettings::PostLoadSubobjects

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 45 · prototype

```
void UAnimBoneCompressionSettings::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312947)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1281588"></a>

## UAnimBoneCompressionSettings::GetPreloadDependencies

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 51 · prototype

```
void UAnimBoneCompressionSettings::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312948)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1281589"></a>

## UAnimBoneCompressionSettings::AreSettingsValid

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 54 · prototype

```
bool UAnimBoneCompressionSettings::AreSettingsValid() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312949)

Комментарий исходника

```
Returns whether or not we can use these settings to compress.
```

<a id="sym-1281590"></a>

## UAnimBoneCompressionSettings::IsHighFidelity

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 57 · prototype

```
bool UAnimBoneCompressionSettings::IsHighFidelity(const FCompressibleAnimData & CompressibleAnimData) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312950)

Комментарий исходника

```
Returns whether or not a codec within is high fidelity. @see UAnimBoneCompressionCodec::IsHighFidelity
```

<a id="sym-1281591"></a>

## UAnimBoneCompressionSettings::Compress

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 63 · prototype

```
bool UAnimBoneCompressionSettings::Compress(const FCompressibleAnimData & AnimSeq,FCompressibleAnimDataResult & OutCompressedData) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312954)

Комментарий исходника

```
Compresses the animation bones inside the supplied sequence.
The resultant compressed data is applied to the OutCompressedData structure.
```

<a id="sym-1281592"></a>

## UAnimBoneCompressionSettings::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimBoneCompressionSettings.h, строка 66 · prototype

```
void UAnimBoneCompressionSettings::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312956)

Комментарий исходника

```
Generates a DDC key that takes into account the current settings, selected codec, input anim sequence and TargetPlatform
```

<a id="sym-1281593"></a>

## UE::Anim::FAnimPoseDecompressionData::FAnimPoseDecompressionData

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 15 · function

```
UE::Anim::FAnimPoseDecompressionData::FAnimPoseDecompressionData(const BoneTrackArray & InRotationPairs,const BoneTrackArray & InTranslationPairs,const BoneTrackArray & InScalePairs,TArrayView<FQuat> & InOutAtomRotations,TArrayView<FVector> & InOutAtomTranslations,TArrayView<FVector> & InOutAtomScales3D)
```

AST · строки 15–27

```
21 Инициализирует — : RotationPairs(InRotationPairs) , TranslationPairs(InTranslationPairs) , ScalePairs(InScalePairs) , OutAtomRotations(InOutAtomRotations) , OutAtomTranslations(InOutAtomTranslations) , OutAtomScales3D(InOutAtomScales3D)
27 Пустое тело функции.
```

<a id="sym-1281594"></a>

## UE::Anim::FAnimPoseDecompressionData::GetRotationPairs

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 29 · function

```
const BoneTrackArray & UE::Anim::FAnimPoseDecompressionData::GetRotationPairs() const
```

Границы Ctags · строки 29–32

```
31 Возвращает RotationPairs
```

<a id="sym-1281595"></a>

## UE::Anim::FAnimPoseDecompressionData::GetTranslationPairs

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 33 · function

```
const BoneTrackArray & UE::Anim::FAnimPoseDecompressionData::GetTranslationPairs() const
```

Границы Ctags · строки 33–36

```
35 Возвращает TranslationPairs
```

<a id="sym-1281596"></a>

## UE::Anim::FAnimPoseDecompressionData::GetScalePairs

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 37 · function

```
const BoneTrackArray & UE::Anim::FAnimPoseDecompressionData::GetScalePairs() const
```

Границы Ctags · строки 37–40

```
39 Возвращает ScalePairs
```

<a id="sym-1281597"></a>

## UE::Anim::FAnimPoseDecompressionData::GetOutAtomRotations

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 42 · function

```
TArrayView<FQuat> & UE::Anim::FAnimPoseDecompressionData::GetOutAtomRotations() const
```

Границы Ctags · строки 42–45

```
44 Возвращает OutAtomRotations
```

<a id="sym-1281598"></a>

## UE::Anim::FAnimPoseDecompressionData::GetOutAtomTranslations

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 46 · function

```
TArrayView<FVector> & UE::Anim::FAnimPoseDecompressionData::GetOutAtomTranslations() const
```

Границы Ctags · строки 46–49

```
48 Возвращает OutAtomTranslations
```

<a id="sym-1281599"></a>

## UE::Anim::FAnimPoseDecompressionData::GetOutAtomScales3D

Source/Runtime/Engine/Classes/Animation/AnimBoneDecompressionData.h, строка 50 · function

```
TArrayView<FVector> & UE::Anim::FAnimPoseDecompressionData::GetOutAtomScales3D() const
```

Границы Ctags · строки 50–53

```
52 Возвращает OutAtomScales3D
```

<a id="sym-1281600"></a>

## FAnimBlueprintFunction::FAnimBlueprintFunction

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 34 · function

```
FAnimBlueprintFunction::FAnimBlueprintFunction()
```

AST · строки 34–40

```
35 Инициализирует — : Name(NAME_None) , Group(NAME_None) , OutputPoseNodeIndex(INDEX_NONE) , OutputPoseNodeProperty(nullptr) , bImplemented(false)
40 Пустое тело функции.
```

<a id="sym-1281601"></a>

## FAnimBlueprintFunction::FAnimBlueprintFunction

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 42 · function

```
FAnimBlueprintFunction::FAnimBlueprintFunction(const FName & InName)
```

AST · строки 42–48

```
43 Инициализирует — : Name(InName) , Group(NAME_None) , OutputPoseNodeIndex(INDEX_NONE) , OutputPoseNodeProperty(nullptr) , bImplemented(false)
48 Пустое тело функции.
```

<a id="sym-1281602"></a>

## FAnimBlueprintFunction::operator ==

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 50 · function

```
bool FAnimBlueprintFunction::operator ==(const FAnimBlueprintFunction & InFunction) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InFunction.Name.

AST · строки 50–53

```
52 Возвращает Name == InFunction.Name
```

<a id="sym-1281603"></a>

## FCachedPoseIndices::operator ==

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 111 · function

```
bool FCachedPoseIndices::operator ==(const FCachedPoseIndices & InOther) const
```

Результат определяет оператор == для левого операнда OrderedSavedPoseNodeIndices и правого операнда InOther.OrderedSavedPoseNodeIndices.

AST · строки 111–114

```
113 Возвращает OrderedSavedPoseNodeIndices == InOther.OrderedSavedPoseNodeIndices
```

<a id="sym-1281604"></a>

## FGraphAssetPlayerInformation::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 121 · prototype

```
FGraphAssetPlayerInformation::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281605"></a>

## FAnimGraphBlendOptions::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 131 · prototype

```
FAnimGraphBlendOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281606"></a>

## FAnimGraphBlendOptions::FAnimGraphBlendOptions

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 159 · function

```
FAnimGraphBlendOptions::FAnimGraphBlendOptions()
```

AST · строки 159–164

```
160 Инициализирует — : BlendInTime(-1.0f) , BlendInProfile(nullptr) , BlendOutTime(-1.0f) , BlendOutProfile(nullptr)
164 Пустое тело функции.
```

<a id="sym-1281607"></a>

## IAnimClassInterface::GetBakedStateMachines

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 186 · prototype

```
const TArray<FBakedAnimationStateMachine> & IAnimClassInterface::GetBakedStateMachines() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281608"></a>

## IAnimClassInterface::GetAnimNotifies

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 187 · prototype

```
const TArray<FAnimNotifyEvent> & IAnimClassInterface::GetAnimNotifies() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281609"></a>

## IAnimClassInterface::GetAnimNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 188 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetAnimNodeProperties() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281610"></a>

## IAnimClassInterface::GetSubInstanceNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 190 · function

```
const TArray<FStructProperty * > & IAnimClassInterface::GetSubInstanceNodeProperties() const
```

Возвращает результат GetLinkedAnimGraphNodeProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–190

```
190 Возвращает GetLinkedAnimGraphNodeProperties()
```

<a id="sym-1281611"></a>

## IAnimClassInterface::GetLinkedAnimGraphNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 191 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetLinkedAnimGraphNodeProperties() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281612"></a>

## IAnimClassInterface::GetLayerNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 193 · function

```
const TArray<FStructProperty * > & IAnimClassInterface::GetLayerNodeProperties() const
```

Возвращает результат GetLinkedAnimLayerNodeProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–193

```
193 Возвращает GetLinkedAnimLayerNodeProperties()
```

<a id="sym-1281613"></a>

## IAnimClassInterface::GetLinkedAnimLayerNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 194 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetLinkedAnimLayerNodeProperties() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281614"></a>

## IAnimClassInterface::GetPreUpdateNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 195 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetPreUpdateNodeProperties() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281615"></a>

## IAnimClassInterface::GetDynamicResetNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 196 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetDynamicResetNodeProperties() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281616"></a>

## IAnimClassInterface::GetStateMachineNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 197 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetStateMachineNodeProperties() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281617"></a>

## IAnimClassInterface::GetInitializationNodeProperties

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 198 · prototype

```
const TArray<FStructProperty * > & IAnimClassInterface::GetInitializationNodeProperties() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281618"></a>

## IAnimClassInterface::GetSyncGroupNames

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 199 · prototype

```
const TArray<FName> & IAnimClassInterface::GetSyncGroupNames() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281619"></a>

## IAnimClassInterface::GetOrderedSavedPoseNodeIndicesMap

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 200 · prototype

```
const TMap<FName,FCachedPoseIndices> & IAnimClassInterface::GetOrderedSavedPoseNodeIndicesMap() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281620"></a>

## IAnimClassInterface::GetAnimBlueprintFunctions

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 201 · prototype

```
const TArray<FAnimBlueprintFunction> & IAnimClassInterface::GetAnimBlueprintFunctions() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281621"></a>

## IAnimClassInterface::GetGraphAssetPlayerInformation

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 202 · prototype

```
const TMap<FName,FGraphAssetPlayerInformation> & IAnimClassInterface::GetGraphAssetPlayerInformation() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281622"></a>

## IAnimClassInterface::GetGraphBlendOptions

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 203 · prototype

```
const TMap<FName,FAnimGraphBlendOptions> & IAnimClassInterface::GetGraphBlendOptions() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281623"></a>

## IAnimClassInterface::GetTargetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 204 · prototype

```
USkeleton * IAnimClassInterface::GetTargetSkeleton() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281624"></a>

## IAnimClassInterface::GetSyncGroupIndex

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 205 · prototype

```
int32 IAnimClassInterface::GetSyncGroupIndex(FName SyncGroupName) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281625"></a>

## IAnimClassInterface::ForEachSubsystem

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 208 · prototype

```
void IAnimClassInterface::ForEachSubsystem(TFunctionRef<EAnimSubsystemEnumeration (const FAnimSubsystemContext &)> InFunction) const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281626"></a>

## IAnimClassInterface::ForEachSubsystem

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 209 · prototype

```
void IAnimClassInterface::ForEachSubsystem(UObject * InObject,TFunctionRef<EAnimSubsystemEnumeration (const FAnimSubsystemInstanceContext &)> InFunction) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281627"></a>

## IAnimClassInterface::FindSubsystem

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 213 · prototype

```
const FAnimSubsystem * IAnimClassInterface::FindSubsystem(UScriptStruct * InSubsystemType) const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281628"></a>

## IAnimClassInterface::FindSubsystem

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 217 · function

```
const SubsystemType * IAnimClassInterface::FindSubsystem() const
```

AST · строки 217–221

```
219 Объявляет — const FAnimSubsystem* Subsystem = FindSubsystem(SubsystemType::StaticStruct());
220 Возвращает static_cast<const SubsystemType*>(Subsystem)
```

<a id="sym-1281629"></a>

## IAnimClassInterface::GetSubsystem

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 225 · function

```
const SubsystemType & IAnimClassInterface::GetSubsystem() const
```

Границы Ctags · строки 225–230

```
227 Объявляет — const FAnimSubsystem* Subsystem = FindSubsystem(SubsystemType::StaticStruct());
228 Вызывает check(Subsystem)
229 Возвращает static_cast<const SubsystemType&>(*Subsystem)
```

<a id="sym-1281630"></a>

## IAnimClassInterface::HasNodeAnyFlags

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 233 · prototype

```
bool IAnimClassInterface::HasNodeAnyFlags(IAnimClassInterface * InAnimClassInterface,int32 InNodeIndex,EAnimNodeDataFlags InNodeDataFlags)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312968)

Комментарий исходника

```
Check whether a node at the specified index has the specified flags
```

<a id="sym-1281631"></a>

## IAnimClassInterface::GetBakedStateMachines_Direct

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 237 · prototype

```
const TArray<FBakedAnimationStateMachine> & IAnimClassInterface::GetBakedStateMachines_Direct() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281632"></a>

## IAnimClassInterface::GetAnimNotifies_Direct

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 238 · prototype

```
const TArray<FAnimNotifyEvent> & IAnimClassInterface::GetAnimNotifies_Direct() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281633"></a>

## IAnimClassInterface::GetSyncGroupNames_Direct

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 239 · prototype

```
const TArray<FName> & IAnimClassInterface::GetSyncGroupNames_Direct() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281634"></a>

## IAnimClassInterface::GetOrderedSavedPoseNodeIndicesMap_Direct

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 240 · prototype

```
const TMap<FName,FCachedPoseIndices> & IAnimClassInterface::GetOrderedSavedPoseNodeIndicesMap_Direct() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281635"></a>

## IAnimClassInterface::GetGraphAssetPlayerInformation_Direct

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 241 · prototype

```
const TMap<FName,FGraphAssetPlayerInformation> & IAnimClassInterface::GetGraphAssetPlayerInformation_Direct() const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281636"></a>

## IAnimClassInterface::GetGraphBlendOptions_Direct

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 242 · prototype

```
const TMap<FName,FAnimGraphBlendOptions> & IAnimClassInterface::GetGraphBlendOptions_Direct() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281637"></a>

## IAnimClassInterface::GetConstantNodeValueRaw

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 249 · prototype

```
const void * IAnimClassInterface::GetConstantNodeValueRaw(int32 InIndex) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281638"></a>

## IAnimClassInterface::GetMutableNodeValueRaw

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 250 · prototype

```
const void * IAnimClassInterface::GetMutableNodeValueRaw(int32 InIndex,const UObject * InObject) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281639"></a>

## IAnimClassInterface::GetMutableNodeData

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 254 · prototype

```
const FAnimBlueprintMutableData * IAnimClassInterface::GetMutableNodeData(const UObject * InObject) const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281640"></a>

## IAnimClassInterface::GetMutableNodeData

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 255 · prototype

```
FAnimBlueprintMutableData * IAnimClassInterface::GetMutableNodeData(UObject * InObject) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281641"></a>

## IAnimClassInterface::GetConstantNodeData

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 258 · prototype

```
const void * IAnimClassInterface::GetConstantNodeData() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281642"></a>

## IAnimClassInterface::GetNodeData

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 261 · prototype

```
TArrayView<const FAnimNodeData> IAnimClassInterface::GetNodeData() const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281643"></a>

## IAnimClassInterface::GetAnimNodePropertyIndex

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 264 · prototype

```
int32 IAnimClassInterface::GetAnimNodePropertyIndex(const UScriptStruct * InNodeType,FName InPropertyName) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281644"></a>

## IAnimClassInterface::GetAnimNodePropertyCount

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 267 · prototype

```
int32 IAnimClassInterface::GetAnimNodePropertyCount(const UScriptStruct * InNodeType) const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281645"></a>

## IAnimClassInterface::IsDataLayoutValid

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 271 · prototype

```
bool IAnimClassInterface::IsDataLayoutValid() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281646"></a>

## IAnimClassInterface::GetRootClass

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 279 · prototype

```
const IAnimClassInterface * IAnimClassInterface::GetRootClass() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312957)

Комментарий исходника

```
Get the root anim class interface (i.e. if this is a derived class).
Some properties that are derived from the compiled anim graph are routed to the 'Root' class
as child classes don't get fully compiled. Instead they just override various asset players leaving the
full compilation up to the base class.
```

<a id="sym-1281647"></a>

## IAnimClassInterface::GetFromClass

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 281 · prototype

```
IAnimClassInterface * IAnimClassInterface::GetFromClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312959)

<a id="sym-1281648"></a>

## IAnimClassInterface::GetFromClass

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 283 · prototype

```
const IAnimClassInterface * IAnimClassInterface::GetFromClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312960)

<a id="sym-1281649"></a>

## IAnimClassInterface::GetActualAnimClass

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 285 · prototype

```
UClass * IAnimClassInterface::GetActualAnimClass(IAnimClassInterface * AnimClassInterface)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312961)

<a id="sym-1281650"></a>

## IAnimClassInterface::GetActualAnimClass

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 287 · prototype

```
const UClass * IAnimClassInterface::GetActualAnimClass(const IAnimClassInterface * AnimClassInterface)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312962)

<a id="sym-1281651"></a>

## IAnimClassInterface::FindAnimBlueprintFunction

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 289 · prototype

```
const FAnimBlueprintFunction * IAnimClassInterface::FindAnimBlueprintFunction(IAnimClassInterface * AnimClassInterface,const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312963)

<a id="sym-1281652"></a>

## IAnimClassInterface::IsAnimBlueprintFunction

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 297 · prototype

```
bool IAnimClassInterface::IsAnimBlueprintFunction(IAnimClassInterface * InAnimClassInterface,const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312964)

Комментарий исходника

```
Check if a function is an anim function on this class
@param	InAnimClassInterface	The interface to check
@param	InFunction				The function to check
@return true if the supplied function is an anim function on the specified class
```

<a id="sym-1281653"></a>

## IAnimClassInterface::GetObjectPtrFromAnimNode

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 300 · prototype

```
const UObject * IAnimClassInterface::GetObjectPtrFromAnimNode(const IAnimClassInterface * InAnimClassInterface,const FAnimNode_Base * InNode)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312966)

Комментарий исходника

```
Get the object ptr given an anim node
```

<a id="sym-1281654"></a>

## IAnimClassInterface::GetAnimNodeFromObjectPtr

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 305 · prototype

```
const FAnimNode_Base * IAnimClassInterface::GetAnimNodeFromObjectPtr(const UObject * InObject,int32 InNodeIndex,UScriptStruct * InNodeType)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312967)

Комментарий исходника

```
Get an anim node of the specified type given the object & node index
Asserts if InObject is nullptr
@return nullptr if the node index was out of bounds or the incorrect type
```

<a id="sym-1281655"></a>

## IAnimClassInterface::GetAnimNodeFromObjectPtrChecked

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 310 · function

```
const NodeType & IAnimClassInterface::GetAnimNodeFromObjectPtrChecked(const UObject * InObject,int32 InNodeIndex)
```

Границы Ctags · строки 310–315

```
312 Объявляет — const FAnimNode_Base* NodePtr = GetAnimNodeFromObjectPtr(InObject, InNodeIndex, NodeType::StaticStruct());
313 Вызывает check(NodePtr)
314 Возвращает static_cast<NodeType&>(*NodePtr)
```

<a id="sym-1281656"></a>

## IAnimClassInterface::GetRootAnimNodeIndex

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 318 · function

```
int32 IAnimClassInterface::GetRootAnimNodeIndex() const
```

AST · строки 318–318

```
318 Возвращает INDEX_NONE
```

<a id="sym-1281657"></a>

## IAnimClassInterface::GetRootAnimNodeProperty

Source/Runtime/Engine/Classes/Animation/AnimClassInterface.h, строка 321 · function

```
FStructProperty * IAnimClassInterface::GetRootAnimNodeProperty() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 321–321

```
321 Возвращает nullptr
```

<a id="sym-1281658"></a>

## UAnimComposite::GetResourceSizeEx

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 39 · prototype

```
void UAnimComposite::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312975)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1281659"></a>

## UAnimComposite::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 43 · prototype

```
void UAnimComposite::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312972)

<a id="sym-1281660"></a>

## UAnimComposite::HandleAssetPlayerTickedInternal

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 47 · prototype

```
void UAnimComposite::HandleAssetPlayerTickedInternal(FAnimAssetTickContext & Context,const float PreviousTime,const float MoveDelta,const FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312976)

Комментарий исходника

```
~ Begin UAnimSequenceBase Interface
```

<a id="sym-1281661"></a>

## UAnimComposite::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 49 · prototype

```
void UAnimComposite::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312977)

<a id="sym-1281662"></a>

## UAnimComposite::GetAdditiveAnimType

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 50 · prototype

```
EAdditiveAnimationType UAnimComposite::GetAdditiveAnimType() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312978)

<a id="sym-1281663"></a>

## UAnimComposite::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 51 · function

```
bool UAnimComposite::IsValidAdditive() const
```

AST · строки 51–51

```
51 Возвращает GetAdditiveAnimType() != AAT_None
```

<a id="sym-1281664"></a>

## UAnimComposite::EnableRootMotionSettingFromMontage

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 52 · prototype

```
void UAnimComposite::EnableRootMotionSettingFromMontage(bool bInEnableRootMotion,const ERootMotionRootLock::Type InRootMotionRootLock)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312979)

<a id="sym-1281665"></a>

## UAnimComposite::HasRootMotion

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 53 · prototype

```
bool UAnimComposite::HasRootMotion() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312980)

<a id="sym-1281666"></a>

## UAnimComposite::ExtractRootMotion

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 54 · prototype

```
FTransform UAnimComposite::ExtractRootMotion(const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312981)

<a id="sym-1281667"></a>

## UAnimComposite::ExtractRootMotionFromRange

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 55 · prototype

```
FTransform UAnimComposite::ExtractRootMotionFromRange(double StartTime,double EndTime,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312982)

<a id="sym-1281668"></a>

## UAnimComposite::ExtractRootTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 56 · prototype

```
FTransform UAnimComposite::ExtractRootTrackTransform(const FAnimExtractContext & ExtractionContext,const FBoneContainer * RequiredBones) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312983)

<a id="sym-1281669"></a>

## UAnimComposite::GetAnimNotifiesFromDeltaPositions

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 57 · prototype

```
void UAnimComposite::GetAnimNotifiesFromDeltaPositions(const float & PreviousPosition,const float & CurrentPosition,FAnimNotifyContext & NotifyContext) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312974)

<a id="sym-1281670"></a>

## UAnimComposite::IsNotifyAvailable

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 58 · prototype

```
bool UAnimComposite::IsNotifyAvailable() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312973)

<a id="sym-1281671"></a>

## UAnimComposite::GetAdditiveBasePose

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 62 · prototype

```
class:UAnimSequence * UAnimComposite::GetAdditiveBasePose() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312984)

<a id="sym-1281672"></a>

## UAnimComposite::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 63 · prototype

```
bool UAnimComposite::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312970)

<a id="sym-1281673"></a>

## UAnimComposite::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 64 · prototype

```
void UAnimComposite::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312971)

<a id="sym-1281674"></a>

## UAnimComposite::UpdateCommonTargetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 65 · prototype

```
void UAnimComposite::UpdateCommonTargetFrameRate()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312989)

<a id="sym-1281675"></a>

## UAnimComposite::InvalidateRecursiveAsset

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 70 · prototype

```
void UAnimComposite::InvalidateRecursiveAsset()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312985)

Комментарий исходника

```
~ Begin UAnimCompositeBase Interface
```

<a id="sym-1281676"></a>

## UAnimComposite::ContainRecursive

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 71 · prototype

```
bool UAnimComposite::ContainRecursive(TArray<UAnimCompositeBase * > & CurrentAccumulatedList)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312986)

<a id="sym-1281677"></a>

## UAnimComposite::SetCompositeLength

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 72 · prototype

```
void UAnimComposite::SetCompositeLength(float InLength)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312987)

<a id="sym-1281678"></a>

## UAnimComposite::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 73 · prototype

```
void UAnimComposite::PostLoad()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312988)

<a id="sym-1281679"></a>

## UAnimComposite::GetSamplingFrameRate

Source/Runtime/Engine/Classes/Animation/AnimComposite.h, строка 74 · prototype

```
FFrameRate UAnimComposite::GetSamplingFrameRate() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312990)

<a id="sym-1281680"></a>

## FRootMotionExtractionStep::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 36 · prototype

```
FRootMotionExtractionStep::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281681"></a>

## FRootMotionExtractionStep::FRootMotionExtractionStep

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 50 · function

```
FRootMotionExtractionStep::FRootMotionExtractionStep()
```

AST · строки 50–55

```
51 Инициализирует — : AnimSequence(nullptr) , StartPosition(0.f) , EndPosition(0.f)
54 Пустое тело функции.
```

<a id="sym-1281682"></a>

## FRootMotionExtractionStep::FRootMotionExtractionStep

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 57 · function

```
FRootMotionExtractionStep::FRootMotionExtractionStep(UAnimSequence * InAnimSequence,float InStartPosition,float InEndPosition)
```

AST · строки 57–62

```
58 Инициализирует — : AnimSequence(InAnimSequence) , StartPosition(InStartPosition) , EndPosition(InEndPosition)
61 Пустое тело функции.
```

<a id="sym-1281683"></a>

## FAnimSegment::FAnimSegment

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 71 · prototype

```
GENERATED_USTRUCT_BODY () FAnimSegment::FAnimSegment(const FAnimSegment &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281684"></a>

## FAnimSegment::FAnimSegment

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 72 · prototype

```
FAnimSegment::FAnimSegment(FAnimSegment &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281685"></a>

## FAnimSegment::operator =

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 73 · prototype

```
FAnimSegment & FAnimSegment::operator =(const FAnimSegment &)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281686"></a>

## FAnimSegment::operator =

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 74 · prototype

```
FAnimSegment & FAnimSegment::operator =(FAnimSegment &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281687"></a>

## FAnimSegment::UpdateCachedPlayLength

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 84 · prototype

```
void FAnimSegment::UpdateCachedPlayLength()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313026)

<a id="sym-1281688"></a>

## FAnimSegment::SetAnimReference

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 93 · prototype

```
void FAnimSegment::SetAnimReference(UAnimSequenceBase * InAnimReference,bool bInitialize=false)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313024)

<a id="sym-1281689"></a>

## FAnimSegment::GetAnimReference

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 94 · function

```
const TObjectPtr<UAnimSequenceBase> & FAnimSegment::GetAnimReference() const
```

Границы Ctags · строки 94–97

```
96 Возвращает AnimReference
```

<a id="sym-1281690"></a>

## FAnimSegment::IsPlayLengthOutOfDate

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 100 · prototype

```
bool FAnimSegment::IsPlayLengthOutOfDate() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313025)

<a id="sym-1281691"></a>

## FAnimSegment::FAnimSegment

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 122 · function

```
FAnimSegment::FAnimSegment()
```

AST · строки 122–131

```
123 Инициализирует — : AnimReference(nullptr) , StartPos(0.f) , AnimStartTime(0.f) , AnimEndTime(0.f) , AnimPlayRate(1.f) , LoopingCount(1) , bValid(true)
130 Пустое тело функции.
```

<a id="sym-1281692"></a>

## FAnimSegment::GetValidPlayRate

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 134 · function

```
float FAnimSegment::GetValidPlayRate() const
```

AST · строки 134–139

```
136 Объявляет — float SeqPlayRate = AnimReference ? AnimReference->RateScale : 1.0f;
137 Объявляет — float FinalPlayRate = SeqPlayRate * AnimPlayRate;
138 Возвращает (FMath::IsNearlyZero(FinalPlayRate) ? 1.f : FinalPlayRate)
```

<a id="sym-1281693"></a>

## FAnimSegment::GetLength

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 141 · function

```
float FAnimSegment::GetLength() const
```

AST · строки 141–144

```
143 Возвращает (float(LoopingCount) * (AnimEndTime - AnimStartTime)) / FMath::Abs(GetValidPlayRate())
```

<a id="sym-1281694"></a>

## FAnimSegment::GetEndPos

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 147 · function

```
float FAnimSegment::GetEndPos() const
```

AST · строки 147–150

```
149 Возвращает StartPos + GetLength()
```

<a id="sym-1281695"></a>

## FAnimSegment::IsInRange

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 152 · function

```
bool FAnimSegment::IsInRange(float CurPos) const
```

AST · строки 152–155

```
154 Возвращает ((CurPos >= StartPos) && (CurPos <= GetEndPos()))
```

<a id="sym-1281696"></a>

## FAnimSegment::IsIncluded

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 160 · function

```
bool FAnimSegment::IsIncluded(float InStartPos,float InEndPos) const
```

AST · строки 160–180

```
162 Объявляет — float EndPos = StartPos + GetLength();
164 Если (StartPos <= InStartPos && EndPos > InStartPos)
166   Возвращает true
169 Если (StartPos < InEndPos && EndPos >= InEndPos)
171   Возвращает true
174 Если (StartPos >= InStartPos && EndPos <= InEndPos)
176   Возвращает true
179 Возвращает false
```

<a id="sym-1281697"></a>

## FAnimSegment::GetAnimationData

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 184 · prototype

```
UAnimSequenceBase * FAnimSegment::GetAnimationData(float PositionInTrack,float & PositionInAnim) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312991)

Комментарий исходника

```
Get Animation Data.
```

<a id="sym-1281698"></a>

## FAnimSegment::ConvertTrackPosToAnimPos

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 188 · prototype

```
float FAnimSegment::ConvertTrackPosToAnimPos(const float & TrackPosition) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312992)

Комментарий исходника

```
Converts 'Track Position' to position on AnimSequence.
Note: doesn't check that position is in valid range, must do that before calling this function!
```

<a id="sym-1281699"></a>

## FAnimSegment::GetAnimNotifiesFromTrackPositions

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 196 · prototype

```
void FAnimSegment::GetAnimNotifiesFromTrackPositions(const float & PreviousTrackPosition,const float & CurrentTrackPosition,FAnimNotifyContext & NotifyContext) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312993)

Комментарий исходника

```
Retrieves AnimNotifies between two Track time positions. ]PreviousTrackPosition, CurrentTrackPosition]
Between PreviousTrackPosition (exclusive) and CurrentTrackPosition (inclusive).
Supports playing backwards (CurrentTrackPosition<PreviousTrackPosition).
Only supports contiguous range, does NOT support looping and wrapping over.
```

<a id="sym-1281700"></a>

## FAnimSegment::GetRootMotionExtractionStepsForTrackRange

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 203 · prototype

```
void FAnimSegment::GetRootMotionExtractionStepsForTrackRange(TArray<FRootMotionExtractionStep> & RootMotionExtractionSteps,const float StartPosition,const float EndPosition) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312994)

Комментарий исходника

```
Given a Track delta position [StartTrackPosition, EndTrackPosition]
See if this AnimSegment overlaps any of it, and if it does, break it up into RootMotionExtractionSteps.
Supports animation playing forward and backward. Track segment should be a contiguous range, not wrapping over due to looping.
```

<a id="sym-1281701"></a>

## FAnimSegment::IsValid

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 208 · function

```
bool FAnimSegment::IsValid() const
```

AST · строки 208–208

```
208 Возвращает bValid
```

<a id="sym-1281702"></a>

## FAnimSegment::IsNotifyAvailable

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 213 · function

```
bool FAnimSegment::IsNotifyAvailable() const
```

AST · строки 213–213

```
213 Возвращает IsValid() && AnimReference && AnimReference->IsNotifyAvailable()
```

<a id="sym-1281703"></a>

## FAnimTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 231 · prototype

```
FAnimTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281704"></a>

## FAnimTrack::FAnimTrack

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 236 · function

```
FAnimTrack::FAnimTrack()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1281705"></a>

## FAnimTrack::GetLength

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 237 · prototype

```
float FAnimTrack::GetLength() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312998)

<a id="sym-1281706"></a>

## FAnimTrack::IsAdditive

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 238 · prototype

```
bool FAnimTrack::IsAdditive() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312999)

<a id="sym-1281707"></a>

## FAnimTrack::IsRotationOffsetAdditive

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 239 · prototype

```
bool FAnimTrack::IsRotationOffsetAdditive() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1313000)

<a id="sym-1281708"></a>

## FAnimTrack::GetTrackAdditiveType

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 241 · prototype

```
int32 FAnimTrack::GetTrackAdditiveType() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313001)

<a id="sym-1281709"></a>

## FAnimTrack::HasRootMotion

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 244 · prototype

```
bool FAnimTrack::HasRootMotion() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312995)

Комментарий исходника

```
Returns whether any of the animation sequences this track uses has root motion
```

<a id="sym-1281710"></a>

## FAnimTrack::GetRootMotionExtractionStepsForTrackRange

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 251 · prototype

```
void FAnimTrack::GetRootMotionExtractionStepsForTrackRange(TArray<FRootMotionExtractionStep> & RootMotionExtractionSteps,const float StartTrackPosition,const float EndTrackPosition) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312997)

Комментарий исходника

```
Given a Track delta position [StartTrackPosition, EndTrackPosition]
See if any AnimSegment overlaps any of it, and if it does, break it up into RootMotionExtractionPieces.
Supports animation playing forward and backward. Track segment should be a contiguous range, not wrapping over due to looping.
```

<a id="sym-1281711"></a>

## FAnimTrack::ValidateSegmentTimes

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 254 · prototype

```
void FAnimTrack::ValidateSegmentTimes()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313002)

Комментарий исходника

```
Ensure segment times are correctly formed (no gaps and no extra time at the end of the anim reference)
```

<a id="sym-1281712"></a>

## FAnimTrack::IsValidToAdd

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 257 · prototype

```
bool FAnimTrack::IsValidToAdd(const UAnimSequenceBase * SequenceBase,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313019)

Комментарий исходника

```
return true if valid to add
```

<a id="sym-1281713"></a>

## FAnimTrack::GetSegmentIndexAtTime

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 260 · prototype

```
int32 FAnimTrack::GetSegmentIndexAtTime(float InTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313005)

Комментарий исходника

```
Gets the index of the segment at the given absolute montage time.
```

<a id="sym-1281714"></a>

## FAnimTrack::GetSegmentAtTime

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 263 · prototype

```
FAnimSegment * FAnimTrack::GetSegmentAtTime(float InTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313003)

Комментарий исходника

```
Get the segment at the given absolute montage time
```

<a id="sym-1281715"></a>

## FAnimTrack::GetSegmentAtTime

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 264 · prototype

```
const FAnimSegment * FAnimTrack::GetSegmentAtTime(float InTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313004)

<a id="sym-1281716"></a>

## FAnimTrack::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 267 · prototype

```
void FAnimTrack::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313012)

Комментарий исходника

```
Get animation pose function
```

<a id="sym-1281717"></a>

## FAnimTrack::EnableRootMotionSettingFromMontage

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 270 · prototype

```
void FAnimTrack::EnableRootMotionSettingFromMontage(bool bInEnableRootMotion,const ERootMotionRootLock::Type InRootMotionRootLock)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313013)

Комментарий исходника

```
Enable Root motion setting from montage
```

<a id="sym-1281718"></a>

## FAnimTrack::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 273 · prototype

```
bool FAnimTrack::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313006)

<a id="sym-1281719"></a>

## FAnimTrack::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 274 · prototype

```
void FAnimTrack::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313007)

<a id="sym-1281720"></a>

## FAnimTrack::CollapseAnimSegments

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 279 · prototype

```
void FAnimTrack::CollapseAnimSegments()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313008)

Комментарий исходника

```
Moves anim segments so that there are no gaps between one finishing
 and the next starting, preserving the order of AnimSegments
```

<a id="sym-1281721"></a>

## FAnimTrack::SortAnimSegments

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 282 · prototype

```
void FAnimTrack::SortAnimSegments()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313010)

Комментарий исходника

```
Sorts AnimSegments based on the start time of each segment
```

<a id="sym-1281722"></a>

## FAnimTrack::GetAdditiveBasePose

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 285 · prototype

```
class:UAnimSequence * FAnimTrack::GetAdditiveBasePose() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312996)

Комментарий исходника

```
Get Addiitve Base Pose if additive
```

<a id="sym-1281723"></a>

## FAnimTrack::InvalidateRecursiveAsset

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 290 · prototype

```
void FAnimTrack::InvalidateRecursiveAsset(class UAnimCompositeBase * CheckAsset)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313014)

Комментарий исходника

```
this is to prevent anybody adding recursive asset to anim composite
as a result of anim composite being a part of anim sequence base
```

<a id="sym-1281724"></a>

## FAnimTrack::ContainRecursive

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 295 · prototype

```
bool FAnimTrack::ContainRecursive(const TArray<UAnimCompositeBase * > & CurrentAccumulatedList)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313015)

Комментарий исходника

```
this is recursive function that look thorough internal assets
and clear the reference if recursive is found.
We're going to remove the top reference if found
```

<a id="sym-1281725"></a>

## FAnimTrack::GetAnimNotifiesFromTrackPositions

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 303 · prototype

```
void FAnimTrack::GetAnimNotifiesFromTrackPositions(const float & PreviousTrackPosition,const float & CurrentTrackPosition,FAnimNotifyContext & NotifyContext) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313016)

Комментарий исходника

```
Retrieves AnimNotifies between two Track time positions. ]PreviousTrackPosition, CurrentTrackPosition]
Between PreviousTrackPosition (exclusive) and CurrentTrackPosition (inclusive).
Supports playing backwards (CurrentTrackPosition<PreviousTrackPosition).
Only supports contiguous range, does NOT support looping and wrapping over.
```

<a id="sym-1281726"></a>

## FAnimTrack::IsNotifyAvailable

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 306 · prototype

```
bool FAnimTrack::IsNotifyAvailable() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313017)

Комментарий исходника

```
return true if anim notify is available
```

<a id="sym-1281727"></a>

## FAnimTrack::GetTotalBytesUsed

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 308 · prototype

```
int32 FAnimTrack::GetTotalBytesUsed() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313018)

<a id="sym-1281728"></a>

## UAnimCompositeBase::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 317 · prototype

```
void UAnimCompositeBase::PostLoad()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313023)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1281729"></a>

## UAnimCompositeBase::GetSamplingFrameRate

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 321 · prototype

```
FFrameRate UAnimCompositeBase::GetSamplingFrameRate() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313022)

Комментарий исходника

```
~ Begin UAnimSequenceBase Interface
```

<a id="sym-1281730"></a>

## UAnimCompositeBase::ExtractRootMotionFromTrack

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 325 · prototype

```
void UAnimCompositeBase::ExtractRootMotionFromTrack(const FAnimTrack & SlotAnimTrack,float StartTrackPosition,float EndTrackPosition,const FAnimExtractContext & Context,FRootMotionMovementParams & RootMotion) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313021)

Комментарий исходника

```
Extracts root motion from the supplied FAnimTrack between the Start End range specified
```

<a id="sym-1281731"></a>

## UAnimCompositeBase::InvalidateRecursiveAsset

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 329 · prototype

```
void UAnimCompositeBase::InvalidateRecursiveAsset()
```

Явное объявление · строки 329–329

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281732"></a>

## UAnimCompositeBase::ContainRecursive

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 334 · prototype

```
bool UAnimCompositeBase::ContainRecursive(TArray<UAnimCompositeBase * > & CurrentAccumulatedList)
```

Явное объявление · строки 334–334

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281733"></a>

## UAnimCompositeBase::SetCompositeLength

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 336 · prototype

```
void UAnimCompositeBase::SetCompositeLength(float InLength)
```

Явное объявление · строки 336–336

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281734"></a>

## UAnimCompositeBase::PopulateWithExistingModel

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 339 · prototype

```
void UAnimCompositeBase::PopulateWithExistingModel(TScriptInterface<IAnimationDataModel> ExistingDataModel)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313027)

<a id="sym-1281735"></a>

## UAnimCompositeBase::UpdateCommonTargetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 341 · prototype

```
void UAnimCompositeBase::UpdateCommonTargetFrameRate()
```

Явное объявление · строки 341–341

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281736"></a>

## UAnimCompositeBase::GetCommonTargetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimCompositeBase.h, строка 343 · function

```
FFrameRate UAnimCompositeBase::GetCommonTargetFrameRate() const
```

AST · строки 343–343

```
343 Возвращает CommonTargetFrameRate
```

<a id="sym-1281737"></a>

## MakeBitForFlag

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 25 · prototype

```
uint8 MakeBitForFlag(uint32 Item,uint32 Position)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313037)

Комментарий исходника

```
Helper function for ddc key generation
```

<a id="sym-1281738"></a>

## FMaxErrorStatTracker::FMaxErrorStatTracker

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 32 · function

```
FMaxErrorStatTracker::FMaxErrorStatTracker()
```

AST · строки 32–36

```
33 Инициализирует — : CurrentLowestError(0.f)
35 Вызывает Items.Reserve(MaxItems)
```

<a id="sym-1281739"></a>

## FMaxErrorStatTracker::CanUseErrorStat

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 38 · function

```
bool FMaxErrorStatTracker::CanUseErrorStat(SortType NewError)
```

AST · строки 38–41

```
40 Возвращает Items.Num() < MaxItems || NewError > CurrentLowestError
```

<a id="sym-1281740"></a>

## FMaxErrorStatTracker::StoreErrorStat

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 44 · function

```
void FMaxErrorStatTracker::StoreErrorStat(SortType NewError,ArgsType &&...Args)
```

AST · строки 44–64

```
46 Объявляет — bool bModified = false;
48 Если (Items.Num() < MaxItems)
50   Вызывает Items.Emplace(Forward<ArgsType>(Args)...)
51   Записывает в bModified значение true
53 Иначе
53   Если (NewError > CurrentLowestError)
55     Записывает в Items[MaxItems - 1] значение DataType(Forward<ArgsType>(Args)...)
56     Записывает в bModified значение true
59 Если (bModified)
61   Вызывает Algo::Sort(Items, TGreater<>())
62   Записывает в CurrentLowestError значение Items.Last().GetErrorValue()
```

<a id="sym-1281741"></a>

## FMaxErrorStatTracker::LogErrorStat

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 66 · function

```
void FMaxErrorStatTracker::LogErrorStat()
```

AST · строки 66–72

```
68 Цикл — for (int ItemIndex = 0; ItemIndex < Items.Num(); ++ItemIndex)
70   Вызывает UE_LOGF(LogAnimationCompression, Display, "%i) %ls", ItemIndex+1, *Items[ItemIndex].ToText().ToString())
```

<a id="sym-1281742"></a>

## FMaxErrorStatTracker::GetMaxErrorItem

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 74 · function

```
const DataType & FMaxErrorStatTracker::GetMaxErrorItem() const
```

Возвращает результат индексирования Items значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Items.

Границы Ctags · строки 74–77

```
76 Возвращает Items[0]
```

<a id="sym-1281743"></a>

## FMaxErrorStatTracker::IsValid

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 79 · function

```
bool FMaxErrorStatTracker::IsValid() const
```

AST · строки 79–82

```
81 Возвращает Items.Num() > 0
```

<a id="sym-1281744"></a>

## FErrorTrackerWorstBone::FErrorTrackerWorstBone

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 94 · function

```
FErrorTrackerWorstBone::FErrorTrackerWorstBone()
```

AST · строки 94–100

```
95 Инициализирует — : BoneError(0) , BoneErrorTime(0) , BoneErrorBone(0) , BoneErrorBoneName(NAME_None) , BoneErrorAnimName(NAME_None)
100 Пустое тело функции.
```

<a id="sym-1281745"></a>

## FErrorTrackerWorstBone::FErrorTrackerWorstBone

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 102 · function

```
FErrorTrackerWorstBone::FErrorTrackerWorstBone(float InBoneError,float InBoneErrorTime,int32 InBoneErrorBone,FName InBoneErrorBoneName,FName InBoneErrorAnimName)
```

AST · строки 102–108

```
103 Инициализирует — : BoneError(InBoneError) , BoneErrorTime(InBoneErrorTime) , BoneErrorBone(InBoneErrorBone) , BoneErrorBoneName(InBoneErrorBoneName) , BoneErrorAnimName(InBoneErrorAnimName)
108 Пустое тело функции.
```

<a id="sym-1281746"></a>

## FErrorTrackerWorstBone::operator <

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 110 · function

```
bool FErrorTrackerWorstBone::operator <(const FErrorTrackerWorstBone & Rhs) const
```

Результат определяет оператор < для левого операнда BoneError и правого операнда Rhs.BoneError.

AST · строки 110–113

```
112 Возвращает BoneError < Rhs.BoneError
```

<a id="sym-1281747"></a>

## FErrorTrackerWorstBone::GetErrorValue

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 115 · function

```
float FErrorTrackerWorstBone::GetErrorValue() const
```

AST · строки 115–115

```
115 Возвращает BoneError
```

<a id="sym-1281748"></a>

## FErrorTrackerWorstBone::ToText

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 117 · function

```
FText FErrorTrackerWorstBone::ToText() const
```

AST · строки 117–131

```
119 Объявляет — FNumberFormattingOptions Options;
120 Записывает в Options.MinimumIntegralDigits значение 1
121 Записывает в Options.MinimumFractionalDigits значение 3
123 Объявляет — FFormatNamedArguments Args;
124 Вызывает Args.Add(TEXT("BoneError"), FText::AsNumber(BoneError, &Options))
125 Вызывает Args.Add(TEXT("BoneErrorAnimName"), FText::FromName(BoneErrorAnimName))
126 Вызывает Args.Add(TEXT("BoneErrorBoneName"), FText::FromName(BoneErrorBoneName))
127 Вызывает Args.Add(TEXT("BoneErrorBone"), BoneErrorBone)
128 Вызывает Args.Add(TEXT("BoneErrorTime"), FText::AsNumber(BoneErrorTime, &Options))
130 Возвращает FText::Format(NSLOCTEXT("Engine", "CompressionWorstBoneSummary", "{BoneError} in Animation {BoneErrorAnimName}, Bone : {BoneErrorBoneName}(#{BoneErrorBone}), at Time {BoneErrorTime}"), Args)
```

<a id="sym-1281749"></a>

## FErrorTrackerWorstAnimation::FErrorTrackerWorstAnimation

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 151 · function

```
FErrorTrackerWorstAnimation::FErrorTrackerWorstAnimation()
```

AST · строки 151–154

```
152 Инициализирует — : AvgError(0) , AnimName(NAME_None)
154 Пустое тело функции.
```

<a id="sym-1281750"></a>

## FErrorTrackerWorstAnimation::FErrorTrackerWorstAnimation

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 156 · function

```
FErrorTrackerWorstAnimation::FErrorTrackerWorstAnimation(float InAvgError,FName InMaxErrorAnimName)
```

AST · строки 156–159

```
157 Инициализирует — : AvgError(InAvgError) , AnimName(InMaxErrorAnimName)
159 Пустое тело функции.
```

<a id="sym-1281751"></a>

## FErrorTrackerWorstAnimation::operator <

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 161 · function

```
bool FErrorTrackerWorstAnimation::operator <(const FErrorTrackerWorstAnimation & Rhs) const
```

Результат определяет оператор < для левого операнда AvgError и правого операнда Rhs.AvgError.

AST · строки 161–164

```
163 Возвращает AvgError < Rhs.AvgError
```

<a id="sym-1281752"></a>

## FErrorTrackerWorstAnimation::GetErrorValue

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 166 · function

```
float FErrorTrackerWorstAnimation::GetErrorValue() const
```

AST · строки 166–166

```
166 Возвращает AvgError
```

<a id="sym-1281753"></a>

## FErrorTrackerWorstAnimation::ToText

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 168 · function

```
FText FErrorTrackerWorstAnimation::ToText() const
```

AST · строки 168–179

```
170 Объявляет — FNumberFormattingOptions Options;
171 Записывает в Options.MinimumIntegralDigits значение 1
172 Записывает в Options.MinimumFractionalDigits значение 3
174 Объявляет — FFormatNamedArguments Args;
175 Вызывает Args.Add(TEXT("AvgError"), FText::AsNumber(AvgError, &Options))
176 Вызывает Args.Add(TEXT("AnimName"), FText::FromName(AnimName))
178 Возвращает FText::Format(NSLOCTEXT("Engine", "CompressionWorstAnimationSummary", "{AvgError} in Animation {AnimName}"), Args)
```

<a id="sym-1281754"></a>

## FCompressionMemorySummary::FCompressionMemorySummary

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 193 · prototype

```
FCompressionMemorySummary::FCompressionMemorySummary(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313031)

<a id="sym-1281755"></a>

## FCompressionMemorySummary::GatherPreCompressionStats

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 195 · prototype

```
void FCompressionMemorySummary::GatherPreCompressionStats(int32 RawSize,int32 PreviousCompressionSize)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313038)

<a id="sym-1281756"></a>

## FCompressionMemorySummary::GatherPostCompressionStats

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 197 · prototype

```
void FCompressionMemorySummary::GatherPostCompressionStats(const FCompressedAnimSequence & CompressedData,const TArray<FBoneData> & BoneData,const FName AnimFName,double CompressionTime,bool bInPerformedCompression)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313030)

<a id="sym-1281757"></a>

## FCompressionMemorySummary::~FCompressionMemorySummary

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 199 · prototype

```
FCompressionMemorySummary::~FCompressionMemorySummary()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313032)

<a id="sym-1281758"></a>

## UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::FAnimationCompressionMemorySummaryScope

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 239 · function

```
UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::FAnimationCompressionMemorySummaryScope()
```

AST · строки 239–244

```
241 Объявляет — bool bExpected = false;
242 Вызывает check(ScopeExists.compare_exchange_strong(bExpected, true))
243 Записывает в CompressionSummary значение MakeUnique<FCompressionMemorySummary>(true)
```

<a id="sym-1281759"></a>

## UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::~FAnimationCompressionMemorySummaryScope

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 246 · function

```
UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::~FAnimationCompressionMemorySummaryScope()
```

AST · строки 246–251

```
248 Объявляет — bool bExpected = true;
249 Вызывает check(ScopeExists.compare_exchange_strong(bExpected, false))
250 Вызывает CompressionSummary.Reset()
```

<a id="sym-1281760"></a>

## UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 253 · function

```
bool UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults()
```

Возвращает результат ScopeExists.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает ScopeExists.load()
```

<a id="sym-1281761"></a>

## UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 258 · function

```
FCompressionMemorySummary & UE::Anim::Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary()
```

Границы Ctags · строки 258–262

```
260 Вызывает check(ScopeExists.load())
261 Возвращает *CompressionSummary.Get()
```

<a id="sym-1281762"></a>

## UAnimCompress::Compress

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 297 · prototype

```
bool UAnimCompress::Compress(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313043)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-1281763"></a>

## UAnimCompress::AllocateAnimData

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 300 · prototype

```
TUniquePtr<ICompressedAnimData> UAnimCompress::AllocateAnimData() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313044)

<a id="sym-1281764"></a>

## UAnimCompress::ByteSwapIn

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 302 · prototype

```
void UAnimCompress::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313045)

<a id="sym-1281765"></a>

## UAnimCompress::ByteSwapOut

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 303 · prototype

```
void UAnimCompress::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313046)

<a id="sym-1281766"></a>

## UAnimCompress::DecompressPose

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 305 · prototype

```
void UAnimCompress::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313047)

<a id="sym-1281767"></a>

## UAnimCompress::DecompressBone

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 306 · prototype

```
void UAnimCompress::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313048)

<a id="sym-1281768"></a>

## UAnimCompress::DoReduction

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 316 · prototype

```
bool UAnimCompress::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

Явное объявление · строки 316–316

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281769"></a>

## UAnimCompress::FilterTrivialPositionKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 325 · prototype

```
void UAnimCompress::FilterTrivialPositionKeys(TArray<struct FTranslationTrack> & Track,float MaxPosDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313051)

Комментарий исходника

```
Common compression utility to remove 'redundant' position keys based on the provided delta threshold

@param	Track			Position tracks to reduce
@param	MaxPosDelta		Maximum local-space threshold for stationary motion
```

<a id="sym-1281770"></a>

## UAnimCompress::FilterTrivialPositionKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 335 · prototype

```
void UAnimCompress::FilterTrivialPositionKeys(struct FTranslationTrack & Track,float MaxPosDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313050)

Комментарий исходника

```
Common compression utility to remove 'redundant' position keys in a single track based on the provided delta threshold

@param	Track			Track to reduce
@param	MaxPosDelta		Maximum local-space threshold for stationary motion
```

<a id="sym-1281771"></a>

## UAnimCompress::FilterTrivialRotationKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 345 · prototype

```
void UAnimCompress::FilterTrivialRotationKeys(TArray<struct FRotationTrack> & InputTracks,float MaxRotDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313055)

Комментарий исходника

```
Common compression utility to remove 'redundant' rotation keys in a set of tracks based on the provided delta threshold

@param	InputTracks		Array of rotation track elements to reduce
@param	MaxRotDelta		Maximum angle threshold to consider stationary motion
```

<a id="sym-1281772"></a>

## UAnimCompress::FilterTrivialRotationKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 355 · prototype

```
void UAnimCompress::FilterTrivialRotationKeys(struct FRotationTrack & Track,float MaxRotDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313054)

Комментарий исходника

```
Common compression utility to remove 'redundant' rotation keys in a set of tracks based on the provided delta threshold

@param	Track			Track to reduce
@param	MaxRotDelta		Maximum angle threshold to consider stationary motion
```

<a id="sym-1281773"></a>

## UAnimCompress::FilterTrivialScaleKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 365 · prototype

```
void UAnimCompress::FilterTrivialScaleKeys(TArray<struct FScaleTrack> & Track,float MaxScaleDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313053)

Комментарий исходника

```
Common compression utility to remove 'redundant' Scale keys based on the provided delta threshold

@param	Track			Scale tracks to reduce
@param	MaxPosDelta		Maximum local-space threshold for stationary motion
```

<a id="sym-1281774"></a>

## UAnimCompress::FilterTrivialScaleKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 375 · prototype

```
void UAnimCompress::FilterTrivialScaleKeys(struct FScaleTrack & Track,float MaxScaleDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313052)

Комментарий исходника

```
Common compression utility to remove 'redundant' Scale keys in a single track based on the provided delta threshold

@param	Track			Track to reduce
@param	MaxPosDelta		Maximum local-space threshold for stationary motion
```

<a id="sym-1281775"></a>

## UAnimCompress::FilterTrivialKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 390 · prototype

```
void UAnimCompress::FilterTrivialKeys(TArray<struct FTranslationTrack> & PositionTracks,TArray<struct FRotationTrack> & RotationTracks,TArray<struct FScaleTrack> & ScaleTracks,float MaxPosDelta,float MaxRotDelta,float MaxScaleDelta)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313056)

Комментарий исходника

```
Common compression utility to remove 'redundant' keys based on the provided delta thresholds

@param	PositionTracks	Array of position track elements to reduce
@param	RotationTracks	Array of rotation track elements to reduce
@param	ScaleTracks		Array of scale track elements to reduce
@param	MaxPosDelta		Maximum local-space threshold for stationary motion
@param	MaxRotDelta		Maximum angle threshold to consider stationary motion
@param	MaxScaleDelta	Maximum scale threshold to consider stationary motion
```

<a id="sym-1281776"></a>

## UAnimCompress::FilterIntermittentPositionKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 406 · prototype

```
void UAnimCompress::FilterIntermittentPositionKeys(TArray<struct FTranslationTrack> & PositionTracks,int32 StartIndex,int32 Interval)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313058)

Комментарий исходника

```
Common compression utility to retain only intermittent position keys. For example,
calling with an Interval of 3 would keep every third key in the set and discard the rest

@param	PositionTracks	Array of position track elements to reduce
@param	StartIndex		Index at which to begin reduction
@param	Interval		Interval of keys to retain
```

<a id="sym-1281777"></a>

## UAnimCompress::FilterIntermittentPositionKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 419 · prototype

```
void UAnimCompress::FilterIntermittentPositionKeys(struct FTranslationTrack & Track,int32 StartIndex,int32 Interval)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313057)

Комментарий исходника

```
Common compression utility to retain only intermittent position keys. For example,
calling with an Interval of 3 would keep every third key in the set and discard the rest

@param	Track			Track to reduce
@param	StartIndex		Index at which to begin reduction
@param	Interval		Interval of keys to retain
```

<a id="sym-1281778"></a>

## UAnimCompress::FilterIntermittentRotationKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 432 · prototype

```
void UAnimCompress::FilterIntermittentRotationKeys(TArray<struct FRotationTrack> & RotationTracks,int32 StartIndex,int32 Interval)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313060)

Комментарий исходника

```
Common compression utility to retain only intermittent rotation keys. For example,
calling with an Interval of 3 would keep every third key in the set and discard the rest

@param	RotationTracks	Array of rotation track elements to reduce
@param	StartIndex		Index at which to begin reduction
@param	Interval		Interval of keys to retain
```

<a id="sym-1281779"></a>

## UAnimCompress::FilterIntermittentRotationKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 445 · prototype

```
void UAnimCompress::FilterIntermittentRotationKeys(struct FRotationTrack & Track,int32 StartIndex,int32 Interval)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313059)

Комментарий исходника

```
Common compression utility to retain only intermittent rotation keys. For example,
calling with an Interval of 3 would keep every third key in the set and discard the rest

@param	Track			Track to reduce
@param	StartIndex		Index at which to begin reduction
@param	Interval		Interval of keys to retain
```

<a id="sym-1281780"></a>

## UAnimCompress::FilterIntermittentKeys

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 459 · prototype

```
void UAnimCompress::FilterIntermittentKeys(TArray<struct FTranslationTrack> & PositionTracks,TArray<struct FRotationTrack> & RotationTracks,int32 StartIndex,int32 Interval)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313061)

Комментарий исходника

```
Common compression utility to retain only intermittent animation keys. For example,
calling with an Interval of 3 would keep every third key in the set and discard the rest

@param	PositionTracks	Array of position track elements to reduce
@param	RotationTracks	Array of rotation track elements to reduce
@param	StartIndex		Index at which to begin reduction
@param	Interval		Interval of keys to retain
```

<a id="sym-1281781"></a>

## UAnimCompress::SeparateRawDataIntoTracks

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 475 · prototype

```
void UAnimCompress::SeparateRawDataIntoTracks(const TArray<struct FRawAnimSequenceTrack> & RawAnimData,float SequenceLength,TArray<struct FTranslationTrack> & OutTranslationData,TArray<struct FRotationTrack> & OutRotationData,TArray<struct FScaleTrack> & OutScaleData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313062)

Комментарий исходника

```
Common compression utility to populate individual rotation and translation track
arrays from a set of raw animation tracks. Used as a precurser to animation compression.

@param	RawAnimData			Array of raw animation tracks
@param	SequenceLength		The duration of the animation in seconds
@param	OutTranslationData	Translation tracks to fill
@param	OutRotationData		Rotation tracks to fill
@param	OutScaleData		Scale tracks to fill
```

<a id="sym-1281782"></a>

## UAnimCompress::PrecalculateShortestQuaternionRoutes

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 488 · prototype

```
void UAnimCompress::PrecalculateShortestQuaternionRoutes(TArray<struct FRotationTrack> & RotationData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313039)

Комментарий исходника

```
Common compression utility to walk an array of rotation tracks and enforce
that all adjacent rotation keys are represented by shortest-arc quaternion pairs.

@param	RotationData	Array of rotation track elements to reduce.
```

<a id="sym-1281783"></a>

## UAnimCompress::BitwiseCompressAnimationTracks

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 504 · prototype

```
void UAnimCompress::BitwiseCompressAnimationTracks(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,AnimationCompressionFormat TargetTranslationFormat,AnimationCompressionFormat TargetRotationFormat,AnimationCompressionFormat TargetScaleFormat,const TArray<FTranslationTrack> & TranslationData,const TArray<FRotationTrack> & RotationData,const TArray<FScaleTrack> & ScaleData,bool IncludeKeyTable=false)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313042)

Комментарий исходника

```
Encodes individual key arrays into an AnimSequence using the desired bit packing formats.

@param	Seq							Pointer to an Animation Sequence which will contain the bit-packed data .
@param	TargetTranslationFormat		The format to use when encoding translation keys.
@param	TargetRotationFormat		The format to use when encoding rotation keys.
@param	TargetScaleFormat			The format to use when encoding scale keys.	 
@param	TranslationData				Translation Tracks to bit-pack into the Animation Sequence.
@param	RotationData				Rotation Tracks to bit-pack into the Animation Sequence.
@param	ScaleData					Scale Tracks to bit-pack into the Animation Sequence.	 
@param	IncludeKeyTable				true if the compressed data should also contain a table of frame indices for each key. (required by some codecs)
```

<a id="sym-1281784"></a>

## UAnimCompress::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 517 · prototype

```
void UAnimCompress::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313049)

<a id="sym-1281785"></a>

## UAnimCompress::UnalignedWriteToStream

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 527 · prototype

```
void UAnimCompress::UnalignedWriteToStream(TArray<uint8> & ByteStream,const void * Src,SIZE_T Len)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313033)

Комментарий исходника

```
Utility function to append data to a byte stream.

@param	ByteStream					Byte stream to append to
@param	Src							Pointer to the source data to append
@param	Len							Length in bytes of the source data to append
```

<a id="sym-1281786"></a>

## UAnimCompress::UnalignedWriteToStream

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 537 · prototype

```
void UAnimCompress::UnalignedWriteToStream(TArray<uint8> & ByteStream,int32 & StreamOffset,const void * Src,SIZE_T Len)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313034)

Комментарий исходника

```
Utility function to write data to a byte stream.

@param	ByteStream					Byte stream to write to
@param	StreamOffset				Offset in stream to start writing to
@param	Src							Pointer to the source data to write
@param	Len							Length in bytes of the source data to write
```

<a id="sym-1281787"></a>

## UAnimCompress::PackVectorToStream

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 548 · prototype

```
void UAnimCompress::PackVectorToStream(TArray<uint8> & ByteStream,AnimationCompressionFormat Format,const FVector3f & Vec,const float * Mins,const float * Ranges)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313035)

Комментарий исходника

```
Utility function to append a packed FVector to a byte stream.

@param	ByteStream					Byte stream to append to
@param	Format						Compression format to pack with
@param	Vec							The FVector to pack
@param	Mins						The range minimum of the input value to pack for range normalization
@param	Ranges						The range extent of the input value to pack for range normalization
```

<a id="sym-1281788"></a>

## UAnimCompress::PackQuaternionToStream

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 564 · prototype

```
void UAnimCompress::PackQuaternionToStream(TArray<uint8> & ByteStream,AnimationCompressionFormat Format,const FQuat4f & Quat,const float * Mins,const float * Ranges)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313036)

Комментарий исходника

```
Utility function to append a packed FQuat to a byte stream.

@param	ByteStream					Byte stream to append to
@param	Format						Compression format to pack with
@param	Vec							The FQuat to pack
@param	Mins						The range minimum of the input value to pack for range normalization
@param	Ranges						The range extent of the input value to pack for range normalization
```

<a id="sym-1281789"></a>

## UAnimCompress::PadByteStream

Source/Runtime/Engine/Classes/Animation/AnimCompress.h, строка 578 · prototype

```
void UAnimCompress::PadByteStream(TArray<uint8> & ByteStream,const int32 Alignment,uint8 Sentinel)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313040)

Комментарий исходника

```
Pads a byte stream to force a particular alignment for the data to follow.

@param	ByteStream					Byte stream to append to
@param	Alignment					Required alignment
@param	Sentinel					If we need to add padding to meet the requested alignment, this is the padding value used
```

<a id="sym-1281790"></a>

## UAnimCompress_BitwiseCompressOnly::DoReduction

Source/Runtime/Engine/Classes/Animation/AnimCompress_BitwiseCompressOnly.h, строка 24 · prototype

```
bool UAnimCompress_BitwiseCompressOnly::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313064)

<a id="sym-1281791"></a>

## UAnimCompress_LeastDestructive::IsHighFidelity

Source/Runtime/Engine/Classes/Animation/AnimCompress_LeastDestructive.h, строка 23 · function

```
bool UAnimCompress_LeastDestructive::IsHighFidelity(const FCompressibleAnimData & CompressibleAnimData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1281792"></a>

## UAnimCompress_PerTrackCompression::DecompressBone

Source/Runtime/Engine/Classes/Animation/AnimCompress_PerTrackCompression.h, строка 133 · prototype

```
void UAnimCompress_PerTrackCompression::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313102)

<a id="sym-1281793"></a>

## UAnimCompress_PerTrackCompression::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimCompress_PerTrackCompression.h, строка 138 · prototype

```
void UAnimCompress_PerTrackCompression::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313098)

<a id="sym-1281794"></a>

## UAnimCompress_PerTrackCompression::DoReduction

Source/Runtime/Engine/Classes/Animation/AnimCompress_PerTrackCompression.h, строка 139 · prototype

```
bool UAnimCompress_PerTrackCompression::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313099)

<a id="sym-1281795"></a>

## UAnimCompress_PerTrackCompression::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCompress_PerTrackCompression.h, строка 140 · prototype

```
void UAnimCompress_PerTrackCompression::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313101)

<a id="sym-1281796"></a>

## UAnimCompress_PerTrackCompression::CompressUsingUnderlyingCompressor

Source/Runtime/Engine/Classes/Animation/AnimCompress_PerTrackCompression.h, строка 146 · prototype

```
void UAnimCompress_PerTrackCompression::CompressUsingUnderlyingCompressor(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTranslationTrack> & TranslationData,const TArray<FRotationTrack> & RotationData,const TArray<FScaleTrack> & ScaleData,const bool bFinalPass)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313092)

Комментарий исходника

```
~ Begin UAnimCompress_RemoveLinearKeys Interface
```

<a id="sym-1281797"></a>

## UAnimCompress_PerTrackCompression::FilterBeforeMainKeyRemoval

Source/Runtime/Engine/Classes/Animation/AnimCompress_PerTrackCompression.h, строка 154 · prototype

```
void * UAnimCompress_PerTrackCompression::FilterBeforeMainKeyRemoval(const FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313097)

<a id="sym-1281798"></a>

## UAnimCompress_RemoveEverySecondKey::DoReduction

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveEverySecondKey.h, строка 35 · prototype

```
bool UAnimCompress_RemoveEverySecondKey::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313104)

<a id="sym-1281799"></a>

## UAnimCompress_RemoveEverySecondKey::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveEverySecondKey.h, строка 36 · prototype

```
void UAnimCompress_RemoveEverySecondKey::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313105)

<a id="sym-1281800"></a>

## UAnimCompress_RemoveLinearKeys::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 81 · prototype

```
int64 UAnimCompress_RemoveLinearKeys::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313110)

<a id="sym-1281801"></a>

## UAnimCompress_RemoveLinearKeys::DoReduction

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 88 · prototype

```
bool UAnimCompress_RemoveLinearKeys::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313125)

<a id="sym-1281802"></a>

## UAnimCompress_RemoveLinearKeys::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 89 · prototype

```
void UAnimCompress_RemoveLinearKeys::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313126)

<a id="sym-1281803"></a>

## UAnimCompress_RemoveLinearKeys::FilterBeforeMainKeyRemoval

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 97 · prototype

```
void * UAnimCompress_RemoveLinearKeys::FilterBeforeMainKeyRemoval(const FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313116)

Комментарий исходника

```
Pre-filters the tracks before running the main key removal algorithm
```

<a id="sym-1281804"></a>

## UAnimCompress_RemoveLinearKeys::CompressUsingUnderlyingCompressor

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 106 · prototype

```
void UAnimCompress_RemoveLinearKeys::CompressUsingUnderlyingCompressor(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTranslationTrack> & TranslationData,const TArray<FRotationTrack> & RotationData,const TArray<FScaleTrack> & ScaleData,const bool bFinalPass)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313124)

Комментарий исходника

```
Compresses the tracks passed in using the underlying compressor for this key removal codec
```

<a id="sym-1281805"></a>

## UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformRange

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 117 · prototype

```
void UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformRange(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTransform> & RefPose,const TArray<FTranslationTrack> & PositionTracks,const TArray<FRotationTrack> & RotationTracks,const TArray<FScaleTrack> & ScaleTracks,int32 StartingBoneIndex,int32 EndingBoneIndex,bool UseRaw,TArray<FTransform> & OutputWorldBones)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313117)

Комментарий исходника

```
Updates the world bone transforms for a range of bone indices
```

<a id="sym-1281806"></a>

## UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformTable

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 134 · prototype

```
void UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformTable(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTransform> & RefPose,int32 BoneIndex,bool UseRaw,TArray<FTransform> & OutputWorldBones)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313115)

Комментарий исходника

```
To guide the key removal process, we need to maintain a table of world transforms
for the bones we are investigating. This helper function fills a row of the 
table for a specified bone.
```

<a id="sym-1281807"></a>

## UAnimCompress_RemoveLinearKeys::UpdateBoneAtomList

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 145 · prototype

```
void UAnimCompress_RemoveLinearKeys::UpdateBoneAtomList(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,int32 BoneIndex,int32 TrackIndex,int32 NumFrames,float TimePerFrame,TArray<FTransform> & BoneAtoms)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313118)

Комментарий исходника

```
Creates a list of the bone atom result for every frame of a given track
```

<a id="sym-1281808"></a>

## UAnimCompress_RemoveLinearKeys::ConvertFromRelativeSpace

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 161 · prototype

```
void UAnimCompress_RemoveLinearKeys::ConvertFromRelativeSpace(FCompressibleAnimData & CompressibleAnimData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313119)

Комментарий исходника

```
If the passed in animation sequence is additive, converts it to absolute (using the frame 0 pose) and returns true
(indicating it should be converted back to relative later with ConvertToRelativeSpace)

@param AnimSeq			The animation sequence being compressed
```

<a id="sym-1281809"></a>

## UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpaceBoth

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 172 · prototype

```
void UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpaceBoth(FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313120)

Комментарий исходника

```
Converts an absolute animation sequence and matching track data to a relative (additive) one.

@param AnimSeq			The animation sequence being compressed
@param TranslationData	Translation Tracks to convert to relative space
@param RotationData		Rotation Tracks to convert to relative space
@param ScaleData			Scale Tracks to convert to relative space
```

<a id="sym-1281810"></a>

## UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 180 · prototype

```
void UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace(FCompressibleAnimData & CompressibleAnimData) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313121)

Комментарий исходника

```
Converts an absolute animation sequence to a relative (additive) one.

@param AnimSeq			The animation sequence being compressed and converted
```

<a id="sym-1281811"></a>

## UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 191 · prototype

```
void UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace(const FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313122)

Комментарий исходника

```
Converts track data to relative (additive) space.

@param AnimSeq			The animation sequence being compressed
@param TranslationData	Translation Tracks to convert to relative space
@param RotationData		Rotation Tracks to convert to relative space
@param ScaleData			Scale Tracks to convert to relative space
```

<a id="sym-1281812"></a>

## UAnimCompress_RemoveLinearKeys::ProcessAnimationTracks

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveLinearKeys.h, строка 206 · prototype

```
void UAnimCompress_RemoveLinearKeys::ProcessAnimationTracks(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,TArray<FTranslationTrack> & PositionTracks,TArray<FRotationTrack> & RotationTracks,TArray<FScaleTrack> & ScaleTracks)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313123)

Комментарий исходника

```
Locates spans of keys within the position and rotation tracks provided which can be estimated
through linear interpolation of the surrounding keys. The remaining key values are bit packed into
the animation sequence provided

@param	AnimSeq		The animation sequence being compressed
@param	BoneData	BoneData array describing the hierarchy of the animated skeleton
@param	PositionTracks		Translation Tracks to compress and bit-pack into the Animation Sequence.
@param	RotationTracks		Rotation Tracks to compress and bit-pack into the Animation Sequence.
@param	ScaleTracks			Scale Tracks to compress and bit-pack into the Animation Sequence.	 
@return				None.
```

<a id="sym-1281813"></a>

## UAnimCompress_RemoveTrivialKeys::DoReduction

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveTrivialKeys.h, строка 34 · prototype

```
bool UAnimCompress_RemoveTrivialKeys::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313128)

<a id="sym-1281814"></a>

## UAnimCompress_RemoveTrivialKeys::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCompress_RemoveTrivialKeys.h, строка 35 · prototype

```
void UAnimCompress_RemoveTrivialKeys::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313129)

<a id="sym-1281815"></a>

## FAnimCurveCompressionResult::FAnimCurveCompressionResult

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 25 · function

```
FAnimCurveCompressionResult::FAnimCurveCompressionResult()
```

AST · строки 25–25

```
25 Инициализирует — : CompressedBytes(), Codec(nullptr)
25 Пустое тело функции.
```

<a id="sym-1281816"></a>

## UAnimCurveCompressionCodec::GetCodec

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 38 · function

```
UAnimCurveCompressionCodec * UAnimCurveCompressionCodec::GetCodec(const FString & Path)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 38–38

```
38 Возвращает this
```

<a id="sym-1281817"></a>

## UAnimCurveCompressionCodec::Serialize

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 42 · prototype

```
void UAnimCurveCompressionCodec::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313226)

<a id="sym-1281818"></a>

## UAnimCurveCompressionCodec::ValidateCompressedData

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 51 · function

```
bool UAnimCurveCompressionCodec::ValidateCompressedData(UObject * DataOwner,const FCompressedAnimSequence & AnimSeq) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1281819"></a>

## UAnimCurveCompressionCodec::IsCodecValid

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 55 · function

```
bool UAnimCurveCompressionCodec::IsCodecValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1281820"></a>

## UAnimCurveCompressionCodec::Compress

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 58 · prototype

```
bool UAnimCurveCompressionCodec::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

Явное объявление · строки 58–58

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281821"></a>

## UAnimCurveCompressionCodec::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 71 · prototype

```
int64 UAnimCurveCompressionCodec::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313227)

Комментарий исходника

```
Estimates the peak memory usage in bytes needed to compress the given data with this codec.
This is used to make informed scheduling decisions during asset cooking. Estimates that are too low may cause
out-of-memory conditions. Estimates that are too high can unnecessarily limit the number of concurrent cook
processes.

Values below zero indicate that no estimate has been given and high memory usage is hence assumed.

@param AnimSequence	The Animation Sequence to estimate the memory usage for.
@returns Estimated peak memory usage in bytes. Values < 0 indicate maximum memory usage.
```

<a id="sym-1281822"></a>

## UAnimCurveCompressionCodec::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 77 · prototype

```
void UAnimCurveCompressionCodec::PopulateDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313228)

Комментарий исходника

```
Called to generate a unique DDC key for this codec instance.
A suitable key should be generated from: the InstanceGuid, a codec version, and all relevant properties that drive the behavior.
```

<a id="sym-1281823"></a>

## UAnimCurveCompressionCodec::DecompressCurves

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 85 · prototype

```
void UAnimCurveCompressionCodec::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

Явное объявление · строки 85–85

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281824"></a>

## UAnimCurveCompressionCodec::DecompressCurve

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec.h, строка 92 · prototype

```
float UAnimCurveCompressionCodec::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName CurveName,float CurrentTime) const
```

Явное объявление · строки 92–92

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1281825"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::Compress

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_CompressedRichCurve.h, строка 36 · prototype

```
bool UAnimCurveCompressionCodec_CompressedRichCurve::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313230)

Комментарий исходника

```
UAnimCurveCompressionCodec overrides
```

<a id="sym-1281826"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_CompressedRichCurve.h, строка 37 · prototype

```
void UAnimCurveCompressionCodec_CompressedRichCurve::PopulateDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313231)

<a id="sym-1281827"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_CompressedRichCurve.h, строка 40 · prototype

```
void UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313232)

<a id="sym-1281828"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurve

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_CompressedRichCurve.h, строка 41 · prototype

```
float UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName CurveName,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313235)

<a id="sym-1281829"></a>

## FAnimCurveBufferAccess::FAnimCurveBufferAccess

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 26 · prototype

```
FAnimCurveBufferAccess::FAnimCurveBufferAccess(const UAnimSequenceBase * InSequence,FName InName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313236)

<a id="sym-1281830"></a>

## FAnimCurveBufferAccess::IsValid

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 28 · function

```
bool FAnimCurveBufferAccess::IsValid() const
```

AST · строки 28–31

```
30 Возвращает CompressedBuffer || RawCurve
```

<a id="sym-1281831"></a>

## FAnimCurveBufferAccess::GetNumSamples

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 33 · function

```
int32 FAnimCurveBufferAccess::GetNumSamples() const
```

AST · строки 33–33

```
33 Возвращает NumSamples
```

<a id="sym-1281832"></a>

## FAnimCurveBufferAccess::GetValue

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 35 · prototype

```
float FAnimCurveBufferAccess::GetValue(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313237)

<a id="sym-1281833"></a>

## FAnimCurveBufferAccess::GetTime

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 37 · prototype

```
float FAnimCurveBufferAccess::GetTime(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313238)

<a id="sym-1281834"></a>

## UAnimCurveCompressionCodec_UniformIndexable::Compress

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 49 · prototype

```
bool UAnimCurveCompressionCodec_UniformIndexable::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313240)

Комментарий исходника

```
UAnimCurveCompressionCodec overrides
```

<a id="sym-1281835"></a>

## UAnimCurveCompressionCodec_UniformIndexable::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 50 · prototype

```
int64 UAnimCurveCompressionCodec_UniformIndexable::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313241)

<a id="sym-1281836"></a>

## UAnimCurveCompressionCodec_UniformIndexable::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 51 · prototype

```
void UAnimCurveCompressionCodec_UniformIndexable::PopulateDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313242)

<a id="sym-1281837"></a>

## UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 54 · prototype

```
void UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313243)

<a id="sym-1281838"></a>

## UAnimCurveCompressionCodec_UniformIndexable::DecompressCurve

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 55 · prototype

```
float UAnimCurveCompressionCodec_UniformIndexable::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName CurveName,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313246)

<a id="sym-1281839"></a>

## UAnimCurveCompressionCodec_UniformIndexable::GetCurveBufferAndSamples

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformIndexable.h, строка 57 · prototype

```
bool UAnimCurveCompressionCodec_UniformIndexable::GetCurveBufferAndSamples(const FCompressedAnimSequence & AnimSeq,FName CurveName,const float * & OutCurveBuffer,int32 & OutSamples,float & OutSampleRate)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313247)

<a id="sym-1281840"></a>

## UAnimCurveCompressionCodec_UniformlySampled::Compress

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformlySampled.h, строка 32 · prototype

```
bool UAnimCurveCompressionCodec_UniformlySampled::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313249)

Комментарий исходника

```
UAnimCurveCompressionCodec overrides
```

<a id="sym-1281841"></a>

## UAnimCurveCompressionCodec_UniformlySampled::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformlySampled.h, строка 33 · prototype

```
int64 UAnimCurveCompressionCodec_UniformlySampled::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313250)

<a id="sym-1281842"></a>

## UAnimCurveCompressionCodec_UniformlySampled::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformlySampled.h, строка 34 · prototype

```
void UAnimCurveCompressionCodec_UniformlySampled::PopulateDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313251)

<a id="sym-1281843"></a>

## UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformlySampled.h, строка 37 · prototype

```
void UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313252)

<a id="sym-1281844"></a>

## UAnimCurveCompressionCodec_UniformlySampled::DecompressCurve

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionCodec_UniformlySampled.h, строка 38 · prototype

```
float UAnimCurveCompressionCodec_UniformlySampled::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName CurveName,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313255)

<a id="sym-1281845"></a>

## UAnimCurveCompressionSettings::GetCodec

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionSettings.h, строка 28 · prototype

```
UAnimCurveCompressionCodec * UAnimCurveCompressionSettings::GetCodec(const FString & Path)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313257)

Комментарий исходника

```
Allow us to convert DDC serialized path back into codec object
```

<a id="sym-1281846"></a>

## UAnimCurveCompressionSettings::GetPreloadDependencies

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionSettings.h, строка 32 · prototype

```
void UAnimCurveCompressionSettings::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313258)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1281847"></a>

## UAnimCurveCompressionSettings::AreSettingsValid

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionSettings.h, строка 35 · prototype

```
bool UAnimCurveCompressionSettings::AreSettingsValid() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313259)

Комментарий исходника

```
Returns whether or not we can use these settings to compress.
```

<a id="sym-1281848"></a>

## UAnimCurveCompressionSettings::Compress

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionSettings.h, строка 41 · prototype

```
bool UAnimCurveCompressionSettings::Compress(const FCompressibleAnimData & AnimSeq,FCompressedAnimSequence & OutCompressedData) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313260)

Комментарий исходника

```
Compresses the animation curves inside the supplied sequence data.
The resultant compressed data is applied to the OutCompressedData structure.
```

<a id="sym-1281849"></a>

## UAnimCurveCompressionSettings::PopulateDDCKey

Source/Runtime/Engine/Classes/Animation/AnimCurveCompressionSettings.h, строка 44 · prototype

```
void UAnimCurveCompressionSettings::PopulateDDCKey(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313261)

Комментарий исходника

```
Generates a DDC key that takes into account the current settings and selected codec.
```

<a id="sym-1281850"></a>

## UAnimDataModel::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 22 · prototype

```
void UAnimDataModel::PostLoad()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313340)

Комментарий исходника

```
Begin UObject overrides
```

<a id="sym-1281851"></a>

## UAnimDataModel::PostDuplicate

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 23 · prototype

```
void UAnimDataModel::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313342)

<a id="sym-1281852"></a>

## UAnimDataModel::IsEditorOnly

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 24 · function

```
bool UAnimDataModel::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1281853"></a>

## UAnimDataModel::GetPlayLength

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 28 · prototype

```
double UAnimDataModel::GetPlayLength() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313351)

Комментарий исходника

```
Begin IAnimationDataModel overrides
```

<a id="sym-1281854"></a>

## UAnimDataModel::GetNumberOfFrames

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 29 · prototype

```
int32 UAnimDataModel::GetNumberOfFrames() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313352)

<a id="sym-1281855"></a>

## UAnimDataModel::GetNumberOfKeys

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 30 · prototype

```
int32 UAnimDataModel::GetNumberOfKeys() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313353)

<a id="sym-1281856"></a>

## UAnimDataModel::GetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 31 · prototype

```
FFrameRate UAnimDataModel::GetFrameRate() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313354)

<a id="sym-1281857"></a>

## UAnimDataModel::GetBoneAnimationTracks

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 34 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FBoneAnimationTrack> & UAnimDataModel::GetBoneAnimationTracks() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313343)

<a id="sym-1281858"></a>

## UAnimDataModel::GetBoneTrackByIndex

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 35 · prototype

```
const FBoneAnimationTrack & UAnimDataModel::GetBoneTrackByIndex(int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313344)

<a id="sym-1281859"></a>

## UAnimDataModel::GetBoneTrackByName

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 36 · prototype

```
const FBoneAnimationTrack & UAnimDataModel::GetBoneTrackByName(FName TrackName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313345)

<a id="sym-1281860"></a>

## UAnimDataModel::GetBoneTrackIndex

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 37 · prototype

```
int32 UAnimDataModel::GetBoneTrackIndex(const FBoneAnimationTrack & Track) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313347)

<a id="sym-1281861"></a>

## UAnimDataModel::GetBoneTrackIndexByName

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 38 · prototype

```
int32 UAnimDataModel::GetBoneTrackIndexByName(FName TrackName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313349)

<a id="sym-1281862"></a>

## UAnimDataModel::IsValidBoneTrackIndex

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 39 · prototype

```
bool UAnimDataModel::IsValidBoneTrackIndex(int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313355)

<a id="sym-1281863"></a>

## UAnimDataModel::GetNumBoneTracks

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 42 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 UAnimDataModel::GetNumBoneTracks() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313356)

<a id="sym-1281864"></a>

## UAnimDataModel::GetBoneTrackNames

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 43 · prototype

```
void UAnimDataModel::GetBoneTrackNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313358)

<a id="sym-1281865"></a>

## UAnimDataModel::GetBoneTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 44 · prototype

```
FTransform UAnimDataModel::GetBoneTrackTransform(FName TrackName,const FFrameNumber & FrameNumber) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313360)

<a id="sym-1281866"></a>

## UAnimDataModel::GetBoneTrackTransforms

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 45 · prototype

```
void UAnimDataModel::GetBoneTrackTransforms(FName TrackName,const TArray<FFrameNumber> & FrameNumbers,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313362)

<a id="sym-1281867"></a>

## UAnimDataModel::GetBoneTrackTransforms

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 46 · prototype

```
void UAnimDataModel::GetBoneTrackTransforms(FName TrackName,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313364)

<a id="sym-1281868"></a>

## UAnimDataModel::GetBoneTracksTransform

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 47 · prototype

```
void UAnimDataModel::GetBoneTracksTransform(const TArray<FName> & TrackNames,const FFrameNumber & FrameNumber,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313366)

<a id="sym-1281869"></a>

## UAnimDataModel::EvaluateBoneTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 48 · prototype

```
FTransform UAnimDataModel::EvaluateBoneTrackTransform(FName TrackName,const FFrameTime & FrameTime,const EAnimInterpolationType & Interpolation) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313367)

<a id="sym-1281870"></a>

## UAnimDataModel::IsValidBoneTrackName

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 49 · prototype

```
bool UAnimDataModel::IsValidBoneTrackName(const FName & TrackName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313368)

<a id="sym-1281871"></a>

## UAnimDataModel::FindCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 50 · prototype

```
const FAnimCurveBase * UAnimDataModel::FindCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313395)

<a id="sym-1281872"></a>

## UAnimDataModel::FindFloatCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 51 · prototype

```
const FFloatCurve * UAnimDataModel::FindFloatCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313378)

<a id="sym-1281873"></a>

## UAnimDataModel::FindTransformCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 52 · prototype

```
const FTransformCurve * UAnimDataModel::FindTransformCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313379)

<a id="sym-1281874"></a>

## UAnimDataModel::FindRichCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 53 · prototype

```
const FRichCurve * UAnimDataModel::FindRichCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313380)

<a id="sym-1281875"></a>

## UAnimDataModel::GetCurveData

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 54 · prototype

```
const FAnimationCurveData & UAnimDataModel::GetCurveData() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313370)

<a id="sym-1281876"></a>

## UAnimDataModel::GetNumberOfTransformCurves

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 55 · prototype

```
int32 UAnimDataModel::GetNumberOfTransformCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313374)

<a id="sym-1281877"></a>

## UAnimDataModel::GetNumberOfFloatCurves

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 56 · prototype

```
int32 UAnimDataModel::GetNumberOfFloatCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313375)

<a id="sym-1281878"></a>

## UAnimDataModel::GetFloatCurves

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 57 · prototype

```
const TArray<struct FFloatCurve> & UAnimDataModel::GetFloatCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313376)

<a id="sym-1281879"></a>

## UAnimDataModel::GetTransformCurves

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 58 · prototype

```
const TArray<struct FTransformCurve> & UAnimDataModel::GetTransformCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313377)

<a id="sym-1281880"></a>

## UAnimDataModel::GetCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 59 · prototype

```
const FAnimCurveBase & UAnimDataModel::GetCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313381)

<a id="sym-1281881"></a>

## UAnimDataModel::GetFloatCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 60 · prototype

```
const FFloatCurve & UAnimDataModel::GetFloatCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313382)

<a id="sym-1281882"></a>

## UAnimDataModel::GetTransformCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 61 · prototype

```
const FTransformCurve & UAnimDataModel::GetTransformCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313383)

<a id="sym-1281883"></a>

## UAnimDataModel::GetRichCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 62 · prototype

```
const FRichCurve & UAnimDataModel::GetRichCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313384)

<a id="sym-1281884"></a>

## UAnimDataModel::GetAttributes

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 63 · prototype

```
TArrayView<const FAnimatedBoneAttribute> UAnimDataModel::GetAttributes() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313385)

<a id="sym-1281885"></a>

## UAnimDataModel::GetNumberOfAttributes

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 64 · prototype

```
int32 UAnimDataModel::GetNumberOfAttributes() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313386)

<a id="sym-1281886"></a>

## UAnimDataModel::GetNumberOfAttributesForBoneIndex

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 65 · prototype

```
int32 UAnimDataModel::GetNumberOfAttributesForBoneIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313387)

<a id="sym-1281887"></a>

## UAnimDataModel::GetAttributesForBone

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 66 · prototype

```
void UAnimDataModel::GetAttributesForBone(const FName & BoneName,TArray<const FAnimatedBoneAttribute * > & OutBoneAttributes) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313389)

<a id="sym-1281888"></a>

## UAnimDataModel::GetAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 67 · prototype

```
const FAnimatedBoneAttribute & UAnimDataModel::GetAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313392)

<a id="sym-1281889"></a>

## UAnimDataModel::FindAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 68 · prototype

```
const FAnimatedBoneAttribute * UAnimDataModel::FindAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313393)

<a id="sym-1281890"></a>

## UAnimDataModel::GetAnimationSequence

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 69 · prototype

```
UAnimSequence * UAnimDataModel::GetAnimationSequence() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313357)

<a id="sym-1281891"></a>

## UAnimDataModel::GetModifiedEvent

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 70 · function

```
FAnimDataModelModifiedEvent & UAnimDataModel::GetModifiedEvent()
```

Границы Ctags · строки 70–70

```
70 Возвращает ModifiedEvent
```

<a id="sym-1281892"></a>

## UAnimDataModel::GenerateGuid

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 71 · prototype

```
FGuid UAnimDataModel::GenerateGuid(const FGuidGenerationSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313397)

<a id="sym-1281893"></a>

## UAnimDataModel::GenerateDebugStateString

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 73 · prototype

```
FString UAnimDataModel::GenerateDebugStateString() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313398)

<a id="sym-1281894"></a>

## UAnimDataModel::Evaluate

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 74 · prototype

```
void UAnimDataModel::Evaluate(FAnimationPoseData & InOutPoseData,const UE::Anim::DataModel::FEvaluationContext & EvaluationContext) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313402)

<a id="sym-1281895"></a>

## UAnimDataModel::GetController

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 76 · prototype

```
TScriptInterface<IAnimationDataController> UAnimDataModel::GetController()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313399)

<a id="sym-1281896"></a>

## UAnimDataModel::HasBeenPopulated

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 77 · function

```
bool UAnimDataModel::HasBeenPopulated() const
```

AST · строки 77–77

```
77 Возвращает bPopulated
```

<a id="sym-1281897"></a>

## UAnimDataModel::IterateBoneKeys

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 78 · prototype

```
void UAnimDataModel::IterateBoneKeys(const FName & BoneName,TFunction<bool (const FVector3f & Pos,const FQuat4f &,const FVector3f,const FFrameNumber &)> IterationFunction) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313371)

<a id="sym-1281898"></a>

## UAnimDataModel::GetNotifier

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 80 · prototype

```
IAnimationDataModel::FModelNotifier & UAnimDataModel::GetNotifier()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313373)

<a id="sym-1281899"></a>

## UAnimDataModel::GetModifiedDynamicEvent

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 81 · function

```
FAnimDataModelModifiedDynamicEvent & UAnimDataModel::GetModifiedDynamicEvent()
```

Границы Ctags · строки 81–81

```
81 Возвращает ModifiedEventDynamic
```

<a id="sym-1281900"></a>

## UAnimDataModel::OnNotify

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 82 · function

```
void UAnimDataModel::OnNotify(const EAnimDataModelNotifyType & NotifyType,const FAnimDataModelNotifPayload & Payload)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1281901"></a>

## UAnimDataModel::LockEvaluationAndModification

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 83 · function

```
void UAnimDataModel::LockEvaluationAndModification() const
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1281902"></a>

## UAnimDataModel::TryLockEvaluationAndModification

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 84 · function

```
bool UAnimDataModel::TryLockEvaluationAndModification() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1281903"></a>

## UAnimDataModel::UnlockEvaluationAndModification

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 85 · function

```
void UAnimDataModel::UnlockEvaluationAndModification() const
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1281904"></a>

## UAnimDataModel::GetPopulationFlag

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 86 · function

```
bool & UAnimDataModel::GetPopulationFlag()
```

Границы Ctags · строки 86–89

```
88 Возвращает bPopulated
```

<a id="sym-1281905"></a>

## UAnimDataModel::FindMutableBoneTrackByName

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 94 · prototype

```
FBoneAnimationTrack * UAnimDataModel::FindMutableBoneTrackByName(FName Name)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313405)

Комментарий исходника

```
Helper functionality used by UAnimDataController to retrieve mutable data
```

<a id="sym-1281906"></a>

## UAnimDataModel::GetMutableBoneTrackByName

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 95 · prototype

```
FBoneAnimationTrack & UAnimDataModel::GetMutableBoneTrackByName(FName Name)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313407)

<a id="sym-1281907"></a>

## UAnimDataModel::FindMutableTransformCurveById

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 96 · prototype

```
FTransformCurve * UAnimDataModel::FindMutableTransformCurveById(const FAnimationCurveIdentifier & CurveIdentifier)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313409)

<a id="sym-1281908"></a>

## UAnimDataModel::FindMutableFloatCurveById

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 97 · prototype

```
FFloatCurve * UAnimDataModel::FindMutableFloatCurveById(const FAnimationCurveIdentifier & CurveIdentifier)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313410)

<a id="sym-1281909"></a>

## UAnimDataModel::FindMutableCurveById

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 98 · prototype

```
FAnimCurveBase * UAnimDataModel::FindMutableCurveById(const FAnimationCurveIdentifier & CurveIdentifier)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313411)

<a id="sym-1281910"></a>

## UAnimDataModel::GetMutableRichCurve

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 99 · prototype

```
FRichCurve * UAnimDataModel::GetMutableRichCurve(const FAnimationCurveIdentifier & CurveIdentifier)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313403)

<a id="sym-1281911"></a>

## UAnimDataModel::GetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 101 · prototype

```
USkeleton * UAnimDataModel::GetSkeleton() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313404)

<a id="sym-1281912"></a>

## UAnimDataModel::GenerateStateHash

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModel.h, строка 103 · prototype

```
void UAnimDataModel::GenerateStateHash(HasherType & Hasher,const FGuidGenerationSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313396)

<a id="sym-1281913"></a>

## UE::Anim::FAnimDataModelNotifyCollector::FAnimDataModelNotifyCollector

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 20 · function

```
UE::Anim::FAnimDataModelNotifyCollector::FAnimDataModelNotifyCollector()
```

AST · строки 20–20

```
20 Инициализирует — : BracketDepth(0), bDataModified(false)
20 Пустое тело функции.
```

<a id="sym-1281914"></a>

## UE::Anim::FAnimDataModelNotifyCollector::Handle

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 23 · function

```
void UE::Anim::FAnimDataModelNotifyCollector::Handle(EAnimDataModelNotifyType NotifyType)
```

AST · строки 23–41

```
25 Если (BracketDepth == 0)
27   Вызывает Reset()
28   Записывает в bDataModified значение false
31 Вызывает NotifyTypes.Add(NotifyType)
33 Если (NotifyType == EAnimDataModelNotifyType::BracketOpened)
35   Операция — ++BracketDepth
37 Иначе
37   Если (NotifyType == EAnimDataModelNotifyType::BracketClosed)
39     Операция — --BracketDepth
```

<a id="sym-1281915"></a>

## UE::Anim::FAnimDataModelNotifyCollector::Contains

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 44 · function

```
bool UE::Anim::FAnimDataModelNotifyCollector::Contains(EAnimDataModelNotifyType NotifyType) const
```

AST · строки 44–47

```
46 Возвращает NotifyTypes.Find(NotifyType) != nullptr
```

<a id="sym-1281916"></a>

## UE::Anim::FAnimDataModelNotifyCollector::Contains

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 50 · function

```
bool UE::Anim::FAnimDataModelNotifyCollector::Contains(const TArray<EAnimDataModelNotifyType> & TestNotifyTypes) const
```

AST · строки 50–61

```
52 Перебор — for (EAnimDataModelNotifyType Notify : TestNotifyTypes)
54   Если (NotifyTypes.Find(Notify) != nullptr)
56     Возвращает true
60 Возвращает false
```

<a id="sym-1281917"></a>

## UE::Anim::FAnimDataModelNotifyCollector::IsWithinBracket

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 64 · function

```
bool UE::Anim::FAnimDataModelNotifyCollector::IsWithinBracket() const
```

Результат определяет оператор > для левого операнда BracketDepth и правого операнда 0.

AST · строки 64–64

```
64 Возвращает BracketDepth > 0
```

<a id="sym-1281918"></a>

## UE::Anim::FAnimDataModelNotifyCollector::IsNotWithinBracket

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 67 · function

```
bool UE::Anim::FAnimDataModelNotifyCollector::IsNotWithinBracket() const
```

Результат определяет оператор == для левого операнда BracketDepth и правого операнда 0.

AST · строки 67–67

```
67 Возвращает BracketDepth == 0
```

<a id="sym-1281919"></a>

## UE::Anim::FAnimDataModelNotifyCollector::MarkDataModified

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 69 · function

```
void UE::Anim::FAnimDataModelNotifyCollector::MarkDataModified()
```

Выполняет присваивание bDataModified из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bDataModified значение true
```

<a id="sym-1281920"></a>

## UE::Anim::FAnimDataModelNotifyCollector::WasDataModified

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 70 · function

```
bool UE::Anim::FAnimDataModelNotifyCollector::WasDataModified()
```

AST · строки 70–70

```
70 Возвращает bDataModified
```

<a id="sym-1281921"></a>

## UE::Anim::FAnimDataModelNotifyCollector::Reset

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataModelNotifyCollector.h, строка 72 · function

```
void UE::Anim::FAnimDataModelNotifyCollector::Reset()
```

Передаёт управление NotifyTypes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает NotifyTypes.Empty()
```

<a id="sym-1281922"></a>

## FAnimationTrackAddedPayload::FAnimationTrackAddedPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 123 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimationTrackAddedPayload::FAnimationTrackAddedPayload()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281923"></a>

## FAnimationTrackAddedPayload::FAnimationTrackAddedPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 124 · prototype

```
FAnimationTrackAddedPayload::FAnimationTrackAddedPayload(const FAnimationTrackAddedPayload &)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281924"></a>

## FAnimationTrackAddedPayload::FAnimationTrackAddedPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 125 · prototype

```
FAnimationTrackAddedPayload::FAnimationTrackAddedPayload(FAnimationTrackAddedPayload &&)
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281925"></a>

## FAnimationTrackAddedPayload::operator =

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 126 · prototype

```
FAnimationTrackAddedPayload & FAnimationTrackAddedPayload::operator =(const FAnimationTrackAddedPayload &)
```

Явное объявление · строки 126–126

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281926"></a>

## FAnimationTrackAddedPayload::operator =

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 127 · prototype

```
FAnimationTrackAddedPayload & FAnimationTrackAddedPayload::operator =(FAnimationTrackAddedPayload &&)
```

Явное объявление · строки 127–127

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281927"></a>

## FSequenceLengthChangedPayload::FSequenceLengthChangedPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 142 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSequenceLengthChangedPayload::FSequenceLengthChangedPayload()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281928"></a>

## FSequenceLengthChangedPayload::FSequenceLengthChangedPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 143 · prototype

```
FSequenceLengthChangedPayload::FSequenceLengthChangedPayload(const FSequenceLengthChangedPayload &)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281929"></a>

## FSequenceLengthChangedPayload::FSequenceLengthChangedPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 144 · prototype

```
FSequenceLengthChangedPayload::FSequenceLengthChangedPayload(FSequenceLengthChangedPayload &&)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281930"></a>

## FSequenceLengthChangedPayload::operator =

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 145 · prototype

```
FSequenceLengthChangedPayload & FSequenceLengthChangedPayload::operator =(const FSequenceLengthChangedPayload &)
```

Явное объявление · строки 145–145

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281931"></a>

## FSequenceLengthChangedPayload::operator =

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 146 · prototype

```
FSequenceLengthChangedPayload & FSequenceLengthChangedPayload::operator =(FSequenceLengthChangedPayload &&)
```

Явное объявление · строки 146–146

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281932"></a>

## FAnimDataModelNotifPayload::FAnimDataModelNotifPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 254 · function

```
FAnimDataModelNotifPayload::FAnimDataModelNotifPayload()
```

AST · строки 254–254

```
254 Инициализирует — : Data(nullptr), Struct(nullptr)
254 Пустое тело функции.
```

<a id="sym-1281933"></a>

## FAnimDataModelNotifPayload::FAnimDataModelNotifPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 255 · function

```
FAnimDataModelNotifPayload::FAnimDataModelNotifPayload(const int8 * InData,UScriptStruct * InStruct)
```

AST · строки 255–255

```
255 Инициализирует — : Data(InData), Struct(InStruct)
255 Пустое тело функции.
```

<a id="sym-1281934"></a>

## FAnimDataModelNotifPayload::GetPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 259 · function

```
const PayloadType & FAnimDataModelNotifPayload::GetPayload() const
```

Границы Ctags · строки 259–264

```
261 Объявляет — const UScriptStruct* ScriptStruct = PayloadType::StaticStruct();
262 Вызывает ensure(ScriptStruct == Struct || Struct->IsChildOf(ScriptStruct))
263 Возвращает *((const PayloadType*)Data)
```

<a id="sym-1281935"></a>

## FAnimDataModelNotifPayload::GetData

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 266 · function

```
const int8 * FAnimDataModelNotifPayload::GetData() const
```

AST · строки 266–266

```
266 Возвращает Data
```

<a id="sym-1281936"></a>

## FAnimDataModelNotifPayload::GetStruct

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 267 · function

```
UScriptStruct * FAnimDataModelNotifPayload::GetStruct() const
```

AST · строки 267–267

```
267 Возвращает Struct
```

<a id="sym-1281937"></a>

## UAnimationDataModelNotifiesExtensions::CopyPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 283 · function

```
void UAnimationDataModelNotifiesExtensions::CopyPayload(const FAnimDataModelNotifPayload & Payload,UScriptStruct * ExpectedStruct,FEmptyPayload & OutPayload)
```

AST · строки 283–289

```
285 Если (Payload.GetStruct() == ExpectedStruct)
287   Вызывает ExpectedStruct->CopyScriptStruct(&OutPayload, Payload.GetData())
```

<a id="sym-1281938"></a>

## UAnimationDataModelNotifiesExtensions::GetPayload

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 292 · function

```
const FEmptyPayload & UAnimationDataModelNotifiesExtensions::GetPayload(const FAnimDataModelNotifPayload & Payload)
```

Границы Ctags · строки 292–295

```
294 Возвращает *((const FEmptyPayload*)Payload.GetData())
```

<a id="sym-1281939"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 299 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FAnimDataModelModifiedEvent,const EAnimDataModelNotifyType &,IAnimationDataModel *,const FAnimDataModelNotifPayload &)
```

Явное объявление · строки 299–299

```
Объявляет многоадресный делегат. Аргументы объявления — (FAnimDataModelModifiedEvent,const EAnimDataModelNotifyType &,IAnimationDataModel *,const FAnimDataModelNotifPayload &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1281940"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Animation/AnimData/AnimDataNotifications.h, строка 300 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FAnimDataModelModifiedDynamicEvent,EAnimDataModelNotifyType,NotifType,TScriptInterface<IAnimationDataModel>,Model,const FAnimDataModelNotifPayload &,Payload)
```

Явное объявление · строки 300–300

```
Объявляет многоадресный делегат. Аргументы объявления — (FAnimDataModelModifiedDynamicEvent,EAnimDataModelNotifyType,NotifType,TScriptInterface<IAnimationDataModel>,Model,const FAnimDataModelNotifPayload &,Payload). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1281941"></a>

## FAnimationAttributeIdentifier::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 18 · prototype

```
FAnimationAttributeIdentifier::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281942"></a>

## FAnimationAttributeIdentifier::FAnimationAttributeIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 20 · function

```
FAnimationAttributeIdentifier::FAnimationAttributeIdentifier()
```

AST · строки 20–20

```
20 Инициализирует — : Name(NAME_None), BoneName(NAME_None), BoneIndex(INDEX_NONE), ScriptStruct(nullptr), ScriptStructPath(nullptr)
20 Пустое тело функции.
```

<a id="sym-1281943"></a>

## FAnimationAttributeIdentifier::FAnimationAttributeIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 22 · function

```
FAnimationAttributeIdentifier::FAnimationAttributeIdentifier(const FName & InName,const int32 InBoneIndex,const FName InBoneName,UScriptStruct * InStruct)
```

AST · строки 22–22

```
22 Инициализирует — : Name(InName), BoneName(InBoneName), BoneIndex(InBoneIndex), ScriptStruct(InStruct), ScriptStructPath(InStruct)
22 Пустое тело функции.
```

<a id="sym-1281944"></a>

## FAnimationAttributeIdentifier::FAnimationAttributeIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 24 · function

```
FAnimationAttributeIdentifier::FAnimationAttributeIdentifier(const FName & InName,const int32 InBoneIndex,const FName InBoneName,const FSoftObjectPath InStructPath)
```

AST · строки 24–32

```
25 Инициализирует — : Name(InName) , BoneName(InBoneName) , BoneIndex(InBoneIndex) , ScriptStruct(nullptr) , ScriptStructPath(InStructPath)
31 Записывает в ScriptStruct значение Cast<UScriptStruct>(ScriptStructPath.ResolveObject())
```

<a id="sym-1281945"></a>

## FAnimationAttributeIdentifier::GetName

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 34 · function

```
const FName & FAnimationAttributeIdentifier::GetName() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Name
```

<a id="sym-1281946"></a>

## FAnimationAttributeIdentifier::GetBoneName

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 35 · function

```
const FName & FAnimationAttributeIdentifier::GetBoneName() const
```

Границы Ctags · строки 35–35

```
35 Возвращает BoneName
```

<a id="sym-1281947"></a>

## FAnimationAttributeIdentifier::GetBoneIndex

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 36 · function

```
int32 FAnimationAttributeIdentifier::GetBoneIndex() const
```

AST · строки 36–36

```
36 Возвращает BoneIndex
```

<a id="sym-1281948"></a>

## FAnimationAttributeIdentifier::GetType

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 37 · function

```
UScriptStruct * FAnimationAttributeIdentifier::GetType() const
```

AST · строки 37–37

```
37 Возвращает ScriptStruct
```

<a id="sym-1281949"></a>

## FAnimationAttributeIdentifier::GetScriptStructPath

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 38 · function

```
FSoftObjectPath FAnimationAttributeIdentifier::GetScriptStructPath() const
```

AST · строки 38–38

```
38 Возвращает ScriptStructPath
```

<a id="sym-1281950"></a>

## FAnimationAttributeIdentifier::IsValid

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 40 · function

```
bool FAnimationAttributeIdentifier::IsValid() const
```

AST · строки 40–43

```
42 Возвращает Name != NAME_None && BoneName != NAME_None && BoneIndex != INDEX_NONE && ScriptStruct != nullptr
```

<a id="sym-1281951"></a>

## FAnimationAttributeIdentifier::operator ==

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 45 · function

```
bool FAnimationAttributeIdentifier::operator ==(const FAnimationAttributeIdentifier & Other) const
```

AST · строки 45–50

```
47 Возвращает (Name == Other.Name && BoneIndex == Other.BoneIndex && BoneName == Other.BoneName && ScriptStruct == Other.ScriptStruct)
```

<a id="sym-1281952"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 52 · function

```
uint32 GetTypeHash(const FAnimationAttributeIdentifier & Id)
```

AST · строки 52–55

```
54 Возвращает HashCombine(GetTypeHash(Id.BoneIndex), GetTypeHash(Id.Name))
```

<a id="sym-1281953"></a>

## FAnimationAttributeIdentifier::Serialize

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 57 · function

```
bool FAnimationAttributeIdentifier::Serialize(FArchive & Ar)
```

AST · строки 57–71

```
59 Операция — Ar << Name
60 Операция — Ar << BoneName
61 Операция — Ar << BoneIndex
62 Операция — Ar << ScriptStructPath
64 Если (Ar.IsLoading())
66   Записывает в ScriptStruct значение Cast<UScriptStruct>(ScriptStructPath.ResolveObject())
67   Вызывает ensure(ScriptStruct != nullptr)
70 Возвращает true
```

<a id="sym-1281954"></a>

## FAnimationAttributeIdentifier::ToString

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 73 · function

```
FString FAnimationAttributeIdentifier::ToString() const
```

AST · строки 73–76

```
75 Возвращает FString::Printf(TEXT("Name: %s Type: %s BoneName: %s BoneIndex :%i"), *Name.ToString(), *ScriptStructPath.ToString(), *BoneName.ToString(), BoneIndex)
```

<a id="sym-1281955"></a>

## UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 135 · prototype

```
FAnimationAttributeIdentifier UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier(UAnimationAsset * AnimationAsset,const FName AttributeName,const FName BoneName,UScriptStruct * AttributeType,bool bValidateExistsOnAsset=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315714)

Комментарий исходника

```
Constructs a valid FAnimationAttributeIdentifier instance. Ensuring that the underlying BoneName exists on the Skeleton for the provided AnimationAsset.

@param	AnimationAsset			Animation asset to retrieve Skeleton from
@param	AttributeName			Name of the attribute 
@param	BoneName				Name of the bone this attribute should be attributed to
@param	AttributeType			Type of the underlying data (to-be) stored by this attribute
@param	bValidateExistsOnAsset	Whether or not the attribute should exist on the AnimationAsset. False by default.

@return	Valid FAnimationCurveIdentifier if the operation was successful
```

<a id="sym-1281956"></a>

## UAnimationAttributeIdentifierExtensions::IsValid

Source/Runtime/Engine/Classes/Animation/AnimData/AttributeIdentifier.h, строка 142 · function

```
bool UAnimationAttributeIdentifierExtensions::IsValid(FAnimationAttributeIdentifier & Identifier)
```

Возвращает результат Identifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Identifier.IsValid()
```

<a id="sym-1281957"></a>

## FBranchFilter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimData/BoneMaskFilter.h, строка 18 · prototype

```
FBranchFilter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281958"></a>

## FInputBlendPose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimData/BoneMaskFilter.h, строка 32 · prototype

```
FInputBlendPose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1281959"></a>

## FAnimationCurveIdentifier::FAnimationCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 42 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimationCurveIdentifier::FAnimationCurveIdentifier()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281960"></a>

## FAnimationCurveIdentifier::~FAnimationCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 43 · prototype

```
FAnimationCurveIdentifier::~FAnimationCurveIdentifier()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281961"></a>

## FAnimationCurveIdentifier::FAnimationCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 44 · prototype

```
FAnimationCurveIdentifier::FAnimationCurveIdentifier(const FAnimationCurveIdentifier &)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281962"></a>

## FAnimationCurveIdentifier::FAnimationCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 45 · prototype

```
FAnimationCurveIdentifier::FAnimationCurveIdentifier(FAnimationCurveIdentifier &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1281963"></a>

## FAnimationCurveIdentifier::operator =

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 46 · prototype

```
FAnimationCurveIdentifier & FAnimationCurveIdentifier::operator =(const FAnimationCurveIdentifier &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281964"></a>

## FAnimationCurveIdentifier::operator =

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 47 · prototype

```
FAnimationCurveIdentifier & FAnimationCurveIdentifier::operator =(FAnimationCurveIdentifier &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1281965"></a>

## FAnimationCurveIdentifier::FAnimationCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 49 · function

```
FAnimationCurveIdentifier::FAnimationCurveIdentifier(const FName & InName,ERawCurveTrackTypes InCurveType)
```

AST · строки 49–53

```
50 Инициализирует — : CurveName(InName) , CurveType(InCurveType)
52 Пустое тело функции.
```

<a id="sym-1281966"></a>

## FAnimationCurveIdentifier::operator ==

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 56 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FAnimationCurveIdentifier::operator ==(const FAnimationCurveIdentifier & Other) const
```

AST · строки 56–60

```
58 Возвращает (CurveName == Other.CurveName && CurveType == Other.CurveType && Channel == Other.Channel && Axis == Other.Axis)
```

<a id="sym-1281967"></a>

## FAnimationCurveIdentifier::operator !=

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 62 · function

```
bool FAnimationCurveIdentifier::operator !=(const FAnimationCurveIdentifier & Other) const
```

AST · строки 62–65

```
64 Возвращает !(*this == Other)
```

<a id="sym-1281968"></a>

## FAnimationCurveIdentifier::IsValid

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 67 · function

```
bool FAnimationCurveIdentifier::IsValid() const
```

AST · строки 67–70

```
69 Возвращает CurveName != NAME_None && CurveType != ERawCurveTrackTypes::RCT_MAX
```

<a id="sym-1281969"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 72 · function

```
uint32 GetTypeHash(const FAnimationCurveIdentifier & CurveId)
```

AST · строки 72–75

```
74 Возвращает HashCombine(HashCombine(HashCombine((uint32)CurveId.Channel, (uint32)CurveId.Axis), (uint32)CurveId.CurveType), GetTypeHash(CurveId.CurveName))
```

<a id="sym-1281970"></a>

## FAnimationCurveIdentifier::PostSerialize

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 77 · prototype

```
void FAnimationCurveIdentifier::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316048)

<a id="sym-1281971"></a>

## UAnimationCurveIdentifierExtensions::IsValid

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 120 · function

```
bool UAnimationCurveIdentifierExtensions::IsValid(FAnimationCurveIdentifier & Identifier)
```

Возвращает результат Identifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Identifier.IsValid()
```

<a id="sym-1281972"></a>

## UAnimationCurveIdentifierExtensions::GetName

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 129 · function

```
FName UAnimationCurveIdentifierExtensions::GetName(FAnimationCurveIdentifier & Identifier)
```

AST · строки 129–132

```
131 Возвращает Identifier.CurveName
```

<a id="sym-1281973"></a>

## UAnimationCurveIdentifierExtensions::GetType

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 138 · function

```
ERawCurveTrackTypes UAnimationCurveIdentifierExtensions::GetType(FAnimationCurveIdentifier & Identifier)
```

AST · строки 138–141

```
140 Возвращает Identifier.CurveType
```

<a id="sym-1281974"></a>

## UAnimationCurveIdentifierExtensions::SetCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 152 · prototype

```
void UAnimationCurveIdentifierExtensions::SetCurveIdentifier(FAnimationCurveIdentifier & InOutIdentifier,FName Name,ERawCurveTrackTypes CurveType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316049)

Комментарий исходника

```
Constructs a valid FAnimationCurveIdentifier instance.

@param	InOutIdentifier		The identifier to set up
@param	Name				Name of the curve to find or add
@param	CurveType			Type of the curve to find or add
```

<a id="sym-1281975"></a>

## UAnimationCurveIdentifierExtensions::GetCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 155 · prototype

```
FAnimationCurveIdentifier UAnimationCurveIdentifierExtensions::GetCurveIdentifier(USkeleton * InSkeleton,FName Name,ERawCurveTrackTypes CurveType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316050)

<a id="sym-1281976"></a>

## UAnimationCurveIdentifierExtensions::FindCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 167 · prototype

```
FAnimationCurveIdentifier UAnimationCurveIdentifierExtensions::FindCurveIdentifier(const USkeleton * InSkeleton,FName Name,ERawCurveTrackTypes CurveType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316051)

Комментарий исходника

```
Tries to construct a valid FAnimationCurveIdentifier instance. It tries to find the underlying SmartName on the provided Skeleton for the provided curve type.

@param	InSkeleton			Skeleton on which to look for the curve name
@param	Name				Name of the curve to find
@param	CurveType			Type of the curve to find

@return	Valid FAnimationCurveIdentifier if the name exists on the skeleton and the operation was successful, invalid otherwise
```

<a id="sym-1281977"></a>

## UAnimationCurveIdentifierExtensions::GetCurveIdentifiers

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 178 · prototype

```
TArray<FAnimationCurveIdentifier> UAnimationCurveIdentifierExtensions::GetCurveIdentifiers(USkeleton * InSkeleton,ERawCurveTrackTypes CurveType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316052)

Комментарий исходника

```
Retrieves all curve identifiers for a specific curve types from the provided Skeleton

@param	InSkeleton			Skeleton from which to retrieve the curve identifiers
@param	CurveType			Type of the curve identifers to retrieve

@return	Array of FAnimationCurveIdentifier instances each representing a unique curve if the operation was successful, empyty array otherwise
```

<a id="sym-1281978"></a>

## UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier

Source/Runtime/Engine/Classes/Animation/AnimData/CurveIdentifier.h, строка 190 · prototype

```
bool UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier(FAnimationCurveIdentifier & InOutIdentifier,ETransformCurveChannel Channel,EVectorCurveChannel Axis)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316053)

Комментарий исходника

```
Converts a valid FAnimationCurveIdentifier instance with RCT_Transform curve type to target a child curve.

@param	InOutIdentifier		[out] Identifier to be converted
@param	Channel				Channel to target
@param	Axis				Axis within channel to target

@return	Valid FAnimationCurveIdentifier if the operation was successful
```

<a id="sym-1281979"></a>

## IAnimationDataController::FScopedBracket::FScopedBracket

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 54 · function

```
IAnimationDataController::FScopedBracket::FScopedBracket(IAnimationDataController * InController,const FText & InDescription,bool bInShouldTransact=true)
```

AST · строки 54–58

```
55 Инициализирует — : Controller(*InController), bShouldTransact(bInShouldTransact)
57 Вызывает Controller.OpenBracket(InDescription, bShouldTransact)
```

<a id="sym-1281980"></a>

## IAnimationDataController::FScopedBracket::FScopedBracket

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 60 · function

```
IAnimationDataController::FScopedBracket::FScopedBracket(IAnimationDataController & InController,const FText & InDescription,bool bInShouldTransact=true)
```

AST · строки 60–64

```
61 Инициализирует — : Controller(InController), bShouldTransact(bInShouldTransact)
63 Вызывает Controller.OpenBracket(InDescription, bShouldTransact)
```

<a id="sym-1281981"></a>

## IAnimationDataController::FScopedBracket::FScopedBracket

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 66 · function

```
IAnimationDataController::FScopedBracket::FScopedBracket(const TScriptInterface<IAnimationDataController> & InController,const FText & InDescription,bool bInShouldTransact=true)
```

AST · строки 66–70

```
67 Инициализирует — : Controller(*InController), bShouldTransact(bInShouldTransact)
69 Вызывает Controller.OpenBracket(InDescription, bShouldTransact)
```

<a id="sym-1281982"></a>

## IAnimationDataController::FScopedBracket::~FScopedBracket

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 72 · function

```
IAnimationDataController::FScopedBracket::~FScopedBracket()
```

Передаёт управление Controller.CloseBracket с аргументами bShouldTransact. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Controller.CloseBracket(bShouldTransact)
```

<a id="sym-1281983"></a>

## IAnimationDataController::SetModel

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 88 · prototype

```
void IAnimationDataController::SetModel(TScriptInterface<IAnimationDataModel> InModel)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281984"></a>

## IAnimationDataController::GetModelInterface

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 94 · prototype

```
TScriptInterface<IAnimationDataModel> IAnimationDataController::GetModelInterface() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281985"></a>

## IAnimationDataController::GetModel

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 99 · prototype

```
const IAnimationDataModel * const IAnimationDataController::GetModel() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281986"></a>

## IAnimationDataController::OpenBracket

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 109 · prototype

```
void IAnimationDataController::OpenBracket(const FText & InTitle,bool bShouldTransact=true)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281987"></a>

## IAnimationDataController::CloseBracket

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 117 · prototype

```
void IAnimationDataController::CloseBracket(bool bShouldTransact=true)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281988"></a>

## IAnimationDataController::SetNumberOfFrames

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 127 · prototype

```
void IAnimationDataController::SetNumberOfFrames(FFrameNumber NewLengthInFrames,bool bShouldTransact=true)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281989"></a>

## IAnimationDataController::SetPlayLength

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 131 · prototype

```
void IAnimationDataController::SetPlayLength(float Length,bool bShouldTransact=true)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281990"></a>

## IAnimationDataController::ResizeNumberOfFrames

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 143 · prototype

```
void IAnimationDataController::ResizeNumberOfFrames(FFrameNumber NewLengthInFrames,FFrameNumber T0,FFrameNumber T1,bool bShouldTransact=true)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281991"></a>

## IAnimationDataController::ResizePlayLength

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 147 · prototype

```
void IAnimationDataController::ResizePlayLength(float NewLength,float T0,float T1,bool bShouldTransact=true)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281992"></a>

## IAnimationDataController::ResizeInFrames

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 162 · prototype

```
void IAnimationDataController::ResizeInFrames(FFrameNumber NewLengthInFrames,FFrameNumber T0,FFrameNumber T1,bool bShouldTransact=true)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281993"></a>

## IAnimationDataController::Resize

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 166 · prototype

```
void IAnimationDataController::Resize(float Length,float T0,float T1,bool bShouldTransact=true)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281994"></a>

## IAnimationDataController::SetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 176 · prototype

```
void IAnimationDataController::SetFrameRate(FFrameRate FrameRate,bool bShouldTransact=true)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281995"></a>

## IAnimationDataController::AddBoneTrack

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 188 · function

```
int32 IAnimationDataController::AddBoneTrack(FName BoneName,bool bShouldTransact=true)
```

AST · строки 188–188

```
188 Вызывает AddBoneCurve(BoneName, bShouldTransact)
188 Возвращает INDEX_NONE
```

<a id="sym-1281996"></a>

## IAnimationDataController::AddBoneCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 191 · prototype

```
bool IAnimationDataController::AddBoneCurve(FName BoneName,bool bShouldTransact=true)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281997"></a>

## IAnimationDataController::InsertBoneTrack

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 205 · prototype

```
int32 IAnimationDataController::InsertBoneTrack(FName BoneName,int32 DesiredIndex,bool bShouldTransact=true)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281998"></a>

## IAnimationDataController::RemoveBoneTrack

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 216 · prototype

```
bool IAnimationDataController::RemoveBoneTrack(FName BoneName,bool bShouldTransact=true)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1281999"></a>

## IAnimationDataController::RemoveAllBoneTracks

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 224 · prototype

```
void IAnimationDataController::RemoveAllBoneTracks(bool bShouldTransact=true)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282000"></a>

## IAnimationDataController::SetBoneTrackKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 238 · prototype

```
bool IAnimationDataController::SetBoneTrackKeys(FName BoneName,const TArray<FVector3f> & PositionalKeys,const TArray<FQuat4f> & RotationalKeys,const TArray<FVector3f> & ScalingKeys,bool bShouldTransact=true)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

