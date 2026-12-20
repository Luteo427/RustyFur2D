# Записи 1420001–1421000

[По модулям](README.md) · [Предыдущий том](symbols-1420.md) · [Следующий том](symbols-1422.md)

<a id="sym-1420001"></a>

## Chaos::FSimModuleTree::IsEmpty

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 139 · function

```
bool Chaos::FSimModuleTree::IsEmpty() const
```

Возвращает результат SimulationModuleTree.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает SimulationModuleTree.IsEmpty()
```

<a id="sym-1420002"></a>

## Chaos::FSimModuleTree::GetParent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 140 · function

```
int Chaos::FSimModuleTree::GetParent(int Index) const
```

AST · строки 140–140

```
140 Вызывает check(!SimulationModuleTree.IsEmpty())
140 Возвращает SimulationModuleTree[Index].Parent
```

<a id="sym-1420003"></a>

## Chaos::FSimModuleTree::GetChildren

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 141 · function

```
const TSet<int> & Chaos::FSimModuleTree::GetChildren(int Index) const
```

Границы Ctags · строки 141–141

```
141 Вызывает check(!SimulationModuleTree.IsEmpty())
141 Возвращает SimulationModuleTree[Index].Children
```

<a id="sym-1420004"></a>

## Chaos::FSimModuleTree::GetSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 142 · function

```
const ISimulationModuleBase * Chaos::FSimModuleTree::GetSimModule(int Index) const
```

AST · строки 142–142

```
142 Возвращает IsValidNode(Index) ? SimulationModuleTree[Index].SimModule : nullptr
```

<a id="sym-1420005"></a>

## Chaos::FSimModuleTree::AccessSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 143 · function

```
ISimulationModuleBase * Chaos::FSimModuleTree::AccessSimModule(int Index) const
```

AST · строки 143–143

```
143 Возвращает IsValidNode(Index) ? SimulationModuleTree[Index].SimModule : nullptr
```

<a id="sym-1420006"></a>

## Chaos::FSimModuleTree::IsValidNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 144 · function

```
bool Chaos::FSimModuleTree::IsValidNode(int Index) const
```

AST · строки 144–144

```
144 Возвращает (SimulationModuleTree.IsEmpty() || Index >= SimulationModuleTree.Num()) ? false : true
```

<a id="sym-1420007"></a>

## Chaos::FSimModuleTree::NumActiveNodes

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 145 · function

```
int Chaos::FSimModuleTree::NumActiveNodes() const
```

AST · строки 145–145

```
145 Возвращает SimulationModuleTree.Num() - FreeList.Num()
```

<a id="sym-1420008"></a>

## Chaos::FSimModuleTree::GetRootNodes

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 146 · prototype

```
UE_API void Chaos::FSimModuleTree::GetRootNodes(TArray<int> & RootNodesOut)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419618)

<a id="sym-1420009"></a>

## Chaos::FSimModuleTree::GetNumNodes

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 147 · function

```
int Chaos::FSimModuleTree::GetNumNodes() const
```

Возвращает результат SimulationModuleTree.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает SimulationModuleTree.Num()
```

<a id="sym-1420010"></a>

## Chaos::FSimModuleTree::GetSimTreeProcessingOrder

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 148 · function

```
ESimTreeProcessingOrder Chaos::FSimModuleTree::GetSimTreeProcessingOrder() const
```

AST · строки 148–148

```
148 Возвращает SimTreeProcessingOrder
```

<a id="sym-1420011"></a>

## Chaos::FSimModuleTree::AddRoot

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 150 · prototype

```
UE_API int Chaos::FSimModuleTree::AddRoot(ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419604)

<a id="sym-1420012"></a>

## Chaos::FSimModuleTree::Reparent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 152 · prototype

```
UE_API void Chaos::FSimModuleTree::Reparent(int Index,int ParentIndex)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419605)

<a id="sym-1420013"></a>

## Chaos::FSimModuleTree::GetNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 153 · function

```
FSimModuleNode & Chaos::FSimModuleTree::GetNode(int Index)
```

Возвращает результат индексирования SimulationModuleTree значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SimulationModuleTree.

Границы Ctags · строки 153–153

```
153 Возвращает SimulationModuleTree[Index]
```

<a id="sym-1420014"></a>

## Chaos::FSimModuleTree::AddNodeBelow

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 155 · prototype

```
UE_API int Chaos::FSimModuleTree::AddNodeBelow(int AtIndex,ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419606)

<a id="sym-1420015"></a>

## Chaos::FSimModuleTree::InsertNodeAbove

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 157 · prototype

```
UE_API int Chaos::FSimModuleTree::InsertNodeAbove(int AtIndex,ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419609)

<a id="sym-1420016"></a>

## Chaos::FSimModuleTree::DeleteNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 159 · prototype

```
UE_API void Chaos::FSimModuleTree::DeleteNode(int AtIndex)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419610)

<a id="sym-1420017"></a>

## Chaos::FSimModuleTree::AppendTreeUpdates

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 161 · prototype

```
UE_API void Chaos::FSimModuleTree::AppendTreeUpdates(const FSimTreeUpdates & TreeUpdates)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419607)

<a id="sym-1420018"></a>

## Chaos::FSimModuleTree::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 163 · prototype

```
UE_API void Chaos::FSimModuleTree::Simulate(float DeltaTime,FAllInputs & Inputs,IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * RootParticle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419611)

<a id="sym-1420019"></a>

## Chaos::FSimModuleTree::OnContactModification

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 165 · prototype

```
UE_API void Chaos::FSimModuleTree::OnContactModification(FCollisionContactModifier & Modifier,IPhysicsProxyBase * PhysicsProxy)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419612)

<a id="sym-1420020"></a>

## Chaos::FSimModuleTree::SetSimTreeProcessingOrder

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 167 · function

```
void Chaos::FSimModuleTree::SetSimTreeProcessingOrder(ESimTreeProcessingOrder OrderIn)
```

Выполняет присваивание SimTreeProcessingOrder из OrderIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в SimTreeProcessingOrder значение OrderIn
```

<a id="sym-1420021"></a>

## Chaos::FSimModuleTree::AccessDeferredForces

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 169 · function

```
FDeferredForcesModular & Chaos::FSimModuleTree::AccessDeferredForces()
```

Границы Ctags · строки 169–169

```
169 Возвращает DeferredForces
```

<a id="sym-1420022"></a>

## Chaos::FSimModuleTree::GetDeferredForces

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 170 · function

```
const FDeferredForcesModular & Chaos::FSimModuleTree::GetDeferredForces() const
```

Границы Ctags · строки 170–170

```
170 Возвращает DeferredForces
```

<a id="sym-1420023"></a>

## Chaos::FSimModuleTree::GetSimulationModuleTree

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 171 · function

```
const TArray<FSimModuleNode> & Chaos::FSimModuleTree::GetSimulationModuleTree()
```

Границы Ctags · строки 171–171

```
171 Возвращает SimulationModuleTree
```

<a id="sym-1420024"></a>

## Chaos::FSimModuleTree::SetAnimationEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 173 · function

```
void Chaos::FSimModuleTree::SetAnimationEnabled(bool bInEnabled)
```

Выполняет присваивание bAnimationEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в bAnimationEnabled значение bInEnabled
```

<a id="sym-1420025"></a>

## Chaos::FSimModuleTree::IsAnimationEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 174 · function

```
bool Chaos::FSimModuleTree::IsAnimationEnabled()
```

AST · строки 174–174

```
174 Возвращает bAnimationEnabled
```

<a id="sym-1420026"></a>

## Chaos::FSimModuleTree::SetSimulationEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 175 · function

```
void Chaos::FSimModuleTree::SetSimulationEnabled(bool bInEnabled)
```

Выполняет присваивание bSimulationEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в bSimulationEnabled значение bInEnabled
```

<a id="sym-1420027"></a>

## Chaos::FSimModuleTree::IsSimulationEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 176 · function

```
bool Chaos::FSimModuleTree::IsSimulationEnabled()
```

AST · строки 176–176

```
176 Возвращает bSimulationEnabled
```

<a id="sym-1420028"></a>

## Chaos::FSimModuleTree::GetVehicleState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 179 · function

```
const FVehicleState & Chaos::FSimModuleTree::GetVehicleState() const
```

Границы Ctags · строки 179–182

```
181 Возвращает VehicleState
```

<a id="sym-1420029"></a>

## Chaos::FSimModuleTree::LocateNodeByType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 185 · function

```
FSimModuleNode * Chaos::FSimModuleTree::LocateNodeByType()
```

AST · строки 185–196

```
187 Перебор — for (FSimModuleNode& Node : SimulationModuleTree)
189   Если (Node.SimModule && Node.SimModule->IsSimType<T>())
191     Возвращает &Node
195 Возвращает nullptr
```

<a id="sym-1420030"></a>

## Chaos::FSimModuleTree::GetLargestComponentIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 198 · function

```
int Chaos::FSimModuleTree::GetLargestComponentIndex()
```

AST · строки 198–212

```
200 Объявляет — int LargestIndex = -1;
201 Цикл — for (int I = 0; I < GetNumNodes(); I++)
203   Если (Chaos::ISimulationModuleBase* SimModule = GetNode(I).SimModule)
205     Если (SimModule->GetTransformIndex() > LargestIndex)
207       Записывает в LargestIndex значение SimModule->GetTransformIndex()
211 Возвращает LargestIndex
```

<a id="sym-1420031"></a>

## Chaos::FSimModuleTree::GenerateReplicationStructure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 214 · prototype

```
UE_API void Chaos::FSimModuleTree::GenerateReplicationStructure(Chaos::FModuleNetDataArray & NetData)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419621)

<a id="sym-1420032"></a>

## Chaos::FSimModuleTree::SetNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 215 · prototype

```
UE_API void Chaos::FSimModuleTree::SetNetState(Chaos::FModuleNetDataArray & ModuleDatas)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419622)

<a id="sym-1420033"></a>

## Chaos::FSimModuleTree::SetSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 216 · prototype

```
UE_API void Chaos::FSimModuleTree::SetSimState(const Chaos::FModuleNetDataArray & ModuleDatas)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419623)

<a id="sym-1420034"></a>

## Chaos::FSimModuleTree::InterpolateState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 217 · prototype

```
UE_API void Chaos::FSimModuleTree::InterpolateState(const float LerpFactor,Chaos::FModuleNetDataArray & LerpDatas,const Chaos::FModuleNetDataArray & MinDatas,const Chaos::FModuleNetDataArray & MaxDatas)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419624)

<a id="sym-1420035"></a>

## Chaos::FSimModuleTree::GetSimBlackboard

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 219 · function

```
FVehicleBlackboard * Chaos::FSimModuleTree::GetSimBlackboard()
```

Возвращает результат SimBlackboard.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает SimBlackboard.Get()
```

<a id="sym-1420036"></a>

## Chaos::FSimModuleTree::SimulateNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 224 · prototype

```
UE_API void Chaos::FSimModuleTree::SimulateNode(float DeltaTime,FAllInputs & Inputs,int NodeIdx,IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * ParticleHandle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419613)

<a id="sym-1420037"></a>

## Chaos::FSimModuleTree::OnContactModificationInternal

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 227 · prototype

```
UE_API void Chaos::FSimModuleTree::OnContactModificationInternal(int NodeIndex,FCollisionContactModifier & Modifier,IPhysicsProxyBase * PhysicsProxy)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419616)

<a id="sym-1420038"></a>

## Chaos::FSimModuleTree::SimulateNodeBFS

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 229 · prototype

```
UE_API void Chaos::FSimModuleTree::SimulateNodeBFS(float DeltaTime,FAllInputs & Inputs,const TArray<int> & RootNodes,IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * ParticleHandle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419615)

<a id="sym-1420039"></a>

## Chaos::FSimModuleTree::DeleteNodesBelow

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 231 · prototype

```
UE_API void Chaos::FSimModuleTree::DeleteNodesBelow(int NodeIdx)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419617)

<a id="sym-1420040"></a>

## Chaos::FSimModuleTree::GetNextIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 233 · prototype

```
UE_API int Chaos::FSimModuleTree::GetNextIndex()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419608)

<a id="sym-1420041"></a>

## Chaos::FSimModuleTree::UpdateClusterUnionTransformsIfRequired

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 235 · prototype

```
UE_API void Chaos::FSimModuleTree::UpdateClusterUnionTransformsIfRequired(IPhysicsProxyBase * PhysicsProxy,ISimulationModuleBase * Module)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419614)

<a id="sym-1420042"></a>

## Chaos::FSimModuleTree::UpdateModuleVelocites

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 238 · prototype

```
UE_API void Chaos::FSimModuleTree::UpdateModuleVelocites(IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * RootParticle,bool bWake)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419619)

<a id="sym-1420043"></a>

## Chaos::FSimModuleTree::UpdateVehicleState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 239 · prototype

```
UE_API void Chaos::FSimModuleTree::UpdateVehicleState(Chaos::FPBDRigidParticleHandle * RootParticle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419620)

<a id="sym-1420044"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSimulationModule,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1420045"></a>

## Chaos::FAllInputs::GetControls

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 66 · function

```
FInputInterface & Chaos::FAllInputs::GetControls() const
```

Границы Ctags · строки 66–66

```
66 Вызывает check(ControlInputs)
66 Возвращает *ControlInputs
```

<a id="sym-1420046"></a>

## Chaos::FAllInputs::GetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 67 · function

```
FInputInterface & Chaos::FAllInputs::GetState() const
```

Границы Ctags · строки 67–67

```
67 Вызывает check(StateInputs)
67 Возвращает *StateInputs
```

<a id="sym-1420047"></a>

## Chaos::FCreatedModule::FCreatedModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 79 · function

```
Chaos::FCreatedModule::FCreatedModule()
```

AST · строки 79–81

```
79 Инициализирует — : SimType("Empty"), Guid(INDEX_NONE), TreeIndex(INDEX_NONE)
80 Пустое тело функции.
```

<a id="sym-1420048"></a>

## Chaos::FCreatedModule::FCreatedModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 83 · function

```
Chaos::FCreatedModule::FCreatedModule(const FName & InSimType,int InGuid,int InTreeIndex)
```

AST · строки 83–86

```
84 Инициализирует — : SimType(InSimType), Guid(InGuid), TreeIndex(InTreeIndex)
85 Пустое тело функции.
```

<a id="sym-1420049"></a>

## Chaos::FCreatedModule::FCreatedModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 88 · function

```
Chaos::FCreatedModule::FCreatedModule(const FCreatedModule & Other)
```

AST · строки 88–91

```
89 Инициализирует — : SimType(Other.SimType), Guid(Other.Guid), TreeIndex(Other.TreeIndex)
90 Пустое тело функции.
```

<a id="sym-1420050"></a>

## Chaos::FCreatedModule::operator =

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 92 · function

```
FCreatedModule & Chaos::FCreatedModule::operator =(const FCreatedModule & Other)
```

Границы Ctags · строки 92–98

```
94 Записывает в SimType значение Other.SimType
95 Записывает в Guid значение Other.Guid
96 Записывает в TreeIndex значение Other.TreeIndex
97 Возвращает *this
```

<a id="sym-1420051"></a>

## Chaos::FCreatedModules::FCreatedModules

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 107 · function

```
Chaos::FCreatedModules::FCreatedModules()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1420052"></a>

## Chaos::FSimModuleAnimationData::FSimModuleAnimationData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 116 · function

```
Chaos::FSimModuleAnimationData::FSimModuleAnimationData()
```

AST · строки 116–123

```
117 Инициализирует — : BoneName(NAME_None) , AnimFlags(EAnimationFlags::AnimateNone) , AnimationLocOffset(FVector::ZeroVector) , AnimationRotOffset(FRotator::ZeroRotator) , CombinedRotation(FQuat::Identity) , AnimationSetupIndex(-1)
123 Пустое тело функции.
```

<a id="sym-1420053"></a>

## Chaos::TSimModuleSettings::TSimModuleSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 142 · function

```
Chaos::TSimModuleSettings::TSimModuleSettings(const T & SetupIn)
```

AST · строки 142–145

```
142 Инициализирует — : SetupData(SetupIn)
144 Записывает в SetupData значение SetupIn
```

<a id="sym-1420054"></a>

## Chaos::TSimModuleSettings::AccessSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 147 · function

```
T & Chaos::TSimModuleSettings::AccessSetup()
```

Границы Ctags · строки 147–150

```
149 Возвращает (T&)(SetupData)
```

<a id="sym-1420055"></a>

## Chaos::TSimModuleSettings::Setup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 152 · function

```
const T & Chaos::TSimModuleSettings::Setup() const
```

Границы Ctags · строки 152–155

```
154 Возвращает (SetupData)
```

<a id="sym-1420056"></a>

## Chaos::TSimulationModuleTypeableBase::TSimulationModuleTypeableBase

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 193 · function

```
Chaos::TSimulationModuleTypeableBase::TSimulationModuleTypeableBase()
```

AST · строки 193–196

```
195 Вызывает static_cast<_To*>(this)->AddType(StaticSimTypeBase())
```

<a id="sym-1420057"></a>

## Chaos::TSimulationModuleTypeableBase::StaticSimTypeBase

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 197 · function

```
FName Chaos::TSimulationModuleTypeableBase::StaticSimTypeBase()
```

Возвращает результат _To::_CHAOSTYPENAMERETRIVAL_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает _To::_CHAOSTYPENAMERETRIVAL_()
```

<a id="sym-1420058"></a>

## Chaos::TSimulationModuleTypeable::TSimulationModuleTypeable

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 210 · function

```
Chaos::TSimulationModuleTypeable::TSimulationModuleTypeable()
```

AST · строки 210–213

```
212 Вызывает static_cast<_To*>(this)->AddType(StaticSimType())
```

<a id="sym-1420059"></a>

## Chaos::TSimulationModuleTypeable::StaticSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 214 · function

```
FName Chaos::TSimulationModuleTypeable::StaticSimType()
```

Возвращает результат _To::_CHAOSTYPENAMERETRIVAL_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает _To::_CHAOSTYPENAMERETRIVAL_()
```

<a id="sym-1420060"></a>

## Chaos::TSimulationModuleTypeable::TSimulationModuleTypeable

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 224 · function

```
Chaos::TSimulationModuleTypeable::TSimulationModuleTypeable()
```

AST · строки 224–227

```
226 Вызывает static_cast<_From*>(this)->AddType(StaticSimType())
```

<a id="sym-1420061"></a>

## Chaos::TSimulationModuleTypeable::StaticSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 228 · function

```
FName Chaos::TSimulationModuleTypeable::StaticSimType()
```

Возвращает результат _To::_CHAOSTYPENAMERETRIVAL_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает _To::_CHAOSTYPENAMERETRIVAL_()
```

<a id="sym-1420062"></a>

## Chaos::TSimulationModuleTypeable::RecurseSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 232 · function

```
FName Chaos::TSimulationModuleTypeable::RecurseSimType()
```

Возвращает результат StaticSimType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает StaticSimType()
```

<a id="sym-1420063"></a>

## Chaos::FSimulationModuleTypeContainer::AddType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 257 · function

```
void Chaos::FSimulationModuleTypeContainer::AddType(FName InType)
```

AST · строки 257–261

```
259 Вызывает MyTypes.Emplace(InType)
260 Записывает в MostRecentAdd значение InType
```

<a id="sym-1420064"></a>

## Chaos::FSimulationModuleTypeContainer::IsSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 262 · function

```
bool Chaos::FSimulationModuleTypeContainer::IsSimType(FName InType) const
```

AST · строки 262–265

```
264 Возвращает MostRecentAdd == InType || MyTypes.Contains(InType)
```

<a id="sym-1420065"></a>

## Chaos::FSimulationModuleTypeContainer::GetSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 266 · function

```
FName Chaos::FSimulationModuleTypeContainer::GetSimType() const
```

AST · строки 266–269

```
268 Возвращает MostRecentAdd
```

<a id="sym-1420066"></a>

## Chaos::FSimulationModuleTypeContainer::GetStaticSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 271 · function

```
FName Chaos::FSimulationModuleTypeContainer::GetStaticSimType()
```

AST · строки 271–281

```
273 Если (TSimModuleTypeIsRecursive_v<U>)
275   Возвращает U::RecurseSimType()
277 Иначе
279   Возвращает TSimulationModuleTypeable<U>::StaticSimType()
```

<a id="sym-1420067"></a>

## Chaos::FSimulationModuleTypeContainer::IsSimType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 283 · function

```
bool Chaos::FSimulationModuleTypeContainer::IsSimType() const
```

AST · строки 283–293

```
285 Если (TSimModuleTypeIsRecursive_v<U>)
287   Возвращает IsSimType(U::RecurseSimType())
289 Иначе
291   Возвращает IsSimType(TSimulationModuleTypeable<U>::StaticSimType())
```

<a id="sym-1420068"></a>

## Chaos::FSimulationModuleTypeContainer::Cast

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 295 · function

```
U * Chaos::FSimulationModuleTypeContainer::Cast()
```

AST · строки 295–302

```
297 Если (IsSimType<std::remove_const_t<U>>())
299   Возвращает static_cast<U*>(this)
301 Возвращает nullptr
```

<a id="sym-1420069"></a>

## Chaos::FSimulationModuleTypeContainer::Cast

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 304 · function

```
const U * Chaos::FSimulationModuleTypeContainer::Cast() const
```

AST · строки 304–311

```
306 Если (IsSimType<std::remove_const_t<U>>())
308   Возвращает static_cast<const U*>(this)
310 Возвращает nullptr
```

<a id="sym-1420070"></a>

## Chaos::ISimulationModuleBase::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 330 · prototype

```
Chaos::ISimulationModuleBase::DEFINE_CHAOSSIMTYPENAME(ISimulationModuleBase)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420071"></a>

## Chaos::ISimulationModuleBase::ISimulationModuleBase

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 333 · function

```
Chaos::ISimulationModuleBase::ISimulationModuleBase()
```

AST · строки 333–347

```
334 Инициализирует — : SimModuleTree(nullptr) , SimTreeIndex(INVALID_IDX) , StateFlags(Enabled) , TransformIndex(INVALID_IDX) , ParticleIdx(INVALID_IDX) , LocalLinearVelocity(FVector::ZeroVector) , LocalAngularVelocity(FVector::ZeroVector) , bClustered(true) , bAnimationEnabled(true) , AnimationOffset(FVector::ZeroVector) , AppliedForce(FVector::ZeroVector) , Guid(INDEX_NONE) , CachedParticle(nullptr)
347 Пустое тело функции.
```

<a id="sym-1420072"></a>

## Chaos::ISimulationModuleBase::~ISimulationModuleBase

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 348 · prototype

```
Chaos::ISimulationModuleBase::~ISimulationModuleBase()
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420073"></a>

## Chaos::ISimulationModuleBase::GetGuid

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 350 · function

```
int Chaos::ISimulationModuleBase::GetGuid() const
```

AST · строки 350–350

```
350 Возвращает Guid
```

<a id="sym-1420074"></a>

## Chaos::ISimulationModuleBase::SetGuid

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 351 · function

```
void Chaos::ISimulationModuleBase::SetGuid(int GuidIn)
```

Выполняет присваивание Guid из GuidIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–351

```
351 Записывает в Guid значение GuidIn
```

<a id="sym-1420075"></a>

## Chaos::ISimulationModuleBase::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 355 · prototype

```
const FString Chaos::ISimulationModuleBase::GetDebugName() const
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420076"></a>

## Chaos::ISimulationModuleBase::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 360 · prototype

```
bool Chaos::ISimulationModuleBase::IsBehaviourType(eSimModuleTypeFlags InType) const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420077"></a>

## Chaos::ISimulationModuleBase::IsEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 365 · function

```
bool Chaos::ISimulationModuleBase::IsEnabled() const
```

AST · строки 365–365

```
365 Возвращает (StateFlags == eSimModuleState::Enabled)
```

<a id="sym-1420078"></a>

## Chaos::ISimulationModuleBase::SetStateFlags

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 370 · function

```
void Chaos::ISimulationModuleBase::SetStateFlags(eSimModuleState StateFlagsIn)
```

Выполняет присваивание StateFlags из StateFlagsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в StateFlags значение StateFlagsIn
```

<a id="sym-1420079"></a>

## Chaos::ISimulationModuleBase::OnConstruction_External

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 375 · function

```
void Chaos::ISimulationModuleBase::OnConstruction_External(const Chaos::FPhysicsObjectHandle & PhysicsObject)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1420080"></a>

## Chaos::ISimulationModuleBase::OnTermination_External

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 380 · function

```
void Chaos::ISimulationModuleBase::OnTermination_External()
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-1420081"></a>

## Chaos::ISimulationModuleBase::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 385 · function

```
void Chaos::ISimulationModuleBase::Simulate(IPhysicsProxyBase * Proxy,Chaos::FPBDRigidParticleHandle * ParticleHandle,float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

Передаёт управление Simulate с аргументами DeltaTime, Inputs, VehicleModuleSystem. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает Simulate(DeltaTime, Inputs, VehicleModuleSystem)
```

<a id="sym-1420082"></a>

## Chaos::ISimulationModuleBase::OnContactModification

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 390 · function

```
void Chaos::ISimulationModuleBase::OnContactModification(Chaos::FCollisionContactModifier & Modifier,IPhysicsProxyBase * Proxy)
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1420083"></a>

## Chaos::ISimulationModuleBase::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 395 · function

```
void Chaos::ISimulationModuleBase::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1420084"></a>

## Chaos::ISimulationModuleBase::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 400 · function

```
void Chaos::ISimulationModuleBase::Animate()
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1420085"></a>

## Chaos::ISimulationModuleBase::SetAnimationEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 402 · function

```
void Chaos::ISimulationModuleBase::SetAnimationEnabled(bool bInEnabled)
```

Выполняет присваивание bAnimationEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–402

```
402 Записывает в bAnimationEnabled значение bInEnabled
```

<a id="sym-1420086"></a>

## Chaos::ISimulationModuleBase::IsAnimationEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 403 · function

```
bool Chaos::ISimulationModuleBase::IsAnimationEnabled()
```

AST · строки 403–403

```
403 Возвращает bAnimationEnabled
```

<a id="sym-1420087"></a>

## Chaos::ISimulationModuleBase::SetAnimationData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 405 · prototype

```
UE_API void Chaos::ISimulationModuleBase::SetAnimationData(const FName & BoneNameIn,const FVector & AnimationOffsetIn,int AnimationSetupIndexIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419635)

<a id="sym-1420088"></a>

## Chaos::ISimulationModuleBase::GetAnimationData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 406 · function

```
const FSimModuleAnimationData & Chaos::ISimulationModuleBase::GetAnimationData() const
```

Границы Ctags · строки 406–406

```
406 Возвращает AnimationData
```

<a id="sym-1420089"></a>

## Chaos::ISimulationModuleBase::GetAnimationOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 407 · function

```
const FVector & Chaos::ISimulationModuleBase::GetAnimationOffset() const
```

Границы Ctags · строки 407–407

```
407 Возвращает AnimationOffset
```

<a id="sym-1420090"></a>

## Chaos::ISimulationModuleBase::GetBoneName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 408 · function

```
const FName & Chaos::ISimulationModuleBase::GetBoneName() const
```

Границы Ctags · строки 408–408

```
408 Возвращает AnimationData.BoneName
```

<a id="sym-1420091"></a>

## Chaos::ISimulationModuleBase::GetAnimationSetupIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 409 · function

```
int Chaos::ISimulationModuleBase::GetAnimationSetupIndex()
```

AST · строки 409–409

```
409 Возвращает AnimationData.AnimationSetupIndex
```

<a id="sym-1420092"></a>

## Chaos::ISimulationModuleBase::DrawDebugInfo

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 414 · function

```
void Chaos::ISimulationModuleBase::DrawDebugInfo()
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-1420093"></a>

## Chaos::ISimulationModuleBase::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 419 · prototype

```
UE_API bool Chaos::ISimulationModuleBase::GetDebugString(FString & StringOut) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419636)

Комментарий исходника

```
Option to return debug text for drawing on the HUD in the Game Thread
```

<a id="sym-1420094"></a>

## Chaos::ISimulationModuleBase::SetTransformIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 424 · function

```
void Chaos::ISimulationModuleBase::SetTransformIndex(int TransformIndexIn)
```

Выполняет присваивание TransformIndex из TransformIndexIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–424

```
424 Записывает в TransformIndex значение TransformIndexIn
```

<a id="sym-1420095"></a>

## Chaos::ISimulationModuleBase::GetTransformIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 425 · function

```
const int Chaos::ISimulationModuleBase::GetTransformIndex() const
```

AST · строки 425–425

```
425 Возвращает TransformIndex
```

<a id="sym-1420096"></a>

## Chaos::ISimulationModuleBase::SetParticleIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 430 · function

```
void Chaos::ISimulationModuleBase::SetParticleIndex(FUniqueIdx ParticleIndexIn)
```

Выполняет присваивание ParticleIdx из ParticleIndexIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–430

```
430 Записывает в ParticleIdx значение ParticleIndexIn
```

<a id="sym-1420097"></a>

## Chaos::ISimulationModuleBase::GetParticleIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 431 · function

```
const FUniqueIdx Chaos::ISimulationModuleBase::GetParticleIndex() const
```

AST · строки 431–431

```
431 Возвращает ParticleIdx
```

<a id="sym-1420098"></a>

## Chaos::ISimulationModuleBase::SetTreeIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 436 · function

```
void Chaos::ISimulationModuleBase::SetTreeIndex(int TreeIndexIn)
```

Выполняет присваивание SimTreeIndex из TreeIndexIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–436

```
436 Записывает в SimTreeIndex значение TreeIndexIn
```

<a id="sym-1420099"></a>

## Chaos::ISimulationModuleBase::GetTreeIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 437 · function

```
int Chaos::ISimulationModuleBase::GetTreeIndex() const
```

AST · строки 437–437

```
437 Возвращает SimTreeIndex
```

<a id="sym-1420100"></a>

## Chaos::ISimulationModuleBase::SetSimModuleTree

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 442 · function

```
void Chaos::ISimulationModuleBase::SetSimModuleTree(FSimModuleTree * SimModuleTreeIn)
```

Выполняет присваивание SimModuleTree из SimModuleTreeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–442

```
442 Записывает в SimModuleTree значение SimModuleTreeIn
```

<a id="sym-1420101"></a>

## Chaos::ISimulationModuleBase::AddLocalForceAtPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 448 · prototype

```
UE_API void Chaos::ISimulationModuleBase::AddLocalForceAtPosition(const FVector & Force,const FVector & Position,bool bAllowSubstepping=true,bool bIsLocalForce=false,bool bLevelSlope=false,const FColor & DebugColorIn=FColor::Blue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419626)

Комментарий исходника

```
Force application function, handles deferred force application and applying the force at the collect location based on whether the GC cluster is intact or fractured
Note: forces are applied in local coordinates of the module
```

<a id="sym-1420102"></a>

## Chaos::ISimulationModuleBase::AddForceAtCOMPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 451 · prototype

```
UE_API void Chaos::ISimulationModuleBase::AddForceAtCOMPosition(const FVector & Force,const FVector & OffsetFromCOM=FVector::ZeroVector,bool bAllowSubstepping=true,bool bLevelSlope=false,const FColor & DebugColorIn=FColor::Blue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419627)

<a id="sym-1420103"></a>

## Chaos::ISimulationModuleBase::AddLocalForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 457 · prototype

```
UE_API void Chaos::ISimulationModuleBase::AddLocalForce(const FVector & Force,bool bAllowSubstepping=true,bool bIsLocalForce=false,bool bLevelSlope=false,const FColor & DebugColorIn=FColor::Blue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419628)

Комментарий исходника

```
Force application function, handles deferred force application and applying the force at the collect location based on whether the GC cluster is intact or fractured
Note: forces are applied in local coordinates of the module
```

<a id="sym-1420104"></a>

## Chaos::ISimulationModuleBase::AddLocalTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 463 · prototype

```
UE_API void Chaos::ISimulationModuleBase::AddLocalTorque(const FVector & Torque,bool bAllowSubstepping=true,bool bAccelChangeIn=true,const FColor & DebugColorIn=FColor::Magenta)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419629)

Комментарий исходника

```
Torque application function
Note: forces are applied in local coordinates of the module
```

<a id="sym-1420105"></a>

## Chaos::ISimulationModuleBase::SetClustered

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 470 · function

```
void Chaos::ISimulationModuleBase::SetClustered(bool IsClusteredIn)
```

Выполняет присваивание bClustered из IsClusteredIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–470

```
470 Записывает в bClustered значение IsClusteredIn
```

<a id="sym-1420106"></a>

## Chaos::ISimulationModuleBase::IsClustered

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 471 · function

```
bool Chaos::ISimulationModuleBase::IsClustered() const
```

AST · строки 471–471

```
471 Возвращает bClustered
```

<a id="sym-1420107"></a>

## Chaos::ISimulationModuleBase::SetClusteredTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 476 · function

```
void Chaos::ISimulationModuleBase::SetClusteredTransform(const FTransform & TransformIn)
```

Выполняет присваивание ClusteredCOMRelativeTransform из TransformIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 476–476

```
476 Записывает в ClusteredCOMRelativeTransform значение TransformIn
```

<a id="sym-1420108"></a>

## Chaos::ISimulationModuleBase::GetClusteredTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 477 · function

```
const FTransform & Chaos::ISimulationModuleBase::GetClusteredTransform() const
```

Границы Ctags · строки 477–477

```
477 Возвращает ClusteredCOMRelativeTransform
```

<a id="sym-1420109"></a>

## Chaos::ISimulationModuleBase::SetInitialParticleTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 479 · function

```
void Chaos::ISimulationModuleBase::SetInitialParticleTransform(const FTransform & TransformIn)
```

Выполняет присваивание InitialParticleTransform из TransformIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 479–479

```
479 Записывает в InitialParticleTransform значение TransformIn
```

<a id="sym-1420110"></a>

## Chaos::ISimulationModuleBase::GetInitialParticleTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 480 · function

```
const FTransform & Chaos::ISimulationModuleBase::GetInitialParticleTransform() const
```

Границы Ctags · строки 480–480

```
480 Возвращает InitialParticleTransform
```

<a id="sym-1420111"></a>

## Chaos::ISimulationModuleBase::SetComponentTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 482 · function

```
void Chaos::ISimulationModuleBase::SetComponentTransform(const FTransform & TransformIn)
```

Выполняет присваивание ComponentTransform из TransformIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 482–482

```
482 Записывает в ComponentTransform значение TransformIn
```

<a id="sym-1420112"></a>

## Chaos::ISimulationModuleBase::GetComponentTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 483 · function

```
const FTransform & Chaos::ISimulationModuleBase::GetComponentTransform() const
```

Границы Ctags · строки 483–483

```
483 Возвращает ComponentTransform
```

<a id="sym-1420113"></a>

## Chaos::ISimulationModuleBase::SetIntactTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 488 · function

```
void Chaos::ISimulationModuleBase::SetIntactTransform(const FTransform & TransformIn)
```

AST · строки 488–488

```
488 Записывает в IntactCOMRelativeTransform значение TransformIn
488 Записывает в IsInitialized значение true
```

<a id="sym-1420114"></a>

## Chaos::ISimulationModuleBase::GetIntactTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 489 · function

```
const FTransform & Chaos::ISimulationModuleBase::GetIntactTransform() const
```

Границы Ctags · строки 489–489

```
489 Возвращает IntactCOMRelativeTransform
```

<a id="sym-1420115"></a>

## Chaos::ISimulationModuleBase::GetParentRelativeTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 495 · prototype

```
UE_API const FTransform & Chaos::ISimulationModuleBase::GetParentRelativeTransform() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419637)

Комментарий исходника

```
The modules transform relative to the simulating body will depend on whether the GC is intact (get the transform relative to intact cluster)
or fractured (transform relative to fractured part)
```

<a id="sym-1420116"></a>

## Chaos::ISimulationModuleBase::SetLocalLinearVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 500 · function

```
void Chaos::ISimulationModuleBase::SetLocalLinearVelocity(const FVector & VelocityIn)
```

Выполняет присваивание LocalLinearVelocity из VelocityIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 500–500

```
500 Записывает в LocalLinearVelocity значение VelocityIn
```

<a id="sym-1420117"></a>

## Chaos::ISimulationModuleBase::GetLocalLinearVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 501 · function

```
const FVector & Chaos::ISimulationModuleBase::GetLocalLinearVelocity() const
```

Границы Ctags · строки 501–501

```
501 Возвращает LocalLinearVelocity
```

<a id="sym-1420118"></a>

## Chaos::ISimulationModuleBase::SetLocalAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 502 · function

```
void Chaos::ISimulationModuleBase::SetLocalAngularVelocity(const FVector & VelocityIn)
```

Выполняет присваивание LocalAngularVelocity из VelocityIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 502–502

```
502 Записывает в LocalAngularVelocity значение VelocityIn
```

<a id="sym-1420119"></a>

## Chaos::ISimulationModuleBase::GetLocalAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 503 · function

```
const FVector & Chaos::ISimulationModuleBase::GetLocalAngularVelocity() const
```

Границы Ctags · строки 503–503

```
503 Возвращает LocalAngularVelocity
```

<a id="sym-1420120"></a>

## Chaos::ISimulationModuleBase::GetParent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 505 · prototype

```
UE_API ISimulationModuleBase * Chaos::ISimulationModuleBase::GetParent()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419630)

<a id="sym-1420121"></a>

## Chaos::ISimulationModuleBase::GetFirstChild

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 506 · prototype

```
UE_API ISimulationModuleBase * Chaos::ISimulationModuleBase::GetFirstChild()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419631)

<a id="sym-1420122"></a>

## Chaos::ISimulationModuleBase::GetSimBlackboard

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 508 · prototype

```
UE_API FVehicleBlackboard * Chaos::ISimulationModuleBase::GetSimBlackboard()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419632)

<a id="sym-1420123"></a>

## Chaos::ISimulationModuleBase::GetAppliedForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 511 · function

```
const FVector & Chaos::ISimulationModuleBase::GetAppliedForce()
```

Границы Ctags · строки 511–511

```
511 Возвращает AppliedForce
```

<a id="sym-1420124"></a>

## Chaos::ISimulationModuleBase::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 514 · prototype

```
TSharedPtr<FModuleNetData> Chaos::ISimulationModuleBase::GenerateNetData(const int32 NodeArrayIndex) const
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420125"></a>

## Chaos::ISimulationModuleBase::GenerateOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 516 · function

```
FSimOutputData * Chaos::ISimulationModuleBase::GenerateOutputData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 516–516

```
516 Возвращает nullptr
```

<a id="sym-1420126"></a>

## Chaos::ISimulationModuleBase::GetClusterParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 519 · prototype

```
UE_API Chaos::FPBDRigidClusteredParticleHandle * Chaos::ISimulationModuleBase::GetClusterParticle(Chaos::FClusterUnionPhysicsProxy * Proxy)
```

Комментарий исходника

```
void SetClusterParticle(FPBDRigidClusteredParticleHandle* ParticleIn) { ClusterParticle = ParticleIn; }
```

<a id="sym-1420127"></a>

## Chaos::ISimulationModuleBase::GetParticleFromUniqueIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 521 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * Chaos::ISimulationModuleBase::GetParticleFromUniqueIndex(int32 ParticleUniqueIdx,TArray<Chaos::FPBDRigidParticleHandle * > & Particles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1420128"></a>

## Chaos::FModuleNetData::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 556 · prototype

```
Chaos::FModuleNetData::DEFINE_CHAOSSIMTYPENAME(FModuleNetData)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420129"></a>

## Chaos::FModuleNetData::FModuleNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 557 · function

```
Chaos::FModuleNetData::FModuleNetData(int InSimArrayIndex,const FString & InDebugString=FString ())
```

Границы Ctags · строки 557–562

```
562 Пустое тело функции.
```

<a id="sym-1420130"></a>

## Chaos::FModuleNetData::~FModuleNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 564 · prototype

```
Chaos::FModuleNetData::~FModuleNetData()
```

Явное объявление · строки 564–564

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420131"></a>

## Chaos::FModuleNetData::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 566 · prototype

```
void Chaos::FModuleNetData::Serialize(FArchive & Ar)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420132"></a>

## Chaos::FModuleNetData::DeltaSerialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 567 · function

```
void Chaos::FModuleNetData::DeltaSerialize(FArchive & Ar,const FModuleNetData * Previous)
```

Передаёт управление Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 567–567

```
567 Вызывает Serialize(Ar)
```

<a id="sym-1420133"></a>

## Chaos::FModuleNetData::DeltaSerializeWithStash

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 568 · function

```
void Chaos::FModuleNetData::DeltaSerializeWithStash(FArchive & Ar,const FModuleNetData * Previous,TMap<FName,uint32> & InOutSerializationStash)
```

Передаёт управление DeltaSerialize с аргументами Ar,Previous. Сам вызов записан как отдельная инструкция.

AST · строки 568–568

```
568 Вызывает DeltaSerialize(Ar,Previous)
```

<a id="sym-1420134"></a>

## Chaos::FModuleNetData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 569 · prototype

```
void Chaos::FModuleNetData::FillNetState(const ISimulationModuleBase * SimModule)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420135"></a>

## Chaos::FModuleNetData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 570 · prototype

```
void Chaos::FModuleNetData::FillSimState(ISimulationModuleBase * SimModule)
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420136"></a>

## Chaos::FModuleNetData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 571 · prototype

```
void Chaos::FModuleNetData::Lerp(const float LerpFactor,const FModuleNetData & Max,const FModuleNetData & MaxValue)
```

Явное объявление · строки 571–571

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420137"></a>

## Chaos::FModuleNetData::IsDefaultState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 577 · function

```
bool Chaos::FModuleNetData::IsDefaultState()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 577–577

```
577 Возвращает false
```

<a id="sym-1420138"></a>

## Chaos::FModuleNetData::ApplyDefaultState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 580 · function

```
void Chaos::FModuleNetData::ApplyDefaultState()
```

AST · строки 580–580

```
580 Пустое тело функции.
```

<a id="sym-1420139"></a>

## Chaos::FModuleNetData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 585 · prototype

```
FString Chaos::FModuleNetData::ToString() const
```

Явное объявление · строки 585–585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420140"></a>

## Chaos::FSimOutputData::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 594 · prototype

```
Chaos::FSimOutputData::DEFINE_CHAOSSIMTYPENAME(FSimOutputData)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420141"></a>

## Chaos::FSimOutputData::FSimOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 595 · prototype

```
Chaos::FSimOutputData::FSimOutputData()
```

Явное объявление · строки 595–595

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420142"></a>

## Chaos::FSimOutputData::~FSimOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 596 · prototype

```
Chaos::FSimOutputData::~FSimOutputData()
```

Явное объявление · строки 596–596

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420143"></a>

## Chaos::FSimOutputData::IsEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 598 · function

```
bool Chaos::FSimOutputData::IsEnabled()
```

AST · строки 598–598

```
598 Возвращает bEnabled
```

<a id="sym-1420144"></a>

## Chaos::FSimOutputData::MakeNewData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 599 · prototype

```
FSimOutputData * Chaos::FSimOutputData::MakeNewData()
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420145"></a>

## Chaos::FSimOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 600 · prototype

```
UE_API void Chaos::FSimOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419638)

<a id="sym-1420146"></a>

## Chaos::FSimOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 601 · prototype

```
UE_API void Chaos::FSimOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419639)

<a id="sym-1420147"></a>

## Chaos::FSimOutputData::GetFinalAnimDataGameThread

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 602 · function

```
UE_API void Chaos::FSimOutputData::GetFinalAnimDataGameThread(const FTransform & NewTransform,Chaos::FSimModuleAnimationData & AnimDataOut)
```

Выполняет присваивание AnimDataOut из AnimationData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 602–602

```
602 Записывает в AnimDataOut значение AnimationData
```

<a id="sym-1420148"></a>

## Chaos::FSimOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 609 · function

```
FString Chaos::FSimOutputData::ToString()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–609

```
609 Возвращает FString()
```

<a id="sym-1420149"></a>

## Chaos::IFactoryModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 617 · prototype

```
Chaos::IFactoryModule::DEFINE_CHAOSSIMTYPENAME(IFactoryModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420150"></a>

## Chaos::IFactoryModule::~IFactoryModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 618 · prototype

```
Chaos::IFactoryModule::~IFactoryModule()
```

Явное объявление · строки 618–618

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420151"></a>

## Chaos::IFactoryModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 619 · prototype

```
TSharedPtr<Chaos::FModuleNetData> Chaos::IFactoryModule::GenerateNetData(const int32 SimArrayIndex) const
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420152"></a>

## Chaos::FSimFactoryModule::FSimFactoryModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 634 · function

```
Chaos::FSimFactoryModule::FSimFactoryModule(const FString & DebugNameIn)
```

AST · строки 634–639

```
636 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
637   Записывает в DebugString значение DebugNameIn
```

<a id="sym-1420153"></a>

## Chaos::FSimFactoryModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimulationModuleBase.h, строка 641 · function

```
TSharedPtr<Chaos::FModuleNetData> Chaos::FSimFactoryModule::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 641–649

```
643 Возвращает MakeShared<T>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , FSimulationModuleTypeContainer::GetStaticSimType<T>().ToString() #endif )
```

<a id="sym-1420154"></a>

## Chaos::FSpringTrace::TraceDir

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 19 · function

```
FVector Chaos::FSpringTrace::TraceDir()
```

AST · строки 19–23

```
21 Объявляет — FVector Dir(End - Start);
22 Возвращает Dir.FVector::GetSafeNormal()
```

<a id="sym-1420155"></a>

## Chaos::FSpringTrace::Length

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 25 · function

```
float Chaos::FSpringTrace::Length()
```

AST · строки 25–29

```
27 Объявляет — FVector Dir(End - Start);
28 Возвращает Dir.Size()
```

<a id="sym-1420156"></a>

## Chaos::FSuspensionTargetPoint::FSuspensionTargetPoint

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 35 · function

```
Chaos::FSuspensionTargetPoint::FSuspensionTargetPoint()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1420157"></a>

## Chaos::FSuspensionTargetPoint::FSuspensionTargetPoint

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 37 · function

```
Chaos::FSuspensionTargetPoint::FSuspensionTargetPoint(const FVector & InTargetPosition,const FVector & InImpactNormal,const float InHitDistance,const bool bInWheelInContact,const TEnumAsByte<EPhysicalSurface> InSurfaceType,IPhysicsProxyBase * InHitProxy)
```

AST · строки 37–44

```
38 Инициализирует — : TargetPosition(InTargetPosition) , ImpactNormal(InImpactNormal) , HitDistance(InHitDistance) , bWheelInContact(bInWheelInContact) , SurfaceType(InSurfaceType) , HitProxy(InHitProxy)
44 Пустое тело функции.
```

<a id="sym-1420158"></a>

## Chaos::FSuspensionBaseInterface::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 61 · prototype

```
Chaos::FSuspensionBaseInterface::DEFINE_CHAOSSIMTYPENAME(FSuspensionBaseInterface)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420159"></a>

## Chaos::FSuspensionBaseInterface::FSuspensionBaseInterface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 62 · function

```
Chaos::FSuspensionBaseInterface::FSuspensionBaseInterface()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1420160"></a>

## Chaos::FSuspensionBaseInterface::~FSuspensionBaseInterface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 64 · prototype

```
Chaos::FSuspensionBaseInterface::~FSuspensionBaseInterface()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420161"></a>

## Chaos::FSuspensionBaseInterface::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 66 · prototype

```
UE_API bool Chaos::FSuspensionBaseInterface::IsBehaviourType(eSimModuleTypeFlags InType) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419640)

<a id="sym-1420162"></a>

## Chaos::FSuspensionBaseInterface::GetMaxSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 68 · prototype

```
float Chaos::FSuspensionBaseInterface::GetMaxSpringLength() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420163"></a>

## Chaos::FSuspensionBaseInterface::GetSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 70 · prototype

```
float Chaos::FSuspensionBaseInterface::GetSpringLength() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420164"></a>

## Chaos::FSuspensionBaseInterface::SetSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 71 · prototype

```
void Chaos::FSuspensionBaseInterface::SetSpringLength(float InLength,float WheelRadius)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420165"></a>

## Chaos::FSuspensionBaseInterface::GetWorldTraceEndpoints

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 72 · prototype

```
UE_API void Chaos::FSuspensionBaseInterface::GetWorldTraceEndpoints(float DeltaSeconds,const FTransform & BodyTransform,const FVector & Velocity,float WheelRadius,FSpringTrace & OutTrace) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420166"></a>

## Chaos::FSuspensionBaseInterface::SetTargetPoint

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 73 · prototype

```
UE_API void Chaos::FSuspensionBaseInterface::SetTargetPoint(const FSuspensionTargetPoint & InTargetPoint)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419641)

<a id="sym-1420167"></a>

## Chaos::FSuspensionBaseInterface::GetTargetPoint

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 74 · function

```
const FSuspensionTargetPoint & Chaos::FSuspensionBaseInterface::GetTargetPoint() const
```

Границы Ctags · строки 74–74

```
74 Возвращает TargetPoint
```

<a id="sym-1420168"></a>

## Chaos::FSuspensionBaseInterface::IsWheelInContact

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 75 · function

```
bool Chaos::FSuspensionBaseInterface::IsWheelInContact() const
```

AST · строки 75–75

```
75 Возвращает TargetPoint.bWheelInContact
```

<a id="sym-1420169"></a>

## Chaos::FSuspensionBaseInterface::SetWheelSimTreeIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 77 · function

```
void Chaos::FSuspensionBaseInterface::SetWheelSimTreeIndex(int WheelTreeIndexIn)
```

Выполняет присваивание WheelSimTreeIndex из WheelTreeIndexIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в WheelSimTreeIndex значение WheelTreeIndexIn
```

<a id="sym-1420170"></a>

## Chaos::FSuspensionBaseInterface::GetWheelSimTreeIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 78 · function

```
int Chaos::FSuspensionBaseInterface::GetWheelSimTreeIndex() const
```

AST · строки 78–78

```
78 Возвращает WheelSimTreeIndex
```

<a id="sym-1420171"></a>

## Chaos::FSuspensionBaseInterface::GetSurfaceType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 80 · function

```
TEnumAsByte<EPhysicalSurface> Chaos::FSuspensionBaseInterface::GetSurfaceType() const
```

AST · строки 80–80

```
80 Возвращает TargetPoint.SurfaceType
```

<a id="sym-1420172"></a>

## Chaos::FSuspensionBaseInterface::SetImpactNormal

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 82 · function

```
void Chaos::FSuspensionBaseInterface::SetImpactNormal(const FVector & NewValue)
```

Выполняет присваивание TargetPoint.ImpactNormal из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в TargetPoint.ImpactNormal значение NewValue
```

<a id="sym-1420173"></a>

## Chaos::FSuspensionBaseInterface::GetImpactNormal

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 83 · function

```
const FVector & Chaos::FSuspensionBaseInterface::GetImpactNormal() const
```

Границы Ctags · строки 83–83

```
83 Возвращает TargetPoint.ImpactNormal
```

<a id="sym-1420174"></a>

## Chaos::FSuspensionBaseInterface::SetHitDistance

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 85 · function

```
void Chaos::FSuspensionBaseInterface::SetHitDistance(const float NewValue)
```

Выполняет присваивание TargetPoint.HitDistance из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в TargetPoint.HitDistance значение NewValue
```

<a id="sym-1420175"></a>

## Chaos::FSuspensionBaseInterface::GetHitDistance

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 86 · function

```
float Chaos::FSuspensionBaseInterface::GetHitDistance() const
```

AST · строки 86–86

```
86 Возвращает TargetPoint.HitDistance
```

<a id="sym-1420176"></a>

## Chaos::FSuspensionBaseInterface::SetTargetPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 88 · function

```
void Chaos::FSuspensionBaseInterface::SetTargetPosition(const FVector & NewValue)
```

Выполняет присваивание TargetPoint.TargetPosition из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в TargetPoint.TargetPosition значение NewValue
```

<a id="sym-1420177"></a>

## Chaos::FSuspensionBaseInterface::GetTargetPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 89 · function

```
const FVector & Chaos::FSuspensionBaseInterface::GetTargetPosition() const
```

Границы Ctags · строки 89–89

```
89 Возвращает TargetPoint.TargetPosition
```

<a id="sym-1420178"></a>

## Chaos::FSuspensionBaseInterface::SetHitProxy

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 91 · function

```
void Chaos::FSuspensionBaseInterface::SetHitProxy(IPhysicsProxyBase * NewValue)
```

Выполняет присваивание TargetPoint.HitProxy из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в TargetPoint.HitProxy значение NewValue
```

<a id="sym-1420179"></a>

## Chaos::FSuspensionBaseInterface::GetHitProxy

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 92 · function

```
const IPhysicsProxyBase * Chaos::FSuspensionBaseInterface::GetHitProxy() const
```

AST · строки 92–92

```
92 Возвращает TargetPoint.HitProxy
```

<a id="sym-1420180"></a>

## Chaos::FSuspensionBaseInterface::GetHitProxy

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SuspensionBaseInterface.h, строка 93 · function

```
IPhysicsProxyBase * Chaos::FSuspensionBaseInterface::GetHitProxy()
```

AST · строки 93–93

```
93 Возвращает TargetPoint.HitProxy
```

<a id="sym-1420181"></a>

## Chaos::FThrusterSettings::FThrusterSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 20 · function

```
Chaos::FThrusterSettings::FThrusterSettings()
```

AST · строки 20–32

```
21 Инициализирует — : MaxThrustForce(0) , ForceAxis(FVector(1.0f, 0.0f, 0.0f)) , SteeringAxis(FVector(0.0f, 0.0f, 1.0f)) , ForceOffset(FVector::ZeroVector) , MaxSteeringAngle(0) , SteeringForceEffect(1.0f) , BoostMultiplier(2.0f) , MaxSpeed(125.0f) , SteeringEnabled(false)
30 Пустое тело функции.
```

<a id="sym-1420182"></a>

## Chaos::FThrusterSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 52 · prototype

```
Chaos::FThrusterSimModule::DEFINE_CHAOSSIMTYPENAME(FThrusterSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420183"></a>

## Chaos::FThrusterSimModule::FThrusterSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 53 · prototype

```
UE_API Chaos::FThrusterSimModule::FThrusterSimModule(const FThrusterSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419642)

<a id="sym-1420184"></a>

## Chaos::FThrusterSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 55 · function

```
TSharedPtr<FModuleNetData> Chaos::FThrusterSimModule::GenerateNetData(const int32 NodeArrayIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-1420185"></a>

## Chaos::FThrusterSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 57 · function

```
const FString Chaos::FThrusterSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Thruster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("Thruster")
```

<a id="sym-1420186"></a>

## Chaos::FThrusterSimModule::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 59 · function

```
bool Chaos::FThrusterSimModule::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 59–59

```
59 Возвращает (InType & NonFunctional)
```

<a id="sym-1420187"></a>

## Chaos::FThrusterSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 61 · prototype

```
UE_API void Chaos::FThrusterSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419643)

<a id="sym-1420188"></a>

## Chaos::FThrusterSimModule::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 63 · prototype

```
UE_API void Chaos::FThrusterSimModule::Animate()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419644)

<a id="sym-1420189"></a>

## Chaos::FThrusterSimModule::GetSteerAngleDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ThrusterModule.h, строка 65 · function

```
float Chaos::FThrusterSimModule::GetSteerAngleDegrees() const
```

AST · строки 65–65

```
65 Возвращает SteerAngleDegrees
```

<a id="sym-1420190"></a>

## Chaos::FTorqueSimModuleData::FTorqueSimModuleData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 19 · function

```
Chaos::FTorqueSimModuleData::FTorqueSimModuleData(int NodeArrayIndex,const FString & InDebugString)
```

AST · строки 19–19

```
19 Инициализирует — : FModuleNetData(NodeArrayIndex, InDebugString)
19 Пустое тело функции.
```

<a id="sym-1420191"></a>

## Chaos::FTorqueSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 24 · prototype

```
UE_API void Chaos::FTorqueSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419647)

<a id="sym-1420192"></a>

## Chaos::FTorqueSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 26 · prototype

```
UE_API void Chaos::FTorqueSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419648)

<a id="sym-1420193"></a>

## Chaos::FTorqueSimModuleData::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 28 · function

```
void Chaos::FTorqueSimModuleData::Serialize(FArchive & Ar)
```

AST · строки 28–35

```
30 Операция — Ar << AngularVelocity
31 Операция — Ar << AngularPosition
32 Операция — Ar << DriveTorque
33 Операция — Ar << LoadTorque
34 Операция — Ar << BrakingTorque
```

<a id="sym-1420194"></a>

## Chaos::FTorqueSimModuleData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 37 · prototype

```
UE_API void Chaos::FTorqueSimModuleData::Lerp(const float LerpFactor,const FModuleNetData & Min,const FModuleNetData & Max)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419649)

<a id="sym-1420195"></a>

## Chaos::FTorqueSimModuleData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 40 · prototype

```
UE_API FString Chaos::FTorqueSimModuleData::ToString() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419650)

<a id="sym-1420196"></a>

## Chaos::FTorqueSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 56 · prototype

```
Chaos::FTorqueSimModule::DEFINE_CHAOSSIMTYPENAME(FTorqueSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420197"></a>

## Chaos::FTorqueSimModule::FTorqueSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 57 · function

```
Chaos::FTorqueSimModule::FTorqueSimModule()
```

AST · строки 57–64

```
58 Инициализирует — : DriveTorque(0.f) , LoadTorque(0.f) , BrakingTorque(0.f) , AngularVelocity(0.f) , AngularPosition(0.0f)
63 Пустое тело функции.
```

<a id="sym-1420198"></a>

## Chaos::FTorqueSimModule::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 69 · function

```
bool Chaos::FTorqueSimModule::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 69–69

```
69 Возвращает (InType & TorqueBased)
```

<a id="sym-1420199"></a>

## Chaos::FTorqueSimModule::SetDriveTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 71 · function

```
void Chaos::FTorqueSimModule::SetDriveTorque(float TorqueIn)
```

Выполняет присваивание DriveTorque из TorqueIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в DriveTorque значение TorqueIn
```

<a id="sym-1420200"></a>

## Chaos::FTorqueSimModule::GetDriveTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 72 · function

```
float Chaos::FTorqueSimModule::GetDriveTorque() const
```

AST · строки 72–72

```
72 Возвращает DriveTorque
```

<a id="sym-1420201"></a>

## Chaos::FTorqueSimModule::SetLoadTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 74 · function

```
void Chaos::FTorqueSimModule::SetLoadTorque(float TorqueIn)
```

Выполняет присваивание LoadTorque из TorqueIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в LoadTorque значение TorqueIn
```

<a id="sym-1420202"></a>

## Chaos::FTorqueSimModule::GetLoadTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 75 · function

```
float Chaos::FTorqueSimModule::GetLoadTorque() const
```

AST · строки 75–75

```
75 Возвращает LoadTorque
```

<a id="sym-1420203"></a>

## Chaos::FTorqueSimModule::SetBrakingTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 77 · function

```
void Chaos::FTorqueSimModule::SetBrakingTorque(float TorqueIn)
```

AST · строки 77–77

```
77 Вызывает ensure(TorqueIn >= 0.0f)
77 Записывает в BrakingTorque значение TorqueIn
```

<a id="sym-1420204"></a>

## Chaos::FTorqueSimModule::GetBrakingTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 78 · function

```
float Chaos::FTorqueSimModule::GetBrakingTorque() const
```

AST · строки 78–78

```
78 Возвращает BrakingTorque
```

<a id="sym-1420205"></a>

## Chaos::FTorqueSimModule::SetAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 80 · function

```
void Chaos::FTorqueSimModule::SetAngularVelocity(float AngularVelocityIn)
```

Выполняет присваивание AngularVelocity из AngularVelocityIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в AngularVelocity значение AngularVelocityIn
```

<a id="sym-1420206"></a>

## Chaos::FTorqueSimModule::GetAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 81 · function

```
float Chaos::FTorqueSimModule::GetAngularVelocity() const
```

AST · строки 81–81

```
81 Возвращает AngularVelocity
```

<a id="sym-1420207"></a>

## Chaos::FTorqueSimModule::AddAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 83 · function

```
void Chaos::FTorqueSimModule::AddAngularVelocity(float AngularVelocityIn)
```

AST · строки 83–83

```
83 Обновляет AngularVelocity операцией += с AngularVelocityIn
```

<a id="sym-1420208"></a>

## Chaos::FTorqueSimModule::SetAngularPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 85 · function

```
void Chaos::FTorqueSimModule::SetAngularPosition(float AngularPositionIn)
```

Выполняет присваивание AngularPosition из AngularPositionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в AngularPosition значение AngularPositionIn
```

<a id="sym-1420209"></a>

## Chaos::FTorqueSimModule::GetAngularPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 86 · function

```
float Chaos::FTorqueSimModule::GetAngularPosition() const
```

AST · строки 86–86

```
86 Возвращает AngularPosition
```

<a id="sym-1420210"></a>

## Chaos::FTorqueSimModule::SetRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 88 · function

```
void Chaos::FTorqueSimModule::SetRPM(float InRPM)
```

AST · строки 88–88

```
88 Записывает в AngularVelocity значение RPMToOmega(InRPM)
```

<a id="sym-1420211"></a>

## Chaos::FTorqueSimModule::GetRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 89 · function

```
float Chaos::FTorqueSimModule::GetRPM() const
```

Возвращает результат OmegaToRPM с аргументами AngularVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает OmegaToRPM(AngularVelocity)
```

<a id="sym-1420212"></a>

## Chaos::FTorqueSimModule::TransmitTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 94 · prototype

```
UE_API void Chaos::FTorqueSimModule::TransmitTorque(const FSimModuleTree & BlockSystem,float PushedTorque,float BrakeTorque=0.f,float GearingRatio=1.0f,float ClutchSlip=1.0f)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419645)

Комментарий исходника

```
Transmit torque between this module and its Parent and Children. DriveTorque passed down to children, LoadTorque passed from child to parent
```

<a id="sym-1420213"></a>

## Chaos::FTorqueSimModule::IntegrateAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 99 · prototype

```
UE_API void Chaos::FTorqueSimModule::IntegrateAngularVelocity(float DeltaTime,float Inertia,float MaxRotationVel=MAX_FLT)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419646)

Комментарий исходника

```
Integrate angular velocity using specified DeltaTime & Inertia value, Note the inertia should be the combined inertia of all the connected pieces otherwise things will rotate at different rates
```

<a id="sym-1420214"></a>

## Chaos::FTorqueSimModule::CastToTorqueInterface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 104 · function

```
FTorqueSimModule * Chaos::FTorqueSimModule::CastToTorqueInterface(ISimulationModuleBase * SimModule)
```

AST · строки 104–112

```
106 Если (SimModule && SimModule->IsBehaviourType(eSimModuleTypeFlags::TorqueBased))
108   Возвращает static_cast<FTorqueSimModule*>(SimModule)
111 Возвращает nullptr
```

<a id="sym-1420215"></a>

## Chaos::FWheelBaseInterface::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 126 · prototype

```
Chaos::FWheelBaseInterface::DEFINE_CHAOSSIMTYPENAME(FWheelBaseInterface)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420216"></a>

## Chaos::FWheelBaseInterface::FWheelBaseInterface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 128 · function

```
Chaos::FWheelBaseInterface::FWheelBaseInterface()
```

AST · строки 128–132

```
129 Инициализирует — : SuspensionSimTreeIndex(ISimulationModuleBase::INVALID_IDX) , SurfaceFriction(1.0f) , ForceIntoSurface(0.0f)
132 Пустое тело функции.
```

<a id="sym-1420217"></a>

## Chaos::FWheelBaseInterface::SetSuspensionSimTreeIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 134 · function

```
void Chaos::FWheelBaseInterface::SetSuspensionSimTreeIndex(int IndexIn)
```

Выполняет присваивание SuspensionSimTreeIndex из IndexIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в SuspensionSimTreeIndex значение IndexIn
```

<a id="sym-1420218"></a>

## Chaos::FWheelBaseInterface::GetSuspensionSimTreeIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 135 · function

```
int Chaos::FWheelBaseInterface::GetSuspensionSimTreeIndex() const
```

AST · строки 135–135

```
135 Возвращает SuspensionSimTreeIndex
```

<a id="sym-1420219"></a>

## Chaos::FWheelBaseInterface::SetSurfaceFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 136 · function

```
void Chaos::FWheelBaseInterface::SetSurfaceFriction(float FrictionIn)
```

Выполняет присваивание SurfaceFriction из FrictionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в SurfaceFriction значение FrictionIn
```

<a id="sym-1420220"></a>

## Chaos::FWheelBaseInterface::SetForceIntoSurface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 137 · function

```
void Chaos::FWheelBaseInterface::SetForceIntoSurface(float ForceIntoSurfaceIn)
```

Выполняет присваивание ForceIntoSurface из ForceIntoSurfaceIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в ForceIntoSurface значение ForceIntoSurfaceIn
```

<a id="sym-1420221"></a>

## Chaos::FWheelBaseInterface::GetForceIntoSurface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 138 · function

```
float Chaos::FWheelBaseInterface::GetForceIntoSurface() const
```

AST · строки 138–138

```
138 Возвращает ForceIntoSurface
```

<a id="sym-1420222"></a>

## Chaos::FWheelBaseInterface::GetSurfaceFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 139 · function

```
float Chaos::FWheelBaseInterface::GetSurfaceFriction() const
```

AST · строки 139–139

```
139 Возвращает SurfaceFriction
```

<a id="sym-1420223"></a>

## Chaos::FWheelBaseInterface::SetGroundInteraction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 140 · function

```
void Chaos::FWheelBaseInterface::SetGroundInteraction(Chaos::FPBDRigidParticleHandle * GroundParticleIn,const FVector & ImpactPointIn,const FVector & ImpactNormalIn)
```

AST · строки 140–145

```
142 Записывает в GroundBody значение GroundParticleIn
143 Записывает в ImpactPoint значение ImpactPointIn
144 Записывает в ImpactNormal значение ImpactNormalIn
```

<a id="sym-1420224"></a>

## Chaos::FWheelBaseInterface::GetGroundBody

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 147 · function

```
Chaos::FPBDRigidParticleHandle * Chaos::FWheelBaseInterface::GetGroundBody() const
```

AST · строки 147–147

```
147 Возвращает GroundBody
```

<a id="sym-1420225"></a>

## Chaos::FWheelBaseInterface::ClearGroundBody

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 148 · function

```
void Chaos::FWheelBaseInterface::ClearGroundBody()
```

Выполняет присваивание GroundBody из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в GroundBody значение nullptr
```

<a id="sym-1420226"></a>

## Chaos::FWheelBaseInterface::GetImpactPoint

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 149 · function

```
FVector Chaos::FWheelBaseInterface::GetImpactPoint() const
```

AST · строки 149–149

```
149 Возвращает ImpactPoint
```

<a id="sym-1420227"></a>

## Chaos::FWheelBaseInterface::GetImpactNormal

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 150 · function

```
FVector Chaos::FWheelBaseInterface::GetImpactNormal() const
```

AST · строки 150–150

```
150 Возвращает ImpactNormal
```

<a id="sym-1420228"></a>

## Chaos::FWheelBaseInterface::GetWheelRadius

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TorqueSimModule.h, строка 151 · prototype

```
float Chaos::FWheelBaseInterface::GetWheelRadius() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420229"></a>

## Chaos::FTransmissionSimModuleData::FTransmissionSimModuleData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 21 · function

```
Chaos::FTransmissionSimModuleData::FTransmissionSimModuleData(int NodeArrayIndex,const FString & InDebugString)
```

AST · строки 21–21

```
21 Инициализирует — : FModuleNetData(NodeArrayIndex, InDebugString)
21 Пустое тело функции.
```

<a id="sym-1420230"></a>

## Chaos::FTransmissionSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 26 · prototype

```
UE_API void Chaos::FTransmissionSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419656)

<a id="sym-1420231"></a>

## Chaos::FTransmissionSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 28 · prototype

```
UE_API void Chaos::FTransmissionSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419657)

<a id="sym-1420232"></a>

## Chaos::FTransmissionSimModuleData::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 30 · function

```
void Chaos::FTransmissionSimModuleData::Serialize(FArchive & Ar)
```

AST · строки 30–35

```
32 Операция — Ar << CurrentGear
33 Операция — Ar << TargetGear
34 Операция — Ar << CurrentGearChangeTime
```

<a id="sym-1420233"></a>

## Chaos::FTransmissionSimModuleData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 37 · prototype

```
UE_API void Chaos::FTransmissionSimModuleData::Lerp(const float LerpFactor,const FModuleNetData & Min,const FModuleNetData & Max)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419658)

<a id="sym-1420234"></a>

## Chaos::FTransmissionSimModuleData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 40 · prototype

```
UE_API FString Chaos::FTransmissionSimModuleData::ToString() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419659)

<a id="sym-1420235"></a>

## Chaos::FGearChangeEvent::FGearChangeEvent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 50 · function

```
Chaos::FGearChangeEvent::FGearChangeEvent(int32 InGear)
```

AST · строки 50–50

```
50 Инициализирует — : ChangedToGear(InGear)
50 Пустое тело функции.
```

<a id="sym-1420236"></a>

## Chaos::FTransmissionOutputData::MakeNewData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 59 · function

```
FSimOutputData * Chaos::FTransmissionOutputData::MakeNewData()
```

Возвращает результат FTransmissionOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает FTransmissionOutputData::MakeNew()
```

<a id="sym-1420237"></a>

## Chaos::FTransmissionOutputData::MakeNew

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 60 · function

```
FSimOutputData * Chaos::FTransmissionOutputData::MakeNew()
```

AST · строки 60–60

```
60 Возвращает new FTransmissionOutputData()
```

<a id="sym-1420238"></a>

## Chaos::FTransmissionOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 62 · prototype

```
UE_API void Chaos::FTransmissionOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419660)

<a id="sym-1420239"></a>

## Chaos::FTransmissionOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 63 · prototype

```
UE_API void Chaos::FTransmissionOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419661)

<a id="sym-1420240"></a>

## Chaos::FTransmissionOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 66 · prototype

```
UE_API FString Chaos::FTransmissionOutputData::ToString()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419662)

<a id="sym-1420241"></a>

## Chaos::FTransmissionSettings::FTransmissionSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 81 · function

```
Chaos::FTransmissionSettings::FTransmissionSettings()
```

AST · строки 81–97

```
82 Инициализирует — : FinalDriveRatio(3.f) , ChangeUpRPM(5000) , ChangeDownRPM(2500) , GearChangeTime(0.5f) , GearHysteresisTime(2.0f) , TransmissionEfficiency(1.f) , TransmissionType(ETransType::AutomaticType) , AutoReverse(true)
91 Вызывает ForwardRatios.Add(2.85f)
92 Вызывает ForwardRatios.Add(2.02f)
93 Вызывает ForwardRatios.Add(1.35f)
94 Вызывает ForwardRatios.Add(1.0f)
96 Вызывает ReverseRatios.Add(2.86f)
```

<a id="sym-1420242"></a>

## Chaos::FTransmissionSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 121 · prototype

```
Chaos::FTransmissionSimModule::DEFINE_CHAOSSIMTYPENAME(FTransmissionSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420243"></a>

## Chaos::FTransmissionSimModule::FTransmissionSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 122 · prototype

```
UE_API Chaos::FTransmissionSimModule::FTransmissionSimModule(const FTransmissionSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419651)

<a id="sym-1420244"></a>

## Chaos::FTransmissionSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 124 · function

```
TSharedPtr<FModuleNetData> Chaos::FTransmissionSimModule::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 124–132

```
126 Возвращает MakeShared<FTransmissionSimModuleData>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , GetDebugName() #endif )
```

<a id="sym-1420245"></a>

## Chaos::FTransmissionSimModule::GenerateOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 134 · function

```
FSimOutputData * Chaos::FTransmissionSimModule::GenerateOutputData() const
```

Возвращает результат FTransmissionOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает FTransmissionOutputData::MakeNew()
```

<a id="sym-1420246"></a>

## Chaos::FTransmissionSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 139 · function

```
const FString Chaos::FTransmissionSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Transmission". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает TEXT("Transmission")
```

<a id="sym-1420247"></a>

## Chaos::FTransmissionSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 141 · prototype

```
UE_API bool Chaos::FTransmissionSimModule::GetDebugString(FString & StringOut) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419655)

<a id="sym-1420248"></a>

## Chaos::FTransmissionSimModule::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 143 · function

```
bool Chaos::FTransmissionSimModule::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 143–143

```
143 Возвращает FTorqueSimModule::IsBehaviourType(InType) || (InType & Velocity)
```

<a id="sym-1420249"></a>

## Chaos::FTransmissionSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 145 · prototype

```
UE_API void Chaos::FTransmissionSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419652)

<a id="sym-1420250"></a>

## Chaos::FTransmissionSimModule::SetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 152 · prototype

```
UE_API void Chaos::FTransmissionSimModule::SetGear(int32 InGear,bool Immediate=false)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419654)

Комментарий исходника

```
set the target gear number to change to, can change gear immediately if specified
 i.e. rather than waiting for the gear change time to elapse
```

<a id="sym-1420251"></a>

## Chaos::FTransmissionSimModule::GetGearRatio

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 155 · prototype

```
UE_API float Chaos::FTransmissionSimModule::GetGearRatio(int32 InGear) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419653)

Комментарий исходника

```
Get the final combined gear ratio for the specified gear (reverse gears < 0, neutral 0, forward gears > 0)
```

<a id="sym-1420252"></a>

## Chaos::FTransmissionSimModule::ChangeUp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 158 · function

```
void Chaos::FTransmissionSimModule::ChangeUp()
```

Передаёт управление SetGear с аргументами TargetGear + 1. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает SetGear(TargetGear + 1)
```

<a id="sym-1420253"></a>

## Chaos::FTransmissionSimModule::ChangeDown

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 164 · function

```
void Chaos::FTransmissionSimModule::ChangeDown()
```

Передаёт управление SetGear с аргументами TargetGear - 1. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает SetGear(TargetGear - 1)
```

<a id="sym-1420254"></a>

## Chaos::FTransmissionSimModule::IsCurrentlyChangingGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 170 · function

```
bool Chaos::FTransmissionSimModule::IsCurrentlyChangingGear() const
```

Результат определяет оператор != для левого операнда CurrentGear и правого операнда TargetGear.

AST · строки 170–173

```
172 Возвращает CurrentGear != TargetGear
```

<a id="sym-1420255"></a>

## Chaos::FTransmissionSimModule::CorrectGearInputRange

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 175 · function

```
void Chaos::FTransmissionSimModule::CorrectGearInputRange(int32 & GearIndexInOut) const
```

AST · строки 175–178

```
177 Записывает в GearIndexInOut значение FMath::Clamp(GearIndexInOut, -Setup().ReverseRatios.Num(), Setup().ForwardRatios.Num())
```

<a id="sym-1420256"></a>

## Chaos::FTransmissionSimModule::GetCurrentGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 180 · function

```
int32 Chaos::FTransmissionSimModule::GetCurrentGear()
```

AST · строки 180–180

```
180 Возвращает CurrentGear
```

<a id="sym-1420257"></a>

## Chaos::FTransmissionSimModule::GetTargetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 181 · function

```
int32 Chaos::FTransmissionSimModule::GetTargetGear()
```

AST · строки 181–181

```
181 Возвращает TargetGear
```

<a id="sym-1420258"></a>

## Chaos::FTransmissionSimFactory::FTransmissionSimFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/TransmissionModule.h, строка 200 · function

```
Chaos::FTransmissionSimFactory::FTransmissionSimFactory()
```

AST · строки 200–200

```
200 Инициализирует — : FSimFactoryModule(TEXT("TransmissionSimFactory"))
200 Пустое тело функции.
```

<a id="sym-1420259"></a>

## FVehicleBlackboard::BlackboardObject::ObjectContainer::ObjectContainer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 32 · function

```
FVehicleBlackboard::BlackboardObject::ObjectContainer::ObjectContainer(const T & t)
```

AST · строки 32–32

```
32 Инициализирует — : Object(t)
32 Пустое тело функции.
```

<a id="sym-1420260"></a>

## FVehicleBlackboard::BlackboardObject::ObjectContainer::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 34 · function

```
const T & FVehicleBlackboard::BlackboardObject::ObjectContainer::Get()
```

Границы Ctags · строки 34–34

```
34 Возвращает Object
```

<a id="sym-1420261"></a>

## FVehicleBlackboard::BlackboardObject::ObjectContainer::GetMutable

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 35 · function

```
T & FVehicleBlackboard::BlackboardObject::ObjectContainer::GetMutable()
```

Границы Ctags · строки 35–35

```
35 Возвращает Object
```

<a id="sym-1420262"></a>

## FVehicleBlackboard::BlackboardObject::BlackboardObject

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 44 · function

```
FVehicleBlackboard::BlackboardObject::BlackboardObject(const T & obj)
```

AST · строки 44–44

```
44 Инициализирует — : ContainerPtr(MakeShared<ObjectContainer<T>>(obj))
44 Пустое тело функции.
```

<a id="sym-1420263"></a>

## FVehicleBlackboard::BlackboardObject::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 47 · function

```
const T & FVehicleBlackboard::BlackboardObject::Get() const
```

Границы Ctags · строки 47–51

```
49 Объявляет — ObjectContainer<T>* TypedContainer = static_cast<ObjectContainer<T>*>(ContainerPtr.Get());
50 Возвращает TypedContainer->Get()
```

<a id="sym-1420264"></a>

## FVehicleBlackboard::BlackboardObject::GetMutable

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 54 · function

```
T & FVehicleBlackboard::BlackboardObject::GetMutable() const
```

Границы Ctags · строки 54–58

```
56 Объявляет — ObjectContainer<T>* TypedContainer = static_cast<ObjectContainer<T>*>(ContainerPtr.Get());
57 Возвращает TypedContainer->GetMutable()
```

<a id="sym-1420265"></a>

## FVehicleBlackboard::TryGet

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 73 · function

```
bool FVehicleBlackboard::TryGet(FName ObjName,T & OutFoundValue) const
```

AST · строки 73–82

```
75 Если (const TSharedPtr<BlackboardObject>* ExistingObject = ObjectsByName.Find(ObjName))
77   Записывает в OutFoundValue значение ExistingObject->Get()->Get<T>()
78   Возвращает true
81 Возвращает false
```

<a id="sym-1420266"></a>

## FVehicleBlackboard::Contains

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 85 · function

```
bool FVehicleBlackboard::Contains(FName ObjName)
```

Возвращает результат ObjectsByName.Contains с аргументами ObjName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает ObjectsByName.Contains(ObjName)
```

<a id="sym-1420267"></a>

## FVehicleBlackboard::Set

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 92 · function

```
void FVehicleBlackboard::Set(FName ObjName,T Obj)
```

AST · строки 92–95

```
94 Вызывает ObjectsByName.Emplace(ObjName, MakeShared<BlackboardObject>(Obj))
```

<a id="sym-1420268"></a>

## FVehicleBlackboard::Invalidate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 98 · prototype

```
UE_API void FVehicleBlackboard::Invalidate(FName ObjName)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419663)

Комментарий исходника

```
Invalidate an object by name
```

<a id="sym-1420269"></a>

## FVehicleBlackboard::Invalidate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 101 · prototype

```
UE_API void FVehicleBlackboard::Invalidate(EInvalidationReason Reason)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419664)

Комментарий исходника

```
Invalidate all objects that can be affected by a particular circumstance (such as a rollback)
```

<a id="sym-1420270"></a>

## FVehicleBlackboard::InvalidateAll

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/VehicleBlackboard.h, строка 104 · function

```
void FVehicleBlackboard::InvalidateAll()
```

Передаёт управление Invalidate с аргументами EInvalidationReason::FullReset. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает Invalidate(EInvalidationReason::FullReset)
```

<a id="sym-1420271"></a>

## Chaos::FWheelSimModuleData::FWheelSimModuleData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 21 · function

```
Chaos::FWheelSimModuleData::FWheelSimModuleData(int NodeArrayIndex,const FString & InDebugString)
```

AST · строки 21–21

```
21 Инициализирует — : FTorqueSimModuleData(NodeArrayIndex, InDebugString)
21 Пустое тело функции.
```

<a id="sym-1420272"></a>

## Chaos::FWheelSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 26 · function

```
void Chaos::FWheelSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

AST · строки 26–30

```
28 Вызывает check(SimModule->IsSimType<class FWheelSimModule>())
29 Вызывает FTorqueSimModuleData::FillSimState(SimModule)
```

<a id="sym-1420273"></a>

## Chaos::FWheelSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 32 · function

```
void Chaos::FWheelSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

AST · строки 32–36

```
34 Вызывает check(SimModule->IsSimType<class FWheelSimModule>())
35 Вызывает FTorqueSimModuleData::FillNetState(SimModule)
```

<a id="sym-1420274"></a>

## Chaos::FWheelTouchChangeEvent::FWheelTouchChangeEvent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 42 · function

```
Chaos::FWheelTouchChangeEvent::FWheelTouchChangeEvent(bool IsInContact)
```

AST · строки 42–42

```
42 Инициализирует — : bIsInContact(IsInContact)
42 Пустое тело функции.
```

<a id="sym-1420275"></a>

## Chaos::FWheelOutputData::MakeNewData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 51 · function

```
FSimOutputData * Chaos::FWheelOutputData::MakeNewData()
```

Возвращает результат FWheelOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FWheelOutputData::MakeNew()
```

<a id="sym-1420276"></a>

## Chaos::FWheelOutputData::MakeNew

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 52 · function

```
FSimOutputData * Chaos::FWheelOutputData::MakeNew()
```

AST · строки 52–52

```
52 Возвращает new FWheelOutputData()
```

<a id="sym-1420277"></a>

## Chaos::FWheelOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 54 · prototype

```
UE_API void Chaos::FWheelOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419669)

<a id="sym-1420278"></a>

## Chaos::FWheelOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 55 · prototype

```
UE_API void Chaos::FWheelOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419670)

<a id="sym-1420279"></a>

## Chaos::FWheelOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 58 · prototype

```
UE_API FString Chaos::FWheelOutputData::ToString()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419671)

<a id="sym-1420280"></a>

## Chaos::FWheelSettings::FWheelSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 73 · function

```
Chaos::FWheelSettings::FWheelSettings()
```

AST · строки 73–98

```
74 Инициализирует — : Radius(30.0f) , Width(20.0f) , WheelInertia(100.0f) , FrictionMultiplier(3.0f) , LateralSlipGraphMultiplier(1.0f) , CorneringStiffness(1000.0f) , SlipAngleLimit(8.0f) , SlipModifier(0.9f) , ABSEnabled(true) , TractionControlEnabled(true) , SteeringEnabled(false) , HandbrakeEnabled(false) , AutoHandbrakeEnabled(false) , AutoHandbrakeVelocityThreshold(10.0f) , MaxSteeringAngle(45) , MaxBrakeTorque(4000) , HandbrakeTorque(3000) , MaxRotationVel(100.0f) , Axis(EWheelAxis::X) , ReverseDirection(false) , ForceOffset(FVector::ZeroVector)
97 Пустое тело функции.
```

<a id="sym-1420281"></a>

## Chaos::FWheelSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 133 · prototype

```
Chaos::FWheelSimModule::DEFINE_CHAOSSIMTYPENAME(FWheelSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1420282"></a>

## Chaos::FWheelSimModule::FWheelSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 134 · prototype

```
UE_API Chaos::FWheelSimModule::FWheelSimModule(const FWheelSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419665)

<a id="sym-1420283"></a>

## Chaos::FWheelSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 136 · function

```
TSharedPtr<FModuleNetData> Chaos::FWheelSimModule::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 136–144

```
138 Возвращает MakeShared<FWheelSimModuleData>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , GetDebugName() #endif )
```

<a id="sym-1420284"></a>

## Chaos::FWheelSimModule::GenerateOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 146 · function

```
FSimOutputData * Chaos::FWheelSimModule::GenerateOutputData() const
```

Возвращает результат FWheelOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FWheelOutputData::MakeNew()
```

<a id="sym-1420285"></a>

## Chaos::FWheelSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 151 · function

```
const FString Chaos::FWheelSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Wheel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает TEXT("Wheel")
```

<a id="sym-1420286"></a>

## Chaos::FWheelSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 153 · prototype

```
UE_API bool Chaos::FWheelSimModule::GetDebugString(FString & StringOut) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419668)

<a id="sym-1420287"></a>

## Chaos::FWheelSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 155 · prototype

```
UE_API void Chaos::FWheelSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419666)

<a id="sym-1420288"></a>

## Chaos::FWheelSimModule::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 157 · prototype

```
UE_API void Chaos::FWheelSimModule::Animate()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419667)

<a id="sym-1420289"></a>

## Chaos::FWheelSimModule::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 159 · function

```
bool Chaos::FWheelSimModule::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 159–159

```
159 Возвращает (InType & TorqueBased) || (InType & Velocity)
```

<a id="sym-1420290"></a>

## Chaos::FWheelSimModule::GetWheelRadius

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 161 · function

```
float Chaos::FWheelSimModule::GetWheelRadius() const
```

AST · строки 161–161

```
161 Возвращает Setup().Radius
```

<a id="sym-1420291"></a>

## Chaos::FWheelSimModule::GetSteerAngleDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 163 · function

```
float Chaos::FWheelSimModule::GetSteerAngleDegrees() const
```

AST · строки 163–163

```
163 Возвращает SteerAngleDegrees
```

<a id="sym-1420292"></a>

## Chaos::FWheelSimModule::GetForceFromFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 165 · function

```
FVector Chaos::FWheelSimModule::GetForceFromFriction() const
```

AST · строки 165–165

```
165 Возвращает ForceFromFriction
```

<a id="sym-1420293"></a>

## Chaos::FWheelSimModule::SetLinearSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 169 · function

```
void Chaos::FWheelSimModule::SetLinearSpeed(float LinearMetersPerSecondIn)
```

AST · строки 169–172

```
171 Вызывает SetAngularVelocity(LinearMetersPerSecondIn / Setup().Radius)
```

<a id="sym-1420294"></a>

## Chaos::FWheelSimModule::GetLinearSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 175 · function

```
float Chaos::FWheelSimModule::GetLinearSpeed()
```

AST · строки 175–178

```
177 Возвращает AngularVelocity * Setup().Radius
```

<a id="sym-1420295"></a>

## Chaos::FWheelSimModule::GetEffectiveRadius

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 181 · function

```
float Chaos::FWheelSimModule::GetEffectiveRadius() const
```

AST · строки 181–184

```
183 Возвращает Setup().Radius
```

<a id="sym-1420296"></a>

## Chaos::FWheelSimFactory::FWheelSimFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/WheelModule.h, строка 208 · function

```
Chaos::FWheelSimFactory::FWheelSimFactory()
```

AST · строки 208–208

```
208 Инициализирует — : FSimFactoryModule(TEXT("WheelSimFactory"))
208 Пустое тело функции.
```

<a id="sym-1420297"></a>

## Chaos::FSimpleWheeledVehicle::FSimpleWheeledVehicle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 38 · function

```
Chaos::FSimpleWheeledVehicle::FSimpleWheeledVehicle()
```

AST · строки 38–46

```
39 Инициализирует — : bSuspensionEnabled(true) , bMechanicalSimEnabled(true) , bWheelFrictionEnabled(true) , NumDrivenWheels(0) , bLegacyWheelFrictionPosition(false)
44 Пустое тело функции.
```

<a id="sym-1420298"></a>

## Chaos::FSimpleWheeledVehicle::~FSimpleWheeledVehicle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 48 · function

```
Chaos::FSimpleWheeledVehicle::~FSimpleWheeledVehicle()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1420299"></a>

## Chaos::FSimpleWheeledVehicle::IsValid

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 57 · function

```
bool Chaos::FSimpleWheeledVehicle::IsValid()
```

AST · строки 57–60

```
59 Возвращает (Transmission.Num() == 1) && (Engine.Num() == 1) && (Aerodynamics.Num() == 1)
```

<a id="sym-1420300"></a>

## Chaos::FSimpleWheeledVehicle::GetEngine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 62 · function

```
FSimpleEngineSim & Chaos::FSimpleWheeledVehicle::GetEngine()
```

Границы Ctags · строки 62–66

```
64 Вызывает check(Engine.Num() == 1)
65 Возвращает Engine[0]
```

<a id="sym-1420301"></a>

## Chaos::FSimpleWheeledVehicle::HasEngine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 68 · function

```
bool Chaos::FSimpleWheeledVehicle::HasEngine() const
```

AST · строки 68–71

```
70 Возвращает (Engine.Num() > 0)
```

<a id="sym-1420302"></a>

## Chaos::FSimpleWheeledVehicle::HasTransmission

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 73 · function

```
bool Chaos::FSimpleWheeledVehicle::HasTransmission() const
```

AST · строки 73–76

```
75 Возвращает (Transmission.Num() > 0)
```

<a id="sym-1420303"></a>

## Chaos::FSimpleWheeledVehicle::HasTorqueControlSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 78 · function

```
bool Chaos::FSimpleWheeledVehicle::HasTorqueControlSetup()
```

AST · строки 78–81

```
80 Возвращает (TorqueControlSim.Num() > 0)
```

<a id="sym-1420304"></a>

## Chaos::FSimpleWheeledVehicle::HasTargetRotationControlSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 83 · function

```
bool Chaos::FSimpleWheeledVehicle::HasTargetRotationControlSetup()
```

AST · строки 83–86

```
85 Возвращает (TargetRotationControlSim.Num() > 0)
```

<a id="sym-1420305"></a>

## Chaos::FSimpleWheeledVehicle::HasStabilizeControlSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 88 · function

```
bool Chaos::FSimpleWheeledVehicle::HasStabilizeControlSetup()
```

AST · строки 88–91

```
90 Возвращает (StabilizeControlSim.Num() > 0)
```

<a id="sym-1420306"></a>

## Chaos::FSimpleWheeledVehicle::GetTransmission

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 94 · function

```
FSimpleTransmissionSim & Chaos::FSimpleWheeledVehicle::GetTransmission()
```

Границы Ctags · строки 94–98

```
96 Вызывает check(Transmission.Num() == 1)
97 Возвращает Transmission[0]
```

<a id="sym-1420307"></a>

## Chaos::FSimpleWheeledVehicle::GetDifferential

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 100 · function

```
FSimpleDifferentialSim & Chaos::FSimpleWheeledVehicle::GetDifferential()
```

Границы Ctags · строки 100–104

```
102 Вызывает check(Differential.Num() == 1)
103 Возвращает Differential[0]
```

<a id="sym-1420308"></a>

## Chaos::FSimpleWheeledVehicle::GetWheel

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 106 · function

```
FSimpleWheelSim & Chaos::FSimpleWheeledVehicle::GetWheel(int WheelIdx)
```

Границы Ctags · строки 106–110

```
108 Вызывает check(WheelIdx < Wheels.Num())
109 Возвращает Wheels[WheelIdx]
```

<a id="sym-1420309"></a>

## Chaos::FSimpleWheeledVehicle::GetSuspension

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 112 · function

```
FSimpleSuspensionSim & Chaos::FSimpleWheeledVehicle::GetSuspension(int WheelIdx)
```

Границы Ctags · строки 112–116

```
114 Вызывает check(WheelIdx < Suspension.Num())
115 Возвращает Suspension[WheelIdx]
```

<a id="sym-1420310"></a>

## Chaos::FSimpleWheeledVehicle::GetSteering

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 118 · function

```
FSimpleSteeringSim & Chaos::FSimpleWheeledVehicle::GetSteering()
```

Границы Ctags · строки 118–122

```
120 Вызывает check(Steering.Num() == 1)
121 Возвращает Steering[0]
```

<a id="sym-1420311"></a>

## Chaos::FSimpleWheeledVehicle::GetAerodynamics

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 124 · function

```
FSimpleAerodynamicsSim & Chaos::FSimpleWheeledVehicle::GetAerodynamics()
```

Границы Ctags · строки 124–128

```
126 Вызывает check(Aerodynamics.Num() == 1)
127 Возвращает Aerodynamics[0]
```

<a id="sym-1420312"></a>

## Chaos::FSimpleWheeledVehicle::GetAerofoil

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 130 · function

```
FAerofoil & Chaos::FSimpleWheeledVehicle::GetAerofoil(int AerofoilIdx)
```

Границы Ctags · строки 130–134

```
132 Вызывает check(AerofoilIdx < Aerofoils.Num())
133 Возвращает Aerofoils[AerofoilIdx]
```

<a id="sym-1420313"></a>

## Chaos::FSimpleWheeledVehicle::GetThruster

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 136 · function

```
FSimpleThrustSim & Chaos::FSimpleWheeledVehicle::GetThruster(int ThrusterIdx)
```

Границы Ctags · строки 136–140

```
138 Вызывает check(ThrusterIdx < Thrusters.Num())
139 Возвращает Thrusters[ThrusterIdx]
```

<a id="sym-1420314"></a>

## Chaos::FSimpleWheeledVehicle::GetTorqueControl

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 142 · function

```
FTorqueControlSim & Chaos::FSimpleWheeledVehicle::GetTorqueControl()
```

Границы Ctags · строки 142–146

```
144 Вызывает check(TorqueControlSim.Num() == 1)
145 Возвращает TorqueControlSim[0]
```

<a id="sym-1420315"></a>

## Chaos::FSimpleWheeledVehicle::GetTargetRotationControl

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 148 · function

```
FTargetRotationControlSim & Chaos::FSimpleWheeledVehicle::GetTargetRotationControl()
```

Границы Ctags · строки 148–152

```
150 Вызывает check(TargetRotationControlSim.Num() == 1)
151 Возвращает TargetRotationControlSim[0]
```

<a id="sym-1420316"></a>

## Chaos::FSimpleWheeledVehicle::GetStabilizeControl

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 154 · function

```
FStabilizeControlSim & Chaos::FSimpleWheeledVehicle::GetStabilizeControl()
```

Границы Ctags · строки 154–158

```
156 Вызывает check(StabilizeControlSim.Num() == 1)
157 Возвращает StabilizeControlSim[0]
```

<a id="sym-1420317"></a>

## Chaos::FSimpleWheeledVehicle::GetAxles

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimpleVehicle.h, строка 160 · function

```
const TArray<FAxleSim> & Chaos::FSimpleWheeledVehicle::GetAxles() const
```

Границы Ctags · строки 160–163

```
162 Возвращает Axles
```

<a id="sym-1420318"></a>

## Chaos::FSimpleSteeringConfig::FSimpleSteeringConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 27 · function

```
Chaos::FSimpleSteeringConfig::FSimpleSteeringConfig()
```

AST · строки 27–32

```
28 Инициализирует — : SteeringType(ESteerType::AngleRatio) , AngleRatio(0.7f) , TrackWidth(1.8f) , WheelBase(3.8f)
32 Пустое тело функции.
```

<a id="sym-1420319"></a>

## Chaos::FAckermannSim::FAckermannSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 49 · prototype

```
Chaos::FAckermannSim::FAckermannSim(const FSimpleSteeringConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419675)

<a id="sym-1420320"></a>

## Chaos::FAckermannSim::GetLeftHingeLocations

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 51 · prototype

```
void Chaos::FAckermannSim::GetLeftHingeLocations(FVector2D & OutC1,FVector2D & OutP,FVector2D & OutC2)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419674)

<a id="sym-1420321"></a>

## Chaos::FAckermannSim::GetRightHingeLocations

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 53 · prototype

```
void Chaos::FAckermannSim::GetRightHingeLocations(FVector2D & OutC1,FVector2D & OutP,FVector2D & OutC2)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419673)

<a id="sym-1420322"></a>

## Chaos::FAckermannSim::CalculateAkermannAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 55 · prototype

```
void Chaos::FAckermannSim::CalculateAkermannAngle(float Input,float & OutSteerLeft,float & OutSteerRight)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419672)

<a id="sym-1420323"></a>

## Chaos::FAckermannSim::GetMaxAckermanAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 57 · function

```
float Chaos::FAckermannSim::GetMaxAckermanAngle()
```

AST · строки 57–60

```
59 Возвращает MaxAckermanAngle
```

<a id="sym-1420324"></a>

## Chaos::FSimpleSteeringSim::FSimpleSteeringSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 81 · function

```
Chaos::FSimpleSteeringSim::FSimpleSteeringSim(const FSimpleSteeringConfig * SetupIn)
```

AST · строки 81–85

```
82 Инициализирует — : TVehicleSystem<FSimpleSteeringConfig>(SetupIn) , Ackermann(SetupIn)
84 Пустое тело функции.
```

<a id="sym-1420325"></a>

## Chaos::FSimpleSteeringSim::GetSteeringFromVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 87 · function

```
float Chaos::FSimpleSteeringSim::GetSteeringFromVelocity(float VelocityMPH)
```

AST · строки 87–90

```
89 Возвращает Setup().SpeedVsSteeringCurve.EvaluateY(VelocityMPH)
```

<a id="sym-1420326"></a>

## Chaos::FSimpleSteeringSim::GetSteeringAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringSystem.h, строка 92 · function

```
float Chaos::FSimpleSteeringSim::GetSteeringAngle(float InNormSteering,float MaxSteeringAngle,float WheelSide)
```

AST · строки 92–127

```
94 Объявляет — float OutSteeringAngle = 0.f;
96 Выбор ветви — switch (Setup().SteeringType)
98   Ветка ESteerType::AngleRatio
100     Объявляет — bool OutsideWheel = (InNormSteering * WheelSide) > 0.f;
101     Записывает в OutSteeringAngle значение InNormSteering * (OutsideWheel ? MaxSteeringAngle : MaxSteeringAngle * Setup().AngleRatio)
104     Выходит из ближайшего цикла или switch — break;
106   Ветка ESteerType::Ackermann
108     Объявляет — float SteerLHS;
108     Объявляет — float SteerRHS;
110     Вызывает Ackermann.CalculateAkermannAngle(-InNormSteering, SteerLHS, SteerRHS)
112     Записывает в OutSteeringAngle значение (WheelSide < 0.0f) ? -SteerLHS : SteerRHS
113     Обновляет OutSteeringAngle операцией *= с (MaxSteeringAngle / Ackermann.GetMaxAckermanAngle())
115     Выходит из ближайшего цикла или switch — break;
117   Ветка default
118   Ветка ESteerType::SingleAngle
120     Записывает в OutSteeringAngle значение MaxSteeringAngle * InNormSteering
122     Выходит из ближайшего цикла или switch — break;
126 Возвращает OutSteeringAngle
```

<a id="sym-1420327"></a>

## Chaos::FSteeringUtility::IntersectTwoCircles

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringUtility.h, строка 27 · function

```
bool Chaos::FSteeringUtility::IntersectTwoCircles(float R1,float R2,float D,FVector2D & OutIntersection)
```

AST · строки 27–46

```
29 Вызывает OutIntersection.Set(0, 0)
32 Если ((D > (R1 + R2)) || (D < (R1 - R2)))
34   Возвращает false
37 Объявляет — float TwoD = D * 2.0f;
38 Объявляет — float R1Sqr = R1 * R1;
39 Объявляет — float R2Sqr = R2 * R2;
40 Объявляет — float DSqr = D * D;
42 Записывает в OutIntersection.X значение (DSqr - R2Sqr + R1Sqr) / TwoD
43 Записывает в OutIntersection.Y значение FMath::Sqrt(4.0f * DSqr * R1Sqr - Sqr(DSqr - R2Sqr + R1Sqr)) / TwoD
45 Возвращает true
```

<a id="sym-1420328"></a>

## Chaos::FSteeringUtility::CalculateAkermannAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringUtility.h, строка 62 · function

```
void Chaos::FSteeringUtility::CalculateAkermannAngle(bool Flip,float Input,FVector2D & C2,float R1,float R2,float & OutSteerAngle,FVector2D & OutC1,FVector2D & OutPt)
```

AST · строки 62–87

```
65 Если (Flip)
67   Записывает в Input значение -Input
70 Вызывает OutC1.Set(0.0f + Input, 0.0f)
72 Объявляет — FVector2D C2RelC1 = C2 - OutC1;
73 Объявляет — float Angle = RadToDeg(FMath::Atan2(C2RelC1.Y, C2RelC1.X));
76 Объявляет — float D = C2RelC1.Size();
78 Объявляет — FVector2D Intersection;
79 Вызывает IntersectTwoCircles(R1, R2, D, Intersection)
80 Записывает в Intersection.Y значение -Intersection.Y
82 Объявляет — FVector2D Arm= Intersection.GetRotated(Angle);
83 Записывает в OutPt значение OutC1 + Arm
85 Объявляет — FVector2D WheelArm = C2 - OutPt;
86 Записывает в OutSteerAngle значение RadToDeg(FMath::Atan2(WheelArm.X, WheelArm.Y))
```

<a id="sym-1420329"></a>

## Chaos::FSteeringUtility::CalculateBetaDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringUtility.h, строка 89 · function

```
float Chaos::FSteeringUtility::CalculateBetaDegrees(float TrackWidth,float WheelBase)
```

AST · строки 89–92

```
91 Возвращает RadToDeg(FMath::Atan2(TrackWidth*0.5f, WheelBase))
```

<a id="sym-1420330"></a>

## Chaos::FSteeringUtility::AkermannSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringUtility.h, строка 93 · function

```
void Chaos::FSteeringUtility::AkermannSetup(float T,float Beta,float R,float & OutH,float & OutS)
```

AST · строки 93–97

```
95 Записывает в OutH значение R * FMath::Cos(DegToRad(Beta))
96 Записывает в OutS значение T - 2.0f * R * FMath::Sin(DegToRad(Beta))
```

<a id="sym-1420331"></a>

## Chaos::FSteeringUtility::CalcJointPositions

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SteeringUtility.h, строка 99 · function

```
void Chaos::FSteeringUtility::CalcJointPositions(float T,float Beta,float R,FVector2D & C1,float & R1,FVector2D & C2,float & R2)
```

AST · строки 99–108

```
101 Объявляет — float H = R * FMath::Cos(DegToRad(Beta));
102 Объявляет — float S = T - 2.0f * R * FMath::Sin(DegToRad(Beta));
104 Вызывает C1.Set(0.f, 0.f)
105 Вызывает C2.Set(T*0.5f, H)
106 Записывает в R1 значение S * 0.5f
107 Записывает в R2 значение R
```

<a id="sym-1420332"></a>

## Chaos::FSimpleSuspensionConfig::FSimpleSuspensionConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 29 · function

```
Chaos::FSimpleSuspensionConfig::FSimpleSuspensionConfig()
```

AST · строки 29–48

```
30 Инициализирует — : SuspensionAxis(FVector(0.f, 0.f, -1.f)) , SuspensionForceOffset(FVector::ZeroVector) , SuspensionMaxRaise(0.f) , SuspensionMaxDrop(0.f) , MaxLength(0.f) , SpringRate(1.f) , SpringPreload(0.5f) , CompressionDamping(0.9f) , ReboundDamping(0.9f) , RestingForce(0.f) , Swaybar(0.5f) , DampingRatio(0.3f) , WheelLoadRatio(1.f) , RaycastSafetyMargin(0.0f) , SuspensionSmoothing(6)
46 Записывает в MaxLength значение FMath::Abs(SuspensionMaxRaise) + FMath::Abs(SuspensionMaxDrop)
47 Записывает в SuspensionSmoothing значение FMath::Clamp(SuspensionSmoothing, 0, NUM_SUS_AVERAGING)
```

<a id="sym-1420333"></a>

## Chaos::FSimpleSuspensionConfig::SetSuspensionMaxRaise

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 50 · function

```
void Chaos::FSimpleSuspensionConfig::SetSuspensionMaxRaise(float InSuspensionMaxRaise)
```

AST · строки 50–54

```
52 Записывает в SuspensionMaxRaise значение InSuspensionMaxRaise
53 Записывает в MaxLength значение FMath::Abs(SuspensionMaxRaise) + FMath::Abs(SuspensionMaxDrop)
```

<a id="sym-1420334"></a>

## Chaos::FSimpleSuspensionConfig::SetSuspensionMaxDrop

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 56 · function

```
void Chaos::FSimpleSuspensionConfig::SetSuspensionMaxDrop(float InSuspensionMaxDrop)
```

AST · строки 56–60

```
58 Записывает в SuspensionMaxDrop значение InSuspensionMaxDrop
59 Записывает в MaxLength значение FMath::Abs(SuspensionMaxRaise) + FMath::Abs(SuspensionMaxDrop)
```

<a id="sym-1420335"></a>

## Chaos::FSuspensionTrace::TraceDir

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 89 · function

```
FVector Chaos::FSuspensionTrace::TraceDir()
```

AST · строки 89–93

```
91 Объявляет — FVector Dir(End - Start);
92 Возвращает Dir.FVector::GetSafeNormal()
```

<a id="sym-1420336"></a>

## Chaos::FSuspensionTrace::Length

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 95 · function

```
float Chaos::FSuspensionTrace::Length()
```

AST · строки 95–99

```
97 Объявляет — FVector Dir(End - Start);
98 Возвращает Dir.Size()
```

<a id="sym-1420337"></a>

## Chaos::FSimpleSuspensionSim::FSimpleSuspensionSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 105 · function

```
Chaos::FSimpleSuspensionSim::FSimpleSuspensionSim(const FSimpleSuspensionConfig * SetupIn)
```

AST · строки 105–119

```
106 Инициализирует — : TVehicleSystem<FSimpleSuspensionConfig>(SetupIn) , DisplacementInput(0.f) , LastDisplacement(0.f) , LocalVelocity(FVector::ZeroVector) , SuspensionForce(0.f) , LocalOffset(FVector::ZeroVector) , SpringDisplacement(0.f) , SpringIndex(0) , LastSpringLength(0.f) , AveragingLength() , AveragingCount(0) , AveragingNum(0)
118 Пустое тело функции.
```

<a id="sym-1420338"></a>

## Chaos::FSimpleSuspensionSim::SetSuspensionLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 124 · function

```
void Chaos::FSimpleSuspensionSim::SetSuspensionLength(float InLength,float WheelRadius)
```

AST · строки 124–129

```
126 Записывает в DisplacementInput значение InLength - Setup().RaycastSafetyMargin - WheelRadius
127 Записывает в DisplacementInput значение FMath::Max(0.f, DisplacementInput)
128 Записывает в SpringDisplacement значение Setup().MaxLength - DisplacementInput
```

<a id="sym-1420339"></a>

## Chaos::FSimpleSuspensionSim::GetNormalizedLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 131 · function

```
float Chaos::FSimpleSuspensionSim::GetNormalizedLength()
```

AST · строки 131–141

```
133 Объявляет — float NormalizedLength = 1.0f;
135 Если (Setup().MaxLength > SMALL_NUMBER)
137   Записывает в NormalizedLength значение DisplacementInput / Setup().MaxLength
139 Записывает в NormalizedLength значение FMath::Max(FMath::Min(NormalizedLength, 1.0f), 0.0f)
140 Возвращает NormalizedLength
```

<a id="sym-1420340"></a>

## Chaos::FSimpleSuspensionSim::SetLocalVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 144 · function

```
void Chaos::FSimpleSuspensionSim::SetLocalVelocity(const FVector & InVelocity)
```

Выполняет присваивание LocalVelocity из InVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в LocalVelocity значение InVelocity
```

<a id="sym-1420341"></a>

## Chaos::FSimpleSuspensionSim::SetLocalVelocityFromWorld

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 149 · function

```
void Chaos::FSimpleSuspensionSim::SetLocalVelocityFromWorld(const FTransform & InWorldTransform,const FVector & InWorldVelocity)
```

AST · строки 149–152

```
151 Записывает в LocalVelocity значение InWorldTransform.InverseTransformVector(InWorldVelocity)
```

<a id="sym-1420342"></a>

## Chaos::FSimpleSuspensionSim::SetLocalRestingPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 154 · function

```
void Chaos::FSimpleSuspensionSim::SetLocalRestingPosition(const FVector & InOffset)
```

Выполняет присваивание LocalOffset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в LocalOffset значение InOffset
```

<a id="sym-1420343"></a>

## Chaos::FSimpleSuspensionSim::SetSpringIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 159 · function

```
void Chaos::FSimpleSuspensionSim::SetSpringIndex(uint32 InIndex)
```

Выполняет присваивание SpringIndex из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в SpringIndex значение InIndex
```

<a id="sym-1420344"></a>

## Chaos::FSimpleSuspensionSim::UpdateWorldRaycastLocation

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 164 · function

```
void Chaos::FSimpleSuspensionSim::UpdateWorldRaycastLocation(const FTransform & BodyTransform,float WheelRadius,FSuspensionTrace & OutTrace)
```

AST · строки 164–172

```
166 Объявляет — FVector LocalDirection = Setup().SuspensionAxis;
167 Объявляет — FVector WorldLocation = BodyTransform.TransformPosition(GetLocalRestingPosition());
168 Объявляет — FVector WorldDirection = BodyTransform.TransformVector(LocalDirection);
170 Записывает в OutTrace.Start значение WorldLocation - WorldDirection * (Setup().SuspensionMaxRaise + Setup().RaycastSafetyMargin)
171 Записывает в OutTrace.End значение WorldLocation + WorldDirection * (Setup().SuspensionMaxDrop + WheelRadius)
```

<a id="sym-1420345"></a>

## Chaos::FSimpleSuspensionSim::GetTraceLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 174 · function

```
float Chaos::FSimpleSuspensionSim::GetTraceLength(float WheelRadius)
```

AST · строки 174–177

```
176 Возвращает Setup().SuspensionMaxRaise + Setup().RaycastSafetyMargin + Setup().SuspensionMaxDrop + WheelRadius
```

<a id="sym-1420346"></a>

## Chaos::FSimpleSuspensionSim::GetSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 181 · prototype

```
float Chaos::FSimpleSuspensionSim::GetSpringLength()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419676)

<a id="sym-1420347"></a>

## Chaos::FSimpleSuspensionSim::GetSuspensionForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 183 · function

```
float Chaos::FSimpleSuspensionSim::GetSuspensionForce() const
```

AST · строки 183–186

```
185 Возвращает SuspensionForce
```

<a id="sym-1420348"></a>

## Chaos::FSimpleSuspensionSim::GetSuspensionForceVector

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 188 · function

```
FVector Chaos::FSimpleSuspensionSim::GetSuspensionForceVector(const FTransform & InTransform)
```

AST · строки 188–192

```
190 Объявляет — FVector LocalDirection(0.f, 0.f, 1.f);
191 Возвращает InTransform.TransformVector(LocalDirection) * SuspensionForce
```

<a id="sym-1420349"></a>

## Chaos::FSimpleSuspensionSim::GetSuspensionOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 194 · function

```
float Chaos::FSimpleSuspensionSim::GetSuspensionOffset()
```

AST · строки 194–197

```
196 Возвращает Setup().SuspensionMaxRaise + GetSpringLength()
```

<a id="sym-1420350"></a>

## Chaos::FSimpleSuspensionSim::GetLocalRestingPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 199 · function

```
const FVector & Chaos::FSimpleSuspensionSim::GetLocalRestingPosition() const
```

Границы Ctags · строки 199–202

```
201 Возвращает LocalOffset
```

<a id="sym-1420351"></a>

## Chaos::FSimpleSuspensionSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 206 · prototype

```
void Chaos::FSimpleSuspensionSim::Simulate(float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419677)

<a id="sym-1420352"></a>

## Chaos::FSimpleSuspensionSim::GetAveragingCount

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 208 · function

```
int32 Chaos::FSimpleSuspensionSim::GetAveragingCount() const
```

AST · строки 208–208

```
208 Возвращает AveragingCount
```

<a id="sym-1420353"></a>

## Chaos::FSimpleSuspensionSim::GetAveragingNum

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 209 · function

```
int32 Chaos::FSimpleSuspensionSim::GetAveragingNum() const
```

AST · строки 209–209

```
209 Возвращает AveragingNum
```

<a id="sym-1420354"></a>

## Chaos::FSimpleSuspensionSim::GetLastSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 210 · function

```
float Chaos::FSimpleSuspensionSim::GetLastSpringLength() const
```

AST · строки 210–210

```
210 Возвращает LastSpringLength
```

<a id="sym-1420355"></a>

## Chaos::FSimpleSuspensionSim::GetLastDisplacement

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 211 · function

```
float Chaos::FSimpleSuspensionSim::GetLastDisplacement() const
```

AST · строки 211–211

```
211 Возвращает LastDisplacement
```

<a id="sym-1420356"></a>

## Chaos::FSimpleSuspensionSim::GetAveragingLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 212 · function

```
float Chaos::FSimpleSuspensionSim::GetAveragingLength(const int32 LengthIndex) const
```

Возвращает результат индексирования AveragingLength значением LengthIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AveragingLength.

AST · строки 212–212

```
212 Возвращает AveragingLength[LengthIndex]
```

<a id="sym-1420357"></a>

## Chaos::FSimpleSuspensionSim::SetAveragingCount

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 214 · function

```
void Chaos::FSimpleSuspensionSim::SetAveragingCount(const int32 InAveragingCount)
```

Выполняет присваивание AveragingCount из InAveragingCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–214

```
214 Записывает в AveragingCount значение InAveragingCount
```

<a id="sym-1420358"></a>

## Chaos::FSimpleSuspensionSim::SetAveragingNum

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 215 · function

```
void Chaos::FSimpleSuspensionSim::SetAveragingNum(const int32 InAveragingNum)
```

Выполняет присваивание AveragingNum из InAveragingNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–215

```
215 Записывает в AveragingNum значение InAveragingNum
```

<a id="sym-1420359"></a>

## Chaos::FSimpleSuspensionSim::SetLastSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 216 · function

```
void Chaos::FSimpleSuspensionSim::SetLastSpringLength(const float InLastSpringLength)
```

Выполняет присваивание LastSpringLength из InLastSpringLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в LastSpringLength значение InLastSpringLength
```

<a id="sym-1420360"></a>

## Chaos::FSimpleSuspensionSim::SetLastDisplacement

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 217 · function

```
void Chaos::FSimpleSuspensionSim::SetLastDisplacement(const float InLastDisplacement)
```

Выполняет присваивание LastDisplacement из InLastDisplacement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–217

```
217 Записывает в LastDisplacement значение InLastDisplacement
```

<a id="sym-1420361"></a>

## Chaos::FSimpleSuspensionSim::SetAveragingLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionSystem.h, строка 218 · function

```
void Chaos::FSimpleSuspensionSim::SetAveragingLength(const int32 LengthIndex,const float InAveragingLength)
```

AST · строки 218–218

```
218 Записывает в AveragingLength[LengthIndex] значение InAveragingLength
```

<a id="sym-1420362"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionUtility.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVehicleUtility,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1420363"></a>

## FSuspensionUtility::ComputeSprungMasses

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionUtility.h, строка 31 · prototype

```
bool FSuspensionUtility::ComputeSprungMasses(const TArray<FVector> & MassSpringPositions,const float TotalMass,TArray<float> & OutSprungMasses)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419679)

Комментарий исходника

```
Compute the distribution of the mass of a body among springs.
This method assumes that spring positions are given relative
to the center of mass of the body, and that gravity occurs
in the local -Z direction.

Returns true if it was able to find a valid mass configuration.
If only one or two springs are included, then a valid
configuration may not result in a stable suspension system -
a bicycle or pogostick, for example, which is not perfectly centered
may have a valid sprung mass configuration without being stable.
```

<a id="sym-1420364"></a>

## FSuspensionUtility::ComputeSprungMasses

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionUtility.h, строка 36 · prototype

```
bool FSuspensionUtility::ComputeSprungMasses(const TArray<FVector> & LocalSpringPositions,const FVector & LocalCenterOfMass,const float TotalMass,TArray<float> & OutSprungMasses)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419680)

Комментарий исходника

```
Same as above, but allows the caller to specify spring locations
in a local space which is not necessarily originated at the center
of mass.
```

<a id="sym-1420365"></a>

## FSuspensionUtility::ComputeNaturalFrequency

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionUtility.h, строка 39 · function

```
float FSuspensionUtility::ComputeNaturalFrequency(float SpringRate,float SprungMass)
```

Возвращает результат FMath::Sqrt с аргументами SpringRate / SprungMass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FMath::Sqrt(SpringRate / SprungMass)
```

<a id="sym-1420366"></a>

## FSuspensionUtility::ComputeCriticalDamping

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionUtility.h, строка 45 · function

```
float FSuspensionUtility::ComputeCriticalDamping(float SpringRate,float SprungMass)
```

AST · строки 45–50

```
48 Объявляет — float NaturalFrequency = FMath::Sqrt(SpringRate / SprungMass);
49 Возвращает 2.f * SprungMass * NaturalFrequency
```

<a id="sym-1420367"></a>

## FSuspensionUtility::ComputeDamping

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SuspensionUtility.h, строка 53 · function

```
float FSuspensionUtility::ComputeDamping(float SpringRate,float SprungMass,float DampingRatio)
```

AST · строки 53–58

```
55 Записывает в DampingRatio значение FMath::Clamp(DampingRatio, 0.f, 1.f)
56 Объявляет — float NaturalFrequency = FMath::Sqrt(SpringRate / SprungMass);
57 Возвращает DampingRatio * 2.f * SprungMass * NaturalFrequency
```

<a id="sym-1420368"></a>

## Chaos::FSimpleThrustSim::FSimpleThrustSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 42 · prototype

```
Chaos::FSimpleThrustSim::FSimpleThrustSim(const FSimpleThrustConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419681)

<a id="sym-1420369"></a>

## Chaos::FSimpleThrustSim::SetThrottle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 44 · function

```
void Chaos::FSimpleThrustSim::SetThrottle(float InThrottle)
```

AST · строки 44–47

```
46 Записывает в ThrottlePosition значение FMath::Clamp(InThrottle, -1.f, 1.f)
```

<a id="sym-1420370"></a>

## Chaos::FSimpleThrustSim::SetPitch

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 49 · function

```
void Chaos::FSimpleThrustSim::SetPitch(float InPitch)
```

AST · строки 49–52

```
51 Записывает в Pitch значение -FMath::Clamp(InPitch, -1.f, 1.f) * Setup().MaxControlAngle
```

<a id="sym-1420371"></a>

## Chaos::FSimpleThrustSim::SetRoll

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 54 · function

```
void Chaos::FSimpleThrustSim::SetRoll(float InRoll)
```

AST · строки 54–57

```
56 Записывает в Roll значение FMath::Clamp(InRoll, -1.f, 1.f) * Setup().MaxControlAngle
```

<a id="sym-1420372"></a>

## Chaos::FSimpleThrustSim::SetYaw

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 59 · function

```
void Chaos::FSimpleThrustSim::SetYaw(float InYaw)
```

AST · строки 59–62

```
61 Записывает в Yaw значение FMath::Clamp(InYaw, -1.f, 1.f) * Setup().MaxControlAngle
```

<a id="sym-1420373"></a>

## Chaos::FSimpleThrustSim::SetWorldVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 65 · function

```
void Chaos::FSimpleThrustSim::SetWorldVelocity(const FVector & InVelocity)
```

Выполняет присваивание WorldVelocity из InVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в WorldVelocity значение InVelocity
```

<a id="sym-1420374"></a>

## Chaos::FSimpleThrustSim::GetThrustForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 71 · function

```
const FVector & Chaos::FSimpleThrustSim::GetThrustForce() const
```

Границы Ctags · строки 71–74

```
73 Возвращает ThrustForce
```

<a id="sym-1420375"></a>

## Chaos::FSimpleThrustSim::GetThrustDirection

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 76 · function

```
const FVector & Chaos::FSimpleThrustSim::GetThrustDirection() const
```

Границы Ctags · строки 76–79

```
78 Возвращает ThrustDirection
```

<a id="sym-1420376"></a>

## Chaos::FSimpleThrustSim::GetThrustLocation

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 81 · prototype

```
const FVector Chaos::FSimpleThrustSim::GetThrustLocation() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419682)

<a id="sym-1420377"></a>

## Chaos::FSimpleThrustSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ThrustSystem.h, строка 84 · prototype

```
void Chaos::FSimpleThrustSim::Simulate(float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419683)

Комментарий исходника

```
simulate
```

<a id="sym-1420378"></a>

## Chaos::FSimpleTireConfig::FSimpleTireConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TireSystem.h, строка 23 · function

```
Chaos::FSimpleTireConfig::FSimpleTireConfig()
```

AST · строки 23–33

```
24 Инициализирует — : Radius(594.f / 2.f / 1000.0f) , Width(195.f / 1000.0f) , Depth(107.f / 1000.0f) , StaticFrictionCoefficient(0.5f) , KineticFrictionCoefficient(StaticFrictionCoefficient * 0.7f) , InitialTirePressure(0.f) , InitialTireWear(0.f)
31 Пустое тело функции.
```

<a id="sym-1420379"></a>

## Chaos::FSimpleTireSim::FSimpleTireSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TireSystem.h, строка 49 · function

```
Chaos::FSimpleTireSim::FSimpleTireSim(const FSimpleTireConfig * SetupIn)
```

AST · строки 49–55

```
50 Инициализирует — : TVehicleSystem<FSimpleTireConfig>(SetupIn) , TirePressure(0.f) , TireTemperature(0.f) , TireWear(0.f)
54 Пустое тело функции.
```

<a id="sym-1420380"></a>

## Chaos::FSimpleDifferentialConfig::FSimpleDifferentialConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 40 · function

```
Chaos::FSimpleDifferentialConfig::FSimpleDifferentialConfig()
```

AST · строки 40–44

```
41 Инициализирует — : DifferentialType(EDifferentialType::RearWheelDrive) , FrontRearSplit(0.5f)
43 Пустое тело функции.
```

<a id="sym-1420381"></a>

## Chaos::FSimpleDifferentialSim::FSimpleDifferentialSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 53 · function

```
Chaos::FSimpleDifferentialSim::FSimpleDifferentialSim(const FSimpleDifferentialConfig * SetupIn)
```

AST · строки 53–55

```
54 Инициализирует — : TVehicleSystem<FSimpleDifferentialConfig>(SetupIn) , FrontRearSplit(Setup().FrontRearSplit)
55 Пустое тело функции.
```

<a id="sym-1420382"></a>

## Chaos::FSimpleTransmissionConfig::FSimpleTransmissionConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 62 · function

```
Chaos::FSimpleTransmissionConfig::FSimpleTransmissionConfig()
```

AST · строки 62–71

```
63 Инициализирует — : FinalDriveRatio(1.f) , ChangeUpRPM(5000) , ChangeDownRPM(2500) , GearChangeTime(0.2f) , TransmissionEfficiency(1.f) , TransmissionType(ETransmissionType::Automatic) , AutoReverse(true)
70 Пустое тело функции.
```

<a id="sym-1420383"></a>

## Chaos::FSimpleTransmissionSim::FSimpleTransmissionSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 92 · prototype

```
Chaos::FSimpleTransmissionSim::FSimpleTransmissionSim(const FSimpleTransmissionConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419684)

<a id="sym-1420384"></a>

## Chaos::FSimpleTransmissionSim::SetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 100 · prototype

```
void Chaos::FSimpleTransmissionSim::SetGear(int32 InGear,bool Immediate=false)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419685)

Комментарий исходника

```
set the target gear number to change to, can change gear immediately if specified
 i.e. rather than waiting for the gear change time to elapse
```

<a id="sym-1420385"></a>

## Chaos::FSimpleTransmissionSim::ChangeUp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 103 · function

```
void Chaos::FSimpleTransmissionSim::ChangeUp()
```

Передаёт управление SetGear с аргументами TargetGear + 1. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает SetGear(TargetGear + 1)
```

<a id="sym-1420386"></a>

## Chaos::FSimpleTransmissionSim::ChangeDown

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 109 · function

```
void Chaos::FSimpleTransmissionSim::ChangeDown()
```

Передаёт управление SetGear с аргументами TargetGear - 1. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает SetGear(TargetGear - 1)
```

<a id="sym-1420387"></a>

## Chaos::FSimpleTransmissionSim::SetEngineRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 115 · function

```
void Chaos::FSimpleTransmissionSim::SetEngineRPM(float InRPM)
```

Выполняет присваивание EngineRPM из InRPM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в EngineRPM значение InRPM
```

<a id="sym-1420388"></a>

## Chaos::FSimpleTransmissionSim::SetAllowedToChangeGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 120 · function

```
void Chaos::FSimpleTransmissionSim::SetAllowedToChangeGear(bool OkToChangeIn)
```

Выполняет присваивание AllowedToChangeGear из OkToChangeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в AllowedToChangeGear значение OkToChangeIn
```

<a id="sym-1420389"></a>

## Chaos::FSimpleTransmissionSim::GetCurrentGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 129 · function

```
int32 Chaos::FSimpleTransmissionSim::GetCurrentGear() const
```

AST · строки 129–132

```
131 Возвращает CurrentGear
```

<a id="sym-1420390"></a>

## Chaos::FSimpleTransmissionSim::GetTargetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 135 · function

```
int32 Chaos::FSimpleTransmissionSim::GetTargetGear() const
```

AST · строки 135–138

```
137 Возвращает TargetGear
```

<a id="sym-1420391"></a>

## Chaos::FSimpleTransmissionSim::GetCurrentGearChangeTime

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 141 · function

```
float Chaos::FSimpleTransmissionSim::GetCurrentGearChangeTime() const
```

AST · строки 141–144

```
143 Возвращает CurrentGearChangeTime
```

<a id="sym-1420392"></a>

## Chaos::FSimpleTransmissionSim::SetCurrentGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 147 · function

```
void Chaos::FSimpleTransmissionSim::SetCurrentGear(const int32 InCurrentGear)
```

Выполняет присваивание CurrentGear из InCurrentGear. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в CurrentGear значение InCurrentGear
```

<a id="sym-1420393"></a>

## Chaos::FSimpleTransmissionSim::SetTargetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 153 · function

```
void Chaos::FSimpleTransmissionSim::SetTargetGear(const int32 InTargetGear)
```

Выполняет присваивание TargetGear из InTargetGear. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в TargetGear значение InTargetGear
```

<a id="sym-1420394"></a>

## Chaos::FSimpleTransmissionSim::SetCurrentGearChangeTime

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 159 · function

```
void Chaos::FSimpleTransmissionSim::SetCurrentGearChangeTime(const float InCurrentGearChangeTime)
```

Выполняет присваивание CurrentGearChangeTime из InCurrentGearChangeTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в CurrentGearChangeTime значение InCurrentGearChangeTime
```

<a id="sym-1420395"></a>

## Chaos::FSimpleTransmissionSim::IsCurrentlyChangingGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 165 · function

```
bool Chaos::FSimpleTransmissionSim::IsCurrentlyChangingGear() const
```

Результат определяет оператор != для левого операнда CurrentGear и правого операнда TargetGear.

AST · строки 165–168

```
167 Возвращает CurrentGear != TargetGear
```

<a id="sym-1420396"></a>

## Chaos::FSimpleTransmissionSim::IsOutOfGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 170 · function

```
bool Chaos::FSimpleTransmissionSim::IsOutOfGear() const
```

AST · строки 170–173

```
172 Возвращает (CurrentGear == 0) || IsCurrentlyChangingGear()
```

<a id="sym-1420397"></a>

## Chaos::FSimpleTransmissionSim::GetGearRatio

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 176 · prototype

```
float Chaos::FSimpleTransmissionSim::GetGearRatio(int32 InGear)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419686)

Комментарий исходника

```
Get the final combined gear ratio for the specified gear (reverse gears < 0, neutral 0, forward gears > 0)
```

<a id="sym-1420398"></a>

## Chaos::FSimpleTransmissionSim::GetTransmissionRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 179 · function

```
float Chaos::FSimpleTransmissionSim::GetTransmissionRPM(float InEngineRPM,int InGear)
```

AST · строки 179–187

```
181 Если (InGear == 0)
183   Возвращает 0.0f
186 Возвращает InEngineRPM / GetGearRatio(InGear)
```

<a id="sym-1420399"></a>

## Chaos::FSimpleTransmissionSim::GetTransmissionRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 190 · function

```
float Chaos::FSimpleTransmissionSim::GetTransmissionRPM()
```

Возвращает результат GetTransmissionRPM с аргументами EngineRPM, CurrentGear. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GetTransmissionRPM(EngineRPM, CurrentGear)
```

<a id="sym-1420400"></a>

## Chaos::FSimpleTransmissionSim::GetTransmissionTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 196 · function

```
float Chaos::FSimpleTransmissionSim::GetTransmissionTorque(float InEngineTorque)
```

AST · строки 196–199

```
198 Возвращает InEngineTorque * GetGearRatio(GetCurrentGear()) * Setup().TransmissionEfficiency
```

<a id="sym-1420401"></a>

## Chaos::FSimpleTransmissionSim::GetEngineRPMFromWheelRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 208 · function

```
float Chaos::FSimpleTransmissionSim::GetEngineRPMFromWheelRPM(float InWheelRPM)
```

AST · строки 208–211

```
210 Возвращает InWheelRPM * GetGearRatio(GetCurrentGear())
```

<a id="sym-1420402"></a>

## Chaos::FSimpleTransmissionSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 218 · prototype

```
void Chaos::FSimpleTransmissionSim::Simulate(float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419687)

Комментарий исходника

```
Simulate - update internal state 
- changes gear when using automatic transmission
- implements gear change time, where gear goes through neutral
```

<a id="sym-1420403"></a>

## Chaos::FSimpleTransmissionSim::CorrectGearInputRange

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionSystem.h, строка 220 · function

```
void Chaos::FSimpleTransmissionSim::CorrectGearInputRange(int32 & GearIndexInOut)
```

AST · строки 220–223

```
222 Записывает в GearIndexInOut значение FMath::Clamp(GearIndexInOut, -Setup().ReverseRatios.Num(), Setup().ForwardRatios.Num())
```

<a id="sym-1420404"></a>

## Chaos::FTransmissionUtility::IsWheelPowered

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionUtility.h, строка 19 · function

```
bool Chaos::FTransmissionUtility::IsWheelPowered(const EDifferentialType DifferentialType,const FSimpleWheelSim & PWheel)
```

AST · строки 19–22

```
21 Возвращает IsWheelPowered(DifferentialType, PWheel.Setup().AxleType, PWheel.EngineEnabled)
```

<a id="sym-1420405"></a>

## Chaos::FTransmissionUtility::IsWheelPowered

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionUtility.h, строка 24 · prototype

```
UE_API bool Chaos::FTransmissionUtility::IsWheelPowered(const EDifferentialType DifferentialType,const FSimpleWheelConfig::EAxleType AxleType,const bool EngineEnabled=false)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419688)

<a id="sym-1420406"></a>

## Chaos::FTransmissionUtility::GetNumWheelsOnAxle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionUtility.h, строка 26 · prototype

```
UE_API int Chaos::FTransmissionUtility::GetNumWheelsOnAxle(FSimpleWheelConfig::EAxleType AxleType,const TArray<FSimpleWheelSim> & Wheels)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419689)

<a id="sym-1420407"></a>

## Chaos::FTransmissionUtility::GetNumDrivenWheels

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionUtility.h, строка 28 · prototype

```
UE_API int Chaos::FTransmissionUtility::GetNumDrivenWheels(const TArray<FSimpleWheelSim> & Wheels)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419690)

<a id="sym-1420408"></a>

## Chaos::FTransmissionUtility::GetTorqueRatioForWheel

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/TransmissionUtility.h, строка 30 · prototype

```
UE_API float Chaos::FTransmissionUtility::GetTorqueRatioForWheel(const FSimpleDifferentialSim & PDifferential,const int WheelIndex,const TArray<FSimpleWheelSim> & Wheels)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419691)

<a id="sym-1420409"></a>

## TVehicleSystem::TVehicleSystem

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleSystemTemplate.h, строка 16 · function

```
TVehicleSystem::TVehicleSystem()
```

AST · строки 16–18

```
16 Инициализирует — : SetupPtr(nullptr)
17 Пустое тело функции.
```

<a id="sym-1420410"></a>

## TVehicleSystem::TVehicleSystem

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleSystemTemplate.h, строка 20 · function

```
TVehicleSystem::TVehicleSystem(const T * SetupIn)
```

AST · строки 20–23

```
20 Инициализирует — : SetupPtr(SetupIn)
22 Вызывает check(SetupPtr != nullptr)
```

<a id="sym-1420411"></a>

## TVehicleSystem::AccessSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleSystemTemplate.h, строка 25 · function

```
T & TVehicleSystem::AccessSetup()
```

Границы Ctags · строки 25–29

```
27 Вызывает check(SetupPtr != nullptr)
28 Возвращает (T&)(*SetupPtr)
```

<a id="sym-1420412"></a>

## TVehicleSystem::Setup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleSystemTemplate.h, строка 31 · function

```
const T & TVehicleSystem::Setup() const
```

Границы Ctags · строки 31–35

```
33 Вызывает check(SetupPtr != nullptr)
34 Возвращает (*SetupPtr)
```

<a id="sym-1420413"></a>

## Chaos::RealWorldConsts::WaterDensity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 26 · function

```
float Chaos::RealWorldConsts::WaterDensity()
```

AST · строки 26–29

```
28 Возвращает 997.0f
```

<a id="sym-1420414"></a>

## Chaos::RealWorldConsts::AirDensity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 31 · function

```
float Chaos::RealWorldConsts::AirDensity()
```

AST · строки 31–34

```
33 Возвращает 1.225f
```

<a id="sym-1420415"></a>

## Chaos::RealWorldConsts::HalfAirDensity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 36 · function

```
float Chaos::RealWorldConsts::HalfAirDensity()
```

AST · строки 36–39

```
38 Возвращает 0.6125f
```

<a id="sym-1420416"></a>

## Chaos::RealWorldConsts::DryRoadFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 41 · function

```
float Chaos::RealWorldConsts::DryRoadFriction()
```

AST · строки 41–44

```
43 Возвращает 0.7f
```

<a id="sym-1420417"></a>

## Chaos::RealWorldConsts::WetRoadFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 46 · function

```
float Chaos::RealWorldConsts::WetRoadFriction()
```

AST · строки 46–49

```
48 Возвращает 0.4f
```

<a id="sym-1420418"></a>

## Chaos::FNormalisedGraph::Empty

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 56 · function

```
void Chaos::FNormalisedGraph::Empty()
```

Передаёт управление Graph.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Graph.Empty()
```

<a id="sym-1420419"></a>

## Chaos::FNormalisedGraph::AddNormalized

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 61 · function

```
void Chaos::FNormalisedGraph::AddNormalized(float Value)
```

Передаёт управление Graph.Add с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Graph.Add(Value)
```

<a id="sym-1420420"></a>

## Chaos::FNormalisedGraph::GetValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 66 · function

```
float Chaos::FNormalisedGraph::GetValue(float InX,float MaxX=1.0f,float MaxY=1.0f) const
```

AST · строки 66–83

```
68 Объявляет — float Step = MaxX / (Graph.Num() - 1);
69 Объявляет — int StartIndex = InX / Step;
70 Объявляет — float NormalisedRamp = ((float)InX - (float)StartIndex * Step) / Step;
72 Объявляет — float NormYValue = 0.0f;
73 Если (StartIndex >= Graph.Num() - 1)
75   Записывает в NormYValue значение Graph[Graph.Num() - 1]
77 Иначе
79   Записывает в NormYValue значение Graph[StartIndex] * (1.f - NormalisedRamp) + Graph[StartIndex + 1] * NormalisedRamp
82 Возвращает NormYValue * MaxY
```

<a id="sym-1420421"></a>

## Chaos::FGraph::FGraph

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 91 · function

```
Chaos::FGraph::FGraph()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Empty()
```

<a id="sym-1420422"></a>

## Chaos::FGraph::Empty

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 96 · function

```
void Chaos::FGraph::Empty()
```

AST · строки 96–103

```
98 Вызывает Graph.Empty()
99 Записывает в BoundsX.X значение TNumericLimits<FReal>::Max()
100 Записывает в BoundsX.Y значение -TNumericLimits<FReal>::Max()
101 Записывает в BoundsY.X значение TNumericLimits<FReal>::Max()
102 Записывает в BoundsY.Y значение -TNumericLimits<FReal>::Max()
```

<a id="sym-1420423"></a>

## Chaos::FGraph::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 105 · prototype

```
UE_API void Chaos::FGraph::Add(const FVec2 & Value)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419698)

<a id="sym-1420424"></a>

## Chaos::FGraph::EvaluateY

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 107 · prototype

```
UE_API float Chaos::FGraph::EvaluateY(float InX) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419699)

<a id="sym-1420425"></a>

## Chaos::FGraph::IsEmpty

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 109 · function

```
bool Chaos::FGraph::IsEmpty() const
```

Возвращает результат Graph.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает Graph.IsEmpty()
```

<a id="sym-1420426"></a>

## Chaos::FVehicleUtility::ClampNormalRange

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 120 · function

```
void Chaos::FVehicleUtility::ClampNormalRange(float & InOutValue)
```

AST · строки 120–123

```
122 Записывает в InOutValue значение FMath::Clamp(InOutValue, 0.f, 1.f)
```

<a id="sym-1420427"></a>

## Chaos::FVehicleUtility::YawFromForwardVectorRadians

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 126 · function

```
float Chaos::FVehicleUtility::YawFromForwardVectorRadians(const FVector & NormalizedForwardsVector)
```

Возвращает результат FMath::Atan2 с аргументами NormalizedForwardsVector.Y, NormalizedForwardsVector.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FMath::Atan2(NormalizedForwardsVector.Y, NormalizedForwardsVector.X)
```

<a id="sym-1420428"></a>

## Chaos::FVehicleUtility::PitchFromForwardVectorRadians

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 132 · function

```
float Chaos::FVehicleUtility::PitchFromForwardVectorRadians(const FVector & NormalizedForwardsVector)
```

AST · строки 132–135

```
134 Возвращает FMath::Atan2(NormalizedForwardsVector.Z, FMath::Sqrt(NormalizedForwardsVector.X * NormalizedForwardsVector.X + NormalizedForwardsVector.Y * NormalizedForwardsVector.Y))
```

<a id="sym-1420429"></a>

## Chaos::FVehicleUtility::RollFromRightVectorRadians

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 138 · function

```
float Chaos::FVehicleUtility::RollFromRightVectorRadians(const FVector & NormalizedRightVector)
```

AST · строки 138–141

```
140 Возвращает FMath::Atan2(NormalizedRightVector.Z, FMath::Sqrt(NormalizedRightVector.X * NormalizedRightVector.X + NormalizedRightVector.Y * NormalizedRightVector.Y))
```

<a id="sym-1420430"></a>

## Chaos::FVehicleUtility::TurnRadiusFromThreePoints

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 144 · prototype

```
UE_API float Chaos::FVehicleUtility::TurnRadiusFromThreePoints(const FVector & PtA,const FVector & PtB,const FVector & PtC)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419697)

Комментарий исходника

```
Calculate turn radius from three points. Note: this function is quite inaccurate for large radii. Return 0 if there is no answer, i.e. points lie on a line
```

<a id="sym-1420431"></a>

## Chaos::FVehicleUtility::CalculateSlipAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 146 · function

```
float Chaos::FVehicleUtility::CalculateSlipAngle(float Y,float X)
```

AST · строки 146–161

```
148 Объявляет — float Value = 0.0f;
150 Объявляет — float LateralSpeedThreshold = 0.05f;
151 Если (FMath::Abs(Y) > LateralSpeedThreshold)
153   Записывает в Value значение FMath::Abs(FMath::Atan2(Y, X))
154   Если (Value > HALF_PI)
156     Записывает в Value значение PI - Value
160 Возвращает Value
```

<a id="sym-1420432"></a>

## Chaos::MToCmScaling

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 164 · function

```
float Chaos::MToCmScaling()
```

AST · строки 164–167

```
166 Возвращает 100.f
```

<a id="sym-1420433"></a>

## Chaos::CmToMScaling

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 169 · function

```
float Chaos::CmToMScaling()
```

AST · строки 169–172

```
171 Возвращает 0.01f
```

<a id="sym-1420434"></a>

## Chaos::RPMToOmega

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 175 · function

```
float Chaos::RPMToOmega(float RPM)
```

AST · строки 175–178

```
177 Возвращает RPM * PI / 30.f
```

<a id="sym-1420435"></a>

## Chaos::OmegaToRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 181 · function

```
float Chaos::OmegaToRPM(float Omega)
```

AST · строки 181–184

```
183 Возвращает Omega * 30.f / PI
```

<a id="sym-1420436"></a>

## Chaos::KmHToCmS

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 187 · function

```
float Chaos::KmHToCmS(float KmH)
```

AST · строки 187–190

```
189 Возвращает KmH * 100000.f / 3600.f
```

<a id="sym-1420437"></a>

## Chaos::CmSToKmH

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 193 · function

```
float Chaos::CmSToKmH(float CmS)
```

AST · строки 193–196

```
195 Возвращает CmS * 3600.f / 100000.f
```

<a id="sym-1420438"></a>

## Chaos::CmSToMPH

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 199 · function

```
float Chaos::CmSToMPH(float CmS)
```

AST · строки 199–202

```
201 Возвращает CmS * 2236.94185f / 100000.f
```

<a id="sym-1420439"></a>

## Chaos::MPHToCmS

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 205 · function

```
float Chaos::MPHToCmS(float MPH)
```

AST · строки 205–208

```
207 Возвращает MPH * 100000.f / 2236.94185f
```

<a id="sym-1420440"></a>

## Chaos::MPHToMS

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 211 · function

```
float Chaos::MPHToMS(float MPH)
```

AST · строки 211–214

```
213 Возвращает MPH * 1609.34f / 3600.f
```

<a id="sym-1420441"></a>

## Chaos::MSToMPH

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 217 · function

```
float Chaos::MSToMPH(float MS)
```

AST · строки 217–220

```
219 Возвращает MS * 3600.f / 1609.34f
```

<a id="sym-1420442"></a>

## Chaos::CmToM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 223 · function

```
float Chaos::CmToM(float Cm)
```

AST · строки 223–226

```
225 Возвращает Cm * 0.01f
```

<a id="sym-1420443"></a>

## Chaos::CmToM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 229 · function

```
FVector Chaos::CmToM(const FVector & Cm)
```

AST · строки 229–232

```
231 Возвращает Cm * 0.01f
```

<a id="sym-1420444"></a>

## Chaos::MToCm

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 235 · function

```
float Chaos::MToCm(float M)
```

AST · строки 235–238

```
237 Возвращает M * 100.0f
```

<a id="sym-1420445"></a>

## Chaos::MToCm

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 241 · function

```
FVector Chaos::MToCm(const FVector & M)
```

AST · строки 241–244

```
243 Возвращает M * 100.0f
```

<a id="sym-1420446"></a>

## Chaos::CmToMiles

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 247 · function

```
float Chaos::CmToMiles(float Cm)
```

AST · строки 247–250

```
249 Возвращает Cm * 0.0000062137119224f
```

<a id="sym-1420447"></a>

## Chaos::KmToMile

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 254 · function

```
float Chaos::KmToMile(float Km)
```

AST · строки 254–257

```
256 Возвращает Km * 0.62137f
```

<a id="sym-1420448"></a>

## Chaos::MileToKm

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 260 · function

```
float Chaos::MileToKm(float Miles)
```

AST · строки 260–263

```
262 Возвращает Miles * 1.60934f
```

<a id="sym-1420449"></a>

## Chaos::M2ToCm2

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 266 · function

```
float Chaos::M2ToCm2(float M2)
```

AST · строки 266–269

```
268 Возвращает M2 * 100.f * 100.f
```

<a id="sym-1420450"></a>

## Chaos::Cm2ToM2

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 272 · function

```
float Chaos::Cm2ToM2(float Cm2)
```

AST · строки 272–275

```
274 Возвращает Cm2 / (100.f * 100.f)
```

<a id="sym-1420451"></a>

## Chaos::DegToRad

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 277 · function

```
float Chaos::DegToRad(float InDeg)
```

AST · строки 277–280

```
279 Возвращает InDeg * PI / 180.f
```

<a id="sym-1420452"></a>

## Chaos::RadToDeg

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 282 · function

```
float Chaos::RadToDeg(float InRad)
```

AST · строки 282–285

```
284 Возвращает InRad * 180.f / PI
```

<a id="sym-1420453"></a>

## Chaos::Sqr

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 287 · function

```
float Chaos::Sqr(float Val)
```

AST · строки 287–290

```
289 Возвращает Val * Val
```

<a id="sym-1420454"></a>

## Chaos::TorqueMToCm

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 292 · function

```
float Chaos::TorqueMToCm(float TorqueIn)
```

AST · строки 292–295

```
294 Возвращает TorqueIn * 10000.0f
```

<a id="sym-1420455"></a>

## Chaos::TorqueCmToM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 297 · function

```
float Chaos::TorqueCmToM(float TorqueIn)
```

AST · строки 297–300

```
299 Возвращает TorqueIn / 10000.0f
```

<a id="sym-1420456"></a>

## Chaos::FTimeAndDistanceMeasure::FTimeAndDistanceMeasure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 305 · prototype

```
UE_API Chaos::FTimeAndDistanceMeasure::FTimeAndDistanceMeasure(const FString & DescriptionIn,float InitialVelocityIn,float TargetVelocityIn,float TargetDistanceIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419692)

<a id="sym-1420457"></a>

## Chaos::FTimeAndDistanceMeasure::Reset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 307 · prototype

```
UE_API void Chaos::FTimeAndDistanceMeasure::Reset()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419693)

<a id="sym-1420458"></a>

## Chaos::FTimeAndDistanceMeasure::IsComplete

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 309 · function

```
bool Chaos::FTimeAndDistanceMeasure::IsComplete() const
```

AST · строки 309–309

```
309 Возвращает MeasurementComplete
```

<a id="sym-1420459"></a>

## Chaos::FTimeAndDistanceMeasure::Update

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 311 · prototype

```
UE_API void Chaos::FTimeAndDistanceMeasure::Update(float DeltaTime,const FVector & CurrentLocation,float CurrentVelocity)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419694)

<a id="sym-1420460"></a>

## Chaos::FTimeAndDistanceMeasure::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 313 · prototype

```
UE_API FString Chaos::FTimeAndDistanceMeasure::ToString() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419695)

<a id="sym-1420461"></a>

## Chaos::FPerformanceMeasure::FPerformanceMeasure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 345 · prototype

```
UE_API Chaos::FPerformanceMeasure::FPerformanceMeasure()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419696)

<a id="sym-1420462"></a>

## Chaos::FPerformanceMeasure::AddMeasure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 347 · function

```
void Chaos::FPerformanceMeasure::AddMeasure(FTimeAndDistanceMeasure & MeasureIn)
```

Передаёт управление PerformanceMeasure.Add с аргументами MeasureIn. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает PerformanceMeasure.Add(MeasureIn)
```

<a id="sym-1420463"></a>

## Chaos::FPerformanceMeasure::GetMeasure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 352 · function

```
const FTimeAndDistanceMeasure & Chaos::FPerformanceMeasure::GetMeasure(int MeasurementIdx)
```

Возвращает результат индексирования PerformanceMeasure значением MeasurementIdx. Проверка допустимости индекса внутри оператора [] зависит от типа PerformanceMeasure.

Границы Ctags · строки 352–355

```
354 Возвращает PerformanceMeasure[MeasurementIdx]
```

<a id="sym-1420464"></a>

## Chaos::FPerformanceMeasure::ResetAll

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 357 · function

```
void Chaos::FPerformanceMeasure::ResetAll()
```

AST · строки 357–363

```
359 Цикл — for (int I = 0; I < PerformanceMeasure.Num(); I++)
361   Вызывает PerformanceMeasure[I].Reset()
```

<a id="sym-1420465"></a>

## Chaos::FPerformanceMeasure::Update

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 365 · function

```
void Chaos::FPerformanceMeasure::Update(float DeltaTime,const FVector & CurrentLocation,float CurrentVelocity)
```

AST · строки 365–371

```
367 Цикл — for (int I = 0; I < PerformanceMeasure.Num(); I++)
369   Вызывает PerformanceMeasure[I].Update(DeltaTime, CurrentLocation, CurrentVelocity)
```

<a id="sym-1420466"></a>

## Chaos::FPerformanceMeasure::GetNumMeasures

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 373 · function

```
int Chaos::FPerformanceMeasure::GetNumMeasures() const
```

Возвращает результат PerformanceMeasure.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает PerformanceMeasure.Num()
```

<a id="sym-1420467"></a>

## Chaos::FPerformanceMeasure::Enable

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 378 · function

```
void Chaos::FPerformanceMeasure::Enable()
```

Выполняет присваивание IsEnabledThisFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в IsEnabledThisFrame значение true
```

<a id="sym-1420468"></a>

## Chaos::FPerformanceMeasure::IsEnabled

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/VehicleUtility.h, строка 383 · function

```
bool Chaos::FPerformanceMeasure::IsEnabled() const
```

AST · строки 383–386

```
385 Возвращает IsEnabledThisFrame
```

<a id="sym-1420469"></a>

## Chaos::FSimpleWheelConfig::FSimpleWheelConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 82 · function

```
Chaos::FSimpleWheelConfig::FSimpleWheelConfig()
```

AST · строки 82–109

```
83 Инициализирует — : Offset(FVector(2.f, 1.f, 0.f)) , WheelMass(20.f) // [Kg] , WheelRadius(30.f) // [cm] , WheelWidth(20.f) , MaxSteeringAngle(70) , MaxBrakeTorque(2000.f) , HandbrakeTorque(1000.f) , ABSEnabled(false) , BrakeEnabled(true) , HandbrakeEnabled(true) , SteeringEnabled(true) , EngineEnabled(false) , TractionControlEnabled(false) , TorqueRatio(0.f) , AxleType(EAxleType::UndefinedAxle) , FrictionCombineMethod(EFrictionCombineMethod::Multiply) , ExternalTorqueCombineMethod(EExternalTorqueCombineMethod::None) , FrictionMultiplier(2.0f) , LateralSlipGraphMultiplier(1.0f) , CorneringStiffness(1000.0f) , SideSlipModifier(1.0f) , SlipThreshold(20.0f) , SkidThreshold(20.0f) , MaxSpinRotation(30.0f)
107 Пустое тело функции.
```

<a id="sym-1420470"></a>

## Chaos::FSimpleWheelSim::FSimpleWheelSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 164 · prototype

```
Chaos::FSimpleWheelSim::FSimpleWheelSim(const FSimpleWheelConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419700)

<a id="sym-1420471"></a>

## Chaos::FSimpleWheelSim::SetWheelRadius

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 169 · function

```
void Chaos::FSimpleWheelSim::SetWheelRadius(float NewRadius)
```

Выполняет присваивание Re из NewRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в Re значение NewRadius
```

<a id="sym-1420472"></a>

## Chaos::FSimpleWheelSim::SetAngularPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 175 · function

```
void Chaos::FSimpleWheelSim::SetAngularPosition(float PositionIn)
```

Выполняет присваивание AngularPosition из PositionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в AngularPosition значение PositionIn
```

<a id="sym-1420473"></a>

## Chaos::FSimpleWheelSim::SetAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 181 · function

```
void Chaos::FSimpleWheelSim::SetAngularVelocity(float AngularVelocityIn)
```

Выполняет присваивание Omega из AngularVelocityIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в Omega значение AngularVelocityIn
```

<a id="sym-1420474"></a>

## Chaos::FSimpleWheelSim::SetMatchingSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 187 · function

```
void Chaos::FSimpleWheelSim::SetMatchingSpeed(float LinearMetersPerSecondIn)
```

AST · строки 187–190

```
189 Записывает в Omega значение LinearMetersPerSecondIn / Re
```

<a id="sym-1420475"></a>

## Chaos::FSimpleWheelSim::SetBrakeTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 193 · function

```
void Chaos::FSimpleWheelSim::SetBrakeTorque(float BrakeTorqueIn,bool bEngineBrakingIn=false)
```

AST · строки 193–197

```
195 Записывает в BrakeTorque значение BrakeTorqueIn
196 Записывает в bEngineBraking значение bEngineBrakingIn
```

<a id="sym-1420476"></a>

## Chaos::FSimpleWheelSim::SetDriveTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 200 · function

```
void Chaos::FSimpleWheelSim::SetDriveTorque(float EngineTorqueIn)
```

Выполняет присваивание DriveTorque из EngineTorqueIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в DriveTorque значение EngineTorqueIn
```

<a id="sym-1420477"></a>

## Chaos::FSimpleWheelSim::SetTorqueCombineMethod

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 205 · function

```
void Chaos::FSimpleWheelSim::SetTorqueCombineMethod(FSimpleWheelConfig::EExternalTorqueCombineMethod InCombineMethod)
```

Выполняет присваивание ExternalTorqueCombineMethod из InCombineMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в ExternalTorqueCombineMethod значение InCombineMethod
```

<a id="sym-1420478"></a>

## Chaos::FSimpleWheelSim::SetBrakeTorqueOverride

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 210 · function

```
void Chaos::FSimpleWheelSim::SetBrakeTorqueOverride(float BrakeTorqueIn,bool bEngineBrakingIn=false)
```

AST · строки 210–214

```
212 Записывает в ExternalBrakeTorque значение BrakeTorqueIn
213 Записывает в bEngineBraking значение bEngineBrakingIn
```

<a id="sym-1420479"></a>

## Chaos::FSimpleWheelSim::SetDriveTorqueOverride

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 216 · function

```
void Chaos::FSimpleWheelSim::SetDriveTorqueOverride(float EngineTorqueIn)
```

Выполняет присваивание ExternalDriveTorque из EngineTorqueIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в ExternalDriveTorque значение EngineTorqueIn
```

<a id="sym-1420480"></a>

## Chaos::FSimpleWheelSim::SetVehicleGroundSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 222 · function

```
void Chaos::FSimpleWheelSim::SetVehicleGroundSpeed(const FVector & VIn)
```

Выполняет присваивание GroundVelocityVector из VIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в GroundVelocityVector значение VIn
```

<a id="sym-1420481"></a>

## Chaos::FSimpleWheelSim::SetWheelLoadForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 228 · function

```
void Chaos::FSimpleWheelSim::SetWheelLoadForce(float WheelLoadForceIn)
```

AST · строки 228–240

```
230 Записывает в ForceIntoSurface значение WheelLoadForceIn
232 Если (ForceIntoSurface > SMALL_NUMBER)
234   Записывает в bInContact значение true
236 Иначе
238   Записывает в bInContact значение false
```

<a id="sym-1420482"></a>

## Chaos::FSimpleWheelSim::SetSurfaceFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 243 · function

```
void Chaos::FSimpleWheelSim::SetSurfaceFriction(float InFriction)
```

Выполняет присваивание SurfaceFriction из InFriction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в SurfaceFriction значение InFriction
```

<a id="sym-1420483"></a>

## Chaos::FSimpleWheelSim::SetOnGround

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 248 · function

```
void Chaos::FSimpleWheelSim::SetOnGround(bool OnGround)
```

Выполняет присваивание bInContact из OnGround. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в bInContact значение OnGround
```

<a id="sym-1420484"></a>

## Chaos::FSimpleWheelSim::SetSteeringAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 253 · function

```
void Chaos::FSimpleWheelSim::SetSteeringAngle(float InAngle)
```

Выполняет присваивание SteeringAngle из InAngle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в SteeringAngle значение InAngle
```

<a id="sym-1420485"></a>

## Chaos::FSimpleWheelSim::SetMaxOmega

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 258 · function

```
void Chaos::FSimpleWheelSim::SetMaxOmega(float InMaxOmega)
```

Выполняет присваивание MaxOmega из InMaxOmega. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в MaxOmega значение InMaxOmega
```

<a id="sym-1420486"></a>

## Chaos::FSimpleWheelSim::SetWheelIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 263 · function

```
void Chaos::FSimpleWheelSim::SetWheelIndex(uint32 InIndex)
```

Выполняет присваивание WheelIndex из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в WheelIndex значение InIndex
```

<a id="sym-1420487"></a>

## Chaos::FSimpleWheelSim::GetNormalisedFrictionFromSlipAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 273 · function

```
float Chaos::FSimpleWheelSim::GetNormalisedFrictionFromSlipAngle(float SlipIn)
```

AST · строки 273–281

```
275 Вызывает FVehicleUtility::ClampNormalRange(SlipIn)
279 Объявляет — float FunctionResult = 1.125f * (1.0f - exp(-20.0f * SlipIn)) - 0.25f * SlipIn;
280 Возвращает FMath::Max(0.0f, FMath::Min(1.0f, FunctionResult))
```

<a id="sym-1420488"></a>

## Chaos::FSimpleWheelSim::GetForceFromFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 284 · function

```
FVector Chaos::FSimpleWheelSim::GetForceFromFriction() const
```

AST · строки 284–287

```
286 Возвращает ForceFromFriction
```

<a id="sym-1420489"></a>

## Chaos::FSimpleWheelSim::GetEffectiveRadius

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 290 · function

```
float Chaos::FSimpleWheelSim::GetEffectiveRadius() const
```

AST · строки 290–293

```
292 Возвращает Re
```

<a id="sym-1420490"></a>

## Chaos::FSimpleWheelSim::GetAngularPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 296 · function

```
float Chaos::FSimpleWheelSim::GetAngularPosition() const
```

AST · строки 296–299

```
298 Возвращает AngularPosition
```

<a id="sym-1420491"></a>

## Chaos::FSimpleWheelSim::GetAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 302 · function

```
float Chaos::FSimpleWheelSim::GetAngularVelocity() const
```

AST · строки 302–305

```
304 Возвращает Omega
```

<a id="sym-1420492"></a>

## Chaos::FSimpleWheelSim::GetWheelRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 308 · function

```
float Chaos::FSimpleWheelSim::GetWheelRPM()
```

Возвращает результат OmegaToRPM с аргументами Omega. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает OmegaToRPM(Omega)
```

<a id="sym-1420493"></a>

## Chaos::FSimpleWheelSim::InContact

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 314 · function

```
bool Chaos::FSimpleWheelSim::InContact() const
```

AST · строки 314–317

```
316 Возвращает bInContact
```

<a id="sym-1420494"></a>

## Chaos::FSimpleWheelSim::IsSlipping

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 319 · function

```
bool Chaos::FSimpleWheelSim::IsSlipping() const
```

AST · строки 319–322

```
321 Возвращает (FMath::Abs(GetSlipMagnitude()) > Setup().SlipThreshold)
```

<a id="sym-1420495"></a>

## Chaos::FSimpleWheelSim::IsSkidding

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 324 · function

```
bool Chaos::FSimpleWheelSim::IsSkidding() const
```

AST · строки 324–327

```
326 Возвращает (FMath::Abs(GetSkidMagnitude()) > Setup().SkidThreshold)
```

<a id="sym-1420496"></a>

## Chaos::FSimpleWheelSim::IsABSActivated

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 328 · function

```
bool Chaos::FSimpleWheelSim::IsABSActivated() const
```

AST · строки 328–331

```
330 Возвращает bABSActivated
```

<a id="sym-1420497"></a>

## Chaos::FSimpleWheelSim::GetSteeringAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 333 · function

```
float Chaos::FSimpleWheelSim::GetSteeringAngle() const
```

AST · строки 333–336

```
335 Возвращает SteeringAngle
```

<a id="sym-1420498"></a>

## Chaos::FSimpleWheelSim::GetNormalizedLongitudinalSlip

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 339 · function

```
float Chaos::FSimpleWheelSim::GetNormalizedLongitudinalSlip() const
```

AST · строки 339–342

```
341 Возвращает Sx
```

<a id="sym-1420499"></a>

## Chaos::FSimpleWheelSim::GetNormalizedLateralSlip

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 344 · function

```
float Chaos::FSimpleWheelSim::GetNormalizedLateralSlip() const
```

AST · строки 344–347

```
346 Возвращает FMath::Clamp(RadToDeg(SlipAngle) / 30.0f, 0.f, 1.f)
```

<a id="sym-1420500"></a>

## Chaos::FSimpleWheelSim::GetWheelLoadForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 350 · function

```
float Chaos::FSimpleWheelSim::GetWheelLoadForce() const
```

AST · строки 350–353

```
352 Возвращает ForceIntoSurface
```

<a id="sym-1420501"></a>

## Chaos::FSimpleWheelSim::GetSurfaceFriction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 356 · function

```
float Chaos::FSimpleWheelSim::GetSurfaceFriction() const
```

AST · строки 356–359

```
358 Возвращает SurfaceFriction
```

<a id="sym-1420502"></a>

## Chaos::FSimpleWheelSim::GetSlipAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 362 · function

```
float Chaos::FSimpleWheelSim::GetSlipAngle() const
```

AST · строки 362–365

```
364 Возвращает SlipAngle
```

<a id="sym-1420503"></a>

## Chaos::FSimpleWheelSim::GetDriveTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 368 · function

```
float Chaos::FSimpleWheelSim::GetDriveTorque() const
```

AST · строки 368–371

```
370 Возвращает DriveTorque
```

<a id="sym-1420504"></a>

## Chaos::FSimpleWheelSim::GetBrakeTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 374 · function

```
float Chaos::FSimpleWheelSim::GetBrakeTorque() const
```

AST · строки 374–377

```
376 Возвращает BrakeTorque
```

<a id="sym-1420505"></a>

## Chaos::FSimpleWheelSim::GetRoadSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 380 · function

```
float Chaos::FSimpleWheelSim::GetRoadSpeed() const
```

AST · строки 380–383

```
382 Возвращает GroundVelocityVector.X
```

<a id="sym-1420506"></a>

## Chaos::FSimpleWheelSim::GetWheelGroundSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 386 · function

```
float Chaos::FSimpleWheelSim::GetWheelGroundSpeed() const
```

AST · строки 386–389

```
388 Возвращает Omega * Re
```

<a id="sym-1420507"></a>

## Chaos::FSimpleWheelSim::GetSlipMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 393 · function

```
float Chaos::FSimpleWheelSim::GetSlipMagnitude() const
```

AST · строки 393–396

```
395 Возвращает GetWheelGroundSpeed() - GetRoadSpeed()
```

<a id="sym-1420508"></a>

## Chaos::FSimpleWheelSim::GetSkidMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 400 · function

```
float Chaos::FSimpleWheelSim::GetSkidMagnitude() const
```

AST · строки 400–403

```
402 Возвращает GroundVelocityVector.Y
```

<a id="sym-1420509"></a>

## Chaos::FSimpleWheelSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 412 · prototype

```
void Chaos::FSimpleWheelSim::Simulate(float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419701)

Комментарий исходника

```
Simulate - figure out wheel lateral and longitudinal forces based on available friction at the wheel
Wheel load force from body weight and the surface friction together determine the grip available at the wheel
DriveTorque accelerates the wheel
BrakeTorque decelerates the wheel
```

<a id="sym-1420510"></a>

## Chaos::FSimpleWheelSim::SetMassPerWheel

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 415 · function

```
void Chaos::FSimpleWheelSim::SetMassPerWheel(float VehicleMassPerWheel)
```

Выполняет присваивание MassPerWheel из VehicleMassPerWheel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 415–418

```
417 Записывает в MassPerWheel значение VehicleMassPerWheel
```

<a id="sym-1420511"></a>

## Chaos::FAxleSim::FAxleSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 489 · prototype

```
Chaos::FAxleSim::FAxleSim()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419702)

<a id="sym-1420512"></a>

## Chaos::FAxleSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/WheelSystem.h, строка 491 · function

```
void Chaos::FAxleSim::Simulate(float DeltaTime)
```

AST · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-1420513"></a>

## UChaosVehicles::UChaosVehicles

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/Private/ChaosVehicles.cpp, строка 5 · function

```
UChaosVehicles::UChaosVehicles(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–9

```
6 Инициализирует — : UObject(ObjectInitializer)
8 Вызывает check(ObjectInitializer.GetClass() == GetClass())
```

<a id="sym-1420514"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/Private/ChaosVehiclesEngineModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FChaosVehiclesEngineModule,ChaosVehiclesEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1420515"></a>

## UChaosVehicles::UChaosVehicles

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/Public/ChaosVehicles.h, строка 22 · prototype

```
UChaosVehicles::UChaosVehicles(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1421.md#sym-1420513)

<a id="sym-1420516"></a>

## UChaosVehicles::IsVisible

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/Public/ChaosVehicles.h, строка 23 · function

```
bool UChaosVehicles::IsVisible()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1420517"></a>

## FChaosVehiclesEngineModule::StartupModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/Public/ChaosVehiclesEngineModule.h, строка 10 · function

```
void FChaosVehiclesEngineModule::StartupModule()
```

Границы Ctags · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1420518"></a>

## FChaosVehiclesEngineModule::ShutdownModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesEngine/Public/ChaosVehiclesEngineModule.h, строка 11 · function

```
void FChaosVehiclesEngineModule::ShutdownModule()
```

Границы Ctags · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1420519"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FChaosVDRuntimeModule,ChaosVDRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1420520"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosVDRuntime)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1420521"></a>

## __anon77e9db380102

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 25 · function

```
__anon77e9db380102(const TArray<FString>& Args)
```

Лямбда AST · строки 25–30

```
24 Захват лямбды — []
26 Вложенное определение — UE_AUTORTFM_ONCOMMIT(Args)
29 Операция — ;
```

<a id="sym-1420522"></a>

## __anon77e9db380202

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 37 · function

```
__anon77e9db380202(const TArray<FString>& Args)
```

Лямбда AST · строки 37–42

```
36 Захват лямбды — []
38 Вложенное определение — UE_AUTORTFM_ONCOMMIT(Args)
41 Операция — ;
```

<a id="sym-1420523"></a>

## FChaosVDRuntimeModule::FChaosVDRuntimeModule

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 58 · function

```
FChaosVDRuntimeModule::FChaosVDRuntimeModule()
```

AST · строки 58–64

```
59 Инициализирует — : FRuntimeModule(LogChaosVDRuntime, Chaos::VD::DebuggerGuid)
61 Записывает в DebuggerName значение TEXT("ChaosVD")
62 Записывает в AutoRecordCommand значение TEXT("StartCVDRecording")
63 Записывает в HostAddressCommand значение TEXT("CVDHost")
```

<a id="sym-1420524"></a>

## FChaosVDRuntimeModule::Get

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 66 · function

```
FChaosVDRuntimeModule & FChaosVDRuntimeModule::Get()
```

Границы Ctags · строки 66–69

```
68 Возвращает FModuleManager::Get().LoadModuleChecked<FChaosVDRuntimeModule>(TEXT("ChaosVDRuntime"))
```

<a id="sym-1420525"></a>

## FChaosVDRuntimeModule::StartupModule

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 71 · function

```
void FChaosVDRuntimeModule::StartupModule()
```

AST · строки 71–79

```
73 Если (!TryRecordOnStartup())
75   Ветка препроцессора — #if UE_TRACE_ENABLED || UE_TRACE_MINIMAL_ENABLED
76     Вызывает UE::Trace::ToggleChannel(TEXT("ChaosVDChannel"), false)
```

<a id="sym-1420526"></a>

## FChaosVDRuntimeModule::ShutdownModule

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 81 · function

```
void FChaosVDRuntimeModule::ShutdownModule()
```

AST · строки 81–87

```
83 Если (IsRecording())
85   Вызывает StopRecording()
```

<a id="sym-1420527"></a>

## FChaosVDRuntimeModule::GenerateUniqueID

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 89 · function

```
int32 FChaosVDRuntimeModule::GenerateUniqueID()
```

AST с фрагментами · строки 89–98

```
91 Объявляет — int32 NewID = 0;
92 Операция — UE_AUTORTFM_OPEN { NewID = LastGeneratedID++; }
97 Возвращает NewID
```

<a id="sym-1420528"></a>

## FChaosVDRuntimeModule::GetLastRecordingFileNamePath

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 100 · function

```
FString FChaosVDRuntimeModule::GetLastRecordingFileNamePath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FString()
```

<a id="sym-1420529"></a>

## FChaosVDRuntimeModule::OnEnableRequiredTraceChannelsInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 105 · function

```
void FChaosVDRuntimeModule::OnEnableRequiredTraceChannelsInternal()
```

AST · строки 105–114

```
107 Ветка препроцессора — #if UE_TRACE_ENABLED || UE_TRACE_MINIMAL_ENABLED
108   Вызывает UE::Trace::ToggleChannel(TEXT("ChaosVDChannel"), true)
111 Ветка препроцессора — #if UE_TRACE_ENABLED
112   Вызывает UE::Trace::ToggleChannel(TEXT("Log"), true)
```

<a id="sym-1420530"></a>

## FChaosVDRuntimeModule::OnRecordingStartedInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 116 · function

```
void FChaosVDRuntimeModule::OnRecordingStartedInternal()
```

AST · строки 116–137

```
118 Объявляет — constexpr int32 MinAllowedTimeInSecondsBetweenCaptures = 1;
119 Объявляет — const int32 ConfiguredTimeBetweenCaptures = CVarChaosVDGTimeBetweenFullCaptures->GetInt();
121 Вызывает ensureAlwaysMsgf(ConfiguredTimeBetweenCaptures > MinAllowedTimeInSecondsBetweenCaptures, TEXT("The minimum allowed time interval between full captures is [%d] seconds, but [%d] seconds were configured. Clamping to [%d] seconds"), MinAllowedTimeInSecondsBetweenCaptures, ConfiguredTimeBetweenCaptures, MinAllowedTimeInSecondsBetweenCaptures)
125 Записывает в FullCaptureRequesterHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FChaosVDRuntimeModule::RequestFullCapture), FMath::Clamp(ConfiguredTimeBetweenCaptures, MinAllowedTimeInSecondsBetweenCaptures, TNumericLimits<int32>::Max()))
129 Объявляет — UE::TReadScopeLock ReadLock(DelegatesRWLock);
130 Вызывает RecordingStartedDelegate.Broadcast()
134 Объявляет — UE::TReadScopeLock ReadLock(DelegatesRWLock);
135 Вызывает PostRecordingStartedDelegate.Broadcast()
```

<a id="sym-1420531"></a>

## FChaosVDRuntimeModule::OnRecordingStartFailedInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 139 · function

```
void FChaosVDRuntimeModule::OnRecordingStartFailedInternal(const FText & FailureReason)
```

AST · строки 139–145

```
142 Объявляет — UE::TReadScopeLock ReadLock(DelegatesRWLock);
143 Вызывает RecordingStartFailedDelegate.Broadcast(FailureReason)
```

<a id="sym-1420532"></a>

## FChaosVDRuntimeModule::OnRecordingStoppedInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 147 · function

```
void FChaosVDRuntimeModule::OnRecordingStoppedInternal()
```

AST · строки 147–160

```
150 Объявляет — UE::TReadScopeLock ReadLock(DelegatesRWLock);
151 Вызывает RecordingStopDelegate.Broadcast()
154 Если (FullCaptureRequesterHandle.IsValid())
156   Вызывает FTSTicker::RemoveTicker(FullCaptureRequesterHandle)
158   Вызывает FullCaptureRequesterHandle.Reset()
```

<a id="sym-1420533"></a>

## FChaosVDRuntimeModule::GetCurrentTraceSessionDetails

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 164 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDTraceDetails FChaosVDRuntimeModule::GetCurrentTraceSessionDetails() const
```

AST · строки 164–167

```
166 Возвращает {}
```

<a id="sym-1420534"></a>

## FChaosVDRuntimeModule::RequestFullCapture

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 171 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FChaosVDRuntimeModule::RequestFullCapture(float DeltaTime)
```

AST · строки 171–177

```
174 Объявляет — UE::TReadScopeLock ReadLock(DelegatesRWLock);
175 Вызывает PerformFullCaptureDelegate.Broadcast(EChaosVDFullCaptureFlags::Particles)
176 Возвращает true
```

<a id="sym-1420535"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosVisualDebugger/Private/ChaosVDRuntimeModule.cpp, строка 182 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ChaosVDRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1420536"></a>

## FChaosVDBVCellElementDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDAccelerationStructureDataWrappers.cpp, строка 13 · function

```
bool FChaosVDBVCellElementDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 13–28

```
15 Операция — Ar << bHasValidData
17 Если (!bHasValidData)
19   Возвращает !Ar.IsError()
22 Операция — Ar << Bounds
23 Операция — Ar << ParticleIndex
24 Операция — Ar << StartIdx
25 Операция — Ar << EndIdx
27 Возвращает !Ar.IsError()
```

<a id="sym-1420537"></a>

## FChaosVDBoundingVolumeDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDAccelerationStructureDataWrappers.cpp, строка 30 · function

```
bool FChaosVDBoundingVolumeDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 30–46

```
32 Операция — Ar << bHasValidData
34 Если (!bHasValidData)
36   Возвращает !Ar.IsError()
39 Операция — Ar << SolverId
40 Операция — Ar << Type
41 Операция — Ar << MElementsCounts
42 Операция — Ar << MElements
43 Операция — Ar << MaxPayloadBounds
45 Возвращает !Ar.IsError()
```

<a id="sym-1420538"></a>

## FChaosVDAABBTreeNodeDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDAccelerationStructureDataWrappers.cpp, строка 48 · function

```
bool FChaosVDAABBTreeNodeDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 48–80

```
50 Операция — Ar << bHasValidData
52 Если (!bHasValidData)
54   Возвращает !Ar.IsError()
57 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ChildrenBounds)
58 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ChildrenNodes)
60 Операция — Ar << ParentNode
62 Объявляет — EChaosVDAABBTreeNodeFlags PackedFlags = EChaosVDAABBTreeNodeFlags::None;
66 Если (Ar.IsLoading())
68   Операция — Ar << PackedFlags
69   Вызывает CVD_UNPACK_BITFIELD_DATA(bLeaf, PackedFlags, EChaosVDAABBTreeNodeFlags::IsLeaf)
70   Вызывает CVD_UNPACK_BITFIELD_DATA(bDirtyNode, PackedFlags, EChaosVDAABBTreeNodeFlags::IsDirty)
72 Иначе
74   Вызывает CVD_PACK_BITFIELD_DATA(bLeaf, PackedFlags, EChaosVDAABBTreeNodeFlags::IsLeaf)
75   Вызывает CVD_PACK_BITFIELD_DATA(bDirtyNode, PackedFlags, EChaosVDAABBTreeNodeFlags::IsDirty)
76   Операция — Ar << PackedFlags
79 Возвращает !Ar.IsError()
```

<a id="sym-1420539"></a>

## FChaosVDAABBTreePayloadBoundsElement::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDAccelerationStructureDataWrappers.cpp, строка 82 · function

```
bool FChaosVDAABBTreePayloadBoundsElement::Serialize(FArchive & Ar)
```

AST · строки 82–101

```
84 Операция — Ar << bHasValidData
86 Если (!bHasValidData)
88   Возвращает !Ar.IsError()
91 Операция — Ar << ParticleIndex
92 Операция — Ar << Bounds
94 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
95 Если (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) >= FFortniteSeasonBranchObjectVersion::CVDSerializationFixMissingSerializationProperties)
97   Операция — Ar << ActualBounds
100 Возвращает !Ar.IsError()
```

<a id="sym-1420540"></a>

## FChaosVDAABBTreeLeafDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDAccelerationStructureDataWrappers.cpp, строка 103 · function

```
bool FChaosVDAABBTreeLeafDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 103–116

```
105 Операция — Ar << bHasValidData
107 Если (!bHasValidData)
109   Возвращает !Ar.IsError()
112 Операция — Ar << Elements
113 Операция — Ar << Bounds
115 Возвращает !Ar.IsError()
```

<a id="sym-1420541"></a>

## FChaosVDAABBTreeDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDAccelerationStructureDataWrappers.cpp, строка 118 · function

```
bool FChaosVDAABBTreeDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 118–141

```
120 Операция — Ar << bHasValidData
122 Если (!bHasValidData)
124   Возвращает !Ar.IsError()
127 Операция — Ar << SolverId
128 Операция — Ar << RootNodeIndex
129 Операция — Ar << bDynamicTree
130 Операция — Ar << Nodes
131 Операция — Ar << BoundingVolumeLeafs
132 Операция — Ar << TreeArrayLeafs
133 Операция — Ar << MaxPayloadBounds
134 Операция — Ar << MaxTreeDepth
135 Операция — Ar << MaxChildrenInLeaf
136 Операция — Ar << LeavesNum
137 Операция — Ar << NodesNum
138 Операция — Ar << Type
140 Возвращает !Ar.IsError()
```

<a id="sym-1420542"></a>

## FChaosVDCameraDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCameraDataWrapper.cpp, строка 9 · function

```
bool FChaosVDCameraDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 9–20

```
11 Операция — Ar << Camera.CameraName
12 Операция — Ar << Camera.ActorName
13 Операция — Ar << Camera.ActorAssetPath
14 Операция — Ar << Camera.MapAssetPath
15 Операция — Ar << Position
16 Операция — Ar << Rotation
17 Операция — Ar << FOV
19 Возвращает !Ar.IsError()
```

<a id="sym-1420543"></a>

## FChaosVDCharacterGroundConstraintStateDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.cpp, строка 11 · function

```
bool FChaosVDCharacterGroundConstraintStateDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 11–30

```
13 Операция — Ar << bHasValidData
14 Если (!bHasValidData)
16   Возвращает !Ar.IsError()
19 Операция — Ar << Island
20 Операция — Ar << Level
21 Операция — Ar << Color
22 Операция — Ar << IslandSize
24 Операция — Ar << bDisabled
26 Операция — Ar << SolverAppliedForce
27 Операция — Ar << SolverAppliedTorque
29 Возвращает !Ar.IsError()
```

<a id="sym-1420544"></a>

## FChaosVDCharacterGroundConstraintSettingsDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.cpp, строка 32 · function

```
bool FChaosVDCharacterGroundConstraintSettingsDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 32–51

```
34 Операция — Ar << bHasValidData
35 Если (!bHasValidData)
37   Возвращает !Ar.IsError()
40 Операция — Ar << VerticalAxis
41 Операция — Ar << TargetHeight
42 Операция — Ar << RadialForceLimit
43 Операция — Ar << FrictionForceLimit
44 Операция — Ar << TwistTorqueLimit
45 Операция — Ar << SwingTorqueLimit
46 Операция — Ar << CosMaxWalkableSlopeAngle
47 Операция — Ar << DampingFactor
48 Операция — Ar << AssumedOnGroundHeight
50 Возвращает !Ar.IsError()
```

<a id="sym-1420545"></a>

## FChaosVDCharacterGroundConstraintDataDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.cpp, строка 53 · function

```
bool FChaosVDCharacterGroundConstraintDataDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 53–68

```
55 Операция — Ar << bHasValidData
56 Если (!bHasValidData)
58   Возвращает !Ar.IsError()
61 Операция — Ar << GroundNormal
62 Операция — Ar << TargetDeltaPosition
63 Операция — Ar << TargetDeltaFacing
64 Операция — Ar << GroundDistance
65 Операция — Ar << CosMaxWalkableSlopeAngle
67 Возвращает !Ar.IsError()
```

<a id="sym-1420546"></a>

## FChaosVDCharacterGroundConstraint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.cpp, строка 71 · function

```
bool FChaosVDCharacterGroundConstraint::Serialize(FArchive & Ar)
```

AST · строки 71–90

```
73 Операция — Ar << bHasValidData
74 Если (!bHasValidData)
76   Возвращает !Ar.IsError()
79 Операция — Ar << SolverID
80 Операция — Ar << ConstraintIndex
82 Операция — Ar << CharacterParticleIndex
83 Операция — Ar << GroundParticleIndex
85 Операция — Ar << State
86 Операция — Ar << Settings
87 Операция — Ar << Data
89 Возвращает !Ar.IsError()
```

<a id="sym-1420547"></a>

## FChaosVDCharacterGroundConstraint::GetParticleIDAtSlot

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.cpp, строка 92 · function

```
int32 FChaosVDCharacterGroundConstraint::GetParticleIDAtSlot(EChaosVDParticlePairIndex IndexSlot) const
```

AST · строки 92–103

```
94 Выбор ветви — switch (IndexSlot)
96   Ветка EChaosVDParticlePairIndex::Index_0
97     Возвращает CharacterParticleIndex
98   Ветка EChaosVDParticlePairIndex::Index_1
99     Возвращает GroundParticleIndex
100   Ветка default
101     Возвращает INDEX_NONE
```

<a id="sym-1420548"></a>

## FChaosVDContactPoint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 13 · function

```
bool FChaosVDContactPoint::Serialize(FArchive & Ar)
```

AST · строки 13–22

```
15 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ShapeContactPoints)
16 Операция — Ar << ShapeContactNormal
17 Операция — Ar << Phi
18 Операция — Ar << FaceIndex
19 Операция — Ar << ContactType
21 Возвращает !Ar.IsError()
```

<a id="sym-1420549"></a>

## FChaosVDManifoldPoint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 24 · function

```
bool FChaosVDManifoldPoint::Serialize(FArchive & Ar)
```

AST · строки 24–65

```
26 Объявляет — EChaosVDManifoldPointFlags PackedFlags = EChaosVDManifoldPointFlags::None;
31 Если (Ar.IsLoading())
33   Операция — Ar << PackedFlags
34   Вызывает CVD_UNPACK_BITFIELD_DATA(bDisabled, PackedFlags, EChaosVDManifoldPointFlags::Disabled)
35   Вызывает CVD_UNPACK_BITFIELD_DATA(bWasRestored, PackedFlags, EChaosVDManifoldPointFlags::WasRestored)
36   Вызывает CVD_UNPACK_BITFIELD_DATA(bWasReplaced, PackedFlags, EChaosVDManifoldPointFlags::WasReplaced)
37   Вызывает CVD_UNPACK_BITFIELD_DATA(bHasStaticFrictionAnchor, PackedFlags, EChaosVDManifoldPointFlags::HasStaticFrictionAnchor)
38   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsValid, PackedFlags, EChaosVDManifoldPointFlags::IsValid)
39   Вызывает CVD_UNPACK_BITFIELD_DATA(bInsideStaticFrictionCone, PackedFlags, EChaosVDManifoldPointFlags::InsideStaticFrictionCone)
41 Иначе
43   Вызывает CVD_PACK_BITFIELD_DATA(bDisabled, PackedFlags, EChaosVDManifoldPointFlags::Disabled)
44   Вызывает CVD_PACK_BITFIELD_DATA(bWasRestored, PackedFlags, EChaosVDManifoldPointFlags::WasRestored)
45   Вызывает CVD_PACK_BITFIELD_DATA(bWasReplaced, PackedFlags, EChaosVDManifoldPointFlags::WasReplaced)
46   Вызывает CVD_PACK_BITFIELD_DATA(bHasStaticFrictionAnchor, PackedFlags, EChaosVDManifoldPointFlags::HasStaticFrictionAnchor)
47   Вызывает CVD_PACK_BITFIELD_DATA(bIsValid, PackedFlags, EChaosVDManifoldPointFlags::IsValid)
48   Вызывает CVD_PACK_BITFIELD_DATA(bInsideStaticFrictionCone, PackedFlags, EChaosVDManifoldPointFlags::InsideStaticFrictionCone)
49   Операция — Ar << PackedFlags
52 Операция — Ar << NetPushOut
53 Операция — Ar << NetImpulse
55 Операция — Ar << TargetPhi
56 Операция — Ar << InitialPhi
58 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ShapeAnchorPoints)
59 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, InitialShapeContactPoints)
61 Операция — Ar << ContactPoint
62 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ShapeContactPoints)
64 Возвращает true
```

<a id="sym-1420550"></a>

## FChaosVDCollisionMaterial::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 67 · function

```
bool FChaosVDCollisionMaterial::Serialize(FArchive & Ar)
```

AST · строки 67–83

```
69 Операция — Ar << FaceIndex
70 Операция — Ar << MaterialDynamicFriction
71 Операция — Ar << MaterialStaticFriction
72 Операция — Ar << MaterialRestitution
73 Операция — Ar << DynamicFriction
74 Операция — Ar << StaticFriction
75 Операция — Ar << Restitution
76 Операция — Ar << RestitutionThreshold
77 Операция — Ar << InvMassScale0
78 Операция — Ar << InvMassScale1
79 Операция — Ar << InvInertiaScale0
80 Операция — Ar << InvInertiaScale1
82 Возвращает true
```

<a id="sym-1420551"></a>

## FChaosVDConstraint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 85 · function

```
bool FChaosVDConstraint::Serialize(FArchive & Ar)
```

AST · строки 85–151

```
87 Объявляет — EChaosVDConstraintFlags PackedFlags = EChaosVDConstraintFlags::None;
92 Если (Ar.IsLoading())
94   Операция — Ar << PackedFlags
95   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsCurrent, PackedFlags, EChaosVDConstraintFlags::IsCurrent)
96   Вызывает CVD_UNPACK_BITFIELD_DATA(bDisabled, PackedFlags, EChaosVDConstraintFlags::Disabled)
97   Вызывает CVD_UNPACK_BITFIELD_DATA(bUseManifold, PackedFlags, EChaosVDConstraintFlags::UseManifold)
98   Вызывает CVD_UNPACK_BITFIELD_DATA(bUseIncrementalManifold, PackedFlags, EChaosVDConstraintFlags::UseIncrementalManifold)
99   Вызывает CVD_UNPACK_BITFIELD_DATA(bCanRestoreManifold, PackedFlags, EChaosVDConstraintFlags::CanRestoreManifold)
100   Вызывает CVD_UNPACK_BITFIELD_DATA(bWasManifoldRestored, PackedFlags, EChaosVDConstraintFlags::WasManifoldRestored)
101   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsQuadratic0, PackedFlags, EChaosVDConstraintFlags::IsQuadratic0)
102   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsProbe, PackedFlags, EChaosVDConstraintFlags::IsProbe)
103   Вызывает CVD_UNPACK_BITFIELD_DATA(bCCDEnabled, PackedFlags, EChaosVDConstraintFlags::CCDEnabled)
104   Вызывает CVD_UNPACK_BITFIELD_DATA(bCCDSweepEnabled, PackedFlags, EChaosVDConstraintFlags::CCDSweepEnabled)
105   Вызывает CVD_UNPACK_BITFIELD_DATA(bModifierApplied, PackedFlags, EChaosVDConstraintFlags::ModifierApplied)
106   Вызывает CVD_UNPACK_BITFIELD_DATA(bMaterialSet, PackedFlags, EChaosVDConstraintFlags::MaterialSet)
108 Иначе
110   Вызывает CVD_PACK_BITFIELD_DATA(bIsCurrent, PackedFlags, EChaosVDConstraintFlags::IsCurrent)
111   Вызывает CVD_PACK_BITFIELD_DATA(bDisabled, PackedFlags, EChaosVDConstraintFlags::Disabled)
112   Вызывает CVD_PACK_BITFIELD_DATA(bUseManifold, PackedFlags, EChaosVDConstraintFlags::UseManifold)
113   Вызывает CVD_PACK_BITFIELD_DATA(bUseIncrementalManifold, PackedFlags, EChaosVDConstraintFlags::UseIncrementalManifold)
114   Вызывает CVD_PACK_BITFIELD_DATA(bCanRestoreManifold, PackedFlags, EChaosVDConstraintFlags::CanRestoreManifold)
115   Вызывает CVD_PACK_BITFIELD_DATA(bWasManifoldRestored, PackedFlags, EChaosVDConstraintFlags::WasManifoldRestored)
116   Вызывает CVD_PACK_BITFIELD_DATA(bIsQuadratic0, PackedFlags, EChaosVDConstraintFlags::IsQuadratic0)
117   Вызывает CVD_PACK_BITFIELD_DATA(bIsProbe, PackedFlags, EChaosVDConstraintFlags::IsProbe)
118   Вызывает CVD_PACK_BITFIELD_DATA(bCCDEnabled, PackedFlags, EChaosVDConstraintFlags::CCDEnabled)
119   Вызывает CVD_PACK_BITFIELD_DATA(bCCDSweepEnabled, PackedFlags, EChaosVDConstraintFlags::CCDSweepEnabled)
120   Вызывает CVD_PACK_BITFIELD_DATA(bModifierApplied, PackedFlags, EChaosVDConstraintFlags::ModifierApplied)
121   Вызывает CVD_PACK_BITFIELD_DATA(bMaterialSet, PackedFlags, EChaosVDConstraintFlags::MaterialSet)
122   Операция — Ar << PackedFlags
125 Операция — Ar << Material
126 Операция — Ar << AccumulatedImpulse
127 Операция — Ar << ShapesType
129 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ShapeWorldTransforms)
130 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ImplicitTransforms)
132 Операция — Ar << CullDistance
133 Операция — Ar << CollisionMargins
134 Операция — Ar << CollisionTolerance
135 Операция — Ar << ClosestManifoldPointIndex
136 Операция — Ar << ExpectedNumManifoldPoints
137 Операция — Ar << LastShapeWorldPositionDelta
138 Операция — Ar << LastShapeWorldRotationDelta
139 Операция — Ar << Stiffness
140 Операция — Ar << MinInitialPhi
141 Операция — Ar << InitialOverlapDepenetrationVelocity
142 Операция — Ar << CCDTimeOfImpact
143 Операция — Ar << CCDEnablePenetration
144 Операция — Ar << CCDTargetPenetration
145 Операция — Ar << ManifoldPoints
146 Операция — Ar << SolverID
147 Операция — Ar << Particle0Index
148 Операция — Ar << Particle1Index
150 Возвращает !Ar.IsError()
```

<a id="sym-1420552"></a>

## FChaosVDParticlePairMidPhase::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 153 · function

```
bool FChaosVDParticlePairMidPhase::Serialize(FArchive & Ar)
```

AST · строки 153–192

```
155 Операция — Ar << SolverID
158 Объявляет — EChaosVDMidPhaseFlags PackedFlags = EChaosVDMidPhaseFlags::None;
163 Если (Ar.IsLoading())
165   Операция — Ar << PackedFlags
166   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsActive, PackedFlags, EChaosVDMidPhaseFlags::IsActive)
167   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsCCD, PackedFlags, EChaosVDMidPhaseFlags::IsCCD)
168   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsCCDActive, PackedFlags, EChaosVDMidPhaseFlags::IsCCDActive)
169   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsCCDActive, PackedFlags, EChaosVDMidPhaseFlags::IsCCDActive)
170   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsSleeping, PackedFlags, EChaosVDMidPhaseFlags::IsSleeping)
171   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsModified, PackedFlags, EChaosVDMidPhaseFlags::IsModified)
173 Иначе
175   Вызывает CVD_PACK_BITFIELD_DATA(bIsActive, PackedFlags, EChaosVDMidPhaseFlags::IsActive)
176   Вызывает CVD_PACK_BITFIELD_DATA(bIsCCD, PackedFlags, EChaosVDMidPhaseFlags::IsCCD)
177   Вызывает CVD_PACK_BITFIELD_DATA(bIsCCDActive, PackedFlags, EChaosVDMidPhaseFlags::IsCCDActive)
178   Вызывает CVD_PACK_BITFIELD_DATA(bIsCCDActive, PackedFlags, EChaosVDMidPhaseFlags::IsCCDActive)
179   Вызывает CVD_PACK_BITFIELD_DATA(bIsSleeping, PackedFlags, EChaosVDMidPhaseFlags::IsSleeping)
180   Вызывает CVD_PACK_BITFIELD_DATA(bIsModified, PackedFlags, EChaosVDMidPhaseFlags::IsModified)
181   Операция — Ar << PackedFlags
184 Операция — Ar << LastUsedEpoch
186 Операция — Ar << Particle0Idx
187 Операция — Ar << Particle1Idx
189 Операция — Ar << Constraints
191 Возвращает !Ar.IsError()
```

<a id="sym-1420553"></a>

## FChaosVDCollisionFilterData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 194 · function

```
bool FChaosVDCollisionFilterData::Serialize(FArchive & Ar)
```

AST · строки 194–202

```
196 Операция — Ar << Word0
197 Операция — Ar << Word1
198 Операция — Ar << Word2
199 Операция — Ar << Word3
201 Возвращает !Ar.IsError()
```

<a id="sym-1420554"></a>

## FChaosVDCollisionFilterDataV2::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 204 · function

```
bool FChaosVDCollisionFilterDataV2::Serialize(FArchive & Ar)
```

AST · строки 204–214

```
206 Операция — Ar << OwnerId
207 Операция — Ar << ComponentId
208 Операция — Ar << OverlapMask
209 Операция — Ar << BlockMask
210 Операция — Ar << CollisionChannelMask
211 Операция — Ar << MaskFilterAndFlags
213 Возвращает !Ar.IsError()
```

<a id="sym-1420555"></a>

## FChaosVDCollisionFilterDataV2::GetMaskFilter

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 216 · function

```
uint8 FChaosVDCollisionFilterDataV2::GetMaskFilter() const
```

AST · строки 216–220

```
218 Объявляет — const uint64 Result = (MaskFilterAndFlags & MaskFilterMask) >> MaskFilterOffset;
219 Возвращает static_cast<uint8>(Result)
```

<a id="sym-1420556"></a>

## FChaosVDCollisionFilterDataV2::GetFlags

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 222 · function

```
uint32 FChaosVDCollisionFilterDataV2::GetFlags() const
```

AST · строки 222–225

```
224 Возвращает MaskFilterAndFlags & FlagsMask
```

<a id="sym-1420557"></a>

## FChaosVDCollisionFilterDataV2::SetMaskFilterAndFlags

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 227 · function

```
void FChaosVDCollisionFilterDataV2::SetMaskFilterAndFlags(uint32 InMaskFilter,uint32 InFlags)
```

AST · строки 227–232

```
229 Объявляет — const uint64 MaskFilterPart = ((uint64)InMaskFilter << MaskFilterOffset) & MaskFilterMask;
230 Объявляет — const uint64 FlagsPart = InFlags & FlagsMask;
231 Записывает в MaskFilterAndFlags значение MaskFilterPart | FlagsPart
```

<a id="sym-1420558"></a>

## FChaosVDCollisionFilterDataV2::LoadLegacy

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 235 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FChaosVDCollisionFilterDataV2::LoadLegacy(const FChaosVDCollisionFilterData & QueryData,const FChaosVDCollisionFilterData & SimData)
```

AST · строки 235–250

```
237 Записывает в bLoadedFromLegacy значение true
238 Записывает в OwnerId значение QueryData.Word0
239 Записывает в BlockMask значение QueryData.Word1
240 Записывает в OverlapMask значение QueryData.Word2
241 Записывает в ComponentId значение SimData.Word2
244 Объявляет — const uint32 CollisionChannelIndex = (QueryData.Word3 & CollisionChannelIndexMask) >> CollisionChannelIndexOffset;
245 Записывает в MaskFilterAndFlags значение QueryData.Word3 & ~CollisionChannelIndexMask
246 Записывает в CollisionChannelMask значение 1LLU << CollisionChannelIndex
248 Записывает в LegacySimBlockMask значение SimData.Word1
249 Записывает в LegacySimWord3 значение SimData.Word3
```

<a id="sym-1420559"></a>

## FChaosVDCollisionFilterDataV2::ExtractWord3

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 253 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FChaosVDCollisionFilterDataV2::ExtractWord3(const uint32 Word3,uint8 & OutMaskFilter,uint8 & OutChannelIndex,uint32 & OutFlags)
```

AST · строки 253–258

```
255 Записывает в OutFlags значение (Word3 & FlagsMask)
256 Записывает в OutChannelIndex значение (Word3 & CollisionChannelIndexMask) >> CollisionChannelIndexOffset
257 Записывает в OutMaskFilter значение (Word3 & MaskFilterMask) >> MaskFilterOffset
```

<a id="sym-1420560"></a>

## FChaosVDShapeCollisionData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 260 · function

```
bool FChaosVDShapeCollisionData::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 260–310

```
262 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
264 Операция — Ar << CollisionTraceType
266 Объявляет — EChaosVDCollisionShapeDataFlags PackedFlags = EChaosVDCollisionShapeDataFlags::None;
271 Если (Ar.IsLoading())
273   Операция — Ar << PackedFlags
274   Вызывает CVD_UNPACK_BITFIELD_DATA(bSimCollision, PackedFlags, EChaosVDCollisionShapeDataFlags::SimCollision)
275   Вызывает CVD_UNPACK_BITFIELD_DATA(bQueryCollision, PackedFlags, EChaosVDCollisionShapeDataFlags::QueryCollision)
276   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsProbe, PackedFlags, EChaosVDCollisionShapeDataFlags::IsProbe)
278 Иначе
280   Вызывает CVD_PACK_BITFIELD_DATA(bSimCollision, PackedFlags, EChaosVDCollisionShapeDataFlags::SimCollision)
281   Вызывает CVD_PACK_BITFIELD_DATA(bQueryCollision, PackedFlags, EChaosVDCollisionShapeDataFlags::QueryCollision)
282   Вызывает CVD_PACK_BITFIELD_DATA(bIsProbe, PackedFlags, EChaosVDCollisionShapeDataFlags::IsProbe)
283   Операция — Ar << PackedFlags
286 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SimAndQueryDataSupportInChaosVisualDebugger)
288   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CollisionFilter64Bit)
290     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
291     Ветка препроцессора — #if !WITH_EDITORONLY_DATA
292       Объявляет — FChaosVDCollisionFilterData SimData_DEPRECATED, QueryData_DEPRECATED;
295     Операция — Ar << SimData_DEPRECATED
296     Операция — Ar << QueryData_DEPRECATED
297     Если (Ar.IsLoading())
299       Вызывает FilterData.LoadLegacy(QueryData_DEPRECATED, SimData_DEPRECATED)
301     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
303   Иначе
305     Операция — Ar << FilterData
309 Возвращает !Ar.IsError()
```

<a id="sym-1420561"></a>

## FChaosVDShapeCollisionData::operator ==

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 312 · function

```
bool FChaosVDShapeCollisionData::operator ==(const FChaosVDShapeCollisionData & Other) const
```

AST · строки 312–319

```
314 Возвращает CollisionTraceType == Other.CollisionTraceType && bSimCollision == Other.bSimCollision && bQueryCollision == Other.bQueryCollision && bIsProbe == Other.bIsProbe && FilterData == Other.FilterData
```

<a id="sym-1420562"></a>

## FChaosVDCollisionChannelInfo::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 321 · function

```
bool FChaosVDCollisionChannelInfo::Serialize(FArchive & Ar)
```

AST · строки 321–330

```
323 Операция — Ar << DisplayName
325 Операция — Ar << CollisionChannel
327 Операция — Ar << bIsTraceType
329 Возвращает !Ar.IsError()
```

<a id="sym-1420563"></a>

## FChaosVDCollisionChannelsInfoContainer::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDCollisionDataWrappers.cpp, строка 332 · function

```
bool FChaosVDCollisionChannelsInfoContainer::Serialize(FArchive & Ar)
```

AST · строки 332–350

```
334 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
335 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CollisionFilter64Bit)
337   Объявляет — constexpr uint32 Size = 32;
338   Вызывает CollisionChannelInfos.SetNum(Size)
339   Цикл — for (uint32 I = 0; I < Size; ++I)
341     Операция — Ar << CollisionChannelInfos[I]
344 Иначе
346   Операция — Ar << CollisionChannelInfos
349 Возвращает !Ar.IsError()
```

<a id="sym-1420564"></a>

## FChaosVDDebugDrawShapeBase::SerializeBase_Internal

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDDebugShapeDataWrapper.cpp, строка 14 · function

```
void FChaosVDDebugDrawShapeBase::SerializeBase_Internal(FArchive & Ar)
```

AST · строки 14–25

```
16 Операция — Ar << SolverID
17 Операция — Ar << Tag
18 Операция — Ar << Color
20 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
21 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::ThreadContextDataInChaosVisualDebuggerDebugDrawData)
23   Операция — Ar << ThreadContext
```

<a id="sym-1420565"></a>

## FChaosVDDebugDrawBoxDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDDebugShapeDataWrapper.cpp, строка 27 · function

```
bool FChaosVDDebugDrawBoxDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 27–41

```
29 Операция — Ar << bHasValidData
31 Если (!bHasValidData)
33   Возвращает !Ar.IsError()
36 Вызывает SerializeBase_Internal(Ar)
38 Операция — Ar << Box
40 Возвращает !Ar.IsError()
```

<a id="sym-1420566"></a>

## FChaosVDDebugDrawSphereDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDDebugShapeDataWrapper.cpp, строка 43 · function

```
bool FChaosVDDebugDrawSphereDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 43–58

```
45 Операция — Ar << bHasValidData
47 Если (!bHasValidData)
49   Возвращает !Ar.IsError()
52 Вызывает SerializeBase_Internal(Ar)
54 Операция — Ar << Origin
55 Операция — Ar << Radius
57 Возвращает !Ar.IsError()
```

<a id="sym-1420567"></a>

## FChaosVDDebugDrawLineDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDDebugShapeDataWrapper.cpp, строка 60 · function

```
bool FChaosVDDebugDrawLineDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 60–76

```
62 Операция — Ar << bHasValidData
64 Если (!bHasValidData)
66   Возвращает !Ar.IsError()
69 Вызывает SerializeBase_Internal(Ar)
71 Операция — Ar << StartLocation
72 Операция — Ar << EndLocation
73 Операция — Ar << bIsArrow
75 Возвращает !Ar.IsError()
```

<a id="sym-1420568"></a>

## FChaosVDDebugDrawImplicitObjectDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDDebugShapeDataWrapper.cpp, строка 78 · function

```
bool FChaosVDDebugDrawImplicitObjectDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 78–93

```
80 Операция — Ar << bHasValidData
82 Если (!bHasValidData)
84   Возвращает !Ar.IsError()
87 Вызывает SerializeBase_Internal(Ar)
89 Операция — Ar << ImplicitObjectHash
90 Операция — Ar << ParentTransform
92 Возвращает !Ar.IsError()
```

<a id="sym-1420569"></a>

## FChaosVDJointStateDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDJointDataWrappers.cpp, строка 12 · function

```
bool FChaosVDJointStateDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 12–53

```
14 Операция — Ar << bHasValidData
15 Если (!bHasValidData)
17   Возвращает !Ar.IsError()
20 Операция — Ar << Island
21 Операция — Ar << Level
22 Операция — Ar << Color
23 Операция — Ar << IslandSize
25 Объявляет — EChaosVDJointStateFlags StateFlags = EChaosVDJointStateFlags::None;
27 Если (Ar.IsLoading())
29   Операция — Ar << StateFlags
30   Вызывает CVD_UNPACK_BITFIELD_DATA(bDisabled, StateFlags, EChaosVDJointStateFlags::Disabled)
31   Вызывает CVD_UNPACK_BITFIELD_DATA(bBroken, StateFlags, EChaosVDJointStateFlags::Broken)
32   Вызывает CVD_UNPACK_BITFIELD_DATA(bBreaking, StateFlags, EChaosVDJointStateFlags::Breaking)
33   Вызывает CVD_UNPACK_BITFIELD_DATA(bDriveTargetChanged, StateFlags, EChaosVDJointStateFlags::DriveTargetChanged)
34   Вызывает CVD_UNPACK_BITFIELD_DATA(bEnabledDuringResim, StateFlags, EChaosVDJointStateFlags::EnabledDuringResim)
36 Иначе
38   Вызывает CVD_PACK_BITFIELD_DATA(bDisabled, StateFlags, EChaosVDJointStateFlags::Disabled)
39   Вызывает CVD_PACK_BITFIELD_DATA(bBroken, StateFlags, EChaosVDJointStateFlags::Broken)
40   Вызывает CVD_PACK_BITFIELD_DATA(bBreaking, StateFlags, EChaosVDJointStateFlags::Breaking)
41   Вызывает CVD_PACK_BITFIELD_DATA(bDriveTargetChanged, StateFlags, EChaosVDJointStateFlags::DriveTargetChanged)
42   Вызывает CVD_PACK_BITFIELD_DATA(bEnabledDuringResim, StateFlags, EChaosVDJointStateFlags::EnabledDuringResim)
44   Операция — Ar << StateFlags
47 Операция — Ar << LinearImpulse
48 Операция — Ar << AngularImpulse
49 Операция — Ar << ResimType
50 Операция — Ar << SyncState
52 Возвращает !Ar.IsError()
```

<a id="sym-1420570"></a>

## FChaosVDGTJointStateDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDJointDataWrappers.cpp, строка 55 · function

```
bool FChaosVDGTJointStateDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 55–89

```
57 Операция — Ar << bHasValidData
58 Если (!bHasValidData)
60   Возвращает !Ar.IsError()
63 Объявляет — EChaosVDGTJointStateFlags StateFlags = EChaosVDGTJointStateFlags::None;
65 Если (Ar.IsLoading())
67   Операция — Ar << StateFlags
68   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsBreaking, StateFlags, EChaosVDGTJointStateFlags::IsBreaking)
69   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsBroken, StateFlags, EChaosVDGTJointStateFlags::IsBroken)
70   Вызывает CVD_UNPACK_BITFIELD_DATA(bDriveTargetChanged, StateFlags, EChaosVDGTJointStateFlags::DriveTargetChanged)
71   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsViolating, StateFlags, EChaosVDGTJointStateFlags::IsViolating)
73 Иначе
75   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsBreaking, StateFlags, EChaosVDGTJointStateFlags::IsBreaking)
76   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsBroken, StateFlags, EChaosVDGTJointStateFlags::IsBroken)
77   Вызывает CVD_UNPACK_BITFIELD_DATA(bDriveTargetChanged, StateFlags, EChaosVDGTJointStateFlags::DriveTargetChanged)
78   Вызывает CVD_UNPACK_BITFIELD_DATA(bIsViolating, StateFlags, EChaosVDGTJointStateFlags::IsViolating)
80   Операция — Ar << StateFlags
83 Операция — Ar << Force
84 Операция — Ar << Torque
85 Операция — Ar << LinearViolation
86 Операция — Ar << AngularViolation
88 Возвращает !Ar.IsError()
```

<a id="sym-1420571"></a>

## FChaosVDJointSolverSettingsDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDJointDataWrappers.cpp, строка 91 · function

```
bool FChaosVDJointSolverSettingsDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 91–152

```
93 Операция — Ar << bHasValidData
94 Если (!bHasValidData)
96   Возвращает !Ar.IsError()
99 Операция — Ar << SwingTwistAngleTolerance
100 Операция — Ar << PositionTolerance
101 Операция — Ar << AngleTolerance
102 Операция — Ar << MinParentMassRatio
103 Операция — Ar << MaxInertiaRatio
104 Операция — Ar << MinSolverStiffness
105 Операция — Ar << MaxSolverStiffness
106 Операция — Ar << NumIterationsAtMaxSolverStiffness
107 Операция — Ar << NumShockPropagationIterations
108 Операция — Ar << LinearStiffnessOverride
109 Операция — Ar << TwistStiffnessOverride
110 Операция — Ar << SwingStiffnessOverride
111 Операция — Ar << LinearProjectionOverride
112 Операция — Ar << AngularProjectionOverride
113 Операция — Ar << ShockPropagationOverride
114 Операция — Ar << LinearDriveStiffnessOverride
115 Операция — Ar << LinearDriveDampingOverride
116 Операция — Ar << AngularDriveStiffnessOverride
117 Операция — Ar << AngularDriveDampingOverride
118 Операция — Ar << SoftLinearStiffnessOverride
119 Операция — Ar << SoftLinearDampingOverride
120 Операция — Ar << SoftTwistStiffnessOverride
121 Операция — Ar << SoftTwistDampingOverride
122 Операция — Ar << SoftSwingStiffnessOverride
123 Операция — Ar << SoftSwingDampingOverride
125 Объявляет — EChaosVDJointSolverSettingsFlags Flags = EChaosVDJointSolverSettingsFlags::None;
127 Если (Ar.IsLoading())
129   Операция — Ar << Flags
130   Вызывает CVD_PACK_BITFIELD_DATA(bUseLinearSolver, Flags, EChaosVDJointSolverSettingsFlags::UseLinearSolver)
131   Вызывает CVD_PACK_BITFIELD_DATA(bSortEnabled, Flags, EChaosVDJointSolverSettingsFlags::SortEnabled)
132   Вызывает CVD_PACK_BITFIELD_DATA(bSolvePositionLast, Flags, EChaosVDJointSolverSettingsFlags::SolvePositionLast)
133   Вызывает CVD_PACK_BITFIELD_DATA(bUsePositionBasedDrives, Flags, EChaosVDJointSolverSettingsFlags::UsePositionBasedDrives)
134   Вызывает CVD_PACK_BITFIELD_DATA(bEnableTwistLimits, Flags, EChaosVDJointSolverSettingsFlags::EnableTwistLimits)
135   Вызывает CVD_PACK_BITFIELD_DATA(bEnableSwingLimits, Flags, EChaosVDJointSolverSettingsFlags::EnableSwingLimits)
136   Вызывает CVD_PACK_BITFIELD_DATA(bEnableDrives, Flags, EChaosVDJointSolverSettingsFlags::EnableDrives)
138 Иначе
140   Вызывает CVD_UNPACK_BITFIELD_DATA(bUseLinearSolver, Flags, EChaosVDJointSolverSettingsFlags::UseLinearSolver)
141   Вызывает CVD_UNPACK_BITFIELD_DATA(bSortEnabled, Flags, EChaosVDJointSolverSettingsFlags::SortEnabled)
142   Вызывает CVD_UNPACK_BITFIELD_DATA(bSolvePositionLast, Flags, EChaosVDJointSolverSettingsFlags::SolvePositionLast)
143   Вызывает CVD_UNPACK_BITFIELD_DATA(bUsePositionBasedDrives, Flags, EChaosVDJointSolverSettingsFlags::UsePositionBasedDrives)
144   Вызывает CVD_UNPACK_BITFIELD_DATA(bEnableTwistLimits, Flags, EChaosVDJointSolverSettingsFlags::EnableTwistLimits)
145   Вызывает CVD_UNPACK_BITFIELD_DATA(bEnableSwingLimits, Flags, EChaosVDJointSolverSettingsFlags::EnableSwingLimits)
146   Вызывает CVD_UNPACK_BITFIELD_DATA(bEnableDrives, Flags, EChaosVDJointSolverSettingsFlags::EnableDrives)
148   Операция — Ar << Flags
151 Возвращает !Ar.IsError()
```

<a id="sym-1420572"></a>

## FChaosVDJointSettingsDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDJointDataWrappers.cpp, строка 154 · function

```
bool FChaosVDJointSettingsDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 154–259

```
156 Операция — Ar << bHasValidData
157 Если (!bHasValidData)
159   Возвращает !Ar.IsError()
162 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ConnectorTransforms)
163 Операция — Ar << Stiffness
164 Операция — Ar << LinearProjection
165 Операция — Ar << AngularProjection
166 Операция — Ar << ShockPropagation
167 Операция — Ar << TeleportDistance
168 Операция — Ar << TeleportAngle
169 Операция — Ar << ParentInvMassScale
170 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, LinearMotionTypes)
171 Операция — Ar << LinearLimit
172 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, AngularMotionTypes)
173 Операция — Ar << AngularLimits
174 Операция — Ar << LinearSoftForceMode
175 Операция — Ar << AngularSoftForceMode
176 Операция — Ar << SoftLinearStiffness
177 Операция — Ar << SoftLinearDamping
178 Операция — Ar << SoftTwistStiffness
179 Операция — Ar << SoftTwistDamping
180 Операция — Ar << SoftSwingStiffness
181 Операция — Ar << SoftSwingDamping
182 Операция — Ar << LinearRestitution
183 Операция — Ar << TwistRestitution
184 Операция — Ar << SwingRestitution
185 Операция — Ar << LinearContactDistance
186 Операция — Ar << TwistContactDistance
187 Операция — Ar << SwingContactDistance
188 Операция — Ar << LinearDrivePositionTarget
189 Операция — Ar << LinearDriveVelocityTarget
190 Операция — Ar << LinearDriveForceMode
191 Операция — Ar << LinearDriveStiffness
192 Операция — Ar << LinearDriveDamping
193 Операция — Ar << LinearDriveMaxForce
194 Операция — Ar << AngularDrivePositionTarget
195 Операция — Ar << AngularDriveVelocityTarget
196 Операция — Ar << AngularDriveForceMode
197 Операция — Ar << AngularDriveStiffness
198 Операция — Ar << AngularDriveDamping
199 Операция — Ar << AngularDriveMaxTorque
200 Операция — Ar << LinearBreakForce
201 Операция — Ar << LinearPlasticityLimit
202 Операция — Ar << LinearPlasticityType
203 Операция — Ar << LinearPlasticityInitialDistanceSquared
204 Операция — Ar << AngularBreakTorque
205 Операция — Ar << AngularPlasticityLimit
206 Операция — Ar << ContactTransferScale
208 Объявляет — EChaosVDJointSettingsFlags Flags = EChaosVDJointSettingsFlags::None;
210 Если (Ar.IsLoading())
212   Операция — Ar << Flags
213   Вызывает CVD_PACK_BITFIELD_DATA(bCollisionEnabled, Flags, EChaosVDJointSettingsFlags::CollisionEnabled)
214   Вызывает CVD_PACK_BITFIELD_DATA(bMassConditioningEnabled, Flags, EChaosVDJointSettingsFlags::MassConditioningEnabled)
215   Вызывает CVD_PACK_BITFIELD_DATA(bSoftLinearLimitsEnabled, Flags, EChaosVDJointSettingsFlags::SoftLinearLimitsEnabled)
216   Вызывает CVD_PACK_BITFIELD_DATA(bSoftTwistLimitsEnabled, Flags, EChaosVDJointSettingsFlags::SoftTwistLimitsEnabled)
217   Вызывает CVD_PACK_BITFIELD_DATA(bSoftSwingLimitsEnabled, Flags, EChaosVDJointSettingsFlags::SoftSwingLimitsEnabled)
218   Вызывает CVD_PACK_BITFIELD_DATA(bAngularSLerpPositionDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSLerpPositionDriveEnabled)
219   Вызывает CVD_PACK_BITFIELD_DATA(bAngularSLerpVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSLerpVelocityDriveEnabled)
220   Вызывает CVD_PACK_BITFIELD_DATA(bAngularTwistPositionDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularTwistPositionDriveEnabled)
221   Вызывает CVD_PACK_BITFIELD_DATA(bAngularSwingPositionDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSwingPositionDriveEnabled)
222   Вызывает CVD_PACK_BITFIELD_DATA(bAngularTwistVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularTwistVelocityDriveEnabled)
223   Вызывает CVD_PACK_BITFIELD_DATA(bAngularSwingVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSwingVelocityDriveEnabled)
224   Вызывает CVD_PACK_BITFIELD_DATA(bAngularSwingVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSwingVelocityDriveEnabled)
225   Вызывает CVD_PACK_BITFIELD_DATA(bLinearPositionDriveEnabled0, Flags, EChaosVDJointSettingsFlags::LinearPositionDriveEnabled0)
226   Вызывает CVD_PACK_BITFIELD_DATA(bLinearPositionDriveEnabled1, Flags, EChaosVDJointSettingsFlags::LinearPositionDriveEnable1)
227   Вызывает CVD_PACK_BITFIELD_DATA(bLinearPositionDriveEnabled2, Flags, EChaosVDJointSettingsFlags::LinearPositionDriveEnable2)
228   Вызывает CVD_PACK_BITFIELD_DATA(bLinearVelocityDriveEnabled0, Flags, EChaosVDJointSettingsFlags::LinearVelocityDriveEnabled0)
229   Вызывает CVD_PACK_BITFIELD_DATA(bLinearVelocityDriveEnabled1, Flags, EChaosVDJointSettingsFlags::LinearVelocityDriveEnabled1)
230   Вызывает CVD_PACK_BITFIELD_DATA(bLinearVelocityDriveEnabled2, Flags, EChaosVDJointSettingsFlags::LinearVelocityDriveEnabled2)
231   Вызывает CVD_PACK_BITFIELD_DATA(bUseLinearSolver, Flags, EChaosVDJointSettingsFlags::UseLinearSolver)
233 Иначе
235   Вызывает CVD_UNPACK_BITFIELD_DATA(bCollisionEnabled, Flags, EChaosVDJointSettingsFlags::CollisionEnabled)
236   Вызывает CVD_UNPACK_BITFIELD_DATA(bMassConditioningEnabled, Flags, EChaosVDJointSettingsFlags::MassConditioningEnabled)
237   Вызывает CVD_UNPACK_BITFIELD_DATA(bSoftLinearLimitsEnabled, Flags, EChaosVDJointSettingsFlags::SoftLinearLimitsEnabled)
238   Вызывает CVD_UNPACK_BITFIELD_DATA(bSoftTwistLimitsEnabled, Flags, EChaosVDJointSettingsFlags::SoftTwistLimitsEnabled)
239   Вызывает CVD_UNPACK_BITFIELD_DATA(bSoftSwingLimitsEnabled, Flags, EChaosVDJointSettingsFlags::SoftSwingLimitsEnabled)
240   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularSLerpPositionDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSLerpPositionDriveEnabled)
241   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularSLerpVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSLerpVelocityDriveEnabled)
242   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularTwistPositionDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularTwistPositionDriveEnabled)
243   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularSwingPositionDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSwingPositionDriveEnabled)
244   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularTwistVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularTwistVelocityDriveEnabled)
245   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularSwingVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSwingVelocityDriveEnabled)
246   Вызывает CVD_UNPACK_BITFIELD_DATA(bAngularSwingVelocityDriveEnabled, Flags, EChaosVDJointSettingsFlags::AngularSwingVelocityDriveEnabled)
247   Вызывает CVD_UNPACK_BITFIELD_DATA(bLinearPositionDriveEnabled0, Flags, EChaosVDJointSettingsFlags::LinearPositionDriveEnabled0)
248   Вызывает CVD_UNPACK_BITFIELD_DATA(bLinearPositionDriveEnabled1, Flags, EChaosVDJointSettingsFlags::LinearPositionDriveEnable1)
249   Вызывает CVD_UNPACK_BITFIELD_DATA(bLinearPositionDriveEnabled2, Flags, EChaosVDJointSettingsFlags::LinearPositionDriveEnable2)
250   Вызывает CVD_UNPACK_BITFIELD_DATA(bLinearVelocityDriveEnabled0, Flags, EChaosVDJointSettingsFlags::LinearVelocityDriveEnabled0)
251   Вызывает CVD_UNPACK_BITFIELD_DATA(bLinearVelocityDriveEnabled1, Flags, EChaosVDJointSettingsFlags::LinearVelocityDriveEnabled1)
252   Вызывает CVD_UNPACK_BITFIELD_DATA(bLinearVelocityDriveEnabled2, Flags, EChaosVDJointSettingsFlags::LinearVelocityDriveEnabled2)
253   Вызывает CVD_UNPACK_BITFIELD_DATA(bUseLinearSolver, Flags, EChaosVDJointSettingsFlags::UseLinearSolver)
253   Операция — ;
255   Операция — Ar << Flags
258 Возвращает !Ar.IsError()
```

<a id="sym-1420573"></a>

## FChaosVDJointConstraint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDJointDataWrappers.cpp, строка 262 · function

```
bool FChaosVDJointConstraint::Serialize(FArchive & Ar)
```

AST · строки 262–286

```
264 Операция — Ar << bHasValidData
265 Если (!bHasValidData)
267   Возвращает !Ar.IsError()
270 Операция — Ar << SolverID
272 Операция — Ar << ConstraintIndex
274 Вызывает CVD_SERIALIZE_STATIC_ARRAY(Ar, ParticleParIndexes)
276 Операция — Ar << JointSettings
277 Операция — Ar << PhysicsThreadJointState
279 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
280 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AdditionalGameThreadDataSupportInChaosVisualDebugger)
282   Операция — Ar << GameThreadJointState
285 Возвращает !Ar.IsError()
```

<a id="sym-1420574"></a>

## FChaosVDParticleMetadata::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 18 · function

```
bool FChaosVDParticleMetadata::Serialize(FArchive & Ar)
```

AST · строки 18–29

```
20 Операция — Ar << OwnerName
21 Операция — Ar << ComponentName
22 Операция — Ar << BoneName
23 Операция — Ar << Index
24 Операция — Ar << MapAssetPath
25 Операция — Ar << OwnerAssetPath
26 Операция — Ar << MetadataID
28 Возвращает !Ar.IsError()
```

<a id="sym-1420575"></a>

## FChaosVDParticleMetadata::ToString

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 31 · function

```
FString FChaosVDParticleMetadata::ToString() const
```

AST · строки 31–48

```
33 Объявляет — TStringBuilder<1024> NameBuilder;
35 Вызывает NameBuilder.Appendf(TEXT("%s | %s "), *OwnerName.ToString(), *ComponentName.ToString())
37 Если (!BoneName.IsNone())
39   Вызывает NameBuilder.Appendf(TEXT("| Bone Name: %s "), *BoneName.ToString())
42 Если (Index != INDEX_NONE)
44   Вызывает NameBuilder.Appendf(TEXT("| Index: %d "), Index)
47 Возвращает NameBuilder.ToString()
```

<a id="sym-1420576"></a>

## FChaosVDFRigidParticleControlFlags::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 50 · function

```
bool FChaosVDFRigidParticleControlFlags::Serialize(FArchive & Ar)
```

AST · строки 50–93

```
52 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
53 Если (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) >= FFortniteSeasonBranchObjectVersion::CVDSerializationFixMissingSerializationProperties)
55   Операция — Ar << bHasValidData
57   Если (!bHasValidData)
59     Возвращает !Ar.IsError()
63 Операция — Ar << bGravityEnabled
64 Операция — Ar << bCCDEnabled
65 Операция — Ar << bOneWayInteractionEnabled
66 Операция — Ar << bInertiaConditioningEnabled
67 Операция — Ar << GravityGroupIndex
68 Операция — Ar << bMACDEnabled
70 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
72 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SolverIterationsDataSupportInChaosVisualDebugger && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PerParticleIterationCountMovedToDynamicMisc)
76   Объявляет — uint8 DummyInt;
77   Операция — Ar << DummyInt
78   Операция — Ar << DummyInt
79   Операция — Ar << DummyInt
82 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::GyroscopicTorquesSupportInChaosVisualDebugger)
84   Операция — Ar << bGyroscopicTorqueEnabled
87 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::PerParticleFlagToAllowPartialIslandSleepInConnectedIsland)
89   Операция — Ar << bPartialIslandSleepAllowed
92 Возвращает !Ar.IsError()
```

<a id="sym-1420577"></a>

## FChaosVDParticlePositionRotation::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 95 · function

```
bool FChaosVDParticlePositionRotation::Serialize(FArchive & Ar)
```

AST · строки 95–107

```
97 Операция — Ar << bHasValidData
98 Если (!bHasValidData)
100   Возвращает !Ar.IsError()
103 Операция — Ar << MX
104 Операция — Ar << MR
106 Возвращает !Ar.IsError()
```

<a id="sym-1420578"></a>

## FChaosVDParticleVelocities::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 109 · function

```
bool FChaosVDParticleVelocities::Serialize(FArchive & Ar)
```

AST · строки 109–121

```
111 Операция — Ar << bHasValidData
112 Если (!bHasValidData)
114   Возвращает !Ar.IsError()
117 Операция — Ar << MV
118 Операция — Ar << MW
120 Возвращает !Ar.IsError()
```

<a id="sym-1420579"></a>

## FChaosVDParticleBounds::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 123 · function

```
bool FChaosVDParticleBounds::Serialize(FArchive & Ar)
```

AST · строки 123–136

```
125 Операция — Ar << bHasValidData
127 Если (!bHasValidData)
129   Возвращает !Ar.IsError()
132 Операция — Ar << MMin
133 Операция — Ar << MMax
135 Возвращает !Ar.IsError()
```

<a id="sym-1420580"></a>

## FChaosVDParticleDynamics::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 138 · function

```
bool FChaosVDParticleDynamics::Serialize(FArchive & Ar)
```

AST · строки 138–152

```
140 Операция — Ar << bHasValidData
141 Если (!bHasValidData)
143   Возвращает !Ar.IsError()
146 Операция — Ar << MAcceleration
147 Операция — Ar << MAngularAcceleration
148 Операция — Ar << MAngularImpulseVelocity
149 Операция — Ar << MLinearImpulseVelocity
151 Возвращает !Ar.IsError()
```

<a id="sym-1420581"></a>

## FChaosVDParticleMassProps::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 154 · function

```
bool FChaosVDParticleMassProps::Serialize(FArchive & Ar)
```

AST · строки 154–170

```
156 Операция — Ar << bHasValidData
157 Если (!bHasValidData)
159   Возвращает !Ar.IsError()
162 Операция — Ar << MCenterOfMass
163 Операция — Ar << MRotationOfMass
164 Операция — Ar << MI
165 Операция — Ar << MInvI
166 Операция — Ar << MM
167 Операция — Ar << MInvM
169 Возвращает !Ar.IsError()
```

<a id="sym-1420582"></a>

## FChaosVDParticleDynamicMisc::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 172 · function

```
bool FChaosVDParticleDynamicMisc::Serialize(FArchive & Ar)
```

AST · строки 172–206

```
174 Операция — Ar << bHasValidData
175 Если (!bHasValidData)
177   Возвращает !Ar.IsError()
180 Операция — Ar << MAngularEtherDrag
181 Операция — Ar << MMaxLinearSpeedSq
182 Операция — Ar << MMaxAngularSpeedSq
183 Операция — Ar << MInitialOverlapDepenetrationVelocity
184 Операция — Ar << MCollisionGroup
185 Операция — Ar << MObjectState
186 Операция — Ar << MSleepType
187 Операция — Ar << bDisabled
189 Вызывает MControlFlags.Serialize(Ar)
191 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::PerParticleIterationCountMovedToDynamicMisc)
193   Операция — Ar << PositionSolverIterationCount
194   Операция — Ar << VelocitySolverIterationCount
195   Операция — Ar << ProjectionSolverIterationCount
198 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AddedMissingSerializationForPropertiesInDynamicMisc)
200   Операция — Ar << MLinearEtherDrag
201   Операция — Ar << MSleepThresholdMultiplier
202   Операция — Ar << MCollisionConstraintFlag
205 Возвращает true
```

<a id="sym-1420583"></a>

## FChaosVDParticleCluster::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 208 · function

```
bool FChaosVDParticleCluster::Serialize(FArchive & Ar)
```

AST · строки 208–231

```
210 Операция — Ar << bHasValidData
211 Если (!bHasValidData)
213   Возвращает !Ar.IsError()
216 Операция — Ar << ParentParticleID
217 Операция — Ar << NumChildren
218 Операция — Ar << ChildToParent
219 Операция — Ar << ClusterGroupIndex
220 Операция — Ar << bInternalCluster
221 Операция — Ar << CollisionImpulse
222 Операция — Ar << ExternalStrains
223 Операция — Ar << InternalStrains
224 Операция — Ar << Strain
225 Операция — Ar << ConnectivityEdges
226 Операция — Ar << bIsAnchored
227 Операция — Ar << bUnbreakable
228 Операция — Ar << bIsChildToParentLocked
230 Возвращает !Ar.IsError()
```

<a id="sym-1420584"></a>

## FChaosVDKinematicTarget::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 233 · function

```
bool FChaosVDKinematicTarget::Serialize(FArchive & Ar)
```

AST · строки 233–246

```
235 Операция — Ar << bHasValidData
236 Если (!bHasValidData)
238   Возвращает !Ar.IsError()
241 Операция — Ar << Rotation
242 Операция — Ar << Position
243 Операция — Ar << Mode
245 Возвращает !Ar.IsError()
```

<a id="sym-1420585"></a>

## FChaosVDVSmooth::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 248 · function

```
bool FChaosVDVSmooth::Serialize(FArchive & Ar)
```

AST · строки 248–260

```
250 Операция — Ar << bHasValidData
251 Если (!bHasValidData)
253   Возвращает !Ar.IsError()
256 Операция — Ar << MV
257 Операция — Ar << MW
259 Возвращает !Ar.IsError()
```

<a id="sym-1420586"></a>

## FChaosVDParticleDataWrapper::HasLegacyDebugName

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 262 · function

```
bool FChaosVDParticleDataWrapper::HasLegacyDebugName() const
```

AST с фрагментами · строки 262–271

```
264 Ветка препроцессора — #if WITH_EDITOR
265   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bHasDebugName;
267   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
268   Ветка препроцессора — #else
269     Возвращает false
```

<a id="sym-1420587"></a>

## FChaosVDParticleDataWrapper::GetDebugName

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 273 · function

```
FString FChaosVDParticleDataWrapper::GetDebugName() const
```

AST с фрагментами · строки 273–293

```
275 Объявляет — static FString DefaultDebugName("UnnamedParticle");
277 Если (ParticleMetadataInstance.IsValid())
279   Возвращает *ParticleMetadataInstance->ToString()
281 Иначе
281   Если (HasLegacyDebugName())
283     Ветка препроцессора — #if WITH_EDITOR
284       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DebugName;
286       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
287       Ветка препроцессора — #else
288         Возвращает DefaultDebugName
292 Возвращает DefaultDebugName
```

<a id="sym-1420588"></a>

## FChaosVDParticleDataWrapper::SetMetadataInstance

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 295 · function

```
void FChaosVDParticleDataWrapper::SetMetadataInstance(const TSharedPtr<FChaosVDParticleMetadata> & InMetadata)
```

AST · строки 295–303

```
297 Если (InMetadata.IsValid())
299   Вызывает check(MetadataId == InMetadata->MetadataID)
302 Записывает в ParticleMetadataInstance значение InMetadata
```

<a id="sym-1420589"></a>

## FChaosVDParticleDataWrapper::GetMetadataInstance

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 305 · function

```
const TSharedPtr<FChaosVDParticleMetadata> & FChaosVDParticleDataWrapper::GetMetadataInstance() const
```

Границы Ctags · строки 305–308

```
307 Возвращает ParticleMetadataInstance
```

<a id="sym-1420590"></a>

## FChaosVDParticleDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDParticleDataWrapper.cpp, строка 310 · function

```
bool FChaosVDParticleDataWrapper::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 310–383

```
312 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
314 Операция — Ar << bHasValidData
315 Если (!bHasValidData)
317   Возвращает !Ar.IsError()
320 Операция — Ar << Type
321 Операция — Ar << GeometryHash
323 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::DeduplicatedDebugNameSerializationInCVD)
325   Ветка препроцессора — #if WITH_EDITOR
326     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar << bHasDebugName;
328     Если (bHasDebugName)
330       Если (Ar.IsLoading())
332         Операция — Ar << DebugName
335     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
336     Ветка препроцессора — #else
337       Объявляет — bool bDummyHasDebugName;
338       Операция — Ar << bDummyHasDebugName
339       Если (bDummyHasDebugName)
341         Если (Ar.IsLoading())
343           Объявляет — FString DummyString;
344           Операция — Ar << DummyString
349 Иначе
351   Операция — Ar << MetadataId
354 Операция — Ar << ParticleIndex
355 Операция — Ar << SolverID
357 Операция — Ar << ParticlePositionRotation
358 Операция — Ar << ParticleVelocities
361 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::ParticleInflatedBoundsInChaosVisualDebugger)
363   Операция — Ar << ParticleInflatedBounds
366 Операция — Ar << ParticleDynamics
367 Операция — Ar << ParticleDynamicsMisc
368 Операция — Ar << ParticleMassProps
370 Операция — Ar << CollisionDataPerShape
372 Операция — Ar << ParticleCluster
374 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
375 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AdditionalGameThreadDataSupportInChaosVisualDebugger)
377   Операция — Ar << ParticleContext
378   Операция — Ar << ParticleKinematicTarget
379   Операция — Ar << ParticleVWSmooth
382 Возвращает !Ar.IsError()
```

<a id="sym-1420591"></a>

## FChaosVDCollisionResponseParams::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 13 · function

```
bool FChaosVDCollisionResponseParams::Serialize(FArchive & Ar)
```

AST · строки 13–24

```
15 Операция — Ar << bHasValidData
16 Если (!bHasValidData)
18   Возвращает !Ar.IsError()
21 Операция — Ar << FlagsPerChannel
23 Возвращает !Ar.IsError()
```

<a id="sym-1420592"></a>

## FChaosVDCollisionObjectQueryParams::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 26 · function

```
bool FChaosVDCollisionObjectQueryParams::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 26–54

```
28 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
29 Операция — Ar << bHasValidData
30 Если (!bHasValidData)
32   Возвращает !Ar.IsError()
35 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CollisionFilter64Bit)
37   Объявляет — uint8 OldObjectTypesToQuery;
38   Операция — Ar << OldObjectTypesToQuery
39   Записывает в ObjectTypesToQuery64 значение OldObjectTypesToQuery
41   Ветка препроцессора — #if WITH_EDITORONLY_DATA
42     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectTypesToQuery_DEPRECATED = OldObjectTypesToQuery;
44     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
47 Иначе
49   Операция — Ar << ObjectTypesToQuery64
51 Операция — Ar << IgnoreMask
53 Возвращает !Ar.IsError()
```

<a id="sym-1420593"></a>

## FChaosVDCollisionQueryParams::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 56 · function

```
bool FChaosVDCollisionQueryParams::Serialize(FArchive & Ar)
```

AST · строки 56–102

```
58 Операция — Ar << bHasValidData
59 Если (!bHasValidData)
61   Возвращает !Ar.IsError()
64 Операция — Ar << TraceTag
65 Операция — Ar << OwnerTag
66 Операция — Ar << IgnoredActorsIDs
67 Операция — Ar << IgnoredComponentsNames
68 Операция — Ar << IgnoredActorsNames
70 Объявляет — EChaosVDCollisionQueryParamsFlags PackedQueryFlags = EChaosVDCollisionQueryParamsFlags::None;
74 Если (Ar.IsLoading())
76   Операция — Ar << PackedQueryFlags
77   Вызывает CVD_UNPACK_BITFIELD_DATA(bTraceComplex, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::TraceComplex)
78   Вызывает CVD_UNPACK_BITFIELD_DATA(bFindInitialOverlaps, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::FindInitialOverlaps)
79   Вызывает CVD_UNPACK_BITFIELD_DATA(bReturnFaceIndex, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::ReturnFaceIndex)
80   Вызывает CVD_UNPACK_BITFIELD_DATA(bReturnPhysicalMaterial, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::ReturnPhysicalMaterial)
81   Вызывает CVD_UNPACK_BITFIELD_DATA(bIgnoreBlocks, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::IgnoreBlocks)
82   Вызывает CVD_UNPACK_BITFIELD_DATA(bIgnoreTouches, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::IgnoreTouches)
83   Вызывает CVD_UNPACK_BITFIELD_DATA(bSkipNarrowPhase, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::SkipNarrowPhase)
84   Вызывает CVD_UNPACK_BITFIELD_DATA(bTraceIntoSubComponents, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::TraceIntoSubComponents)
85   Вызывает CVD_UNPACK_BITFIELD_DATA(bReplaceHitWithSubComponents, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::ReplaceHitWithSubComponents)
87 Иначе
89   Вызывает CVD_PACK_BITFIELD_DATA(bTraceComplex, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::TraceComplex)
90   Вызывает CVD_PACK_BITFIELD_DATA(bFindInitialOverlaps, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::FindInitialOverlaps)
91   Вызывает CVD_PACK_BITFIELD_DATA(bReturnFaceIndex, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::ReturnFaceIndex)
92   Вызывает CVD_PACK_BITFIELD_DATA(bReturnPhysicalMaterial, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::ReturnPhysicalMaterial)
93   Вызывает CVD_PACK_BITFIELD_DATA(bIgnoreBlocks, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::IgnoreBlocks)
94   Вызывает CVD_PACK_BITFIELD_DATA(bIgnoreTouches, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::IgnoreTouches)
95   Вызывает CVD_PACK_BITFIELD_DATA(bSkipNarrowPhase, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::SkipNarrowPhase)
96   Вызывает CVD_PACK_BITFIELD_DATA(bTraceIntoSubComponents, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::TraceIntoSubComponents)
97   Вызывает CVD_PACK_BITFIELD_DATA(bReplaceHitWithSubComponents, PackedQueryFlags, EChaosVDCollisionQueryParamsFlags::ReplaceHitWithSubComponents)
98   Операция — Ar << PackedQueryFlags
101 Возвращает !Ar.IsError()
```

<a id="sym-1420594"></a>

## FChaosVDQueryFastData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 104 · function

```
bool FChaosVDQueryFastData::Serialize(FArchive & Ar)
```

AST · строки 104–140

```
106 Операция — Ar << bHasValidData
107 Если (!bHasValidData)
109   Возвращает !Ar.IsError()
112 Операция — Ar << Dir
113 Операция — Ar << InvDir
114 Операция — Ar << CurrentLength
115 Операция — Ar << InvDir
117 Объявляет — EChaosVDQueryFastDataParallelFlags PackedFlags = EChaosVDQueryFastDataParallelFlags::None;
122 Если (Ar.IsLoading())
124   Операция — Ar << PackedFlags
126   Вызывает CVD_UNPACK_BITFIELD_DATA(bParallel0, PackedFlags, EChaosVDQueryFastDataParallelFlags::Parallel0)
127   Вызывает CVD_UNPACK_BITFIELD_DATA(bParallel1, PackedFlags, EChaosVDQueryFastDataParallelFlags::Parallel1)
128   Вызывает CVD_UNPACK_BITFIELD_DATA(bParallel2, PackedFlags, EChaosVDQueryFastDataParallelFlags::Parallel2)
130 Иначе
132   Вызывает CVD_PACK_BITFIELD_DATA(bParallel0, PackedFlags, EChaosVDQueryFastDataParallelFlags::Parallel0)
133   Вызывает CVD_PACK_BITFIELD_DATA(bParallel1, PackedFlags, EChaosVDQueryFastDataParallelFlags::Parallel1)
134   Вызывает CVD_PACK_BITFIELD_DATA(bParallel2, PackedFlags, EChaosVDQueryFastDataParallelFlags::Parallel2)
136   Операция — Ar << PackedFlags
139 Возвращает !Ar.IsError()
```

<a id="sym-1420595"></a>

## FChaosVDQueryHitData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 142 · function

```
bool FChaosVDQueryHitData::Serialize(FArchive & Ar)
```

AST · строки 142–160

```
144 Операция — Ar << bHasValidData
146 Если (!bHasValidData)
148   Возвращает !Ar.IsError()
151 Операция — Ar << Distance
152 Операция — Ar << FaceIdx
153 Операция — Ar << Flags
154 Операция — Ar << WorldPosition
155 Операция — Ar << WorldNormal
156 Операция — Ar << FaceNormal
157 Операция — Ar << bHasValidData
159 Возвращает !Ar.IsError()
```

<a id="sym-1420596"></a>

## FChaosVDQueryVisitStep::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 162 · function

```
bool FChaosVDQueryVisitStep::Serialize(FArchive & Ar)
```

AST · строки 162–187

```
164 Операция — Ar << bHasValidData
165 Если (!bHasValidData)
167   Возвращает !Ar.IsError()
170 Операция — Ar << OwningQueryID
171 Операция — Ar << Type
172 Операция — Ar << ShapeIndex
173 Операция — Ar << ParticleIndex
174 Операция — Ar << ParticleTransform
175 Операция — Ar << HitType
176 Операция — Ar << HitData
178 Операция — Ar << QueryFastData
180 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
181 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AdditionalGameThreadDataSupportInChaosVisualDebugger)
183   Операция — Ar << RejectReason
186 Возвращает !Ar.IsError()
```

<a id="sym-1420597"></a>

## FChaosVDQueryDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Private/DataWrappers/ChaosVDQueryDataWrappers.cpp, строка 189 · function

```
bool FChaosVDQueryDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 189–209

```
191 Операция — Ar << ID
192 Операция — Ar << ParentQueryID
193 Операция — Ar << WorldSolverID
194 Операция — Ar << bIsRetryQuery
195 Операция — Ar << InputGeometryKey
196 Операция — Ar << GeometryOrientation
197 Операция — Ar << Type
198 Операция — Ar << Mode
199 Операция — Ar << StartLocation
200 Операция — Ar << EndLocation
201 Операция — Ar << CollisionChannel
202 Операция — Ar << CollisionQueryParams
203 Операция — Ar << CollisionResponseParams
204 Операция — Ar << CollisionObjectQueryParams
208 Возвращает !Ar.IsError()
```

<a id="sym-1420598"></a>

## FChaosVDTraceDetails::FChaosVDTraceDetails

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRecordingDetails.h, строка 55 · prototype

```
FChaosVDTraceDetails::FChaosVDTraceDetails()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420599"></a>

## FChaosVDRuntimeModule::FChaosVDRuntimeModule

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 62 · prototype

```
UE_API FChaosVDRuntimeModule::FChaosVDRuntimeModule()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420523)

<a id="sym-1420600"></a>

## FChaosVDRuntimeModule::Get

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 63 · prototype

```
UE_API FChaosVDRuntimeModule & FChaosVDRuntimeModule::Get()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420524)

<a id="sym-1420601"></a>

## FChaosVDRuntimeModule::StartupModule

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 65 · prototype

```
UE_API void FChaosVDRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420525)

<a id="sym-1420602"></a>

## FChaosVDRuntimeModule::ShutdownModule

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 66 · prototype

```
UE_API void FChaosVDRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420526)

<a id="sym-1420603"></a>

## FChaosVDRuntimeModule::StartRecording

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 73 · function

```
void FChaosVDRuntimeModule::StartRecording(const FChaosVDStartRecordingCommandMessage & InRecordingStartCommand)
```

Передаёт управление FRuntimeModule::StartRecording с аргументами InRecordingStartCommand. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает FRuntimeModule::StartRecording(InRecordingStartCommand)
```

<a id="sym-1420604"></a>

## FChaosVDRuntimeModule::GenerateUniqueID

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 79 · prototype

```
UE_API int32 FChaosVDRuntimeModule::GenerateUniqueID()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420527)

Комментарий исходника

```
Returns a unique ID used to be used to identify CVD (Chaos Visual Debugger) data
```

<a id="sym-1420605"></a>

## FChaosVDRuntimeModule::RegisterRecordingStartedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 81 · function

```
FDelegateHandle FChaosVDRuntimeModule::RegisterRecordingStartedCallback(const FChaosVDRecordingStateChangedDelegate::FDelegate & InCallback)
```

AST · строки 81–85

```
83 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
84 Возвращает RecordingStartedDelegate.Add(InCallback)
```

<a id="sym-1420606"></a>

## FChaosVDRuntimeModule::RegisterPostRecordingStartedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 87 · function

```
FDelegateHandle FChaosVDRuntimeModule::RegisterPostRecordingStartedCallback(const FChaosVDRecordingStateChangedDelegate::FDelegate & InCallback)
```

AST · строки 87–91

```
89 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
90 Возвращает PostRecordingStartedDelegate.Add(InCallback)
```

<a id="sym-1420607"></a>

## FChaosVDRuntimeModule::RegisterRecordingStopCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 93 · function

```
FDelegateHandle FChaosVDRuntimeModule::RegisterRecordingStopCallback(const FChaosVDRecordingStateChangedDelegate::FDelegate & InCallback)
```

AST · строки 93–97

```
95 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
96 Возвращает RecordingStopDelegate.Add(InCallback)
```

<a id="sym-1420608"></a>

## FChaosVDRuntimeModule::RegisterRecordingStartFailedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 99 · function

```
FDelegateHandle FChaosVDRuntimeModule::RegisterRecordingStartFailedCallback(const FChaosVDRecordingStartFailedDelegate::FDelegate & InCallback)
```

AST · строки 99–103

```
101 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
102 Возвращает RecordingStartFailedDelegate.Add(InCallback)
```

<a id="sym-1420609"></a>

## FChaosVDRuntimeModule::RegisterFullCaptureRequestedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 105 · function

```
FDelegateHandle FChaosVDRuntimeModule::RegisterFullCaptureRequestedCallback(const FChaosVDCaptureRequestDelegate::FDelegate & InCallback)
```

AST · строки 105–109

```
107 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
108 Возвращает PerformFullCaptureDelegate.Add(InCallback)
```

<a id="sym-1420610"></a>

## FChaosVDRuntimeModule::RemoveRecordingStartedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 111 · function

```
bool FChaosVDRuntimeModule::RemoveRecordingStartedCallback(const FDelegateHandle & InDelegateToRemove)
```

AST · строки 111–115

```
113 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
114 Возвращает RecordingStartedDelegate.Remove(InDelegateToRemove)
```

<a id="sym-1420611"></a>

## FChaosVDRuntimeModule::RemovePostRecordingStartedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 117 · function

```
bool FChaosVDRuntimeModule::RemovePostRecordingStartedCallback(const FDelegateHandle & InDelegateToRemove)
```

AST · строки 117–121

```
119 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
120 Возвращает PostRecordingStartedDelegate.Remove(InDelegateToRemove)
```

<a id="sym-1420612"></a>

## FChaosVDRuntimeModule::RemoveRecordingStopCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 123 · function

```
bool FChaosVDRuntimeModule::RemoveRecordingStopCallback(const FDelegateHandle & InDelegateToRemove)
```

AST · строки 123–127

```
125 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
126 Возвращает RecordingStopDelegate.Remove(InDelegateToRemove)
```

<a id="sym-1420613"></a>

## FChaosVDRuntimeModule::RemoveRecordingStartFailedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 129 · function

```
bool FChaosVDRuntimeModule::RemoveRecordingStartFailedCallback(const FDelegateHandle & InDelegateToRemove)
```

AST · строки 129–133

```
131 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
132 Возвращает RecordingStartFailedDelegate.Remove(InDelegateToRemove)
```

<a id="sym-1420614"></a>

## FChaosVDRuntimeModule::RemoveFullCaptureRequestedCallback

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 135 · function

```
bool FChaosVDRuntimeModule::RemoveFullCaptureRequestedCallback(const FDelegateHandle & InDelegateToRemove)
```

AST · строки 135–139

```
137 Объявляет — UE::TWriteScopeLock WriteLock(DelegatesRWLock);
138 Возвращает PerformFullCaptureDelegate.Remove(InDelegateToRemove)
```

<a id="sym-1420615"></a>

## FChaosVDRuntimeModule::GetLastRecordingFileNamePath

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 145 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FString FChaosVDRuntimeModule::GetLastRecordingFileNamePath() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420528)

Комментарий исходника

```
[Deprecated] Returns the full path of the active recording file
```

<a id="sym-1420616"></a>

## FChaosVDRuntimeModule::GetCurrentTraceSessionDetails

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 148 · prototype

```
UE_API FChaosVDTraceDetails FChaosVDRuntimeModule::GetCurrentTraceSessionDetails() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420533)

<a id="sym-1420617"></a>

## FChaosVDRuntimeModule::GetCurrentRecordingMode

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 151 · function

```
EChaosVDRecordingMode FChaosVDRuntimeModule::GetCurrentRecordingMode() const
```

AST · строки 151–154

```
153 Возвращает EChaosVDRecordingMode::Invalid
```

<a id="sym-1420618"></a>

## FChaosVDRuntimeModule::RegisterExternalTraceStatusProvider

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 157 · function

```
void FChaosVDRuntimeModule::RegisterExternalTraceStatusProvider(const FChaosVDExternalTraceStatusDelegate & InExternalTraceStatusCallback)
```

AST · строки 157–159

```
158 Пустое тело функции.
```

<a id="sym-1420619"></a>

## FChaosVDRuntimeModule::GetRelayWriterInstance

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 162 · function

```
Chaos::VD::FRelayTraceWriter * FChaosVDRuntimeModule::GetRelayWriterInstance() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 162–165

```
164 Возвращает nullptr
```

<a id="sym-1420620"></a>

## FChaosVDRuntimeModule::OnRecordingStartedInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 170 · prototype

```
void FChaosVDRuntimeModule::OnRecordingStartedInternal()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420530)

<a id="sym-1420621"></a>

## FChaosVDRuntimeModule::OnRecordingStartFailedInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 171 · prototype

```
void FChaosVDRuntimeModule::OnRecordingStartFailedInternal(const FText & FailureReason)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420531)

<a id="sym-1420622"></a>

## FChaosVDRuntimeModule::OnRecordingStoppedInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 172 · prototype

```
void FChaosVDRuntimeModule::OnRecordingStoppedInternal()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420532)

<a id="sym-1420623"></a>

## FChaosVDRuntimeModule::OnEnableRequiredTraceChannelsInternal

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 173 · prototype

```
void FChaosVDRuntimeModule::OnEnableRequiredTraceChannelsInternal()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420529)

<a id="sym-1420624"></a>

## FChaosVDRuntimeModule::RequestFullCapture

Source/Runtime/Experimental/ChaosVisualDebugger/Public/ChaosVDRuntimeModule.h, строка 176 · prototype

```
bool FChaosVDRuntimeModule::RequestFullCapture(float DeltaTime)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420534)

Комментарий исходника

```
Queues a full Capture of the simulation on the next frame
```

<a id="sym-1420625"></a>

## FChaosVDBVCellElementDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 55 · prototype

```
bool FChaosVDBVCellElementDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420536)

<a id="sym-1420626"></a>

## FChaosVDBoundingVolumeDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 75 · prototype

```
bool FChaosVDBoundingVolumeDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420537)

<a id="sym-1420627"></a>

## FChaosVDAABBTreeNodeDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 99 · prototype

```
bool FChaosVDAABBTreeNodeDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420538)

<a id="sym-1420628"></a>

## FChaosVDAABBTreePayloadBoundsElement::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 123 · prototype

```
bool FChaosVDAABBTreePayloadBoundsElement::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420539)

<a id="sym-1420629"></a>

## FChaosVDAABBTreeLeafDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 142 · prototype

```
bool FChaosVDAABBTreeLeafDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420540)

<a id="sym-1420630"></a>

## FChaosVDAABBTreeDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 195 · prototype

```
bool FChaosVDAABBTreeDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420541)

<a id="sym-1420631"></a>

## FChaosVDAABBTreeDataWrapper::GetCorrectedRootNodeIndex

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDAccelerationStructureDataWrappers.h, строка 198 · function

```
int32 FChaosVDAABBTreeDataWrapper::GetCorrectedRootNodeIndex() const
```

Выбирает возвращаемое выражение по условию bDynamicTree. При истинном условии вычисляется RootNodeIndex, при ложном — 0.

AST · строки 198–198

```
198 Возвращает bDynamicTree ? RootNodeIndex : 0
```

<a id="sym-1420632"></a>

## FChaosVDCameraIdentifier::operator ==

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCameraDataWrapper.h, строка 25 · function

```
bool FChaosVDCameraIdentifier::operator ==(const FChaosVDCameraIdentifier & CameraIdentifier) const
```

AST · строки 25–29

```
27 Возвращает CameraName == CameraIdentifier.CameraName && ActorName == CameraIdentifier.ActorName && MapAssetPath == CameraIdentifier.MapAssetPath && ActorAssetPath == CameraIdentifier.ActorAssetPath
```

<a id="sym-1420633"></a>

## GetTypeHash

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCameraDataWrapper.h, строка 31 · function

```
uint32 GetTypeHash(const FChaosVDCameraIdentifier & Other)
```

AST · строки 31–40

```
33 Объявляет — uint32 Hash = 0;
34 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Other.CameraName))
35 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Other.ActorName))
36 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Other.ActorAssetPath))
37 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Other.MapAssetPath))
39 Возвращает Hash
```

<a id="sym-1420634"></a>

## FChaosVDCameraDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCameraDataWrapper.h, строка 62 · prototype

```
bool FChaosVDCameraDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420542)

<a id="sym-1420635"></a>

## FChaosVDCharacterGroundConstraintStateDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 36 · prototype

```
bool FChaosVDCharacterGroundConstraintStateDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420543)

<a id="sym-1420636"></a>

## FChaosVDCharacterGroundConstraintSettingsDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 61 · prototype

```
bool FChaosVDCharacterGroundConstraintSettingsDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420544)

<a id="sym-1420637"></a>

## FChaosVDCharacterGroundConstraintDataDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 97 · prototype

```
bool FChaosVDCharacterGroundConstraintDataDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420545)

<a id="sym-1420638"></a>

## FChaosVDCharacterGroundConstraint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 125 · prototype

```
bool FChaosVDCharacterGroundConstraint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420546)

<a id="sym-1420639"></a>

## FChaosVDCharacterGroundConstraint::GetSolverID

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 144 · function

```
int32 FChaosVDCharacterGroundConstraint::GetSolverID() const
```

AST · строки 144–144

```
144 Возвращает SolverID
```

<a id="sym-1420640"></a>

## FChaosVDCharacterGroundConstraint::GetParticleIDAtSlot

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 145 · prototype

```
int32 FChaosVDCharacterGroundConstraint::GetParticleIDAtSlot(EChaosVDParticlePairIndex IndexSlot) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420547)

<a id="sym-1420641"></a>

## FChaosVDCharacterGroundConstraint::GetConstraintIndex

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCharacterGroundConstraintDataWrappers.h, строка 146 · function

```
int32 FChaosVDCharacterGroundConstraint::GetConstraintIndex() const
```

AST · строки 146–146

```
146 Возвращает ConstraintIndex
```

<a id="sym-1420642"></a>

## FChaosVDContactPoint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 80 · prototype

```
bool FChaosVDContactPoint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420548)

<a id="sym-1420643"></a>

## FChaosVDManifoldPoint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 138 · prototype

```
bool FChaosVDManifoldPoint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420549)

<a id="sym-1420644"></a>

## FChaosVDCollisionMaterial::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 184 · prototype

```
bool FChaosVDCollisionMaterial::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420550)

<a id="sym-1420645"></a>

## FChaosVDConstraint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 307 · prototype

```
bool FChaosVDConstraint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420551)

<a id="sym-1420646"></a>

## FChaosVDParticlePairMidPhase::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 376 · prototype

```
bool FChaosVDParticlePairMidPhase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420552)

<a id="sym-1420647"></a>

## FChaosVDCollisionFilterData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 410 · prototype

```
bool FChaosVDCollisionFilterData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420553)

<a id="sym-1420648"></a>

## FChaosVDCollisionFilterData::operator ==

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 412 · prototype

```
bool FChaosVDCollisionFilterData::operator ==(const FChaosVDCollisionFilterData & Other) const
```

Явное объявление · строки 412–412

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420649"></a>

## FChaosVDCollisionFilterDataV2::operator ==

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 428 · prototype

```
bool FChaosVDCollisionFilterDataV2::operator ==(const FChaosVDCollisionFilterDataV2 & Other) const
```

Явное объявление · строки 428–428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420650"></a>

## FChaosVDCollisionFilterDataV2::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 430 · prototype

```
bool FChaosVDCollisionFilterDataV2::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420554)

<a id="sym-1420651"></a>

## FChaosVDCollisionFilterDataV2::GetMaskFilter

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 432 · prototype

```
UE_INTERNAL uint8 FChaosVDCollisionFilterDataV2::GetMaskFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1420652"></a>

## FChaosVDCollisionFilterDataV2::GetFlags

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 433 · prototype

```
UE_INTERNAL uint32 FChaosVDCollisionFilterDataV2::GetFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1420653"></a>

## FChaosVDCollisionFilterDataV2::SetMaskFilterAndFlags

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 434 · prototype

```
UE_INTERNAL void FChaosVDCollisionFilterDataV2::SetMaskFilterAndFlags(uint32 InMaskFilter,uint32 InFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1420654"></a>

## FChaosVDCollisionFilterDataV2::LoadLegacy

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 437 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_INTERNAL void FChaosVDCollisionFilterDataV2::LoadLegacy(const FChaosVDCollisionFilterData & QueryData,const FChaosVDCollisionFilterData & SimData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1420655"></a>

## FChaosVDCollisionFilterDataV2::ExtractWord3

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 440 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_INTERNAL void FChaosVDCollisionFilterDataV2::ExtractWord3(const uint32 Word3,uint8 & OutMaskFilter,uint8 & OutChannelIndex,uint32 & OutFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1420656"></a>

## FChaosVDShapeCollisionData::FChaosVDShapeCollisionData

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 485 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDShapeCollisionData::FChaosVDShapeCollisionData()
```

Явное объявление · строки 485–485

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420657"></a>

## FChaosVDShapeCollisionData::FChaosVDShapeCollisionData

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 486 · prototype

```
FChaosVDShapeCollisionData::FChaosVDShapeCollisionData(const FChaosVDShapeCollisionData &)
```

Явное объявление · строки 486–486

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420658"></a>

## FChaosVDShapeCollisionData::FChaosVDShapeCollisionData

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 487 · prototype

```
FChaosVDShapeCollisionData::FChaosVDShapeCollisionData(FChaosVDShapeCollisionData &&)
```

Явное объявление · строки 487–487

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420659"></a>

## FChaosVDShapeCollisionData::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 488 · prototype

```
FChaosVDShapeCollisionData & FChaosVDShapeCollisionData::operator =(const FChaosVDShapeCollisionData &)
```

Явное объявление · строки 488–488

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420660"></a>

## FChaosVDShapeCollisionData::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 489 · prototype

```
FChaosVDShapeCollisionData & FChaosVDShapeCollisionData::operator =(FChaosVDShapeCollisionData &&)
```

Явное объявление · строки 489–489

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420661"></a>

## FChaosVDShapeCollisionData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 522 · prototype

```
bool FChaosVDShapeCollisionData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420560)

<a id="sym-1420662"></a>

## FChaosVDShapeCollisionData::operator ==

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 524 · prototype

```
bool FChaosVDShapeCollisionData::operator ==(const FChaosVDShapeCollisionData & Other) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420561)

<a id="sym-1420663"></a>

## FChaosVDCollisionChannelInfo::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 552 · prototype

```
bool FChaosVDCollisionChannelInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420562)

<a id="sym-1420664"></a>

## FChaosVDCollisionChannelsInfoContainer::FChaosVDCollisionChannelsInfoContainer

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 566 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDCollisionChannelsInfoContainer::FChaosVDCollisionChannelsInfoContainer()
```

Явное объявление · строки 566–566

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420665"></a>

## FChaosVDCollisionChannelsInfoContainer::FChaosVDCollisionChannelsInfoContainer

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 567 · prototype

```
FChaosVDCollisionChannelsInfoContainer::FChaosVDCollisionChannelsInfoContainer(const FChaosVDCollisionChannelsInfoContainer &)
```

Явное объявление · строки 567–567

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420666"></a>

## FChaosVDCollisionChannelsInfoContainer::FChaosVDCollisionChannelsInfoContainer

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 568 · prototype

```
FChaosVDCollisionChannelsInfoContainer::FChaosVDCollisionChannelsInfoContainer(FChaosVDCollisionChannelsInfoContainer &&)
```

Явное объявление · строки 568–568

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420667"></a>

## FChaosVDCollisionChannelsInfoContainer::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 569 · prototype

```
FChaosVDCollisionChannelsInfoContainer & FChaosVDCollisionChannelsInfoContainer::operator =(const FChaosVDCollisionChannelsInfoContainer &)
```

Явное объявление · строки 569–569

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420668"></a>

## FChaosVDCollisionChannelsInfoContainer::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 570 · prototype

```
FChaosVDCollisionChannelsInfoContainer & FChaosVDCollisionChannelsInfoContainer::operator =(FChaosVDCollisionChannelsInfoContainer &&)
```

Явное объявление · строки 570–570

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420669"></a>

## FChaosVDCollisionChannelsInfoContainer::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDCollisionDataWrappers.h, строка 583 · prototype

```
bool FChaosVDCollisionChannelsInfoContainer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420563)

<a id="sym-1420670"></a>

## FChaosVDDebugDrawShapeBase::SerializeBase_Internal

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDDebugShapeDataWrapper.h, строка 46 · prototype

```
void FChaosVDDebugDrawShapeBase::SerializeBase_Internal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420564)

<a id="sym-1420671"></a>

## FChaosVDDebugDrawBoxDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDDebugShapeDataWrapper.h, строка 59 · prototype

```
bool FChaosVDDebugDrawBoxDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420565)

<a id="sym-1420672"></a>

## FChaosVDDebugDrawSphereDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDDebugShapeDataWrapper.h, строка 77 · prototype

```
bool FChaosVDDebugDrawSphereDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420566)

<a id="sym-1420673"></a>

## FChaosVDDebugDrawLineDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDDebugShapeDataWrapper.h, строка 98 · prototype

```
bool FChaosVDDebugDrawLineDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420567)

<a id="sym-1420674"></a>

## FChaosVDDebugDrawImplicitObjectDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDDebugShapeDataWrapper.h, строка 114 · prototype

```
bool FChaosVDDebugDrawImplicitObjectDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420568)

<a id="sym-1420675"></a>

## FChaosVDImplicitObjectDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDImplicitObjectDataWrapper.h, строка 20 · prototype

```
bool FChaosVDImplicitObjectDataWrapper::Serialize(ArchiveType & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420676)

<a id="sym-1420676"></a>

## FChaosVDImplicitObjectDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDImplicitObjectDataWrapper.h, строка 24 · function

```
bool FChaosVDImplicitObjectDataWrapper::Serialize(ArchiveType & Ar)
```

AST · строки 24–30

```
26 Операция — Ar << Hash
27 Операция — Ar << ImplicitObject
29 Возвращает !Ar.IsError()
```

<a id="sym-1420677"></a>

## FChaosVDJointStateDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 58 · prototype

```
bool FChaosVDJointStateDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420569)

<a id="sym-1420678"></a>

## FChaosVDGTJointStateDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 96 · prototype

```
bool FChaosVDGTJointStateDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420570)

<a id="sym-1420679"></a>

## FChaosVDJointSolverSettingsDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 138 · prototype

```
bool FChaosVDJointSolverSettingsDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420571)

<a id="sym-1420680"></a>

## FChaosVDJointSettingsDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 264 · prototype

```
bool FChaosVDJointSettingsDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420572)

<a id="sym-1420681"></a>

## FChaosVDJointConstraint::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 410 · prototype

```
bool FChaosVDJointConstraint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420573)

<a id="sym-1420682"></a>

## FChaosVDJointConstraint::GetSolverID

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 428 · function

```
int32 FChaosVDJointConstraint::GetSolverID() const
```

AST · строки 428–428

```
428 Возвращает SolverID
```

<a id="sym-1420683"></a>

## FChaosVDJointConstraint::GetParticleIDAtSlot

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 429 · function

```
int32 FChaosVDJointConstraint::GetParticleIDAtSlot(EChaosVDParticlePairIndex IndexSlot) const
```

AST · строки 429–429

```
429 Возвращает ParticleParIndexes[static_cast<int32>(IndexSlot)]
```

<a id="sym-1420684"></a>

## FChaosVDJointConstraint::GetConstraintIndex

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDJointDataWrappers.h, строка 430 · function

```
int32 FChaosVDJointConstraint::GetConstraintIndex() const
```

AST · строки 430–430

```
430 Возвращает ConstraintIndex
```

<a id="sym-1420685"></a>

## FChaosVDParticleMetadata::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 68 · prototype

```
bool FChaosVDParticleMetadata::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420574)

<a id="sym-1420686"></a>

## FChaosVDParticleMetadata::ToString

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 70 · prototype

```
FString FChaosVDParticleMetadata::ToString() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420575)

<a id="sym-1420687"></a>

## FChaosVDWrapperDataBase::~FChaosVDWrapperDataBase

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 78 · prototype

```
FChaosVDWrapperDataBase::~FChaosVDWrapperDataBase()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420688"></a>

## FChaosVDWrapperDataBase::HasValidData

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 80 · function

```
bool FChaosVDWrapperDataBase::HasValidData() const
```

AST · строки 80–80

```
80 Возвращает bHasValidData
```

<a id="sym-1420689"></a>

## FChaosVDWrapperDataBase::MarkAsValid

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 82 · function

```
void FChaosVDWrapperDataBase::MarkAsValid()
```

Выполняет присваивание bHasValidData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bHasValidData значение true
```

<a id="sym-1420690"></a>

## FChaosVDConstraintDataWrapperBase::~FChaosVDConstraintDataWrapperBase

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 100 · prototype

```
FChaosVDConstraintDataWrapperBase::~FChaosVDConstraintDataWrapperBase()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420691"></a>

## FChaosVDConstraintDataWrapperBase::GetSolverID

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 102 · function

```
int32 FChaosVDConstraintDataWrapperBase::GetSolverID() const
```

AST · строки 102–102

```
102 Возвращает INDEX_NONE
```

<a id="sym-1420692"></a>

## FChaosVDConstraintDataWrapperBase::GetParticleIDAtSlot

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 103 · function

```
int32 FChaosVDConstraintDataWrapperBase::GetParticleIDAtSlot(EChaosVDParticlePairIndex IndexSlot) const
```

AST · строки 103–103

```
103 Возвращает INDEX_NONE
```

<a id="sym-1420693"></a>

## FChaosVDConstraintDataWrapperBase::GetConstraintIndex

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 104 · function

```
int32 FChaosVDConstraintDataWrapperBase::GetConstraintIndex() const
```

AST · строки 104–104

```
104 Возвращает INDEX_NONE
```

<a id="sym-1420694"></a>

## FChaosVDFRigidParticleControlFlags::FChaosVDFRigidParticleControlFlags

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 112 · function

```
FChaosVDFRigidParticleControlFlags::FChaosVDFRigidParticleControlFlags()
```

AST · строки 112–122

```
113 Инициализирует — : bGravityEnabled(false), bCCDEnabled(false), bOneWayInteractionEnabled(false), bInertiaConditioningEnabled(false), GravityGroupIndex(0), bMACDEnabled(false), bPartialIslandSleepAllowed(true), bGyroscopicTorqueEnabled(false)
121 Пустое тело функции.
```

<a id="sym-1420695"></a>

## FChaosVDFRigidParticleControlFlags::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 124 · prototype

```
bool FChaosVDFRigidParticleControlFlags::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420576)

<a id="sym-1420696"></a>

## FChaosVDFRigidParticleControlFlags::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 127 · function

```
void FChaosVDFRigidParticleControlFlags::CopyFrom(const TOther & Other)
```

AST · строки 127–139

```
129 Записывает в bGravityEnabled значение Other.GetGravityEnabled()
130 Записывает в bCCDEnabled значение Other.GetCCDEnabled()
131 Записывает в bOneWayInteractionEnabled значение Other.GetOneWayInteractionEnabled()
132 Записывает в bInertiaConditioningEnabled значение Other.GetInertiaConditioningEnabled()
133 Записывает в GravityGroupIndex значение Other.GetGravityGroupIndex()
134 Записывает в bMACDEnabled значение Other.GetMACDEnabled()
135 Записывает в bPartialIslandSleepAllowed значение Other.GetPartialIslandSleepAllowed()
136 Записывает в bGyroscopicTorqueEnabled значение Other.GetGyroscopicTorqueEnabled()
138 Записывает в bHasValidData значение true
```

<a id="sym-1420697"></a>

## FChaosVDFRigidParticleControlFlags::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 142 · function

```
void FChaosVDFRigidParticleControlFlags::CopyTo(TOther & Other) const
```

AST · строки 142–153

```
144 Вызывает Other.SetGravityEnabled(bGravityEnabled)
145 Вызывает Other.SetCCDEnabled(bCCDEnabled)
146 Вызывает Other.SetOneWayInteractionEnabled(bOneWayInteractionEnabled)
147 Вызывает Other.SetInertiaConditioningEnabled(bInertiaConditioningEnabled)
148 Вызывает Other.SetGravityGroupIndex(GravityGroupIndex)
149 Вызывает Other.SetMACDEnabled(bMACDEnabled)
150 Вызывает Other.SetPartialIslandSleepAllowed(bPartialIslandSleepAllowed)
151 Вызывает Other.SetGyroscopicTorqueEnabled(bGyroscopicTorqueEnabled)
```

<a id="sym-1420698"></a>

## FChaosVDParticlePositionRotation::FChaosVDParticlePositionRotation

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 192 · function

```
FChaosVDParticlePositionRotation::FChaosVDParticlePositionRotation()
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-1420699"></a>

## FChaosVDParticlePositionRotation::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 203 · function

```
void FChaosVDParticlePositionRotation::CopyFrom(const OtherType & Other)
```

AST · строки 203–218

```
205 Если (AccessorType == EAccessorType::PQ)
207   Записывает в MX значение Other.GetP()
208   Записывает в MR значение Other.GetQ()
211 Иначе
211   Если (AccessorType == EAccessorType::XR)
213     Записывает в MX значение Other.GetX()
214     Записывает в MR значение Other.GetR()
217 Записывает в bHasValidData значение true
```

<a id="sym-1420700"></a>

## FChaosVDParticlePositionRotation::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 221 · function

```
void FChaosVDParticlePositionRotation::CopyTo(OtherType & Other) const
```

AST · строки 221–233

```
223 Если (AccessorType == EAccessorType::PQ)
225   Вызывает Other.SetP(MX)
226   Вызывает Other.SetQ(MR)
228 Иначе
228   Если (AccessorType == EAccessorType::XR)
230     Вызывает Other.SetX(MX)
231     Вызывает Other.SetR(MR)
```

<a id="sym-1420701"></a>

## FChaosVDParticlePositionRotation::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 235 · prototype

```
bool FChaosVDParticlePositionRotation::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420577)

<a id="sym-1420702"></a>

## FChaosVDParticleVelocities::FChaosVDParticleVelocities

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 254 · function

```
FChaosVDParticleVelocities::FChaosVDParticleVelocities()
```

AST · строки 254–256

```
255 Пустое тело функции.
```

<a id="sym-1420703"></a>

## FChaosVDParticleVelocities::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 258 · prototype

```
bool FChaosVDParticleVelocities::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420578)

<a id="sym-1420704"></a>

## FChaosVDParticleVelocities::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 261 · function

```
void FChaosVDParticleVelocities::CopyFrom(const TOther & Other)
```

AST · строки 261–266

```
263 Записывает в MV значение Other.GetV()
264 Записывает в MW значение Other.GetW()
265 Записывает в bHasValidData значение true
```

<a id="sym-1420705"></a>

## FChaosVDParticleVelocities::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 269 · function

```
void FChaosVDParticleVelocities::CopyTo(TOther & Other) const
```

AST · строки 269–273

```
271 Вызывает Other.SetV(MV)
272 Вызывает Other.SetW(MW)
```

<a id="sym-1420706"></a>

## FChaosVDParticleBounds::FChaosVDParticleBounds

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 289 · function

```
FChaosVDParticleBounds::FChaosVDParticleBounds()
```

AST · строки 289–291

```
290 Пустое тело функции.
```

<a id="sym-1420707"></a>

## FChaosVDParticleBounds::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 293 · prototype

```
bool FChaosVDParticleBounds::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420579)

<a id="sym-1420708"></a>

## FChaosVDParticleBounds::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 296 · function

```
void FChaosVDParticleBounds::CopyFrom(const TOther & Other)
```

AST · строки 296–301

```
298 Записывает в MMin значение Other.WorldSpaceInflatedBounds().Min()
299 Записывает в MMax значение Other.WorldSpaceInflatedBounds().Max()
300 Записывает в bHasValidData значение true
```

<a id="sym-1420709"></a>

## FChaosVDParticleBounds::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 304 · function

```
void FChaosVDParticleBounds::CopyTo(TOther & Other) const
```

AST · строки 304–307

```
305 Пустое тело функции.
```

<a id="sym-1420710"></a>

## FChaosVDParticleDynamics::FChaosVDParticleDynamics

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 326 · function

```
FChaosVDParticleDynamics::FChaosVDParticleDynamics()
```

AST · строки 326–328

```
327 Пустое тело функции.
```

<a id="sym-1420711"></a>

## FChaosVDParticleDynamics::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 330 · prototype

```
bool FChaosVDParticleDynamics::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420580)

<a id="sym-1420712"></a>

## FChaosVDParticleDynamics::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 333 · function

```
void FChaosVDParticleDynamics::CopyFrom(TOther & Other)
```

AST · строки 333–341

```
335 Записывает в MAcceleration значение Other.Acceleration()
336 Записывает в MAngularAcceleration значение Other.AngularAcceleration()
337 Записывает в MLinearImpulseVelocity значение Other.LinearImpulseVelocity()
338 Записывает в MAngularImpulseVelocity значение Other.AngularImpulseVelocity()
340 Записывает в bHasValidData значение true
```

<a id="sym-1420713"></a>

## FChaosVDParticleDynamics::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 344 · function

```
void FChaosVDParticleDynamics::CopyTo(TOther & Other) const
```

AST · строки 344–350

```
346 Вызывает Other.SetAcceleration(MAcceleration)
347 Вызывает Other.SetAngularAcceleration(MAngularAcceleration)
348 Вызывает Other.SetLinearImpulseVelocity(MLinearImpulseVelocity)
349 Вызывает Other.SetAngularImpulseVelocity(MAngularImpulseVelocity)
```

<a id="sym-1420714"></a>

## FChaosVDParticleMassProps::FChaosVDParticleMassProps

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 375 · function

```
FChaosVDParticleMassProps::FChaosVDParticleMassProps()
```

AST · строки 375–377

```
375 Инициализирует — : MM(0), MInvM(0)
376 Пустое тело функции.
```

<a id="sym-1420715"></a>

## FChaosVDParticleMassProps::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 379 · prototype

```
bool FChaosVDParticleMassProps::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420581)

<a id="sym-1420716"></a>

## FChaosVDParticleMassProps::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 382 · function

```
void FChaosVDParticleMassProps::CopyFrom(const TOther & Other)
```

AST · строки 382–392

```
384 Записывает в MCenterOfMass значение Other.CenterOfMass()
385 Записывает в MRotationOfMass значение Other.RotationOfMass()
386 Записывает в MI значение FVector(Other.I())
387 Записывает в MInvI значение FVector(Other.InvI())
388 Записывает в MM значение Other.M()
389 Записывает в MInvM значение Other.InvM()
391 Записывает в bHasValidData значение true
```

<a id="sym-1420717"></a>

## FChaosVDParticleMassProps::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 395 · function

```
void FChaosVDParticleMassProps::CopyTo(TOther & Other) const
```

AST · строки 395–403

```
397 Вызывает Other.SetCenterOfMass(MCenterOfMass)
398 Вызывает Other.SetRotationOfMass(MRotationOfMass)
399 Вызывает Other.SetI(MI)
400 Вызывает Other.SetInvI(MInvI)
401 Вызывает Other.SetM(MM)
402 Вызывает Other.SetInvM(MInvM)
```

<a id="sym-1420718"></a>

## FChaosVDParticleDynamicMisc::FChaosVDParticleDynamicMisc

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 434 · function

```
FChaosVDParticleDynamicMisc::FChaosVDParticleDynamicMisc()
```

AST · строки 434–437

```
434 Инициализирует — : MLinearEtherDrag(0), MAngularEtherDrag(0), MMaxLinearSpeedSq(0), MMaxAngularSpeedSq(0), MInitialOverlapDepenetrationVelocity(0), MSleepThresholdMultiplier(1), MCollisionGroup(0), MObjectState(), MSleepType(), bDisabled(false), PositionSolverIterationCount(INDEX_NONE), VelocitySolverIterationCount(INDEX_NONE), ProjectionSolverIterationCount(INDEX_NONE)
436 Пустое тело функции.
```

<a id="sym-1420719"></a>

## FChaosVDParticleDynamicMisc::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 439 · prototype

```
bool FChaosVDParticleDynamicMisc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420582)

<a id="sym-1420720"></a>

## FChaosVDParticleDynamicMisc::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 442 · function

```
void FChaosVDParticleDynamicMisc::CopyFrom(const TOther & Other)
```

AST · строки 442–464

```
444 Записывает в MLinearEtherDrag значение Other.LinearEtherDrag()
445 Записывает в MAngularEtherDrag значение Other.AngularEtherDrag()
446 Записывает в MMaxLinearSpeedSq значение Other.MaxLinearSpeedSq()
447 Записывает в MMaxAngularSpeedSq значение Other.MaxAngularSpeedSq()
448 Записывает в MInitialOverlapDepenetrationVelocity значение Other.InitialOverlapDepenetrationVelocity()
449 Записывает в MSleepThresholdMultiplier значение Other.SleepThresholdMultiplier()
450 Записывает в MObjectState значение static_cast<EChaosVDObjectStateType>(Other.ObjectState())
451 Записывает в MCollisionGroup значение Other.CollisionGroup()
452 Записывает в MSleepType значение static_cast<EChaosVDSleepType>(Other.SleepType())
453 Записывает в MCollisionConstraintFlag значение Other.CollisionConstraintFlags()
455 Вызывает MControlFlags.CopyFrom(Other.ControlFlags())
457 Записывает в bDisabled значение Other.Disabled()
459 Записывает в bHasValidData значение true
461 Записывает в PositionSolverIterationCount значение static_cast<int8>(Other.IterationSettings().GetNumPositionIterations())
462 Записывает в VelocitySolverIterationCount значение static_cast<int8>(Other.IterationSettings().GetNumVelocityIterations())
463 Записывает в ProjectionSolverIterationCount значение static_cast<int8>(Other.IterationSettings().GetNumProjectionIterations())
```

<a id="sym-1420721"></a>

## FChaosVDParticleDynamicMisc::CopyWithoutStateTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 467 · function

```
void FChaosVDParticleDynamicMisc::CopyWithoutStateTo(OtherType & Other) const
```

AST · строки 467–489

```
469 Вызывает Other.SetLinearEtherDrag(MLinearEtherDrag)
470 Вызывает Other.SetAngularEtherDrag(MAngularEtherDrag)
471 Вызывает Other.SetMaxLinearSpeedSq(MMaxLinearSpeedSq)
472 Вызывает Other.SetMaxAngularSpeedSq(MMaxAngularSpeedSq)
473 Вызывает Other.SetInitialOverlapDepenetrationVelocity(MInitialOverlapDepenetrationVelocity)
474 Вызывает Other.SetSleepThresholdMultiplier(MSleepThresholdMultiplier)
475 Вызывает Other.SetCollisionGroup(MCollisionGroup)
476 Вызывает Other.SetSleepType(static_cast<SleepStateType>(MSleepType))
477 Вызывает Other.SetCollisionConstraintFlags(MCollisionConstraintFlag)
479 Объявляет — ControlFlagsType ControlFlags;
480 Вызывает MControlFlags.CopyTo(ControlFlags)
482 Вызывает Other.SetControlFlags(ControlFlags)
484 Вызывает Other.SetDisabled(bDisabled)
486 Вызывает Other.SetPositionSolverIterations((uint32)PositionSolverIterationCount)
487 Вызывает Other.SetVelocitySolverIterations((uint32)VelocitySolverIterationCount)
488 Вызывает Other.SetProjectionSolverIterations((uint32)ProjectionSolverIterationCount)
```

<a id="sym-1420722"></a>

## FChaosVDConnectivityEdge::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 551 · function

```
bool FChaosVDConnectivityEdge::Serialize(FArchive & Ar)
```

AST · строки 551–557

```
553 Операция — Ar << SiblingParticleID
554 Операция — Ar << Strain
556 Возвращает true
```

<a id="sym-1420723"></a>

## FChaosVDParticleCluster::FChaosVDParticleCluster

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 570 · function

```
FChaosVDParticleCluster::FChaosVDParticleCluster()
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-1420724"></a>

## FChaosVDParticleCluster::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 574 · prototype

```
bool FChaosVDParticleCluster::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420583)

<a id="sym-1420725"></a>

## FChaosVDParticleCluster::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 577 · function

```
void FChaosVDParticleCluster::CopyFrom(const TOther & Other)
```

AST · строки 577–604

```
579 Записывает в ParentParticleID значение Other.ClusterIds().Id ? Other.ClusterIds().Id->UniqueIdx().Idx : INDEX_NONE
581 Записывает в NumChildren значение Other.ClusterIds().NumChildren
583 Записывает в ChildToParent значение Other.ChildToParent()
584 Записывает в ClusterGroupIndex значение Other.ClusterGroupIndex()
585 Записывает в bInternalCluster значение Other.InternalCluster()
586 Записывает в CollisionImpulse значение Other.CollisionImpulses()
587 Записывает в ExternalStrains значение Other.GetExternalStrain()
588 Записывает в InternalStrains значение Other.GetInternalStrains()
589 Записывает в Strain значение Other.Strain()
592 Вызывает ConnectivityEdges.Reserve(Other.ConnectivityEdges().Num())
593 Перебор — for (auto& Edge : Other.ConnectivityEdges())
595   Объявляет — int32 SiblingId = Edge.Sibling ? Edge.Sibling->UniqueIdx().Idx : INDEX_NONE;
596   Вызывает ConnectivityEdges.Add( { SiblingId, Edge.Strain })
599 Записывает в bIsAnchored значение Other.IsAnchored()
600 Записывает в bUnbreakable значение Other.Unbreakable()
601 Записывает в bIsChildToParentLocked значение Other.IsChildToParentLocked()
603 Записывает в bHasValidData значение true
```

<a id="sym-1420726"></a>

## FChaosVDParticleCluster::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 607 · function

```
void FChaosVDParticleCluster::CopyTo(TOther & Other) const
```

AST · строки 607–610

```
608 Пустое тело функции.
```

<a id="sym-1420727"></a>

## FChaosVDKinematicTarget::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 676 · prototype

```
bool FChaosVDKinematicTarget::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420584)

<a id="sym-1420728"></a>

## FChaosVDKinematicTarget::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 679 · function

```
void FChaosVDKinematicTarget::CopyFrom(const OtherType & Other)
```

AST · строки 679–690

```
681 Записывает в Mode значение static_cast<EChaosVDKinematicTargetMode>(Other.GetMode())
683 Если (Mode == EChaosVDKinematicTargetMode::Position)
685   Записывает в Position значение Other.GetPosition()
686   Записывает в Rotation значение FQuat(Other.GetRotation())
689 Записывает в bHasValidData значение true
```

<a id="sym-1420729"></a>

## FChaosVDKinematicTarget::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 693 · function

```
void FChaosVDKinematicTarget::CopyTo(OtherType & Other) const
```

AST · строки 693–697

```
695 Вызывает Other.SetTargetMode(Position, Rotation)
696 Вызывает Other.SetMode(static_cast<ModeType>(Mode))
```

<a id="sym-1420730"></a>

## FChaosVDVSmooth::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 716 · prototype

```
bool FChaosVDVSmooth::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420585)

<a id="sym-1420731"></a>

## FChaosVDVSmooth::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 719 · function

```
void FChaosVDVSmooth::CopyFrom(const OtherType & Other)
```

AST · строки 719–725

```
721 Записывает в MV значение Other.VSmooth()
722 Записывает в MW значение Other.WSmooth()
724 Записывает в bHasValidData значение true
```

<a id="sym-1420732"></a>

## FChaosVDVSmooth::CopyTo

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 728 · function

```
void FChaosVDVSmooth::CopyTo(OtherType & Other) const
```

AST · строки 728–732

```
730 Вызывает Other.SetVSmooth(MV)
731 Вызывает Other.SetWSmooth(MW)
```

<a id="sym-1420733"></a>

## FChaosVDParticleDataWrapper::FChaosVDParticleDataWrapper

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 750 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDParticleDataWrapper::FChaosVDParticleDataWrapper(const FChaosVDParticleDataWrapper & Other)
```

Явное объявление · строки 750–750

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420734"></a>

## FChaosVDParticleDataWrapper::FChaosVDParticleDataWrapper

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 751 · prototype

```
FChaosVDParticleDataWrapper::FChaosVDParticleDataWrapper(FChaosVDParticleDataWrapper && Other)
```

Явное объявление · строки 751–751

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420735"></a>

## FChaosVDParticleDataWrapper::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 752 · prototype

```
FChaosVDParticleDataWrapper & FChaosVDParticleDataWrapper::operator =(const FChaosVDParticleDataWrapper & Other)
```

Явное объявление · строки 752–752

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420736"></a>

## FChaosVDParticleDataWrapper::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 753 · prototype

```
FChaosVDParticleDataWrapper & FChaosVDParticleDataWrapper::operator =(FChaosVDParticleDataWrapper && Other)
```

Явное объявление · строки 753–753

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420737"></a>

## FChaosVDParticleDataWrapper::~FChaosVDParticleDataWrapper

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 754 · prototype

```
FChaosVDParticleDataWrapper::~FChaosVDParticleDataWrapper()
```

Явное объявление · строки 754–754

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420738"></a>

## FChaosVDParticleDataWrapper::FChaosVDParticleDataWrapper

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 755 · function

```
FChaosVDParticleDataWrapper::FChaosVDParticleDataWrapper()
```

AST · строки 755–757

```
756 Пустое тело функции.
```

<a id="sym-1420739"></a>

## FChaosVDParticleDataWrapper::HasLegacyDebugName

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 831 · prototype

```
bool FChaosVDParticleDataWrapper::HasLegacyDebugName() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420586)

<a id="sym-1420740"></a>

## FChaosVDParticleDataWrapper::GetDebugName

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 832 · prototype

```
FString FChaosVDParticleDataWrapper::GetDebugName() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420587)

<a id="sym-1420741"></a>

## FChaosVDParticleDataWrapper::SetMetadataInstance

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 833 · prototype

```
void FChaosVDParticleDataWrapper::SetMetadataInstance(const TSharedPtr<FChaosVDParticleMetadata> & InMetadataInstance)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420588)

<a id="sym-1420742"></a>

## FChaosVDParticleDataWrapper::GetMetadataInstance

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 834 · prototype

```
const TSharedPtr<FChaosVDParticleMetadata> & FChaosVDParticleDataWrapper::GetMetadataInstance() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420589)

<a id="sym-1420743"></a>

## FChaosVDParticleDataWrapper::HasValidData

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 836 · function

```
bool FChaosVDParticleDataWrapper::HasValidData() const
```

AST · строки 836–839

```
838 Возвращает bHasValidData
```

<a id="sym-1420744"></a>

## FChaosVDParticleDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDParticleDataWrapper.h, строка 841 · prototype

```
bool FChaosVDParticleDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420590)

<a id="sym-1420745"></a>

## FChaosVDCollisionResponseParams::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 32 · prototype

```
bool FChaosVDCollisionResponseParams::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420591)

<a id="sym-1420746"></a>

## FChaosVDCollisionResponseParams::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 35 · function

```
void FChaosVDCollisionResponseParams::CopyFrom(const TOther & Other)
```

AST · строки 35–44

```
37 Объявляет — const int32 ArrayNum = UE_ARRAY_COUNT(Other.CollisionResponse.EnumArray);
38 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ArrayNum; ++ChannelIndex)
40   Вызывает FlagsPerChannel.Add(Other.CollisionResponse.EnumArray[ChannelIndex])
43 Записывает в bHasValidData значение true
```

<a id="sym-1420747"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDCollisionResponseParams & Data)
```

Границы Ctags · строки 49–53

```
51 Вызывает Data.Serialize(Ar)
52 Возвращает Ar
```

<a id="sym-1420748"></a>

## FChaosVDCollisionObjectQueryParams::FChaosVDCollisionObjectQueryParams

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 70 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDCollisionObjectQueryParams::FChaosVDCollisionObjectQueryParams()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420749"></a>

## FChaosVDCollisionObjectQueryParams::FChaosVDCollisionObjectQueryParams

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 71 · prototype

```
FChaosVDCollisionObjectQueryParams::FChaosVDCollisionObjectQueryParams(const FChaosVDCollisionObjectQueryParams &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420750"></a>

## FChaosVDCollisionObjectQueryParams::FChaosVDCollisionObjectQueryParams

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 72 · prototype

```
FChaosVDCollisionObjectQueryParams::FChaosVDCollisionObjectQueryParams(FChaosVDCollisionObjectQueryParams &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420751"></a>

## FChaosVDCollisionObjectQueryParams::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 73 · prototype

```
FChaosVDCollisionObjectQueryParams & FChaosVDCollisionObjectQueryParams::operator =(const FChaosVDCollisionObjectQueryParams &)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420752"></a>

## FChaosVDCollisionObjectQueryParams::operator =

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 74 · prototype

```
FChaosVDCollisionObjectQueryParams & FChaosVDCollisionObjectQueryParams::operator =(FChaosVDCollisionObjectQueryParams &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1420753"></a>

## FChaosVDCollisionObjectQueryParams::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 77 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FChaosVDCollisionObjectQueryParams::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420592)

<a id="sym-1420754"></a>

## FChaosVDCollisionObjectQueryParams::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 80 · function

```
void FChaosVDCollisionObjectQueryParams::CopyFrom(const TOther & Other)
```

AST · строки 80–87

```
82 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS ObjectTypesToQuery64 = Other.GetObjectTypesToQuery();
84 Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS IgnoreMask = Other.IgnoreMask;
86 Записывает в bHasValidData значение true
```

<a id="sym-1420755"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 101 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDCollisionObjectQueryParams & Data)
```

Границы Ctags · строки 101–105

```
103 Вызывает Data.Serialize(Ar)
104 Возвращает Ar
```

<a id="sym-1420756"></a>

## FChaosVDCollisionQueryParams::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 147 · prototype

```
bool FChaosVDCollisionQueryParams::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420593)

<a id="sym-1420757"></a>

## FChaosVDCollisionQueryParams::CopyFrom

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 150 · function

```
void FChaosVDCollisionQueryParams::CopyFrom(const TOther & Other)
```

AST · строки 150–166

```
152 Записывает в TraceTag значение Other.TraceTag
153 Записывает в OwnerTag значение Other.OwnerTag
154 Записывает в bTraceComplex значение Other.bTraceComplex
155 Записывает в bFindInitialOverlaps значение Other.bFindInitialOverlaps
156 Записывает в bReturnFaceIndex значение Other.bReturnFaceIndex
157 Записывает в bReturnPhysicalMaterial значение Other.bReturnPhysicalMaterial
158 Записывает в bIgnoreBlocks значение Other.bIgnoreBlocks
159 Записывает в bIgnoreTouches значение Other.bIgnoreTouches
160 Записывает в bSkipNarrowPhase значение Other.bSkipNarrowPhase
161 Записывает в bTraceIntoSubComponents значение Other.bTraceIntoSubComponents
162 Записывает в bReplaceHitWithSubComponents значение Other.bReplaceHitWithSubComponents
163 Записывает в IgnoreMask значение Other.IgnoreMask
165 Записывает в bHasValidData значение true
```

<a id="sym-1420758"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 227 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDCollisionQueryParams & Data)
```

Границы Ctags · строки 227–231

```
229 Вызывает Data.Serialize(Ar)
230 Возвращает Ar
```

<a id="sym-1420759"></a>

## FChaosVDQueryFastData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 256 · prototype

```
bool FChaosVDQueryFastData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420594)

<a id="sym-1420760"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 280 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDQueryFastData & Data)
```

Границы Ctags · строки 280–284

```
282 Вызывает Data.Serialize(Ar)
283 Возвращает Ar
```

<a id="sym-1420761"></a>

## FChaosVDQueryHitData::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 315 · prototype

```
bool FChaosVDQueryHitData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420595)

<a id="sym-1420762"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 337 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDQueryHitData & Data)
```

Границы Ctags · строки 337–341

```
339 Вызывает Data.Serialize(Ar)
340 Возвращает Ar
```

<a id="sym-1420763"></a>

## FChaosVDQueryVisitStep::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 386 · prototype

```
bool FChaosVDQueryVisitStep::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420596)

<a id="sym-1420764"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 420 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDQueryVisitStep & Data)
```

Границы Ctags · строки 420–424

```
422 Вызывает Data.Serialize(Ar)
423 Возвращает Ar
```

<a id="sym-1420765"></a>

## FChaosVDQueryDataWrapper::Serialize

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 442 · prototype

```
bool FChaosVDQueryDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420597)

<a id="sym-1420766"></a>

## operator <<

Source/Runtime/Experimental/ChaosVisualDebugger/Public/DataWrappers/ChaosVDQueryDataWrappers.h, строка 495 · function

```
FArchive & operator <<(FArchive & Ar,FChaosVDQueryDataWrapper & Data)
```

Границы Ctags · строки 495–499

```
497 Вызывает Data.Serialize(Ar)
498 Возвращает Ar
```

<a id="sym-1420767"></a>

## Chaos::VD::FRelayTraceWriter::FRelayTraceWriter

Source/Runtime/Experimental/ChaosVisualDebugger/Public/Trace/RelayTraceWriter.h, строка 23 · prototype

```
Chaos::VD::FRelayTraceWriter::FRelayTraceWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1420768"></a>

## Chaos::VD::FRelayTraceWriter::~FRelayTraceWriter

Source/Runtime/Experimental/ChaosVisualDebugger/Public/Trace/RelayTraceWriter.h, строка 24 · prototype

```
Chaos::VD::FRelayTraceWriter::~FRelayTraceWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1420769"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::SetInner

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 16 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::SetInner(TSharedPtr<IIoDispatcherBackend> InInner)
```

AST · строки 16–27

```
18 Если (!InInner.IsValid() && Inner.IsValid() && SavedContext.IsValid())
20   Вызывает Inner->Shutdown()
22 Записывает в Inner значение InInner
23 Если (Inner.IsValid() && SavedContext.IsValid())
25   Вызывает Inner->Initialize(SavedContext.ToSharedRef())
```

<a id="sym-1420770"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Initialize

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 29 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

AST · строки 29–33

```
31 Записывает в SavedContext значение Context
32 Вызывает Inner->Initialize(Context)
```

<a id="sym-1420771"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Shutdown

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 35 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Shutdown()
```

AST · строки 35–39

```
37 Вызывает Inner->Shutdown()
38 Вызывает SavedContext.Reset()
```

<a id="sym-1420772"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::ResolveIoRequests

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 41 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 41–52

```
43 Перебор — for (FIoRequestImpl& Request : Requests)
45   Записывает в Request.ChunkId значение Remapping->Map(Request.ChunkId)
48 Объявляет — FIoRequestList OutUnresolvedMapped = {};
49 Вызывает Inner->ResolveIoRequests(MoveTemp(Requests), OutUnresolvedMapped)
51 Вызывает OutUnresolved.AddTail(MoveTemp(OutUnresolvedMapped))
```

<a id="sym-1420773"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::DoesChunkExist

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 54 · function

```
bool UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 54–57

```
56 Возвращает Inner->DoesChunkExist(Remapping->Map(ChunkId))
```

<a id="sym-1420774"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetSizeForChunk

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 59 · function

```
TIoStatusOr<uint64> UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 59–62

```
61 Возвращает Inner->GetSizeForChunk(Remapping->Map(ChunkId))
```

<a id="sym-1420775"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 64 · function

```
FIoRequestImpl * UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetCompletedIoRequests()
```

AST · строки 64–84

```
66 Объявляет — FIoRequestImpl* CompletedMapped = Inner->GetCompletedIoRequests();
68 Цикл — for (FIoRequestList::FIterator It(CompletedMapped); It; ++It)
70   Объявляет — FIoRequestImpl& Request = (*It);
72   Объявляет — const bool bIsExportBundleData = Request.ChunkId.GetChunkType() == EIoChunkType::ExportBundleData;
73   Объявляет — const bool bIsChunkIndex0 = NETWORK_ORDER16(*reinterpret_cast<const uint16*>(&Request.ChunkId.GetData()[8])) == 0;
75   Записывает в Request.ChunkId значение Remapping->Remap(Request.ChunkId)
77   Если (bIsExportBundleData && bIsChunkIndex0 && Request.HasBuffer())
79     Вызывает PatchPackageNameInZenPackageHeader(Request.GetBuffer())
83 Возвращает CompletedMapped
```

<a id="sym-1420776"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::PatchPackageNameInZenPackageHeader

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.cpp, строка 86 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::PatchPackageNameInZenPackageHeader(FIoBuffer & Buffer)
```

AST · строки 86–139

```
95 Объявляет — uint8* PackageHeaderDataPtr = Buffer.GetData();
96 Объявляет — const FZenPackageSummary* PackageSummary = reinterpret_cast<const FZenPackageSummary*>(PackageHeaderDataPtr);
99 Объявляет — TArrayView PackageHeaderDataView(PackageHeaderDataPtr + sizeof(FZenPackageSummary), PackageSummary->HeaderSize - sizeof(FZenPackageSummary));
100 Объявляет — FMemoryReaderView PackageHeaderDataReader(PackageHeaderDataView);
102 Объявляет — TOptional<FZenPackageVersioningInfo> VersioningInfo;
103 Если (PackageSummary->bHasVersioningInfo)
105   Вызывает VersioningInfo.Emplace()
106   Операция — PackageHeaderDataReader << VersioningInfo.GetValue()
109 Объявляет — const FZenPackageVersioningInfo* LocalVersioningInfo = VersioningInfo.GetPtrOrNull();
110 Если (LocalVersioningInfo == nullptr || LocalVersioningInfo->PackageVersion >= EUnrealEngineObjectUE5Version::VERSE_CELLS)
112   Объявляет — FZenPackageCellOffsets CellOffsets;
113   Операция — PackageHeaderDataReader << CellOffsets.CellImportMapOffset
114   Операция — PackageHeaderDataReader << CellOffsets.CellExportMapOffset
117 Объявляет — const int64 NameMapOffset = PackageHeaderDataReader.Tell();
118 Объявляет — TArray<FDisplayNameEntryId> NameMap = LoadNameBatch(PackageHeaderDataReader);
119 Объявляет — const int64 NameMapSize = PackageHeaderDataReader.Tell() - NameMapOffset;
121 Объявляет — const FString OriginalName = PackageSummary->Name.ResolveName(NameMap).ToString();
122 Объявляет — const FString TempName = Remapping->Remap(OriginalName);
123 Объявляет — const FName TempNameFName = *TempName;
124 Записывает в NameMap[PackageSummary->Name.GetIndex()] значение FDisplayNameEntryId(TempNameFName)
126 Объявляет — TArray<uint8> NewNameMapBytes;
127 Объявляет — FMemoryWriter NewNameMapWriter(NewNameMapBytes);
129 Вызывает SaveNameBatch(NameMap, NewNameMapWriter)
131 Если (NewNameMapBytes.Num() != NameMapSize)
133   Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Unable to patch zen header in place, old name table size %lli new name table size %d", NameMapSize, NewNameMapBytes.Num())
134   Завершает вызов без значения
138 Вызывает FMemory::Memcpy(PackageHeaderDataView.GetData() + NameMapOffset, NewNameMapBytes.GetData(), NewNameMapBytes.Num())
```

<a id="sym-1420777"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::FDetachedStorageServerIoDispatcherBackend

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 20 · function

```
UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::FDetachedStorageServerIoDispatcherBackend(TSharedRef<FPackageNameRemapping> InRemapping)
```

AST · строки 20–23

```
21 Инициализирует — : Remapping(InRemapping)
22 Пустое тело функции.
```

<a id="sym-1420778"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::~FDetachedStorageServerIoDispatcherBackend

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 24 · prototype

```
UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::~FDetachedStorageServerIoDispatcherBackend()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420779"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::SetInner

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 26 · prototype

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::SetInner(TSharedPtr<IIoDispatcherBackend> InInner)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420769)

<a id="sym-1420780"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Initialize

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 28 · prototype

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420770)

<a id="sym-1420781"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Shutdown

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 29 · prototype

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::Shutdown()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420771)

<a id="sym-1420782"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::ResolveIoRequests

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 30 · prototype

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420772)

<a id="sym-1420783"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::CancelIoRequest

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 31 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * Request)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1420784"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 32 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1420785"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::DoesChunkExist

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 33 · prototype

```
bool UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420773)

<a id="sym-1420786"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetSizeForChunk

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 34 · prototype

```
TIoStatusOr<uint64> UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420774)

<a id="sym-1420787"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 35 · prototype

```
FIoRequestImpl * UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420775)

<a id="sym-1420788"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::OpenMapped

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 37 · function

```
TIoStatusOr<FIoMappedRegion> UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

Возвращает результат FIoStatus с аргументами EIoErrorCode::NotFound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1420789"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetName

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 41 · function

```
const TCHAR * UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::GetName() const
```

Возвращает результат TEXT с аргументами "DetachedStorageServerIoDispatcherBackend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("DetachedStorageServerIoDispatcherBackend")
```

<a id="sym-1420790"></a>

## UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::PatchPackageNameInZenPackageHeader

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerIoDispatcherBackend.h, строка 51 · prototype

```
void UE::DumpPackageToJson::FDetachedStorageServerIoDispatcherBackend::PatchPackageNameInZenPackageHeader(FIoBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420776)

<a id="sym-1420791"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::SetInner

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.cpp, строка 10 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::SetInner(TSharedPtr<IPackageStoreBackend> InInner)
```

Выполняет присваивание Inner из InInner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в Inner значение InInner
```

<a id="sym-1420792"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.cpp, строка 15 · function

```
EPackageStoreEntryStatus UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 15–24

```
17 Если (!Inner.IsValid())
19   Возвращает EPackageStoreEntryStatus::Missing
23 Возвращает Inner->GetPackageStoreEntry(Remapping->Map(PackageId), PackageName, OutPackageStoreEntry)
```

<a id="sym-1420793"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::FDetachedStorageServerPackageStoreBackend

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 20 · function

```
UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::FDetachedStorageServerPackageStoreBackend(TSharedRef<FPackageNameRemapping> InRemapping)
```

AST · строки 20–23

```
21 Инициализирует — : Remapping(InRemapping)
22 Пустое тело функции.
```

<a id="sym-1420794"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::~FDetachedStorageServerPackageStoreBackend

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 24 · prototype

```
UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::~FDetachedStorageServerPackageStoreBackend()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420795"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::SetInner

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 26 · prototype

```
void UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::SetInner(TSharedPtr<IPackageStoreBackend> InInner)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420791)

<a id="sym-1420796"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::OnMounted

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 28 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> Context)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1420797"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::BeginRead

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 29 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::BeginRead()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1420798"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::EndRead

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 30 · function

```
void UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::EndRead()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1420799"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 32 · prototype

```
EPackageStoreEntryStatus UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420792)

<a id="sym-1420800"></a>

## UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/Experimental/DumpPackageToJson/Private/DetachedStorageServerPackageStoreBackend.h, строка 33 · function

```
bool UE::DumpPackageToJson::FDetachedStorageServerPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1420801"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogDumpPackageToJson)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1420802"></a>

## UE::DumpPackageToJson::__anon48f010e30102

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 28 · function

```
UE::DumpPackageToJson::__anon48f010e30102(const TArray<FString>& Args)
```

Лямбда AST · строки 28–49

```
27 Захват лямбды — []
29 Если (Args.Num() < 2 || Args.Num() > 4)
31   Вызывает UE_LOGF(LogDumpPackageToJson, Warning, "Invalid amount of arguments passed")
32   Завершает вызов без значения
35 Объявляет — auto& Module = FModuleManager::Get().GetModuleChecked<UE::DumpPackageToJson::FDumpPackageToJsonModule>("DumpPackageToJson");
37 Объявляет — const FString Project = Args[0];
38 Объявляет — const FString Platform = Args[1];
39 Объявляет — const FString Host = Args.Num() >= 3 ? Args[2] : TEXT("127.0.0.1");
41 Объявляет — uint16 Port = 8558;
42 Если (Args.Num() >= 4 && !LexTryParseString(Port, *Args[3]))
44   Вызывает UE_LOGF(LogDumpPackageToJson, Warning, "Invalid format of [port]")
45   Завершает вызов без значения
48 Вызывает Module.Connect(Host, Port, Project, Platform)
```

<a id="sym-1420803"></a>

## UE::DumpPackageToJson::__anon48f010e30202

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 55 · function

```
UE::DumpPackageToJson::__anon48f010e30202(const TArray<FString>& Args)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — []
56 Объявляет — auto& Module = FModuleManager::Get().GetModuleChecked<UE::DumpPackageToJson::FDumpPackageToJsonModule>("DumpPackageToJson");
57 Вызывает Module.Disconnect()
```

<a id="sym-1420804"></a>

## UE::DumpPackageToJson::__anon48f010e30302

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 67 · function

```
UE::DumpPackageToJson::__anon48f010e30302(const TArray<FString>& Args)
```

Лямбда AST · строки 67–99

```
66 Захват лямбды — []
68 Если (Args.Num() < 1 || Args.Num() > 2)
70   Вызывает UE_LOGF(LogDumpPackageToJson, Warning, "Invalid amount of arguments passed")
71   Завершает вызов без значения
75 Объявляет — auto& Module = FModuleManager::Get().GetModuleChecked<UE::DumpPackageToJson::FDumpPackageToJsonModule>("DumpPackageToJson");
77 Объявляет — const FString PackageName = Args[0];
78 Объявляет — const FString Json = Module.IsConnected() ? Module.RemotePackageToJson(PackageName) : Module.LocalPackageToJson(PackageName);
80 Если (Args.Num() >= 2)
82   Объявляет — FString FilePath = Args[1];
84   Вызывает FPaths::NormalizeFilename(FilePath)
86   Если (FFileHelper::SaveStringToFile(Json, *FilePath))
88     Вызывает UE_LOGF(LogDumpPackageToJson, Display, "Dumped package to '%ls'", *FilePath)
90   Иначе
92     Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Failed to write to '%ls'", *FilePath)
95 Иначе
97   Вызывает UE_LOGF(LogDumpPackageToJson, Display, "%ls", *Json)
```

<a id="sym-1420805"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::Connect

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 101 · function

```
bool UE::DumpPackageToJson::FDumpPackageToJsonModule::Connect(FString Host,uint16 Port,FString Project,FString Platform)
```

AST · строки 101–151

```
103 Если (IsConnected())
105   Вызывает Disconnect()
108 Объявляет — IStorageServerClientModule& StorageServerClientModule = FModuleManager::Get().LoadModuleChecked<IStorageServerClientModule>("StorageServerClient");
110 Объявляет — IStorageServerClientModule::FDetachedPlatformFileResult StorageServer = {};
112 Если (!StorageServerClientModule.CreateDetachedPlatformFile(Host, Port, Project, Platform, StorageServer))
114   Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Can't connect to storage server")
115   Возвращает false
118 Записывает в StorageServerPlatformFile значение MoveTemp(StorageServer.PlatformFile)
119 Записывает в StorageServerPackageStoreBackend значение MoveTemp(StorageServer.PackageStoreBackend)
120 Записывает в StorageServerIoDispatcherBackend значение MoveTemp(StorageServer.IoDispatcherBackend)
124 Если (!Remapper.IsValid())
126   Записывает в Remapper значение MakeShared<FPackageNameRemapping>()
129 Если (RemappingIoDispatcherBackend.IsValid())
131   Вызывает RemappingIoDispatcherBackend->SetInner(StorageServerIoDispatcherBackend)
133 Иначе
135   Записывает в RemappingIoDispatcherBackend значение MakeShared<FDetachedStorageServerIoDispatcherBackend>(Remapper.ToSharedRef())
136   Вызывает RemappingIoDispatcherBackend->SetInner(StorageServerIoDispatcherBackend)
137   Вызывает FIoDispatcher::Get().Mount(RemappingIoDispatcherBackend.ToSharedRef())
140 Если (RemappingPackageStoreBackend.IsValid())
142   Вызывает RemappingPackageStoreBackend->SetInner(StorageServerPackageStoreBackend)
144 Иначе
146   Записывает в RemappingPackageStoreBackend значение MakeShared<FDetachedStorageServerPackageStoreBackend>(Remapper.ToSharedRef())
147   Вызывает RemappingPackageStoreBackend->SetInner(StorageServerPackageStoreBackend)
148   Вызывает FPackageStore::Get().Mount(RemappingPackageStoreBackend.ToSharedRef())
150 Возвращает true
```

<a id="sym-1420806"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::Disconnect

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 153 · function

```
void UE::DumpPackageToJson::FDumpPackageToJsonModule::Disconnect()
```

AST · строки 153–166

```
155 Если (!IsConnected())
157   Завершает вызов без значения
160 Вызывает RemappingIoDispatcherBackend->SetInner(TSharedPtr<IIoDispatcherBackend>())
161 Вызывает RemappingPackageStoreBackend->SetInner(TSharedPtr<IPackageStoreBackend>())
163 Вызывает StorageServerPackageStoreBackend.Reset()
164 Вызывает StorageServerIoDispatcherBackend.Reset()
165 Вызывает StorageServerPlatformFile.Reset()
```

<a id="sym-1420807"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::RemotePackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 168 · function

```
FString UE::DumpPackageToJson::FDumpPackageToJsonModule::RemotePackageToJson(FString OriginalPackageName)
```

AST · строки 168–218

```
170 Объявляет — const FString TempPackageNameTemplate = FString::Printf(TEXT("/Temp/ToJson%u"), TempPackageIndex++);
171 Если (OriginalPackageName.Len() < TempPackageNameTemplate.Len())
174   Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Package name '%ls' is too short to patch, shortest supported name is '%ls'", *OriginalPackageName, *TempPackageNameTemplate)
175   Возвращает FString("")
178 Объявляет — const FString TempPackageName = FString::Printf(TEXT("%s%0*d"), *TempPackageNameTemplate, OriginalPackageName.Len() - TempPackageNameTemplate.Len(), 0);
179 Вызывает ensure(TempPackageName.Len() == OriginalPackageName.Len())
181 Вызывает Remapper->AddRemap(TempPackageName, OriginalPackageName)
183 Объявляет — const FPackagePath TempPackagePath = FPackagePath::FromPackageNameChecked(TempPackageName);
185 Объявляет — const FPackageId TempPackageId = FPackageId::FromName(TempPackagePath.GetPackageFName());
187 Объявляет — FPackageStoreEntry PackageStoreEntry = {};
188 Объявляет — EPackageStoreEntryStatus PackageStoreEntryStatus;
191 Объявляет — FPackageStoreReadScope _(FPackageStore::Get());
192 Записывает в PackageStoreEntryStatus значение FPackageStore::Get().GetPackageStoreEntry(TempPackageId, TempPackagePath.GetPackageFName(), PackageStoreEntry)
195 Если (PackageStoreEntryStatus != EPackageStoreEntryStatus::Ok)
197   Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Failed to resolve temp package id %ls for package name '%ls'", *LexToString(TempPackageId), *TempPackageName)
198   Вызывает Remapper->ClearRemaps()
199   Возвращает {}
202 Вызывает UE_LOGF(LogDumpPackageToJson, Display, "Package %ls imports %i packages", *OriginalPackageName, PackageStoreEntry.ImportedPackageIds.Num())
203 Перебор — for (FPackageId ImportedPackageId : PackageStoreEntry.ImportedPackageIds)
205   Вызывает UE_LOGF(LogDumpPackageToJson, Display, "Imports package id %ls", *LexToString(ImportedPackageId))
208 Объявляет — UPackage* Package = LoadPackage(nullptr, *TempPackageName, LOAD_NoVerify | LOAD_SkipLoadImportedPackages | LOAD_DisableEngineVersionChecks, nullptr, nullptr);
209 Вызывает Remapper->ClearRemaps()
211 Если (!Package)
213   Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Failed to load temp package id %ls for package name '%ls'", *LexToString(TempPackageId), *TempPackageName)
214   Возвращает {}
217 Возвращает UPackageToJson(Package)
```

<a id="sym-1420808"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::LocalPackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 220 · function

```
FString UE::DumpPackageToJson::FDumpPackageToJsonModule::LocalPackageToJson(FString PackageName)
```

AST · строки 220–225

```
222 Объявляет — UPackage* Package = LoadPackage(nullptr, *PackageName, LOAD_NoVerify | LOAD_SkipLoadImportedPackages);
224 Возвращает Package ? UPackageToJson(Package) : FString()
```

<a id="sym-1420809"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::UPackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 227 · function

```
FString UE::DumpPackageToJson::FDumpPackageToJsonModule::UPackageToJson(UPackage * Package)
```

AST · строки 227–243

```
229 Объявляет — FUtf8String Json = {};
231 Защищённый блок — try
233   Записывает в Json значение UE::JsonObjectGraph::Stringify( {Package} )
237   Обработчик исключения — catch (...)
239     Вызывает UE_LOGF(LogDumpPackageToJson, Error, "Failed to stingify package '%ls' due to unknown error", *Package->GetName())
242 Возвращает StringCast<TCHAR>(*Json).Get()
```

<a id="sym-1420810"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.cpp, строка 249 · prototype

```
IMPLEMENT_MODULE(UE::DumpPackageToJson::FDumpPackageToJsonModule,DumpPackageToJson)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1420811"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDumpPackageToJson,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1420812"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::Connect

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 34 · prototype

```
bool UE::DumpPackageToJson::FDumpPackageToJsonModule::Connect(FString Host,uint16 Port,FString Project,FString Platform)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420805)

<a id="sym-1420813"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::Disconnect

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 35 · prototype

```
void UE::DumpPackageToJson::FDumpPackageToJsonModule::Disconnect()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420806)

<a id="sym-1420814"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::IsConnected

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 36 · function

```
bool UE::DumpPackageToJson::FDumpPackageToJsonModule::IsConnected()
```

Возвращает результат StorageServerPlatformFile.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает StorageServerPlatformFile.IsValid()
```

<a id="sym-1420815"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::RemotePackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 40 · prototype

```
FString UE::DumpPackageToJson::FDumpPackageToJsonModule::RemotePackageToJson(FString PackageName)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420807)

<a id="sym-1420816"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::LocalPackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 41 · prototype

```
FString UE::DumpPackageToJson::FDumpPackageToJsonModule::LocalPackageToJson(FString PackageName)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420808)

<a id="sym-1420817"></a>

## UE::DumpPackageToJson::FDumpPackageToJsonModule::UPackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Private/DumpPackageToJsonModule.h, строка 54 · prototype

```
FString UE::DumpPackageToJson::FDumpPackageToJsonModule::UPackageToJson(UPackage * Package)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420809)

<a id="sym-1420818"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::AddRemap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 10 · function

```
void UE::DumpPackageToJson::FPackageNameRemapping::AddRemap(FString TempName,FString OriginalName)
```

AST · строки 10–20

```
12 Объявляет — const FPackageId TempPackageId = PackageIdFromString(TempName);
13 Объявляет — const FPackageId OriginalPackageId = PackageIdFromString(OriginalName);
15 Вызывает TempNameToOriginal.Add(TempName, OriginalName)
16 Вызывает OriginalNameToTemp.Add(OriginalName, TempName)
18 Вызывает TempPackageIdToOriginal.Add(TempPackageId, OriginalPackageId)
19 Вызывает OriginalPackageIdToName.Add(OriginalPackageId, TempPackageId)
```

<a id="sym-1420819"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::ClearRemaps

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 22 · function

```
void UE::DumpPackageToJson::FPackageNameRemapping::ClearRemaps()
```

AST · строки 22–28

```
24 Вызывает TempNameToOriginal.Empty()
25 Вызывает OriginalNameToTemp.Empty()
26 Вызывает TempPackageIdToOriginal.Empty()
27 Вызывает OriginalPackageIdToName.Empty()
```

<a id="sym-1420820"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Map

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 30 · function

```
FString UE::DumpPackageToJson::FPackageNameRemapping::Map(FString TempName) const
```

AST · строки 30–34

```
32 Объявляет — const FString OriginalName = TempNameToOriginal.FindRef(TempName, TEXT("%InvalidPackage%"));
33 Возвращает OriginalName
```

<a id="sym-1420821"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Map

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 36 · function

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::Map(FPackageId TempPackageId) const
```

AST · строки 36–40

```
38 Объявляет — const FPackageId OriginalPackageId = TempPackageIdToOriginal.FindRef(TempPackageId, FPackageId::FromValue(0));
39 Возвращает OriginalPackageId
```

<a id="sym-1420822"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Map

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 42 · function

```
FIoChunkId UE::DumpPackageToJson::FPackageNameRemapping::Map(FIoChunkId TempChunkId) const
```

AST · строки 42–50

```
44 Объявляет — const FPackageId TempPackageId = PackageIdFromChunkId(TempChunkId);
45 Объявляет — const FPackageId OriginalPackageId = Map(TempPackageId);
46 Объявляет — const FIoChunkId OriginalChunkId = ReplaceChunkIdsPackageId(TempChunkId, OriginalPackageId);
49 Возвращает OriginalChunkId
```

<a id="sym-1420823"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Remap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 52 · function

```
FString UE::DumpPackageToJson::FPackageNameRemapping::Remap(FString OriginalName) const
```

AST · строки 52–56

```
54 Объявляет — const FString TempName = OriginalNameToTemp.FindRef(OriginalName, TEXT("%InvalidPackage%"));
55 Возвращает TempName
```

<a id="sym-1420824"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Remap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 58 · function

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::Remap(FPackageId OriginalPackageId) const
```

AST · строки 58–62

```
60 Объявляет — const FPackageId TempPackageId = OriginalPackageIdToName.FindRef(OriginalPackageId, FPackageId::FromValue(0));
61 Возвращает TempPackageId
```

<a id="sym-1420825"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Remap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 64 · function

```
FIoChunkId UE::DumpPackageToJson::FPackageNameRemapping::Remap(FIoChunkId OriginalChunkId) const
```

AST · строки 64–72

```
66 Объявляет — const FPackageId OriginalPackageId = PackageIdFromChunkId(OriginalChunkId);
67 Объявляет — const FPackageId TempPackageId = Remap(OriginalPackageId);
68 Объявляет — const FIoChunkId TempChunkId = ReplaceChunkIdsPackageId(OriginalChunkId, TempPackageId);
71 Возвращает TempChunkId
```

<a id="sym-1420826"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromString

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 74 · function

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromString(FString String)
```

AST · строки 74–80

```
77 Вызывает String.ToLowerInline()
78 Объявляет — const uint64 Value = CityHash64(reinterpret_cast<const char*>(String.GetCharArray().GetData()), String.NumBytesWithoutNull());
79 Возвращает FPackageId::FromValue(Value)
```

<a id="sym-1420827"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromChunkId

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 82 · function

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromChunkId(FIoChunkId ChunkId)
```

AST · строки 82–87

```
84 Объявляет — uint64 Result = 0;
85 Вызывает FMemory::Memcpy(&Result, ChunkId.GetData(), sizeof(uint64))
86 Возвращает FPackageId::FromValue(Result)
```

<a id="sym-1420828"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::ReplaceChunkIdsPackageId

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.cpp, строка 89 · function

```
FIoChunkId UE::DumpPackageToJson::FPackageNameRemapping::ReplaceChunkIdsPackageId(FIoChunkId ChunkId,FPackageId NewPackageId)
```

AST · строки 89–95

```
91 Объявляет — const uint64 Value = NewPackageId.Value();
93 Вызывает FMemory::Memcpy(const_cast<uint8*>(ChunkId.GetData()), &Value, sizeof(uint64))
94 Возвращает ChunkId
```

<a id="sym-1420829"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::AddRemap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 20 · prototype

```
void UE::DumpPackageToJson::FPackageNameRemapping::AddRemap(FString TempName,FString OriginalName)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420818)

<a id="sym-1420830"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::ClearRemaps

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 21 · prototype

```
void UE::DumpPackageToJson::FPackageNameRemapping::ClearRemaps()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420819)

<a id="sym-1420831"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Map

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 24 · prototype

```
FString UE::DumpPackageToJson::FPackageNameRemapping::Map(FString TempName) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420820)

Комментарий исходника

```
Temp -> Original
```

<a id="sym-1420832"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Map

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 25 · prototype

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::Map(FPackageId TempPackageId) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420821)

<a id="sym-1420833"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Map

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 26 · prototype

```
FIoChunkId UE::DumpPackageToJson::FPackageNameRemapping::Map(FIoChunkId TempChunkId) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420822)

<a id="sym-1420834"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Remap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 29 · prototype

```
FString UE::DumpPackageToJson::FPackageNameRemapping::Remap(FString OriginalName) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420823)

Комментарий исходника

```
Original -> Temp
```

<a id="sym-1420835"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Remap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 30 · prototype

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::Remap(FPackageId OriginalPackageId) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420824)

<a id="sym-1420836"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::Remap

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 31 · prototype

```
FIoChunkId UE::DumpPackageToJson::FPackageNameRemapping::Remap(FIoChunkId OriginalChunkId) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420825)

<a id="sym-1420837"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromString

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 39 · prototype

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromString(FString String)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420826)

<a id="sym-1420838"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromChunkId

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 40 · prototype

```
FPackageId UE::DumpPackageToJson::FPackageNameRemapping::PackageIdFromChunkId(FIoChunkId ChunkId)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420827)

<a id="sym-1420839"></a>

## UE::DumpPackageToJson::FPackageNameRemapping::ReplaceChunkIdsPackageId

Source/Runtime/Experimental/DumpPackageToJson/Private/PackageNameRemapping.h, строка 41 · prototype

```
FIoChunkId UE::DumpPackageToJson::FPackageNameRemapping::ReplaceChunkIdsPackageId(FIoChunkId ChunkId,FPackageId NewPackageId)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420828)

<a id="sym-1420840"></a>

## UE::DumpPackageToJson::IDumpPackageToJsonModule::Connect

Source/Runtime/Experimental/DumpPackageToJson/Public/IDumpPackageToJsonModule.h, строка 14 · prototype

```
bool UE::DumpPackageToJson::IDumpPackageToJsonModule::Connect(FString Host,uint16 Port,FString Project,FString Platform)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420841"></a>

## UE::DumpPackageToJson::IDumpPackageToJsonModule::Disconnect

Source/Runtime/Experimental/DumpPackageToJson/Public/IDumpPackageToJsonModule.h, строка 15 · prototype

```
void UE::DumpPackageToJson::IDumpPackageToJsonModule::Disconnect()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420842"></a>

## UE::DumpPackageToJson::IDumpPackageToJsonModule::IsConnected

Source/Runtime/Experimental/DumpPackageToJson/Public/IDumpPackageToJsonModule.h, строка 16 · prototype

```
bool UE::DumpPackageToJson::IDumpPackageToJsonModule::IsConnected()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420843"></a>

## UE::DumpPackageToJson::IDumpPackageToJsonModule::RemotePackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Public/IDumpPackageToJsonModule.h, строка 17 · prototype

```
FString UE::DumpPackageToJson::IDumpPackageToJsonModule::RemotePackageToJson(FString PackageName)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420844"></a>

## UE::DumpPackageToJson::IDumpPackageToJsonModule::LocalPackageToJson

Source/Runtime/Experimental/DumpPackageToJson/Public/IDumpPackageToJsonModule.h, строка 18 · prototype

```
FString UE::DumpPackageToJson::IDumpPackageToJsonModule::LocalPackageToJson(FString PackageName)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1420845"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemActor.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(AFA_Log,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1420846"></a>

## AFieldSystemActor::AFieldSystemActor

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemActor.cpp, строка 12 · function

```
AFieldSystemActor::AFieldSystemActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает UE_LOGF(AFA_Log, Log, "AFieldSystemActor::AFieldSystemActor()")
17 Записывает в FieldSystemComponent значение CreateDefaultSubobject<UFieldSystemComponent>(TEXT("FieldSystemComponent"))
18 Записывает в RootComponent значение FieldSystemComponent
```

<a id="sym-1420847"></a>

## AFieldSystemActor::OnConstruction

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemActor.cpp, строка 21 · function

```
void AFieldSystemActor::OnConstruction(const FTransform & Transform)
```

AST · строки 21–58

```
23 Если (UFieldSystemComponent* Component = FieldSystemComponent)
25   Если (UFieldSystem* Asset = FieldSystemComponent->FieldSystem)
27     Объявляет — const TArray< FFieldSystemCommand >& ConstructionFields = Component->GetConstructionFields();
28     Если (Asset->Commands.Num() != ConstructionFields.Num())
30       Если (!ConstructionFields.Num())
32         Вызывает Asset->Modify()
33         Вызывает Asset->Commands.Reset()
35       Иначе
37         Вызывает Asset->Modify()
38         Записывает в Asset->Commands значение ConstructionFields
41     Иначе
43       Объявляет — bool bEqual = true;
44       Цикл — for (int i = 0; i < Asset->Commands.Num() && bEqual; i++)
46         Обновляет bEqual операцией &= с Asset->Commands[i] == ConstructionFields[i]
48       Если (!bEqual)
50         Вызывает Asset->Modify()
51         Записывает в Asset->Commands значение ConstructionFields
55   Записывает в Component->ConstructionCommands значение Component->BufferCommands
56   Вызывает Component->BufferCommands.ResetFieldCommands()
```

<a id="sym-1420848"></a>

## UFieldSystem::Serialize

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemAsset.cpp, строка 9 · function

```
void UFieldSystem::Serialize(FArchive & Ar)
```

AST · строки 9–28

```
11 Вызывает Super::Serialize(Ar)
12 Вызывает Ar.UsingCustomVersion(FDestructionObjectVersion::GUID)
13 Если (Ar.CustomVer(FDestructionObjectVersion::GUID) >= FDestructionObjectVersion::FieldsAdded)
15   Объявляет — int32 NumCommands = Commands.Num();
16   Операция — Ar << NumCommands
18   Если (Ar.IsLoading())
20     Вызывает Commands.Init(FFieldSystemCommand(), NumCommands)
23   Цикл — for (int i=0;i<NumCommands;i++)
25     Вызывает Commands[i].Serialize(Ar)
```

<a id="sym-1420849"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(FSC_Log,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1420850"></a>

## UFieldSystemComponent::UFieldSystemComponent

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 22 · function

```
UFieldSystemComponent::UFieldSystemComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–40

```
23 Инициализирует — : Super(ObjectInitializer) , FieldSystem(nullptr) , bIsWorldField(false) , bIsChaosField(true) , SupportedSolvers() , bEnableInEditorWorlds(false) , bEnableInPreviewWorlds(false) , ChaosModule(nullptr) , bHasPhysicsState(false) , SetupConstructionFields() , ChaosPersistentFields() , WorldGPUPersistentFields() , WorldCPUPersistentFields()
37 Вызывает UE_LOGF(FSC_Log, Log, "FieldSystemComponent[%p]::UFieldSystemComponent()",this)
39 Вызывает SetGenerateOverlapEvents(false)
```

<a id="sym-1420851"></a>

## UFieldSystemComponent::CreateSceneProxy

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 42 · function

```
FPrimitiveSceneProxy * UFieldSystemComponent::CreateSceneProxy()
```

AST · строки 42–47

```
44 Вызывает UE_LOGF(FSC_Log, Log, "FieldSystemComponent[%p]::CreateSceneProxy()", this)
46 Возвращает new FFieldSystemSceneProxy(this)
```

<a id="sym-1420852"></a>

## UFieldSystemComponent::GetPhysicsScenes

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 49 · function

```
TSet<FPhysScene_Chaos * > UFieldSystemComponent::GetPhysicsScenes() const
```

AST · строки 49–74

```
51 Объявляет — TSet<FPhysScene_Chaos*> Scenes;
52 Если (SupportedSolvers.Num())
54   Перебор — for (const TSoftObjectPtr<AChaosSolverActor>& Actor : SupportedSolvers)
56     Если (!Actor.IsValid())
57       Переходит к следующей итерации — continue;
58     Вызывает Scenes.Add(Actor->GetPhysicsScene().Get())
61 Иначе
63   Если (ensure(GetOwner()) && ensure(GetOwner()->GetWorld()))
65     Вызывает Scenes.Add(GetOwner()->GetWorld()->GetPhysicsScene())
67   Иначе
69     Вызывает check(GWorld)
70     Вызывает Scenes.Add(GWorld->GetPhysicsScene())
73 Возвращает Scenes
```

<a id="sym-1420853"></a>

## UFieldSystemComponent::GetPhysicsSolvers

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 76 · function

```
TArray<Chaos::FPhysicsSolverBase * > UFieldSystemComponent::GetPhysicsSolvers() const
```

AST · строки 76–115

```
78 Объявляет — TArray<Chaos::FPhysicsSolverBase*> PhysicsSolvers;
81 Объявляет — TArray<Chaos::FPhysicsSolverBase*> FilterSolvers;
82 Если (SupportedSolvers.Num() > 0)
84   Перебор — for (const TSoftObjectPtr<AChaosSolverActor>& SolverActorPtr : SupportedSolvers)
86     Если (AChaosSolverActor* CurrActor = SolverActorPtr.Get())
88       Вызывает FilterSolvers.Add(CurrActor->GetSolver())
93 Объявляет — TArray<Chaos::FPhysicsSolverBase*> WorldSolvers;
96 Объявляет — UWorld* World = GetWorld();
97 Объявляет — FPhysScene* PhysScene = World ? World->GetPhysicsScene() : nullptr;
98 Если (PhysScene)
100   Вызывает WorldSolvers.Add(PhysScene->GetSolver())
101   Вызывает ChaosModule->GetSolversMutable(World, WorldSolvers)
105 Объявляет — const int32 NumFilterSolvers = FilterSolvers.Num();
107 Перебор — for (Chaos::FPhysicsSolverBase* Solver : WorldSolvers)
109   Если (NumFilterSolvers == 0 || FilterSolvers.Contains(Solver))
111     Вызывает PhysicsSolvers.Add(Solver)
114 Возвращает PhysicsSolvers
```

<a id="sym-1420854"></a>

## UFieldSystemComponent::OnCreatePhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 117 · function

```
void UFieldSystemComponent::OnCreatePhysicsState()
```

AST · строки 117–137

```
119 Вызывает UActorComponent::OnCreatePhysicsState()
121 Если (UWorld* World = GetWorld())
123   Объявляет — const bool bValidWorld = World->IsGameWorld() || (bEnableInEditorWorlds && World->IsEditorWorld()) || (bEnableInPreviewWorlds && World->IsPreviewWorld());
128   Если (bValidWorld)
131     Записывает в ChaosModule значение FChaosSolversModule::GetModule()
132     Вызывает check(ChaosModule)
134     Записывает в bHasPhysicsState значение true
```

<a id="sym-1420855"></a>

## UFieldSystemComponent::OnDestroyPhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 139 · function

```
void UFieldSystemComponent::OnDestroyPhysicsState()
```

AST · строки 139–146

```
141 Вызывает UActorComponent::OnDestroyPhysicsState()
142 Вызывает ClearFieldCommands()
144 Записывает в ChaosModule значение nullptr
145 Записывает в bHasPhysicsState значение false
```

<a id="sym-1420856"></a>

## UFieldSystemComponent::ShouldCreatePhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 148 · function

```
bool UFieldSystemComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–151

```
150 Возвращает true
```

<a id="sym-1420857"></a>

## UFieldSystemComponent::HasValidPhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 153 · function

```
bool UFieldSystemComponent::HasValidPhysicsState() const
```

AST · строки 153–156

```
155 Возвращает bHasPhysicsState
```

<a id="sym-1420858"></a>

## UFieldSystemComponent::DispatchFieldCommand

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 158 · function

```
void UFieldSystemComponent::DispatchFieldCommand(const FFieldSystemCommand & InCommand,const bool IsTransient)
```

AST · строки 158–232

```
160 Объявляет — using namespace Chaos;
161 Если (HasValidPhysicsState() && InCommand.RootNode)
163   Объявляет — const FName Name = GetOwner() ? *GetOwner()->GetName() : TEXT("");
166   Если (bIsChaosField)
168     Вызывает checkSlow(ChaosModule)
170     Объявляет — TArray<FPhysicsSolverBase*> PhysicsSolvers = GetPhysicsSolvers();
172     Перебор — for (FPhysicsSolverBase* Solver : PhysicsSolvers)
174       Объявляет — TArray<FFieldSystemCommand>& LocalFields = ChaosPersistentFields;
175       Вызывает Solver->CastHelper([&InCommand,IsTransient,&LocalFields,Name](auto& Concrete) { FFieldSystemCommand LocalCommand = InCommand; LocalCommand.InitFieldNodes(Concrete.GetSolverTime(), Name); if(!IsTransient) LocalFields.Add(LocalCommand); Concrete.EnqueueCommandImmediate([ConcreteSolver = &Concrete, NewCommand = LocalCommand, LocalTransient = IsTransient]() { if (!LocalTransient) { ConcreteSolver->GetPerSolverField().AddPersistentCommand(NewCommand); } else { ConcreteSolver->GetPerSolverField().AddTransientCommand(NewCommand); } }); })
197   Если (bIsWorldField || bIsChaosField)
199     Объявляет — UWorld* World = GetWorld();
200     Если (World && World->PhysicsField)
202       Объявляет — FFieldSystemCommand LocalCommand = InCommand;
203       Вызывает LocalCommand.InitFieldNodes(World->GetTimeSeconds(), Name)
205       Если (!IsTransient)
207         Если (bIsWorldField)
209           Вызывает WorldGPUPersistentFields.Add(LocalCommand)
210           Вызывает World->PhysicsField->AddPersistentCommand(LocalCommand, true)
212         Если (bIsChaosField)
214           Вызывает WorldCPUPersistentFields.Add(LocalCommand)
215           Вызывает World->PhysicsField->AddPersistentCommand(LocalCommand, false)
218       Иначе
220         Если (bIsWorldField)
222           Вызывает World->PhysicsField->AddTransientCommand(LocalCommand, true)
224         Если (bIsChaosField)
226           Вызывает World->PhysicsField->AddTransientCommand(LocalCommand, false)
```

<a id="sym-1420859"></a>

## UFieldSystemComponent::DispatchFieldCommand::__anon97eb6ac50102

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 176 · function

```
UFieldSystemComponent::DispatchFieldCommand::__anon97eb6ac50102(auto& Concrete)
```

Лямбда AST · строки 176–193

```
175 Захват лямбды — [&InCommand,IsTransient,&LocalFields,Name]
177 Объявляет — FFieldSystemCommand LocalCommand = InCommand;
178 Вызывает LocalCommand.InitFieldNodes(Concrete.GetSolverTime(), Name)
180 Если (!IsTransient)
180   Вызывает LocalFields.Add(LocalCommand)
182 Вызывает Concrete.EnqueueCommandImmediate([ConcreteSolver = &Concrete, NewCommand = LocalCommand, LocalTransient = IsTransient]() { if (!LocalTransient) { ConcreteSolver->GetPerSolverField().AddPersistentCommand(NewCommand); } else { ConcreteSolver->GetPerSolverField().AddTransientCommand(NewCommand); } })
```

<a id="sym-1420860"></a>

## UFieldSystemComponent::DispatchFieldCommand::__anon97eb6ac50102::__anon97eb6ac50202

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 183 · function

```
UFieldSystemComponent::DispatchFieldCommand::__anon97eb6ac50102::__anon97eb6ac50202()
```

Лямбда AST · строки 183–192

```
182 Захват лямбды — [ConcreteSolver = &Concrete, NewCommand = LocalCommand, LocalTransient = IsTransient]
184 Если (!LocalTransient)
186   Вызывает ConcreteSolver->GetPerSolverField().AddPersistentCommand(NewCommand)
188 Иначе
190   Вызывает ConcreteSolver->GetPerSolverField().AddTransientCommand(NewCommand)
```

<a id="sym-1420861"></a>

## UFieldSystemComponent::ClearFieldCommands

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 234 · function

```
void UFieldSystemComponent::ClearFieldCommands()
```

AST · строки 234–286

```
236 Объявляет — using namespace Chaos;
237 Если (HasValidPhysicsState())
240   Если (bIsChaosField)
242     Вызывает checkSlow(ChaosModule)
244     Объявляет — TArray<FPhysicsSolverBase*> PhysicsSolvers = GetPhysicsSolvers();
246     Перебор — for (FPhysicsSolverBase* Solver : PhysicsSolvers)
248       Перебор — for (auto& FieldCommand : ChaosPersistentFields)
250         Вызывает Solver->CastHelper([&FieldCommand](auto& Concrete) { Concrete.EnqueueCommandImmediate([ConcreteSolver = &Concrete, NewCommand = FieldCommand]() { ConcreteSolver->GetPerSolverField().RemovePersistentCommand(NewCommand); }); })
260   Вызывает ChaosPersistentFields.Reset()
262   Если (bIsWorldField || bIsChaosField)
264     Объявляет — UWorld* World = GetWorld();
265     Если (World && World->PhysicsField)
267       Если (bIsWorldField)
269         Перебор — for (auto& FieldCommand : WorldGPUPersistentFields)
271           Вызывает World->PhysicsField->RemovePersistentCommand(FieldCommand, true)
274       Если (bIsChaosField)
276         Перебор — for (auto& FieldCommand : WorldCPUPersistentFields)
278           Вызывает World->PhysicsField->RemovePersistentCommand(FieldCommand, false)
283   Вызывает WorldGPUPersistentFields.Reset()
284   Вызывает WorldCPUPersistentFields.Reset()
```

<a id="sym-1420862"></a>

## UFieldSystemComponent::ClearFieldCommands::__anon97eb6ac50302

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 251 · function

```
UFieldSystemComponent::ClearFieldCommands::__anon97eb6ac50302(auto& Concrete)
```

Лямбда AST · строки 251–256

```
250 Захват лямбды — [&FieldCommand]
252 Вызывает Concrete.EnqueueCommandImmediate([ConcreteSolver = &Concrete, NewCommand = FieldCommand]() { ConcreteSolver->GetPerSolverField().RemovePersistentCommand(NewCommand); })
```

<a id="sym-1420863"></a>

## UFieldSystemComponent::ClearFieldCommands::__anon97eb6ac50302::__anon97eb6ac50402

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 253 · function

```
UFieldSystemComponent::ClearFieldCommands::__anon97eb6ac50302::__anon97eb6ac50402()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [ConcreteSolver = &Concrete, NewCommand = FieldCommand]
254 Вызывает ConcreteSolver->GetPerSolverField().RemovePersistentCommand(NewCommand)
```

<a id="sym-1420864"></a>

## UFieldSystemComponent::BuildFieldCommand

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 289 · function

```
void UFieldSystemComponent::BuildFieldCommand(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field,const bool IsTransient)
```

AST · строки 289–296

```
291 Если (Enabled && Field && HasValidPhysicsState())
293   Объявляет — FFieldSystemCommand Command = FFieldObjectCommands::CreateFieldCommand(Target, Field, MetaData);
294   Вызывает DispatchFieldCommand(Command, IsTransient)
```

<a id="sym-1420865"></a>

## UFieldSystemComponent::AddFieldCommand

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 298 · function

```
void UFieldSystemComponent::AddFieldCommand(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

AST · строки 298–324

```
300 Если (Enabled && Field)
302   Если (FieldSystem)
304     Объявляет — FFieldSystemCommand Command = FFieldObjectCommands::CreateFieldCommand(Target, Field, MetaData);
305     Если (Command.RootNode)
307       Вызывает SetupConstructionFields.Add(Command)
309       Объявляет — UWorld* World = GetWorld();
310       Если (World && World->PhysicsField)
312         Объявляет — const FName Name = GetOwner() ? *GetOwner()->GetName() : TEXT("");
314         Объявляет — FFieldSystemCommand LocalCommand = Command;
315         Вызывает LocalCommand.InitFieldNodes(World->GetTimeSeconds(), Name)
317         Вызывает World->PhysicsField->AddConstructionCommand(LocalCommand)
322   Вызывает BufferCommands.AddFieldCommand(GetFieldPhysicsName(Target), Field, MetaData)
```

<a id="sym-1420866"></a>

## UFieldSystemComponent::ApplyStayDynamicField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 326 · function

```
void UFieldSystemComponent::ApplyStayDynamicField(bool Enabled,FVector Position,float Radius)
```

AST · строки 326–336

```
328 Если (Enabled && HasValidPhysicsState())
330   Объявляет — FFieldSystemCommand FieldCommand = FFieldObjectCommands::CreateFieldCommand(EFieldPhysicsType::Field_DynamicState, new FRadialIntMask(Radius, Position, (int32)Chaos::EObjectStateType::Dynamic, (int32)Chaos::EObjectStateType::Kinematic, ESetMaskConditionType::Field_Set_IFF_NOT_Interior));
334   Вызывает DispatchFieldCommand(FieldCommand, true)
```

<a id="sym-1420867"></a>

## UFieldSystemComponent::ApplyLinearForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 338 · function

```
void UFieldSystemComponent::ApplyLinearForce(bool Enabled,FVector Direction,float Magnitude)
```

AST · строки 338–346

```
340 Если (Enabled && HasValidPhysicsState())
342   Объявляет — FFieldSystemCommand FieldCommand = FFieldObjectCommands::CreateFieldCommand(EFieldPhysicsType::Field_LinearForce, new FUniformVector(Magnitude, Direction));
344   Вызывает DispatchFieldCommand(FieldCommand, true)
```

<a id="sym-1420868"></a>

## UFieldSystemComponent::ApplyRadialForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 348 · function

```
void UFieldSystemComponent::ApplyRadialForce(bool Enabled,FVector Position,float Magnitude)
```

AST · строки 348–356

```
350 Если (Enabled && HasValidPhysicsState())
352   Объявляет — FFieldSystemCommand FieldCommand = FFieldObjectCommands::CreateFieldCommand(EFieldPhysicsType::Field_LinearForce, new FRadialVector(Magnitude, Position));
354   Вызывает DispatchFieldCommand(FieldCommand, true)
```

<a id="sym-1420869"></a>

## UFieldSystemComponent::ApplyRadialVectorFalloffForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 358 · function

```
void UFieldSystemComponent::ApplyRadialVectorFalloffForce(bool Enabled,FVector Position,float Radius,float Magnitude)
```

AST · строки 358–369

```
360 Если (Enabled && HasValidPhysicsState())
362   Объявляет — FRadialFalloff * FalloffField = new FRadialFalloff(Magnitude,0.f, 1.f, 0.f, Radius, Position);
363   Объявляет — FRadialVector* VectorField = new FRadialVector(1.f, Position);
365   Объявляет — FFieldSystemCommand FieldCommand = FFieldObjectCommands::CreateFieldCommand(EFieldPhysicsType::Field_LinearForce, new FSumVector(1.0, FalloffField, VectorField, nullptr, Field_Multiply));
367   Вызывает DispatchFieldCommand(FieldCommand, true)
```

<a id="sym-1420870"></a>

## UFieldSystemComponent::ApplyUniformVectorFalloffForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 371 · function

```
void UFieldSystemComponent::ApplyUniformVectorFalloffForce(bool Enabled,FVector Position,FVector Direction,float Radius,float Magnitude)
```

AST · строки 371–382

```
373 Если (Enabled && HasValidPhysicsState())
375   Объявляет — FRadialFalloff * FalloffField = new FRadialFalloff(Magnitude, 0.f, 1.f, 0.f, Radius, Position);
376   Объявляет — FUniformVector* VectorField = new FUniformVector(1.f, Direction);
378   Объявляет — FFieldSystemCommand FieldCommand = FFieldObjectCommands::CreateFieldCommand(EFieldPhysicsType::Field_LinearForce, new FSumVector(1.0, FalloffField, VectorField, nullptr, Field_Multiply));
380   Вызывает DispatchFieldCommand(FieldCommand, true)
```

<a id="sym-1420871"></a>

## UFieldSystemComponent::ApplyStrainField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 384 · function

```
void UFieldSystemComponent::ApplyStrainField(bool Enabled,FVector Position,float Radius,float Magnitude,int32 Iterations)
```

AST · строки 384–392

```
386 Если (Enabled && HasValidPhysicsState())
388   Объявляет — FFieldSystemCommand FieldCommand = FFieldObjectCommands::CreateFieldCommand(EFieldPhysicsType::Field_ExternalClusterStrain, new FRadialFalloff(Magnitude, 0.f, 1.f, 0.f, Radius, Position));
390   Вызывает DispatchFieldCommand(FieldCommand, true)
```

<a id="sym-1420872"></a>

## UFieldSystemComponent::ApplyPhysicsField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 394 · function

```
void UFieldSystemComponent::ApplyPhysicsField(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

Передаёт управление BuildFieldCommand с аргументами Enabled, Target, MetaData, Field, true. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает BuildFieldCommand(Enabled, Target, MetaData, Field, true)
```

<a id="sym-1420873"></a>

## UFieldSystemComponent::AddPersistentField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 399 · function

```
void UFieldSystemComponent::AddPersistentField(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

Передаёт управление BuildFieldCommand с аргументами Enabled, Target, MetaData, Field, false. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает BuildFieldCommand(Enabled, Target, MetaData, Field, false)
```

<a id="sym-1420874"></a>

## UFieldSystemComponent::RemovePersistentFields

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 404 · function

```
void UFieldSystemComponent::RemovePersistentFields()
```

Передаёт управление ClearFieldCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает ClearFieldCommands()
```

<a id="sym-1420875"></a>

## UFieldSystemComponent::ResetFieldSystem

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemComponent.cpp, строка 409 · function

```
void UFieldSystemComponent::ResetFieldSystem()
```

AST · строки 409–417

```
411 Если (FieldSystem)
413   Вызывает SetupConstructionFields.Reset()
415 Вызывает ConstructionCommands.ResetFieldCommands()
416 Вызывает BufferCommands.ResetFieldCommands()
```

<a id="sym-1420876"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemEngine.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,FieldSystemEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1420877"></a>

## UFieldSystemMetaDataProcessingResolution::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 10 · function

```
FFieldSystemMetaData * UFieldSystemMetaDataProcessingResolution::NewMetaData() const
```

AST · строки 10–13

```
12 Возвращает new FFieldSystemMetaDataProcessingResolution(ResolutionType)
```

<a id="sym-1420878"></a>

## UFieldSystemMetaDataProcessingResolution::SetMetaDataaProcessingResolutionType

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 15 · function

```
UFieldSystemMetaDataProcessingResolution * UFieldSystemMetaDataProcessingResolution::SetMetaDataaProcessingResolutionType(EFieldResolutionType ResolutionTypeIn)
```

AST · строки 15–20

```
18 Записывает в this->ResolutionType значение ResolutionTypeIn
19 Возвращает this
```

<a id="sym-1420879"></a>

## UFieldSystemMetaDataFilter::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 24 · function

```
FFieldSystemMetaData * UFieldSystemMetaDataFilter::NewMetaData() const
```

AST · строки 24–27

```
26 Возвращает new FFieldSystemMetaDataFilter(FilterType, ObjectType, PositionType)
```

<a id="sym-1420880"></a>

## UFieldSystemMetaDataFilter::SetMetaDataFilterType

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 29 · function

```
UFieldSystemMetaDataFilter * UFieldSystemMetaDataFilter::SetMetaDataFilterType(EFieldFilterType FilterTypeIn,EFieldObjectType ObjectTypeIn,EFieldPositionType PositionTypeIn)
```

AST · строки 29–35

```
31 Записывает в this->FilterType значение FilterTypeIn
32 Записывает в this->ObjectType значение ObjectTypeIn
33 Записывает в this->PositionType значение PositionTypeIn
34 Возвращает this
```

<a id="sym-1420881"></a>

## UFieldSystemMetaDataIteration::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 39 · function

```
FFieldSystemMetaData * UFieldSystemMetaDataIteration::NewMetaData() const
```

AST · строки 39–42

```
41 Возвращает new FFieldSystemMetaDataIteration(Iterations)
```

<a id="sym-1420882"></a>

## UFieldSystemMetaDataIteration::SetMetaDataIteration

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 44 · function

```
UFieldSystemMetaDataIteration * UFieldSystemMetaDataIteration::SetMetaDataIteration(int IterationsIn)
```

AST · строки 44–48

```
46 Записывает в this->Iterations значение IterationsIn
47 Возвращает this
```

<a id="sym-1420883"></a>

## UUniformInteger::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 53 · function

```
FFieldNodeBase * UUniformInteger::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 53–61

```
55 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
57   Вызывает Nodes.Add(this)
58   Возвращает new FUniformInteger(Magnitude)
60 Возвращает nullptr
```

<a id="sym-1420884"></a>

## UUniformInteger::SetUniformInteger

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 63 · function

```
UUniformInteger * UUniformInteger::SetUniformInteger(int32 InMagnitude)
```

AST · строки 63–67

```
65 Записывает в this->Magnitude значение InMagnitude
66 Возвращает this
```

<a id="sym-1420885"></a>

## URadialIntMask::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 71 · function

```
FFieldNodeBase * URadialIntMask::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 71–79

```
73 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
75   Вызывает Nodes.Add(this)
76   Возвращает new FRadialIntMask(Radius, Position, InteriorValue, ExteriorValue, SetMaskCondition)
78 Возвращает nullptr
```

<a id="sym-1420886"></a>

## URadialIntMask::SetRadialIntMask

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 82 · function

```
URadialIntMask * URadialIntMask::SetRadialIntMask(float InRadius,FVector InPosition,int32 InInteriorValue,int32 InExteriorValue,ESetMaskConditionType InSetMaskCondition)
```

AST · строки 82–90

```
84 Записывает в this->Radius значение InRadius
85 Записывает в this->Position значение InPosition
86 Записывает в this->InteriorValue значение InInteriorValue
87 Записывает в this->ExteriorValue значение InExteriorValue
88 Записывает в this->SetMaskCondition значение InSetMaskCondition
89 Возвращает this
```

<a id="sym-1420887"></a>

## UUniformScalar::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 94 · function

```
FFieldNodeBase * UUniformScalar::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 94–102

```
96 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
98   Вызывает Nodes.Add(this)
99   Возвращает new FUniformScalar(Magnitude)
101 Возвращает nullptr
```

<a id="sym-1420888"></a>

## UUniformScalar::SetUniformScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 104 · function

```
UUniformScalar * UUniformScalar::SetUniformScalar(float InMagnitude)
```

AST · строки 104–108

```
106 Записывает в this->Magnitude значение InMagnitude
107 Возвращает this
```

<a id="sym-1420889"></a>

## UWaveScalar::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 112 · function

```
FFieldNodeBase * UWaveScalar::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 112–120

```
114 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
116   Вызывает Nodes.Add(this)
117   Возвращает new FWaveScalar(Magnitude,Position,Wavelength,Period,Function,Falloff)
119 Возвращает nullptr
```

<a id="sym-1420890"></a>

## UWaveScalar::SetWaveScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 122 · function

```
UWaveScalar * UWaveScalar::SetWaveScalar(float InMagnitude,FVector InPosition,float InWavelength,float InPeriod,float Time,EWaveFunctionType InFunction,EFieldFalloffType InFalloff)
```

AST · строки 122–131

```
124 Записывает в this->Magnitude значение InMagnitude
125 Записывает в this->Position значение InPosition
126 Записывает в this->Wavelength значение InWavelength
127 Записывает в this->Period значение InPeriod
128 Записывает в this->Function значение InFunction
129 Записывает в this->Falloff значение InFalloff
130 Возвращает this
```

<a id="sym-1420891"></a>

## URadialFalloff::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 135 · function

```
FFieldNodeBase * URadialFalloff::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 135–143

```
137 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
139   Вызывает Nodes.Add(this)
140   Возвращает new FRadialFalloff(Magnitude, MinRange, MaxRange, Default, Radius, Position, Falloff)
142 Возвращает nullptr
```

<a id="sym-1420892"></a>

## URadialFalloff::SetRadialFalloff

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 145 · function

```
URadialFalloff * URadialFalloff::SetRadialFalloff(float InMagnitude,float InMinRange,float InMaxRange,float InDefault,float InRadius,FVector InPosition,EFieldFalloffType InFalloff)
```

AST · строки 145–155

```
147 Записывает в this->Magnitude значение InMagnitude
148 Записывает в this->MinRange значение InMinRange
149 Записывает в this->MaxRange значение InMaxRange
150 Записывает в this->Default значение InDefault
151 Записывает в this->Radius значение InRadius
152 Записывает в this->Position значение InPosition
153 Записывает в this->Falloff значение InFalloff
154 Возвращает this
```

<a id="sym-1420893"></a>

## UPlaneFalloff::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 160 · function

```
FFieldNodeBase * UPlaneFalloff::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 160–168

```
162 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
164   Вызывает Nodes.Add(this)
165   Возвращает new FPlaneFalloff(Magnitude, MinRange, MaxRange, Default, Distance, Position, Normal, Falloff)
167 Возвращает nullptr
```

<a id="sym-1420894"></a>

## UPlaneFalloff::SetPlaneFalloff

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 171 · function

```
UPlaneFalloff * UPlaneFalloff::SetPlaneFalloff(float InMagnitude,float InMinRange,float InMaxRange,float InDefault,float InDistance,FVector InPosition,FVector InNormal,EFieldFalloffType InFalloff)
```

AST · строки 171–182

```
173 Записывает в this->Magnitude значение InMagnitude
174 Записывает в this->MinRange значение InMinRange
175 Записывает в this->MaxRange значение InMaxRange
176 Записывает в this->Default значение InDefault
177 Записывает в this->Position значение InPosition
178 Записывает в this->Distance значение InDistance
179 Записывает в this->Normal значение InNormal
180 Записывает в this->Falloff значение InFalloff
181 Возвращает this
```

<a id="sym-1420895"></a>

## UBoxFalloff::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 187 · function

```
FFieldNodeBase * UBoxFalloff::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 187–195

```
189 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
191   Вызывает Nodes.Add(this)
192   Возвращает new FBoxFalloff(Magnitude, MinRange, MaxRange, Default, Transform, Falloff)
194 Возвращает nullptr
```

<a id="sym-1420896"></a>

## UBoxFalloff::SetBoxFalloff

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 198 · function

```
UBoxFalloff * UBoxFalloff::SetBoxFalloff(float InMagnitude,float InMinRange,float InMaxRange,float InDefault,FTransform InTransform,EFieldFalloffType InFalloff)
```

AST · строки 198–207

```
200 Записывает в this->Magnitude значение InMagnitude
201 Записывает в this->MinRange значение InMinRange
202 Записывает в this->MaxRange значение InMaxRange
203 Записывает в this->Default значение InDefault
204 Записывает в this->Transform значение InTransform
205 Записывает в this->Falloff значение InFalloff
206 Возвращает this
```

<a id="sym-1420897"></a>

## UNoiseField::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 211 · function

```
FFieldNodeBase * UNoiseField::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 211–219

```
213 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
215   Вызывает Nodes.Add(this)
216   Возвращает new FNoiseField(MinRange, MaxRange, Transform)
218 Возвращает nullptr
```

<a id="sym-1420898"></a>

## UNoiseField::SetNoiseField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 222 · function

```
UNoiseField * UNoiseField::SetNoiseField(float InMinRange,float InMaxRange,FTransform InTransform)
```

AST · строки 222–228

```
224 Записывает в this->MinRange значение InMinRange
225 Записывает в this->MaxRange значение InMaxRange
226 Записывает в this->Transform значение InTransform
227 Возвращает this
```

<a id="sym-1420899"></a>

## UUniformVector::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 233 · function

```
FFieldNodeBase * UUniformVector::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 233–241

```
235 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
237   Вызывает Nodes.Add(this)
238   Возвращает new FUniformVector(Magnitude, Direction)
240 Возвращает nullptr
```

<a id="sym-1420900"></a>

## UUniformVector::SetUniformVector

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 243 · function

```
UUniformVector * UUniformVector::SetUniformVector(float InMagnitude,FVector InDirection)
```

AST · строки 243–248

```
245 Записывает в this->Magnitude значение InMagnitude
246 Записывает в this->Direction значение InDirection
247 Возвращает this
```

<a id="sym-1420901"></a>

## URadialVector::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 252 · function

```
FFieldNodeBase * URadialVector::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 252–260

```
254 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
256   Вызывает Nodes.Add(this)
257   Возвращает new FRadialVector(Magnitude, Position)
259 Возвращает nullptr
```

<a id="sym-1420902"></a>

## URadialVector::SetRadialVector

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 262 · function

```
URadialVector * URadialVector::SetRadialVector(float InMagnitude,FVector InPosition)
```

AST · строки 262–267

```
264 Записывает в this->Magnitude значение InMagnitude
265 Записывает в this->Position значение InPosition
266 Возвращает this
```

<a id="sym-1420903"></a>

## URotatedRadialVector::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 271 · function

```
FFieldNodeBase * URotatedRadialVector::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 271–279

```
273 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
275   Вызывает Nodes.Add(this)
276   Возвращает new FRotatedRadialVector(Magnitude, Position, Angle, Axis)
278 Возвращает nullptr
```

<a id="sym-1420904"></a>

## URotatedRadialVector::SetRotatedRadialVector

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 281 · function

```
URotatedRadialVector * URotatedRadialVector::SetRotatedRadialVector(float InMagnitude,FVector InPosition,float InAngle,FVector InAxis)
```

AST · строки 281–288

```
283 Записывает в this->Magnitude значение InMagnitude
284 Записывает в this->Position значение InPosition
285 Записывает в this->Angle значение InAngle
286 Записывает в this->Axis значение InAxis
287 Возвращает this
```

<a id="sym-1420905"></a>

## URandomVector::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 292 · function

```
FFieldNodeBase * URandomVector::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 292–300

```
294 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
296   Вызывает Nodes.Add(this)
297   Возвращает new FRandomVector(Magnitude)
299 Возвращает nullptr
```

<a id="sym-1420906"></a>

## URandomVector::SetRandomVector

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 302 · function

```
URandomVector * URandomVector::SetRandomVector(float InMagnitude)
```

AST · строки 302–306

```
304 Записывает в this->Magnitude значение InMagnitude
305 Возвращает this
```

<a id="sym-1420907"></a>

## UOperatorField::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 310 · function

```
FFieldNodeBase * UOperatorField::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 310–403

```
312 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
314   Вызывает Nodes.Add(this)
315   Объявляет — bool bProcess = true;
316   Если (RightField)
317     Обновляет bProcess операцией &= с ensureMsgf(RightField->Type() != FFieldNodeBase::EField_Int32, TEXT("Operator fields do not support Int32 input connections (Right Input Error)."))
320   Если (LeftField)
321     Обновляет bProcess операцией &= с ensureMsgf(LeftField->Type() != FFieldNodeBase::EField_Int32, TEXT("Operator fields do not support Int32 input connections (Left Input Error)."))
325   Если (bProcess)
328     Если (RightField && LeftField)
330       Если ((RightField->Type() == FFieldNodeBase::EField_Float || RightField->Type() == FFieldNodeBase::EField_Results) && (LeftField->Type() == FFieldNodeBase::EField_Float || LeftField->Type() == FFieldNodeBase::EField_Results))
333         Возвращает new FSumScalar(Magnitude, RightField ? static_cast<FFieldNode<float>*>(RightField->NewEvaluationGraph(Nodes)) : nullptr, LeftField ? static_cast<FFieldNode<float>*>(LeftField->NewEvaluationGraph(Nodes)) : nullptr, Operation)
338       Иначе
338         Если (RightField->Type() == FFieldNodeBase::EField_Float && LeftField->Type() == FFieldNodeBase::EField_FVector)
340           Возвращает new FSumVector(Magnitude, RightField ? static_cast<FFieldNode<float>*>(RightField->NewEvaluationGraph(Nodes)) : nullptr, nullptr, LeftField ? static_cast<FFieldNode<FVector>*>(LeftField->NewEvaluationGraph(Nodes)) : nullptr, Operation)
346         Иначе
346           Если (RightField->Type() == FFieldNodeBase::EField_FVector && LeftField->Type() == FFieldNodeBase::EField_Float)
348             Возвращает new FSumVector(Magnitude, LeftField ? static_cast<FFieldNode<float>*>(LeftField->NewEvaluationGraph(Nodes)) : nullptr, RightField ? static_cast<FFieldNode<FVector>*>(RightField->NewEvaluationGraph(Nodes)) : nullptr, nullptr, Operation)
354           Иначе
354             Если ((RightField->Type() == FFieldNodeBase::EField_FVector || RightField->Type() == FFieldNodeBase::EField_Results) && (LeftField->Type() == FFieldNodeBase::EField_FVector || RightField->Type() == FFieldNodeBase::EField_Results))
357               Возвращает new FSumVector(Magnitude, nullptr, RightField ? static_cast<FFieldNode<FVector>*>(RightField->NewEvaluationGraph(Nodes)) : nullptr, LeftField ? static_cast<FFieldNode<FVector>*>(LeftField->NewEvaluationGraph(Nodes)) : nullptr, Operation)
364     Иначе
364       Если (RightField)
366         Если (RightField->Type() == FFieldNodeBase::EField_Float)
368           Возвращает new FSumScalar(Magnitude, RightField ? static_cast<FFieldNode<float>*>(RightField->NewEvaluationGraph(Nodes)) : nullptr, nullptr, Operation)
373         Иначе
373           Если (RightField->Type() == FFieldNodeBase::EField_FVector)
375             Возвращает new FSumVector(Magnitude, nullptr, RightField ? static_cast<FFieldNode<FVector>*>(RightField->NewEvaluationGraph(Nodes)) : nullptr, nullptr, Operation)
382       Иначе
382         Если (LeftField)
384           Если (LeftField->Type() == FFieldNodeBase::EField_Float)
386             Возвращает new FSumScalar(Magnitude, nullptr, LeftField ? static_cast<FFieldNode<float>*>(LeftField->NewEvaluationGraph(Nodes)) : nullptr, Operation)
391           Иначе
391             Если (LeftField->Type() == FFieldNodeBase::EField_FVector)
393               Возвращает new FSumVector(Magnitude, nullptr, nullptr, LeftField ? static_cast<FFieldNode<FVector>*>(LeftField->NewEvaluationGraph(Nodes)) : nullptr, Operation)
402 Возвращает nullptr
```

<a id="sym-1420908"></a>

## UOperatorField::SetOperatorField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 405 · function

```
UOperatorField * UOperatorField::SetOperatorField(float InMagnitude,const UFieldNodeBase * InLeftField,const UFieldNodeBase * InRightField,EFieldOperationType InOperation)
```

AST · строки 405–412

```
407 Записывает в this->Magnitude значение InMagnitude
408 Записывает в this->RightField значение InRightField
409 Записывает в this->LeftField значение InLeftField
410 Записывает в this->Operation значение InOperation
411 Возвращает this
```

<a id="sym-1420909"></a>

## UOperatorField::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 414 · function

```
FFieldNodeBase::EFieldType UOperatorField::Type() const
```

AST · строки 414–429

```
416 Если (RightField && RightField->Type() == FFieldNodeBase::EField_FVector)
417   Возвращает FFieldNodeBase::EField_FVector
419 Если (LeftField && LeftField->Type() == FFieldNodeBase::EField_FVector)
420   Возвращает FFieldNodeBase::EField_FVector
422 Если (RightField && RightField->Type() == FFieldNodeBase::EField_Float)
423   Возвращает FFieldNodeBase::EField_Float
425 Если (LeftField && LeftField->Type() == FFieldNodeBase::EField_Float)
426   Возвращает FFieldNodeBase::EField_Float
428 Возвращает FFieldNodeBase::EField_None
```

<a id="sym-1420910"></a>

## UToIntegerField::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 434 · function

```
FFieldNodeBase * UToIntegerField::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 434–445

```
436 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
438   Вызывает Nodes.Add(this)
439   Если (FloatField)
441     Возвращает new FConversionField<float, int32>(static_cast<FFieldNode<float>*>(FloatField->NewEvaluationGraph(Nodes)))
444 Возвращает nullptr
```

<a id="sym-1420911"></a>

## UToIntegerField::SetToIntegerField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 447 · function

```
UToIntegerField * UToIntegerField::SetToIntegerField(const UFieldNodeFloat * InFloatField)
```

AST · строки 447–451

```
449 Записывает в this->FloatField значение InFloatField
450 Возвращает this
```

<a id="sym-1420912"></a>

## UToFloatField::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 454 · function

```
FFieldNodeBase * UToFloatField::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 454–465

```
456 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
458   Вызывает Nodes.Add(this)
459   Если (IntField)
461     Возвращает new FConversionField<int32, float>(static_cast<FFieldNode<int32>*>(IntField->NewEvaluationGraph(Nodes)))
464 Возвращает nullptr
```

<a id="sym-1420913"></a>

## UToFloatField::SetToFloatField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 467 · function

```
UToFloatField * UToFloatField::SetToFloatField(const UFieldNodeInt * InIntField)
```

AST · строки 467–471

```
469 Записывает в this->IntField значение InIntField
470 Возвращает this
```

<a id="sym-1420914"></a>

## UCullingField::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 474 · function

```
FFieldNodeBase * UCullingField::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 474–502

```
476 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
478   Вызывает Nodes.Add(this)
479   Если (Culling && Field)
481     Если (Culling->Type() == FFieldNodeBase::EField_Float && Field->Type() == FFieldNodeBase::EField_Float)
483       Возвращает new FCullingField<float>( static_cast<FFieldNode<float>*>(Culling->NewEvaluationGraph(Nodes)), static_cast<FFieldNode<float>*>(Field->NewEvaluationGraph(Nodes)), Operation)
487     Иначе
487       Если (Culling->Type() == FFieldNodeBase::EField_Float && Field->Type() == FFieldNodeBase::EField_FVector)
489         Возвращает new FCullingField<FVector>( static_cast<FFieldNode<float>*>(Culling->NewEvaluationGraph(Nodes)), static_cast<FFieldNode<FVector>*>(Field->NewEvaluationGraph(Nodes)), Operation)
493       Иначе
493         Если (Culling->Type() == FFieldNodeBase::EField_Float && Field->Type() == FFieldNodeBase::EField_Int32)
495           Возвращает new FCullingField<int32>( static_cast<FFieldNode<float>*>(Culling->NewEvaluationGraph(Nodes)), static_cast<FFieldNode<int32>*>(Field->NewEvaluationGraph(Nodes)), Operation)
501 Возвращает nullptr
```

<a id="sym-1420915"></a>

## UCullingField::SetCullingField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 504 · function

```
UCullingField * UCullingField::SetCullingField(const UFieldNodeBase * InCulling,const UFieldNodeBase * InField,EFieldCullingOperationType InOperation)
```

AST · строки 504–510

```
506 Записывает в this->Culling значение InCulling
507 Записывает в this->Field значение InField
508 Записывает в this->Operation значение InOperation
509 Возвращает this
```

<a id="sym-1420916"></a>

## UCullingField::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 512 · function

```
FFieldNodeBase::EFieldType UCullingField::Type() const
```

AST · строки 512–515

```
514 Возвращает Field ? Field->Type() : Super::Type()
```

<a id="sym-1420917"></a>

## UReturnResultsTerminal::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 518 · function

```
FFieldNodeBase * UReturnResultsTerminal::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

AST · строки 518–549

```
520 Если (ensureMsgf(!Nodes.Contains(this), TEXT("Cycle Dependency Error : Graph nodes may not be reused in a single chain.")))
522   Вызывает Nodes.Add(this)
525   Объявляет — int32 ResultsIndex = INDEX_NONE;
526   Цикл — for (int32 i = Nodes.Num()-1; i >= 0 && ResultsIndex == INDEX_NONE; i--)
527     Если (Nodes[i]->ResultsExpector())
528       Записывает в ResultsIndex значение i
530   Если (ensureMsgf(ResultsIndex != INDEX_NONE, TEXT("ReturnResults nodes can only be used upstream from a 'results expector', for example as an input " "to a Operator Node . See documentation for details.")))
534     Если (Nodes[ResultsIndex]->Type() == FFieldNodeBase::EFieldType::EField_Int32)
536       Возвращает new FReturnResultsTerminal<int32>()
538     Иначе
538       Если (Nodes[ResultsIndex]->Type() == FFieldNodeBase::EFieldType::EField_Float)
540         Возвращает new FReturnResultsTerminal<float>()
542       Иначе
542         Если (Nodes[ResultsIndex]->Type() == FFieldNodeBase::EFieldType::EField_FVector)
544           Возвращает new FReturnResultsTerminal<FVector>()
548 Возвращает nullptr
```

<a id="sym-1420918"></a>

## UReturnResultsTerminal::SetReturnResultsTerminal

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemObjects.cpp, строка 551 · function

```
UReturnResultsTerminal * UReturnResultsTerminal::SetReturnResultsTerminal()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 551–554

```
553 Возвращает this
```

<a id="sym-1420919"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(FSSP_Log,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1420920"></a>

## FFieldSystemSceneProxy::FFieldSystemSceneProxy

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.cpp, строка 11 · function

```
FFieldSystemSceneProxy::FFieldSystemSceneProxy(UFieldSystemComponent * Component)
```

AST · строки 11–14

```
12 Инициализирует — : FPrimitiveSceneProxy(Component)
13 Пустое тело функции.
```

<a id="sym-1420921"></a>

## FFieldSystemSceneProxy::~FFieldSystemSceneProxy

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.cpp, строка 16 · function

```
FFieldSystemSceneProxy::~FFieldSystemSceneProxy()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1420922"></a>

## FFieldSystemSceneProxy::FFieldSystemSceneProxy

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.h, строка 24 · prototype

```
FFieldSystemSceneProxy::FFieldSystemSceneProxy(UFieldSystemComponent * Component)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420920)

<a id="sym-1420923"></a>

## FFieldSystemSceneProxy::~FFieldSystemSceneProxy

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.h, строка 27 · prototype

```
FFieldSystemSceneProxy::~FFieldSystemSceneProxy()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420921)

Комментарий исходника

```
virtual destructor
```

<a id="sym-1420924"></a>

## FFieldSystemSceneProxy::GetTypeHash

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.h, строка 29 · function

```
SIZE_T FFieldSystemSceneProxy::GetTypeHash() const
```

AST · строки 29–33

```
31 Объявляет — static size_t UniquePointer;
32 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1420925"></a>

## FFieldSystemSceneProxy::GetMemoryFootprint

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.h, строка 36 · function

```
uint32 FFieldSystemSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 36–36

```
36 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1420926"></a>

## FFieldSystemSceneProxy::GetAllocatedSize

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Private/Field/FieldSystemSceneProxy.h, строка 39 · function

```
SIZE_T FFieldSystemSceneProxy::GetAllocatedSize(void) const
```

AST · строки 39–39

```
39 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-1420927"></a>

## AFieldSystemActor::GetFieldSystemComponent

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemActor.h, строка 27 · function

```
UFieldSystemComponent * AFieldSystemActor::GetFieldSystemComponent() const
```

AST · строки 27–27

```
27 Возвращает FieldSystemComponent
```

<a id="sym-1420928"></a>

## AFieldSystemActor::OnConstruction

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemActor.h, строка 28 · prototype

```
void AFieldSystemActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420847)

<a id="sym-1420929"></a>

## UFieldSystem::UFieldSystem

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemAsset.h, строка 26 · function

```
UFieldSystem::UFieldSystem()
```

AST · строки 26–26

```
26 Инициализирует — : UObject()
26 Пустое тело функции.
```

<a id="sym-1420930"></a>

## UFieldSystem::~UFieldSystem

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemAsset.h, строка 27 · prototype

```
UFieldSystem::~UFieldSystem()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420931"></a>

## UFieldSystem::Reset

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemAsset.h, строка 29 · function

```
void UFieldSystem::Reset()
```

Передаёт управление Commands.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает Commands.Empty()
```

<a id="sym-1420932"></a>

## UFieldSystem::Serialize

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemAsset.h, строка 31 · prototype

```
void UFieldSystem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420848)

<a id="sym-1420933"></a>

## UFieldSystemComponent::HasAnySockets

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 44 · function

```
bool UFieldSystemComponent::HasAnySockets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1420934"></a>

## UFieldSystemComponent::CreateSceneProxy

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 48 · prototype

```
FPrimitiveSceneProxy * UFieldSystemComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420851)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1420935"></a>

## UFieldSystemComponent::SetFieldSystem

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 52 · function

```
void UFieldSystemComponent::SetFieldSystem(UFieldSystem * FieldSystemIn)
```

Выполняет присваивание FieldSystem из FieldSystemIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в FieldSystem значение FieldSystemIn
```

<a id="sym-1420936"></a>

## UFieldSystemComponent::GetFieldSystem

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 55 · function

```
const UFieldSystem * UFieldSystemComponent::GetFieldSystem() const
```

AST · строки 55–55

```
55 Возвращает FieldSystem
```

<a id="sym-1420937"></a>

## UFieldSystemComponent::ApplyLinearForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 96 · prototype

```
void UFieldSystemComponent::ApplyLinearForce(bool Enabled,FVector Direction,float Magnitude)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420867)

Комментарий исходника

```
ApplyUniformForce
   This function will dispatch a command to the physics thread to apply
   a uniform linear force on each particle within the simulation.

   @param Enabled Is this force enabled for evaluation.
   @param Direction The direction of the linear force
   @param Magnitude The size of the linear force.
```

<a id="sym-1420938"></a>

## UFieldSystemComponent::ApplyStayDynamicField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 111 · prototype

```
void UFieldSystemComponent::ApplyStayDynamicField(bool Enabled,FVector Position,float Radius)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420866)

Комментарий исходника

```
SetDynamicState
   This function will dispatch a command to the physics thread to apply
   a kinematic to dynamic state change for the particles within the field.

   @param Enabled Is this force enabled for evaluation.
   @param Position The location of the command
   @param Radius Radial influence from the position
```

<a id="sym-1420939"></a>

## UFieldSystemComponent::ApplyRadialForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 126 · prototype

```
void UFieldSystemComponent::ApplyRadialForce(bool Enabled,FVector Position,float Magnitude)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420868)

Комментарий исходника

```
ApplyRadialForce
   This function will dispatch a command to the physics thread to apply
   a linear force that points away from a position.

   @param Enabled Is this force enabled for evaluation.
   @param Position The origin point of the force
   @param Magnitude The size of the linear force.
```

<a id="sym-1420940"></a>

## UFieldSystemComponent::ApplyRadialVectorFalloffForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 143 · prototype

```
void UFieldSystemComponent::ApplyRadialVectorFalloffForce(bool Enabled,FVector Position,float Radius,float Magnitude)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420869)

Комментарий исходника

```
FalloffRadialForce
   This function will dispatch a command to the physics thread to apply
   a linear force from a position in space. The force vector is weaker as
   it moves away from the center.

   @param Enabled Is this force enabled for evaluation.
   @param Position The origin point of the force
   @param Radius Radial influence from the position, positions further away are weaker.
   @param Magnitude The size of the linear force.
```

<a id="sym-1420941"></a>

## UFieldSystemComponent::ApplyUniformVectorFalloffForce

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 162 · prototype

```
void UFieldSystemComponent::ApplyUniformVectorFalloffForce(bool Enabled,FVector Position,FVector Direction,float Radius,float Magnitude)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420870)

Комментарий исходника

```
FalloffUniformForce
   This function will dispatch a command to the physics thread to apply
   a linear force in a uniform direction. The force vector is weaker as
   it moves away from the center.

   @param Enabled Is this force enabled for evaluation.
   @param Position The origin point of the force
   @param Direction The direction of the linear force
   @param Radius Radial influence from the position, positions further away are weaker.
   @param Magnitude The size of the linear force.
```

<a id="sym-1420942"></a>

## UFieldSystemComponent::ApplyStrainField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 182 · prototype

```
void UFieldSystemComponent::ApplyStrainField(bool Enabled,FVector Position,float Radius,float Magnitude,int32 Iterations)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420871)

Комментарий исходника

```
ApplyExternalStran
   This function will dispatch a command to the physics thread to apply
   a strain field on a clustered set of geometry. This is used to trigger a
   breaking event within the solver.

   @param Enabled Is this force enabled for evaluation.
   @param Position The origin point of the force
   @param Radius Radial influence from the position, positions further away are weaker.
   @param Magnitude The size of the linear force.
   @param Iterations Levels of evaluation into the cluster hierarchy.
```

<a id="sym-1420943"></a>

## UFieldSystemComponent::ApplyPhysicsField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 202 · prototype

```
void UFieldSystemComponent::ApplyPhysicsField(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420872)

Комментарий исходника

```
AddTransientField
   This function will dispatch a command to the physics thread to apply
   a generic evaluation of a user defined transient field network. See documentation,
   for examples of how to recreate variations of the above generic
   fields using field networks

   @param Enabled Is this force enabled for evaluation.
   @param Target Type of field supported by the solver.
   @param MetaData Meta data used to assist in evaluation
   @param Field Base evaluation node for the field network.
```

<a id="sym-1420944"></a>

## UFieldSystemComponent::AddPersistentField

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 226 · prototype

```
void UFieldSystemComponent::AddPersistentField(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420873)

Комментарий исходника

```
AddPersistentField
   This function will dispatch a command to the physics thread to apply
   a generic evaluation of a user defined field network. This command will be persistent in time and will live until
   the component is destroyed or until the RemovePersistenFields function is called. See documentation,
   for examples of how to recreate variations of the above generic
   fields using field networks

   @param Enabled Is this force enabled for evaluation.
   @param Target Type of field supported by the solver.
   @param MetaData Meta data used to assist in evaluation
   @param Field Base evaluation node for the field network.
```

<a id="sym-1420945"></a>

## UFieldSystemComponent::RemovePersistentFields

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 237 · prototype

```
void UFieldSystemComponent::RemovePersistentFields()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420874)

Комментарий исходника

```
RemovePersistentFields
   This function will remove all the field component persistent fields from chaos and from the world
```

<a id="sym-1420946"></a>

## UFieldSystemComponent::AddFieldCommand

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 259 · prototype

```
void UFieldSystemComponent::AddFieldCommand(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420865)

<a id="sym-1420947"></a>

## UFieldSystemComponent::ResetFieldSystem

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 271 · prototype

```
void UFieldSystemComponent::ResetFieldSystem()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420875)

<a id="sym-1420948"></a>

## UFieldSystemComponent::GetConstructionFields

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 274 · function

```
const TArray<FFieldSystemCommand> & UFieldSystemComponent::GetConstructionFields() const
```

Границы Ctags · строки 274–274

```
274 Возвращает SetupConstructionFields
```

<a id="sym-1420949"></a>

## UFieldSystemComponent::GetPhysicsScenes

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 279 · prototype

```
TSet<FPhysScene_Chaos * > UFieldSystemComponent::GetPhysicsScenes() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420852)

Комментарий исходника

```
Get ell ethe supported physics scenes
```

<a id="sym-1420950"></a>

## UFieldSystemComponent::GetPhysicsSolvers

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 282 · prototype

```
TArray<Chaos::FPhysicsSolverBase * > UFieldSystemComponent::GetPhysicsSolvers() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420853)

Комментарий исходника

```
Get ell the supported physics solvers
```

<a id="sym-1420951"></a>

## UFieldSystemComponent::BuildFieldCommand

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 285 · prototype

```
void UFieldSystemComponent::BuildFieldCommand(bool Enabled,EFieldPhysicsType Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field,const bool IsTransient)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420864)

Комментарий исходника

```
Build a physics field command and dispatch it
```

<a id="sym-1420952"></a>

## UFieldSystemComponent::DispatchFieldCommand

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 288 · prototype

```
void UFieldSystemComponent::DispatchFieldCommand(const FFieldSystemCommand & InCommand,const bool IsTransient)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420858)

Комментарий исходника

```
Dispatch the field command to chaos/world
```

<a id="sym-1420953"></a>

## UFieldSystemComponent::ClearFieldCommands

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 291 · prototype

```
void UFieldSystemComponent::ClearFieldCommands()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420861)

Комментарий исходника

```
Remove the persistent commands from chaos/world
```

<a id="sym-1420954"></a>

## UFieldSystemComponent::OnCreatePhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 294 · prototype

```
void UFieldSystemComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420854)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1420955"></a>

## UFieldSystemComponent::OnDestroyPhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 295 · prototype

```
void UFieldSystemComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1421.md#sym-1420855)

<a id="sym-1420956"></a>

## UFieldSystemComponent::ShouldCreatePhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 296 · prototype

```
bool UFieldSystemComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420856)

<a id="sym-1420957"></a>

## UFieldSystemComponent::HasValidPhysicsState

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemComponent.h, строка 297 · prototype

```
bool UFieldSystemComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420857)

<a id="sym-1420958"></a>

## UFieldSystemMetaData::~UFieldSystemMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 28 · prototype

```
UFieldSystemMetaData::~UFieldSystemMetaData()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420959"></a>

## UFieldSystemMetaData::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 29 · function

```
FFieldSystemMetaData::EMetaType UFieldSystemMetaData::Type() const
```

AST · строки 29–29

```
29 Возвращает FFieldSystemMetaData::EMetaType::ECommandData_None
```

<a id="sym-1420960"></a>

## UFieldSystemMetaData::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 30 · function

```
FFieldSystemMetaData * UFieldSystemMetaData::NewMetaData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-1420961"></a>

## UFieldSystemMetaDataIteration::~UFieldSystemMetaDataIteration

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 42 · prototype

```
UFieldSystemMetaDataIteration::~UFieldSystemMetaDataIteration()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420962"></a>

## UFieldSystemMetaDataIteration::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 43 · function

```
FFieldSystemMetaData::EMetaType UFieldSystemMetaDataIteration::Type() const
```

AST · строки 43–43

```
43 Возвращает FFieldSystemMetaData::EMetaType::ECommandData_Iteration
```

<a id="sym-1420963"></a>

## UFieldSystemMetaDataIteration::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 45 · prototype

```
FFieldSystemMetaData * UFieldSystemMetaDataIteration::NewMetaData() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420881)

<a id="sym-1420964"></a>

## UFieldSystemMetaDataIteration::SetMetaDataIteration

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 52 · prototype

```
UFieldSystemMetaDataIteration * UFieldSystemMetaDataIteration::SetMetaDataIteration(int Iterations)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420882)

Комментарий исходника

```
Set the number of iteration type
@param    Iterations Number of iterations (WIP)
```

<a id="sym-1420965"></a>

## UFieldSystemMetaDataProcessingResolution::~UFieldSystemMetaDataProcessingResolution

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 68 · prototype

```
UFieldSystemMetaDataProcessingResolution::~UFieldSystemMetaDataProcessingResolution()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420966"></a>

## UFieldSystemMetaDataProcessingResolution::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 69 · function

```
FFieldSystemMetaData::EMetaType UFieldSystemMetaDataProcessingResolution::Type() const
```

AST · строки 69–69

```
69 Возвращает FFieldSystemMetaData::EMetaType::ECommandData_ProcessingResolution
```

<a id="sym-1420967"></a>

## UFieldSystemMetaDataProcessingResolution::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 70 · prototype

```
FFieldSystemMetaData * UFieldSystemMetaDataProcessingResolution::NewMetaData() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420877)

<a id="sym-1420968"></a>

## UFieldSystemMetaDataProcessingResolution::SetMetaDataaProcessingResolutionType

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 77 · prototype

```
UFieldSystemMetaDataProcessingResolution * UFieldSystemMetaDataProcessingResolution::SetMetaDataaProcessingResolutionType(EFieldResolutionType ResolutionType)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420878)

Комментарий исходника

```
Set the processing resolution type
@param    ResolutionType Type of processing resolution used to select the particles on which the field will be applied
```

<a id="sym-1420969"></a>

## UFieldSystemMetaDataFilter::~UFieldSystemMetaDataFilter

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 93 · prototype

```
UFieldSystemMetaDataFilter::~UFieldSystemMetaDataFilter()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420970"></a>

## UFieldSystemMetaDataFilter::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 94 · function

```
FFieldSystemMetaData::EMetaType UFieldSystemMetaDataFilter::Type() const
```

AST · строки 94–94

```
94 Возвращает FFieldSystemMetaData::EMetaType::ECommandData_Filter
```

<a id="sym-1420971"></a>

## UFieldSystemMetaDataFilter::NewMetaData

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 95 · prototype

```
FFieldSystemMetaData * UFieldSystemMetaDataFilter::NewMetaData() const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420879)

<a id="sym-1420972"></a>

## UFieldSystemMetaDataFilter::SetMetaDataFilterType

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 104 · prototype

```
UFieldSystemMetaDataFilter * UFieldSystemMetaDataFilter::SetMetaDataFilterType(EFieldFilterType FilterType,EFieldObjectType ObjectType,EFieldPositionType PositionType)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420880)

Комментарий исходника

```
Set the particles filter type
@param    FilterType State type used to select the state particles on which the field will be applied
@param    ObjectType Object type used to select the type of objects(rigid, cloth...) on which the field will be applied
@param    PositionType Position type used to compute the samples positions
```

<a id="sym-1420973"></a>

## UFieldNodeBase::~UFieldNodeBase

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 130 · prototype

```
UFieldNodeBase::~UFieldNodeBase()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420974"></a>

## UFieldNodeBase::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 131 · function

```
FFieldNodeBase::EFieldType UFieldNodeBase::Type() const
```

AST · строки 131–131

```
131 Возвращает FFieldNodeBase::EFieldType::EField_None
```

<a id="sym-1420975"></a>

## UFieldNodeBase::ResultsExpector

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 132 · function

```
bool UFieldNodeBase::ResultsExpector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1420976"></a>

## UFieldNodeBase::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 133 · function

```
FFieldNodeBase * UFieldNodeBase::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 133–133

```
133 Возвращает nullptr
```

<a id="sym-1420977"></a>

## UFieldNodeInt::~UFieldNodeInt

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 146 · prototype

```
UFieldNodeInt::~UFieldNodeInt()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420978"></a>

## UFieldNodeInt::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 147 · function

```
FFieldNodeBase::EFieldType UFieldNodeInt::Type() const
```

AST · строки 147–147

```
147 Возвращает FFieldNodeBase::EFieldType::EField_Int32
```

<a id="sym-1420979"></a>

## UFieldNodeFloat::~UFieldNodeFloat

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 159 · prototype

```
UFieldNodeFloat::~UFieldNodeFloat()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420980"></a>

## UFieldNodeFloat::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 160 · function

```
FFieldNodeBase::EFieldType UFieldNodeFloat::Type() const
```

AST · строки 160–160

```
160 Возвращает FFieldNodeBase::EFieldType::EField_Float
```

<a id="sym-1420981"></a>

## UFieldNodeVector::~UFieldNodeVector

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 171 · prototype

```
UFieldNodeVector::~UFieldNodeVector()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420982"></a>

## UFieldNodeVector::Type

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 172 · function

```
FFieldNodeBase::EFieldType UFieldNodeVector::Type() const
```

AST · строки 172–172

```
172 Возвращает FFieldNodeBase::EFieldType::EField_FVector
```

<a id="sym-1420983"></a>

## UUniformInteger::UUniformInteger

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 185 · function

```
UUniformInteger::UUniformInteger()
```

AST · строки 185–188

```
186 Инициализирует — : Super() , Magnitude(0)
188 Пустое тело функции.
```

<a id="sym-1420984"></a>

## UUniformInteger::~UUniformInteger

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 190 · prototype

```
UUniformInteger::~UUniformInteger()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420985"></a>

## UUniformInteger::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 192 · prototype

```
FFieldNodeBase * UUniformInteger::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420883)

<a id="sym-1420986"></a>

## UUniformInteger::SetUniformInteger

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 199 · prototype

```
UUniformInteger * UUniformInteger::SetUniformInteger(int32 Magnitude)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420884)

Комментарий исходника

```
Set a uniform integer value independently of the sample position. The output is equal to magnitude
@param    Magnitude The field output will be equal the magnitude
```

<a id="sym-1420987"></a>

## URadialIntMask::URadialIntMask

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 216 · function

```
URadialIntMask::URadialIntMask()
```

AST · строки 216–223

```
217 Инициализирует — : Super() , Radius(0) , Position(FVector(0, 0, 0)) , InteriorValue(1) , ExteriorValue(0) , SetMaskCondition(ESetMaskConditionType::Field_Set_Always)
223 Пустое тело функции.
```

<a id="sym-1420988"></a>

## URadialIntMask::~URadialIntMask

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 224 · prototype

```
URadialIntMask::~URadialIntMask()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420989"></a>

## URadialIntMask::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 226 · prototype

```
FFieldNodeBase * URadialIntMask::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420885)

<a id="sym-1420990"></a>

## URadialIntMask::SetRadialIntMask

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 240 · prototype

```
URadialIntMask * URadialIntMask::SetRadialIntMask(float Radius,FVector Position,int32 InteriorValue,int32 ExteriorValue,ESetMaskConditionType SetMaskConditionIn)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420886)

Комментарий исходника

```
This function first defines a radial integer field equal to Interior-value inside a sphere / Exterior-value outside. This field will be used alongside the particle input value and the mask condition to compute the particle output value.
- If Mask-condition = set-always : the particle output value will be equal to Interior-value if the particle position is inside a sphere / Exterior-value otherwise. 
- If Mask-condition = merge-interior : the particle output value will be equal to Interior-value if the particle position is inside the sphere or if the particle input value is already Interior-Value / Exterior-value otherwise.
- If Mask-condition = merge-exterior : the particle output value will be equal to Exterior-value if the particle position is outside the sphere or if the particle input value is already Exterior-Value / Interior-value otherwise.
@param    Radius Radius of the radial field
@param    Position Center position of the radial field"
@param    InteriorValue If the sample distance from the center is less than radius, the intermediate value will be set the interior value
@param    ExteriorValue If the sample distance from the center is greater than radius, the intermediate value will be set the exterior value
@param    SetMaskConditionIn If the mask condition is set to always the output value will be the intermediate one. If set to not interior/exterior the output value will be the intermediate one if the input is different from the interior/exterior value
```

<a id="sym-1420991"></a>

## UUniformScalar::UUniformScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 277 · function

```
UUniformScalar::UUniformScalar()
```

AST · строки 277–280

```
278 Инициализирует — : Super() , Magnitude(1.0)
280 Пустое тело функции.
```

<a id="sym-1420992"></a>

## UUniformScalar::~UUniformScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 282 · prototype

```
UUniformScalar::~UUniformScalar()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420993"></a>

## UUniformScalar::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 284 · prototype

```
FFieldNodeBase * UUniformScalar::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420887)

<a id="sym-1420994"></a>

## UUniformScalar::SetUniformScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 291 · prototype

```
UUniformScalar * UUniformScalar::SetUniformScalar(float Magnitude)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420888)

Комментарий исходника

```
Set a uniform scalar value independently of the sample position. The output is equal to magnitude
@param    Magnitude The field output will be equal the magnitude
```

<a id="sym-1420995"></a>

## UWaveScalar::UWaveScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 308 · function

```
UWaveScalar::UWaveScalar()
```

AST · строки 308–316

```
309 Инициализирует — : Super() , Magnitude(1.0) , Position(0, 0, 0) , Wavelength(10000) , Period(1.0) , Function(EWaveFunctionType::Field_Wave_Cosine) , Falloff(EFieldFalloffType::Field_Falloff_Linear)
316 Пустое тело функции.
```

<a id="sym-1420996"></a>

## UWaveScalar::~UWaveScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 318 · prototype

```
UWaveScalar::~UWaveScalar()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1420997"></a>

## UWaveScalar::NewEvaluationGraph

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 320 · prototype

```
FFieldNodeBase * UWaveScalar::NewEvaluationGraph(TArray<const UFieldNodeBase * > & Nodes) const
```

[Разбор связанной реализации](symbols-1421.md#sym-1420889)

<a id="sym-1420998"></a>

## UWaveScalar::SetWaveScalar

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 332 · prototype

```
UWaveScalar * UWaveScalar::SetWaveScalar(float Magnitude,FVector Position,float Wavelength,float Period,float Time,EWaveFunctionType Function,EFieldFalloffType Falloff)
```

[Разбор связанной реализации](symbols-1421.md#sym-1420890)

Комментарий исходника

```
Set a temporal wave scalar value according to the sample distance from the field position.
@param    Magnitude Magnitude of the wave function
@param    Position Center position of the wave field
@param    Wavelength Distance between 2 wave peaks
@param    Period Time over which the wave will travel from one peak to another one. The wave velocity is proportional to wavelength/period
@param    Function Wave function used for the field
@param    Falloff Type of falloff function used if the falloff function is picked
```

<a id="sym-1420999"></a>

## URadialFalloff::URadialFalloff

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 376 · function

```
URadialFalloff::URadialFalloff()
```

AST · строки 376–385

```
377 Инициализирует — : Super() , Magnitude(1.0) , MinRange(0.f) , MaxRange(1.f) , Default(0.f) , Radius(0) , Position(FVector(0, 0, 0)) , Falloff(EFieldFalloffType::Field_Falloff_Linear)
385 Пустое тело функции.
```

<a id="sym-1421000"></a>

## URadialFalloff::~URadialFalloff

Source/Runtime/Experimental/FieldSystem/Source/FieldSystemEngine/Public/Field/FieldSystemObjects.h, строка 387 · prototype

```
URadialFalloff::~URadialFalloff()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

