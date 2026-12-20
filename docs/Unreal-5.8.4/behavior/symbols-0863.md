# Записи 862001–863000

[По модулям](README.md) · [Предыдущий том](symbols-0862.md) · [Следующий том](symbols-0864.md)

<a id="sym-862001"></a>

## UCEClonerDisplacementExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 129 · prototype

```
void UCEClonerDisplacementExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861164)

<a id="sym-862002"></a>

## UCEClonerDisplacementExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 134 · prototype

```
void UCEClonerDisplacementExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861165)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862003"></a>

## UCEClonerDisplacementExtension::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 135 · prototype

```
bool UCEClonerDisplacementExtension::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861166)

<a id="sym-862004"></a>

## UCEClonerEffectorExtension::GetEffectorActorsWeakName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 22 · prototype

```
FName UCEClonerEffectorExtension::GetEffectorActorsWeakName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861167)

<a id="sym-862005"></a>

## UCEClonerEffectorExtension::UCEClonerEffectorExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 25 · prototype

```
UCEClonerEffectorExtension::UCEClonerEffectorExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861168)

<a id="sym-862006"></a>

## UCEClonerEffectorExtension::GetEffectorCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 29 · prototype

```
int32 UCEClonerEffectorExtension::GetEffectorCount() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861172)

Комментарий исходника

```
Gets the number of effectors applied on this cloner
```

<a id="sym-862007"></a>

## UCEClonerEffectorExtension::LinkEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 33 · prototype

```
bool UCEClonerEffectorExtension::LinkEffector(AActor * InEffectorActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861169)

Комментарий исходника

```
Links new actor effectors to apply transformation on clones
```

<a id="sym-862008"></a>

## UCEClonerEffectorExtension::UnlinkEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 37 · prototype

```
bool UCEClonerEffectorExtension::UnlinkEffector(AActor * InEffectorActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861170)

Комментарий исходника

```
Unlinks the effector actor and reset the cloner simulation
```

<a id="sym-862009"></a>

## UCEClonerEffectorExtension::IsEffectorLinked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 41 · prototype

```
bool UCEClonerEffectorExtension::IsEffectorLinked(const AActor * InEffectorActor) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861171)

Комментарий исходника

```
Checks if an effector is linked with this cloner
```

<a id="sym-862010"></a>

## UCEClonerEffectorExtension::CreateLinkedEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 46 · prototype

```
void UCEClonerEffectorExtension::CreateLinkedEffector()
```

[Разбор связанной реализации](symbols-0862.md#sym-861179)

Комментарий исходника

```
This will create a new effector actor, link it to this cloner and select it
```

<a id="sym-862011"></a>

## UCEClonerEffectorExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 52 · prototype

```
void UCEClonerEffectorExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861180)

<a id="sym-862012"></a>

## UCEClonerEffectorExtension::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 53 · prototype

```
void UCEClonerEffectorExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0862.md#sym-861181)

<a id="sym-862013"></a>

## UCEClonerEffectorExtension::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 58 · prototype

```
void UCEClonerEffectorExtension::OnExtensionActivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861173)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862014"></a>

## UCEClonerEffectorExtension::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 59 · prototype

```
void UCEClonerEffectorExtension::OnExtensionDeactivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861174)

<a id="sym-862015"></a>

## UCEClonerEffectorExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 60 · prototype

```
void UCEClonerEffectorExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861175)

<a id="sym-862016"></a>

## UCEClonerEffectorExtension::OnEffectorIdentifierChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 63 · prototype

```
void UCEClonerEffectorExtension::OnEffectorIdentifierChanged(UCEEffectorComponent * InEffector,int32 InOldIdentifier,int32 InNewIdentifier)
```

[Разбор связанной реализации](symbols-0862.md#sym-861176)

<a id="sym-862017"></a>

## UCEClonerEffectorExtension::OnEffectorsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 64 · prototype

```
void UCEClonerEffectorExtension::OnEffectorsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861177)

<a id="sym-862018"></a>

## UCEClonerEffectorExtension::OnEffectorActorsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEffectorExtension.h, строка 65 · prototype

```
void UCEClonerEffectorExtension::OnEffectorActorsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861178)

<a id="sym-862019"></a>

## UCEClonerEmitterSpawnExtension::UCEClonerEmitterSpawnExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 19 · prototype

```
UCEClonerEmitterSpawnExtension::UCEClonerEmitterSpawnExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861182)

<a id="sym-862020"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnLoopMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 22 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnLoopMode(ECEClonerSpawnLoopMode InMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861183)

<a id="sym-862021"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnLoopMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 25 · function

```
ECEClonerSpawnLoopMode UCEClonerEmitterSpawnExtension::GetSpawnLoopMode() const
```

AST · строки 25–28

```
27 Возвращает SpawnLoopMode
```

<a id="sym-862022"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnLoopIterations

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 31 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnLoopIterations(int32 InIterations)
```

[Разбор связанной реализации](symbols-0862.md#sym-861184)

<a id="sym-862023"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnLoopIterations

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 34 · function

```
int32 UCEClonerEmitterSpawnExtension::GetSpawnLoopIterations() const
```

AST · строки 34–37

```
36 Возвращает SpawnLoopIterations
```

<a id="sym-862024"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnLoopInterval

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 40 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnLoopInterval(float InInterval)
```

[Разбор связанной реализации](symbols-0862.md#sym-861185)

<a id="sym-862025"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnLoopInterval

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 43 · function

```
float UCEClonerEmitterSpawnExtension::GetSpawnLoopInterval() const
```

AST · строки 43–46

```
45 Возвращает SpawnLoopInterval
```

<a id="sym-862026"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnBehaviorMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 49 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnBehaviorMode(ECEClonerSpawnBehaviorMode InMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861186)

<a id="sym-862027"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnBehaviorMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 52 · function

```
ECEClonerSpawnBehaviorMode UCEClonerEmitterSpawnExtension::GetSpawnBehaviorMode() const
```

AST · строки 52–55

```
54 Возвращает SpawnBehaviorMode
```

<a id="sym-862028"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnRate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 58 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnRate(float InRate)
```

[Разбор связанной реализации](symbols-0862.md#sym-861187)

<a id="sym-862029"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnRate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 61 · function

```
float UCEClonerEmitterSpawnExtension::GetSpawnRate() const
```

AST · строки 61–64

```
63 Возвращает SpawnRate
```

<a id="sym-862030"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnMaxFrameCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 67 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnMaxFrameCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861188)

<a id="sym-862031"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnMaxFrameCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 70 · function

```
int32 UCEClonerEmitterSpawnExtension::GetSpawnMaxFrameCount() const
```

AST · строки 70–73

```
72 Возвращает SpawnMaxFrameCount
```

<a id="sym-862032"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnMaxTotalCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 76 · prototype

```
void UCEClonerEmitterSpawnExtension::SetSpawnMaxTotalCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861189)

<a id="sym-862033"></a>

## UCEClonerEmitterSpawnExtension::GetSpawnMaxTotalCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 79 · function

```
int32 UCEClonerEmitterSpawnExtension::GetSpawnMaxTotalCount() const
```

AST · строки 79–82

```
81 Возвращает SpawnMaxTotalCount
```

<a id="sym-862034"></a>

## UCEClonerEmitterSpawnExtension::SetUseLocalSpace

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 86 · prototype

```
void UCEClonerEmitterSpawnExtension::SetUseLocalSpace(bool bInLocalSpace)
```

[Разбор связанной реализации](symbols-0862.md#sym-861191)

<a id="sym-862035"></a>

## UCEClonerEmitterSpawnExtension::GetUseLocalSpace

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 89 · function

```
bool UCEClonerEmitterSpawnExtension::GetUseLocalSpace() const
```

AST · строки 89–92

```
91 Возвращает bUseLocalSpace
```

<a id="sym-862036"></a>

## UCEClonerEmitterSpawnExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 98 · prototype

```
void UCEClonerEmitterSpawnExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861192)

<a id="sym-862037"></a>

## UCEClonerEmitterSpawnExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 103 · prototype

```
void UCEClonerEmitterSpawnExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861190)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862038"></a>

## UCEClonerEmitterSpawnExtension::OnLocalSpaceChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerEmitterSpawnExtension.h, строка 143 · prototype

```
void UCEClonerEmitterSpawnExtension::OnLocalSpaceChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861193)

<a id="sym-862039"></a>

## UCEClonerExtensionBase::UCEClonerExtensionBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 20 · prototype

```
UCEClonerExtensionBase::UCEClonerExtensionBase()
```

[Разбор связанной реализации](symbols-0862.md#sym-861195)

<a id="sym-862040"></a>

## UCEClonerExtensionBase::UCEClonerExtensionBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 22 · prototype

```
UCEClonerExtensionBase::UCEClonerExtensionBase(FName InExtensionName,int32 InExtensionPriority)
```

[Разбор связанной реализации](symbols-0862.md#sym-861196)

<a id="sym-862041"></a>

## UCEClonerExtensionBase::GetExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 25 · function

```
FName UCEClonerExtensionBase::GetExtensionName() const
```

AST · строки 25–28

```
27 Возвращает ExtensionName
```

<a id="sym-862042"></a>

## UCEClonerExtensionBase::GetExtensionPriority

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 30 · function

```
int32 UCEClonerExtensionBase::GetExtensionPriority() const
```

AST · строки 30–33

```
32 Возвращает ExtensionPriority
```

<a id="sym-862043"></a>

## UCEClonerExtensionBase::GetExtensionSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 36 · prototype

```
FCEExtensionSection UCEClonerExtensionBase::GetExtensionSection() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861194)

<a id="sym-862044"></a>

## UCEClonerExtensionBase::GetClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 40 · prototype

```
UCEClonerComponent * UCEClonerExtensionBase::GetClonerComponent() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861197)

Комментарий исходника

```
Get the cloner component using this extension
```

<a id="sym-862045"></a>

## UCEClonerExtensionBase::GetClonerComponentChecked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 43 · prototype

```
UCEClonerComponent * UCEClonerExtensionBase::GetClonerComponentChecked() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861198)

Комментарий исходника

```
Get the cloner component using this extension checked version
```

<a id="sym-862046"></a>

## UCEClonerExtensionBase::GetClonerLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 46 · prototype

```
UCEClonerLayoutBase * UCEClonerExtensionBase::GetClonerLayout() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861199)

Комментарий исходника

```
Get the cloner active layout that uses this extension
```

<a id="sym-862047"></a>

## UCEClonerExtensionBase::ActivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 49 · prototype

```
void UCEClonerExtensionBase::ActivateExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861200)

Комментарий исходника

```
Enable this extension
```

<a id="sym-862048"></a>

## UCEClonerExtensionBase::DeactivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 52 · prototype

```
void UCEClonerExtensionBase::DeactivateExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861201)

Комментарий исходника

```
Disable this extension
```

<a id="sym-862049"></a>

## UCEClonerExtensionBase::IsExtensionActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 55 · function

```
bool UCEClonerExtensionBase::IsExtensionActive() const
```

AST · строки 55–58

```
57 Возвращает bExtensionActive
```

<a id="sym-862050"></a>

## UCEClonerExtensionBase::OnUpdateClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 64 · function

```
bool UCEClonerExtensionBase::OnUpdateClonerMeshes(TArray<FNiagaraMeshRendererMeshPropertiesBase> & InOutMeshes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–67

```
66 Возвращает false
```

<a id="sym-862051"></a>

## UCEClonerExtensionBase::OnClonerMeshesUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 70 · function

```
void UCEClonerExtensionBase::OnClonerMeshesUpdated()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-862052"></a>

## UCEClonerExtensionBase::UpdateExtensionParameters

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 73 · prototype

```
void UCEClonerExtensionBase::UpdateExtensionParameters()
```

[Разбор связанной реализации](symbols-0862.md#sym-861202)

Комментарий исходника

```
Updates all extensions parameters
```

<a id="sym-862053"></a>

## UCEClonerExtensionBase::MarkExtensionDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 76 · prototype

```
void UCEClonerExtensionBase::MarkExtensionDirty(bool bInUpdateCloner=true)
```

[Разбор связанной реализации](symbols-0862.md#sym-861203)

Комментарий исходника

```
Request refresh extension next tick
```

<a id="sym-862054"></a>

## UCEClonerExtensionBase::IsExtensionDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 79 · prototype

```
bool UCEClonerExtensionBase::IsExtensionDirty() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861204)

Комментарий исходника

```
Is this extension dirty
```

<a id="sym-862055"></a>

## UCEClonerExtensionBase::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 82 · function

```
bool UCEClonerExtensionBase::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-862056"></a>

## UCEClonerExtensionBase::OnExtensionDirtied

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 88 · function

```
void UCEClonerExtensionBase::OnExtensionDirtied(const UCEClonerExtensionBase * InExtension)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-862057"></a>

## UCEClonerExtensionBase::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 92 · prototype

```
void UCEClonerExtensionBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0862.md#sym-861205)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-862058"></a>

## UCEClonerExtensionBase::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 94 · prototype

```
void UCEClonerExtensionBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0862.md#sym-861206)

<a id="sym-862059"></a>

## UCEClonerExtensionBase::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 99 · function

```
void UCEClonerExtensionBase::OnExtensionActivated()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-862060"></a>

## UCEClonerExtensionBase::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 102 · function

```
void UCEClonerExtensionBase::OnExtensionDeactivated()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-862061"></a>

## UCEClonerExtensionBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 105 · function

```
void UCEClonerExtensionBase::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-862062"></a>

## UCEClonerExtensionBase::OnExtensionPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerExtensionBase.h, строка 108 · prototype

```
void UCEClonerExtensionBase::OnExtensionPropertyChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861207)

Комментарий исходника

```
Used by PECP to update parameters
```

<a id="sym-862063"></a>

## UCEClonerLifetimeExtension::UCEClonerLifetimeExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 20 · prototype

```
UCEClonerLifetimeExtension::UCEClonerLifetimeExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861208)

<a id="sym-862064"></a>

## UCEClonerLifetimeExtension::SetLifetimeEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 23 · prototype

```
void UCEClonerLifetimeExtension::SetLifetimeEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861209)

<a id="sym-862065"></a>

## UCEClonerLifetimeExtension::GetLifetimeEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 26 · function

```
bool UCEClonerLifetimeExtension::GetLifetimeEnabled() const
```

AST · строки 26–29

```
28 Возвращает bLifetimeEnabled
```

<a id="sym-862066"></a>

## UCEClonerLifetimeExtension::SetLifetimeMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 32 · prototype

```
void UCEClonerLifetimeExtension::SetLifetimeMin(float InMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861210)

<a id="sym-862067"></a>

## UCEClonerLifetimeExtension::GetLifetimeMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 35 · function

```
float UCEClonerLifetimeExtension::GetLifetimeMin() const
```

AST · строки 35–38

```
37 Возвращает LifetimeMin
```

<a id="sym-862068"></a>

## UCEClonerLifetimeExtension::SetLifetimeMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 41 · prototype

```
void UCEClonerLifetimeExtension::SetLifetimeMax(float InMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861211)

<a id="sym-862069"></a>

## UCEClonerLifetimeExtension::GetLifetimeMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 44 · function

```
float UCEClonerLifetimeExtension::GetLifetimeMax() const
```

AST · строки 44–47

```
46 Возвращает LifetimeMax
```

<a id="sym-862070"></a>

## UCEClonerLifetimeExtension::SetLifetimeScaleEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 50 · prototype

```
void UCEClonerLifetimeExtension::SetLifetimeScaleEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861212)

<a id="sym-862071"></a>

## UCEClonerLifetimeExtension::GetLifetimeScaleEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 53 · function

```
bool UCEClonerLifetimeExtension::GetLifetimeScaleEnabled() const
```

AST · строки 53–56

```
55 Возвращает bLifetimeScaleEnabled
```

<a id="sym-862072"></a>

## UCEClonerLifetimeExtension::SetLifetimeScaleCurve

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 59 · prototype

```
void UCEClonerLifetimeExtension::SetLifetimeScaleCurve(UCurveFloat * InCurve)
```

[Разбор связанной реализации](symbols-0862.md#sym-861213)

<a id="sym-862073"></a>

## UCEClonerLifetimeExtension::SetLifetimeScaleCurve

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 61 · prototype

```
void UCEClonerLifetimeExtension::SetLifetimeScaleCurve(const FRichCurve & InCurve)
```

[Разбор связанной реализации](symbols-0862.md#sym-861214)

<a id="sym-862074"></a>

## UCEClonerLifetimeExtension::GetLifetimeScaleCurve

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 63 · function

```
const FRichCurve & UCEClonerLifetimeExtension::GetLifetimeScaleCurve() const
```

Границы Ctags · строки 63–66

```
65 Возвращает LifetimeScaleCurve
```

<a id="sym-862075"></a>

## UCEClonerLifetimeExtension::GetLifetimeScaleCurveDI

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 68 · function

```
UNiagaraDataInterfaceCurve * UCEClonerLifetimeExtension::GetLifetimeScaleCurveDI() const
```

Возвращает результат LifetimeScaleCurveDIWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LifetimeScaleCurveDIWeak.Get()
```

<a id="sym-862076"></a>

## UCEClonerLifetimeExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 76 · prototype

```
void UCEClonerLifetimeExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861217)

<a id="sym-862077"></a>

## UCEClonerLifetimeExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 81 · prototype

```
void UCEClonerLifetimeExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861215)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862078"></a>

## UCEClonerLifetimeExtension::OnLifetimeScaleCurveChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerLifetimeExtension.h, строка 84 · prototype

```
void UCEClonerLifetimeExtension::OnLifetimeScaleCurveChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861216)

<a id="sym-862079"></a>

## UCEClonerMeshRendererExtension::UCEClonerMeshRendererExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 18 · prototype

```
UCEClonerMeshRendererExtension::UCEClonerMeshRendererExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861218)

<a id="sym-862080"></a>

## UCEClonerMeshRendererExtension::SetMeshRenderMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 21 · prototype

```
void UCEClonerMeshRendererExtension::SetMeshRenderMode(ECEClonerMeshRenderMode InMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861219)

<a id="sym-862081"></a>

## UCEClonerMeshRendererExtension::GetMeshRenderMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 24 · function

```
ECEClonerMeshRenderMode UCEClonerMeshRendererExtension::GetMeshRenderMode() const
```

AST · строки 24–27

```
26 Возвращает MeshRenderMode
```

<a id="sym-862082"></a>

## UCEClonerMeshRendererExtension::SetMeshFacingMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 30 · prototype

```
void UCEClonerMeshRendererExtension::SetMeshFacingMode(ENiagaraMeshFacingMode InMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861220)

<a id="sym-862083"></a>

## UCEClonerMeshRendererExtension::GetMeshFacingMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 33 · function

```
ENiagaraMeshFacingMode UCEClonerMeshRendererExtension::GetMeshFacingMode() const
```

AST · строки 33–36

```
35 Возвращает MeshFacingMode
```

<a id="sym-862084"></a>

## UCEClonerMeshRendererExtension::SetMeshCastShadows

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 39 · prototype

```
void UCEClonerMeshRendererExtension::SetMeshCastShadows(bool InbCastShadows)
```

[Разбор связанной реализации](symbols-0862.md#sym-861221)

<a id="sym-862085"></a>

## UCEClonerMeshRendererExtension::GetMeshCastShadows

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 42 · function

```
bool UCEClonerMeshRendererExtension::GetMeshCastShadows() const
```

AST · строки 42–45

```
44 Возвращает bMeshCastShadows
```

<a id="sym-862086"></a>

## UCEClonerMeshRendererExtension::SetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 47 · prototype

```
void UCEClonerMeshRendererExtension::SetDefaultMeshes(const TArray<TObjectPtr<UStaticMesh>> & InMeshes)
```

[Разбор связанной реализации](symbols-0862.md#sym-861222)

<a id="sym-862087"></a>

## UCEClonerMeshRendererExtension::GetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 49 · function

```
const TArray<TObjectPtr<UStaticMesh>> & UCEClonerMeshRendererExtension::GetDefaultMeshes() const
```

Границы Ctags · строки 49–52

```
51 Возвращает DefaultMeshes
```

<a id="sym-862088"></a>

## UCEClonerMeshRendererExtension::SetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 55 · prototype

```
void UCEClonerMeshRendererExtension::SetDefaultMeshes(const TArray<UStaticMesh * > & InMeshes)
```

[Разбор связанной реализации](symbols-0862.md#sym-861223)

<a id="sym-862089"></a>

## UCEClonerMeshRendererExtension::GetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 58 · prototype

```
void UCEClonerMeshRendererExtension::GetDefaultMeshes(TArray<UStaticMesh * > & OutMeshes) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861225)

<a id="sym-862090"></a>

## UCEClonerMeshRendererExtension::SetVisualizeEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 61 · prototype

```
void UCEClonerMeshRendererExtension::SetVisualizeEffectors(bool bInVisualize)
```

[Разбор связанной реализации](symbols-0862.md#sym-861227)

<a id="sym-862091"></a>

## UCEClonerMeshRendererExtension::GetVisualizeEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 64 · function

```
bool UCEClonerMeshRendererExtension::GetVisualizeEffectors() const
```

AST · строки 64–67

```
66 Возвращает bVisualizeEffectors
```

<a id="sym-862092"></a>

## UCEClonerMeshRendererExtension::SetUseOverrideMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 70 · prototype

```
void UCEClonerMeshRendererExtension::SetUseOverrideMaterial(bool bInOverride)
```

[Разбор связанной реализации](symbols-0862.md#sym-861228)

<a id="sym-862093"></a>

## UCEClonerMeshRendererExtension::GetUseOverrideMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 73 · function

```
bool UCEClonerMeshRendererExtension::GetUseOverrideMaterial() const
```

AST · строки 73–76

```
75 Возвращает bUseOverrideMaterial
```

<a id="sym-862094"></a>

## UCEClonerMeshRendererExtension::SetOverrideMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 79 · prototype

```
void UCEClonerMeshRendererExtension::SetOverrideMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0862.md#sym-861229)

<a id="sym-862095"></a>

## UCEClonerMeshRendererExtension::GetOverrideMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 82 · function

```
UMaterialInterface * UCEClonerMeshRendererExtension::GetOverrideMaterial() const
```

AST · строки 82–85

```
84 Возвращает OverrideMaterial
```

<a id="sym-862096"></a>

## UCEClonerMeshRendererExtension::SetSortTranslucentParticles

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 88 · prototype

```
void UCEClonerMeshRendererExtension::SetSortTranslucentParticles(bool bInSort)
```

[Разбор связанной реализации](symbols-0862.md#sym-861230)

<a id="sym-862097"></a>

## UCEClonerMeshRendererExtension::GetSortTranslucentParticles

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 91 · function

```
bool UCEClonerMeshRendererExtension::GetSortTranslucentParticles() const
```

AST · строки 91–94

```
93 Возвращает bSortTranslucentParticles
```

<a id="sym-862098"></a>

## UCEClonerMeshRendererExtension::PostTransacted

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 99 · prototype

```
void UCEClonerMeshRendererExtension::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861236)

<a id="sym-862099"></a>

## UCEClonerMeshRendererExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 100 · prototype

```
void UCEClonerMeshRendererExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861238)

<a id="sym-862100"></a>

## UCEClonerMeshRendererExtension::OnUpdateClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 105 · prototype

```
bool UCEClonerMeshRendererExtension::OnUpdateClonerMeshes(TArray<FNiagaraMeshRendererMeshPropertiesBase> & InOutMeshes)
```

[Разбор связанной реализации](symbols-0862.md#sym-861235)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862101"></a>

## UCEClonerMeshRendererExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 106 · prototype

```
void UCEClonerMeshRendererExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861231)

<a id="sym-862102"></a>

## UCEClonerMeshRendererExtension::GetClonerMeshesMaterialCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 110 · prototype

```
int32 UCEClonerMeshRendererExtension::GetClonerMeshesMaterialCount() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861232)

Комментарий исходника

```
Get the number of material slots available
```

<a id="sym-862103"></a>

## UCEClonerMeshRendererExtension::GetOverrideMeshesMaterials

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 113 · prototype

```
TArray<FNiagaraMeshMaterialOverride> UCEClonerMeshRendererExtension::GetOverrideMeshesMaterials() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861233)

Комментарий исходника

```
Get the niagara materials override if enabled
```

<a id="sym-862104"></a>

## UCEClonerMeshRendererExtension::OnOverrideMaterialOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerMeshRendererExtension.h, строка 115 · prototype

```
void UCEClonerMeshRendererExtension::OnOverrideMaterialOptionsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861234)

<a id="sym-862105"></a>

## UCEClonerProgressExtension::UCEClonerProgressExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 16 · prototype

```
UCEClonerProgressExtension::UCEClonerProgressExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861239)

<a id="sym-862106"></a>

## UCEClonerProgressExtension::SetInvertProgress

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 19 · prototype

```
void UCEClonerProgressExtension::SetInvertProgress(bool bInInvertProgress)
```

[Разбор связанной реализации](symbols-0862.md#sym-861240)

<a id="sym-862107"></a>

## UCEClonerProgressExtension::GetInvertProgress

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 22 · function

```
bool UCEClonerProgressExtension::GetInvertProgress() const
```

AST · строки 22–25

```
24 Возвращает bInvertProgress
```

<a id="sym-862108"></a>

## UCEClonerProgressExtension::SetProgress

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 28 · prototype

```
void UCEClonerProgressExtension::SetProgress(float InProgress)
```

[Разбор связанной реализации](symbols-0862.md#sym-861241)

<a id="sym-862109"></a>

## UCEClonerProgressExtension::GetProgress

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 31 · function

```
float UCEClonerProgressExtension::GetProgress() const
```

AST · строки 31–34

```
33 Возвращает Progress
```

<a id="sym-862110"></a>

## UCEClonerProgressExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 39 · prototype

```
void UCEClonerProgressExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861243)

<a id="sym-862111"></a>

## UCEClonerProgressExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerProgressExtension.h, строка 44 · prototype

```
void UCEClonerProgressExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861242)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862112"></a>

## UCEClonerRangeExtension::UCEClonerRangeExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 16 · prototype

```
UCEClonerRangeExtension::UCEClonerRangeExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861244)

<a id="sym-862113"></a>

## UCEClonerRangeExtension::SetRangeEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 19 · prototype

```
void UCEClonerRangeExtension::SetRangeEnabled(bool bInRangeEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861245)

<a id="sym-862114"></a>

## UCEClonerRangeExtension::GetRangeEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 22 · function

```
bool UCEClonerRangeExtension::GetRangeEnabled() const
```

AST · строки 22–25

```
24 Возвращает bRangeEnabled
```

<a id="sym-862115"></a>

## UCEClonerRangeExtension::SetRangeMirrored

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 28 · prototype

```
void UCEClonerRangeExtension::SetRangeMirrored(bool bInMirrored)
```

[Разбор связанной реализации](symbols-0862.md#sym-861246)

<a id="sym-862116"></a>

## UCEClonerRangeExtension::GetRangeMirrored

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 31 · function

```
bool UCEClonerRangeExtension::GetRangeMirrored() const
```

AST · строки 31–34

```
33 Возвращает bRangeMirrored
```

<a id="sym-862117"></a>

## UCEClonerRangeExtension::SetRangeOffsetMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 37 · prototype

```
void UCEClonerRangeExtension::SetRangeOffsetMin(const FVector & InRangeOffsetMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861247)

<a id="sym-862118"></a>

## UCEClonerRangeExtension::GetRangeOffsetMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 40 · function

```
const FVector & UCEClonerRangeExtension::GetRangeOffsetMin() const
```

Границы Ctags · строки 40–43

```
42 Возвращает RangeOffsetMin
```

<a id="sym-862119"></a>

## UCEClonerRangeExtension::SetRangeOffsetMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 46 · prototype

```
void UCEClonerRangeExtension::SetRangeOffsetMax(const FVector & InRangeOffsetMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861248)

<a id="sym-862120"></a>

## UCEClonerRangeExtension::GetRangeOffsetMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 49 · function

```
const FVector & UCEClonerRangeExtension::GetRangeOffsetMax() const
```

Границы Ctags · строки 49–52

```
51 Возвращает RangeOffsetMax
```

<a id="sym-862121"></a>

## UCEClonerRangeExtension::SetRangeRotationMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 55 · prototype

```
void UCEClonerRangeExtension::SetRangeRotationMin(const FRotator & InRangeRotationMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861249)

<a id="sym-862122"></a>

## UCEClonerRangeExtension::GetRangeRotationMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 58 · function

```
const FRotator & UCEClonerRangeExtension::GetRangeRotationMin() const
```

Границы Ctags · строки 58–61

```
60 Возвращает RangeRotationMin
```

<a id="sym-862123"></a>

## UCEClonerRangeExtension::SetRangeRotationMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 64 · prototype

```
void UCEClonerRangeExtension::SetRangeRotationMax(const FRotator & InRangeRotationMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861250)

<a id="sym-862124"></a>

## UCEClonerRangeExtension::GetRangeRotationMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 67 · function

```
const FRotator & UCEClonerRangeExtension::GetRangeRotationMax() const
```

Границы Ctags · строки 67–70

```
69 Возвращает RangeRotationMax
```

<a id="sym-862125"></a>

## UCEClonerRangeExtension::SetRangeScaleUniform

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 73 · prototype

```
void UCEClonerRangeExtension::SetRangeScaleUniform(bool bInRangeScaleUniform)
```

[Разбор связанной реализации](symbols-0862.md#sym-861251)

<a id="sym-862126"></a>

## UCEClonerRangeExtension::GetRangeScaleUniform

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 76 · function

```
bool UCEClonerRangeExtension::GetRangeScaleUniform() const
```

AST · строки 76–79

```
78 Возвращает bRangeScaleUniform
```

<a id="sym-862127"></a>

## UCEClonerRangeExtension::SetRangeScaleMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 82 · prototype

```
void UCEClonerRangeExtension::SetRangeScaleMin(const FVector & InRangeScaleMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861252)

<a id="sym-862128"></a>

## UCEClonerRangeExtension::GetRangeScaleMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 85 · function

```
const FVector & UCEClonerRangeExtension::GetRangeScaleMin() const
```

Границы Ctags · строки 85–88

```
87 Возвращает RangeScaleMin
```

<a id="sym-862129"></a>

## UCEClonerRangeExtension::SetRangeScaleMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 91 · prototype

```
void UCEClonerRangeExtension::SetRangeScaleMax(const FVector & InRangeScaleMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861253)

<a id="sym-862130"></a>

## UCEClonerRangeExtension::GetRangeScaleMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 94 · function

```
const FVector & UCEClonerRangeExtension::GetRangeScaleMax() const
```

Границы Ctags · строки 94–97

```
96 Возвращает RangeScaleMax
```

<a id="sym-862131"></a>

## UCEClonerRangeExtension::SetRangeScaleUniformMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 100 · prototype

```
void UCEClonerRangeExtension::SetRangeScaleUniformMin(float InRangeScaleUniformMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861254)

<a id="sym-862132"></a>

## UCEClonerRangeExtension::GetRangeScaleUniformMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 103 · function

```
float UCEClonerRangeExtension::GetRangeScaleUniformMin() const
```

AST · строки 103–106

```
105 Возвращает RangeScaleUniformMin
```

<a id="sym-862133"></a>

## UCEClonerRangeExtension::SetRangeScaleUniformMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 109 · prototype

```
void UCEClonerRangeExtension::SetRangeScaleUniformMax(float InRangeScaleUniformMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861255)

<a id="sym-862134"></a>

## UCEClonerRangeExtension::GetRangeScaleUniformMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 112 · function

```
float UCEClonerRangeExtension::GetRangeScaleUniformMax() const
```

AST · строки 112–115

```
114 Возвращает RangeScaleUniformMax
```

<a id="sym-862135"></a>

## UCEClonerRangeExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 120 · prototype

```
void UCEClonerRangeExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861257)

<a id="sym-862136"></a>

## UCEClonerRangeExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerRangeExtension.h, строка 125 · prototype

```
void UCEClonerRangeExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861256)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862137"></a>

## UCEClonerStepExtension::UCEClonerStepExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 16 · prototype

```
UCEClonerStepExtension::UCEClonerStepExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861258)

<a id="sym-862138"></a>

## UCEClonerStepExtension::SetDeltaStepEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 19 · prototype

```
void UCEClonerStepExtension::SetDeltaStepEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861259)

<a id="sym-862139"></a>

## UCEClonerStepExtension::GetDeltaStepEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 22 · function

```
bool UCEClonerStepExtension::GetDeltaStepEnabled() const
```

AST · строки 22–25

```
24 Возвращает bDeltaStepEnabled
```

<a id="sym-862140"></a>

## UCEClonerStepExtension::SetDeltaStepPosition

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 28 · prototype

```
void UCEClonerStepExtension::SetDeltaStepPosition(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0862.md#sym-861260)

<a id="sym-862141"></a>

## UCEClonerStepExtension::GetDeltaStepPosition

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 31 · function

```
FVector UCEClonerStepExtension::GetDeltaStepPosition() const
```

AST · строки 31–34

```
33 Возвращает DeltaStepPosition
```

<a id="sym-862142"></a>

## UCEClonerStepExtension::SetDeltaStepRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 37 · prototype

```
void UCEClonerStepExtension::SetDeltaStepRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861261)

<a id="sym-862143"></a>

## UCEClonerStepExtension::GetDeltaStepRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 40 · function

```
FRotator UCEClonerStepExtension::GetDeltaStepRotation() const
```

AST · строки 40–43

```
42 Возвращает DeltaStepRotation
```

<a id="sym-862144"></a>

## UCEClonerStepExtension::SetDeltaStepScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 46 · prototype

```
void UCEClonerStepExtension::SetDeltaStepScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861262)

<a id="sym-862145"></a>

## UCEClonerStepExtension::GetDeltaStepScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 49 · function

```
FVector UCEClonerStepExtension::GetDeltaStepScale() const
```

AST · строки 49–52

```
51 Возвращает DeltaStepScale
```

<a id="sym-862146"></a>

## UCEClonerStepExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 57 · prototype

```
void UCEClonerStepExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861264)

<a id="sym-862147"></a>

## UCEClonerStepExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerStepExtension.h, строка 62 · prototype

```
void UCEClonerStepExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861263)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862148"></a>

## UCEClonerTextureExtension::UCEClonerTextureExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 27 · prototype

```
UCEClonerTextureExtension::UCEClonerTextureExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861266)

<a id="sym-862149"></a>

## UCEClonerTextureExtension::SetTextureEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 30 · prototype

```
void UCEClonerTextureExtension::SetTextureEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861267)

<a id="sym-862150"></a>

## UCEClonerTextureExtension::GetTextureEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 33 · function

```
bool UCEClonerTextureExtension::GetTextureEnabled() const
```

AST · строки 33–36

```
35 Возвращает bTextureEnabled
```

<a id="sym-862151"></a>

## UCEClonerTextureExtension::SetTextureProvider

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 39 · prototype

```
void UCEClonerTextureExtension::SetTextureProvider(ECEClonerTextureProvider InProvider)
```

[Разбор связанной реализации](symbols-0862.md#sym-861268)

<a id="sym-862152"></a>

## UCEClonerTextureExtension::GetTextureProvider

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 42 · function

```
ECEClonerTextureProvider UCEClonerTextureExtension::GetTextureProvider() const
```

AST · строки 42–45

```
44 Возвращает TextureProvider
```

<a id="sym-862153"></a>

## UCEClonerTextureExtension::SetCustomTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 48 · prototype

```
void UCEClonerTextureExtension::SetCustomTextureAsset(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0862.md#sym-861269)

<a id="sym-862154"></a>

## UCEClonerTextureExtension::GetCustomTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 51 · function

```
UTexture * UCEClonerTextureExtension::GetCustomTextureAsset() const
```

AST · строки 51–54

```
53 Возвращает CustomTextureAsset
```

<a id="sym-862155"></a>

## UCEClonerTextureExtension::SetTextureUVProvider

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 57 · prototype

```
void UCEClonerTextureExtension::SetTextureUVProvider(ECEClonerTextureProvider InProvider)
```

[Разбор связанной реализации](symbols-0862.md#sym-861270)

<a id="sym-862156"></a>

## UCEClonerTextureExtension::GetTextureUVProvider

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 60 · function

```
ECEClonerTextureProvider UCEClonerTextureExtension::GetTextureUVProvider() const
```

AST · строки 60–63

```
62 Возвращает TextureUVProvider
```

<a id="sym-862157"></a>

## UCEClonerTextureExtension::SetCustomTextureUVPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 66 · prototype

```
void UCEClonerTextureExtension::SetCustomTextureUVPlane(ECEClonerPlane InPlane)
```

[Разбор связанной реализации](symbols-0862.md#sym-861271)

<a id="sym-862158"></a>

## UCEClonerTextureExtension::GetCustomTextureUVPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 69 · function

```
ECEClonerPlane UCEClonerTextureExtension::GetCustomTextureUVPlane() const
```

AST · строки 69–72

```
71 Возвращает CustomTextureUVPlane
```

<a id="sym-862159"></a>

## UCEClonerTextureExtension::SetCustomTextureUVOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 75 · prototype

```
void UCEClonerTextureExtension::SetCustomTextureUVOffset(const FVector2D & InOffset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861272)

<a id="sym-862160"></a>

## UCEClonerTextureExtension::GetCustomTextureUVOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 78 · function

```
FVector2D UCEClonerTextureExtension::GetCustomTextureUVOffset() const
```

AST · строки 78–81

```
80 Возвращает CustomTextureUVOffset
```

<a id="sym-862161"></a>

## UCEClonerTextureExtension::SetCustomTextureUVRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 84 · prototype

```
void UCEClonerTextureExtension::SetCustomTextureUVRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861273)

<a id="sym-862162"></a>

## UCEClonerTextureExtension::GetCustomTextureUVRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 87 · function

```
float UCEClonerTextureExtension::GetCustomTextureUVRotation() const
```

AST · строки 87–90

```
89 Возвращает CustomTextureUVRotation
```

<a id="sym-862163"></a>

## UCEClonerTextureExtension::SetCustomTextureUVScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 93 · prototype

```
void UCEClonerTextureExtension::SetCustomTextureUVScale(const FVector2D & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861274)

<a id="sym-862164"></a>

## UCEClonerTextureExtension::GetCustomTextureUVScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 96 · function

```
FVector2D UCEClonerTextureExtension::GetCustomTextureUVScale() const
```

AST · строки 96–99

```
98 Возвращает CustomTextureUVScale
```

<a id="sym-862165"></a>

## UCEClonerTextureExtension::SetCustomTextureUVClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 102 · prototype

```
void UCEClonerTextureExtension::SetCustomTextureUVClamp(bool bInClamp)
```

[Разбор связанной реализации](symbols-0862.md#sym-861275)

<a id="sym-862166"></a>

## UCEClonerTextureExtension::GetCustomTextureUVClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 105 · function

```
bool UCEClonerTextureExtension::GetCustomTextureUVClamp() const
```

AST · строки 105–108

```
107 Возвращает bCustomTextureUVClamp
```

<a id="sym-862167"></a>

## UCEClonerTextureExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 113 · prototype

```
void UCEClonerTextureExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861265)

<a id="sym-862168"></a>

## UCEClonerTextureExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 118 · prototype

```
void UCEClonerTextureExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861276)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-862169"></a>

## UCEClonerTextureExtension::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 119 · prototype

```
bool UCEClonerTextureExtension::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861279)

<a id="sym-862170"></a>

## UCEClonerTextureExtension::OnExtensionDirtied

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerTextureExtension.h, строка 120 · prototype

```
void UCEClonerTextureExtension::OnExtensionDirtied(const UCEClonerExtensionBase * InExtension)
```

[Разбор связанной реализации](symbols-0862.md#sym-861280)

<a id="sym-862171"></a>

## UCEClonerCircleLayout::UCEClonerCircleLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 18 · function

```
UCEClonerCircleLayout::UCEClonerCircleLayout()
```

AST · строки 18–23

```
19 Инициализирует — : UCEClonerLayoutBase( TEXT("Circle") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerCircle.NS_ClonerCircle'") )
23 Пустое тело функции.
```

<a id="sym-862172"></a>

## UCEClonerCircleLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 26 · prototype

```
void UCEClonerCircleLayout::SetCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861281)

<a id="sym-862173"></a>

## UCEClonerCircleLayout::GetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 29 · function

```
int32 UCEClonerCircleLayout::GetCount() const
```

AST · строки 29–32

```
31 Возвращает Count
```

<a id="sym-862174"></a>

## UCEClonerCircleLayout::SetRingCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 35 · prototype

```
void UCEClonerCircleLayout::SetRingCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861282)

<a id="sym-862175"></a>

## UCEClonerCircleLayout::GetRingCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 38 · function

```
int32 UCEClonerCircleLayout::GetRingCount() const
```

AST · строки 38–41

```
40 Возвращает RingCount
```

<a id="sym-862176"></a>

## UCEClonerCircleLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 44 · prototype

```
void UCEClonerCircleLayout::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861283)

<a id="sym-862177"></a>

## UCEClonerCircleLayout::GetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 47 · function

```
float UCEClonerCircleLayout::GetRadius() const
```

AST · строки 47–50

```
49 Возвращает Radius
```

<a id="sym-862178"></a>

## UCEClonerCircleLayout::SetAngleStart

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 53 · prototype

```
void UCEClonerCircleLayout::SetAngleStart(float InAngleStart)
```

[Разбор связанной реализации](symbols-0862.md#sym-861284)

<a id="sym-862179"></a>

## UCEClonerCircleLayout::GetAngleStart

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 56 · function

```
float UCEClonerCircleLayout::GetAngleStart() const
```

AST · строки 56–59

```
58 Возвращает AngleStart
```

<a id="sym-862180"></a>

## UCEClonerCircleLayout::SetAngleRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 62 · prototype

```
void UCEClonerCircleLayout::SetAngleRatio(float InAngleRatio)
```

[Разбор связанной реализации](symbols-0862.md#sym-861285)

<a id="sym-862181"></a>

## UCEClonerCircleLayout::GetAngleRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 65 · function

```
float UCEClonerCircleLayout::GetAngleRatio() const
```

AST · строки 65–68

```
67 Возвращает AngleRatio
```

<a id="sym-862182"></a>

## UCEClonerCircleLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 71 · prototype

```
void UCEClonerCircleLayout::SetOrientMesh(bool bInOrientMesh)
```

[Разбор связанной реализации](symbols-0862.md#sym-861286)

<a id="sym-862183"></a>

## UCEClonerCircleLayout::GetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 74 · function

```
bool UCEClonerCircleLayout::GetOrientMesh() const
```

AST · строки 74–77

```
76 Возвращает bOrientMesh
```

<a id="sym-862184"></a>

## UCEClonerCircleLayout::SetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 80 · prototype

```
void UCEClonerCircleLayout::SetPlane(ECEClonerPlane InPlane)
```

[Разбор связанной реализации](symbols-0862.md#sym-861287)

<a id="sym-862185"></a>

## UCEClonerCircleLayout::GetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 83 · function

```
ECEClonerPlane UCEClonerCircleLayout::GetPlane() const
```

AST · строки 83–86

```
85 Возвращает Plane
```

<a id="sym-862186"></a>

## UCEClonerCircleLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 89 · prototype

```
void UCEClonerCircleLayout::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861288)

<a id="sym-862187"></a>

## UCEClonerCircleLayout::GetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 92 · function

```
const FRotator & UCEClonerCircleLayout::GetRotation() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Rotation
```

<a id="sym-862188"></a>

## UCEClonerCircleLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 98 · prototype

```
void UCEClonerCircleLayout::SetScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861289)

<a id="sym-862189"></a>

## UCEClonerCircleLayout::GetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 101 · function

```
const FVector & UCEClonerCircleLayout::GetScale() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Scale
```

<a id="sym-862190"></a>

## UCEClonerCircleLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 109 · prototype

```
void UCEClonerCircleLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861290)

<a id="sym-862191"></a>

## UCEClonerCircleLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCircleLayout.h, строка 114 · prototype

```
void UCEClonerCircleLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861291)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862192"></a>

## UCEClonerCylinderLayout::UCEClonerCylinderLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 18 · function

```
UCEClonerCylinderLayout::UCEClonerCylinderLayout()
```

AST · строки 18–23

```
19 Инициализирует — : UCEClonerLayoutBase( TEXT("Cylinder") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerCylinder.NS_ClonerCylinder'") )
23 Пустое тело функции.
```

<a id="sym-862193"></a>

## UCEClonerCylinderLayout::SetBaseCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 26 · prototype

```
void UCEClonerCylinderLayout::SetBaseCount(int32 InBaseCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861292)

<a id="sym-862194"></a>

## UCEClonerCylinderLayout::GetBaseCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 29 · function

```
int32 UCEClonerCylinderLayout::GetBaseCount() const
```

AST · строки 29–32

```
31 Возвращает BaseCount
```

<a id="sym-862195"></a>

## UCEClonerCylinderLayout::SetHeightCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 35 · prototype

```
void UCEClonerCylinderLayout::SetHeightCount(int32 InHeightCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861293)

<a id="sym-862196"></a>

## UCEClonerCylinderLayout::GetHeightCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 38 · function

```
int32 UCEClonerCylinderLayout::GetHeightCount() const
```

AST · строки 38–41

```
40 Возвращает HeightCount
```

<a id="sym-862197"></a>

## UCEClonerCylinderLayout::SetHeight

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 44 · prototype

```
void UCEClonerCylinderLayout::SetHeight(float InHeight)
```

[Разбор связанной реализации](symbols-0862.md#sym-861294)

<a id="sym-862198"></a>

## UCEClonerCylinderLayout::GetHeight

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 47 · function

```
float UCEClonerCylinderLayout::GetHeight() const
```

AST · строки 47–50

```
49 Возвращает Height
```

<a id="sym-862199"></a>

## UCEClonerCylinderLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 53 · prototype

```
void UCEClonerCylinderLayout::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861295)

<a id="sym-862200"></a>

## UCEClonerCylinderLayout::GetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 56 · function

```
float UCEClonerCylinderLayout::GetRadius() const
```

AST · строки 56–59

```
58 Возвращает Radius
```

<a id="sym-862201"></a>

## UCEClonerCylinderLayout::SetAngleStart

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 62 · prototype

```
void UCEClonerCylinderLayout::SetAngleStart(float InAngleStart)
```

[Разбор связанной реализации](symbols-0862.md#sym-861296)

<a id="sym-862202"></a>

## UCEClonerCylinderLayout::GetAngleStart

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 65 · function

```
float UCEClonerCylinderLayout::GetAngleStart() const
```

AST · строки 65–68

```
67 Возвращает AngleStart
```

<a id="sym-862203"></a>

## UCEClonerCylinderLayout::SetAngleRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 71 · prototype

```
void UCEClonerCylinderLayout::SetAngleRatio(float InAngleRatio)
```

[Разбор связанной реализации](symbols-0862.md#sym-861297)

<a id="sym-862204"></a>

## UCEClonerCylinderLayout::GetAngleRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 74 · function

```
float UCEClonerCylinderLayout::GetAngleRatio() const
```

AST · строки 74–77

```
76 Возвращает AngleRatio
```

<a id="sym-862205"></a>

## UCEClonerCylinderLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 80 · prototype

```
void UCEClonerCylinderLayout::SetOrientMesh(bool bInOrientMesh)
```

[Разбор связанной реализации](symbols-0862.md#sym-861298)

<a id="sym-862206"></a>

## UCEClonerCylinderLayout::GetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 83 · function

```
bool UCEClonerCylinderLayout::GetOrientMesh() const
```

AST · строки 83–86

```
85 Возвращает bOrientMesh
```

<a id="sym-862207"></a>

## UCEClonerCylinderLayout::SetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 89 · prototype

```
void UCEClonerCylinderLayout::SetPlane(ECEClonerPlane InPlane)
```

[Разбор связанной реализации](symbols-0862.md#sym-861299)

<a id="sym-862208"></a>

## UCEClonerCylinderLayout::GetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 92 · function

```
ECEClonerPlane UCEClonerCylinderLayout::GetPlane() const
```

AST · строки 92–95

```
94 Возвращает Plane
```

<a id="sym-862209"></a>

## UCEClonerCylinderLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 98 · prototype

```
void UCEClonerCylinderLayout::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861300)

<a id="sym-862210"></a>

## UCEClonerCylinderLayout::GetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 101 · function

```
const FRotator & UCEClonerCylinderLayout::GetRotation() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Rotation
```

<a id="sym-862211"></a>

## UCEClonerCylinderLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 107 · prototype

```
void UCEClonerCylinderLayout::SetScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861301)

<a id="sym-862212"></a>

## UCEClonerCylinderLayout::GetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 110 · function

```
const FVector & UCEClonerCylinderLayout::GetScale() const
```

Границы Ctags · строки 110–113

```
112 Возвращает Scale
```

<a id="sym-862213"></a>

## UCEClonerCylinderLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 118 · prototype

```
void UCEClonerCylinderLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861302)

<a id="sym-862214"></a>

## UCEClonerCylinderLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerCylinderLayout.h, строка 123 · prototype

```
void UCEClonerCylinderLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861303)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862215"></a>

## UCEClonerFreePlacementLayout::UCEClonerFreePlacementLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 16 · function

```
UCEClonerFreePlacementLayout::UCEClonerFreePlacementLayout()
```

AST · строки 16–21

```
17 Инициализирует — : UCEClonerLayoutBase( TEXT("FreePlacement") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerFreePlacement.NS_ClonerFreePlacement'") )
21 Пустое тело функции.
```

<a id="sym-862216"></a>

## UCEClonerFreePlacementLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 26 · prototype

```
void UCEClonerFreePlacementLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861304)

<a id="sym-862217"></a>

## UCEClonerFreePlacementLayout::OnLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 31 · prototype

```
void UCEClonerFreePlacementLayout::OnLayoutActive()
```

[Разбор связанной реализации](symbols-0862.md#sym-861305)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862218"></a>

## UCEClonerFreePlacementLayout::OnLayoutInactive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 32 · prototype

```
void UCEClonerFreePlacementLayout::OnLayoutInactive()
```

[Разбор связанной реализации](symbols-0862.md#sym-861306)

<a id="sym-862219"></a>

## UCEClonerFreePlacementLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 33 · prototype

```
void UCEClonerFreePlacementLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861307)

<a id="sym-862220"></a>

## UCEClonerFreePlacementLayout::OnClonerMeshUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 36 · prototype

```
void UCEClonerFreePlacementLayout::OnClonerMeshUpdated(UCEClonerComponent * InClonerComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861308)

<a id="sym-862221"></a>

## UCEClonerFreePlacementLayout::OnClonerActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 39 · prototype

```
void UCEClonerFreePlacementLayout::OnClonerActorAttached(UCEClonerComponent * InClonerComponent,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861309)

<a id="sym-862222"></a>

## UCEClonerFreePlacementLayout::OnClonerActorDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 40 · prototype

```
void UCEClonerFreePlacementLayout::OnClonerActorDetached(UCEClonerComponent * InClonerComponent,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861310)

<a id="sym-862223"></a>

## UCEClonerFreePlacementLayout::ApplyComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 41 · prototype

```
void UCEClonerFreePlacementLayout::ApplyComponentsSettings()
```

[Разбор связанной реализации](symbols-0862.md#sym-861311)

<a id="sym-862224"></a>

## UCEClonerFreePlacementLayout::RestoreComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 42 · prototype

```
void UCEClonerFreePlacementLayout::RestoreComponentsSettings()
```

[Разбор связанной реализации](symbols-0862.md#sym-861312)

<a id="sym-862225"></a>

## UCEClonerFreePlacementLayout::ApplyComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 43 · prototype

```
void UCEClonerFreePlacementLayout::ApplyComponentsSettings(AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861313)

<a id="sym-862226"></a>

## UCEClonerFreePlacementLayout::RestoreComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerFreePlacementLayout.h, строка 44 · prototype

```
void UCEClonerFreePlacementLayout::RestoreComponentsSettings(AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861314)

<a id="sym-862227"></a>

## UCEClonerGridLayout::UCEClonerGridLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 18 · function

```
UCEClonerGridLayout::UCEClonerGridLayout()
```

AST · строки 18–23

```
19 Инициализирует — : UCEClonerLayoutBase( TEXT("Grid") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerGrid.NS_ClonerGrid'") )
23 Пустое тело функции.
```

<a id="sym-862228"></a>

## UCEClonerGridLayout::SetCountX

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 26 · prototype

```
void UCEClonerGridLayout::SetCountX(int32 InCountX)
```

[Разбор связанной реализации](symbols-0862.md#sym-861315)

<a id="sym-862229"></a>

## UCEClonerGridLayout::GetCountX

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 29 · function

```
int32 UCEClonerGridLayout::GetCountX() const
```

AST · строки 29–32

```
31 Возвращает CountX
```

<a id="sym-862230"></a>

## UCEClonerGridLayout::SetCountY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 35 · prototype

```
void UCEClonerGridLayout::SetCountY(int32 InCountY)
```

[Разбор связанной реализации](symbols-0862.md#sym-861316)

<a id="sym-862231"></a>

## UCEClonerGridLayout::GetCountY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 38 · function

```
int32 UCEClonerGridLayout::GetCountY() const
```

AST · строки 38–41

```
40 Возвращает CountY
```

<a id="sym-862232"></a>

## UCEClonerGridLayout::SetCountZ

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 44 · prototype

```
void UCEClonerGridLayout::SetCountZ(int32 InCountZ)
```

[Разбор связанной реализации](symbols-0862.md#sym-861317)

<a id="sym-862233"></a>

## UCEClonerGridLayout::GetCountZ

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 47 · function

```
int32 UCEClonerGridLayout::GetCountZ() const
```

AST · строки 47–50

```
49 Возвращает CountZ
```

<a id="sym-862234"></a>

## UCEClonerGridLayout::SetSpacingX

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 53 · prototype

```
void UCEClonerGridLayout::SetSpacingX(float InSpacingX)
```

[Разбор связанной реализации](symbols-0862.md#sym-861318)

<a id="sym-862235"></a>

## UCEClonerGridLayout::GetSpacingX

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 56 · function

```
float UCEClonerGridLayout::GetSpacingX() const
```

AST · строки 56–59

```
58 Возвращает SpacingX
```

<a id="sym-862236"></a>

## UCEClonerGridLayout::SetSpacingY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 62 · prototype

```
void UCEClonerGridLayout::SetSpacingY(float InSpacingY)
```

[Разбор связанной реализации](symbols-0862.md#sym-861319)

<a id="sym-862237"></a>

## UCEClonerGridLayout::GetSpacingY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 65 · function

```
float UCEClonerGridLayout::GetSpacingY() const
```

AST · строки 65–68

```
67 Возвращает SpacingY
```

<a id="sym-862238"></a>

## UCEClonerGridLayout::SetSpacingZ

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 71 · prototype

```
void UCEClonerGridLayout::SetSpacingZ(float InSpacingZ)
```

[Разбор связанной реализации](symbols-0862.md#sym-861320)

<a id="sym-862239"></a>

## UCEClonerGridLayout::GetSpacingZ

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 74 · function

```
float UCEClonerGridLayout::GetSpacingZ() const
```

AST · строки 74–77

```
76 Возвращает SpacingZ
```

<a id="sym-862240"></a>

## UCEClonerGridLayout::SetTwistFactor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 80 · prototype

```
void UCEClonerGridLayout::SetTwistFactor(float InFactor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861321)

<a id="sym-862241"></a>

## UCEClonerGridLayout::GetTwistFactor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 83 · function

```
float UCEClonerGridLayout::GetTwistFactor() const
```

AST · строки 83–86

```
85 Возвращает TwistFactor
```

<a id="sym-862242"></a>

## UCEClonerGridLayout::SetTwistAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 89 · prototype

```
void UCEClonerGridLayout::SetTwistAxis(ECEClonerAxis InAxis)
```

[Разбор связанной реализации](symbols-0862.md#sym-861322)

<a id="sym-862243"></a>

## UCEClonerGridLayout::GetTwistAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 92 · function

```
ECEClonerAxis UCEClonerGridLayout::GetTwistAxis() const
```

AST · строки 92–95

```
94 Возвращает TwistAxis
```

<a id="sym-862244"></a>

## UCEClonerGridLayout::GetConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 99 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ECEClonerGridConstraint UCEClonerGridLayout::GetConstraint() const
```

AST · строки 99–102

```
101 Возвращает Constraint
```

<a id="sym-862245"></a>

## UCEClonerGridLayout::GetInvertConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 104 · function

```
bool UCEClonerGridLayout::GetInvertConstraint() const
```

AST · строки 104–107

```
106 Возвращает bInvertConstraint
```

<a id="sym-862246"></a>

## UCEClonerGridLayout::GetSphereConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 109 · function

```
const FCEClonerGridConstraintSphere & UCEClonerGridLayout::GetSphereConstraint() const
```

Границы Ctags · строки 109–112

```
111 Возвращает SphereConstraint
```

<a id="sym-862247"></a>

## UCEClonerGridLayout::GetCylinderConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 114 · function

```
const FCEClonerGridConstraintCylinder & UCEClonerGridLayout::GetCylinderConstraint() const
```

Границы Ctags · строки 114–117

```
116 Возвращает CylinderConstraint
```

<a id="sym-862248"></a>

## UCEClonerGridLayout::GetTextureConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 119 · function

```
const FCEClonerGridConstraintTexture & UCEClonerGridLayout::GetTextureConstraint() const
```

Границы Ctags · строки 119–122

```
121 Возвращает TextureConstraint
```

<a id="sym-862249"></a>

## UCEClonerGridLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 129 · prototype

```
void UCEClonerGridLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861323)

<a id="sym-862250"></a>

## UCEClonerGridLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerGridLayout.h, строка 134 · prototype

```
void UCEClonerGridLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861324)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862251"></a>

## UCEClonerHoneycombLayout::UCEClonerHoneycombLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 18 · function

```
UCEClonerHoneycombLayout::UCEClonerHoneycombLayout()
```

AST · строки 18–23

```
19 Инициализирует — : UCEClonerLayoutBase( TEXT("Honeycomb") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerHoneycomb.NS_ClonerHoneycomb'") )
23 Пустое тело функции.
```

<a id="sym-862252"></a>

## UCEClonerHoneycombLayout::SetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 26 · prototype

```
void UCEClonerHoneycombLayout::SetPlane(ECEClonerPlane InPlane)
```

[Разбор связанной реализации](symbols-0862.md#sym-861325)

<a id="sym-862253"></a>

## UCEClonerHoneycombLayout::GetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 29 · function

```
ECEClonerPlane UCEClonerHoneycombLayout::GetPlane() const
```

AST · строки 29–32

```
31 Возвращает Plane
```

<a id="sym-862254"></a>

## UCEClonerHoneycombLayout::SetWidthCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 35 · prototype

```
void UCEClonerHoneycombLayout::SetWidthCount(int32 InWidthCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861326)

<a id="sym-862255"></a>

## UCEClonerHoneycombLayout::GetWidthCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 38 · function

```
int32 UCEClonerHoneycombLayout::GetWidthCount() const
```

AST · строки 38–41

```
40 Возвращает WidthCount
```

<a id="sym-862256"></a>

## UCEClonerHoneycombLayout::SetHeightCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 44 · prototype

```
void UCEClonerHoneycombLayout::SetHeightCount(int32 InHeightCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861327)

<a id="sym-862257"></a>

## UCEClonerHoneycombLayout::GetHeightCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 47 · function

```
int32 UCEClonerHoneycombLayout::GetHeightCount() const
```

AST · строки 47–50

```
49 Возвращает HeightCount
```

<a id="sym-862258"></a>

## UCEClonerHoneycombLayout::SetWidthOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 53 · prototype

```
void UCEClonerHoneycombLayout::SetWidthOffset(float InWidthOffset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861328)

<a id="sym-862259"></a>

## UCEClonerHoneycombLayout::GetWidthOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 56 · function

```
float UCEClonerHoneycombLayout::GetWidthOffset() const
```

AST · строки 56–59

```
58 Возвращает WidthOffset
```

<a id="sym-862260"></a>

## UCEClonerHoneycombLayout::SetHeightOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 62 · prototype

```
void UCEClonerHoneycombLayout::SetHeightOffset(float InHeightOffset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861329)

<a id="sym-862261"></a>

## UCEClonerHoneycombLayout::GetHeightOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 65 · function

```
float UCEClonerHoneycombLayout::GetHeightOffset() const
```

AST · строки 65–68

```
67 Возвращает HeightOffset
```

<a id="sym-862262"></a>

## UCEClonerHoneycombLayout::SetHeightSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 71 · prototype

```
void UCEClonerHoneycombLayout::SetHeightSpacing(float InHeightSpacing)
```

[Разбор связанной реализации](symbols-0862.md#sym-861330)

<a id="sym-862263"></a>

## UCEClonerHoneycombLayout::GetHeightSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 74 · function

```
float UCEClonerHoneycombLayout::GetHeightSpacing() const
```

AST · строки 74–77

```
76 Возвращает HeightSpacing
```

<a id="sym-862264"></a>

## UCEClonerHoneycombLayout::SetWidthSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 80 · prototype

```
void UCEClonerHoneycombLayout::SetWidthSpacing(float InWidthSpacing)
```

[Разбор связанной реализации](symbols-0862.md#sym-861331)

<a id="sym-862265"></a>

## UCEClonerHoneycombLayout::GetWidthSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 83 · function

```
float UCEClonerHoneycombLayout::GetWidthSpacing() const
```

AST · строки 83–86

```
85 Возвращает WidthSpacing
```

<a id="sym-862266"></a>

## UCEClonerHoneycombLayout::SetTwistFactor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 89 · prototype

```
void UCEClonerHoneycombLayout::SetTwistFactor(float InFactor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861332)

<a id="sym-862267"></a>

## UCEClonerHoneycombLayout::GetTwistFactor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 92 · function

```
float UCEClonerHoneycombLayout::GetTwistFactor() const
```

AST · строки 92–95

```
94 Возвращает TwistFactor
```

<a id="sym-862268"></a>

## UCEClonerHoneycombLayout::SetTwistAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 98 · prototype

```
void UCEClonerHoneycombLayout::SetTwistAxis(ECEClonerAxis InAxis)
```

[Разбор связанной реализации](symbols-0862.md#sym-861333)

<a id="sym-862269"></a>

## UCEClonerHoneycombLayout::GetTwistAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 101 · function

```
ECEClonerAxis UCEClonerHoneycombLayout::GetTwistAxis() const
```

AST · строки 101–104

```
103 Возвращает TwistAxis
```

<a id="sym-862270"></a>

## UCEClonerHoneycombLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 109 · prototype

```
void UCEClonerHoneycombLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861334)

<a id="sym-862271"></a>

## UCEClonerHoneycombLayout::OnTwistAxisChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 113 · prototype

```
void UCEClonerHoneycombLayout::OnTwistAxisChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861335)

<a id="sym-862272"></a>

## UCEClonerHoneycombLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerHoneycombLayout.h, строка 116 · prototype

```
void UCEClonerHoneycombLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861336)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862273"></a>

## UCEClonerLayoutBase::UCEClonerLayoutBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 33 · function

```
UCEClonerLayoutBase::UCEClonerLayoutBase()
```

AST · строки 33–35

```
34 Инициализирует — : UCEClonerLayoutBase(NAME_None, FString())
35 Пустое тело функции.
```

<a id="sym-862274"></a>

## UCEClonerLayoutBase::UCEClonerLayoutBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 37 · function

```
UCEClonerLayoutBase::UCEClonerLayoutBase(const FName & InLayoutName,const FString & InLayoutAssetPath)
```

AST · строки 37–40

```
38 Инициализирует — : LayoutName(InLayoutName) , LayoutAssetPath(InLayoutAssetPath)
40 Пустое тело функции.
```

<a id="sym-862275"></a>

## UCEClonerLayoutBase::GetLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 43 · function

```
FName UCEClonerLayoutBase::GetLayoutName() const
```

AST · строки 43–46

```
45 Возвращает LayoutName
```

<a id="sym-862276"></a>

## UCEClonerLayoutBase::GetLayoutAssetPath

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 48 · function

```
const FString & UCEClonerLayoutBase::GetLayoutAssetPath() const
```

Границы Ctags · строки 48–51

```
50 Возвращает LayoutAssetPath
```

<a id="sym-862277"></a>

## UCEClonerLayoutBase::GetSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 53 · function

```
UNiagaraSystem * UCEClonerLayoutBase::GetSystem() const
```

AST · строки 53–56

```
55 Возвращает NiagaraSystem
```

<a id="sym-862278"></a>

## UCEClonerLayoutBase::GetMeshRenderer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 58 · function

```
UNiagaraMeshRendererProperties * UCEClonerLayoutBase::GetMeshRenderer() const
```

AST · строки 58–61

```
60 Возвращает MeshRenderer
```

<a id="sym-862279"></a>

## UCEClonerLayoutBase::OnLayoutLoadedDelegate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 63 · function

```
FOnClonerLayoutLoaded::RegistrationType & UCEClonerLayoutBase::OnLayoutLoadedDelegate()
```

Границы Ctags · строки 63–66

```
65 Возвращает OnClonerLayoutLoadedDelegate
```

<a id="sym-862280"></a>

## UCEClonerLayoutBase::GetClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 69 · prototype

```
UCEClonerComponent * UCEClonerLayoutBase::GetClonerComponent() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861360)

Комментарий исходника

```
Get the cloner component using this layout
```

<a id="sym-862281"></a>

## UCEClonerLayoutBase::GetClonerActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 72 · prototype

```
AActor * UCEClonerLayoutBase::GetClonerActor() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861361)

Комментарий исходника

```
Get the actor using this layout
```

<a id="sym-862282"></a>

## UCEClonerLayoutBase::UpdateLayoutParameters

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 75 · prototype

```
void UCEClonerLayoutBase::UpdateLayoutParameters()
```

[Разбор связанной реализации](symbols-0862.md#sym-861362)

Комментарий исходника

```
Updates all parameters handled by this layout
```

<a id="sym-862283"></a>

## UCEClonerLayoutBase::IsLayoutValid

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 78 · prototype

```
bool UCEClonerLayoutBase::IsLayoutValid() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861337)

Комментарий исходника

```
Checks if the niagara system asset is valid and usable with the cloner
```

<a id="sym-862284"></a>

## UCEClonerLayoutBase::IsLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 81 · prototype

```
bool UCEClonerLayoutBase::IsLayoutLoaded() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861338)

Комментарий исходника

```
Is this layout system cached and ready to be used
```

<a id="sym-862285"></a>

## UCEClonerLayoutBase::LoadLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 84 · prototype

```
void UCEClonerLayoutBase::LoadLayout()
```

[Разбор связанной реализации](symbols-0862.md#sym-861339)

Комментарий исходника

```
Load this layout system if not already loaded
```

<a id="sym-862286"></a>

## UCEClonerLayoutBase::UnloadLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 87 · prototype

```
bool UCEClonerLayoutBase::UnloadLayout()
```

[Разбор связанной реализации](symbols-0862.md#sym-861340)

Комментарий исходника

```
Free the loaded system and return to idle state
```

<a id="sym-862287"></a>

## UCEClonerLayoutBase::IsLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 91 · prototype

```
bool UCEClonerLayoutBase::IsLayoutActive() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861341)

Комментарий исходника

```
Is this layout system in use within the cloner
```

<a id="sym-862288"></a>

## UCEClonerLayoutBase::ActivateLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 94 · prototype

```
bool UCEClonerLayoutBase::ActivateLayout()
```

[Разбор связанной реализации](symbols-0862.md#sym-861342)

Комментарий исходника

```
Activate this layout system on the cloner, must be loaded first
```

<a id="sym-862289"></a>

## UCEClonerLayoutBase::DeactivateLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 97 · prototype

```
bool UCEClonerLayoutBase::DeactivateLayout()
```

[Разбор связанной реализации](symbols-0862.md#sym-861343)

Комментарий исходника

```
Deactivate this layout system if active
```

<a id="sym-862290"></a>

## UCEClonerLayoutBase::GetSupportedExtensions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 100 · prototype

```
TSet<TSubclassOf<UCEClonerExtensionBase>> UCEClonerLayoutBase::GetSupportedExtensions() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861344)

Комментарий исходника

```
Gets the cloner extensions supported by this layout
```

<a id="sym-862291"></a>

## UCEClonerLayoutBase::IsExtensionSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 103 · function

```
bool UCEClonerLayoutBase::IsExtensionSupported(const UCEClonerExtensionBase * InExtension) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-862292"></a>

## UCEClonerLayoutBase::MarkLayoutDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 109 · prototype

```
void UCEClonerLayoutBase::MarkLayoutDirty(bool bInUpdateCloner=true)
```

[Разбор связанной реализации](symbols-0862.md#sym-861363)

Комментарий исходника

```
Request refresh layout next tick
```

<a id="sym-862293"></a>

## UCEClonerLayoutBase::IsLayoutDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 112 · prototype

```
bool UCEClonerLayoutBase::IsLayoutDirty() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861345)

Комментарий исходника

```
Is the cloner not up to date with layout parameters
```

<a id="sym-862294"></a>

## UCEClonerLayoutBase::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 116 · prototype

```
void UCEClonerLayoutBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0862.md#sym-861346)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-862295"></a>

## UCEClonerLayoutBase::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 117 · prototype

```
void UCEClonerLayoutBase::PostLoad()
```

[Разбор связанной реализации](symbols-0862.md#sym-861347)

<a id="sym-862296"></a>

## UCEClonerLayoutBase::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 119 · prototype

```
void UCEClonerLayoutBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0862.md#sym-861348)

<a id="sym-862297"></a>

## UCEClonerLayoutBase::OnLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 124 · function

```
void UCEClonerLayoutBase::OnLayoutLoaded()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-862298"></a>

## UCEClonerLayoutBase::OnLayoutUnloaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 127 · function

```
void UCEClonerLayoutBase::OnLayoutUnloaded()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-862299"></a>

## UCEClonerLayoutBase::OnLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 130 · function

```
void UCEClonerLayoutBase::OnLayoutActive()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-862300"></a>

## UCEClonerLayoutBase::OnLayoutInactive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 133 · function

```
void UCEClonerLayoutBase::OnLayoutInactive()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-862301"></a>

## UCEClonerLayoutBase::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 136 · function

```
void UCEClonerLayoutBase::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-862302"></a>

## UCEClonerLayoutBase::OnLayoutPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 138 · prototype

```
void UCEClonerLayoutBase::OnLayoutPropertyChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861349)

<a id="sym-862303"></a>

## UCEClonerLayoutBase::OnSystemPackageLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 144 · prototype

```
void UCEClonerLayoutBase::OnSystemPackageLoaded(const FName & InName,UPackage * InPackage,EAsyncLoadingResult::Type InResult)
```

[Разбор связанной реализации](symbols-0862.md#sym-861350)

Комментарий исходника

```
Called when the system package was async loaded
```

<a id="sym-862304"></a>

## UCEClonerLayoutBase::OnSystemLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 145 · prototype

```
void UCEClonerLayoutBase::OnSystemLoaded()
```

[Разбор связанной реализации](symbols-0862.md#sym-861351)

<a id="sym-862305"></a>

## UCEClonerLayoutBase::CacheMeshRenderer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 148 · prototype

```
void UCEClonerLayoutBase::CacheMeshRenderer()
```

[Разбор связанной реализации](symbols-0862.md#sym-861352)

Комментарий исходника

```
Finds and cache first mesh renderer in emitter
```

<a id="sym-862306"></a>

## UCEClonerLayoutBase::BindCleanupDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 151 · prototype

```
void UCEClonerLayoutBase::BindCleanupDelegates()
```

[Разбор связанной реализации](symbols-0862.md#sym-861353)

Комментарий исходника

```
Bind delegates to clear resources during level or world cleanup
```

<a id="sym-862307"></a>

## UCEClonerLayoutBase::UnbindCleanupDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 152 · prototype

```
void UCEClonerLayoutBase::UnbindCleanupDelegates() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861354)

<a id="sym-862308"></a>

## UCEClonerLayoutBase::OnWorldCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 155 · prototype

```
void UCEClonerLayoutBase::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0862.md#sym-861355)

Комментарий исходника

```
When level is unloaded or world cleaned up, deactivate and unload layout
```

<a id="sym-862309"></a>

## UCEClonerLayoutBase::OnLevelCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 156 · prototype

```
void UCEClonerLayoutBase::OnLevelCleanup()
```

[Разбор связанной реализации](symbols-0862.md#sym-861356)

<a id="sym-862310"></a>

## UCEClonerLayoutBase::CleanOwnedSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 159 · prototype

```
void UCEClonerLayoutBase::CleanOwnedSystem() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861357)

Комментарий исходника

```
Marks niagara system owned by this layout garbage to avoid GC leak
```

<a id="sym-862311"></a>

## UCEClonerLayoutBase::GetLayoutHash

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 163 · prototype

```
FString UCEClonerLayoutBase::GetLayoutHash() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861358)

Комментарий исходника

```
Get the niagara system package hash
```

<a id="sym-862312"></a>

## UCEClonerLayoutBase::IsSystemHashMatching

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLayoutBase.h, строка 167 · prototype

```
bool UCEClonerLayoutBase::IsSystemHashMatching() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861359)

Комментарий исходника

```
Checks if cached hash matches package hash
```

<a id="sym-862313"></a>

## UCEClonerLineLayout::UCEClonerLineLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 18 · function

```
UCEClonerLineLayout::UCEClonerLineLayout()
```

AST · строки 18–23

```
19 Инициализирует — : UCEClonerLayoutBase( TEXT("Line") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerLine.NS_ClonerLine'") )
23 Пустое тело функции.
```

<a id="sym-862314"></a>

## UCEClonerLineLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 26 · prototype

```
void UCEClonerLineLayout::SetCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861364)

<a id="sym-862315"></a>

## UCEClonerLineLayout::GetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 29 · function

```
int32 UCEClonerLineLayout::GetCount() const
```

AST · строки 29–32

```
31 Возвращает Count
```

<a id="sym-862316"></a>

## UCEClonerLineLayout::SetSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 35 · prototype

```
void UCEClonerLineLayout::SetSpacing(float InSpacing)
```

[Разбор связанной реализации](symbols-0862.md#sym-861365)

<a id="sym-862317"></a>

## UCEClonerLineLayout::GetSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 38 · function

```
float UCEClonerLineLayout::GetSpacing() const
```

AST · строки 38–41

```
40 Возвращает Spacing
```

<a id="sym-862318"></a>

## UCEClonerLineLayout::SetAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 44 · prototype

```
void UCEClonerLineLayout::SetAxis(ECEClonerAxis InAxis)
```

[Разбор связанной реализации](symbols-0862.md#sym-861366)

<a id="sym-862319"></a>

## UCEClonerLineLayout::GetAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 47 · function

```
ECEClonerAxis UCEClonerLineLayout::GetAxis() const
```

AST · строки 47–50

```
49 Возвращает Axis
```

<a id="sym-862320"></a>

## UCEClonerLineLayout::SetDirection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 53 · prototype

```
void UCEClonerLineLayout::SetDirection(const FVector & InDirection)
```

[Разбор связанной реализации](symbols-0862.md#sym-861367)

<a id="sym-862321"></a>

## UCEClonerLineLayout::GetDirection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 56 · function

```
const FVector & UCEClonerLineLayout::GetDirection() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Direction
```

<a id="sym-862322"></a>

## UCEClonerLineLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 62 · prototype

```
void UCEClonerLineLayout::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861368)

<a id="sym-862323"></a>

## UCEClonerLineLayout::GetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 65 · function

```
const FRotator & UCEClonerLineLayout::GetRotation() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Rotation
```

<a id="sym-862324"></a>

## UCEClonerLineLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 73 · prototype

```
void UCEClonerLineLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861369)

<a id="sym-862325"></a>

## UCEClonerLineLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerLineLayout.h, строка 78 · prototype

```
void UCEClonerLineLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861370)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862326"></a>

## UCEClonerMeshLayout::GetSampleActorWeakName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 23 · prototype

```
FName UCEClonerMeshLayout::GetSampleActorWeakName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861371)

<a id="sym-862327"></a>

## UCEClonerMeshLayout::GetAssetName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 24 · prototype

```
FName UCEClonerMeshLayout::GetAssetName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861372)

<a id="sym-862328"></a>

## UCEClonerMeshLayout::UCEClonerMeshLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 27 · function

```
UCEClonerMeshLayout::UCEClonerMeshLayout()
```

AST · строки 27–32

```
28 Инициализирует — : UCEClonerLayoutBase( TEXT("Mesh") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerSampleMesh.NS_ClonerSampleMesh'") )
32 Пустое тело функции.
```

<a id="sym-862329"></a>

## UCEClonerMeshLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 35 · prototype

```
void UCEClonerMeshLayout::SetCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861373)

<a id="sym-862330"></a>

## UCEClonerMeshLayout::GetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 38 · function

```
int32 UCEClonerMeshLayout::GetCount() const
```

AST · строки 38–41

```
40 Возвращает Count
```

<a id="sym-862331"></a>

## UCEClonerMeshLayout::SetAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 44 · prototype

```
void UCEClonerMeshLayout::SetAsset(ECEClonerMeshAsset InAsset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861374)

<a id="sym-862332"></a>

## UCEClonerMeshLayout::GetAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 47 · function

```
ECEClonerMeshAsset UCEClonerMeshLayout::GetAsset() const
```

AST · строки 47–50

```
49 Возвращает Asset
```

<a id="sym-862333"></a>

## UCEClonerMeshLayout::SetSampleData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 53 · prototype

```
void UCEClonerMeshLayout::SetSampleData(ECEClonerMeshSampleData InSampleData)
```

[Разбор связанной реализации](symbols-0862.md#sym-861375)

<a id="sym-862334"></a>

## UCEClonerMeshLayout::GetSampleData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 56 · function

```
ECEClonerMeshSampleData UCEClonerMeshLayout::GetSampleData() const
```

AST · строки 56–59

```
58 Возвращает SampleData
```

<a id="sym-862335"></a>

## UCEClonerMeshLayout::SetSampleActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 62 · prototype

```
void UCEClonerMeshLayout::SetSampleActorWeak(const TWeakObjectPtr<AActor> & InSampleActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861376)

<a id="sym-862336"></a>

## UCEClonerMeshLayout::GetSampleActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 64 · function

```
TWeakObjectPtr<AActor> UCEClonerMeshLayout::GetSampleActorWeak() const
```

AST · строки 64–67

```
66 Возвращает SampleActorWeak
```

<a id="sym-862337"></a>

## UCEClonerMeshLayout::SetSampleActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 70 · prototype

```
void UCEClonerMeshLayout::SetSampleActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861377)

<a id="sym-862338"></a>

## UCEClonerMeshLayout::GetSampleActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 73 · function

```
AActor * UCEClonerMeshLayout::GetSampleActor() const
```

Возвращает результат SampleActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает SampleActorWeak.Get()
```

<a id="sym-862339"></a>

## UCEClonerMeshLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 81 · prototype

```
void UCEClonerMeshLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861378)

<a id="sym-862340"></a>

## UCEClonerMeshLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 86 · prototype

```
void UCEClonerMeshLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861379)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862341"></a>

## UCEClonerMeshLayout::OnSampleActorDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerMeshLayout.h, строка 90 · prototype

```
void UCEClonerMeshLayout::OnSampleActorDestroyed(AActor * InDestroyedActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861380)

<a id="sym-862342"></a>

## UCEClonerSphereRandomLayout::UCEClonerSphereRandomLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 17 · function

```
UCEClonerSphereRandomLayout::UCEClonerSphereRandomLayout()
```

AST · строки 17–22

```
18 Инициализирует — : UCEClonerLayoutBase( TEXT("SphereRandom") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerSphereRandom.NS_ClonerSphereRandom'") )
22 Пустое тело функции.
```

<a id="sym-862343"></a>

## UCEClonerSphereRandomLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 25 · prototype

```
void UCEClonerSphereRandomLayout::SetCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861381)

<a id="sym-862344"></a>

## UCEClonerSphereRandomLayout::GetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 28 · function

```
int32 UCEClonerSphereRandomLayout::GetCount() const
```

AST · строки 28–31

```
30 Возвращает Count
```

<a id="sym-862345"></a>

## UCEClonerSphereRandomLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 34 · prototype

```
void UCEClonerSphereRandomLayout::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861382)

<a id="sym-862346"></a>

## UCEClonerSphereRandomLayout::GetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 37 · function

```
float UCEClonerSphereRandomLayout::GetRadius() const
```

AST · строки 37–40

```
39 Возвращает Radius
```

<a id="sym-862347"></a>

## UCEClonerSphereRandomLayout::SetDistribution

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 43 · prototype

```
void UCEClonerSphereRandomLayout::SetDistribution(float InDistribution)
```

[Разбор связанной реализации](symbols-0862.md#sym-861383)

<a id="sym-862348"></a>

## UCEClonerSphereRandomLayout::GetDistribution

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 46 · function

```
float UCEClonerSphereRandomLayout::GetDistribution() const
```

AST · строки 46–49

```
48 Возвращает Distribution
```

<a id="sym-862349"></a>

## UCEClonerSphereRandomLayout::SetLongitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 52 · prototype

```
void UCEClonerSphereRandomLayout::SetLongitude(float InLongitude)
```

[Разбор связанной реализации](symbols-0862.md#sym-861384)

<a id="sym-862350"></a>

## UCEClonerSphereRandomLayout::GetLongitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 55 · function

```
float UCEClonerSphereRandomLayout::GetLongitude() const
```

AST · строки 55–58

```
57 Возвращает Longitude
```

<a id="sym-862351"></a>

## UCEClonerSphereRandomLayout::SetLatitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 61 · prototype

```
void UCEClonerSphereRandomLayout::SetLatitude(float InLatitude)
```

[Разбор связанной реализации](symbols-0862.md#sym-861385)

<a id="sym-862352"></a>

## UCEClonerSphereRandomLayout::GetLatitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 64 · function

```
float UCEClonerSphereRandomLayout::GetLatitude() const
```

AST · строки 64–67

```
66 Возвращает Latitude
```

<a id="sym-862353"></a>

## UCEClonerSphereRandomLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 70 · prototype

```
void UCEClonerSphereRandomLayout::SetOrientMesh(bool InbOrientMesh)
```

[Разбор связанной реализации](symbols-0862.md#sym-861386)

<a id="sym-862354"></a>

## UCEClonerSphereRandomLayout::GetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 73 · function

```
bool UCEClonerSphereRandomLayout::GetOrientMesh() const
```

AST · строки 73–76

```
75 Возвращает bOrientMesh
```

<a id="sym-862355"></a>

## UCEClonerSphereRandomLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 79 · prototype

```
void UCEClonerSphereRandomLayout::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861387)

<a id="sym-862356"></a>

## UCEClonerSphereRandomLayout::GetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 82 · function

```
FRotator UCEClonerSphereRandomLayout::GetRotation() const
```

AST · строки 82–85

```
84 Возвращает Rotation
```

<a id="sym-862357"></a>

## UCEClonerSphereRandomLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 88 · prototype

```
void UCEClonerSphereRandomLayout::SetScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861388)

<a id="sym-862358"></a>

## UCEClonerSphereRandomLayout::GetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 91 · function

```
FVector UCEClonerSphereRandomLayout::GetScale() const
```

AST · строки 91–94

```
93 Возвращает Scale
```

<a id="sym-862359"></a>

## UCEClonerSphereRandomLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 99 · prototype

```
void UCEClonerSphereRandomLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861389)

<a id="sym-862360"></a>

## UCEClonerSphereRandomLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereRandomLayout.h, строка 104 · prototype

```
void UCEClonerSphereRandomLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861390)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862361"></a>

## UCEClonerSphereUniformLayout::UCEClonerSphereUniformLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 17 · function

```
UCEClonerSphereUniformLayout::UCEClonerSphereUniformLayout()
```

AST · строки 17–22

```
18 Инициализирует — : UCEClonerLayoutBase( TEXT("SphereUniform") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerSphere.NS_ClonerSphere'") )
22 Пустое тело функции.
```

<a id="sym-862362"></a>

## UCEClonerSphereUniformLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 25 · prototype

```
void UCEClonerSphereUniformLayout::SetCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861391)

<a id="sym-862363"></a>

## UCEClonerSphereUniformLayout::GetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 28 · function

```
int32 UCEClonerSphereUniformLayout::GetCount() const
```

AST · строки 28–31

```
30 Возвращает Count
```

<a id="sym-862364"></a>

## UCEClonerSphereUniformLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 34 · prototype

```
void UCEClonerSphereUniformLayout::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861392)

<a id="sym-862365"></a>

## UCEClonerSphereUniformLayout::GetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 37 · function

```
float UCEClonerSphereUniformLayout::GetRadius() const
```

AST · строки 37–40

```
39 Возвращает Radius
```

<a id="sym-862366"></a>

## UCEClonerSphereUniformLayout::SetRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 43 · prototype

```
void UCEClonerSphereUniformLayout::SetRatio(float InRatio)
```

[Разбор связанной реализации](symbols-0862.md#sym-861393)

<a id="sym-862367"></a>

## UCEClonerSphereUniformLayout::GetRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 46 · function

```
float UCEClonerSphereUniformLayout::GetRatio() const
```

AST · строки 46–49

```
48 Возвращает Ratio
```

<a id="sym-862368"></a>

## UCEClonerSphereUniformLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 52 · prototype

```
void UCEClonerSphereUniformLayout::SetOrientMesh(bool InbOrientMesh)
```

[Разбор связанной реализации](symbols-0862.md#sym-861394)

<a id="sym-862369"></a>

## UCEClonerSphereUniformLayout::GetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 55 · function

```
bool UCEClonerSphereUniformLayout::GetOrientMesh() const
```

AST · строки 55–58

```
57 Возвращает bOrientMesh
```

<a id="sym-862370"></a>

## UCEClonerSphereUniformLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 61 · prototype

```
void UCEClonerSphereUniformLayout::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861395)

<a id="sym-862371"></a>

## UCEClonerSphereUniformLayout::GetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 64 · function

```
FRotator UCEClonerSphereUniformLayout::GetRotation() const
```

AST · строки 64–67

```
66 Возвращает Rotation
```

<a id="sym-862372"></a>

## UCEClonerSphereUniformLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 70 · prototype

```
void UCEClonerSphereUniformLayout::SetScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861396)

<a id="sym-862373"></a>

## UCEClonerSphereUniformLayout::GetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 73 · function

```
FVector UCEClonerSphereUniformLayout::GetScale() const
```

AST · строки 73–76

```
75 Возвращает Scale
```

<a id="sym-862374"></a>

## UCEClonerSphereUniformLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 81 · prototype

```
void UCEClonerSphereUniformLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861397)

<a id="sym-862375"></a>

## UCEClonerSphereUniformLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSphereUniformLayout.h, строка 86 · prototype

```
void UCEClonerSphereUniformLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861398)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862376"></a>

## UCEClonerSplineLayout::GetSplineActorWeakName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 22 · prototype

```
FName UCEClonerSplineLayout::GetSplineActorWeakName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861399)

<a id="sym-862377"></a>

## UCEClonerSplineLayout::UCEClonerSplineLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 25 · function

```
UCEClonerSplineLayout::UCEClonerSplineLayout()
```

AST · строки 25–30

```
26 Инициализирует — : UCEClonerLayoutBase( TEXT("Spline") , TEXT("/Script/Niagara.NiagaraSystem'/ClonerEffector/Systems/NS_ClonerSampleSpline.NS_ClonerSampleSpline'") )
30 Пустое тело функции.
```

<a id="sym-862378"></a>

## UCEClonerSplineLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 33 · prototype

```
void UCEClonerSplineLayout::SetCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861400)

<a id="sym-862379"></a>

## UCEClonerSplineLayout::GetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 36 · function

```
int32 UCEClonerSplineLayout::GetCount() const
```

AST · строки 36–39

```
38 Возвращает Count
```

<a id="sym-862380"></a>

## UCEClonerSplineLayout::SetSplineActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 42 · prototype

```
void UCEClonerSplineLayout::SetSplineActorWeak(const TWeakObjectPtr<AActor> & InSplineActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861401)

<a id="sym-862381"></a>

## UCEClonerSplineLayout::GetSplineActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 44 · function

```
TWeakObjectPtr<AActor> UCEClonerSplineLayout::GetSplineActorWeak() const
```

AST · строки 44–47

```
46 Возвращает SplineActorWeak
```

<a id="sym-862382"></a>

## UCEClonerSplineLayout::SetSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 50 · prototype

```
void UCEClonerSplineLayout::SetSplineActor(AActor * InSplineActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861402)

<a id="sym-862383"></a>

## UCEClonerSplineLayout::GetSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 53 · function

```
AActor * UCEClonerSplineLayout::GetSplineActor() const
```

Возвращает результат SplineActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SplineActorWeak.Get()
```

<a id="sym-862384"></a>

## UCEClonerSplineLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 59 · prototype

```
void UCEClonerSplineLayout::SetOrientMesh(bool bInOrientMesh)
```

[Разбор связанной реализации](symbols-0862.md#sym-861403)

<a id="sym-862385"></a>

## UCEClonerSplineLayout::GetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 62 · function

```
bool UCEClonerSplineLayout::GetOrientMesh() const
```

AST · строки 62–65

```
64 Возвращает bOrientMesh
```

<a id="sym-862386"></a>

## UCEClonerSplineLayout::SpawnLinkedSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 70 · prototype

```
void UCEClonerSplineLayout::SpawnLinkedSplineActor()
```

[Разбор связанной реализации](symbols-0862.md#sym-861404)

Комментарий исходника

```
Spawns an actor with a spline component and linked it to this cloner layout
```

<a id="sym-862387"></a>

## UCEClonerSplineLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 76 · prototype

```
void UCEClonerSplineLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861405)

<a id="sym-862388"></a>

## UCEClonerSplineLayout::OnLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 81 · prototype

```
void UCEClonerSplineLayout::OnLayoutActive()
```

[Разбор связанной реализации](symbols-0862.md#sym-861406)

Комментарий исходника

```
~ Begin UCEClonerLayoutBase
```

<a id="sym-862389"></a>

## UCEClonerSplineLayout::OnLayoutInactive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 82 · prototype

```
void UCEClonerSplineLayout::OnLayoutInactive()
```

[Разбор связанной реализации](symbols-0862.md#sym-861407)

<a id="sym-862390"></a>

## UCEClonerSplineLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 83 · prototype

```
void UCEClonerSplineLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861408)

<a id="sym-862391"></a>

## UCEClonerSplineLayout::OnSampleSplineRenderStateUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 86 · prototype

```
void UCEClonerSplineLayout::OnSampleSplineRenderStateUpdated(UActorComponent & InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861409)

<a id="sym-862392"></a>

## UCEClonerSplineLayout::OnSampleSplineDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Layouts/CEClonerSplineLayout.h, строка 99 · prototype

```
void UCEClonerSplineLayout::OnSampleSplineDestroyed(AActor * InDestroyedActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861410)

<a id="sym-862393"></a>

## ACEEffectorActor::ACEEffectorActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 30 · prototype

```
ACEEffectorActor::ACEEffectorActor()
```

[Разбор связанной реализации](symbols-0862.md#sym-861412)

<a id="sym-862394"></a>

## ACEEffectorActor::GetEffectorComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 33 · function

```
UCEEffectorComponent * ACEEffectorActor::GetEffectorComponent() const
```

AST · строки 33–36

```
35 Возвращает EffectorComponent
```

<a id="sym-862395"></a>

## ACEEffectorActor::GetDefaultActorLabel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 40 · prototype

```
FString ACEEffectorActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861413)

<a id="sym-862396"></a>

## ACEEffectorActor::Serialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 46 · prototype

```
void ACEEffectorActor::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0862.md#sym-861414)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-862397"></a>

## ACEEffectorActor::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 47 · prototype

```
void ACEEffectorActor::PostLoad()
```

[Разбор связанной реализации](symbols-0862.md#sym-861415)

<a id="sym-862398"></a>

## ACEEffectorActor::MigrateDeprecatedProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 51 · prototype

```
void ACEEffectorActor::MigrateDeprecatedProperties()
```

[Разбор связанной реализации](symbols-0862.md#sym-861416)

<a id="sym-862399"></a>

## ACEEffectorActor::RegisterToChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorActor.h, строка 52 · prototype

```
void ACEEffectorActor::RegisterToChannel() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861417)

<a id="sym-862400"></a>

## UCEEffectorComponent::GetModeNamePropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 36 · prototype

```
FName UCEEffectorComponent::GetModeNamePropertyName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861418)

<a id="sym-862401"></a>

## UCEEffectorComponent::GetTypeNamePropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 38 · prototype

```
FName UCEEffectorComponent::GetTypeNamePropertyName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861419)

<a id="sym-862402"></a>

## UCEEffectorComponent::UCEEffectorComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 41 · prototype

```
UCEEffectorComponent::UCEEffectorComponent()
```

[Разбор связанной реализации](symbols-0862.md#sym-861420)

<a id="sym-862403"></a>

## UCEEffectorComponent::SetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 44 · prototype

```
void UCEEffectorComponent::SetEnabled(bool bInEnable)
```

[Разбор связанной реализации](symbols-0862.md#sym-861421)

<a id="sym-862404"></a>

## UCEEffectorComponent::GetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 47 · function

```
bool UCEEffectorComponent::GetEnabled() const
```

AST · строки 47–50

```
49 Возвращает bEnabled
```

<a id="sym-862405"></a>

## UCEEffectorComponent::SetColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 53 · prototype

```
void UCEEffectorComponent::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861456)

<a id="sym-862406"></a>

## UCEEffectorComponent::GetColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 56 · function

```
const FLinearColor & UCEEffectorComponent::GetColor() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Color
```

<a id="sym-862407"></a>

## UCEEffectorComponent::SetMagnitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 62 · prototype

```
void UCEEffectorComponent::SetMagnitude(float InMagnitude)
```

[Разбор связанной реализации](symbols-0862.md#sym-861422)

<a id="sym-862408"></a>

## UCEEffectorComponent::GetMagnitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 65 · function

```
float UCEEffectorComponent::GetMagnitude() const
```

AST · строки 65–68

```
67 Возвращает Magnitude
```

<a id="sym-862409"></a>

## UCEEffectorComponent::SetTypeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 71 · prototype

```
void UCEEffectorComponent::SetTypeName(FName InTypeName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861423)

<a id="sym-862410"></a>

## UCEEffectorComponent::GetTypeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 74 · function

```
FName UCEEffectorComponent::GetTypeName() const
```

AST · строки 74–77

```
76 Возвращает TypeName
```

<a id="sym-862411"></a>

## UCEEffectorComponent::SetTypeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 80 · prototype

```
void UCEEffectorComponent::SetTypeClass(TSubclassOf<UCEEffectorTypeBase> InTypeClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861424)

<a id="sym-862412"></a>

## UCEEffectorComponent::GetTypeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 83 · prototype

```
TSubclassOf<UCEEffectorTypeBase> UCEEffectorComponent::GetTypeClass() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861425)

<a id="sym-862413"></a>

## UCEEffectorComponent::SetModeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 86 · prototype

```
void UCEEffectorComponent::SetModeName(FName InModeName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861426)

<a id="sym-862414"></a>

## UCEEffectorComponent::GetModeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 89 · function

```
FName UCEEffectorComponent::GetModeName() const
```

AST · строки 89–92

```
91 Возвращает ModeName
```

<a id="sym-862415"></a>

## UCEEffectorComponent::SetModeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 95 · prototype

```
void UCEEffectorComponent::SetModeClass(TSubclassOf<UCEEffectorModeBase> InModeClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861427)

<a id="sym-862416"></a>

## UCEEffectorComponent::GetModeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 98 · prototype

```
TSubclassOf<UCEEffectorModeBase> UCEEffectorComponent::GetModeClass() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861428)

<a id="sym-862417"></a>

## UCEEffectorComponent::SetVisualizerComponentVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 102 · prototype

```
void UCEEffectorComponent::SetVisualizerComponentVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0862.md#sym-861450)

<a id="sym-862418"></a>

## UCEEffectorComponent::GetVisualizerComponentVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 105 · function

```
bool UCEEffectorComponent::GetVisualizerComponentVisible() const
```

AST · строки 105–108

```
107 Возвращает bVisualizerComponentVisible
```

<a id="sym-862419"></a>

## UCEEffectorComponent::SetVisualizerSpriteVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 111 · prototype

```
void UCEEffectorComponent::SetVisualizerSpriteVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0862.md#sym-861451)

<a id="sym-862420"></a>

## UCEEffectorComponent::GetVisualizerSpriteVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 114 · function

```
bool UCEEffectorComponent::GetVisualizerSpriteVisible() const
```

AST · строки 114–117

```
116 Возвращает bVisualizerSpriteVisible
```

<a id="sym-862421"></a>

## UCEEffectorComponent::AddVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 119 · prototype

```
int32 UCEEffectorComponent::AddVisualizerComponent(UDynamicMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861452)

<a id="sym-862422"></a>

## UCEEffectorComponent::UpdateVisualizer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 122 · prototype

```
void UCEEffectorComponent::UpdateVisualizer(int32 InVisualizerIndex,TFunctionRef<void (UDynamicMesh *)> InMeshFunction) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861453)

Комментарий исходника

```
Updates a specific mesh visualizers based on its index
```

<a id="sym-862423"></a>

## UCEEffectorComponent::SetVisualizerColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 124 · prototype

```
void UCEEffectorComponent::SetVisualizerColor(int32 InVisualizerIndex,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861455)

<a id="sym-862424"></a>

## UCEEffectorComponent::GetClonerExtensionsWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 128 · prototype

```
TConstArrayView<TWeakObjectPtr<UCEClonerEffectorExtension>> UCEEffectorComponent::GetClonerExtensionsWeak() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861429)

Комментарий исходника

```
Get linked cloners
```

<a id="sym-862425"></a>

## UCEEffectorComponent::GetChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 131 · prototype

```
FCEClonerEffectorChannelData & UCEEffectorComponent::GetChannelData()
```

[Разбор связанной реализации](symbols-0862.md#sym-861430)

Комментарий исходника

```
Get the effector channel data
```

<a id="sym-862426"></a>

## UCEEffectorComponent::GetChannelIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 135 · prototype

```
int32 UCEEffectorComponent::GetChannelIdentifier() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861433)

Комментарий исходника

```
Get the effector channel identifier
```

<a id="sym-862427"></a>

## UCEEffectorComponent::OnClonerLinked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 137 · prototype

```
void UCEEffectorComponent::OnClonerLinked(UCEClonerEffectorExtension * InClonerExtension)
```

[Разбор связанной реализации](symbols-0862.md#sym-861435)

<a id="sym-862428"></a>

## UCEEffectorComponent::OnClonerUnlinked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 138 · prototype

```
void UCEEffectorComponent::OnClonerUnlinked(UCEClonerEffectorExtension * InClonerExtension)
```

[Разбор связанной реализации](symbols-0862.md#sym-861436)

<a id="sym-862429"></a>

## UCEEffectorComponent::GetActiveType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 143 · function

```
InTypeClass * UCEEffectorComponent::GetActiveType() const
```

AST · строки 143–146

```
145 Возвращает Cast<InTypeClass>(GetActiveType())
```

<a id="sym-862430"></a>

## UCEEffectorComponent::GetActiveType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 149 · function

```
UCEEffectorTypeBase * UCEEffectorComponent::GetActiveType() const
```

AST · строки 149–152

```
151 Возвращает ActiveType
```

<a id="sym-862431"></a>

## UCEEffectorComponent::GetActiveType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 157 · function

```
InModeClass * UCEEffectorComponent::GetActiveType() const
```

AST · строки 157–160

```
159 Возвращает Cast<InModeClass>(GetActiveMode())
```

<a id="sym-862432"></a>

## UCEEffectorComponent::GetActiveMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 163 · function

```
UCEEffectorModeBase * UCEEffectorComponent::GetActiveMode() const
```

AST · строки 163–166

```
165 Возвращает ActiveMode
```

<a id="sym-862433"></a>

## UCEEffectorComponent::GetActiveEffects

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 168 · function

```
TConstArrayView<TObjectPtr<UCEEffectorEffectBase>> UCEEffectorComponent::GetActiveEffects() const
```

AST · строки 168–171

```
170 Возвращает ActiveEffects
```

<a id="sym-862434"></a>

## UCEEffectorComponent::GetActiveEffects

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 174 · prototype

```
void UCEEffectorComponent::GetActiveEffects(TArray<UCEEffectorEffectBase * > & OutEffects) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861437)

<a id="sym-862435"></a>

## UCEEffectorComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 177 · prototype

```
UCEEffectorExtensionBase * UCEEffectorComponent::GetExtension(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861438)

<a id="sym-862436"></a>

## UCEEffectorComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 180 · function

```
InExtensionClass * UCEEffectorComponent::GetExtension() const
```

AST · строки 180–183

```
182 Возвращает Cast<InExtensionClass>(GetExtension(InExtensionClass::StaticClass()))
```

<a id="sym-862437"></a>

## UCEEffectorComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 185 · prototype

```
UCEEffectorExtensionBase * UCEEffectorComponent::GetExtension(FName InExtensionName) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861439)

<a id="sym-862438"></a>

## UCEEffectorComponent::RequestClonerUpdate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 187 · prototype

```
void UCEEffectorComponent::RequestClonerUpdate(bool bInImmediate)
```

[Разбор связанной реализации](symbols-0862.md#sym-861440)

<a id="sym-862439"></a>

## UCEEffectorComponent::OnComponentCreated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 191 · prototype

```
void UCEEffectorComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861442)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-862440"></a>

## UCEEffectorComponent::OnComponentDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 192 · prototype

```
void UCEEffectorComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0862.md#sym-861443)

<a id="sym-862441"></a>

## UCEEffectorComponent::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 197 · prototype

```
void UCEEffectorComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861448)

<a id="sym-862442"></a>

## UCEEffectorComponent::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 198 · prototype

```
void UCEEffectorComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0862.md#sym-861449)

<a id="sym-862443"></a>

## UCEEffectorComponent::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 200 · prototype

```
void UCEEffectorComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0862.md#sym-861444)

<a id="sym-862444"></a>

## UCEEffectorComponent::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 201 · prototype

```
void UCEEffectorComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0862.md#sym-861445)

<a id="sym-862445"></a>

## UCEEffectorComponent::PostDuplicate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 202 · prototype

```
void UCEEffectorComponent::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861446)

<a id="sym-862446"></a>

## UCEEffectorComponent::ForceRefreshLinkedCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 207 · prototype

```
void UCEEffectorComponent::ForceRefreshLinkedCloners()
```

[Разбор связанной реализации](symbols-0862.md#sym-861447)

<a id="sym-862447"></a>

## UCEEffectorComponent::RegisterToChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 257 · prototype

```
void UCEEffectorComponent::RegisterToChannel()
```

[Разбор связанной реализации](symbols-0862.md#sym-861431)

<a id="sym-862448"></a>

## UCEEffectorComponent::UnregisterFromChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 258 · prototype

```
void UCEEffectorComponent::UnregisterFromChannel()
```

[Разбор связанной реализации](symbols-0862.md#sym-861432)

<a id="sym-862449"></a>

## UCEEffectorComponent::OnTransformUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 259 · prototype

```
void UCEEffectorComponent::OnTransformUpdated(USceneComponent * InComponent,EUpdateTransformFlags InFlags,ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-0862.md#sym-861434)

<a id="sym-862450"></a>

## UCEEffectorComponent::OnEnabledChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 261 · prototype

```
void UCEEffectorComponent::OnEnabledChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861457)

<a id="sym-862451"></a>

## UCEEffectorComponent::OnEffectorEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 262 · prototype

```
void UCEEffectorComponent::OnEffectorEnabled()
```

[Разбор связанной реализации](symbols-0862.md#sym-861458)

<a id="sym-862452"></a>

## UCEEffectorComponent::OnEffectorDisabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 263 · prototype

```
void UCEEffectorComponent::OnEffectorDisabled()
```

[Разбор связанной реализации](symbols-0862.md#sym-861459)

<a id="sym-862453"></a>

## UCEEffectorComponent::OnEffectorSetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 264 · prototype

```
void UCEEffectorComponent::OnEffectorSetEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

[Разбор связанной реализации](symbols-0862.md#sym-861460)

<a id="sym-862454"></a>

## UCEEffectorComponent::OnEffectorOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 266 · prototype

```
void UCEEffectorComponent::OnEffectorOptionsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861461)

<a id="sym-862455"></a>

## UCEEffectorComponent::OnTypeNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 267 · prototype

```
void UCEEffectorComponent::OnTypeNameChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861462)

<a id="sym-862456"></a>

## UCEEffectorComponent::OnModeNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 268 · prototype

```
void UCEEffectorComponent::OnModeNameChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861463)

<a id="sym-862457"></a>

## UCEEffectorComponent::OnEffectsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 269 · prototype

```
void UCEEffectorComponent::OnEffectsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861464)

<a id="sym-862458"></a>

## UCEEffectorComponent::OnVisualizerOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 272 · prototype

```
void UCEEffectorComponent::OnVisualizerOptionsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861465)

<a id="sym-862459"></a>

## UCEEffectorComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 277 · function

```
InExtensionClass * UCEEffectorComponent::FindOrAddExtension()
```

AST · строки 277–280

```
279 Возвращает Cast<InExtensionClass>(FindOrAddExtension(InExtensionClass::StaticClass()))
```

<a id="sym-862460"></a>

## UCEEffectorComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 282 · prototype

```
UCEEffectorExtensionBase * UCEEffectorComponent::FindOrAddExtension(FName InExtensionName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861469)

<a id="sym-862461"></a>

## UCEEffectorComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 283 · prototype

```
UCEEffectorExtensionBase * UCEEffectorComponent::FindOrAddExtension(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861468)

<a id="sym-862462"></a>

## UCEEffectorComponent::GetEffectorTypeNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 287 · prototype

```
TArray<FName> UCEEffectorComponent::GetEffectorTypeNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861466)

Комментарий исходника

```
Gets all type names available
```

<a id="sym-862463"></a>

## UCEEffectorComponent::GetEffectorModeNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorComponent.h, строка 291 · prototype

```
TArray<FName> UCEEffectorComponent::GetEffectorModeNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861467)

Комментарий исходника

```
Gets all mode names available
```

<a id="sym-862464"></a>

## UCEEffectorExtensionBase::UCEEffectorExtensionBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 18 · function

```
UCEEffectorExtensionBase::UCEEffectorExtensionBase()
```

AST · строки 18–22

```
19 Инициализирует — : UCEEffectorExtensionBase( NAME_None )
22 Пустое тело функции.
```

<a id="sym-862465"></a>

## UCEEffectorExtensionBase::UCEEffectorExtensionBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 24 · function

```
UCEEffectorExtensionBase::UCEEffectorExtensionBase(FName InExtensionName)
```

AST · строки 24–26

```
25 Инициализирует — : ExtensionName(InExtensionName)
26 Пустое тело функции.
```

<a id="sym-862466"></a>

## UCEEffectorExtensionBase::GetExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 29 · function

```
FName UCEEffectorExtensionBase::GetExtensionName() const
```

AST · строки 29–32

```
31 Возвращает ExtensionName
```

<a id="sym-862467"></a>

## UCEEffectorExtensionBase::GetExtensionSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 35 · prototype

```
FCEExtensionSection UCEEffectorExtensionBase::GetExtensionSection() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861470)

<a id="sym-862468"></a>

## UCEEffectorExtensionBase::GetEffectorComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 39 · prototype

```
UCEEffectorComponent * UCEEffectorExtensionBase::GetEffectorComponent() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861471)

Комментарий исходника

```
Get the effector component using this extension
```

<a id="sym-862469"></a>

## UCEEffectorExtensionBase::UpdateExtensionParameters

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 42 · prototype

```
void UCEEffectorExtensionBase::UpdateExtensionParameters(bool bInUpdateLinkedCloners=false)
```

[Разбор связанной реализации](symbols-0862.md#sym-861472)

Комментарий исходника

```
Request refresh extension next tick
```

<a id="sym-862470"></a>

## UCEEffectorExtensionBase::ActivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 45 · prototype

```
void UCEEffectorExtensionBase::ActivateExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861473)

Комментарий исходника

```
Enable this extension
```

<a id="sym-862471"></a>

## UCEEffectorExtensionBase::DeactivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 48 · prototype

```
void UCEEffectorExtensionBase::DeactivateExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861474)

Комментарий исходника

```
Disable this extension
```

<a id="sym-862472"></a>

## UCEEffectorExtensionBase::IsExtensionActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 51 · function

```
bool UCEEffectorExtensionBase::IsExtensionActive() const
```

AST · строки 51–54

```
53 Возвращает bExtensionActive
```

<a id="sym-862473"></a>

## UCEEffectorExtensionBase::RedirectExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 57 · function

```
bool UCEEffectorExtensionBase::RedirectExtensionName(FName InOldExtensionName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-862474"></a>

## UCEEffectorExtensionBase::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 64 · prototype

```
void UCEEffectorExtensionBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0862.md#sym-861475)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-862475"></a>

## UCEEffectorExtensionBase::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 68 · function

```
void UCEEffectorExtensionBase::OnExtensionActivated()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-862476"></a>

## UCEEffectorExtensionBase::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 71 · function

```
void UCEEffectorExtensionBase::OnExtensionDeactivated()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-862477"></a>

## UCEEffectorExtensionBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 74 · function

```
void UCEEffectorExtensionBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-862478"></a>

## UCEEffectorExtensionBase::OnExtensionPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/CEEffectorExtensionBase.h, строка 77 · prototype

```
void UCEEffectorExtensionBase::OnExtensionPropertyChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861476)

Комментарий исходника

```
Used by PECP to update parameters
```

<a id="sym-862479"></a>

## UCEEffectorDelayEffect::UCEEffectorDelayEffect

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 18 · function

```
UCEEffectorDelayEffect::UCEEffectorDelayEffect()
```

AST · строки 18–22

```
19 Инициализирует — : UCEEffectorEffectBase( TEXT("Delay") )
22 Пустое тело функции.
```

<a id="sym-862480"></a>

## UCEEffectorDelayEffect::SetDelayEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 25 · prototype

```
void UCEEffectorDelayEffect::SetDelayEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861477)

<a id="sym-862481"></a>

## UCEEffectorDelayEffect::GetDelayEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 28 · function

```
bool UCEEffectorDelayEffect::GetDelayEnabled() const
```

AST · строки 28–31

```
30 Возвращает bDelayEnabled
```

<a id="sym-862482"></a>

## UCEEffectorDelayEffect::SetDelayInDuration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 34 · prototype

```
void UCEEffectorDelayEffect::SetDelayInDuration(float InDuration)
```

[Разбор связанной реализации](symbols-0862.md#sym-861478)

<a id="sym-862483"></a>

## UCEEffectorDelayEffect::GetDelayInDuration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 37 · function

```
float UCEEffectorDelayEffect::GetDelayInDuration() const
```

AST · строки 37–40

```
39 Возвращает DelayInDuration
```

<a id="sym-862484"></a>

## UCEEffectorDelayEffect::SetDelayOutDuration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 43 · prototype

```
void UCEEffectorDelayEffect::SetDelayOutDuration(float InDuration)
```

[Разбор связанной реализации](symbols-0862.md#sym-861479)

<a id="sym-862485"></a>

## UCEEffectorDelayEffect::GetDelayOutDuration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 46 · function

```
float UCEEffectorDelayEffect::GetDelayOutDuration() const
```

AST · строки 46–49

```
48 Возвращает DelayOutDuration
```

<a id="sym-862486"></a>

## UCEEffectorDelayEffect::SetDelaySpringFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 52 · prototype

```
void UCEEffectorDelayEffect::SetDelaySpringFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0862.md#sym-861480)

<a id="sym-862487"></a>

## UCEEffectorDelayEffect::GetDelaySpringFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 55 · function

```
float UCEEffectorDelayEffect::GetDelaySpringFrequency() const
```

AST · строки 55–58

```
57 Возвращает DelaySpringFrequency
```

<a id="sym-862488"></a>

## UCEEffectorDelayEffect::SetDelaySpringFalloff

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 61 · prototype

```
void UCEEffectorDelayEffect::SetDelaySpringFalloff(float InFalloff)
```

[Разбор связанной реализации](symbols-0862.md#sym-861481)

<a id="sym-862489"></a>

## UCEEffectorDelayEffect::GetDelaySpringFalloff

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 64 · function

```
float UCEEffectorDelayEffect::GetDelaySpringFalloff() const
```

AST · строки 64–67

```
66 Возвращает DelaySpringFalloff
```

<a id="sym-862490"></a>

## UCEEffectorDelayEffect::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 72 · prototype

```
void UCEEffectorDelayEffect::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861482)

<a id="sym-862491"></a>

## UCEEffectorDelayEffect::UpdateEffectChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorDelayEffect.h, строка 77 · prototype

```
void UCEEffectorDelayEffect::UpdateEffectChannelData(FCEClonerEffectorChannelData & InChannelData,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861483)

Комментарий исходника

```
~ Begin UCEEffectorEffectBase
```

<a id="sym-862492"></a>

## UCEEffectorEffectBase::UCEEffectorEffectBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorEffectBase.h, строка 17 · function

```
UCEEffectorEffectBase::UCEEffectorEffectBase()
```

AST · строки 17–19

```
18 Инициализирует — : UCEEffectorExtensionBase(NAME_None)
19 Пустое тело функции.
```

<a id="sym-862493"></a>

## UCEEffectorEffectBase::UCEEffectorEffectBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorEffectBase.h, строка 21 · function

```
UCEEffectorEffectBase::UCEEffectorEffectBase(FName InModeName)
```

AST · строки 21–25

```
22 Инициализирует — : UCEEffectorExtensionBase( InModeName )
25 Пустое тело функции.
```

<a id="sym-862494"></a>

## UCEEffectorEffectBase::IsModeSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorEffectBase.h, строка 28 · function

```
bool UCEEffectorEffectBase::IsModeSupported(TSubclassOf<UCEEffectorModeBase> InModeClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-862495"></a>

## UCEEffectorEffectBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorEffectBase.h, строка 35 · prototype

```
void UCEEffectorEffectBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861484)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862496"></a>

## UCEEffectorEffectBase::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorEffectBase.h, строка 36 · prototype

```
void UCEEffectorEffectBase::OnExtensionDeactivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861485)

<a id="sym-862497"></a>

## UCEEffectorEffectBase::UpdateEffectChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorEffectBase.h, строка 39 · function

```
void UCEEffectorEffectBase::UpdateEffectChannelData(FCEClonerEffectorChannelData & InChannelData,bool bInEnabled)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-862498"></a>

## UCEEffectorForceEffect::UCEEffectorForceEffect

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 18 · function

```
UCEEffectorForceEffect::UCEEffectorForceEffect()
```

AST · строки 18–22

```
19 Инициализирует — : UCEEffectorEffectBase( TEXT("Forces") )
22 Пустое тело функции.
```

<a id="sym-862499"></a>

## UCEEffectorForceEffect::SetForcesEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 25 · prototype

```
void UCEEffectorForceEffect::SetForcesEnabled(bool bInForcesEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861486)

<a id="sym-862500"></a>

## UCEEffectorForceEffect::GetForcesEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 28 · function

```
bool UCEEffectorForceEffect::GetForcesEnabled() const
```

AST · строки 28–31

```
30 Возвращает bForcesEnabled
```

<a id="sym-862501"></a>

## UCEEffectorForceEffect::SetOrientationForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 34 · prototype

```
void UCEEffectorForceEffect::SetOrientationForceEnabled(bool bInForceEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861496)

<a id="sym-862502"></a>

## UCEEffectorForceEffect::GetOrientationForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 37 · function

```
bool UCEEffectorForceEffect::GetOrientationForceEnabled() const
```

AST · строки 37–40

```
39 Возвращает bOrientationForceEnabled
```

<a id="sym-862503"></a>

## UCEEffectorForceEffect::SetOrientationForceRate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 43 · prototype

```
void UCEEffectorForceEffect::SetOrientationForceRate(float InForceOrientationRate)
```

[Разбор связанной реализации](symbols-0862.md#sym-861497)

<a id="sym-862504"></a>

## UCEEffectorForceEffect::GetOrientationForceRate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 46 · function

```
float UCEEffectorForceEffect::GetOrientationForceRate() const
```

AST · строки 46–49

```
48 Возвращает OrientationForceRate
```

<a id="sym-862505"></a>

## UCEEffectorForceEffect::SetOrientationForceMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 52 · prototype

```
void UCEEffectorForceEffect::SetOrientationForceMin(const FVector & InForceOrientationMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861498)

<a id="sym-862506"></a>

## UCEEffectorForceEffect::GetOrientationForceMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 55 · function

```
const FVector & UCEEffectorForceEffect::GetOrientationForceMin() const
```

Границы Ctags · строки 55–58

```
57 Возвращает OrientationForceMin
```

<a id="sym-862507"></a>

## UCEEffectorForceEffect::SetOrientationForceMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 61 · prototype

```
void UCEEffectorForceEffect::SetOrientationForceMax(const FVector & InForceOrientationMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861499)

<a id="sym-862508"></a>

## UCEEffectorForceEffect::GetOrientationForceMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 64 · function

```
const FVector & UCEEffectorForceEffect::GetOrientationForceMax() const
```

Границы Ctags · строки 64–67

```
66 Возвращает OrientationForceMax
```

<a id="sym-862509"></a>

## UCEEffectorForceEffect::SetVortexForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 70 · prototype

```
void UCEEffectorForceEffect::SetVortexForceEnabled(bool bInForceEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861500)

<a id="sym-862510"></a>

## UCEEffectorForceEffect::GetVortexForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 73 · function

```
bool UCEEffectorForceEffect::GetVortexForceEnabled() const
```

AST · строки 73–76

```
75 Возвращает bVortexForceEnabled
```

<a id="sym-862511"></a>

## UCEEffectorForceEffect::SetVortexForceAmount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 79 · prototype

```
void UCEEffectorForceEffect::SetVortexForceAmount(float InForceVortexAmount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861501)

<a id="sym-862512"></a>

## UCEEffectorForceEffect::GetVortexForceAmount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 82 · function

```
float UCEEffectorForceEffect::GetVortexForceAmount() const
```

AST · строки 82–85

```
84 Возвращает VortexForceAmount
```

<a id="sym-862513"></a>

## UCEEffectorForceEffect::SetVortexForceAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 88 · prototype

```
void UCEEffectorForceEffect::SetVortexForceAxis(const FVector & InForceVortexAxis)
```

[Разбор связанной реализации](symbols-0862.md#sym-861502)

<a id="sym-862514"></a>

## UCEEffectorForceEffect::GetVortexForceAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 91 · function

```
const FVector & UCEEffectorForceEffect::GetVortexForceAxis() const
```

Границы Ctags · строки 91–94

```
93 Возвращает VortexForceAxis
```

<a id="sym-862515"></a>

## UCEEffectorForceEffect::SetCurlNoiseForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 97 · prototype

```
void UCEEffectorForceEffect::SetCurlNoiseForceEnabled(bool bInForceEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861503)

<a id="sym-862516"></a>

## UCEEffectorForceEffect::GetCurlNoiseForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 100 · function

```
bool UCEEffectorForceEffect::GetCurlNoiseForceEnabled() const
```

AST · строки 100–103

```
102 Возвращает bCurlNoiseForceEnabled
```

<a id="sym-862517"></a>

## UCEEffectorForceEffect::SetCurlNoiseForceStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 106 · prototype

```
void UCEEffectorForceEffect::SetCurlNoiseForceStrength(float InForceCurlNoiseStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861504)

<a id="sym-862518"></a>

## UCEEffectorForceEffect::GetCurlNoiseForceStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 109 · function

```
float UCEEffectorForceEffect::GetCurlNoiseForceStrength() const
```

AST · строки 109–112

```
111 Возвращает CurlNoiseForceStrength
```

<a id="sym-862519"></a>

## UCEEffectorForceEffect::SetCurlNoiseForceFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 115 · prototype

```
void UCEEffectorForceEffect::SetCurlNoiseForceFrequency(float InForceCurlNoiseFrequency)
```

[Разбор связанной реализации](symbols-0862.md#sym-861505)

<a id="sym-862520"></a>

## UCEEffectorForceEffect::GetCurlNoiseForceFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 118 · function

```
float UCEEffectorForceEffect::GetCurlNoiseForceFrequency() const
```

AST · строки 118–121

```
120 Возвращает CurlNoiseForceFrequency
```

<a id="sym-862521"></a>

## UCEEffectorForceEffect::SetAttractionForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 124 · prototype

```
void UCEEffectorForceEffect::SetAttractionForceEnabled(bool bInForceEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861506)

<a id="sym-862522"></a>

## UCEEffectorForceEffect::GetAttractionForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 127 · function

```
bool UCEEffectorForceEffect::GetAttractionForceEnabled() const
```

AST · строки 127–130

```
129 Возвращает bAttractionForceEnabled
```

<a id="sym-862523"></a>

## UCEEffectorForceEffect::SetAttractionForceStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 133 · prototype

```
void UCEEffectorForceEffect::SetAttractionForceStrength(float InForceStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861487)

<a id="sym-862524"></a>

## UCEEffectorForceEffect::GetAttractionForceStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 136 · function

```
float UCEEffectorForceEffect::GetAttractionForceStrength() const
```

AST · строки 136–139

```
138 Возвращает AttractionForceStrength
```

<a id="sym-862525"></a>

## UCEEffectorForceEffect::SetAttractionForceFalloff

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 142 · prototype

```
void UCEEffectorForceEffect::SetAttractionForceFalloff(float InForceFalloff)
```

[Разбор связанной реализации](symbols-0862.md#sym-861488)

<a id="sym-862526"></a>

## UCEEffectorForceEffect::GetAttractionForceFalloff

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 145 · function

```
float UCEEffectorForceEffect::GetAttractionForceFalloff() const
```

AST · строки 145–148

```
147 Возвращает AttractionForceFalloff
```

<a id="sym-862527"></a>

## UCEEffectorForceEffect::SetGravityForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 151 · prototype

```
void UCEEffectorForceEffect::SetGravityForceEnabled(bool bInForceEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861489)

<a id="sym-862528"></a>

## UCEEffectorForceEffect::GetGravityForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 154 · function

```
bool UCEEffectorForceEffect::GetGravityForceEnabled() const
```

AST · строки 154–157

```
156 Возвращает bGravityForceEnabled
```

<a id="sym-862529"></a>

## UCEEffectorForceEffect::SetGravityForceAcceleration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 160 · prototype

```
void UCEEffectorForceEffect::SetGravityForceAcceleration(const FVector & InAcceleration)
```

[Разбор связанной реализации](symbols-0862.md#sym-861490)

<a id="sym-862530"></a>

## UCEEffectorForceEffect::GetGravityForceAcceleration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 163 · function

```
FVector UCEEffectorForceEffect::GetGravityForceAcceleration() const
```

AST · строки 163–166

```
165 Возвращает GravityForceAcceleration
```

<a id="sym-862531"></a>

## UCEEffectorForceEffect::SetDragForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 169 · prototype

```
void UCEEffectorForceEffect::SetDragForceEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861491)

<a id="sym-862532"></a>

## UCEEffectorForceEffect::GetDragForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 172 · function

```
bool UCEEffectorForceEffect::GetDragForceEnabled() const
```

AST · строки 172–175

```
174 Возвращает bDragForceEnabled
```

<a id="sym-862533"></a>

## UCEEffectorForceEffect::SetDragForceLinear

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 178 · prototype

```
void UCEEffectorForceEffect::SetDragForceLinear(float InStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861492)

<a id="sym-862534"></a>

## UCEEffectorForceEffect::GetDragForceLinear

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 181 · function

```
float UCEEffectorForceEffect::GetDragForceLinear() const
```

AST · строки 181–184

```
183 Возвращает DragForceLinear
```

<a id="sym-862535"></a>

## UCEEffectorForceEffect::SetDragForceRotational

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 187 · prototype

```
void UCEEffectorForceEffect::SetDragForceRotational(float InStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861493)

<a id="sym-862536"></a>

## UCEEffectorForceEffect::GetDragForceRotational

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 190 · function

```
float UCEEffectorForceEffect::GetDragForceRotational() const
```

AST · строки 190–193

```
192 Возвращает DragForceRotational
```

<a id="sym-862537"></a>

## UCEEffectorForceEffect::SetVectorNoiseForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 196 · prototype

```
void UCEEffectorForceEffect::SetVectorNoiseForceEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861494)

<a id="sym-862538"></a>

## UCEEffectorForceEffect::GetVectorNoiseForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 199 · function

```
bool UCEEffectorForceEffect::GetVectorNoiseForceEnabled() const
```

AST · строки 199–202

```
201 Возвращает bVectorNoiseForceEnabled
```

<a id="sym-862539"></a>

## UCEEffectorForceEffect::SetVectorNoiseForceAmount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 205 · prototype

```
void UCEEffectorForceEffect::SetVectorNoiseForceAmount(float InAmount)
```

[Разбор связанной реализации](symbols-0862.md#sym-861495)

<a id="sym-862540"></a>

## UCEEffectorForceEffect::GetVectorNoiseForceAmount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 208 · function

```
float UCEEffectorForceEffect::GetVectorNoiseForceAmount() const
```

AST · строки 208–211

```
210 Возвращает VectorNoiseForceAmount
```

<a id="sym-862541"></a>

## UCEEffectorForceEffect::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 216 · prototype

```
void UCEEffectorForceEffect::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861510)

<a id="sym-862542"></a>

## UCEEffectorForceEffect::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 221 · prototype

```
void UCEEffectorForceEffect::OnExtensionDeactivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861509)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862543"></a>

## UCEEffectorForceEffect::UpdateEffectChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 225 · prototype

```
void UCEEffectorForceEffect::UpdateEffectChannelData(FCEClonerEffectorChannelData & InChannelData,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861507)

Комментарий исходника

```
~ Begin UCEEffectorEffectBase
```

<a id="sym-862544"></a>

## UCEEffectorForceEffect::OnForceOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Effects/CEEffectorForceEffect.h, строка 228 · prototype

```
void UCEEffectorForceEffect::OnForceOptionsChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861508)

<a id="sym-862545"></a>

## UCEEffectorCancelMode::UCEEffectorCancelMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCancelMode.h, строка 18 · function

```
UCEEffectorCancelMode::UCEEffectorCancelMode()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorModeBase(TEXT("Cancel"), static_cast<int32>(ECEClonerEffectorMode::Cancel))
20 Пустое тело функции.
```

<a id="sym-862546"></a>

## UCEEffectorCancelMode::IsEffectSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCancelMode.h, строка 24 · prototype

```
bool UCEEffectorCancelMode::IsEffectSupported(TSubclassOf<UCEEffectorEffectBase> InEffectClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861512)

Комментарий исходника

```
~ Begin UCEEffectorModeBase
```

<a id="sym-862547"></a>

## UCEEffectorCullMode::UCEEffectorCullMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 27 · function

```
UCEEffectorCullMode::UCEEffectorCullMode()
```

AST · строки 27–29

```
28 Инициализирует — : UCEEffectorModeBase(TEXT("Cull"), static_cast<int32>(ECEClonerEffectorMode::Cull))
29 Пустое тело функции.
```

<a id="sym-862548"></a>

## UCEEffectorCullMode::SetBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 32 · prototype

```
void UCEEffectorCullMode::SetBehavior(ECEEffectorCullModeBehavior InBehavior)
```

[Разбор связанной реализации](symbols-0862.md#sym-861513)

<a id="sym-862549"></a>

## UCEEffectorCullMode::GetBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 35 · function

```
ECEEffectorCullModeBehavior UCEEffectorCullMode::GetBehavior() const
```

AST · строки 35–38

```
37 Возвращает Behavior
```

<a id="sym-862550"></a>

## UCEEffectorCullMode::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 41 · prototype

```
void UCEEffectorCullMode::SetScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861514)

<a id="sym-862551"></a>

## UCEEffectorCullMode::GetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 44 · function

```
const FVector & UCEEffectorCullMode::GetScale() const
```

Границы Ctags · строки 44–47

```
46 Возвращает Scale
```

<a id="sym-862552"></a>

## UCEEffectorCullMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 51 · prototype

```
void UCEEffectorCullMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861515)

Комментарий исходника

```
~ Begin UCEEffectorNoiseMode
```

<a id="sym-862553"></a>

## UCEEffectorCullMode::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 55 · prototype

```
void UCEEffectorCullMode::PostInitProperties()
```

[Разбор связанной реализации](symbols-0862.md#sym-861516)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-862554"></a>

## UCEEffectorCullMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 57 · prototype

```
void UCEEffectorCullMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861518)

<a id="sym-862555"></a>

## UCEEffectorCullMode::OnBehaviorChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorCullMode.h, строка 61 · prototype

```
void UCEEffectorCullMode::OnBehaviorChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861517)

<a id="sym-862556"></a>

## UCEEffectorModeBase::UCEEffectorModeBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorModeBase.h, строка 18 · function

```
UCEEffectorModeBase::UCEEffectorModeBase()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorModeBase(NAME_None, INDEX_NONE)
20 Пустое тело функции.
```

<a id="sym-862557"></a>

## UCEEffectorModeBase::UCEEffectorModeBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorModeBase.h, строка 22 · function

```
UCEEffectorModeBase::UCEEffectorModeBase(FName InModeName,int32 InModeIdentifier)
```

AST · строки 22–27

```
23 Инициализирует — : UCEEffectorExtensionBase( InModeName ) , ModeIdentifier(InModeIdentifier)
27 Пустое тело функции.
```

<a id="sym-862558"></a>

## UCEEffectorModeBase::GetModeIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorModeBase.h, строка 29 · function

```
int32 UCEEffectorModeBase::GetModeIdentifier() const
```

AST · строки 29–32

```
31 Возвращает ModeIdentifier
```

<a id="sym-862559"></a>

## UCEEffectorModeBase::GetSupportedEffects

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorModeBase.h, строка 34 · prototype

```
TSet<TSubclassOf<UCEEffectorEffectBase>> UCEEffectorModeBase::GetSupportedEffects() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861519)

<a id="sym-862560"></a>

## UCEEffectorModeBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorModeBase.h, строка 38 · prototype

```
void UCEEffectorModeBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861520)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862561"></a>

## UCEEffectorModeBase::IsEffectSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorModeBase.h, строка 42 · function

```
bool UCEEffectorModeBase::IsEffectSupported(TSubclassOf<UCEEffectorEffectBase> InEffectClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-862562"></a>

## UCEEffectorOffsetMode::UCEEffectorOffsetMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 18 · function

```
UCEEffectorOffsetMode::UCEEffectorOffsetMode()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorModeBase(TEXT("Offset"), static_cast<int32>(ECEClonerEffectorMode::Default))
20 Пустое тело функции.
```

<a id="sym-862563"></a>

## UCEEffectorOffsetMode::SetOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 23 · prototype

```
void UCEEffectorOffsetMode::SetOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861521)

<a id="sym-862564"></a>

## UCEEffectorOffsetMode::GetOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 26 · function

```
FVector UCEEffectorOffsetMode::GetOffset() const
```

AST · строки 26–29

```
28 Возвращает Offset
```

<a id="sym-862565"></a>

## UCEEffectorOffsetMode::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 32 · prototype

```
void UCEEffectorOffsetMode::SetRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861522)

<a id="sym-862566"></a>

## UCEEffectorOffsetMode::GetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 35 · function

```
FRotator UCEEffectorOffsetMode::GetRotation() const
```

AST · строки 35–38

```
37 Возвращает Rotation
```

<a id="sym-862567"></a>

## UCEEffectorOffsetMode::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 41 · prototype

```
void UCEEffectorOffsetMode::SetScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861523)

<a id="sym-862568"></a>

## UCEEffectorOffsetMode::GetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 44 · function

```
FVector UCEEffectorOffsetMode::GetScale() const
```

AST · строки 44–47

```
46 Возвращает Scale
```

<a id="sym-862569"></a>

## UCEEffectorOffsetMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 51 · prototype

```
void UCEEffectorOffsetMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861524)

Комментарий исходника

```
~ Begin UCEEffectorNoiseMode
```

<a id="sym-862570"></a>

## UCEEffectorOffsetMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorOffsetMode.h, строка 56 · prototype

```
void UCEEffectorOffsetMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861525)

<a id="sym-862571"></a>

## UCEEffectorProceduralMode::UCEEffectorProceduralMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 18 · function

```
UCEEffectorProceduralMode::UCEEffectorProceduralMode()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorModeBase(TEXT("Procedural"), static_cast<int32>(ECEClonerEffectorMode::Procedural))
20 Пустое тело функции.
```

<a id="sym-862572"></a>

## UCEEffectorProceduralMode::SetPattern

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 23 · prototype

```
void UCEEffectorProceduralMode::SetPattern(ECEClonerEffectorProceduralPattern InPattern)
```

[Разбор связанной реализации](symbols-0862.md#sym-861526)

<a id="sym-862573"></a>

## UCEEffectorProceduralMode::GetPattern

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 26 · function

```
ECEClonerEffectorProceduralPattern UCEEffectorProceduralMode::GetPattern() const
```

AST · строки 26–29

```
28 Возвращает Pattern
```

<a id="sym-862574"></a>

## UCEEffectorProceduralMode::SetLocationStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 32 · prototype

```
void UCEEffectorProceduralMode::SetLocationStrength(const FVector & InStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861527)

<a id="sym-862575"></a>

## UCEEffectorProceduralMode::GetLocationStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 35 · function

```
FVector UCEEffectorProceduralMode::GetLocationStrength() const
```

AST · строки 35–38

```
37 Возвращает LocationStrength
```

<a id="sym-862576"></a>

## UCEEffectorProceduralMode::SetRotationStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 41 · prototype

```
void UCEEffectorProceduralMode::SetRotationStrength(const FRotator & InStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861528)

<a id="sym-862577"></a>

## UCEEffectorProceduralMode::GetRotationStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 44 · function

```
FRotator UCEEffectorProceduralMode::GetRotationStrength() const
```

AST · строки 44–47

```
46 Возвращает RotationStrength
```

<a id="sym-862578"></a>

## UCEEffectorProceduralMode::SetScaleStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 50 · prototype

```
void UCEEffectorProceduralMode::SetScaleStrength(const FVector & InStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861529)

<a id="sym-862579"></a>

## UCEEffectorProceduralMode::GetScaleStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 53 · function

```
FVector UCEEffectorProceduralMode::GetScaleStrength() const
```

AST · строки 53–56

```
55 Возвращает ScaleStrength
```

<a id="sym-862580"></a>

## UCEEffectorProceduralMode::SetPan

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 59 · prototype

```
void UCEEffectorProceduralMode::SetPan(const FVector & InPan)
```

[Разбор связанной реализации](symbols-0862.md#sym-861530)

<a id="sym-862581"></a>

## UCEEffectorProceduralMode::GetPan

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 62 · function

```
FVector UCEEffectorProceduralMode::GetPan() const
```

AST · строки 62–65

```
64 Возвращает Pan
```

<a id="sym-862582"></a>

## UCEEffectorProceduralMode::SetFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 68 · prototype

```
void UCEEffectorProceduralMode::SetFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0862.md#sym-861531)

<a id="sym-862583"></a>

## UCEEffectorProceduralMode::GetFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 71 · function

```
float UCEEffectorProceduralMode::GetFrequency() const
```

AST · строки 71–74

```
73 Возвращает Frequency
```

<a id="sym-862584"></a>

## UCEEffectorProceduralMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 78 · prototype

```
void UCEEffectorProceduralMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861532)

Комментарий исходника

```
~ Begin UCEEffectorNoiseMode
```

<a id="sym-862585"></a>

## UCEEffectorProceduralMode::RedirectExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 79 · prototype

```
bool UCEEffectorProceduralMode::RedirectExtensionName(FName InOldExtensionName) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861533)

<a id="sym-862586"></a>

## UCEEffectorProceduralMode::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 83 · prototype

```
void UCEEffectorProceduralMode::PostInitProperties()
```

[Разбор связанной реализации](symbols-0862.md#sym-861534)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-862587"></a>

## UCEEffectorProceduralMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorProceduralMode.h, строка 85 · prototype

```
void UCEEffectorProceduralMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861535)

<a id="sym-862588"></a>

## UCEEffectorPushMode::UCEEffectorPushMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 18 · function

```
UCEEffectorPushMode::UCEEffectorPushMode()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorModeBase(TEXT("Push"), static_cast<int32>(ECEClonerEffectorMode::Push))
20 Пустое тело функции.
```

<a id="sym-862589"></a>

## UCEEffectorPushMode::SetPushDirection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 23 · prototype

```
void UCEEffectorPushMode::SetPushDirection(ECEClonerEffectorPushDirection InDirection)
```

[Разбор связанной реализации](symbols-0862.md#sym-861536)

<a id="sym-862590"></a>

## UCEEffectorPushMode::GetPushDirection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 26 · function

```
ECEClonerEffectorPushDirection UCEEffectorPushMode::GetPushDirection() const
```

AST · строки 26–29

```
28 Возвращает PushDirection
```

<a id="sym-862591"></a>

## UCEEffectorPushMode::SetPushStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 32 · prototype

```
void UCEEffectorPushMode::SetPushStrength(const FVector & InStrength)
```

[Разбор связанной реализации](symbols-0862.md#sym-861537)

<a id="sym-862592"></a>

## UCEEffectorPushMode::GetPushStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 35 · function

```
const FVector & UCEEffectorPushMode::GetPushStrength() const
```

Границы Ctags · строки 35–38

```
37 Возвращает PushStrength
```

<a id="sym-862593"></a>

## UCEEffectorPushMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 42 · prototype

```
void UCEEffectorPushMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861538)

Комментарий исходника

```
~ Begin UCEEffectorNoiseMode
```

<a id="sym-862594"></a>

## UCEEffectorPushMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorPushMode.h, строка 47 · prototype

```
void UCEEffectorPushMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861539)

<a id="sym-862595"></a>

## UCEEffectorStepMode::UCEEffectorStepMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 18 · function

```
UCEEffectorStepMode::UCEEffectorStepMode()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorModeBase(TEXT("Step"), static_cast<int32>(ECEClonerEffectorMode::Step))
20 Пустое тело функции.
```

<a id="sym-862596"></a>

## UCEEffectorStepMode::SetStepPosition

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 23 · prototype

```
void UCEEffectorStepMode::SetStepPosition(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0862.md#sym-861540)

<a id="sym-862597"></a>

## UCEEffectorStepMode::GetStepPosition

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 26 · function

```
FVector UCEEffectorStepMode::GetStepPosition() const
```

AST · строки 26–29

```
28 Возвращает StepPosition
```

<a id="sym-862598"></a>

## UCEEffectorStepMode::SetStepRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 32 · prototype

```
void UCEEffectorStepMode::SetStepRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861541)

<a id="sym-862599"></a>

## UCEEffectorStepMode::GetStepRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 35 · function

```
FRotator UCEEffectorStepMode::GetStepRotation() const
```

AST · строки 35–38

```
37 Возвращает StepRotation
```

<a id="sym-862600"></a>

## UCEEffectorStepMode::SetStepScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 41 · prototype

```
void UCEEffectorStepMode::SetStepScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861542)

<a id="sym-862601"></a>

## UCEEffectorStepMode::GetStepScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 44 · function

```
FVector UCEEffectorStepMode::GetStepScale() const
```

AST · строки 44–47

```
46 Возвращает StepScale
```

<a id="sym-862602"></a>

## UCEEffectorStepMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 52 · prototype

```
void UCEEffectorStepMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861543)

<a id="sym-862603"></a>

## UCEEffectorStepMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorStepMode.h, строка 57 · prototype

```
void UCEEffectorStepMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861544)

Комментарий исходника

```
~ Begin UCEEffectorNoiseMode
```

<a id="sym-862604"></a>

## UCEEffectorTargetMode::UCEEffectorTargetMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 19 · function

```
UCEEffectorTargetMode::UCEEffectorTargetMode()
```

AST · строки 19–21

```
20 Инициализирует — : UCEEffectorModeBase(TEXT("Target"), static_cast<int32>(ECEClonerEffectorMode::Target))
21 Пустое тело функции.
```

<a id="sym-862605"></a>

## UCEEffectorTargetMode::SetTargetActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 24 · prototype

```
void UCEEffectorTargetMode::SetTargetActor(AActor * InTargetActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861545)

<a id="sym-862606"></a>

## UCEEffectorTargetMode::GetTargetActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 27 · function

```
AActor * UCEEffectorTargetMode::GetTargetActor() const
```

Возвращает результат TargetActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TargetActorWeak.Get()
```

<a id="sym-862607"></a>

## UCEEffectorTargetMode::SetTargetActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 32 · prototype

```
void UCEEffectorTargetMode::SetTargetActorWeak(const TWeakObjectPtr<AActor> & InTargetActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861546)

<a id="sym-862608"></a>

## UCEEffectorTargetMode::GetTargetActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 34 · function

```
TWeakObjectPtr<AActor> UCEEffectorTargetMode::GetTargetActorWeak() const
```

AST · строки 34–37

```
36 Возвращает TargetActorWeak
```

<a id="sym-862609"></a>

## UCEEffectorTargetMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 41 · prototype

```
void UCEEffectorTargetMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861550)

Комментарий исходника

```
~ Begin UCEEffectorModeBase
```

<a id="sym-862610"></a>

## UCEEffectorTargetMode::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 42 · prototype

```
void UCEEffectorTargetMode::OnExtensionDeactivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861551)

<a id="sym-862611"></a>

## UCEEffectorTargetMode::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 43 · prototype

```
void UCEEffectorTargetMode::OnExtensionActivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861552)

<a id="sym-862612"></a>

## UCEEffectorTargetMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 48 · prototype

```
void UCEEffectorTargetMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861553)

<a id="sym-862613"></a>

## UCEEffectorTargetMode::OnTargetActorChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 60 · prototype

```
void UCEEffectorTargetMode::OnTargetActorChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861547)

<a id="sym-862614"></a>

## UCEEffectorTargetMode::OnTargetActorTransformChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 62 · prototype

```
void UCEEffectorTargetMode::OnTargetActorTransformChanged(USceneComponent * InUpdatedComponent,EUpdateTransformFlags InFlags,ETeleportType InTeleport)
```

[Разбор связанной реализации](symbols-0862.md#sym-861549)

<a id="sym-862615"></a>

## UCEEffectorTargetMode::OnTargetActorDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Modes/CEEffectorTargetMode.h, строка 65 · prototype

```
void UCEEffectorTargetMode::OnTargetActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861548)

<a id="sym-862616"></a>

## UCEEffectorBoundType::UCEEffectorBoundType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 18 · function

```
UCEEffectorBoundType::UCEEffectorBoundType()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorTypeBase(NAME_None, INDEX_NONE)
20 Пустое тело функции.
```

<a id="sym-862617"></a>

## UCEEffectorBoundType::UCEEffectorBoundType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 22 · function

```
UCEEffectorBoundType::UCEEffectorBoundType(FName InTypeName,int32 InTypeIdentifier)
```

AST · строки 22–24

```
23 Инициализирует — : UCEEffectorTypeBase(InTypeName, InTypeIdentifier)
24 Пустое тело функции.
```

<a id="sym-862618"></a>

## UCEEffectorBoundType::SetInvertType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 27 · prototype

```
void UCEEffectorBoundType::SetInvertType(bool bInInvert)
```

[Разбор связанной реализации](symbols-0862.md#sym-861554)

<a id="sym-862619"></a>

## UCEEffectorBoundType::GetInvertType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 30 · function

```
bool UCEEffectorBoundType::GetInvertType() const
```

AST · строки 30–33

```
32 Возвращает bInvertType
```

<a id="sym-862620"></a>

## UCEEffectorBoundType::SetEasing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 36 · prototype

```
void UCEEffectorBoundType::SetEasing(ECEClonerEasing InEasing)
```

[Разбор связанной реализации](symbols-0862.md#sym-861555)

<a id="sym-862621"></a>

## UCEEffectorBoundType::GetEasing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 39 · function

```
ECEClonerEasing UCEEffectorBoundType::GetEasing() const
```

AST · строки 39–42

```
41 Возвращает Easing
```

<a id="sym-862622"></a>

## UCEEffectorBoundType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 46 · prototype

```
void UCEEffectorBoundType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861556)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862623"></a>

## UCEEffectorBoundType::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 47 · prototype

```
void UCEEffectorBoundType::OnExtensionActivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861557)

<a id="sym-862624"></a>

## UCEEffectorBoundType::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 48 · prototype

```
void UCEEffectorBoundType::OnExtensionDeactivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861558)

<a id="sym-862625"></a>

## UCEEffectorBoundType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 53 · prototype

```
void UCEEffectorBoundType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861559)

<a id="sym-862626"></a>

## UCEEffectorBoundType::OnEffectorDeveloperSettingsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoundType.h, строка 58 · prototype

```
void UCEEffectorBoundType::OnEffectorDeveloperSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861560)

<a id="sym-862627"></a>

## UCEEffectorBoxType::UCEEffectorBoxType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 18 · function

```
UCEEffectorBoxType::UCEEffectorBoxType()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorBoundType(TEXT("Box"), static_cast<int32>(ECEClonerEffectorType::Box))
20 Пустое тело функции.
```

<a id="sym-862628"></a>

## UCEEffectorBoxType::SetInnerExtent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 23 · prototype

```
void UCEEffectorBoxType::SetInnerExtent(const FVector & InExtent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861561)

<a id="sym-862629"></a>

## UCEEffectorBoxType::GetInnerExtent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 26 · function

```
FVector UCEEffectorBoxType::GetInnerExtent() const
```

AST · строки 26–29

```
28 Возвращает InnerExtent
```

<a id="sym-862630"></a>

## UCEEffectorBoxType::SetOuterExtent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 32 · prototype

```
void UCEEffectorBoxType::SetOuterExtent(const FVector & InExtent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861562)

<a id="sym-862631"></a>

## UCEEffectorBoxType::GetOuterExtent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 35 · function

```
FVector UCEEffectorBoxType::GetOuterExtent() const
```

AST · строки 35–38

```
37 Возвращает OuterExtent
```

<a id="sym-862632"></a>

## UCEEffectorBoxType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 42 · prototype

```
void UCEEffectorBoxType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861563)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862633"></a>

## UCEEffectorBoxType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 46 · prototype

```
void UCEEffectorBoxType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861564)

Комментарий исходника

```
~ Begin UCEEffectorTypeBase
```

<a id="sym-862634"></a>

## UCEEffectorBoxType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 51 · prototype

```
void UCEEffectorBoxType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861567)

<a id="sym-862635"></a>

## UCEEffectorBoxType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorBoxType.h, строка 52 · prototype

```
void UCEEffectorBoxType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-0862.md#sym-861568)

<a id="sym-862636"></a>

## UCEEffectorPlaneType::UCEEffectorPlaneType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 18 · function

```
UCEEffectorPlaneType::UCEEffectorPlaneType()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorBoundType(TEXT("Plane"), static_cast<int32>(ECEClonerEffectorType::Plane))
20 Пустое тело функции.
```

<a id="sym-862637"></a>

## UCEEffectorPlaneType::SetPlaneSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 23 · prototype

```
void UCEEffectorPlaneType::SetPlaneSpacing(float InSpacing)
```

[Разбор связанной реализации](symbols-0862.md#sym-861569)

<a id="sym-862638"></a>

## UCEEffectorPlaneType::GetPlaneSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 26 · function

```
float UCEEffectorPlaneType::GetPlaneSpacing() const
```

AST · строки 26–29

```
28 Возвращает PlaneSpacing
```

<a id="sym-862639"></a>

## UCEEffectorPlaneType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 33 · prototype

```
void UCEEffectorPlaneType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861570)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862640"></a>

## UCEEffectorPlaneType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 37 · prototype

```
void UCEEffectorPlaneType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861571)

Комментарий исходника

```
~ Begin UCEEffectorTypeBase
```

<a id="sym-862641"></a>

## UCEEffectorPlaneType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 42 · prototype

```
void UCEEffectorPlaneType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861574)

<a id="sym-862642"></a>

## UCEEffectorPlaneType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorPlaneType.h, строка 43 · prototype

```
void UCEEffectorPlaneType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-0862.md#sym-861575)

<a id="sym-862643"></a>

## UCEEffectorRadialType::UCEEffectorRadialType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 18 · function

```
UCEEffectorRadialType::UCEEffectorRadialType()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorBoundType(TEXT("Radial"), static_cast<int32>(ECEClonerEffectorType::Radial))
20 Пустое тело функции.
```

<a id="sym-862644"></a>

## UCEEffectorRadialType::SetRadialAngle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 23 · prototype

```
void UCEEffectorRadialType::SetRadialAngle(float InAngle)
```

[Разбор связанной реализации](symbols-0862.md#sym-861576)

<a id="sym-862645"></a>

## UCEEffectorRadialType::GetRadialAngle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 26 · function

```
float UCEEffectorRadialType::GetRadialAngle() const
```

AST · строки 26–29

```
28 Возвращает RadialAngle
```

<a id="sym-862646"></a>

## UCEEffectorRadialType::SetRadialMinRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 32 · prototype

```
void UCEEffectorRadialType::SetRadialMinRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861577)

<a id="sym-862647"></a>

## UCEEffectorRadialType::GetRadialMinRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 35 · function

```
float UCEEffectorRadialType::GetRadialMinRadius() const
```

AST · строки 35–38

```
37 Возвращает RadialMinRadius
```

<a id="sym-862648"></a>

## UCEEffectorRadialType::SetRadialMaxRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 41 · prototype

```
void UCEEffectorRadialType::SetRadialMaxRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861578)

<a id="sym-862649"></a>

## UCEEffectorRadialType::GetRadialMaxRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 44 · function

```
float UCEEffectorRadialType::GetRadialMaxRadius() const
```

AST · строки 44–47

```
46 Возвращает RadialMaxRadius
```

<a id="sym-862650"></a>

## UCEEffectorRadialType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 51 · prototype

```
void UCEEffectorRadialType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861579)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862651"></a>

## UCEEffectorRadialType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 55 · prototype

```
void UCEEffectorRadialType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861580)

Комментарий исходника

```
~ Begin UCEEffectorTypeBase
```

<a id="sym-862652"></a>

## UCEEffectorRadialType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 60 · prototype

```
void UCEEffectorRadialType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861583)

<a id="sym-862653"></a>

## UCEEffectorRadialType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorRadialType.h, строка 61 · prototype

```
void UCEEffectorRadialType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-0862.md#sym-861584)

<a id="sym-862654"></a>

## UCEEffectorSphereType::UCEEffectorSphereType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 18 · function

```
UCEEffectorSphereType::UCEEffectorSphereType()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorBoundType(TEXT("Sphere"), static_cast<int32>(ECEClonerEffectorType::Sphere))
20 Пустое тело функции.
```

<a id="sym-862655"></a>

## UCEEffectorSphereType::SetOuterRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 23 · prototype

```
void UCEEffectorSphereType::SetOuterRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861585)

<a id="sym-862656"></a>

## UCEEffectorSphereType::GetOuterRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 26 · function

```
float UCEEffectorSphereType::GetOuterRadius() const
```

AST · строки 26–29

```
28 Возвращает OuterRadius
```

<a id="sym-862657"></a>

## UCEEffectorSphereType::SetInnerRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 32 · prototype

```
void UCEEffectorSphereType::SetInnerRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861586)

<a id="sym-862658"></a>

## UCEEffectorSphereType::GetInnerRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 35 · function

```
float UCEEffectorSphereType::GetInnerRadius() const
```

AST · строки 35–38

```
37 Возвращает InnerRadius
```

<a id="sym-862659"></a>

## UCEEffectorSphereType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 42 · prototype

```
void UCEEffectorSphereType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861587)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862660"></a>

## UCEEffectorSphereType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 46 · prototype

```
void UCEEffectorSphereType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861588)

Комментарий исходника

```
~ Begin UCEEffectorTypeBase
```

<a id="sym-862661"></a>

## UCEEffectorSphereType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 51 · prototype

```
void UCEEffectorSphereType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861591)

<a id="sym-862662"></a>

## UCEEffectorSphereType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorSphereType.h, строка 52 · prototype

```
void UCEEffectorSphereType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-0862.md#sym-861592)

<a id="sym-862663"></a>

## UCEEffectorTorusType::UCEEffectorTorusType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 18 · function

```
UCEEffectorTorusType::UCEEffectorTorusType()
```

AST · строки 18–20

```
19 Инициализирует — : UCEEffectorBoundType(TEXT("Torus"), static_cast<int32>(ECEClonerEffectorType::Torus))
20 Пустое тело функции.
```

<a id="sym-862664"></a>

## UCEEffectorTorusType::SetTorusRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 23 · prototype

```
void UCEEffectorTorusType::SetTorusRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861593)

<a id="sym-862665"></a>

## UCEEffectorTorusType::GetTorusRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 26 · function

```
float UCEEffectorTorusType::GetTorusRadius() const
```

AST · строки 26–29

```
28 Возвращает TorusRadius
```

<a id="sym-862666"></a>

## UCEEffectorTorusType::SetTorusInnerRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 32 · prototype

```
void UCEEffectorTorusType::SetTorusInnerRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861594)

<a id="sym-862667"></a>

## UCEEffectorTorusType::GetTorusInnerRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 35 · function

```
float UCEEffectorTorusType::GetTorusInnerRadius() const
```

AST · строки 35–38

```
37 Возвращает TorusInnerRadius
```

<a id="sym-862668"></a>

## UCEEffectorTorusType::SetTorusOuterRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 41 · prototype

```
void UCEEffectorTorusType::SetTorusOuterRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861595)

<a id="sym-862669"></a>

## UCEEffectorTorusType::GetTorusOuterRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 44 · function

```
float UCEEffectorTorusType::GetTorusOuterRadius() const
```

AST · строки 44–47

```
46 Возвращает TorusOuterRadius
```

<a id="sym-862670"></a>

## UCEEffectorTorusType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 51 · prototype

```
void UCEEffectorTorusType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861596)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862671"></a>

## UCEEffectorTorusType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 55 · prototype

```
void UCEEffectorTorusType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861597)

Комментарий исходника

```
~ Begin UCEEffectorTypeBase
```

<a id="sym-862672"></a>

## UCEEffectorTorusType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 60 · prototype

```
void UCEEffectorTorusType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861600)

<a id="sym-862673"></a>

## UCEEffectorTorusType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTorusType.h, строка 61 · prototype

```
void UCEEffectorTorusType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-0862.md#sym-861601)

<a id="sym-862674"></a>

## UCEEffectorTypeBase::UCEEffectorTypeBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 27 · function

```
UCEEffectorTypeBase::UCEEffectorTypeBase()
```

AST · строки 27–29

```
28 Инициализирует — : UCEEffectorTypeBase(NAME_None, INDEX_NONE)
29 Пустое тело функции.
```

<a id="sym-862675"></a>

## UCEEffectorTypeBase::UCEEffectorTypeBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 31 · function

```
UCEEffectorTypeBase::UCEEffectorTypeBase(FName InTypeName,int32 InTypeIdentifier)
```

AST · строки 31–36

```
32 Инициализирует — : UCEEffectorExtensionBase( InTypeName ) , TypeIdentifier(InTypeIdentifier)
36 Пустое тело функции.
```

<a id="sym-862676"></a>

## UCEEffectorTypeBase::GetTypeIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 38 · function

```
int32 UCEEffectorTypeBase::GetTypeIdentifier() const
```

AST · строки 38–41

```
40 Возвращает TypeIdentifier
```

<a id="sym-862677"></a>

## UCEEffectorTypeBase::VisualizerFlagToIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 44 · prototype

```
int32 UCEEffectorTypeBase::VisualizerFlagToIdentifier(int32 InVisualizerFlag)
```

[Разбор связанной реализации](symbols-0862.md#sym-861607)

<a id="sym-862678"></a>

## UCEEffectorTypeBase::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 48 · prototype

```
void UCEEffectorTypeBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0862.md#sym-861603)

<a id="sym-862679"></a>

## UCEEffectorTypeBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 53 · prototype

```
void UCEEffectorTypeBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861602)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862680"></a>

## UCEEffectorTypeBase::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 57 · prototype

```
void UCEEffectorTypeBase::OnExtensionActivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861609)

Комментарий исходника

```
~ Begin UCEEffectorExtensionBase
```

<a id="sym-862681"></a>

## UCEEffectorTypeBase::MarkVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 60 · prototype

```
void UCEEffectorTypeBase::MarkVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861606)

<a id="sym-862682"></a>

## UCEEffectorTypeBase::UpdateVisualizer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 61 · prototype

```
void UCEEffectorTypeBase::UpdateVisualizer(int32 InVisualizerFlag,TFunctionRef<void (UDynamicMesh *)> InMeshFunction) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861608)

<a id="sym-862683"></a>

## UCEEffectorTypeBase::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 64 · function

```
void UCEEffectorTypeBase::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-862684"></a>

## UCEEffectorTypeBase::OnVisualizerPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 67 · prototype

```
void UCEEffectorTypeBase::OnVisualizerPropertyChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861604)

<a id="sym-862685"></a>

## UCEEffectorTypeBase::OnVisualizerTick

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorTypeBase.h, строка 68 · prototype

```
bool UCEEffectorTypeBase::OnVisualizerTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0862.md#sym-861605)

<a id="sym-862686"></a>

## UCEEffectorUnboundType::UCEEffectorUnboundType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorUnboundType.h, строка 15 · function

```
UCEEffectorUnboundType::UCEEffectorUnboundType()
```

AST · строки 15–17

```
16 Инициализирует — : UCEEffectorTypeBase(TEXT("Unbound"), static_cast<int32>(ECEClonerEffectorType::Unbound))
17 Пустое тело функции.
```

<a id="sym-862687"></a>

## UCEEffectorUnboundType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Effector/Types/CEEffectorUnboundType.h, строка 21 · prototype

```
void UCEEffectorUnboundType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861610)

Комментарий исходника

```
~ Begin UCEEffectorTypeBase
```

<a id="sym-862688"></a>

## UCEClonerSubsystem::OnSubsystemInitialized

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 37 · function

```
FOnSubsystemInitialized::RegistrationType & UCEClonerSubsystem::OnSubsystemInitialized()
```

Границы Ctags · строки 37–40

```
39 Возвращает OnSubsystemInitializedDelegate
```

<a id="sym-862689"></a>

## UCEClonerSubsystem::OnClonerSetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 42 · function

```
FOnClonerSetEnabled::RegistrationType & UCEClonerSubsystem::OnClonerSetEnabled()
```

Границы Ctags · строки 42–45

```
44 Возвращает OnClonerSetEnabledDelegate
```

<a id="sym-862690"></a>

## UCEClonerSubsystem::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 47 · function

```
UCEClonerSubsystem::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<ICEClonerSceneTreeCustomResolver>,FOnGetSceneTreeResolver,ULevel *)
```

Границы Ctags · строки 47–51

```
50 Возвращает OnGetSceneTreeResolverDelegate
```

<a id="sym-862691"></a>

## UCEClonerSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 54 · prototype

```
UCEClonerSubsystem * UCEClonerSubsystem::Get()
```

[Разбор связанной реализации](symbols-0862.md#sym-861639)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-862692"></a>

## UCEClonerSubsystem::RegisterLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 56 · prototype

```
bool UCEClonerSubsystem::RegisterLayoutClass(UClass * InClonerLayoutClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861644)

<a id="sym-862693"></a>

## UCEClonerSubsystem::UnregisterLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 58 · prototype

```
bool UCEClonerSubsystem::UnregisterLayoutClass(UClass * InClonerLayoutClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861645)

<a id="sym-862694"></a>

## UCEClonerSubsystem::IsLayoutClassRegistered

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 60 · prototype

```
bool UCEClonerSubsystem::IsLayoutClassRegistered(UClass * InClonerLayoutClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861646)

<a id="sym-862695"></a>

## UCEClonerSubsystem::GetLayoutNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 63 · prototype

```
TSet<FName> UCEClonerSubsystem::GetLayoutNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861667)

Комментарий исходника

```
Get available cloner layout names to use in dropdown
```

<a id="sym-862696"></a>

## UCEClonerSubsystem::GetLayoutClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 66 · prototype

```
TSet<TSubclassOf<UCEClonerLayoutBase>> UCEClonerSubsystem::GetLayoutClasses() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861668)

Комментарий исходника

```
Get available cloner layout classes
```

<a id="sym-862697"></a>

## UCEClonerSubsystem::FindLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 69 · prototype

```
FName UCEClonerSubsystem::FindLayoutName(TSubclassOf<UCEClonerLayoutBase> InLayoutClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861669)

Комментарий исходника

```
Based on a layout class, find layout name
```

<a id="sym-862698"></a>

## UCEClonerSubsystem::FindLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 72 · prototype

```
TSubclassOf<UCEClonerLayoutBase> UCEClonerSubsystem::FindLayoutClass(FName InLayoutName) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861670)

Комментарий исходника

```
Based on a layout name, find layout class
```

<a id="sym-862699"></a>

## UCEClonerSubsystem::CreateNewLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 75 · prototype

```
UCEClonerLayoutBase * UCEClonerSubsystem::CreateNewLayout(FName InLayoutName,UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0862.md#sym-861671)

Комментарий исходника

```
Creates a new layout instance for a cloner
```

<a id="sym-862700"></a>

## UCEClonerSubsystem::RegisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 77 · prototype

```
bool UCEClonerSubsystem::RegisterExtensionClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861647)

<a id="sym-862701"></a>

## UCEClonerSubsystem::UnregisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 79 · prototype

```
bool UCEClonerSubsystem::UnregisterExtensionClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861648)

<a id="sym-862702"></a>

## UCEClonerSubsystem::IsExtensionClassRegistered

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 81 · prototype

```
bool UCEClonerSubsystem::IsExtensionClassRegistered(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861649)

<a id="sym-862703"></a>

## UCEClonerSubsystem::GetExtensionNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 84 · prototype

```
TSet<FName> UCEClonerSubsystem::GetExtensionNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861650)

Комментарий исходника

```
Get available cloner extension names to use
```

<a id="sym-862704"></a>

## UCEClonerSubsystem::GetExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 87 · prototype

```
TSet<TSubclassOf<UCEClonerExtensionBase>> UCEClonerSubsystem::GetExtensionClasses() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861651)

Комментарий исходника

```
Get available cloner extension classes to use
```

<a id="sym-862705"></a>

## UCEClonerSubsystem::FindExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 90 · prototype

```
FName UCEClonerSubsystem::FindExtensionName(TSubclassOf<UCEClonerExtensionBase> InClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861652)

Комментарий исходника

```
Based on a extension class, find extension name
```

<a id="sym-862706"></a>

## UCEClonerSubsystem::CreateNewExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 93 · prototype

```
UCEClonerExtensionBase * UCEClonerSubsystem::CreateNewExtension(FName InExtensionName,UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0862.md#sym-861653)

Комментарий исходника

```
Creates a new extension instance for a cloner
```

<a id="sym-862707"></a>

## UCEClonerSubsystem::SetClonersEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 96 · prototype

```
void UCEClonerSubsystem::SetClonersEnabled(const TSet<UCEClonerComponent * > & InCloners,bool bInEnable,bool bInShouldTransact)
```

[Разбор связанной реализации](symbols-0862.md#sym-861654)

Комментарий исходника

```
Set cloners state and optionally transact
```

<a id="sym-862708"></a>

## UCEClonerSubsystem::SetLevelClonersEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 99 · prototype

```
void UCEClonerSubsystem::SetLevelClonersEnabled(const UWorld * InWorld,bool bInEnable,bool bInShouldTransact)
```

[Разбор связанной реализации](symbols-0862.md#sym-861655)

Комментарий исходника

```
Set cloners state in world and optionally transact
```

<a id="sym-862709"></a>

## UCEClonerSubsystem::ConvertCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 103 · prototype

```
void UCEClonerSubsystem::ConvertCloners(const TSet<UCEClonerComponent * > & InCloners,ECEClonerMeshConversion InMeshConversion)
```

[Разбор связанной реализации](symbols-0862.md#sym-861656)

Комментарий исходника

```
Converts cloners simulation to a mesh
```

<a id="sym-862710"></a>

## UCEClonerSubsystem::__anon0c41d6a20102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 107 · function

```
UCEClonerSubsystem::__anon0c41d6a20102(UCEEffectorComponent*)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Пустое тело функции.
```

<a id="sym-862711"></a>

## UCEClonerSubsystem::CreateLinkedEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 107 · prototype

```
TArray<UCEEffectorComponent * > UCEClonerSubsystem::CreateLinkedEffectors(const TArray<UCEClonerComponent * > & InCloners,ECEClonerActionFlags InFlags,TFunctionRef<void (UCEEffectorComponent *)> InGenerator=[](UCEEffectorComponent *){})
```

[Разбор связанной реализации](symbols-0862.md#sym-861657)

Комментарий исходника

```
Spawn linked effectors with a generator and optionally transact
```

<a id="sym-862712"></a>

## UCEClonerSubsystem::CreateClonerWithActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 110 · prototype

```
UCEClonerComponent * UCEClonerSubsystem::CreateClonerWithActors(UWorld * InWorld,const TSet<AActor * > & InActors,ECEClonerActionFlags InFlags)
```

[Разбор связанной реализации](symbols-0862.md#sym-861658)

Комментарий исходника

```
Creates a new cloner with actors attached
```

<a id="sym-862713"></a>

## UCEClonerSubsystem::FireMaterialWarning

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 113 · prototype

```
void UCEClonerSubsystem::FireMaterialWarning(const AActor * InClonerActor,const AActor * InContextActor,const TArray<TWeakObjectPtr<UMaterialInterface>> & InUnsetMaterials)
```

[Разбор связанной реализации](symbols-0862.md#sym-861659)

Комментарий исходника

```
Fires a warning about unset materials used within a cloner
```

<a id="sym-862714"></a>

## UCEClonerSubsystem::RegisterAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 116 · prototype

```
bool UCEClonerSubsystem::RegisterAttachmentTreeBehavior(FName InName,TFunction<TSharedRef<ICEClonerAttachmentTreeBehavior> ()> & InCreator)
```

[Разбор связанной реализации](symbols-0862.md#sym-861660)

Комментарий исходника

```
Register an attachment tree behavior
```

<a id="sym-862715"></a>

## UCEClonerSubsystem::UnregisterAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 119 · prototype

```
bool UCEClonerSubsystem::UnregisterAttachmentTreeBehavior(FName InName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861661)

Комментарий исходника

```
Unregister an attachment tree behavior
```

<a id="sym-862716"></a>

## UCEClonerSubsystem::GetAttachmentTreeBehaviorNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 122 · prototype

```
TArray<FName> UCEClonerSubsystem::GetAttachmentTreeBehaviorNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861662)

Комментарий исходника

```
Gets all attachment behavior registered
```

<a id="sym-862717"></a>

## UCEClonerSubsystem::CreateAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 125 · prototype

```
TSharedPtr<ICEClonerAttachmentTreeBehavior> UCEClonerSubsystem::CreateAttachmentTreeBehavior(FName InName) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861663)

Комментарий исходника

```
Creates the specific attachment tree behavior
```

<a id="sym-862718"></a>

## UCEClonerSubsystem::FindCustomLevelSceneTreeResolver

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 128 · prototype

```
TSharedPtr<ICEClonerSceneTreeCustomResolver> UCEClonerSubsystem::FindCustomLevelSceneTreeResolver(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0862.md#sym-861664)

Комментарий исходника

```
Finds a custom scene tree resolver for a specific level if available
```

<a id="sym-862719"></a>

## UCEClonerSubsystem::FindOrLoadTemplateNiagaraSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 131 · prototype

```
const UNiagaraSystem * UCEClonerSubsystem::FindOrLoadTemplateNiagaraSystem(const UCEClonerLayoutBase * InLayout)
```

[Разбор связанной реализации](symbols-0862.md#sym-861665)

Комментарий исходника

```
Finds or loads the template niagara system to be used by the layout
```

<a id="sym-862720"></a>

## UCEClonerSubsystem::FindOrLoadBaseNiagaraSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 134 · prototype

```
const UNiagaraSystem * UCEClonerSubsystem::FindOrLoadBaseNiagaraSystem()
```

[Разбор связанной реализации](symbols-0862.md#sym-861666)

Комментарий исходника

```
Finds or loads the base niagara system all layouts use
```

<a id="sym-862721"></a>

## UCEClonerSubsystem::Initialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 145 · prototype

```
void UCEClonerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0862.md#sym-861640)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-862722"></a>

## UCEClonerSubsystem::Deinitialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 146 · prototype

```
void UCEClonerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0862.md#sym-861643)

<a id="sym-862723"></a>

## UCEClonerSubsystem::ScanForRegistrableClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 149 · prototype

```
void UCEClonerSubsystem::ScanForRegistrableClasses()
```

[Разбор связанной реализации](symbols-0862.md#sym-861672)

<a id="sym-862724"></a>

## UCEClonerSubsystem::OnLevelCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 151 · prototype

```
void UCEClonerSubsystem::OnLevelCleanup(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0862.md#sym-861673)

<a id="sym-862725"></a>

## UCEClonerSubsystem::OnWorldCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEClonerSubsystem.h, строка 152 · prototype

```
void UCEClonerSubsystem::OnWorldCleanup(UWorld * InWorld,bool,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0862.md#sym-861674)

<a id="sym-862726"></a>

## UCEEffectorSubsystem::OnSubsystemInitialized

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 24 · function

```
FOnSubsystemInitialized::RegistrationType & UCEEffectorSubsystem::OnSubsystemInitialized()
```

Границы Ctags · строки 24–27

```
26 Возвращает OnSubsystemInitializedDelegate
```

<a id="sym-862727"></a>

## UCEEffectorSubsystem::OnEffectorIdentifierChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 29 · function

```
FOnEffectorIdentifierChanged::RegistrationType & UCEEffectorSubsystem::OnEffectorIdentifierChanged()
```

Границы Ctags · строки 29–32

```
31 Возвращает OnEffectorIdentifierChangedDelegate
```

<a id="sym-862728"></a>

## UCEEffectorSubsystem::OnEffectorSetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 34 · function

```
FOnEffectorSetEnabled::RegistrationType & UCEEffectorSubsystem::OnEffectorSetEnabled()
```

Границы Ctags · строки 34–37

```
36 Возвращает OnEffectorSetEnabledDelegate
```

<a id="sym-862729"></a>

## UCEEffectorSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 40 · prototype

```
UCEEffectorSubsystem * UCEEffectorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0862.md#sym-861675)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-862730"></a>

## UCEEffectorSubsystem::RegisterChannelEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 43 · prototype

```
bool UCEEffectorSubsystem::RegisterChannelEffector(UCEEffectorComponent * InEffector)
```

[Разбор связанной реализации](symbols-0862.md#sym-861679)

Комментарий исходника

```
Registers an effector actor to use it within a effector channel
```

<a id="sym-862731"></a>

## UCEEffectorSubsystem::UnregisterChannelEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 46 · prototype

```
bool UCEEffectorSubsystem::UnregisterChannelEffector(UCEEffectorComponent * InEffector)
```

[Разбор связанной реализации](symbols-0862.md#sym-861680)

Комментарий исходника

```
Unregister an effector actor used within a effector channel
```

<a id="sym-862732"></a>

## UCEEffectorSubsystem::GetEffectorByChannelIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 49 · prototype

```
UCEEffectorComponent * UCEEffectorSubsystem::GetEffectorByChannelIdentifier(int32 InIdentifier) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861681)

Комментарий исходника

```
Get the effector using this channel identifier
```

<a id="sym-862733"></a>

## UCEEffectorSubsystem::RegisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 51 · prototype

```
bool UCEEffectorSubsystem::RegisterExtensionClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861682)

<a id="sym-862734"></a>

## UCEEffectorSubsystem::UnregisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 53 · prototype

```
bool UCEEffectorSubsystem::UnregisterExtensionClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861683)

<a id="sym-862735"></a>

## UCEEffectorSubsystem::IsExtensionClassRegistered

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 55 · prototype

```
bool UCEEffectorSubsystem::IsExtensionClassRegistered(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861684)

<a id="sym-862736"></a>

## UCEEffectorSubsystem::GetExtensionNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 58 · function

```
TSet<FName> UCEEffectorSubsystem::GetExtensionNames() const
```

AST · строки 58–61

```
60 Возвращает GetExtensionNames(InExtensionClass::StaticClass())
```

<a id="sym-862737"></a>

## UCEEffectorSubsystem::GetExtensionNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 63 · prototype

```
TSet<FName> UCEEffectorSubsystem::GetExtensionNames(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861685)

<a id="sym-862738"></a>

## UCEEffectorSubsystem::GetExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 66 · function

```
TSet<TSubclassOf<UCEEffectorExtensionBase>> UCEEffectorSubsystem::GetExtensionClasses() const
```

AST · строки 66–69

```
68 Возвращает GetExtensionClasses(InExtensionClass::StaticClass())
```

<a id="sym-862739"></a>

## UCEEffectorSubsystem::GetExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 71 · prototype

```
TSet<TSubclassOf<UCEEffectorExtensionBase>> UCEEffectorSubsystem::GetExtensionClasses(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861686)

<a id="sym-862740"></a>

## UCEEffectorSubsystem::FindExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 74 · prototype

```
FName UCEEffectorSubsystem::FindExtensionName(TSubclassOf<UCEEffectorExtensionBase> InClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861687)

Комментарий исходника

```
Based on a extension class, find extension name
```

<a id="sym-862741"></a>

## UCEEffectorSubsystem::CreateNewExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 77 · prototype

```
UCEEffectorExtensionBase * UCEEffectorSubsystem::CreateNewExtension(FName InExtensionName,UCEEffectorComponent * InEffector)
```

[Разбор связанной реализации](symbols-0862.md#sym-861688)

Комментарий исходника

```
Creates a new extension instance for an effector
```

<a id="sym-862742"></a>

## UCEEffectorSubsystem::SetEffectorsEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 80 · prototype

```
void UCEEffectorSubsystem::SetEffectorsEnabled(const TSet<UCEEffectorComponent * > & InEffectors,bool bInEnable,bool bInShouldTransact)
```

[Разбор связанной реализации](symbols-0862.md#sym-861689)

Комментарий исходника

```
Set effectors state and optionally transact
```

<a id="sym-862743"></a>

## UCEEffectorSubsystem::SetLevelEffectorsEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 83 · prototype

```
void UCEEffectorSubsystem::SetLevelEffectorsEnabled(const UWorld * InWorld,bool bInEnable,bool bInShouldTransact)
```

[Разбор связанной реализации](symbols-0862.md#sym-861690)

Комментарий исходника

```
Set effectors state in world and optionally transact
```

<a id="sym-862744"></a>

## UCEEffectorSubsystem::Initialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 98 · prototype

```
void UCEEffectorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0862.md#sym-861676)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-862745"></a>

## UCEEffectorSubsystem::Deinitialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 99 · prototype

```
void UCEEffectorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0862.md#sym-861678)

<a id="sym-862746"></a>

## UCEEffectorSubsystem::GetStatId

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 103 · prototype

```
TStatId UCEEffectorSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861695)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-862747"></a>

## UCEEffectorSubsystem::Tick

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 104 · prototype

```
void UCEEffectorSubsystem::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0862.md#sym-861696)

<a id="sym-862748"></a>

## UCEEffectorSubsystem::IsTickable

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 105 · prototype

```
bool UCEEffectorSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861697)

<a id="sym-862749"></a>

## UCEEffectorSubsystem::IsTickableInEditor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 106 · function

```
bool UCEEffectorSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-862750"></a>

## UCEEffectorSubsystem::GetTickableTickType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 107 · function

```
ETickableTickType UCEEffectorSubsystem::GetTickableTickType() const
```

AST · строки 107–107

```
107 Возвращает ETickableTickType::Conditional
```

<a id="sym-862751"></a>

## UCEEffectorSubsystem::UpdateEffectorChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 111 · prototype

```
void UCEEffectorSubsystem::UpdateEffectorChannel(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0862.md#sym-861691)

Комментарий исходника

```
Updates all registered effectors
```

<a id="sym-862752"></a>

## UCEEffectorSubsystem::ScanForRegistrableClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Subsystems/CEEffectorSubsystem.h, строка 114 · prototype

```
void UCEEffectorSubsystem::ScanForRegistrableClasses()
```

[Разбор связанной реализации](symbols-0862.md#sym-861694)

Комментарий исходника

```
Scan classes and registers them
```

<a id="sym-862753"></a>

## UE::ClonerEffector::Utilities::GetMaterialWarningText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 16 · prototype

```
const FText & UE::ClonerEffector::Utilities::GetMaterialWarningText()
```

[Разбор связанной реализации](symbols-0862.md#sym-861698)

<a id="sym-862754"></a>

## UE::ClonerEffector::Utilities::ShowWarning

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 19 · prototype

```
void UE::ClonerEffector::Utilities::ShowWarning(const FText & InWarning)
```

[Разбор связанной реализации](symbols-0862.md#sym-861699)

Комментарий исходника

```
Show material warning notification when missing niagara usage flag
```

<a id="sym-862755"></a>

## UE::ClonerEffector::Utilities::IsMaterialDirtyable

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 23 · prototype

```
bool UE::ClonerEffector::Utilities::IsMaterialDirtyable(const UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0862.md#sym-861700)

Комментарий исходника

```
Only materials transient or part of the content folder can be dirtied, engine or plugins cannot
```

<a id="sym-862756"></a>

## UE::ClonerEffector::Utilities::IsMaterialUsageFlagSet

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 26 · prototype

```
bool UE::ClonerEffector::Utilities::IsMaterialUsageFlagSet(const UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0862.md#sym-861701)

Комментарий исходника

```
Check if material has niagara usage flag set
```

<a id="sym-862757"></a>

## UE::ClonerEffector::Utilities::FilterSupportedMaterials

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 29 · prototype

```
bool UE::ClonerEffector::Utilities::FilterSupportedMaterials(TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,TArray<TWeakObjectPtr<UMaterialInterface>> & OutUnsetMaterials,UMaterialInterface * InDefaultMaterial)
```

[Разбор связанной реализации](symbols-0862.md#sym-861702)

Комментарий исходника

```
Replaces all unsupported material by default material, gathers unset materials that needs recompiling with proper flags
```

<a id="sym-862758"></a>

## UE::ClonerEffector::Utilities::FilterSupportedMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 32 · prototype

```
bool UE::ClonerEffector::Utilities::FilterSupportedMaterial(UMaterialInterface * & InMaterial,UMaterialInterface * InDefaultMaterial)
```

[Разбор связанной реализации](symbols-0862.md#sym-861703)

Комментарий исходника

```
Check if a material is supported otherwise replaces it with default material
```

<a id="sym-862759"></a>

## UE::ClonerEffector::Utilities::SetActorVisibility

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 35 · prototype

```
void UE::ClonerEffector::Utilities::SetActorVisibility(AActor * InActor,bool bInVisibility,ECEClonerActorVisibility InTarget=ECEClonerActorVisibility::All)
```

[Разбор связанной реализации](symbols-0862.md#sym-861704)

Комментарий исходника

```
Set specific actor visibility
```

<a id="sym-862760"></a>

## UE::ClonerEffector::Utilities::FindClonerActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerEffectorUtilities.h, строка 38 · prototype

```
AActor * UE::ClonerEffector::Utilities::FindClonerActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861705)

Комментарий исходника

```
Look parent attach actor until first cloner component is found
```

<a id="sym-862761"></a>

## UCEClonerLibrary::GetClonerLayoutClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 27 · prototype

```
void UCEClonerLibrary::GetClonerLayoutClasses(TSet<TSubclassOf<UCEClonerLayoutBase>> & OutLayoutClasses)
```

[Разбор связанной реализации](symbols-0862.md#sym-861716)

Комментарий исходника

```
Retrieves all layout classes available for a cloner
@param OutLayoutClasses [Out] Layout classes available
```

<a id="sym-862762"></a>

## UCEClonerLibrary::GetClonerExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 34 · prototype

```
void UCEClonerLibrary::GetClonerExtensionClasses(TSet<TSubclassOf<UCEClonerExtensionBase>> & OutExtensionClasses)
```

[Разбор связанной реализации](symbols-0862.md#sym-861717)

Комментарий исходника

```
Retrieves all extension classes available for a cloner
@param OutExtensionClasses [Out] Extension classes available
```

<a id="sym-862763"></a>

## UCEClonerLibrary::GetClonerLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 43 · prototype

```
bool UCEClonerLibrary::GetClonerLayoutName(TSubclassOf<UCEClonerLayoutBase> InLayoutClass,FName & OutLayoutName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861718)

Комментарий исходника

```
Retrieves the layout name from a layout class
@param InLayoutClass Layout class to get the name from
@param OutLayoutName [Out] Layout name
@return true when the layout name was retrieved
```

<a id="sym-862764"></a>

## UCEClonerLibrary::GetClonerLayoutNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 51 · prototype

```
bool UCEClonerLibrary::GetClonerLayoutNames(TSet<FName> & OutLayoutNames)
```

[Разбор связанной реализации](symbols-0862.md#sym-861719)

Комментарий исходника

```
Retrieves all the layout names
@param OutLayoutNames [Out] Layout names
@return true when the layout names were retrieved
```

<a id="sym-862765"></a>

## UCEClonerLibrary::GetClonerLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 60 · prototype

```
bool UCEClonerLibrary::GetClonerLayoutClass(FName InLayoutName,TSubclassOf<UCEClonerLayoutBase> & OutLayoutClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861720)

Комментарий исходника

```
Retrieves the layout class from a layout name
@param InLayoutName Layout name to get the class from
@param OutLayoutClass [Out] Layout class
@return true when the layout class was retrieved
```

<a id="sym-862766"></a>

## UCEClonerLibrary::SetClonerLayoutByClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 73 · prototype

```
void UCEClonerLibrary::SetClonerLayoutByClass(const UObject * InWorldContext,FLatentActionInfo InLatentInfo,UCEClonerComponent * InCloner,TSubclassOf<UCEClonerLayoutBase> InLayoutClass,bool & bOutSuccess,UCEClonerLayoutBase * & OutLayout)
```

[Разбор связанной реализации](symbols-0862.md#sym-861721)

Комментарий исходника

```
Sets the active layout of a cloner and wait until the layout is loaded and active
@param InWorldContext World context object
@param InLatentInfo Latent action info 
@param InCloner Target cloner component
@param InLayoutClass Cloner layout class
@param bOutSuccess [Out] True when the layout class is set
@param OutLayout [Out] Layout object corresponding to the layout class
```

<a id="sym-862767"></a>

## UCEClonerLibrary::SetClonerLayoutByName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEClonerLibrary.h, строка 85 · prototype

```
void UCEClonerLibrary::SetClonerLayoutByName(const UObject * InWorldContext,FLatentActionInfo InLatentInfo,UCEClonerComponent * InCloner,FName InLayoutName,bool & bOutSuccess,UCEClonerLayoutBase * & OutLayout)
```

[Разбор связанной реализации](symbols-0862.md#sym-861722)

Комментарий исходника

```
Sets the active layout of a cloner and wait until the layout is loaded and active
@param InWorldContext World context object
@param InLatentInfo Latent action info 
@param InCloner Target cloner component
@param InLayoutName Cloner layout name
@param bOutSuccess [Out] True when the layout class is set
@param OutLayout [Out] Layout object corresponding to the layout class
```

<a id="sym-862768"></a>

## UCEEffectorLibrary::GetEffectorModeClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEEffectorLibrary.h, строка 27 · prototype

```
void UCEEffectorLibrary::GetEffectorModeClasses(TSet<TSubclassOf<UCEEffectorModeBase>> & OutModeClasses)
```

[Разбор связанной реализации](symbols-0862.md#sym-861723)

Комментарий исходника

```
Retrieves all mode classes available for an effector
@param OutModeClasses [Out] Available mode classes
```

<a id="sym-862769"></a>

## UCEEffectorLibrary::GetEffectorTypeClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEEffectorLibrary.h, строка 34 · prototype

```
void UCEEffectorLibrary::GetEffectorTypeClasses(TSet<TSubclassOf<UCEEffectorTypeBase>> & OutTypeClasses)
```

[Разбор связанной реализации](symbols-0862.md#sym-861724)

Комментарий исходника

```
Retrieves all type classes available for an effector
@param OutTypeClasses [Out] Available type classes
```

<a id="sym-862770"></a>

## UCEEffectorLibrary::GetEffectorTypeNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEEffectorLibrary.h, строка 41 · prototype

```
void UCEEffectorLibrary::GetEffectorTypeNames(TSet<FName> & OutTypeNames)
```

[Разбор связанной реализации](symbols-0862.md#sym-861725)

Комментарий исходника

```
Retrieves all type classes available for an effector
@param OutTypeNames [Out] Available type names
```

<a id="sym-862771"></a>

## UCEEffectorLibrary::GetEffectorEffectClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Utilities/CEEffectorLibrary.h, строка 48 · prototype

```
void UCEEffectorLibrary::GetEffectorEffectClasses(TSet<TSubclassOf<UCEEffectorEffectBase>> & OutEffectClasses)
```

[Разбор связанной реализации](symbols-0862.md#sym-861726)

Комментарий исходника

```
Retrieves all effect classes available for an effector
@param OutEffectClasses [Out] Available effect classes
```

<a id="sym-862772"></a>

## FCEEditorInputPreprocessor::RefocusLastWidget

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.cpp, строка 10 · function

```
void FCEEditorInputPreprocessor::RefocusLastWidget()
```

AST · строки 10–47

```
12 Если (!FSlateApplication::IsInitialized() || !bShouldRefocus)
14   Завершает вызов без значения
17 Записывает в bShouldRefocus значение false
19 Объявляет — const FSlateApplication& SlateApp = FSlateApplication::Get();
21 Если (const TSharedPtr<SWidget> FocusedWidget = SlateApp.GetKeyboardFocusedWidget())
23   Объявляет — const FVector2D ScreenPos = FocusedWidget->GetCachedGeometry().GetAbsolutePosition() + FocusedWidget->GetCachedGeometry().GetLocalSize() / 2;
25   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [ScreenPos](float)->bool { if (!FSlateApplication::IsInitialized()) { return false; } FSlateApplication& SlateApp = FSlateApplication::Get(); // Hit-test at the event position const FWidgetPath WidgetPath = SlateApp.LocateWindowUnderMouse(ScreenPos, SlateApp.GetInteractiveTopLevelWindows()); if (WidgetPath.IsValid() && WidgetPath.Widgets.Num() > 0) { // Last in the path is the most specific widget under the cursor TSharedRef<SWidget> TargetWidget = WidgetPath.Widgets.Last().Widget; SlateApp.SetAllUserFocus(TargetWidget); } return false; }))
```

<a id="sym-862773"></a>

## FCEEditorInputPreprocessor::RefocusLastWidget::__anonfd10629b0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.cpp, строка 26 · function

```
bool FCEEditorInputPreprocessor::RefocusLastWidget::__anonfd10629b0102(float)
```

Лямбда AST · строки 26–45

```
25 Захват лямбды — [ScreenPos]
27 Если (!FSlateApplication::IsInitialized())
29   Возвращает false
32 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
35 Объявляет — const FWidgetPath WidgetPath = SlateApp.LocateWindowUnderMouse(ScreenPos, SlateApp.GetInteractiveTopLevelWindows());
37 Если (WidgetPath.IsValid() && WidgetPath.Widgets.Num() > 0)
40   Объявляет — TSharedRef<SWidget> TargetWidget = WidgetPath.Widgets.Last().Widget;
41   Вызывает SlateApp.SetAllUserFocus(TargetWidget)
44 Возвращает false
```

<a id="sym-862774"></a>

## FCEEditorInputPreprocessor::Register

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.cpp, строка 49 · function

```
void FCEEditorInputPreprocessor::Register()
```

AST · строки 49–55

```
51 Если (!bRegistered && FSlateApplication::IsInitialized())
53   Записывает в bRegistered значение FSlateApplication::Get().RegisterInputPreProcessor(SharedThis(this))
```

<a id="sym-862775"></a>

## FCEEditorInputPreprocessor::Unregister

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.cpp, строка 57 · function

```
void FCEEditorInputPreprocessor::Unregister()
```

AST · строки 57–64

```
59 Если (bRegistered && FSlateApplication::IsInitialized())
61   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(SharedThis(this))
62   Записывает в bRegistered значение false
```

<a id="sym-862776"></a>

## FCEEditorInputPreprocessor::Tick

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 19 · function

```
void FCEEditorInputPreprocessor::Tick(const float InDeltaTime,FSlateApplication & InSlateApp,TSharedRef<ICursor> InCursor)
```

Границы Ctags · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-862777"></a>

## FCEEditorInputPreprocessor::HandleKeyDownEvent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 23 · function

```
bool FCEEditorInputPreprocessor::HandleKeyDownEvent(FSlateApplication & InSlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 23–28

```
25 Записывает в bShouldRefocus значение InKeyEvent.GetKey() == EKeys::Tab || InKeyEvent.GetKey() == EKeys::Enter
27 Возвращает false
```

<a id="sym-862778"></a>

## FCEEditorInputPreprocessor::HandleMouseButtonDownEvent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 30 · function

```
bool FCEEditorInputPreprocessor::HandleMouseButtonDownEvent(FSlateApplication & InSlateApp,const FPointerEvent & InMouseEvent)
```

AST · строки 30–35

```
32 Записывает в bShouldRefocus значение false
34 Возвращает false
```

<a id="sym-862779"></a>

## FCEEditorInputPreprocessor::GetDebugName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 37 · function

```
const TCHAR * FCEEditorInputPreprocessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "ClonerEffector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("ClonerEffector")
```

<a id="sym-862780"></a>

## FCEEditorInputPreprocessor::RefocusLastWidget

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 43 · prototype

```
void FCEEditorInputPreprocessor::RefocusLastWidget()
```

[Разбор связанной реализации](symbols-0863.md#sym-862772)

<a id="sym-862781"></a>

## FCEEditorInputPreprocessor::Register

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 44 · prototype

```
void FCEEditorInputPreprocessor::Register()
```

[Разбор связанной реализации](symbols-0863.md#sym-862774)

<a id="sym-862782"></a>

## FCEEditorInputPreprocessor::Unregister

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorInputPreprocessor.h, строка 45 · prototype

```
void FCEEditorInputPreprocessor::Unregister()
```

[Разбор связанной реализации](symbols-0863.md#sym-862775)

<a id="sym-862783"></a>

## FCEEditorModule::StartupModule

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorModule.cpp, строка 31 · function

```
void FCEEditorModule::StartupModule()
```

AST · строки 31–60

```
34 Вызывает FCEEditorStyle::Get()
36 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
39 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(ACEClonerActor::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorClonerActorDetailCustomization::MakeInstance))
40 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEClonerComponent::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorClonerComponentDetailCustomization::MakeInstance))
41 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEClonerEffectorExtension::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorClonerEffectorExtensionDetailCustomization::MakeInstance))
42 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEClonerSplineLayout::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorClonerSplineLayoutDetailCustomization::MakeInstance))
43 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEClonerMeshLayout::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorClonerMeshLayoutDetailCustomization::MakeInstance))
44 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEClonerLifetimeExtension::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorClonerLifetimeExtensionDetailCustomization::MakeInstance))
46 Записывает в InputPreprocessor значение MakeShared<FCEEditorInputPreprocessor>()
49 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(ACEEffectorActor::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorEffectorActorDetailCustomization::MakeInstance))
50 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEEffectorComponent::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorEffectorComponentDetailCustomization::MakeInstance))
51 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UCEEffectorBoundType::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FCEEditorEffectorTypeDetailCustomization::MakeInstance))
54 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
55 Записывает в ClonerTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FMovieSceneClonerTrackEditor::CreateTrackEditor))
58 Записывает в ThrottleManager значение MakeShared<FCEEditorThrottleManager>()
59 Вызывает ThrottleManager->Init()
```

<a id="sym-862784"></a>

## FCEEditorModule::ShutdownModule

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorModule.cpp, строка 62 · function

```
void FCEEditorModule::ShutdownModule()
```

AST · строки 62–89

```
64 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
66   Перебор — for (const FName CustomizationName : CustomizationNames)
68     Вызывает PropertyModule->UnregisterCustomClassLayout(CustomizationName)
71   Вызывает CustomizationNames.Empty()
75 Если (ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
77   Вызывает SequencerModule->UnRegisterTrackEditor(ClonerTrackCreateEditorHandle)
78   Вызывает ClonerTrackCreateEditorHandle.Reset()
81 Если (InputPreprocessor.IsValid())
83   Вызывает InputPreprocessor->Unregister()
84   Вызывает InputPreprocessor.Reset()
87 Вызывает ThrottleManager.Reset()
88 Записывает в ThrottleManager значение nullptr
```

<a id="sym-862785"></a>

## FCEEditorModule::GetInputPreprocessor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorModule.cpp, строка 91 · function

```
TSharedPtr<FCEEditorInputPreprocessor> FCEEditorModule::GetInputPreprocessor()
```

AST · строки 91–99

```
93 Если (FCEEditorModule* EditorModule = FModuleManager::GetModulePtr<FCEEditorModule>(UE_MODULE_NAME))
95   Возвращает EditorModule->InputPreprocessor
98 Возвращает nullptr
```

<a id="sym-862786"></a>

## FCEEditorModule::StartupModule

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorModule.h, строка 14 · prototype

```
void FCEEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0863.md#sym-862783)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-862787"></a>

## FCEEditorModule::ShutdownModule

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorModule.h, строка 15 · prototype

```
void FCEEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0863.md#sym-862784)

<a id="sym-862788"></a>

## FCEEditorModule::GetInputPreprocessor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorModule.h, строка 18 · prototype

```
TSharedPtr<FCEEditorInputPreprocessor> FCEEditorModule::GetInputPreprocessor()
```

[Разбор связанной реализации](symbols-0863.md#sym-862785)

<a id="sym-862789"></a>

## FCEEditorThrottleScope::FCEEditorThrottleScope

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.cpp, строка 13 · function

```
FCEEditorThrottleScope::FCEEditorThrottleScope(FName InPropertyName)
```

AST · строки 13–17

```
14 Инициализирует — : PropertyName(InPropertyName)
16 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-862790"></a>

## FCEEditorThrottleScope::~FCEEditorThrottleScope

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.cpp, строка 19 · function

```
FCEEditorThrottleScope::~FCEEditorThrottleScope()
```

AST · строки 19–22

```
21 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-862791"></a>

## FCEEditorThrottleManager::~FCEEditorThrottleManager

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.cpp, строка 24 · function

```
FCEEditorThrottleManager::~FCEEditorThrottleManager()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Stop()
```

<a id="sym-862792"></a>

## FCEEditorThrottleManager::Init

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.cpp, строка 29 · function

```
void FCEEditorThrottleManager::Init()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP с аргументами this, &FCEEditorThrottleManager::OnPostPropertyChanged. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FCEEditorThrottleManager::OnPostPropertyChanged)
```

<a id="sym-862793"></a>

## FCEEditorThrottleManager::Stop

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.cpp, строка 34 · function

```
void FCEEditorThrottleManager::Stop()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-862794"></a>

## FCEEditorThrottleManager::OnPostPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.cpp, строка 39 · function

```
void FCEEditorThrottleManager::OnPostPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 39–78

```
41 Если (!IsValid(InObject))
43   Завершает вызов без значения
46 Объявляет — const AActor* Owner = InObject->GetTypedOuter<AActor>();
47 Если (!Owner || (!Owner->IsA<ACEClonerActor>() && !Owner->IsA<ACEEffectorActor>()))
49   Завершает вызов без значения
53 Объявляет — const FName PropertyName = InEvent.GetMemberPropertyName();
54 Если (PropertyName.IsNone())
56   Завершает вызов без значения
60 Если (InEvent.ChangeType == EPropertyChangeType::Interactive)
62   Если (!ThrottleScope.IsSet())
65     Вызывает ThrottleScope.Emplace(PropertyName)
68   Завершает вызов без значения
71 Если (!ThrottleScope.IsSet() || !ThrottleScope->GetPropertyName().IsEqual(PropertyName))
73   Завершает вызов без значения
77 Вызывает ThrottleScope.Reset()
```

<a id="sym-862795"></a>

## FCEEditorThrottleScope::FCEEditorThrottleScope

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 14 · prototype

```
FCEEditorThrottleScope::FCEEditorThrottleScope(FName InPropertyName)
```

[Разбор связанной реализации](symbols-0863.md#sym-862789)

<a id="sym-862796"></a>

## FCEEditorThrottleScope::~FCEEditorThrottleScope

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 16 · prototype

```
FCEEditorThrottleScope::~FCEEditorThrottleScope()
```

[Разбор связанной реализации](symbols-0863.md#sym-862790)

<a id="sym-862797"></a>

## FCEEditorThrottleScope::GetPropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 18 · function

```
FName FCEEditorThrottleScope::GetPropertyName() const
```

AST · строки 18–21

```
20 Возвращает PropertyName
```

<a id="sym-862798"></a>

## FCEEditorThrottleManager::FCEEditorThrottleManager

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 35 · prototype

```
FCEEditorThrottleManager::FCEEditorThrottleManager()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-862799"></a>

## FCEEditorThrottleManager::~FCEEditorThrottleManager

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 36 · prototype

```
FCEEditorThrottleManager::~FCEEditorThrottleManager()
```

[Разбор связанной реализации](symbols-0863.md#sym-862791)

<a id="sym-862800"></a>

## FCEEditorThrottleManager::Init

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 38 · prototype

```
void FCEEditorThrottleManager::Init()
```

[Разбор связанной реализации](symbols-0863.md#sym-862792)

<a id="sym-862801"></a>

## FCEEditorThrottleManager::Stop

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 40 · prototype

```
void FCEEditorThrottleManager::Stop()
```

[Разбор связанной реализации](symbols-0863.md#sym-862793)

<a id="sym-862802"></a>

## FCEEditorThrottleManager::OnPostPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/CEEditorThrottleManager.h, строка 43 · prototype

```
void FCEEditorThrottleManager::OnPostPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0863.md#sym-862794)

<a id="sym-862803"></a>

## UCEClonerActorFactory::UCEClonerActorFactory

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/CEClonerActorFactory.cpp, строка 9 · function

```
UCEClonerActorFactory::UCEClonerActorFactory()
```

AST · строки 9–12

```
11 Записывает в NewActorClass значение ACEClonerActor::StaticClass()
```

<a id="sym-862804"></a>

## UCEClonerActorFactory::SetClonerLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/CEClonerActorFactory.cpp, строка 14 · function

```
void UCEClonerActorFactory::SetClonerLayout(FName InLayoutName)
```

Выполняет присваивание ClonerLayoutName из InLayoutName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в ClonerLayoutName значение InLayoutName
```

<a id="sym-862805"></a>

## UCEClonerActorFactory::PostSpawnActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/CEClonerActorFactory.cpp, строка 19 · function

```
void UCEClonerActorFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

AST · строки 19–35

```
21 Вызывает Super::PostSpawnActor(InAsset, InNewActor)
23 Если (!ClonerLayoutName.IsNone())
25   Если (ACEClonerActor* ClonerActor = Cast<ACEClonerActor>(InNewActor))
27     Вызывает ClonerActor->SpawnDefaultActorAttached()
29     Если (UCEClonerComponent* ClonerComponent = ClonerActor->GetClonerComponent())
31       Вызывает ClonerComponent->SetLayoutName(ClonerLayoutName)
```

<a id="sym-862806"></a>

## UCEClonerActorFactory::PostPlaceAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/CEClonerActorFactory.cpp, строка 37 · function

```
void UCEClonerActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 37–49

```
39 Вызывает Super::PostPlaceAsset(InHandle, InPlacementInfo, InPlacementOptions)
41 Если (!InPlacementOptions.bIsCreatingPreviewElements && FEngineAnalytics::IsAvailable())
43   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
44   Вызывает Attributes.Reserve(2)
45   Вызывает Attributes.Emplace(TEXT("ToolClass"), GetNameSafe(GetClass()))
46   Вызывает Attributes.Emplace(TEXT("ActorClass"), GetNameSafe(NewActorClass))
47   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.PlaceActor"), Attributes)
```

<a id="sym-862807"></a>

## FCEEditorClonerActorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerActorDetailCustomization.cpp, строка 9 · function

```
void FCEEditorClonerActorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-862808"></a>

## FCEEditorClonerActorDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerActorDetailCustomization.cpp, строка 14 · function

```
void FCEEditorClonerActorDetailCustomization::RemoveEmptySections()
```

AST · строки 14–34

```
16 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Объявляет — const FName ComponentClassName = ACEClonerActor::StaticClass()->GetFName();
20 Объявляет — TSharedRef<FPropertySection> StreamingSection = PropertyModule.FindOrCreateSection(ComponentClassName, "Streaming", FText::GetEmpty());
21 Вызывает StreamingSection->RemoveCategory("WorldPartition")
22 Вызывает StreamingSection->RemoveCategory("DataLayers")
23 Вызывает StreamingSection->RemoveCategory("HLOD")
26 Объявляет — TSharedRef<FPropertySection> EffectsSection = PropertyModule.FindOrCreateSection(ComponentClassName, "Effects", FText::GetEmpty());
27 Вызывает EffectsSection->RemoveCategory("Niagara")
28 Вызывает EffectsSection->RemoveCategory("NiagaraComponent_Parameters")
29 Вызывает EffectsSection->RemoveCategory("NiagaraComponent_Utilities")
30 Вызывает EffectsSection->RemoveCategory("Activation")
31 Вызывает EffectsSection->RemoveCategory("Parameters")
32 Вызывает EffectsSection->RemoveCategory("Randomness")
33 Вызывает EffectsSection->RemoveCategory("Warmup")
```

<a id="sym-862809"></a>

## FCEEditorClonerActorDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerActorDetailCustomization.h, строка 12 · function

```
TSharedRef<IDetailCustomization> FCEEditorClonerActorDetailCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FCEEditorClonerActorDetailCustomization>()
```

<a id="sym-862810"></a>

## FCEEditorClonerActorDetailCustomization::FCEEditorClonerActorDetailCustomization

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerActorDetailCustomization.h, строка 17 · function

```
FCEEditorClonerActorDetailCustomization::FCEEditorClonerActorDetailCustomization()
```

Передаёт управление RemoveEmptySections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает RemoveEmptySections()
```

<a id="sym-862811"></a>

## FCEEditorClonerActorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerActorDetailCustomization.h, строка 23 · prototype

```
void FCEEditorClonerActorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862807)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862812"></a>

## FCEEditorClonerActorDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerActorDetailCustomization.h, строка 27 · prototype

```
void FCEEditorClonerActorDetailCustomization::RemoveEmptySections()
```

[Разбор связанной реализации](symbols-0863.md#sym-862808)

<a id="sym-862813"></a>

## FCEEditorClonerComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 25 · function

```
void FCEEditorClonerComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 25–261

```
27 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
28 Объявляет — const FName ComponentClassName = UCEClonerComponent::StaticClass()->GetFName();
31 Вызывает InDetailBuilder.HideCategory(TEXT("NiagaraComponent_Parameters"))
34 Вызывает InDetailBuilder.HideCategory(TEXT("NiagaraComponent_Utilities"))
35 Вызывает InDetailBuilder.HideCategory(TEXT("Niagara Utilities"))
38 Вызывает InDetailBuilder.HideCategory(TEXT("LOD"))
39 Вызывает InDetailBuilder.HideCategory(TEXT("HLOD"))
40 Вызывает InDetailBuilder.HideCategory(TEXT("Navigation"))
41 Вызывает InDetailBuilder.HideCategory(TEXT("AssetUserData"))
42 Вызывает InDetailBuilder.HideCategory(TEXT("Cooking"))
43 Вызывает InDetailBuilder.HideCategory(TEXT("Tags"))
45 Объявляет — TSharedRef<IPropertyUtilities> PropertyUtilities = InDetailBuilder.GetPropertyUtilities();
46 Записывает в PropertyUtilitiesWeak значение PropertyUtilities.ToWeakPtr()
47 Записывает в ClonerComponentsWeak значение InDetailBuilder.GetObjectsOfTypeBeingCustomized<UCEClonerComponent>()
51 Объявляет — TSharedRef<IPropertyHandle> LayoutHandle = InDetailBuilder.GetProperty(UCEClonerComponent::GetLayoutNamePropertyName(), UCEClonerComponent::StaticClass());
52 Вызывает LayoutHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateStatic(&FCEEditorClonerComponentDetailCustomization::OnPropertyChanged, PropertyUtilitiesWeak))
54 Объявляет — IDetailCategoryBuilder& LayoutCategoryBuilder = InDetailBuilder.EditCategory(TEXT("Layout"), FText::FromName(TEXT("Layout")));
55 Вызывает LayoutCategoryBuilder.AddProperty(LayoutHandle)
59 Объявляет — IDetailCategoryBuilder& GeneralCategory = InDetailBuilder.EditCategory(TEXT("General"), LOCTEXT("GeneralCategory", "General"), ECategoryPriority::Important);
60 Объявляет — IDetailCategoryBuilder& TransformCategory = InDetailBuilder.EditCategory(TEXT("Transform"), LOCTEXT("TransformCategory", "Transform"), ECategoryPriority::Important);
61 Вызывает TransformCategory.SetSortOrder(GeneralCategory.GetSortOrder() + 1)
63 Объявляет — const TSharedRef<FPropertySection> GeneralSection = PropertyModule.FindOrCreateSection(ComponentClassName, TEXT("General"), FText::FromName(TEXT("General")));
64 Вызывает GeneralSection->AddCategory(TEXT("General"))
68 Объявляет — const IDetailCategoryBuilder& ClonerCategoryBuilder = InDetailBuilder.EditCategory(TEXT("Cloner"), FText::FromName(TEXT("Cloner")));
69 Объявляет — const int32 ExtensionSortOrderOffset = 1;
70 Объявляет — const int32 StartSortOrder = ClonerCategoryBuilder.GetSortOrder() + 1;
73 Операция — struct FDetailsCategoryData { FName SectionName; int32 SortOrder; TArray<UObject*> Objects; }
80 Объявляет — TMap<FName, FDetailsCategoryData> CategoryToData;
81 Перебор — for (const TWeakObjectPtr<UCEClonerComponent>& ClonerComponentWeak : ClonerComponentsWeak)
83   Объявляет — const UCEClonerComponent* ClonerComponent = ClonerComponentWeak.Get();
85   Если (!ClonerComponent)
87     Переходит к следующей итерации — continue;
90   Если (UCEClonerLayoutBase* ActiveLayout = ClonerComponent->GetActiveLayout())
92     Объявляет — FDetailsCategoryData& CategoryData = CategoryToData.FindOrAdd(TEXT("Layout"));
93     Записывает в CategoryData.SectionName значение TEXT("Cloner")
94     Записывает в CategoryData.SortOrder значение StartSortOrder
95     Вызывает CategoryData.Objects.Add(ActiveLayout)
98   Перебор — for (UCEClonerExtensionBase* ActiveExtension : ClonerComponent->GetActiveExtensions())
100     Объявляет — FDetailsCategoryData& CategoryData = CategoryToData.FindOrAdd(ActiveExtension->GetExtensionName());
101     Записывает в CategoryData.SectionName значение ActiveExtension->GetExtensionSection().SectionName
102     Записывает в CategoryData.SortOrder значение StartSortOrder + ExtensionSortOrderOffset + ActiveExtension->GetExtensionSection().SectionOrder
103     Вызывает CategoryData.Objects.Add(ActiveExtension)
107 Объявляет — FAddPropertyParams AddParams;
108 Вызывает AddParams.CreateCategoryNodes(false)
109 Вызывает AddParams.HideRootObjectNode(true)
111 Объявляет — const TSharedPtr<FCEEditorInputPreprocessor> InputPreprocessor = FCEEditorModule::GetInputPreprocessor();
113 Если (InputPreprocessor.IsValid())
115   Вызывает InputPreprocessor->Unregister()
118 Перебор — for (const TPair<FName,FDetailsCategoryData>& CategoryToObjectsPair : CategoryToData)
120   Объявляет — const FName CategoryName = CategoryToObjectsPair.Key;
122   Если (CategoryName.IsNone() || CategoryToObjectsPair.Value.Objects.IsEmpty())
124     Переходит к следующей итерации — continue;
127   Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(CategoryName, FText::FromName(CategoryName));
128   Вызывает CategoryBuilder.SetSortOrder(CategoryToObjectsPair.Value.SortOrder)
130   Объявляет — const TSharedRef<FPropertySection> PropertySection = PropertyModule.FindOrCreateSection(ComponentClassName, CategoryToObjectsPair.Value.SectionName, FText::FromName(CategoryToObjectsPair.Value.SectionName));
131   Вызывает PropertySection->AddCategory(CategoryName)
133   Если (IDetailPropertyRow* ObjectRow = CategoryBuilder.AddExternalObjects(CategoryToObjectsPair.Value.Objects, EPropertyLocation::Default, AddParams))
135     Объявляет — TSharedPtr<IPropertyHandle> ObjectPropertyHandle = ObjectRow->GetPropertyHandle();
138     Вызывает ObjectPropertyHandle->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateStatic(&FCEEditorClonerComponentDetailCustomization::OnChildPropertyChanged, ObjectPropertyHandle.ToWeakPtr()))
141     Если (InputPreprocessor.IsValid())
143       Вызывает InputPreprocessor->Register()
148 Если (!InDetailBuilder.GetSelectedObjectsOfType<UCEClonerComponent>().IsEmpty())
150   Завершает вызов без значения
154 Объявляет — TMap<FName, FName> FunctionToCategory;
155 Перебор — for (const TWeakObjectPtr<UCEClonerComponent>& ClonerComponentWeak : ClonerComponentsWeak)
157   Объявляет — UCEClonerComponent* ClonerComponent = ClonerComponentWeak.Get();
159   Если (!ClonerComponent)
161     Переходит к следующей итерации — continue;
165   Перебор — for (UFunction* Function : TFieldRange<UFunction>(ClonerComponent->GetClass(), EFieldIteratorFlags::ExcludeSuper))
168     Если (Function && Function->HasMetaData("CallInEditor") && Function->NumParms == 0)
170       Объявляет — FName FunctionName = Function->GetFName();
171       Объявляет — TMap<TWeakObjectPtr<UObject>, TWeakObjectPtr<UFunction>>& ObjectFunctions = LayoutFunctionNames.FindOrAdd(FunctionName);
172       Вызывает ObjectFunctions.Add(ClonerComponent, Function)
173       Вызывает FunctionToCategory.Add(FunctionName, FName(Function->GetMetaData(TEXT("Category"))))
179 Вызывает FunctionToCategory.Add(TrackEditor, TEXT("Utilities"))
181 Если (!FunctionToCategory.IsEmpty())
183   Объявляет — TMap<FName, const TSharedPtr<SVerticalBox>> FunctionToWidget;
186   Перебор — for (const TPair<FName, FName>& FunctionToCategoryPair : FunctionToCategory)
188     Объявляет — const FName FunctionsCategoryName = FunctionToCategoryPair.Value;
190     Объявляет — IDetailCategoryBuilder& FunctionsCategory = InDetailBuilder.EditCategory(FunctionsCategoryName, FText::FromName(FunctionsCategoryName), ECategoryPriority::Uncommon);
193     Если (!FunctionsCategoryName.ToString().Contains(TEXT("|")))
195       Объявляет — const TSharedRef<FPropertySection> FunctionsSection = PropertyModule.FindOrCreateSection(ComponentClassName, FunctionsCategoryName, FText::FromName(FunctionsCategoryName));
196       Вызывает FunctionsSection->AddCategory(FunctionsCategoryName)
199     Объявляет — const TSharedPtr<SVerticalBox> FunctionsWidget = SNew(SVerticalBox);
201     Операция — FunctionsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ FunctionsWidget.ToSharedRef() ]
208     Вызывает FunctionToWidget.Add(FunctionToCategoryPair.Key, FunctionsWidget)
211   Перебор — for (const TPair<FName, const TSharedPtr<SVerticalBox>>& FunctionNameToWidget : FunctionToWidget)
213     Объявляет — const FText ButtonLabel = FText::FromString(FName::NameToDisplayString(FunctionNameToWidget.Key.ToString(), /** IsBool */false));
215     Объявляет — const TSharedPtr<SVerticalBox>& FunctionsWidget = FunctionNameToWidget.Value;
217     Операция — FunctionsWidget->AddSlot() .Padding(0.f, 3.f) .AutoHeight() [ SNew(SButton) .Text(ButtonLabel) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .IsEnabled(this, &FCEEditorClonerComponentDetailCustomization::IsFunctionButtonEnabled, FunctionNameToWidget.Key) .OnClicked(this, &FCEEditorClonerComponentDetailCustomization::OnFunctionButtonClicked, FunctionNameToWidget.Key) ]
233 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(TEXT("NiagaraComponent"));
234 Вызывает CategoryBuilder.SetSortOrder(10000)
235 Объявляет — TMap<FName, IDetailGroup*> NiagaraComponentGroups;
236 Перебор — for (FProperty* Property : TFieldRange<FProperty>(UNiagaraComponent::StaticClass(), EFieldIterationFlags::IncludeSuper))
238   Если (Property && Property->HasAnyPropertyFlags(CPF_Edit | CPF_EditConst))
240     Объявляет — TSharedRef<IPropertyHandle> NiagaraComponentPropertyHandle = InDetailBuilder.GetProperty(Property->GetFName(), Property->GetOwnerClass());
241     Если (NiagaraComponentPropertyHandle->IsValidHandle())
243       Объявляет — const FName CategoryName = NiagaraComponentPropertyHandle->GetDefaultCategoryName();
245       Объявляет — IDetailGroup* DetailGroup = nullptr;
246       Если (NiagaraComponentGroups.Contains(CategoryName))
248         Записывает в DetailGroup значение NiagaraComponentGroups.FindChecked(CategoryName)
250       Иначе
252         Записывает в DetailGroup значение &CategoryBuilder.AddGroup(CategoryName, NiagaraComponentPropertyHandle->GetDefaultCategoryText())
253         Вызывает NiagaraComponentGroups.Add(CategoryName, DetailGroup)
256       Вызывает DetailGroup->AddPropertyRow(NiagaraComponentPropertyHandle)
```

<a id="sym-862814"></a>

## FCEEditorClonerComponentDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 263 · function

```
void FCEEditorClonerComponentDetailCustomization::RemoveEmptySections()
```

AST · строки 263–272

```
265 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
266 Объявляет — const FName ComponentClassName = UCEClonerComponent::StaticClass()->GetFName();
269 Вызывает PropertyModule.RemoveSection(ComponentClassName, TEXT("Rendering"))
270 Вызывает PropertyModule.RemoveSection(ComponentClassName, TEXT("Effects"))
271 Вызывает PropertyModule.RemoveSection(ComponentClassName, TEXT("Streaming"))
```

<a id="sym-862815"></a>

## FCEEditorClonerComponentDetailCustomization::OnPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 274 · function

```
void FCEEditorClonerComponentDetailCustomization::OnPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyUtilities> InUtilitiesWeak)
```

AST · строки 274–283

```
276 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = InUtilitiesWeak.Pin())
278   Если (InEvent.ChangeType != EPropertyChangeType::Interactive)
280     Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-862816"></a>

## FCEEditorClonerComponentDetailCustomization::Init

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 285 · function

```
void FCEEditorClonerComponentDetailCustomization::Init()
```

AST · строки 285–290

```
288 Вызывает UCEClonerComponent::OnClonerLayoutLoaded().RemoveAll(this)
289 Вызывает UCEClonerComponent::OnClonerLayoutLoaded().AddSP(this, &FCEEditorClonerComponentDetailCustomization::OnClonerLayoutLoaded)
```

<a id="sym-862817"></a>

## FCEEditorClonerComponentDetailCustomization::OnChildPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 292 · function

```
void FCEEditorClonerComponentDetailCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyHandle> InParentHandleWeak)
```

AST · строки 292–321

```
294 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = InParentHandleWeak.Pin();
296 Если (!PropertyHandle)
298   Завершает вызов без значения
301 Если (InEvent.ChangeType == EPropertyChangeType::Interactive || !InEvent.MemberProperty)
303   Завершает вызов без значения
306 Если (!InEvent.MemberProperty->HasMetaData(TEXT("RefreshPropertyView")))
308   Завершает вызов без значения
311 Объявляет — const TSharedPtr<FCEEditorInputPreprocessor> InputPreprocessor = FCEEditorModule::GetInputPreprocessor();
313 Если (InputPreprocessor.IsValid())
316   Вызывает InputPreprocessor->RefocusLastWidget()
317   Вызывает InputPreprocessor->Unregister()
320 Вызывает PropertyHandle->RequestRebuildChildren()
```

<a id="sym-862818"></a>

## FCEEditorClonerComponentDetailCustomization::OnClonerLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 323 · function

```
void FCEEditorClonerComponentDetailCustomization::OnClonerLayoutLoaded(UCEClonerComponent * InCloner,UCEClonerLayoutBase * InLayout)
```

AST · строки 323–331

```
325 Объявляет — const TSharedPtr<IPropertyUtilities> PropertyUtilities = PropertyUtilitiesWeak.Pin();
327 Если (PropertyUtilities && InCloner && ClonerComponentsWeak.Contains(InCloner))
329   Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-862819"></a>

## FCEEditorClonerComponentDetailCustomization::IsFunctionButtonEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 333 · function

```
bool FCEEditorClonerComponentDetailCustomization::IsFunctionButtonEnabled(FName InFunctionName) const
```

AST · строки 333–341

```
335 Если (InFunctionName.IsEqual(TrackEditor))
337   Возвращает CanAddSequencerTracks()
340 Возвращает true
```

<a id="sym-862820"></a>

## FCEEditorClonerComponentDetailCustomization::OnFunctionButtonClicked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 343 · function

```
FReply FCEEditorClonerComponentDetailCustomization::OnFunctionButtonClicked(FName InFunctionName)
```

AST · строки 343–366

```
345 Если (InFunctionName.IsEqual(TrackEditor))
347   Вызывает OnAddSequencerTracks()
349 Иначе
349   Если (TMap<TWeakObjectPtr<UObject>, TWeakObjectPtr<UFunction>> const* ObjectFunctions = LayoutFunctionNames.Find(InFunctionName))
351     Перебор — for (const TPair<TWeakObjectPtr<UObject>, TWeakObjectPtr<UFunction>>& ObjectFunction : *ObjectFunctions)
353       Объявляет — UObject* Object = ObjectFunction.Key.Get();
354       Объявляет — UFunction* Function = ObjectFunction.Value.Get();
356       Если (!Object || !Function)
358         Переходит к следующей итерации — continue;
361       Вызывает Object->ProcessEvent(Function, nullptr)
365 Возвращает FReply::Handled()
```

<a id="sym-862821"></a>

## FCEEditorClonerComponentDetailCustomization::CanAddSequencerTracks

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 368 · function

```
bool FCEEditorClonerComponentDetailCustomization::CanAddSequencerTracks() const
```

AST · строки 368–388

```
371 Объявляет — constexpr uint32 ExpectedTrackCount = 2;
373 Перебор — for (const TWeakObjectPtr<UCEClonerComponent>& ClonerComponentWeak : ClonerComponentsWeak)
375   Если (UCEClonerComponent* ClonerComponent = ClonerComponentWeak.Get())
377     Объявляет — uint32 TrackCount = 0;
378     Вызывает FMovieSceneClonerTrackEditor::OnClonerTrackExists.Broadcast(ClonerComponent, TrackCount)
380     Если (TrackCount < ExpectedTrackCount)
382       Возвращает true
387 Возвращает false
```

<a id="sym-862822"></a>

## FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 390 · function

```
FReply FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks()
```

AST · строки 390–410

```
392 Объявляет — TSet<UCEClonerComponent*> ClonersWeak;
394 Вызывает Algo::TransformIf( ClonerComponentsWeak , ClonersWeak , [](const TWeakObjectPtr<UCEClonerComponent>& InClonerWeak) { return InClonerWeak.IsValid(); } , [](const TWeakObjectPtr<UCEClonerComponent>& InClonerWeak) { return InClonerWeak.Get(); } )
407 Вызывает FMovieSceneClonerTrackEditor::OnAddClonerTrack.Broadcast(ClonersWeak)
409 Возвращает FReply::Handled()
```

<a id="sym-862823"></a>

## FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks::__anone936e6530102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 398 · function

```
FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks::__anone936e6530102(const TWeakObjectPtr<UCEClonerComponent>& InClonerWeak)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — []
399 Возвращает InClonerWeak.IsValid()
```

<a id="sym-862824"></a>

## FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks::__anone936e6530202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.cpp, строка 402 · function

```
FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks::__anone936e6530202(const TWeakObjectPtr<UCEClonerComponent>& InClonerWeak)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — []
403 Возвращает InClonerWeak.Get()
```

<a id="sym-862825"></a>

## FCEEditorClonerComponentDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 23 · function

```
TSharedRef<IDetailCustomization> FCEEditorClonerComponentDetailCustomization::MakeInstance()
```

AST · строки 23–28

```
25 Объявляет — TSharedRef<FCEEditorClonerComponentDetailCustomization> Customization = MakeShared<FCEEditorClonerComponentDetailCustomization>();
26 Вызывает Customization->Init()
27 Возвращает Customization
```

<a id="sym-862826"></a>

## FCEEditorClonerComponentDetailCustomization::FCEEditorClonerComponentDetailCustomization

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 30 · function

```
FCEEditorClonerComponentDetailCustomization::FCEEditorClonerComponentDetailCustomization()
```

Передаёт управление RemoveEmptySections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RemoveEmptySections()
```

<a id="sym-862827"></a>

## FCEEditorClonerComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 36 · prototype

```
void FCEEditorClonerComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862813)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862828"></a>

## FCEEditorClonerComponentDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 41 · prototype

```
void FCEEditorClonerComponentDetailCustomization::RemoveEmptySections()
```

[Разбор связанной реализации](symbols-0863.md#sym-862814)

<a id="sym-862829"></a>

## FCEEditorClonerComponentDetailCustomization::OnChildPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 42 · prototype

```
void FCEEditorClonerComponentDetailCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyHandle> InParentHandleWeak)
```

[Разбор связанной реализации](symbols-0863.md#sym-862817)

<a id="sym-862830"></a>

## FCEEditorClonerComponentDetailCustomization::OnPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 43 · prototype

```
void FCEEditorClonerComponentDetailCustomization::OnPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyUtilities> InUtilitiesWeak)
```

[Разбор связанной реализации](symbols-0863.md#sym-862815)

<a id="sym-862831"></a>

## FCEEditorClonerComponentDetailCustomization::CanAddSequencerTracks

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 45 · prototype

```
bool FCEEditorClonerComponentDetailCustomization::CanAddSequencerTracks() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862821)

<a id="sym-862832"></a>

## FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 46 · prototype

```
FReply FCEEditorClonerComponentDetailCustomization::OnAddSequencerTracks()
```

[Разбор связанной реализации](symbols-0863.md#sym-862822)

<a id="sym-862833"></a>

## FCEEditorClonerComponentDetailCustomization::Init

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 49 · prototype

```
void FCEEditorClonerComponentDetailCustomization::Init()
```

[Разбор связанной реализации](symbols-0863.md#sym-862816)

Комментарий исходника

```
Bind delegates needed
```

<a id="sym-862834"></a>

## FCEEditorClonerComponentDetailCustomization::OnClonerLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 52 · prototype

```
void FCEEditorClonerComponentDetailCustomization::OnClonerLayoutLoaded(UCEClonerComponent * InCloner,UCEClonerLayoutBase * InLayout)
```

[Разбор связанной реализации](symbols-0863.md#sym-862818)

Комментарий исходника

```
Used to refresh details view when layout changes
```

<a id="sym-862835"></a>

## FCEEditorClonerComponentDetailCustomization::IsFunctionButtonEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 54 · prototype

```
bool FCEEditorClonerComponentDetailCustomization::IsFunctionButtonEnabled(FName InFunctionName) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862819)

<a id="sym-862836"></a>

## FCEEditorClonerComponentDetailCustomization::OnFunctionButtonClicked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerComponentDetailCustomization.h, строка 57 · prototype

```
FReply FCEEditorClonerComponentDetailCustomization::OnFunctionButtonClicked(FName InFunctionName)
```

[Разбор связанной реализации](symbols-0863.md#sym-862820)

Комментарий исходника

```
Execute ufunction with that name on selected objects
```

<a id="sym-862837"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 16 · function

```
FName FCEEditorClonerCustomActorPickerNodeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "FCEEditorClonerCustomActorPickerNodeBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("FCEEditorClonerCustomActorPickerNodeBuilder")
```

<a id="sym-862838"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::OnSelectActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 21 · function

```
void FCEEditorClonerCustomActorPickerNodeBuilder::OnSelectActor() const
```

AST · строки 21–38

```
23 Если (!GEditor)
25   Завершает вызов без значения
28 Объявляет — AActor* Actor = GetPropertyActor();
30 Если (IsValid(Actor))
32   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClickingOnElements", "Clicking on Elements"));
34   Объявляет — constexpr bool bNotifySelectionChanged = true;
35   Вызывает GEditor->SelectNone(!bNotifySelectionChanged, /** DeselectBSP */true)
36   Вызывает GEditor->SelectActor(Actor, /** IsSelected */true, bNotifySelectionChanged)
```

<a id="sym-862839"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::OnUseSelectedActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 40 · function

```
void FCEEditorClonerCustomActorPickerNodeBuilder::OnUseSelectedActor() const
```

AST · строки 40–49

```
42 Если (AActor* SelectedActor = GetSelectedActor())
44   Если (ActorFilterDelegate.Execute(SelectedActor))
46     Вызывает OnActorSelected(SelectedActor)
```

<a id="sym-862840"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 51 · function

```
AActor * FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyActor() const
```

AST · строки 51–65

```
53 Если (!PropertyHandle->IsValidHandle())
55   Возвращает nullptr
58 Объявляет — UObject* SelectedObject;
59 Если (PropertyHandle->GetValue(SelectedObject) != FPropertyAccess::Success)
61   Возвращает nullptr
64 Возвращает Cast<AActor>(SelectedObject)
```

<a id="sym-862841"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectedActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 67 · function

```
AActor * FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectedActor() const
```

AST · строки 67–75

```
69 Если (!GEditor || !GEditor->GetSelectedActors())
71   Возвращает nullptr
74 Возвращает GEditor->GetSelectedActors()->GetTop<AActor>()
```

<a id="sym-862842"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 77 · function

```
void FCEEditorClonerCustomActorPickerNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST с фрагментами · строки 77–184

```
79 Если (!PropertyHandle->IsValidHandle())
81   Завершает вызов без значения
84 Объявляет — bool bIsArrayProperty = false;
85 Если (TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle())
87   Если (ParentHandle->AsArray())
89     Записывает в bIsArrayProperty значение true
93 Объявляет — TSharedRef<SHorizontalBox> CustomValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .FillWidth(1.f) [ SAssignNew(ComboButton, SComboButton) .ContentPadding(2.0f) .HasDownArrow(true) .OnGetMenuContent_Raw(this, &FCEEditorClonerCustomActorPickerNodeBuilder::GetActorPickerWidget) .ButtonContent() [ SNew(STextBlock) .Text_Raw(this, &FCEEditorClonerCustomActorPickerNodeBuilder::GetPickerLabelText) ] ];
111 Операция — CustomValueWidget->AddSlot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .AutoWidth() [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP(this, &FCEEditorClonerCustomActorPickerNodeBuilder::OnUseSelectedActor) , TAttribute<FText>(this, &FCEEditorClonerCustomActorPickerNodeBuilder::GetUseSelectTooltipText) , /** IsEnabled */true , /** IsActor */true) ]
124 Операция — CustomValueWidget->AddSlot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .AutoWidth() [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &FCEEditorClonerCustomActorPickerNodeBuilder::OnSelectActor) , TAttribute<FText>(this, &FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectTooltipText) , /** IsEnabled */true , /** IsActor */true) ]
138 Объявляет — FOnGetAllowedClasses OnGetAllowedClassesDelegate;
140 Операция — CustomValueWidget->AddSlot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .AutoWidth() [ PropertyCustomizationHelpers::MakeInteractiveActorPicker( OnGetAllowedClassesDelegate , ActorFilterDelegate , FOnActorSelected::CreateSP(this, &FCEEditorClonerCustomActorPickerNodeBuilder::OnActorSelected) ) ]
152 Если (bIsArrayProperty)
154   Объявляет — TSharedRef<SWidget> DefaultValueWidget = PropertyHandle->CreatePropertyValueWidget();
157   Объявляет — const TSharedPtr<SWidget> SelectorWidget = FindWidgetType(DefaultValueWidget, TEXT("SPropertyEditorAsset"), /** reverse search */false);
158   Вызывает check(SelectorWidget)
159   Вызывает SelectorWidget->SetVisibility(EVisibility::Collapsed)
162   Объявляет — const TSharedPtr<SWidget> ArrayButtons = FindWidgetType(DefaultValueWidget, TEXT("SComboButton"), /** reverse search */true);
163   Вызывает check(ArrayButtons)
164   Вызывает ArrayButtons->SetVisibility(EVisibility::Visible)
166   Операция — CustomValueWidget->AddSlot() .HAlign(HAlign_Fill) .FillWidth(VAlign_Fill) .AutoWidth() [ DefaultValueWidget ]
175 Операция — InNodeRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
180 Операция — InNodeRow.ValueContent() [ CustomValueWidget ]
```

<a id="sym-862843"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 186 · function

```
void FCEEditorClonerCustomActorPickerNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-862844"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyHandle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 190 · function

```
TSharedPtr<IPropertyHandle> FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyHandle() const
```

AST · строки 190–193

```
192 Возвращает PropertyHandle
```

<a id="sym-862845"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetPickerLabelText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 195 · function

```
FText FCEEditorClonerCustomActorPickerNodeBuilder::GetPickerLabelText() const
```

AST · строки 195–205

```
197 Объявляет — const AActor* Actor = GetPropertyActor();
199 Если (IsValid(Actor))
201   Возвращает FText::FromString(Actor->GetActorNameOrLabel())
204 Возвращает FText::GetEmpty()
```

<a id="sym-862846"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectTooltipText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 207 · function

```
FText FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectTooltipText() const
```

AST · строки 207–217

```
209 Объявляет — const AActor* Actor = GetPropertyActor();
211 Если (IsValid(Actor))
213   Возвращает FText::Format(LOCTEXT("SelectActor", "Select '{0}' in the viewport"), FText::FromString(Actor->GetName()))
216 Возвращает FText::GetEmpty()
```

<a id="sym-862847"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetUseSelectTooltipText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 219 · function

```
FText FCEEditorClonerCustomActorPickerNodeBuilder::GetUseSelectTooltipText() const
```

AST · строки 219–229

```
221 Объявляет — const AActor* Actor = GetSelectedActor();
223 Если (IsValid(Actor))
225   Возвращает FText::Format(LOCTEXT("UseSelectedActor", "Use '{0}' from the viewport"), FText::FromString(Actor->GetName()))
228 Возвращает FText::GetEmpty()
```

<a id="sym-862848"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetActorPickerWidget

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 231 · function

```
TSharedRef<SWidget> FCEEditorClonerCustomActorPickerNodeBuilder::GetActorPickerWidget() const
```

AST · строки 231–242

```
233 Объявляет — FSimpleDelegate EmptyDelegate;
235 Возвращает PropertyCustomizationHelpers::MakeActorPickerWithMenu( GetPropertyActor() , /** AllowClear */true , ActorFilterDelegate , FOnActorSelected::CreateSP(this, &FCEEditorClonerCustomActorPickerNodeBuilder::OnActorSelected) , EmptyDelegate , EmptyDelegate)
```

<a id="sym-862849"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::OnActorSelected

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 244 · function

```
void FCEEditorClonerCustomActorPickerNodeBuilder::OnActorSelected(AActor * InSelection) const
```

AST · строки 244–255

```
246 Если (PropertyHandle->IsValidHandle())
248   Вызывает PropertyHandle->SetValue(InSelection)
251 Если (ComboButton)
253   Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-862850"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::FindWidgetType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.cpp, строка 257 · function

```
TSharedPtr<SWidget> FCEEditorClonerCustomActorPickerNodeBuilder::FindWidgetType(TSharedPtr<SWidget> InSearchWidget,FName InTypeName,bool bInReverseSearch)
```

AST · строки 257–296

```
259 Если (!InSearchWidget.IsValid())
261   Возвращает nullptr
264 Объявляет — const FName WidgetTypeName = InSearchWidget->GetType();
266 Если (WidgetTypeName == InTypeName)
268   Возвращает InSearchWidget
271 Если (FChildren* Children = InSearchWidget->GetAllChildren())
273   Если (bInReverseSearch)
275     Цикл — for (int32 Index = Children->Num() - 1; Index >= 0; Index--)
277       Если (TSharedPtr<SWidget> FoundWidget = FindWidgetType(Children->GetChildAt(Index), InTypeName, bInReverseSearch))
279         Возвращает FoundWidget
283   Иначе
285     Цикл — for (int32 Index = 0; Index < Children->Num(); Index++)
287       Если (TSharedPtr<SWidget> FoundWidget = FindWidgetType(Children->GetChildAt(Index), InTypeName, bInReverseSearch))
289         Возвращает FoundWidget
295 Возвращает nullptr
```

<a id="sym-862851"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.cpp, строка 14 · function

```
void FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 14–28

```
16 Объявляет — TSharedRef<IPropertyHandle> EffectorsPropertyHandle = InDetailBuilder.GetProperty(UCEClonerEffectorExtension::GetEffectorActorsWeakName(), UCEClonerEffectorExtension::StaticClass());
18 Если (!EffectorsPropertyHandle->IsValidHandle())
20   Завершает вызов без значения
23 Вызывает EffectorsPropertyHandle->MarkHiddenByCustomization()
25 Объявляет — IDetailCategoryBuilder& EffectorsCategoryBuilder = InDetailBuilder.EditCategory(EffectorsPropertyHandle->GetDefaultCategoryName(), EffectorsPropertyHandle->GetDefaultCategoryText());
27 Вызывает CustomizeEffectorsProperty(EffectorsPropertyHandle, EffectorsCategoryBuilder)
```

<a id="sym-862852"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeEffectorsProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.cpp, строка 30 · function

```
void FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeEffectorsProperty(TSharedRef<IPropertyHandle> InProperty,IDetailCategoryBuilder & InCategoryBuilder)
```

AST · строки 30–43

```
32 Объявляет — const TSharedRef<FDetailArrayBuilder> EffectorsArrayBuilder = MakeShared<FDetailArrayBuilder>(InProperty, /*GenerateHeader*/true, /*DisplayResetToDefault*/true, /*bDisplayElementNum*/true);
34 Объявляет — auto FilterActorDelegate = FOnShouldFilterActor::CreateStatic(&FCEEditorClonerEffectorExtensionDetailCustomization::OnFilterEffectorActor);
36 Вызывает EffectorsArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [FilterActorDelegate](TSharedRef<IPropertyHandle> InAttributeHandle, int32 InArrayIndex, IDetailChildrenBuilder& InChildrenBuilder) { InChildrenBuilder.AddCustomBuilder(MakeShared<FCEEditorClonerCustomActorPickerNodeBuilder>(InAttributeHandle, FilterActorDelegate)); }))
42 Вызывает InCategoryBuilder.AddCustomBuilder(EffectorsArrayBuilder)
```

<a id="sym-862853"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeEffectorsProperty::__anoncd74f32b0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.cpp, строка 38 · function

```
FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeEffectorsProperty::__anoncd74f32b0102(TSharedRef<IPropertyHandle> InAttributeHandle, int32 InArrayIndex, IDetailChildrenBuilder& InChildrenBuilder)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [FilterActorDelegate]
39 Вызывает InChildrenBuilder.AddCustomBuilder(MakeShared<FCEEditorClonerCustomActorPickerNodeBuilder>(InAttributeHandle, FilterActorDelegate))
```

<a id="sym-862854"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::OnFilterEffectorActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.cpp, строка 45 · function

```
bool FCEEditorClonerEffectorExtensionDetailCustomization::OnFilterEffectorActor(const AActor * InActor)
```

AST · строки 45–53

```
47 Если (!IsValid(InActor))
49   Возвращает false
52 Возвращает !!InActor->FindComponentByClass<UCEEffectorComponent>()
```

<a id="sym-862855"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FCEEditorClonerEffectorExtensionDetailCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCEEditorClonerEffectorExtensionDetailCustomization>()
```

<a id="sym-862856"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.h, строка 22 · prototype

```
void FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862851)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862857"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeEffectorsProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.h, строка 26 · prototype

```
void FCEEditorClonerEffectorExtensionDetailCustomization::CustomizeEffectorsProperty(TSharedRef<IPropertyHandle> InProperty,IDetailCategoryBuilder & InCategoryBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862852)

<a id="sym-862858"></a>

## FCEEditorClonerEffectorExtensionDetailCustomization::OnFilterEffectorActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerEffectorExtensionDetailCustomization.h, строка 27 · prototype

```
bool FCEEditorClonerEffectorExtensionDetailCustomization::OnFilterEffectorActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0863.md#sym-862854)

<a id="sym-862859"></a>

## FCEEditorClonerLifetimeExtensionDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerLifetimeExtensionDetailCustomization.cpp, строка 18 · function

```
void FCEEditorClonerLifetimeExtensionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 18–62

```
20 Объявляет — const TArray<TWeakObjectPtr<UCEClonerLifetimeExtension>> LifetimeExtensionsWeak = InDetailBuilder.GetObjectsOfTypeBeingCustomized<UCEClonerLifetimeExtension>();
22 Объявляет — FAddPropertyParams Params;
23 Вызывает Params.HideRootObjectNode(true)
24 Вызывает Params.CreateCategoryNodes(false)
26 Перебор — for (const TWeakObjectPtr<UCEClonerLifetimeExtension>& LifetimeExtensionWeak : LifetimeExtensionsWeak)
28   Объявляет — const UCEClonerLifetimeExtension* LifetimeExtension = LifetimeExtensionWeak.Get();
30   Если (!LifetimeExtension)
32     Переходит к следующей итерации — continue;
35   Объявляет — UNiagaraDataInterfaceCurve* CurveDI = LifetimeExtension->GetLifetimeScaleCurveDI();
37   Если (!CurveDI)
39     Переходит к следующей итерации — continue;
42   Объявляет — const FName CategoryName = LifetimeExtension->GetExtensionName();
43   Объявляет — IDetailCategoryBuilder& CurveCategoryBuilder = InDetailBuilder.EditCategory(FName(CategoryName.ToString() + TEXT("Curve")), FText::GetEmpty(), ECategoryPriority::Uncommon);
46   Перебор — for (FProperty* Property : TFieldRange<FProperty>(CurveDI->GetClass()))
48     Если (Property)
50       Вызывает Property->SetMetaData(TEXT("EditCondition"), TEXT("false"))
51       Вызывает Property->SetMetaData(TEXT("EditConditionHides"), TEXT("true"))
56   Если (IDetailPropertyRow* Row = CurveCategoryBuilder.AddExternalObjects({CurveDI}, EPropertyLocation::Common, Params))
58     Объявляет — const TAttribute<EVisibility> VisibilityAttr = TAttribute<EVisibility>::CreateSP(this, &FCEEditorClonerLifetimeExtensionDetailCustomization::GetCurveVisibility, LifetimeExtensionWeak);
59     Вызывает Row->Visibility(VisibilityAttr)
```

<a id="sym-862860"></a>

## FCEEditorClonerLifetimeExtensionDetailCustomization::GetCurveVisibility

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerLifetimeExtensionDetailCustomization.cpp, строка 64 · function

```
EVisibility FCEEditorClonerLifetimeExtensionDetailCustomization::GetCurveVisibility(TWeakObjectPtr<UCEClonerLifetimeExtension> InExtensionWeak) const
```

AST · строки 64–77

```
66 Объявляет — const UCEClonerLifetimeExtension* Extension = InExtensionWeak.Get();
68 Если (!Extension)
70   Возвращает EVisibility::Collapsed
73 Возвращает Extension->GetLifetimeEnabled() && Extension->GetLifetimeScaleEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-862861"></a>

## FCEEditorClonerLifetimeExtensionDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerLifetimeExtensionDetailCustomization.h, строка 19 · function

```
TSharedRef<IDetailCustomization> FCEEditorClonerLifetimeExtensionDetailCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FCEEditorClonerLifetimeExtensionDetailCustomization>()
```

<a id="sym-862862"></a>

## FCEEditorClonerLifetimeExtensionDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerLifetimeExtensionDetailCustomization.h, строка 25 · prototype

```
void FCEEditorClonerLifetimeExtensionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862859)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862863"></a>

## FCEEditorClonerLifetimeExtensionDetailCustomization::GetCurveVisibility

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerLifetimeExtensionDetailCustomization.h, строка 29 · prototype

```
EVisibility FCEEditorClonerLifetimeExtensionDetailCustomization::GetCurveVisibility(TWeakObjectPtr<UCEClonerLifetimeExtension> InExtensionWeak) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862860)

<a id="sym-862864"></a>

## FCEEditorClonerMeshLayoutDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerMeshLayoutDetailCustomization.cpp, строка 14 · function

```
void FCEEditorClonerMeshLayoutDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 14–33

```
16 Записывает в AssetPropertyHandle значение InDetailBuilder.GetProperty(UCEClonerMeshLayout::GetAssetName(), UCEClonerMeshLayout::StaticClass())
18 Объявляет — TSharedRef<IPropertyHandle> MeshPropertyHandle = InDetailBuilder.GetProperty(UCEClonerMeshLayout::GetSampleActorWeakName(), UCEClonerMeshLayout::StaticClass());
20 Если (!MeshPropertyHandle->IsValidHandle())
22   Завершает вызов без значения
25 Вызывает MeshPropertyHandle->MarkHiddenByCustomization()
27 Объявляет — IDetailCategoryBuilder& MeshCategoryBuilder = InDetailBuilder.EditCategory(MeshPropertyHandle->GetDefaultCategoryName(), MeshPropertyHandle->GetDefaultCategoryText());
29 Вызывает MeshCategoryBuilder.AddCustomBuilder(MakeShared<FCEEditorClonerCustomActorPickerNodeBuilder>( MeshPropertyHandle , FOnShouldFilterActor::CreateSP(this, &FCEEditorClonerMeshLayoutDetailCustomization::OnFilterMeshActor)) )
```

<a id="sym-862865"></a>

## FCEEditorClonerMeshLayoutDetailCustomization::OnFilterMeshActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerMeshLayoutDetailCustomization.cpp, строка 35 · function

```
bool FCEEditorClonerMeshLayoutDetailCustomization::OnFilterMeshActor(const AActor * InActor)
```

AST · строки 35–61

```
37 Если (!IsValid(InActor))
39   Возвращает false
42 Если (AssetPropertyHandle.IsValid() && AssetPropertyHandle->IsValidHandle())
44   Объявляет — uint8 Value = 0;
46   Если (AssetPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
48     Если (static_cast<ECEClonerMeshAsset>(Value) == ECEClonerMeshAsset::SkeletalMesh)
50       Возвращает !!InActor->FindComponentByClass<USkeletalMeshComponent>()
53     Если (static_cast<ECEClonerMeshAsset>(Value) == ECEClonerMeshAsset::StaticMesh)
55       Возвращает !!InActor->FindComponentByClass<UStaticMeshComponent>()
60 Возвращает true
```

<a id="sym-862866"></a>

## FCEEditorClonerMeshLayoutDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerMeshLayoutDetailCustomization.h, строка 15 · function

```
TSharedRef<IDetailCustomization> FCEEditorClonerMeshLayoutDetailCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FCEEditorClonerMeshLayoutDetailCustomization>()
```

<a id="sym-862867"></a>

## FCEEditorClonerMeshLayoutDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerMeshLayoutDetailCustomization.h, строка 21 · prototype

```
void FCEEditorClonerMeshLayoutDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862864)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862868"></a>

## FCEEditorClonerMeshLayoutDetailCustomization::OnFilterMeshActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerMeshLayoutDetailCustomization.h, строка 25 · prototype

```
bool FCEEditorClonerMeshLayoutDetailCustomization::OnFilterMeshActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0863.md#sym-862865)

<a id="sym-862869"></a>

## FCEEditorClonerSplineLayoutDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerSplineLayoutDetailCustomization.cpp, строка 11 · function

```
void FCEEditorClonerSplineLayoutDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 11–28

```
13 Объявляет — TSharedRef<IPropertyHandle> SplinePropertyHandle = InDetailBuilder.GetProperty(UCEClonerSplineLayout::GetSplineActorWeakName(), UCEClonerSplineLayout::StaticClass());
15 Если (!SplinePropertyHandle->IsValidHandle())
17   Завершает вызов без значения
20 Вызывает SplinePropertyHandle->MarkHiddenByCustomization()
22 Объявляет — IDetailCategoryBuilder& SplineCategoryBuilder = InDetailBuilder.EditCategory(SplinePropertyHandle->GetDefaultCategoryName(), SplinePropertyHandle->GetDefaultCategoryText());
24 Вызывает SplineCategoryBuilder.AddCustomBuilder(MakeShared<FCEEditorClonerCustomActorPickerNodeBuilder>( SplinePropertyHandle , FOnShouldFilterActor::CreateStatic(&FCEEditorClonerSplineLayoutDetailCustomization::OnFilterSplineActor)) )
```

<a id="sym-862870"></a>

## FCEEditorClonerSplineLayoutDetailCustomization::OnFilterSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerSplineLayoutDetailCustomization.cpp, строка 30 · function

```
bool FCEEditorClonerSplineLayoutDetailCustomization::OnFilterSplineActor(const AActor * InActor)
```

AST · строки 30–38

```
32 Если (!IsValid(InActor))
34   Возвращает false
37 Возвращает !!InActor->FindComponentByClass<USplineComponent>()
```

<a id="sym-862871"></a>

## FCEEditorClonerSplineLayoutDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerSplineLayoutDetailCustomization.h, строка 14 · function

```
TSharedRef<IDetailCustomization> FCEEditorClonerSplineLayoutDetailCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FCEEditorClonerSplineLayoutDetailCustomization>()
```

<a id="sym-862872"></a>

## FCEEditorClonerSplineLayoutDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerSplineLayoutDetailCustomization.h, строка 20 · prototype

```
void FCEEditorClonerSplineLayoutDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862869)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862873"></a>

## FCEEditorClonerSplineLayoutDetailCustomization::OnFilterSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Customizations/CEEditorClonerSplineLayoutDetailCustomization.h, строка 24 · prototype

```
bool FCEEditorClonerSplineLayoutDetailCustomization::OnFilterSplineActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0863.md#sym-862870)

<a id="sym-862874"></a>

## UE::ClonerEditor::Menu::FindOrAddClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 17 · function

```
FToolMenuSection * UE::ClonerEditor::Menu::FindOrAddClonerSection(UToolMenu * InMenu)
```

Границы Ctags · строки 17–31

```
19 Объявляет — static const FName ClonerSectionName("ContextClonerActions");
21 Объявляет — FToolMenuSection* ClonerSection = InMenu->FindSection(ClonerSectionName);
23 Если (!ClonerSection)
25   Записывает в ClonerSection значение &InMenu->AddSection(ClonerSectionName , LOCTEXT("ContexClonerActions", "Cloner Actions") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
30 Возвращает ClonerSection
```

<a id="sym-862875"></a>

## UE::ClonerEditor::Menu::FillEnableClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 33 · function

```
void UE::ClonerEditor::Menu::FillEnableClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

Границы Ctags · строки 33–68

```
35 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyDisabledCloner())
39   Завершает вызов без значения
42 Объявляет — FToolMenuSection& EnableClonerSection = InMenu->FindOrAddSection( TEXT("EnableCloner") , LOCTEXT("EnableCloner.Label", "Enable cloner") );
47 Объявляет — constexpr bool bEnable = true;
49 Вызывает EnableClonerSection.AddMenuEntry( TEXT("EnableClonerComponent") , LOCTEXT("EnableClonerComponent.Label", "Enable cloner") , LOCTEXT("EnableClonerComponent.Tooltip", "Enable selected cloners") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableClonerAction, InMenuData, bEnable) ) )
59 Вызывает EnableClonerSection.AddMenuEntry( TEXT("EnableClonerLevel") , LOCTEXT("EnableClonerLevel.Label", "Enable level cloner") , LOCTEXT("EnableClonerLevel.Tooltip", "Enable selected level cloners") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableLevelClonerAction, InMenuData, bEnable) ) )
```

<a id="sym-862876"></a>

## UE::ClonerEditor::Menu::FillDisableClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 70 · function

```
void UE::ClonerEditor::Menu::FillDisableClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

Границы Ctags · строки 70–105

```
72 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyEnabledCloner())
76   Завершает вызов без значения
79 Объявляет — FToolMenuSection& DisableClonerSection = InMenu->FindOrAddSection( TEXT("DisableCloner") , LOCTEXT("DisableCloner.Label", "Disable cloner") );
84 Объявляет — constexpr bool bEnable = false;
86 Вызывает DisableClonerSection.AddMenuEntry( TEXT("DisableClonerComponent") , LOCTEXT("DisableClonerComponent.Label", "Disable cloner") , LOCTEXT("DisableClonerComponent.Tooltip", "Disable selected cloners") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableClonerAction, InMenuData, bEnable) ) )
96 Вызывает DisableClonerSection.AddMenuEntry( TEXT("DisableClonerLevel") , LOCTEXT("DisableClonerLevel.Label", "Disable level cloner") , LOCTEXT("DisableClonerLevel.Tooltip", "Disable selected level cloners") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableLevelClonerAction, InMenuData, bEnable) ) )
```

<a id="sym-862877"></a>

## UE::ClonerEditor::Menu::FillCreateClonerEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 107 · function

```
void UE::ClonerEditor::Menu::FillCreateClonerEffectorSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

Границы Ctags с фрагментами · строки 107–139

```
109 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyEnabledCloner())
113   Завершает вызов без значения
116 Объявляет — FToolMenuSection* ClonerSection = FindOrAddClonerSection(InMenu);
118 Операция — check(ClonerSection) TSet<FName> EffectorTypes
121 Вызывает UCEEffectorLibrary::GetEffectorTypeNames(EffectorTypes)
123 Перебор — for (const FName& EffectorType : EffectorTypes)
125   Объявляет — const FName MenuName(TEXT("CreateClonerLinkedEffector") + EffectorType.ToString());
126   Объявляет — const FText MenuLabel = FText::Format(LOCTEXT("CreateClonerLinkedEffector.Label", "Create {0} effector"), FText::FromName(EffectorType));
127   Объявляет — const FText MenuTooltip = FText::Format(LOCTEXT("CreateClonerLinkedEffector.Tooltip", "Create a linked {0} effector for selected cloners"), FText::FromName(EffectorType));
129   Вызывает ClonerSection->AddMenuEntry( MenuName , MenuLabel , MenuTooltip , FSlateIconFinder::FindIconForClass(ACEEffectorActor::StaticClass()) , FUIAction( FExecuteAction::CreateLambda(&ExecuteCreateClonerEffectorAction, InMenuData, EffectorType) ) )
```

<a id="sym-862878"></a>

## UE::ClonerEditor::Menu::FillConvertClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 141 · function

```
void UE::ClonerEditor::Menu::FillConvertClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

Границы Ctags · строки 141–204

```
143 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyEnabledCloner())
147   Завершает вызов без значения
150 Объявляет — FToolMenuSection& ConvertClonerSection = InMenu->FindOrAddSection( TEXT("ConvertCloner") , LOCTEXT("ConvertCloner.Label", "Convert cloner") );
155 Вызывает ConvertClonerSection.AddMenuEntry( TEXT("ConvertClonerToStaticMesh") , LOCTEXT("ConvertClonerToStaticMesh.Label", "To Static Mesh") , LOCTEXT("ConvertClonerToStaticMesh.Tooltip", "Convert selected cloners to static mesh") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteConvertClonerAction, InMenuData, ECEClonerMeshConversion::StaticMesh) ) )
165 Вызывает ConvertClonerSection.AddMenuEntry( TEXT("ConvertClonerToStaticMeshes") , LOCTEXT("ConvertClonerToStaticMeshes.Label", "To Static Meshes") , LOCTEXT("ConvertClonerToStaticMeshes.Tooltip", "Convert selected cloners to static meshes") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteConvertClonerAction, InMenuData, ECEClonerMeshConversion::StaticMeshes) ) )
175 Вызывает ConvertClonerSection.AddMenuEntry( TEXT("ConvertClonerToDynamicMesh") , LOCTEXT("ConvertClonerToDynamicMesh.Label", "To Dynamic Mesh") , LOCTEXT("ConvertClonerToDynamicMesh.Tooltip", "Convert selected cloners to dynamic mesh") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteConvertClonerAction, InMenuData, ECEClonerMeshConversion::DynamicMesh) ) )
185 Вызывает ConvertClonerSection.AddMenuEntry( TEXT("ConvertClonerToDynamicMeshes") , LOCTEXT("ConvertClonerToDynamicMeshes.Label", "To Dynamic Meshes") , LOCTEXT("ConvertClonerToDynamicMeshes.Tooltip", "Convert selected cloners to dynamic meshes") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteConvertClonerAction, InMenuData, ECEClonerMeshConversion::DynamicMeshes) ) )
195 Вызывает ConvertClonerSection.AddMenuEntry( TEXT("ConvertClonerToInstancedStaticMesh") , LOCTEXT("ConvertClonerToInstancedStaticMesh.Label", "To Instanced Static Mesh") , LOCTEXT("ConvertClonerToInstancedStaticMesh.Tooltip", "Convert selected cloners to instanced static mesh") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteConvertClonerAction, InMenuData, ECEClonerMeshConversion::InstancedStaticMesh) ) )
```

<a id="sym-862879"></a>

## UE::ClonerEditor::Menu::FillCreateClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 206 · function

```
void UE::ClonerEditor::Menu::FillCreateClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

Границы Ctags с фрагментами · строки 206–238

```
208 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyActor())
212   Завершает вызов без значения
215 Объявляет — FToolMenuSection* ClonerSection = FindOrAddClonerSection(InMenu);
217 Операция — check(ClonerSection) TSet<FName> ClonerLayouts
220 Вызывает UCEClonerLibrary::GetClonerLayoutNames(ClonerLayouts)
222 Перебор — for (const FName& ClonerLayout : ClonerLayouts)
224   Объявляет — const FName MenuName(TEXT("CreateCloner") + ClonerLayout.ToString());
225   Объявляет — const FText MenuLabel = FText::Format(LOCTEXT("CreateCloner.Label", "Create {0} cloner"), FText::FromName(ClonerLayout));
226   Объявляет — const FText MenuTooltip = FText::Format(LOCTEXT("CreateCloner.Tooltip", "Create a {0} cloner with current selection attached"), FText::FromName(ClonerLayout));
228   Вызывает ClonerSection->AddMenuEntry( MenuName , MenuLabel , MenuTooltip , FSlateIconFinder::FindIconForClass(ACEClonerActor::StaticClass()) , FUIAction( FExecuteAction::CreateLambda(&ExecuteCreateClonerAction, InMenuData, ClonerLayout) ) )
```

<a id="sym-862880"></a>

## UE::ClonerEditor::Menu::ExecuteEnableClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 240 · function

```
void UE::ClonerEditor::Menu::ExecuteEnableClonerAction(const FCEEditorClonerMenuData & InMenuData,bool bInEnable)
```

Границы Ctags · строки 240–250

```
242 Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
244 Если (InMenuData.Context.IsEmpty() || !Subsystem)
246   Завершает вызов без значения
249 Вызывает Subsystem->SetClonersEnabled(InMenuData.Context.GetCloners(), bInEnable, InMenuData.Options.ShouldTransact())
```

<a id="sym-862881"></a>

## UE::ClonerEditor::Menu::ExecuteEnableLevelClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 252 · function

```
void UE::ClonerEditor::Menu::ExecuteEnableLevelClonerAction(const FCEEditorClonerMenuData & InMenuData,bool bInEnable)
```

Границы Ctags · строки 252–263

```
254 Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
255 Объявляет — const UWorld* World = InMenuData.Context.GetWorld();
257 Если (!IsValid(World) || !Subsystem)
259   Завершает вызов без значения
262 Вызывает Subsystem->SetLevelClonersEnabled(World, bInEnable, InMenuData.Options.ShouldTransact())
```

<a id="sym-862882"></a>

## UE::ClonerEditor::Menu::ExecuteCreateClonerEffectorAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 265 · function

```
void UE::ClonerEditor::Menu::ExecuteCreateClonerEffectorAction(const FCEEditorClonerMenuData & InMenuData,FName InEffectorType)
```

Границы Ctags · строки 265–289

```
267 Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
269 Если (!Subsystem)
271   Завершает вызов без значения
274 Объявляет — UCEClonerSubsystem::ECEClonerActionFlags Flags = UCEClonerSubsystem::ECEClonerActionFlags::ShouldSelect;
276 Если (InMenuData.Options.ShouldTransact())
278   Вызывает EnumAddFlags(Flags, UCEClonerSubsystem::ECEClonerActionFlags::ShouldTransact)
281 Вызывает Subsystem->CreateLinkedEffectors( InMenuData.Context.GetCloners().Array(), Flags, [InEffectorType](UCEEffectorComponent* InEffector) { InEffector->SetTypeName(InEffectorType); } )
```

<a id="sym-862883"></a>

## UE::ClonerEditor::Menu::ExecuteCreateClonerEffectorAction::__anona0cba1c50102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 285 · function

```
UE::ClonerEditor::Menu::ExecuteCreateClonerEffectorAction::__anona0cba1c50102(UCEEffectorComponent* InEffector)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [InEffectorType]
286 Вызывает InEffector->SetTypeName(InEffectorType)
```

<a id="sym-862884"></a>

## UE::ClonerEditor::Menu::ExecuteConvertClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 291 · function

```
void UE::ClonerEditor::Menu::ExecuteConvertClonerAction(const FCEEditorClonerMenuData & InMenuData,ECEClonerMeshConversion InToMeshType)
```

Границы Ctags · строки 291–301

```
293 Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
295 Если (InMenuData.Context.IsEmpty() || !Subsystem)
297   Завершает вызов без значения
300 Вызывает Subsystem->ConvertCloners(InMenuData.Context.GetEnabledCloners(), InToMeshType)
```

<a id="sym-862885"></a>

## UE::ClonerEditor::Menu::ExecuteCreateClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.cpp, строка 303 · function

```
void UE::ClonerEditor::Menu::ExecuteCreateClonerAction(const FCEEditorClonerMenuData & InMenuData,FName InClonerLayout)
```

Границы Ctags · строки 303–323

```
305 Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
307 Если (InMenuData.Context.IsEmpty() || !Subsystem)
309   Завершает вызов без значения
312 Объявляет — UCEClonerSubsystem::ECEClonerActionFlags Flags = UCEClonerSubsystem::ECEClonerActionFlags::ShouldSelect;
314 Если (InMenuData.Options.ShouldTransact())
316   Вызывает EnumAddFlags(Flags, UCEClonerSubsystem::ECEClonerActionFlags::ShouldTransact)
319 Если (UCEClonerComponent* Cloner = Subsystem->CreateClonerWithActors(InMenuData.Context.GetWorld(), InMenuData.Context.GetActors(), Flags))
321   Вызывает Cloner->SetLayoutName(InClonerLayout)
```

<a id="sym-862886"></a>

## UE::ClonerEditor::Menu::FCEEditorClonerMenuData::FCEEditorClonerMenuData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 16 · function

```
UE::ClonerEditor::Menu::FCEEditorClonerMenuData::FCEEditorClonerMenuData(const FCEEditorClonerMenuContext & InContext,const FCEEditorClonerMenuOptions & InOptions)
```

AST · строки 16–19

```
17 Инициализирует — : Context(InContext) , Options(InOptions)
19 Пустое тело функции.
```

<a id="sym-862887"></a>

## UE::ClonerEditor::Menu::FindOrAddClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 27 · prototype

```
FToolMenuSection * UE::ClonerEditor::Menu::FindOrAddClonerSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0863.md#sym-862874)

<a id="sym-862888"></a>

## UE::ClonerEditor::Menu::FillEnableClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 29 · prototype

```
void UE::ClonerEditor::Menu::FillEnableClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862875)

<a id="sym-862889"></a>

## UE::ClonerEditor::Menu::FillDisableClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 31 · prototype

```
void UE::ClonerEditor::Menu::FillDisableClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862876)

<a id="sym-862890"></a>

## UE::ClonerEditor::Menu::FillCreateClonerEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 33 · prototype

```
void UE::ClonerEditor::Menu::FillCreateClonerEffectorSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862877)

<a id="sym-862891"></a>

## UE::ClonerEditor::Menu::FillConvertClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 35 · prototype

```
void UE::ClonerEditor::Menu::FillConvertClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862878)

<a id="sym-862892"></a>

## UE::ClonerEditor::Menu::FillCreateClonerSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 37 · prototype

```
void UE::ClonerEditor::Menu::FillCreateClonerSection(UToolMenu * InMenu,const FCEEditorClonerMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862879)

<a id="sym-862893"></a>

## UE::ClonerEditor::Menu::ExecuteEnableClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 41 · prototype

```
void UE::ClonerEditor::Menu::ExecuteEnableClonerAction(const FCEEditorClonerMenuData & InMenuData,bool bInEnable)
```

[Разбор связанной реализации](symbols-0863.md#sym-862880)

<a id="sym-862894"></a>

## UE::ClonerEditor::Menu::ExecuteEnableLevelClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 43 · prototype

```
void UE::ClonerEditor::Menu::ExecuteEnableLevelClonerAction(const FCEEditorClonerMenuData & InMenuData,bool bInEnable)
```

[Разбор связанной реализации](symbols-0863.md#sym-862881)

<a id="sym-862895"></a>

## UE::ClonerEditor::Menu::ExecuteCreateClonerEffectorAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 45 · prototype

```
void UE::ClonerEditor::Menu::ExecuteCreateClonerEffectorAction(const FCEEditorClonerMenuData & InMenuData,FName InEffectorType)
```

[Разбор связанной реализации](symbols-0863.md#sym-862882)

<a id="sym-862896"></a>

## UE::ClonerEditor::Menu::ExecuteConvertClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 47 · prototype

```
void UE::ClonerEditor::Menu::ExecuteConvertClonerAction(const FCEEditorClonerMenuData & InMenuData,ECEClonerMeshConversion InToMeshType)
```

[Разбор связанной реализации](symbols-0863.md#sym-862884)

<a id="sym-862897"></a>

## UE::ClonerEditor::Menu::ExecuteCreateClonerAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenu.h, строка 49 · prototype

```
void UE::ClonerEditor::Menu::ExecuteCreateClonerAction(const FCEEditorClonerMenuData & InMenuData,FName InClonerLayout)
```

[Разбор связанной реализации](symbols-0863.md#sym-862885)

<a id="sym-862898"></a>

## FCEEditorClonerMenuContext::FCEEditorClonerMenuContext

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 8 · function

```
FCEEditorClonerMenuContext::FCEEditorClonerMenuContext(const TSet<UObject * > & InObjects)
```

AST · строки 8–38

```
10 Перебор — for (UObject* Object : InObjects)
12   Если (!IsValid(Object))
14     Переходит к следующей итерации — continue;
17   Если (AActor* Actor = Cast<AActor>(Object))
19     Вызывает ContextActorsKey.Add(Actor)
21     Объявляет — TArray<UCEClonerComponent*> ClonerComponents;
22     Вызывает Actor->GetComponents(ClonerComponents, /** IncludeChildren */false)
24     Перебор — for (UCEClonerComponent* Component : ClonerComponents)
26       Если (IsValid(Component))
28         Вызывает ContextComponentsKey.Add(Component)
32   Иначе
32     Если (UCEClonerComponent* Component = Cast<UCEClonerComponent>(Object))
34       Вызывает ContextComponentsKey.Add(Component)
35       Вызывает ContextActorsKey.Add(Component->GetOwner())
```

<a id="sym-862899"></a>

## FCEEditorClonerMenuContext::GetActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 40 · function

```
TSet<AActor * > FCEEditorClonerMenuContext::GetActors() const
```

AST · строки 40–59

```
42 Объявляет — TSet<AActor*> Actors;
43 Вызывает Actors.Reserve(ContextActorsKey.Num())
45 Вызывает Algo::TransformIf( ContextActorsKey , Actors , [](const TObjectKey<AActor>& InActorKey) { return IsValid(InActorKey.ResolveObjectPtr()); } , [](const TObjectKey<AActor>& InActorKey) { return InActorKey.ResolveObjectPtr(); } )
58 Возвращает Actors
```

<a id="sym-862900"></a>

## FCEEditorClonerMenuContext::GetActors::__anon0c107b0a0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 49 · function

```
FCEEditorClonerMenuContext::GetActors::__anon0c107b0a0102(const TObjectKey<AActor>& InActorKey)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает IsValid(InActorKey.ResolveObjectPtr())
```

<a id="sym-862901"></a>

## FCEEditorClonerMenuContext::GetActors::__anon0c107b0a0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 53 · function

```
FCEEditorClonerMenuContext::GetActors::__anon0c107b0a0202(const TObjectKey<AActor>& InActorKey)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает InActorKey.ResolveObjectPtr()
```

<a id="sym-862902"></a>

## FCEEditorClonerMenuContext::GetCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 61 · function

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetCloners() const
```

AST · строки 61–80

```
63 Объявляет — TSet<UCEClonerComponent*> Components;
64 Вызывает Components.Reserve(ContextComponentsKey.Num())
66 Вызывает Algo::TransformIf( ContextComponentsKey , Components , [](const TObjectKey<UCEClonerComponent>& InComponentKey) { return IsValid(InComponentKey.ResolveObjectPtr()); } , [](const TObjectKey<UCEClonerComponent>& InComponentKey) { return InComponentKey.ResolveObjectPtr(); } )
79 Возвращает Components
```

<a id="sym-862903"></a>

## FCEEditorClonerMenuContext::GetCloners::__anon0c107b0a0302

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 70 · function

```
FCEEditorClonerMenuContext::GetCloners::__anon0c107b0a0302(const TObjectKey<UCEClonerComponent>& InComponentKey)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Возвращает IsValid(InComponentKey.ResolveObjectPtr())
```

<a id="sym-862904"></a>

## FCEEditorClonerMenuContext::GetCloners::__anon0c107b0a0402

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 74 · function

```
FCEEditorClonerMenuContext::GetCloners::__anon0c107b0a0402(const TObjectKey<UCEClonerComponent>& InComponentKey)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает InComponentKey.ResolveObjectPtr()
```

<a id="sym-862905"></a>

## FCEEditorClonerMenuContext::GetDisabledCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 82 · function

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetDisabledCloners() const
```

Возвращает результат GetStateCloners с аргументами /** IsEnabled */false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GetStateCloners(/** IsEnabled */false)
```

<a id="sym-862906"></a>

## FCEEditorClonerMenuContext::GetEnabledCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 87 · function

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetEnabledCloners() const
```

Возвращает результат GetStateCloners с аргументами /** IsEnabled */true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetStateCloners(/** IsEnabled */true)
```

<a id="sym-862907"></a>

## FCEEditorClonerMenuContext::GetWorld

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 92 · function

```
UWorld * FCEEditorClonerMenuContext::GetWorld() const
```

AST · строки 92–111

```
94 Перебор — for (const TObjectKey<AActor>& ActorKey : ContextActorsKey)
96   Если (const AActor* Actor = ActorKey.ResolveObjectPtr())
98     Возвращает Actor->GetWorld()
102 Перебор — for (const TObjectKey<UCEClonerComponent>& ComponentKey : ContextComponentsKey)
104   Если (const UCEClonerComponent* Component = ComponentKey.ResolveObjectPtr())
106     Возвращает Component->GetWorld()
110 Возвращает nullptr
```

<a id="sym-862908"></a>

## FCEEditorClonerMenuContext::IsEmpty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 113 · function

```
bool FCEEditorClonerMenuContext::IsEmpty() const
```

AST · строки 113–116

```
115 Возвращает ContextComponentsKey.IsEmpty() && ContextActorsKey.IsEmpty()
```

<a id="sym-862909"></a>

## FCEEditorClonerMenuContext::ContainsAnyActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 118 · function

```
bool FCEEditorClonerMenuContext::ContainsAnyActor() const
```

AST · строки 118–121

```
120 Возвращает !ContextActorsKey.IsEmpty()
```

<a id="sym-862910"></a>

## FCEEditorClonerMenuContext::ContainsAnyCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 123 · function

```
bool FCEEditorClonerMenuContext::ContainsAnyCloner() const
```

AST · строки 123–126

```
125 Возвращает !ContextComponentsKey.IsEmpty()
```

<a id="sym-862911"></a>

## FCEEditorClonerMenuContext::ContainsAnyDisabledCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 128 · function

```
bool FCEEditorClonerMenuContext::ContainsAnyDisabledCloner() const
```

Возвращает результат ContainsClonerState с аргументами /** IsEnabled */false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ContainsClonerState(/** IsEnabled */false)
```

<a id="sym-862912"></a>

## FCEEditorClonerMenuContext::ContainsAnyEnabledCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 133 · function

```
bool FCEEditorClonerMenuContext::ContainsAnyEnabledCloner() const
```

Возвращает результат ContainsClonerState с аргументами /** IsEnabled */true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает ContainsClonerState(/** IsEnabled */true)
```

<a id="sym-862913"></a>

## FCEEditorClonerMenuContext::ContainsClonerState

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 138 · function

```
bool FCEEditorClonerMenuContext::ContainsClonerState(bool bInState) const
```

AST · строки 138–152

```
140 Перебор — for (const TObjectKey<UCEClonerComponent>& ComponentKey : ContextComponentsKey)
142   Если (const UCEClonerComponent* Component = ComponentKey.ResolveObjectPtr())
144     Если (Component->GetEnabled() == bInState)
146       Возвращает true
151 Возвращает false
```

<a id="sym-862914"></a>

## FCEEditorClonerMenuContext::GetStateCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuContext.cpp, строка 154 · function

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetStateCloners(bool bInState) const
```

AST · строки 154–171

```
156 Объявляет — TSet<UCEClonerComponent*> Cloners;
157 Вызывает Cloners.Reserve(ContextComponentsKey.Num())
159 Перебор — for (const TObjectKey<UCEClonerComponent>& ComponentKey : ContextComponentsKey)
161   Если (UCEClonerComponent* Component = ComponentKey.ResolveObjectPtr())
163     Если (Component->GetEnabled() == bInState)
165       Вызывает Cloners.Add(Component)
170 Возвращает Cloners
```

<a id="sym-862915"></a>

## FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuOptions.cpp, строка 7 · function

```
FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions(const TSet<ECEEditorClonerMenuType> & InMenus)
```

AST · строки 7–13

```
9 Перебор — for (const ECEEditorClonerMenuType& Menu : InMenus)
11   Обновляет MenuTypes операцией |= с static_cast<uint8>(Menu)
```

<a id="sym-862916"></a>

## FCEEditorClonerMenuOptions::CreateSubMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuOptions.cpp, строка 15 · function

```
FCEEditorClonerMenuOptions & FCEEditorClonerMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

Границы Ctags · строки 15–19

```
17 Записывает в bCreateSubMenu значение bInCreateSubMenu
18 Возвращает *this
```

<a id="sym-862917"></a>

## FCEEditorClonerMenuOptions::UseTransact

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuOptions.cpp, строка 21 · function

```
FCEEditorClonerMenuOptions & FCEEditorClonerMenuOptions::UseTransact(bool bInUseTransact)
```

Границы Ctags · строки 21–25

```
23 Записывает в bUseTransact значение bInUseTransact
24 Возвращает *this
```

<a id="sym-862918"></a>

## FCEEditorClonerMenuOptions::IsMenuType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Menus/CEEditorClonerMenuOptions.cpp, строка 27 · function

```
bool FCEEditorClonerMenuOptions::IsMenuType(ECEEditorClonerMenuType InMenuType) const
```

AST · строки 27–30

```
29 Возвращает EnumHasAnyFlags(static_cast<ECEEditorClonerMenuType>(MenuTypes), InMenuType)
```

<a id="sym-862919"></a>

## FMovieSceneClonerTrackEditor::~FMovieSceneClonerTrackEditor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.cpp, строка 16 · function

```
FMovieSceneClonerTrackEditor::~FMovieSceneClonerTrackEditor()
```

AST · строки 16–20

```
18 Вызывает OnAddClonerTrack.RemoveAll(this)
19 Вызывает OnClonerTrackExists.RemoveAll(this)
```

<a id="sym-862920"></a>

## FMovieSceneClonerTrackEditor::GetDisplayName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.cpp, строка 22 · function

```
FText FMovieSceneClonerTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ClonerTrackEditor_DisplayName", "Cloner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("ClonerTrackEditor_DisplayName", "Cloner")
```

<a id="sym-862921"></a>

## FMovieSceneClonerTrackEditor::SupportsType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.cpp, строка 27 · function

```
bool FMovieSceneClonerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> InTrackClass) const
```

AST · строки 27–31

```
29 Возвращает InTrackClass == UMovieSceneNiagaraCacheTrack::StaticClass() || InTrackClass == UMovieSceneNiagaraSystemTrack::StaticClass()
```

<a id="sym-862922"></a>

## FMovieSceneClonerTrackEditor::BindDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.cpp, строка 33 · function

```
void FMovieSceneClonerTrackEditor::BindDelegates()
```

AST · строки 33–37

```
35 Вызывает OnAddClonerTrack.AddSP(this, &FMovieSceneClonerTrackEditor::ExecuteAddTrack)
36 Вызывает OnClonerTrackExists.AddSP(this, &FMovieSceneClonerTrackEditor::ExecuteTrackExists)
```

<a id="sym-862923"></a>

## FMovieSceneClonerTrackEditor::ExecuteAddTrack

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.cpp, строка 39 · function

```
void FMovieSceneClonerTrackEditor::ExecuteAddTrack(const TSet<UCEClonerComponent * > & InCloners)
```

AST · строки 39–119

```
41 Если (InCloners.IsEmpty())
43   Завершает вызов без значения
46 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
47 Если (!FocusedMovieScene || FocusedMovieScene->IsReadOnly())
49   Завершает вызов без значения
52 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
53 Если (!SequencerPtr)
55   Завершает вызов без значения
58 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddClonerTracks", "Add Cloner Tracks"));
60 Вызывает FocusedMovieScene->Modify()
62 Перебор — for (UCEClonerComponent* Cloner : InCloners)
64   Если (!IsValid(Cloner))
66     Переходит к следующей итерации — continue;
69   Объявляет — const FGuid ComponentBinding = SequencerPtr->GetHandleToObject(Cloner);
70   Если (!ComponentBinding.IsValid() || FocusedMovieScene->FindSpawnable(ComponentBinding))
73     Завершает вызов без значения
77   Объявляет — const UMovieSceneTrack* LifeCycleTrack = FocusedMovieScene->FindTrack(UMovieSceneNiagaraSystemTrack::StaticClass(), ComponentBinding);
79   Если (!LifeCycleTrack)
81     Если (UMovieSceneNiagaraSystemTrack* NiagaraSystemTrack = FocusedMovieScene->AddTrack<UMovieSceneNiagaraSystemTrack>(ComponentBinding))
83       Вызывает NiagaraSystemTrack->SetDisplayName(LOCTEXT("ClonerLifeCycleTrackName", "Cloner Life Cycle"))
85       Объявляет — UMovieSceneNiagaraSystemSpawnSection* NiagaraSpawnSection = CastChecked<UMovieSceneNiagaraSystemSpawnSection>(NiagaraSystemTrack->CreateNewSection());
86       Вызывает NiagaraSpawnSection->SetAgeUpdateMode(ENiagaraAgeUpdateMode::DesiredAge)
88       Вызывает NiagaraSpawnSection->SetRange(TRange<FFrameNumber>( FocusedMovieScene->GetPlaybackRange().GetLowerBound(), FocusedMovieScene->GetPlaybackRange().GetUpperBound() ))
93       Вызывает NiagaraSystemTrack->AddSection(*NiagaraSpawnSection)
98   Объявляет — const UMovieSceneTrack* CacheTrack = FocusedMovieScene->FindTrack(UMovieSceneNiagaraCacheTrack::StaticClass(), ComponentBinding);
100   Если (!CacheTrack)
102     Если (UMovieSceneNiagaraCacheTrack* NiagaraCacheTrack = FocusedMovieScene->AddTrack<UMovieSceneNiagaraCacheTrack>(ComponentBinding))
104       Вызывает NiagaraCacheTrack->SetDisplayName(LOCTEXT("ClonerSimCacheTrackName", "Cloner Sim Cache"))
106       Объявляет — UMovieSceneNiagaraCacheSection* NiagaraCacheSection = CastChecked<UMovieSceneNiagaraCacheSection>(NiagaraCacheTrack->CreateNewSection());
108       Вызывает NiagaraCacheSection->SetRange(TRange<FFrameNumber>( FocusedMovieScene->GetPlaybackRange().GetLowerBound(), FocusedMovieScene->GetPlaybackRange().GetUpperBound() ))
113       Вызывает NiagaraCacheTrack->AddSection(*NiagaraCacheSection)
118 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-862924"></a>

## FMovieSceneClonerTrackEditor::ExecuteTrackExists

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.cpp, строка 121 · function

```
void FMovieSceneClonerTrackEditor::ExecuteTrackExists(UCEClonerComponent * InCloner,uint32 & OutCount) const
```

AST · строки 121–150

```
123 Объявляет — const UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
124 Если (!FocusedMovieScene)
126   Завершает вызов без значения
129 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
130 Если (!SequencerPtr)
132   Завершает вызов без значения
135 Объявляет — const FGuid ComponentBinding = SequencerPtr->GetHandleToObject(InCloner, /** CreateIfMissing */false);
136 Если (!ComponentBinding.IsValid())
138   Завершает вызов без значения
141 Если (UMovieSceneTrack* NiagaraSystemTrack = FocusedMovieScene->FindTrack(UMovieSceneNiagaraSystemTrack::StaticClass(), ComponentBinding))
143   Операция — OutCount++
146 Если (UMovieSceneTrack* NiagaraCacheTrack = FocusedMovieScene->FindTrack(UMovieSceneNiagaraCacheTrack::StaticClass(), ComponentBinding))
148   Операция — OutCount++
```

<a id="sym-862925"></a>

## FMovieSceneClonerTrackEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 14 · prototype

```
FMovieSceneClonerTrackEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddClonerTrack,const TSet<UCEClonerComponent * > &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddClonerTrack,const TSet<UCEClonerComponent * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-862926"></a>

## FMovieSceneClonerTrackEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 17 · prototype

```
FMovieSceneClonerTrackEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnClonerTrackExists,UCEClonerComponent *,uint32 &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClonerTrackExists,UCEClonerComponent *,uint32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-862927"></a>

## FMovieSceneClonerTrackEditor::FMovieSceneClonerTrackEditor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 20 · function

```
FMovieSceneClonerTrackEditor::FMovieSceneClonerTrackEditor(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 20–22

```
21 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
22 Пустое тело функции.
```

<a id="sym-862928"></a>

## FMovieSceneClonerTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 26 · function

```
TSharedRef<ISequencerTrackEditor> FMovieSceneClonerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 26–31

```
28 Объявляет — TSharedRef<FMovieSceneClonerTrackEditor> TrackEditor = MakeShared<FMovieSceneClonerTrackEditor>(InSequencer);
29 Вызывает TrackEditor->BindDelegates()
30 Возвращает TrackEditor
```

<a id="sym-862929"></a>

## FMovieSceneClonerTrackEditor::GetDisplayName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 35 · prototype

```
FText FMovieSceneClonerTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862920)

Комментарий исходника

```
~ Begin FMovieSceneTrackEditor
```

<a id="sym-862930"></a>

## FMovieSceneClonerTrackEditor::SupportsType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 36 · prototype

```
bool FMovieSceneClonerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862921)

<a id="sym-862931"></a>

## FMovieSceneClonerTrackEditor::BindDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 39 · prototype

```
void FMovieSceneClonerTrackEditor::BindDelegates()
```

[Разбор связанной реализации](symbols-0863.md#sym-862922)

<a id="sym-862932"></a>

## FMovieSceneClonerTrackEditor::ExecuteAddTrack

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 40 · prototype

```
void FMovieSceneClonerTrackEditor::ExecuteAddTrack(const TSet<UCEClonerComponent * > & InCloners)
```

[Разбор связанной реализации](symbols-0863.md#sym-862923)

<a id="sym-862933"></a>

## FMovieSceneClonerTrackEditor::ExecuteTrackExists

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Cloner/Sequencer/MovieSceneClonerTrackEditor.h, строка 41 · prototype

```
void FMovieSceneClonerTrackEditor::ExecuteTrackExists(UCEClonerComponent * InCloner,uint32 & OutCount) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862924)

<a id="sym-862934"></a>

## UCEEffectorActorFactory::UCEEffectorActorFactory

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/CEEffectorActorFactory.cpp, строка 9 · function

```
UCEEffectorActorFactory::UCEEffectorActorFactory()
```

AST · строки 9–12

```
11 Записывает в NewActorClass значение ACEEffectorActor::StaticClass()
```

<a id="sym-862935"></a>

## UCEEffectorActorFactory::SetEffectorTypeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/CEEffectorActorFactory.cpp, строка 14 · function

```
void UCEEffectorActorFactory::SetEffectorTypeName(FName InEffectorTypeName)
```

Выполняет присваивание EffectorTypeName из InEffectorTypeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в EffectorTypeName значение InEffectorTypeName
```

<a id="sym-862936"></a>

## UCEEffectorActorFactory::PostSpawnActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/CEEffectorActorFactory.cpp, строка 19 · function

```
void UCEEffectorActorFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

AST · строки 19–33

```
21 Вызывает Super::PostSpawnActor(InAsset, InNewActor)
23 Если (!EffectorTypeName.IsNone())
25   Если (const ACEEffectorActor* EffectorActor = Cast<ACEEffectorActor>(InNewActor))
27     Если (UCEEffectorComponent* EffectorComponent = EffectorActor->GetEffectorComponent())
29       Вызывает EffectorComponent->SetTypeName(EffectorTypeName)
```

<a id="sym-862937"></a>

## UCEEffectorActorFactory::PostPlaceAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/CEEffectorActorFactory.cpp, строка 35 · function

```
void UCEEffectorActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 35–47

```
37 Вызывает Super::PostPlaceAsset(InHandle, InPlacementInfo, InPlacementOptions)
39 Если (!InPlacementOptions.bIsCreatingPreviewElements && FEngineAnalytics::IsAvailable())
41   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
42   Вызывает Attributes.Reserve(2)
43   Вызывает Attributes.Emplace(TEXT("ToolClass"), GetNameSafe(GetClass()))
44   Вызывает Attributes.Emplace(TEXT("ActorClass"), GetNameSafe(NewActorClass))
45   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.PlaceActor"), Attributes)
```

<a id="sym-862938"></a>

## FCEEditorEffectorActorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorActorDetailCustomization.cpp, строка 9 · function

```
void FCEEditorEffectorActorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-862939"></a>

## FCEEditorEffectorActorDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorActorDetailCustomization.cpp, строка 14 · function

```
void FCEEditorEffectorActorDetailCustomization::RemoveEmptySections()
```

AST · строки 14–24

```
16 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Объявляет — const FName ComponentClassName = ACEEffectorActor::StaticClass()->GetFName();
20 Объявляет — TSharedRef<FPropertySection> StreamingSection = PropertyModule.FindOrCreateSection(ComponentClassName, "Streaming", FText::GetEmpty());
21 Вызывает StreamingSection->RemoveCategory("WorldPartition")
22 Вызывает StreamingSection->RemoveCategory("DataLayers")
23 Вызывает StreamingSection->RemoveCategory("HLOD")
```

<a id="sym-862940"></a>

## FCEEditorEffectorActorDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorActorDetailCustomization.h, строка 12 · function

```
TSharedRef<IDetailCustomization> FCEEditorEffectorActorDetailCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FCEEditorEffectorActorDetailCustomization>()
```

<a id="sym-862941"></a>

## FCEEditorEffectorActorDetailCustomization::FCEEditorEffectorActorDetailCustomization

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorActorDetailCustomization.h, строка 17 · function

```
FCEEditorEffectorActorDetailCustomization::FCEEditorEffectorActorDetailCustomization()
```

Передаёт управление RemoveEmptySections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает RemoveEmptySections()
```

<a id="sym-862942"></a>

## FCEEditorEffectorActorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorActorDetailCustomization.h, строка 23 · prototype

```
void FCEEditorEffectorActorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862938)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862943"></a>

## FCEEditorEffectorActorDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorActorDetailCustomization.h, строка 27 · prototype

```
void FCEEditorEffectorActorDetailCustomization::RemoveEmptySections()
```

[Разбор связанной реализации](symbols-0863.md#sym-862939)

<a id="sym-862944"></a>

## FCEEditorEffectorComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.cpp, строка 20 · function

```
void FCEEditorEffectorComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 20–139

```
22 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
23 Объявляет — const FName ComponentClassName = UCEEffectorComponent::StaticClass()->GetFName();
25 Объявляет — TSharedRef<IPropertyUtilities> PropertyUtilities = InDetailBuilder.GetPropertyUtilities();
29 Объявляет — TSharedRef<IPropertyHandle> TypeHandle = InDetailBuilder.GetProperty(UCEEffectorComponent::GetTypeNamePropertyName(), UCEEffectorComponent::StaticClass());
30 Вызывает TypeHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateStatic(&FCEEditorEffectorComponentDetailCustomization::OnPropertyChanged, PropertyUtilities.ToWeakPtr()))
32 Объявляет — IDetailCategoryBuilder& ShapeCategoryBuilder = InDetailBuilder.EditCategory(TEXT("Shape"), FText::FromName(TEXT("Shape")));
33 Вызывает ShapeCategoryBuilder.AddProperty(TypeHandle)
38 Объявляет — TSharedRef<IPropertyHandle> ModeHandle = InDetailBuilder.GetProperty(UCEEffectorComponent::GetModeNamePropertyName(), UCEEffectorComponent::StaticClass());
39 Вызывает ModeHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateStatic(&FCEEditorEffectorComponentDetailCustomization::OnPropertyChanged, PropertyUtilities.ToWeakPtr()))
41 Объявляет — IDetailCategoryBuilder& ModeCategoryBuilder = InDetailBuilder.EditCategory(TEXT("Mode"), FText::FromName(TEXT("Mode")));
42 Вызывает ModeCategoryBuilder.AddProperty(ModeHandle)
45 Объявляет — const TArray<TWeakObjectPtr<UCEEffectorComponent>> EffectorComponentsWeak = InDetailBuilder.GetObjectsOfTypeBeingCustomized<UCEEffectorComponent>();
48 Объявляет — const IDetailCategoryBuilder& EffectorCategoryBuilder = InDetailBuilder.EditCategory(TEXT("Effector"), FText::FromName(TEXT("Effector")));
49 Объявляет — const int32 ExtensionSortOrderOffset = 2;
50 Объявляет — const int32 StartSortOrder = EffectorCategoryBuilder.GetSortOrder() + 1;
53 Операция — struct FDetailsCategoryData { FName SectionName; int32 SortOrder; TArray<UObject*> Objects; }
60 Объявляет — TMap<FName, FDetailsCategoryData> CategoryToData;
61 Перебор — for (const TWeakObjectPtr<UCEEffectorComponent>& EffectorComponentWeak : EffectorComponentsWeak)
63   Объявляет — const UCEEffectorComponent* EffectorComponent = EffectorComponentWeak.Get();
65   Если (!EffectorComponent)
67     Переходит к следующей итерации — continue;
70   Если (UCEEffectorTypeBase* ActiveType = EffectorComponent->GetActiveType())
72     Объявляет — FDetailsCategoryData& CategoryData = CategoryToData.FindOrAdd(TEXT("Shape"));
73     Записывает в CategoryData.SectionName значение ActiveType->GetExtensionSection().SectionName
74     Записывает в CategoryData.SortOrder значение StartSortOrder + ActiveType->GetExtensionSection().SectionOrder
75     Вызывает CategoryData.Objects.Add(ActiveType)
78   Если (UCEEffectorModeBase* ActiveMode = EffectorComponent->GetActiveMode())
80     Объявляет — FDetailsCategoryData& CategoryData = CategoryToData.FindOrAdd(TEXT("Mode"));
81     Записывает в CategoryData.SectionName значение ActiveMode->GetExtensionSection().SectionName
82     Записывает в CategoryData.SortOrder значение StartSortOrder + ActiveMode->GetExtensionSection().SectionOrder
83     Вызывает CategoryData.Objects.Add(ActiveMode)
86   Перебор — for (const TObjectPtr<UCEEffectorEffectBase>& ActiveEffect : EffectorComponent->GetActiveEffects())
88     Объявляет — FDetailsCategoryData& CategoryData = CategoryToData.FindOrAdd(ActiveEffect->GetExtensionName());
89     Записывает в CategoryData.SectionName значение ActiveEffect->GetExtensionSection().SectionName
90     Записывает в CategoryData.SortOrder значение StartSortOrder + ExtensionSortOrderOffset + ActiveEffect->GetExtensionSection().SectionOrder
91     Вызывает CategoryData.Objects.Add(ActiveEffect)
95 Объявляет — const FName EffectorSectionName = TEXT("Effector");
96 Объявляет — const TSharedRef<FPropertySection> EffectorSection = PropertyModule.FindOrCreateSection(ComponentClassName, EffectorSectionName, FText::FromName(EffectorSectionName));
97 Вызывает EffectorSection->AddCategory(TEXT("Effector"))
99 Объявляет — FAddPropertyParams AddParams;
100 Вызывает AddParams.CreateCategoryNodes(false)
101 Вызывает AddParams.HideRootObjectNode(true)
103 Объявляет — const TSharedPtr<FCEEditorInputPreprocessor> InputPreprocessor = FCEEditorModule::GetInputPreprocessor();
105 Если (InputPreprocessor.IsValid())
107   Вызывает InputPreprocessor->Unregister()
110 Перебор — for (const TPair<FName,FDetailsCategoryData>& CategoryToObjectsPair : CategoryToData)
112   Объявляет — const FName CategoryName = CategoryToObjectsPair.Key;
114   Если (CategoryName.IsNone() || CategoryToObjectsPair.Value.Objects.IsEmpty())
116     Переходит к следующей итерации — continue;
119   Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory(CategoryName, FText::FromName(CategoryName));
120   Вызывает CategoryBuilder.SetSortOrder(CategoryToObjectsPair.Value.SortOrder)
122   Объявляет — const TSharedRef<FPropertySection> PropertySection = PropertyModule.FindOrCreateSection(ComponentClassName, CategoryToObjectsPair.Value.SectionName, FText::FromName(CategoryToObjectsPair.Value.SectionName));
123   Вызывает PropertySection->AddCategory(CategoryName)
125   Если (IDetailPropertyRow* ObjectRow = CategoryBuilder.AddExternalObjects(CategoryToObjectsPair.Value.Objects, EPropertyLocation::Default, AddParams))
127     Объявляет — TSharedPtr<IPropertyHandle> ObjectPropertyHandle = ObjectRow->GetPropertyHandle();
130     Вызывает ObjectPropertyHandle->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateStatic(&FCEEditorEffectorComponentDetailCustomization::OnChildPropertyChanged, ObjectPropertyHandle->AsWeak()))
133     Если (InputPreprocessor.IsValid())
135       Вызывает InputPreprocessor->Register()
```

<a id="sym-862945"></a>

## FCEEditorEffectorComponentDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.cpp, строка 141 · function

```
void FCEEditorEffectorComponentDetailCustomization::RemoveEmptySections()
```

AST · строки 141–148

```
143 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
144 Объявляет — const FName ComponentClassName = UCEEffectorComponent::StaticClass()->GetFName();
147 Вызывает PropertyModule.RemoveSection(ComponentClassName, TEXT("Streaming"))
```

<a id="sym-862946"></a>

## FCEEditorEffectorComponentDetailCustomization::OnPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.cpp, строка 150 · function

```
void FCEEditorEffectorComponentDetailCustomization::OnPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyUtilities> InUtilitiesWeak)
```

AST · строки 150–159

```
152 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = InUtilitiesWeak.Pin())
154   Если (InEvent.ChangeType != EPropertyChangeType::Interactive)
156     Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-862947"></a>

## FCEEditorEffectorComponentDetailCustomization::OnChildPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.cpp, строка 161 · function

```
void FCEEditorEffectorComponentDetailCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyHandle> InParentHandleWeak)
```

AST · строки 161–190

```
163 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = InParentHandleWeak.Pin();
165 Если (!PropertyHandle)
167   Завершает вызов без значения
170 Если (InEvent.ChangeType == EPropertyChangeType::Interactive || !InEvent.MemberProperty)
172   Завершает вызов без значения
175 Если (!InEvent.MemberProperty->HasMetaData(TEXT("RefreshPropertyView")))
177   Завершает вызов без значения
180 Объявляет — const TSharedPtr<FCEEditorInputPreprocessor> InputPreprocessor = FCEEditorModule::GetInputPreprocessor();
182 Если (InputPreprocessor.IsValid())
185   Вызывает InputPreprocessor->RefocusLastWidget()
186   Вызывает InputPreprocessor->Unregister()
189 Вызывает PropertyHandle->RequestRebuildChildren()
```

<a id="sym-862948"></a>

## FCEEditorEffectorComponentDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FCEEditorEffectorComponentDetailCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FCEEditorEffectorComponentDetailCustomization>()
```

<a id="sym-862949"></a>

## FCEEditorEffectorComponentDetailCustomization::FCEEditorEffectorComponentDetailCustomization

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.h, строка 21 · function

```
FCEEditorEffectorComponentDetailCustomization::FCEEditorEffectorComponentDetailCustomization()
```

Передаёт управление RemoveEmptySections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RemoveEmptySections()
```

<a id="sym-862950"></a>

## FCEEditorEffectorComponentDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.h, строка 27 · prototype

```
void FCEEditorEffectorComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862944)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862951"></a>

## FCEEditorEffectorComponentDetailCustomization::RemoveEmptySections

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.h, строка 31 · prototype

```
void FCEEditorEffectorComponentDetailCustomization::RemoveEmptySections()
```

[Разбор связанной реализации](symbols-0863.md#sym-862945)

<a id="sym-862952"></a>

## FCEEditorEffectorComponentDetailCustomization::OnChildPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.h, строка 32 · prototype

```
void FCEEditorEffectorComponentDetailCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyHandle> InParentHandleWeak)
```

[Разбор связанной реализации](symbols-0863.md#sym-862947)

<a id="sym-862953"></a>

## FCEEditorEffectorComponentDetailCustomization::OnPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorComponentDetailCustomization.h, строка 33 · prototype

```
void FCEEditorEffectorComponentDetailCustomization::OnPropertyChanged(const FPropertyChangedEvent & InEvent,TWeakPtr<IPropertyUtilities> InUtilitiesWeak)
```

[Разбор связанной реализации](symbols-0863.md#sym-862946)

<a id="sym-862954"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCEEditorEffectorTypeDetailCustomization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-862955"></a>

## FCEEditorEffectorTypeDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 59 · function

```
void FCEEditorEffectorTypeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 59–100

```
61 Записывает в EasingPropertyHandle значение InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UCEEffectorBoundType, Easing), UCEEffectorBoundType::StaticClass() )
67 Если (!EasingPropertyHandle->IsValidHandle())
69   Завершает вызов без значения
72 Объявляет — IDetailPropertyRow& EasingRow = InDetailBuilder.AddPropertyToCategory(EasingPropertyHandle);
74 Вызывает PopulateEasingInfos()
76 Объявляет — FDetailWidgetRow& CustomWidget = EasingRow.CustomWidget();
78 Операция — CustomWidget.NameContent() .VAlign(EVerticalAlignment::VAlign_Fill) [ EasingPropertyHandle->CreatePropertyNameWidget() ]
84 Операция — CustomWidget.ValueContent() .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SComboBox<FName>) .ComboBoxStyle(&FCEEditorStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("ComboBox"))) .OptionsSource(&EasingNames) .InitiallySelectedItem(GetCurrentEasingName()) .ToolTipText(LOCTEXT("EasingTooltip", "Easings sorted from most dramatic to least and specials at the end")) .OnGenerateWidget(this, &FCEEditorEffectorTypeDetailCustomization::OnGenerateEasingEntry) .OnSelectionChanged(this, &FCEEditorEffectorTypeDetailCustomization::OnSelectionChanged) .ContentPadding(0.f) .Content() [ OnGenerateEasingEntry(NAME_None) ] ]
```

<a id="sym-862956"></a>

## FCEEditorEffectorTypeDetailCustomization::PopulateEasingInfos

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 102 · function

```
void FCEEditorEffectorTypeDetailCustomization::PopulateEasingInfos()
```

AST · строки 102–120

```
104 Объявляет — UEnum* EasingEnum = StaticEnum<ECEClonerEasing>();
106 Если (!EasingEnum)
108   Завершает вызов без значения
111 Записывает в EasingEnumWeak значение EasingEnum
113 Вызывает check((EasingEnum->NumEnums()-1) == UE::EffectorType::SortedEasings.Num())
115 Вызывает EasingNames.Empty(UE::EffectorType::SortedEasings.Num())
116 Перебор — for (const ECEClonerEasing& Easing : UE::EffectorType::SortedEasings)
118   Вызывает EasingNames.Add(FName(EasingEnum->GetNameStringByValue(static_cast<uint8>(Easing))))
```

<a id="sym-862957"></a>

## FCEEditorEffectorTypeDetailCustomization::OnGenerateEasingEntry

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 122 · function

```
TSharedRef<SWidget> FCEEditorEffectorTypeDetailCustomization::OnGenerateEasingEntry(FName InName) const
```

AST · строки 122–187

```
124 Объявляет — TSharedPtr<SWidget> ImageWidget;
125 Объявляет — TSharedPtr<SWidget> TextWidget;
126 Объявляет — const TSharedRef<SHorizontalBox> HorizontalWidget = SNew(SHorizontalBox).Visibility(EVisibility::Visible);
128 Объявляет — static const FVector2D ImageSizeClosed(16.f, 16.f);
129 Объявляет — static const FVector2D ImageSizeOpened(32.f, 32.f);
132 Если (InName == NAME_None)
134   Вызывает SAssignNew(ImageWidget, SImage) .ColorAndOpacity(FAppStyle::GetSlateColor("SelectionColor")) .DesiredSizeOverride(ImageSizeClosed) .Image(this, &FCEEditorEffectorTypeDetailCustomization::GetEasingImage, InName)
139   Вызывает SAssignNew(TextWidget, STextBlock) .Justification(ETextJustify::Center) .Text(this, &FCEEditorEffectorTypeDetailCustomization::GetEasingText, InName)
143 Иначе
146   Объявляет — const TSharedPtr<SWidget> HoverWidget = HorizontalWidget;
148   Вызывает SAssignNew(ImageWidget, SImage) .ColorAndOpacity_Static(&FCEEditorEffectorTypeDetailCustomization::GetImageColorAndOpacity, HoverWidget) .DesiredSizeOverride(ImageSizeOpened) .Image(GetEasingImage(InName))
153   Вызывает SAssignNew(TextWidget, STextBlock) .Justification(ETextJustify::Center) .Text(GetEasingText(InName))
160 Операция — HorizontalWidget->AddSlot() .AutoWidth() .Padding(2.f) [ SNew(SScaleBox) .Visibility(EVisibility::HitTestInvisible) .Stretch(EStretch::UserSpecified) .UserSpecifiedScale(1.5) [ ImageWidget.ToSharedRef() ] ]
173 Операция — HorizontalWidget->AddSlot() .FillWidth(1.f) .Padding(8.f, 2.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBox) .Visibility(EVisibility::HitTestInvisible) [ TextWidget.ToSharedRef() ] ]
186 Возвращает HorizontalWidget
```

<a id="sym-862958"></a>

## FCEEditorEffectorTypeDetailCustomization::OnSelectionChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 189 · function

```
void FCEEditorEffectorTypeDetailCustomization::OnSelectionChanged(FName InSelection,ESelectInfo::Type InSelectInfo) const
```

AST с фрагментами · строки 189–202

```
191 Объявляет — UEnum* EasingEnum = EasingEnumWeak.Get();
193 Если (EasingEnum && EasingPropertyHandle.IsValid())
195   Объявляет — const int32 Idx = EasingEnum->GetValueByNameString(InSelection.ToString());
197   Если (Idx != INDEX_NONE && EasingPropertyHandle->SetValue(static_cast<uint8>(Idx), EPropertyValueSetFlags::DefaultFlags) != FPropertyAccess::Success)
199     Вызывает UE_LOGF(LogCEEditorEffectorTypeDetailCustomization, Warning, "EffectorTypeDetailCustomization : Failed to set property value %ls on selection", *InSelection.ToString())
```

<a id="sym-862959"></a>

## FCEEditorEffectorTypeDetailCustomization::GetCurrentEasingName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 204 · function

```
FName FCEEditorEffectorTypeDetailCustomization::GetCurrentEasingName() const
```

AST · строки 204–217

```
206 Объявляет — uint8 CurrentValue;
208 Если (EasingPropertyHandle.IsValid() && EasingPropertyHandle->GetValue(CurrentValue) == FPropertyAccess::Result::Success)
210   Если (UEnum* EasingEnum = EasingEnumWeak.Get())
212     Возвращает FName(EasingEnum->GetNameStringByValue(CurrentValue))
216 Возвращает NAME_None
```

<a id="sym-862960"></a>

## FCEEditorEffectorTypeDetailCustomization::GetEasingImage

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 219 · function

```
const FSlateBrush * FCEEditorEffectorTypeDetailCustomization::GetEasingImage(FName InName) const
```

AST · строки 219–233

```
221 Если (InName == NAME_None)
223   Записывает в InName значение GetCurrentEasingName()
226   Если (InName == NAME_None)
228     Возвращает nullptr
232 Возвращает FCEEditorStyle::Get().GetBrush(FName(TEXT("EasingIcons.") + InName.ToString()))
```

<a id="sym-862961"></a>

## FCEEditorEffectorTypeDetailCustomization::GetEasingText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 235 · function

```
FText FCEEditorEffectorTypeDetailCustomization::GetEasingText(FName InName) const
```

AST · строки 235–255

```
237 Если (InName == NAME_None)
239   Записывает в InName значение GetCurrentEasingName()
242   Если (InName == NAME_None)
244     Возвращает LOCTEXT("MultipleValue", "Multiple values selected")
248 Если (UEnum* EasingEnum = EasingEnumWeak.Get())
250   Объявляет — const int32 EnumValue = EasingEnum->GetValueByNameString(InName.ToString());
251   Возвращает EasingEnum->GetDisplayNameTextByValue(EnumValue)
254 Возвращает FText::GetEmpty()
```

<a id="sym-862962"></a>

## FCEEditorEffectorTypeDetailCustomization::GetImageColorAndOpacity

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.cpp, строка 257 · function

```
FSlateColor FCEEditorEffectorTypeDetailCustomization::GetImageColorAndOpacity(const TSharedPtr<SWidget> InWidget)
```

AST · строки 257–265

```
259 Если (InWidget.IsValid())
261   Возвращает InWidget->IsHovered() ? FLinearColor::White : FAppStyle::GetSlateColor("SelectionColor")
264 Возвращает FLinearColor::White
```

<a id="sym-862963"></a>

## FCEEditorEffectorTypeDetailCustomization::MakeInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 21 · function

```
TSharedRef<IDetailCustomization> FCEEditorEffectorTypeDetailCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FCEEditorEffectorTypeDetailCustomization>()
```

<a id="sym-862964"></a>

## FCEEditorEffectorTypeDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 27 · prototype

```
void FCEEditorEffectorTypeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862955)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-862965"></a>

## FCEEditorEffectorTypeDetailCustomization::GetImageColorAndOpacity

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 31 · prototype

```
FSlateColor FCEEditorEffectorTypeDetailCustomization::GetImageColorAndOpacity(const TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0863.md#sym-862962)

<a id="sym-862966"></a>

## FCEEditorEffectorTypeDetailCustomization::PopulateEasingInfos

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 33 · prototype

```
void FCEEditorEffectorTypeDetailCustomization::PopulateEasingInfos()
```

[Разбор связанной реализации](symbols-0863.md#sym-862956)

<a id="sym-862967"></a>

## FCEEditorEffectorTypeDetailCustomization::GetCurrentEasingName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 34 · prototype

```
FName FCEEditorEffectorTypeDetailCustomization::GetCurrentEasingName() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862959)

<a id="sym-862968"></a>

## FCEEditorEffectorTypeDetailCustomization::GetEasingImage

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 35 · prototype

```
const FSlateBrush * FCEEditorEffectorTypeDetailCustomization::GetEasingImage(FName InName) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862960)

<a id="sym-862969"></a>

## FCEEditorEffectorTypeDetailCustomization::GetEasingText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 36 · prototype

```
FText FCEEditorEffectorTypeDetailCustomization::GetEasingText(FName InName) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862961)

<a id="sym-862970"></a>

## FCEEditorEffectorTypeDetailCustomization::OnGenerateEasingEntry

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 38 · prototype

```
TSharedRef<SWidget> FCEEditorEffectorTypeDetailCustomization::OnGenerateEasingEntry(FName InName) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862957)

<a id="sym-862971"></a>

## FCEEditorEffectorTypeDetailCustomization::OnSelectionChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Customizations/CEEditorEffectorTypeDetailCustomization.h, строка 39 · prototype

```
void FCEEditorEffectorTypeDetailCustomization::OnSelectionChanged(FName InSelection,ESelectInfo::Type InSelectInfo) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862958)

<a id="sym-862972"></a>

## UE::EffectorEditor::Menu::FindOrAddEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.cpp, строка 9 · function

```
FToolMenuSection * UE::EffectorEditor::Menu::FindOrAddEffectorSection(UToolMenu * InMenu)
```

Границы Ctags · строки 9–23

```
11 Объявляет — static const FName EffectorSectionName("ContextEffectorActions");
13 Объявляет — FToolMenuSection* EffectorSection = InMenu->FindSection(EffectorSectionName);
15 Если (!EffectorSection)
17   Записывает в EffectorSection значение &InMenu->AddSection(EffectorSectionName , LOCTEXT("ContexEffectorActions", "Effector Actions") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
22 Возвращает EffectorSection
```

<a id="sym-862973"></a>

## UE::EffectorEditor::Menu::FillEnableEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.cpp, строка 25 · function

```
void UE::EffectorEditor::Menu::FillEnableEffectorSection(UToolMenu * InMenu,const FCEEditorEffectorMenuData & InMenuData)
```

Границы Ctags · строки 25–60

```
27 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyDisabledEffectors())
31   Завершает вызов без значения
34 Объявляет — FToolMenuSection& EnableEffectorSection = InMenu->FindOrAddSection( TEXT("EnableEffector") , LOCTEXT("EnableEffector.Label", "Enable effector") );
39 Объявляет — constexpr bool bEnable = true;
41 Вызывает EnableEffectorSection.AddMenuEntry( TEXT("EnableEffectorComponent") , LOCTEXT("EnableEffectorComponent.Label", "Enable effector") , LOCTEXT("EnableEffectorComponent.Tooltip", "Enable selected effectors") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableEffectorAction, InMenuData, bEnable) ) )
51 Вызывает EnableEffectorSection.AddMenuEntry( TEXT("EnableEffectorLevel") , LOCTEXT("EnableEffectorLevel.Label", "Enable level effector") , LOCTEXT("EnableEffectorLevel.Tooltip", "Enable selected level effectors") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableLevelEffectorAction, InMenuData, bEnable) ) )
```

<a id="sym-862974"></a>

## UE::EffectorEditor::Menu::FillDisableEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.cpp, строка 62 · function

```
void UE::EffectorEditor::Menu::FillDisableEffectorSection(UToolMenu * InMenu,const FCEEditorEffectorMenuData & InMenuData)
```

Границы Ctags · строки 62–97

```
64 Если (!InMenu || InMenuData.Context.IsEmpty() || !InMenuData.Context.ContainsAnyEnabledEffectors())
68   Завершает вызов без значения
71 Объявляет — FToolMenuSection& DisableEffectorSection = InMenu->FindOrAddSection( TEXT("DisableEffector") , LOCTEXT("DisableEffector.Label", "Disable effector") );
76 Объявляет — constexpr bool bEnable = false;
78 Вызывает DisableEffectorSection.AddMenuEntry( TEXT("DisableEffectorComponent") , LOCTEXT("DisableEffectorComponent.Label", "Disable effector") , LOCTEXT("DisableEffectorComponent.Tooltip", "Disable selected effectors") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableEffectorAction, InMenuData, bEnable) ) )
88 Вызывает DisableEffectorSection.AddMenuEntry( TEXT("DisableEffectorLevel") , LOCTEXT("DisableEffectorLevel.Label", "Disable level effector") , LOCTEXT("DisableEffectorLevel.Tooltip", "Disable selected level effectors") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableLevelEffectorAction, InMenuData, bEnable) ) )
```

<a id="sym-862975"></a>

## UE::EffectorEditor::Menu::ExecuteEnableEffectorAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.cpp, строка 99 · function

```
void UE::EffectorEditor::Menu::ExecuteEnableEffectorAction(const FCEEditorEffectorMenuData & InMenuData,bool bInEnable)
```

Границы Ctags · строки 99–109

```
101 Объявляет — UCEEffectorSubsystem* Subsystem = UCEEffectorSubsystem::Get();
103 Если (InMenuData.Context.IsEmpty() || !Subsystem)
105   Завершает вызов без значения
108 Вызывает Subsystem->SetEffectorsEnabled(InMenuData.Context.GetComponents(), bInEnable, InMenuData.Options.ShouldTransact())
```

<a id="sym-862976"></a>

## UE::EffectorEditor::Menu::ExecuteEnableLevelEffectorAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.cpp, строка 111 · function

```
void UE::EffectorEditor::Menu::ExecuteEnableLevelEffectorAction(const FCEEditorEffectorMenuData & InMenuData,bool bInEnable)
```

Границы Ctags · строки 111–122

```
113 Объявляет — UCEEffectorSubsystem* Subsystem = UCEEffectorSubsystem::Get();
114 Объявляет — const UWorld* World = InMenuData.Context.GetWorld();
116 Если (!IsValid(World) || !Subsystem)
118   Завершает вызов без значения
121 Вызывает Subsystem->SetLevelEffectorsEnabled(World, bInEnable, InMenuData.Options.ShouldTransact())
```

<a id="sym-862977"></a>

## UE::EffectorEditor::Menu::FCEEditorEffectorMenuData::FCEEditorEffectorMenuData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.h, строка 15 · function

```
UE::EffectorEditor::Menu::FCEEditorEffectorMenuData::FCEEditorEffectorMenuData(const FCEEditorEffectorMenuContext & InContext,const FCEEditorEffectorMenuOptions & InOptions)
```

AST · строки 15–18

```
16 Инициализирует — : Context(InContext) , Options(InOptions)
18 Пустое тело функции.
```

<a id="sym-862978"></a>

## UE::EffectorEditor::Menu::FindOrAddEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.h, строка 26 · prototype

```
FToolMenuSection * UE::EffectorEditor::Menu::FindOrAddEffectorSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0863.md#sym-862972)

<a id="sym-862979"></a>

## UE::EffectorEditor::Menu::FillEnableEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.h, строка 28 · prototype

```
void UE::EffectorEditor::Menu::FillEnableEffectorSection(UToolMenu * InMenu,const FCEEditorEffectorMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862973)

<a id="sym-862980"></a>

## UE::EffectorEditor::Menu::FillDisableEffectorSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.h, строка 30 · prototype

```
void UE::EffectorEditor::Menu::FillDisableEffectorSection(UToolMenu * InMenu,const FCEEditorEffectorMenuData & InMenuData)
```

[Разбор связанной реализации](symbols-0863.md#sym-862974)

<a id="sym-862981"></a>

## UE::EffectorEditor::Menu::ExecuteEnableEffectorAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.h, строка 34 · prototype

```
void UE::EffectorEditor::Menu::ExecuteEnableEffectorAction(const FCEEditorEffectorMenuData & InMenuData,bool bInEnable)
```

[Разбор связанной реализации](symbols-0863.md#sym-862975)

<a id="sym-862982"></a>

## UE::EffectorEditor::Menu::ExecuteEnableLevelEffectorAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenu.h, строка 36 · prototype

```
void UE::EffectorEditor::Menu::ExecuteEnableLevelEffectorAction(const FCEEditorEffectorMenuData & InMenuData,bool bInEnable)
```

[Разбор связанной реализации](symbols-0863.md#sym-862976)

<a id="sym-862983"></a>

## FCEEditorEffectorMenuContext::FCEEditorEffectorMenuContext

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 8 · function

```
FCEEditorEffectorMenuContext::FCEEditorEffectorMenuContext(const TSet<UObject * > & InObjects)
```

AST · строки 8–35

```
10 Перебор — for (UObject* Object : InObjects)
12   Если (!IsValid(Object))
14     Переходит к следующей итерации — continue;
17   Если (const AActor* Actor = Cast<AActor>(Object))
19     Объявляет — TArray<UCEEffectorComponent*> EffectorComponents;
20     Вызывает Actor->GetComponents(EffectorComponents, /** IncludeChildren */false)
22     Перебор — for (UCEEffectorComponent* Component : EffectorComponents)
24       Если (IsValid(Component))
26         Вызывает ContextComponentsKey.Add(Component)
30   Иначе
30     Если (UCEEffectorComponent* Component = Cast<UCEEffectorComponent>(Object))
32       Вызывает ContextComponentsKey.Add(Component)
```

<a id="sym-862984"></a>

## FCEEditorEffectorMenuContext::GetComponents

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 37 · function

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetComponents() const
```

AST · строки 37–56

```
39 Объявляет — TSet<UCEEffectorComponent*> Components;
40 Вызывает Components.Reserve(ContextComponentsKey.Num())
42 Вызывает Algo::TransformIf( ContextComponentsKey , Components , [](const TObjectKey<UCEEffectorComponent>& InComponentKey) { return IsValid(InComponentKey.ResolveObjectPtr()); } , [](const TObjectKey<UCEEffectorComponent>& InComponentKey) { return InComponentKey.ResolveObjectPtr(); } )
55 Возвращает Components
```

<a id="sym-862985"></a>

## FCEEditorEffectorMenuContext::GetComponents::__anon284798800102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 46 · function

```
FCEEditorEffectorMenuContext::GetComponents::__anon284798800102(const TObjectKey<UCEEffectorComponent>& InComponentKey)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает IsValid(InComponentKey.ResolveObjectPtr())
```

<a id="sym-862986"></a>

## FCEEditorEffectorMenuContext::GetComponents::__anon284798800202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 50 · function

```
FCEEditorEffectorMenuContext::GetComponents::__anon284798800202(const TObjectKey<UCEEffectorComponent>& InComponentKey)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает InComponentKey.ResolveObjectPtr()
```

<a id="sym-862987"></a>

## FCEEditorEffectorMenuContext::GetDisabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 58 · function

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetDisabledEffectors() const
```

Возвращает результат GetStateEffectors с аргументами /** IsEnabled */ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetStateEffectors(/** IsEnabled */ false)
```

<a id="sym-862988"></a>

## FCEEditorEffectorMenuContext::GetEnabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 63 · function

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetEnabledEffectors() const
```

Возвращает результат GetStateEffectors с аргументами /** IsEnabled */ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetStateEffectors(/** IsEnabled */ true)
```

<a id="sym-862989"></a>

## FCEEditorEffectorMenuContext::GetWorld

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 68 · function

```
UWorld * FCEEditorEffectorMenuContext::GetWorld() const
```

AST · строки 68–79

```
70 Перебор — for (const TObjectKey<UCEEffectorComponent>& ComponentKey : ContextComponentsKey)
72   Если (const UCEEffectorComponent* Component = ComponentKey.ResolveObjectPtr())
74     Возвращает Component->GetWorld()
78 Возвращает nullptr
```

<a id="sym-862990"></a>

## FCEEditorEffectorMenuContext::IsEmpty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 81 · function

```
bool FCEEditorEffectorMenuContext::IsEmpty() const
```

Возвращает результат ContextComponentsKey.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает ContextComponentsKey.IsEmpty()
```

<a id="sym-862991"></a>

## FCEEditorEffectorMenuContext::ContainsAnyComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 86 · function

```
bool FCEEditorEffectorMenuContext::ContainsAnyComponent() const
```

AST · строки 86–89

```
88 Возвращает !ContextComponentsKey.IsEmpty()
```

<a id="sym-862992"></a>

## FCEEditorEffectorMenuContext::ContainsAnyDisabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 91 · function

```
bool FCEEditorEffectorMenuContext::ContainsAnyDisabledEffectors() const
```

Возвращает результат ContainsEffectorState с аргументами /** IsEnabled */ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает ContainsEffectorState(/** IsEnabled */ false)
```

<a id="sym-862993"></a>

## FCEEditorEffectorMenuContext::ContainsAnyEnabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 96 · function

```
bool FCEEditorEffectorMenuContext::ContainsAnyEnabledEffectors() const
```

Возвращает результат ContainsEffectorState с аргументами /** IsEnabled */ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает ContainsEffectorState(/** IsEnabled */ true)
```

<a id="sym-862994"></a>

## FCEEditorEffectorMenuContext::ContainsEffectorState

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 101 · function

```
bool FCEEditorEffectorMenuContext::ContainsEffectorState(bool bInState) const
```

AST · строки 101–115

```
103 Перебор — for (const TObjectKey<UCEEffectorComponent>& ComponentKey : ContextComponentsKey)
105   Если (const UCEEffectorComponent* Component = ComponentKey.ResolveObjectPtr())
107     Если (Component->GetEnabled() == bInState)
109       Возвращает true
114 Возвращает false
```

<a id="sym-862995"></a>

## FCEEditorEffectorMenuContext::GetStateEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuContext.cpp, строка 117 · function

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetStateEffectors(bool bInState) const
```

AST · строки 117–134

```
119 Объявляет — TSet<UCEEffectorComponent*> Effectors;
120 Вызывает Effectors.Reserve(ContextComponentsKey.Num())
122 Перебор — for (const TObjectKey<UCEEffectorComponent>& ComponentKey : ContextComponentsKey)
124   Если (UCEEffectorComponent* Component = ComponentKey.ResolveObjectPtr())
126     Если (Component->GetEnabled() == bInState)
128       Вызывает Effectors.Add(Component)
133 Возвращает Effectors
```

<a id="sym-862996"></a>

## FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuOptions.cpp, строка 7 · function

```
FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions(const TSet<ECEEditorEffectorMenuType> & InMenus)
```

AST · строки 7–13

```
9 Перебор — for (const ECEEditorEffectorMenuType& Menu : InMenus)
11   Обновляет MenuTypes операцией |= с static_cast<uint8>(Menu)
```

<a id="sym-862997"></a>

## FCEEditorEffectorMenuOptions::CreateSubMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuOptions.cpp, строка 15 · function

```
FCEEditorEffectorMenuOptions & FCEEditorEffectorMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

Границы Ctags · строки 15–19

```
17 Записывает в bCreateSubMenu значение bInCreateSubMenu
18 Возвращает *this
```

<a id="sym-862998"></a>

## FCEEditorEffectorMenuOptions::UseTransact

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuOptions.cpp, строка 21 · function

```
FCEEditorEffectorMenuOptions & FCEEditorEffectorMenuOptions::UseTransact(bool bInUseTransact)
```

Границы Ctags · строки 21–25

```
23 Записывает в bUseTransact значение bInUseTransact
24 Возвращает *this
```

<a id="sym-862999"></a>

## FCEEditorEffectorMenuOptions::IsMenuType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Effector/Menus/CEEditorEffectorMenuOptions.cpp, строка 27 · function

```
bool FCEEditorEffectorMenuOptions::IsMenuType(ECEEditorEffectorMenuType InMenuType) const
```

AST · строки 27–30

```
29 Возвращает EnumHasAnyFlags(static_cast<ECEEditorEffectorMenuType>(MenuTypes), InMenuType)
```

<a id="sym-863000"></a>

## FCEEditorStyle::FCEEditorStyle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Styles/CEEditorStyle.cpp, строка 14 · function

```
FCEEditorStyle::FCEEditorStyle()
```

AST · строки 14–48

```
15 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
17 Объявляет — const FVector2f Icon32x32(32.0f, 32.0f);
19 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
21 Вызывает check(Plugin.IsValid())
23 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"))
25 Вызывает Set(TEXT("ClassIcon.CEClonerActor"), new IMAGE_BRUSH_SVG("cloner", Icon32x32))
26 Вызывает Set(TEXT("ClassIcon.CEEffectorActor"), new IMAGE_BRUSH_SVG("effector", Icon32x32))
29 Если (const UEnum* EasingEnum = StaticEnum<ECEClonerEasing>())
31   Цикл — for (int32 Idx = 0; Idx < EasingEnum->GetMaxEnumValue(); Idx++)
33     Объявляет — FText ValueText;
34     Вызывает EasingEnum->GetDisplayValueAsText(static_cast<ECEClonerEasing>(Idx), ValueText)
35     Объявляет — const FString EasingString = ValueText.ToString().Replace(TEXT(" "), TEXT(""));
36     Объявляет — const FName EasingName(TEXT("EasingIcons.") + EasingString);
38     Вызывает Set(EasingName, new IMAGE_BRUSH_SVG("EasingIcons/" + EasingString, Icon32x32))
43 Объявляет — FComboBoxStyle ComboBoxStyle = FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("ComboBox"));
44 Вызывает ComboBoxStyle.SetMenuRowPadding(FMargin(0))
45 Вызывает Set("ComboBox", ComboBoxStyle)
47 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

