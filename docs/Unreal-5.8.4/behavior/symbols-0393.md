# Записи 392001–393000

[По модулям](README.md) · [Предыдущий том](symbols-0392.md) · [Следующий том](symbols-0394.md)

<a id="sym-392001"></a>

## FNiagaraStackRenderersOwnerStandard::ResetRendererToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 133 · function

```
void FNiagaraStackRenderersOwnerStandard::ResetRendererToBase(UNiagaraRendererProperties * Renderer) const
```

AST · строки 133–141

```
135 Если (EmitterWeak.IsValid() && Renderer != nullptr)
137   Объявляет — TSharedRef<FNiagaraScriptMergeManager> MergeManager = FNiagaraScriptMergeManager::Get();
138   Объявляет — FVersionedNiagaraEmitter BaseEmitter = EmitterWeak.GetEmitterData()->GetParent();
139   Вызывает MergeManager->ResetRendererToBase(EmitterWeak.ResolveWeakPtr(), BaseEmitter, Renderer->GetMergeId())
```

<a id="sym-392002"></a>

## FNiagaraStackRenderersOwnerStateless::CreateShared

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 143 · function

```
TSharedRef<INiagaraStackRenderersOwner> FNiagaraStackRenderersOwnerStateless::CreateShared(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 143–148

```
145 Объявляет — TSharedRef<FNiagaraStackRenderersOwnerStateless> SharedInstance = MakeShared<FNiagaraStackRenderersOwnerStateless>();
146 Вызывает SharedInstance->Initialize(EmitterHandleViewModel)
147 Возвращает SharedInstance
```

<a id="sym-392003"></a>

## FNiagaraStackRenderersOwnerStateless::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 150 · function

```
void FNiagaraStackRenderersOwnerStateless::Initialize(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 150–157

```
152 Записывает в StatelessEmitterWeak значение EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter()
153 Если (StatelessEmitterWeak.IsValid())
155   Вызывает StatelessEmitterWeak->OnRenderersChanged().AddSP(this->AsShared(), &FNiagaraStackRenderersOwnerStateless::EmitterRenderersChanged)
```

<a id="sym-392004"></a>

## FNiagaraStackRenderersOwnerStateless::~FNiagaraStackRenderersOwnerStateless

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 159 · function

```
FNiagaraStackRenderersOwnerStateless::~FNiagaraStackRenderersOwnerStateless()
```

AST · строки 159–165

```
161 Если (StatelessEmitterWeak.IsValid())
163   Вызывает StatelessEmitterWeak->OnRenderersChanged().RemoveAll(this)
```

<a id="sym-392005"></a>

## FNiagaraStackRenderersOwnerStateless::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 167 · function

```
bool FNiagaraStackRenderersOwnerStateless::IsValid() const
```

Возвращает результат StatelessEmitterWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает StatelessEmitterWeak.IsValid()
```

<a id="sym-392006"></a>

## FNiagaraStackRenderersOwnerStateless::GetOwnerObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 172 · function

```
UObject * FNiagaraStackRenderersOwnerStateless::GetOwnerObject() const
```

Возвращает результат StatelessEmitterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает StatelessEmitterWeak.Get()
```

<a id="sym-392007"></a>

## FNiagaraStackRenderersOwnerStateless::GetRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 177 · function

```
void FNiagaraStackRenderersOwnerStateless::GetRenderers(TArray<UNiagaraRendererProperties * > & OutRenderers) const
```

AST · строки 177–183

```
179 Если (StatelessEmitterWeak.IsValid())
181   Вызывает OutRenderers.Append(StatelessEmitterWeak->GetRenderers())
```

<a id="sym-392008"></a>

## FNiagaraStackRenderersOwnerStateless::SupportsRendererClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 185 · function

```
bool FNiagaraStackRenderersOwnerStateless::SupportsRendererClass(const UClass * RendererClass) const
```

AST · строки 185–189

```
187 Объявляет — static const FName NAME_SupportsStateless("SupportsStateless");
188 Возвращает RendererClass->HasMetaData(NAME_SupportsStateless)
```

<a id="sym-392009"></a>

## FNiagaraStackRenderersOwnerStateless::AddRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 191 · function

```
void FNiagaraStackRenderersOwnerStateless::AddRenderer(UNiagaraRendererProperties * RendererToAdd)
```

AST · строки 191–197

```
193 Если (StatelessEmitterWeak.IsValid())
195   Вызывает StatelessEmitterWeak->AddRenderer(RendererToAdd, FGuid())
```

<a id="sym-392010"></a>

## FNiagaraStackRenderersOwnerStateless::RemoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 199 · function

```
void FNiagaraStackRenderersOwnerStateless::RemoveRenderer(UNiagaraRendererProperties * Renderer)
```

AST · строки 199–205

```
201 Если (StatelessEmitterWeak.IsValid())
203   Вызывает StatelessEmitterWeak->RemoveRenderer(Renderer, FGuid())
```

<a id="sym-392011"></a>

## FNiagaraStackRenderersOwnerStateless::MoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 207 · function

```
void FNiagaraStackRenderersOwnerStateless::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex)
```

AST · строки 207–213

```
209 Если (StatelessEmitterWeak.IsValid())
211   Вызывает StatelessEmitterWeak->MoveRenderer(Renderer, NewIndex, FGuid())
```

<a id="sym-392012"></a>

## FNiagaraStackRenderersOwnerStateless::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.cpp, строка 215 · function

```
const FSlateBrush * FNiagaraStackRenderersOwnerStateless::GetIconBrush() const
```

AST · строки 215–218

```
217 Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stateless.RenderIcon")
```

<a id="sym-392013"></a>

## INiagaraStackRenderersOwner::~INiagaraStackRenderersOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 20 · prototype

```
INiagaraStackRenderersOwner::~INiagaraStackRenderersOwner()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392014"></a>

## INiagaraStackRenderersOwner::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 22 · prototype

```
bool INiagaraStackRenderersOwner::IsValid() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392015"></a>

## INiagaraStackRenderersOwner::GetOwnerObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 23 · prototype

```
UObject * INiagaraStackRenderersOwner::GetOwnerObject() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392016"></a>

## INiagaraStackRenderersOwner::GetRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 24 · prototype

```
void INiagaraStackRenderersOwner::GetRenderers(TArray<UNiagaraRendererProperties * > & OutRenderers) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392017"></a>

## INiagaraStackRenderersOwner::SupportsRendererClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 25 · prototype

```
bool INiagaraStackRenderersOwner::SupportsRendererClass(const UClass * RendererClass) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392018"></a>

## INiagaraStackRenderersOwner::AddRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 27 · prototype

```
void INiagaraStackRenderersOwner::AddRenderer(UNiagaraRendererProperties * RendererToAdd)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392019"></a>

## INiagaraStackRenderersOwner::RemoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 28 · prototype

```
void INiagaraStackRenderersOwner::RemoveRenderer(UNiagaraRendererProperties * Renderer)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392020"></a>

## INiagaraStackRenderersOwner::MoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 29 · prototype

```
void INiagaraStackRenderersOwner::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392021"></a>

## INiagaraStackRenderersOwner::HasBaseRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 31 · prototype

```
bool INiagaraStackRenderersOwner::HasBaseRenderer(UNiagaraRendererProperties * Renderer) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392022"></a>

## INiagaraStackRenderersOwner::IsRendererDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 32 · prototype

```
bool INiagaraStackRenderersOwner::IsRendererDifferentFromBase(UNiagaraRendererProperties * Renderer) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392023"></a>

## INiagaraStackRenderersOwner::ResetRendererToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 33 · prototype

```
void INiagaraStackRenderersOwner::ResetRendererToBase(UNiagaraRendererProperties * Renderer) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392024"></a>

## INiagaraStackRenderersOwner::ShouldShowRendererItemsInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 35 · prototype

```
bool INiagaraStackRenderersOwner::ShouldShowRendererItemsInOverview() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392025"></a>

## INiagaraStackRenderersOwner::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 36 · prototype

```
UNiagaraStackEntry::EIconMode INiagaraStackRenderersOwner::GetSupportedIconMode() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392026"></a>

## INiagaraStackRenderersOwner::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 37 · prototype

```
const FSlateBrush * INiagaraStackRenderersOwner::GetIconBrush() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392027"></a>

## INiagaraStackRenderersOwner::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 38 · prototype

```
FText INiagaraStackRenderersOwner::GetIconText() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392028"></a>

## INiagaraStackRenderersOwner::OnRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 40 · prototype

```
FSimpleDelegate & INiagaraStackRenderersOwner::OnRenderersChanged()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392029"></a>

## FNiagaraStackRenderersOwner::SupportsRendererClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 46 · function

```
bool FNiagaraStackRenderersOwner::SupportsRendererClass(const UClass * RendererClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-392030"></a>

## FNiagaraStackRenderersOwner::HasBaseRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 48 · function

```
bool FNiagaraStackRenderersOwner::HasBaseRenderer(UNiagaraRendererProperties * Renderer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-392031"></a>

## FNiagaraStackRenderersOwner::IsRendererDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 49 · function

```
bool FNiagaraStackRenderersOwner::IsRendererDifferentFromBase(UNiagaraRendererProperties * Renderer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-392032"></a>

## FNiagaraStackRenderersOwner::ResetRendererToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 50 · function

```
void FNiagaraStackRenderersOwner::ResetRendererToBase(UNiagaraRendererProperties * Renderer) const
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-392033"></a>

## FNiagaraStackRenderersOwner::ShouldShowRendererItemsInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 52 · function

```
bool FNiagaraStackRenderersOwner::ShouldShowRendererItemsInOverview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-392034"></a>

## FNiagaraStackRenderersOwner::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 53 · function

```
UNiagaraStackEntry::EIconMode FNiagaraStackRenderersOwner::GetSupportedIconMode() const
```

AST · строки 53–53

```
53 Возвращает UNiagaraStackEntry::EIconMode::None
```

<a id="sym-392035"></a>

## FNiagaraStackRenderersOwner::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 54 · function

```
const FSlateBrush * FNiagaraStackRenderersOwner::GetIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–54

```
54 Возвращает nullptr
```

<a id="sym-392036"></a>

## FNiagaraStackRenderersOwner::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 55 · function

```
FText FNiagaraStackRenderersOwner::GetIconText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FText()
```

<a id="sym-392037"></a>

## FNiagaraStackRenderersOwner::OnRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 57 · function

```
FSimpleDelegate & FNiagaraStackRenderersOwner::OnRenderersChanged()
```

Границы Ctags · строки 57–57

```
57 Возвращает OnRenderersChangedDelegate
```

<a id="sym-392038"></a>

## FNiagaraStackRenderersOwnerStandard::CreateShared

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 66 · prototype

```
TSharedRef<INiagaraStackRenderersOwner> FNiagaraStackRenderersOwnerStandard::CreateShared(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391990)

<a id="sym-392039"></a>

## FNiagaraStackRenderersOwnerStandard::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 67 · prototype

```
void FNiagaraStackRenderersOwnerStandard::Initialize(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391991)

<a id="sym-392040"></a>

## FNiagaraStackRenderersOwnerStandard::~FNiagaraStackRenderersOwnerStandard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 69 · prototype

```
FNiagaraStackRenderersOwnerStandard::~FNiagaraStackRenderersOwnerStandard()
```

[Разбор связанной реализации](symbols-0392.md#sym-391992)

<a id="sym-392041"></a>

## FNiagaraStackRenderersOwnerStandard::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 71 · prototype

```
bool FNiagaraStackRenderersOwnerStandard::IsValid() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391993)

<a id="sym-392042"></a>

## FNiagaraStackRenderersOwnerStandard::GetOwnerObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 72 · prototype

```
UObject * FNiagaraStackRenderersOwnerStandard::GetOwnerObject() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391994)

<a id="sym-392043"></a>

## FNiagaraStackRenderersOwnerStandard::GetRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 73 · prototype

```
void FNiagaraStackRenderersOwnerStandard::GetRenderers(TArray<UNiagaraRendererProperties * > & OutRenderers) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391995)

<a id="sym-392044"></a>

## FNiagaraStackRenderersOwnerStandard::AddRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 74 · prototype

```
void FNiagaraStackRenderersOwnerStandard::AddRenderer(UNiagaraRendererProperties * RendererToAdd)
```

[Разбор связанной реализации](symbols-0392.md#sym-391996)

<a id="sym-392045"></a>

## FNiagaraStackRenderersOwnerStandard::RemoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 75 · prototype

```
void FNiagaraStackRenderersOwnerStandard::RemoveRenderer(UNiagaraRendererProperties * Renderer)
```

[Разбор связанной реализации](symbols-0392.md#sym-391997)

<a id="sym-392046"></a>

## FNiagaraStackRenderersOwnerStandard::MoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 76 · prototype

```
void FNiagaraStackRenderersOwnerStandard::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0392.md#sym-391998)

<a id="sym-392047"></a>

## FNiagaraStackRenderersOwnerStandard::HasBaseRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 77 · prototype

```
bool FNiagaraStackRenderersOwnerStandard::HasBaseRenderer(UNiagaraRendererProperties * Renderer) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391999)

<a id="sym-392048"></a>

## FNiagaraStackRenderersOwnerStandard::IsRendererDifferentFromBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 78 · prototype

```
bool FNiagaraStackRenderersOwnerStandard::IsRendererDifferentFromBase(UNiagaraRendererProperties * Renderer) const
```

[Разбор связанной реализации](symbols-0392.md#sym-392000)

<a id="sym-392049"></a>

## FNiagaraStackRenderersOwnerStandard::ResetRendererToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 79 · prototype

```
void FNiagaraStackRenderersOwnerStandard::ResetRendererToBase(UNiagaraRendererProperties * Renderer) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392001)

<a id="sym-392050"></a>

## FNiagaraStackRenderersOwnerStandard::EmitterRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 82 · function

```
void FNiagaraStackRenderersOwnerStandard::EmitterRenderersChanged()
```

AST · строки 82–82

```
82 Вызывает OnRenderersChanged().ExecuteIfBound()
```

<a id="sym-392051"></a>

## FNiagaraStackRenderersOwnerStateless::CreateShared

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 91 · prototype

```
TSharedRef<INiagaraStackRenderersOwner> FNiagaraStackRenderersOwnerStateless::CreateShared(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392002)

<a id="sym-392052"></a>

## FNiagaraStackRenderersOwnerStateless::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 92 · prototype

```
void FNiagaraStackRenderersOwnerStateless::Initialize(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392003)

<a id="sym-392053"></a>

## FNiagaraStackRenderersOwnerStateless::~FNiagaraStackRenderersOwnerStateless

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 94 · prototype

```
FNiagaraStackRenderersOwnerStateless::~FNiagaraStackRenderersOwnerStateless()
```

[Разбор связанной реализации](symbols-0393.md#sym-392004)

<a id="sym-392054"></a>

## FNiagaraStackRenderersOwnerStateless::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 96 · prototype

```
bool FNiagaraStackRenderersOwnerStateless::IsValid() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392005)

<a id="sym-392055"></a>

## FNiagaraStackRenderersOwnerStateless::GetOwnerObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 97 · prototype

```
UObject * FNiagaraStackRenderersOwnerStateless::GetOwnerObject() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392006)

<a id="sym-392056"></a>

## FNiagaraStackRenderersOwnerStateless::GetRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 98 · prototype

```
void FNiagaraStackRenderersOwnerStateless::GetRenderers(TArray<UNiagaraRendererProperties * > & OutRenderers) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392007)

<a id="sym-392057"></a>

## FNiagaraStackRenderersOwnerStateless::SupportsRendererClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 99 · prototype

```
bool FNiagaraStackRenderersOwnerStateless::SupportsRendererClass(const UClass * RendererClass) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392008)

<a id="sym-392058"></a>

## FNiagaraStackRenderersOwnerStateless::AddRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 100 · prototype

```
void FNiagaraStackRenderersOwnerStateless::AddRenderer(UNiagaraRendererProperties * RendererToAdd)
```

[Разбор связанной реализации](symbols-0393.md#sym-392009)

<a id="sym-392059"></a>

## FNiagaraStackRenderersOwnerStateless::RemoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 101 · prototype

```
void FNiagaraStackRenderersOwnerStateless::RemoveRenderer(UNiagaraRendererProperties * Renderer)
```

[Разбор связанной реализации](symbols-0393.md#sym-392010)

<a id="sym-392060"></a>

## FNiagaraStackRenderersOwnerStateless::MoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 102 · prototype

```
void FNiagaraStackRenderersOwnerStateless::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0393.md#sym-392011)

<a id="sym-392061"></a>

## FNiagaraStackRenderersOwnerStateless::ShouldShowRendererItemsInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 103 · function

```
bool FNiagaraStackRenderersOwnerStateless::ShouldShowRendererItemsInOverview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-392062"></a>

## FNiagaraStackRenderersOwnerStateless::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 104 · function

```
UNiagaraStackEntry::EIconMode FNiagaraStackRenderersOwnerStateless::GetSupportedIconMode() const
```

AST · строки 104–104

```
104 Возвращает UNiagaraStackEntry::EIconMode::Brush
```

<a id="sym-392063"></a>

## FNiagaraStackRenderersOwnerStateless::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 105 · prototype

```
const FSlateBrush * FNiagaraStackRenderersOwnerStateless::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392012)

<a id="sym-392064"></a>

## FNiagaraStackRenderersOwnerStateless::EmitterRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRenderersOwner.h, строка 108 · function

```
void FNiagaraStackRenderersOwnerStateless::EmitterRenderersChanged()
```

AST · строки 108–108

```
108 Вызывает OnRenderersChanged().ExecuteIfBound()
```

<a id="sym-392065"></a>

## UNiagaraStackRoot::UNiagaraStackRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 29 · function

```
UNiagaraStackRoot::UNiagaraStackRoot()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-392066"></a>

## UNiagaraStackRoot::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 33 · function

```
void UNiagaraStackRoot::Initialize(FRequiredEntryData InRequiredEntryData,bool bInIncludeSystemInformation,bool bInIncludeEmitterInformation)
```

AST · строки 33–42

```
35 Вызывает Super::Initialize(InRequiredEntryData, TEXT("Root"))
36 Записывает в bIncludeSystemInformation значение bInIncludeSystemInformation
37 Записывает в bIncludeEmitterInformation значение bInIncludeEmitterInformation
38 Если (bInIncludeEmitterInformation && GetEmitterViewModel())
40   Вызывает GetEmitterViewModel()->GetEditorData().OnSummaryViewStateChanged().AddUObject(this, &UNiagaraStackRoot::OnSummaryViewStateChanged)
```

<a id="sym-392067"></a>

## UNiagaraStackRoot::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 44 · function

```
void UNiagaraStackRoot::FinalizeInternal()
```

AST · строки 44–51

```
46 Если (bIncludeEmitterInformation && GetEmitterViewModel() && GetEmitterViewModel()->GetEmitter().GetEmitterData())
48   Вызывает GetEmitterViewModel()->GetEditorData().OnSummaryViewStateChanged().RemoveAll(this)
50 Вызывает Super::FinalizeInternal()
```

<a id="sym-392068"></a>

## UNiagaraStackRoot::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 53 · function

```
bool UNiagaraStackRoot::GetCanExpand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-392069"></a>

## UNiagaraStackRoot::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 58 · function

```
bool UNiagaraStackRoot::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-392070"></a>

## UNiagaraStackRoot::GetRenderGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 63 · function

```
UNiagaraStackRenderItemGroup * UNiagaraStackRoot::GetRenderGroup() const
```

AST · строки 63–68

```
65 Объявляет — TArray<UNiagaraStackRenderItemGroup*> RenderItemGroups;
66 Вызывает GetUnfilteredChildrenOfType(RenderItemGroups)
67 Возвращает RenderItemGroups.Num() == 1 ? RenderItemGroups[0] : nullptr
```

<a id="sym-392071"></a>

## UNiagaraStackRoot::GetCommentCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 70 · function

```
UNiagaraStackCommentCollection * UNiagaraStackRoot::GetCommentCollection() const
```

AST · строки 70–75

```
72 Объявляет — TArray<UNiagaraStackCommentCollection*> CommentCollections;
73 Вызывает GetUnfilteredChildrenOfType(CommentCollections)
74 Возвращает CommentCollections.Num() == 1 ? CommentCollections[0] : nullptr
```

<a id="sym-392072"></a>

## UNiagaraStackRoot::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 77 · function

```
void UNiagaraStackRoot::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 77–106

```
79 Если (bIncludeSystemInformation)
81   Вызывает RefreshSystemChildren(CurrentChildren, NewChildren)
84 Если (bIncludeEmitterInformation && GetEmitterViewModel().IsValid())
86   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = GetSystemViewModel()->GetEmitterHandleViewModelForEmitter(GetEmitterViewModel()->GetEmitter());
87   Объявляет — bool bShouldShowEmitterStatelessView = EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterHandle()->GetEmitterMode() == ENiagaraEmitterMode::Stateless;
89   Если (bShouldShowEmitterStatelessView)
91     Вызывает RefreshEmitterStatelessChildren(CurrentChildren, NewChildren, EmitterHandleViewModel)
93   Иначе
95     Объявляет — bool bShouldShowSummaryView = GetEmitterViewModel() ? GetEmitterViewModel()->GetEditorData().ShouldShowSummaryView() : false;
96     Если (bShouldShowSummaryView)
98       Вызывает RefreshEmitterSummaryChildren(CurrentChildren, NewChildren)
100     Иначе
102       Вызывает RefreshEmitterFullChildren(CurrentChildren, NewChildren)
```

<a id="sym-392073"></a>

## UNiagaraStackRoot::RefreshSystemChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 108 · function

```
void UNiagaraStackRoot::RefreshSystemChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren)
```

AST · строки 108–142

```
110 Объявляет — UNiagaraStackEditorData& SystemStackEditorData = GetSystemViewModel()->GetEditorData().GetStackEditorData();
111 Объявляет — TSharedRef<FNiagaraScriptViewModel> SystemScriptViewModel = GetSystemViewModel()->GetSystemScriptViewModel().ToSharedRef();
112 Объявляет — FName ExecutionCategory = FExecutionCategoryNames::System;
114 Вызывает NewChildren.Add(GetOrCreateSystemPropertiesGroup(CurrentChildren))
115 Вызывает NewChildren.Add(GetOrCreateSystemUserParametersGroup(CurrentChildren))
117 Объявляет — UNiagaraStackEntry* SystemSpawnEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::SystemSpawnScript, FGuid());
118 Если (SystemSpawnEntry == nullptr)
120   Объявляет — ENiagaraScriptUsage ScriptUsage = ENiagaraScriptUsage::SystemSpawnScript;
121   Объявляет — FGuid ScriptUsageId = FGuid();
122   Объявляет — FName ExecutionSubCategory = FExecutionSubcategoryNames::Spawn;
123   Объявляет — FText DisplayName = LOCTEXT("SystemSpawnGroupName", "System Spawn");
124   Объявляет — FText ToolTip = LOCTEXT("SystemSpawnGroupToolTip", "Occurs once at System creation on the CPU. Modules in this stage should initialize defaults and/or do initial setup.\r\nModules are executed in order from top to bottom of the stack.");
125   Записывает в SystemSpawnEntry значение CreateScriptGroup(SystemScriptViewModel, ScriptUsage, ScriptUsageId, SystemStackEditorData, ExecutionCategory, ExecutionSubCategory, DisplayName, ToolTip)
127 Вызывает NewChildren.Add(SystemSpawnEntry)
129 Объявляет — UNiagaraStackEntry* SystemUpdateEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::SystemUpdateScript, FGuid());
130 Если (SystemUpdateEntry == nullptr)
132   Объявляет — ENiagaraScriptUsage ScriptUsage = ENiagaraScriptUsage::SystemUpdateScript;
133   Объявляет — FGuid ScriptUsageId = FGuid();
134   Объявляет — FName ExecutionSubCategory = FExecutionSubcategoryNames::Update;
135   Объявляет — FText DisplayName = LOCTEXT("SystemUpdateGroupName", "System Update");
136   Объявляет — FText ToolTip = LOCTEXT("SystemUpdateGroupToolTip", "Occurs every Emitter tick on the CPU.Modules in this stage should compute values for parameters for emitter or particle update or spawning this frame.\r\nModules are executed in order from top to bottom of the stack.");
137   Записывает в SystemUpdateEntry значение CreateScriptGroup(SystemScriptViewModel, ScriptUsage, ScriptUsageId, SystemStackEditorData, ExecutionCategory, ExecutionSubCategory, DisplayName, ToolTip)
139 Вызывает NewChildren.Add(SystemUpdateEntry)
141 Вызывает NewChildren.Add(GetOrCreateSystemCommentCollection(CurrentChildren))
```

<a id="sym-392074"></a>

## UNiagaraStackRoot::RefreshEmitterFullChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 144 · function

```
void UNiagaraStackRoot::RefreshEmitterFullChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren)
```

AST · строки 144–230

```
146 Объявляет — UNiagaraStackEditorData& EmitterStackEditorData = GetEmitterViewModel()->GetEditorData().GetStackEditorData();
147 Объявляет — TSharedRef<FNiagaraScriptViewModel> EmitterScriptViewModel = GetEmitterViewModel()->GetSharedScriptViewModel();
149 Вызывает NewChildren.Add(GetOrCreateEmitterPropertiesGroup(CurrentChildren))
151 Вызывает NewChildren.Add(GetOrCreateEmitterSummaryGroup(CurrentChildren))
153 Объявляет — UNiagaraStackEntry* EmitterSpawnEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::EmitterSpawnScript, FGuid());
154 Если (EmitterSpawnEntry == nullptr)
156   Объявляет — ENiagaraScriptUsage ScriptUsage = ENiagaraScriptUsage::EmitterSpawnScript;
157   Объявляет — FGuid ScriptUsageId = FGuid();
158   Объявляет — FName ExecutionCategory = FExecutionCategoryNames::Emitter;
159   Объявляет — FName ExecutionSubCategory = FExecutionSubcategoryNames::Spawn;
160   Объявляет — FText DisplayName = LOCTEXT("EmitterSpawnGroupName", "Emitter Spawn");
161   Объявляет — FText ToolTip = LOCTEXT("EmitterSpawnGroupTooltip", "Occurs once at Emitter creation on the CPU. Modules in this stage should initialize defaults and/or do initial setup.\r\nModules are executed in order from top to bottom of the stack.");
162   Записывает в EmitterSpawnEntry значение CreateScriptGroup(EmitterScriptViewModel, ScriptUsage, ScriptUsageId, EmitterStackEditorData, ExecutionCategory, ExecutionSubCategory, DisplayName, ToolTip)
164 Вызывает NewChildren.Add(EmitterSpawnEntry)
166 Объявляет — UNiagaraStackEntry* EmitterUpdateEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::EmitterUpdateScript, FGuid());
167 Если (EmitterUpdateEntry == nullptr)
169   Объявляет — ENiagaraScriptUsage ScriptUsage = ENiagaraScriptUsage::EmitterUpdateScript;
170   Объявляет — FGuid ScriptUsageId = FGuid();
171   Объявляет — FName ExecutionCategory = FExecutionCategoryNames::Emitter;
172   Объявляет — FName ExecutionSubCategory = FExecutionSubcategoryNames::Update;
173   Объявляет — FText DisplayName = LOCTEXT("EmitterUpdateGroupName", "Emitter Update");
174   Объявляет — FText ToolTip = LOCTEXT("EmitterUpdateGroupTooltip", "Occurs every Emitter tick on the CPU. Modules in this stage should compute values for parameters for Particle Update or Spawning this frame.\r\nModules are executed in order from top to bottom of the stack.");
175   Записывает в EmitterUpdateEntry значение CreateScriptGroup(EmitterScriptViewModel, ScriptUsage, ScriptUsageId, EmitterStackEditorData, ExecutionCategory, ExecutionSubCategory, DisplayName, ToolTip)
177 Вызывает NewChildren.Add(EmitterUpdateEntry)
179 Объявляет — UNiagaraStackEntry* ParticleSpawnEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::ParticleSpawnScript, FGuid());
180 Если (ParticleSpawnEntry == nullptr)
182   Объявляет — ENiagaraScriptUsage ScriptUsage = ENiagaraScriptUsage::ParticleSpawnScript;
183   Объявляет — FGuid ScriptUsageId = FGuid();
184   Объявляет — FName ExecutionCategory = FExecutionCategoryNames::Particle;
185   Объявляет — FName ExecutionSubCategory = FExecutionSubcategoryNames::Spawn;
186   Объявляет — FText DisplayName = LOCTEXT("ParticleSpawnGroupName", "Particle Spawn");
187   Объявляет — FText ToolTip = LOCTEXT("ParticleSpawnGroupTooltip", "Called once per created particle. Modules in this stage should set up initial values for each particle.\r\nIf \"Use Interpolated Spawning\" is set, we will also run the Particle Update stage after the Particle Spawn stage.\r\nModules are executed in order from top to bottom of the stack.");
188   Записывает в ParticleSpawnEntry значение CreateScriptGroup(EmitterScriptViewModel, ScriptUsage, ScriptUsageId, EmitterStackEditorData, ExecutionCategory, ExecutionSubCategory, DisplayName, ToolTip)
190 Вызывает NewChildren.Add(ParticleSpawnEntry)
192 Объявляет — UNiagaraStackEntry* ParticleUpdateEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::ParticleUpdateScript, FGuid());
193 Если (ParticleUpdateEntry == nullptr)
195   Объявляет — ENiagaraScriptUsage ScriptUsage = ENiagaraScriptUsage::ParticleUpdateScript;
196   Объявляет — FGuid ScriptUsageId = FGuid();
197   Объявляет — FName ExecutionCategory = FExecutionCategoryNames::Particle;
198   Объявляет — FName ExecutionSubCategory = FExecutionSubcategoryNames::Update;
199   Объявляет — FText DisplayName = LOCTEXT("ParticleUpdateGroupName", "Particle Update");
200   Объявляет — FText ToolTip = LOCTEXT("ParticleUpdateGroupTooltip", "Called every frame per particle. Modules in this stage should update new values for this frame.\r\nModules are executed in order from top to bottom of the stack.");
201   Записывает в ParticleUpdateEntry значение CreateScriptGroup(EmitterScriptViewModel, ScriptUsage, ScriptUsageId, EmitterStackEditorData, ExecutionCategory, ExecutionSubCategory, DisplayName, ToolTip)
203 Вызывает NewChildren.Add(ParticleUpdateEntry)
205 Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitterViewModel()->GetEmitter().GetEmitterData();
206 Если (EmitterData != nullptr)
208   Перебор — for (const FNiagaraEventScriptProperties& EventScriptProperties : EmitterData->GetEventHandlers())
210     Объявляет — UNiagaraStackEntry* EventEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::ParticleEventScript, EventScriptProperties.Script->GetUsageId());
211     Если (EventEntry == nullptr)
213       Записывает в EventEntry значение CreateEventScriptGroup(EventScriptProperties.SourceEmitterID, EmitterScriptViewModel, EventScriptProperties.Script->GetUsageId(), EmitterStackEditorData)
215     Вызывает NewChildren.Add(EventEntry)
218   Перебор — for (UNiagaraSimulationStageBase* SimulationStage : EmitterData->GetSimulationStages())
220     Объявляет — UNiagaraStackEntry* SimulationStageEntry = GetCurrentScriptGroup(CurrentChildren, ENiagaraScriptUsage::ParticleSimulationStageScript, SimulationStage->Script->GetUsageId());
221     Если (SimulationStageEntry == nullptr)
223       Записывает в SimulationStageEntry значение CreateSimulationStageScriptGroup(SimulationStage, EmitterScriptViewModel, EmitterStackEditorData)
225     Вызывает NewChildren.Add(SimulationStageEntry)
229 Вызывает NewChildren.Add(GetOrCreateEmitterRendererGroup(CurrentChildren, FNiagaraStackRenderersOwnerStandard::CreateShared(GetEmitterViewModel().ToSharedRef())))
```

<a id="sym-392075"></a>

## UNiagaraStackRoot::RefreshEmitterSummaryChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 232 · function

```
void UNiagaraStackRoot::RefreshEmitterSummaryChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren)
```

AST · строки 232–235

```
234 Вызывает NewChildren.Add(GetOrCreateEmitterSummaryGroup(CurrentChildren))
```

<a id="sym-392076"></a>

## UNiagaraStackRoot::RefreshEmitterStatelessChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 237 · function

```
void UNiagaraStackRoot::RefreshEmitterStatelessChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 237–243

```
239 Вызывает NewChildren.Add(GetOrCreateStatelessEmitterGroup(CurrentChildren, EmitterHandleViewModel.ToSharedRef()))
240 Вызывает NewChildren.Add(GetOrCreateStatelessEmitterSpawnGroup(CurrentChildren, EmitterHandleViewModel.ToSharedRef()))
241 Вызывает NewChildren.Add(GetOrCreateStatelessEmitterSimulateGroup(CurrentChildren, EmitterHandleViewModel.ToSharedRef()))
242 Вызывает NewChildren.Add(GetOrCreateEmitterRendererGroup(CurrentChildren, FNiagaraStackRenderersOwnerStateless::CreateShared(EmitterHandleViewModel.ToSharedRef())))
```

<a id="sym-392077"></a>

## UNiagaraStackRoot::GetOrCreateSystemPropertiesGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 245 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateSystemPropertiesGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

AST · строки 245–257

```
247 Объявляет — UNiagaraStackSystemPropertiesGroup* SystemPropertiesGroup = FindCurrentChildOfType<UNiagaraStackSystemPropertiesGroup>(CurrentChildren);
248 Если (SystemPropertiesGroup == nullptr)
250   Записывает в SystemPropertiesGroup значение NewObject<UNiagaraStackSystemPropertiesGroup>(this)
251   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::System, FExecutionSubcategoryNames::Settings, GetSystemViewModel()->GetEditorData().GetStackEditorData());
254   Вызывает SystemPropertiesGroup->Initialize(RequiredEntryData)
256 Возвращает SystemPropertiesGroup
```

<a id="sym-392078"></a>

## UNiagaraStackRoot::GetOrCreateSystemUserParametersGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 259 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateSystemUserParametersGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

AST · строки 259–271

```
261 Объявляет — UNiagaraStackSystemUserParametersGroup* SystemUserParametersGroup = FindCurrentChildOfType<UNiagaraStackSystemUserParametersGroup>(CurrentChildren);
262 Если (SystemUserParametersGroup == nullptr)
264   Записывает в SystemUserParametersGroup значение NewObject<UNiagaraStackSystemUserParametersGroup>(this)
265   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::System, FExecutionSubcategoryNames::Settings, GetSystemViewModel()->GetEditorData().GetStackEditorData());
268   Вызывает SystemUserParametersGroup->Initialize(RequiredEntryData, &GetSystemViewModel()->GetSystem(), &GetSystemViewModel()->GetSystem().GetExposedParameters())
270 Возвращает SystemUserParametersGroup
```

<a id="sym-392079"></a>

## UNiagaraStackRoot::GetOrCreateSystemCommentCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 273 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateSystemCommentCollection(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

AST · строки 273–285

```
275 Объявляет — UNiagaraStackCommentCollection* CommentCollection = FindCurrentChildOfType<UNiagaraStackCommentCollection>(CurrentChildren);
276 Если (CommentCollection == nullptr)
278   Записывает в CommentCollection значение NewObject<UNiagaraStackCommentCollection>(this)
279   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), NAME_None, NAME_None, GetSystemViewModel()->GetEditorData().GetStackEditorData());
282   Вызывает CommentCollection->Initialize(RequiredEntryData)
284 Возвращает CommentCollection
```

<a id="sym-392080"></a>

## UNiagaraStackRoot::GetOrCreateEmitterPropertiesGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 287 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateEmitterPropertiesGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

AST · строки 287–299

```
289 Объявляет — UNiagaraStackEmitterPropertiesGroup* EmitterPropertiesGroup = FindCurrentChildOfType<UNiagaraStackEmitterPropertiesGroup>(CurrentChildren);
290 Если (EmitterPropertiesGroup == nullptr)
292   Записывает в EmitterPropertiesGroup значение NewObject<UNiagaraStackEmitterPropertiesGroup>(this)
293   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Emitter, FExecutionSubcategoryNames::Settings, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
296   Вызывает EmitterPropertiesGroup->Initialize(RequiredEntryData)
298 Возвращает EmitterPropertiesGroup
```

<a id="sym-392081"></a>

## UNiagaraStackRoot::GetOrCreateEmitterSummaryGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 301 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateEmitterSummaryGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

AST · строки 301–315

```
303 Объявляет — UNiagaraStackEmitterSummaryGroup* EmitterSummaryGroup = FindCurrentChildOfType<UNiagaraStackEmitterSummaryGroup>(CurrentChildren);
304 Если (EmitterSummaryGroup == nullptr)
306   Записывает в EmitterSummaryGroup значение NewObject<UNiagaraStackEmitterSummaryGroup>(this)
307   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Emitter, FExecutionSubcategoryNames::Settings, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
310   Объявляет — FText DisplayName = LOCTEXT("EmitterSummaryGroupName", "Emitter Summary");
311   Объявляет — FText Tooltip = LOCTEXT("EmitterSummaryTooltip", "Summary of parameters for this Emitter.");
312   Вызывает EmitterSummaryGroup->Initialize(RequiredEntryData, DisplayName, Tooltip, nullptr)
314 Возвращает EmitterSummaryGroup
```

<a id="sym-392082"></a>

## UNiagaraStackRoot::GetOrCreateEmitterRendererGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 317 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateEmitterRendererGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<INiagaraStackRenderersOwner> RenderersOwner)
```

AST · строки 317–330

```
319 Объявляет — UNiagaraStackRenderItemGroup* RenderGroup = FindCurrentChildOfTypeByPredicate<UNiagaraStackRenderItemGroup>(CurrentChildren, [RenderersOwner](const UNiagaraStackRenderItemGroup* CurrentChild) { return CurrentChild->GetRenderersOwner()->GetOwnerObject() == RenderersOwner->GetOwnerObject(); });
321 Если (RenderGroup == nullptr)
323   Записывает в RenderGroup значение NewObject<UNiagaraStackRenderItemGroup>(this)
324   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Render, FExecutionSubcategoryNames::Render, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
327   Вызывает RenderGroup->Initialize(RequiredEntryData, RenderersOwner)
329 Возвращает RenderGroup
```

<a id="sym-392083"></a>

## UNiagaraStackRoot::GetOrCreateEmitterRendererGroup::__anon0df6e7c90102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 320 · function

```
UNiagaraStackRoot::GetOrCreateEmitterRendererGroup::__anon0df6e7c90102(const UNiagaraStackRenderItemGroup* CurrentChild)
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — [RenderersOwner]
320 Возвращает CurrentChild->GetRenderersOwner()->GetOwnerObject() == RenderersOwner->GetOwnerObject()
```

<a id="sym-392084"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 332 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateStatelessEmitterGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 332–346

```
334 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter();
335 Объявляет — UNiagaraStackStatelessEmitterGroup* StatelessEmitterObjectGroup = FindCurrentChildOfTypeByPredicate<UNiagaraStackStatelessEmitterGroup>(CurrentChildren, [StatelessEmitter](const UNiagaraStackStatelessEmitterGroup* Group) { return Group->GetStatelessEmitter() == StatelessEmitter; });
337 Если (StatelessEmitterObjectGroup == nullptr)
339   Записывает в StatelessEmitterObjectGroup значение NewObject<UNiagaraStackStatelessEmitterGroup>(this)
340   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Emitter, FExecutionSubcategoryNames::Settings, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
343   Вызывает StatelessEmitterObjectGroup->Initialize(RequiredEntryData, StatelessEmitter)
345 Возвращает StatelessEmitterObjectGroup
```

<a id="sym-392085"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterGroup::__anon0df6e7c90202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 336 · function

```
UNiagaraStackRoot::GetOrCreateStatelessEmitterGroup::__anon0df6e7c90202(const UNiagaraStackStatelessEmitterGroup* Group)
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [StatelessEmitter]
336 Возвращает Group->GetStatelessEmitter() == StatelessEmitter
```

<a id="sym-392086"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterSpawnGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 348 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateStatelessEmitterSpawnGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 348–362

```
350 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter();
351 Объявляет — UNiagaraStackStatelessEmitterSpawnGroup* StatelessEmitterSpawnGroup = FindCurrentChildOfTypeByPredicate<UNiagaraStackStatelessEmitterSpawnGroup>(CurrentChildren, [StatelessEmitter](const UNiagaraStackStatelessEmitterSpawnGroup* Group) { return Group->GetStatelessEmitter() == StatelessEmitter; });
353 Если (StatelessEmitterSpawnGroup == nullptr)
355   Записывает в StatelessEmitterSpawnGroup значение NewObject<UNiagaraStackStatelessEmitterSpawnGroup>(this)
356   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Emitter, FExecutionSubcategoryNames::Spawn, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
359   Вызывает StatelessEmitterSpawnGroup->Initialize(RequiredEntryData, EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter())
361 Возвращает StatelessEmitterSpawnGroup
```

<a id="sym-392087"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterSpawnGroup::__anon0df6e7c90302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 352 · function

```
UNiagaraStackRoot::GetOrCreateStatelessEmitterSpawnGroup::__anon0df6e7c90302(const UNiagaraStackStatelessEmitterSpawnGroup* Group)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [StatelessEmitter]
352 Возвращает Group->GetStatelessEmitter() == StatelessEmitter
```

<a id="sym-392088"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterSimulateGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 364 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateStatelessEmitterSimulateGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 364–378

```
366 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter();
367 Объявляет — UNiagaraStackStatelessEmitterSimulateGroup* StatelessEmitterSimulateGroup = FindCurrentChildOfTypeByPredicate<UNiagaraStackStatelessEmitterSimulateGroup>(CurrentChildren, [StatelessEmitter](const UNiagaraStackStatelessEmitterSimulateGroup* Group) { return Group->GetStatelessEmitter() == StatelessEmitter; });
369 Если (StatelessEmitterSimulateGroup == nullptr)
371   Записывает в StatelessEmitterSimulateGroup значение NewObject<UNiagaraStackStatelessEmitterSimulateGroup>(this)
372   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Particle, FExecutionSubcategoryNames::Update, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
375   Вызывает StatelessEmitterSimulateGroup->Initialize(RequiredEntryData, EmitterHandleViewModel->GetEmitterHandle()->GetStatelessEmitter())
377 Возвращает StatelessEmitterSimulateGroup
```

<a id="sym-392089"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterSimulateGroup::__anon0df6e7c90402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 368 · function

```
UNiagaraStackRoot::GetOrCreateStatelessEmitterSimulateGroup::__anon0df6e7c90402(const UNiagaraStackStatelessEmitterSimulateGroup* Group)
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [StatelessEmitter]
368 Возвращает Group->GetStatelessEmitter() == StatelessEmitter
```

<a id="sym-392090"></a>

## UNiagaraStackRoot::GetCurrentScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 380 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::GetCurrentScriptGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId) const
```

AST · строки 380–385

```
382 Возвращает FindCurrentChildOfTypeByPredicate<UNiagaraStackScriptItemGroup>( CurrentChildren, [InScriptUsage, InScriptUsageId](UNiagaraStackScriptItemGroup* ScriptItemGroup) { return ScriptItemGroup->GetScriptUsage() == InScriptUsage && ScriptItemGroup->GetScriptUsageId() == InScriptUsageId; })
```

<a id="sym-392091"></a>

## UNiagaraStackRoot::GetCurrentScriptGroup::__anon0df6e7c90502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 383 · function

```
UNiagaraStackRoot::GetCurrentScriptGroup::__anon0df6e7c90502(UNiagaraStackScriptItemGroup* ScriptItemGroup)
```

Лямбда AST · строки 383–384

```
383 Захват лямбды — [InScriptUsage, InScriptUsageId]
384 Возвращает ScriptItemGroup->GetScriptUsage() == InScriptUsage && ScriptItemGroup->GetScriptUsageId() == InScriptUsageId
```

<a id="sym-392092"></a>

## UNiagaraStackRoot::CreateScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 387 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::CreateScriptGroup(TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId,UNiagaraStackEditorData & InStackEditorData,FName InExecutionCategoryName,FName InExecutionSubcategoryName,FText InDisplayName,FText InToolTip)
```

AST · строки 387–402

```
397 Объявляет — UNiagaraStackScriptItemGroup* ScriptItemGroup = NewObject<UNiagaraStackScriptItemGroup>(this);
398 Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), InExecutionCategoryName, InExecutionSubcategoryName, InStackEditorData);
400 Вызывает ScriptItemGroup->Initialize(RequiredEntryData, InDisplayName, InToolTip, InScriptViewModel, InScriptUsage, InScriptUsageId)
401 Возвращает ScriptItemGroup
```

<a id="sym-392093"></a>

## UNiagaraStackRoot::CreateEventScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 404 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::CreateEventScriptGroup(FGuid SourceEmitterId,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,FGuid InScriptUsageId,UNiagaraStackEditorData & InStackEditorData)
```

AST · строки 404–417

```
410 Объявляет — UNiagaraStackEventScriptItemGroup* EventHandlerGroup = NewObject<UNiagaraStackEventScriptItemGroup>(this);
411 Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Particle, FExecutionSubcategoryNames::Event, InStackEditorData);
414 Вызывает EventHandlerGroup->Initialize(RequiredEntryData, GetEmitterViewModel()->GetSharedScriptViewModel(), ENiagaraScriptUsage::ParticleEventScript, InScriptUsageId, SourceEmitterId)
415 Вызывает EventHandlerGroup->SetOnModifiedEventHandlers(UNiagaraStackEventScriptItemGroup::FOnModifiedEventHandlers::CreateUObject(this, &UNiagaraStackRoot::EmitterArraysChanged))
416 Возвращает EventHandlerGroup
```

<a id="sym-392094"></a>

## UNiagaraStackRoot::CreateSimulationStageScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 419 · function

```
UNiagaraStackEntry * UNiagaraStackRoot::CreateSimulationStageScriptGroup(UNiagaraSimulationStageBase * InSimulationStage,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,UNiagaraStackEditorData & InStackEditorData)
```

AST · строки 419–431

```
424 Объявляет — UNiagaraStackSimulationStageGroup* SimulationStageGroup = NewObject<UNiagaraStackSimulationStageGroup>(this);
425 Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Particle, FExecutionSubcategoryNames::SimulationStage, InStackEditorData);
428 Вызывает SimulationStageGroup->Initialize(RequiredEntryData, InScriptViewModel, InSimulationStage)
429 Вызывает SimulationStageGroup->SetOnModifiedSimulationStages(UNiagaraStackSimulationStageGroup::FOnModifiedSimulationStages::CreateUObject(this, &UNiagaraStackRoot::EmitterArraysChanged))
430 Возвращает SimulationStageGroup
```

<a id="sym-392095"></a>

## UNiagaraStackRoot::EmitterArraysChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 433 · function

```
void UNiagaraStackRoot::EmitterArraysChanged()
```

Передаёт управление RefreshChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает RefreshChildren()
```

<a id="sym-392096"></a>

## UNiagaraStackRoot::OnSummaryViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackRoot.cpp, строка 438 · function

```
void UNiagaraStackRoot::OnSummaryViewStateChanged()
```

AST · строки 438–444

```
440 Если (!IsFinalized())
442   Вызывает RefreshChildren()
```

<a id="sym-392097"></a>

## FNiagaraScriptInstanceData::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 20 · function

```
void FNiagaraScriptInstanceData::Reset()
```

AST · строки 20–24

```
22 Вызывает UsedInputs.Empty()
23 Вызывает PerInputInstanceData.Empty()
```

<a id="sym-392098"></a>

## UNiagaraStackScriptHierarchyRoot::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 26 · function

```
void UNiagaraStackScriptHierarchyRoot::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraNodeFunctionCall & InModuleNode,UNiagaraNodeFunctionCall & InInputFunctionCallNode,FString InOwnerStackItemEditorDataKey)
```

AST · строки 26–44

```
28 Вызывает checkf(ModuleNode == nullptr && OwningFunctionCallNode == nullptr, TEXT("Can not set the node more than once."))
29 Объявляет — FString InputCollectionStackEditorDataKey = FString::Printf(TEXT("%s-Inputs"), *InInputFunctionCallNode.NodeGuid.ToString(EGuidFormats::DigitsWithHyphens));
30 Вызывает Super::Initialize(InRequiredEntryData, InOwnerStackItemEditorDataKey, InputCollectionStackEditorDataKey)
31 Записывает в ModuleNode значение &InModuleNode
32 Записывает в OwningFunctionCallNode значение &InInputFunctionCallNode
33 Вызывает OwningFunctionCallNode->OnInputsChanged().AddUObject(this, &UNiagaraStackScriptHierarchyRoot::RefreshChildren)
35 Вызывает FNiagaraEditorModule::Get().OnScriptApplied().AddUObject(this, &UNiagaraStackScriptHierarchyRoot::OnScriptApplied)
37 Вызывает AddChildFilter(FOnFilterChild::CreateUObject(this, &UNiagaraStackScriptHierarchyRoot::FilterForVisibleCondition))
38 Вызывает AddChildFilter(FOnFilterChild::CreateUObject(this, &UNiagaraStackScriptHierarchyRoot::FilterForIsInlineEditConditionToggle))
39 Вызывает AddChildFilter(FOnFilterChild::CreateUObject(this, &UNiagaraStackScriptHierarchyRoot::FilterByActiveSection))
40 Вызывает AddChildFilter(FOnFilterChild::CreateUObject(this, &UNiagaraStackScriptHierarchyRoot::FilterOnlyModified))
42 Объявляет — FText LastActiveSection = GetStackEditorData().GetStackEntryActiveSection(GetStackEditorDataKey(), AllSectionName);
43 Записывает в ActiveSection значение FindSectionByName(FName(LastActiveSection.ToString()))
```

<a id="sym-392099"></a>

## UNiagaraStackScriptHierarchyRoot::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 46 · function

```
void UNiagaraStackScriptHierarchyRoot::FinalizeInternal()
```

AST · строки 46–55

```
48 Если (OwningFunctionCallNode.IsValid())
50   Вызывает OwningFunctionCallNode->OnInputsChanged().RemoveAll(this)
52 Вызывает FNiagaraEditorModule::Get().OnScriptApplied().RemoveAll(this)
54 Вызывает Super::FinalizeInternal()
```

<a id="sym-392100"></a>

## UNiagaraStackScriptHierarchyRoot::GerHierarchySectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 57 · function

```
TConstArrayView<const TObjectPtr<UHierarchySection>> UNiagaraStackScriptHierarchyRoot::GerHierarchySectionData() const
```

AST · строки 57–66

```
59 Если (OwningFunctionCallNode->GetCalledUsage() == ENiagaraScriptUsage::Module)
61   Возвращает GetScriptParameterHierarchyRoot()->GetSectionData()
64 Объявляет — static TArray<const TObjectPtr<UHierarchySection>> Dummy;
65 Возвращает Dummy
```

<a id="sym-392101"></a>

## UNiagaraStackScriptHierarchyRoot::GetActiveHierarchySection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 68 · function

```
const UHierarchySection * UNiagaraStackScriptHierarchyRoot::GetActiveHierarchySection() const
```

AST · строки 68–71

```
70 Возвращает ActiveSection.IsValid() ? ActiveSection.Get() : nullptr
```

<a id="sym-392102"></a>

## UNiagaraStackScriptHierarchyRoot::SetActiveHierarchySection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 73 · function

```
void UNiagaraStackScriptHierarchyRoot::SetActiveHierarchySection(const UHierarchySection * InActiveSection)
```

AST · строки 73–87

```
75 Записывает в ActiveSection значение InActiveSection
77 Если (ActiveSection.IsValid())
79   Вызывает GetStackEditorData().SetStackEntryActiveSection(GetStackEditorDataKey(), ActiveSection->GetSectionNameAsText())
81 Иначе
83   Вызывает GetStackEditorData().ClearStackEntryActiveSection(GetStackEditorDataKey())
86 Вызывает RefreshFilteredChildren()
```

<a id="sym-392103"></a>

## UNiagaraStackScriptHierarchyRoot::GetScriptParameterHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 89 · function

```
UHierarchyRoot * UNiagaraStackScriptHierarchyRoot::GetScriptParameterHierarchyRoot() const
```

AST · строки 89–92

```
91 Возвращает OwningFunctionCallNode->GetFunctionScriptSource()->NodeGraph->GetScriptParameterHierarchyRoot()
```

<a id="sym-392104"></a>

## UNiagaraStackScriptHierarchyRoot::SetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 94 · function

```
void UNiagaraStackScriptHierarchyRoot::SetShouldDisplayLabel(bool bInShouldDisplayLabel)
```

Выполняет присваивание bShouldDisplayLabel из bInShouldDisplayLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в bShouldDisplayLabel значение bInShouldDisplayLabel
```

<a id="sym-392105"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshInstanceData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 99 · function

```
void UNiagaraStackScriptHierarchyRoot::RefreshInstanceData()
```

AST · строки 99–173

```
101 Вызывает ScriptInstanceData.Reset()
103 Объявляет — TSet<FNiagaraVariable>& UsedInputs = ScriptInstanceData.UsedInputs;
105 Объявляет — TSet<FNiagaraVariable> HiddenVariables;
106 Объявляет — TArray<FNiagaraVariable> InputVariables;
107 Объявляет — FCompileConstantResolver ConstantResolver;
108 Если (GetEmitterViewModel().IsValid())
110   Записывает в ConstantResolver значение FCompileConstantResolver(GetEmitterViewModel()->GetEmitter(), FNiagaraStackGraphUtilities::GetOutputNodeUsage(*OwningFunctionCallNode))
112 Иначе
115   Записывает в ConstantResolver значение FCompileConstantResolver(&GetSystemViewModel()->GetSystem(), FNiagaraStackGraphUtilities::GetOutputNodeUsage(*OwningFunctionCallNode))
117 Вызывает GetStackFunctionInputs(*OwningFunctionCallNode, InputVariables, HiddenVariables, ConstantResolver, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly)
119 Вызывает UsedInputs.Append(InputVariables)
121 Объявляет — TSet<UEdGraphPin*> HiddenSwitchPins;
122 Объявляет — TArray<UEdGraphPin*> SwitchPins;
123 Вызывает FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins(*OwningFunctionCallNode, SwitchPins, HiddenSwitchPins, ConstantResolver)
125 Объявляет — TArray<FNiagaraVariable> StaticSwitchVariables;
127 Вызывает Algo::Transform(SwitchPins, UsedInputs, [](UEdGraphPin* StaticSwitchPin) { return UEdGraphSchema_Niagara::PinToNiagaraVariable(StaticSwitchPin); })
132 Вызывает Algo::Transform(HiddenSwitchPins, HiddenVariables, [](UEdGraphPin* Pin) { return UEdGraphSchema_Niagara::PinToNiagaraVariable(Pin); })
137 Объявляет — UNiagaraGraph* NiagaraGraph = OwningFunctionCallNode->GetFunctionScriptSource()->NodeGraph;
138 Объявляет — const TMap<FNiagaraVariable, TObjectPtr<UNiagaraScriptVariable>>& ScriptVariableMap = NiagaraGraph->GetAllMetaData();
140 Объявляет — auto IsInputValid = [&ScriptVariableMap](const FNiagaraVariable& InputVariable) -> bool { if (InputVariable.GetType().IsValid() == false) { return false; } if (const UNiagaraScriptVariable* MatchingScriptVariable = ScriptVariableMap.FindRef(InputVariable)) { return MatchingScriptVariable->Metadata.bInlineEditConditionToggle == false; } return false; };
155 Цикл — for(auto It(UsedInputs.CreateIterator()); It; ++It)
157   Если (!IsInputValid(*It))
159     Вызывает It.RemoveCurrent()
163 Перебор — for(const FNiagaraVariable& InputVariable : UsedInputs)
165   Объявляет — UNiagaraScriptVariable* ScriptVariable = ScriptVariableMap[InputVariable];
166   Объявляет — FNiagaraFunctionInputInstanceData& InputInstanceData = ScriptInstanceData.PerInputInstanceData.Add(ScriptVariable->Metadata.GetVariableGuid());
168   Если (HiddenVariables.Contains(InputVariable))
170     Записывает в InputInstanceData.bIsHidden значение true
```

<a id="sym-392106"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshInstanceData::__anon1ff1e73d0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 128 · function

```
UNiagaraStackScriptHierarchyRoot::RefreshInstanceData::__anon1ff1e73d0102(UEdGraphPin* StaticSwitchPin)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает UEdGraphSchema_Niagara::PinToNiagaraVariable(StaticSwitchPin)
```

<a id="sym-392107"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshInstanceData::__anon1ff1e73d0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 133 · function

```
UNiagaraStackScriptHierarchyRoot::RefreshInstanceData::__anon1ff1e73d0202(UEdGraphPin* Pin)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает UEdGraphSchema_Niagara::PinToNiagaraVariable(Pin)
```

<a id="sym-392108"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshInstanceData::__anon1ff1e73d0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 141 · function

```
bool UNiagaraStackScriptHierarchyRoot::RefreshInstanceData::__anon1ff1e73d0302(const FNiagaraVariable& InputVariable)
```

Лямбда AST · строки 141–153

```
140 Захват лямбды — [&ScriptVariableMap]
142 Если (InputVariable.GetType().IsValid() == false)
144   Возвращает false
147 Если (const UNiagaraScriptVariable* MatchingScriptVariable = ScriptVariableMap.FindRef(InputVariable))
149   Возвращает MatchingScriptVariable->Metadata.bInlineEditConditionToggle == false
152 Возвращает false
```

<a id="sym-392109"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 175 · function

```
void UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 175–304

```
177 Если (OwningFunctionCallNode->FunctionScript == nullptr)
179   Завершает вызов без значения
182 Вызывает RefreshInstanceData()
185 Объявляет — TArray<UNiagaraHierarchyScriptParameter*> AllScriptParametersInHierarchy;
186 Объявляет — TSet<FNiagaraVariable> AllNiagaraVariablesInHierarchy;
187 Объявляет — TSet<FNiagaraVariable> LeftoverInputs;
188 Вызывает GetScriptParameterHierarchyRoot()->GetChildrenOfType(AllScriptParametersInHierarchy, true)
190 Вызывает AllNiagaraVariablesInHierarchy.Reserve(AllScriptParametersInHierarchy.Num())
191 Вызывает Algo::Transform(AllScriptParametersInHierarchy, AllNiagaraVariablesInHierarchy, [this](UNiagaraHierarchyScriptParameter* ScriptParameter) { if(UNiagaraScriptVariable* ScriptVariable = ScriptParameter->GetScriptVariable()) { return ScriptVariable->Variable; } UE_LOGFMT(LogNiagaraEditor, Verbose, "Invalid hierarchy script parameter encountered. A refresh to the hierarchy script data of script {0} should fix this. Skipping for now.", OwningFunctionCallNode->FunctionScript->GetPathName()); return FNiagaraVariable(); })
203 Вызывает AllNiagaraVariablesInHierarchy.Remove(FNiagaraVariable())
205 Перебор — for(const FNiagaraVariable& UsedInput : ScriptInstanceData.UsedInputs)
207   Если (AllNiagaraVariablesInHierarchy.Contains(UsedInput) == false)
209     Вызывает LeftoverInputs.Add(UsedInput)
213 Перебор — for(const UHierarchyElement* ChildElement : GetScriptParameterHierarchyRoot()->GetChildren())
215   Если (const UNiagaraHierarchyScriptParameter* HierarchyParameter = Cast<UNiagaraHierarchyScriptParameter>(ChildElement))
217     Объявляет — TOptional<FNiagaraVariable> InputVariableCandidate = HierarchyParameter->GetVariable();
219     Если (InputVariableCandidate.IsSet() == false)
221       Переходит к следующей итерации — continue;
224     Объявляет — FNiagaraVariable InputVariable = InputVariableCandidate.GetValue();
227     Если (ScriptInstanceData.UsedInputs.Contains(InputVariable) == false)
229       Переходит к следующей итерации — continue;
232     Объявляет — UNiagaraStackFunctionInput* InputChild = FindCurrentChildOfTypeByPredicate<UNiagaraStackFunctionInput>(CurrentChildren, [&](UNiagaraStackFunctionInput* CurrentInput) { return CurrentInput->GetInputParameterHandle() == FNiagaraParameterHandle(InputVariable.GetName()) && CurrentInput->GetInputType() == InputVariable.GetType() && &CurrentInput->GetInputFunctionCallNode() == OwningFunctionCallNode; });
237     Если (InputChild == nullptr)
239       Объявляет — EStackParameterBehavior Behavior = HierarchyParameter->GetScriptVariable()->GetIsStaticSwitch() ? EStackParameterBehavior::Static : EStackParameterBehavior::Dynamic;
240       Записывает в InputChild значение NewObject<UNiagaraStackFunctionInput>(this)
241       Вызывает InputChild->Initialize(CreateDefaultChildRequiredData(), *ModuleNode, *OwningFunctionCallNode.Get(), InputVariable.GetName(), InputVariable.GetType(), Behavior, GetOwnerStackItemEditorDataKey())
245     Вызывает InputChild->SetScriptInstanceData(ScriptInstanceData)
246     Объявляет — FGuid VariableGuid = HierarchyParameter->GetScriptVariable()->Metadata.GetVariableGuid();
247     Вызывает InputChild->SetIsHidden(ScriptInstanceData.PerInputInstanceData[VariableGuid].bIsHidden)
249     Вызывает NewChildren.AddUnique(InputChild)
252   Если (const UHierarchyCategory* HierarchyCategory = Cast<UHierarchyCategory>(ChildElement))
255     Объявляет — UNiagaraStackScriptHierarchyCategory* StackCategory = FindCurrentChildOfTypeByPredicate<UNiagaraStackScriptHierarchyCategory>(CurrentChildren, [&](UNiagaraStackScriptHierarchyCategory* CurrentCategory) { return CurrentCategory->GetHierarchyCategory() == ChildElement; });
258     Если (StackCategory == nullptr)
261       Записывает в StackCategory значение NewObject<UNiagaraStackScriptHierarchyCategory>(this)
262       Вызывает StackCategory->SetOwningModuleNode(GetOwningModuleNode())
263       Вызывает StackCategory->SetOwningFunctionCallNode(GetOwningFunctionCallNode())
264       Вызывает StackCategory->SetScriptInstanceData(ScriptInstanceData)
265       Объявляет — FString InputCategoryStackEditorDataKey = FString::Printf(TEXT("%s-InputCategory-%s"), *OwningFunctionCallNode->NodeGuid.ToString(EGuidFormats::DigitsWithHyphens), *HierarchyCategory->ToString());
266       Вызывает StackCategory->Initialize(CreateDefaultChildRequiredData(), *HierarchyCategory, GetOwnerStackItemEditorDataKey(), InputCategoryStackEditorDataKey)
269     Вызывает StackCategory->SetScriptInstanceData(ScriptInstanceData)
271     Вызывает NewChildren.AddUnique(StackCategory)
275 Перебор — for(FNiagaraVariable LeftoverInput : LeftoverInputs)
277   Если (ScriptInstanceData.UsedInputs.Contains(LeftoverInput) == false)
279     Переходит к следующей итерации — continue;
282   Объявляет — UNiagaraScriptVariable* ScriptVariable = GetOwningFunctionCallNode().GetCalledGraph()->GetScriptVariable(LeftoverInput);
283   Объявляет — UNiagaraStackFunctionInput* InputChild = FindCurrentChildOfTypeByPredicate<UNiagaraStackFunctionInput>(CurrentChildren, [&](UNiagaraStackFunctionInput* CurrentInput) { return CurrentInput->GetInputParameterHandle() == FNiagaraParameterHandle(LeftoverInput.GetName()) && CurrentInput->GetInputType() == LeftoverInput.GetType() && &CurrentInput->GetInputFunctionCallNode() == OwningFunctionCallNode; });
288   Если (InputChild == nullptr)
290     Объявляет — EStackParameterBehavior Behavior = ScriptVariable->GetIsStaticSwitch() ? EStackParameterBehavior::Static : EStackParameterBehavior::Dynamic;
291     Записывает в InputChild значение NewObject<UNiagaraStackFunctionInput>(this)
292     Вызывает InputChild->SetScriptInstanceData(ScriptInstanceData)
293     Вызывает InputChild->Initialize(CreateDefaultChildRequiredData(), *ModuleNode, *OwningFunctionCallNode.Get(), LeftoverInput.GetName(), LeftoverInput.GetType(), Behavior, GetOwnerStackItemEditorDataKey())
297   Объявляет — FGuid VariableGuid = ScriptVariable->Metadata.GetVariableGuid();
298   Если (ScriptInstanceData.PerInputInstanceData.Contains(VariableGuid))
300     Вызывает InputChild->SetIsHidden(ScriptInstanceData.PerInputInstanceData[VariableGuid].bIsHidden)
302   Вызывает NewChildren.AddUnique(InputChild)
```

<a id="sym-392110"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 192 · function

```
UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0402(UNiagaraHierarchyScriptParameter* ScriptParameter)
```

Лямбда AST · строки 192–200

```
191 Захват лямбды — [this]
193 Если (UNiagaraScriptVariable* ScriptVariable = ScriptParameter->GetScriptVariable())
195   Возвращает ScriptVariable->Variable
198 Вызывает UE_LOGFMT(LogNiagaraEditor, Verbose, "Invalid hierarchy script parameter encountered. A refresh to the hierarchy script data of script {0} should fix this. Skipping for now.", OwningFunctionCallNode->FunctionScript->GetPathName())
199 Возвращает FNiagaraVariable()
```

<a id="sym-392111"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 233 · function

```
UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0502(UNiagaraStackFunctionInput* CurrentInput)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&]
234 Возвращает CurrentInput->GetInputParameterHandle() == FNiagaraParameterHandle(InputVariable.GetName()) && CurrentInput->GetInputType() == InputVariable.GetType() && &CurrentInput->GetInputFunctionCallNode() == OwningFunctionCallNode
```

<a id="sym-392112"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 256 · function

```
UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0602(UNiagaraStackScriptHierarchyCategory* CurrentCategory)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [&]
256 Возвращает CurrentCategory->GetHierarchyCategory() == ChildElement
```

<a id="sym-392113"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 284 · function

```
UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal::__anon1ff1e73d0702(UNiagaraStackFunctionInput* CurrentInput)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&]
285 Возвращает CurrentInput->GetInputParameterHandle() == FNiagaraParameterHandle(LeftoverInput.GetName()) && CurrentInput->GetInputType() == LeftoverInput.GetType() && &CurrentInput->GetInputFunctionCallNode() == OwningFunctionCallNode
```

<a id="sym-392114"></a>

## UNiagaraStackScriptHierarchyRoot::FindSectionByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 306 · function

```
const UHierarchySection * UNiagaraStackScriptHierarchyRoot::FindSectionByName(FName SectionName)
```

AST · строки 306–319

```
308 Объявляет — const TObjectPtr<UHierarchySection>* FoundSection = GerHierarchySectionData().FindByPredicate([SectionName](const UHierarchySection* SectionCandidate) { return SectionCandidate->GetSectionName() == SectionName; });
313 Если (FoundSection == nullptr)
315   Возвращает nullptr
318 Возвращает *FoundSection
```

<a id="sym-392115"></a>

## UNiagaraStackScriptHierarchyRoot::FindSectionByName::__anon1ff1e73d0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 309 · function

```
UNiagaraStackScriptHierarchyRoot::FindSectionByName::__anon1ff1e73d0802(const UHierarchySection* SectionCandidate)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [SectionName]
310 Возвращает SectionCandidate->GetSectionName() == SectionName
```

<a id="sym-392116"></a>

## UNiagaraStackScriptHierarchyRoot::FilterByActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 321 · function

```
bool UNiagaraStackScriptHierarchyRoot::FilterByActiveSection(const UNiagaraStackEntry & Child) const
```

AST · строки 321–339

```
323 Если (ActiveSection.IsValid() == false)
325   Возвращает true
328 Если (const UNiagaraStackScriptHierarchyCategory* StackHierarchyCategory = Cast<UNiagaraStackScriptHierarchyCategory>(&Child))
330   Объявляет — const UHierarchyCategory* HierarchyCategory = StackHierarchyCategory->GetHierarchyCategory();
331   Объявляет — const FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = HierarchyCategory->FindMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
332   Если (SectionAssociation && SectionAssociation->Section == ActiveSection)
334     Возвращает true
338 Возвращает false
```

<a id="sym-392117"></a>

## UNiagaraStackScriptHierarchyRoot::FilterForVisibleCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 341 · function

```
bool UNiagaraStackScriptHierarchyRoot::FilterForVisibleCondition(const UNiagaraStackEntry & Child) const
```

AST · строки 341–345

```
343 Объявляет — const UNiagaraStackFunctionInput* StackFunctionInputChild = Cast<UNiagaraStackFunctionInput>(&Child);
344 Возвращает StackFunctionInputChild == nullptr || StackFunctionInputChild->GetShouldPassFilterForVisibleCondition()
```

<a id="sym-392118"></a>

## UNiagaraStackScriptHierarchyRoot::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 347 · function

```
bool UNiagaraStackScriptHierarchyRoot::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

AST · строки 347–361

```
349 Если (GetStackEditorData().GetShowOnlyModified() == false)
351   Возвращает true
354 Объявляет — const UNiagaraStackFunctionInput* FunctionInput = Cast<UNiagaraStackFunctionInput>(&Child);
355 Если (FunctionInput == nullptr || FunctionInput->CanReset() || FunctionInput->HasAnyResettableChildrenInputs())
357   Возвращает true
360 Возвращает false
```

<a id="sym-392119"></a>

## UNiagaraStackScriptHierarchyRoot::FilterForIsInlineEditConditionToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 363 · function

```
bool UNiagaraStackScriptHierarchyRoot::FilterForIsInlineEditConditionToggle(const UNiagaraStackEntry & Child) const
```

AST · строки 363–367

```
365 Объявляет — const UNiagaraStackFunctionInput* StackFunctionInputChild = Cast<UNiagaraStackFunctionInput>(&Child);
366 Возвращает StackFunctionInputChild == nullptr || StackFunctionInputChild->GetIsInlineEditConditionToggle() == false
```

<a id="sym-392120"></a>

## UNiagaraStackScriptHierarchyRoot::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 369 · function

```
bool UNiagaraStackScriptHierarchyRoot::GetCanExpand() const
```

AST · строки 369–372

```
371 Возвращает bShouldDisplayLabel
```

<a id="sym-392121"></a>

## UNiagaraStackScriptHierarchyRoot::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 374 · function

```
bool UNiagaraStackScriptHierarchyRoot::GetShouldShowInStack() const
```

AST · строки 374–377

```
376 Возвращает GerHierarchySectionData().Num() > 0 || bShouldDisplayLabel
```

<a id="sym-392122"></a>

## UNiagaraStackScriptHierarchyRoot::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 379 · function

```
int32 UNiagaraStackScriptHierarchyRoot::GetChildIndentLevel() const
```

Возвращает результат GetIndentLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает GetIndentLevel()
```

<a id="sym-392123"></a>

## UNiagaraStackScriptHierarchyRoot::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 384 · function

```
void UNiagaraStackScriptHierarchyRoot::OnScriptApplied(UNiagaraScript * NiagaraScript,FGuid Guid)
```

AST · строки 384–390

```
386 Если (OwningFunctionCallNode->FunctionScript == NiagaraScript)
388   Вызывает RefreshChildren()
```

<a id="sym-392124"></a>

## UNiagaraStackScriptHierarchyRoot::GetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 392 · function

```
bool UNiagaraStackScriptHierarchyRoot::GetShouldDisplayLabel() const
```

AST · строки 392–395

```
394 Возвращает bShouldDisplayLabel
```

<a id="sym-392125"></a>

## UNiagaraStackScriptHierarchyRoot::ToClipboardFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 397 · function

```
void UNiagaraStackScriptHierarchyRoot::ToClipboardFunctionInputs(UObject * InOuter,TArray<const UNiagaraClipboardFunctionInput * > & OutClipboardFunctionInputs) const
```

AST · строки 397–429

```
399 Объявляет — TArray<UNiagaraStackScriptHierarchyCategory*> Categories;
400 Вызывает GetUnfilteredChildrenOfType(Categories, true)
402 Перебор — for (UNiagaraStackScriptHierarchyCategory* Category : Categories)
404   Объявляет — TArray<UNiagaraStackFunctionInput*> Inputs;
405   Вызывает Category->GetUnfilteredChildrenOfType(Inputs, false)
407   Перебор — for (UNiagaraStackFunctionInput* Input : Inputs)
409     Объявляет — const UNiagaraClipboardFunctionInput* ClipboardFunctionInput = Input->ToClipboardFunctionInput(InOuter);
411     Если (ClipboardFunctionInput)
413       Вызывает OutClipboardFunctionInputs.Add(ClipboardFunctionInput)
418 Объявляет — TArray<UNiagaraStackFunctionInput*> Inputs;
419 Вызывает GetUnfilteredChildrenOfType(Inputs, false)
420 Перебор — for (UNiagaraStackFunctionInput* Input : Inputs)
422   Объявляет — const UNiagaraClipboardFunctionInput* ClipboardFunctionInput = Input->ToClipboardFunctionInput(InOuter);
424   Если (ClipboardFunctionInput)
426     Вызывает OutClipboardFunctionInputs.Add(ClipboardFunctionInput)
```

<a id="sym-392126"></a>

## UNiagaraStackScriptHierarchyRoot::SetValuesFromClipboardFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 431 · function

```
void UNiagaraStackScriptHierarchyRoot::SetValuesFromClipboardFunctionInputs(const TArray<const UNiagaraClipboardFunctionInput * > & ClipboardFunctionInputs)
```

AST · строки 431–510

```
438 Объявляет — auto GetChildInputsWithMatchingOwner = [this](TArray<UNiagaraStackFunctionInput*>& OutMatchingInputs) { TArray<UNiagaraStackFunctionInput*> AllInputs; GetUnfilteredChildrenOfType(AllInputs, true); for (UNiagaraStackFunctionInput* Input : AllInputs) { if (&Input->GetInputFunctionCallNode() == OwningFunctionCallNode.Get()) { OutMatchingInputs.Add(Input); } } };
450 Объявляет — TArray<UNiagaraStackFunctionInput*> StackFunctionInputs;
451 Вызывает GetChildInputsWithMatchingOwner(StackFunctionInputs)
459 Перебор — for (const UNiagaraClipboardFunctionInput* ClipboardFunctionInput : ClipboardFunctionInputs)
461   Объявляет — bool bInputSetAsSwitch = false;
462   Перебор — for (UNiagaraStackFunctionInput* StackFunctionInput : StackFunctionInputs)
464     Если (StackFunctionInput->IsStaticParameter() && StackFunctionInput->GetInputParameterHandle().GetName() == ClipboardFunctionInput->InputName && StackFunctionInput->GetInputType() == ClipboardFunctionInput->InputType)
468       Если (ClipboardFunctionInput->ValueMode == ENiagaraClipboardFunctionInputValueMode::ResetToDefault)
470         Вызывает StackFunctionInput->Reset()
472       Иначе
474         Вызывает StackFunctionInput->PasteFunctionInput(ClipboardFunctionInput)
477       Записывает в bInputSetAsSwitch значение true
478       Выходит из ближайшего цикла или switch — break;
482   Если (bInputSetAsSwitch)
484     Вызывает RefreshChildren()
485     Вызывает StackFunctionInputs.Empty()
486     Вызывает GetChildInputsWithMatchingOwner(StackFunctionInputs)
490 Перебор — for (const UNiagaraClipboardFunctionInput* ClipboardFunctionInput : ClipboardFunctionInputs)
493   Перебор — for (UNiagaraStackFunctionInput* StackFunctionInput : StackFunctionInputs)
495     Если (StackFunctionInput->IsStaticParameter() == false && StackFunctionInput->GetInputParameterHandle().GetName() == ClipboardFunctionInput->InputName && StackFunctionInput->GetInputType() == ClipboardFunctionInput->InputType)
499       Если (ClipboardFunctionInput->ValueMode == ENiagaraClipboardFunctionInputValueMode::ResetToDefault)
501         Вызывает StackFunctionInput->Reset()
503       Иначе
505         Вызывает StackFunctionInput->PasteFunctionInput(ClipboardFunctionInput)
```

<a id="sym-392127"></a>

## UNiagaraStackScriptHierarchyRoot::SetValuesFromClipboardFunctionInputs::__anon1ff1e73d0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 439 · function

```
UNiagaraStackScriptHierarchyRoot::SetValuesFromClipboardFunctionInputs::__anon1ff1e73d0902(TArray<UNiagaraStackFunctionInput*>& OutMatchingInputs)
```

Лямбда AST · строки 439–449

```
438 Захват лямбды — [this]
440 Объявляет — TArray<UNiagaraStackFunctionInput*> AllInputs;
441 Вызывает GetUnfilteredChildrenOfType(AllInputs, true)
442 Перебор — for (UNiagaraStackFunctionInput* Input : AllInputs)
444   Если (&Input->GetInputFunctionCallNode() == OwningFunctionCallNode.Get())
446     Вызывает OutMatchingInputs.Add(Input)
```

<a id="sym-392128"></a>

## UNiagaraStackScriptHierarchyRoot::GetChildInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 512 · function

```
void UNiagaraStackScriptHierarchyRoot::GetChildInputs(TArray<UNiagaraStackFunctionInput * > & OutInputs) const
```

AST · строки 512–534

```
514 Объявляет — TArray<UNiagaraStackScriptHierarchyCategory*> Categories;
515 Вызывает GetUnfilteredChildrenOfType(Categories, true)
517 Перебор — for (UNiagaraStackScriptHierarchyCategory* Category : Categories)
519   Объявляет — TArray<UNiagaraStackFunctionInput*> Inputs;
520   Вызывает Category->GetUnfilteredChildrenOfType(Inputs, false)
522   Перебор — for (UNiagaraStackFunctionInput* Input : Inputs)
524     Вызывает OutInputs.Add(Input)
528 Объявляет — TArray<UNiagaraStackFunctionInput*> Inputs;
529 Вызывает GetUnfilteredChildrenOfType(Inputs, false)
530 Перебор — for (UNiagaraStackFunctionInput* Input : Inputs)
532   Вызывает OutInputs.Add(Input)
```

<a id="sym-392129"></a>

## UNiagaraStackScriptHierarchyRoot::GetInlineParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 536 · function

```
TArray<UNiagaraStackFunctionInput * > UNiagaraStackScriptHierarchyRoot::GetInlineParameters() const
```

AST · строки 536–567

```
538 Объявляет — TArray<UNiagaraStackFunctionInput*> Result;
540 Объявляет — TArray<UNiagaraStackScriptHierarchyCategory*> Categories;
541 Вызывает GetFilteredChildrenOfType(Categories, true)
543 Перебор — for (UNiagaraStackScriptHierarchyCategory* Category : Categories)
545   Объявляет — TArray<UNiagaraStackFunctionInput*> Inputs;
546   Вызывает Category->GetFilteredChildrenOfType(Inputs, false)
548   Перебор — for (UNiagaraStackFunctionInput* Input : Inputs)
550     Вызывает Result.Add(Input)
554 Объявляет — TArray<UNiagaraStackFunctionInput*> Inputs;
555 Вызывает GetFilteredChildrenOfType(Inputs, false)
556 Перебор — for (UNiagaraStackFunctionInput* Input : Inputs)
558   Вызывает Result.Add(Input)
561 Вызывает Result.RemoveAll([](UNiagaraStackFunctionInput* RemovalCandidate) { return RemovalCandidate->ShouldDisplayInline() == false; })
566 Возвращает Result
```

<a id="sym-392130"></a>

## UNiagaraStackScriptHierarchyRoot::GetInlineParameters::__anon1ff1e73d0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.cpp, строка 562 · function

```
UNiagaraStackScriptHierarchyRoot::GetInlineParameters::__anon1ff1e73d0a02(UNiagaraStackFunctionInput* RemovalCandidate)
```

Лямбда AST · строки 562–564

```
561 Захват лямбды — []
563 Возвращает RemovalCandidate->ShouldDisplayInline() == false
```

<a id="sym-392131"></a>

## FScriptGroupAddAction::CreateAssetModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 79 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateAssetModuleAction(FAssetData AssetData)
```

AST · строки 79–113

```
81 Объявляет — FText Category;
82 Вызывает AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, Category), Category)
83 Если (Category.IsEmptyOrWhitespace())
85   Записывает в Category значение LOCTEXT("ModuleNotCategorized", "Uncategorized Modules")
88 Объявляет — FText AssetDescription;
89 Вызывает AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, Description), AssetDescription)
91 Объявляет — FText Keywords;
92 Вызывает AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, Keywords), Keywords)
94 Объявляет — bool bIsInLibrary = FNiagaraEditorUtilities::IsScriptAssetInLibrary(AssetData);
95 Объявляет — TTuple<EScriptSource, FText> Source = FNiagaraEditorUtilities::GetScriptSource(AssetData);
97 Объявляет — bool bSuggested = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, bSuggested));
98 Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
99 Вызывает FavoritesActionData.ActionIdentifier.Names.Add(FName(AssetData.GetObjectPathString()))
100 Записывает в FavoritesActionData.bFavoriteByDefault значение bSuggested
102 Объявляет — FCreationArguments CreationArguments;
103 Записывает в CreationArguments.ModuleAssetData значение AssetData
104 Записывает в CreationArguments.DisplayName значение FNiagaraEditorUtilities::FormatScriptName(AssetData.AssetName, bIsInLibrary)
105 Записывает в CreationArguments.Categories значение { Category.ToString() }
106 Записывает в CreationArguments.Description значение FNiagaraEditorUtilities::FormatScriptDescription(AssetDescription, AssetData.GetSoftObjectPath(), bIsInLibrary)
107 Записывает в CreationArguments.Keywords значение Keywords
108 Записывает в CreationArguments.SourceData значение FNiagaraActionSourceData(Source.Key, Source.Value, true)
109 Записывает в CreationArguments.FavoritesActionData значение FavoritesActionData
110 Записывает в CreationArguments.bIsInLibrary значение bIsInLibrary
111 Записывает в CreationArguments.PreviewMoviePath значение FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath(AssetData)
112 Возвращает MakeShareable(new FScriptGroupAddAction(CreationArguments))
```

<a id="sym-392132"></a>

## FScriptGroupAddAction::CreateModuleActionFromScratchPadScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 115 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateModuleActionFromScratchPadScript(UNiagaraScript * ModuleScript)
```

AST · строки 115–149

```
117 Объявляет — FVersionedNiagaraScriptData* ScriptData = ModuleScript->GetLatestScriptData();
118 Объявляет — FText Category = ScriptData->Category;
119 Если (Category.IsEmptyOrWhitespace())
121   Записывает в Category значение LOCTEXT("ModuleNotCategorized", "Uncategorized Modules")
125 Объявляет — bool bIsInLibrary = true;
126 Объявляет — FText DisplayName = FNiagaraEditorUtilities::FormatScriptName(ModuleScript->GetFName(), bIsInLibrary);
127 Объявляет — FText Description = FNiagaraEditorUtilities::FormatScriptDescription(ScriptData->Description, FSoftObjectPath(ModuleScript), bIsInLibrary);
128 Объявляет — FText Keywords = ScriptData->Keywords;
130 Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
131 Вызывает FavoritesActionData.ActionIdentifier.Names.Add(FName(GetPathNameSafe(ModuleScript)))
132 Записывает в FavoritesActionData.bFavoriteByDefault значение ScriptData->bSuggested
134 Объявляет — TOptional<FSoftObjectPath> PreviewMoviePath = FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath(FAssetData(ModuleScript));
136 Объявляет — FNiagaraActionSourceData SourceData(EScriptSource::Niagara, FText::FromString("Scratch Pad"), true);
138 Объявляет — FCreationArguments CreationArguments;
139 Записывает в CreationArguments.ModuleScript значение ModuleScript
140 Записывает в CreationArguments.DisplayName значение DisplayName
141 Записывает в CreationArguments.Categories значение { Category.ToString() }
142 Записывает в CreationArguments.FavoritesActionData значение FavoritesActionData
143 Записывает в CreationArguments.PreviewMoviePath значение PreviewMoviePath
144 Записывает в CreationArguments.SourceData значение SourceData
145 Записывает в CreationArguments.bIsInLibrary значение bIsInLibrary
146 Записывает в CreationArguments.Description значение Description
147 Записывает в CreationArguments.Keywords значение Keywords
148 Возвращает MakeShareable(new FScriptGroupAddAction(CreationArguments))
```

<a id="sym-392133"></a>

## FScriptGroupAddAction::CreateSetExistingParameterModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 151 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateSetExistingParameterModuleAction(FNiagaraVariable ParameterVariable)
```

AST · строки 151–168

```
153 Объявляет — FText Category = LOCTEXT("ExistingParameterModuleCategory", "Set Specific Parameters");
155 Объявляет — FText DisplayName = FText::FromName(ParameterVariable.GetName());
156 Объявляет — FText AttributeDescription = FNiagaraConstants::GetAttributeDescription(ParameterVariable);
157 Объявляет — FText Description = FText::Format(LOCTEXT("ExistingParameterModuleDescriptoinFormat", "Description: Set the parameter {0}. {1}"), FText::FromName(ParameterVariable.GetName()), AttributeDescription);
159 Объявляет — FCreationArguments CreationArguments;
160 Записывает в CreationArguments.DisplayName значение DisplayName
161 Записывает в CreationArguments.Description значение Description
162 Записывает в CreationArguments.Categories значение { Category.ToString() }
163 Записывает в CreationArguments.bIsInLibrary значение true
164 Записывает в CreationArguments.ModuleParameterVariable значение ParameterVariable
165 Записывает в CreationArguments.bRenameParameterOnAdd значение false
166 Записывает в CreationArguments.SpecificActionType значение ESpecificActionType::NewSetSpecificParameters
167 Возвращает MakeShareable(new FScriptGroupAddAction(CreationArguments))
```

<a id="sym-392134"></a>

## FScriptGroupAddAction::CreateNewParameterModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 170 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateNewParameterModuleAction(FName NewParameterNamespace,FNiagaraTypeDefinition NewParameterType)
```

AST · строки 170–187

```
172 Объявляет — FText Category = LOCTEXT("NewParameterModuleCategory", "Create New Parameter");
173 Объявляет — FText DisplayName = NewParameterType.GetNameText();
174 Объявляет — FText Description = FText::Format(LOCTEXT("NewParameterModuleDescriptionFormat", "Description: Create a new {0} parameter."), DisplayName);
176 Объявляет — FNiagaraParameterHandle NewParameterHandle(NewParameterNamespace, *(TEXT("New") + NewParameterType.GetName()));
177 Объявляет — FNiagaraVariable NewParameter(NewParameterType, NewParameterHandle.GetParameterHandleString());
179 Объявляет — FCreationArguments CreationArguments;
180 Записывает в CreationArguments.DisplayName значение DisplayName
181 Записывает в CreationArguments.Description значение Description
182 Записывает в CreationArguments.Categories значение { Category.ToString() }
183 Записывает в CreationArguments.bIsInLibrary значение true
184 Записывает в CreationArguments.bRenameParameterOnAdd значение true
185 Записывает в CreationArguments.ModuleParameterVariable значение NewParameter
186 Возвращает MakeShareable(new FScriptGroupAddAction(CreationArguments))
```

<a id="sym-392135"></a>

## FScriptGroupAddAction::CreateNewScratchModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 189 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateNewScratchModuleAction()
```

AST · строки 189–205

```
191 Объявляет — FText DisplayName = LOCTEXT("NewScratchModuleName", "New Scratch Pad Module");
192 Объявляет — FText Description = LOCTEXT("NewScratchModuleDescription", "Description: Create a new scratch pad module.");
194 Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
195 Вызывает FavoritesActionData.ActionIdentifier.Names.Add(FName(DisplayName.ToString()))
196 Записывает в FavoritesActionData.bFavoriteByDefault значение true
198 Объявляет — FCreationArguments CreationArguments;
199 Записывает в CreationArguments.DisplayName значение DisplayName
200 Записывает в CreationArguments.Description значение Description
201 Записывает в CreationArguments.bIsInLibrary значение true
202 Записывает в CreationArguments.SpecificActionType значение ESpecificActionType::NewScratchModule
203 Записывает в CreationArguments.FavoritesActionData значение FavoritesActionData
204 Возвращает MakeShareable(new FScriptGroupAddAction(CreationArguments))
```

<a id="sym-392136"></a>

## FScriptGroupAddAction::CreateNewSetSpecificModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 207 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateNewSetSpecificModuleAction()
```

AST · строки 207–223

```
209 Объявляет — FText DisplayName = LOCTEXT("NewSetSpecificModuleName", "Set new or existing parameter directly");
210 Объявляет — FText Description = LOCTEXT("NewSetSpecificModuleDescription", "Description: Create a new module that can set new or existing parameters directly.");
212 Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
213 Вызывает FavoritesActionData.ActionIdentifier.Names.Add(FName(DisplayName.ToString()))
214 Записывает в FavoritesActionData.bFavoriteByDefault значение true
216 Объявляет — FCreationArguments CreationArguments;
217 Записывает в CreationArguments.DisplayName значение DisplayName
218 Записывает в CreationArguments.Description значение Description
219 Записывает в CreationArguments.bIsInLibrary значение true
220 Записывает в CreationArguments.SpecificActionType значение ESpecificActionType::NewSetSpecificParameters
221 Записывает в CreationArguments.FavoritesActionData значение FavoritesActionData
222 Возвращает MakeShareable(new FScriptGroupAddAction(CreationArguments))
```

<a id="sym-392137"></a>

## FScriptGroupAddAction::CreateWizardAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 225 · function

```
TSharedRef<FScriptGroupAddAction> FScriptGroupAddAction::CreateWizardAction(const FModuleWizardGenerator::FAction & Action)
```

AST · строки 225–242

```
227 Объявляет — FNiagaraFavoritesActionData FavoritesActionData;
228 Вызывает FavoritesActionData.ActionIdentifier.Names.Add(Action.WizardModel->GetIdentifier())
229 Записывает в FavoritesActionData.bFavoriteByDefault значение Action.bSuggestedAction
231 Объявляет — FCreationArguments CreationArguments;
232 Записывает в CreationArguments.DisplayName значение Action.DisplayName
233 Записывает в CreationArguments.Description значение Action.Description
234 Записывает в CreationArguments.Keywords значение Action.Keywords
235 Записывает в CreationArguments.bIsInLibrary значение true
236 Записывает в CreationArguments.ModuleWizardModel значение Action.WizardModel
237 Записывает в CreationArguments.SpecificActionType значение ESpecificActionType::ModuleWizard
238 Записывает в CreationArguments.FavoritesActionData значение FavoritesActionData
240 Объявляет — TSharedRef<FScriptGroupAddAction> AddAction = MakeShareable(new FScriptGroupAddAction( CreationArguments));
241 Возвращает AddAction
```

<a id="sym-392138"></a>

## FScriptGroupAddAction::GetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 244 · function

```
TArray<FString> FScriptGroupAddAction::GetCategories() const
```

AST · строки 244–247

```
246 Возвращает Categories
```

<a id="sym-392139"></a>

## FScriptGroupAddAction::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 249 · function

```
FText FScriptGroupAddAction::GetDisplayName() const
```

AST · строки 249–252

```
251 Возвращает DisplayName
```

<a id="sym-392140"></a>

## FScriptGroupAddAction::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 254 · function

```
FText FScriptGroupAddAction::GetDescription() const
```

AST · строки 254–257

```
256 Возвращает Description
```

<a id="sym-392141"></a>

## FScriptGroupAddAction::GetKeywords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 259 · function

```
FText FScriptGroupAddAction::GetKeywords() const
```

AST · строки 259–262

```
261 Возвращает Keywords
```

<a id="sym-392142"></a>

## FScriptGroupAddAction::GetFavoritesData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 264 · function

```
TOptional<FNiagaraFavoritesActionData> FScriptGroupAddAction::GetFavoritesData() const
```

AST · строки 264–267

```
266 Возвращает FavoritesData
```

<a id="sym-392143"></a>

## FScriptGroupAddAction::GetPreviewMoviePath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 269 · function

```
TOptional<FSoftObjectPath> FScriptGroupAddAction::GetPreviewMoviePath() const
```

AST · строки 269–272

```
271 Возвращает PreviewMoviePath
```

<a id="sym-392144"></a>

## FScriptGroupAddAction::IsInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 274 · function

```
bool FScriptGroupAddAction::IsInLibrary() const
```

AST · строки 274–277

```
276 Возвращает bIsInLibrary
```

<a id="sym-392145"></a>

## FScriptGroupAddAction::GetSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 279 · function

```
FNiagaraActionSourceData FScriptGroupAddAction::GetSourceData() const
```

AST · строки 279–282

```
281 Возвращает SourceData
```

<a id="sym-392146"></a>

## FScriptGroupAddAction::GetModuleParameterVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 284 · function

```
const FNiagaraVariable & FScriptGroupAddAction::GetModuleParameterVariable() const
```

Границы Ctags · строки 284–287

```
286 Возвращает ModuleParameterVariable
```

<a id="sym-392147"></a>

## FScriptGroupAddAction::GetRenameParameterOnAdd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 289 · function

```
bool FScriptGroupAddAction::GetRenameParameterOnAdd() const
```

AST · строки 289–292

```
291 Возвращает bRenameParameterOnAdd
```

<a id="sym-392148"></a>

## FScriptGroupAddAction::GetModuleAssetData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 294 · function

```
const FAssetData & FScriptGroupAddAction::GetModuleAssetData() const
```

Границы Ctags · строки 294–297

```
296 Возвращает ModuleAssetData
```

<a id="sym-392149"></a>

## FScriptGroupAddAction::GetModuleScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 299 · function

```
UNiagaraScript * FScriptGroupAddAction::GetModuleScript() const
```

AST · строки 299–302

```
301 Возвращает ModuleScript
```

<a id="sym-392150"></a>

## FScriptGroupAddAction::IsNewScratchModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 304 · function

```
bool FScriptGroupAddAction::IsNewScratchModuleAction() const
```

AST · строки 304–307

```
306 Возвращает SpecificActionType.IsSet() && SpecificActionType.GetValue() == ESpecificActionType::NewScratchModule
```

<a id="sym-392151"></a>

## FScriptGroupAddAction::IsNewSetSpecificParametersModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 309 · function

```
bool FScriptGroupAddAction::IsNewSetSpecificParametersModuleAction() const
```

AST · строки 309–312

```
311 Возвращает SpecificActionType.IsSet() && SpecificActionType.GetValue() == ESpecificActionType::NewSetSpecificParameters
```

<a id="sym-392152"></a>

## FScriptGroupAddAction::HasWizardWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 314 · function

```
bool FScriptGroupAddAction::HasWizardWidget() const
```

AST · строки 314–317

```
316 Возвращает SpecificActionType.IsSet() && SpecificActionType.GetValue() == ESpecificActionType::ModuleWizard && ModuleWizardModel.IsValid()
```

<a id="sym-392153"></a>

## FScriptGroupAddAction::CreateWizard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 319 · function

```
TSharedRef<SNiagaraModuleWizard> FScriptGroupAddAction::CreateWizard() const
```

AST · строки 319–323

```
321 Вызывает check(HasWizardWidget())
322 Возвращает SNew(SNiagaraModuleWizard, ModuleWizardModel.ToSharedRef())
```

<a id="sym-392154"></a>

## FScriptGroupAddAction::FScriptGroupAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 326 · function

```
FScriptGroupAddAction::FScriptGroupAddAction(const FCreationArguments & CreationArguments)
```

AST · строки 326–343

```
327 Инициализирует — : DisplayName(CreationArguments.DisplayName) , Categories(CreationArguments.Categories) , Description(CreationArguments.Description) , Keywords(CreationArguments.Keywords) , FavoritesData(CreationArguments.FavoritesActionData) , PreviewMoviePath(CreationArguments.PreviewMoviePath) , bIsInLibrary(CreationArguments.bIsInLibrary) , ModuleParameterVariable(CreationArguments.ModuleParameterVariable) , ModuleAssetData(CreationArguments.ModuleAssetData) , ModuleScript(CreationArguments.ModuleScript) , ModuleWizardModel(CreationArguments.ModuleWizardModel) , SpecificActionType(CreationArguments.SpecificActionType) , SourceData(CreationArguments.SourceData) , bRenameParameterOnAdd(CreationArguments.bRenameParameterOnAdd)
341 Пустое тело функции.
```

<a id="sym-392155"></a>

## FScriptItemGroupAddUtilities::FScriptItemGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 364 · function

```
FScriptItemGroupAddUtilities::FScriptItemGroupAddUtilities(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,TSharedPtr<FNiagaraEmitterViewModel> InEmitterViewModel,UNiagaraStackEditorData & InStackEditorData,FOnItemAdded InOnItemAdded)
```

AST · строки 364–371

```
365 Инициализирует — : TNiagaraStackItemGroupAddUtilities(LOCTEXT("ScriptGroupAddItemName", "Module"), EAddMode::AddFromAction, false, false, InOnItemAdded) , OutputNode(nullptr) , SystemViewModel(InSystemViewModel) , EmitterViewModel(InEmitterViewModel) , StackEditorData(InStackEditorData)
370 Пустое тело функции.
```

<a id="sym-392156"></a>

## FScriptItemGroupAddUtilities::SetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 373 · function

```
void FScriptItemGroupAddUtilities::SetOutputNode(UNiagaraNodeOutput * InOutputNode)
```

Выполняет присваивание OutputNode из InOutputNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 373–376

```
375 Записывает в OutputNode значение InOutputNode
```

<a id="sym-392157"></a>

## FScriptItemGroupAddUtilities::AddItemDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 378 · function

```
void FScriptItemGroupAddUtilities::AddItemDirectly()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–378

```
378 Вызывает unimplemented()
```

<a id="sym-392158"></a>

## FScriptItemGroupAddUtilities::GenerateAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 380 · function

```
void FScriptItemGroupAddUtilities::GenerateAddActions(TArray<TSharedRef<INiagaraStackItemGroupAddAction>> & OutAddActions,const FNiagaraStackItemGroupAddOptions & AddProperties) const
```

AST · строки 380–427

```
382 Если (SystemViewModel.IsValid() == false || OutputNode == nullptr)
384   Завершает вызов без значения
388 Объявляет — TArray<FAssetData> ModuleAssets;
389 Объявляет — ENiagaraScriptUsage TargetUsage = OutputNode->GetUsage();
390 Объявляет — FNiagaraEditorUtilities::FGetFilteredScriptAssetsOptions ModuleScriptFilterOptions;
391 Записывает в ModuleScriptFilterOptions.ScriptUsageToInclude значение ENiagaraScriptUsage::Module
392 Записывает в ModuleScriptFilterOptions.TargetUsageToMatch значение TargetUsage
393 Записывает в ModuleScriptFilterOptions.bIncludeDeprecatedScripts значение AddProperties.bIncludeDeprecated
394 Записывает в ModuleScriptFilterOptions.bIncludeNonLibraryScripts значение AddProperties.bIncludeNonLibrary
395 Вызывает FNiagaraEditorUtilities::GetFilteredScriptAssets(ModuleScriptFilterOptions, ModuleAssets)
396 Перебор — for (const FAssetData& ModuleAsset : ModuleAssets)
398   Вызывает OutAddActions.Add(FScriptGroupAddAction::CreateAssetModuleAction(ModuleAsset))
402 Перебор — for (TSharedRef<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel : SystemViewModel.Pin()->GetScriptScratchPadViewModel()->GetScriptViewModels())
404   Объявляет — UNiagaraScript* ScratchPadScript = ScratchPadScriptViewModel->GetOriginalScript();
405   Если (ScratchPadScript->Usage == ENiagaraScriptUsage::Module)
407     Объявляет — TArray<ENiagaraScriptUsage> SupportedUsages = ScratchPadScript->GetLatestScriptData()->GetSupportedUsageContexts();
408     Если (SupportedUsages.Contains(TargetUsage))
410       Вызывает OutAddActions.Add(FScriptGroupAddAction::CreateModuleActionFromScratchPadScript(ScratchPadScript))
415 Вызывает OutAddActions.Add(FScriptGroupAddAction::CreateNewScratchModuleAction())
416 Вызывает OutAddActions.Add(FScriptGroupAddAction::CreateNewSetSpecificModuleAction())
419 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
420 Перебор — for (TSharedRef<FModuleWizardGenerator> WizardGenerator : NiagaraEditorModule.GetModuleWizards())
422   Перебор — for (const FModuleWizardGenerator::FAction& Action : WizardGenerator->CreateWizardActions(TargetUsage))
424     Вызывает OutAddActions.Add(FScriptGroupAddAction::CreateWizardAction(Action))
```

<a id="sym-392159"></a>

## FScriptItemGroupAddUtilities::ExecuteAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 429 · function

```
void FScriptItemGroupAddUtilities::ExecuteAddAction(TSharedRef<INiagaraStackItemGroupAddAction> AddAction,int32 TargetIndex)
```

AST · строки 429–530

```
431 Объявляет — TSharedRef<FScriptGroupAddAction> ScriptGroupAddAction = StaticCastSharedRef<FScriptGroupAddAction>(AddAction);
432 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("InsertNewModule", "Insert new module"));
433 Объявляет — UNiagaraNodeFunctionCall* NewModuleNode = nullptr;
434 Если (ScriptGroupAddAction->GetModuleAssetData().IsValid())
436   Объявляет — FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs AddScriptModuleToStackArgs(ScriptGroupAddAction->GetModuleAssetData(), *OutputNode);
437   Записывает в AddScriptModuleToStackArgs.TargetIndex значение TargetIndex
440   Если (TargetIndex == INDEX_NONE)
442     Записывает в AddScriptModuleToStackArgs.bFixupTargetIndex значение true
445   Записывает в NewModuleNode значение FNiagaraStackGraphUtilities::AddScriptModuleToStack(AddScriptModuleToStackArgs)
447 Иначе
447   Если (ScriptGroupAddAction->GetModuleScript() != nullptr)
449     Записывает в NewModuleNode значение FNiagaraStackGraphUtilities::AddScriptModuleToStack(ScriptGroupAddAction->GetModuleScript(), *OutputNode, TargetIndex)
451   Иначе
451     Если (ScriptGroupAddAction->HasWizardWidget())
454       Объявляет — TSharedRef<SNiagaraModuleWizard> ModuleWizard = ScriptGroupAddAction->CreateWizard();
455       Записывает в ModuleWizard->Model->TargetUsage значение FNiagaraStackGraphUtilities::GetOutputNodeUsage(*OutputNode)
456       Записывает в ModuleWizard->OnCreateModule значение FSimpleDelegate::CreateLambda([TargetIndex, ModuleWizard = ModuleWizard.ToSharedPtr(), SystemViewModel = SystemViewModel, EmitterViewModel = EmitterViewModel, OutputNode = TWeakObjectPtr<UNiagaraNodeOutput>(OutputNode), StackEditorData = TWeakObjectPtr<UNiagaraStackEditorData>(&StackEditorData)]() { if (SystemViewModel.IsValid() && OutputNode.IsValid() && StackEditorData.IsValid()) { // create the module and add it to the stack FScopedTransaction AddModuleTransaction(LOCTEXT("AddWizardModuleTransaction", "Add module via wizard")); TSharedPtr<FNiagaraSystemViewModel> SystemModel = SystemViewModel.Pin(); SystemModel->GetSelectionViewModel()->EmptySelection(); TArray<const UNiagaraNodeFunctionCall*> AddedModules = ModuleWizard->AddModulesToStack(SystemModel, OutputNode.Get(), TargetIndex, EmitterViewModel.Pin(), StackEditorData.Get()); for (const UNiagaraNodeFunctionCall* ModuleNode : AddedModules) { SystemModel->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(ModuleNode); } if(EmitterViewModel.IsValid()) { if(TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = SystemModel->GetEmitterHandleViewModelForEmitter(EmitterViewModel.Pin()->GetEmitter())) { EmitterHandleViewModel->GetEmitterStackViewModel()->RequestRefreshDeferred(); } } else { SystemModel->GetSystemStackViewModel()->RequestRefreshDeferred(); } } })
485       Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
486       Объявляет — const TSharedRef<SWindow> AddModuleWindow = SNew(SWindow) .Title(LOCTEXT("Wizard_Title", "Add new module")) .CreateTitleBar(true) .ScreenPosition(CursorPos) .FocusWhenFirstShown(true) .ClientSize(FVector2D(700, 500)) [ ModuleWizard ];
496       Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
497       Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrameModule.GetParentWindow();
498       Вызывает FSlateApplication::Get().AddModalWindow(AddModuleWindow, ParentWindow)
499       Завершает вызов без значения
501     Иначе
501       Если (ScriptGroupAddAction->IsNewScratchModuleAction())
503         Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel = SystemViewModel.Pin()->GetScriptScratchPadViewModel()->CreateNewScript(ENiagaraScriptUsage::Module, OutputNode->GetUsage(), FNiagaraTypeDefinition());
504         Если (ScratchPadScriptViewModel.IsValid())
506           Записывает в NewModuleNode значение FNiagaraStackGraphUtilities::AddScriptModuleToStack(ScratchPadScriptViewModel->GetOriginalScript(), *OutputNode, TargetIndex)
507           Вызывает SystemViewModel.Pin()->GetScriptScratchPadViewModel()->FocusScratchPadScriptViewModel(ScratchPadScriptViewModel.ToSharedRef())
508           Вызывает SystemViewModel.Pin()->FocusTab(FNiagaraSystemToolkitModeBase::ScratchPadScriptsTabID)
509           Вызывает ScratchPadScriptViewModel->SetIsPendingRename(true)
512       Иначе
512         Если (ScriptGroupAddAction->IsNewSetSpecificParametersModuleAction())
514           Объявляет — TOptional<const FNiagaraVariable> InitializeVariable;
516           Если (ScriptGroupAddAction->GetModuleParameterVariable().IsValid())
518             Записывает в InitializeVariable значение ScriptGroupAddAction->GetModuleParameterVariable()
521           Записывает в NewModuleNode значение AddParameterModule(InitializeVariable, ScriptGroupAddAction->GetRenameParameterOnAdd(), TargetIndex)
524 Если (NewModuleNode != nullptr)
526   Вызывает FNiagaraStackGraphUtilities::InitializeStackFunctionInputs(SystemViewModel.Pin().ToSharedRef(), EmitterViewModel.Pin(), StackEditorData, *NewModuleNode, *NewModuleNode)
527   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*OutputNode->GetGraph())
528   Вызывает OnItemAdded.ExecuteIfBound(NewModuleNode)
```

<a id="sym-392160"></a>

## FScriptItemGroupAddUtilities::ExecuteAddAction::__anon71fcccd60102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 457 · function

```
FScriptItemGroupAddUtilities::ExecuteAddAction::__anon71fcccd60102()
```

Лямбда AST · строки 457–482

```
456 Захват лямбды — [TargetIndex, ModuleWizard = ModuleWizard.ToSharedPtr(), SystemViewModel = SystemViewModel, EmitterViewModel = EmitterViewModel, OutputNode = TWeakObjectPtr<UNiagaraNodeOutput>(OutputNode), StackEditorData = TWeakObjectPtr<UNiagaraStackEditorData>(&StackEditorData)]
458 Если (SystemViewModel.IsValid() && OutputNode.IsValid() && StackEditorData.IsValid())
461   Объявляет — FScopedTransaction AddModuleTransaction(LOCTEXT("AddWizardModuleTransaction", "Add module via wizard"));
462   Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemModel = SystemViewModel.Pin();
463   Вызывает SystemModel->GetSelectionViewModel()->EmptySelection()
464   Объявляет — TArray<const UNiagaraNodeFunctionCall*> AddedModules = ModuleWizard->AddModulesToStack(SystemModel, OutputNode.Get(), TargetIndex, EmitterViewModel.Pin(), StackEditorData.Get());
465   Перебор — for (const UNiagaraNodeFunctionCall* ModuleNode : AddedModules)
467     Вызывает SystemModel->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(ModuleNode)
470   Если (EmitterViewModel.IsValid())
472     Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = SystemModel->GetEmitterHandleViewModelForEmitter(EmitterViewModel.Pin()->GetEmitter()))
474       Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->RequestRefreshDeferred()
477   Иначе
479     Вызывает SystemModel->GetSystemStackViewModel()->RequestRefreshDeferred()
```

<a id="sym-392161"></a>

## FScriptItemGroupAddUtilities::AddScriptAssetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 532 · function

```
UNiagaraNodeFunctionCall * FScriptItemGroupAddUtilities::AddScriptAssetModule(const FAssetData & AssetData,int32 TargetIndex)
```

AST · строки 532–538

```
534 Объявляет — FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs AddScriptModuleToStackArgs(AssetData, *OutputNode);
535 Записывает в AddScriptModuleToStackArgs.TargetIndex значение TargetIndex
536 Записывает в AddScriptModuleToStackArgs.bFixupTargetIndex значение true
537 Возвращает FNiagaraStackGraphUtilities::AddScriptModuleToStack(AddScriptModuleToStackArgs)
```

<a id="sym-392162"></a>

## FScriptItemGroupAddUtilities::AddParameterModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 540 · function

```
UNiagaraNodeFunctionCall * FScriptItemGroupAddUtilities::AddParameterModule(TOptional<const FNiagaraVariable> & ParameterVariable,bool bRenameParameterOnAdd,int32 TargetIndex)
```

AST · строки 540–565

```
542 Объявляет — TArray<FNiagaraVariable> Vars;
543 Объявляет — TArray<FString> DefaultVals;
545 Если (ParameterVariable.IsSet() && ParameterVariable.GetValue().IsValid())
547   Вызывает Vars.Add(ParameterVariable.GetValue())
548   Вызывает DefaultVals.Add(FNiagaraConstants::GetAttributeDefaultValue(ParameterVariable.GetValue()))
551 Объявляет — UNiagaraNodeAssignment* NewAssignmentModule = FNiagaraStackGraphUtilities::AddParameterModuleToStack(Vars, *OutputNode, TargetIndex,DefaultVals );
553 Объявляет — TArray<FNiagaraVariable> InputVariables;
554 Вызывает FNiagaraStackGraphUtilities::GetStackFunctionInputs(*NewAssignmentModule, InputVariables, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::AllInputs)
555 Если (InputVariables.Num() == 1)
557   Объявляет — FString FunctionInputEditorDataKey = FNiagaraStackGraphUtilities::StackKeys::GenerateStackFunctionInputEditorDataKey(*NewAssignmentModule, InputVariables[0].GetName());
558   Если (bRenameParameterOnAdd)
560     Вызывает StackEditorData.SetStackEntryIsRenamePending(FunctionInputEditorDataKey, true)
564 Возвращает NewAssignmentModule
```

<a id="sym-392163"></a>

## FScriptItemGroupAddUtilities::SupportsLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 567 · function

```
bool FScriptItemGroupAddUtilities::SupportsLibraryFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 567–567

```
567 Возвращает true
```

<a id="sym-392164"></a>

## FScriptItemGroupAddUtilities::SupportsSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 568 · function

```
bool FScriptItemGroupAddUtilities::SupportsSourceFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 568–568

```
568 Возвращает true
```

<a id="sym-392165"></a>

## UNiagaraStackScriptItemGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 577 · function

```
void UNiagaraStackScriptItemGroup::Initialize(FRequiredEntryData InRequiredEntryData,FText InDisplayName,FText InToolTip,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId)
```

AST · строки 577–621

```
585 Вызывает checkf(ScriptViewModel.IsValid() == false, TEXT("Can not set the script view model more than once."))
586 Записывает в AddUtilities значение MakeShared<FScriptItemGroupAddUtilities>(InRequiredEntryData.SystemViewModel, InRequiredEntryData.EmitterViewModel, *InRequiredEntryData.StackEditorData, TNiagaraStackItemGroupAddUtilities<UNiagaraNodeFunctionCall*>::FOnItemAdded::CreateUObject(this, &UNiagaraStackScriptItemGroup::ItemAdded))
588 Вызывает Super::Initialize(InRequiredEntryData, InDisplayName, InToolTip, AddUtilities.Get())
589 Записывает в ScriptViewModel значение InScriptViewModel
590 Записывает в ScriptUsage значение InScriptUsage
591 Записывает в ScriptUsageId значение InScriptUsageId
592 Записывает в ScriptGraph значение InScriptViewModel->GetGraphViewModel()->GetGraph()
594 Если (ScriptGraph.IsValid())
596   Вызывает ScriptGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateUObject(this, &UNiagaraStackScriptItemGroup::OnScriptGraphChanged))
599 Если (ScriptUsage == ENiagaraScriptUsage::SystemSpawnScript || ScriptUsage == ENiagaraScriptUsage::EmitterSpawnScript)
601   Записывает в OwningSystemWeak значение &GetSystemViewModel()->GetSystem()
602   Вызывает OwningSystemWeak->GetSystemSpawnScript()->OnVMScriptCompiled().AddUObject(this, &UNiagaraStackScriptItemGroup::OnSystemScriptCompiled)
604 Иначе
604   Если (ScriptUsage == ENiagaraScriptUsage::SystemUpdateScript || ScriptUsage == ENiagaraScriptUsage::EmitterUpdateScript)
606     Записывает в OwningSystemWeak значение &GetSystemViewModel()->GetSystem()
607     Вызывает OwningSystemWeak->GetSystemUpdateScript()->OnVMScriptCompiled().AddUObject(this, &UNiagaraStackScriptItemGroup::OnSystemScriptCompiled)
609   Иначе
609     Если (GetEmitterViewModel().IsValid())
611       Если (FVersionedNiagaraEmitterData* EmitterData = GetEmitterViewModel()->GetEmitter().GetEmitterData())
613         Записывает в OwningParticleScriptWeak значение EmitterData->GetScript(ScriptUsage, ScriptUsageId)
614         Если (OwningParticleScriptWeak.IsValid())
616           Вызывает OwningParticleScriptWeak->OnVMScriptCompiled().AddUObject(this, &UNiagaraStackScriptItemGroup::OnParticleScriptCompiled)
617           Вызывает OwningParticleScriptWeak->OnGPUScriptCompiled().AddUObject(this, &UNiagaraStackScriptItemGroup::OnParticleScriptCompiled)
```

<a id="sym-392166"></a>

## UNiagaraStackScriptItemGroup::GetScriptOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 623 · function

```
UNiagaraNodeOutput * UNiagaraStackScriptItemGroup::GetScriptOutputNode() const
```

AST · строки 623–630

```
625 Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModelPinned = ScriptViewModel.Pin();
626 Вызывает checkf(ScriptViewModelPinned.IsValid(), TEXT("Can not get script output node when the script view model has been deleted."))
628 Объявляет — UNiagaraGraph* Graph = ScriptViewModelPinned->GetGraphViewModel()->GetGraph();
629 Возвращает Graph->FindEquivalentOutputNode(ScriptUsage, ScriptUsageId)
```

<a id="sym-392167"></a>

## UNiagaraStackScriptItemGroup::GetDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 632 · function

```
UObject * UNiagaraStackScriptItemGroup::GetDisplayedObject() const
```

AST · строки 632–635

```
634 Возвращает ScriptViewModel.IsValid() ? ScriptViewModel.Pin()->GetScript(ScriptUsage, ScriptUsageId) : nullptr
```

<a id="sym-392168"></a>

## UNiagaraStackScriptItemGroup::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 637 · function

```
void UNiagaraStackScriptItemGroup::FinalizeInternal()
```

AST · строки 637–667

```
639 Если (ScriptGraph.IsValid())
641   Вызывает ScriptGraph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
643 Если (AddUtilities.IsValid())
645   Вызывает AddUtilities.Reset()
647 Если (ScriptViewModel.IsValid())
649   Вызывает ScriptViewModel.Reset()
652 Если ((ScriptUsage == ENiagaraScriptUsage::SystemSpawnScript || ScriptUsage == ENiagaraScriptUsage::EmitterSpawnScript) && OwningSystemWeak.IsValid())
654   Вызывает OwningSystemWeak->GetSystemSpawnScript()->OnVMScriptCompiled().RemoveAll(this)
656 Иначе
656   Если ((ScriptUsage == ENiagaraScriptUsage::SystemUpdateScript || ScriptUsage == ENiagaraScriptUsage::EmitterUpdateScript) && OwningSystemWeak.IsValid())
658     Вызывает OwningSystemWeak->GetSystemUpdateScript()->OnVMScriptCompiled().RemoveAll(this)
660   Иначе
660     Если (OwningParticleScriptWeak.IsValid())
662       Вызывает OwningParticleScriptWeak->OnVMScriptCompiled().RemoveAll(this)
663       Вызывает OwningParticleScriptWeak->OnGPUScriptCompiled().RemoveAll(this)
666 Вызывает Super::FinalizeInternal()
```

<a id="sym-392169"></a>

## UNiagaraStackScriptItemGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 669 · function

```
bool UNiagaraStackScriptItemGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

AST · строки 669–728

```
671 Если (ClipboardContent->Functions.Num() > 0)
673   Объявляет — bool bValidFunction = false;
674   Объявляет — bool bValidUsage = false;
675   Объявляет — UNiagaraNodeOutput* OutputNode = GetScriptOutputNode();
676   Перебор — for (const UNiagaraClipboardFunction* Function : ClipboardContent->Functions)
678     Если (Function == nullptr)
680       Переходит к следующей итерации — continue;
682     Иначе
682       Если (Function->ScriptMode == ENiagaraClipboardFunctionScriptMode::ScriptAsset)
684         Объявляет — UNiagaraScript* ClipboardFunctionScript = Function->Script.LoadSynchronous();
685         Если (ClipboardFunctionScript != nullptr)
687           Записывает в bValidFunction значение true
688           Если (ClipboardFunctionScript->GetLatestScriptData()->GetSupportedUsageContexts().Contains(OutputNode->GetUsage()))
690             Записывает в bValidUsage значение true
694       Иначе
694         Если (Function->ScriptMode == ENiagaraClipboardFunctionScriptMode::Assignment)
696           Записывает в bValidFunction значение true
697           Перебор — for (const FNiagaraVariable& AssignmentTarget : Function->AssignmentTargets)
699             Если (FNiagaraStackGraphUtilities::CanWriteParameterFromUsage(AssignmentTarget, OutputNode->GetUsage()))
701               Записывает в bValidUsage значение true
702               Переходит к следующей итерации — continue;
708   Если (bValidFunction && bValidUsage)
710     Записывает в OutMessage значение LOCTEXT("PasteModules", "Paste modules from the clipboard which have valid function scripts and valid usage.")
711     Возвращает true
713   Иначе
715     Если (bValidFunction == false)
717       Записывает в OutMessage значение LOCTEXT("CantPasteModulesInvalidFunction", "Can't paste the copied modules because they don't references scripts which are still valid.")
719     Иначе
721       Записывает в OutMessage значение LOCTEXT("CantPasteModulesForUsage", "Can't paste the copied modules because they don't support the correct usage.")
723     Возвращает false
726 Записывает в OutMessage значение FText()
727 Возвращает false
```

<a id="sym-392170"></a>

## UNiagaraStackScriptItemGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 730 · function

```
FText UNiagaraStackScriptItemGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

Возвращает результат LOCTEXT с аргументами "PasteModuleTransactionText", "Paste niagara modules". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает LOCTEXT("PasteModuleTransactionText", "Paste niagara modules")
```

<a id="sym-392171"></a>

## UNiagaraStackScriptItemGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 735 · function

```
void UNiagaraStackScriptItemGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

AST · строки 735–746

```
737 Если (ClipboardContent->Functions.Num() > 0)
739   Объявляет — TArray<UNiagaraStackModuleItem*> ModuleItems;
740   Вызывает GetUnfilteredChildrenOfType(ModuleItems)
741   Объявляет — int32 PasteIndex = ModuleItems.Num() > 0 ? ModuleItems.Last()->GetModuleIndex() + 1 : 0;
742   Вызывает PasteModules(ClipboardContent, PasteIndex, OutPasteWarning)
744   Вызывает RequestPulse()
```

<a id="sym-392172"></a>

## UNiagaraStackScriptItemGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 748 · function

```
void UNiagaraStackScriptItemGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 748–791

```
750 Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModelPinned = ScriptViewModel.Pin();
751 Вызывает checkf(ScriptViewModelPinned.IsValid(), TEXT("Can not refresh children when the script view model has been deleted."))
753 Объявляет — UNiagaraGraph* Graph = ScriptViewModelPinned->GetGraphViewModel()->GetGraph();
755 Если (Graph == nullptr)
757   Завершает вызов без значения
760 Объявляет — FText ErrorMessage;
761 Записывает в bIsValidForOutput значение false
762 Если (FNiagaraStackGraphUtilities::ValidateGraphForOutput(*Graph, ScriptUsage, ScriptUsageId, ErrorMessage) == true)
764   Записывает в bIsValidForOutput значение true
766   Объявляет — UNiagaraNodeOutput* MatchingOutputNode = Graph->FindEquivalentOutputNode(ScriptUsage, ScriptUsageId);
767   Вызывает AddUtilities->SetOutputNode(MatchingOutputNode)
769   Объявляет — TArray<UNiagaraNodeFunctionCall*> ModuleNodes;
770   Вызывает FNiagaraStackGraphUtilities::GetOrderedModuleNodes(*MatchingOutputNode, ModuleNodes)
771   Перебор — for (UNiagaraNodeFunctionCall* ModuleNode : ModuleNodes)
773     Объявляет — UNiagaraStackModuleItem* ModuleItem = FindCurrentChildOfTypeByPredicate<UNiagaraStackModuleItem>(CurrentChildren, [=](UNiagaraStackModuleItem* CurrentModuleItem) { return &CurrentModuleItem->GetModuleNode() == ModuleNode; });
776     Если (ModuleItem == nullptr)
778       Записывает в ModuleItem значение NewObject<UNiagaraStackModuleItem>(this)
779       Вызывает ModuleItem->Initialize(CreateDefaultChildRequiredData(), GetAddUtilities(), *ModuleNode)
780       Вызывает ModuleItem->OnModifiedGroupItems().AddUObject(this, &UNiagaraStackScriptItemGroup::ChildModifiedGroupItems)
781       Вызывает ModuleItem->SetOnRequestCanPaste(UNiagaraStackModuleItem::FOnRequestCanPaste::CreateUObject(this, &UNiagaraStackScriptItemGroup::ChildRequestCanPaste))
782       Вызывает ModuleItem->SetOnRequestPaste(UNiagaraStackModuleItem::FOnRequestPaste::CreateUObject(this, &UNiagaraStackScriptItemGroup::ChildRequestPaste))
783       Вызывает ModuleItem->SetOnRequestDeprecationRecommended(UNiagaraStackModuleItem::FOnRequestDeprecationRecommended::CreateUObject(this, &UNiagaraStackScriptItemGroup::ChildRequestDeprecatedRecommendation))
786     Вызывает NewChildren.Add(ModuleItem)
789 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
790 Вызывает RefreshIssues(NewIssues)
```

<a id="sym-392173"></a>

## UNiagaraStackScriptItemGroup::RefreshChildrenInternal::__anon71fcccd60202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 774 · function

```
UNiagaraStackScriptItemGroup::RefreshChildrenInternal::__anon71fcccd60202(UNiagaraStackModuleItem* CurrentModuleItem)
```

Лямбда AST · строки 774–774

```
774 Захват лямбды — [=]
774 Возвращает &CurrentModuleItem->GetModuleNode() == ModuleNode
```

<a id="sym-392174"></a>

## UNiagaraStackScriptItemGroup::RefreshIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 793 · function

```
void UNiagaraStackScriptItemGroup::RefreshIssues(TArray<FStackIssue> & NewIssues)
```

AST · строки 793–910

```
795 Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModelPinned = ScriptViewModel.Pin();
796 Вызывает checkf(ScriptViewModelPinned.IsValid(), TEXT("Can not refresh issues when the script view model has been deleted."))
797 Объявляет — UNiagaraGraph* Graph = ScriptViewModelPinned->GetGraphViewModel()->GetGraph();
798 Объявляет — FText ErrorMessage;
800 Если (FNiagaraStackGraphUtilities::ValidateGraphForOutput(*Graph, ScriptUsage, ScriptUsageId, ErrorMessage) == false)
803   Объявляет — FText FixDescription = LOCTEXT("FixStackGraph", "Fix invalid stack graph");
804   Объявляет — FStackIssueFix ResetStackFix( FixDescription, FStackIssueFixDelegate::CreateLambda([this, FixDescription, Graph]() { FScopedTransaction ScopedTransaction(FixDescription); FNiagaraStackGraphUtilities::ResetGraphForOutput(*Graph, ScriptUsage, ScriptUsageId); FNiagaraStackGraphUtilities::RelayoutGraph(*Graph); }));
813   Объявляет — FStackIssue InvalidStackError( EStackIssueSeverity::Error, LOCTEXT("InvalidErrorSummaryText", "The stack data is invalid"), LOCTEXT("InvalidErrorText", "The data used to generate the stack has been corrupted and can not be used.\nUsing the fix option will reset this part of the stack to its default empty state."), GetStackEditorDataKey(), false, ResetStackFix);
821   Вызывает NewIssues.Add(InvalidStackError)
823 Иначе
825   Объявляет — bool bForcedError = false;
826   Если (ScriptUsage == ENiagaraScriptUsage::SystemUpdateScript)
831     Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
832     Объявляет — const FAssetData ModuleScriptAsset = AssetRegistryModule.Get().GetAssetByObjectPath(GetDefault<UNiagaraEditorSettings>()->RequiredSystemUpdateScript);
834     Объявляет — TArray<UNiagaraNodeFunctionCall*> FoundCalls;
835     Объявляет — UNiagaraNodeOutput* MatchingOutputNode = Graph->FindOutputNode(ScriptUsage, ScriptUsageId);
836     Если (ModuleScriptAsset.IsValid() && !FNiagaraStackGraphUtilities::FindScriptModulesInStack(ModuleScriptAsset, *MatchingOutputNode, FoundCalls))
838       Записывает в bForcedError значение true
840       Объявляет — FText FixDescription = FText::Format(LOCTEXT("AddingRequiredSystemUpdateModuleFormat", "Add {0} module."), FText::FromName(ModuleScriptAsset.AssetName));
841       Объявляет — FStackIssueFix AddRequiredSystemUpdateModule( FixDescription, FStackIssueFixDelegate::CreateLambda([=]() { FScopedTransaction ScopedTransaction(FixDescription); UNiagaraNodeFunctionCall* AddedModuleNode = FNiagaraStackGraphUtilities::AddScriptModuleToStack(ModuleScriptAsset, *MatchingOutputNode); if (AddedModuleNode == nullptr) { FNotificationInfo Info(LOCTEXT("FailedToAddSystemLifecycle", "Failed to add required module.\nCheck the log for errors.")); Info.ExpireDuration = 5.0f; Info.bFireAndForget = true; Info.Image = FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error")); FSlateNotificationManager::Get().AddNotification(Info); } }));
857       Объявляет — FStackIssue MissingRequiredSystemUpdateModuleError( EStackIssueSeverity::Error, FText::Format(LOCTEXT("RequiredSystemUpdateModuleWarningFormat", "The stack needs a {0} module."), FText::FromName(ModuleScriptAsset.AssetName)), LOCTEXT("MissingRequiredMode", "Missing required module."), GetStackEditorDataKey(), false, AddRequiredSystemUpdateModule);
865       Вызывает NewIssues.Add(MissingRequiredSystemUpdateModuleError)
869   Объявляет — ENiagaraScriptCompileStatus Status = ScriptViewModelPinned->GetScriptCompileStatus(GetScriptUsage(), GetScriptUsageId());
870   Если (!bForcedError)
873     Если (Status == ENiagaraScriptCompileStatus::NCS_Error)
875       Объявляет — FStackIssue CompileError( EStackIssueSeverity::Error, LOCTEXT("ConpileErrorSummary", "This stage has compile errors."), LOCTEXT("CompileErrorLong", "Errors were generated while compiling this stage. Check for modules showing errors or check the niagara log for details."), GetStackEditorDataKey(), false, FStackIssueFix( LOCTEXT("ShowLogForErrorsFix", "Show the errors in the Niagara Log"), FStackIssueFixDelegate::CreateLambda([this]() { GetSystemViewModel()->FocusTab(FNiagaraSystemToolkitModeBase::MessageLogTabID); }), EStackIssueFixStyle::Link));
889       Вызывает NewIssues.Add(CompileError)
891     Иначе
891       Если (Status == ENiagaraScriptCompileStatus::NCS_UpToDateWithWarnings || Status == ENiagaraScriptCompileStatus::NCS_ComputeUpToDateWithWarnings)
893         Объявляет — FStackIssue CompileWarning( EStackIssueSeverity::Warning, LOCTEXT("CompileWarningSummary", "This stage has compile warnings."), LOCTEXT("CompileWarningLong", "Warnings were generated while compiling this stage. Check for modules showing warnings or check the niagara log for details."), GetStackEditorDataKey(), false, FStackIssueFix( LOCTEXT("ShowLogForWarningsFix", "Show the warnings in the Niagara Log"), FStackIssueFixDelegate::CreateLambda([this]() { GetSystemViewModel()->FocusTab(FNiagaraSystemToolkitModeBase::MessageLogTabID); }), EStackIssueFixStyle::Link));
906         Вызывает NewIssues.Add(CompileWarning)
```

<a id="sym-392175"></a>

## UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 807 · function

```
UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60302()
```

Лямбда AST · строки 807–811

```
806 Захват лямбды — [this, FixDescription, Graph]
808 Объявляет — FScopedTransaction ScopedTransaction(FixDescription);
809 Вызывает FNiagaraStackGraphUtilities::ResetGraphForOutput(*Graph, ScriptUsage, ScriptUsageId)
810 Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*Graph)
```

<a id="sym-392176"></a>

## UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 844 · function

```
UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60402()
```

Лямбда AST · строки 844–855

```
843 Захват лямбды — [=]
845 Объявляет — FScopedTransaction ScopedTransaction(FixDescription);
846 Объявляет — UNiagaraNodeFunctionCall* AddedModuleNode = FNiagaraStackGraphUtilities::AddScriptModuleToStack(ModuleScriptAsset, *MatchingOutputNode);
847 Если (AddedModuleNode == nullptr)
849   Объявляет — FNotificationInfo Info(LOCTEXT("FailedToAddSystemLifecycle", "Failed to add required module.\nCheck the log for errors."));
850   Записывает в Info.ExpireDuration значение 5.0f
851   Записывает в Info.bFireAndForget значение true
852   Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
853   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-392177"></a>

## UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 884 · function

```
UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60502()
```

Лямбда AST · строки 884–886

```
883 Захват лямбды — [this]
885 Вызывает GetSystemViewModel()->FocusTab(FNiagaraSystemToolkitModeBase::MessageLogTabID)
```

<a id="sym-392178"></a>

## UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 902 · function

```
UNiagaraStackScriptItemGroup::RefreshIssues::__anon71fcccd60602()
```

Лямбда AST · строки 902–904

```
901 Захват лямбды — [this]
903 Вызывает GetSystemViewModel()->FocusTab(FNiagaraSystemToolkitModeBase::MessageLogTabID)
```

<a id="sym-392179"></a>

## GenerateDragDropData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 912 · function

```
void GenerateDragDropData(UNiagaraNodeFunctionCall & SourceModule,UNiagaraNodeFunctionCall * TargetModule,UNiagaraNodeOutput * TargetOutputNode,EItemDropZone TargetZone,TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> & OutSourceStackGroups,int32 & OutSourceGroupIndex,TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> & OutTargetStackGroups,int32 & OutTargetGroupIndex)
```

AST · строки 912–973

```
921 Объявляет — UNiagaraNodeOutput* SourceOutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(SourceModule);
924 Вызывает FNiagaraStackGraphUtilities::GetStackNodeGroups(*SourceOutputNode, OutSourceStackGroups)
925 Если (SourceOutputNode == TargetOutputNode)
927   Вызывает OutTargetStackGroups.Append(OutSourceStackGroups)
929 Иначе
931   Вызывает FNiagaraStackGraphUtilities::GetStackNodeGroups(*TargetOutputNode, OutTargetStackGroups)
935 Записывает в OutSourceGroupIndex значение INDEX_NONE
936 Цикл — for (int32 GroupIndex = 0; GroupIndex < OutSourceStackGroups.Num(); GroupIndex++)
938   Если (OutSourceStackGroups[GroupIndex].EndNode == &SourceModule)
940     Записывает в OutSourceGroupIndex значение GroupIndex
941     Выходит из ближайшего цикла или switch — break;
945 Если (TargetModule == nullptr)
948   Записывает в OutTargetGroupIndex значение 1
950 Иначе
952   Если (TargetModule == &SourceModule)
954     Записывает в OutTargetGroupIndex значение OutSourceGroupIndex
956   Иначе
958     Цикл — for (int32 GroupIndex = 0; GroupIndex < OutTargetStackGroups.Num(); GroupIndex++)
960       Если (OutTargetStackGroups[GroupIndex].EndNode == TargetModule)
962         Записывает в OutTargetGroupIndex значение GroupIndex
963         Выходит из ближайшего цикла или switch — break;
968   Если (TargetZone == EItemDropZone::BelowItem)
970     Операция — OutTargetGroupIndex++
```

<a id="sym-392180"></a>

## UNiagaraStackScriptItemGroup::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 975 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropInternal(const FDropRequest & DropRequest)
```

Возвращает результат CanDropOnTarget с аргументами *this, DropRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает CanDropOnTarget(*this, DropRequest)
```

<a id="sym-392181"></a>

## UNiagaraStackScriptItemGroup::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 980 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::DropInternal(const FDropRequest & DropRequest)
```

Возвращает результат DropOnTarget с аргументами *this, DropRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает DropOnTarget(*this, DropRequest)
```

<a id="sym-392182"></a>

## UNiagaraStackScriptItemGroup::ChildRequestCanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 985 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::ChildRequestCanDropInternal(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Возвращает результат CanDropOnTarget с аргументами TargetChild, DropRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает CanDropOnTarget(TargetChild, DropRequest)
```

<a id="sym-392183"></a>

## UNiagaraStackScriptItemGroup::ChildRequestDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 990 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::ChildRequestDropInternal(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Возвращает результат DropOnTarget с аргументами TargetChild, DropRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает DropOnTarget(TargetChild, DropRequest)
```

<a id="sym-392184"></a>

## UNiagaraStackScriptItemGroup::CanDropOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 995 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 995–1014

```
997 Если (DropRequest.DragDropOperation->IsOfType<FNiagaraStackEntryDragDropOp>())
999   Возвращает CanDropEntriesOnTarget(TargetEntry, DropRequest)
1001 Иначе
1001   Если (DropRequest.DragDropOperation->IsOfType<FAssetDragDropOp>())
1003     Возвращает CanDropAssetsOnTarget(TargetEntry, DropRequest)
1005   Иначе
1005     Если (DropRequest.DragDropOperation->IsOfType<FNiagaraParameterDragOperation>())
1007       Возвращает CanDropParameterOnTarget(TargetEntry, DropRequest)
1009     Иначе
1009       Если (DropRequest.DragDropOperation->IsOfType<FNiagaraScriptDragOperation>())
1011         Возвращает CanDropScriptsOnTarget(TargetEntry, DropRequest)
1013 Возвращает TOptional<FDropRequestResponse>()
```

<a id="sym-392185"></a>

## GetTargetDropZoneForTargetEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1016 · function

```
TOptional<EItemDropZone> GetTargetDropZoneForTargetEntry(UNiagaraStackScriptItemGroup * ThisEntry,const UNiagaraStackEntry & TargetEntry,EItemDropZone RequestedDropZone)
```

AST · строки 1016–1033

```
1018 Объявляет — TOptional<EItemDropZone> TargetDropZone;
1019 Если (&TargetEntry == ThisEntry)
1022   Записывает в TargetDropZone значение EItemDropZone::BelowItem
1024 Иначе
1027   Если (RequestedDropZone == EItemDropZone::AboveItem || RequestedDropZone == EItemDropZone::BelowItem)
1029     Записывает в TargetDropZone значение RequestedDropZone
1032 Возвращает TargetDropZone
```

<a id="sym-392186"></a>

## UNiagaraStackScriptItemGroup::CanDropEntriesOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1035 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropEntriesOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1035–1126

```
1037 Объявляет — TSharedRef<const FNiagaraStackEntryDragDropOp> StackEntryDragDropOp = StaticCastSharedRef<const FNiagaraStackEntryDragDropOp>(DropRequest.DragDropOperation);
1038 Объявляет — bool ModuleEntriesDragged = false;
1039 Перебор — for (UNiagaraStackEntry* DraggedEntry : StackEntryDragDropOp->GetDraggedEntries())
1041   Если (DraggedEntry->IsA<UNiagaraStackModuleItem>())
1043     Записывает в ModuleEntriesDragged значение true
1044     Выходит из ближайшего цикла или switch — break;
1048 Если (ModuleEntriesDragged == false)
1051   Возвращает TOptional<FDropRequestResponse>()
1053 Если (&TargetEntry != this && TargetEntry.IsA<UNiagaraStackModuleItem>() == false)
1056   Возвращает TOptional<FDropRequestResponse>()
1058 Если (DropRequest.DropOptions != UNiagaraStackEntry::EDropOptions::Overview)
1061   Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropModuleOnStack", "Modules can only be dropped into the overview."))
1063 Если (StackEntryDragDropOp->GetDraggedEntries().Num() != 1)
1066   Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropMultipleModules", "Only single modules can be dragged and dropped."))
1069 Объявляет — UNiagaraStackModuleItem* SourceModuleItem = CastChecked<UNiagaraStackModuleItem>(StackEntryDragDropOp->GetDraggedEntries()[0]);
1070 Если (DropRequest.DragOptions != EDragOptions::Copy && SourceModuleItem->CanMoveAndDelete() == false)
1072   Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantMoveModuleError", "This inherited module can't be moved."))
1075 Если ( FVersionedNiagaraScriptData* ScriptData = SourceModuleItem->GetModuleNode().GetScriptData() )
1077   Объявляет — TArray<ENiagaraScriptUsage> SourceUsages = ScriptData->GetSupportedUsageContexts();
1078   Если (SourceUsages.ContainsByPredicate([this](ENiagaraScriptUsage SourceUsage) { return UNiagaraScript::IsEquivalentUsage(ScriptUsage, SourceUsage); }) == false)
1080     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantMoveModuleByUsage", "This module can't be moved to this section of the\nstack because it's not valid for this usage context."))
1084 Объявляет — TOptional<EItemDropZone> TargetDropZone = GetTargetDropZoneForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1085 Если (TargetDropZone.IsSet() == false)
1087   Возвращает TOptional<FDropRequestResponse>()
1090 Объявляет — const UNiagaraStackModuleItem* TargetModuleItem = Cast<UNiagaraStackModuleItem>(&TargetEntry);
1092 Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> SourceStackGroups;
1093 Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> TargetStackGroups;
1094 Объявляет — int32 SourceGroupIndex;
1095 Объявляет — int32 TargetGroupIndex;
1096 Объявляет — UNiagaraNodeFunctionCall* TargetModuleNode = TargetModuleItem != nullptr ? &TargetModuleItem->GetModuleNode() : nullptr;
1097 Объявляет — UNiagaraNodeOutput* TargetOutputNode = GetScriptOutputNode();
1098 Вызывает GenerateDragDropData( SourceModuleItem->GetModuleNode(), TargetModuleNode, TargetOutputNode, DropRequest.DropZone, SourceStackGroups, SourceGroupIndex, TargetStackGroups, TargetGroupIndex)
1106 Объявляет — bool bSourceWithinRange = SourceGroupIndex > 0 && SourceGroupIndex < SourceStackGroups.Num() - 1;
1107 Объявляет — bool bTargetWithinRange = TargetGroupIndex > 0 && TargetGroupIndex < TargetStackGroups.Num();
1108 Объявляет — bool bWillMove = DropRequest.DragOptions == EDragOptions::Copy || (SourceStackGroups[SourceGroupIndex].EndNode != TargetStackGroups[TargetGroupIndex].EndNode && SourceStackGroups[SourceGroupIndex].EndNode != TargetStackGroups[TargetGroupIndex - 1].EndNode);
1111 Если (bSourceWithinRange && bTargetWithinRange && bWillMove)
1113   Объявляет — FText DropMessage;
1114   Если (DropRequest.DragOptions == UNiagaraStackEntry::EDragOptions::Copy)
1116     Записывает в DropMessage значение LOCTEXT("CopyModuleResult", "Copy this module here.")
1118   Иначе
1120     Записывает в DropMessage значение LOCTEXT("MoveModuleResult", "Move this module here.")
1122   Возвращает FDropRequestResponse(TargetDropZone, DropMessage)
1125 Возвращает TOptional<FDropRequestResponse>()
```

<a id="sym-392187"></a>

## UNiagaraStackScriptItemGroup::CanDropEntriesOnTarget::__anon71fcccd60702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1078 · function

```
UNiagaraStackScriptItemGroup::CanDropEntriesOnTarget::__anon71fcccd60702(ENiagaraScriptUsage SourceUsage)
```

Лямбда AST · строки 1078–1078

```
1078 Захват лямбды — [this]
1078 Возвращает UNiagaraScript::IsEquivalentUsage(ScriptUsage, SourceUsage)
```

<a id="sym-392188"></a>

## UNiagaraStackScriptItemGroup::CanDropAssetsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1128 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropAssetsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1128–1197

```
1130 Объявляет — TSharedRef<const FAssetDragDropOp> AssetDragDropOp = StaticCastSharedRef<const FAssetDragDropOp>(DropRequest.DragDropOperation);
1131 Объявляет — const UEnum* NiagaraScriptUsageEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Niagara.ENiagaraScriptUsage"), EFindObjectFlags::ExactClass);
1133 Если (&TargetEntry != this && TargetEntry.IsA<UNiagaraStackModuleItem>() == false)
1136   Возвращает TOptional<FDropRequestResponse>()
1138 Если (DropRequest.DropOptions != UNiagaraStackEntry::EDropOptions::Overview)
1141   Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("AssetCantDropOnStack", "Assets can only be dropped into the overview."))
1144 Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
1146   Если (AssetData.GetClass() != UNiagaraScript::StaticClass())
1148     Объявляет — FString AssetName;
1149     Вызывает AssetData.GetFullName(AssetName)
1150     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), FText::Format(LOCTEXT("CantDropNonScriptAssetFormat", "Can not drop asset {0} here because it is not a niagara script."), FText::FromString(AssetName)))
1153   Объявляет — FString AssetScriptUsageString = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UNiagaraScript, Usage));
1154   Объявляет — int64 AssetScriptUsageValue = NiagaraScriptUsageEnum->GetValueByNameString(AssetScriptUsageString);
1155   Если (AssetScriptUsageValue == INDEX_NONE)
1157     Объявляет — FString AssetName;
1158     Вызывает AssetData.GetFullName(AssetName)
1159     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), FText::Format(LOCTEXT("CantDropAssetWithInvalidUsageFormat", "Can not drop asset {0} here because it doesn't have a valid usage."), FText::FromString(AssetName)))
1162   Объявляет — ENiagaraScriptUsage AssetScriptUsage = static_cast<ENiagaraScriptUsage>(AssetScriptUsageValue);
1163   Если (AssetScriptUsage != ENiagaraScriptUsage::Module)
1165     Объявляет — FString AssetName;
1166     Вызывает AssetData.GetFullName(AssetName)
1167     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), FText::Format(LOCTEXT("CantDropNonModuleAssetFormat", "Can not drop asset {0} here because it is not a module script."), FText::FromString(AssetName)))
1170   Объявляет — FString BitfieldTagValue = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(FVersionedNiagaraScriptData, ModuleUsageBitmask));
1171   Объявляет — int32 BitfieldValue = FCString::Atoi(*BitfieldTagValue);
1172   Объявляет — TArray<ENiagaraScriptUsage> SupportedUsages = UNiagaraScript::GetSupportedUsageContextsForBitmask(BitfieldValue);
1173   Если (SupportedUsages.Contains(GetScriptUsage()) == false)
1175     Объявляет — FString AssetName;
1176     Вызывает AssetData.GetFullName(AssetName)
1177     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), FText::Format(LOCTEXT("CantDropAssetByUsageFormat", "Can not drop asset {0} in this part of the stack\nbecause it's not valid for this usage context."), FText::FromString(AssetName)))
1181 Объявляет — TOptional<EItemDropZone> TargetDropZone = GetTargetDropZoneForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1182 Если (TargetDropZone.IsSet() == false)
1184   Возвращает TOptional<FDropRequestResponse>()
1187 Объявляет — FText DropMessage;
1188 Если (AssetDragDropOp->GetAssets().Num() > 1)
1190   Записывает в DropMessage значение LOCTEXT("DropAssets", "Insert modules for these assets here.")
1192 Иначе
1194   Записывает в DropMessage значение LOCTEXT("DropAsset", "Insert a module for this asset here.")
1196 Возвращает FDropRequestResponse(TargetDropZone, DropMessage)
```

<a id="sym-392189"></a>

## UNiagaraStackScriptItemGroup::CanDropScriptsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1200 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropScriptsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1200–1242

```
1202 Объявляет — TSharedRef<const FNiagaraScriptDragOperation> DragDropOp = StaticCastSharedRef<const FNiagaraScriptDragOperation>(DropRequest.DragDropOperation);
1203 Если (&TargetEntry != this && TargetEntry.IsA<UNiagaraStackModuleItem>() == false)
1206   Возвращает TOptional<FDropRequestResponse>()
1208 Если (DropRequest.DropOptions != UNiagaraStackEntry::EDropOptions::Overview)
1211   Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("ScriptCantDropOnStack", "Scripts can only be dropped into the overview."))
1213 Объявляет — UNiagaraScript* Script = DragDropOp->Script.Get();
1214 Если (Script)
1216   Объявляет — ENiagaraScriptUsage ScriptscriptUsage = Script->Usage;
1217   Если (ScriptscriptUsage != ENiagaraScriptUsage::Module)
1219     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), FText::Format(LOCTEXT("CantDropNonModuleAssetFormat", "Can not drop asset {0} here because it is not a module script."), DragDropOp->FriendlyName))
1222   Объявляет — int32 BitfieldValue = Script->GetScriptData(DragDropOp->Version)->ModuleUsageBitmask;
1222   Операция — ;
1223   Объявляет — TArray<ENiagaraScriptUsage> SupportedUsages = UNiagaraScript::GetSupportedUsageContextsForBitmask(BitfieldValue);
1224   Если (SupportedUsages.Contains(GetScriptUsage()) == false)
1226     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), FText::Format(LOCTEXT("CantDropAssetByUsageFormat", "Can not drop asset {0} in this part of the stack\nbecause it's not valid for this usage context."), DragDropOp->FriendlyName))
1230 Объявляет — TOptional<EItemDropZone> TargetDropZone = GetTargetDropZoneForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1231 Если (TargetDropZone.IsSet() == false)
1233   Возвращает TOptional<FDropRequestResponse>()
1236 Объявляет — FText DropMessage;
1237 Если (Script)
1239   Записывает в DropMessage значение LOCTEXT("DropAsset", "Insert a module for this asset here.")
1241 Возвращает FDropRequestResponse(TargetDropZone, DropMessage)
```

<a id="sym-392190"></a>

## UNiagaraStackScriptItemGroup::CanDropParameterOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1244 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropParameterOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1244–1280

```
1246 Объявляет — TSharedRef<const FNiagaraParameterDragOperation> ParameterDragDropOp = StaticCastSharedRef<const FNiagaraParameterDragOperation>(DropRequest.DragDropOperation);
1247 Объявляет — TSharedPtr<const FNiagaraParameterAction> ParameterAction = StaticCastSharedPtr<const FNiagaraParameterAction>(ParameterDragDropOp->GetSourceAction());
1249 Если (&TargetEntry != this && TargetEntry.IsA<UNiagaraStackModuleItem>() == false)
1252   Возвращает TOptional<FDropRequestResponse>()
1254 Если (DropRequest.DropOptions != UNiagaraStackEntry::EDropOptions::Overview)
1257   Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropParameterOnStack", "Parameters can only be dropped onto 'Set Parameters' modules, or correctly\ntyped inputs in the selection view.  If you want to add a new 'Set Parameters' module for\n this parameter, you can drop it into one of the nodes in the System Overview graph."))
1259 Если (ParameterAction.IsValid())
1261   Если (FNiagaraStackGraphUtilities::CanWriteParameterFromUsageViaOutput(ParameterAction->GetParameter(), GetScriptOutputNode()) == false)
1263     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropParameterByUsage", "Can not drop this parameter here because\nit can't be written in this usage context."))
1267   Объявляет — TOptional<EItemDropZone> TargetDropZone = GetTargetDropZoneForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1268   Если (TargetDropZone.IsSet() == false)
1270     Возвращает TOptional<FDropRequestResponse>()
1272   Иначе
1274     Возвращает FDropRequestResponse(TargetDropZone, LOCTEXT("DropParameterFormat", "Insert a module for this parameter here."))
1279 Возвращает TOptional<FDropRequestResponse>()
```

<a id="sym-392191"></a>

## UNiagaraStackScriptItemGroup::DropOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1282 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::DropOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1282–1301

```
1284 Если (DropRequest.DragDropOperation->IsOfType<FNiagaraStackEntryDragDropOp>())
1286   Возвращает DropEntriesOnTarget(TargetEntry, DropRequest)
1288 Иначе
1288   Если (DropRequest.DragDropOperation->IsOfType<FAssetDragDropOp>())
1290     Возвращает DropAssetsOnTarget(TargetEntry, DropRequest)
1292   Иначе
1292     Если (DropRequest.DragDropOperation->IsOfType<FNiagaraParameterDragOperation>())
1294       Возвращает DropParameterOnTarget(TargetEntry, DropRequest)
1296     Иначе
1296       Если (DropRequest.DragDropOperation->IsOfType<FNiagaraScriptDragOperation>())
1298         Возвращает DropScriptsOnTarget(TargetEntry, DropRequest)
1300 Возвращает TOptional<FDropRequestResponse>()
```

<a id="sym-392192"></a>

## GetTargetIndexForTargetEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1303 · function

```
int32 GetTargetIndexForTargetEntry(UNiagaraStackScriptItemGroup * ThisEntry,const UNiagaraStackEntry & TargetEntry,EItemDropZone DropZone)
```

AST · строки 1303–1322

```
1305 Объявляет — int32 TargetIndex;
1306 Если (&TargetEntry == ThisEntry)
1309   Записывает в TargetIndex значение 0
1311 Иначе
1314   Объявляет — const UNiagaraStackModuleItem* TargetModuleItem = CastChecked<UNiagaraStackModuleItem>(&TargetEntry);
1315   Записывает в TargetIndex значение TargetModuleItem->GetModuleIndex()
1316   Если (DropZone == EItemDropZone::BelowItem)
1318     Операция — TargetIndex++
1321 Возвращает TargetIndex
```

<a id="sym-392193"></a>

## UNiagaraStackScriptItemGroup::DropEntriesOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1324 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::DropEntriesOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1324–1363

```
1326 Объявляет — TSharedRef<const FNiagaraStackEntryDragDropOp> StackEntryDragDropOp = StaticCastSharedRef<const FNiagaraStackEntryDragDropOp>(DropRequest.DragDropOperation);
1328 Объявляет — UNiagaraStackModuleItem* SourceModuleItem = CastChecked<UNiagaraStackModuleItem>(StackEntryDragDropOp->GetDraggedEntries()[0]);
1329 Объявляет — const FNiagaraEmitterHandle* SourceEmitterHandle = SourceModuleItem->GetEmitterViewModel().IsValid() ? FNiagaraEditorUtilities::GetEmitterHandleForEmitter(SourceModuleItem->GetSystemViewModel()->GetSystem(), SourceModuleItem->GetEmitterViewModel()->GetEmitter()) : nullptr;
1332 Объявляет — FGuid SourceEmitterHandleId = SourceEmitterHandle != nullptr ? SourceEmitterHandle->GetId() : FGuid();
1335 Объявляет — UNiagaraNodeOutput* SourceModuleOutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(SourceModuleItem->GetModuleNode());
1336 Объявляет — UNiagaraScript* SourceModuleScript = FNiagaraEditorUtilities::GetScriptFromSystem(SourceModuleItem->GetSystemViewModel()->GetSystem(), SourceEmitterHandleId, SourceModuleOutputNode->GetUsage(), SourceModuleOutputNode->GetUsageId());
1339 Объявляет — const FNiagaraEmitterHandle* TargetEmitterHandle = GetEmitterViewModel().IsValid() ? FNiagaraEditorUtilities::GetEmitterHandleForEmitter(GetSystemViewModel()->GetSystem(), GetEmitterViewModel()->GetEmitter()) : nullptr;
1342 Объявляет — FGuid TargetEmitterHandleId = TargetEmitterHandle != nullptr ? TargetEmitterHandle->GetId() : FGuid();
1345 Объявляет — int32 TargetIndex = GetTargetIndexForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1347 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DragAndDropModule", "Drag and drop module"));
1349 Вызывает GetSystemViewModel()->GetSelectionViewModel()->RemoveEntryFromSelectionByDisplayedObject(SourceModuleItem->GetDisplayedObject())
1350 Объявляет — UNiagaraNodeFunctionCall* MovedModule = nullptr;
1351 Вызывает FNiagaraStackGraphUtilities::MoveModule(*SourceModuleScript, SourceModuleItem->GetModuleNode(), GetSystemViewModel()->GetSystem(), TargetEmitterHandleId, ScriptUsage, ScriptUsageId, TargetIndex, DropRequest.DragOptions == EDragOptions::Copy, MovedModule)
1354 Объявляет — UNiagaraGraph* TargetGraph = ScriptViewModel.Pin()->GetGraphViewModel()->GetGraph();
1355 Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*TargetGraph)
1356 Вызывает TargetGraph->NotifyGraphNeedsRecompile()
1357 Вызывает GetSystemViewModel()->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(MovedModule)
1360 Вызывает SourceModuleItem->OnRequestFullRefreshDeferred().Broadcast()
1361 Вызывает TargetEntry.OnRequestFullRefreshDeferred().Broadcast()
1362 Возвращает FDropRequestResponse(DropRequest.DropZone)
```

<a id="sym-392194"></a>

## UNiagaraStackScriptItemGroup::DropAssetsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1365 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::DropAssetsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1365–1379

```
1367 Объявляет — TSharedRef<const FAssetDragDropOp> AssetDragDropOp = StaticCastSharedRef<const FAssetDragDropOp>(DropRequest.DragDropOperation);
1369 Объявляет — int32 TargetIndex = GetTargetIndexForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1371 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DragAndDropAsset", "Insert modules for assets"));
1372 Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
1374   Объявляет — TSharedRef<FScriptGroupAddAction> AddAction = FScriptGroupAddAction::CreateAssetModuleAction(AssetData);
1375   Вызывает AddUtilities->ExecuteAddAction(AddAction, TargetIndex)
1376   Операция — TargetIndex++
1378 Возвращает FDropRequestResponse(DropRequest.DropZone)
```

<a id="sym-392195"></a>

## UNiagaraStackScriptItemGroup::DropScriptsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1382 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::DropScriptsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1382–1395

```
1384 Объявляет — TSharedRef<const FNiagaraScriptDragOperation> DragDropOp = StaticCastSharedRef<const FNiagaraScriptDragOperation>(DropRequest.DragDropOperation);
1386 Объявляет — int32 TargetIndex = GetTargetIndexForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1388 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DragAndDropScript", "Insert modules for scripts"));
1389 Если (UNiagaraScript* Script = DragDropOp->Script.Get())
1391   Объявляет — TSharedRef<FScriptGroupAddAction> AddAction = FScriptGroupAddAction::CreateModuleActionFromScratchPadScript(Script);
1392   Вызывает AddUtilities->ExecuteAddAction(AddAction, TargetIndex)
1394 Возвращает FDropRequestResponse(DropRequest.DropZone)
```

<a id="sym-392196"></a>

## UNiagaraStackScriptItemGroup::DropParameterOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1397 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackScriptItemGroup::DropParameterOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

AST · строки 1397–1407

```
1399 Объявляет — TSharedRef<const FNiagaraParameterDragOperation> ParameterDragDropOp = StaticCastSharedRef<const FNiagaraParameterDragOperation>(DropRequest.DragDropOperation);
1400 Объявляет — TSharedPtr<FNiagaraParameterAction> ParameterAction = StaticCastSharedPtr<FNiagaraParameterAction>(ParameterDragDropOp->GetSourceAction());
1402 Объявляет — int32 TargetIndex = GetTargetIndexForTargetEntry(this, TargetEntry, DropRequest.DropZone);
1403 Объявляет — TSharedRef<FScriptGroupAddAction> AddAction = FScriptGroupAddAction::CreateSetExistingParameterModuleAction(ParameterAction->GetParameter());
1404 Вызывает AddUtilities->ExecuteAddAction(AddAction, TargetIndex)
1406 Возвращает FDropRequestResponse(DropRequest.DropZone)
```

<a id="sym-392197"></a>

## UNiagaraStackScriptItemGroup::ItemAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1409 · function

```
void UNiagaraStackScriptItemGroup::ItemAdded(UNiagaraNodeFunctionCall * AddedModule)
```

AST · строки 1409–1414

```
1411 Вызывает GetSystemViewModel()->GetSelectionViewModel()->EmptySelection()
1412 Вызывает GetSystemViewModel()->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(AddedModule)
1413 Вызывает RefreshChildren()
```

<a id="sym-392198"></a>

## UNiagaraStackScriptItemGroup::ChildModifiedGroupItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1416 · function

```
void UNiagaraStackScriptItemGroup::ChildModifiedGroupItems()
```

Передаёт управление RefreshChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1419

```
1418 Вызывает RefreshChildren()
```

<a id="sym-392199"></a>

## UNiagaraStackScriptItemGroup::ChildRequestCanPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1421 · function

```
bool UNiagaraStackScriptItemGroup::ChildRequestCanPaste(const UNiagaraClipboardContent * ClipboardContent,FText & OutCanPasteMessage)
```

Возвращает результат TestCanPasteWithMessage с аргументами ClipboardContent, OutCanPasteMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает TestCanPasteWithMessage(ClipboardContent, OutCanPasteMessage)
```

<a id="sym-392200"></a>

## UNiagaraStackScriptItemGroup::ChildRequestPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1426 · function

```
void UNiagaraStackScriptItemGroup::ChildRequestPaste(const UNiagaraClipboardContent * ClipboardContent,int32 PasteIndex,FText & OutPasteWarning)
```

Передаёт управление PasteModules с аргументами ClipboardContent, PasteIndex, OutPasteWarning. Сам вызов записан как отдельная инструкция.

AST · строки 1426–1429

```
1428 Вызывает PasteModules(ClipboardContent, PasteIndex, OutPasteWarning)
```

<a id="sym-392201"></a>

## UNiagaraStackScriptItemGroup::ChildRequestDeprecatedRecommendation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1431 · function

```
void UNiagaraStackScriptItemGroup::ChildRequestDeprecatedRecommendation(UNiagaraStackModuleItem * TargetChild)
```

AST · строки 1431–1473

```
1434 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("UpdateDeprecatedScript", "Update module script to new version"));
1436 Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
1437 Вызывает TargetChild->GetModuleNode().GetNiagaraGraph()->Modify()
1438 Вызывает TargetChild->GetModuleNode().Modify()
1439 Вызывает Modify()
1440 Вызывает TargetChild->Modify()
1443 Объявляет — UNiagaraScript* TargetScript = TargetChild->GetModuleNode().GetScriptData()->DeprecationRecommendation;
1444 Если (TargetScript->GetUsage() != ENiagaraScriptUsage::Module)
1447   Вызывает FNiagaraEditorUtilities::WarnWithToastAndLog(LOCTEXT("DeprecationAssetReplacementFail","Failed to insert recommended deprecation asset as it is not a module script!"))
1448   Завершает вызов без значения
1450 Вызывает TargetChild->Copy(ClipboardContent)
1455 Вызывает TargetChild->OnRenamed(FText::Format(LOCTEXT("NewDeprecationName", "Deprecated Original {0}"), TargetChild->GetDisplayName()))
1456 Вызывает TargetChild->SetEnabled(false)
1459 Объявляет — FText PasteWarning;
1460 Объявляет — int32 NewChildIdx = TargetChild->GetModuleIndex() + 1;
1461 Вызывает PasteModules(ClipboardContent, TargetChild->GetModuleIndex() + 1, PasteWarning)
1462 Вызывает RefreshChildren()
1465 Объявляет — TArray<UNiagaraStackModuleItem*> ModuleItems;
1466 Вызывает GetUnfilteredChildrenOfType(ModuleItems)
1468 Если (ModuleItems.Num() > NewChildIdx)
1470   Вызывает ModuleItems[NewChildIdx]->ReassignModuleScript(TargetScript)
```

<a id="sym-392202"></a>

## UNiagaraStackScriptItemGroup::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1475 · function

```
void UNiagaraStackScriptItemGroup::OnScriptGraphChanged(const struct FEdGraphEditAction & InAction)
```

AST · строки 1475–1481

```
1477 Если (InAction.Action == GRAPHACTION_RemoveNode)
1479   Вызывает OnRequestFullRefreshDeferred().Broadcast()
```

<a id="sym-392203"></a>

## UNiagaraStackScriptItemGroup::OnSystemScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1483 · function

```
void UNiagaraStackScriptItemGroup::OnSystemScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

AST · строки 1483–1489

```
1485 Если (IsFinalized() == false)
1487   Вызывает RefreshChildren()
```

<a id="sym-392204"></a>

## UNiagaraStackScriptItemGroup::OnParticleScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1491 · function

```
void UNiagaraStackScriptItemGroup::OnParticleScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

AST · строки 1491–1497

```
1493 Если (IsFinalized() == false)
1495   Вызывает RefreshChildren()
```

<a id="sym-392205"></a>

## GatherRenamedModuleOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1499 · function

```
void GatherRenamedModuleOutputs(UNiagaraStackScriptItemGroup * InOwnerEntry,TArray<TPair<const UNiagaraClipboardFunction *,UNiagaraNodeFunctionCall * >> InClipboardFunctionAndNodeFunctionPairs,TMap<FName,FName> & OutOldModuleOutputNameToNewModuleOutputNameMap)
```

AST · строки 1499–1515

```
1504 Объявляет — FVersionedNiagaraEmitter Emitter = InOwnerEntry->GetEmitterViewModel().IsValid() ? InOwnerEntry->GetEmitterViewModel()->GetEmitter() : FVersionedNiagaraEmitter();
1506 Перебор — for (TPair<const UNiagaraClipboardFunction*, UNiagaraNodeFunctionCall*>& ClipboardFunctionAndNodeFunctionPair : InClipboardFunctionAndNodeFunctionPairs)
1508   Объявляет — const UNiagaraClipboardFunction* ClipboardFunction = ClipboardFunctionAndNodeFunctionPair.Key;
1509   Объявляет — UNiagaraNodeFunctionCall* NewFunctionCallNode = ClipboardFunctionAndNodeFunctionPair.Value;
1510   Если (NewFunctionCallNode->GetFunctionName() != ClipboardFunction->FunctionName)
1512     Вызывает FNiagaraStackGraphUtilities::GatherRenamedStackFunctionOutputVariableNames(Emitter, *NewFunctionCallNode, ClipboardFunction->FunctionName, NewFunctionCallNode->GetFunctionName(), OutOldModuleOutputNameToNewModuleOutputNameMap)
```

<a id="sym-392206"></a>

## RenameInputsFromClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1517 · function

```
void RenameInputsFromClipboard(TMap<FName,FName> OldModuleOutputNameToNewModuleOutputNameMap,UObject * InOuter,const TArray<const UNiagaraClipboardFunctionInput * > & InSourceInputs,TArray<const UNiagaraClipboardFunctionInput * > & OutRenamedInputs)
```

AST · строки 1517–1541

```
1519 Перебор — for (const UNiagaraClipboardFunctionInput* SourceInput : InSourceInputs)
1521   Объявляет — TOptional<bool> bEditConditionValue = SourceInput->bHasEditCondition ? TOptional<bool>(SourceInput->bEditConditionValue) : TOptional<bool>();
1524   Если (SourceInput->ValueMode == ENiagaraClipboardFunctionInputValueMode::Linked && OldModuleOutputNameToNewModuleOutputNameMap.Contains(SourceInput->Linked.GetName()))
1526     Объявляет — FName RenamedLinkedValue = OldModuleOutputNameToNewModuleOutputNameMap[SourceInput->Linked.GetName()];
1527     Объявляет — FNiagaraVariableBase RenamedLinkedParameter = FNiagaraVariableBase(SourceInput->Linked.GetType(), RenamedLinkedValue);
1528     Вызывает OutRenamedInputs.Add(UNiagaraClipboardFunctionInput::CreateLinkedValue(InOuter, SourceInput->InputName, SourceInput->InputType, bEditConditionValue, RenamedLinkedParameter))
1530   Иначе
1530     Если (SourceInput->ValueMode == ENiagaraClipboardFunctionInputValueMode::Dynamic)
1532       Объявляет — const UNiagaraClipboardFunctionInput* RenamedDynamicInput = UNiagaraClipboardFunctionInput::CreateDynamicValue(InOuter, SourceInput->InputName, SourceInput->InputType, bEditConditionValue, SourceInput->Dynamic->FunctionName, SourceInput->Dynamic->Script.Get(), SourceInput->Dynamic->ScriptVersion);
1533       Вызывает RenameInputsFromClipboard(OldModuleOutputNameToNewModuleOutputNameMap, RenamedDynamicInput->Dynamic, SourceInput->Dynamic->Inputs, MutableView(RenamedDynamicInput->Dynamic->Inputs))
1534       Вызывает OutRenamedInputs.Add(RenamedDynamicInput)
1536     Иначе
1538       Вызывает OutRenamedInputs.Add(CastChecked<UNiagaraClipboardFunctionInput>(StaticDuplicateObject(SourceInput, InOuter)))
```

<a id="sym-392207"></a>

## UNiagaraStackScriptItemGroup::PasteModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1543 · function

```
void UNiagaraStackScriptItemGroup::PasteModules(const UNiagaraClipboardContent * ClipboardContent,int32 PasteIndex,FText & OutPasteWarning)
```

AST · строки 1543–1672

```
1545 Объявляет — UNiagaraNodeOutput* OutputNode = GetScriptOutputNode();
1548 Объявляет — TArray<TPair<const UNiagaraClipboardFunction*, UNiagaraNodeFunctionCall*>> ClipboardFunctionAndNodeFunctionPairs;
1549 Объявляет — int32 CurrentPasteIndex = PasteIndex;
1550 Объявляет — int32 ModulesSkippedForIncorrectUsage = 0;
1551 Объявляет — int32 AssignmentTargetsSkippedForIncorrectUsage = 0;
1552 Перебор — for (const UNiagaraClipboardFunction* ClipboardFunction : ClipboardContent->Functions)
1554   Если (ClipboardFunction != nullptr)
1556     Объявляет — UNiagaraNodeFunctionCall* NewFunctionCallNode = nullptr;
1557     Выбор ветви — switch (ClipboardFunction->ScriptMode)
1559       Ветка ENiagaraClipboardFunctionScriptMode::Assignment
1561         Объявляет — TArray<FNiagaraVariable> CompatibleAssignmentTargets;
1562         Объявляет — TArray<FString> CompatibleAssignmentDefaults;
1563         Цикл — for (int32 AssignmentTargetIndex = 0; AssignmentTargetIndex < ClipboardFunction->AssignmentTargets.Num(); ++AssignmentTargetIndex)
1565           Если (FNiagaraStackGraphUtilities::CanWriteParameterFromUsage(ClipboardFunction->AssignmentTargets[AssignmentTargetIndex], OutputNode->GetUsage()))
1567             Вызывает CompatibleAssignmentTargets.Add(ClipboardFunction->AssignmentTargets[AssignmentTargetIndex])
1568             Вызывает CompatibleAssignmentDefaults.Add(ClipboardFunction->AssignmentDefaults[AssignmentTargetIndex])
1570           Иначе
1572             Операция — AssignmentTargetsSkippedForIncorrectUsage++
1575         Если (CompatibleAssignmentTargets.Num() > 0)
1577           Записывает в NewFunctionCallNode значение FNiagaraStackGraphUtilities::AddParameterModuleToStack(CompatibleAssignmentTargets, *OutputNode, CurrentPasteIndex, CompatibleAssignmentDefaults)
1578           Вызывает NewFunctionCallNode->SuggestName(ClipboardFunction->FunctionName)
1580         Выходит из ближайшего цикла или switch — break;
1582       Ветка ENiagaraClipboardFunctionScriptMode::ScriptAsset
1584         Объявляет — UNiagaraScript* ClipboardFunctionScript = ClipboardFunction->Script.LoadSynchronous();
1585         Если (ClipboardFunctionScript != nullptr && ClipboardFunctionScript->GetLatestScriptData()->GetSupportedUsageContexts().Contains(OutputNode->GetUsage()))
1587           Объявляет — UNiagaraScript* NewFunctionScript;
1588           Если (ClipboardFunctionScript->IsAsset() || GetSystemViewModel()->GetScriptScratchPadViewModel()->GetViewModelForScript(ClipboardFunctionScript).IsValid())
1592             Записывает в NewFunctionScript значение ClipboardFunctionScript
1594           Иначе
1597             Записывает в NewFunctionScript значение GetSystemViewModel()->GetScriptScratchPadViewModel()->CreateNewScriptAsDuplicate(ClipboardFunctionScript)->GetOriginalScript()
1600           Объявляет — FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs AddScriptModuleToStackArgs(NewFunctionScript, *OutputNode);
1601           Записывает в AddScriptModuleToStackArgs.TargetIndex значение CurrentPasteIndex
1602           Записывает в AddScriptModuleToStackArgs.bFixupTargetIndex значение ClipboardContent->bFixupPasteIndexForScriptDependenciesInStack
1603           Записывает в AddScriptModuleToStackArgs.SuggestedName значение ClipboardFunction->FunctionName
1604           Записывает в AddScriptModuleToStackArgs.VersionGuid значение ClipboardFunction->ScriptVersion
1605           Записывает в NewFunctionCallNode значение FNiagaraStackGraphUtilities::AddScriptModuleToStack(AddScriptModuleToStackArgs)
1607         Иначе
1609           Операция — ModulesSkippedForIncorrectUsage++
1611         Выходит из ближайшего цикла или switch — break;
1613       Ветка default
1614         Вызывает checkf(false, TEXT("Unsupported clipboard function mode."))
1617     Если (NewFunctionCallNode != nullptr)
1619       Если (ClipboardFunction->StackNoteData.IsValid())
1621         Объявляет — FString NewModuleStackEditorDataKey = FNiagaraStackGraphUtilities::StackKeys::GenerateStackModuleEditorDataKey(*NewFunctionCallNode);
1622         Вызывает GetStackEditorData().AddOrReplaceStackNote(NewModuleStackEditorDataKey, ClipboardFunction->StackNoteData)
1625       Вызывает ClipboardFunction->OnPastedFunctionCallNodeDelegate.ExecuteIfBound(NewFunctionCallNode)
1626       Вызывает ClipboardFunctionAndNodeFunctionPairs.Add(TPair<const UNiagaraClipboardFunction*, UNiagaraNodeFunctionCall*>(ClipboardFunction, NewFunctionCallNode))
1627       Операция — CurrentPasteIndex++
1631 Вызывает RefreshChildren()
1634 Объявляет — TMap<FName, FName> OldModuleOutputNameToNewModuleOutputNameMap;
1635 Вызывает GatherRenamedModuleOutputs(this, ClipboardFunctionAndNodeFunctionPairs, OldModuleOutputNameToNewModuleOutputNameMap)
1638 Перебор — for(TPair<const UNiagaraClipboardFunction*, UNiagaraNodeFunctionCall*>& ClipboardFunctionAndNodeFunctionPair : ClipboardFunctionAndNodeFunctionPairs)
1640   Объявляет — const UNiagaraClipboardFunction* ClipboardFunction = ClipboardFunctionAndNodeFunctionPair.Key;
1641   Объявляет — UNiagaraNodeFunctionCall* NewFunctionCallNode = ClipboardFunctionAndNodeFunctionPair.Value;
1643   Объявляет — TArray<UNiagaraStackModuleItem*> ModuleItems;
1644   Вызывает GetUnfilteredChildrenOfType(ModuleItems)
1646   Объявляет — UNiagaraStackModuleItem** NewModuleItemPtr = ModuleItems.FindByPredicate([NewFunctionCallNode](UNiagaraStackModuleItem* ModuleItem) { return &ModuleItem->GetModuleNode() == NewFunctionCallNode; });
1647   Если (NewModuleItemPtr != nullptr)
1649     Объявляет — TArray<const UNiagaraClipboardFunctionInput*> FunctionInputs;
1650     Если (OldModuleOutputNameToNewModuleOutputNameMap.Num() > 0)
1652       Вызывает RenameInputsFromClipboard(OldModuleOutputNameToNewModuleOutputNameMap, GetTransientPackage(), ClipboardFunction->Inputs, FunctionInputs)
1654     Иначе
1656       Записывает в FunctionInputs значение ClipboardFunction->Inputs
1658     Вызывает (*NewModuleItemPtr)->SetInputValuesFromClipboardFunctionInputs(FunctionInputs)
1660     Если (!ClipboardFunction->DisplayName.IsEmptyOrWhitespace())
1662       Вызывает (*NewModuleItemPtr)->OnRenamed(ClipboardFunction->DisplayName)
1667 Если (ModulesSkippedForIncorrectUsage > 0 || AssignmentTargetsSkippedForIncorrectUsage > 0)
1669   Записывает в OutPasteWarning значение FText::Format(LOCTEXT("NonPastedModulesWarningFormat", "{0} modules not pasted due to incorrect usage.\n{1} inputs not pasted in Set Variables nodes due to incorrect usage."), FText::AsNumber(ModulesSkippedForIncorrectUsage), FText::AsNumber(AssignmentTargetsSkippedForIncorrectUsage))
```

<a id="sym-392208"></a>

## UNiagaraStackScriptItemGroup::PasteModules::__anon71fcccd60802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackScriptItemGroup.cpp, строка 1646 · function

```
UNiagaraStackScriptItemGroup::PasteModules::__anon71fcccd60802(UNiagaraStackModuleItem* ModuleItem)
```

Лямбда AST · строки 1646–1646

```
1646 Захват лямбды — [NewFunctionCallNode]
1646 Возвращает &ModuleItem->GetModuleNode() == NewFunctionCallNode
```

<a id="sym-392209"></a>

## UNiagaraStackSelection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSelection.cpp, строка 10 · function

```
void UNiagaraStackSelection::Initialize(FRequiredEntryData InRequiredEntryData)
```

AST · строки 10–13

```
12 Вызывает Super::Initialize(InRequiredEntryData, TEXT("Selection"))
```

<a id="sym-392210"></a>

## UNiagaraStackSelection::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSelection.cpp, строка 15 · function

```
bool UNiagaraStackSelection::GetCanExpand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-392211"></a>

## UNiagaraStackSelection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSelection.cpp, строка 20 · function

```
bool UNiagaraStackSelection::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-392212"></a>

## UNiagaraStackSelection::SetSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSelection.cpp, строка 25 · function

```
void UNiagaraStackSelection::SetSelectedEntries(const TArray<UNiagaraStackEntry * > & InSelectedEntries)
```

AST · строки 25–33

```
27 Вызывает SelectedEntries.Empty()
28 Перебор — for (UNiagaraStackEntry* SelectedEntry : InSelectedEntries)
30   Вызывает SelectedEntries.Add(SelectedEntry)
32 Вызывает RefreshChildren()
```

<a id="sym-392213"></a>

## UNiagaraStackSelection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSelection.cpp, строка 35 · function

```
void UNiagaraStackSelection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 35–45

```
37 Перебор — for (TWeakObjectPtr<UNiagaraStackEntry> SelectedEntry : SelectedEntries)
39   Если (SelectedEntry.IsValid() && SelectedEntry->IsFinalized() == false)
41     Вызывает SelectedEntry->SetIsExpanded(true)
42     Вызывает NewChildren.Add(SelectedEntry.Get())
```

<a id="sym-392214"></a>

## UNiagaraStackSimulationStagePropertiesItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 29 · function

```
void UNiagaraStackSimulationStagePropertiesItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraSimulationStageBase * InSimulationStage)
```

AST · строки 29–37

```
31 Вызывает checkf(SimulationStage.IsValid() == false, TEXT("Can not initialize more than once."))
32 Записывает в SimulationStage значение InSimulationStage
33 Объявляет — FString SimulationStageStackEditorDataKey = FString::Printf(TEXT("SimulationStage-%s-Properties"), *SimulationStage->Script->GetUsageId().ToString(EGuidFormats::DigitsWithHyphens));
34 Вызывает Super::Initialize(InRequiredEntryData, SimulationStageStackEditorDataKey)
36 Вызывает SimulationStage->OnChanged().AddUObject(this, &UNiagaraStackSimulationStagePropertiesItem::SimulationStagePropertiesChanged)
```

<a id="sym-392215"></a>

## UNiagaraStackSimulationStagePropertiesItem::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 39 · function

```
void UNiagaraStackSimulationStagePropertiesItem::FinalizeInternal()
```

AST · строки 39–46

```
41 Если (SimulationStage.IsValid())
43   Вызывает SimulationStage->OnChanged().RemoveAll(this)
45 Вызывает Super::FinalizeInternal()
```

<a id="sym-392216"></a>

## UNiagaraStackSimulationStagePropertiesItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 48 · function

```
FText UNiagaraStackSimulationStagePropertiesItem::GetDisplayName() const
```

AST · строки 48–51

```
50 Возвращает FText::Format(LOCTEXT("SimulationStagePropertiesDisplayNameFormat", "{0} Settings"), SimulationStage->GetClass()->GetDisplayNameText())
```

<a id="sym-392217"></a>

## UNiagaraStackSimulationStagePropertiesItem::TestCanResetToBaseWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 53 · function

```
bool UNiagaraStackSimulationStagePropertiesItem::TestCanResetToBaseWithMessage(FText & OutCanResetToBaseMessage) const
```

AST · строки 53–86

```
55 Если (bCanResetToBaseCache.IsSet() == false)
57   Если (HasBaseSimulationStage())
59     Объявляет — FVersionedNiagaraEmitter VersionedEmitter = GetEmitterViewModel()->GetEmitter();
60     Объявляет — FVersionedNiagaraEmitter BaseEmitter = VersionedEmitter.GetEmitterData()->GetParent();
61     Если (BaseEmitter.Emitter != nullptr && VersionedEmitter.Emitter != BaseEmitter.Emitter)
63       Объявляет — TSharedRef<FNiagaraScriptMergeManager> MergeManager = FNiagaraScriptMergeManager::Get();
64       Записывает в bCanResetToBaseCache значение MergeManager->IsSimulationStagePropertySetDifferentFromBase(VersionedEmitter, BaseEmitter, SimulationStage->Script->GetUsageId())
66     Иначе
68       Записывает в bCanResetToBaseCache значение false
71   Иначе
73     Записывает в bCanResetToBaseCache значение false
76 Если (bCanResetToBaseCache.GetValue())
78   Записывает в OutCanResetToBaseMessage значение LOCTEXT("CanResetToBase", "Reset this simulation stage to the one defined in the parent emitter.")
79   Возвращает true
81 Иначе
83   Записывает в OutCanResetToBaseMessage значение LOCTEXT("CanNotResetToBase", "No parent to reset to, or not different from parent.")
84   Возвращает false
```

<a id="sym-392218"></a>

## UNiagaraStackSimulationStagePropertiesItem::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 88 · function

```
void UNiagaraStackSimulationStagePropertiesItem::ResetToBase()
```

AST · строки 88–99

```
90 Объявляет — FText Unused;
91 Если (TestCanResetToBaseWithMessage(Unused))
93   Объявляет — FVersionedNiagaraEmitter VersionedNiagaraEmitter = GetEmitterViewModel()->GetEmitter();
94   Объявляет — FVersionedNiagaraEmitter BaseEmitter = VersionedNiagaraEmitter.GetEmitterData()->GetParent();
95   Объявляет — TSharedRef<FNiagaraScriptMergeManager> MergeManager = FNiagaraScriptMergeManager::Get();
96   Вызывает MergeManager->ResetSimulationStagePropertySetToBase(VersionedNiagaraEmitter, BaseEmitter, SimulationStage->Script->GetUsageId())
97   Вызывает RefreshChildren()
```

<a id="sym-392219"></a>

## UNiagaraStackSimulationStagePropertiesItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 101 · function

```
void UNiagaraStackSimulationStagePropertiesItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 101–159

```
103 Если (SimulationStageObject == nullptr)
105   Записывает в SimulationStageObject значение NewObject<UNiagaraStackObject>(this)
106   Объявляет — bool bIsTopLevelObject = true;
107   Объявляет — bool bHideTopLevelCategories = false;
108   Вызывает SimulationStageObject->Initialize(CreateDefaultChildRequiredData(), SimulationStage.Get(), bIsTopLevelObject, bHideTopLevelCategories, GetStackEditorDataKey())
109   Вызывает SimulationStageObject->SetObjectGuid(SimulationStage->GetMergeId())
112 Если ( SimulationStage.IsValid() )
114   Объявляет — FVersionedNiagaraEmitterData* EmitterData = GetEmitterViewModel()->GetEmitter().GetEmitterData();
115   Если (EmitterData && (EmitterData->SimTarget != ENiagaraSimTarget::GPUComputeSim) && SimulationStage->bEnabled )
117     Объявляет — TArray<FStackIssueFix> IssueFixes;
118     Вызывает IssueFixes.Emplace( LOCTEXT("DisableSimulationStageFix", "Disable Simulation Stage"), FStackIssueFixDelegate::CreateUObject(this, &UNiagaraStackSimulationStagePropertiesItem::SetSimulationStageEnabled, false) )
122     Вызывает IssueFixes.Emplace( LOCTEXT("SetGpuSimulationFix", "Set GPU simulation"), FStackIssueFixDelegate::CreateLambda( [WeakEmitter=GetEmitterViewModel()->GetEmitter().ToWeakPtr()]() { const FVersionedNiagaraEmitter VersionedEmitter = WeakEmitter.ResolveWeakPtr(); if (VersionedEmitter.Emitter && VersionedEmitter.GetEmitterData() ) { FScopedTransaction Transaction(LOCTEXT("SetGpuSimulation", "Set Gpu Simulation")); VersionedEmitter.Emitter->Modify(); VersionedEmitter.GetEmitterData()->SimTarget = ENiagaraSimTarget::GPUComputeSim; FProperty* SimTargetProperty = FindFProperty<FProperty>(FVersionedNiagaraEmitterData::StaticStruct(), GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget)); FPropertyChangedEvent PropertyChangedEvent(SimTargetProperty); VersionedEmitter.Emitter->PostEditChangeVersionedProperty(PropertyChangedEvent, VersionedEmitter.Version); } } ) )
142     Вызывает NewIssues.Emplace( EStackIssueSeverity::Error, LOCTEXT("SimulationStagesNotSupportedOnCPU", "Simulation stages are not supported on CPU"), LOCTEXT("SimulationStagesNotSupportedOnCPULong", "Simulations stages are currently not supported on CPU, please disable or remove."), GetStackEditorDataKey(), false, IssueFixes )
153 Вызывает NewChildren.Add(SimulationStageObject)
155 Вызывает bCanResetToBaseCache.Reset()
156 Вызывает bHasBaseSimulationStageCache.Reset()
158 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
```

<a id="sym-392220"></a>

## UNiagaraStackSimulationStagePropertiesItem::RefreshChildrenInternal::__anonda131d8b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 126 · function

```
UNiagaraStackSimulationStagePropertiesItem::RefreshChildrenInternal::__anonda131d8b0102()
```

Лямбда AST · строки 126–138

```
125 Захват лямбды — [WeakEmitter=GetEmitterViewModel()->GetEmitter().ToWeakPtr()]
127 Объявляет — const FVersionedNiagaraEmitter VersionedEmitter = WeakEmitter.ResolveWeakPtr();
128 Если (VersionedEmitter.Emitter && VersionedEmitter.GetEmitterData() )
130   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetGpuSimulation", "Set Gpu Simulation"));
131   Вызывает VersionedEmitter.Emitter->Modify()
132   Записывает в VersionedEmitter.GetEmitterData()->SimTarget значение ENiagaraSimTarget::GPUComputeSim
134   Объявляет — FProperty* SimTargetProperty = FindFProperty<FProperty>(FVersionedNiagaraEmitterData::StaticStruct(), GET_MEMBER_NAME_CHECKED(FVersionedNiagaraEmitterData, SimTarget));
135   Объявляет — FPropertyChangedEvent PropertyChangedEvent(SimTargetProperty);
136   Вызывает VersionedEmitter.Emitter->PostEditChangeVersionedProperty(PropertyChangedEvent, VersionedEmitter.Version)
```

<a id="sym-392221"></a>

## UNiagaraStackSimulationStagePropertiesItem::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 161 · function

```
FHierarchyElementIdentity UNiagaraStackSimulationStagePropertiesItem::DetermineSummaryIdentity() const
```

AST · строки 161–164

```
163 Возвращает UNiagaraHierarchySimStageProperties::MakeIdentity(*GetSimulationStage().Get())
```

<a id="sym-392222"></a>

## UNiagaraStackSimulationStagePropertiesItem::SimulationStagePropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 166 · function

```
void UNiagaraStackSimulationStagePropertiesItem::SimulationStagePropertiesChanged()
```

AST · строки 166–176

```
168 Если (SimulationStage.IsValid() == false || GetEmitterViewModel().IsValid() == false)
170   Завершает вызов без значения
172 Объявляет — FVersionedNiagaraEmitter VersionedEmitter = GetEmitterViewModel()->GetEmitter();
173 Вызывает GetSystemViewModel()->GetEmitterHandleViewModelForEmitter(VersionedEmitter).Get()->GetEmitterStackViewModel()->RequestValidationUpdate()
175 Вызывает bCanResetToBaseCache.Reset()
```

<a id="sym-392223"></a>

## UNiagaraStackSimulationStagePropertiesItem::HasBaseSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 178 · function

```
bool UNiagaraStackSimulationStagePropertiesItem::HasBaseSimulationStage() const
```

AST · строки 178–200

```
180 Если (GetSystemViewModel()->GetIsForDataProcessingOnly())
183   Возвращает false
185 Если (bHasBaseSimulationStageCache.IsSet() == false)
187   Объявляет — FVersionedNiagaraEmitter VersionedEmitter = GetEmitterViewModel()->GetEmitter();
188   Объявляет — FVersionedNiagaraEmitter BaseEmitter = VersionedEmitter.GetEmitterData()->GetParent();
189   Если (BaseEmitter.Emitter != nullptr && VersionedEmitter.Emitter != BaseEmitter.Emitter)
191     Объявляет — TSharedRef<FNiagaraScriptMergeManager> MergeManager = FNiagaraScriptMergeManager::Get();
192     Записывает в bHasBaseSimulationStageCache значение MergeManager->HasBaseSimulationStage(BaseEmitter, SimulationStage->Script->GetUsageId())
194   Иначе
196     Записывает в bHasBaseSimulationStageCache значение false
199 Возвращает bHasBaseSimulationStageCache.GetValue()
```

<a id="sym-392224"></a>

## UNiagaraStackSimulationStagePropertiesItem::SetSimulationStageEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 202 · function

```
void UNiagaraStackSimulationStagePropertiesItem::SetSimulationStageEnabled(bool bIsEnabled)
```

AST · строки 202–212

```
204 Если (UNiagaraSimulationStageBase* SimStage = SimulationStage.Get())
206   Объявляет — static FText TEXT_Enabled(LOCTEXT("Enabled", "Enabled"));
207   Объявляет — static FText TEXT_Disabled(LOCTEXT("Disabled", "Disabled"));
208   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("SetSimulationStageEnable", "Set Simulation Stage {1} {0}"), bIsEnabled ? TEXT_Enabled : TEXT_Disabled, GetDisplayName()));
209   Вызывает SimStage->Modify()
210   Вызывает SimStage->SetEnabled(bIsEnabled)
```

<a id="sym-392225"></a>

## UNiagaraStackSimulationStageGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 214 · function

```
void UNiagaraStackSimulationStageGroup::Initialize(FRequiredEntryData InRequiredEntryData,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,UNiagaraSimulationStageBase * InSimulationStage)
```

AST · строки 214–225

```
219 Записывает в SimulationStage значение InSimulationStage
220 Вызывает SimulationStage->OnChanged().AddUObject(this, &UNiagaraStackSimulationStageGroup::SimulationStagePropertiesChanged)
222 Объявляет — FText ToolTip = LOCTEXT("SimulationStageGroupTooltip", "Defines properties and script modules for a simulation stage.");
223 Объявляет — FText DisplayName = FText::FromName(SimulationStage->SimulationStageName);
224 Вызывает Super::Initialize(InRequiredEntryData, DisplayName, ToolTip, InScriptViewModel, ENiagaraScriptUsage::ParticleSimulationStageScript, SimulationStage->Script->GetUsageId())
```

<a id="sym-392226"></a>

## UNiagaraStackSimulationStageGroup::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 227 · function

```
UNiagaraSimulationStageBase * UNiagaraStackSimulationStageGroup::GetSimulationStage() const
```

Возвращает результат SimulationStage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает SimulationStage.Get()
```

<a id="sym-392227"></a>

## UNiagaraStackSimulationStageGroup::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 232 · function

```
bool UNiagaraStackSimulationStageGroup::GetIsEnabled() const
```

AST · строки 232–241

```
234 Объявляет — bool bEnabled = true;
235 Если (UNiagaraSimulationStageBase* SimStage = SimulationStage.Get())
237   Обновляет bEnabled операцией &= с SimStage->bEnabled
239 Обновляет bEnabled операцией &= с Super::GetIsEnabled()
240 Возвращает bEnabled
```

<a id="sym-392228"></a>

## UNiagaraStackSimulationStageGroup::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 243 · function

```
void UNiagaraStackSimulationStageGroup::SetIsEnabled(bool bEnabled)
```

Передаёт управление SimulationStageProperties->SetSimulationStageEnabled с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает SimulationStageProperties->SetSimulationStageEnabled(bEnabled)
```

<a id="sym-392229"></a>

## UNiagaraStackSimulationStageGroup::GetEmitterStageAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 248 · function

```
INiagaraStackItemGroupAddUtilities * UNiagaraStackSimulationStageGroup::GetEmitterStageAddUtilities() const
```

AST · строки 248–255

```
250 Если (EmitterStageAddUtilities.IsValid() == false)
252   Записывает в EmitterStageAddUtilities значение MakeShared<FNiagaraStackEmitterStageAddUtilities>(GetEmitterViewModel(), FNiagaraStackEmitterStageAddUtilities::FOnItemAdded::CreateUObject(this, &UNiagaraStackSimulationStageGroup::StageAdded), false, true)
254 Возвращает EmitterStageAddUtilities.Get()
```

<a id="sym-392230"></a>

## UNiagaraStackSimulationStageGroup::GetStageIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 257 · function

```
int32 UNiagaraStackSimulationStageGroup::GetStageIndex() const
```

AST · строки 257–263

```
259 Объявляет — UNiagaraSimulationStageBase* SimulationStagePinned = SimulationStage.Get();
260 Возвращает SimulationStagePinned != nullptr ? GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetSimulationStages().IndexOfByKey(SimulationStagePinned) : INDEX_NONE
```

<a id="sym-392231"></a>

## UNiagaraStackSimulationStageGroup::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 265 · function

```
void UNiagaraStackSimulationStageGroup::FinalizeInternal()
```

AST · строки 265–272

```
267 Если (SimulationStage.IsValid())
269   Вызывает SimulationStage->OnChanged().RemoveAll(this)
271 Вызывает Super::FinalizeInternal()
```

<a id="sym-392232"></a>

## UNiagaraStackSimulationStageGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 274 · function

```
void UNiagaraStackSimulationStageGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 274–288

```
276 Вызывает bHasBaseSimulationStageCache.Reset()
278 Вызывает SetDisplayName(FText::FromName(SimulationStage->SimulationStageName))
280 Если (SimulationStageProperties == nullptr)
282   Записывает в SimulationStageProperties значение NewObject<UNiagaraStackSimulationStagePropertiesItem>(this)
283   Вызывает SimulationStageProperties->Initialize(CreateDefaultChildRequiredData(), SimulationStage.Get())
285 Вызывает NewChildren.Add(SimulationStageProperties)
287 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
```

<a id="sym-392233"></a>

## UNiagaraStackSimulationStageGroup::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 290 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackSimulationStageGroup::CanDropInternal(const FDropRequest & DropRequest)
```

AST · строки 290–360

```
292 Если (DropRequest.DragDropOperation->IsOfType<FNiagaraStackEntryDragDropOp>() && (DropRequest.DropZone == EItemDropZone::AboveItem || DropRequest.DropZone == EItemDropZone::BelowItem))
295   Объявляет — TSharedRef<const FNiagaraStackEntryDragDropOp> StackEntryDragDropOp = StaticCastSharedRef<const FNiagaraStackEntryDragDropOp>(DropRequest.DragDropOperation);
296   Объявляет — bool SimulationStageEntriesDragged = false;
297   Перебор — for (UNiagaraStackEntry* DraggedEntry : StackEntryDragDropOp->GetDraggedEntries())
299     Если (DraggedEntry->IsA<UNiagaraStackSimulationStageGroup>())
301       Записывает в SimulationStageEntriesDragged значение true
302       Выходит из ближайшего цикла или switch — break;
306   Если (SimulationStageEntriesDragged == false)
309     Возвращает Super::CanDropInternal(DropRequest)
312   Если (DropRequest.DropOptions != UNiagaraStackEntry::EDropOptions::Overview)
315     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropSimulationStageOnStack", "Simulation stages can only be dropped into the overview."))
318   Если (StackEntryDragDropOp->GetDraggedEntries().Num() != 1)
321     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropMultipleSimulationStages", "Only single simulation stages can be dragged and dropped."))
324   Объявляет — UNiagaraStackSimulationStageGroup* SourceSimulationStageGroup = CastChecked<UNiagaraStackSimulationStageGroup>(StackEntryDragDropOp->GetDraggedEntries()[0]);
325   Если (DropRequest.DragOptions != EDragOptions::Copy && SourceSimulationStageGroup->HasBaseSimulationStage())
327     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantMoveSimulationStageError", "This inherited simulation stage can't be moved."))
330   Если (SourceSimulationStageGroup == this)
333     Возвращает Super::CanDropInternal(DropRequest)
336   Объявляет — FVersionedNiagaraEmitterData* OwningEmitter = GetEmitterViewModel()->GetEmitter().GetEmitterData();
337   Объявляет — int32 SourceIndex = OwningEmitter->GetSimulationStages().IndexOfByKey(SourceSimulationStageGroup->GetSimulationStage());
338   Если (SourceIndex == INDEX_NONE)
340     Возвращает FDropRequestResponse(TOptional<EItemDropZone>(), LOCTEXT("CantDropSimulationStageFromOtherEmitterError", "This simulation stage can't be moved here\nbecause it's owned by a different emitter."))
343   Объявляет — int32 TargetIndexOffset = DropRequest.DropZone == EItemDropZone::BelowItem ? 1 : 0;
344   Объявляет — int32 TargetIndex = OwningEmitter->GetSimulationStages().IndexOfByKey(SimulationStage.Get()) + TargetIndexOffset;
345   Если (SourceIndex < TargetIndex)
348     Операция — TargetIndex--
351   Если (SourceIndex == TargetIndex)
354     Возвращает Super::CanDropInternal(DropRequest)
357   Возвращает FDropRequestResponse(DropRequest.DropZone, LOCTEXT("MoveSimulationStageDragMessage", "Move this simulation stage here."))
359 Возвращает Super::CanDropInternal(DropRequest)
```

<a id="sym-392234"></a>

## UNiagaraStackSimulationStageGroup::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 362 · function

```
TOptional<UNiagaraStackEntry::FDropRequestResponse> UNiagaraStackSimulationStageGroup::DropInternal(const FDropRequest & DropRequest)
```

AST · строки 362–388

```
364 Если (DropRequest.DragDropOperation->IsOfType<FNiagaraStackEntryDragDropOp>() && (DropRequest.DropZone == EItemDropZone::AboveItem || DropRequest.DropZone == EItemDropZone::BelowItem))
367   Объявляет — TSharedRef<const FNiagaraStackEntryDragDropOp> StackEntryDragDropOp = StaticCastSharedRef<const FNiagaraStackEntryDragDropOp>(DropRequest.DragDropOperation);
368   Объявляет — UNiagaraStackSimulationStageGroup* SourceSimulationStageGroup = Cast<UNiagaraStackSimulationStageGroup>(StackEntryDragDropOp->GetDraggedEntries()[0]);
369   Если (SourceSimulationStageGroup)
371     Объявляет — FVersionedNiagaraEmitter OwningEmitter = GetEmitterViewModel()->GetEmitter();
372     Объявляет — FVersionedNiagaraEmitterData* EmitterData = OwningEmitter.GetEmitterData();
373     Объявляет — int32 SourceIndex = EmitterData->GetSimulationStages().IndexOfByKey(SourceSimulationStageGroup->GetSimulationStage());
374     Если (SourceIndex != INDEX_NONE)
376       Объявляет — int32 TargetOffset = DropRequest.DropZone == EItemDropZone::BelowItem ? 1 : 0;
377       Объявляет — int32 TargetIndex = EmitterData->GetSimulationStages().IndexOfByKey(SimulationStage.Get()) + TargetOffset;
379       Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("MoveSimulationStage", "Move Shader Stage {0}"), GetDisplayName()));
380       Вызывает OwningEmitter.Emitter->MoveSimulationStageToIndex(SourceSimulationStageGroup->GetSimulationStage(), TargetIndex, OwningEmitter.Version)
382       Вызывает OnRequestFullRefreshDeferred().Broadcast()
383       Возвращает FDropRequestResponse(DropRequest.DropZone, FText())
387 Возвращает Super::DropInternal(DropRequest)
```

<a id="sym-392235"></a>

## UNiagaraStackSimulationStageGroup::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 390 · function

```
bool UNiagaraStackSimulationStageGroup::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

AST · строки 390–402

```
392 Если (HasBaseSimulationStage())
394   Записывает в OutCanDeleteMessage значение LOCTEXT("CantDeleteInherited", "Can not delete this simulation stage because it's inherited.")
395   Возвращает false
397 Иначе
399   Записывает в OutCanDeleteMessage значение LOCTEXT("CanDelete", "Delete this simulation stage.")
400   Возвращает true
```

<a id="sym-392236"></a>

## UNiagaraStackSimulationStageGroup::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 404 · function

```
void UNiagaraStackSimulationStageGroup::Delete()
```

AST · строки 404–443

```
406 Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModelPinned = ScriptViewModel.Pin();
407 Вызывает checkf(ScriptViewModelPinned.IsValid(), TEXT("Can not delete when the script view model has been deleted."))
409 Объявляет — FVersionedNiagaraEmitter VersionedEmitter = GetEmitterViewModel()->GetEmitter();
410 Объявляет — FVersionedNiagaraEmitterData* EmitterData = VersionedEmitter.GetEmitterData();
411 Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(EmitterData->GraphSource);
413 Если (!Source || !Source->NodeGraph)
415   Завершает вызов без значения
418 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteSimulationStage", "Delete {0}"), GetDisplayName()));
420 Вызывает VersionedEmitter.Emitter->Modify()
421 Вызывает Source->NodeGraph->Modify()
422 Объявляет — TArray<UNiagaraNode*> SimulationStageNodes;
423 Вызывает Source->NodeGraph->BuildTraversal(SimulationStageNodes, GetScriptUsage(), GetScriptUsageId())
424 Перебор — for (UNiagaraNode* Node : SimulationStageNodes)
426   Вызывает Node->Modify()
430 Вызывает VersionedEmitter.Emitter->RemoveSimulationStage(SimulationStage.Get(), VersionedEmitter.Version)
433 Перебор — for (UNiagaraNode* Node : SimulationStageNodes)
435   Вызывает Node->DestroyNode()
440 Вызывает ScriptViewModelPinned->SetScripts(VersionedEmitter)
442 Вызывает OnModifiedSimulationStagesDelegate.ExecuteIfBound()
```

<a id="sym-392237"></a>

## UNiagaraStackSimulationStageGroup::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 445 · function

```
bool UNiagaraStackSimulationStageGroup::GetIsInherited() const
```

Возвращает результат HasBaseSimulationStage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает HasBaseSimulationStage()
```

<a id="sym-392238"></a>

## UNiagaraStackSimulationStageGroup::GetInheritanceMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 450 · function

```
FText UNiagaraStackSimulationStageGroup::GetInheritanceMessage() const
```

Возвращает результат LOCTEXT с аргументами "SimulationStageGroupInheritanceMessage", "This simulation stage is inherited from a parent emitter.  Inherited\nsimulation stages can only be deleted while editing the parent emitter.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает LOCTEXT("SimulationStageGroupInheritanceMessage", "This simulation stage is inherited from a parent emitter.  Inherited\nsimulation stages can only be deleted while editing the parent emitter.")
```

<a id="sym-392239"></a>

## UNiagaraStackSimulationStageGroup::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 455 · function

```
FHierarchyElementIdentity UNiagaraStackSimulationStageGroup::DetermineSummaryIdentity() const
```

AST · строки 455–460

```
457 Объявляет — FHierarchyElementIdentity Identity;
458 Вызывает Identity.Guids.Add(GetSimulationStage()->GetMergeId())
459 Возвращает Identity
```

<a id="sym-392240"></a>

## UNiagaraStackSimulationStageGroup::SimulationStagePropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 462 · function

```
void UNiagaraStackSimulationStageGroup::SimulationStagePropertiesChanged()
```

AST · строки 462–465

```
464 Вызывает SetDisplayName(FText::FromName(SimulationStage->SimulationStageName))
```

<a id="sym-392241"></a>

## UNiagaraStackSimulationStageGroup::HasBaseSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 467 · function

```
bool UNiagaraStackSimulationStageGroup::HasBaseSimulationStage() const
```

AST · строки 467–483

```
469 Если (bHasBaseSimulationStageCache.IsSet() == false)
472   Если (!GetEmitterViewModel().IsValid())
474     Записывает в bHasBaseSimulationStageCache значение false
476   Иначе
478     Объявляет — FVersionedNiagaraEmitter BaseEmitter = GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetParent();
479     Записывает в bHasBaseSimulationStageCache значение BaseEmitter.Emitter != nullptr && FNiagaraScriptMergeManager::Get()->HasBaseSimulationStage(BaseEmitter, GetScriptUsageId())
482 Возвращает bHasBaseSimulationStageCache.GetValue()
```

<a id="sym-392242"></a>

## UNiagaraStackSimulationStageGroup::StageAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 485 · function

```
void UNiagaraStackSimulationStageGroup::StageAdded(FGuid AddedEventHandlerId,UNiagaraSimulationStageBase * AddedSimulationStage) const
```

AST · строки 485–488

```
487 Вызывает OnRequestFullRefreshDeferred().Broadcast()
```

<a id="sym-392243"></a>

## UNiagaraStackSimulationStageGroup::SetOnModifiedSimulationStages

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSimulationStageGroup.cpp, строка 490 · function

```
void UNiagaraStackSimulationStageGroup::SetOnModifiedSimulationStages(FOnModifiedSimulationStages OnModifiedSimulationStages)
```

Выполняет присваивание OnModifiedSimulationStagesDelegate из OnModifiedSimulationStages. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 490–493

```
492 Записывает в OnModifiedSimulationStagesDelegate значение OnModifiedSimulationStages
```

<a id="sym-392244"></a>

## FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessCommon.cpp, строка 5 · function

```
bool FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories(UStruct * Struct)
```

AST · строки 5–8

```
7 Возвращает Struct ? Struct->HasMetaData(TEXT("ShowTopLevelCategories")) == false : true
```

<a id="sym-392245"></a>

## FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessCommon.h, строка 9 · prototype

```
bool FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories(UStruct * Struct)
```

[Разбор связанной реализации](symbols-0393.md#sym-392244)

<a id="sym-392246"></a>

## UNiagaraStackStatelessEmitterGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 33 · function

```
void UNiagaraStackStatelessEmitterGroup::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter)
```

AST · строки 33–41

```
35 Вызывает Super::Initialize( InRequiredEntryData, LOCTEXT("EmitterStatelessGroupDisplayName", "Properties"), LOCTEXT("EmitterStatelessGroupToolTip", "Properties for this lightweight emitter"), nullptr)
40 Записывает в StatelessEmitterWeak значение InStatelessEmitter
```

<a id="sym-392247"></a>

## UNiagaraStackStatelessEmitterGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 43 · function

```
const FSlateBrush * UNiagaraStackStatelessEmitterGroup::GetIconBrush() const
```

AST · строки 43–46

```
45 Возвращает FAppStyle::Get().GetBrush("Icons.Details")
```

<a id="sym-392248"></a>

## UNiagaraStackStatelessEmitterGroup::SupportsSecondaryIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 48 · function

```
bool UNiagaraStackStatelessEmitterGroup::SupportsSecondaryIcon() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-392249"></a>

## UNiagaraStackStatelessEmitterGroup::GetSecondaryIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 53 · function

```
const FSlateBrush * UNiagaraStackStatelessEmitterGroup::GetSecondaryIconBrush() const
```

AST · строки 53–56

```
55 Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stack.LWEIcon")
```

<a id="sym-392250"></a>

## UNiagaraStackStatelessEmitterGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 58 · function

```
void UNiagaraStackStatelessEmitterGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 58–103

```
60 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
62 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
63 Если (StatelessEmitter != nullptr)
65   Если ( NiagaraStackStatelessEmitterGroupPrivate::bShowRawObject )
67     Объявляет — UNiagaraStackStatelessEmitterObjectItem* RawObjectItem = RawObjectItemWeak.Get();
68     Если (RawObjectItem == nullptr || RawObjectItem->GetStatelessEmitter() != StatelessEmitter)
70       Объявляет — bool bExpandedByDefault = false;
71       Записывает в RawObjectItem значение NewObject<UNiagaraStackStatelessEmitterObjectItem>(this)
72       Вызывает RawObjectItem->Initialize( CreateDefaultChildRequiredData(), StatelessEmitter, LOCTEXT("EmitterObjectDisplayName", "Raw Object"), bExpandedByDefault, FNiagaraStackObjectShared::FOnFilterDetailNodes())
78       Записывает в RawObjectItemWeak значение RawObjectItem
80     Вызывает NewChildren.Add(RawObjectItem)
83   Объявляет — UNiagaraStackStatelessEmitterObjectItem* FilteredObjectItem = FilteredObjectItemWeak.Get();
84   Если (FilteredObjectItem == nullptr || FilteredObjectItem->GetStatelessEmitter() != StatelessEmitter)
86     Объявляет — bool bExpandedByDefault = true;
87     Записывает в FilteredObjectItem значение NewObject<UNiagaraStackStatelessEmitterObjectItem>(this)
88     Вызывает FilteredObjectItem->Initialize( CreateDefaultChildRequiredData(), StatelessEmitter, LOCTEXT("EmitterPropertiesDisplayName", "Emitter Properties"), bExpandedByDefault, FNiagaraStackObjectShared::FOnFilterDetailNodes::CreateStatic(&UNiagaraStackStatelessEmitterGroup::FilterDetailNodes))
94     Записывает в FilteredObjectItemWeak значение FilteredObjectItem
96   Вызывает NewChildren.Add(FilteredObjectItem)
98 Иначе
100   Вызывает RawObjectItemWeak.Reset()
101   Вызывает FilteredObjectItemWeak.Reset()
```

<a id="sym-392251"></a>

## UNiagaraStackStatelessEmitterGroup::FilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 105 · function

```
void UNiagaraStackStatelessEmitterGroup::FilterDetailNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

AST · строки 105–123

```
107 Перебор — for (const TSharedRef<IDetailTreeNode>& SourceNode : InSourceNodes)
109   Объявляет — bool bIncludeNode = true;
110   Если (SourceNode->GetNodeType() == EDetailNodeType::Item)
112     Объявляет — TSharedPtr<IPropertyHandle> NodePropertyHandle = SourceNode->CreatePropertyHandle();
113     Если (NodePropertyHandle.IsValid() && NodePropertyHandle->HasMetaData("HideInStack"))
115       Записывает в bIncludeNode значение false
118   Если (bIncludeNode)
120     Вызывает OutFilteredNodes.Add(SourceNode)
```

<a id="sym-392252"></a>

## UNiagaraStackStatelessEmitterObjectItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 125 · function

```
void UNiagaraStackStatelessEmitterObjectItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter,FText InDisplayName,bool bInIsExpandedByDefault,FNiagaraStackObjectShared::FOnFilterDetailNodes InOnFilterDetailNodes)
```

AST · строки 125–132

```
127 Вызывает Super::Initialize(InRequiredEntryData, InStatelessEmitter->GetPathName() + TEXT("StatelessEmitterStackObjectItem"))
128 Записывает в StatelessEmitterWeak значение InStatelessEmitter
129 Записывает в DisplayName значение InDisplayName
130 Записывает в bIsExpandedByDefault значение bInIsExpandedByDefault
131 Записывает в OnFilterDetailNodes значение InOnFilterDetailNodes
```

<a id="sym-392253"></a>

## UNiagaraStackStatelessEmitterObjectItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.cpp, строка 134 · function

```
void UNiagaraStackStatelessEmitterObjectItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 134–169

```
136 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
137 Если (StatelessEmitter != nullptr)
139   Объявляет — UNiagaraStackObject* StatelessEmitterStackObject = StatelessEmitterStackObjectWeak.Get();
140   Если (StatelessEmitterStackObject == nullptr)
142     Объявляет — const bool bIsTopLevelObject = true;
143     Объявляет — const bool bHideTopLevelCategories = FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories(StatelessEmitter->GetClass());
144     Записывает в StatelessEmitterStackObject значение NewObject<UNiagaraStackObject>(this)
145     Вызывает StatelessEmitterStackObject->Initialize(CreateDefaultChildRequiredData(), StatelessEmitter, bIsTopLevelObject, bHideTopLevelCategories, GetStackEditorDataKey())
146     Вызывает StatelessEmitterStackObject->SetOnFilterDetailNodes(OnFilterDetailNodes, UNiagaraStackObject::EDetailNodeFilterMode::FilterAllNodes)
147     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyLayout(UNiagaraStatelessEmitter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraStatelessEmitterDetails::MakeInstance))
148     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraEmitterStateData::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraEmitterStatePropertyCustomization::MakeInstance))
149     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeFloatInstance))
150     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionVector2::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector2Instance))
151     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionVector3::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector3Instance))
152     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionPosition::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakePositionInstance))
153     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionColor::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeColorInstance))
154     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeFloatInstance))
155     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeVector2::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector2Instance))
156     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeVector3::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector3Instance))
157     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeColor::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeColorInstance))
158     Вызывает StatelessEmitterStackObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeInt::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionIntPropertyCustomization::MakeIntInstance))
159     Записывает в StatelessEmitterStackObjectWeak значение StatelessEmitterStackObject
161   Вызывает NewChildren.Add(StatelessEmitterStackObject)
163 Иначе
165   Вызывает StatelessEmitterStackObjectWeak.Reset()
168 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
```

<a id="sym-392254"></a>

## NiagaraStackStatelessEmitterSimulateGroupPrivate::TestCanPasteModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 30 · function

```
bool NiagaraStackStatelessEmitterSimulateGroupPrivate::TestCanPasteModules(UNiagaraStatelessEmitter * StatelessEmitter,const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage)
```

AST · строки 30–50

```
32 Если (StatelessEmitter)
34   Перебор — for (const UObject* ClipboardModuleObject : ClipboardContent->StatelessModules)
36     Объявляет — const UNiagaraStatelessModule* ClipboardModule = Cast<const UNiagaraStatelessModule>(ClipboardModuleObject);
37     Объявляет — UNiagaraStatelessModule* StatelessModule = ClipboardModule ? StatelessEmitter->GetModule(ClipboardModule->GetClass()) : nullptr;
38     Если (!StatelessModule)
40       Переходит к следующей итерации — continue;
43     Записывает в OutMessage значение LOCTEXT("CanPasteStatelessModules", "Paste module data, either adding or replacing existing module.")
44     Возвращает true
48 Записывает в OutMessage значение LOCTEXT("CanPasteStatelessModuleUnsupported", "Incompatible or no data to paste.")
49 Возвращает false
```

<a id="sym-392255"></a>

## NiagaraStackStatelessEmitterSimulateGroupPrivate::GetPasteModulesTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 52 · function

```
FText NiagaraStackStatelessEmitterSimulateGroupPrivate::GetPasteModulesTransactionText(const UNiagaraClipboardContent * ClipboardContent)
```

AST · строки 52–55

```
54 Возвращает LOCTEXT("PasteStatelessModulesTransaction", "Paste modules(s).")
```

<a id="sym-392256"></a>

## NiagaraStackStatelessEmitterSimulateGroupPrivate::PasteModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 57 · function

```
TArray<UObject * > NiagaraStackStatelessEmitterSimulateGroupPrivate::PasteModules(UNiagaraStatelessEmitter * StatelessEmitter,const UNiagaraClipboardContent * ClipboardContent)
```

AST · строки 57–88

```
59 Объявляет — TArray<UObject*> ModifiedObjects;
60 Если (StatelessEmitter)
62   Перебор — for (const UObject* ClipboardModuleObject : ClipboardContent->StatelessModules)
64     Объявляет — const UNiagaraStatelessModule* ClipboardModule = Cast<const UNiagaraStatelessModule>(ClipboardModuleObject);
65     Объявляет — UNiagaraStatelessModule* StatelessModule = ClipboardModule ? StatelessEmitter->GetModule(ClipboardModule->GetClass()) : nullptr;
66     Если (!StatelessModule)
68       Переходит к следующей итерации — continue;
71     Вызывает StatelessModule->Modify()
73     Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
74     Записывает в CopyParams.bDoDelta значение false
75     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(const_cast<UNiagaraStatelessModule*>(ClipboardModule), StatelessModule, CopyParams)
77     Если (StatelessModule->CanDisableModule())
79       Вызывает StatelessModule->SetIsModuleEnabled(ClipboardModule->IsModuleEnabled())
81     Вызывает StatelessModule->PostEditChange()
83     Вызывает ModifiedObjects.Add(StatelessModule)
87 Возвращает ModifiedObjects
```

<a id="sym-392257"></a>

## FNiagaraStatelessEmitterAddModuleAction::FNiagaraStatelessEmitterAddModuleAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 95 · function

```
FNiagaraStatelessEmitterAddModuleAction::FNiagaraStatelessEmitterAddModuleAction(UNiagaraStatelessModule * StatelessModule)
```

AST · строки 95–99

```
97 Записывает в StatelessModuleWeak значение StatelessModule
98 Записывает в DisplayName значение StatelessModule->GetClass()->GetDisplayNameText()
```

<a id="sym-392258"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 101 · function

```
UNiagaraStatelessModule * FNiagaraStatelessEmitterAddModuleAction::GetModule() const
```

Возвращает результат StatelessModuleWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает StatelessModuleWeak.Get()
```

<a id="sym-392259"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 103 · function

```
TArray<FString> FNiagaraStatelessEmitterAddModuleAction::GetCategories() const
```

AST · строки 103–103

```
103 Возвращает Categories
```

<a id="sym-392260"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 104 · function

```
FText FNiagaraStatelessEmitterAddModuleAction::GetDisplayName() const
```

AST · строки 104–104

```
104 Возвращает DisplayName
```

<a id="sym-392261"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 105 · function

```
FText FNiagaraStatelessEmitterAddModuleAction::GetDescription() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает FText()
```

<a id="sym-392262"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetKeywords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 106 · function

```
FText FNiagaraStatelessEmitterAddModuleAction::GetKeywords() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FText()
```

<a id="sym-392263"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetFavoritesData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 107 · function

```
TOptional<FNiagaraFavoritesActionData> FNiagaraStatelessEmitterAddModuleAction::GetFavoritesData() const
```

AST · строки 107–107

```
107 Возвращает TOptional<FNiagaraFavoritesActionData>()
```

<a id="sym-392264"></a>

## FNiagaraStatelessEmitterAddModuleAction::IsInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 108 · function

```
bool FNiagaraStatelessEmitterAddModuleAction::IsInLibrary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-392265"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 109 · function

```
FNiagaraActionSourceData FNiagaraStatelessEmitterAddModuleAction::GetSourceData() const
```

Возвращает результат FNiagaraActionSourceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает FNiagaraActionSourceData()
```

<a id="sym-392266"></a>

## FNiagaraStatelessEmitterAddModuleAction::GetPreviewMoviePath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 110 · function

```
TOptional<FSoftObjectPath> FNiagaraStatelessEmitterAddModuleAction::GetPreviewMoviePath() const
```

AST · строки 110–110

```
110 Возвращает {}
```

<a id="sym-392267"></a>

## FNiagaraStatelessEmitterSimulateGroupAddUtilities::FNiagaraStatelessEmitterSimulateGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 121 · function

```
FNiagaraStatelessEmitterSimulateGroupAddUtilities::FNiagaraStatelessEmitterSimulateGroupAddUtilities(UNiagaraStatelessEmitter & StatelessEmitter,UNiagaraStackEditorData & StackEditorData,FOnItemAdded InOnItemAdded)
```

AST · строки 121–126

```
122 Инициализирует — : TNiagaraStackItemGroupAddUtilities<UNiagaraStatelessModule*>(LOCTEXT("ModuleName", "Module"), EAddMode::AddFromAction, true, false, InOnItemAdded)
124 Записывает в StatelessEmitterWeak значение &StatelessEmitter
125 Записывает в StackEditorDataWeak значение &StackEditorData
```

<a id="sym-392268"></a>

## FNiagaraStatelessEmitterSimulateGroupAddUtilities::AddItemDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 128 · function

```
void FNiagaraStatelessEmitterSimulateGroupAddUtilities::AddItemDirectly()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает unimplemented()
```

<a id="sym-392269"></a>

## FNiagaraStatelessEmitterSimulateGroupAddUtilities::GenerateAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 130 · function

```
void FNiagaraStatelessEmitterSimulateGroupAddUtilities::GenerateAddActions(TArray<TSharedRef<INiagaraStackItemGroupAddAction>> & OutAddActions,const FNiagaraStackItemGroupAddOptions & AddProperties=FNiagaraStackItemGroupAddOptions ()) const
```

AST · строки 130–148

```
132 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
133 Объявляет — UNiagaraStackEditorData* StackEditorData = StackEditorDataWeak.Get();
134 Если (StatelessEmitter != nullptr && StackEditorData != nullptr)
136   Перебор — for (UNiagaraStatelessModule* StatelessModule : StatelessEmitter->GetModules())
138     Если (StatelessModule->IsModuleEnabled() == false && StackEditorData->GetStatelessModuleShowWhenDisabled(UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey(StatelessModule)) == false)
141       Если (FNiagaraEditorUtilities::IsClassVisibileInGlobalFilter(StatelessModule->GetClass()))
143         Вызывает OutAddActions.Add(MakeShared<FNiagaraStatelessEmitterAddModuleAction>(StatelessModule))
```

<a id="sym-392270"></a>

## FNiagaraStatelessEmitterSimulateGroupAddUtilities::ExecuteAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 150 · function

```
void FNiagaraStatelessEmitterSimulateGroupAddUtilities::ExecuteAddAction(TSharedRef<INiagaraStackItemGroupAddAction> AddAction,int32 TargetIndex)
```

AST · строки 150–165

```
152 Объявляет — TSharedRef<FNiagaraStatelessEmitterAddModuleAction> AddModuleAction = StaticCastSharedRef<FNiagaraStatelessEmitterAddModuleAction>(AddAction);
153 Объявляет — UNiagaraStatelessModule* StatelessModule = AddModuleAction->GetModule();
154 Объявляет — UNiagaraStackEditorData* StackEditorData = StackEditorDataWeak.Get();
155 Если (StatelessModule != nullptr && StackEditorData != nullptr)
157   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddStatelessModuleTransaction", "Add module."));
158   Вызывает StatelessModule->Modify()
159   Вызывает StatelessModule->SetIsModuleEnabled(true)
160   Вызывает StatelessModule->PostEditChange()
161   Вызывает StackEditorData->Modify()
162   Вызывает StackEditorData->SetStatelessModuleShowWhenDisabled(UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey(StatelessModule), true)
163   Вызывает OnItemAdded.ExecuteIfBound(StatelessModule)
```

<a id="sym-392271"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 172 · function

```
void UNiagaraStackStatelessEmitterSimulateGroup::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter)
```

AST · строки 172–184

```
174 Записывает в AddUtilities значение MakeShared<FNiagaraStatelessEmitterSimulateGroupAddUtilities>(*InStatelessEmitter, *InRequiredEntryData.StackEditorData, FNiagaraStatelessEmitterSimulateGroupAddUtilities::FOnItemAdded::CreateUObject(this, &UNiagaraStackStatelessEmitterSimulateGroup::ModuleAdded))
176 Вызывает Super::Initialize( InRequiredEntryData, LOCTEXT("EmitterStatelessSimulateGroupDisplayName", "Simulate"), LOCTEXT("EmitterStatelessSimulateGroupToolTip", "Data related to the simulation of the particles"), AddUtilities.Get())
181 Записывает в StatelessEmitterWeak значение InStatelessEmitter
183 Вызывает InStatelessEmitter->GetOnTemplateChanged().AddUObject(this, &UNiagaraStackStatelessEmitterSimulateGroup::OnTemplateChanged)
```

<a id="sym-392272"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 186 · function

```
const FSlateBrush * UNiagaraStackStatelessEmitterSimulateGroup::GetIconBrush() const
```

AST · строки 186–189

```
188 Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stateless.UpdateIcon")
```

<a id="sym-392273"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 191 · function

```
bool UNiagaraStackStatelessEmitterSimulateGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

AST · строки 191–194

```
193 Возвращает NiagaraStackStatelessEmitterSimulateGroupPrivate::TestCanPasteModules(GetStatelessEmitter(), ClipboardContent, OutMessage)
```

<a id="sym-392274"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 196 · function

```
FText UNiagaraStackStatelessEmitterSimulateGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

Возвращает результат NiagaraStackStatelessEmitterSimulateGroupPrivate::GetPasteModulesTransactionText с аргументами ClipboardContent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает NiagaraStackStatelessEmitterSimulateGroupPrivate::GetPasteModulesTransactionText(ClipboardContent)
```

<a id="sym-392275"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 201 · function

```
void UNiagaraStackStatelessEmitterSimulateGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

AST · строки 201–209

```
203 Объявляет — TArray<UObject*> ModifiedObjects = NiagaraStackStatelessEmitterSimulateGroupPrivate::PasteModules(GetStatelessEmitter(), ClipboardContent);
204 Если (ModifiedObjects.Num() > 0)
206   Вызывает OnDataObjectModified().Broadcast(ModifiedObjects, ENiagaraDataObjectChange::Changed)
207   Вызывает RefreshChildren()
```

<a id="sym-392276"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::OnTemplateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 211 · function

```
void UNiagaraStackStatelessEmitterSimulateGroup::OnTemplateChanged()
```

AST · строки 211–217

```
213 Если (IsFinalized() == false)
215   Вызывает RefreshChildren()
```

<a id="sym-392277"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 219 · function

```
void UNiagaraStackStatelessEmitterSimulateGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 219–248

```
221 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
223 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
224 Если (StatelessEmitter != nullptr)
226   Перебор — for (UNiagaraStatelessModule* StatelessModule : StatelessEmitter->GetModules())
228     Объявляет — FString ModuleStackEditorDataKey = UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey(StatelessModule);
229     Если (StatelessModule->CanDisableModule() && StatelessModule->IsModuleEnabled() == false && GetStackEditorData().GetStatelessModuleShowWhenDisabled(ModuleStackEditorDataKey) == false)
234       Переходит к следующей итерации — continue;
237     Объявляет — UNiagaraStackStatelessModuleItem* ModuleItem = FindCurrentChildOfTypeByPredicate<UNiagaraStackStatelessModuleItem>(CurrentChildren, [StatelessModule](const UNiagaraStackStatelessModuleItem* CurrentChild) { return CurrentChild->GetStatelessModule() == StatelessModule; });
239     Если (ModuleItem == nullptr)
241       Записывает в ModuleItem значение NewObject<UNiagaraStackStatelessModuleItem>(this)
242       Вызывает ModuleItem->Initialize(CreateDefaultChildRequiredData(), StatelessModule)
243       Вызывает ModuleItem->OnModifiedGroupItems().AddUObject(this, &UNiagaraStackStatelessEmitterSimulateGroup::ModuleModifiedGroupItems)
245     Вызывает NewChildren.Add(ModuleItem)
```

<a id="sym-392278"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::RefreshChildrenInternal::__anonef8d5c280102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 238 · function

```
UNiagaraStackStatelessEmitterSimulateGroup::RefreshChildrenInternal::__anonef8d5c280102(const UNiagaraStackStatelessModuleItem* CurrentChild)
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [StatelessModule]
238 Возвращает CurrentChild->GetStatelessModule() == StatelessModule
```

<a id="sym-392279"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::ModuleAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 250 · function

```
void UNiagaraStackStatelessEmitterSimulateGroup::ModuleAdded(UNiagaraStatelessModule * StatelessModule)
```

AST · строки 250–256

```
252 Вызывает GetSystemViewModel()->GetSelectionViewModel()->EmptySelection()
253 Вызывает GetSystemViewModel()->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectDeferred(StatelessModule)
254 Вызывает OnDataObjectModified().Broadcast({ StatelessModule }, ENiagaraDataObjectChange::Changed)
255 Вызывает RefreshChildren()
```

<a id="sym-392280"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::ModuleModifiedGroupItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 258 · function

```
void UNiagaraStackStatelessEmitterSimulateGroup::ModuleModifiedGroupItems()
```

Передаёт управление RefreshChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает RefreshChildren()
```

<a id="sym-392281"></a>

## UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 263 · function

```
FString UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey(const UNiagaraStatelessModule * InStatelessModule)
```

AST · строки 263–266

```
265 Возвращает FString::Printf(TEXT("StatelessModuleItem-%s"), *InStatelessModule->GetName())
```

<a id="sym-392282"></a>

## UNiagaraStackStatelessModuleItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 268 · function

```
void UNiagaraStackStatelessModuleItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessModule * InStatelessModule)
```

AST · строки 268–273

```
270 Вызывает Super::Initialize(InRequiredEntryData, GenerateStackEditorDataKey(InStatelessModule))
271 Записывает в StatelessModuleWeak значение InStatelessModule
272 Записывает в DisplayName значение InStatelessModule->GetClass()->GetDisplayNameText()
```

<a id="sym-392283"></a>

## UNiagaraStackStatelessModuleItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 275 · function

```
FText UNiagaraStackStatelessModuleItem::GetTooltipText() const
```

AST · строки 275–285

```
277 Если (UNiagaraStatelessModule* Module = StatelessModuleWeak.Get())
279   Если (UClass* ModuleClass = Module->GetClass())
281     Возвращает ModuleClass->GetToolTipText()
284 Возвращает Super::GetTooltipText()
```

<a id="sym-392284"></a>

## UNiagaraStackStatelessModuleItem::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 287 · function

```
bool UNiagaraStackStatelessModuleItem::TestCanCopyWithMessage(FText & OutMessage) const
```

AST · строки 287–296

```
289 Если (UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get())
291   Записывает в OutMessage значение LOCTEXT("CanCopyStatelessModule", "Copy module to the clipboard.")
292   Возвращает true
294 Записывает в OutMessage значение LOCTEXT("CanCopyStatelessModuleUnsupported", "This module does not support copy.")
295 Возвращает false
```

<a id="sym-392285"></a>

## UNiagaraStackStatelessModuleItem::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 298 · function

```
void UNiagaraStackStatelessModuleItem::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

AST · строки 298–307

```
300 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
301 Если (StatelessModule == nullptr)
303   Завершает вызов без значения
306 Вызывает ClipboardContent->StatelessModules.Add(StaticDuplicateObject(StatelessModule, ClipboardContent))
```

<a id="sym-392286"></a>

## UNiagaraStackStatelessModuleItem::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 309 · function

```
bool UNiagaraStackStatelessModuleItem::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

AST · строки 309–312

```
311 Возвращает NiagaraStackStatelessEmitterSimulateGroupPrivate::TestCanPasteModules(GetStatelessEmitter(), ClipboardContent, OutMessage)
```

<a id="sym-392287"></a>

## UNiagaraStackStatelessModuleItem::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 314 · function

```
FText UNiagaraStackStatelessModuleItem::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

Возвращает результат NiagaraStackStatelessEmitterSimulateGroupPrivate::GetPasteModulesTransactionText с аргументами ClipboardContent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает NiagaraStackStatelessEmitterSimulateGroupPrivate::GetPasteModulesTransactionText(ClipboardContent)
```

<a id="sym-392288"></a>

## UNiagaraStackStatelessModuleItem::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 319 · function

```
void UNiagaraStackStatelessModuleItem::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

AST · строки 319–328

```
321 Объявляет — TArray<UObject*> ModifiedObjects = NiagaraStackStatelessEmitterSimulateGroupPrivate::PasteModules(GetStatelessEmitter(), ClipboardContent);
322 Если (ModifiedObjects.Num() > 0)
324   Вызывает OnDataObjectModified().Broadcast(ModifiedObjects, ENiagaraDataObjectChange::Changed)
325   Вызывает GetStackEditorData().Modify()
326   Вызывает OnModifiedGroupItems().Broadcast()
```

<a id="sym-392289"></a>

## UNiagaraStackStatelessModuleItem::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 330 · function

```
bool UNiagaraStackStatelessModuleItem::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

AST · строки 330–343

```
332 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
333 Если (StatelessModule != nullptr)
335   Если (StatelessModule->CanDisableModule())
337     Записывает в OutCanDeleteMessage значение LOCTEXT("DeleteStatelessModule", "Delete this module.")
338     Возвращает true
341 Записывает в OutCanDeleteMessage значение LOCTEXT("DeleteStatelessModuleUnsupported", "This module does not support being deleted.")
342 Возвращает false
```

<a id="sym-392290"></a>

## UNiagaraStackStatelessModuleItem::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 345 · function

```
FText UNiagaraStackStatelessModuleItem::GetDeleteTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "DeleteStatelessModuleTransaction", "Delete module from lightweight emitter.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает LOCTEXT("DeleteStatelessModuleTransaction", "Delete module from lightweight emitter.")
```

<a id="sym-392291"></a>

## UNiagaraStackStatelessModuleItem::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 350 · function

```
void UNiagaraStackStatelessModuleItem::Delete()
```

AST · строки 350–371

```
352 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
353 Если (StatelessModule != nullptr && StatelessModule->CanDisableModule())
355   Вызывает StatelessModule->Modify()
357   Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
358   Записывает в CopyParams.bDoDelta значение false
359   Вызывает UEngine::CopyPropertiesForUnrelatedObjects(StatelessModule->GetClass()->GetDefaultObject(), StatelessModule, CopyParams)
362   Вызывает StatelessModule->PostInitProperties()
364   Вызывает StatelessModule->SetIsModuleEnabled(false)
365   Вызывает StatelessModule->PostEditChange()
366   Вызывает OnDataObjectModified().Broadcast({ StatelessModule }, ENiagaraDataObjectChange::Changed)
367   Вызывает GetStackEditorData().Modify()
368   Вызывает GetStackEditorData().SetStatelessModuleShowWhenDisabled(GetStackEditorDataKey(), false)
369   Вызывает OnModifiedGroupItems().Broadcast()
```

<a id="sym-392292"></a>

## UNiagaraStackStatelessModuleItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 373 · function

```
bool UNiagaraStackStatelessModuleItem::SupportsChangeEnabled() const
```

AST · строки 373–377

```
375 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
376 Возвращает StatelessModule != nullptr && StatelessModule->CanDisableModule()
```

<a id="sym-392293"></a>

## UNiagaraStackStatelessModuleItem::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 379 · function

```
bool UNiagaraStackStatelessModuleItem::GetIsEnabled() const
```

AST · строки 379–383

```
381 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
382 Возвращает StatelessModule != nullptr && StatelessModule->IsModuleEnabled()
```

<a id="sym-392294"></a>

## UNiagaraStackStatelessModuleItem::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 385 · function

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessModuleItem::GetStatelessEmitter() const
```

AST · строки 385–389

```
387 Объявляет — UNiagaraStatelessModule* StatelessModule = GetStatelessModule();
388 Возвращает StatelessModule ? StatelessModule->GetTypedOuter<UNiagaraStatelessEmitter>() : nullptr
```

<a id="sym-392295"></a>

## UNiagaraStackStatelessModuleItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 391 · function

```
void UNiagaraStackStatelessModuleItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 391–451

```
393 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
395 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
396 Если (StatelessModule != nullptr)
398   Объявляет — UNiagaraStackObject* ModuleObject = ModuleObjectWeak.Get();
399   Если (ModuleObject == nullptr || ModuleObject->GetObject() != StatelessModule)
401     Объявляет — const bool bIsInTopLevelObject = true;
402     Объявляет — const bool bHideTopLevelCategories = FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories(StatelessModule->GetClass());
403     Записывает в ModuleObject значение NewObject<UNiagaraStackObject>(this)
404     Вызывает ModuleObject->Initialize(CreateDefaultChildRequiredData(), StatelessModule, bIsInTopLevelObject, bHideTopLevelCategories, GetStackEditorDataKey())
405     Вызывает ModuleObject->SetOnFilterDetailNodes(FNiagaraStackObjectShared::FOnFilterDetailNodes::CreateStatic(&UNiagaraStackStatelessModuleItem::FilterDetailNodes), UNiagaraStackObject::EDetailNodeFilterMode::FilterAllNodes)
406     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeFloatInstance))
407     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionVector2::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector2Instance))
408     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionVector3::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector3Instance))
409     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionPosition::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakePositionInstance))
410     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionColor::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeColorInstance))
411     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeFloatInstance))
412     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeVector2::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector2Instance))
413     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeVector3::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector3Instance))
414     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeColor::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeColorInstance))
415     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeRotator::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeRotatorInstance))
416     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeInt::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionIntPropertyCustomization::MakeIntInstance))
417     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionCurveFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeFloatInstance))
418     Вызывает ModuleObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionCurveVector3::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeVector3Instance))
419     Записывает в ModuleObjectWeak значение ModuleObject
421   Вызывает NewChildren.Add(ModuleObject)
423   Если (bGeneratedHeaderValueHandlers == false)
425     Записывает в bGeneratedHeaderValueHandlers значение true
426     Вызывает FNiagaraStackItemPropertyHeaderValueShared::GenerateHeaderValueHandlers(*StatelessModule, nullptr, *StatelessModule->GetClass(), FSimpleDelegate::CreateUObject(this, &UNiagaraStackStatelessModuleItem::OnHeaderValueChanged), HeaderValueHandlers)
427     Если (StatelessModule->CanDebugDraw())
430       Если ( FBoolProperty* DebugDrawProperty = GetDebugDrawProperty() )
432         Вызывает HeaderValueHandlers.Add(MakeShared<FNiagaraStackItemPropertyHeaderValue>( *StatelessModule, nullptr, *DebugDrawProperty, FSimpleDelegate::CreateUObject(this, &UNiagaraStackStatelessModuleItem::OnHeaderValueChanged)))
438   Иначе
440     Перебор — for (TSharedRef<FNiagaraStackItemPropertyHeaderValue> HeaderValueHandler : HeaderValueHandlers)
442       Вызывает HeaderValueHandler->Refresh()
446 Иначе
448   Вызывает ModuleObjectWeak.Reset()
449   Вызывает HeaderValueHandlers.Empty()
```

<a id="sym-392296"></a>

## UNiagaraStackStatelessModuleItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 453 · function

```
void UNiagaraStackStatelessModuleItem::SetIsEnabledInternal(bool bInIsEnabled)
```

AST · строки 453–467

```
455 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
456 Если (StatelessModule != nullptr && StatelessModule->CanDisableModule() && StatelessModule->IsModuleEnabled() != bInIsEnabled)
458   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ChangeStatelessModuleEnabledTransaction", "Change module enabled"));
459   Вызывает StatelessModule->Modify()
460   Вызывает StatelessModule->SetIsModuleEnabled(bInIsEnabled)
461   Вызывает StatelessModule->PostEditChange()
462   Вызывает GetStackEditorData().Modify()
463   Вызывает GetStackEditorData().SetStatelessModuleShowWhenDisabled(GetStackEditorDataKey(), true)
464   Вызывает OnDataObjectModified().Broadcast({ StatelessModule }, ENiagaraDataObjectChange::Changed)
465   Вызывает RefreshChildren()
```

<a id="sym-392297"></a>

## UNiagaraStackStatelessModuleItem::GetHeaderValueHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 469 · function

```
void UNiagaraStackStatelessModuleItem::GetHeaderValueHandlers(TArray<TSharedRef<INiagaraStackItemHeaderValueHandler>> & OutHeaderValueHandlers) const
```

AST · строки 469–476

```
471 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
472 Если (StatelessModule != nullptr)
474   Вызывает OutHeaderValueHandlers.Append(HeaderValueHandlers)
```

<a id="sym-392298"></a>

## UNiagaraStackStatelessModuleItem::SupportsDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 478 · function

```
bool UNiagaraStackStatelessModuleItem::SupportsDebugDraw() const
```

AST · строки 478–482

```
480 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
481 Возвращает StatelessModule ? StatelessModule->CanDebugDraw() : false
```

<a id="sym-392299"></a>

## UNiagaraStackStatelessModuleItem::GetDebugDrawTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 484 · function

```
TOptional<FText> UNiagaraStackStatelessModuleItem::GetDebugDrawTooltip() const
```

AST · строки 484–492

```
486 Объявляет — TOptional<FText> Tooltip;
487 Если (FBoolProperty* DebugDrawProperty = GetDebugDrawProperty())
489   Записывает в Tooltip значение DebugDrawProperty->GetToolTipText()
491 Возвращает Tooltip
```

<a id="sym-392300"></a>

## UNiagaraStackStatelessModuleItem::IsDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 494 · function

```
bool UNiagaraStackStatelessModuleItem::IsDebugDrawEnabled() const
```

AST · строки 494–498

```
496 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
497 Возвращает StatelessModule ? StatelessModule->IsDebugDrawEnabled() : false
```

<a id="sym-392301"></a>

## UNiagaraStackStatelessModuleItem::SetDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 500 · function

```
void UNiagaraStackStatelessModuleItem::SetDebugDrawEnabled(bool bInEnabled)
```

AST · строки 500–516

```
502 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
503 Объявляет — FBoolProperty* DebugDrawProperty = GetDebugDrawProperty();
504 Если (StatelessModule && DebugDrawProperty)
506   Объявляет — FScopedTransaction ScopedTransaction(FText::Format(LOCTEXT("SetDebugDrawEnabled", "Change {0}"), DebugDrawProperty->GetDisplayNameText()));
507   Вызывает StatelessModule->Modify()
509   Вызывает DebugDrawProperty->SetPropertyValue(DebugDrawProperty->ContainerPtrToValuePtr<void>(StatelessModule), bInEnabled)
511   Объявляет — FPropertyChangedEvent PropertyChangedEvent(DebugDrawProperty);
512   Вызывает StatelessModule->PostEditChangeProperty(PropertyChangedEvent)
514   Вызывает OnHeaderValueChanged()
```

<a id="sym-392302"></a>

## UNiagaraStackStatelessModuleItem::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 518 · function

```
const UNiagaraStackEntry::FCollectedUsageData & UNiagaraStackStatelessModuleItem::GetCollectedUsageData() const
```

Границы Ctags · строки 518–544

```
520 Если (CachedCollectedUsageData.IsSet() == false)
522   Записывает в CachedCollectedUsageData значение FCollectedUsageData()
524   Объявляет — INiagaraParameterPanelViewModel* ParamVM = GetSystemViewModel()->GetParameterPanelViewModel();
525   Объявляет — const UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
526   Объявляет — const UNiagaraStatelessEmitter* StatelessEmitter = StatelessModule ? StatelessModule->GetTypedOuter<const UNiagaraStatelessEmitter>() : nullptr;
527   Если ( ParamVM && StatelessModule && StatelessEmitter )
529     Вызывает StatelessEmitter->GatherSimulationAttributeReferences( StatelessModule, [this, &ParamVM](FName WhereForm, const FNiagaraVariableBase& Variable, bool bRead, bool bWrite) { if (ParamVM->IsVariableSelected(Variable)) { CachedCollectedUsageData.GetValue().bHasReferencedParameterRead |= bRead; CachedCollectedUsageData.GetValue().bHasReferencedParameterWrite |= bWrite; } } )
543 Возвращает CachedCollectedUsageData.GetValue()
```

<a id="sym-392303"></a>

## UNiagaraStackStatelessModuleItem::GetCollectedUsageData::__anonef8d5c280202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 532 · function

```
UNiagaraStackStatelessModuleItem::GetCollectedUsageData::__anonef8d5c280202(FName WhereForm, const FNiagaraVariableBase& Variable, bool bRead, bool bWrite)
```

Лямбда AST · строки 532–538

```
531 Захват лямбды — [this, &ParamVM]
533 Если (ParamVM->IsVariableSelected(Variable))
535   Обновляет CachedCollectedUsageData.GetValue().bHasReferencedParameterRead операцией |= с bRead
536   Обновляет CachedCollectedUsageData.GetValue().bHasReferencedParameterWrite операцией |= с bWrite
```

<a id="sym-392304"></a>

## UNiagaraStackStatelessModuleItem::FilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 546 · function

```
void UNiagaraStackStatelessModuleItem::FilterDetailNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

AST · строки 546–564

```
548 Перебор — for (const TSharedRef<IDetailTreeNode>& SourceNode : InSourceNodes)
550   Объявляет — bool bIncludeNode = true;
551   Если (SourceNode->GetNodeType() == EDetailNodeType::Item)
553     Объявляет — TSharedPtr<IPropertyHandle> NodePropertyHandle = SourceNode->CreatePropertyHandle();
554     Если (NodePropertyHandle.IsValid() && (NodePropertyHandle->HasMetaData("HideInStack") || NodePropertyHandle->HasMetaData("ShowInStackItemHeader")))
556       Записывает в bIncludeNode значение false
559   Если (bIncludeNode)
561     Вызывает OutFilteredNodes.Add(SourceNode)
```

<a id="sym-392305"></a>

## UNiagaraStackStatelessModuleItem::OnHeaderValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 566 · function

```
void UNiagaraStackStatelessModuleItem::OnHeaderValueChanged()
```

AST · строки 566–575

```
568 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
569 Если (StatelessModule != nullptr)
571   Объявляет — TArray<UObject*> ChangedObjects;
572   Вызывает ChangedObjects.Add(StatelessModule)
573   Вызывает OnDataObjectModified().Broadcast(ChangedObjects, ENiagaraDataObjectChange::Changed)
```

<a id="sym-392306"></a>

## UNiagaraStackStatelessModuleItem::GetDebugDrawProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.cpp, строка 577 · function

```
FBoolProperty * UNiagaraStackStatelessModuleItem::GetDebugDrawProperty() const
```

AST · строки 577–587

```
579 Объявляет — UNiagaraStatelessModule* StatelessModule = StatelessModuleWeak.Get();
580 Если (StatelessModule == nullptr)
582   Возвращает nullptr
585 Объявляет — UClass* ModuleClass = StatelessModule->GetClass();
586 Возвращает CastField<FBoolProperty>(ModuleClass->FindPropertyByName(UNiagaraStatelessModule::PrivateMemberNames::bDebugDrawEnabled))
```

<a id="sym-392307"></a>

## NiagaraStackStatelessEmitterSpawnGroupPrivate::ConvertPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 29 · function

```
TOptional<FNiagaraStatelessSpawnInfo> NiagaraStackStatelessEmitterSpawnGroupPrivate::ConvertPortableValue(const FNiagaraClipboardPortableValue & PortableValue)
```

AST · строки 29–39

```
31 Объявляет — TOptional<FNiagaraStatelessSpawnInfo> ReturnValue;
33 Объявляет — FNiagaraStatelessSpawnInfo TempSpawnInfo;
34 Если (PortableValue.TryUpdateStructValue(*FNiagaraStatelessSpawnInfo::StaticStruct(), reinterpret_cast<uint8*>(&TempSpawnInfo)))
36   Записывает в ReturnValue значение TempSpawnInfo
38 Возвращает ReturnValue
```

<a id="sym-392308"></a>

## NiagaraStackStatelessEmitterSpawnGroupPrivate::TestCanPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 41 · function

```
bool NiagaraStackStatelessEmitterSpawnGroupPrivate::TestCanPaste(UNiagaraStatelessEmitter * StatelessEmitter,const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage)
```

AST · строки 41–57

```
43 Если (StatelessEmitter)
45   Перебор — for (const FNiagaraClipboardPortableValue& PortableValue : ClipboardContent->PortableValues)
47     Если (ConvertPortableValue(PortableValue).IsSet())
49       Записывает в OutMessage значение LOCTEXT("CanPasteSpawnInfo", "Paste spawn info(s).")
50       Возвращает true
55 Записывает в OutMessage значение LOCTEXT("CanPasteSpawnInfoUnsupported", "Incompatible or no data to paste.")
56 Возвращает false
```

<a id="sym-392309"></a>

## NiagaraStackStatelessEmitterSpawnGroupPrivate::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 59 · function

```
FText NiagaraStackStatelessEmitterSpawnGroupPrivate::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent)
```

AST · строки 59–62

```
61 Возвращает LOCTEXT("PasteSpawnInfoTransaction", "Paste spawn info(s).")
```

<a id="sym-392310"></a>

## NiagaraStackStatelessEmitterSpawnGroupPrivate::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 64 · function

```
bool NiagaraStackStatelessEmitterSpawnGroupPrivate::Paste(UNiagaraStatelessEmitter * StatelessEmitter,const UNiagaraClipboardContent * ClipboardContent)
```

AST · строки 64–95

```
66 Объявляет — bool bHasPastedValues = false;
67 Если (StatelessEmitter)
69   Перебор — for (const FNiagaraClipboardPortableValue& PortableValue : ClipboardContent->PortableValues)
71     Объявляет — TOptional<FNiagaraStatelessSpawnInfo> NewSpawnInfo = ConvertPortableValue(PortableValue);
72     Если (!NewSpawnInfo.IsSet())
74       Переходит к следующей итерации — continue;
77     Если (!bHasPastedValues)
79       Записывает в bHasPastedValues значение true
80       Вызывает StatelessEmitter->Modify()
83     Объявляет — FNiagaraStatelessSpawnInfo& SpawnInfo = StatelessEmitter->AddSpawnInfo();
84     Записывает в SpawnInfo значение NewSpawnInfo.GetValue()
85     Записывает в SpawnInfo.SourceId значение FGuid::NewGuid()
88   Если (bHasPastedValues)
90     Вызывает StatelessEmitter->PostEditChange()
94 Возвращает bHasPastedValues
```

<a id="sym-392311"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::FNiagaraStatelessEmitterAddSpawnInfoAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 101 · function

```
FNiagaraStatelessEmitterAddSpawnInfoAction::FNiagaraStatelessEmitterAddSpawnInfoAction(ENiagaraStatelessSpawnInfoType InSpawnInfoType)
```

AST · строки 101–105

```
102 Инициализирует — : SpawnInfoType(InSpawnInfoType) , DisplayName(UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName(InSpawnInfoType))
104 Пустое тело функции.
```

<a id="sym-392312"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetSpawnInfoType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 107 · function

```
ENiagaraStatelessSpawnInfoType FNiagaraStatelessEmitterAddSpawnInfoAction::GetSpawnInfoType() const
```

AST · строки 107–107

```
107 Возвращает SpawnInfoType
```

<a id="sym-392313"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 109 · function

```
TArray<FString> FNiagaraStatelessEmitterAddSpawnInfoAction::GetCategories() const
```

AST · строки 109–109

```
109 Возвращает Categories
```

<a id="sym-392314"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 110 · function

```
FText FNiagaraStatelessEmitterAddSpawnInfoAction::GetDisplayName() const
```

AST · строки 110–110

```
110 Возвращает DisplayName
```

<a id="sym-392315"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 111 · function

```
FText FNiagaraStatelessEmitterAddSpawnInfoAction::GetDescription() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает FText()
```

<a id="sym-392316"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetKeywords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 112 · function

```
FText FNiagaraStatelessEmitterAddSpawnInfoAction::GetKeywords() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает FText()
```

<a id="sym-392317"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetFavoritesData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 113 · function

```
TOptional<FNiagaraFavoritesActionData> FNiagaraStatelessEmitterAddSpawnInfoAction::GetFavoritesData() const
```

AST · строки 113–113

```
113 Возвращает TOptional<FNiagaraFavoritesActionData>()
```

<a id="sym-392318"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::IsInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 114 · function

```
bool FNiagaraStatelessEmitterAddSpawnInfoAction::IsInLibrary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-392319"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 115 · function

```
FNiagaraActionSourceData FNiagaraStatelessEmitterAddSpawnInfoAction::GetSourceData() const
```

Возвращает результат FNiagaraActionSourceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает FNiagaraActionSourceData()
```

<a id="sym-392320"></a>

## FNiagaraStatelessEmitterAddSpawnInfoAction::GetPreviewMoviePath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 116 · function

```
TOptional<FSoftObjectPath> FNiagaraStatelessEmitterAddSpawnInfoAction::GetPreviewMoviePath() const
```

AST · строки 116–116

```
116 Возвращает {}
```

<a id="sym-392321"></a>

## FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::FNiagaraStackStatelessEmitterSpawnGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 128 · function

```
FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::FNiagaraStackStatelessEmitterSpawnGroupAddUtilities(UNiagaraStatelessEmitter * StatelessEmitter,FOnItemAdded InOnItemAdded)
```

AST · строки 128–132

```
129 Инициализирует — : TNiagaraStackItemGroupAddUtilities(LOCTEXT("AddUtilitiesName", "Spawn Data"), EAddMode::AddFromAction, true, false, InOnItemAdded)
131 Записывает в StatelessEmitterWeak значение StatelessEmitter
```

<a id="sym-392322"></a>

## FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::AddItemDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 134 · function

```
void FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::AddItemDirectly()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает unimplemented()
```

<a id="sym-392323"></a>

## FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::GenerateAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 139 · function

```
void FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::GenerateAddActions(TArray<TSharedRef<INiagaraStackItemGroupAddAction>> & OutAddActions,const FNiagaraStackItemGroupAddOptions & AddProperties) const
```

AST · строки 139–143

```
141 Вызывает OutAddActions.Emplace(MakeShared<FNiagaraStatelessEmitterAddSpawnInfoAction>(ENiagaraStatelessSpawnInfoType::Burst))
142 Вызывает OutAddActions.Emplace(MakeShared<FNiagaraStatelessEmitterAddSpawnInfoAction>(ENiagaraStatelessSpawnInfoType::Rate))
```

<a id="sym-392324"></a>

## FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::ExecuteAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 145 · function

```
void FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::ExecuteAddAction(TSharedRef<INiagaraStackItemGroupAddAction> AddAction,int32 TargetIndex)
```

AST · строки 145–161

```
147 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
148 Если (StatelessEmitter != nullptr)
150   Объявляет — TSharedRef<FNiagaraStatelessEmitterAddSpawnInfoAction> AddSpawnInfoAction = StaticCastSharedRef<FNiagaraStatelessEmitterAddSpawnInfoAction>(AddAction);
152   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddNewSpawnInfoTransaction", "Add new spawn data"));
153   Вызывает StatelessEmitter->Modify()
155   Объявляет — FNiagaraStatelessSpawnInfo& SpawnInfo = StatelessEmitter->AddSpawnInfo();
156   Записывает в SpawnInfo.Type значение AddSpawnInfoAction->GetSpawnInfoType()
158   Записывает в SpawnInfo.SourceId значение FGuid::NewGuid()
159   Вызывает OnItemAdded.ExecuteIfBound(SpawnInfo.SourceId)
```

<a id="sym-392325"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 167 · function

```
void UNiagaraStackStatelessEmitterSpawnGroup::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter)
```

AST · строки 167–177

```
169 Записывает в AddUtilities значение MakeShared<FNiagaraStackStatelessEmitterSpawnGroupAddUtilities>(InStatelessEmitter, FNiagaraStackStatelessEmitterSpawnGroupAddUtilities::FOnItemAdded::CreateUObject(this, &UNiagaraStackStatelessEmitterSpawnGroup::OnSpawnInfoAdded))
171 Вызывает Super::Initialize( InRequiredEntryData, LOCTEXT("EmitterStatelessSpawningGroupDisplayName", "Spawn"), LOCTEXT("EmitterStatelessSpawningGroupToolTip", "Data related to spawning particles"), AddUtilities.Get())
176 Записывает в StatelessEmitterWeak значение InStatelessEmitter
```

<a id="sym-392326"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 179 · function

```
const FSlateBrush * UNiagaraStackStatelessEmitterSpawnGroup::GetIconBrush() const
```

AST · строки 179–182

```
181 Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Stateless.SpawnIcon")
```

<a id="sym-392327"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 184 · function

```
void UNiagaraStackStatelessEmitterSpawnGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 184–210

```
186 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
188 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
189 Если (StatelessEmitter != nullptr)
191   Цикл — for (int32 SpawnInfoIndex = 0; SpawnInfoIndex < StatelessEmitter->GetNumSpawnInfos(); SpawnInfoIndex++)
193     Объявляет — UNiagaraStackStatelessEmitterSpawnItem* SpawningItem = FindCurrentChildOfTypeByPredicate<UNiagaraStackStatelessEmitterSpawnItem>(CurrentChildren, [StatelessEmitter, SpawnInfoIndex](const UNiagaraStackStatelessEmitterSpawnItem* CurrentChild) { return CurrentChild->GetStatelessEmitter() == StatelessEmitter && CurrentChild->GetIndex() == SpawnInfoIndex && CurrentChild->GetSourceId() == StatelessEmitter->GetSpawnInfoByIndex(SpawnInfoIndex)->SourceId; });
201     Если (SpawningItem == nullptr)
203       Записывает в SpawningItem значение NewObject<UNiagaraStackStatelessEmitterSpawnItem>(this)
204       Вызывает SpawningItem->Initialize(CreateDefaultChildRequiredData(), StatelessEmitter, SpawnInfoIndex)
205       Вызывает SpawningItem->OnRequestDelete().BindUObject(this, &UNiagaraStackStatelessEmitterSpawnGroup::OnChildRequestDelete)
207     Вызывает NewChildren.Add(SpawningItem)
```

<a id="sym-392328"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::RefreshChildrenInternal::__anon2d8ae7ad0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 195 · function

```
UNiagaraStackStatelessEmitterSpawnGroup::RefreshChildrenInternal::__anon2d8ae7ad0102(const UNiagaraStackStatelessEmitterSpawnItem* CurrentChild)
```

Лямбда AST · строки 195–200

```
194 Захват лямбды — [StatelessEmitter, SpawnInfoIndex]
196 Возвращает CurrentChild->GetStatelessEmitter() == StatelessEmitter && CurrentChild->GetIndex() == SpawnInfoIndex && CurrentChild->GetSourceId() == StatelessEmitter->GetSpawnInfoByIndex(SpawnInfoIndex)->SourceId
```

<a id="sym-392329"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::OnSpawnInfoAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 212 · function

```
void UNiagaraStackStatelessEmitterSpawnGroup::OnSpawnInfoAdded(FGuid AddedItemId)
```

AST · строки 212–222

```
214 Вызывает GetSystemViewModel()->GetSelectionViewModel()->EmptySelection()
215 Вызывает GetSystemViewModel()->GetSelectionViewModel()->AddEntryToSelectionBySelectionIdDeferred(AddedItemId)
216 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
217 Если (StatelessEmitter != nullptr)
219   Вызывает OnDataObjectModified().Broadcast({ StatelessEmitter }, ENiagaraDataObjectChange::Changed)
221 Вызывает RefreshChildren()
```

<a id="sym-392330"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::OnChildRequestDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 224 · function

```
void UNiagaraStackStatelessEmitterSpawnGroup::OnChildRequestDelete(FGuid DeleteItemId)
```

AST · строки 224–237

```
226 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
227 Если (StatelessEmitter != nullptr)
229   Объявляет — int32 IndexToDelete = StatelessEmitter->IndexOfSpawnInfoBySourceId(DeleteItemId);
230   Если (IndexToDelete != INDEX_NONE)
232     Вызывает StatelessEmitter->Modify()
233     Вызывает StatelessEmitter->RemoveSpawnInfoBySourceId(DeleteItemId)
234     Вызывает RefreshChildren()
```

<a id="sym-392331"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 239 · function

```
bool UNiagaraStackStatelessEmitterSpawnGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

AST · строки 239–242

```
241 Возвращает NiagaraStackStatelessEmitterSpawnGroupPrivate::TestCanPaste(GetStatelessEmitter(), ClipboardContent, OutMessage)
```

<a id="sym-392332"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 244 · function

```
FText UNiagaraStackStatelessEmitterSpawnGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

Возвращает результат NiagaraStackStatelessEmitterSpawnGroupPrivate::GetPasteTransactionText с аргументами ClipboardContent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает NiagaraStackStatelessEmitterSpawnGroupPrivate::GetPasteTransactionText(ClipboardContent)
```

<a id="sym-392333"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 249 · function

```
void UNiagaraStackStatelessEmitterSpawnGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

AST · строки 249–257

```
251 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = GetStatelessEmitter();
252 Если (NiagaraStackStatelessEmitterSpawnGroupPrivate::Paste(StatelessEmitter, ClipboardContent))
254   Вызывает OnDataObjectModified().Broadcast({ StatelessEmitter }, ENiagaraDataObjectChange::Changed)
255   Вызывает RefreshChildren()
```

<a id="sym-392334"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 259 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter,int32 InIndex)
```

AST · строки 259–266

```
261 Вызывает Super::Initialize(InRequiredEntryData, FString::Printf(TEXT("StatelessEmitterSpawnItem-%i"), InIndex))
262 Записывает в StatelessEmitterWeak значение InStatelessEmitter
263 Записывает в Index значение InIndex
264 Записывает в SourceId значение InStatelessEmitter->GetSpawnInfoByIndex(InIndex)->SourceId
265 Вызывает OnDataObjectModified().AddUObject(this, &UNiagaraStackStatelessEmitterSpawnItem::OnSpawnInfoModified)
```

<a id="sym-392335"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 268 · function

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName(ENiagaraStatelessSpawnInfoType SpawnInfoType)
```

AST · строки 268–276

```
270 Выбор ветви — switch (SpawnInfoType)
272   Ветка ENiagaraStatelessSpawnInfoType::Burst
272     Возвращает LOCTEXT("EmitterSpawnBurstDisplayName", "Spawn Burst Instantaneous")
273   Ветка ENiagaraStatelessSpawnInfoType::Rate
273     Возвращает LOCTEXT("EmitterSpawnRateDisplayName", "Spawn Rate")
274   Ветка default
274     Вызывает checkNoEntry()
274     Возвращает LOCTEXT("EmitterSpawnUnknownDisplayName", "Unknown")
```

<a id="sym-392336"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 278 · function

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText(ENiagaraStatelessSpawnInfoType SpawnInfoType)
```

AST · строки 278–286

```
280 Выбор ветви — switch (SpawnInfoType)
282   Ветка ENiagaraStatelessSpawnInfoType::Burst
282     Возвращает LOCTEXT("EmitterSpawnBurstTooltpText", "Spawns a burst of particles instantaneously.")
283   Ветка ENiagaraStatelessSpawnInfoType::Rate
283     Возвращает LOCTEXT("EmitterSpawnRateTooltpText", "Spawns particles continuously at a particular rate.")
284   Ветка default
284     Вызывает checkNoEntry()
284     Возвращает LOCTEXT("EmitterSpawnUnknownTooltpText", "Unknown")
```

<a id="sym-392337"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 289 · function

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName() const
```

AST · строки 289–294

```
291 Объявляет — const FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
292 Объявляет — const ENiagaraStatelessSpawnInfoType SpawnInfoType = SpawnInfo ? SpawnInfo->Type : ENiagaraStatelessSpawnInfoType::Burst;
293 Возвращает GetDisplayName(SpawnInfoType)
```

<a id="sym-392338"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 296 · function

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText() const
```

AST · строки 296–301

```
298 Объявляет — const FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
299 Объявляет — const ENiagaraStatelessSpawnInfoType SpawnInfoType = SpawnInfo ? SpawnInfo->Type : ENiagaraStatelessSpawnInfoType::Burst;
300 Возвращает GetTooltipText(SpawnInfoType)
```

<a id="sym-392339"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetSelectionId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 303 · function

```
FGuid UNiagaraStackStatelessEmitterSpawnItem::GetSelectionId() const
```

AST · строки 303–306

```
305 Возвращает SourceId
```

<a id="sym-392340"></a>

## UNiagaraStackStatelessEmitterSpawnItem::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 308 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::TestCanCopyWithMessage(FText & OutMessage) const
```

AST · строки 308–317

```
310 Если (FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo())
312   Записывает в OutMessage значение LOCTEXT("CanCopyStatelessSpawnInfo", "Copy spawn info to the clipboard.")
313   Возвращает true
315 Записывает в OutMessage значение LOCTEXT("CanCopyStatelessSpawnInfoUnsupported", "This spawn info does not support copy.")
316 Возвращает false
```

<a id="sym-392341"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 319 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

AST · строки 319–327

```
321 Если (FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo())
323   Вызывает ClipboardContent->PortableValues.Emplace( FNiagaraClipboardPortableValue::CreateFromStructValue(*FNiagaraStatelessSpawnInfo::StaticStruct(), reinterpret_cast<uint8*>(SpawnInfo)) )
```

<a id="sym-392342"></a>

## UNiagaraStackStatelessEmitterSpawnItem::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 329 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

AST · строки 329–332

```
331 Возвращает NiagaraStackStatelessEmitterSpawnGroupPrivate::TestCanPaste(GetStatelessEmitter(), ClipboardContent, OutMessage)
```

<a id="sym-392343"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 334 · function

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

Возвращает результат NiagaraStackStatelessEmitterSpawnGroupPrivate::GetPasteTransactionText с аргументами ClipboardContent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает NiagaraStackStatelessEmitterSpawnGroupPrivate::GetPasteTransactionText(ClipboardContent)
```

<a id="sym-392344"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 339 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

AST · строки 339–350

```
341 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = GetStatelessEmitter();
342 Если (NiagaraStackStatelessEmitterSpawnGroupPrivate::Paste(StatelessEmitter, ClipboardContent))
344   Если (UNiagaraStackStatelessEmitterSpawnGroup* SpawnGroup = GetTypedOuter<UNiagaraStackStatelessEmitterSpawnGroup>())
346     Вызывает SpawnGroup->OnDataObjectModified().Broadcast({ StatelessEmitter }, ENiagaraDataObjectChange::Changed)
347     Вызывает SpawnGroup->RefreshChildren()
```

<a id="sym-392345"></a>

## UNiagaraStackStatelessEmitterSpawnItem::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 352 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

AST · строки 352–356

```
354 Записывает в OutCanDeleteMessage значение LOCTEXT("DeleteSpawnDataMessage", "Delete this spawn data.")
355 Возвращает true
```

<a id="sym-392346"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 358 · function

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetDeleteTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "DeleteSpawnTransaction", "Delete spawn data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает LOCTEXT("DeleteSpawnTransaction", "Delete spawn data")
```

<a id="sym-392347"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 363 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::Delete()
```

Передаёт управление OnRequestDeleteDelegate.ExecuteIfBound с аргументами SourceId. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает OnRequestDeleteDelegate.ExecuteIfBound(SourceId)
```

<a id="sym-392348"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 368 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::SupportsChangeEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 368–371

```
370 Возвращает true
```

<a id="sym-392349"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 373 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::GetIsEnabled() const
```

AST · строки 373–377

```
375 Объявляет — const FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
376 Возвращает SpawnInfo ? SpawnInfo->bEnabled : false
```

<a id="sym-392350"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetHeaderValueHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 379 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::GetHeaderValueHandlers(TArray<TSharedRef<INiagaraStackItemHeaderValueHandler>> & OutHeaderValueHandlers) const
```

AST · строки 379–385

```
381 Если (GetSpawnInfo() != nullptr)
383   Вызывает OutHeaderValueHandlers.Append(HeaderValueHandlers)
```

<a id="sym-392351"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 387 · function

```
const UNiagaraStackEntry::FCollectedUsageData & UNiagaraStackStatelessEmitterSpawnItem::GetCollectedUsageData() const
```

Границы Ctags · строки 387–413

```
389 Если (CachedCollectedUsageData.IsSet() == false)
391   Записывает в CachedCollectedUsageData значение FCollectedUsageData()
393   Объявляет — INiagaraParameterPanelViewModel* ParamVM = GetSystemViewModel()->GetParameterPanelViewModel();
394   Объявляет — FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
395   Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = GetStatelessEmitter();
396   Если (StatelessEmitter && SpawnInfo && ParamVM)
398     Вызывает StatelessEmitter->GatherSimulationAttributeReferences( *SpawnInfo, [this, &ParamVM](FName WhereForm, const FNiagaraVariableBase& Variable, bool bRead, bool bWrite) { if (ParamVM->IsVariableSelected(Variable)) { CachedCollectedUsageData.GetValue().bHasReferencedParameterRead |= bRead; CachedCollectedUsageData.GetValue().bHasReferencedParameterWrite |= bWrite; } } )
412 Возвращает CachedCollectedUsageData.GetValue()
```

<a id="sym-392352"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetCollectedUsageData::__anon2d8ae7ad0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 401 · function

```
UNiagaraStackStatelessEmitterSpawnItem::GetCollectedUsageData::__anon2d8ae7ad0202(FName WhereForm, const FNiagaraVariableBase& Variable, bool bRead, bool bWrite)
```

Лямбда AST · строки 401–407

```
400 Захват лямбды — [this, &ParamVM]
402 Если (ParamVM->IsVariableSelected(Variable))
404   Обновляет CachedCollectedUsageData.GetValue().bHasReferencedParameterRead операцией |= с bRead
405   Обновляет CachedCollectedUsageData.GetValue().bHasReferencedParameterWrite операцией |= с bWrite
```

<a id="sym-392353"></a>

## UNiagaraStackStatelessEmitterSpawnItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 414 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 414–475

```
416 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
418 Объявляет — FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
419 Если (SpawnInfo != nullptr)
421   Объявляет — uint8* SpawnInfoPtr = reinterpret_cast<uint8*>(SpawnInfo);
422   Если (SpawnInfoStructOnScope.IsValid() == false || SpawnInfoStructOnScope->GetStructMemory() != SpawnInfoPtr)
424     Записывает в SpawnInfoStructOnScope значение MakeShared<FStructOnScope>(FNiagaraStatelessSpawnInfo::StaticStruct(), SpawnInfoPtr)
427   Объявляет — UNiagaraStackObject* SpawnInfoObject = SpawnInfoObjectWeak.Get();
428   Объявляет — UObject* StatelessEmitterObject = StatelessEmitterWeak.Get();
429   Если (SpawnInfoObject == nullptr || SpawnInfoObject->GetObject() != StatelessEmitterObject || SpawnInfoObject->GetDisplayedStruct().IsValid() == false || SpawnInfoObject->GetDisplayedStruct()->GetStructMemory() != SpawnInfoPtr)
432     Объявляет — const bool bIsInTopLevelStruct = true;
433     Объявляет — const bool bHideTopLevelCategories = FNiagaraStackStatelessCommon::ShouldHideTopLevelCategories(FNiagaraStatelessSpawnInfo::StaticStruct());
435     Записывает в SpawnInfoObject значение NewObject<UNiagaraStackObject>(this)
436     Вызывает SpawnInfoObject->Initialize(CreateDefaultChildRequiredData(), StatelessEmitterObject, SpawnInfoStructOnScope.ToSharedRef(), TEXT("SpawnInfo"), bIsInTopLevelStruct, bHideTopLevelCategories, GetStackEditorDataKey())
437     Вызывает SpawnInfoObject->SetOnFilterDetailNodes( FNiagaraStackObjectShared::FOnFilterDetailNodes::CreateStatic(&UNiagaraStackStatelessEmitterSpawnItem::FilterDetailNodes), UNiagaraStackObject::EDetailNodeFilterMode::FilterAllNodes)
440     Вызывает SpawnInfoObject->RegisterInstancedCustomPropertyLayout(FNiagaraStatelessSpawnInfo::StaticStruct(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraSpawnInfoDetailCustomization::MakeInstance))
446     Вызывает SpawnInfoObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionPropertyCustomization::MakeFloatInstance, StatelessEmitterObject))
450     Вызывает SpawnInfoObject->RegisterInstancedCustomPropertyTypeLayout(FNiagaraDistributionRangeInt::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNiagaraDistributionIntPropertyCustomization::MakeIntInstance, StatelessEmitterObject))
452     Записывает в SpawnInfoObjectWeak значение SpawnInfoObject
454   Вызывает NewChildren.Add(SpawnInfoObject)
456   Если (bGeneratedHeaderValueHandlers == false)
458     Записывает в bGeneratedHeaderValueHandlers значение true
459     Вызывает FNiagaraStackItemPropertyHeaderValueShared::GenerateHeaderValueHandlers(*StatelessEmitterObject, (uint8*)SpawnInfo, *SpawnInfo->StaticStruct(), FSimpleDelegate::CreateUObject(this, &UNiagaraStackStatelessEmitterSpawnItem::OnHeaderValueChanged), HeaderValueHandlers)
461   Иначе
463     Перебор — for (TSharedRef<FNiagaraStackItemPropertyHeaderValue> HeaderValueHandler : HeaderValueHandlers)
465       Вызывает HeaderValueHandler->Refresh()
469 Иначе
471   Вызывает SpawnInfoStructOnScope.Reset()
472   Вызывает SpawnInfoObjectWeak.Reset()
473   Вызывает HeaderValueHandlers.Empty()
```

<a id="sym-392354"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 477 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::SetIsEnabledInternal(bool bInIsEnabled)
```

AST · строки 477–494

```
479 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
480 Объявляет — FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
481 Если (StatelessEmitter && SpawnInfo && SpawnInfo->bEnabled != bInIsEnabled)
483   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ChangeStatelessSpawnInfoEnabledTransaction", "Change spawn info enabled"));
484   Вызывает StatelessEmitter->Modify()
485   Записывает в SpawnInfo->bEnabled значение bInIsEnabled
486   Вызывает StatelessEmitter->PostEditChange()
488   Объявляет — TArray<UObject*> ChangedObjects;
489   Вызывает ChangedObjects.Add(StatelessEmitter)
490   Вызывает OnDataObjectModified().Broadcast(ChangedObjects, ENiagaraDataObjectChange::Changed)
492   Вызывает RefreshChildren()
```

<a id="sym-392355"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetSpawnInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 496 · function

```
FNiagaraStatelessSpawnInfo * UNiagaraStackStatelessEmitterSpawnItem::GetSpawnInfo() const
```

AST · строки 496–504

```
498 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
499 Если (StatelessEmitter != nullptr && Index >= 0 && Index < StatelessEmitter->GetNumSpawnInfos())
501   Возвращает StatelessEmitter->GetSpawnInfoByIndex(Index)
503 Возвращает nullptr
```

<a id="sym-392356"></a>

## UNiagaraStackStatelessEmitterSpawnItem::FilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 506 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::FilterDetailNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

AST · строки 506–524

```
508 Перебор — for (const TSharedRef<IDetailTreeNode>& SourceNode : InSourceNodes)
510   Объявляет — bool bIncludeNode = true;
511   Если (SourceNode->GetNodeType() == EDetailNodeType::Item)
513     Объявляет — TSharedPtr<IPropertyHandle> NodePropertyHandle = SourceNode->CreatePropertyHandle();
514     Если (NodePropertyHandle.IsValid() && (NodePropertyHandle->HasMetaData("HideInStack") || NodePropertyHandle->HasMetaData("ShowInStackItemHeader")))
516       Записывает в bIncludeNode значение false
519   Если (bIncludeNode)
521     Вызывает OutFilteredNodes.Add(SourceNode)
```

<a id="sym-392357"></a>

## UNiagaraStackStatelessEmitterSpawnItem::OnHeaderValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 526 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::OnHeaderValueChanged()
```

AST · строки 526–535

```
528 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
529 Если (StatelessEmitter != nullptr)
531   Объявляет — TArray<UObject*> ChangedObjects;
532   Вызывает ChangedObjects.Add(StatelessEmitter)
533   Вызывает OnDataObjectModified().Broadcast(ChangedObjects, ENiagaraDataObjectChange::Changed)
```

<a id="sym-392358"></a>

## UNiagaraStackStatelessEmitterSpawnItem::OnSpawnInfoModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.cpp, строка 538 · function

```
void UNiagaraStackStatelessEmitterSpawnItem::OnSpawnInfoModified(TArray<UObject * > Objects,ENiagaraDataObjectChange ChangeType)
```

AST · строки 538–550

```
540 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = StatelessEmitterWeak.Get();
541 Если (Objects.Num() == 1 && Objects[0] == StatelessEmitter && StatelessEmitter)
543   Объявляет — FNiagaraStatelessSpawnInfo* SpawnInfo = GetSpawnInfo();
544   Вызывает SpawnInfo->Rate.UpdateValuesFromDistribution()
545   Вызывает SpawnInfo->SpawnProbability.UpdateValuesFromDistribution()
547   Объявляет — FPropertyChangedEvent EmptyPropertyUpdateStruct(nullptr);
548   Вызывает StatelessEmitter->PostEditChangeProperty(EmptyPropertyUpdateStruct)
```

<a id="sym-392359"></a>

## UNiagaraStackSummaryViewCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 38 · function

```
void UNiagaraStackSummaryViewCollection::Initialize(FRequiredEntryData InRequiredEntryData,FVersionedNiagaraEmitterWeakPtr InEmitter,FString InOwningStackItemEditorDataKey)
```

AST · строки 38–49

```
40 Вызывает checkf(Emitter.Emitter == nullptr, TEXT("Can only initialize once."))
41 Объявляет — FString ObjectStackEditorDataKey = FString::Printf(TEXT("%s-FilteredView"), *InOwningStackItemEditorDataKey);
42 Вызывает Super::Initialize(InRequiredEntryData, InOwningStackItemEditorDataKey, ObjectStackEditorDataKey)
44 Записывает в Emitter значение InEmitter
45 Вызывает GetEmitterViewModel()->GetEditorData().OnSummaryViewStateChanged().AddUObject(this, &UNiagaraStackSummaryViewCollection::OnViewStateChanged)
46 Вызывает GetEmitterViewModel()->GetSummaryHierarchyViewModel()->GetOnHierarchyChangedDelegate().AddUObject(this, &UNiagaraStackSummaryViewCollection::OnHierarchyChanged)
48 Вызывает AddChildFilter(FOnFilterChild::CreateUObject(this, &UNiagaraStackSummaryViewCollection::FilterOnlyModified))
```

<a id="sym-392360"></a>

## UNiagaraStackSummaryViewCollection::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 51 · function

```
void UNiagaraStackSummaryViewCollection::FinalizeInternal()
```

AST · строки 51–65

```
53 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModelPtr = GetEmitterViewModel();
54 Если (EmitterViewModelPtr.IsValid() && GetEmitterViewModel()->GetEmitter().GetEmitterData())
56   Вызывает GetEmitterViewModel()->GetEditorData().OnSummaryViewStateChanged().RemoveAll(this)
59 Если (EmitterViewModelPtr.IsValid() && EmitterViewModelPtr->GetSummaryHierarchyViewModel() != nullptr)
61   Вызывает EmitterViewModelPtr->GetSummaryHierarchyViewModel()->GetOnHierarchyChangedDelegate().RemoveAll(this)
64 Вызывает Super::FinalizeInternal()
```

<a id="sym-392361"></a>

## UNiagaraStackSummaryViewCollection::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 67 · function

```
FText UNiagaraStackSummaryViewCollection::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FilteredInputCollectionDisplayName", "Filtered Inputs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("FilteredInputCollectionDisplayName", "Filtered Inputs")
```

<a id="sym-392362"></a>

## UNiagaraStackSummaryViewCollection::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 72 · function

```
bool UNiagaraStackSummaryViewCollection::GetIsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–75

```
74 Возвращает true
```

<a id="sym-392363"></a>

## UNiagaraStackSummaryViewCollection::RefreshForAdvancedToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 77 · function

```
void UNiagaraStackSummaryViewCollection::RefreshForAdvancedToggle()
```

AST · строки 77–88

```
79 Если (!IsFinalized())
81   Вызывает CacheLastActiveSection()
83   Вызывает RefreshFilteredChildren()
84   Вызывает UpdateCachedSectionData()
86   Вызывает RefreshFilteredChildren()
```

<a id="sym-392364"></a>

## UNiagaraStackSummaryViewCollection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 90 · function

```
bool UNiagaraStackSummaryViewCollection::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-392365"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 95 · function

```
void UNiagaraStackSummaryViewCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 95–563

```
97 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> ViewModel = GetEmitterViewModel();
98 Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModelPinned = ViewModel->GetSharedScriptViewModel();
99 Вызывает checkf(ScriptViewModelPinned.IsValid(), TEXT("Can not refresh children when the script view model has been deleted."))
101 Объявляет — const UHierarchyRoot* Root = ViewModel->GetEditorData().GetSummaryRoot();
102 Объявляет — TSharedPtr<FHierarchyRootViewModel> RootViewModel = ViewModel->GetSummaryHierarchyViewModel()->GetHierarchyRootViewModel();
104 Если (RootViewModel == nullptr)
106   Завершает вызов без значения
110 Вызывает RootViewModel->SyncViewModelsToData()
112 Объявляет — FNiagaraStackGraphUtilities::FInputDataCollection State;
113 Вызывает FNiagaraStackGraphUtilities::GatherInputRelationsForStack(State, GetEmitterViewModel().ToSharedRef())
115 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> ChildrenViewModels;
116 Вызывает RootViewModel->GetChildrenViewModelsForType<UHierarchyElement, FHierarchyElementViewModel>(ChildrenViewModels, false)
118 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> AllChildrenViewModels;
119 Вызывает RootViewModel->GetChildrenViewModelsForType<UHierarchyElement, FHierarchyElementViewModel>(AllChildrenViewModels, true)
122 Объявляет — TSet<UNiagaraNodeFunctionCall*> UsedFunctionCallNodes;
123 Перебор — for(TSharedPtr<FHierarchyElementViewModel> HierarchyViewModel : AllChildrenViewModels)
125   Объявляет — UHierarchyElement* Data = HierarchyViewModel->GetDataMutable();
126   Объявляет — TOptional<FGuid> FunctionCallGuid;
127   Если (UNiagaraHierarchyModuleInput* ModuleInput = Cast<UNiagaraHierarchyModuleInput>(Data))
129     Записывает в FunctionCallGuid значение ModuleInput->GetPersistentIdentity().Guids[0]
131   Иначе
131     Если (UNiagaraHierarchyAssignmentInput* AssignmentInput = Cast<UNiagaraHierarchyAssignmentInput>(Data))
133       Записывает в FunctionCallGuid значение AssignmentInput->GetPersistentIdentity().Guids[0]
135     Иначе
135       Если (UNiagaraHierarchyModule* Module = Cast<UNiagaraHierarchyModule>(Data))
137         Записывает в FunctionCallGuid значение Module->GetPersistentIdentity().Guids[0]
140   Если (FunctionCallGuid.IsSet() && State.NodeGuidToModuleNodeMap.Contains(FunctionCallGuid.GetValue()))
142     Вызывает UsedFunctionCallNodes.Add(State.NodeGuidToModuleNodeMap[FunctionCallGuid.GetValue()])
146 Объявляет — TMap<FGuid, TSet<FNiagaraVariable>> FunctionCallToHiddenVariablesMap;
147 Перебор — for(UNiagaraNodeFunctionCall* FunctionCall : UsedFunctionCallNodes)
149   Объявляет — TArray<FNiagaraVariable> InputVariables;
150   Объявляет — TSet<FNiagaraVariable> HiddenVariables;
151   Объявляет — FCompileConstantResolver Resolver(GetEmitterViewModel()->GetEmitter(), FNiagaraStackGraphUtilities::GetOutputNodeUsage(*FunctionCall));
152   Вызывает FNiagaraStackGraphUtilities::GetStackFunctionInputs(*FunctionCall, InputVariables, HiddenVariables, Resolver, ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly, true)
153   Вызывает FunctionCallToHiddenVariablesMap.Add(FunctionCall->NodeGuid, HiddenVariables)
155   Объявляет — TArray<UEdGraphPin*> OutInputPins;
156   Объявляет — TSet<UEdGraphPin*> OutHiddenPins;
157   Вызывает FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins(*FunctionCall, OutInputPins, OutHiddenPins, Resolver)
158   Перебор — for(UEdGraphPin* HiddenStaticSwitchPin : OutHiddenPins)
160     Вызывает FunctionCallToHiddenVariablesMap[FunctionCall->NodeGuid].Add(UEdGraphSchema_Niagara::PinToNiagaraVariable(HiddenStaticSwitchPin))
164 Перебор — for(TSharedPtr<FHierarchyElementViewModel> HierarchyViewModel : ChildrenViewModels)
166   Объявляет — UHierarchyElement* Data = HierarchyViewModel->GetDataMutable();
168   Если (UNiagaraHierarchyModuleInput* ModuleInput = Cast<UNiagaraHierarchyModuleInput>(Data))
170     Если (GetEmitterViewModel().IsValid())
172       Объявляет — UNiagaraNodeFunctionCall* OwningFunctionCallNode = State.NodeGuidToModuleNodeMap[ModuleInput->GetPersistentIdentity().Guids[0]];
174       Объявляет — TSharedPtr<FNiagaraModuleInputViewModel> ModuleInputViewModel = StaticCastSharedPtr<FNiagaraModuleInputViewModel>(HierarchyViewModel);
175       Объявляет — TOptional<FInputData> ModuleBaseInputData = ModuleInputViewModel->GetInputData();
177       Если (ModuleBaseInputData.IsSet())
179         Объявляет — UNiagaraStackFunctionInput* TopLevelInput = FindCurrentChildOfTypeByPredicate<UNiagaraStackFunctionInput>(CurrentChildren, [&](UNiagaraStackFunctionInput* CurrentInput) { return CurrentInput->GetInputParameterHandle() == ModuleBaseInputData->InputName && CurrentInput->GetInputType() == ModuleBaseInputData->Type && CurrentInput->GetInputFunctionCallInitialScript() == OwningFunctionCallNode->FunctionScript // we are checking for node guid as we could have 2x the same input from 2 identical modules && CurrentInput->GetInputFunctionCallNode().NodeGuid == OwningFunctionCallNode->NodeGuid; });
187         Если (TopLevelInput == nullptr)
189           Записывает в TopLevelInput значение NewObject<UNiagaraStackFunctionInput>(this)
190           Вызывает TopLevelInput->Initialize(CreateDefaultChildRequiredData(), *OwningFunctionCallNode, *OwningFunctionCallNode, ModuleBaseInputData->InputName, ModuleBaseInputData->Type, ModuleBaseInputData->bIsStatic ? EStackParameterBehavior::Static : EStackParameterBehavior::Dynamic, GetOwnerStackItemEditorDataKey())
191           Объявляет — TAttribute<FText> SummaryViewDisplayNameOverride;
192           Вызывает SummaryViewDisplayNameOverride.BindUObject(ModuleInput, &UNiagaraHierarchyModuleInput::GetDisplayNameOverride)
193           Вызывает TopLevelInput->SetSummaryViewDisplayName(SummaryViewDisplayNameOverride)
194           Объявляет — TAttribute<FText> SummaryViewTooltipOverride;
195           Вызывает SummaryViewTooltipOverride.BindUObject(ModuleInput, &UNiagaraHierarchyModuleInput::GetTooltipOverride)
196           Вызывает TopLevelInput->SetSummaryViewTooltip(SummaryViewTooltipOverride)
199         Объявляет — FNiagaraVariable DisplayedVariable(TopLevelInput->GetInputType(), TopLevelInput->GetInputParameterHandle().GetParameterHandleString());
200         Объявляет — bool bIsTopLevelHidden = FunctionCallToHiddenVariablesMap[ModuleInput->GetPersistentIdentity().Guids[0]].Contains(DisplayedVariable);
201         Вызывает TopLevelInput->SetIsHidden(bIsTopLevelHidden)
203         Вызывает NewChildren.Add(TopLevelInput)
205         Объявляет — TArray<UNiagaraHierarchyModuleInput*> ChildInputs;
206         Вызывает ModuleInput->GetChildrenOfType<UNiagaraHierarchyModuleInput>(ChildInputs)
208         Перебор — for(UNiagaraHierarchyModuleInput* ChildInput : ChildInputs)
210           Объявляет — TSharedPtr<FNiagaraModuleInputViewModel> ChildInputViewModel = StaticCastSharedPtr<FNiagaraModuleInputViewModel>(ModuleInputViewModel->FindViewModelForChild(ChildInput, false));
211           Объявляет — TOptional<FInputData> ChildInputData = ChildInputViewModel->GetInputData();
213           Если (ChildInputData.IsSet())
215             Объявляет — UNiagaraNodeFunctionCall* ChildFunctionNode = ChildInputData->FunctionCallNode;
216             Объявляет — UNiagaraStackFunctionInput* StackChildInput = FindCurrentChildOfTypeByPredicate<UNiagaraStackFunctionInput>(CurrentChildren, [&](UNiagaraStackFunctionInput* CurrentInput) { return CurrentInput->GetInputParameterHandle() == ChildInputData->InputName && CurrentInput->GetInputType() == ChildInputData->Type && CurrentInput->GetInputFunctionCallInitialScript() == ChildFunctionNode->FunctionScript // we are checking for node guid as we could have 2x the same input from 2 identical modules && CurrentInput->GetInputFunctionCallNode().NodeGuid == ChildFunctionNode->NodeGuid; });
224             Если (StackChildInput == nullptr)
226               Записывает в StackChildInput значение NewObject<UNiagaraStackFunctionInput>(this)
227               Вызывает StackChildInput->Initialize(CreateDefaultChildRequiredData(), *ChildInputData->FunctionCallNode, *ChildInputData->FunctionCallNode, ChildInputData->InputName, ChildInputData->Type, ChildInputData->bIsStatic ? EStackParameterBehavior::Static : EStackParameterBehavior::Dynamic, GetOwnerStackItemEditorDataKey())
228               Объявляет — TAttribute<FText> SummaryViewDisplayNameOverride;
229               Вызывает SummaryViewDisplayNameOverride.BindUObject(ChildInput, &UNiagaraHierarchyModuleInput::GetDisplayNameOverride)
230               Вызывает StackChildInput->SetSummaryViewDisplayName(SummaryViewDisplayNameOverride)
231               Объявляет — TAttribute<FText> SummaryViewTooltipOverride;
232               Вызывает SummaryViewTooltipOverride.BindUObject(ChildInput, &UNiagaraHierarchyModuleInput::GetTooltipOverride)
233               Вызывает StackChildInput->SetSummaryViewTooltip(SummaryViewTooltipOverride)
235               Вызывает StackChildInput->SetSemanticChild(true)
238             Объявляет — FNiagaraVariable DisplayedChildVariable(StackChildInput->GetInputType(), StackChildInput->GetInputParameterHandle().GetParameterHandleString());
239             Объявляет — bool bIsChildInputHidden = FunctionCallToHiddenVariablesMap[ChildInput->GetPersistentIdentity().Guids[0]].Contains(DisplayedChildVariable);
240             Вызывает StackChildInput->SetIsHidden(bIsChildInputHidden)
242             Вызывает NewChildren.Add(StackChildInput)
287   Иначе
287     Если (UNiagaraHierarchyAssignmentInput* AssignmentInput = Cast<UNiagaraHierarchyAssignmentInput>(Data))
289       Объявляет — TSharedPtr<FNiagaraAssignmentInputViewModel> AssignmentInputViewModel = StaticCastSharedPtr<FNiagaraAssignmentInputViewModel>(HierarchyViewModel);
290       Объявляет — TOptional<FMatchingFunctionInputData> InputData = AssignmentInputViewModel->GetInputData();
291       Если (InputData.IsSet())
293         Объявляет — FString VariableNameWithModulePrefix = FNiagaraConstants::ModuleNamespaceString + ".";
294         Вызывает VariableNameWithModulePrefix.Append(InputData->InputName.ToString())
295         Объявляет — FName VariableNameToTestAgainst(VariableNameWithModulePrefix);
297         Объявляет — UNiagaraStackFunctionInput* TopLevelInput = FindCurrentChildOfTypeByPredicate<UNiagaraStackFunctionInput>(CurrentChildren, [&](UNiagaraStackFunctionInput* CurrentInput) { return CurrentInput->GetInputParameterHandle() == VariableNameToTestAgainst && CurrentInput->GetInputType() == InputData->Type && &CurrentInput->GetInputFunctionCallNode() == InputData->FunctionCallNode; });
302         Если (TopLevelInput == nullptr)
304           Записывает в TopLevelInput значение NewObject<UNiagaraStackFunctionInput>(this)
305           Вызывает TopLevelInput->Initialize(CreateDefaultChildRequiredData(), *InputData->FunctionCallNode, *InputData->FunctionCallNode, FName(VariableNameWithModulePrefix), InputData->Type, InputData->bIsStatic ? EStackParameterBehavior::Static : EStackParameterBehavior::Dynamic, GetOwnerStackItemEditorDataKey())
306           Объявляет — TAttribute<FText> SummaryViewTooltipOverride;
307           Вызывает SummaryViewTooltipOverride.BindUObject(AssignmentInput, &UNiagaraHierarchyAssignmentInput::GetTooltipOverride)
308           Вызывает TopLevelInput->SetSummaryViewTooltip(SummaryViewTooltipOverride)
311         Вызывает TopLevelInput->SetIsHidden(InputData->bIsHidden)
313         Вызывает NewChildren.Add(TopLevelInput)
316     Иначе
316       Если (UNiagaraHierarchyModule* SummaryModule = Cast<UNiagaraHierarchyModule>(Data))
318         Если (UNiagaraNodeFunctionCall* MatchingFunctionCall = FNiagaraStackGraphUtilities::FindFunctionCallNode(SummaryModule->GetPersistentIdentity().Guids[0], GetEmitterViewModel().ToSharedRef()))
320           Объявляет — UNiagaraStackModuleItem* Module = FindCurrentChildOfTypeByPredicate<UNiagaraStackModuleItem>(CurrentChildren, [&](UNiagaraStackModuleItem* CurrentModule) { return &CurrentModule->GetModuleNode() == MatchingFunctionCall; });
323           Если (Module == nullptr)
325             Записывает в Module значение NewObject<UNiagaraStackModuleItem>(this)
326             Вызывает Module->Initialize(CreateDefaultChildRequiredData(), nullptr, *MatchingFunctionCall)
329           Вызывает NewChildren.Add(Module)
332       Иначе
332         Если (UNiagaraHierarchyRenderer* SummaryRenderer = Cast<UNiagaraHierarchyRenderer>(Data))
334           Объявляет — TArray<UNiagaraRendererProperties*> RendererProperties = GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetRenderers();
335           Объявляет — UNiagaraRendererProperties** MatchingRendererProperties = RendererProperties.FindByPredicate([RendererIdentity = SummaryRenderer->GetPersistentIdentity().Guids[0]](UNiagaraRendererProperties* Candidate) { return Candidate->GetMergeId() == RendererIdentity; });
340           Если (MatchingRendererProperties != nullptr)
342             Объявляет — UNiagaraStackRendererItem* StackRenderer = FindCurrentChildOfTypeByPredicate<UNiagaraStackRendererItem>(CurrentChildren, [&](UNiagaraStackRendererItem* CurrentRenderer) { return CurrentRenderer->GetRendererProperties()->GetMergeId() == (*MatchingRendererProperties)->GetMergeId(); });
345             Если (StackRenderer == nullptr)
347               Записывает в StackRenderer значение NewObject<UNiagaraStackRendererItem>(this)
348               Вызывает StackRenderer->Initialize(CreateDefaultChildRequiredData(), FNiagaraStackRenderersOwnerStandard::CreateShared(GetEmitterViewModel().ToSharedRef()), *MatchingRendererProperties)
351             Вызывает NewChildren.Add(StackRenderer)
354         Иначе
354           Если (UNiagaraHierarchyEmitterProperties* EmitterProperties = Cast<UNiagaraHierarchyEmitterProperties>(Data))
356             Объявляет — UNiagaraStackEmitterPropertiesItem* StackEmitterPropertiesItem = FindCurrentChildOfTypeByPredicate<UNiagaraStackEmitterPropertiesItem>(CurrentChildren, [&](UNiagaraStackEmitterPropertiesItem* CurrentEmitterProperties) { return CurrentEmitterProperties->GetEmitterViewModel()->GetEmitter().Emitter->GetUniqueEmitterName() == EmitterProperties->GetPersistentIdentity().Names[0]; });
359             Если (StackEmitterPropertiesItem == nullptr)
361               Записывает в StackEmitterPropertiesItem значение NewObject<UNiagaraStackEmitterPropertiesItem>(this)
362               Вызывает StackEmitterPropertiesItem->Initialize(CreateDefaultChildRequiredData())
365             Вызывает NewChildren.Add(StackEmitterPropertiesItem)
367           Иначе
367             Если (UNiagaraHierarchyEventHandler* EventHandler = Cast<UNiagaraHierarchyEventHandler>(Data))
369               Объявляет — const TArray<FNiagaraEventScriptProperties>& EventScriptProperties = GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetEventHandlers();
370               Объявляет — const FNiagaraEventScriptProperties* EventScriptPropertiesItem = EventScriptProperties.FindByPredicate([EventHandlerIdentity = EventHandler->GetPersistentIdentity()](const FNiagaraEventScriptProperties& Candidate) { return Candidate.Script->GetUsageId() == EventHandlerIdentity.Guids[0]; });
375               Если (EventScriptPropertiesItem != nullptr)
377                 Объявляет — UNiagaraStackEventScriptItemGroup* StackEventGroup = FindCurrentChildOfTypeByPredicate<UNiagaraStackEventScriptItemGroup>(CurrentChildren, [&](UNiagaraStackEventScriptItemGroup* CurrentEventProperties) { return CurrentEventProperties->GetScriptUsageId() == (*EventScriptPropertiesItem).Script->GetUsageId() && CurrentEventProperties->GetEventSourceEmitterId() == (*EventScriptPropertiesItem).SourceEmitterID; });
380                 Если (StackEventGroup == nullptr)
382                   Записывает в StackEventGroup значение NewObject<UNiagaraStackEventScriptItemGroup>(this)
383                   Вызывает StackEventGroup->Initialize(CreateDefaultChildRequiredData(), GetEmitterViewModel()->GetSharedScriptViewModel(), ENiagaraScriptUsage::ParticleEventScript, (*EventScriptPropertiesItem).Script->GetUsageId(), (*EventScriptPropertiesItem).SourceEmitterID)
384                   Вызывает StackEventGroup->SetOnModifiedEventHandlers(UNiagaraStackEventScriptItemGroup::FOnModifiedEventHandlers::CreateUObject(this, &UNiagaraStackEntry::RefreshChildren))
387                 Вызывает NewChildren.Add(StackEventGroup)
390             Иначе
390               Если (UNiagaraHierarchyEventHandlerProperties* EventHandlerProperties = Cast<UNiagaraHierarchyEventHandlerProperties>(Data))
392                 Объявляет — const TArray<FNiagaraEventScriptProperties>& EventScriptProperties = GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetEventHandlers();
393                 Объявляет — const FNiagaraEventScriptProperties* EventScriptPropertiesItem = EventScriptProperties.FindByPredicate([EventHandlerIdentity = EventHandlerProperties->GetPersistentIdentity()](const FNiagaraEventScriptProperties& Candidate) { FHierarchyElementIdentity CandidateIdentity = UNiagaraHierarchyEventHandlerProperties::MakeIdentity(Candidate); return CandidateIdentity == EventHandlerIdentity; });
399                 Если (EventScriptPropertiesItem != nullptr)
401                   Объявляет — UNiagaraStackEventHandlerPropertiesItem* StackEventProperties = FindCurrentChildOfTypeByPredicate<UNiagaraStackEventHandlerPropertiesItem>(CurrentChildren, [&](UNiagaraStackEventHandlerPropertiesItem* CurrentEventProperties) { return CurrentEventProperties->GetEventScriptUsageId() == EventScriptPropertiesItem->Script->GetUsageId(); });
404                   Если (StackEventProperties == nullptr)
406                     Записывает в StackEventProperties значение NewObject<UNiagaraStackEventHandlerPropertiesItem>(this)
407                     Вызывает StackEventProperties->Initialize(CreateDefaultChildRequiredData(), (*EventScriptPropertiesItem).Script->GetUsageId())
410                   Вызывает NewChildren.Add(StackEventProperties)
413               Иначе
413                 Если (UNiagaraHierarchySimStage* SummarySimStage = Cast<UNiagaraHierarchySimStage>(Data))
415                   Объявляет — TArray<UNiagaraSimulationStageBase*> SimStages = GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetSimulationStages();
416                   Объявляет — UNiagaraSimulationStageBase** MatchingSimStage = SimStages.FindByPredicate([RendererIdentity = SummarySimStage->GetPersistentIdentity().Guids[0]](UNiagaraSimulationStageBase* Candidate) { return Candidate->GetMergeId() == RendererIdentity; });
421                   Если (MatchingSimStage != nullptr)
423                     Объявляет — UNiagaraStackSimulationStageGroup* SimStageGroup = FindCurrentChildOfTypeByPredicate<UNiagaraStackSimulationStageGroup>(CurrentChildren, [&](UNiagaraStackSimulationStageGroup* CurrentSimStageItem) { if(CurrentSimStageItem->GetSimulationStage()) { return CurrentSimStageItem->GetSimulationStage()->GetMergeId() == (*MatchingSimStage)->GetMergeId(); } return false; });
434                     Если (SimStageGroup == nullptr)
436                       Записывает в SimStageGroup значение NewObject<UNiagaraStackSimulationStageGroup>(this)
437                       Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::Particle, FExecutionSubcategoryNames::SimulationStage, GetEmitterViewModel()->GetEditorData().GetStackEditorData());
440                       Вызывает SimStageGroup->Initialize(RequiredEntryData, GetEmitterViewModel()->GetSharedScriptViewModel(), *MatchingSimStage)
441                       Вызывает SimStageGroup->SetOnModifiedSimulationStages(UNiagaraStackSimulationStageGroup::FOnModifiedSimulationStages::CreateUObject(this, &UNiagaraStackEntry::RefreshChildren))
444                     Вызывает NewChildren.Add(SimStageGroup)
447                 Иначе
447                   Если (UNiagaraHierarchySimStageProperties* SummarySimStageProperties = Cast<UNiagaraHierarchySimStageProperties>(Data))
449                     Объявляет — TArray<UNiagaraSimulationStageBase*> SimStages = GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetSimulationStages();
450                     Объявляет — UNiagaraSimulationStageBase** MatchingSimStage = SimStages.FindByPredicate([RendererIdentity = SummarySimStageProperties->GetPersistentIdentity().Guids[0]](UNiagaraSimulationStageBase* Candidate) { return Candidate->GetMergeId() == RendererIdentity; });
455                     Если (MatchingSimStage != nullptr)
457                       Объявляет — UNiagaraStackSimulationStagePropertiesItem* SimStageProperties = FindCurrentChildOfTypeByPredicate<UNiagaraStackSimulationStagePropertiesItem>(CurrentChildren, [&](UNiagaraStackSimulationStagePropertiesItem* CurrentSimStageItem) { if(CurrentSimStageItem->GetSimulationStage().IsValid()) { return CurrentSimStageItem->GetSimulationStage()->GetMergeId() == (*MatchingSimStage)->GetMergeId(); } return false; });
468                       Если (SimStageProperties == nullptr)
470                         Записывает в SimStageProperties значение NewObject<UNiagaraStackSimulationStagePropertiesItem>(this)
471                         Вызывает SimStageProperties->Initialize(CreateDefaultChildRequiredData(), *MatchingSimStage)
474                       Вызывает NewChildren.Add(SimStageProperties)
477                   Иначе
477                     Если (UHierarchyCategory* HierarchyCategory = Cast<UHierarchyCategory>(Data))
479                       Объявляет — TSharedPtr<FHierarchyCategoryViewModel> CategoryViewModel = StaticCastSharedPtr<FHierarchyCategoryViewModel>(HierarchyViewModel);
481                       Объявляет — UNiagaraStackSummaryCategory* StackCategory = FindCurrentChildOfTypeByPredicate<UNiagaraStackSummaryCategory>(CurrentChildren, [&](UNiagaraStackSummaryCategory* StackCategoryCandidate) { if(StackCategoryCandidate->GetHierarchyCategory().IsValid()) { return StackCategoryCandidate->GetHierarchyCategory().Pin()->GetData() == CategoryViewModel->GetData(); } return false; });
492                       Если (StackCategory == nullptr)
494                         Записывает в StackCategory значение NewObject<UNiagaraStackSummaryCategory>(this)
495                         Вызывает StackCategory->Initialize(CreateDefaultChildRequiredData(), CategoryViewModel, GetOwnerStackItemEditorDataKey())
498                       Вызывает NewChildren.Add(StackCategory)
500                     Иначе
500                       Если (const UNiagaraHierarchyObjectProperty* ObjectProperty = Cast<UNiagaraHierarchyObjectProperty>(Data))
502                         Объявляет — TMap<FGuid, UObject*> ObjectsForProperties = GetEmitterViewModel()->GetSummaryHierarchyViewModel()->GetObjectsForProperties();
503                         Объявляет — FGuid ObjectGuid = ObjectProperty->GetPersistentIdentity().Guids.Num() > 0 ? ObjectProperty->GetPersistentIdentity().Guids[0] : FGuid();
505                         Если (ObjectsForProperties.Contains(ObjectGuid))
507                           Объявляет — UObject* Object = ObjectsForProperties[ObjectProperty->GetPersistentIdentity().Guids[0]];
509                           Объявляет — UNiagaraStackObject* StackObjectWithProperty = FindCurrentChildOfTypeByPredicate<UNiagaraStackObject>(CurrentChildren, [&](UNiagaraStackObject* StackObjectCandidate) { return StackObjectCandidate->GetObject() == Object && StackObjectCandidate->GetCustomName() == ObjectProperty->GetPersistentIdentity().Names[0]; });
515                           Если (StackObjectWithProperty == nullptr)
517                             Записывает в StackObjectWithProperty значение NewObject<UNiagaraStackObject>(this)
518                             Объявляет — bool bIsInTopLevelObject = false;
519                             Объявляет — bool bHideTopLevelCategories = false;
520                             Вызывает StackObjectWithProperty->Initialize(CreateDefaultChildRequiredData(), Object, bIsInTopLevelObject, bHideTopLevelCategories, GetStackEditorDataKey(), nullptr)
521                             Вызывает StackObjectWithProperty->SetCustomName(ObjectProperty->GetPersistentIdentity().Names[0])
522                             Вызывает StackObjectWithProperty->SetOnFilterDetailNodes(FNiagaraStackObjectShared::FOnFilterDetailNodes::CreateLambda([PropertyName = ObjectProperty->GetPersistentIdentity().Names[0]](const TArray<TSharedRef<IDetailTreeNode>>& InSourceNodes, TArray<TSharedRef<IDetailTreeNode>>& OutFilteredNodes) { for(const TSharedRef<IDetailTreeNode>& SourceNode : InSourceNodes) { TArray<TSharedRef<IDetailTreeNode>> ChildrenNodes; SourceNode->GetChildren(ChildrenNodes); for(TSharedRef<IDetailTreeNode> ChildNode : ChildrenNodes) { if(ChildNode->GetNodeName() == PropertyName) { OutFilteredNodes.Add(ChildNode); } } } }))
540                           Вызывает NewChildren.Add(StackObjectWithProperty)
545 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
547 Если (NewChildren.Num() == 0)
549   Объявляет — FText EmptyAssignmentNodeMessageText = LOCTEXT("EmptySummaryNodeMessage", "No Parameters in Emitter Summary.\n\nYou can click on the 'Edit' button in the top right to summon the Summary View Editor. It lets you add categories, modules or individual module inputs as well as renderer properties via drag & drop.");
550   Объявляет — UNiagaraStackItemTextContent* EmtpySummaryMessage = FindCurrentChildOfTypeByPredicate<UNiagaraStackItemTextContent>(CurrentChildren, [&](UNiagaraStackItemTextContent* CurrentStackItemTextContent) { return CurrentStackItemTextContent->GetDisplayName().IdenticalTo(EmptyAssignmentNodeMessageText); });
553   Если (EmtpySummaryMessage == nullptr)
555     Записывает в EmtpySummaryMessage значение NewObject<UNiagaraStackItemTextContent>(this)
556     Вызывает EmtpySummaryMessage->Initialize(CreateDefaultChildRequiredData(), EmptyAssignmentNodeMessageText, GetStackEditorDataKey())
559   Вызывает EmtpySummaryMessage->SetIsHidden(!GetShouldShowInStack())
561   Вызывает NewChildren.Add(EmtpySummaryMessage)
```

<a id="sym-392366"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 180 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0102(UNiagaraStackFunctionInput* CurrentInput)
```

Лямбда AST · строки 180–185

```
179 Захват лямбды — [&]
181 Возвращает CurrentInput->GetInputParameterHandle() == ModuleBaseInputData->InputName && CurrentInput->GetInputType() == ModuleBaseInputData->Type && CurrentInput->GetInputFunctionCallInitialScript() == OwningFunctionCallNode->FunctionScript // we are checking for node guid as we could have 2x the same input from 2 identical modules && CurrentInput->GetInputFunctionCallNode().NodeGuid == OwningFunctionCallNode->NodeGuid
```

<a id="sym-392367"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 217 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0202(UNiagaraStackFunctionInput* CurrentInput)
```

Лямбда AST · строки 217–222

```
216 Захват лямбды — [&]
218 Возвращает CurrentInput->GetInputParameterHandle() == ChildInputData->InputName && CurrentInput->GetInputType() == ChildInputData->Type && CurrentInput->GetInputFunctionCallInitialScript() == ChildFunctionNode->FunctionScript // we are checking for node guid as we could have 2x the same input from 2 identical modules && CurrentInput->GetInputFunctionCallNode().NodeGuid == ChildFunctionNode->NodeGuid
```

<a id="sym-392368"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 298 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0302(UNiagaraStackFunctionInput* CurrentInput)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [&]
299 Возвращает CurrentInput->GetInputParameterHandle() == VariableNameToTestAgainst && CurrentInput->GetInputType() == InputData->Type && &CurrentInput->GetInputFunctionCallNode() == InputData->FunctionCallNode
```

<a id="sym-392369"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 321 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0402(UNiagaraStackModuleItem* CurrentModule)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — [&]
321 Возвращает &CurrentModule->GetModuleNode() == MatchingFunctionCall
```

<a id="sym-392370"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 336 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0502(UNiagaraRendererProperties* Candidate)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [RendererIdentity = SummaryRenderer->GetPersistentIdentity().Guids[0]]
337 Возвращает Candidate->GetMergeId() == RendererIdentity
```

<a id="sym-392371"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 343 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0602(UNiagaraStackRendererItem* CurrentRenderer)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [&]
343 Возвращает CurrentRenderer->GetRendererProperties()->GetMergeId() == (*MatchingRendererProperties)->GetMergeId()
```

<a id="sym-392372"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 357 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0702(UNiagaraStackEmitterPropertiesItem* CurrentEmitterProperties)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [&]
357 Возвращает CurrentEmitterProperties->GetEmitterViewModel()->GetEmitter().Emitter->GetUniqueEmitterName() == EmitterProperties->GetPersistentIdentity().Names[0]
```

<a id="sym-392373"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 371 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0802(const FNiagaraEventScriptProperties& Candidate)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [EventHandlerIdentity = EventHandler->GetPersistentIdentity()]
372 Возвращает Candidate.Script->GetUsageId() == EventHandlerIdentity.Guids[0]
```

<a id="sym-392374"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 378 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0902(UNiagaraStackEventScriptItemGroup* CurrentEventProperties)
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — [&]
378 Возвращает CurrentEventProperties->GetScriptUsageId() == (*EventScriptPropertiesItem).Script->GetUsageId() && CurrentEventProperties->GetEventSourceEmitterId() == (*EventScriptPropertiesItem).SourceEmitterID
```

<a id="sym-392375"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 394 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0a02(const FNiagaraEventScriptProperties& Candidate)
```

Лямбда AST · строки 394–397

```
393 Захват лямбды — [EventHandlerIdentity = EventHandlerProperties->GetPersistentIdentity()]
395 Объявляет — FHierarchyElementIdentity CandidateIdentity = UNiagaraHierarchyEventHandlerProperties::MakeIdentity(Candidate);
396 Возвращает CandidateIdentity == EventHandlerIdentity
```

<a id="sym-392376"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 402 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0b02(UNiagaraStackEventHandlerPropertiesItem* CurrentEventProperties)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [&]
402 Возвращает CurrentEventProperties->GetEventScriptUsageId() == EventScriptPropertiesItem->Script->GetUsageId()
```

<a id="sym-392377"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 417 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0c02(UNiagaraSimulationStageBase* Candidate)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [RendererIdentity = SummarySimStage->GetPersistentIdentity().Guids[0]]
418 Возвращает Candidate->GetMergeId() == RendererIdentity
```

<a id="sym-392378"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 425 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0d02(UNiagaraStackSimulationStageGroup* CurrentSimStageItem)
```

Лямбда AST · строки 425–432

```
424 Захват лямбды — [&]
426 Если (CurrentSimStageItem->GetSimulationStage())
428   Возвращает CurrentSimStageItem->GetSimulationStage()->GetMergeId() == (*MatchingSimStage)->GetMergeId()
431 Возвращает false
```

<a id="sym-392379"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 451 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0e02(UNiagaraSimulationStageBase* Candidate)
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [RendererIdentity = SummarySimStageProperties->GetPersistentIdentity().Guids[0]]
452 Возвращает Candidate->GetMergeId() == RendererIdentity
```

<a id="sym-392380"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 459 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa0f02(UNiagaraStackSimulationStagePropertiesItem* CurrentSimStageItem)
```

Лямбда AST · строки 459–466

```
458 Захват лямбды — [&]
460 Если (CurrentSimStageItem->GetSimulationStage().IsValid())
462   Возвращает CurrentSimStageItem->GetSimulationStage()->GetMergeId() == (*MatchingSimStage)->GetMergeId()
465 Возвращает false
```

<a id="sym-392381"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 483 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1002(UNiagaraStackSummaryCategory* StackCategoryCandidate)
```

Лямбда AST · строки 483–490

```
482 Захват лямбды — [&]
484 Если (StackCategoryCandidate->GetHierarchyCategory().IsValid())
486   Возвращает StackCategoryCandidate->GetHierarchyCategory().Pin()->GetData() == CategoryViewModel->GetData()
489 Возвращает false
```

<a id="sym-392382"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 511 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1102(UNiagaraStackObject* StackObjectCandidate)
```

Лямбда AST · строки 511–513

```
510 Захват лямбды — [&]
512 Возвращает StackObjectCandidate->GetObject() == Object && StackObjectCandidate->GetCustomName() == ObjectProperty->GetPersistentIdentity().Names[0]
```

<a id="sym-392383"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 523 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1202(const TArray<TSharedRef<IDetailTreeNode>>& InSourceNodes, TArray<TSharedRef<IDetailTreeNode>>& OutFilteredNodes)
```

Лямбда AST · строки 523–537

```
522 Захват лямбды — [PropertyName = ObjectProperty->GetPersistentIdentity().Names[0]]
524 Перебор — for(const TSharedRef<IDetailTreeNode>& SourceNode : InSourceNodes)
526   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildrenNodes;
527   Вызывает SourceNode->GetChildren(ChildrenNodes)
529   Перебор — for(TSharedRef<IDetailTreeNode> ChildNode : ChildrenNodes)
531     Если (ChildNode->GetNodeName() == PropertyName)
533       Вызывает OutFilteredNodes.Add(ChildNode)
```

<a id="sym-392384"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 551 · function

```
UNiagaraStackSummaryViewCollection::RefreshChildrenInternal::__anon03c3deaa1302(UNiagaraStackItemTextContent* CurrentStackItemTextContent)
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — [&]
551 Возвращает CurrentStackItemTextContent->GetDisplayName().IdenticalTo(EmptyAssignmentNodeMessageText)
```

<a id="sym-392385"></a>

## UNiagaraStackSummaryViewCollection::GetSectionsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 565 · function

```
void UNiagaraStackSummaryViewCollection::GetSectionsInternal(TArray<FNiagaraStackSection> & OutStackSections) const
```

AST · строки 565–604

```
567 Объявляет — TConstArrayView<const TObjectPtr<UHierarchySection>> HierarchySections = GetHierarchySections();
569 Объявляет — TMap<const UHierarchySection*, TArray<UHierarchyCategory*>> SectionToCategoryMap;
571 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> ViewModel = GetEmitterViewModel();
572 Объявляет — const UHierarchyRoot* Root = ViewModel->GetEditorData().GetSummaryRoot();
574 Объявляет — TArray<UHierarchyCategory*> HierarchyCategories;
575 Вызывает Root->GetChildrenOfType<UHierarchyCategory>(HierarchyCategories, false)
577 Перебор — for(UHierarchyCategory* TopLevelHierarchyCategories : HierarchyCategories)
579   Если (const FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = TopLevelHierarchyCategories->FindMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>())
581     Если (SectionAssociation->Section.IsValid())
583       Вызывает SectionToCategoryMap.FindOrAdd(SectionAssociation->Section.Get()).Add(TopLevelHierarchyCategories)
588 Перебор — for(const UHierarchySection* HierarchySection : HierarchySections)
590   Объявляет — FNiagaraStackSection Section;
591   Записывает в Section.SectionDisplayName значение HierarchySection->GetSectionNameAsText()
592   Записывает в Section.Tooltip значение HierarchySection->GetTooltip()
594   Если (SectionToCategoryMap.Contains(HierarchySection))
596     Перебор — for(UHierarchyCategory* Category : SectionToCategoryMap[HierarchySection])
598       Вызывает Section.Categories.Add(FText::FromString(Category->ToString()))
602   Вызывает OutStackSections.Add(Section)
```

<a id="sym-392386"></a>

## UNiagaraStackSummaryViewCollection::GetHierarchySections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 606 · function

```
TConstArrayView<const TObjectPtr<UHierarchySection>> UNiagaraStackSummaryViewCollection::GetHierarchySections() const
```

AST · строки 606–615

```
608 Если (GetEmitterViewModel().IsValid())
610   Возвращает GetEmitterViewModel()->GetEditorData().GetSummarySections()
613 Объявляет — static TArray<const TObjectPtr<UHierarchySection>> Dummy;
614 Возвращает Dummy
```

<a id="sym-392387"></a>

## UNiagaraStackSummaryViewCollection::FilterByActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 617 · function

```
bool UNiagaraStackSummaryViewCollection::FilterByActiveSection(const UNiagaraStackEntry & Child) const
```

AST · строки 617–629

```
619 Объявляет — bool bIsAllowed = Super::FilterByActiveSection(Child);
622 Объявляет — FText ActiveSection = GetActiveSection();
623 Если (ActiveSection.IdenticalTo(AllSectionName) == false && Child.IsA<UNiagaraStackFunctionInput>())
625   Записывает в bIsAllowed значение false
628 Возвращает bIsAllowed
```

<a id="sym-392388"></a>

## UNiagaraStackSummaryViewCollection::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 631 · function

```
bool UNiagaraStackSummaryViewCollection::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

AST · строки 631–645

```
633 Если (GetStackEditorData().GetShowOnlyModified() == false)
635   Возвращает true
638 Объявляет — const UNiagaraStackFunctionInput* FunctionInput = Cast<UNiagaraStackFunctionInput>(&Child);
639 Если (FunctionInput == nullptr || FunctionInput->CanReset() || FunctionInput->HasAnyResettableChildrenInputs())
641   Возвращает true
644 Возвращает false
```

<a id="sym-392389"></a>

## UNiagaraStackSummaryViewCollection::OnViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 647 · function

```
void UNiagaraStackSummaryViewCollection::OnViewStateChanged()
```

AST · строки 647–655

```
649 Если (!IsFinalized())
651   Вызывает CacheLastActiveSection()
652   Вызывает UpdateCachedSectionData()
653   Вызывает RefreshChildren()
```

<a id="sym-392390"></a>

## UNiagaraStackSummaryViewCollection::OnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 657 · function

```
void UNiagaraStackSummaryViewCollection::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

AST · строки 657–679

```
663 Если (IsFinalized() || GEditor == nullptr)
665   Завершает вызов без значения
668 Объявляет — TWeakObjectPtr<UNiagaraStackSummaryViewCollection> WeakThis(this);
669 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([WeakThis]() { if (UNiagaraStackSummaryViewCollection* StrongThis = WeakThis.Get()) { if (!StrongThis->IsFinalized()) { StrongThis->OnViewStateChanged(); } } })
```

<a id="sym-392391"></a>

## UNiagaraStackSummaryViewCollection::OnHierarchyChanged::__anon03c3deaa1402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.cpp, строка 670 · function

```
UNiagaraStackSummaryViewCollection::OnHierarchyChanged::__anon03c3deaa1402()
```

Лямбда AST · строки 670–678

```
669 Захват лямбды — [WeakThis]
671 Если (UNiagaraStackSummaryViewCollection* StrongThis = WeakThis.Get())
673   Если (!StrongThis->IsFinalized())
675     Вызывает StrongThis->OnViewStateChanged()
```

<a id="sym-392392"></a>

## UNiagaraStackSystemPropertiesItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 18 · function

```
void UNiagaraStackSystemPropertiesItem::Initialize(FRequiredEntryData InRequiredEntryData)
```

AST · строки 18–22

```
20 Вызывает Super::Initialize(InRequiredEntryData, TEXT("SystemProperties"))
21 Записывает в System значение &GetSystemViewModel()->GetSystem()
```

<a id="sym-392393"></a>

## UNiagaraStackSystemPropertiesItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 24 · function

```
FText UNiagaraStackSystemPropertiesItem::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SystemPropertiesName", "System Properties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("SystemPropertiesName", "System Properties")
```

<a id="sym-392394"></a>

## UNiagaraStackSystemPropertiesItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 29 · function

```
FText UNiagaraStackSystemPropertiesItem::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "SystemPropertiesTooltip", "Properties of the System. These cannot change at runtime.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("SystemPropertiesTooltip", "Properties of the System. These cannot change at runtime.")
```

<a id="sym-392395"></a>

## UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 34 · function

```
void UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 34–119

```
36 Если (SystemObject == nullptr)
38   Записывает в SystemObject значение NewObject<UNiagaraStackObject>(this)
39   Объявляет — FRequiredEntryData RequiredEntryData(GetSystemViewModel(), GetEmitterViewModel(), FExecutionCategoryNames::System, NAME_None, GetStackEditorData());
40   Объявляет — bool bIsTopLevelObject = true;
41   Объявляет — bool bHideTopLevelCategories = false;
42   Вызывает SystemObject->Initialize(RequiredEntryData, System.Get(), bIsTopLevelObject, bHideTopLevelCategories, GetStackEditorDataKey())
43   Вызывает SystemObject->RegisterInstancedCustomPropertyLayout(UNiagaraSystem::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraSystemDetails::MakeInstance))
45 Вызывает NewChildren.Add(SystemObject)
46 Вызывает bCanResetToBase.Reset()
49 Объявляет — UNiagaraSystem* SystemPtr = System.Get();
50 Объявляет — TWeakPtr<FNiagaraSystemViewModel> WeakSysViewModel = GetSystemViewModel();
51 Если (SystemPtr && SystemPtr->GetOverrideScalabilitySettings() && SystemPtr->GetEffectType() == nullptr)
53   Объявляет — FText FixDescription = LOCTEXT("FixOverridesWithNoEffectType", "Disable Overrides");
54   Объявляет — FStackIssueFix FixIssue( FixDescription, FStackIssueFixDelegate::CreateLambda([=]() { if (auto Pinned = WeakSysViewModel.Pin()) { FScopedTransaction ScopedTransaction(FixDescription); Pinned->GetSystem().Modify(); Pinned->GetSystem().SetOverrideScalabilitySettings(false); Pinned->RefreshAll(); } }));
67   Объявляет — FStackIssue OverridesWithNoEffectTypeWarning( EStackIssueSeverity::Warning, LOCTEXT("FixOverridesWithNoEffectTypeSummaryText", "Scalability overrides with no Effect Type."), LOCTEXT("FixOverridesWithNoEffectTypeErrorText", "Scalability settings cannot be overriden if the System has no Effect Type."), GetStackEditorDataKey(), false, FixIssue);
75   Вызывает NewIssues.Add(OverridesWithNoEffectTypeWarning)
79 Если (System->NeedsWarmup())
81   Объявляет — float WarmupDelta = System->GetWarmupTickDelta();
82   Объявляет — const UNiagaraSettings* NiagaraSettings = GetDefault<UNiagaraSettings>();
83   Перебор — for (FNiagaraEmitterHandle& EmitterHandle : System->GetEmitterHandles())
85     Если (NiagaraSettings->bLimitDeltaTime && NiagaraSettings->MaxDeltaTimePerTick < WarmupDelta)
87       Объявляет — TArray<FStackIssueFix> Fixes;
89       Объявляет — float MaxEmitterDt = NiagaraSettings->MaxDeltaTimePerTick;
91       Объявляет — FText FixDescriptionReduceWarmupDt = LOCTEXT("FixWarmupDeltaTime", "Reduce System Warmup Delta Time");
92       Вызывает Fixes.Emplace( FixDescriptionReduceWarmupDt, FStackIssueFixDelegate::CreateLambda([=]() { if (auto Pinned = WeakSysViewModel.Pin()) { FScopedTransaction ScopedTransaction(FixDescriptionReduceWarmupDt); Pinned->GetSystem().Modify(); Pinned->GetSystem().SetWarmupTickDelta(MaxEmitterDt); Pinned->RefreshAll(); } }))
105       Объявляет — FStackIssue WarmupDeltaTimeExceedsEmitterDeltaTimeWarning( EStackIssueSeverity::Warning, LOCTEXT("WarmupDeltaTimeExceedsEmitterDeltaTimeWarningSummary", "System Warmup Delta Time Exceeds Emitter Max Delta Time."), FText::Format(LOCTEXT("WarmupDeltaTimeExceedsEmitterDeltaTimeWarningText", "Emitter {0} has a Max Tick Delta Time smaller than the System's Warmup Delta Time. This could cause unintended results during warmup for this emitter.\nThe max tick delta time can be changed in the Niagara setting."), FText::FromString(EmitterHandle.GetUniqueInstanceName())), GetStackEditorDataKey(), false, Fixes);
113       Вызывает NewIssues.Add(WarmupDeltaTimeExceedsEmitterDeltaTimeWarning)
118 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
```

<a id="sym-392396"></a>

## UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal::__anon297159860102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 57 · function

```
UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal::__anon297159860102()
```

Лямбда AST · строки 57–65

```
56 Захват лямбды — [=]
58 Если (auto Pinned = WeakSysViewModel.Pin())
60   Объявляет — FScopedTransaction ScopedTransaction(FixDescription);
61   Вызывает Pinned->GetSystem().Modify()
62   Вызывает Pinned->GetSystem().SetOverrideScalabilitySettings(false)
63   Вызывает Pinned->RefreshAll()
```

<a id="sym-392397"></a>

## UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal::__anon297159860202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 95 · function

```
UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal::__anon297159860202()
```

Лямбда AST · строки 95–103

```
94 Захват лямбды — [=]
96 Если (auto Pinned = WeakSysViewModel.Pin())
98   Объявляет — FScopedTransaction ScopedTransaction(FixDescriptionReduceWarmupDt);
99   Вызывает Pinned->GetSystem().Modify()
100   Вызывает Pinned->GetSystem().SetWarmupTickDelta(MaxEmitterDt)
101   Вызывает Pinned->RefreshAll()
```

<a id="sym-392398"></a>

## UNiagaraStackSystemPropertiesItem::SystemPropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemPropertiesItem.cpp, строка 121 · function

```
void UNiagaraStackSystemPropertiesItem::SystemPropertiesChanged()
```

AST · строки 121–130

```
123 Вызывает bCanResetToBase.Reset()
125 Вызывает GetSystemViewModel()->GetSystemStackViewModel()->RequestValidationUpdate()
126 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : GetSystemViewModel()->GetEmitterHandleViewModels())
128   Вызывает EmitterHandleViewModel->GetEmitterStackViewModel()->RequestValidationUpdate()
```

<a id="sym-392399"></a>

## FParameterStoreGroupAddAction::FParameterStoreGroupAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 24 · function

```
FParameterStoreGroupAddAction::FParameterStoreGroupAddAction(FNiagaraVariable InNewParameterVariable)
```

AST · строки 24–27

```
25 Инициализирует — : NewParameterVariable(InNewParameterVariable)
26 Пустое тело функции.
```

<a id="sym-392400"></a>

## FParameterStoreGroupAddAction::GetNewParameterVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 29 · function

```
FNiagaraVariable FParameterStoreGroupAddAction::GetNewParameterVariable() const
```

AST · строки 29–32

```
31 Возвращает NewParameterVariable
```

<a id="sym-392401"></a>

## FParameterStoreGroupAddAction::GetCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 34 · function

```
TArray<FString> FParameterStoreGroupAddAction::GetCategories() const
```

AST · строки 34–37

```
36 Возвращает {FNiagaraEditorUtilities::GetVariableTypeCategory(GetNewParameterVariable()).ToString()}
```

<a id="sym-392402"></a>

## FParameterStoreGroupAddAction::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 39 · function

```
FText FParameterStoreGroupAddAction::GetDisplayName() const
```

AST · строки 39–42

```
41 Возвращает NewParameterVariable.GetType().GetNameText()
```

<a id="sym-392403"></a>

## FParameterStoreGroupAddAction::GetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 44 · function

```
FText FParameterStoreGroupAddAction::GetDescription() const
```

AST · строки 44–47

```
46 Возвращает FText::Format(LOCTEXT("AddParameterActionDescriptionFormat", "Create a new {0} parameter."), GetDisplayName())
```

<a id="sym-392404"></a>

## FParameterStoreGroupAddAction::GetKeywords

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 49 · function

```
FText FParameterStoreGroupAddAction::GetKeywords() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FText()
```

<a id="sym-392405"></a>

## FParameterStoreGroupAddAction::GetFavoritesData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 54 · function

```
TOptional<FNiagaraFavoritesActionData> FParameterStoreGroupAddAction::GetFavoritesData() const
```

AST · строки 54–57

```
56 Возвращает TOptional<FNiagaraFavoritesActionData>()
```

<a id="sym-392406"></a>

## FParameterStoreGroupAddAction::IsInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 59 · function

```
bool FParameterStoreGroupAddAction::IsInLibrary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-392407"></a>

## FParameterStoreGroupAddAction::GetSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 64 · function

```
FNiagaraActionSourceData FParameterStoreGroupAddAction::GetSourceData() const
```

Возвращает результат FNiagaraActionSourceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FNiagaraActionSourceData()
```

<a id="sym-392408"></a>

## FParameterStoreGroupAddAction::GetPreviewMoviePath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 69 · function

```
TOptional<FSoftObjectPath> FParameterStoreGroupAddAction::GetPreviewMoviePath() const
```

AST · строки 69–72

```
71 Возвращает {}
```

<a id="sym-392409"></a>

## FParameterStoreGroupAddUtiliites::FParameterStoreGroupAddUtiliites

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 81 · function

```
FParameterStoreGroupAddUtiliites::FParameterStoreGroupAddUtiliites(UObject & InParameterStoreOwner,FNiagaraParameterStore & InParameterStore,UNiagaraStackEditorData & InStackEditorData,FOnItemAdded InOnItemAdded)
```

AST · строки 81–87

```
82 Инициализирует — : TNiagaraStackItemGroupAddUtilities(LOCTEXT("ScriptGroupAddItemName", "Parameter"), EAddMode::AddFromAction, true, false, InOnItemAdded) , ParameterStoreOwner(InParameterStoreOwner) , ParameterStore(InParameterStore) , StackEditorData(InStackEditorData)
86 Пустое тело функции.
```

<a id="sym-392410"></a>

## FParameterStoreGroupAddUtiliites::AddItemDirectly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 89 · function

```
void FParameterStoreGroupAddUtiliites::AddItemDirectly()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает unimplemented()
```

<a id="sym-392411"></a>

## FParameterStoreGroupAddUtiliites::GenerateAddActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 91 · function

```
void FParameterStoreGroupAddUtiliites::GenerateAddActions(TArray<TSharedRef<INiagaraStackItemGroupAddAction>> & OutAddActions,const FNiagaraStackItemGroupAddOptions & AddProperties) const
```

AST · строки 91–101

```
93 Объявляет — TArray<FNiagaraTypeDefinition> AvailableTypes;
94 Вызывает FNiagaraStackGraphUtilities::GetNewParameterAvailableTypes(AvailableTypes, FNiagaraConstants::UserNamespace)
95 Перебор — for (const FNiagaraTypeDefinition& AvailableType : AvailableTypes)
97   Объявляет — FNiagaraParameterHandle NewParameterHandle(FNiagaraConstants::UserNamespace, *(TEXT("New") + AvailableType.GetName()));
98   Объявляет — FNiagaraVariable NewParameterVariable(AvailableType, NewParameterHandle.GetParameterHandleString());
99   Вызывает OutAddActions.Add(MakeShared<FParameterStoreGroupAddAction>(NewParameterVariable))
```

<a id="sym-392412"></a>

## FParameterStoreGroupAddUtiliites::ExecuteAddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 103 · function

```
void FParameterStoreGroupAddUtiliites::ExecuteAddAction(TSharedRef<INiagaraStackItemGroupAddAction> AddAction,int32 TargetIndex)
```

AST · строки 103–112

```
105 Объявляет — TSharedRef<FParameterStoreGroupAddAction> ParameterAddAction = StaticCastSharedRef<FParameterStoreGroupAddAction>(AddAction);
106 Объявляет — FNiagaraVariable NewParameterVariable = ParameterAddAction->GetNewParameterVariable();
107 Объявляет — bool bSuccess = FNiagaraEditorUtilities::AddParameter(NewParameterVariable, ParameterStore, ParameterStoreOwner, &StackEditorData);
108 Если (bSuccess)
110   Вызывает OnItemAdded.ExecuteIfBound(NewParameterVariable)
```

<a id="sym-392413"></a>

## UNiagaraStackSystemPropertiesGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 120 · function

```
void UNiagaraStackSystemPropertiesGroup::Initialize(FRequiredEntryData InRequiredEntryData)
```

AST · строки 120–125

```
122 Объявляет — FText DisplayName = LOCTEXT("SystemPropertiesGroupName", "Properties");
123 Объявляет — FText Tooltip = LOCTEXT("SystemSettingsTooltip", "Properties set for the entire system.");
124 Вызывает Super::Initialize(InRequiredEntryData, DisplayName, Tooltip, nullptr)
```

<a id="sym-392414"></a>

## UNiagaraStackSystemPropertiesGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 127 · function

```
const FSlateBrush * UNiagaraStackSystemPropertiesGroup::GetIconBrush() const
```

AST · строки 127–130

```
129 Возвращает FAppStyle::Get().GetBrush("Icons.Details")
```

<a id="sym-392415"></a>

## UNiagaraStackSystemPropertiesGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 132 · function

```
void UNiagaraStackSystemPropertiesGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 132–145

```
134 Объявляет — UNiagaraStackSystemPropertiesItem* SystemPropertiesItem = FindCurrentChildOfTypeByPredicate<UNiagaraStackSystemPropertiesItem>(CurrentChildren, [=](UNiagaraStackSystemPropertiesItem* CurrentItem) { return true; });
137 Если (SystemPropertiesItem == nullptr)
139   Записывает в SystemPropertiesItem значение NewObject<UNiagaraStackSystemPropertiesItem>(this)
140   Вызывает SystemPropertiesItem->Initialize(CreateDefaultChildRequiredData())
142 Вызывает NewChildren.Add(SystemPropertiesItem)
144 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
```

<a id="sym-392416"></a>

## UNiagaraStackSystemPropertiesGroup::RefreshChildrenInternal::__anonea6bf9c80102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 135 · function

```
UNiagaraStackSystemPropertiesGroup::RefreshChildrenInternal::__anonea6bf9c80102(UNiagaraStackSystemPropertiesItem* CurrentItem)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [=]
135 Возвращает true
```

<a id="sym-392417"></a>

## UNiagaraStackSystemUserParametersGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 147 · function

```
void UNiagaraStackSystemUserParametersGroup::Initialize(FRequiredEntryData InRequiredEntryData,UObject * InOwner,FNiagaraParameterStore * InParameterStore)
```

AST · строки 147–157

```
152 Объявляет — FText DisplayName = LOCTEXT("SystemUserParametersGroupName", "User Parameters");
153 Объявляет — FText Tooltip = LOCTEXT("SystemUserParametersTooltip", "Brings the User Parameters tab to the front. This button will go away with the next release.\nThe User Parameters tab allows you to set default values and hierarchies for user parameters.\nUser Parameters are exposed to systems outside Niagara (like Blueprints) and can be dynamically changed at runtime.\n");
154 Вызывает Super::Initialize(InRequiredEntryData, DisplayName, Tooltip, nullptr)
156 Записывает в Owner значение InOwner
```

<a id="sym-392418"></a>

## UNiagaraStackSystemUserParametersGroup::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackSystemSettingsGroup.cpp, строка 159 · function

```
FText UNiagaraStackSystemUserParametersGroup::GetIconText() const
```

AST · строки 159–162

```
161 Возвращает FText::FromString(FString(TEXT("\xf007")/* fa-user */))
```

<a id="sym-392419"></a>

## GetUserFriendlyFunctionName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 26 · function

```
FText GetUserFriendlyFunctionName(UNiagaraNodeFunctionCall * Node)
```

AST · строки 26–34

```
28 Если (Node->IsA<UNiagaraNodeAssignment>())
31   Возвращает LOCTEXT("AssignmentNodeName", "SetVariables")
33 Возвращает FText::FromString(Node->GetFunctionName())
```

<a id="sym-392420"></a>

## UNiagaraStackValueCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 36 · function

```
void UNiagaraStackValueCollection::Initialize(FRequiredEntryData InRequiredEntryData,FString InOwningStackItemEditorDataKey,FString InStackEditorDataKey)
```

AST · строки 36–41

```
38 Вызывает Super::Initialize(InRequiredEntryData, InOwningStackItemEditorDataKey, InStackEditorDataKey)
39 Вызывает AddChildFilter(FOnFilterChild::CreateUObject(this, &UNiagaraStackValueCollection::FilterByActiveSection))
40 Записывает в ActiveSectionCache значение GetStackEditorData().GetStackEntryActiveSection(GetStackEditorDataKey(), AllSectionName)
```

<a id="sym-392421"></a>

## UNiagaraStackValueCollection::SetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 43 · function

```
void UNiagaraStackValueCollection::SetShouldDisplayLabel(bool bInShouldDisplayLabel)
```

Выполняет присваивание bShouldDisplayLabel из bInShouldDisplayLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bShouldDisplayLabel значение bInShouldDisplayLabel
```

<a id="sym-392422"></a>

## UNiagaraStackValueCollection::GetSections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 48 · function

```
const TArray<FText> & UNiagaraStackValueCollection::GetSections() const
```

Границы Ctags · строки 48–55

```
50 Если (SectionsCache.IsSet() == false)
52   Вызывает UpdateCachedSectionData()
54 Возвращает SectionsCache.GetValue()
```

<a id="sym-392423"></a>

## UNiagaraStackValueCollection::GetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 57 · function

```
FText UNiagaraStackValueCollection::GetActiveSection() const
```

AST · строки 57–64

```
59 Если (ActiveSectionCache.IsSet() == false)
61   Вызывает UpdateCachedSectionData()
63 Возвращает ActiveSectionCache.GetValue()
```

<a id="sym-392424"></a>

## UNiagaraStackValueCollection::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 66 · function

```
void UNiagaraStackValueCollection::SetActiveSection(FText InActiveSection)
```

AST · строки 66–71

```
68 Записывает в ActiveSectionCache значение InActiveSection
69 Вызывает GetStackEditorData().SetStackEntryActiveSection(GetStackEditorDataKey(), InActiveSection)
70 Вызывает RefreshFilteredChildren()
```

<a id="sym-392425"></a>

## UNiagaraStackValueCollection::GetTooltipForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 73 · function

```
FText UNiagaraStackValueCollection::GetTooltipForSection(FString Section) const
```

AST · строки 73–81

```
75 Если (SectionToTooltipMapCache.IsSet() && SectionToTooltipMapCache->Contains(Section))
77   Возвращает SectionToTooltipMapCache.GetValue()[Section]
80 Возвращает FText::GetEmpty()
```

<a id="sym-392426"></a>

## UNiagaraStackValueCollection::CacheLastActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 83 · function

```
void UNiagaraStackValueCollection::CacheLastActiveSection()
```

AST · строки 83–89

```
85 Если (ActiveSectionCache.IsSet())
87   Записывает в LastActiveSection значение ActiveSectionCache.GetValue()
```

<a id="sym-392427"></a>

## UNiagaraStackValueCollection::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 91 · function

```
bool UNiagaraStackValueCollection::GetCanExpand() const
```

AST · строки 91–94

```
93 Возвращает bShouldDisplayLabel
```

<a id="sym-392428"></a>

## UNiagaraStackValueCollection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 96 · function

```
bool UNiagaraStackValueCollection::GetShouldShowInStack() const
```

AST · строки 96–99

```
98 Возвращает GetSections().Num() > 0 || bShouldDisplayLabel
```

<a id="sym-392429"></a>

## UNiagaraStackValueCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 101 · function

```
void UNiagaraStackValueCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

AST · строки 101–108

```
103 Вызывает Super::RefreshChildrenInternal(CurrentChildren, NewChildren, NewIssues)
104 Записывает в LastActiveSection значение ActiveSectionCache.IsSet() ? ActiveSectionCache.GetValue() : AllSectionName
105 Вызывает SectionsCache.Reset()
106 Вызывает SectionToCategoryMapCache.Reset()
107 Вызывает ActiveSectionCache.Reset()
```

<a id="sym-392430"></a>

## UNiagaraStackValueCollection::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 110 · function

```
int32 UNiagaraStackValueCollection::GetChildIndentLevel() const
```

Возвращает результат GetIndentLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–114

```
113 Возвращает GetIndentLevel()
```

<a id="sym-392431"></a>

## UNiagaraStackValueCollection::FilterByActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 116 · function

```
bool UNiagaraStackValueCollection::FilterByActiveSection(const UNiagaraStackEntry & Child) const
```

AST · строки 116–129

```
118 Объявляет — const TArray<FText>& Sections = GetSections();
119 Объявляет — FText ActiveSection = GetActiveSection();
120 Если (Sections.Num() == 0 || ActiveSection.IdenticalTo(AllSectionName) || SectionToCategoryMapCache.IsSet() == false)
122   Возвращает true
125 Объявляет — TArray<FText>* ActiveCategoryNames = SectionToCategoryMapCache->Find(ActiveSection.ToString());
126 Объявляет — const UNiagaraStackCategory* ChildCategory = Cast<UNiagaraStackCategory>(&Child);
127 Возвращает ChildCategory == nullptr || ActiveCategoryNames == nullptr || ActiveCategoryNames->ContainsByPredicate( [ChildCategory](const FText& ActiveCategoryName) { return ActiveCategoryName.EqualTo(ChildCategory->GetDisplayName()); })
```

<a id="sym-392432"></a>

## UNiagaraStackValueCollection::FilterByActiveSection::__anonee39d52e0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 128 · function

```
UNiagaraStackValueCollection::FilterByActiveSection::__anonee39d52e0102(const FText& ActiveCategoryName)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [ChildCategory]
128 Возвращает ActiveCategoryName.EqualTo(ChildCategory->GetDisplayName())
```

<a id="sym-392433"></a>

## UNiagaraStackValueCollection::UpdateCachedSectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 131 · function

```
void UNiagaraStackValueCollection::UpdateCachedSectionData() const
```

AST · строки 131–198

```
133 Объявляет — TArray<FText> Sections;
134 Объявляет — TMap<FString, TArray<FText>> SectionToCategoryMap;
135 Объявляет — TMap<FString, FText> SectionToTooltipMap;
136 Объявляет — TArray<FNiagaraStackSection> StackSections;
137 Вызывает GetSectionsInternal(StackSections)
139 Если (StackSections.Num() > 0)
142   Объявляет — TArray<FText> CategoryNames;
143   Объявляет — TArray<UNiagaraStackCategory*> ChildCategories;
144   Вызывает GetUnfilteredChildrenOfType(ChildCategories)
146   Перебор — for (UNiagaraStackCategory* ChildCategory : ChildCategories)
148     Если (ChildCategory->GetShouldShowInStack())
150       Вызывает CategoryNames.Add(ChildCategory->GetDisplayName())
155   Перебор — for (const FNiagaraStackSection& StackSection : StackSections)
157     Объявляет — TArray<FText> ContainedCategories;
158     Перебор — for (FText SectionCategory : StackSection.Categories)
160       Если (CategoryNames.ContainsByPredicate([SectionCategory](FText CategoryName) { return CategoryName.EqualTo(SectionCategory); }))
162         Вызывает ContainedCategories.Add(SectionCategory)
165     Если (ContainedCategories.Num() > 0)
167       Вызывает Sections.Add(StackSection.SectionDisplayName)
168       Вызывает SectionToCategoryMap.Add(StackSection.SectionDisplayName.ToString(), ContainedCategories)
171     Вызывает SectionToTooltipMap.Add(StackSection.SectionDisplayName.ToString(), StackSection.Tooltip)
174   Вызывает Sections.Add(AllSectionName)
175   Вызывает SectionToCategoryMap.Add(AllSectionName.ToString(), CategoryNames)
177   Если (Sections.Num() == 1)
180     Вызывает Sections.Empty()
181     Вызывает SectionToCategoryMap.Empty()
182     Вызывает SectionToTooltipMap.Empty()
186 Записывает в SectionsCache значение Sections
187 Записывает в SectionToCategoryMapCache значение SectionToCategoryMap
188 Записывает в SectionToTooltipMapCache значение SectionToTooltipMap
189 Объявляет — FText LastActiveSectionLocal = LastActiveSection;
190 Если (Sections.ContainsByPredicate([LastActiveSectionLocal](FText Section) { return Section.EqualTo(LastActiveSectionLocal); }))
192   Записывает в ActiveSectionCache значение LastActiveSection
194 Иначе
196   Записывает в ActiveSectionCache значение AllSectionName
```

<a id="sym-392434"></a>

## UNiagaraStackValueCollection::UpdateCachedSectionData::__anonee39d52e0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 160 · function

```
UNiagaraStackValueCollection::UpdateCachedSectionData::__anonee39d52e0202(FText CategoryName)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [SectionCategory]
160 Возвращает CategoryName.EqualTo(SectionCategory)
```

<a id="sym-392435"></a>

## UNiagaraStackValueCollection::UpdateCachedSectionData::__anonee39d52e0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackValueCollection.cpp, строка 190 · function

```
UNiagaraStackValueCollection::UpdateCachedSectionData::__anonee39d52e0302(FText Section)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [LastActiveSectionLocal]
190 Возвращает Section.EqualTo(LastActiveSectionLocal)
```

<a id="sym-392436"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 25 · function

```
UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel(TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel)
```

Границы Ctags · строки 25–29

```
28 Пустое тело функции.
```

<a id="sym-392437"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 31 · function

```
UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel(TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

Границы Ctags · строки 31–35

```
34 Пустое тело функции.
```

<a id="sym-392438"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 37 · function

```
bool UNiagaraStackViewModel::FTopLevelViewModel::IsValid() const
```

Границы Ctags · строки 37–41

```
39 Возвращает (SystemViewModel.IsValid() && EmitterHandleViewModel.IsValid() == false) || (SystemViewModel.IsValid() == false && EmitterHandleViewModel.IsValid())
```

<a id="sym-392439"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::GetStackEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 43 · function

```
UNiagaraStackEditorData * UNiagaraStackViewModel::FTopLevelViewModel::GetStackEditorData() const
```

Границы Ctags · строки 43–57

```
45 Если (SystemViewModel.IsValid())
47   Возвращает &SystemViewModel->GetEditorData().GetStackEditorData()
49 Иначе
49   Если (EmitterHandleViewModel.IsValid())
51     Возвращает &EmitterHandleViewModel->GetEmitterViewModel()->GetEditorData().GetStackEditorData()
53   Иначе
55     Возвращает nullptr
```

<a id="sym-392440"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::GetMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 59 · function

```
void UNiagaraStackViewModel::FTopLevelViewModel::GetMessageStores(TArray<FNiagaraMessageSourceAndStore> & OutMessageStores)
```

Границы Ctags · строки 59–69

```
61 Если (SystemViewModel.IsValid())
63   Вызывает SystemViewModel->GetSystemMessageStores(OutMessageStores)
65 Иначе
65   Если (EmitterHandleViewModel.IsValid())
67     Вызывает EmitterHandleViewModel->GetEmitterViewModel()->GetEmitterMessageStores(OutMessageStores)
```

<a id="sym-392441"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 71 · function

```
FText UNiagaraStackViewModel::FTopLevelViewModel::GetDisplayName() const
```

Границы Ctags · строки 71–85

```
73 Если (SystemViewModel.IsValid())
75   Возвращает SystemViewModel->GetDisplayName()
77 Иначе
77   Если (EmitterHandleViewModel.IsValid())
79     Возвращает EmitterHandleViewModel->GetNameText()
81   Иначе
83     Возвращает FText()
```

<a id="sym-392442"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 87 · function

```
bool UNiagaraStackViewModel::FTopLevelViewModel::operator ==(const FTopLevelViewModel & Other) const
```

Границы Ctags · строки 87–90

```
89 Возвращает Other.SystemViewModel == SystemViewModel && Other.EmitterHandleViewModel == EmitterHandleViewModel && Other.RootEntry == RootEntry
```

<a id="sym-392443"></a>

## UNiagaraStackViewModel::UpdateStackWithValidationResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 92 · function

```
void UNiagaraStackViewModel::UpdateStackWithValidationResults()
```

AST · строки 92–115

```
94 Записывает в bValidatorUpdatePending значение false
97 Объявляет — TArray<UNiagaraStackEntry*> EntriesToClear;
98 Вызывает RootEntry->GetUnfilteredChildren(EntriesToClear)
99 Цикл с условием — while (EntriesToClear.Num() > 0)
101   Объявляет — UNiagaraStackEntry* Entry = EntriesToClear.Pop();
102   Вызывает Entry->ClearExternalIssues()
103   Вызывает Entry->GetUnfilteredChildren(EntriesToClear)
106 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SysViewModel = SystemViewModel.Pin();
107 Вызывает NiagaraValidation::ValidateAllRulesInSystem(SysViewModel, [](const FNiagaraValidationResult& Result) { EStackIssueSeverity Severity = (Result.Severity == ENiagaraValidationSeverity::Error) ? EStackIssueSeverity::Error : (Result.Severity == ENiagaraValidationSeverity::Warning ? EStackIssueSeverity::Warning : EStackIssueSeverity::Info); if (UNiagaraStackEntry* SourceEntry = Cast<UNiagaraStackEntry>(Result.SourceObject.Get())) { SourceEntry->AddValidationIssue(Severity, Result.SummaryText, Result.Description, Result.Severity == ENiagaraValidationSeverity::Info, Result.Fixes, Result.Links); } })
```

<a id="sym-392444"></a>

## UNiagaraStackViewModel::UpdateStackWithValidationResults::__anon530617910102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 108 · function

```
UNiagaraStackViewModel::UpdateStackWithValidationResults::__anon530617910102(const FNiagaraValidationResult& Result)
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — []
109 Объявляет — EStackIssueSeverity Severity = (Result.Severity == ENiagaraValidationSeverity::Error) ? EStackIssueSeverity::Error : (Result.Severity == ENiagaraValidationSeverity::Warning ? EStackIssueSeverity::Warning : EStackIssueSeverity::Info);
110 Если (UNiagaraStackEntry* SourceEntry = Cast<UNiagaraStackEntry>(Result.SourceObject.Get()))
112   Вызывает SourceEntry->AddValidationIssue(Severity, Result.SummaryText, Result.Description, Result.Severity == ENiagaraValidationSeverity::Info, Result.Fixes, Result.Links)
```

<a id="sym-392445"></a>

## UNiagaraStackViewModel::InitializeWithViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 117 · function

```
void UNiagaraStackViewModel::InitializeWithViewModels(TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel,FNiagaraStackViewModelOptions InOptions)
```

AST · строки 117–167

```
119 Вызывает Reset()
120 Записывает в Options значение InOptions
121 Если (InSystemViewModel.IsValid())
123   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel;
124   Если (InEmitterHandleViewModel.IsValid())
126     Записывает в EmitterViewModel значение InEmitterHandleViewModel->GetEmitterViewModel()
127     Если (EmitterViewModel.IsValid())
129       Вызывает EmitterViewModel->OnParentRemoved().AddUObject(this, &UNiagaraStackViewModel::EmitterParentRemoved)
131       Если (UNiagaraEmitter* Emitter = EmitterViewModel->GetEmitter().Emitter)
133         Вызывает EmitterViewModel->GetEditorData().OnSummaryViewStateChanged().AddUObject(this, &UNiagaraStackViewModel::RequestRefreshDeferred)
136     Вызывает InEmitterHandleViewModel->GetEmitterHandle()->OnEmitterModeChanged().AddUObject(this, &UNiagaraStackViewModel::RequestRefreshDeferred)
138   Иначе
140     Записывает в EmitterViewModel значение TSharedPtr<FNiagaraEmitterViewModel>()
143   Объявляет — UNiagaraStackRoot* StackRoot = NewObject<UNiagaraStackRoot>(this);
144   Объявляет — UNiagaraStackEntry::FRequiredEntryData RequiredEntryData(InSystemViewModel.ToSharedRef(), EmitterViewModel, UNiagaraStackEntry::FExecutionCategoryNames::System, UNiagaraStackEntry::FExecutionSubcategoryNames::Settings, InSystemViewModel->GetEditorData().GetStackEditorData());
147   Вызывает StackRoot->Initialize(RequiredEntryData, Options.GetIncludeSystemInformation(), Options.GetIncludeEmitterInformation())
148   Вызывает StackRoot->RefreshChildren()
149   Вызывает StackRoot->OnStructureChanged().AddUObject(this, &UNiagaraStackViewModel::EntryStructureChanged)
150   Вызывает StackRoot->OnExpansionChanged().AddUObject(this, &UNiagaraStackViewModel::EntryExpansionChanged)
151   Вызывает StackRoot->OnExpansionInOverviewChanged().AddUObject(this, &UNiagaraStackViewModel::EntryExpansionInOverviewChanged)
152   Вызывает StackRoot->OnDataObjectModified().AddUObject(this, &UNiagaraStackViewModel::EntryDataObjectModified)
153   Вызывает StackRoot->OnRequestFullRefresh().AddUObject(this, &UNiagaraStackViewModel::EntryRequestFullRefresh)
154   Вызывает StackRoot->OnRequestFullRefreshDeferred().AddUObject(this, &UNiagaraStackViewModel::RequestRefreshDeferred)
155   Записывает в RootEntry значение StackRoot
156   Вызывает RootEntries.Add(RootEntry)
158   Записывает в bExternalRootEntry значение false
160   Вызывает UpdateStackWithValidationResults()
163 Записывает в SystemViewModel значение InSystemViewModel
164 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
166 Вызывает StructureChangedDelegate.Broadcast(ENiagaraStructureChangedFlags::StructureChanged)
```

<a id="sym-392446"></a>

## UNiagaraStackViewModel::InitializeWithRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 169 · function

```
void UNiagaraStackViewModel::InitializeWithRootEntry(UNiagaraStackEntry * InRootEntry)
```

AST · строки 169–192

```
171 Вызывает Reset()
172 Записывает в bUsesTopLevelViewModels значение true
174 Записывает в RootEntry значение InRootEntry
175 Вызывает RootEntry->OnStructureChanged().AddUObject(this, &UNiagaraStackViewModel::EntryStructureChanged)
176 Вызывает RootEntry->OnExpansionChanged().AddUObject(this, &UNiagaraStackViewModel::EntryExpansionChanged)
177 Вызывает RootEntry->OnExpansionInOverviewChanged().AddUObject(this, &UNiagaraStackViewModel::EntryExpansionInOverviewChanged)
178 Вызывает RootEntry->OnRequestFullRefresh().AddUObject(this, &UNiagaraStackViewModel::EntryRequestFullRefresh)
179 Вызывает RootEntry->OnRequestFullRefreshDeferred().AddUObject(this, &UNiagaraStackViewModel::RequestRefreshDeferred)
180 Вызывает RootEntries.Add(RootEntry)
182 Записывает в bExternalRootEntry значение true
184 Вызывает StructureChangedDelegate.Broadcast(ENiagaraStructureChangedFlags::StructureChanged)
186 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelPinned = EmitterHandleViewModel.Pin();
187 Если (EmitterHandleViewModelPinned.IsValid())
189   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = EmitterHandleViewModelPinned->GetEmitterViewModel();
190   Вызывает EmitterViewModel->GetEditorData().OnSummaryViewStateChanged().RemoveAll(this)
```

<a id="sym-392447"></a>

## UNiagaraStackViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 194 · function

```
void UNiagaraStackViewModel::Reset()
```

AST · строки 194–247

```
196 Если (RootEntry != nullptr)
198   Вызывает RootEntry->OnExpansionChanged().RemoveAll(this)
199   Вызывает RootEntry->OnExpansionInOverviewChanged().RemoveAll(this)
200   Вызывает RootEntry->OnStructureChanged().RemoveAll(this)
201   Вызывает RootEntry->OnDataObjectModified().RemoveAll(this)
202   Вызывает RootEntry->OnRequestFullRefresh().RemoveAll(this)
203   Вызывает RootEntry->OnRequestFullRefreshDeferred().RemoveAll(this)
204   Если (bExternalRootEntry == false)
206     Вызывает RootEntry->Finalize()
208   Записывает в RootEntry значение nullptr
210 Вызывает RootEntries.Empty()
212 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelPinned = EmitterHandleViewModel.Pin();
213 Если (EmitterHandleViewModelPinned.IsValid())
215   Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = EmitterHandleViewModelPinned->GetEmitterViewModel();
216   Если (EmitterViewModel.IsValid())
218     Вызывает EmitterViewModel->OnParentRemoved().RemoveAll(this)
219     Если (EmitterViewModel->GetEmitter().GetEmitterData())
221       Вызывает EmitterViewModel->GetEditorData().OnSummaryViewStateChanged().RemoveAll(this)
226   Если (SystemViewModel.IsValid())
228     Объявляет — UNiagaraSystem& NiagaraSystem = SystemViewModel.Pin()->GetSystem();
229     Перебор — for (FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem.GetEmitterHandles())
231       Вызывает EmitterHandle.OnEmitterModeChanged().RemoveAll(this)
236 Вызывает EmitterHandleViewModel.Reset()
237 Вызывает SystemViewModel.Reset()
239 Вызывает TopLevelViewModels.Empty()
241 Записывает в CurrentIssueCycleIndex значение -1
242 Вызывает FocusedSearchResultCache.Reset()
243 Записывает в bRestartSearch значение false
244 Записывает в bRefreshPending значение false
245 Записывает в bValidatorUpdatePending значение false
246 Записывает в bUsesTopLevelViewModels значение false
```

<a id="sym-392448"></a>

## UNiagaraStackViewModel::HasIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 249 · function

```
bool UNiagaraStackViewModel::HasIssues() const
```

AST · строки 249–252

```
251 Возвращает bHasIssues
```

<a id="sym-392449"></a>

## UNiagaraStackViewModel::InvalidateCachedParameterUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 254 · function

```
void UNiagaraStackViewModel::InvalidateCachedParameterUsage()
```

AST · строки 254–259

```
256 Если (RootEntry)
257   Вызывает RootEntry->InvalidateCollectedUsage()
```

<a id="sym-392450"></a>

## UNiagaraStackViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 261 · function

```
void UNiagaraStackViewModel::Finalize()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает Reset()
```

<a id="sym-392451"></a>

## UNiagaraStackViewModel::BeginDestroy

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 266 · function

```
void UNiagaraStackViewModel::BeginDestroy()
```

AST · строки 266–270

```
268 Вызывает checkf(HasAnyFlags(RF_ClassDefaultObject) || (SystemViewModel.IsValid() == false && EmitterHandleViewModel.IsValid() == false), TEXT("Stack view model not finalized."))
269 Вызывает Super::BeginDestroy()
```

<a id="sym-392452"></a>

## UNiagaraStackViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 272 · function

```
void UNiagaraStackViewModel::Tick()
```

AST · строки 272–293

```
274 Если (RootEntry)
276   Если (bRefreshPending)
278     Вызывает RootEntry->RefreshChildren()
279     Записывает в bRefreshPending значение false
280     Объявляет — FNiagaraStackSearchConfig SearchConfig;
281     Записывает в SearchConfig.bScrollToResult значение false
282     Вызывает RestartSearch(SearchConfig)
283     Записывает в bValidatorUpdatePending значение true
286   Если (bValidatorUpdatePending)
288     Вызывает UpdateStackWithValidationResults()
291   Вызывает SearchTick()
```

<a id="sym-392453"></a>

## UNiagaraStackViewModel::ResetSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 295 · function

```
void UNiagaraStackViewModel::ResetSearchText()
```

AST · строки 295–301

```
297 Вызывает FocusedSearchResultCache.Reset()
298 Записывает в CurrentSearchText значение FText::GetEmpty()
300 Записывает в bRestartSearch значение true
```

<a id="sym-392454"></a>

## UNiagaraStackViewModel::SetSearchTextExternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 303 · function

```
void UNiagaraStackViewModel::SetSearchTextExternal(const FText & NewSearchText)
```

AST · строки 303–310

```
305 Если (!CurrentSearchText.EqualTo(NewSearchText))
308   Вызывает OnChangeSearchTextExternalDelegate.ExecuteIfBound(NewSearchText)
```

<a id="sym-392455"></a>

## UNiagaraStackViewModel::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 312 · function

```
void UNiagaraStackViewModel::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 312–326

```
314 Если (RootEntry && !CurrentSearchText.EqualTo(SearchText))
316   Записывает в CurrentSearchText значение SearchText
319   Записывает в bRestartSearch значение true
322 Если (SearchText.IsEmpty())
324   Вызывает FocusedSearchResultCache.Reset()
```

<a id="sym-392456"></a>

## UNiagaraStackViewModel::IsSearching

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 328 · function

```
bool UNiagaraStackViewModel::IsSearching()
```

AST · строки 328–331

```
330 Возвращает ItemsToSearch.Num() > 0
```

<a id="sym-392457"></a>

## UNiagaraStackViewModel::GetCurrentSearchResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 333 · function

```
const TArray<UNiagaraStackViewModel::FSearchResult> & UNiagaraStackViewModel::GetCurrentSearchResults()
```

Границы Ctags · строки 333–336

```
335 Возвращает CurrentSearchResults
```

<a id="sym-392458"></a>

## UNiagaraStackViewModel::GetCurrentFocusedEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 338 · function

```
UNiagaraStackEntry * UNiagaraStackViewModel::GetCurrentFocusedEntry() const
```

AST · строки 338–346

```
340 Если (FocusedSearchResultCache.IsSet() && FocusedSearchResultCache->GetEntry() != nullptr && !FocusedSearchResultCache->GetEntry()->IsFinalized())
342   Возвращает FocusedSearchResultCache->GetEntry()
345 Возвращает nullptr
```

<a id="sym-392459"></a>

## UNiagaraStackViewModel::GetCurrentFocusedEntryIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 348 · function

```
int32 UNiagaraStackViewModel::GetCurrentFocusedEntryIndex() const
```

AST · строки 348–363

```
350 Если (FocusedSearchResultCache.IsSet() && FocusedSearchResultCache->GetEntry() != nullptr && !FocusedSearchResultCache->GetEntry()->IsFinalized())
352   Цикл — for(int32 SearchResultIndex = 0; SearchResultIndex < CurrentSearchResults.Num(); SearchResultIndex++)
354     Объявляет — const FSearchResult& SearchResult = CurrentSearchResults[SearchResultIndex];
355     Если (SearchResult.GetEntry() == FocusedSearchResultCache->GetEntry())
357       Возвращает SearchResultIndex
362 Возвращает INDEX_NONE
```

<a id="sym-392460"></a>

## UNiagaraStackViewModel::AddSearchScrollOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 365 · function

```
void UNiagaraStackViewModel::AddSearchScrollOffset(int NumberOfSteps)
```

AST · строки 365–387

```
367 Объявляет — int32 CurrentFocusedEntryIndex = GetCurrentFocusedEntryIndex();
368 Объявляет — int32 NewFocusedEntryIndex = CurrentFocusedEntryIndex + NumberOfSteps;
370 Если (NewFocusedEntryIndex >= CurrentSearchResults.Num())
372   Записывает в NewFocusedEntryIndex значение 0
374 Если (NewFocusedEntryIndex < 0)
376   Записывает в NewFocusedEntryIndex значение CurrentSearchResults.Num() - 1
379 Если (CurrentSearchResults.IsValidIndex(NewFocusedEntryIndex))
381   Записывает в FocusedSearchResultCache значение CurrentSearchResults[NewFocusedEntryIndex]
383 Иначе
385   Вызывает FocusedSearchResultCache.Reset()
```

<a id="sym-392461"></a>

## UNiagaraStackViewModel::CollapseToHeaders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 389 · function

```
void UNiagaraStackViewModel::CollapseToHeaders()
```

AST · строки 389–392

```
391 Вызывает CollapseToHeadersRecursive(GetRootEntryAsArray())
```

<a id="sym-392462"></a>

## UNiagaraStackViewModel::UndismissAllIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 394 · function

```
void UNiagaraStackViewModel::UndismissAllIssues()
```

AST · строки 394–423

```
396 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("UnDismissIssues", "Undismiss issues"));
398 Объявляет — TArray<UNiagaraStackEditorData*> StackEditorDatas;
399 Объявляет — TArray<FNiagaraMessageSourceAndStore> MessageStores;
400 Перебор — for (TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
402   Если (TopLevelViewModel->IsValid())
404     Вызывает StackEditorDatas.AddUnique(TopLevelViewModel->GetStackEditorData())
405     Вызывает TopLevelViewModel->GetMessageStores(MessageStores)
409 Перебор — for (UNiagaraStackEditorData* StackEditorData : StackEditorDatas)
411   Вызывает StackEditorData->Modify()
412   Вызывает StackEditorData->UndismissAllIssues()
415 Перебор — for (const FNiagaraMessageSourceAndStore& MessageStore : MessageStores)
417   Вызывает MessageStore.GetSource()->Modify()
418   Вызывает MessageStore.GetStore()->ClearDismissedMessages()
421 Вызывает RootEntry->GetSystemViewModel()->RefreshAssetMessagesDeferred()
422 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392463"></a>

## UNiagaraStackViewModel::HasDismissedStackIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 425 · function

```
bool UNiagaraStackViewModel::HasDismissedStackIssues()
```

AST · строки 425–450

```
427 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
429   Если (TopLevelViewModel->IsValid())
431     Если (TopLevelViewModel->GetStackEditorData()->GetDismissedStackIssueIds().Num() > 0)
433       Возвращает true
435     Иначе
437       Объявляет — TArray<FNiagaraMessageSourceAndStore> MessageStores;
438       Вызывает TopLevelViewModel->GetMessageStores(MessageStores)
439       Перебор — for (const FNiagaraMessageSourceAndStore& MessageStore : MessageStores)
441         Если (MessageStore.GetStore()->HasDismissedMessages())
443           Возвращает true
449 Возвращает false
```

<a id="sym-392464"></a>

## UNiagaraStackViewModel::GetTopLevelViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 452 · function

```
const TArray<TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel>> & UNiagaraStackViewModel::GetTopLevelViewModels() const
```

Границы Ctags · строки 452–455

```
454 Возвращает TopLevelViewModels
```

<a id="sym-392465"></a>

## UNiagaraStackViewModel::GetTopLevelViewModelForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 457 · function

```
TSharedPtr<UNiagaraStackViewModel::FTopLevelViewModel> UNiagaraStackViewModel::GetTopLevelViewModelForEntry(UNiagaraStackEntry & InEntry) const
```

AST · строки 457–484

```
459 Если (InEntry.GetEmitterViewModel().IsValid())
461   Объявляет — const TSharedRef<FTopLevelViewModel>* MatchingTopLevelViewModel = TopLevelViewModels.FindByPredicate([&InEntry](const TSharedRef<FTopLevelViewModel>& TopLevelViewModel) { return TopLevelViewModel->EmitterHandleViewModel.IsValid() && TopLevelViewModel->EmitterHandleViewModel->GetEmitterViewModel() == InEntry.GetEmitterViewModel(); });
466   Если (MatchingTopLevelViewModel != nullptr)
468     Возвращает *MatchingTopLevelViewModel
471 Иначе
473   Объявляет — const TSharedRef<FTopLevelViewModel>* MatchingTopLevelViewModel = TopLevelViewModels.FindByPredicate([&InEntry](const TSharedRef<FTopLevelViewModel>& TopLevelViewModel) { return TopLevelViewModel->SystemViewModel == InEntry.GetSystemViewModel(); });
478   Если (MatchingTopLevelViewModel != nullptr)
480     Возвращает *MatchingTopLevelViewModel
483 Возвращает TSharedPtr<FTopLevelViewModel>()
```

<a id="sym-392466"></a>

## UNiagaraStackViewModel::GetTopLevelViewModelForEntry::__anon530617910202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 462 · function

```
UNiagaraStackViewModel::GetTopLevelViewModelForEntry::__anon530617910202(const TSharedRef<FTopLevelViewModel>& TopLevelViewModel)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [&InEntry]
463 Возвращает TopLevelViewModel->EmitterHandleViewModel.IsValid() && TopLevelViewModel->EmitterHandleViewModel->GetEmitterViewModel() == InEntry.GetEmitterViewModel()
```

<a id="sym-392467"></a>

## UNiagaraStackViewModel::GetTopLevelViewModelForEntry::__anon530617910302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 474 · function

```
UNiagaraStackViewModel::GetTopLevelViewModelForEntry::__anon530617910302(const TSharedRef<FTopLevelViewModel>& TopLevelViewModel)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [&InEntry]
475 Возвращает TopLevelViewModel->SystemViewModel == InEntry.GetSystemViewModel()
```

<a id="sym-392468"></a>

## UNiagaraStackViewModel::ShouldHideDisabledModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 486 · function

```
bool UNiagaraStackViewModel::ShouldHideDisabledModules() const
```

AST · строки 486–494

```
488 Если (SystemViewModel.IsValid())
490   Объявляет — UNiagaraSystemEditorData& EditorData = SystemViewModel.Pin()->GetEditorData();
491   Возвращает EditorData.GetStackEditorData().bHideDisabledModules
493 Возвращает false
```

<a id="sym-392469"></a>

## UNiagaraStackViewModel::CollapseToHeadersRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 496 · function

```
void UNiagaraStackViewModel::CollapseToHeadersRecursive(TArray<UNiagaraStackEntry * > Entries)
```

AST · строки 496–516

```
498 Перебор — for (UNiagaraStackEntry* Entry : Entries)
500   Если (Entry->GetCanExpand())
502     Если (Entry->IsA<UNiagaraStackItemGroup>())
504       Вызывает Entry->SetIsExpanded(true)
506     Иначе
506       Если (Entry->IsA<UNiagaraStackItem>())
508         Вызывает Entry->SetIsExpanded(false)
512   Объявляет — TArray<UNiagaraStackEntry*> Children;
513   Вызывает Entry->GetUnfilteredChildren(Children)
514   Вызывает CollapseToHeadersRecursive(Children)
```

<a id="sym-392470"></a>

## UNiagaraStackViewModel::GetPathForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 518 · function

```
void UNiagaraStackViewModel::GetPathForEntry(UNiagaraStackEntry * Entry,TArray<UNiagaraStackEntry * > & EntryPath) const
```

AST · строки 518–521

```
520 Вызывает GeneratePathForEntry(RootEntry, Entry, TArray<UNiagaraStackEntry*>(), EntryPath)
```

<a id="sym-392471"></a>

## UNiagaraStackViewModel::EmitterParentRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 523 · function

```
void UNiagaraStackViewModel::EmitterParentRemoved()
```

Передаёт управление RootEntry->RefreshChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392472"></a>

## UNiagaraStackViewModel::SearchTick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 528 · function

```
void UNiagaraStackViewModel::SearchTick()
```

AST · строки 528–612

```
531 Если (bRestartSearch)
534   Перебор — for (auto SearchResult : GetCurrentSearchResults())
536     Вызывает SearchResult.GetEntry()->SetIsSearchResult(false)
538   Вызывает CurrentSearchResults.Empty()
540   Если (CurrentSearchText.IsEmpty() == false)
542     Вызывает GenerateTraversalEntries(RootEntry, TArray<UNiagaraStackEntry*>(), ItemsToSearch)
545   Иначе
547     Вызывает SearchCompletedDelegate.Broadcast(CurrentSearchConfig.Get(FNiagaraStackSearchConfig()))
549   Записывает в bRestartSearch значение false
552 Если (IsSearching())
554   Объявляет — double SearchStartTime = FPlatformTime::Seconds();
555   Объявляет — double CurrentSearchLoopTime = SearchStartTime;
557   Цикл с условием — while (ItemsToSearch.Num() > 0 && CurrentSearchLoopTime - SearchStartTime < MaxSearchTime)
559     Объявляет — UNiagaraStackEntry* EntryToProcess = ItemsToSearch[0].GetEntry();
560     Вызывает ensure(EntryToProcess != nullptr)
561     Если (EntryToProcess != nullptr)
563       Объявляет — TArray<UNiagaraStackEntry::FStackSearchItem> SearchItems;
564       Вызывает EntryToProcess->GetSearchItems(SearchItems)
566       Перебор — for (UNiagaraStackEntry::FStackSearchItem SearchItem : SearchItems)
568         Если (!EntryToProcess->GetStackEditorDataKey().IsEmpty())
570           Вызывает EntryToProcess->GetStackEditorData().SetStackEntryWasExpandedPreSearch(EntryToProcess->GetStackEditorDataKey(), EntryToProcess->GetIsExpanded())
573         Если (ItemMatchesSearchCriteria(SearchItem))
575           Вызывает EntryToProcess->SetIsSearchResult(true)
576           Вызывает CurrentSearchResults.Add({ ItemsToSearch[0].EntryPath, SearchItem })
577           Выходит из ближайшего цикла или switch — break;
581     Вызывает ItemsToSearch.RemoveAt(0)
582     Записывает в CurrentSearchLoopTime значение FPlatformTime::Seconds()
584   Если (ItemsToSearch.Num() == 0)
587     Вызывает RootEntry->RefreshFilteredChildren()
590     Объявляет — int32 CurrentSearchIndex = GetCurrentFocusedEntryIndex();
591     Если (CurrentSearchIndex != INDEX_NONE)
593       Записывает в FocusedSearchResultCache значение CurrentSearchResults[CurrentSearchIndex]
595     Иначе
598       Если (CurrentSearchResults.Num() > 0)
600         Записывает в FocusedSearchResultCache значение CurrentSearchResults[0]
602       Иначе
604         Вызывает FocusedSearchResultCache.Reset()
608     Вызывает SearchCompletedDelegate.Broadcast(CurrentSearchConfig.Get(FNiagaraStackSearchConfig()))
609     Вызывает CurrentSearchConfig.Reset()
```

<a id="sym-392473"></a>

## UNiagaraStackViewModel::GenerateTraversalEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 614 · function

```
void UNiagaraStackViewModel::GenerateTraversalEntries(UNiagaraStackEntry * Root,TArray<UNiagaraStackEntry * > ParentChain,TArray<FSearchWorkItem> & TraversedArray)
```

AST · строки 614–625

```
617 Объявляет — TArray<UNiagaraStackEntry*> Children;
618 Вызывает Root->GetUnfilteredChildren(Children)
619 Вызывает ParentChain.Add(Root)
620 Вызывает TraversedArray.Add(FSearchWorkItem{ParentChain})
621 Перебор — for (auto Child : Children)
623   Вызывает GenerateTraversalEntries(Child, ParentChain, TraversedArray)
```

<a id="sym-392474"></a>

## UNiagaraStackViewModel::ItemMatchesSearchCriteria

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 627 · function

```
bool UNiagaraStackViewModel::ItemMatchesSearchCriteria(UNiagaraStackEntry::FStackSearchItem SearchItem)
```

AST · строки 627–631

```
630 Возвращает SearchItem.Value.ToString().Contains(CurrentSearchText.ToString())
```

<a id="sym-392475"></a>

## UNiagaraStackViewModel::GeneratePathForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 633 · function

```
void UNiagaraStackViewModel::GeneratePathForEntry(UNiagaraStackEntry * Root,UNiagaraStackEntry * Entry,TArray<UNiagaraStackEntry * > CurrentPath,TArray<UNiagaraStackEntry * > & EntryPath) const
```

AST · строки 633–651

```
635 Если (EntryPath.Num() > 0)
637   Завершает вызов без значения
639 Объявляет — TArray<UNiagaraStackEntry*> Children;
640 Вызывает Root->GetUnfilteredChildren(Children)
641 Вызывает CurrentPath.Add(Root)
642 Перебор — for (auto Child : Children)
644   Если (Child == Entry)
646     Вызывает EntryPath.Append(CurrentPath)
647     Завершает вызов без значения
649   Вызывает GeneratePathForEntry(Child, Entry, CurrentPath, EntryPath)
```

<a id="sym-392476"></a>

## UNiagaraStackViewModel::RestartSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 653 · function

```
void UNiagaraStackViewModel::RestartSearch(const FNiagaraStackSearchConfig & InConfig)
```

AST · строки 653–661

```
655 Если (bRestartSearch == false)
657   Записывает в CurrentSearchConfig значение InConfig
659   Записывает в bRestartSearch значение true
```

<a id="sym-392477"></a>

## UNiagaraStackViewModel::GetRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 663 · function

```
UNiagaraStackEntry * UNiagaraStackViewModel::GetRootEntry()
```

AST · строки 663–666

```
665 Возвращает RootEntry
```

<a id="sym-392478"></a>

## UNiagaraStackViewModel::GetRootEntryAsArray

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 668 · function

```
TArray<UNiagaraStackEntry * > & UNiagaraStackViewModel::GetRootEntryAsArray()
```

Границы Ctags · строки 668–671

```
670 Возвращает RootEntries
```

<a id="sym-392479"></a>

## UNiagaraStackViewModel::OnChangeSearchTextExternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 673 · function

```
UNiagaraStackViewModel::FOnChangeSearchTextExternal & UNiagaraStackViewModel::OnChangeSearchTextExternal()
```

Границы Ctags · строки 673–676

```
675 Возвращает OnChangeSearchTextExternalDelegate
```

<a id="sym-392480"></a>

## UNiagaraStackViewModel::OnExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 678 · function

```
UNiagaraStackViewModel::FOnExpansionChanged & UNiagaraStackViewModel::OnExpansionChanged()
```

Границы Ctags · строки 678–681

```
680 Возвращает ExpansionChangedDelegate
```

<a id="sym-392481"></a>

## UNiagaraStackViewModel::OnExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 683 · function

```
UNiagaraStackViewModel::FOnExpansionChanged & UNiagaraStackViewModel::OnExpansionInOverviewChanged()
```

Границы Ctags · строки 683–686

```
685 Возвращает ExpansionInOverviewChangedDelegate
```

<a id="sym-392482"></a>

## UNiagaraStackViewModel::OnStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 688 · function

```
UNiagaraStackViewModel::FOnStructureChanged & UNiagaraStackViewModel::OnStructureChanged()
```

Границы Ctags · строки 688–691

```
690 Возвращает StructureChangedDelegate
```

<a id="sym-392483"></a>

## UNiagaraStackViewModel::OnSearchCompleted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 693 · function

```
UNiagaraStackViewModel::FOnSearchCompleted & UNiagaraStackViewModel::OnSearchCompleted()
```

Границы Ctags · строки 693–696

```
695 Возвращает SearchCompletedDelegate
```

<a id="sym-392484"></a>

## UNiagaraStackViewModel::OnDataObjectChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 698 · function

```
UNiagaraStackViewModel::FOnDataObjectChanged & UNiagaraStackViewModel::OnDataObjectChanged()
```

Границы Ctags · строки 698–701

```
700 Возвращает DataObjectChangedDelegate
```

<a id="sym-392485"></a>

## UNiagaraStackViewModel::OnStackEntrySelectionRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 703 · function

```
UNiagaraStackViewModel::FOnStackEntrySelectionRequested & UNiagaraStackViewModel::OnStackEntrySelectionRequested()
```

Границы Ctags · строки 703–706

```
705 Возвращает OnStackEntrySelectionRequestedDelegate
```

<a id="sym-392486"></a>

## UNiagaraStackViewModel::GetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 708 · function

```
bool UNiagaraStackViewModel::GetShowOnlyModified() const
```

AST · строки 708–718

```
710 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
712   Если (TopLevelViewModel->IsValid() && TopLevelViewModel->GetStackEditorData()->GetShowOnlyModified())
714     Возвращает true
717 Возвращает false
```

<a id="sym-392487"></a>

## UNiagaraStackViewModel::SetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 720 · function

```
void UNiagaraStackViewModel::SetShowOnlyModified(bool bInShowOnlyModified)
```

AST · строки 720–734

```
722 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
724   Если (TopLevelViewModel->IsValid())
726     Вызывает TopLevelViewModel->GetStackEditorData()->SetShowOnlyModified(bInShowOnlyModified)
730 Объявляет — FNiagaraStackSearchConfig SearchConfig;
731 Записывает в SearchConfig.bScrollToResult значение false
732 Вызывает RestartSearch(SearchConfig)
733 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392488"></a>

## UNiagaraStackViewModel::GetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 736 · function

```
bool UNiagaraStackViewModel::GetShowAllAdvanced() const
```

AST · строки 736–746

```
738 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
740   Если (TopLevelViewModel->IsValid() && TopLevelViewModel->GetStackEditorData()->GetShowAllAdvanced())
742     Возвращает true
745 Возвращает false
```

<a id="sym-392489"></a>

## UNiagaraStackViewModel::SetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 748 · function

```
void UNiagaraStackViewModel::SetShowAllAdvanced(bool bInShowAllAdvanced)
```

AST · строки 748–762

```
750 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
752   Если (TopLevelViewModel->IsValid())
754     Вызывает TopLevelViewModel->GetStackEditorData()->SetShowAllAdvanced(bInShowAllAdvanced)
758 Объявляет — FNiagaraStackSearchConfig SearchConfig;
759 Записывает в SearchConfig.bScrollToResult значение false
760 Вызывает RestartSearch(SearchConfig)
761 Вызывает RootEntry->RefreshFilteredChildren()
```

<a id="sym-392490"></a>

## UNiagaraStackViewModel::GetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 764 · function

```
bool UNiagaraStackViewModel::GetShowOutputs() const
```

AST · строки 764–774

```
766 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
768   Если (TopLevelViewModel->IsValid() && TopLevelViewModel->GetStackEditorData()->GetShowOutputs())
770     Возвращает true
773 Возвращает false
```

<a id="sym-392491"></a>

## UNiagaraStackViewModel::SetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 776 · function

```
void UNiagaraStackViewModel::SetShowOutputs(bool bInShowOutputs)
```

AST · строки 776–791

```
778 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
780   Если (TopLevelViewModel->IsValid())
782     Вызывает TopLevelViewModel->GetStackEditorData()->SetShowOutputs(bInShowOutputs)
787 Объявляет — FNiagaraStackSearchConfig SearchConfig;
788 Записывает в SearchConfig.bScrollToResult значение false
789 Вызывает RestartSearch(SearchConfig)
790 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392492"></a>

## UNiagaraStackViewModel::GetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 793 · function

```
bool UNiagaraStackViewModel::GetShowLinkedInputs() const
```

AST · строки 793–803

```
795 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
797   Если (TopLevelViewModel->IsValid() && TopLevelViewModel->GetStackEditorData()->GetShowLinkedInputs())
799     Возвращает true
802 Возвращает false
```

<a id="sym-392493"></a>

## UNiagaraStackViewModel::SetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 805 · function

```
void UNiagaraStackViewModel::SetShowLinkedInputs(bool bInShowLinkedInputs)
```

AST · строки 805–820

```
807 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
809   Если (TopLevelViewModel->IsValid())
811     Вызывает TopLevelViewModel->GetStackEditorData()->SetShowLinkedInputs(bInShowLinkedInputs)
816 Объявляет — FNiagaraStackSearchConfig SearchConfig;
817 Записывает в SearchConfig.bScrollToResult значение false
818 Вызывает RestartSearch(SearchConfig)
819 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392494"></a>

## UNiagaraStackViewModel::GetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 822 · function

```
bool UNiagaraStackViewModel::GetShowOnlyIssues() const
```

AST · строки 822–832

```
824 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
826   Если (TopLevelViewModel->IsValid() && TopLevelViewModel->GetStackEditorData()->GetShowOnlyIssues())
828     Возвращает true
831 Возвращает false
```

<a id="sym-392495"></a>

## UNiagaraStackViewModel::SetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 834 · function

```
void UNiagaraStackViewModel::SetShowOnlyIssues(bool bInShowOnlyIssues)
```

AST · строки 834–848

```
836 Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
838   Если (TopLevelViewModel->IsValid())
840     Вызывает TopLevelViewModel->GetStackEditorData()->SetShowOnlyIssues(bInShowOnlyIssues)
844 Объявляет — FNiagaraStackSearchConfig SearchConfig;
845 Записывает в SearchConfig.bScrollToResult значение false
846 Вызывает RestartSearch(SearchConfig)
847 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392496"></a>

## UNiagaraStackViewModel::GetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 850 · function

```
double UNiagaraStackViewModel::GetLastScrollPosition() const
```

AST · строки 850–858

```
853 Если (EmitterHandleViewModel.IsValid())
855   Возвращает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEditorData().GetStackEditorData().GetLastScrollPosition()
857 Возвращает 0
```

<a id="sym-392497"></a>

## UNiagaraStackViewModel::SetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 860 · function

```
void UNiagaraStackViewModel::SetLastScrollPosition(double InLastScrollPosition)
```

AST · строки 860–867

```
863 Если (EmitterHandleViewModel.IsValid())
865   Вызывает EmitterHandleViewModel.Pin()->GetEmitterViewModel()->GetEditorData().GetStackEditorData().SetLastScrollPosition(InLastScrollPosition)
```

<a id="sym-392498"></a>

## UNiagaraStackViewModel::SelectStackEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 869 · function

```
void UNiagaraStackViewModel::SelectStackEntry(UNiagaraStackEntry * StackEntryToSelect,FNiagaraStackEntrySelectionConfig Config) const
```

Передаёт управление OnStackEntrySelectionRequestedDelegate.ExecuteIfBound с аргументами StackEntryToSelect, Config. Сам вызов записан как отдельная инструкция.

AST · строки 869–872

```
871 Вызывает OnStackEntrySelectionRequestedDelegate.ExecuteIfBound(StackEntryToSelect, Config)
```

<a id="sym-392499"></a>

## UNiagaraStackViewModel::EntryExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 874 · function

```
void UNiagaraStackViewModel::EntryExpansionChanged()
```

Передаёт управление ExpansionChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 874–877

```
876 Вызывает ExpansionChangedDelegate.Broadcast()
```

<a id="sym-392500"></a>

## UNiagaraStackViewModel::EntryExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 879 · function

```
void UNiagaraStackViewModel::EntryExpansionInOverviewChanged()
```

Передаёт управление ExpansionInOverviewChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 879–882

```
881 Вызывает ExpansionInOverviewChangedDelegate.Broadcast()
```

<a id="sym-392501"></a>

## UNiagaraStackViewModel::EntryStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 884 · function

```
void UNiagaraStackViewModel::EntryStructureChanged(ENiagaraStructureChangedFlags Flags)
```

AST · строки 884–900

```
886 Если (bUsesTopLevelViewModels)
888   Вызывает RefreshTopLevelViewModels()
890 Вызывает RefreshHasIssues()
891 Вызывает StructureChangedDelegate.Broadcast(Flags)
894 Если ((Flags & StructureChanged) != 0)
896   Объявляет — FNiagaraStackSearchConfig SearchConfig;
897   Записывает в SearchConfig.bScrollToResult значение false
898   Вызывает RestartSearch(SearchConfig)
```

<a id="sym-392502"></a>

## UNiagaraStackViewModel::EntryDataObjectModified

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 902 · function

```
void UNiagaraStackViewModel::EntryDataObjectModified(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange ChangeType)
```

AST · строки 902–910

```
904 Если (SystemViewModel.IsValid())
906   Вызывает SystemViewModel.Pin()->NotifyDataObjectChanged(ChangedObjects, ChangeType)
909 Вызывает DataObjectChangedDelegate.Broadcast(ChangedObjects, ChangeType)
```

<a id="sym-392503"></a>

## UNiagaraStackViewModel::EntryRequestFullRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 912 · function

```
void UNiagaraStackViewModel::EntryRequestFullRefresh()
```

AST · строки 912–916

```
914 Вызывает checkf(RootEntry != nullptr, TEXT("Can not process full refresh when the root entry doesn't exist"))
915 Вызывает RootEntry->RefreshChildren()
```

<a id="sym-392504"></a>

## UNiagaraStackViewModel::RequestRefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 918 · function

```
void UNiagaraStackViewModel::RequestRefreshDeferred()
```

Выполняет присваивание bRefreshPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 918–921

```
920 Записывает в bRefreshPending значение true
```

<a id="sym-392505"></a>

## UNiagaraStackViewModel::RefreshTopLevelViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 923 · function

```
void UNiagaraStackViewModel::RefreshTopLevelViewModels()
```

AST · строки 923–983

```
925 Объявляет — TArray<TSharedRef<FTopLevelViewModel>> CurrentTopLevelViewModels = TopLevelViewModels;
926 Вызывает TopLevelViewModels.Empty()
928 Объявляет — TArray<UNiagaraStackEntry*> RootChildren;
929 Вызывает RootEntry->GetUnfilteredChildren(RootChildren)
930 Перебор — for (UNiagaraStackEntry* RootChild : RootChildren)
932   Если (RootChild->IsFinalized())
937     Переходит к следующей итерации — continue;
939   Объявляет — TSharedPtr<FTopLevelViewModel> TopLevelViewModel;
940   Если (RootChild->GetEmitterViewModel().IsValid())
942     Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> RootChildEmitterHandleViewModel = RootChild->GetSystemViewModel()->GetEmitterHandleViewModelForEmitter(RootChild->GetEmitterViewModel()->GetEmitter());
944     Если (RootChildEmitterHandleViewModel == nullptr)
946       Завершает вызов без значения
948     Объявляет — TSharedRef<FTopLevelViewModel>* CurrentTopLevelViewModelPtr = CurrentTopLevelViewModels.FindByPredicate([&RootChildEmitterHandleViewModel](const TSharedRef<FTopLevelViewModel>& TopLevelViewModel) { return TopLevelViewModel->EmitterHandleViewModel == RootChildEmitterHandleViewModel && TopLevelViewModel->RootEntry == RootChildEmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry(); });
953     Если (CurrentTopLevelViewModelPtr != nullptr)
955       Записывает в TopLevelViewModel значение *CurrentTopLevelViewModelPtr
957     Иначе
959       Записывает в TopLevelViewModel значение MakeShared<FTopLevelViewModel>(RootChildEmitterHandleViewModel)
962   Иначе
964     Объявляет — TSharedRef<FTopLevelViewModel>* CurrentTopLevelViewModelPtr = CurrentTopLevelViewModels.FindByPredicate([RootChild](const TSharedRef<FTopLevelViewModel>& TopLevelViewModel) { return TopLevelViewModel->SystemViewModel == RootChild->GetSystemViewModel() && TopLevelViewModel->RootEntry == RootChild->GetSystemViewModel()->GetSystemStackViewModel()->GetRootEntry(); });
969     Если (CurrentTopLevelViewModelPtr != nullptr)
971       Записывает в TopLevelViewModel значение *CurrentTopLevelViewModelPtr
973     Иначе
975       Записывает в TopLevelViewModel значение MakeShared<FTopLevelViewModel>(RootChild->GetSystemViewModel())
978   Если (TopLevelViewModels.ContainsByPredicate([&TopLevelViewModel](const TSharedRef<FTopLevelViewModel>& ExistingTopLevelViewModel) { return *TopLevelViewModel == *ExistingTopLevelViewModel; }) == false)
980     Вызывает TopLevelViewModels.Add(TopLevelViewModel.ToSharedRef())
```

<a id="sym-392506"></a>

## UNiagaraStackViewModel::RefreshTopLevelViewModels::__anon530617910402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 949 · function

```
UNiagaraStackViewModel::RefreshTopLevelViewModels::__anon530617910402(const TSharedRef<FTopLevelViewModel>& TopLevelViewModel)
```

Лямбда AST · строки 949–952

```
948 Захват лямбды — [&RootChildEmitterHandleViewModel]
950 Возвращает TopLevelViewModel->EmitterHandleViewModel == RootChildEmitterHandleViewModel && TopLevelViewModel->RootEntry == RootChildEmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry()
```

<a id="sym-392507"></a>

## UNiagaraStackViewModel::RefreshTopLevelViewModels::__anon530617910502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 965 · function

```
UNiagaraStackViewModel::RefreshTopLevelViewModels::__anon530617910502(const TSharedRef<FTopLevelViewModel>& TopLevelViewModel)
```

Лямбда AST · строки 965–968

```
964 Захват лямбды — [RootChild]
966 Возвращает TopLevelViewModel->SystemViewModel == RootChild->GetSystemViewModel() && TopLevelViewModel->RootEntry == RootChild->GetSystemViewModel()->GetSystemStackViewModel()->GetRootEntry()
```

<a id="sym-392508"></a>

## UNiagaraStackViewModel::RefreshTopLevelViewModels::__anon530617910602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 978 · function

```
UNiagaraStackViewModel::RefreshTopLevelViewModels::__anon530617910602(const TSharedRef<FTopLevelViewModel>& ExistingTopLevelViewModel)
```

Лямбда AST · строки 978–978

```
978 Захват лямбды — [&TopLevelViewModel]
978 Возвращает *TopLevelViewModel == *ExistingTopLevelViewModel
```

<a id="sym-392509"></a>

## UNiagaraStackViewModel::RefreshHasIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 985 · function

```
void UNiagaraStackViewModel::RefreshHasIssues()
```

AST · строки 985–1014

```
987 Записывает в bHasIssues значение false
988 Если (bUsesTopLevelViewModels)
990   Перебор — for (TSharedRef<FTopLevelViewModel> TopLevelViewModel : TopLevelViewModels)
992     Если (TopLevelViewModel->SystemViewModel.IsValid())
994       Если (TopLevelViewModel->SystemViewModel->GetSystemStackViewModel()->GetRootEntry()->HasIssuesOrAnyChildHasIssues())
996         Записывает в bHasIssues значение true
997         Завершает вызов без значения
1000     Иначе
1000       Если (TopLevelViewModel->EmitterHandleViewModel.IsValid())
1002         Если (TopLevelViewModel->EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry()->HasIssuesOrAnyChildHasIssues())
1004           Записывает в bHasIssues значение true
1005           Завершает вызов без значения
1010 Иначе
1012   Записывает в bHasIssues значение RootEntry->HasIssuesOrAnyChildHasIssues()
```

<a id="sym-392510"></a>

## UNiagaraStackViewModel::GetCurrentFocusedIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 1016 · function

```
UNiagaraStackEntry * UNiagaraStackViewModel::GetCurrentFocusedIssue() const
```

AST · строки 1016–1029

```
1018 Если (CurrentIssueCycleIndex >= 0)
1020   Объявляет — UNiagaraStackEntry* CyclingRootEntry = CyclingIssuesForTopLevel.Pin()->RootEntry.Get();
1021   Если (CyclingRootEntry != nullptr)
1023     Объявляет — const TArray<UNiagaraStackEntry*>& Issues = CyclingRootEntry->GetAllChildrenWithIssues();
1024     Возвращает Issues[CurrentIssueCycleIndex]
1028 Возвращает nullptr
```

<a id="sym-392511"></a>

## UNiagaraStackViewModel::OnCycleThroughIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/Stack/NiagaraStackViewModel.cpp, строка 1031 · function

```
void UNiagaraStackViewModel::OnCycleThroughIssues(TSharedPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelToCycle)
```

AST · строки 1031–1069

```
1033 Если (RootEntries.Num() == 0)
1035   Записывает в CurrentIssueCycleIndex значение -1
1036   Вызывает CyclingIssuesForTopLevel.Reset()
1037   Завершает вызов без значения
1040 Если (CyclingIssuesForTopLevel.IsValid() && CyclingIssuesForTopLevel != TopLevelToCycle)
1042   Записывает в CurrentIssueCycleIndex значение -1
1045 Записывает в CyclingIssuesForTopLevel значение TopLevelToCycle
1047 Объявляет — UNiagaraStackEntry* CyclingRootEntry = nullptr;
1048 Если (CyclingIssuesForTopLevel.IsValid())
1050   Записывает в CyclingRootEntry значение CyclingIssuesForTopLevel.Pin()->RootEntry.Get()
1053 Если (CyclingRootEntry == nullptr)
1055   Записывает в CurrentIssueCycleIndex значение -1
1056   Вызывает CyclingIssuesForTopLevel.Reset()
1057   Завершает вызов без значения
1060 Объявляет — const TArray<UNiagaraStackEntry*>& Issues = CyclingRootEntry->GetAllChildrenWithIssues();
1061 Если (Issues.Num() > 0)
1063   Операция — ++CurrentIssueCycleIndex
1064   Если (CurrentIssueCycleIndex >= Issues.Num())
1066     Записывает в CurrentIssueCycleIndex значение 0
```

<a id="sym-392512"></a>

## UVolumeCacheFactory::UVolumeCacheFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/VolumeCacheFactory.cpp, строка 13 · function

```
UVolumeCacheFactory::UVolumeCacheFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UVolumeCache::StaticClass()
```

<a id="sym-392513"></a>

## UVolumeCacheFactory::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/VolumeCacheFactory.cpp, строка 21 · function

```
FText UVolumeCacheFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VolumeCacheFactoryDescription", "Volume Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("VolumeCacheFactoryDescription", "Volume Texture")
```

<a id="sym-392514"></a>

## UVolumeCacheFactory::ConfigureProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/VolumeCacheFactory.cpp, строка 26 · function

```
bool UVolumeCacheFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-392515"></a>

## UVolumeCacheFactory::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Private/VolumeCacheFactory.cpp, строка 31 · function

```
UObject * UVolumeCacheFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 31–36

```
33 Объявляет — UVolumeCache* NewVolumeCache = NewObject<UVolumeCache>(InParent, Name, Flags);
35 Возвращает NewVolumeCache
```

<a id="sym-392516"></a>

## FFrontendFilter_NiagaraEmitterInheritance::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 14 · function

```
FText FFrontendFilter_NiagaraEmitterInheritance::GetDisplayName() const
```

AST · строки 14–18

```
16 Возвращает FText::FormatOrdered(LOCTEXT("NiagaraEmitterInheritanceFilterDisplayName", "Inheritance: {0}"), bRequiredInheritanceState ? LOCTEXT("NiagaraEmitterInheritanceFilterDisplayName_Yes", "Yes") : LOCTEXT("NiagaraEmitterInheritanceFilterDisplayName_No", "No"))
```

<a id="sym-392517"></a>

## FFrontendFilter_NiagaraEmitterInheritance::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 20 · function

```
FText FFrontendFilter_NiagaraEmitterInheritance::GetToolTipText() const
```

AST · строки 20–28

```
22 Если (bRequiredInheritanceState)
24   Возвращает LOCTEXT("NiagaraEmitterInheritanceFilterTooltip_Yes", "Only display emitters with Inheritance")
27 Возвращает LOCTEXT("NiagaraEmitterInheritanceFilterTooltip_No", "Only display emitters without Inheritance")
```

<a id="sym-392518"></a>

## FFrontendFilter_NiagaraEmitterInheritance::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 30 · function

```
bool FFrontendFilter_NiagaraEmitterInheritance::PassesFilter(const FContentBrowserItem & InItem) const
```

AST · строки 30–48

```
32 Объявляет — FAssetData AssetData;
33 Вызывает InItem.Legacy_TryGetAssetData(AssetData)
36 Если (AssetData.GetClass() != UNiagaraEmitter::StaticClass())
38   Возвращает true
41 Объявляет — bool bUseInheritance = false;
42 Если (FNiagaraEditorUtilities::GetIsInheritableFromAssetRegistryTags(AssetData, bUseInheritance))
44   Возвращает bRequiredInheritanceState == bUseInheritance
47 Возвращает false
```

<a id="sym-392519"></a>

## FFrontendFilter_NiagaraSystemEffectType::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 50 · function

```
FText FFrontendFilter_NiagaraSystemEffectType::GetDisplayName() const
```

AST · строки 50–54

```
52 Возвращает FText::FormatOrdered(LOCTEXT("NiagaraSystemEffectTypeFilterDisplayName", "Effect Type: {0}"), bRequiresEffectType ? LOCTEXT("NiagaraSystemEffectTypeFilterDisplayName_Yes", "Yes") : LOCTEXT("NiagaraSystemEffectTypeFilterDisplayName_No", "No"))
```

<a id="sym-392520"></a>

## FFrontendFilter_NiagaraSystemEffectType::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 56 · function

```
FText FFrontendFilter_NiagaraSystemEffectType::GetToolTipText() const
```

AST · строки 56–64

```
58 Если (bRequiresEffectType)
60   Возвращает LOCTEXT("NiagaraSystemEffectTypeFilterTooltip_Yes", "Only display Niagara Systems with an effect type")
63 Возвращает LOCTEXT("NiagaraSystemEffectTypeFilterTooltip_No", "Only display Niagara Systems without Inheritance")
```

<a id="sym-392521"></a>

## FFrontendFilter_NiagaraSystemEffectType::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 66 · function

```
bool FFrontendFilter_NiagaraSystemEffectType::PassesFilter(const FContentBrowserItem & InItem) const
```

AST · строки 66–99

```
68 Объявляет — FAssetData AssetData;
69 Вызывает InItem.Legacy_TryGetAssetData(AssetData)
72 Если (AssetData.GetClass() != UNiagaraSystem::StaticClass())
74   Возвращает true
77 Если (InItem.GetItemAttribute("EffectType").IsValid())
79   Объявляет — FName EffectType = InItem.GetItemAttribute("EffectType").GetValue<FName>();
80   Если (EffectType == NAME_None && bRequiresEffectType == false)
82     Возвращает true
85   Если (EffectType != NAME_None && bRequiresEffectType == true)
87     Возвращает true
90 Иначе
92   Если (bRequiresEffectType == false)
94     Возвращает true
98 Возвращает false
```

<a id="sym-392522"></a>

## SNiagaraAddEmitterToSystemWindow::CheckValidArguments

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 101 · function

```
bool SNiagaraAddEmitterToSystemWindow::CheckValidArguments(const FArguments & InArgs) const
```

AST · строки 101–109

```
103 Если (!ensureMsgf(!InArgs._AssetBrowserWindowArgs._AssetBrowserArgs._OnAssetsActivated.IsBound(), TEXT("OnAssetsActivated should not be bound.")))
105   Возвращает false
108 Возвращает true
```

<a id="sym-392523"></a>

## SNiagaraAddEmitterToSystemWindow::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 111 · function

```
void SNiagaraAddEmitterToSystemWindow::Construct(const FArguments & InArgs,const UTaggedAssetBrowserConfiguration & Configuration,TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

AST · строки 111–206

```
113 Записывает в WeakSystemViewModel значение SystemViewModel
115 Если (!CheckValidArguments(InArgs))
117   Объявляет — SWindow::FArguments WindowArguments;
118   Вызывает SWindow::Construct(WindowArguments)
119   Завершает вызов без значения
122 Объявляет — FDefaultDetailsTabConfiguration DefaultDetailsTabConfiguration;
123 Записывает в DefaultDetailsTabConfiguration.bUseDefaultDetailsTab значение true
124 Записывает в DefaultDetailsTabConfiguration.EmptySelectionMessage значение LOCTEXT("EmptyEmitterSelectionUserText", "Select an emitter to add it to your system, or add a new minimal emitter")
126 Объявляет — STaggedAssetBrowser::FArguments AssetBrowserArgs;
127 Записывает в AssetBrowserArgs._AvailableClasses значение { UNiagaraEmitter::StaticClass() }
128 Записывает в AssetBrowserArgs._AssetSelectionMode значение ESelectionMode::Single
129 Записывает в AssetBrowserArgs._DefaultDetailsTabConfiguration значение DefaultDetailsTabConfiguration
130 Записывает в AssetBrowserArgs._OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SNiagaraAddEmitterToSystemWindow::OnAssetsActivated)
131 Записывает в AssetBrowserArgs._RecentAndFavoritesList значение FNiagaraEditorModule::Get().GetRecentsManager()->GetRecentEmitterAndSystemsList()
132 Записывает в AssetBrowserArgs._AdditionalReferencingAssets значение { FAssetData(&SystemViewModel->GetSystem()) }
134 Записывает в AssetBrowserArgs._AdditionalBottomWidget значение SNew(SBox) .Padding(16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 1.f) .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &SNiagaraAddEmitterToSystemWindow::AddMinimalEmitter) .ToolTipText(FNiagaraEditorUtilities::Tooltips::GetMinimalEmitterCreationTooltip()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FSlateIconFinder::FindIconForClass(UNiagaraEmitter::StaticClass()).GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(STextBlock).Text(FText::FormatOrdered(LOCTEXT("AddMinimalEmitterButtonLabel", "Add Minimal {0}"), UNiagaraEmitter::StaticClass()->GetDisplayNameText())) ] ] ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 1.f) [ SNew(SButton) .ContentPadding(FMargin(50.f, 4.f, 50.f, 1.f)) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText")) .HAlign(HAlign_Center) .Text(LOCTEXT("AddEmitterPrimaryButtonLabel", "Add")) .OnClicked(this, &SNiagaraAddEmitterToSystemWindow::AddSelectedEmitters) .IsEnabled(this, &SNiagaraAddEmitterToSystemWindow::HasSelectedAssets) .ToolTipText(this, &SNiagaraAddEmitterToSystemWindow::GetAddButtonTooltip) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 1.f) [ SNew(SButton) .ContentPadding(FMargin(50.f, 4.f, 50.f, 1.f)) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText")) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked(this, &SNiagaraAddEmitterToSystemWindow::Cancel) ] ]
194 Объявляет — SWindow::FArguments WindowArgs;
195 Вызывает WindowArgs.Title(LOCTEXT("AddEmitterToSystemWindowTitle", "Add Emitter to your System"))
196 Вызывает WindowArgs.SupportsMaximize(false)
197 Вызывает WindowArgs.SupportsMinimize(false)
198 Вызывает WindowArgs.ClientSize(FVector2D(1400, 750))
199 Вызывает WindowArgs.SizingRule(ESizingRule::UserSized)
201 Объявляет — STaggedAssetBrowserWindow::FArguments TaggedAssetBrowserWindowArgs;
202 Вызывает TaggedAssetBrowserWindowArgs.AssetBrowserArgs(AssetBrowserArgs)
203 Вызывает TaggedAssetBrowserWindowArgs.WindowArgs(WindowArgs)
205 Вызывает STaggedAssetBrowserWindow::Construct(TaggedAssetBrowserWindowArgs, Configuration)
```

<a id="sym-392524"></a>

## SNiagaraAddEmitterToSystemWindow::OnAssetsActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 208 · function

```
void SNiagaraAddEmitterToSystemWindow::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type)
```

AST · строки 208–226

```
210 Если (WeakSystemViewModel.IsValid())
212   Если (AssetData.Num() == 0)
214     Вызывает WeakSystemViewModel.Pin()->AddMinimalEmitter()
216   Иначе
218     Перебор — for(const FAssetData& Asset : AssetData)
220       Вызывает WeakSystemViewModel.Pin()->AddEmitterFromAssetData(Asset)
225 Вызывает RequestDestroyWindow()
```

<a id="sym-392525"></a>

## SNiagaraAddEmitterToSystemWindow::AddMinimalEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 228 · function

```
FReply SNiagaraAddEmitterToSystemWindow::AddMinimalEmitter()
```

AST · строки 228–232

```
230 Вызывает OnAssetsActivated({}, EAssetTypeActivationMethod::Opened)
231 Возвращает FReply::Handled()
```

<a id="sym-392526"></a>

## SNiagaraAddEmitterToSystemWindow::AddSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 234 · function

```
FReply SNiagaraAddEmitterToSystemWindow::AddSelectedEmitters()
```

AST · строки 234–238

```
236 Вызывает OnAssetsActivated(AssetBrowser->GetSelectedAssets(), EAssetTypeActivationMethod::Opened)
237 Возвращает FReply::Handled()
```

<a id="sym-392527"></a>

## SNiagaraAddEmitterToSystemWindow::Cancel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 240 · function

```
FReply SNiagaraAddEmitterToSystemWindow::Cancel()
```

AST · строки 240–244

```
242 Вызывает RequestDestroyWindow()
243 Возвращает FReply::Handled()
```

<a id="sym-392528"></a>

## SNiagaraAddEmitterToSystemWindow::GetAddButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.cpp, строка 246 · function

```
FText SNiagaraAddEmitterToSystemWindow::GetAddButtonTooltip() const
```

AST · строки 246–251

```
248 Возвращает GetSelectedAssets().Num() > 0 ? LOCTEXT("AddEmitterButtonTooltip_ValidSelection", "Add the selected emitter to your System") : LOCTEXT("AddEmitterButtonTooltip_InvalidSelection", "Select an emitter to add to your System")
```

<a id="sym-392529"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::FSelectAssetPageBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 41 · function

```
UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::FSelectAssetPageBase()
```

AST · строки 41–44

```
43 Записывает в Name значение LOCTEXT("AssetPageName", "Select asset")
```

<a id="sym-392530"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::~FSelectAssetPageBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 45 · prototype

```
UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::~FSelectAssetPageBase()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392531"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::CanGoToNextPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 47 · function

```
bool UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::CanGoToNextPage() const
```

AST · строки 47–47

```
47 Возвращает GetAsset() != nullptr
```

<a id="sym-392532"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::CanCompleteWizard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 48 · function

```
bool UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::CanCompleteWizard() const
```

Возвращает результат CanGoToNextPage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает CanGoToNextPage()
```

<a id="sym-392533"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::GetAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 50 · prototype

```
UNiagaraDataChannelAsset * UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::GetAsset() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392534"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::GetDataChannel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 52 · function

```
UNiagaraDataChannel * UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::GetDataChannel() const
```

AST · строки 52–59

```
54 Если (UNiagaraDataChannelAsset* ChannelAsset = GetAsset())
56   Возвращает ChannelAsset->Get()
58 Возвращает nullptr
```

<a id="sym-392535"></a>

## UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::GetDetailsViewContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 61 · function

```
TSharedRef<SWidget> UE::Niagara::Wizard::DataChannel::FSelectAssetPageBase::GetDetailsViewContent(UObject * DetailsViewObject)
```

AST · строки 61–78

```
63 Объявляет — TSharedRef<IDetailsView> DetailsView = Utilities::CreateDetailsView();
64 Вызывает DetailsView->SetObject(DetailsViewObject, true)
66 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(15) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("AssetPageLabel", "Please select which data channel you want to use")) ] +SVerticalBox::Slot() [ DetailsView ]
```

<a id="sym-392536"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::FSelectVariablesPageBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 83 · function

```
UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::FSelectVariablesPageBase(FSelectAssetPageBase * InPreviousPage)
```

AST · строки 83–91

```
83 Инициализирует — : PreviousPage(InPreviousPage)
85 Записывает в Name значение LOCTEXT("VariablesPageName", "Select variables")
86 Вызывает SupportedNamespaces.Add(MakeShared<FString>("StackContext.Module"))
87 Вызывает SupportedNamespaces.Add(MakeShared<FString>("Output.Module"))
88 Вызывает SupportedNamespaces.Add(MakeShared<FString>("StackContext"))
89 Вызывает SupportedNamespaces.Add(MakeShared<FString>("Transient"))
90 Записывает в TargetNamespace значение SupportedNamespaces[0]
```

<a id="sym-392537"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::~FSelectVariablesPageBase

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 93 · prototype

```
UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::~FSelectVariablesPageBase()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392538"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::CanGoToNextPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 95 · function

```
bool UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::CanGoToNextPage() const
```

AST · строки 95–95

```
95 Возвращает VariablesToProcess.Num() > 0
```

<a id="sym-392539"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::CanCompleteWizard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 96 · function

```
bool UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::CanCompleteWizard() const
```

AST · строки 96–96

```
96 Возвращает AllVariables.IsEmpty() || CanGoToNextPage()
```

<a id="sym-392540"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetHeaderLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 98 · prototype

```
FText UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetHeaderLabel()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392541"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 100 · function

```
void UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::RefreshContent()
```

AST · строки 100–133

```
102 Объявляет — FObjectKey NewDataChannelRef;
103 Объявляет — TArray<FNiagaraDataChannelVariable> DataChannelVariables;
104 Если (UNiagaraDataChannelAsset* ChannelAsset = PreviousPage->GetAsset())
106   Записывает в NewDataChannelRef значение ChannelAsset
107   Если (UNiagaraDataChannel* DataChannel = ChannelAsset->Get())
109     Записывает в DataChannelVariables значение DataChannel->GetVariables()
112 Если (NewDataChannelRef != LastDataChannelRef)
114   Записывает в ModuleName значение CreateNewModuleName()
117 Объявляет — bool bCheckAll = AllVariables.IsEmpty() || NewDataChannelRef != LastDataChannelRef;
118 Вызывает AllVariables.Empty(DataChannelVariables.Num())
119 Перебор — for (const FNiagaraDataChannelVariable& Var : DataChannelVariables)
121   Записывает в *AllVariables.Add_GetRef(MakeShared<FNiagaraDataChannelVariable>()).Get() значение Var
122   Если (bCheckAll)
124     Вызывает VariablesToProcess.Add(Var.Version)
128 Если (VarListView.IsValid())
130   Вызывает VarListView->RebuildList()
132 Записывает в LastDataChannelRef значение NewDataChannelRef
```

<a id="sym-392542"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 135 · function

```
TSharedRef<SWidget> UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetContent()
```

AST · строки 135–226

```
137 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] +SVerticalBox::Slot() .Padding(15) .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(GetHeaderLabel()) ] +SVerticalBox::Slot() [ SAssignNew(VarListView, SListView<TSharedPtr<FNiagaraDataChannelVariable>>) .ListItemsSource(&AllVariables) .OnGenerateRow(this, &FSelectVariablesPageBase::GenerateRow) .SelectionMode(ESelectionMode::Single) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TargetNamespaceNameText", "Target Namespace: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&SupportedNamespaces) .ContentPadding(2.0f) .InitiallySelectedItem(TargetNamespace) .ToolTipText(LOCTEXT("TargetNamespaceTooltip", "Select the namespace where the variables should be written to. The StackContext namespace changes depending on the script context it is used in (system, emitter, particle).")) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(SNiagaraParameterName) .ParameterName(FName(*Item + ". ")) .IsReadOnly(true) .SingleNameDisplayMode(SNiagaraParameterName::ESingleNameDisplayMode::Namespace); }) .OnSelectionChanged(this, &FSelectVariablesPageBase::HandleNamespaceSelectionChanged) [ SNew(SNiagaraParameterName) .ParameterName_Lambda([this]() { return FName(GetTargetNamespace() + ". "); }) .IsReadOnly(true) .SingleNameDisplayMode(SNiagaraParameterName::ESingleNameDisplayMode::Namespace) ] ] ] +SVerticalBox::Slot() .Padding(0, 10) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("WriteModuleNameText", "Module Name: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0) [ SNew( SEditableTextBox ) .MinDesiredWidth(200) .Padding(2.0f) .Text(this, &FSelectVariablesPageBase::GetModuleNameText) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted(this, &FSelectVariablesPageBase::SetModuleName) ] ]
```

<a id="sym-392543"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetContent::__anon89d9e9880102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 182 · function

```
UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetContent::__anon89d9e9880102(TSharedPtr<FString> Item)
```

Лямбда AST · строки 182–187

```
181 Захват лямбды — []
183 Возвращает SNew(SNiagaraParameterName) .ParameterName(FName(*Item + ". ")) .IsReadOnly(true) .SingleNameDisplayMode(SNiagaraParameterName::ESingleNameDisplayMode::Namespace)
```

<a id="sym-392544"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetContent::__anon89d9e9880202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 192 · function

```
UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetContent::__anon89d9e9880202()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Возвращает FName(GetTargetNamespace() + ". ")
```

<a id="sym-392545"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::HandleNamespaceSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 228 · function

```
void UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::HandleNamespaceSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type)
```

Выполняет присваивание TargetNamespace из InItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в TargetNamespace значение InItem
```

<a id="sym-392546"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetModuleNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 233 · function

```
FText UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetModuleNameText() const
```

AST · строки 233–236

```
235 Возвращает ModuleName
```

<a id="sym-392547"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::SetModuleName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 238 · function

```
void UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::SetModuleName(const FText & NewName,ETextCommit::Type)
```

Выполняет присваивание ModuleName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в ModuleName значение NewName
```

<a id="sym-392548"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::CreateNewModuleName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 243 · function

```
FText UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::CreateNewModuleName() const
```

AST · строки 243–251

```
245 Объявляет — FText AssetName;
246 Если (UNiagaraDataChannelAsset* DataChannelAsset = PreviousPage->GetAsset())
248   Записывает в AssetName значение FText::FromString(DataChannelAsset->GetName())
250 Возвращает GetFormattedModuleName(AssetName)
```

<a id="sym-392549"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetFormattedModuleName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 253 · prototype

```
FText UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetFormattedModuleName(const FText & AssetName) const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392550"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 255 · function

```
TSharedRef<ITableRow> UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GenerateRow(const TSharedPtr<FNiagaraDataChannelVariable> Var,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 255–285

```
257 Объявляет — FLinearColor TypeColor = UEdGraphSchema_Niagara::GetTypeColor(Var->GetType());
258 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(FMargin(5, 0)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &FSelectVariablesPageBase::OnCheckStateChanged, *Var.Get()) .IsChecked(this, &FSelectVariablesPageBase::OnGetCheckState, *Var.Get()) .ToolTipText(FText::Format(LOCTEXT("VariablesSelectionTooltipFmt", "Name: {0}\nType: {1}"), FText::FromName(Var->GetName()), Var->GetType().GetNameText())) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(TypeColor) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot() .Padding(4, 2, 2, 2) [ SNew(STextBlock) .MinDesiredWidth(150) .Text(FText::FromName(Var->GetName())) ] ] ]
```

<a id="sym-392551"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 287 · function

```
void UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::OnCheckStateChanged(const ECheckBoxState NewState,FNiagaraDataChannelVariable Var)
```

AST · строки 287–297

```
289 Если (NewState == ECheckBoxState::Checked)
291   Вызывает VariablesToProcess.Add(Var.Version)
293 Иначе
293   Если (NewState == ECheckBoxState::Unchecked)
295     Вызывает VariablesToProcess.Remove(Var.Version)
```

<a id="sym-392552"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::OnGetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 299 · function

```
ECheckBoxState UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::OnGetCheckState(FNiagaraDataChannelVariable Var) const
```

AST · строки 299–302

```
301 Возвращает VariablesToProcess.Contains(Var.Version) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-392553"></a>

## UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetTargetNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 304 · function

```
FString UE::Niagara::Wizard::DataChannel::FSelectVariablesPageBase::GetTargetNamespace() const
```

AST · строки 304–307

```
306 Возвращает *TargetNamespace.Get()
```

<a id="sym-392554"></a>

## UE::Niagara::Wizard::DataChannel::FSelectSpawnAssetPage::GetAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 322 · function

```
UNiagaraDataChannelAsset * UE::Niagara::Wizard::DataChannel::FSelectSpawnAssetPage::GetAsset() const
```

AST · строки 322–329

```
324 Если (UNiagaraDataChannelSpawnModuleData* ModuleData = Data.Get())
326   Возвращает ModuleData->DataChannel
328 Возвращает nullptr
```

<a id="sym-392555"></a>

## UE::Niagara::Wizard::DataChannel::FSelectSpawnAssetPage::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 331 · function

```
TSharedRef<SWidget> UE::Niagara::Wizard::DataChannel::FSelectSpawnAssetPage::GetContent()
```

AST · строки 331–335

```
333 Вызывает Data.Reset(NewObject<UNiagaraDataChannelSpawnModuleData>())
334 Возвращает GetDetailsViewContent(Data.Get())
```

<a id="sym-392556"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::FSpawnConditionPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 342 · function

```
UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::FSpawnConditionPage(FSelectSpawnAssetPage * InPreviousPage)
```

AST · строки 342–345

```
342 Инициализирует — : PreviousPage(InPreviousPage)
344 Записывает в Name значение LOCTEXT("SpawnConditionPageName", "Spawn conditions")
```

<a id="sym-392557"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::~FSpawnConditionPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 347 · prototype

```
UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::~FSpawnConditionPage()
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392558"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::CanGoToNextPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 349 · function

```
bool UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::CanGoToNextPage() const
```

AST · строки 349–356

```
351 Если (PreviousPage->Data->SpawnMode == ENiagaraDataChanneSpawnModuleMode::DirectSpawn)
353   Возвращает ConditionVariables.Num() > 0
355 Возвращает true
```

<a id="sym-392559"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::CanCompleteWizard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 357 · function

```
bool UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::CanCompleteWizard() const
```

Возвращает результат CanGoToNextPage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает CanGoToNextPage()
```

<a id="sym-392560"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::GetHeaderLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 359 · function

```
FText UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::GetHeaderLabel() const
```

AST · строки 359–366

```
361 Если (PreviousPage->Data->SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn)
363   Возвращает LOCTEXT("SpawnConditionalPageHeader", "OPTIONAL:\nSelect which data channel variables should be used as conditions to spawn particles.\nModule inputs will be created for all selected variables.\nParticles will only be spawned if the data channel variables match the module input values.")
365 Возвращает LOCTEXT("SpawnDirectPageHeader", "Please select which data channel variable should be used as particle spawn count. This needs to be an integer parameter in the data channel.")
```

<a id="sym-392561"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 368 · function

```
void UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::RefreshContent()
```

AST · строки 368–396

```
370 Объявляет — FObjectKey NewDataChannelRef;
371 Объявляет — TArray<FNiagaraDataChannelVariable> DataChannelVariables;
372 Если (UNiagaraDataChannelAsset* ChannelAsset = PreviousPage->GetAsset())
374   Записывает в NewDataChannelRef значение ChannelAsset
375   Если (UNiagaraDataChannel* DataChannel = ChannelAsset->Get())
377     Записывает в DataChannelVariables значение DataChannel->GetVariables()
380 Если (NewDataChannelRef != LastDataChannelRef)
382   Вызывает ConditionVariables.Empty()
385 Вызывает AllVariables.Empty(DataChannelVariables.Num())
386 Перебор — for (const FNiagaraDataChannelVariable& Var : DataChannelVariables)
388   Записывает в *AllVariables.Add_GetRef(MakeShared<FNiagaraDataChannelVariable>()).Get() значение Var
391 Если (VarListView.IsValid())
393   Вызывает VarListView->RebuildList()
395 Записывает в LastDataChannelRef значение NewDataChannelRef
```

<a id="sym-392562"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 398 · function

```
TSharedRef<SWidget> UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::GetContent()
```

AST · строки 398–423

```
400 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] +SVerticalBox::Slot() .Padding(15) .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &FSpawnConditionPage::GetHeaderLabel) ] +SVerticalBox::Slot() [ SAssignNew(VarListView, SListView<TSharedPtr<FNiagaraDataChannelVariable>>) .ListItemsSource(&AllVariables) .OnGenerateRow(this, &FSpawnConditionPage::GenerateRow) .SelectionMode(ESelectionMode::Single) ]
```

<a id="sym-392563"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::GenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 425 · function

```
TSharedRef<ITableRow> UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::GenerateRow(const TSharedPtr<FNiagaraDataChannelVariable> Var,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 425–456

```
427 Объявляет — FLinearColor TypeColor = UEdGraphSchema_Niagara::GetTypeColor(Var->GetType());
428 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .IsEnabled(this, &FSpawnConditionPage::IsRowEnabled, *Var.Get()) .Padding(FMargin(5, 0)) [ SNew(SCheckBox) .OnCheckStateChanged(this, &FSpawnConditionPage::OnCheckStateChanged, *Var.Get()) .IsChecked(this, &FSpawnConditionPage::OnGetCheckState, *Var.Get()) .ToolTipText(FText::Format(LOCTEXT("ConditionSelectionTooltipFmt", "Name: {0}\nType: {1}"), FText::FromName(Var->GetName()), Var->GetType().GetNameText())) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(TypeColor) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.TypeIconPill")) ] + SHorizontalBox::Slot() .Padding(4, 2, 2, 2) [ SNew(STextBlock) .MinDesiredWidth(150) .Text(FText::FromName(Var->GetName())) ] ] ]
```

<a id="sym-392564"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::IsRowEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 458 · function

```
bool UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::IsRowEnabled(FNiagaraDataChannelVariable Var) const
```

AST · строки 458–465

```
460 Если (PreviousPage->Data->SpawnMode == ENiagaraDataChanneSpawnModuleMode::DirectSpawn)
462   Возвращает Var.GetType() == FNiagaraTypeDefinition::GetIntDef()
464 Возвращает true
```

<a id="sym-392565"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 467 · function

```
void UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::OnCheckStateChanged(const ECheckBoxState NewState,FNiagaraDataChannelVariable Var)
```

AST · строки 467–481

```
469 Если (PreviousPage->Data->SpawnMode == ENiagaraDataChanneSpawnModuleMode::DirectSpawn)
471   Вызывает ConditionVariables.Empty()
473 Если (NewState == ECheckBoxState::Checked)
475   Вызывает ConditionVariables.Add(Var.Version)
477 Иначе
477   Если (NewState == ECheckBoxState::Unchecked)
479     Вызывает ConditionVariables.Remove(Var.Version)
```

<a id="sym-392566"></a>

## UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::OnGetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 483 · function

```
ECheckBoxState UE::Niagara::Wizard::DataChannel::FSpawnConditionPage::OnGetCheckState(FNiagaraDataChannelVariable Var) const
```

AST · строки 483–486

```
485 Возвращает ConditionVariables.Contains(Var.Version) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-392567"></a>

## DataChannel::CreateReadNDCModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 497 · function

```
TSharedRef<FModuleWizardModel> DataChannel::CreateReadNDCModuleWizardModel()
```

AST · строки 497–661

```
499 Операция — struct FSelectAssetPage : FSelectAssetPageBase { virtual UNiagaraDataChannelAsset* GetAsset() const override { if (UNiagaraDataChannelReadModuleData* ModuleData = Data.Get()) { return ModuleData->DataChannel; } return nullptr; } virtual TSharedRef<SWidget> GetContent() override { Data.Reset(NewObject<UNiagaraDataChannelReadModuleData>()); return GetDetailsViewContent(Data.Get()); } TStrongObjectPtr<UNiagaraDataChannelReadModuleData> Data; }
520 Операция — struct FSelectVariablesPage : FSelectVariablesPageBase { explicit FSelectVariablesPage(FSelectAssetPage* InPreviousPage) : FSelectVariablesPageBase(InPreviousPage) {} virtual ~FSelectVariablesPage() override = default; virtual FText GetHeaderLabel() override { return LOCTEXT("VariablesPageLabel", "Please select the variables to read from the data channel"); } virtual FText GetFormattedModuleName(const FText& AssetName) const override { return FText::Format(LOCTEXT("ReadModuleNameFmt", "Read {0}"), AssetName); } }
537 Операция — struct FReadNDCModel : FModuleWizardModel { FReadNDCModel() { AssetPage = MakeShared<FSelectAssetPage>(); VariablesPage = MakeShared<FSelectVariablesPage>(AssetPage.Get()); Pages.Add(AssetPage.ToSharedRef()); Pages.Add(VariablesPage.ToSharedRef()); } virtual ~FReadNDCModel() override = default; virtual FName GetIdentifier() const override { return "ReadNDCWizardModel"; } virtual void GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel, const TArray<const UNiagaraNodeFunctionCall*>& PreviousModules) override { FText ScriptName = VariablesPage->ModuleName; ScratchPadScriptViewModel->SetScriptName(ScriptName.IsEmptyOrWhitespace() ? VariablesPage->CreateNewModuleName() : ScriptName); ScratchPadScriptViewModel->GetEditScript().GetScriptData()->ModuleUsageBitmask = ENiagaraScriptUsageMask::System | ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::Particle; UNiagaraDataChannel* Channel = AssetPage->GetDataChannel(); UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph(); if (Channel && Graph) { const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema(); UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph); UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph); // Add inputs UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode); UEdGraphPin* IndexPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Read Index"), MapGetNode); // Call read function if (UNiagaraNodeFunctionCall* ReadFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("Read"), Graph)) { // connect index input pins ReadFunction->AutowireNewNode(DIPin); UEdGraphPin* IndexInput = ReadFunction->GetInputPin(1); if (IndexInput && IndexInput->GetName() == TEXT("Index")) { GraphSchema->TryCreateConnection(IndexPin, IndexInput); } // create and connect read success output pin UEdGraphPin* SuccessVarPin = Utilities::AddWriteParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName(VariablesPage->GetTargetNamespace() + ".ReadSuccess"), MapSetNode); UEdGraphPin* SuccessOutPin = ReadFunction->GetOutputPin(0); if (SuccessOutPin && SuccessOutPin->GetName() == TEXT("Success")) { GraphSchema->TryCreateConnection(SuccessOutPin, SuccessVarPin); } // add channel variable pins to read node for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables()) { if (!VariablesPage->VariablesToProcess.Contains(Var.Version)) { continue; } FNiagaraTypeDefinition SwcType = Var.GetType(); if (SwcType.IsEnum() == false) { SwcType = FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct())); } FNiagaraVariable SWCVar(SwcType, Var.GetName()); UEdGraphPin* ReadParamPin = ReadFunction->AddParameterPin(SWCVar, EGPD_Output); // add matching node on map set and connect them UEdGraphPin* SetVarPin = Utilities::AddWriteParameterPin(SwcType, FName(VariablesPage->GetTargetNamespace() + TEXT(".") + Var.GetName().ToString()), MapSetNode); if (ReadParamPin && SetVarPin) { if (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData) { // transform position if necessary if (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph)) { GraphSchema->TryCreateConnection(ReadParamPin, TransformNode->FindPin(FName("Position"), EGPD_Input)); GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Output)); } } else { GraphSchema->TryCreateConnection(ReadParamPin, SetVarPin); } } } } FNiagaraStackGraphUtilities::RelayoutGraph(*Graph); ScratchPadScriptViewModel->ApplyChanges(); } } virtual bool UpdateModuleInputs(UNiagaraClipboardContent* NewModule, const TArray<const UNiagaraNodeFunctionCall*>& PreviousModules) override { if (UNiagaraDataChannelAsset* Channel = AssetPage->GetAsset()) { TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> FunctionInputs = NewModule->FunctionInputs; for (const UNiagaraClipboardFunctionInput* FunctionInput : FunctionInputs) { if (FunctionInput->InputType == FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass())) { // set data interface module input if (UNiagaraDataInterfaceDataChannelRead* DataInterface = Cast<UNiagaraDataInterfaceDataChannelRead>(FunctionInput->Data)) { DataInterface->Channel = Channel; DataInterface->InitAccessContext(); DataInterface->bReadCurrentFrame = AssetPage->Data->bReadCurrentFrame; DataInterface->bUpdateSourceDataEveryTick = AssetPage->Data->bUpdateSourceDataEveryTick; } } } return true; } return false; } TSharedPtr<FSelectAssetPage> AssetPage; TSharedPtr<FSelectVariablesPage> VariablesPage; }
660 Возвращает MakeShared<FReadNDCModel>()
```

<a id="sym-392568"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FSelectAssetPage::GetAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 501 · function

```
UNiagaraDataChannelAsset * DataChannel::CreateReadNDCModuleWizardModel::FSelectAssetPage::GetAsset() const
```

AST · строки 501–508

```
503 Если (UNiagaraDataChannelReadModuleData* ModuleData = Data.Get())
505   Возвращает ModuleData->DataChannel
507 Возвращает nullptr
```

<a id="sym-392569"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FSelectAssetPage::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 510 · function

```
TSharedRef<SWidget> DataChannel::CreateReadNDCModuleWizardModel::FSelectAssetPage::GetContent()
```

AST · строки 510–514

```
512 Вызывает Data.Reset(NewObject<UNiagaraDataChannelReadModuleData>())
513 Возвращает GetDetailsViewContent(Data.Get())
```

<a id="sym-392570"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::FSelectVariablesPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 522 · function

```
DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::FSelectVariablesPage(FSelectAssetPage * InPreviousPage)
```

AST · строки 522–523

```
522 Инициализирует — : FSelectVariablesPageBase(InPreviousPage)
523 Пустое тело функции.
```

<a id="sym-392571"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::~FSelectVariablesPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 524 · prototype

```
DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::~FSelectVariablesPage()
```

Явное объявление · строки 524–524

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392572"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::GetHeaderLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 526 · function

```
FText DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::GetHeaderLabel()
```

Возвращает результат LOCTEXT с аргументами "VariablesPageLabel", "Please select the variables to read from the data channel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает LOCTEXT("VariablesPageLabel", "Please select the variables to read from the data channel")
```

<a id="sym-392573"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::GetFormattedModuleName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 531 · function

```
FText DataChannel::CreateReadNDCModuleWizardModel::FSelectVariablesPage::GetFormattedModuleName(const FText & AssetName) const
```

AST · строки 531–534

```
533 Возвращает FText::Format(LOCTEXT("ReadModuleNameFmt", "Read {0}"), AssetName)
```

<a id="sym-392574"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::FReadNDCModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 539 · function

```
DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::FReadNDCModel()
```

AST · строки 539–545

```
541 Записывает в AssetPage значение MakeShared<FSelectAssetPage>()
542 Записывает в VariablesPage значение MakeShared<FSelectVariablesPage>(AssetPage.Get())
543 Вызывает Pages.Add(AssetPage.ToSharedRef())
544 Вызывает Pages.Add(VariablesPage.ToSharedRef())
```

<a id="sym-392575"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::~FReadNDCModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 546 · prototype

```
DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::~FReadNDCModel()
```

Явное объявление · строки 546–546

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392576"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::GetIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 548 · function

```
FName DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::GetIdentifier() const
```

AST · строки 548–551

```
550 Возвращает "ReadNDCWizardModel"
```

<a id="sym-392577"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::GenerateNewModuleContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 553 · function

```
void DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel,const TArray<const UNiagaraNodeFunctionCall * > & PreviousModules)
```

AST · строки 553–630

```
555 Объявляет — FText ScriptName = VariablesPage->ModuleName;
556 Вызывает ScratchPadScriptViewModel->SetScriptName(ScriptName.IsEmptyOrWhitespace() ? VariablesPage->CreateNewModuleName() : ScriptName)
557 Записывает в ScratchPadScriptViewModel->GetEditScript().GetScriptData()->ModuleUsageBitmask значение ENiagaraScriptUsageMask::System | ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::Particle
559 Объявляет — UNiagaraDataChannel* Channel = AssetPage->GetDataChannel();
560 Объявляет — UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph();
561 Если (Channel && Graph)
563   Объявляет — const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema();
564   Объявляет — UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph);
565   Объявляет — UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph);
568   Объявляет — UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode);
569   Объявляет — UEdGraphPin* IndexPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Read Index"), MapGetNode);
572   Если (UNiagaraNodeFunctionCall* ReadFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("Read"), Graph))
575     Вызывает ReadFunction->AutowireNewNode(DIPin)
576     Объявляет — UEdGraphPin* IndexInput = ReadFunction->GetInputPin(1);
577     Если (IndexInput && IndexInput->GetName() == TEXT("Index"))
579       Вызывает GraphSchema->TryCreateConnection(IndexPin, IndexInput)
583     Объявляет — UEdGraphPin* SuccessVarPin = Utilities::AddWriteParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName(VariablesPage->GetTargetNamespace() + ".ReadSuccess"), MapSetNode);
584     Объявляет — UEdGraphPin* SuccessOutPin = ReadFunction->GetOutputPin(0);
585     Если (SuccessOutPin && SuccessOutPin->GetName() == TEXT("Success"))
587       Вызывает GraphSchema->TryCreateConnection(SuccessOutPin, SuccessVarPin)
591     Перебор — for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables())
593       Если (!VariablesPage->VariablesToProcess.Contains(Var.Version))
595         Переходит к следующей итерации — continue;
598       Объявляет — FNiagaraTypeDefinition SwcType = Var.GetType();
599       Если (SwcType.IsEnum() == false)
601         Записывает в SwcType значение FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct()))
603       Объявляет — FNiagaraVariable SWCVar(SwcType, Var.GetName());
604       Объявляет — UEdGraphPin* ReadParamPin = ReadFunction->AddParameterPin(SWCVar, EGPD_Output);
607       Объявляет — UEdGraphPin* SetVarPin = Utilities::AddWriteParameterPin(SwcType, FName(VariablesPage->GetTargetNamespace() + TEXT(".") + Var.GetName().ToString()), MapSetNode);
608       Если (ReadParamPin && SetVarPin)
610         Если (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData)
613           Если (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph))
615             Вызывает GraphSchema->TryCreateConnection(ReadParamPin, TransformNode->FindPin(FName("Position"), EGPD_Input))
616             Вызывает GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Output))
619         Иначе
621           Вызывает GraphSchema->TryCreateConnection(ReadParamPin, SetVarPin)
627   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*Graph)
628   Вызывает ScratchPadScriptViewModel->ApplyChanges()
```

<a id="sym-392578"></a>

## DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::UpdateModuleInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 632 · function

```
bool DataChannel::CreateReadNDCModuleWizardModel::FReadNDCModel::UpdateModuleInputs(UNiagaraClipboardContent * NewModule,const TArray<const UNiagaraNodeFunctionCall * > & PreviousModules)
```

AST · строки 632–654

```
634 Если (UNiagaraDataChannelAsset* Channel = AssetPage->GetAsset())
636   Объявляет — TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> FunctionInputs = NewModule->FunctionInputs;
637   Перебор — for (const UNiagaraClipboardFunctionInput* FunctionInput : FunctionInputs)
639     Если (FunctionInput->InputType == FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()))
642       Если (UNiagaraDataInterfaceDataChannelRead* DataInterface = Cast<UNiagaraDataInterfaceDataChannelRead>(FunctionInput->Data))
644         Записывает в DataInterface->Channel значение Channel
645         Вызывает DataInterface->InitAccessContext()
646         Записывает в DataInterface->bReadCurrentFrame значение AssetPage->Data->bReadCurrentFrame
647         Записывает в DataInterface->bUpdateSourceDataEveryTick значение AssetPage->Data->bUpdateSourceDataEveryTick
651   Возвращает true
653 Возвращает false
```

<a id="sym-392579"></a>

## DataChannel::CreateWriteNDCModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 663 · function

```
TSharedRef<FModuleWizardModel> DataChannel::CreateWriteNDCModuleWizardModel()
```

AST · строки 663–851

```
665 Операция — struct FSelectAssetPage : FSelectAssetPageBase { virtual UNiagaraDataChannelAsset* GetAsset() const override { if (UNiagaraDataChannelWriteModuleData* ModuleData = Data.Get()) { return ModuleData->DataChannel; } return nullptr; } virtual TSharedRef<SWidget> GetContent() override { Data.Reset(NewObject<UNiagaraDataChannelWriteModuleData>()); return GetDetailsViewContent(Data.Get()); } TStrongObjectPtr<UNiagaraDataChannelWriteModuleData> Data; }
685 Операция — struct FSelectVariablesPage : FSelectVariablesPageBase { explicit FSelectVariablesPage(FSelectAssetPage* InPreviousPage) : FSelectVariablesPageBase(InPreviousPage) {} virtual ~FSelectVariablesPage() override = default; virtual FText GetHeaderLabel() override { return LOCTEXT("VariablesWritePageLabel", "Please select which data channel variables to write to"); } virtual FText GetFormattedModuleName(const FText& AssetName) const override { return FText::Format(LOCTEXT("WriteModuleNameFmt", "Write {0}"), AssetName); } }
702 Операция — struct FWriteNDCModel : FModuleWizardModel { FWriteNDCModel() { AssetPage = MakeShared<FSelectAssetPage>(); VariablesPage = MakeShared<FSelectVariablesPage>(AssetPage.Get()); Pages.Add(AssetPage.ToSharedRef()); Pages.Add(VariablesPage.ToSharedRef()); } virtual ~FWriteNDCModel() override = default; virtual FName GetIdentifier() const override { return "WriteNDCWizardModel"; } virtual void GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel, const TArray<const UNiagaraNodeFunctionCall*>& PreviousModules) override { FText ScriptName = VariablesPage->ModuleName; ScratchPadScriptViewModel->SetScriptName(ScriptName.IsEmptyOrWhitespace() ? VariablesPage->CreateNewModuleName() : ScriptName); ScratchPadScriptViewModel->GetEditScript().GetScriptData()->ModuleUsageBitmask = ENiagaraScriptUsageMask::System | ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::Particle; UNiagaraDataChannel* Channel = AssetPage->GetDataChannel(); UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph(); if (Channel == nullptr || Graph == nullptr) { return; } const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema(); UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph); UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph); UNiagaraNodeInput* InputNode = Utilities::FindSingleNodeChecked<UNiagaraNodeInput>(Graph); ENiagaraDataChanneWriteModuleMode WriteMode = AssetPage->Data->WriteMode; // Add inputs UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass()), FName("Data Channel"), MapGetNode); UEdGraphPin* ExecWritePin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName("Execute Write"), MapGetNode); Utilities::SetDefaultValue(Graph, ExecWritePin->PinName, FNiagaraTypeDefinition::GetBoolDef(), true); UEdGraphPin* IndexPin = nullptr; if (WriteMode == ENiagaraDataChanneWriteModuleMode::WriteToExistingElement) { IndexPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Write Index"), MapGetNode); } // Call write function FName FunctionName = WriteMode == ENiagaraDataChanneWriteModuleMode::AppendNewElement ? FName("Append") : FName("Write"); if (UNiagaraNodeFunctionCall* WriteFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelWrite::StaticClass(), FunctionName, Graph)) { // connect default function pins WriteFunction->AutowireNewNode(DIPin); GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), WriteFunction->GetInputPin(0)); GraphSchema->TryCreateConnection(WriteFunction->GetOutputPin(0), MapSetNode->GetInputPin(0)); UEdGraphPin* ExecInput = WriteFunction->GetInputPin(2); if (ExecInput && ExecInput->GetName() == TEXT("Emit")) { GraphSchema->TryCreateConnection(ExecWritePin, ExecInput); } UEdGraphPin* IndexInput = WriteFunction->GetInputPin(3); if (IndexInput && IndexInput->GetName() == TEXT("Index")) { GraphSchema->TryCreateConnection(IndexPin, IndexInput); } // create and connect write success output pin UEdGraphPin* SuccessVarPin = Utilities::AddWriteParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName(VariablesPage->GetTargetNamespace() + ".WriteSuccess"), MapSetNode); UEdGraphPin* SuccessOutPin = WriteFunction->GetOutputPin(1); if (SuccessOutPin && SuccessOutPin->GetName() == TEXT("Success")) { GraphSchema->TryCreateConnection(SuccessOutPin, SuccessVarPin); } // add channel variable pins to write node for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables()) { if (!VariablesPage->VariablesToProcess.Contains(Var.Version)) { continue; } FNiagaraTypeDefinition SwcType = Var.GetType(); if (SwcType.IsEnum() == false) { SwcType = FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct())); } FNiagaraVariable SWCVar(SwcType, Var.GetName()); UEdGraphPin* WriteParamPin = WriteFunction->AddParameterPin(SWCVar, EGPD_Input); // add matching node on map get and connect them UEdGraphPin* SetVarPin = Utilities::AddReadParameterPin(SwcType, FName(TEXT("Module.") + Var.GetName().ToString()), MapGetNode); if (WriteParamPin && SetVarPin) { if (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData) { // transform position if necessary if (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph)) { GraphSchema->TryCreateConnection(WriteParamPin, TransformNode->FindPin(FName("Position"), EGPD_Output)); GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Input)); TransformNode->FindPin(FName("Source Space"), EGPD_Input)->DefaultValue = TEXT("Simulation"); TransformNode->FindPin(FName("Destination Space"), EGPD_Input)->DefaultValue = TEXT("World"); } } else { GraphSchema->TryCreateConnection(WriteParamPin, SetVarPin); } } } FNiagaraStackGraphUtilities::RelayoutGraph(*Graph); ScratchPadScriptViewModel->ApplyChanges(); } } virtual bool UpdateModuleInputs(UNiagaraClipboardContent* NewModule, const TArray<const UNiagaraNodeFunctionCall*>& PreviousModules) override { if (UNiagaraDataChannelAsset* Channel = AssetPage->GetAsset()) { TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> FunctionInputs = NewModule->FunctionInputs; for (const UNiagaraClipboardFunctionInput* FunctionInput : FunctionInputs) { if (FunctionInput->InputType == FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass())) { // set data interface module input if (UNiagaraDataInterfaceDataChannelWrite* DataInterface = Cast<UNiagaraDataInterfaceDataChannelWrite>(FunctionInput->Data)) { DataInterface->Channel = Channel; DataInterface->InitAccessContext(); DataInterface->bPublishToGame = AssetPage->Data->bPublishToGame; DataInterface->bPublishToCPU = AssetPage->Data->bPublishToCPU; DataInterface->bPublishToGPU = AssetPage->Data->bPublishToGPU; DataInterface->AllocationCount = AssetPage->Data->AllocationCount; DataInterface->AllocationMode = AssetPage->Data->AllocationMode; DataInterface->bUpdateDestinationDataEveryTick = AssetPage->Data->bUpdateDestinationDataEveryTick; } } } return true; } return false; } TSharedPtr<FSelectAssetPage> AssetPage; TSharedPtr<FSelectVariablesPage> VariablesPage; }
850 Возвращает MakeShared<FWriteNDCModel>()
```

<a id="sym-392580"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FSelectAssetPage::GetAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 667 · function

```
UNiagaraDataChannelAsset * DataChannel::CreateWriteNDCModuleWizardModel::FSelectAssetPage::GetAsset() const
```

AST · строки 667–674

```
669 Если (UNiagaraDataChannelWriteModuleData* ModuleData = Data.Get())
671   Возвращает ModuleData->DataChannel
673 Возвращает nullptr
```

<a id="sym-392581"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FSelectAssetPage::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 676 · function

```
TSharedRef<SWidget> DataChannel::CreateWriteNDCModuleWizardModel::FSelectAssetPage::GetContent()
```

AST · строки 676–680

```
678 Вызывает Data.Reset(NewObject<UNiagaraDataChannelWriteModuleData>())
679 Возвращает GetDetailsViewContent(Data.Get())
```

<a id="sym-392582"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::FSelectVariablesPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 687 · function

```
DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::FSelectVariablesPage(FSelectAssetPage * InPreviousPage)
```

AST · строки 687–688

```
687 Инициализирует — : FSelectVariablesPageBase(InPreviousPage)
688 Пустое тело функции.
```

<a id="sym-392583"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::~FSelectVariablesPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 689 · prototype

```
DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::~FSelectVariablesPage()
```

Явное объявление · строки 689–689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392584"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::GetHeaderLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 691 · function

```
FText DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::GetHeaderLabel()
```

Возвращает результат LOCTEXT с аргументами "VariablesWritePageLabel", "Please select which data channel variables to write to". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает LOCTEXT("VariablesWritePageLabel", "Please select which data channel variables to write to")
```

<a id="sym-392585"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::GetFormattedModuleName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 696 · function

```
FText DataChannel::CreateWriteNDCModuleWizardModel::FSelectVariablesPage::GetFormattedModuleName(const FText & AssetName) const
```

AST · строки 696–699

```
698 Возвращает FText::Format(LOCTEXT("WriteModuleNameFmt", "Write {0}"), AssetName)
```

<a id="sym-392586"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::FWriteNDCModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 704 · function

```
DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::FWriteNDCModel()
```

AST · строки 704–710

```
706 Записывает в AssetPage значение MakeShared<FSelectAssetPage>()
707 Записывает в VariablesPage значение MakeShared<FSelectVariablesPage>(AssetPage.Get())
708 Вызывает Pages.Add(AssetPage.ToSharedRef())
709 Вызывает Pages.Add(VariablesPage.ToSharedRef())
```

<a id="sym-392587"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::~FWriteNDCModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 711 · prototype

```
DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::~FWriteNDCModel()
```

Явное объявление · строки 711–711

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392588"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::GetIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 713 · function

```
FName DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::GetIdentifier() const
```

AST · строки 713–716

```
715 Возвращает "WriteNDCWizardModel"
```

<a id="sym-392589"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::GenerateNewModuleContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 718 · function

```
void DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel,const TArray<const UNiagaraNodeFunctionCall * > & PreviousModules)
```

AST · строки 718–816

```
720 Объявляет — FText ScriptName = VariablesPage->ModuleName;
721 Вызывает ScratchPadScriptViewModel->SetScriptName(ScriptName.IsEmptyOrWhitespace() ? VariablesPage->CreateNewModuleName() : ScriptName)
722 Записывает в ScratchPadScriptViewModel->GetEditScript().GetScriptData()->ModuleUsageBitmask значение ENiagaraScriptUsageMask::System | ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::Particle
724 Объявляет — UNiagaraDataChannel* Channel = AssetPage->GetDataChannel();
725 Объявляет — UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph();
726 Если (Channel == nullptr || Graph == nullptr)
728   Завершает вызов без значения
730 Объявляет — const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema();
731 Объявляет — UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph);
732 Объявляет — UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph);
733 Объявляет — UNiagaraNodeInput* InputNode = Utilities::FindSingleNodeChecked<UNiagaraNodeInput>(Graph);
734 Объявляет — ENiagaraDataChanneWriteModuleMode WriteMode = AssetPage->Data->WriteMode;
737 Объявляет — UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass()), FName("Data Channel"), MapGetNode);
738 Объявляет — UEdGraphPin* ExecWritePin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName("Execute Write"), MapGetNode);
739 Вызывает Utilities::SetDefaultValue(Graph, ExecWritePin->PinName, FNiagaraTypeDefinition::GetBoolDef(), true)
740 Объявляет — UEdGraphPin* IndexPin = nullptr;
741 Если (WriteMode == ENiagaraDataChanneWriteModuleMode::WriteToExistingElement)
743   Записывает в IndexPin значение Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Write Index"), MapGetNode)
747 Объявляет — FName FunctionName = WriteMode == ENiagaraDataChanneWriteModuleMode::AppendNewElement ? FName("Append") : FName("Write");
748 Если (UNiagaraNodeFunctionCall* WriteFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelWrite::StaticClass(), FunctionName, Graph))
751   Вызывает WriteFunction->AutowireNewNode(DIPin)
752   Вызывает GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), WriteFunction->GetInputPin(0))
753   Вызывает GraphSchema->TryCreateConnection(WriteFunction->GetOutputPin(0), MapSetNode->GetInputPin(0))
755   Объявляет — UEdGraphPin* ExecInput = WriteFunction->GetInputPin(2);
756   Если (ExecInput && ExecInput->GetName() == TEXT("Emit"))
758     Вызывает GraphSchema->TryCreateConnection(ExecWritePin, ExecInput)
761   Объявляет — UEdGraphPin* IndexInput = WriteFunction->GetInputPin(3);
762   Если (IndexInput && IndexInput->GetName() == TEXT("Index"))
764     Вызывает GraphSchema->TryCreateConnection(IndexPin, IndexInput)
768   Объявляет — UEdGraphPin* SuccessVarPin = Utilities::AddWriteParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName(VariablesPage->GetTargetNamespace() + ".WriteSuccess"), MapSetNode);
769   Объявляет — UEdGraphPin* SuccessOutPin = WriteFunction->GetOutputPin(1);
770   Если (SuccessOutPin && SuccessOutPin->GetName() == TEXT("Success"))
772     Вызывает GraphSchema->TryCreateConnection(SuccessOutPin, SuccessVarPin)
776   Перебор — for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables())
778     Если (!VariablesPage->VariablesToProcess.Contains(Var.Version))
780       Переходит к следующей итерации — continue;
783     Объявляет — FNiagaraTypeDefinition SwcType = Var.GetType();
784     Если (SwcType.IsEnum() == false)
786       Записывает в SwcType значение FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct()))
788     Объявляет — FNiagaraVariable SWCVar(SwcType, Var.GetName());
789     Объявляет — UEdGraphPin* WriteParamPin = WriteFunction->AddParameterPin(SWCVar, EGPD_Input);
792     Объявляет — UEdGraphPin* SetVarPin = Utilities::AddReadParameterPin(SwcType, FName(TEXT("Module.") + Var.GetName().ToString()), MapGetNode);
793     Если (WriteParamPin && SetVarPin)
795       Если (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData)
798         Если (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph))
800           Вызывает GraphSchema->TryCreateConnection(WriteParamPin, TransformNode->FindPin(FName("Position"), EGPD_Output))
801           Вызывает GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Input))
802           Записывает в TransformNode->FindPin(FName("Source Space"), EGPD_Input)->DefaultValue значение TEXT("Simulation")
803           Записывает в TransformNode->FindPin(FName("Destination Space"), EGPD_Input)->DefaultValue значение TEXT("World")
806       Иначе
808         Вызывает GraphSchema->TryCreateConnection(WriteParamPin, SetVarPin)
813   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*Graph)
814   Вызывает ScratchPadScriptViewModel->ApplyChanges()
```

<a id="sym-392590"></a>

## DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::UpdateModuleInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 818 · function

```
bool DataChannel::CreateWriteNDCModuleWizardModel::FWriteNDCModel::UpdateModuleInputs(UNiagaraClipboardContent * NewModule,const TArray<const UNiagaraNodeFunctionCall * > & PreviousModules)
```

AST · строки 818–844

```
820 Если (UNiagaraDataChannelAsset* Channel = AssetPage->GetAsset())
822   Объявляет — TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> FunctionInputs = NewModule->FunctionInputs;
823   Перебор — for (const UNiagaraClipboardFunctionInput* FunctionInput : FunctionInputs)
825     Если (FunctionInput->InputType == FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass()))
828       Если (UNiagaraDataInterfaceDataChannelWrite* DataInterface = Cast<UNiagaraDataInterfaceDataChannelWrite>(FunctionInput->Data))
830         Записывает в DataInterface->Channel значение Channel
831         Вызывает DataInterface->InitAccessContext()
832         Записывает в DataInterface->bPublishToGame значение AssetPage->Data->bPublishToGame
833         Записывает в DataInterface->bPublishToCPU значение AssetPage->Data->bPublishToCPU
834         Записывает в DataInterface->bPublishToGPU значение AssetPage->Data->bPublishToGPU
835         Записывает в DataInterface->AllocationCount значение AssetPage->Data->AllocationCount
836         Записывает в DataInterface->AllocationMode значение AssetPage->Data->AllocationMode
837         Записывает в DataInterface->bUpdateDestinationDataEveryTick значение AssetPage->Data->bUpdateDestinationDataEveryTick
841   Возвращает true
843 Возвращает false
```

<a id="sym-392591"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 853 · function

```
TSharedRef<FModuleWizardModel> DataChannel::CreateSpawnNDCModuleWizardModel()
```

AST · строки 853–1253

```
855 Операция — struct FSelectVariablesPage : FSelectVariablesPageBase { explicit FSelectVariablesPage(FSelectSpawnAssetPage* InPreviousPage) : FSelectVariablesPageBase(InPreviousPage) { SupportedNamespaces.Empty(); SupportedNamespaces.Add(MakeShared<FString>("Particles")); SupportedNamespaces.Add(MakeShared<FString>("Particles.Module")); SupportedNamespaces.Add(MakeShared<FString>("Output.Module")); SupportedNamespaces.Add(MakeShared<FString>("Transient")); TargetNamespace = SupportedNamespaces[0]; } virtual ~FSelectVariablesPage() override = default; virtual FText GetHeaderLabel() override { return LOCTEXT("VariablesPageSpawnLabel", "Please select which variables should be read into particle attributes when spawning."); } virtual FText GetFormattedModuleName(const FText& AssetName) const override { return FText::Format(LOCTEXT("SpawnModuleNameFmt", "Spawn From {0}"), AssetName); } }
880 Операция — struct FSpawnNDCModel : FModuleWizardModel { FSpawnNDCModel() { AssetPage = MakeShared<FSelectSpawnAssetPage>(); ConditionPage = MakeShared<FSpawnConditionPage>(AssetPage.Get()); VariablesPage = MakeShared<FSelectVariablesPage>(AssetPage.Get()); Pages.Add(AssetPage.ToSharedRef()); Pages.Add(ConditionPage.ToSharedRef()); Pages.Add(VariablesPage.ToSharedRef()); } virtual ~FSpawnNDCModel() override = default; virtual FName GetIdentifier() const override { return "SpawnNDCWizardModel"; } virtual TArray<FModuleCreationEntry> GetModulesToCreate(UNiagaraNodeOutput* ProvidedOutputNode, int32 ProvidedTargetIndex, TSharedPtr<FNiagaraSystemViewModel> SystemModel, TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel) override { TArray<FModuleCreationEntry> Result; if (UNiagaraScriptSource* EmitterGraphSource = Cast<UNiagaraScriptSource>(EmitterViewModel->GetEmitter().GetEmitterData()->GraphSource)) { UNiagaraNodeOutput* SpawnScriptNode = EmitterGraphSource->NodeGraph->FindEquivalentOutputNode(ENiagaraScriptUsage::EmitterSpawnScript, FGuid()); Result.Add({SpawnScriptNode, INDEX_NONE}); // this is the module in emitter spawn to set up the common data channel parameter } Result.Add({ProvidedOutputNode, ProvidedTargetIndex}); // this is the spawn module in emitter update if (UNiagaraScriptSource* EmitterGraphSource = Cast<UNiagaraScriptSource>(EmitterViewModel->GetEmitter().GetEmitterData()->GraphSource)) { UNiagaraNodeOutput* SpawnScriptNode = EmitterGraphSource->NodeGraph->FindEquivalentOutputNode(ENiagaraScriptUsage::ParticleSpawnScript, FGuid()); Result.Add({SpawnScriptNode, 1}); // this is the module in particle spawn to write the particle data from the ndc } return Result; } virtual void GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel, const TArray<const UNiagaraNodeFunctionCall*>& PreviousModules) override { if (PreviousModules.Num() == 0) { // the emitter spawn module sets up the ndc parameter used by the other two modules GenerateEmitterSpawnModule(ScratchPadScriptViewModel); } if (PreviousModules.Num() == 1) { // the emitter update module spawns calls the spawn functions GenerateEmitterUpdateModule(ScratchPadScriptViewModel); } else if (PreviousModules.Num() == 2) { // the particle spawn module reads the data from the data channel row that spawned each particle GenerateParticleSpawnModule(ScratchPadScriptViewModel); } } void GenerateEmitterSpawnModule(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel) { ScratchPadScriptViewModel->SetScriptName(FText::FromString("Init data channel")); UNiagaraDataChannel* Channel = AssetPage->GetDataChannel(); UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph(); if (Channel && Graph) { const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema(); UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph); UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph); UEdGraphPin* DIInputPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode); UEdGraphPin* DIVarPin = Utilities::AddWriteParameterPin(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("Emitter.SpawnDataChannel"), MapSetNode); GraphSchema->TryCreateConnection(DIInputPin, DIVarPin); FNiagaraStackGraphUtilities::RelayoutGraph(*Graph); ScratchPadScriptViewModel->ApplyChanges(); } } void GenerateEmitterUpdateModule(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel) { FText ScriptName = VariablesPage->ModuleName; ScratchPadScriptViewModel->SetScriptName(ScriptName.IsEmptyOrWhitespace() ? VariablesPage->CreateNewModuleName() : ScriptName); UNiagaraDataChannel* Channel = AssetPage->GetDataChannel(); UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph(); if (Channel && Graph) { const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema(); UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph); UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph); Graph->RemoveNode(MapSetNode); UNiagaraNodeInput* InputNode = Utilities::FindSingleNodeChecked<UNiagaraNodeInput>(Graph); UNiagaraNodeOutput* OutputNode = Utilities::FindSingleNodeChecked<UNiagaraNodeOutput>(Graph); // Call spawn function ENiagaraDataChanneSpawnModuleMode SpawnMode = AssetPage->Data->SpawnMode; if (UNiagaraNodeFunctionCall* SpawnFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName(SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? "SpawnConditional" : "SpawnDirect"), Graph)) { // connect base pins of the function call UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode); SpawnFunction->AutowireNewNode(DIPin); GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), SpawnFunction->GetInputPin(0)); GraphSchema->TryCreateConnection(SpawnFunction->GetOutputPin(0), OutputNode->GetInputPin(0)); Utilities::SetDefaultBinding(Graph, DIPin->PinName, FName("Emitter.SpawnDataChannel")); // Add module inputs if (UEdGraphPin* EnableInput = SpawnFunction->FindPin(FName("Enable"), EGPD_Input)) { UEdGraphPin* EnablePin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName("Spawn Enabled"), MapGetNode); Utilities::SetDefaultValue(Graph, EnablePin->PinName, FNiagaraTypeDefinition::GetBoolDef(), true); Utilities::SetTooltip(Graph, EnablePin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), EnableInput->PinName)]); GraphSchema->TryCreateConnection(EnablePin, EnableInput); } if (UEdGraphPin* EmitterIDInput = SpawnFunction->FindPin(FName("Emitter ID"), EGPD_Input)) { UEdGraphPin* EmitterIDPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), FName("Emitter ID"), MapGetNode); GraphSchema->TryCreateConnection(EmitterIDInput, EmitterIDPin); Utilities::SetDefaultBinding(Graph, EmitterIDPin->PinName, SYS_PARAM_ENGINE_EMITTER_ID.GetName()); Utilities::SetTooltip(Graph, EmitterIDPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), EmitterIDInput->PinName)]); } if (UEdGraphPin* ModeInput = SpawnFunction->FindPin(FName("Mode"), EGPD_Input)) { UEdGraphPin* SpawnModePin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(StaticEnum<ENDIDataChannelSpawnMode>()), FName("Spawn Mode"), MapGetNode); GraphSchema->TryCreateConnection(ModeInput, SpawnModePin); Utilities::SetTooltip(Graph, SpawnModePin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition(StaticEnum<ENDIDataChannelSpawnMode>()), ModeInput->PinName)]); } if (UEdGraphPin* OperatorInput = SpawnFunction->FindPin(FName("Operator"), EGPD_Input)) { UEdGraphPin* OperatorPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(StaticEnum<ENiagaraConditionalOperator>()), FName("Comparison Operator"), MapGetNode); GraphSchema->TryCreateConnection(OperatorInput, OperatorPin); Utilities::SetTooltip(Graph, OperatorPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition(StaticEnum<ENiagaraConditionalOperator>()), OperatorInput->PinName)]); } if (UEdGraphPin* MinInput = SpawnFunction->FindPin(FName(SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? "Min Spawn Count" : "ClampMin"), EGPD_Input)) { UEdGraphPin* SpawnMinPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Min Count"), MapGetNode); Utilities::SetTooltip(Graph, SpawnMinPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), MinInput->PinName)]); int32 Default = SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? 1 : -1;//Default to -1 for spawn direct as this is a clamp. aka, no clamp by default. Utilities::SetDefaultValue(Graph, SpawnMinPin->PinName, FNiagaraTypeDefinition::GetIntDef(), Default); if (AssetPage->Data->bModifySpawnCountByScalability) { // Multiply by emitter scalability if (UNiagaraNodeFunctionCall* ScaleSpawnNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Spawn/ScaleBurstSpawnCount.ScaleBurstSpawnCount")), Graph)) { GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), ScaleSpawnNode->FindPin(FName("ParamMap"), EGPD_Input)); GraphSchema->TryCreateConnection(SpawnMinPin, ScaleSpawnNode->FindPin(FName("SpawnCount"), EGPD_Input)); GraphSchema->TryCreateConnection(MinInput, ScaleSpawnNode->GetOutputPin(0)); } } else { GraphSchema->TryCreateConnection(MinInput, SpawnMinPin); } } if (UEdGraphPin* MaxInput = SpawnFunction->FindPin(FName(SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? "Max Spawn Count" : "ClampMax"), EGPD_Input)) { UEdGraphPin* SpawnMaxPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Max Count"), MapGetNode); Utilities::SetTooltip(Graph, SpawnMaxPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), MaxInput->PinName)]); int32 Default = SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? 1 : -1;//Default to -1 for spawn direct as this is a clamp. aka, no clamp by default. Utilities::SetDefaultValue(Graph, SpawnMaxPin->PinName, FNiagaraTypeDefinition::GetIntDef(), Default); if (AssetPage->Data->bModifySpawnCountByScalability) { // Multiply by emitter scalability if (UNiagaraNodeFunctionCall* ScaleSpawnNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Spawn/ScaleBurstSpawnCount.ScaleBurstSpawnCount")), Graph)) { GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), ScaleSpawnNode->FindPin(FName("ParamMap"), EGPD_Input)); GraphSchema->TryCreateConnection(SpawnMaxPin, ScaleSpawnNode->FindPin(FName("SpawnCount"), EGPD_Input)); GraphSchema->TryCreateConnection(MaxInput, ScaleSpawnNode->GetOutputPin(0)); } } else { GraphSchema->TryCreateConnection(MaxInput, SpawnMaxPin); } } if (SpawnMode == ENiagaraDataChanneSpawnModuleMode::DirectSpawn) { if (UEdGraphPin* ScaleMinInput = SpawnFunction->FindPin(FName("RandomScaleMin"), EGPD_Input)) { UEdGraphPin* ScaleMinPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetFloatDef(), FName("Random Scale Min"), MapGetNode); Utilities::SetDefaultValue(Graph, ScaleMinPin->PinName, FNiagaraTypeDefinition::GetFloatDef(), 1.0f); Utilities::SetTooltip(Graph, ScaleMinPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), ScaleMinInput->PinName)]); GraphSchema->TryCreateConnection(ScaleMinInput, ScaleMinPin); } if (UEdGraphPin* ScaleMaxInput = SpawnFunction->FindPin(FName("RandomScaleMax"), EGPD_Input)) { UEdGraphPin* ScaleMaxPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetFloatDef(), FName("Random Scale Max"), MapGetNode); Utilities::SetDefaultValue(Graph, ScaleMaxPin->PinName, FNiagaraTypeDefinition::GetFloatDef(), 1.0f); Utilities::SetTooltip(Graph, ScaleMaxPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), ScaleMaxInput->PinName)]); GraphSchema->TryCreateConnection(ScaleMaxInput, ScaleMaxPin); } // Encode spawn direct condition variable if (ConditionPage->ConditionVariables.Num() == 1) { for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables()) { if (ConditionPage->ConditionVariables.Contains(Var.Version)) { const static FName VarNameSpecifierKey(TEXT("VarName")); const static FName VarTypeSpecifierKey(TEXT("VarType")); FString TypeStr; UScriptStruct* TypeStruct = FNiagaraTypeDefinition::StaticStruct(); FNiagaraTypeDefinition TypeDef = FNiagaraTypeDefinition::GetIntDef(); TypeStruct->ExportText(TypeStr, &TypeDef, nullptr, nullptr, PPF_None, nullptr); SpawnFunction->SetFunctionSpecifier(VarNameSpecifierKey, Var.GetName()); SpawnFunction->SetFunctionSpecifier(VarTypeSpecifierKey, *TypeStr); break; } } } } if (SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn) { for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables()) { if (!ConditionPage->ConditionVariables.Contains(Var.Version)) { continue; } FNiagaraTypeDefinition SwcType = Var.GetType(); if (SwcType.IsEnum() == false) { SwcType = FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct())); } FNiagaraVariable SWCVar(SwcType, Var.GetName()); UEdGraphPin* ConditionParamPin = SpawnFunction->AddParameterPin(SWCVar, EGPD_Input); // add matching node on map get and connect them UEdGraphPin* SetVarPin = Utilities::AddReadParameterPin(SwcType, FName(TEXT("Module.") + Var.GetName().ToString() + " Condition"), MapGetNode); if (ConditionParamPin && SetVarPin) { if (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData) { // transform position if necessary if (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph)) { GraphSchema->TryCreateConnection(ConditionParamPin, TransformNode->FindPin(FName("Position"), EGPD_Output)); GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Input)); TransformNode->FindPin(FName("Source Space"), EGPD_Input)->DefaultValue = TEXT("Simulation"); TransformNode->FindPin(FName("Destination Space"), EGPD_Input)->DefaultValue = TEXT("World"); } } else { GraphSchema->TryCreateConnection(ConditionParamPin, SetVarPin); } } } } } FNiagaraStackGraphUtilities::RelayoutGraph(*Graph); ScratchPadScriptViewModel->ApplyChanges(); } } void GenerateParticleSpawnModule(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel) { ScratchPadScriptViewModel->SetScriptName(LOCTEXT("SpawnParticleModuleName", "Init Particle From NDC")); UNiagaraDataChannel* Channel = AssetPage->GetDataChannel(); UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph(); if (Channel && Graph) { const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema(); UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph); UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph); // Call read functions UNiagaraNodeFunctionCall* SpawnDataFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("GetNDCSpawnData"), Graph); UNiagaraNodeFunctionCall* ReadFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("Read"), Graph); if (SpawnDataFunction && ReadFunction) { // Add module inputs UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode); SpawnDataFunction->AutowireNewNode(DIPin); ReadFunction->AutowireNewNode(DIPin); Utilities::SetDefaultBinding(Graph, DIPin->PinName, FName("Emitter.SpawnDataChannel")); if (UEdGraphPin* EmitterIDInput = SpawnDataFunction->FindPin(FName("Emitter ID"), EGPD_Input)) { UEdGraphPin* EmitterIDPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), FName("Emitter ID"), MapGetNode); GraphSchema->TryCreateConnection(EmitterIDInput, EmitterIDPin); Utilities::SetDefaultBinding(Graph, EmitterIDPin->PinName, SYS_PARAM_ENGINE_EMITTER_ID.GetName()); } // create and connect exec index node UNiagaraNodeOp* ExecIndexNode = Utilities::CreateOpNode(FName("Util::ExecIndex"), Graph); if (UEdGraphPin* EmitterIDInput = SpawnDataFunction->FindPin(FName("Spawned Particle Exec Index"), EGPD_Input)) { GraphSchema->TryCreateConnection(EmitterIDInput, ExecIndexNode->Pins[0]); } // connect index pins GraphSchema->TryCreateConnection(SpawnDataFunction->GetOutputPin(0), ReadFunction->GetInputPin(1)); // create and connect read success output pin UEdGraphPin* SuccessVarPin = Utilities::AddWriteParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName(VariablesPage->GetTargetNamespace() + ".ReadSuccess"), MapSetNode); UEdGraphPin* SuccessOutPin = ReadFunction->GetOutputPin(0); if (SuccessOutPin && SuccessOutPin->GetName() == TEXT("Success")) { GraphSchema->TryCreateConnection(SuccessOutPin, SuccessVarPin); } // add channel variable pins to read node for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables()) { if (!VariablesPage->VariablesToProcess.Contains(Var.Version)) { continue; } FNiagaraTypeDefinition SwcType = Var.GetType(); if (SwcType.IsEnum() == false) { SwcType = FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct())); } FNiagaraVariable SWCVar(SwcType, Var.GetName()); UEdGraphPin* ReadParamPin = ReadFunction->AddParameterPin(SWCVar, EGPD_Output); // add matching node on map set and connect them UEdGraphPin* SetVarPin = Utilities::AddWriteParameterPin(SwcType, FName(VariablesPage->GetTargetNamespace() + TEXT(".") + Var.GetName().ToString()), MapSetNode); if (ReadParamPin && SetVarPin) { if (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData) { // transform position if necessary if (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph)) { GraphSchema->TryCreateConnection(ReadParamPin, TransformNode->FindPin(FName("Position"), EGPD_Input)); GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Output)); } } else { GraphSchema->TryCreateConnection(ReadParamPin, SetVarPin); } } } } FNiagaraStackGraphUtilities::RelayoutGraph(*Graph); ScratchPadScriptViewModel->ApplyChanges(); } } virtual bool UpdateModuleInputs(UNiagaraClipboardContent* NewModule, const TArray<const UNiagaraNodeFunctionCall*>& PreviousModules) override { if (UNiagaraDataChannelAsset* Channel = AssetPage->GetAsset()) { TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> FunctionInputs = NewModule->FunctionInputs; for (const UNiagaraClipboardFunctionInput* FunctionInput : FunctionInputs) { if (PreviousModules.Num() == 0 && FunctionInput->InputType == FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass())) { // set data interface module input if (UNiagaraDataInterfaceDataChannelRead* DataInterface = Cast<UNiagaraDataInterfaceDataChannelRead>(FunctionInput->Data)) { DataInterface->Channel = Channel; DataInterface->InitAccessContext(); DataInterface->bReadCurrentFrame = AssetPage->Data->bReadCurrentFrame; DataInterface->bUpdateSourceDataEveryTick = AssetPage->Data->bUpdateSourceDataEveryTick; } } } return true; } return false; } TSharedPtr<FSelectSpawnAssetPage> AssetPage; TSharedPtr<FSpawnConditionPage> ConditionPage; TSharedPtr<FSelectVariablesPage> VariablesPage; }
1252 Возвращает MakeShared<FSpawnNDCModel>()
```

<a id="sym-392592"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::FSelectVariablesPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 857 · function

```
DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::FSelectVariablesPage(FSelectSpawnAssetPage * InPreviousPage)
```

AST · строки 857–865

```
857 Инициализирует — : FSelectVariablesPageBase(InPreviousPage)
859 Вызывает SupportedNamespaces.Empty()
860 Вызывает SupportedNamespaces.Add(MakeShared<FString>("Particles"))
861 Вызывает SupportedNamespaces.Add(MakeShared<FString>("Particles.Module"))
862 Вызывает SupportedNamespaces.Add(MakeShared<FString>("Output.Module"))
863 Вызывает SupportedNamespaces.Add(MakeShared<FString>("Transient"))
864 Записывает в TargetNamespace значение SupportedNamespaces[0]
```

<a id="sym-392593"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::~FSelectVariablesPage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 867 · prototype

```
DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::~FSelectVariablesPage()
```

Явное объявление · строки 867–867

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392594"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::GetHeaderLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 869 · function

```
FText DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::GetHeaderLabel()
```

Возвращает результат LOCTEXT с аргументами "VariablesPageSpawnLabel", "Please select which variables should be read into particle attributes when spawning.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает LOCTEXT("VariablesPageSpawnLabel", "Please select which variables should be read into particle attributes when spawning.")
```

<a id="sym-392595"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::GetFormattedModuleName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 874 · function

```
FText DataChannel::CreateSpawnNDCModuleWizardModel::FSelectVariablesPage::GetFormattedModuleName(const FText & AssetName) const
```

AST · строки 874–877

```
876 Возвращает FText::Format(LOCTEXT("SpawnModuleNameFmt", "Spawn From {0}"), AssetName)
```

<a id="sym-392596"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::FSpawnNDCModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 882 · function

```
DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::FSpawnNDCModel()
```

AST · строки 882–890

```
884 Записывает в AssetPage значение MakeShared<FSelectSpawnAssetPage>()
885 Записывает в ConditionPage значение MakeShared<FSpawnConditionPage>(AssetPage.Get())
886 Записывает в VariablesPage значение MakeShared<FSelectVariablesPage>(AssetPage.Get())
887 Вызывает Pages.Add(AssetPage.ToSharedRef())
888 Вызывает Pages.Add(ConditionPage.ToSharedRef())
889 Вызывает Pages.Add(VariablesPage.ToSharedRef())
```

<a id="sym-392597"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::~FSpawnNDCModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 891 · prototype

```
DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::~FSpawnNDCModel()
```

Явное объявление · строки 891–891

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392598"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GetIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 893 · function

```
FName DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GetIdentifier() const
```

AST · строки 893–896

```
895 Возвращает "SpawnNDCWizardModel"
```

<a id="sym-392599"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GetModulesToCreate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 898 · function

```
TArray<FModuleCreationEntry> DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GetModulesToCreate(UNiagaraNodeOutput * ProvidedOutputNode,int32 ProvidedTargetIndex,TSharedPtr<FNiagaraSystemViewModel> SystemModel,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel)
```

AST · строки 898–913

```
900 Объявляет — TArray<FModuleCreationEntry> Result;
901 Если (UNiagaraScriptSource* EmitterGraphSource = Cast<UNiagaraScriptSource>(EmitterViewModel->GetEmitter().GetEmitterData()->GraphSource))
903   Объявляет — UNiagaraNodeOutput* SpawnScriptNode = EmitterGraphSource->NodeGraph->FindEquivalentOutputNode(ENiagaraScriptUsage::EmitterSpawnScript, FGuid());
904   Вызывает Result.Add({SpawnScriptNode, INDEX_NONE})
906 Вызывает Result.Add({ProvidedOutputNode, ProvidedTargetIndex})
907 Если (UNiagaraScriptSource* EmitterGraphSource = Cast<UNiagaraScriptSource>(EmitterViewModel->GetEmitter().GetEmitterData()->GraphSource))
909   Объявляет — UNiagaraNodeOutput* SpawnScriptNode = EmitterGraphSource->NodeGraph->FindEquivalentOutputNode(ENiagaraScriptUsage::ParticleSpawnScript, FGuid());
910   Вызывает Result.Add({SpawnScriptNode, 1})
912 Возвращает Result
```

<a id="sym-392600"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateNewModuleContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 915 · function

```
void DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel,const TArray<const UNiagaraNodeFunctionCall * > & PreviousModules)
```

AST · строки 915–932

```
917 Если (PreviousModules.Num() == 0)
920   Вызывает GenerateEmitterSpawnModule(ScratchPadScriptViewModel)
922 Если (PreviousModules.Num() == 1)
925   Вызывает GenerateEmitterUpdateModule(ScratchPadScriptViewModel)
927 Иначе
927   Если (PreviousModules.Num() == 2)
930     Вызывает GenerateParticleSpawnModule(ScratchPadScriptViewModel)
```

<a id="sym-392601"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateEmitterSpawnModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 934 · function

```
void DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateEmitterSpawnModule(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel)
```

AST · строки 934–952

```
936 Вызывает ScratchPadScriptViewModel->SetScriptName(FText::FromString("Init data channel"))
938 Объявляет — UNiagaraDataChannel* Channel = AssetPage->GetDataChannel();
939 Объявляет — UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph();
940 Если (Channel && Graph)
942   Объявляет — const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema();
943   Объявляет — UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph);
944   Объявляет — UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph);
945   Объявляет — UEdGraphPin* DIInputPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode);
946   Объявляет — UEdGraphPin* DIVarPin = Utilities::AddWriteParameterPin(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("Emitter.SpawnDataChannel"), MapSetNode);
947   Вызывает GraphSchema->TryCreateConnection(DIInputPin, DIVarPin)
949   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*Graph)
950   Вызывает ScratchPadScriptViewModel->ApplyChanges()
```

<a id="sym-392602"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateEmitterUpdateModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 954 · function

```
void DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateEmitterUpdateModule(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel)
```

AST · строки 954–1131

```
956 Объявляет — FText ScriptName = VariablesPage->ModuleName;
957 Вызывает ScratchPadScriptViewModel->SetScriptName(ScriptName.IsEmptyOrWhitespace() ? VariablesPage->CreateNewModuleName() : ScriptName)
959 Объявляет — UNiagaraDataChannel* Channel = AssetPage->GetDataChannel();
960 Объявляет — UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph();
961 Если (Channel && Graph)
963   Объявляет — const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema();
964   Объявляет — UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph);
965   Объявляет — UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph);
966   Вызывает Graph->RemoveNode(MapSetNode)
967   Объявляет — UNiagaraNodeInput* InputNode = Utilities::FindSingleNodeChecked<UNiagaraNodeInput>(Graph);
968   Объявляет — UNiagaraNodeOutput* OutputNode = Utilities::FindSingleNodeChecked<UNiagaraNodeOutput>(Graph);
971   Объявляет — ENiagaraDataChanneSpawnModuleMode SpawnMode = AssetPage->Data->SpawnMode;
972   Если (UNiagaraNodeFunctionCall* SpawnFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName(SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? "SpawnConditional" : "SpawnDirect"), Graph))
975     Объявляет — UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode);
976     Вызывает SpawnFunction->AutowireNewNode(DIPin)
977     Вызывает GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), SpawnFunction->GetInputPin(0))
978     Вызывает GraphSchema->TryCreateConnection(SpawnFunction->GetOutputPin(0), OutputNode->GetInputPin(0))
979     Вызывает Utilities::SetDefaultBinding(Graph, DIPin->PinName, FName("Emitter.SpawnDataChannel"))
982     Если (UEdGraphPin* EnableInput = SpawnFunction->FindPin(FName("Enable"), EGPD_Input))
984       Объявляет — UEdGraphPin* EnablePin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName("Spawn Enabled"), MapGetNode);
985       Вызывает Utilities::SetDefaultValue(Graph, EnablePin->PinName, FNiagaraTypeDefinition::GetBoolDef(), true)
986       Вызывает Utilities::SetTooltip(Graph, EnablePin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), EnableInput->PinName)])
987       Вызывает GraphSchema->TryCreateConnection(EnablePin, EnableInput)
989     Если (UEdGraphPin* EmitterIDInput = SpawnFunction->FindPin(FName("Emitter ID"), EGPD_Input))
991       Объявляет — UEdGraphPin* EmitterIDPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), FName("Emitter ID"), MapGetNode);
992       Вызывает GraphSchema->TryCreateConnection(EmitterIDInput, EmitterIDPin)
993       Вызывает Utilities::SetDefaultBinding(Graph, EmitterIDPin->PinName, SYS_PARAM_ENGINE_EMITTER_ID.GetName())
994       Вызывает Utilities::SetTooltip(Graph, EmitterIDPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), EmitterIDInput->PinName)])
996     Если (UEdGraphPin* ModeInput = SpawnFunction->FindPin(FName("Mode"), EGPD_Input))
998       Объявляет — UEdGraphPin* SpawnModePin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(StaticEnum<ENDIDataChannelSpawnMode>()), FName("Spawn Mode"), MapGetNode);
999       Вызывает GraphSchema->TryCreateConnection(ModeInput, SpawnModePin)
1000       Вызывает Utilities::SetTooltip(Graph, SpawnModePin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition(StaticEnum<ENDIDataChannelSpawnMode>()), ModeInput->PinName)])
1002     Если (UEdGraphPin* OperatorInput = SpawnFunction->FindPin(FName("Operator"), EGPD_Input))
1004       Объявляет — UEdGraphPin* OperatorPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(StaticEnum<ENiagaraConditionalOperator>()), FName("Comparison Operator"), MapGetNode);
1005       Вызывает GraphSchema->TryCreateConnection(OperatorInput, OperatorPin)
1006       Вызывает Utilities::SetTooltip(Graph, OperatorPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition(StaticEnum<ENiagaraConditionalOperator>()), OperatorInput->PinName)])
1008     Если (UEdGraphPin* MinInput = SpawnFunction->FindPin(FName(SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? "Min Spawn Count" : "ClampMin"), EGPD_Input))
1010       Объявляет — UEdGraphPin* SpawnMinPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Min Count"), MapGetNode);
1011       Вызывает Utilities::SetTooltip(Graph, SpawnMinPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), MinInput->PinName)])
1012       Объявляет — int32 Default = SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? 1 : -1;
1013       Вызывает Utilities::SetDefaultValue(Graph, SpawnMinPin->PinName, FNiagaraTypeDefinition::GetIntDef(), Default)
1014       Если (AssetPage->Data->bModifySpawnCountByScalability)
1017         Если (UNiagaraNodeFunctionCall* ScaleSpawnNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Spawn/ScaleBurstSpawnCount.ScaleBurstSpawnCount")), Graph))
1019           Вызывает GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), ScaleSpawnNode->FindPin(FName("ParamMap"), EGPD_Input))
1020           Вызывает GraphSchema->TryCreateConnection(SpawnMinPin, ScaleSpawnNode->FindPin(FName("SpawnCount"), EGPD_Input))
1021           Вызывает GraphSchema->TryCreateConnection(MinInput, ScaleSpawnNode->GetOutputPin(0))
1024       Иначе
1026         Вызывает GraphSchema->TryCreateConnection(MinInput, SpawnMinPin)
1029     Если (UEdGraphPin* MaxInput = SpawnFunction->FindPin(FName(SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? "Max Spawn Count" : "ClampMax"), EGPD_Input))
1031       Объявляет — UEdGraphPin* SpawnMaxPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetIntDef(), FName("Max Count"), MapGetNode);
1032       Вызывает Utilities::SetTooltip(Graph, SpawnMaxPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), MaxInput->PinName)])
1033       Объявляет — int32 Default = SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn ? 1 : -1;
1034       Вызывает Utilities::SetDefaultValue(Graph, SpawnMaxPin->PinName, FNiagaraTypeDefinition::GetIntDef(), Default)
1035       Если (AssetPage->Data->bModifySpawnCountByScalability)
1038         Если (UNiagaraNodeFunctionCall* ScaleSpawnNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Spawn/ScaleBurstSpawnCount.ScaleBurstSpawnCount")), Graph))
1040           Вызывает GraphSchema->TryCreateConnection(InputNode->GetOutputPin(0), ScaleSpawnNode->FindPin(FName("ParamMap"), EGPD_Input))
1041           Вызывает GraphSchema->TryCreateConnection(SpawnMaxPin, ScaleSpawnNode->FindPin(FName("SpawnCount"), EGPD_Input))
1042           Вызывает GraphSchema->TryCreateConnection(MaxInput, ScaleSpawnNode->GetOutputPin(0))
1045       Иначе
1047         Вызывает GraphSchema->TryCreateConnection(MaxInput, SpawnMaxPin)
1050     Если (SpawnMode == ENiagaraDataChanneSpawnModuleMode::DirectSpawn)
1052       Если (UEdGraphPin* ScaleMinInput = SpawnFunction->FindPin(FName("RandomScaleMin"), EGPD_Input))
1054         Объявляет — UEdGraphPin* ScaleMinPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetFloatDef(), FName("Random Scale Min"), MapGetNode);
1055         Вызывает Utilities::SetDefaultValue(Graph, ScaleMinPin->PinName, FNiagaraTypeDefinition::GetFloatDef(), 1.0f)
1056         Вызывает Utilities::SetTooltip(Graph, ScaleMinPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), ScaleMinInput->PinName)])
1057         Вызывает GraphSchema->TryCreateConnection(ScaleMinInput, ScaleMinPin)
1059       Если (UEdGraphPin* ScaleMaxInput = SpawnFunction->FindPin(FName("RandomScaleMax"), EGPD_Input))
1061         Объявляет — UEdGraphPin* ScaleMaxPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition::GetFloatDef(), FName("Random Scale Max"), MapGetNode);
1062         Вызывает Utilities::SetDefaultValue(Graph, ScaleMaxPin->PinName, FNiagaraTypeDefinition::GetFloatDef(), 1.0f)
1063         Вызывает Utilities::SetTooltip(Graph, ScaleMaxPin->PinName, SpawnFunction->Signature.InputDescriptions[FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), ScaleMaxInput->PinName)])
1064         Вызывает GraphSchema->TryCreateConnection(ScaleMaxInput, ScaleMaxPin)
1068       Если (ConditionPage->ConditionVariables.Num() == 1)
1070         Перебор — for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables())
1072           Если (ConditionPage->ConditionVariables.Contains(Var.Version))
1074             Объявляет — const static FName VarNameSpecifierKey(TEXT("VarName"));
1075             Объявляет — const static FName VarTypeSpecifierKey(TEXT("VarType"));
1076             Объявляет — FString TypeStr;
1077             Объявляет — UScriptStruct* TypeStruct = FNiagaraTypeDefinition::StaticStruct();
1078             Объявляет — FNiagaraTypeDefinition TypeDef = FNiagaraTypeDefinition::GetIntDef();
1079             Вызывает TypeStruct->ExportText(TypeStr, &TypeDef, nullptr, nullptr, PPF_None, nullptr)
1080             Вызывает SpawnFunction->SetFunctionSpecifier(VarNameSpecifierKey, Var.GetName())
1081             Вызывает SpawnFunction->SetFunctionSpecifier(VarTypeSpecifierKey, *TypeStr)
1082             Выходит из ближайшего цикла или switch — break;
1088     Если (SpawnMode == ENiagaraDataChanneSpawnModuleMode::ConditionalSpawn)
1090       Перебор — for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables())
1092         Если (!ConditionPage->ConditionVariables.Contains(Var.Version))
1094           Переходит к следующей итерации — continue;
1096         Объявляет — FNiagaraTypeDefinition SwcType = Var.GetType();
1097         Если (SwcType.IsEnum() == false)
1099           Записывает в SwcType значение FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct()))
1101         Объявляет — FNiagaraVariable SWCVar(SwcType, Var.GetName());
1102         Объявляет — UEdGraphPin* ConditionParamPin = SpawnFunction->AddParameterPin(SWCVar, EGPD_Input);
1105         Объявляет — UEdGraphPin* SetVarPin = Utilities::AddReadParameterPin(SwcType, FName(TEXT("Module.") + Var.GetName().ToString() + " Condition"), MapGetNode);
1106         Если (ConditionParamPin && SetVarPin)
1108           Если (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData)
1111             Если (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph))
1113               Вызывает GraphSchema->TryCreateConnection(ConditionParamPin, TransformNode->FindPin(FName("Position"), EGPD_Output))
1114               Вызывает GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Input))
1115               Записывает в TransformNode->FindPin(FName("Source Space"), EGPD_Input)->DefaultValue значение TEXT("Simulation")
1116               Записывает в TransformNode->FindPin(FName("Destination Space"), EGPD_Input)->DefaultValue значение TEXT("World")
1119           Иначе
1121             Вызывает GraphSchema->TryCreateConnection(ConditionParamPin, SetVarPin)
1128   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*Graph)
1129   Вызывает ScratchPadScriptViewModel->ApplyChanges()
```

<a id="sym-392603"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateParticleSpawnModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 1133 · function

```
void DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::GenerateParticleSpawnModule(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel)
```

AST · строки 1133–1221

```
1135 Вызывает ScratchPadScriptViewModel->SetScriptName(LOCTEXT("SpawnParticleModuleName", "Init Particle From NDC"))
1137 Объявляет — UNiagaraDataChannel* Channel = AssetPage->GetDataChannel();
1138 Объявляет — UNiagaraGraph* Graph = ScratchPadScriptViewModel->GetGraphViewModel()->GetGraph();
1139 Если (Channel && Graph)
1141   Объявляет — const UEdGraphSchema_Niagara* GraphSchema = Graph->GetNiagaraSchema();
1142   Объявляет — UNiagaraNodeParameterMapGet* MapGetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapGet>(Graph);
1143   Объявляет — UNiagaraNodeParameterMapSet* MapSetNode = Utilities::FindSingleNodeChecked<UNiagaraNodeParameterMapSet>(Graph);
1146   Объявляет — UNiagaraNodeFunctionCall* SpawnDataFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("GetNDCSpawnData"), Graph);
1147   Объявляет — UNiagaraNodeFunctionCall* ReadFunction = Utilities::CreateDataInterfaceFunctionNode(UNiagaraDataInterfaceDataChannelRead::StaticClass(), FName("Read"), Graph);
1148   Если (SpawnDataFunction && ReadFunction)
1151     Объявляет — UEdGraphPin* DIPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), FName("Data Channel"), MapGetNode);
1152     Вызывает SpawnDataFunction->AutowireNewNode(DIPin)
1153     Вызывает ReadFunction->AutowireNewNode(DIPin)
1154     Вызывает Utilities::SetDefaultBinding(Graph, DIPin->PinName, FName("Emitter.SpawnDataChannel"))
1156     Если (UEdGraphPin* EmitterIDInput = SpawnDataFunction->FindPin(FName("Emitter ID"), EGPD_Input))
1158       Объявляет — UEdGraphPin* EmitterIDPin = Utilities::AddReadParameterPin(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), FName("Emitter ID"), MapGetNode);
1159       Вызывает GraphSchema->TryCreateConnection(EmitterIDInput, EmitterIDPin)
1160       Вызывает Utilities::SetDefaultBinding(Graph, EmitterIDPin->PinName, SYS_PARAM_ENGINE_EMITTER_ID.GetName())
1164     Объявляет — UNiagaraNodeOp* ExecIndexNode = Utilities::CreateOpNode(FName("Util::ExecIndex"), Graph);
1165     Если (UEdGraphPin* EmitterIDInput = SpawnDataFunction->FindPin(FName("Spawned Particle Exec Index"), EGPD_Input))
1167       Вызывает GraphSchema->TryCreateConnection(EmitterIDInput, ExecIndexNode->Pins[0])
1171     Вызывает GraphSchema->TryCreateConnection(SpawnDataFunction->GetOutputPin(0), ReadFunction->GetInputPin(1))
1174     Объявляет — UEdGraphPin* SuccessVarPin = Utilities::AddWriteParameterPin(FNiagaraTypeDefinition::GetBoolDef(), FName(VariablesPage->GetTargetNamespace() + ".ReadSuccess"), MapSetNode);
1175     Объявляет — UEdGraphPin* SuccessOutPin = ReadFunction->GetOutputPin(0);
1176     Если (SuccessOutPin && SuccessOutPin->GetName() == TEXT("Success"))
1178       Вызывает GraphSchema->TryCreateConnection(SuccessOutPin, SuccessVarPin)
1182     Перебор — for (const FNiagaraDataChannelVariable& Var : Channel->GetVariables())
1184       Если (!VariablesPage->VariablesToProcess.Contains(Var.Version))
1186         Переходит к следующей итерации — continue;
1189       Объявляет — FNiagaraTypeDefinition SwcType = Var.GetType();
1190       Если (SwcType.IsEnum() == false)
1192         Записывает в SwcType значение FNiagaraTypeDefinition(FNiagaraTypeHelper::GetSWCStruct(Var.GetType().GetScriptStruct()))
1194       Объявляет — FNiagaraVariable SWCVar(SwcType, Var.GetName());
1195       Объявляет — UEdGraphPin* ReadParamPin = ReadFunction->AddParameterPin(SWCVar, EGPD_Output);
1198       Объявляет — UEdGraphPin* SetVarPin = Utilities::AddWriteParameterPin(SwcType, FName(VariablesPage->GetTargetNamespace() + TEXT(".") + Var.GetName().ToString()), MapSetNode);
1199       Если (ReadParamPin && SetVarPin)
1201         Если (SwcType == FNiagaraTypeDefinition::GetPositionDef() && AssetPage->Data->bAutoTransformPositionData)
1204           Если (UNiagaraNodeFunctionCall* TransformNode = Utilities::CreateFunctionCallNode(LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Functions/Localspace/TransformPosition.TransformPosition")), Graph))
1206             Вызывает GraphSchema->TryCreateConnection(ReadParamPin, TransformNode->FindPin(FName("Position"), EGPD_Input))
1207             Вызывает GraphSchema->TryCreateConnection(SetVarPin, TransformNode->FindPin(FName("Position"), EGPD_Output))
1210         Иначе
1212           Вызывает GraphSchema->TryCreateConnection(ReadParamPin, SetVarPin)
1218   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*Graph)
1219   Вызывает ScratchPadScriptViewModel->ApplyChanges()
```

<a id="sym-392604"></a>

## DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::UpdateModuleInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 1223 · function

```
bool DataChannel::CreateSpawnNDCModuleWizardModel::FSpawnNDCModel::UpdateModuleInputs(UNiagaraClipboardContent * NewModule,const TArray<const UNiagaraNodeFunctionCall * > & PreviousModules)
```

AST · строки 1223–1245

```
1225 Если (UNiagaraDataChannelAsset* Channel = AssetPage->GetAsset())
1227   Объявляет — TArray<TObjectPtr<const UNiagaraClipboardFunctionInput>> FunctionInputs = NewModule->FunctionInputs;
1228   Перебор — for (const UNiagaraClipboardFunctionInput* FunctionInput : FunctionInputs)
1230     Если (PreviousModules.Num() == 0 && FunctionInput->InputType == FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()))
1233       Если (UNiagaraDataInterfaceDataChannelRead* DataInterface = Cast<UNiagaraDataInterfaceDataChannelRead>(FunctionInput->Data))
1235         Записывает в DataInterface->Channel значение Channel
1236         Вызывает DataInterface->InitAccessContext()
1237         Записывает в DataInterface->bReadCurrentFrame значение AssetPage->Data->bReadCurrentFrame
1238         Записывает в DataInterface->bUpdateSourceDataEveryTick значение AssetPage->Data->bUpdateSourceDataEveryTick
1242   Возвращает true
1244 Возвращает false
```

<a id="sym-392605"></a>

## DataChannel::CreateNDCWizardGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 1255 · function

```
TSharedRef<FModuleWizardGenerator> DataChannel::CreateNDCWizardGenerator()
```

AST · строки 1255–1291

```
1257 Операция — class NDCWizardGenerator : public FModuleWizardGenerator { public: virtual TArray<FAction> CreateWizardActions(ENiagaraScriptUsage Usage) override { TArray<FAction> WizardActions; FAction& ReadAction = WizardActions.AddDefaulted_GetRef(); ReadAction.DisplayName = LOCTEXT("NewReadNDCModuleName", "Read From Data Channel..."); ReadAction.Description = LOCTEXT("NewReadNDCModuleDescription", "Description: Create a new scratch pad module to read attributes from a data channel"); ReadAction.Keywords = LOCTEXT("NewReadNDCModuleKeywords", "ndc reader datachannel get external"); ReadAction.WizardModel = CreateReadNDCModuleWizardModel(); FAction& WriteAction = WizardActions.AddDefaulted_GetRef(); WriteAction.DisplayName = LOCTEXT("NewWriteNDCModuleName", "Write To Data Channel..."); WriteAction.Description = LOCTEXT("NewWriteNDCModuleDescription", "Description: Create a new scratch pad module to write attributes to a data channel"); WriteAction.Keywords = LOCTEXT("NewWriteNDCModuleKeywords", "ndc writer datachannel save append external"); WriteAction.WizardModel = CreateWriteNDCModuleWizardModel(); if (Usage == ENiagaraScriptUsage::EmitterUpdateScript) { FAction& SpawnAction = WizardActions.AddDefaulted_GetRef(); SpawnAction.DisplayName = LOCTEXT("NewSpawnNDCModuleName", "Spawn From Data Channel..."); SpawnAction.Description = LOCTEXT("NewSpawnNDCModuleDescription", "Description: Create a new scratch pad module to spawn particles from data channel entries. Every time an entry is added to the data channel, it will burst spawn new particles."); SpawnAction.Keywords = LOCTEXT("NewSpawnNDCModuleKeywords", "ndc spawner datachannel particles burst external"); SpawnAction.WizardModel = CreateSpawnNDCModuleWizardModel(); } return WizardActions; } virtual ~NDCWizardGenerator() override = default; }
1290 Возвращает MakeShared<NDCWizardGenerator>()
```

<a id="sym-392606"></a>

## DataChannel::CreateNDCWizardGenerator::NDCWizardGenerator::CreateWizardActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 1260 · function

```
TArray<FAction> DataChannel::CreateNDCWizardGenerator::NDCWizardGenerator::CreateWizardActions(ENiagaraScriptUsage Usage)
```

AST · строки 1260–1286

```
1262 Объявляет — TArray<FAction> WizardActions;
1264 Объявляет — FAction& ReadAction = WizardActions.AddDefaulted_GetRef();
1265 Записывает в ReadAction.DisplayName значение LOCTEXT("NewReadNDCModuleName", "Read From Data Channel...")
1266 Записывает в ReadAction.Description значение LOCTEXT("NewReadNDCModuleDescription", "Description: Create a new scratch pad module to read attributes from a data channel")
1267 Записывает в ReadAction.Keywords значение LOCTEXT("NewReadNDCModuleKeywords", "ndc reader datachannel get external")
1268 Записывает в ReadAction.WizardModel значение CreateReadNDCModuleWizardModel()
1270 Объявляет — FAction& WriteAction = WizardActions.AddDefaulted_GetRef();
1271 Записывает в WriteAction.DisplayName значение LOCTEXT("NewWriteNDCModuleName", "Write To Data Channel...")
1272 Записывает в WriteAction.Description значение LOCTEXT("NewWriteNDCModuleDescription", "Description: Create a new scratch pad module to write attributes to a data channel")
1273 Записывает в WriteAction.Keywords значение LOCTEXT("NewWriteNDCModuleKeywords", "ndc writer datachannel save append external")
1274 Записывает в WriteAction.WizardModel значение CreateWriteNDCModuleWizardModel()
1276 Если (Usage == ENiagaraScriptUsage::EmitterUpdateScript)
1278   Объявляет — FAction& SpawnAction = WizardActions.AddDefaulted_GetRef();
1279   Записывает в SpawnAction.DisplayName значение LOCTEXT("NewSpawnNDCModuleName", "Spawn From Data Channel...")
1280   Записывает в SpawnAction.Description значение LOCTEXT("NewSpawnNDCModuleDescription", "Description: Create a new scratch pad module to spawn particles from data channel entries. Every time an entry is added to the data channel, it will burst spawn new particles.")
1281   Записывает в SpawnAction.Keywords значение LOCTEXT("NewSpawnNDCModuleKeywords", "ndc spawner datachannel particles burst external")
1282   Записывает в SpawnAction.WizardModel значение CreateSpawnNDCModuleWizardModel()
1285 Возвращает WizardActions
```

<a id="sym-392607"></a>

## DataChannel::CreateNDCWizardGenerator::NDCWizardGenerator::~NDCWizardGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.cpp, строка 1288 · prototype

```
DataChannel::CreateNDCWizardGenerator::NDCWizardGenerator::~NDCWizardGenerator()
```

Явное объявление · строки 1288–1288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392608"></a>

## UE::Niagara::Wizard::DataChannel::CreateReadNDCModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.h, строка 178 · prototype

```
TSharedRef<FModuleWizardModel> UE::Niagara::Wizard::DataChannel::CreateReadNDCModuleWizardModel()
```

[Разбор связанной реализации](symbols-0393.md#sym-392567)

<a id="sym-392609"></a>

## UE::Niagara::Wizard::DataChannel::CreateWriteNDCModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.h, строка 179 · prototype

```
TSharedRef<FModuleWizardModel> UE::Niagara::Wizard::DataChannel::CreateWriteNDCModuleWizardModel()
```

[Разбор связанной реализации](symbols-0393.md#sym-392579)

<a id="sym-392610"></a>

## UE::Niagara::Wizard::DataChannel::CreateSpawnNDCModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.h, строка 180 · prototype

```
TSharedRef<FModuleWizardModel> UE::Niagara::Wizard::DataChannel::CreateSpawnNDCModuleWizardModel()
```

[Разбор связанной реализации](symbols-0393.md#sym-392591)

<a id="sym-392611"></a>

## UE::Niagara::Wizard::DataChannel::CreateNDCWizardGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/DataChannel/NiagaraDataChannelWizard.h, строка 181 · prototype

```
TSharedRef<FModuleWizardGenerator> UE::Niagara::Wizard::DataChannel::CreateNDCWizardGenerator()
```

[Разбор связанной реализации](symbols-0393.md#sym-392605)

<a id="sym-392612"></a>

## INiagaraDistributionAdapter::~INiagaraDistributionAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 55 · prototype

```
INiagaraDistributionAdapter::~INiagaraDistributionAdapter()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-392613"></a>

## INiagaraDistributionAdapter::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 58 · prototype

```
bool INiagaraDistributionAdapter::IsValid() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392614"></a>

## INiagaraDistributionAdapter::GetNumChannels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 61 · prototype

```
int32 INiagaraDistributionAdapter::GetNumChannels() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392615"></a>

## INiagaraDistributionAdapter::GetChannelDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 64 · prototype

```
FText INiagaraDistributionAdapter::GetChannelDisplayName(int32 ChannelIndex) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392616"></a>

## INiagaraDistributionAdapter::GetChannelToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 67 · prototype

```
FText INiagaraDistributionAdapter::GetChannelToolTip(int32 ChannelIndex) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392617"></a>

## INiagaraDistributionAdapter::GetChannelColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 70 · prototype

```
FSlateColor INiagaraDistributionAdapter::GetChannelColor(int32 ChannelIndex) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392618"></a>

## INiagaraDistributionAdapter::GetSupportedDistributionModes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 73 · prototype

```
void INiagaraDistributionAdapter::GetSupportedDistributionModes(TArray<ENiagaraDistributionEditorMode> & OutSupportedModes) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392619"></a>

## INiagaraDistributionAdapter::GetDistributionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 76 · prototype

```
ENiagaraDistributionEditorMode INiagaraDistributionAdapter::GetDistributionMode() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392620"></a>

## INiagaraDistributionAdapter::SetDistributionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 79 · prototype

```
void INiagaraDistributionAdapter::SetDistributionMode(ENiagaraDistributionEditorMode InMode)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392621"></a>

## INiagaraDistributionAdapter::OnDistributionEditorModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 82 · prototype

```
FSimpleMulticastDelegate & INiagaraDistributionAdapter::OnDistributionEditorModeChanged()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392622"></a>

## INiagaraDistributionAdapter::GetWidgetCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 85 · prototype

```
FNiagaraInputParameterCustomization INiagaraDistributionAdapter::GetWidgetCustomization()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392623"></a>

## INiagaraDistributionAdapter::GetDisplayUnit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 88 · prototype

```
EUnit INiagaraDistributionAdapter::GetDisplayUnit()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392624"></a>

## INiagaraDistributionAdapter::GetConstantOrRangeValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 95 · prototype

```
float INiagaraDistributionAdapter::GetConstantOrRangeValue(int32 ChannelIndex,int32 ValueIndex) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392625"></a>

## INiagaraDistributionAdapter::SetConstantOrRangeValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 103 · prototype

```
void INiagaraDistributionAdapter::SetConstantOrRangeValue(int32 ChannelIndex,int32 ValueIndex,float InValue)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392626"></a>

## INiagaraDistributionAdapter::SetConstantOrRangeValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 110 · prototype

```
void INiagaraDistributionAdapter::SetConstantOrRangeValues(int32 ValueIndex,const TArray<float> & InValues)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392627"></a>

## INiagaraDistributionAdapter::GetArrayValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 113 · prototype

```
TConstArrayView<float> INiagaraDistributionAdapter::GetArrayValues() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392628"></a>

## INiagaraDistributionAdapter::SetArrayValues

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 115 · prototype

```
void INiagaraDistributionAdapter::SetArrayValues(TConstArrayView<float> EntryData)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392629"></a>

## INiagaraDistributionAdapter::GetExpressionTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 118 · prototype

```
FNiagaraTypeDefinition INiagaraDistributionAdapter::GetExpressionTypeDef() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392630"></a>

## INiagaraDistributionAdapter::GetExpressionRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 120 · prototype

```
struct:FInstancedStruct & INiagaraDistributionAdapter::GetExpressionRoot() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392631"></a>

## INiagaraDistributionAdapter::ExecuteTransaction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 122 · prototype

```
void INiagaraDistributionAdapter::ExecuteTransaction(FText TransactionText,TFunction<void ()> TransactionFunc)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392632"></a>

## INiagaraDistributionAdapter::GetBindingValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 125 · prototype

```
FNiagaraVariableBase INiagaraDistributionAdapter::GetBindingValue() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392633"></a>

## INiagaraDistributionAdapter::SetBindingValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 127 · prototype

```
void INiagaraDistributionAdapter::SetBindingValue(FNiagaraVariableBase Binding)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392634"></a>

## INiagaraDistributionAdapter::GetAvailableBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 129 · prototype

```
TArray<FNiagaraVariableBase> INiagaraDistributionAdapter::GetAvailableBindings() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392635"></a>

## INiagaraDistributionAdapter::GetCurveValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 132 · prototype

```
const FRichCurve * INiagaraDistributionAdapter::GetCurveValue(int32 ChannelIndex) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392636"></a>

## INiagaraDistributionAdapter::GetCurveValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 135 · prototype

```
FRichCurve * INiagaraDistributionAdapter::GetCurveValue(int32 ChannelIndex)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392637"></a>

## INiagaraDistributionAdapter::NotifyCurveValueChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 138 · prototype

```
void INiagaraDistributionAdapter::NotifyCurveValueChangedExternally(int32 ChannelIndex)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392638"></a>

## INiagaraDistributionAdapter::SetCurveValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 141 · prototype

```
void INiagaraDistributionAdapter::SetCurveValue(int32 ChannelIndex,const FRichCurve & InValue,bool bShouldTransact=true)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392639"></a>

## INiagaraDistributionAdapter::AllowInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 144 · prototype

```
bool INiagaraDistributionAdapter::AllowInterpolationMode() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392640"></a>

## INiagaraDistributionAdapter::GetInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 146 · prototype

```
ENiagaraDistributionInterpolationMode INiagaraDistributionAdapter::GetInterpolationMode() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392641"></a>

## INiagaraDistributionAdapter::SetInterpolationMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 148 · prototype

```
void INiagaraDistributionAdapter::SetInterpolationMode(ENiagaraDistributionInterpolationMode Mode)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392642"></a>

## INiagaraDistributionAdapter::AllowAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 151 · prototype

```
bool INiagaraDistributionAdapter::AllowAddressMode() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392643"></a>

## INiagaraDistributionAdapter::GetAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 153 · prototype

```
ENiagaraDistributionAddressMode INiagaraDistributionAdapter::GetAddressMode() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392644"></a>

## INiagaraDistributionAdapter::SetAddressMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 155 · prototype

```
void INiagaraDistributionAdapter::SetAddressMode(ENiagaraDistributionAddressMode Mode)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392645"></a>

## INiagaraDistributionAdapter::AllowLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 158 · prototype

```
bool INiagaraDistributionAdapter::AllowLookupValueMode() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392646"></a>

## INiagaraDistributionAdapter::GetLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 160 · prototype

```
uint8 INiagaraDistributionAdapter::GetLookupValueMode() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392647"></a>

## INiagaraDistributionAdapter::SetLookupValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 162 · prototype

```
void INiagaraDistributionAdapter::SetLookupValueMode(uint8 Mode)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392648"></a>

## INiagaraDistributionAdapter::GetLookupValueModeEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 164 · prototype

```
const UEnum * INiagaraDistributionAdapter::GetLookupValueModeEnum() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392649"></a>

## INiagaraDistributionAdapter::BeginContinuousChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 167 · prototype

```
void INiagaraDistributionAdapter::BeginContinuousChange()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392650"></a>

## INiagaraDistributionAdapter::EndContinuousChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 170 · prototype

```
void INiagaraDistributionAdapter::EndContinuousChange()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392651"></a>

## INiagaraDistributionAdapter::CancelContinuousChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 173 · prototype

```
void INiagaraDistributionAdapter::CancelContinuousChange()
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392652"></a>

## INiagaraDistributionAdapter::OnDistributionValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 176 · prototype

```
FSimpleMulticastDelegate & INiagaraDistributionAdapter::OnDistributionValueChanged()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392653"></a>

## INiagaraDistributionAdapter::GetOwners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 179 · prototype

```
void INiagaraDistributionAdapter::GetOwners(TArray<UObject * > & OutOwners) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392654"></a>

## INiagaraDistributionAdapter::ModifyOwners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/INiagaraDistributionAdapter.h, строка 183 · prototype

```
void INiagaraDistributionAdapter::ModifyOwners()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-392655"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 11 · function

```
FText FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName(ENiagaraDistributionEditorMode InMode)
```

AST · строки 11–51

```
13 Выбор ветви — switch (InMode)
15   Ветка ENiagaraDistributionEditorMode::Array
16     Возвращает LOCTEXT("ArrayDisplayName", "Array")
17   Ветка ENiagaraDistributionEditorMode::Binding
18     Возвращает LOCTEXT("BindingDisplayName", "Binding")
19   Ветка ENiagaraDistributionEditorMode::Expression
20     Возвращает LOCTEXT("ExpressionDisplayName", "Expression")
21   Ветка ENiagaraDistributionEditorMode::Constant
22     Возвращает LOCTEXT("ConstantDisplayName", "Constant")
23   Ветка ENiagaraDistributionEditorMode::UniformConstant
24     Возвращает LOCTEXT("UniformContstantDisplayName", "Uniform Constant")
25   Ветка ENiagaraDistributionEditorMode::NonUniformConstant
26     Возвращает LOCTEXT("NonUniformConstantDisplayName", "Non-uniform Constant")
27   Ветка ENiagaraDistributionEditorMode::ColorConstant
28     Возвращает LOCTEXT("ColorConstantDisplayName", "Color Constant")
30   Ветка ENiagaraDistributionEditorMode::Range
31     Возвращает LOCTEXT("RangeDisplayName", "Range")
32   Ветка ENiagaraDistributionEditorMode::UniformRange
33     Возвращает LOCTEXT("UniformRangeDisplayName", "Uniform Range")
34   Ветка ENiagaraDistributionEditorMode::NonUniformRange
35     Возвращает LOCTEXT("NonUniformRangeDisplayName", "Non-uniform Range")
36   Ветка ENiagaraDistributionEditorMode::ColorRange
37     Возвращает LOCTEXT("ColorRangeDisplayName", "Color Range")
39   Ветка ENiagaraDistributionEditorMode::Curve
40     Возвращает LOCTEXT("CurveDisplayName", "Curve")
41   Ветка ENiagaraDistributionEditorMode::UniformCurve
42     Возвращает LOCTEXT("UniformCurveDisplayName", "Uniform Curve")
43   Ветка ENiagaraDistributionEditorMode::NonUniformCurve
44     Возвращает LOCTEXT("NonUniformCurveDisplayName", "Non-uniform Curve")
45   Ветка ENiagaraDistributionEditorMode::ColorGradient
46     Возвращает LOCTEXT("ColorGradientDisplayName", "Color Gradient")
48   Ветка default
49     Возвращает LOCTEXT("UnknownDisplayName", "Unknown")
```

<a id="sym-392656"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 53 · function

```
FText FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText(ENiagaraDistributionEditorMode InMode)
```

AST · строки 53–93

```
55 Выбор ветви — switch (InMode)
57   Ветка ENiagaraDistributionEditorMode::Array
58     Возвращает LOCTEXT("ArrayToolTip", "Value driven by an array of values.")
59   Ветка ENiagaraDistributionEditorMode::Binding
60     Возвращает LOCTEXT("BindingToolTip", "Value bound to an attribute.")
61   Ветка ENiagaraDistributionEditorMode::Expression
62     Возвращает LOCTEXT("ExpressionToolTip", "Value bound to a expression chain.")
63   Ветка ENiagaraDistributionEditorMode::Constant
64     Возвращает LOCTEXT("ConstantToolTip", "A constant single value.")
65   Ветка ENiagaraDistributionEditorMode::UniformConstant
66     Возвращает LOCTEXT("UniformContstantToolTip", "A constant value applied to all value components.")
67   Ветка ENiagaraDistributionEditorMode::NonUniformConstant
68     Возвращает LOCTEXT("NonUniformConstantToolTip", "Constant values which can be different for each value component.")
69   Ветка ENiagaraDistributionEditorMode::ColorConstant
70     Возвращает LOCTEXT("ColorConstantToolTip", "A constant color value.")
72   Ветка ENiagaraDistributionEditorMode::Range
73     Возвращает LOCTEXT("RangeToolTip", "A single min/max range.")
74   Ветка ENiagaraDistributionEditorMode::UniformRange
75     Возвращает LOCTEXT("UniformRangeToolTip", "A min/max range applied to all value components.")
76   Ветка ENiagaraDistributionEditorMode::NonUniformRange
77     Возвращает LOCTEXT("NonUniformRangeToolTip", "Min/max ranges which can be different for each value component.")
78   Ветка ENiagaraDistributionEditorMode::ColorRange
79     Возвращает LOCTEXT("ColorRangeToolTip", "A color min/max range.")
81   Ветка ENiagaraDistributionEditorMode::Curve
82     Возвращает LOCTEXT("CurveToolTip", "This value is driven by a curve.")
83   Ветка ENiagaraDistributionEditorMode::UniformCurve
84     Возвращает LOCTEXT("UniformCurveToolTip", "All components of this value are driven by the same curve.")
85   Ветка ENiagaraDistributionEditorMode::NonUniformCurve
86     Возвращает LOCTEXT("NonUniformCurveToolTip", "Each component of this value is driven by its own curve.")
87   Ветка ENiagaraDistributionEditorMode::ColorGradient
88     Возвращает LOCTEXT("ColorGradientToolTip", "This color value is driven by a gradient.")
90   Ветка default
91     Возвращает LOCTEXT("UnknownToolTip", "Unknown")
```

<a id="sym-392657"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToIconBrushName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 95 · function

```
FName FNiagaraDistributionEditorUtilities::DistributionModeToIconBrushName(ENiagaraDistributionEditorMode InMode)
```

AST · строки 95–132

```
97 Выбор ветви — switch (InMode)
99   Ветка ENiagaraDistributionEditorMode::Array
100     Возвращает "NiagaraEditor.DistributionEditor.Array"
101   Ветка ENiagaraDistributionEditorMode::Binding
102     Возвращает "NiagaraEditor.DistributionEditor.Binding"
103   Ветка ENiagaraDistributionEditorMode::Expression
104     Возвращает "NiagaraEditor.DistributionEditor.Binding"
105   Ветка ENiagaraDistributionEditorMode::Constant
106   Ветка ENiagaraDistributionEditorMode::UniformConstant
107     Возвращает "NiagaraEditor.DistributionEditor.UniformConstant"
108   Ветка ENiagaraDistributionEditorMode::NonUniformConstant
109     Возвращает "NiagaraEditor.DistributionEditor.NonUniformConstant"
110   Ветка ENiagaraDistributionEditorMode::ColorConstant
111     Возвращает "NiagaraEditor.DistributionEditor.ColorConstant"
113   Ветка ENiagaraDistributionEditorMode::Range
114   Ветка ENiagaraDistributionEditorMode::UniformRange
115     Возвращает "NiagaraEditor.DistributionEditor.UniformRange"
116   Ветка ENiagaraDistributionEditorMode::NonUniformRange
117     Возвращает "NiagaraEditor.DistributionEditor.NonUniformRange"
118   Ветка ENiagaraDistributionEditorMode::ColorRange
119     Возвращает "NiagaraEditor.DistributionEditor.ColorRange"
121   Ветка ENiagaraDistributionEditorMode::Curve
122   Ветка ENiagaraDistributionEditorMode::UniformCurve
123     Возвращает "NiagaraEditor.DistributionEditor.UniformCurve"
124   Ветка ENiagaraDistributionEditorMode::NonUniformCurve
125     Возвращает "NiagaraEditor.DistributionEditor.NonUniformCurve"
126   Ветка ENiagaraDistributionEditorMode::ColorGradient
127     Возвращает "NiagaraEditor.DistributionEditor.ColorGradient"
129   Ветка default
130     Возвращает NAME_None
```

<a id="sym-392658"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 134 · function

```
const FSlateBrush * FNiagaraDistributionEditorUtilities::DistributionModeToIconBrush(ENiagaraDistributionEditorMode InMode)
```

AST · строки 134–137

```
136 Возвращает FNiagaraEditorStyle::Get().GetBrush(DistributionModeToIconBrushName(InMode))
```

<a id="sym-392659"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 139 · function

```
FSlateIcon FNiagaraDistributionEditorUtilities::DistributionModeToIcon(ENiagaraDistributionEditorMode InMode)
```

AST · строки 139–142

```
141 Возвращает FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), DistributionModeToIconBrushName(InMode))
```

<a id="sym-392660"></a>

## FNiagaraDistributionEditorUtilities::IsArray

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 144 · function

```
bool FNiagaraDistributionEditorUtilities::IsArray(ENiagaraDistributionEditorMode InMode)
```

Результат определяет оператор == для левого операнда InMode и правого операнда ENiagaraDistributionEditorMode::Array.

AST · строки 144–148

```
146 Возвращает InMode == ENiagaraDistributionEditorMode::Array
```

<a id="sym-392661"></a>

## FNiagaraDistributionEditorUtilities::IsBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 150 · function

```
bool FNiagaraDistributionEditorUtilities::IsBinding(ENiagaraDistributionEditorMode InMode)
```

Результат определяет оператор == для левого операнда InMode и правого операнда ENiagaraDistributionEditorMode::Binding.

AST · строки 150–154

```
152 Возвращает InMode == ENiagaraDistributionEditorMode::Binding
```

<a id="sym-392662"></a>

## FNiagaraDistributionEditorUtilities::IsExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 156 · function

```
bool FNiagaraDistributionEditorUtilities::IsExpression(ENiagaraDistributionEditorMode InMode)
```

Результат определяет оператор == для левого операнда InMode и правого операнда ENiagaraDistributionEditorMode::Expression.

AST · строки 156–160

```
158 Возвращает InMode == ENiagaraDistributionEditorMode::Expression
```

<a id="sym-392663"></a>

## FNiagaraDistributionEditorUtilities::IsUniform

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 162 · function

```
bool FNiagaraDistributionEditorUtilities::IsUniform(ENiagaraDistributionEditorMode InMode)
```

AST · строки 162–171

```
164 Возвращает InMode == ENiagaraDistributionEditorMode::Constant || InMode == ENiagaraDistributionEditorMode::UniformConstant || InMode == ENiagaraDistributionEditorMode::Range || InMode == ENiagaraDistributionEditorMode::UniformRange || InMode == ENiagaraDistributionEditorMode::Curve || InMode == ENiagaraDistributionEditorMode::UniformCurve
```

<a id="sym-392664"></a>

## FNiagaraDistributionEditorUtilities::IsColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 173 · function

```
bool FNiagaraDistributionEditorUtilities::IsColor(ENiagaraDistributionEditorMode InMode)
```

AST · строки 173–179

```
175 Возвращает InMode == ENiagaraDistributionEditorMode::ColorConstant || InMode == ENiagaraDistributionEditorMode::ColorRange || InMode == ENiagaraDistributionEditorMode::ColorGradient
```

<a id="sym-392665"></a>

## FNiagaraDistributionEditorUtilities::IsConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 181 · function

```
bool FNiagaraDistributionEditorUtilities::IsConstant(ENiagaraDistributionEditorMode InMode)
```

AST · строки 181–188

```
183 Возвращает InMode == ENiagaraDistributionEditorMode::Constant || InMode == ENiagaraDistributionEditorMode::UniformConstant || InMode == ENiagaraDistributionEditorMode::NonUniformConstant || InMode == ENiagaraDistributionEditorMode::ColorConstant
```

<a id="sym-392666"></a>

## FNiagaraDistributionEditorUtilities::IsRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 190 · function

```
bool FNiagaraDistributionEditorUtilities::IsRange(ENiagaraDistributionEditorMode InMode)
```

AST · строки 190–197

```
192 Возвращает InMode == ENiagaraDistributionEditorMode::Range || InMode == ENiagaraDistributionEditorMode::UniformRange || InMode == ENiagaraDistributionEditorMode::NonUniformRange || InMode == ENiagaraDistributionEditorMode::ColorRange
```

<a id="sym-392667"></a>

## FNiagaraDistributionEditorUtilities::IsCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 199 · function

```
bool FNiagaraDistributionEditorUtilities::IsCurve(ENiagaraDistributionEditorMode InMode)
```

AST · строки 199–205

```
201 Возвращает InMode == ENiagaraDistributionEditorMode::Curve || InMode == ENiagaraDistributionEditorMode::UniformCurve || InMode == ENiagaraDistributionEditorMode::NonUniformCurve
```

<a id="sym-392668"></a>

## FNiagaraDistributionEditorUtilities::IsGradient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.cpp, строка 207 · function

```
bool FNiagaraDistributionEditorUtilities::IsGradient(ENiagaraDistributionEditorMode InMode)
```

Результат определяет оператор == для левого операнда InMode и правого операнда ENiagaraDistributionEditorMode::ColorGradient.

AST · строки 207–210

```
209 Возвращает InMode == ENiagaraDistributionEditorMode::ColorGradient
```

<a id="sym-392669"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 15 · prototype

```
FText FNiagaraDistributionEditorUtilities::DistributionModeToDisplayName(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392655)

<a id="sym-392670"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 16 · prototype

```
FText FNiagaraDistributionEditorUtilities::DistributionModeToToolTipText(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392656)

<a id="sym-392671"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToIconBrushName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 18 · prototype

```
FName FNiagaraDistributionEditorUtilities::DistributionModeToIconBrushName(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392657)

<a id="sym-392672"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 19 · prototype

```
const FSlateBrush * FNiagaraDistributionEditorUtilities::DistributionModeToIconBrush(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392658)

<a id="sym-392673"></a>

## FNiagaraDistributionEditorUtilities::DistributionModeToIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 20 · prototype

```
FSlateIcon FNiagaraDistributionEditorUtilities::DistributionModeToIcon(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392659)

<a id="sym-392674"></a>

## FNiagaraDistributionEditorUtilities::IsArray

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 22 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsArray(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392660)

<a id="sym-392675"></a>

## FNiagaraDistributionEditorUtilities::IsBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 23 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsBinding(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392661)

<a id="sym-392676"></a>

## FNiagaraDistributionEditorUtilities::IsExpression

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 24 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsExpression(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392662)

<a id="sym-392677"></a>

## FNiagaraDistributionEditorUtilities::IsUniform

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 25 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsUniform(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392663)

<a id="sym-392678"></a>

## FNiagaraDistributionEditorUtilities::IsColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 26 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsColor(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392664)

<a id="sym-392679"></a>

## FNiagaraDistributionEditorUtilities::IsConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 28 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsConstant(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392665)

<a id="sym-392680"></a>

## FNiagaraDistributionEditorUtilities::IsRange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 29 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsRange(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392666)

<a id="sym-392681"></a>

## FNiagaraDistributionEditorUtilities::IsCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 30 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsCurve(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392667)

<a id="sym-392682"></a>

## FNiagaraDistributionEditorUtilities::IsGradient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraDistributionEditorUtilities.h, строка 31 · prototype

```
bool FNiagaraDistributionEditorUtilities::IsGradient(ENiagaraDistributionEditorMode InMode)
```

[Разбор связанной реализации](symbols-0393.md#sym-392668)

<a id="sym-392683"></a>

## FNiagaraHLSLSyntaxHighlighter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraHLSLSyntaxHighlighter.cpp, строка 7 · function

```
TSharedRef<FNiagaraHLSLSyntaxHighlighter> FNiagaraHLSLSyntaxHighlighter::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 7–10

```
9 Возвращает MakeShareable(new FNiagaraHLSLSyntaxHighlighter(CreateTokenizer(), InSyntaxTextStyle))
```

<a id="sym-392684"></a>

## FNiagaraHLSLSyntaxHighlighter::GetSyntaxTextStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraHLSLSyntaxHighlighter.cpp, строка 12 · function

```
FNiagaraHLSLSyntaxHighlighter::FSyntaxTextStyle FNiagaraHLSLSyntaxHighlighter::GetSyntaxTextStyle()
```

AST · строки 12–22

```
14 Возвращает FSyntaxTextStyle( FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Normal"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Operator"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Keyword"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.String"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Number"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Comment"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.PreProcessorKeyword"), FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Error"))
```

<a id="sym-392685"></a>

## FNiagaraHLSLSyntaxHighlighter::FNiagaraHLSLSyntaxHighlighter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraHLSLSyntaxHighlighter.cpp, строка 25 · function

```
FNiagaraHLSLSyntaxHighlighter::FNiagaraHLSLSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 25–28

```
25 Инициализирует — : FHLSLSyntaxHighlighterMarshaller(MoveTemp(InTokenizer), InSyntaxTextStyle)
27 Пустое тело функции.
```

<a id="sym-392686"></a>

## SNiagaraScratchPadScriptEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 17 · function

```
void SNiagaraScratchPadScriptEditor::Construct(const FArguments & InArgs,TSharedRef<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

AST · строки 17–118

```
20 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 3.0f, 5.0f, 3.0f) [ SNew(SButton) .OnClicked(this, &SNiagaraScratchPadScriptEditor::OnApplyButtonClicked) .ToolTipText(LOCTEXT("ApplyButtonToolTip", "Apply the current changes to this script.  This will update the selection stack UI and compile neccessary scripts.")) .IsEnabled(this, &SNiagaraScratchPadScriptEditor::GetApplyButtonIsEnabled) .ContentPadding(FMargin(3.0f, 0.0f)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.Apply")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 3.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ScratchPad.EditorHeaderText") .Text(LOCTEXT("ApplyButtonLabel", "Apply")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 3.0f, 5.0f, 3.0f) [ SNew(SButton) .OnClicked(this, &SNiagaraScratchPadScriptEditor::OnApplyAndSaveButtonClicked) .ToolTipText(LOCTEXT("ApplyAndSaveButtonToolTip", "Apply the current changes to this script and save.  This will update the selection stack UI and compile neccessary scripts.")) .IsEnabled(this, &SNiagaraScratchPadScriptEditor::GetApplyButtonIsEnabled) .ContentPadding(FMargin(3.0f, 0.0f)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.Apply")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 3.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ScratchPad.EditorHeaderText") .Text(LOCTEXT("ApplyAndSaveButtonLabel", "Apply & Save")) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5, 0, 2, 0) .AutoWidth() [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ScratchPad.EditorHeaderText") .Text(this, &SNiagaraScratchPadScriptEditor::GetNameText) .ToolTipText(this, &SNiagaraScratchPadScriptEditor::GetNameToolTipText) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Visibility(this, &SNiagaraScratchPadScriptEditor::GetUnappliedChangesVisibility) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ScratchPad.EditorHeaderText") .Text(FText::FromString(TEXT("*"))) .ToolTipText(this, &SNiagaraScratchPadScriptEditor::GetNameToolTipText) ] ] + SVerticalBox::Slot() [ SAssignNew(Graph, SNiagaraScriptGraph, InScriptViewModel->GetGraphViewModel()) .ZoomToFitOnLoad(true) .ShowHeader(false) ] ]
117 Вызывает SetViewModel(InScriptViewModel)
```

<a id="sym-392687"></a>

## SNiagaraScratchPadScriptEditor::SetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 120 · function

```
void SNiagaraScratchPadScriptEditor::SetViewModel(TSharedPtr<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

AST · строки 120–152

```
122 Вызывает ClearHandles()
124 Записывает в ScriptViewModel значение InScriptViewModel
126 Если (ScriptViewModel.IsValid())
128   Если (Graph.IsValid() && Graph->GetViewModel() != InScriptViewModel->GetGraphViewModel())
130     Вызывает Graph->UpdateViewModel(InScriptViewModel->GetGraphViewModel())
132   Записывает в NodeIDHandle значение ScriptViewModel.Pin()->OnNodeIDFocusRequested().AddLambda( [this](FNiagaraScriptIDAndGraphFocusInfo* FocusInfo) { if (Graph.IsValid() && FocusInfo != nullptr) { Graph->FocusGraphElement(FocusInfo->GetScriptGraphFocusInfo().Get()); } } )
142   Записывает в PinIDHandle значение ScriptViewModel.Pin()->OnPinIDFocusRequested().AddLambda( [this](FNiagaraScriptIDAndGraphFocusInfo* FocusInfo) { if (Graph.IsValid() && FocusInfo != nullptr) { Graph->FocusGraphElement(FocusInfo->GetScriptGraphFocusInfo().Get()); } } )
```

<a id="sym-392688"></a>

## SNiagaraScratchPadScriptEditor::SetViewModel::__anona0e6ccc60102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 134 · function

```
SNiagaraScratchPadScriptEditor::SetViewModel::__anona0e6ccc60102(FNiagaraScriptIDAndGraphFocusInfo* FocusInfo)
```

Лямбда AST · строки 134–139

```
133 Захват лямбды — [this]
135 Если (Graph.IsValid() && FocusInfo != nullptr)
137   Вызывает Graph->FocusGraphElement(FocusInfo->GetScriptGraphFocusInfo().Get())
```

<a id="sym-392689"></a>

## SNiagaraScratchPadScriptEditor::SetViewModel::__anona0e6ccc60202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 144 · function

```
SNiagaraScratchPadScriptEditor::SetViewModel::__anona0e6ccc60202(FNiagaraScriptIDAndGraphFocusInfo* FocusInfo)
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [this]
145 Если (Graph.IsValid() && FocusInfo != nullptr)
147   Вызывает Graph->FocusGraphElement(FocusInfo->GetScriptGraphFocusInfo().Get())
```

<a id="sym-392690"></a>

## FNiagaraGraphTabHistory::EvokeHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 155 · function

```
void FNiagaraGraphTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

AST · строки 155–173

```
157 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
158 Записывает в SpawnInfo.Payload значение Payload
159 Записывает в SpawnInfo.TabInfo значение InTabInfo
161 Если (bPrevTabMatches)
163   Объявляет — TSharedPtr<SDockTab> DockTab = InTabInfo->GetTab().Pin();
164   Записывает в GraphEditor значение StaticCastSharedRef<SNiagaraScratchPadScriptEditor>(DockTab->GetContent())
166 Иначе
168   Объявляет — TSharedRef< SNiagaraScratchPadScriptEditor > GraphEditorRef = StaticCastSharedRef< SNiagaraScratchPadScriptEditor >(FactoryPtr.Pin()->CreateTabBody(SpawnInfo));
169   Записывает в GraphEditor значение GraphEditorRef
170   Объявляет — TSharedPtr<SDockTab> TabPtr = InTabInfo->GetTab().Pin();
171   Вызывает FactoryPtr.Pin()->UpdateTab(TabPtr, SpawnInfo, GraphEditorRef)
```

<a id="sym-392691"></a>

## FNiagaraGraphTabHistory::SaveHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 175 · function

```
void FNiagaraGraphTabHistory::SaveHistory()
```

AST · строки 175–189

```
177 Если (IsHistoryValid())
179   Вызывает check(GraphEditor.IsValid())
180   Объявляет — TSharedPtr<SNiagaraScratchPadScriptEditor> Editor = GraphEditor.Pin();
181   Если (Editor->GetGraphEditor())
183     Объявляет — FVector2f ViewLocation;
184     Вызывает Editor->GetGraphEditor()->GetViewLocation(ViewLocation, SavedZoomAmount)
185     Записывает в SavedLocation значение ViewLocation
186     Вызывает Editor->GetGraphEditor()->GetViewBookmark(SavedBookmarkId)
```

<a id="sym-392692"></a>

## FNiagaraGraphTabHistory::RestoreHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 191 · function

```
void FNiagaraGraphTabHistory::RestoreHistory()
```

AST · строки 191–200

```
193 Если (IsHistoryValid())
195   Вызывает check(GraphEditor.IsValid())
196   Объявляет — TSharedPtr<SNiagaraScratchPadScriptEditor> Editor = GraphEditor.Pin();
197   Если (Editor->GetGraphEditor())
198     Вызывает Editor->GetGraphEditor()->SetViewLocation(SavedLocation, SavedZoomAmount, SavedBookmarkId)
```

<a id="sym-392693"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnTabActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 201 · function

```
void FDocumentTabFactory_NiagaraScratchPad::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 201–205

```
203 Объявляет — TSharedRef<SNiagaraScratchPadScriptEditor> GraphEditor = StaticCastSharedRef<SNiagaraScratchPadScriptEditor>(Tab->GetContent());
204 Вызывает EditorPtr.Pin()->GetSystemViewModel()->GetDocumentViewModel()->SetActiveDocumentTab(Tab)
```

<a id="sym-392694"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnTabBackgrounded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 207 · function

```
void FDocumentTabFactory_NiagaraScratchPad::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 207–211

```
209 Объявляет — TSharedRef<SNiagaraScratchPadScriptEditor> GraphEditor = StaticCastSharedRef<SNiagaraScratchPadScriptEditor>(Tab->GetContent());
```

<a id="sym-392695"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnTabRefreshed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 213 · function

```
void FDocumentTabFactory_NiagaraScratchPad::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 213–217

```
215 Объявляет — TSharedRef<SNiagaraScratchPadScriptEditor> GraphEditor = StaticCastSharedRef<SNiagaraScratchPadScriptEditor>(Tab->GetContent());
216 Вызывает GraphEditor->GetGraphEditor()->NotifyGraphChanged()
```

<a id="sym-392696"></a>

## FDocumentTabFactory_NiagaraScratchPad::SaveState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 219 · function

```
void FDocumentTabFactory_NiagaraScratchPad::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 219–231

```
220 Пустое тело функции.
```

<a id="sym-392697"></a>

## FDocumentTabFactory_NiagaraScratchPad::FDocumentTabFactory_NiagaraScratchPad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 233 · function

```
FDocumentTabFactory_NiagaraScratchPad::FDocumentTabFactory_NiagaraScratchPad(TSharedPtr<class FNiagaraSystemToolkit> InToolkit,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

AST · строки 233–239

```
234 Инициализирует — : FDocumentTabFactoryForObjects<UEdGraph>(TEXT("NiagaraSystemEditor_ScratchPad"), InToolkit->AsShared()) , EditorPtr(InToolkit) , OnCreateGraphEditorWidget(CreateGraphEditorWidgetCallback)
237 Пустое тело функции.
```

<a id="sym-392698"></a>

## FDocumentTabFactory_NiagaraScratchPad::CreateTabBodyForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 241 · function

```
TSharedRef<SWidget> FDocumentTabFactory_NiagaraScratchPad::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

AST · строки 241–259

```
243 Вызывает check(Info.TabInfo.IsValid())
247 Объявляет — SDockTab::FOnTabClosedCallback TabClosedCallback = SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab> DockTab) { TSharedPtr<FNiagaraSystemToolkit> Toolkit = EditorPtr.Pin(); if (Toolkit.IsValid()) Toolkit->GetSystemViewModel()->GetDocumentViewModel()->SetActiveDocumentTab(nullptr); });
253 Объявляет — TSharedPtr<SDockTab> TabPtr = Info.TabInfo->GetTab().Pin();
254 Если (TabPtr.IsValid())
255   Вызывает TabPtr->SetOnTabClosed(TabClosedCallback)
258 Возвращает OnCreateGraphEditorWidget.Execute(Info.TabInfo.ToSharedRef(), DocumentID)
```

<a id="sym-392699"></a>

## FDocumentTabFactory_NiagaraScratchPad::CreateTabBodyForObject::__anona0e6ccc60302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 248 · function

```
FDocumentTabFactory_NiagaraScratchPad::CreateTabBodyForObject::__anona0e6ccc60302(TSharedRef<SDockTab> DockTab)
```

Лямбда AST · строки 248–252

```
247 Захват лямбды — [this]
249 Объявляет — TSharedPtr<FNiagaraSystemToolkit> Toolkit = EditorPtr.Pin();
250 Если (Toolkit.IsValid())
251   Вызывает Toolkit->GetSystemViewModel()->GetDocumentViewModel()->SetActiveDocumentTab(nullptr)
```

<a id="sym-392700"></a>

## FDocumentTabFactory_NiagaraScratchPad::GetTabIconForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 261 · function

```
const FSlateBrush * FDocumentTabFactory_NiagaraScratchPad::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

AST · строки 261–264

```
263 Возвращает FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "Tab.ScratchPad").GetSmallIcon()
```

<a id="sym-392701"></a>

## FDocumentTabFactory_NiagaraScratchPad::CreateTabHistoryNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 266 · function

```
TSharedRef<FGenericTabHistory> FDocumentTabFactory_NiagaraScratchPad::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

AST · строки 266–269

```
268 Возвращает MakeShareable(new FNiagaraGraphTabHistory(SharedThis(this), Payload))
```

<a id="sym-392702"></a>

## FDocumentTabFactory_NiagaraScratchPad::IsPayloadValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 271 · function

```
bool FDocumentTabFactory_NiagaraScratchPad::IsPayloadValid(TSharedRef<FTabPayload> Payload) const
```

AST · строки 271–293

```
273 Объявляет — bool bBaseResult = FDocumentTabFactoryForObjects<UEdGraph>::IsPayloadValid(Payload);
275 Если (bBaseResult == false)
277   Возвращает false
280 Объявляет — UEdGraph* ObjectPayload = FTabPayload_UObject::CastChecked<UEdGraph>(Payload);
284 Перебор — for(TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel : EditorPtr.Pin()->GetSystemViewModel()->GetScriptScratchPadViewModel()->GetScriptViewModels())
286   Если (ScriptViewModel->GetEditableGraphs().Contains(ObjectPayload))
288     Возвращает true
292 Возвращает false
```

<a id="sym-392703"></a>

## FDocumentTabFactory_NiagaraScratchPad::ConstructTabNameForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 295 · function

```
TAttribute<FText> FDocumentTabFactory_NiagaraScratchPad::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

AST · строки 295–312

```
297 Объявляет — UNiagaraScript* Script = DocumentID->GetTypedOuter<UNiagaraScript>();
298 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SysViewModel = EditorPtr.Pin()->GetSystemViewModel();
300 Если (Script)
302   Если (SysViewModel.IsValid())
304     Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchScriptViewModel = UNiagaraSystemEditorDocumentsViewModel::GetScratchPadViewModelFromGraph(SysViewModel.Get(), DocumentID);
305     Если (ScratchScriptViewModel)
307       Возвращает TAttribute<FText>::CreateSP(ScratchScriptViewModel.Get(), &FNiagaraScratchPadScriptViewModel::GetDisplayName)
311 Возвращает FText()
```

<a id="sym-392704"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnSpawnTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.cpp, строка 314 · function

```
TSharedRef<SDockTab> FDocumentTabFactory_NiagaraScratchPad::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

AST · строки 314–318

```
316 Объявляет — TSharedRef<SDockTab> TabRef = FDocumentTabFactoryForObjects<UEdGraph>::OnSpawnTab(SpawnArgs, WeakTabManager);
317 Возвращает TabRef
```

<a id="sym-392705"></a>

## SNiagaraScratchPadScriptEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 19 · function

```
SNiagaraScratchPadScriptEditor::SLATE_BEGIN_ARGS(SNiagaraScratchPadScriptEditor)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-392706"></a>

## SNiagaraScratchPadScriptEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 20 · prototype

```
SNiagaraScratchPadScriptEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-392707"></a>

## SNiagaraScratchPadScriptEditor::~SNiagaraScratchPadScriptEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 24 · function

```
SNiagaraScratchPadScriptEditor::~SNiagaraScratchPadScriptEditor()
```

Передаёт управление ClearHandles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает ClearHandles()
```

<a id="sym-392708"></a>

## SNiagaraScratchPadScriptEditor::GetGraphEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 29 · function

```
TSharedPtr<SGraphEditor> SNiagaraScratchPadScriptEditor::GetGraphEditor()
```

AST · строки 29–35

```
31 Если (Graph)
32   Возвращает Graph->GetGraphEditor()
33 Иначе
34   Возвращает nullptr
```

<a id="sym-392709"></a>

## SNiagaraScratchPadScriptEditor::GetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 37 · function

```
TSharedPtr<FNiagaraScratchPadScriptViewModel> SNiagaraScratchPadScriptEditor::GetViewModel()
```

Возвращает результат ScriptViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ScriptViewModel.Pin()
```

<a id="sym-392710"></a>

## SNiagaraScratchPadScriptEditor::SetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 42 · prototype

```
void SNiagaraScratchPadScriptEditor::SetViewModel(TSharedPtr<FNiagaraScratchPadScriptViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392687)

<a id="sym-392711"></a>

## SNiagaraScratchPadScriptEditor::ClearHandles

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 47 · function

```
void SNiagaraScratchPadScriptEditor::ClearHandles()
```

AST · строки 47–54

```
49 Если (ScriptViewModel.IsValid())
51   Вызывает ScriptViewModel.Pin()->OnNodeIDFocusRequested().Remove(NodeIDHandle)
52   Вызывает ScriptViewModel.Pin()->OnPinIDFocusRequested().Remove(PinIDHandle)
```

<a id="sym-392712"></a>

## SNiagaraScratchPadScriptEditor::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 56 · function

```
FText SNiagaraScratchPadScriptEditor::GetNameText() const
```

AST · строки 56–59

```
58 Возвращает ScriptViewModel.Pin()->GetDisplayName()
```

<a id="sym-392713"></a>

## SNiagaraScratchPadScriptEditor::GetNameToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 61 · function

```
FText SNiagaraScratchPadScriptEditor::GetNameToolTipText() const
```

AST · строки 61–64

```
63 Возвращает ScriptViewModel.Pin()->GetToolTip()
```

<a id="sym-392714"></a>

## SNiagaraScratchPadScriptEditor::GetUnappliedChangesVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 66 · function

```
EVisibility SNiagaraScratchPadScriptEditor::GetUnappliedChangesVisibility() const
```

AST · строки 66–69

```
68 Возвращает ScriptViewModel.Pin()->HasUnappliedChanges() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-392715"></a>

## SNiagaraScratchPadScriptEditor::OnApplyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 71 · function

```
FReply SNiagaraScratchPadScriptEditor::OnApplyButtonClicked()
```

AST · строки 71–75

```
73 Вызывает ScriptViewModel.Pin()->ApplyChanges()
74 Возвращает FReply::Handled()
```

<a id="sym-392716"></a>

## SNiagaraScratchPadScriptEditor::OnApplyAndSaveButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 77 · function

```
FReply SNiagaraScratchPadScriptEditor::OnApplyAndSaveButtonClicked()
```

AST · строки 77–81

```
79 Вызывает ScriptViewModel.Pin()->ApplyChangesAndSave()
80 Возвращает FReply::Handled()
```

<a id="sym-392717"></a>

## SNiagaraScratchPadScriptEditor::GetApplyButtonIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 83 · function

```
bool SNiagaraScratchPadScriptEditor::GetApplyButtonIsEnabled() const
```

AST · строки 83–86

```
85 Возвращает ScriptViewModel.Pin()->HasUnappliedChanges()
```

<a id="sym-392718"></a>

## FNiagaraGraphTabHistory::FNiagaraGraphTabHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 107 · function

```
FNiagaraGraphTabHistory::FNiagaraGraphTabHistory(TSharedPtr<FDocumentTabFactory> InFactory,TSharedPtr<FTabPayload> InPayload)
```

AST · строки 107–113

```
108 Инициализирует — : FGenericTabHistory(InFactory, InPayload) , SavedLocation(FVector2f::ZeroVector) , SavedZoomAmount(INDEX_NONE)
111 Пустое тело функции.
```

<a id="sym-392719"></a>

## FNiagaraGraphTabHistory::EvokeHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 115 · prototype

```
void FNiagaraGraphTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

[Разбор связанной реализации](symbols-0393.md#sym-392690)

<a id="sym-392720"></a>

## FNiagaraGraphTabHistory::SaveHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 117 · prototype

```
void FNiagaraGraphTabHistory::SaveHistory()
```

[Разбор связанной реализации](symbols-0393.md#sym-392691)

<a id="sym-392721"></a>

## FNiagaraGraphTabHistory::RestoreHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 119 · prototype

```
void FNiagaraGraphTabHistory::RestoreHistory()
```

[Разбор связанной реализации](symbols-0393.md#sym-392692)

<a id="sym-392722"></a>

## FDocumentTabFactory_NiagaraScratchPad::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 136 · prototype

```
FDocumentTabFactory_NiagaraScratchPad::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SNiagaraScratchPadScriptEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SNiagaraScratchPadScriptEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-392723"></a>

## FDocumentTabFactory_NiagaraScratchPad::FDocumentTabFactory_NiagaraScratchPad

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 138 · prototype

```
FDocumentTabFactory_NiagaraScratchPad::FDocumentTabFactory_NiagaraScratchPad(TSharedPtr<class FNiagaraSystemToolkit> InToolkit,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-0393.md#sym-392697)

<a id="sym-392724"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnTabActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 140 · prototype

```
void FDocumentTabFactory_NiagaraScratchPad::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392693)

<a id="sym-392725"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnTabBackgrounded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 142 · prototype

```
void FDocumentTabFactory_NiagaraScratchPad::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392694)

<a id="sym-392726"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnTabRefreshed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 144 · prototype

```
void FDocumentTabFactory_NiagaraScratchPad::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392695)

<a id="sym-392727"></a>

## FDocumentTabFactory_NiagaraScratchPad::SaveState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 146 · prototype

```
void FDocumentTabFactory_NiagaraScratchPad::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392696)

<a id="sym-392728"></a>

## FDocumentTabFactory_NiagaraScratchPad::OnSpawnTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 148 · prototype

```
TSharedRef<SDockTab> FDocumentTabFactory_NiagaraScratchPad::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392704)

<a id="sym-392729"></a>

## FDocumentTabFactory_NiagaraScratchPad::ConstructTabNameForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 151 · prototype

```
TAttribute<FText> FDocumentTabFactory_NiagaraScratchPad::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392703)

<a id="sym-392730"></a>

## FDocumentTabFactory_NiagaraScratchPad::CreateTabBodyForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 153 · prototype

```
TSharedRef<SWidget> FDocumentTabFactory_NiagaraScratchPad::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392698)

<a id="sym-392731"></a>

## FDocumentTabFactory_NiagaraScratchPad::GetTabIconForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 155 · prototype

```
const FSlateBrush * FDocumentTabFactory_NiagaraScratchPad::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392700)

<a id="sym-392732"></a>

## FDocumentTabFactory_NiagaraScratchPad::CreateTabHistoryNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 157 · prototype

```
TSharedRef<FGenericTabHistory> FDocumentTabFactory_NiagaraScratchPad::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

[Разбор связанной реализации](symbols-0393.md#sym-392701)

<a id="sym-392733"></a>

## FDocumentTabFactory_NiagaraScratchPad::IsPayloadValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraScratchScriptEditor.h, строка 160 · prototype

```
bool FDocumentTabFactory_NiagaraScratchPad::IsPayloadValid(TSharedRef<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392702)

Комментарий исходника

```
If the payload (a scratch pad script's graph) is invalid, it will be closed whenever the document tracker refreshes or cleans tabs.
```

<a id="sym-392734"></a>

## UE::NiagaraSystemEditor::FillShowSubmenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 19 · function

```
void UE::NiagaraSystemEditor::FillShowSubmenu(UToolMenu * InMenu,bool bInShowViewportStatsToggle)
```

AST · строки 19–59

```
21 Объявляет — const FNiagaraEditorCommands& Commands = FNiagaraEditorCommands::Get();
23 Если (bInShowViewportStatsToggle)
25   Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
26   Вызывает UnnamedSection.AddSubMenu( "ViewportStats", LOCTEXT("ViewportStatsSubMenu", "Viewport Stats"), LOCTEXT("CameraSubmenuTooltip", "Camera options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { FToolMenuSection& CommonStatsSection = Submenu->FindOrAddSection("CommonStats", LOCTEXT("CommonStatsLabel", "Common Stats")); CommonStatsSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleStats, LOCTEXT("ViewportStatsLabel", "Show Stats") ); CommonStatsSection.AddSeparator(NAME_None); CommonStatsSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleFPS, LOCTEXT("ViewportFPSLabel", "Show FPS") ); } ) )
50 Объявляет — FToolMenuSection& CommonShowFlagsSection = InMenu->FindOrAddSection("CommonShowFlags", LOCTEXT("CommonShowFlagsLabel", "Common Show Flags"));
53 Вызывает CommonShowFlagsSection.AddMenuEntry(Commands.ToggleEmitterExecutionOrder)
54 Вызывает CommonShowFlagsSection.AddMenuEntry(Commands.ToggleGpuTickInformation)
55 Вызывает CommonShowFlagsSection.AddMenuEntry(Commands.ToggleInstructionCounts)
56 Вызывает CommonShowFlagsSection.AddMenuEntry(Commands.ToggleMemoryInfo)
57 Вызывает CommonShowFlagsSection.AddMenuEntry(Commands.ToggleParticleCounts)
58 Вызывает CommonShowFlagsSection.AddMenuEntry(Commands.ToggleStatelessInfo)
```

<a id="sym-392735"></a>

## UE::NiagaraSystemEditor::FillShowSubmenu::__anon861479290102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 32 · function

```
void UE::NiagaraSystemEditor::FillShowSubmenu::__anon861479290102(UToolMenu* Submenu)
```

Лямбда AST · строки 32–45

```
31 Захват лямбды — []
33 Объявляет — FToolMenuSection& CommonStatsSection = Submenu->FindOrAddSection("CommonStats", LOCTEXT("CommonStatsLabel", "Common Stats"));
36 Вызывает CommonStatsSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleStats, LOCTEXT("ViewportStatsLabel", "Show Stats") )
40 Вызывает CommonStatsSection.AddSeparator(NAME_None)
42 Вызывает CommonStatsSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleFPS, LOCTEXT("ViewportFPSLabel", "Show FPS") )
```

<a id="sym-392736"></a>

## UE::NiagaraSystemEditor::ResolveSystemViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 61 · function

```
TSharedPtr<SNiagaraSystemViewport> UE::NiagaraSystemEditor::ResolveSystemViewport(UToolMenu * InMenu)
```

AST · строки 61–68

```
63 Если ( UUnrealEdViewportToolbarContext* ViewportToolbarContext = InMenu->FindContext<UUnrealEdViewportToolbarContext>() )
65   Возвращает StaticCastSharedPtr<SNiagaraSystemViewport>(ViewportToolbarContext->Viewport.Pin())
67 Возвращает nullptr
```

<a id="sym-392737"></a>

## UE::NiagaraSystemEditor::AddMotionSettingsToSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 70 · function

```
void UE::NiagaraSystemEditor::AddMotionSettingsToSection(FToolMenuSection & InSection)
```

AST · строки 70–120

```
72 Вызывает InSection.AddSubMenu( "MotionOptions", LOCTEXT("MotionOptionsSubMenu", "Motion Options"), LOCTEXT("MotionOptionsSubMenu_ToolTip", "Set Motion Options for the Niagara Component"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None); UnnamedSection.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleMotion); TSharedPtr<SNiagaraSystemViewport> NiagaraSystemViewport = ResolveSystemViewport(InMenu); if (!NiagaraSystemViewport) { return; } FToolMenuEntry MotionRateEntry = FToolMenuEntry::InitWidget( "MotionRate", SNew(SSpinBox<float>) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsMotionEnabled) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinSliderValue(0.0f) .MaxSliderValue(360.0f) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetMotionRate) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetMotionRate), LOCTEXT("MotionSpeed", "Motion Speed") ); FToolMenuEntry MotionRadiusEntry = FToolMenuEntry::InitWidget( "MotionRadius", SNew(SSpinBox<float>) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsMotionEnabled) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinSliderValue(0.0f) .MaxSliderValue(1000.0f) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetMotionRadius) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetMotionRadius), LOCTEXT("MotionRadius", "Motion Radius") ); UnnamedSection.AddEntry(MotionRateEntry); UnnamedSection.AddEntry(MotionRadiusEntry); } ), false, FSlateIcon() )
```

<a id="sym-392738"></a>

## UE::NiagaraSystemEditor::AddMotionSettingsToSection::__anon861479290202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 78 · function

```
UE::NiagaraSystemEditor::AddMotionSettingsToSection::__anon861479290202(UToolMenu* InMenu)
```

Лямбда AST · строки 78–115

```
77 Захват лямбды — []
79 Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
81 Вызывает UnnamedSection.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleMotion)
83 Объявляет — TSharedPtr<SNiagaraSystemViewport> NiagaraSystemViewport = ResolveSystemViewport(InMenu);
84 Если (!NiagaraSystemViewport)
86   Завершает вызов без значения
89 Объявляет — FToolMenuEntry MotionRateEntry = FToolMenuEntry::InitWidget( "MotionRate", SNew(SSpinBox<float>) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsMotionEnabled) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinSliderValue(0.0f) .MaxSliderValue(360.0f) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetMotionRate) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetMotionRate), LOCTEXT("MotionSpeed", "Motion Speed") );
101 Объявляет — FToolMenuEntry MotionRadiusEntry = FToolMenuEntry::InitWidget( "MotionRadius", SNew(SSpinBox<float>) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsMotionEnabled) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinSliderValue(0.0f) .MaxSliderValue(1000.0f) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetMotionRadius) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetMotionRadius), LOCTEXT("MotionRadius", "Motion Radius") );
113 Вызывает UnnamedSection.AddEntry(MotionRateEntry)
114 Вызывает UnnamedSection.AddEntry(MotionRadiusEntry)
```

<a id="sym-392739"></a>

## UE::NiagaraSystemEditor::AddFloorSettingsToSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 122 · function

```
void UE::NiagaraSystemEditor::AddFloorSettingsToSection(FToolMenuSection & InSection)
```

AST · строки 122–168

```
124 Вызывает InSection.AddSubMenu( "FloorOptions", LOCTEXT("FloorOptionsSubMenu", "Floor Options"), LOCTEXT("FloorOptionsSubMenu_ToolTip", "Set Floor Options for the preview window"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { TSharedPtr<SNiagaraSystemViewport> NiagaraSystemViewport = ResolveSystemViewport(InMenu); if (!NiagaraSystemViewport) { return; } FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None); UnnamedSection.AddMenuEntry( NAME_None, LOCTEXT("FloorEnable", "Floor Enabled"), LOCTEXT("FloorEnableToolTip", "Controls visibility of the floor"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::ToggleFloorEnabled), FCanExecuteAction(), FIsActionChecked::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsFloorEnabled) ), EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry( FToolMenuEntry::InitWidget( NAME_None, SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsFloorEnabled) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetFloorOffset) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetFloorOffset), LOCTEXT("FloorHeight", "Floor Height") ) ); } ), false, FSlateIcon() )
```

<a id="sym-392740"></a>

## UE::NiagaraSystemEditor::AddFloorSettingsToSection::__anon861479290302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 130 · function

```
UE::NiagaraSystemEditor::AddFloorSettingsToSection::__anon861479290302(UToolMenu* InMenu)
```

Лямбда AST · строки 130–163

```
129 Захват лямбды — []
131 Объявляет — TSharedPtr<SNiagaraSystemViewport> NiagaraSystemViewport = ResolveSystemViewport(InMenu);
132 Если (!NiagaraSystemViewport)
134   Завершает вызов без значения
137 Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
139 Вызывает UnnamedSection.AddMenuEntry( NAME_None, LOCTEXT("FloorEnable", "Floor Enabled"), LOCTEXT("FloorEnableToolTip", "Controls visibility of the floor"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::ToggleFloorEnabled), FCanExecuteAction(), FIsActionChecked::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsFloorEnabled) ), EUserInterfaceActionType::ToggleButton )
152 Вызывает UnnamedSection.AddEntry( FToolMenuEntry::InitWidget( NAME_None, SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsFloorEnabled) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetFloorOffset) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetFloorOffset), LOCTEXT("FloorHeight", "Floor Height") ) )
```

<a id="sym-392741"></a>

## UE::NiagaraSystemEditor::AddFocusSettingsToSection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 170 · function

```
void UE::NiagaraSystemEditor::AddFocusSettingsToSection(FToolMenuSection & InSection)
```

AST · строки 170–216

```
172 Вызывает InSection.AddSubMenu( "FocusOptions", LOCTEXT("FocusOptionsSubMenu", "Focus Options"), LOCTEXT("FocusOptionsSubMenu_ToolTip", "Adjusts how we focus on the Niagara component"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { TSharedPtr<SNiagaraSystemViewport> NiagaraSystemViewport = ResolveSystemViewport(InMenu); if (!NiagaraSystemViewport) { return; } FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None); UnnamedSection.AddMenuEntry( NAME_None, LOCTEXT("FocusOverrideEnable", "Focus Override Enabled"), LOCTEXT("FocusOverrideEnableToolTip", "When enable we will override the default focus method, which is to use the bounding box."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::ToggleManualFocusDistance), FCanExecuteAction(), FIsActionChecked::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsManualFocusDistanceEnabled) ), EUserInterfaceActionType::ToggleButton ); UnnamedSection.AddEntry( FToolMenuEntry::InitWidget( NAME_None, SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsManualFocusDistanceEnabled) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetManualFocusDistance) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetManualFocusDistance), LOCTEXT("FocusDistance", "Focus Distance") ) ); } ), false, FSlateIcon() )
```

<a id="sym-392742"></a>

## UE::NiagaraSystemEditor::AddFocusSettingsToSection::__anon861479290402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 178 · function

```
UE::NiagaraSystemEditor::AddFocusSettingsToSection::__anon861479290402(UToolMenu* InMenu)
```

Лямбда AST · строки 178–211

```
177 Захват лямбды — []
179 Объявляет — TSharedPtr<SNiagaraSystemViewport> NiagaraSystemViewport = ResolveSystemViewport(InMenu);
180 Если (!NiagaraSystemViewport)
182   Завершает вызов без значения
185 Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
187 Вызывает UnnamedSection.AddMenuEntry( NAME_None, LOCTEXT("FocusOverrideEnable", "Focus Override Enabled"), LOCTEXT("FocusOverrideEnableToolTip", "When enable we will override the default focus method, which is to use the bounding box."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::ToggleManualFocusDistance), FCanExecuteAction(), FIsActionChecked::CreateSP(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsManualFocusDistanceEnabled) ), EUserInterfaceActionType::ToggleButton )
200 Вызывает UnnamedSection.AddEntry( FToolMenuEntry::InitWidget( NAME_None, SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .IsEnabled(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::IsManualFocusDistanceEnabled) .Value(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::GetManualFocusDistance) .OnValueChanged(NiagaraSystemViewport.Get(), &SNiagaraSystemViewport::SetManualFocusDistance), LOCTEXT("FocusDistance", "Focus Distance") ) )
```

<a id="sym-392743"></a>

## UE::NiagaraSystemEditor::CreateShowSubmenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 219 · function

```
FToolMenuEntry UE::NiagaraSystemEditor::CreateShowSubmenu()
```

Границы Ctags · строки 219–222

```
221 Возвращает UE::UnrealEd::CreateShowSubmenu(FNewToolMenuDelegate::CreateStatic(&UE::NiagaraSystemEditor::FillShowSubmenu, true))
```

<a id="sym-392744"></a>

## UE::NiagaraSystemEditor::ExtendPreviewSceneSettingsSubmenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.cpp, строка 224 · function

```
void UE::NiagaraSystemEditor::ExtendPreviewSceneSettingsSubmenu(FName InSubmenuName)
```

Границы Ctags · строки 224–252

```
226 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InSubmenuName);
227 Если (!Submenu)
229   Завершает вызов без значения
232 Объявляет — FToolMenuInsert AudioInsertPosition("AssetViewerProfileSelectionSection", EToolMenuInsertType::Before);
233 Объявляет — FToolMenuSection& PreviewControlsSection = Submenu->FindOrAddSection( "AssetViewerPreviewControlsSection", LOCTEXT("AssetViewerPreviewControlsSectionLabel", "Preview Controls"), AudioInsertPosition );
237 Вызывает UE::NiagaraSystemEditor::AddMotionSettingsToSection(PreviewControlsSection)
238 Вызывает UE::NiagaraSystemEditor::AddFloorSettingsToSection(PreviewControlsSection)
239 Вызывает UE::NiagaraSystemEditor::AddFocusSettingsToSection(PreviewControlsSection)
242 Объявляет — FToolMenuSection& ProfileOptionsSection = Submenu->FindOrAddSection( "PreviewSceneSettings", LOCTEXT("AssetViewerProfileOptionsSectionLabel", "Preview Scene Options") );
246 Вызывает ProfileOptionsSection.AddMenuEntry( FNiagaraEditorCommands::Get().ToggleOriginAxis, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.ToggleOriginAxis") )
```

<a id="sym-392745"></a>

## UE::NiagaraSystemEditor::CreateShowSubmenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.h, строка 12 · prototype

```
FToolMenuEntry UE::NiagaraSystemEditor::CreateShowSubmenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392743)

<a id="sym-392746"></a>

## UE::NiagaraSystemEditor::ExtendPreviewSceneSettingsSubmenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/NiagaraSystemEditorViewportToolbarSections.h, строка 13 · prototype

```
void UE::NiagaraSystemEditor::ExtendPreviewSceneSettingsSubmenu(FName InSubmenuName)
```

[Разбор связанной реализации](symbols-0393.md#sym-392744)

<a id="sym-392747"></a>

## SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SDynamicLayoutBox.cpp, строка 5 · function

```
SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider()
```

Границы Ctags · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-392748"></a>

## SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SDynamicLayoutBox.cpp, строка 9 · function

```
SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider(SDynamicLayoutBox::FOnGenerateNamedWidget InGenerateNamedWidget)
```

Выполняет присваивание GenerateNamedWidget из InGenerateNamedWidget. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 9–12

```
11 Записывает в GenerateNamedWidget значение InGenerateNamedWidget
```

<a id="sym-392749"></a>

## SDynamicLayoutBox::FNamedWidgetProvider::GetNamedWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SDynamicLayoutBox.cpp, строка 14 · function

```
TSharedRef<SWidget> SDynamicLayoutBox::FNamedWidgetProvider::GetNamedWidget(FName InWidgetName) const
```

Границы Ctags · строки 14–31

```
16 Если (GenerateNamedWidget.IsBound())
18   Объявляет — TSharedRef<SWidget>* CachedNamedWidget = NameToGeneratedWidgetCache.Find(InWidgetName);
19   Если (CachedNamedWidget != nullptr)
21     Возвращает *CachedNamedWidget
23   Иначе
25     Объявляет — TSharedRef<SWidget> NamedWidget = GenerateNamedWidget.Execute(InWidgetName);
26     Вызывает NameToGeneratedWidgetCache.Add(InWidgetName, NamedWidget)
27     Возвращает NamedWidget
30 Возвращает SNullWidget::NullWidget
```

<a id="sym-392750"></a>

## SDynamicLayoutBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SDynamicLayoutBox.cpp, строка 33 · function

```
void SDynamicLayoutBox::Construct(const FArguments & InArgs)
```

AST · строки 33–41

```
35 Если (InArgs._GenerateNamedWidget.IsBound())
37   Записывает в NamedWidgetProvider значение FNamedWidgetProvider(InArgs._GenerateNamedWidget)
39 Записывает в GenerateNamedLayout значение InArgs._GenerateNamedLayout
40 Записывает в ChooseLayout значение InArgs._ChooseLayout
```

<a id="sym-392751"></a>

## SDynamicLayoutBox::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SDynamicLayoutBox.cpp, строка 43 · function

```
void SDynamicLayoutBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 43–58

```
45 Если (GetCachedGeometry() != AllottedGeometry)
47   Объявляет — FName NewLayoutName;
48   Если (ChooseLayout.IsBound())
50     Записывает в NewLayoutName значение ChooseLayout.Execute()
52   Если (GenerateNamedLayout.IsBound() && (CurrentLayout.IsSet() == false || CurrentLayout.GetValue() != NewLayoutName))
54     Операция — ChildSlot[GenerateNamedLayout.Execute(NewLayoutName, NamedWidgetProvider)]
55     Записывает в CurrentLayout значение NewLayoutName
```

<a id="sym-392752"></a>

## SNiagaraBakerTimelineWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.cpp, строка 20 · function

```
void SNiagaraBakerTimelineWidget::Construct(const FArguments & InArgs)
```

Выполняет присваивание WeakViewModel из InArgs._WeakViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в WeakViewModel значение InArgs._WeakViewModel
```

<a id="sym-392753"></a>

## SNiagaraBakerTimelineWidget::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.cpp, строка 25 · function

```
int32 SNiagaraBakerTimelineWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 25–91

```
27 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
28 Если ( !ViewModel )
30   Возвращает LayerId
34 Объявляет — int32 RetLayerId = LayerId;
35 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
37 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
38 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
40 Объявляет — const FLinearColor ColorAndOpacitySRGB = InWidgetStyle.GetColorAndOpacityTint();
41 Объявляет — static const FLinearColor SelectedBarColor(FLinearColor::White);
44 Объявляет — const int NumFrames = ViewModel->GetCurrentOutputNumFrames();
45 Объявляет — const FNiagaraBakerOutputFrameIndices OutputFrameIndices = ViewModel->GetCurrentOutputFrameIndices(RelativeTime);
50 Объявляет — const FSlateBrush* BoxBrush = FAppStyle::GetBrush("Sequencer.Section.BackgroundTint");
51 Объявляет — const FLinearColor BoxTints[2] = { FLinearColor(0.5f, 0.5f, 0.5f, 1.0f), FLinearColor(0.3f, 0.3f, 0.3f, 1.0f) };
52 Объявляет — const FLinearColor CurrentTint(0.5f, 0.5f, 1.0f, 1.0f);
53 Если (NumFrames > 0)
55   Объявляет — const float UStep = AllottedGeometry.Size.X / float(NumFrames);
57   Цикл — for (int32 i = 0; i < NumFrames; ++i)
59     Объявляет — const FVector2D BoxLocation(UStep * float(i), 0.0f);
60     Объявляет — const FVector2D BoxSize(UStep, AllottedGeometry.Size.Y);
61     Объявляет — const FLinearColor& Tint = (i == OutputFrameIndices.FrameIndexA) ? CurrentTint : BoxTints[i & 1];
62     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(BoxSize, FSlateLayoutTransform(BoxLocation)), BoxBrush, ESlateDrawEffect::None, Tint)
65 Иначе
67   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), BoxBrush, ESlateDrawEffect::None, BoxTints[0])
74 Объявляет — TArray<FVector2D> LinePoints;
75 Вызывает LinePoints.AddUninitialized(2)
77 Объявляет — const float LineXPos = AllottedGeometry.Size.X * OutputFrameIndices.NormalizedTime;
78 Записывает в LinePoints[0] значение FVector2D(LineXPos, 0.0f)
79 Записывает в LinePoints[1] значение FVector2D(LineXPos, AllottedGeometry.Size.Y)
81 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::White )
90 Возвращает RetLayerId
```

<a id="sym-392754"></a>

## SNiagaraBakerTimelineWidget::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.cpp, строка 93 · function

```
FReply SNiagaraBakerTimelineWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 93–106

```
95 Если ( FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get() )
97   Объявляет — const FVector2D LocalLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
98   Объявляет — const float NormalizeTime = LocalLocation.X / MyGeometry.Size.X;
100   Вызывает ViewModel->SetDisplayTimeFromNormalized(NormalizeTime)
102   Возвращает FReply::Handled()
105 Возвращает FReply::Unhandled()
```

<a id="sym-392755"></a>

## SNiagaraBakerTimelineWidget::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.cpp, строка 118 · function

```
FVector2D SNiagaraBakerTimelineWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 8.0f, 8.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FVector2D(8.0f, 8.0f)
```

<a id="sym-392756"></a>

## SNiagaraBakerTimelineWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.h, строка 11 · function

```
SNiagaraBakerTimelineWidget::SLATE_BEGIN_ARGS(SNiagaraBakerTimelineWidget)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-392757"></a>

## SNiagaraBakerTimelineWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.h, строка 12 · prototype

```
SNiagaraBakerTimelineWidget::SLATE_ARGUMENT(TWeakPtr<class FNiagaraBakerViewModel>,WeakViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-392758"></a>

## SNiagaraBakerTimelineWidget::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.h, строка 18 · prototype

```
int32 SNiagaraBakerTimelineWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392753)

Комментарий исходника

```
SWidget interface
```

<a id="sym-392759"></a>

## SNiagaraBakerTimelineWidget::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.h, строка 19 · prototype

```
FReply SNiagaraBakerTimelineWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392754)

<a id="sym-392760"></a>

## SNiagaraBakerTimelineWidget::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.h, строка 22 · prototype

```
FVector2D SNiagaraBakerTimelineWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392755)

Комментарий исходника

```
virtual FReply OnMouseButtonUp(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
virtual FReply OnMouseMove(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
```

<a id="sym-392761"></a>

## SNiagaraBakerTimelineWidget::SetRelativeTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerTimelineWidget.h, строка 25 · function

```
void SNiagaraBakerTimelineWidget::SetRelativeTime(float InRelativeTime)
```

Выполняет присваивание RelativeTime из InRelativeTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в RelativeTime значение InRelativeTime
```

<a id="sym-392762"></a>

## FNiagaraBakerViewportClient::FNiagaraBakerViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 32 · function

```
FNiagaraBakerViewportClient::FNiagaraBakerViewportClient(const TSharedRef<SNiagaraBakerViewport> & InOwnerViewport)
```

AST · строки 32–36

```
33 Инициализирует — : FEditorViewportClient(nullptr, nullptr, StaticCastSharedRef<SEditorViewport>(InOwnerViewport))
35 Вызывает SetViewportType(ELevelViewportType::LVT_OrthoXZ)
```

<a id="sym-392763"></a>

## FNiagaraBakerViewportClient::InputKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 38 · function

```
bool FNiagaraBakerViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 38–102

```
41 Объявляет — auto ViewModel = WeakViewModel.Pin();
42 Объявляет — UNiagaraBakerSettings* BakerSettings = ViewModel ? ViewModel->GetBakerSettings() : nullptr;
43 Если ( ViewModel->ShowRealtimePreview() && BakerSettings )
45   Объявляет — bool bForwardKeyState = false;
46   Объявляет — bool bBackwardKeyState = false;
47   Объявляет — bool bRightKeyState = false;
48   Объявляет — bool bLeftKeyState = false;
50   Объявляет — bool bLocalUpKeyState = false;
51   Объявляет — bool bLocalDownKeyState = false;
52   Объявляет — bool bZoomOutKeyState = false;
53   Объявляет — bool bZoomInKeyState = false;
55   Объявляет — bool bFocus = false;
58   Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
60     Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex> (i);
61     Обновляет bForwardKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Forward->GetActiveChord(ChordIndex)->Key)
62     Обновляет bBackwardKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Backward->GetActiveChord(ChordIndex)->Key)
63     Обновляет bRightKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Right->GetActiveChord(ChordIndex)->Key)
64     Обновляет bLeftKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Left->GetActiveChord(ChordIndex)->Key)
66     Обновляет bLocalUpKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().LocalUp->GetActiveChord(ChordIndex)->Key)
67     Обновляет bLocalDownKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().LocalDown->GetActiveChord(ChordIndex)->Key)
68     Обновляет bZoomOutKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().FovZoomOut->GetActiveChord(ChordIndex)->Key)
69     Обновляет bZoomInKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().FovZoomIn->GetActiveChord(ChordIndex)->Key)
71     Обновляет bFocus операцией |= с Viewport->KeyState(FEditorViewportCommands::Get().FocusViewportToSelection->GetActiveChord(ChordIndex)->Key)
74   Если ( BakerSettings->GetCurrentCamera().IsOrthographic() )
76     Обновляет LocalMovement.X операцией += с bLeftKeyState ? KeyboardMoveSpeed : 0.0f
77     Обновляет LocalMovement.X операцией -= с bRightKeyState ? KeyboardMoveSpeed : 0.0f
78     Обновляет LocalMovement.Y операцией += с bBackwardKeyState ? KeyboardMoveSpeed : 0.0f
79     Обновляет LocalMovement.Y операцией -= с bForwardKeyState ? KeyboardMoveSpeed : 0.0f
81   Иначе
91   Обновляет LocalZoom операцией += с bZoomOutKeyState ? KeyboardMoveSpeed : 0.0f
92   Обновляет LocalZoom операцией -= с bZoomInKeyState ? KeyboardMoveSpeed : 0.0f
95   Если (bFocus)
97     Вызывает FocusCamera()
101 Возвращает true
```

<a id="sym-392764"></a>

## FNiagaraBakerViewportClient::InputAxis

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 104 · function

```
bool FNiagaraBakerViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 104–167

```
106 Объявляет — const FKey& Key = Args.Key;
107 Объявляет — FViewport* InViewport = Args.Viewport;
108 Объявляет — const float Delta = Args.AmountDepressed;
111 Объявляет — auto ViewModel = WeakViewModel.Pin();
112 Объявляет — UNiagaraBakerSettings* BakerSettings = ViewModel ? ViewModel->GetBakerSettings() : nullptr;
113 Если ( ViewModel->ShowRealtimePreview() && BakerSettings && (Key == EKeys::MouseX || Key == EKeys::MouseY) )
115   Если (BakerSettings->GetCurrentCamera().IsOrthographic())
117     Если (InViewport->KeyState(EKeys::RightMouseButton))
120       Если (InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl))
122         Обновляет LocalZoom операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
125       Иначе
125         Если (InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt))
127           Обновляет LocalAspect операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
130         Иначе
132           Обновляет LocalMovement.X операцией += с (Key == EKeys::MouseX) ? Delta : 0.0f
133           Обновляет LocalMovement.Y операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
137   Иначе
140     Если (InViewport->KeyState(EKeys::RightMouseButton))
142       Если (InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt))
144         Обновляет LocalAspect операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
146       Иначе
148         Обновляет LocalMovement.Z операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
152     Иначе
152       Если (InViewport->KeyState(EKeys::MiddleMouseButton))
154         Обновляет LocalMovement.X операцией += с (Key == EKeys::MouseX) ? Delta : 0.0f
155         Обновляет LocalMovement.Y операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
158       Иначе
158         Если (InViewport->KeyState(EKeys::LeftMouseButton))
160           Обновляет LocalRotation.X операцией += с (Key == EKeys::MouseX) ? Delta : 0.0f
161           Обновляет LocalRotation.Y операцией += с (Key == EKeys::MouseY) ? Delta : 0.0f
166 Возвращает true
```

<a id="sym-392765"></a>

## FNiagaraBakerViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 169 · function

```
void FNiagaraBakerViewportClient::Tick(float DeltaSeconds)
```

AST · строки 169–237

```
174 Объявляет — auto ViewModel = WeakViewModel.Pin();
175 Объявляет — UNiagaraBakerSettings* BakerSettings = ViewModel ? ViewModel->GetBakerSettings() : nullptr;
176 Если ( BakerSettings )
178   Объявляет — const FMatrix ViewMatrix = BakerSettings->GetViewMatrix().Inverse();
179   Объявляет — const FVector XAxis = ViewMatrix.GetUnitAxis(EAxis::X);
180   Объявляет — const FVector YAxis = ViewMatrix.GetUnitAxis(EAxis::Y);
181   Объявляет — const FVector ZAxis = ViewMatrix.GetUnitAxis(EAxis::Z);
183   Объявляет — FNiagaraBakerCameraSettings& CurrentCamera = BakerSettings->GetCurrentCamera();
185   Объявляет — FVector WorldMovement = FVector::ZeroVector;
186   Если (CurrentCamera.IsOrthographic())
188     Объявляет — const FVector2D MoveSpeed = GetPreviewOrthoUnits();
190     Обновляет WorldMovement операцией -= с LocalMovement.X * MoveSpeed.X * XAxis
191     Обновляет WorldMovement операцией -= с LocalMovement.Y * MoveSpeed.Y * YAxis
194     Обновляет CurrentCamera.ViewportLocation операцией += с WorldMovement
196   Иначе
198     Объявляет — FRotator& WorldRotation = CurrentCamera.ViewportRotation;
199     Записывает в WorldRotation.Yaw значение FRotator::ClampAxis(WorldRotation.Yaw + LocalRotation.X)
200     Записывает в WorldRotation.Roll значение FMath::Clamp(WorldRotation.Roll + LocalRotation.Y, 0.0f, 180.0f)
202     Объявляет — const float MoveSpeed = PerspectiveMoveSpeed;
203     Обновляет WorldMovement операцией -= с LocalMovement.X * MoveSpeed * XAxis
204     Обновляет WorldMovement операцией -= с LocalMovement.Y * MoveSpeed * YAxis
206     Обновляет CurrentCamera.ViewportLocation операцией += с WorldMovement
208     Записывает в CurrentCamera.OrbitDistance значение FMath::Max(CurrentCamera.OrbitDistance + LocalMovement.Z, 0.01f)
211   Если (!FMath::IsNearlyZero(LocalZoom))
213     Если (CurrentCamera.IsPerspective())
215       Записывает в CurrentCamera.FOV значение FMath::Clamp(CurrentCamera.FOV + LocalZoom, 0.001f, 179.0f)
217     Иначе
219       Записывает в CurrentCamera.OrthoWidth значение FMath::Max(CurrentCamera.OrthoWidth + LocalZoom, 1.0f)
223   Если (!FMath::IsNearlyZero(LocalAspect))
225     Если (CurrentCamera.bUseAspectRatio)
227       Записывает в CurrentCamera.AspectRatio значение FMath::Max(CurrentCamera.AspectRatio + (LocalAspect / 50.0f), 0.01f)
233 Записывает в LocalMovement значение FVector::ZeroVector
234 Записывает в LocalZoom значение 0.0f
235 Записывает в LocalAspect значение 0.0f
236 Записывает в LocalRotation значение FVector::ZeroVector
```

<a id="sym-392766"></a>

## FNiagaraBakerViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 240 · function

```
void FNiagaraBakerViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 240–438

```
242 Вызывает Canvas->Clear(FLinearColor::Transparent)
244 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
245 Если (ViewModel == nullptr)
247   Завершает вызов без значения
250 Объявляет — UFont* DisplayFont = GetFont();
251 Объявляет — const float FontHeight = DisplayFont->GetMaxCharHeight() + 1.0f;
254 Объявляет — const UNiagaraBakerSettings* BakerSettings = ViewModel->GetBakerSettings();
255 Объявляет — const UNiagaraBakerSettings* BakerGeneratedSettings = ViewModel->GetBakerGeneratedSettings();
256 Объявляет — const float WorldTime = RelativeTime + BakerSettings->StartSeconds;
259 Объявляет — FNiagaraBakerRenderer& BakerRenderer = ViewModel->GetBakerRenderer();
260 Вызывает BakerRenderer.SetAbsoluteTime(WorldTime, ViewModel->ShowRealtimePreview())
262 Объявляет — TUniquePtr<FNiagaraBakerOutputRenderer> BakerOutputRenderer;
263 Объявляет — UNiagaraBakerOutput* BakerPreviewOutput = ViewModel->GetCurrentOutput();
264 Если (BakerPreviewOutput)
266   Вызывает BakerOutputRenderer.Reset(FNiagaraBakerRenderer::GetOutputRenderer(BakerPreviewOutput->GetClass()))
269 Объявляет — UNiagaraBakerOutput* BakerGeneratedOutput = nullptr;
270 Если ( BakerOutputRenderer.IsValid() && BakerGeneratedSettings && BakerGeneratedSettings->Outputs.IsValidIndex(ViewModel->GetCurrentOutputIndex()) )
272   Записывает в BakerGeneratedOutput значение BakerGeneratedSettings->Outputs[ViewModel->GetCurrentOutputIndex()]
273   Если ((BakerGeneratedOutput->GetClass() != BakerPreviewOutput->GetClass()) || !FMath::IsNearlyEqual(BakerSettings->DurationSeconds, BakerGeneratedSettings->DurationSeconds) )
276     Записывает в BakerGeneratedOutput значение nullptr
280 Объявляет — const float DPIScaleFactor = ShouldDPIScaleSceneCanvas() ? GetDPIScale() : 1.0f;
281 Объявляет — const FIntRect ViewRect( FMath::Floor(Canvas->GetViewRect().Min.X / DPIScaleFactor) + 2, FMath::Floor(Canvas->GetViewRect().Min.Y / DPIScaleFactor) + 2, FMath::Floor(Canvas->GetViewRect().Max.X / DPIScaleFactor) - 2, FMath::Floor(Canvas->GetViewRect().Max.Y / DPIScaleFactor) - 2 );
287 Если ( ViewRect.Width() <= 0 || ViewRect.Height() <= 0 )
289   Завершает вызов без значения
293 Записывает в PreviewViewRect значение FIntRect()
294 Записывает в GeneratedViewRect значение FIntRect()
295 Объявляет — bool bPreviewValid = false;
296 Объявляет — bool bGeneratedValid = false;
298 Объявляет — const int32 ViewWidth = ViewModel->ShowRealtimePreview() && ViewModel->ShowBakedView() ? (ViewRect.Width() >> 1) - 1 : ViewRect.Width();
300 Если (ViewModel->ShowRealtimePreview())
302   Записывает в PreviewViewRect значение FIntRect(ViewRect.Min.X, ViewRect.Min.Y, ViewRect.Min.X + ViewWidth, ViewRect.Max.Y)
303   Если (BakerOutputRenderer.IsValid())
305     Объявляет — const FIntPoint PreviewSize = BakerOutputRenderer->GetPreviewSize(BakerPreviewOutput, PreviewViewRect.Size());
306     Если (PreviewSize.SizeSquared() > 0 )
308       Записывает в bPreviewValid значение true
309       Записывает в PreviewViewRect значение ConstrainRect(PreviewViewRect, PreviewSize)
312       Если (!PreviewRenderTarget || PreviewRenderTarget->SizeX != PreviewSize.X || PreviewRenderTarget->SizeY != PreviewSize.Y)
314         Если (PreviewRenderTarget == nullptr)
316           Записывает в PreviewRenderTarget значение NewObject<UTextureRenderTarget2D>()
318         Записывает в PreviewRenderTarget->ClearColor значение FLinearColor::Transparent
319         Записывает в PreviewRenderTarget->TargetGamma значение 1.0f
320         Вызывает PreviewRenderTarget->InitCustomFormat(PreviewSize.X, PreviewSize.Y, PF_FloatRGBA, false)
326 Если (ViewModel->ShowBakedView())
328   Записывает в GeneratedViewRect значение FIntRect(ViewRect.Max.X - ViewWidth, ViewRect.Min.Y, ViewRect.Max.X, ViewRect.Max.Y)
329   Если ( BakerGeneratedOutput )
331     Объявляет — const FIntPoint GeneratedSize = BakerOutputRenderer->GetGeneratedSize(BakerGeneratedOutput, GeneratedViewRect.Size());
332     Если (GeneratedSize.SizeSquared() > 0)
334       Записывает в bGeneratedValid значение true
335       Записывает в GeneratedViewRect значение ConstrainRect(GeneratedViewRect, GeneratedSize)
338       Если (!GeneratedRenderTarget || GeneratedRenderTarget->SizeX != GeneratedSize.X || GeneratedRenderTarget->SizeY != GeneratedSize.Y)
340         Если (GeneratedRenderTarget == nullptr)
342           Записывает в GeneratedRenderTarget значение NewObject<UTextureRenderTarget2D>()
344         Записывает в GeneratedRenderTarget->ClearColor значение FLinearColor::Transparent
345         Записывает в GeneratedRenderTarget->TargetGamma значение 1.0f
346         Вызывает GeneratedRenderTarget->InitCustomFormat(GeneratedSize.X, GeneratedSize.Y, PF_FloatRGBA, false)
354 Объявляет — const bool bRGBEnabled = ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Red) || ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Green) || ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Blue);
355 Объявляет — const bool bAEnabled = ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Alpha);
356 Объявляет — const bool bAlphaBlend = bAEnabled && bRGBEnabled;
357 Объявляет — FMatrix ColorTransform;
359 Объявляет — FPlane RPlane = ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Red) ? FPlane(1.0f, 0.0f, 0.0f, 0.0f) : FPlane(0.0f, 0.0f, 0.0f, 0.0f);
360 Объявляет — FPlane GPlane = ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Green) ? FPlane(0.0f, 1.0f, 0.0f, 0.0f) : FPlane(0.0f, 0.0f, 0.0f, 0.0f);
361 Объявляет — FPlane BPlane = ViewModel->IsChannelEnabled(ENiagaraBakerColorChannel::Blue) ? FPlane(0.0f, 0.0f, 1.0f, 0.0f) : FPlane(0.0f, 0.0f, 0.0f, 0.0f);
362 Если (bAEnabled && !bRGBEnabled)
364   Записывает в RPlane значение FPlane(0.0f, 0.0f, 0.0f, 1.0f)
365   Записывает в GPlane значение FPlane(0.0f, 0.0f, 0.0f, 1.0f)
366   Записывает в BPlane значение FPlane(0.0f, 0.0f, 0.0f, 1.0f)
368 Записывает в ColorTransform значение FMatrix(RPlane, GPlane, BPlane, FPlane(0.0f, 0.0f, 0.0f, 1.0f))
372 Если (ViewModel->ShowRealtimePreview())
374   Вызывает ClearViewArea(Canvas, PreviewViewRect)
376   Объявляет — TOptional<FString> ErrorString;
377   Если ( BakerOutputRenderer.IsValid() && bPreviewValid )
379     Вызывает BakerOutputRenderer->RenderPreview(BakerPreviewOutput, BakerRenderer, PreviewRenderTarget, ErrorString)
380     Если (ErrorString.IsSet() == false)
382       Объявляет — const FVector2D HalfPixel(0.5f / float(PreviewRenderTarget->GetSurfaceWidth()), 0.5f / float(PreviewRenderTarget->GetSurfaceHeight()));
383       Объявляет — FCanvasTileItem TileItem( FVector2D(PreviewViewRect.Min.X, PreviewViewRect.Min.Y), PreviewRenderTarget->GetResource(), FVector2D(PreviewViewRect.Width(), PreviewViewRect.Height()), FVector2D(HalfPixel.X, HalfPixel.Y), FVector2D(1.0f - HalfPixel.X, 1.0f - HalfPixel.Y), FLinearColor::White );
391       Записывает в TileItem.BatchedElementParameters значение new FBatchedElementNiagaraSimple(ColorTransform, bAlphaBlend)
392       Вызывает Canvas->DrawItem(TileItem)
395   Иначе
397     Записывает в ErrorString значение TEXT("No output selected or the preview is invalid.")
400   Вызывает DrawViewportText(Canvas, PreviewViewRect, TEXT("Live Sim"), ErrorString.Get(FString()))
402   Вызывает DrawRectBorder(Canvas, PreviewViewRect)
406 Если (ViewModel->ShowBakedView())
408   Вызывает ClearViewArea(Canvas, GeneratedViewRect)
410   Объявляет — TOptional<FString> ErrorString;
411   Если ( BakerGeneratedOutput && bGeneratedValid )
413     Вызывает BakerOutputRenderer->RenderGenerated(BakerGeneratedOutput, BakerRenderer, GeneratedRenderTarget, ErrorString)
414     Если (ErrorString.IsSet() == false)
416       Объявляет — const FVector2D HalfPixel(0.5f / float(GeneratedRenderTarget->GetSurfaceWidth()), 0.5f / float(GeneratedRenderTarget->GetSurfaceHeight()));
417       Объявляет — FCanvasTileItem TileItem( FVector2D(GeneratedViewRect.Min.X, GeneratedViewRect.Min.Y), GeneratedRenderTarget->GetResource(), FVector2D(GeneratedViewRect.Width(), GeneratedViewRect.Height()), FVector2D(HalfPixel.X, HalfPixel.Y), FVector2D(1.0f - HalfPixel.X, 1.0f - HalfPixel.Y), FLinearColor::White );
425       Записывает в TileItem.BatchedElementParameters значение new FBatchedElementNiagaraSimple(ColorTransform, bAlphaBlend)
426       Вызывает Canvas->DrawItem(TileItem)
429   Иначе
431     Записывает в ErrorString значение TEXT("No output or output not generated.\nPlease bake to generate the output")
434   Вызывает DrawViewportText(Canvas, GeneratedViewRect, TEXT("Baked Sim"), ErrorString.Get(FString()))
436   Вызывает DrawRectBorder(Canvas, GeneratedViewRect)
```

<a id="sym-392767"></a>

## FNiagaraBakerViewportClient::ConstrainRect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 440 · function

```
FIntRect FNiagaraBakerViewportClient::ConstrainRect(const FIntRect & InRect,FIntPoint InSize) const
```

AST · строки 440–450

```
442 Объявляет — const float Scale = FMath::Min(float(InRect.Width()) / float(InSize.X), float(InRect.Height()) / float(InSize.Y));
443 Объявляет — const FIntPoint ScaledSize(FMath::FloorToInt(float(InSize.X) * Scale), FMath::FloorToInt(float(InSize.Y) * Scale));
444 Объявляет — FIntPoint RectMin( InRect.Min.X + ((InRect.Width() - ScaledSize.X) >> 1), InRect.Min.Y + ((InRect.Height() - ScaledSize.Y) >> 1) );
449 Возвращает FIntRect(RectMin, RectMin + ScaledSize)
```

<a id="sym-392768"></a>

## FNiagaraBakerViewportClient::ClearViewArea

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 452 · function

```
void FNiagaraBakerViewportClient::ClearViewArea(FCanvas * Canvas,const FIntRect & InRect)
```

AST · строки 452–466

```
454 Объявляет — UTexture2D* Texture = nullptr;
455 Объявляет — FLinearColor Color = ClearColor;
456 Объявляет — FVector2D EndUV(1.0f, 1.0f);
458 Если (WeakViewModel.Pin()->IsCheckerboardEnabled())
460   Записывает в Texture значение GetCheckerboardTexture()
461   Записывает в Color значение FLinearColor::White
462   Записывает в EndUV.X значение float(InRect.Width()) / float(FMath::Max(Texture->GetSizeX(), 1))
463   Записывает в EndUV.Y значение float(InRect.Height()) / float(FMath::Max(Texture->GetSizeY(), 1))
465 Вызывает Canvas->DrawTile(InRect.Min.X, InRect.Min.Y, InRect.Width(), InRect.Height(), 0.0f, 0.0f, EndUV.X, EndUV.Y, Color, Texture ? Texture->GetResource() : nullptr, false)
```

<a id="sym-392769"></a>

## FNiagaraBakerViewportClient::GetStringSize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 468 · function

```
FVector2f FNiagaraBakerViewportClient::GetStringSize(UFont * Font,const TCHAR * Text)
```

AST · строки 468–503

```
470 Объявляет — FVector2f MaxSize = FVector2f::ZeroVector;
471 Объявляет — FVector2f CurrSize = FVector2f::ZeroVector;
473 Объявляет — const float fAdvanceHeight = Font->GetMaxCharHeight();
474 Объявляет — const TCHAR* PrevChar = nullptr;
475 Цикл с условием — while (*Text)
477   Если (*Text == '\n')
479     Записывает в CurrSize.X значение 0.0f
480     Записывает в CurrSize.Y значение CurrSize.Y + fAdvanceHeight
481     Записывает в PrevChar значение nullptr
482     Операция — ++Text
483     Переходит к следующей итерации — continue;
486   Объявляет — float TmpWidth, TmpHeight;
487   Вызывает Font->GetCharSize(*Text, TmpWidth, TmpHeight)
489   Объявляет — int8 CharKerning = 0;
490   Если (PrevChar)
492     Записывает в CharKerning значение Font->GetCharKerning(*PrevChar, *Text)
495   Обновляет CurrSize.X операцией += с TmpWidth + CharKerning
496   Записывает в MaxSize.X значение FMath::Max(MaxSize.X, CurrSize.X)
497   Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, CurrSize.Y + TmpHeight)
499   Записывает в PrevChar значение Text++
502 Возвращает MaxSize
```

<a id="sym-392770"></a>

## FNiagaraBakerViewportClient::DrawViewportText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 505 · function

```
void FNiagaraBakerViewportClient::DrawViewportText(FCanvas * Canvas,FIntRect ViewportRect,FStringView InfoString,FStringView ErrorString)
```

AST · строки 505–535

```
508 Объявляет — const bool bShowInfoString = WeakViewModel.Pin()->ShowInfoText() && !InfoString.IsEmpty();
509 Объявляет — const bool bShowErrorString = !ErrorString.IsEmpty();
510 Если ( !bShowInfoString && !bShowErrorString )
512   Завершает вызов без значения
516 Вызывает Canvas->Flush_GameThread()
518 Объявляет — UFont* Font = GetFont();
520 Если (bShowInfoString)
522   Объявляет — const FIntPoint TextPosition(ViewportRect.Min.X + 3, ViewportRect.Min.Y + 3);
523   Вызывает Canvas->DrawShadowedString(TextPosition.X, TextPosition.Y, InfoString.GetData(), Font, FLinearColor::White)
526 Если (bShowErrorString)
528   Объявляет — const FVector2f StringSize = GetStringSize(Font, ErrorString.GetData());
529   Объявляет — const FIntPoint TextCenter(ViewportRect.Min.X + (ViewportRect.Width() >> 1), ViewportRect.Min.Y + (ViewportRect.Height() >> 1));
530   Вызывает Canvas->DrawShadowedString(TextCenter.X - int32(StringSize.X * 0.5f), TextCenter.Y - int32(StringSize.Y * 0.5f), ErrorString.GetData(), Font, FLinearColor::White)
533 Вызывает Canvas->Flush_GameThread()
534 Вызывает Canvas->SetRenderTargetScissorRect(FIntRect(0, 0, 0, 0))
```

<a id="sym-392771"></a>

## FNiagaraBakerViewportClient::DrawRectBorder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 537 · function

```
void FNiagaraBakerViewportClient::DrawRectBorder(FCanvas * Canvas,const FIntRect & Rect)
```

AST · строки 537–544

```
539 Вызывает Canvas->DrawTile(Rect.Min.X - 1, Rect.Min.Y - 1, 1, Rect.Size().Y + 2, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White)
540 Вызывает Canvas->DrawTile(Rect.Max.X + 1, Rect.Min.Y - 1, 1, Rect.Size().Y + 2, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White)
542 Вызывает Canvas->DrawTile(Rect.Min.X - 1, Rect.Min.Y - 1, Rect.Size().X + 2, 1, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White)
543 Вызывает Canvas->DrawTile(Rect.Min.X - 1, Rect.Max.Y + 1, Rect.Size().X + 2, 1, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::White)
```

<a id="sym-392772"></a>

## FNiagaraBakerViewportClient::GetCheckerboardTexture

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 546 · function

```
UTexture2D * FNiagaraBakerViewportClient::GetCheckerboardTexture()
```

AST · строки 546–553

```
548 Если (CheckerboardTexture == nullptr)
550   Записывает в CheckerboardTexture значение FImageUtils::CreateCheckerboardTexture(CheckerboardColorOne, CheckerboardColorTwo, CheckerSize)
552 Возвращает CheckerboardTexture
```

<a id="sym-392773"></a>

## FNiagaraBakerViewportClient::DestroyCheckerboardTexture

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 555 · function

```
void FNiagaraBakerViewportClient::DestroyCheckerboardTexture()
```

AST · строки 555–566

```
557 Если (CheckerboardTexture)
559   Если (CheckerboardTexture->GetResource())
561     Вызывает CheckerboardTexture->ReleaseResource()
563   Вызывает CheckerboardTexture->MarkAsGarbage()
564   Записывает в CheckerboardTexture значение nullptr
```

<a id="sym-392774"></a>

## FNiagaraBakerViewportClient::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 568 · function

```
void FNiagaraBakerViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 568–575

```
570 Вызывает FEditorViewportClient::AddReferencedObjects(Collector)
572 Вызывает Collector.AddReferencedObject(CheckerboardTexture)
573 Вызывает Collector.AddReferencedObject(PreviewRenderTarget)
574 Вызывает Collector.AddReferencedObject(GeneratedRenderTarget)
```

<a id="sym-392775"></a>

## FNiagaraBakerViewportClient::FocusCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 577 · function

```
void FNiagaraBakerViewportClient::FocusCamera()
```

AST · строки 577–602

```
579 Объявляет — auto ViewModel = WeakViewModel.Pin();
580 Объявляет — UNiagaraBakerSettings* BakerSettings = ViewModel ? ViewModel->GetBakerSettings() : nullptr;
581 Объявляет — UNiagaraComponent* NiagaraComponent = ViewModel->GetBakerRenderer().GetPreviewComponent();
582 Если (ViewModel->ShowRealtimePreview() && BakerSettings && NiagaraComponent )
585   Объявляет — const FBoxSphereBounds ComponentBounds = NiagaraComponent->CalcBounds(NiagaraComponent->GetComponentTransform());
586   Объявляет — FNiagaraBakerCameraSettings& CurrentCamera = BakerSettings->GetCurrentCamera();
587   Если (CurrentCamera.IsOrthographic() )
589     Записывает в CurrentCamera.ViewportLocation значение ComponentBounds.Origin
590     Записывает в CurrentCamera.OrthoWidth значение ComponentBounds.SphereRadius * 2.0f
592   Иначе
594     Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(CurrentCamera.FOV) * 0.5f;
595     Объявляет — const float CameraDistance = ComponentBounds.SphereRadius / FMath::Tan(HalfFOVRadians);
598     Записывает в CurrentCamera.ViewportLocation значение ComponentBounds.Origin
599     Записывает в CurrentCamera.OrbitDistance значение CameraDistance
```

<a id="sym-392776"></a>

## FNiagaraBakerViewportClient::GetPreviewOrthoUnits

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 604 · function

```
FVector2D FNiagaraBakerViewportClient::GetPreviewOrthoUnits() const
```

AST · строки 604–618

```
606 Объявляет — FVector2D OrthoUnits = FVector2D::ZeroVector;
608 Объявляет — auto ViewModel = WeakViewModel.Pin();
609 Объявляет — const UNiagaraBakerSettings* BakerSettings = ViewModel ? ViewModel->GetBakerSettings() : nullptr;
610 Если (BakerSettings && (PreviewViewRect.Area() > 0))
612   Объявляет — const FNiagaraBakerCameraSettings& CurrentCamera = BakerSettings->GetCurrentCamera();
613   Объявляет — const float AspectRatioY = CurrentCamera.bUseAspectRatio ? CurrentCamera.AspectRatio : 1.0f;
614   Записывает в OrthoUnits.X значение CurrentCamera.OrthoWidth / float(PreviewViewRect.Width())
615   Записывает в OrthoUnits.Y значение CurrentCamera.OrthoWidth * AspectRatioY / float(PreviewViewRect.Height())
617 Возвращает OrthoUnits
```

<a id="sym-392777"></a>

## FNiagaraBakerViewportClient::GetWorld

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 621 · function

```
UWorld * FNiagaraBakerViewportClient::GetWorld() const
```

AST · строки 621–625

```
623 Объявляет — auto ViewModel = WeakViewModel.Pin();
624 Возвращает ViewModel ? ViewModel->GetBakerRenderer().GetPreviewComponent()->GetWorld() : nullptr
```

<a id="sym-392778"></a>

## FNiagaraBakerViewportClient::GetFont

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 627 · function

```
UFont * FNiagaraBakerViewportClient::GetFont() const
```

Возвращает результат GetStatsFont без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–627

```
627 Возвращает GetStatsFont()
```

<a id="sym-392779"></a>

## SNiagaraBakerViewport::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 659 · function

```
void SNiagaraBakerViewport::Construct(const FArguments & InArgs)
```

AST · строки 659–665

```
661 Записывает в WeakViewModel значение InArgs._WeakViewModel
663 Объявляет — SEditorViewport::FArguments ParentArgs;
664 Вызывает SEditorViewport::Construct(ParentArgs)
```

<a id="sym-392780"></a>

## SNiagaraBakerViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 667 · function

```
TSharedRef<FEditorViewportClient> SNiagaraBakerViewport::MakeEditorViewportClient()
```

AST · строки 667–673

```
669 Записывает в ViewportClient значение MakeShareable(new FNiagaraBakerViewportClient(SharedThis(this)))
670 Записывает в ViewportClient->WeakViewModel значение WeakViewModel
672 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-392781"></a>

## SNiagaraBakerViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 675 · function

```
void SNiagaraBakerViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 675–684

```
677 Записывает в ViewportClient->bNeedsRedraw значение true
679 Если (FSlateThrottleManager::Get().IsAllowingExpensiveTasks())
681   Вызывает ViewportClient->Tick(InDeltaTime)
682   Вызывает GEditor->UpdateSingleViewportClient(ViewportClient.Get(), /*bInAllowNonRealtimeViewportToDraw=*/ true, /*bLinkedOrthoMovement=*/ false)
```

<a id="sym-392782"></a>

## SNiagaraBakerViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 686 · function

```
TSharedRef<SEditorViewport> SNiagaraBakerViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает SharedThis(this)
```

<a id="sym-392783"></a>

## SNiagaraBakerViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 691 · function

```
TSharedPtr<FExtender> SNiagaraBakerViewport::GetExtenders() const
```

AST · строки 691–695

```
693 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
694 Возвращает Result
```

<a id="sym-392784"></a>

## SNiagaraBakerViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 697 · function

```
void SNiagaraBakerViewport::OnFloatingButtonClicked()
```

AST · строки 697–699

```
698 Пустое тело функции.
```

<a id="sym-392785"></a>

## SNiagaraBakerViewport::RefreshView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.cpp, строка 701 · function

```
void SNiagaraBakerViewport::RefreshView(const float RelativeTime,const float DeltaTime)
```

AST · строки 701–705

```
703 Записывает в ViewportClient->RelativeTime значение RelativeTime
704 Записывает в ViewportClient->DeltaTime значение DeltaTime
```

<a id="sym-392786"></a>

## SNiagaraBakerViewport::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 17 · function

```
SNiagaraBakerViewport::SLATE_BEGIN_ARGS(SNiagaraBakerViewport)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-392787"></a>

## SNiagaraBakerViewport::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 18 · prototype

```
SNiagaraBakerViewport::SLATE_ARGUMENT(TWeakPtr<FNiagaraBakerViewModel>,WeakViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-392788"></a>

## SNiagaraBakerViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 24 · prototype

```
void SNiagaraBakerViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0393.md#sym-392781)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-392789"></a>

## SNiagaraBakerViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 25 · prototype

```
TSharedRef<FEditorViewportClient> SNiagaraBakerViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0393.md#sym-392780)

<a id="sym-392790"></a>

## SNiagaraBakerViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 30 · prototype

```
TSharedRef<SEditorViewport> SNiagaraBakerViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0393.md#sym-392782)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-392791"></a>

## SNiagaraBakerViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 31 · prototype

```
TSharedPtr<FExtender> SNiagaraBakerViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392783)

<a id="sym-392792"></a>

## SNiagaraBakerViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 32 · prototype

```
void SNiagaraBakerViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0393.md#sym-392784)

<a id="sym-392793"></a>

## SNiagaraBakerViewport::RefreshView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerViewport.h, строка 35 · prototype

```
void SNiagaraBakerViewport::RefreshView(const float RelativeTime,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0393.md#sym-392785)

<a id="sym-392794"></a>

## NiagaraBakerWidgetLocal::MakeSpinBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 38 · function

```
TSharedRef<SWidget> NiagaraBakerWidgetLocal::MakeSpinBox(TOptional<TType> MinValue,TOptional<TType> MaxValue,TOptional<TType> MinSliderValue,TOptional<TType> MaxSliderValue,TAttribute<TType> GetValue,typename SSpinBox<TType>::FOnValueChanged SetValue)
```

AST · строки 38–57

```
40 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<TType>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(MinSliderValue) .MaxSliderValue(MaxSliderValue) .Value(GetValue) .OnValueChanged(SetValue) ] ]
```

<a id="sym-392795"></a>

## NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 62 · prototype

```
NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::DECLARE_DELEGATE_RetVal(TType,FGetter)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (TType,FGetter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-392796"></a>

## NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 63 · prototype

```
NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::DECLARE_DELEGATE_OneParam(FSetter,TType)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetter,TType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-392797"></a>

## NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 65 · function

```
TSharedRef<SWidget> NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::Construct(FGetter GetValue,FSetter SetValue,TOptional<TType> MinValue=TOptional<TType> (),TOptional<TType> MaxValue=TOptional<TType> (),TOptional<TType> MinSliderValue=TOptional<TType> (),TOptional<TType> MaxSliderValue=TOptional<TType> ())
```

AST · строки 65–93

```
67 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
69 Цикл — for ( int i=0; i < NumElements; ++i )
71   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f / float(NumElements)) .MaxWidth(60.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(MinValue.IsSet() ? MinValue.GetValue()[i] : TOptional<float>()) .MaxValue(MaxValue.IsSet() ? MaxValue.GetValue()[i] : TOptional<float>()) .MinSliderValue(MinSliderValue.IsSet() ? MinSliderValue.GetValue()[i] : TOptional<float>()) .MaxSliderValue(MaxSliderValue.IsSet() ? MaxSliderValue.GetValue()[i] : TOptional<float>()) .Value_Lambda([=]() { return GetValue.Execute()[i]; }) .OnValueChanged_Lambda([=](float InValue) { FVector VectorValue = GetValue.Execute(); VectorValue[i] = InValue; SetValue.Execute(VectorValue); }) ]
86 Возвращает SNew(SBox) .WidthOverride(180.0f) .HAlign(HAlign_Right) [ HorizontalBox ]
```

<a id="sym-392798"></a>

## NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::Construct::__anon9e56281e0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 81 · function

```
NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::Construct::__anon9e56281e0102()
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [=]
81 Возвращает GetValue.Execute()[i]
```

<a id="sym-392799"></a>

## NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::Construct::__anon9e56281e0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 82 · function

```
NiagaraBakerWidgetLocal::FMakeVectorBoxHelper::Construct::__anon9e56281e0202(float InValue)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [=]
82 Объявляет — FVector VectorValue = GetValue.Execute();
82 Записывает в VectorValue[i] значение InValue
82 Вызывает SetValue.Execute(VectorValue)
```

<a id="sym-392800"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 100 · prototype

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::DECLARE_DELEGATE_RetVal(FRotator,FGetter)
```

Явное объявление · строки 100–100

```
Объявляет одноадресный делегат. Аргументы объявления — (FRotator,FGetter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-392801"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 101 · prototype

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::DECLARE_DELEGATE_OneParam(FSetter,FRotator)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetter,FRotator). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-392802"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 103 · function

```
TSharedRef<SWidget> NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct(FGetter GetValue,FSetter SetValue)
```

AST · строки 103–139

```
105 Возвращает SNew(SBox) .WidthOverride(180.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f / float(3.0f)) .MaxWidth(60.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .Value_Lambda([=]() { return GetValue.Execute().Pitch; }) .OnValueChanged_Lambda([=](float InValue) { FRotator VectorValue = GetValue.Execute(); VectorValue.Pitch = InValue; SetValue.Execute(VectorValue); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f / float(3.0f)) .MaxWidth(60.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .Value_Lambda([=]() { return GetValue.Execute().Yaw; }) .OnValueChanged_Lambda([=](float InValue) { FRotator VectorValue = GetValue.Execute(); VectorValue.Yaw = InValue; SetValue.Execute(VectorValue); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f / float(3.0f)) .MaxWidth(60.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .Value_Lambda([=]() { return GetValue.Execute().Roll; }) .OnValueChanged_Lambda([=](float InValue) { FRotator VectorValue = GetValue.Execute(); VectorValue.Roll = InValue; SetValue.Execute(VectorValue); }) ] ]
```

<a id="sym-392803"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 117 · function

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0302()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [=]
117 Возвращает GetValue.Execute().Pitch
```

<a id="sym-392804"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 118 · function

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0402(float InValue)
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [=]
118 Объявляет — FRotator VectorValue = GetValue.Execute();
118 Записывает в VectorValue.Pitch значение InValue
118 Вызывает SetValue.Execute(VectorValue)
```

<a id="sym-392805"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 126 · function

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0502()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [=]
126 Возвращает GetValue.Execute().Yaw
```

<a id="sym-392806"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 127 · function

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0602(float InValue)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [=]
127 Объявляет — FRotator VectorValue = GetValue.Execute();
127 Записывает в VectorValue.Yaw значение InValue
127 Вызывает SetValue.Execute(VectorValue)
```

<a id="sym-392807"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 135 · function

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0702()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [=]
135 Возвращает GetValue.Execute().Roll
```

<a id="sym-392808"></a>

## NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 136 · function

```
NiagaraBakerWidgetLocal::FMakeRotatorBox::Construct::__anon9e56281e0802(float InValue)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [=]
136 Объявляет — FRotator VectorValue = GetValue.Execute();
136 Записывает в VectorValue.Roll значение InValue
136 Вызывает SetValue.Execute(VectorValue)
```

<a id="sym-392809"></a>

## NiagaraBakerWidgetLocal::MakeChannelWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 142 · function

```
TSharedRef<SWidget> NiagaraBakerWidgetLocal::MakeChannelWidget(TWeakPtr<FNiagaraBakerViewModel> WeakViewModel)
```

AST · строки 142–209

```
144 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
146 Объявляет — static const FText ChannelLetter[int(ENiagaraBakerColorChannel::Num)] = { FText::FromString("R"), FText::FromString("G"), FText::FromString("B"), FText::FromString("A") };
148 Цикл — for ( int32 i=0; i < int(ENiagaraBakerColorChannel::Num); ++i )
150   Объявляет — const ENiagaraBakerColorChannel Channel = ENiagaraBakerColorChannel(i);
152   Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "TextureEditor.ChannelButtonStyle") //.BorderBackgroundColor_Lambda( // [WeakViewModel, Channel]() -> FLinearColor // { // FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get(); // return ViewModel && ViewModel->IsChannelEnabled(Channel) ? FLinearColor::Gray : FLinearColor::Gray; // } //) .ForegroundColor_Lambda( [WeakViewModel, Channel]() -> FLinearColor { FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get(); if ( ViewModel && ViewModel->IsChannelEnabled(Channel) ) { switch (Channel) { case ENiagaraBakerColorChannel::Red: return FLinearColor::Red; case ENiagaraBakerColorChannel::Green: return FLinearColor::Green; case ENiagaraBakerColorChannel::Blue: return FLinearColor::Blue; case ENiagaraBakerColorChannel::Alpha: return FLinearColor::White; } } return FLinearColor::Black; } ) .OnCheckStateChanged_Lambda( [WeakViewModel, Channel](ECheckBoxState CheckState) { if ( FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get() ) { ViewModel->SetChannelEnabled(Channel, CheckState == ECheckBoxState::Checked); } } ) .IsChecked_Lambda( [WeakViewModel, Channel]() -> ECheckBoxState { FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get(); const bool bEnabled = ViewModel ? ViewModel->IsChannelEnabled(Channel) : false; return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TextureEditor.ChannelButtonFont")) .Text(ChannelLetter[i]) ] ]
208 Возвращает HorizontalBox
```

<a id="sym-392810"></a>

## NiagaraBakerWidgetLocal::MakeChannelWidget::__anon9e56281e0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 168 · function

```
FLinearColor NiagaraBakerWidgetLocal::MakeChannelWidget::__anon9e56281e0902()
```

Лямбда AST · строки 168–181

```
167 Захват лямбды — [WeakViewModel, Channel]
169 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
170 Если ( ViewModel && ViewModel->IsChannelEnabled(Channel) )
172   Выбор ветви — switch (Channel)
174     Ветка ENiagaraBakerColorChannel::Red
174       Возвращает FLinearColor::Red
175     Ветка ENiagaraBakerColorChannel::Green
175       Возвращает FLinearColor::Green
176     Ветка ENiagaraBakerColorChannel::Blue
176       Возвращает FLinearColor::Blue
177     Ветка ENiagaraBakerColorChannel::Alpha
177       Возвращает FLinearColor::White
180 Возвращает FLinearColor::Black
```

<a id="sym-392811"></a>

## NiagaraBakerWidgetLocal::MakeChannelWidget::__anon9e56281e0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 185 · function

```
NiagaraBakerWidgetLocal::MakeChannelWidget::__anon9e56281e0a02(ECheckBoxState CheckState)
```

Лямбда AST · строки 185–190

```
184 Захват лямбды — [WeakViewModel, Channel]
186 Если ( FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get() )
188   Вызывает ViewModel->SetChannelEnabled(Channel, CheckState == ECheckBoxState::Checked)
```

<a id="sym-392812"></a>

## NiagaraBakerWidgetLocal::MakeChannelWidget::__anon9e56281e0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 194 · function

```
ECheckBoxState NiagaraBakerWidgetLocal::MakeChannelWidget::__anon9e56281e0b02()
```

Лямбда AST · строки 194–198

```
193 Захват лямбды — [WeakViewModel, Channel]
195 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
196 Объявляет — const bool bEnabled = ViewModel ? ViewModel->IsChannelEnabled(Channel) : false;
197 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-392813"></a>

## SNiagaraBakerWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 214 · function

```
void SNiagaraBakerWidget::Construct(const FArguments & InArgs)
```

AST · строки 214–406

```
216 Записывает в WeakViewModel значение InArgs._WeakViewModel
217 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
218 Вызывает check(ViewModel)
220 Записывает в OnCurrentOutputIndexChangedHandle значение ViewModel->OnCurrentOutputChanged.AddSP(this, &SNiagaraBakerWidget::RefreshWidget)
222 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
223 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::Get().LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
226 Объявляет — FSlimHorizontalToolBarBuilder BakerToolbarBuilder(MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
227 Вызывает BakerToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([this]() { OnCapture(); })), NAME_None, FText::GetEmpty(), //LOCTEXT("Bake", "Bake"), LOCTEXT("BakeTooltip", "Run the bake process"), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.BakerIcon") )
235 Вызывает BakerToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraBakerWidget::MakeSettingsMenu), FText::GetEmpty(), LOCTEXT("SettingsToolTip", "Modify baker settings"), FSlateIcon(FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.BakerSettings") )
243 Вызывает BakerToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraBakerWidget::MakeCameraModeMenu), TAttribute<FText>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCurrentCameraModeText), LOCTEXT("CameraModeToolTip", "Change the camera used to render from"), TAttribute<FSlateIcon>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCurrentCameraModeIcon) )
251 Вызывает BakerToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraBakerWidget::MakeViewOptionsMenu), FText::GetEmpty(), LOCTEXT("ViewOptionsToolTip", "Modify view options"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visibility") )
260 Вызывает BakerToolbarBuilder.BeginSection(NAME_None)
262 Вызывает BakerToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraBakerWidget::MakeOutputSelectMenu), TAttribute<FText>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCurrentOutputText), LOCTEXT("CurrentOutputTooltip", "Select which output is currently visible in the preview area"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit") )
269 Вызывает BakerToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SNiagaraBakerWidget::MakeAddOutputMenu), FText::GetEmpty(), LOCTEXT("AddOutputTooltip", "Add a new output to bake"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") )
276 Вызывает BakerToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::RemoveCurrentOutput), FCanExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::CanRemoveCurrentOutput) ), NAME_None, FText::GetEmpty(), LOCTEXT("RemoveOutputTooltip", "Delete the currently selected output"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete") )
287 Вызывает BakerToolbarBuilder.EndSection()
290 Вызывает BakerToolbarBuilder.BeginSection(NAME_None)
292 Вызывает BakerToolbarBuilder.AddWidget(NiagaraBakerWidgetLocal::MakeChannelWidget(WeakViewModel))
294 Вызывает BakerToolbarBuilder.EndSection()
297 Вызывает BakerToolbarBuilder.BeginSection(NAME_None)
299 Вызывает BakerToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SNiagaraBakerWidget::HasWarnings) ), FOnGetContent::CreateSP(this, &SNiagaraBakerWidget::MakeWarningsMenu), LOCTEXT("Warnings", "Warnings"), LOCTEXT("WarningsToolTip", "Contains any warnings that may need attention"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.WarningWithColor") )
312 Вызывает BakerToolbarBuilder.EndSection()
316 Объявляет — FDetailsViewArgs DetailsArgs;
317 Записывает в DetailsArgs.bHideSelectionTip значение true
318 Записывает в DetailsArgs.bAllowSearch значение false
320 Записывает в BakerSettingsDetails значение PropertyModule.CreateDetailView(DetailsArgs)
321 Вызывает FNiagaraBakerOutputRegistry::Get().RegisterCustomizations(BakerSettingsDetails.Get())
325 Объявляет — FTransportControlArgs TransportControlArgs;
326 Вызывает TransportControlArgs.OnGetPlaybackMode.BindLambda([&]() -> EPlaybackMode::Type { return PlaybackMode; })
327 Вызывает TransportControlArgs.OnBackwardEnd.BindSP(this, &SNiagaraBakerWidget::OnTransportBackwardEnd)
328 Вызывает TransportControlArgs.OnBackwardStep.BindSP(this, &SNiagaraBakerWidget::OnTransportBackwardStep)
329 Вызывает TransportControlArgs.OnBackwardPlay.BindSP(this, &SNiagaraBakerWidget::OnTransportBackwardPlay)
330 Вызывает TransportControlArgs.OnForwardPlay.BindSP(this, &SNiagaraBakerWidget::OnTransportForwardPlay)
331 Вызывает TransportControlArgs.OnForwardStep.BindSP(this, &SNiagaraBakerWidget::OnTransportForwardStep)
332 Вызывает TransportControlArgs.OnForwardEnd.BindSP(this, &SNiagaraBakerWidget::OnTransportForwardEnd)
333 Вызывает TransportControlArgs.OnToggleLooping.BindSP(this, &SNiagaraBakerWidget::OnTransportToggleLooping)
334 Вызывает TransportControlArgs.OnGetLooping.BindSP(ViewModel, &FNiagaraBakerViewModel::IsPlaybackLooping)
336 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardEnd))
337 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardStep))
338 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardPlay))
339 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardPlay))
340 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardStep))
341 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardEnd))
342 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::Loop))
344 Записывает в TransportControlArgs.bAreButtonsFocusable значение false
346 Записывает в TransportControls значение EditorWidgetsModule.CreateTransportControl(TransportControlArgs)
351 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ BakerToolbarBuilder.MakeWidget() ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .ResizeMode(ESplitterResizeMode::Fill) + SSplitter::Slot() .Value(0.70f) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ViewportWidget, SNiagaraBakerViewport) .WeakViewModel(WeakViewModel) ] ] +SSplitter::Slot() .Value(0.30f) [ BakerSettingsDetails.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() [ MakeSettingsWidget() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ TransportControls.ToSharedRef() ] +SHorizontalBox::Slot() [ SAssignNew(TimelineWidget, SNiagaraBakerTimelineWidget) .WeakViewModel(WeakViewModel) ] ] ]
405 Вызывает RefreshWidget()
```

<a id="sym-392814"></a>

## SNiagaraBakerWidget::Construct::__anon9e56281e0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 228 · function

```
SNiagaraBakerWidget::Construct::__anon9e56281e0c02()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Вызывает OnCapture()
```

<a id="sym-392815"></a>

## SNiagaraBakerWidget::Construct::__anon9e56281e0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 326 · function

```
EPlaybackMode::Type SNiagaraBakerWidget::Construct::__anon9e56281e0d02()
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [&]
326 Возвращает PlaybackMode
```

<a id="sym-392816"></a>

## SNiagaraBakerWidget::~SNiagaraBakerWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 408 · function

```
SNiagaraBakerWidget::~SNiagaraBakerWidget()
```

AST · строки 408–414

```
410 Если ( FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get() )
412   Вызывает ViewModel->OnCurrentOutputChanged.Remove(OnCurrentOutputIndexChangedHandle)
```

<a id="sym-392817"></a>

## SNiagaraBakerWidget::MakeSettingsWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 416 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeSettingsWidget()
```

AST · строки 416–538

```
418 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
419 Вызывает check(ViewModel != nullptr)
421 Объявляет — const FString DocLink = TEXT("Shared/Editors/NiagaraBaker");
423 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TimeRange", "Time Range")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<float>) .MinDesiredWidth(50.0f) .MinValue(0.0f) .MinSliderValue(0.0f) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(ViewModel, &FNiagaraBakerViewModel::GetTimelineStart) .OnValueChanged(ViewModel, &FNiagaraBakerViewModel::SetTimelineStart) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<float>) .MinDesiredWidth(50.0f) .MinValue(0.0f) .MinSliderValue(0.0f) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(ViewModel, &FNiagaraBakerViewModel::GetTimelineEnd) .OnValueChanged(ViewModel, &FNiagaraBakerViewModel::SetTimelineEnd) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("FramesPerDimension", "Frames Per Dimension")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<int32>) .MinDesiredWidth(50.0f) .MinValue(1) .MinSliderValue(1) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(ViewModel, &FNiagaraBakerViewModel::GetFramesOnX) .OnValueChanged(ViewModel, &FNiagaraBakerViewModel::SetFramesOnX) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<int32>) .MinDesiredWidth(50.0f) .MinValue(1) .MinSliderValue(1) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(ViewModel, &FNiagaraBakerViewModel::GetFramesOnY) .OnValueChanged(ViewModel, &FNiagaraBakerViewModel::SetFramesOnY) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("PlaybackRate", "Playback Rate")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<float>) .MinDesiredWidth(50.0f) .MinValue(0.0f) .MinSliderValue(0.0f) .MaxValue(10.0f) .MaxSliderValue(10.0f) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(ViewModel, &FNiagaraBakerViewModel::GetPlaybackRate) .OnValueChanged(ViewModel, &FNiagaraBakerViewModel::SetPlaybackRate) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SNiagaraBakerWidget::GetCurrentTimeText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("CurrentTimeSecondsTooltip", "Current time in seconds"), nullptr, DocLink, "CurrentTimeText")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SNiagaraBakerWidget::GetCurrentFrameText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("CurrentFrameTooltip", "Current frame we are rendering, this is the baked frame index not the preview frame"), nullptr, DocLink, "CurrentFrameText")) ]
```

<a id="sym-392818"></a>

## SNiagaraBakerWidget::MakeCameraModeMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 540 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeCameraModeMenu()
```

AST · строки 540–594

```
542 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
543 Вызывает check(ViewModel != nullptr)
545 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
547 Если ( UNiagaraBakerSettings* BakerSettings = ViewModel->GetBakerSettings() )
549   Цикл — for (int i = 0; i < BakerSettings->CameraSettings.Num(); ++i)
551     Если ( i == int32(ENiagaraBakerViewMode::Num) )
553       Вызывает MenuBuilder.AddSeparator()
556     Вызывает MenuBuilder.AddMenuEntry( ViewModel->GetCameraSettingsText(i), FText::GetEmpty(), ViewModel->GetCameraSettingsIcon(i), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCameraSettingsIndex, i), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsCameraSettingIndex, i) ), NAME_None, EUserInterfaceActionType::ToggleButton )
570   Вызывает MenuBuilder.AddSeparator()
571   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddBookmark", "Add Bookmark"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Bookmark.Outline"), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::AddCameraBookmark) ) )
580   Если ( BakerSettings->CurrentCameraIndex >= int32(ENiagaraBakerViewMode::Num) )
582     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RemoveBookmarkFormat", "Remove Bookmark '{0}'"), ViewModel->GetCameraSettingsText(BakerSettings->CurrentCameraIndex)), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Bookmark"), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::RemoveCameraBookmark, BakerSettings->CurrentCameraIndex) ) )
593 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392819"></a>

## SNiagaraBakerWidget::MakeSettingsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 596 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeSettingsMenu()
```

AST · строки 596–696

```
598 Объявляет — using namespace NiagaraBakerWidgetLocal;
600 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
601 Вызывает check(ViewModel != nullptr)
603 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
605 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowRealtimePreview", "Show Realtime Preview"), LOCTEXT("ShowRealtimePreviewTooltip", "When enabled shows a live preview of what will be rendered, this may not be accurate with all visualization modes."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleRealtimePreview), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::ShowRealtimePreview) ), NAME_None, EUserInterfaceActionType::ToggleButton )
618 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowBakedView", "Show Baked View"), LOCTEXT("ShowBakedViewTooltip", "When enabled shows the baked texture."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleBakedView), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::ShowBakedView) ), NAME_None, EUserInterfaceActionType::ToggleButton )
631 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowCheckerboard", "Show Checkerboard"), LOCTEXT("ShowCheckerboardTooltip", "Show a checkerboard rather than a solid color to easily visualize alpha blending."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleCheckerboardEnabled), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsCheckerboardEnabled) ), NAME_None, EUserInterfaceActionType::ToggleButton )
644 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInfoText", "Show Info Text"), LOCTEXT("ShowInfoTextTooltip", "Shows information about the preview and baked outputs."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleInfoText), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::ShowInfoText) ), NAME_None, EUserInterfaceActionType::ToggleButton )
657 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowNiagaraOnly", "Render Niagara Only"), LOCTEXT("ShowNiagaraOnlyTooltip", "Renders only the Niagara System when enabled."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleRenderComponentOnly), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::ShowRenderComponentOnly) ), NAME_None, EUserInterfaceActionType::ToggleButton )
670 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowLoopedOutput", "Preview Looped Output"), LOCTEXT("ShowLoopedOutputTooltip", "Renders only the Niagara System when enabled."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::TogglePreviewLoopedOutput), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::PreviewLoopedOutput) ), NAME_None, EUserInterfaceActionType::ToggleButton )
683 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("BakeQualityLevel", "Bake Quality Level"), LOCTEXT("BakeQualityLevelToolTip", "Allows you to optionally override the quality level when baking, i.e. use cinematic quality while baking"), FNewMenuDelegate::CreateSP(this, &SNiagaraBakerWidget::MakeBakeQualityLevelMenu) )
689 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SimulationTickRate", "Simulation Tick Rate"), LOCTEXT("SimulationTickRateToolTip", "The rate at which the simulation will tick, i.e. 120fps, 60fps, 30fps, etc."), FNewMenuDelegate::CreateSP(this, &SNiagaraBakerWidget::MakeSimTickRateMenu) )
695 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392820"></a>

## SNiagaraBakerWidget::MakeViewOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 698 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeViewOptionsMenu()
```

AST · строки 698–775

```
700 Объявляет — using namespace NiagaraBakerWidgetLocal;
702 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
703 Вызывает check(ViewModel != nullptr)
705 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
707 Вызывает MenuBuilder.AddWidget( FMakeVectorBox::Construct( FMakeVectorBox::FGetter::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCurrentCameraLocation), FMakeVectorBox::FSetter::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCurrentCameraLocation) ), LOCTEXT("CameraLocation", "Camera Location") )
715 Вызывает MenuBuilder.AddWidget( FMakeRotatorBox::Construct( FMakeRotatorBox::FGetter::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCurrentCameraRotation), FMakeRotatorBox::FSetter::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCurrentCameraRotation) ), LOCTEXT("CameraRotation", "Camera Rotation") )
723 Если ( ViewModel->IsCurrentCameraPerspective() )
725   Вызывает MenuBuilder.AddWidget( MakeSpinBox<float>(1.0f, 170.0f, 1.0f, 170.0f, TAttribute<float>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCameraFOV), SSpinBox<float>::FOnValueChanged::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCameraFOV)), LOCTEXT("FOVAngle", "Field of View (H)") )
730   Вызывает MenuBuilder.AddWidget( MakeSpinBox<float>(0.0f, TOptional<float>(), 0.0f, 1000.0f, TAttribute<float>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCameraOrbitDistance), SSpinBox<float>::FOnValueChanged::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCameraOrbitDistance)), LOCTEXT("OrbitDistance", "Orbit Distance") )
735 Иначе
737   Вызывает MenuBuilder.AddWidget( MakeSpinBox<float>(0.1f, TOptional<float>(), 0.1f, 1000.0f, TAttribute<float>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCameraOrthoWidth), SSpinBox<float>::FOnValueChanged::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCameraOrthoWidth)), LOCTEXT("CameraOrthoWidth", "Camera Orthographic Width") )
744 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomAspectRatio", "Custom Aspect Ratio"), LOCTEXT("CustomAspectRatioTooltip", "Use a custom aspect ratio to render with."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleCameraAspectRatioEnabled), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsCameraAspectRatioEnabled) ), NAME_None, EUserInterfaceActionType::ToggleButton )
757 Если ( ViewModel->IsCameraAspectRatioEnabled() )
759   Вызывает MenuBuilder.AddWidget( MakeSpinBox<float>(0.1f, 5.0f, 0.1f, 5.0f, TAttribute<float>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetCameraAspectRatio), SSpinBox<float>::FOnValueChanged::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCameraAspectRatio)), LOCTEXT("CameraAspectRatio", "Camera Aspect Ratio") )
765 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetCamera", "Reset Camera"), LOCTEXT("ResetCameraTooltip", "Resets the current camera back to the default settings."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ResetCurrentCamera) ) )
774 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392821"></a>

## SNiagaraBakerWidget::MakeOutputSelectMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 777 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeOutputSelectMenu()
```

AST · строки 777–804

```
779 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
780 Вызывает check(ViewModel != nullptr)
782 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
784 Если ( UNiagaraBakerSettings* BakerSettings = ViewModel->GetBakerSettings() )
786   Цикл — for (int i = 0; i < BakerSettings->Outputs.Num(); ++i)
788     Вызывает MenuBuilder.AddMenuEntry( ViewModel->GetOutputText(i), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetCurrentOutputIndex, i), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsCurrentOutputIndex, i) ), NAME_None, EUserInterfaceActionType::ToggleButton )
803 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392822"></a>

## SNiagaraBakerWidget::MakeAddOutputMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 806 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeAddOutputMenu()
```

AST · строки 806–824

```
808 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
809 Вызывает check(ViewModel != nullptr)
811 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
813 Перебор — for ( UClass* OutputClass : FNiagaraBakerOutputRegistry::Get().GetOutputClasses() )
815   Вызывает MenuBuilder.AddMenuEntry( OutputClass->GetDisplayNameText(), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::AddOutput, OutputClass)) )
823 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392823"></a>

## SNiagaraBakerWidget::MakeBakeQualityLevelMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 826 · function

```
void SNiagaraBakerWidget::MakeBakeQualityLevelMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 826–866

```
828 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
829 Вызывает check(ViewModel != nullptr)
832 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CurrentQualityLevel" ,"Current Quality Level"), LOCTEXT("CurrentQualityLevelTooltip", "Uses the current quality level that is set in the editor when baking."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetBakeQualityLevel, FName()), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsBakeQualityLevel, FName()) ), NAME_None, EUserInterfaceActionType::ToggleButton )
846 Вызывает MenuBuilder.BeginSection("QualityLevel", LOCTEXT("QualityLevel", "QualityLevel"))
848 Перебор — for (const FText& QualityLevelText : GetDefault<UNiagaraSettings>()->QualityLevels)
850   Объявляет — const FName QualityLevel(*QualityLevelText.ToString());
852   Вызывает MenuBuilder.AddMenuEntry( QualityLevelText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetBakeQualityLevel, QualityLevel), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsBakeQualityLevel, QualityLevel) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-392824"></a>

## SNiagaraBakerWidget::MakeSimTickRateMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 868 · function

```
void SNiagaraBakerWidget::MakeSimTickRateMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 868–915

```
870 Объявляет — using namespace NiagaraBakerWidgetLocal;
872 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
873 Вызывает check(ViewModel != nullptr)
875 Вызывает MenuBuilder.AddWidget( MakeSpinBox<int>(1, 480, 1, 480, TAttribute<int>::CreateSP(ViewModel, &FNiagaraBakerViewModel::GetSimTickRate), SSpinBox<int>::FOnValueChanged::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetSimTickRate)), LOCTEXT("SimTickRate", "Simulation Tick Rate") )
880 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LockToSimulationFrameRate", "Lock To Simulation Frame Rate"), LOCTEXT("LockToSimulationFrameRateTooltip", "When enabled we will update at the simulation frame rate.  I.e. only ever tick once per frame even if the application frame rate is lower, this will result in the sim slowing down."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::ToggleLockToSimulationFrameRate), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::LockToSimulationFrameRate) ), NAME_None, EUserInterfaceActionType::ToggleButton )
893 Вызывает MenuBuilder.BeginSection("FPS", LOCTEXT("FPS", "FPS"))
895 Объявляет — static const int32 DefaultFPS[] = { 240, 120, 60, 50, 30, 20, 15 };
897 Перебор — for (int32 FPS : DefaultFPS)
899   Объявляет — FText FPSText = FText::Format(LOCTEXT("FPSFormat", "{0} fps"), FPS);
900   Вызывает MenuBuilder.AddMenuEntry( FPSText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewModel, &FNiagaraBakerViewModel::SetSimTickRate, FPS), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewModel, &FNiagaraBakerViewModel::IsSimTickRate, FPS) ), NAME_None, EUserInterfaceActionType::ToggleButton )
914 Вызывает MenuBuilder.EndSection()
```

<a id="sym-392825"></a>

## SNiagaraBakerWidget::FindWarnings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 917 · function

```
void SNiagaraBakerWidget::FindWarnings()
```

AST · строки 917–957

```
919 Вызывает FoundWarnings.Reset()
921 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
922 Если ( ViewModel == nullptr )
924   Завершает вызов без значения
928 Если ( UNiagaraComponent* PreviewComponent = ViewModel->GetBakerRenderer().GetPreviewComponent() )
930   Если ( UNiagaraSystem* NiagaraSystem = PreviewComponent->GetAsset() )
932     Если ( NiagaraSystem->NeedsDeterminism() == false )
934       Вызывает FoundWarnings.Emplace(LOCTEXT("SystemDeterminism", "System is not set to deterministic, results will vary each bake"))
936     Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles() )
938       Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetInstance().GetEmitterData();
939       Если (EmitterData == nullptr || EmitterData->bDeterminism)
941         Переходит к следующей итерации — continue;
944       Вызывает FoundWarnings.Emplace(FText::Format(LOCTEXT("EmitterDeterminismFormat", "Emitter '{0}' is not set to deterministic, results will vary each bake"), FText::FromString(EmitterHandle.GetInstance().Emitter->GetUniqueEmitterName())))
950 Если ( UNiagaraBakerSettings* BakerSettings = ViewModel->GetBakerSettings() )
952   Перебор — for ( UNiagaraBakerOutput* BakerOutput : BakerSettings->Outputs )
954     Вызывает BakerOutput->FindWarnings(FoundWarnings)
```

<a id="sym-392826"></a>

## SNiagaraBakerWidget::MakeWarningsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 959 · function

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeWarningsMenu()
```

AST · строки 959–977

```
961 Объявляет — FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get();
962 Вызывает check(ViewModel != nullptr)
964 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
966 Перебор — for (const FText& Warning : FoundWarnings)
968   Вызывает MenuBuilder.AddMenuEntry( Warning, FText::GetEmpty(), FSlateIcon(), FUIAction() )
976 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392827"></a>

## SNiagaraBakerWidget::RefreshWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 979 · function

```
void SNiagaraBakerWidget::RefreshWidget()
```

AST · строки 979–987

```
981 Объявляет — UObject* OutputObject = nullptr;
982 Если ( FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get() )
984   Записывает в OutputObject значение ViewModel->GetCurrentOutput()
986 Вызывает BakerSettingsDetails->SetObject(OutputObject, true)
```

<a id="sym-392828"></a>

## SNiagaraBakerWidget::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 989 · function

```
void SNiagaraBakerWidget::Tick(const FGeometry & AllottedGeometry,const double _UnusedCurrentTime,float DeltaTime)
```

AST · строки 989–1035

```
991 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
992 Если (BakerSettings == nullptr)
994   Завершает вызов без значения
997 Объявляет — const float DurationSeconds = BakerSettings->DurationSeconds;
998 Если ( DurationSeconds > 0.0f )
1000   Если (TSharedPtr<FNiagaraBakerViewModel> ViewModel = WeakViewModel.Pin())
1002     Обновляет DeltaTime операцией *= с ViewModel->GetPlaybackRate()
1005   Если (BakerSettings->bLockToSimulationFrameRate)
1007     Объявляет — const float MaxTickRate = 1.0f / BakerSettings->FramesPerSecond;
1008     Записывает в DeltaTime значение FMath::Min(MaxTickRate, DeltaTime)
1011   Если (PlaybackMode != EPlaybackMode::Stopped)
1013     Обновляет PreviewRelativeTime операцией += с PlaybackMode == EPlaybackMode::PlayingForward ? DeltaTime : -DeltaTime
1014     Если ( BakerSettings->bPreviewLooping )
1016       Записывает в PreviewRelativeTime значение FMath::Fmod(PreviewRelativeTime, DurationSeconds)
1017       Обновляет PreviewRelativeTime операцией += с PreviewRelativeTime < 0.0f ? DurationSeconds : 0.0f
1019     Иначе
1019       Если (PlaybackMode == EPlaybackMode::PlayingReverse && PreviewRelativeTime <= 0.0f)
1021         Записывает в PlaybackMode значение EPlaybackMode::Stopped
1023       Иначе
1023         Если (PlaybackMode == EPlaybackMode::PlayingForward && PreviewRelativeTime >= DurationSeconds)
1025           Записывает в PlaybackMode значение EPlaybackMode::Stopped
1028   Записывает в PreviewRelativeTime значение FMath::Clamp(PreviewRelativeTime, 0.0f, DurationSeconds)
1030   Вызывает ViewportWidget->RefreshView(PreviewRelativeTime, DeltaTime)
1031   Вызывает TimelineWidget->SetRelativeTime(PreviewRelativeTime)
1034 Вызывает FindWarnings()
```

<a id="sym-392829"></a>

## SNiagaraBakerWidget::SetPreviewRelativeTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1037 · function

```
void SNiagaraBakerWidget::SetPreviewRelativeTime(float RelativeTime)
```

AST · строки 1037–1041

```
1039 Записывает в PlaybackMode значение EPlaybackMode::Stopped
1040 Записывает в PreviewRelativeTime значение RelativeTime
```

<a id="sym-392830"></a>

## SNiagaraBakerWidget::OnCapture

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1043 · function

```
FReply SNiagaraBakerWidget::OnCapture()
```

AST · строки 1043–1069

```
1045 Если (auto ViewModel = WeakViewModel.Pin())
1047   Объявляет — const FNiagaraBakerFeedbackContext FeedbackContext = ViewModel->RenderBaker();
1048   Если (FeedbackContext.HasIssues())
1050     Объявляет — FString IssuesString;
1051     Перебор — for (const FString& Error : FeedbackContext.Errors)
1053       Вызывает IssuesString.Appendf(TEXT("Error: %s\n\n"), *Error)
1055     Перебор — for (const FString& Warning : FeedbackContext.Warnings)
1057       Вызывает IssuesString.Appendf(TEXT("Warning: %s\n\n"), *Warning)
1060     Объявляет — TSharedRef<SMessageDialog> IssuesDialog = SNew(SMessageDialog) .Title(FText(LOCTEXT("BakerIssuesDialogTitle", "Baker Issues"))) .Message(FText::FromString(IssuesString)) .Buttons({SCustomDialog::FButton(LOCTEXT("Ok", "Ok"))});
1065     Вызывает IssuesDialog->Show()
1068 Возвращает FReply::Handled()
```

<a id="sym-392831"></a>

## SNiagaraBakerWidget::GetBakerSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1071 · function

```
UNiagaraBakerSettings * SNiagaraBakerWidget::GetBakerSettings() const
```

AST · строки 1071–1078

```
1073 Если (auto ViewModel = WeakViewModel.Pin())
1075   Возвращает ViewModel->GetBakerSettings()
1077 Возвращает nullptr
```

<a id="sym-392832"></a>

## SNiagaraBakerWidget::GetBakerGeneratedSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1080 · function

```
const UNiagaraBakerSettings * SNiagaraBakerWidget::GetBakerGeneratedSettings() const
```

AST · строки 1080–1087

```
1082 Если (auto ViewModel = WeakViewModel.Pin())
1084   Возвращает ViewModel->GetBakerGeneratedSettings()
1086 Возвращает nullptr
```

<a id="sym-392833"></a>

## SNiagaraBakerWidget::OnTransportBackwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1089 · function

```
FReply SNiagaraBakerWidget::OnTransportBackwardEnd()
```

AST · строки 1089–1095

```
1091 Записывает в PlaybackMode значение EPlaybackMode::Stopped
1092 Записывает в PreviewRelativeTime значение 0.0f
1094 Возвращает FReply::Handled()
```

<a id="sym-392834"></a>

## SNiagaraBakerWidget::OnTransportBackwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1097 · function

```
FReply SNiagaraBakerWidget::OnTransportBackwardStep()
```

AST · строки 1097–1108

```
1099 Записывает в PlaybackMode значение EPlaybackMode::Stopped
1100 Если (FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get())
1102   Объявляет — const FNiagaraBakerOutputFrameIndices OutputFrameIndices = ViewModel->GetCurrentOutputFrameIndices(PreviewRelativeTime);
1103   Объявляет — const int NewFrame = OutputFrameIndices.Interp > 0.25f ? OutputFrameIndices.FrameIndexA : FMath::Max(OutputFrameIndices.FrameIndexA - 1, 0);
1104   Записывает в PreviewRelativeTime значение (ViewModel->GetDurationSeconds() / float(OutputFrameIndices.NumFrames)) * float(NewFrame)
1107 Возвращает FReply::Handled()
```

<a id="sym-392835"></a>

## SNiagaraBakerWidget::OnTransportBackwardPlay

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1110 · function

```
FReply SNiagaraBakerWidget::OnTransportBackwardPlay()
```

AST · строки 1110–1114

```
1112 Записывает в PlaybackMode значение PlaybackMode == EPlaybackMode::PlayingReverse ? EPlaybackMode::Stopped : EPlaybackMode::PlayingReverse
1113 Возвращает FReply::Handled()
```

<a id="sym-392836"></a>

## SNiagaraBakerWidget::OnTransportForwardPlay

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1116 · function

```
FReply SNiagaraBakerWidget::OnTransportForwardPlay()
```

AST · строки 1116–1120

```
1118 Записывает в PlaybackMode значение PlaybackMode == EPlaybackMode::PlayingForward ? EPlaybackMode::Stopped : EPlaybackMode::PlayingForward
1119 Возвращает FReply::Handled()
```

<a id="sym-392837"></a>

## SNiagaraBakerWidget::OnTransportForwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1122 · function

```
FReply SNiagaraBakerWidget::OnTransportForwardStep()
```

AST · строки 1122–1133

```
1124 Записывает в PlaybackMode значение EPlaybackMode::Stopped
1125 Если (FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get())
1127   Объявляет — const FNiagaraBakerOutputFrameIndices OutputFrameIndices = ViewModel->GetCurrentOutputFrameIndices(PreviewRelativeTime);
1128   Объявляет — const int NewFrame = OutputFrameIndices.Interp < 0.75f ? OutputFrameIndices.FrameIndexB : FMath::Min(OutputFrameIndices.FrameIndexB + 1, OutputFrameIndices.NumFrames - 1);
1129   Записывает в PreviewRelativeTime значение (ViewModel->GetDurationSeconds() / float(OutputFrameIndices.NumFrames)) * float(NewFrame)
1132 Возвращает FReply::Handled()
```

<a id="sym-392838"></a>

## SNiagaraBakerWidget::OnTransportForwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1135 · function

```
FReply SNiagaraBakerWidget::OnTransportForwardEnd()
```

AST · строки 1135–1144

```
1137 Записывает в PlaybackMode значение EPlaybackMode::Stopped
1138 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
1140   Записывает в PreviewRelativeTime значение BakerSettings->DurationSeconds - KINDA_SMALL_NUMBER
1143 Возвращает FReply::Handled()
```

<a id="sym-392839"></a>

## SNiagaraBakerWidget::OnTransportToggleLooping

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1146 · function

```
FReply SNiagaraBakerWidget::OnTransportToggleLooping() const
```

AST · строки 1146–1153

```
1148 Если (auto ViewModel = WeakViewModel.Pin())
1150   Вызывает ViewModel->TogglePlaybackLooping()
1152 Возвращает FReply::Handled()
```

<a id="sym-392840"></a>

## SNiagaraBakerWidget::GetCurrentTimeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1155 · function

```
FText SNiagaraBakerWidget::GetCurrentTimeText() const
```

AST · строки 1155–1166

```
1157 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
1159   Объявляет — const float TimeSeconds = BakerSettings->StartSeconds + PreviewRelativeTime;
1160   Объявляет — const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMaximumFractionalDigits(2) .SetMinimumFractionalDigits(2);
1163   Возвращает FText::Format(LOCTEXT("CurrentTimeTextFormat", "{0} s"), FText::AsNumber(TimeSeconds, &FormatOptions))
1165 Возвращает FText::GetEmpty()
```

<a id="sym-392841"></a>

## SNiagaraBakerWidget::GetCurrentFrameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.cpp, строка 1168 · function

```
FText SNiagaraBakerWidget::GetCurrentFrameText() const
```

AST · строки 1168–1177

```
1170 Если ( FNiagaraBakerViewModel* ViewModel = WeakViewModel.Pin().Get() )
1172   Объявляет — FNiagaraBakerOutputFrameIndices FrameIndices = ViewModel->GetCurrentOutputFrameIndices(PreviewRelativeTime);
1173   Возвращает FText::Format(LOCTEXT("CurrentFrameTextFormat", "{0} / {1} f"), FText::AsNumber(FrameIndices.FrameIndexA), FText::AsNumber(FrameIndices.NumFrames))
1176 Возвращает FText::GetEmpty()
```

<a id="sym-392842"></a>

## SNiagaraBakerWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 18 · function

```
SNiagaraBakerWidget::SLATE_BEGIN_ARGS(SNiagaraBakerWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-392843"></a>

## SNiagaraBakerWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 19 · prototype

```
SNiagaraBakerWidget::SLATE_ARGUMENT(TWeakPtr<FNiagaraBakerViewModel>,WeakViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-392844"></a>

## SNiagaraBakerWidget::~SNiagaraBakerWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 23 · prototype

```
SNiagaraBakerWidget::~SNiagaraBakerWidget()
```

[Разбор связанной реализации](symbols-0393.md#sym-392816)

<a id="sym-392845"></a>

## SNiagaraBakerWidget::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 25 · prototype

```
void SNiagaraBakerWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0393.md#sym-392828)

<a id="sym-392846"></a>

## SNiagaraBakerWidget::OnCapture

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 27 · prototype

```
FReply SNiagaraBakerWidget::OnCapture()
```

[Разбор связанной реализации](symbols-0393.md#sym-392830)

<a id="sym-392847"></a>

## SNiagaraBakerWidget::MakeSettingsWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 29 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeSettingsWidget()
```

[Разбор связанной реализации](symbols-0393.md#sym-392817)

<a id="sym-392848"></a>

## SNiagaraBakerWidget::MakeCameraModeMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 31 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeCameraModeMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392818)

<a id="sym-392849"></a>

## SNiagaraBakerWidget::MakeSettingsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 32 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeSettingsMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392819)

<a id="sym-392850"></a>

## SNiagaraBakerWidget::MakeViewOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 33 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeViewOptionsMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392820)

<a id="sym-392851"></a>

## SNiagaraBakerWidget::MakeOutputSelectMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 34 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeOutputSelectMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392821)

<a id="sym-392852"></a>

## SNiagaraBakerWidget::MakeAddOutputMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 35 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeAddOutputMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392822)

<a id="sym-392853"></a>

## SNiagaraBakerWidget::MakeBakeQualityLevelMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 37 · prototype

```
void SNiagaraBakerWidget::MakeBakeQualityLevelMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392823)

<a id="sym-392854"></a>

## SNiagaraBakerWidget::MakeSimTickRateMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 38 · prototype

```
void SNiagaraBakerWidget::MakeSimTickRateMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392824)

<a id="sym-392855"></a>

## SNiagaraBakerWidget::FindWarnings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 40 · prototype

```
void SNiagaraBakerWidget::FindWarnings()
```

[Разбор связанной реализации](symbols-0393.md#sym-392825)

<a id="sym-392856"></a>

## SNiagaraBakerWidget::HasWarnings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 41 · function

```
bool SNiagaraBakerWidget::HasWarnings() const
```

AST · строки 41–41

```
41 Возвращает FoundWarnings.Num() > 0
```

<a id="sym-392857"></a>

## SNiagaraBakerWidget::MakeWarningsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 42 · prototype

```
TSharedRef<SWidget> SNiagaraBakerWidget::MakeWarningsMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392826)

<a id="sym-392858"></a>

## SNiagaraBakerWidget::RefreshWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 44 · prototype

```
void SNiagaraBakerWidget::RefreshWidget()
```

[Разбор связанной реализации](symbols-0393.md#sym-392827)

<a id="sym-392859"></a>

## SNiagaraBakerWidget::GetBakerSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 46 · prototype

```
class:UNiagaraBakerSettings * SNiagaraBakerWidget::GetBakerSettings() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392831)

<a id="sym-392860"></a>

## SNiagaraBakerWidget::GetBakerGeneratedSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 47 · prototype

```
const class UNiagaraBakerSettings * SNiagaraBakerWidget::GetBakerGeneratedSettings() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392832)

<a id="sym-392861"></a>

## SNiagaraBakerWidget::SetPreviewRelativeTime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 49 · prototype

```
void SNiagaraBakerWidget::SetPreviewRelativeTime(float RelativeTime)
```

[Разбор связанной реализации](symbols-0393.md#sym-392829)

<a id="sym-392862"></a>

## SNiagaraBakerWidget::OnTransportBackwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 51 · prototype

```
FReply SNiagaraBakerWidget::OnTransportBackwardEnd()
```

[Разбор связанной реализации](symbols-0393.md#sym-392833)

<a id="sym-392863"></a>

## SNiagaraBakerWidget::OnTransportBackwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 52 · prototype

```
FReply SNiagaraBakerWidget::OnTransportBackwardStep()
```

[Разбор связанной реализации](symbols-0393.md#sym-392834)

<a id="sym-392864"></a>

## SNiagaraBakerWidget::OnTransportBackwardPlay

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 53 · prototype

```
FReply SNiagaraBakerWidget::OnTransportBackwardPlay()
```

[Разбор связанной реализации](symbols-0393.md#sym-392835)

<a id="sym-392865"></a>

## SNiagaraBakerWidget::OnTransportForwardPlay

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 54 · prototype

```
FReply SNiagaraBakerWidget::OnTransportForwardPlay()
```

[Разбор связанной реализации](symbols-0393.md#sym-392836)

<a id="sym-392866"></a>

## SNiagaraBakerWidget::OnTransportForwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 55 · prototype

```
FReply SNiagaraBakerWidget::OnTransportForwardStep()
```

[Разбор связанной реализации](symbols-0393.md#sym-392837)

<a id="sym-392867"></a>

## SNiagaraBakerWidget::OnTransportForwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 56 · prototype

```
FReply SNiagaraBakerWidget::OnTransportForwardEnd()
```

[Разбор связанной реализации](symbols-0393.md#sym-392838)

<a id="sym-392868"></a>

## SNiagaraBakerWidget::OnTransportToggleLooping

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 57 · prototype

```
FReply SNiagaraBakerWidget::OnTransportToggleLooping() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392839)

<a id="sym-392869"></a>

## SNiagaraBakerWidget::GetCurrentTimeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 59 · prototype

```
FText SNiagaraBakerWidget::GetCurrentTimeText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392840)

<a id="sym-392870"></a>

## SNiagaraBakerWidget::GetCurrentFrameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraBakerWidget.h, строка 60 · prototype

```
FText SNiagaraBakerWidget::GetCurrentFrameText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392841)

<a id="sym-392871"></a>

## SNiagaraColorEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 15 · function

```
void SNiagaraColorEditor::Construct(const FArguments & InArgs)
```

AST · строки 15–93

```
17 Записывает в bShowAlpha значение InArgs._ShowAlpha
18 Записывает в bShowExpander значение InArgs._ShowExpander
19 Записывает в Color значение InArgs._Color
20 Записывает в ExpandComponents значение InArgs._ExpandComponents
21 Записывает в LabelText значение InArgs._LabelText
22 Записывает в MinDesiredColorBlockWidth значение InArgs._MinDesiredColorBlockWidth
23 Записывает в OnColorChangedDelegate значение InArgs._OnColorChanged
24 Записывает в OnBeginEditingDelegate значение InArgs._OnBeginEditing
25 Записывает в OnEndEditingDelegate значение InArgs._OnEndEditing
26 Записывает в OnCancelEditingDelegate значение InArgs._OnCancelEditing
27 Записывает в OnExpandComponentsChangedDelegate значение InArgs._OnExpandComponentsChanged
28 Записывает в OnColorPickerOpenedDelegate значение InArgs._OnColorPickerOpened
29 Записывает в OnColorPickerClosedDelegate значение InArgs._OnColorPickerClosed
31 Записывает в ColorBlock значение SNew(SColorBlock) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .Color(Color) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(bShowAlpha ? EColorBlockAlphaDisplayMode::Separate : EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown(this, &SNiagaraColorEditor::OnColorBlockMouseButtonDown) .Size(FVector2D(75.0f, 18.0f)) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f))
40 Записывает в RootBox значение SNew(SGridPanel) .FillColumn(2, 1.0f)
43 Если (bShowExpander)
45   Операция — RootBox->AddSlot(0, 0) .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) [ SNew(SNiagaraExpandedToggle) .Expanded(ExpandComponents) .OnExpandedChanged(this, &SNiagaraColorEditor::ExpanderExpandedChanged) ]
55 Если (LabelText.IsBound() || LabelText.Get().IsEmptyOrWhitespace() == false)
57   Операция — RootBox->AddSlot(1, 0) .VAlign(VAlign_Center) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LabelText) ]
67 Объявляет — TSharedPtr<SWidget> ColorBlockWidgetForSlot;
68 Если (MinDesiredColorBlockWidth.IsSet())
70   Записывает в ColorBlockWidgetForSlot значение SNew(SBox) .MinDesiredWidth(MinDesiredColorBlockWidth) [ ColorBlock.ToSharedRef() ]
76 Иначе
78   Записывает в ColorBlockWidgetForSlot значение ColorBlock.ToSharedRef()
81 Операция — RootBox->AddSlot(2, 0) .Padding(0, 1, 1, 1) [ ColorBlockWidgetForSlot.ToSharedRef() ]
87 Операция — ChildSlot [ RootBox.ToSharedRef() ]
92 Вызывает UpdateComponentWidgets()
```

<a id="sym-392872"></a>

## SNiagaraColorEditor::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 95 · function

```
void SNiagaraColorEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 95–102

```
97 Если (bComponentsConstructed == false && ExpandComponents.Get() == true)
99   Вызывает UpdateComponentWidgets()
101 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-392873"></a>

## SNiagaraColorEditor::UpdateComponentWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 104 · function

```
void SNiagaraColorEditor::UpdateComponentWidgets()
```

AST · строки 104–125

```
106 Если (bComponentsConstructed == false && ExpandComponents.Get())
108   Объявляет — TSharedPtr<SGridPanel> ComponentGrid;
109   Операция — RootBox->AddSlot(2, 1) .HAlign(HAlign_Left) .Padding(0, 3, 0, 0) [ SAssignNew(ComponentGrid, SGridPanel) .Visibility(this, &SNiagaraColorEditor::GetComponentsVisibility) ]
116   Вызывает ConstructComponentWidgets(ComponentGrid.ToSharedRef(), LOCTEXT("RedLabel", "Red"), 0)
117   Вызывает ConstructComponentWidgets(ComponentGrid.ToSharedRef(), LOCTEXT("GreenLabel", "Green"), 1)
118   Вызывает ConstructComponentWidgets(ComponentGrid.ToSharedRef(), LOCTEXT("BlueLabel", "Blue"), 2)
119   Если (bShowAlpha)
121     Вызывает ConstructComponentWidgets(ComponentGrid.ToSharedRef(), LOCTEXT("AlphaLabel", "Alpha"), 3)
123   Записывает в bComponentsConstructed значение true
```

<a id="sym-392874"></a>

## SNiagaraColorEditor::OnColorBlockMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 127 · function

```
FReply SNiagaraColorEditor::OnColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 127–157

```
129 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
131   Возвращает FReply::Unhandled()
134 Вызывает OnBeginEditingDelegate.ExecuteIfBound()
136 Объявляет — FColorPickerArgs PickerArgs;
138 Записывает в PickerArgs.bUseAlpha значение bShowAlpha
139 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
140 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
141 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
142 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SNiagaraColorEditor::ColorPickerColorCommitted)
143 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SNiagaraColorEditor::OnColorPickerCancelled)
144 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &SNiagaraColorEditor::OnColorPickerClosed)
145 Записывает в PickerArgs.InitialColor значение Color.Get(FLinearColor::White)
146 Записывает в PickerArgs.ParentWidget значение ColorBlock
147 Объявляет — FWidgetPath ParentWidgetPath;
148 Если (FSlateApplication::Get().FindPathToWidget(ColorBlock.ToSharedRef(), ParentWidgetPath))
150   Записывает в PickerArgs.bOpenAsMenu значение FSlateApplication::Get().FindMenuInWidgetPath(ParentWidgetPath).IsValid()
154 Вызывает OpenColorPicker(PickerArgs)
155 Вызывает OnColorPickerOpenedDelegate.ExecuteIfBound()
156 Возвращает FReply::Handled()
```

<a id="sym-392875"></a>

## SNiagaraColorEditor::ExpanderExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 159 · function

```
void SNiagaraColorEditor::ExpanderExpandedChanged(bool bIsExpanded)
```

AST · строки 159–169

```
161 Если (ExpandComponents.Get() != bIsExpanded)
163   Если (ExpandComponents.IsBound() == false)
165     Записывает в ExpandComponents значение bIsExpanded
167   Вызывает OnExpandComponentsChangedDelegate.ExecuteIfBound(bIsExpanded)
```

<a id="sym-392876"></a>

## SNiagaraColorEditor::ConstructComponentWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 171 · function

```
void SNiagaraColorEditor::ConstructComponentWidgets(TSharedRef<SGridPanel> ComponentGrid,FText ComponentLabelText,int32 ComponentIndex)
```

AST · строки 171–200

```
173 Операция — ComponentGrid->AddSlot(0, ComponentIndex) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(ComponentLabelText) ]
182 Операция — ComponentGrid->AddSlot(1, ComponentIndex) .Padding(0, 2, 0, 2) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SNiagaraColorEditor::GetComponentValue, ComponentIndex) .OnValueChanged(this, &SNiagaraColorEditor::ComponentValueChanged, ComponentIndex) .OnValueCommitted(this, &SNiagaraColorEditor::ComponentValueCommitted, ComponentIndex) .OnBeginSliderMovement(this, &SNiagaraColorEditor::BeginComponentValueChange) .OnEndSliderMovement(this, &SNiagaraColorEditor::EndComponentValueChange) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .BroadcastValueChangesPerKey(false) .MinDesiredValueWidth(50) ]
```

<a id="sym-392877"></a>

## SNiagaraColorEditor::GetComponentValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 202 · function

```
TOptional<float> SNiagaraColorEditor::GetComponentValue(int32 ComponentIndex) const
```

AST · строки 202–218

```
204 Объявляет — FLinearColor CurrentColor = Color.Get(FLinearColor::White);
205 Выбор ветви — switch(ComponentIndex)
207   Ветка 0
208     Возвращает CurrentColor.R
209   Ветка 1
210     Возвращает CurrentColor.G
211   Ветка 2
212     Возвращает CurrentColor.B
213   Ветка 3
214     Возвращает CurrentColor.A
215   Ветка default
216     Возвращает 0.0f
```

<a id="sym-392878"></a>

## SNiagaraColorEditor::ComponentValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 220 · function

```
void SNiagaraColorEditor::ComponentValueChanged(float Value,int32 ComponentIndex)
```

AST · строки 220–239

```
222 Объявляет — FLinearColor CurrentColor = Color.Get(FLinearColor::White);
223 Выбор ветви — switch (ComponentIndex)
225   Ветка 0
226     Записывает в CurrentColor.R значение Value
227     Выходит из ближайшего цикла или switch — break;
228   Ветка 1
229     Записывает в CurrentColor.G значение Value
230     Выходит из ближайшего цикла или switch — break;
231   Ветка 2
232     Записывает в CurrentColor.B значение Value
233     Выходит из ближайшего цикла или switch — break;
234   Ветка 3
235     Записывает в CurrentColor.A значение Value
236     Выходит из ближайшего цикла или switch — break;
238 Вызывает OnColorChangedDelegate.ExecuteIfBound(CurrentColor)
```

<a id="sym-392879"></a>

## SNiagaraColorEditor::ComponentValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 241 · function

```
void SNiagaraColorEditor::ComponentValueCommitted(float Value,ETextCommit::Type CommitInfo,int32 ComponentIndex)
```

AST · строки 241–247

```
243 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
245   Вызывает ComponentValueChanged(Value, ComponentIndex)
```

<a id="sym-392880"></a>

## SNiagaraColorEditor::BeginComponentValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 249 · function

```
void SNiagaraColorEditor::BeginComponentValueChange()
```

Передаёт управление OnBeginEditingDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает OnBeginEditingDelegate.ExecuteIfBound()
```

<a id="sym-392881"></a>

## SNiagaraColorEditor::EndComponentValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 254 · function

```
void SNiagaraColorEditor::EndComponentValueChange(float Value)
```

Передаёт управление OnEndEditingDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает OnEndEditingDelegate.ExecuteIfBound()
```

<a id="sym-392882"></a>

## SNiagaraColorEditor::GetComponentsVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 259 · function

```
EVisibility SNiagaraColorEditor::GetComponentsVisibility() const
```

AST · строки 259–264

```
261 Возвращает ExpandComponents.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-392883"></a>

## SNiagaraColorEditor::ColorPickerColorCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 266 · function

```
void SNiagaraColorEditor::ColorPickerColorCommitted(FLinearColor InColor)
```

Передаёт управление OnColorChangedDelegate.ExecuteIfBound с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает OnColorChangedDelegate.ExecuteIfBound(InColor)
```

<a id="sym-392884"></a>

## SNiagaraColorEditor::OnColorPickerClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 271 · function

```
void SNiagaraColorEditor::OnColorPickerClosed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 271–275

```
273 Вызывает OnEndEditingDelegate.ExecuteIfBound()
274 Вызывает OnColorPickerClosedDelegate.ExecuteIfBound()
```

<a id="sym-392885"></a>

## SNiagaraColorEditor::OnColorPickerCancelled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.cpp, строка 277 · function

```
void SNiagaraColorEditor::OnColorPickerCancelled(FLinearColor InColor)
```

Передаёт управление OnCancelEditingDelegate.ExecuteIfBound с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает OnCancelEditingDelegate.ExecuteIfBound(InColor)
```

<a id="sym-392886"></a>

## SNiagaraColorEditor::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 14 · prototype

```
SNiagaraColorEditor::DECLARE_DELEGATE_OneParam(FOnValueChanged,FLinearColor)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-392887"></a>

## SNiagaraColorEditor::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 15 · prototype

```
SNiagaraColorEditor::DECLARE_DELEGATE_OneParam(FOnExpandComponentsChanged,bool)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExpandComponentsChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-392888"></a>

## SNiagaraColorEditor::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 16 · prototype

```
SNiagaraColorEditor::DECLARE_DELEGATE_OneParam(FOnCancelEditing,FLinearColor)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelEditing,FLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-392889"></a>

## SNiagaraColorEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 19 · function

```
SNiagaraColorEditor::SLATE_BEGIN_ARGS(SNiagaraColorEditor)
```

AST · строки 19–23

```
20 Инициализирует — : _ShowAlpha(true) , _ShowExpander(true) , _ExpandComponents(false)
23 Пустое тело функции.
```

<a id="sym-392890"></a>

## SNiagaraColorEditor::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 24 · prototype

```
SNiagaraColorEditor::SLATE_ARGUMENT(bool,ShowAlpha)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-392891"></a>

## SNiagaraColorEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 39 · prototype

```
void SNiagaraColorEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0393.md#sym-392871)

<a id="sym-392892"></a>

## SNiagaraColorEditor::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 40 · prototype

```
void SNiagaraColorEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0393.md#sym-392872)

<a id="sym-392893"></a>

## SNiagaraColorEditor::UpdateComponentWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 43 · prototype

```
void SNiagaraColorEditor::UpdateComponentWidgets()
```

[Разбор связанной реализации](symbols-0393.md#sym-392873)

<a id="sym-392894"></a>

## SNiagaraColorEditor::OnColorBlockMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 45 · prototype

```
FReply SNiagaraColorEditor::OnColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392874)

<a id="sym-392895"></a>

## SNiagaraColorEditor::ExpanderExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 47 · prototype

```
void SNiagaraColorEditor::ExpanderExpandedChanged(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0393.md#sym-392875)

<a id="sym-392896"></a>

## SNiagaraColorEditor::ConstructComponentWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 49 · prototype

```
void SNiagaraColorEditor::ConstructComponentWidgets(TSharedRef<SGridPanel> ComponentGrid,FText ComponentLabelText,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0393.md#sym-392876)

<a id="sym-392897"></a>

## SNiagaraColorEditor::GetComponentValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 51 · prototype

```
TOptional<float> SNiagaraColorEditor::GetComponentValue(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392877)

<a id="sym-392898"></a>

## SNiagaraColorEditor::ComponentValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 52 · prototype

```
void SNiagaraColorEditor::ComponentValueChanged(float Value,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0393.md#sym-392878)

<a id="sym-392899"></a>

## SNiagaraColorEditor::ComponentValueCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 53 · prototype

```
void SNiagaraColorEditor::ComponentValueCommitted(float Value,ETextCommit::Type CommitInfo,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0393.md#sym-392879)

<a id="sym-392900"></a>

## SNiagaraColorEditor::BeginComponentValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 55 · prototype

```
void SNiagaraColorEditor::BeginComponentValueChange()
```

[Разбор связанной реализации](symbols-0393.md#sym-392880)

<a id="sym-392901"></a>

## SNiagaraColorEditor::EndComponentValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 56 · prototype

```
void SNiagaraColorEditor::EndComponentValueChange(float Value)
```

[Разбор связанной реализации](symbols-0393.md#sym-392881)

<a id="sym-392902"></a>

## SNiagaraColorEditor::GetComponentsVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 58 · prototype

```
EVisibility SNiagaraColorEditor::GetComponentsVisibility() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392882)

<a id="sym-392903"></a>

## SNiagaraColorEditor::ColorPickerColorCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 60 · prototype

```
void SNiagaraColorEditor::ColorPickerColorCommitted(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0393.md#sym-392883)

<a id="sym-392904"></a>

## SNiagaraColorEditor::OnColorPickerClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 61 · prototype

```
void SNiagaraColorEditor::OnColorPickerClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0393.md#sym-392884)

<a id="sym-392905"></a>

## SNiagaraColorEditor::OnColorPickerCancelled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraColorEditor.h, строка 62 · prototype

```
void SNiagaraColorEditor::OnColorPickerCancelled(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0393.md#sym-392885)

<a id="sym-392906"></a>

## FNiagaraConvertDragDropOp::FNiagaraConvertDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 18 · function

```
FNiagaraConvertDragDropOp::FNiagaraConvertDragDropOp(TSharedRef<FNiagaraConvertPinSocketViewModel> InSocketViewModel)
```

AST · строки 18–22

```
19 Инициализирует — : SocketViewModel(InSocketViewModel)
21 Вызывает InSocketViewModel->SetIsBeingDragged(true)
```

<a id="sym-392907"></a>

## FNiagaraConvertDragDropOp::OnDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 24 · function

```
void FNiagaraConvertDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 24–28

```
26 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
27 Вызывает SocketViewModel->SetIsBeingDragged(false)
```

<a id="sym-392908"></a>

## FNiagaraConvertDragDropOp::OnDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 30 · function

```
void FNiagaraConvertDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 30–34

```
32 Вызывает FDecoratedDragDropOp::OnDragged(DragDropEvent)
33 Вызывает SocketViewModel->SetAbsoluteDragPosition(DragDropEvent.GetScreenSpacePosition())
```

<a id="sym-392909"></a>

## SNiagaraConvertPinSocket::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 37 · function

```
void SNiagaraConvertPinSocket::Construct(const FArguments & InArgs,TSharedRef<FNiagaraConvertPinSocketViewModel> InSocketViewModel)
```

AST · строки 37–137

```
39 Записывает в SocketViewModel значение InSocketViewModel
41 Записывает в BackgroundBrush значение FAppStyle::GetBrush("Graph.Pin.Background")
42 Записывает в BackgroundHoveredBrush значение FAppStyle::GetBrush("Graph.Pin.BackgroundHovered")
44 Записывает в ConnectedBrush значение FAppStyle::GetBrush("Graph.Pin.Connected")
45 Записывает в DisconnectedBrush значение FAppStyle::GetBrush("Graph.Pin.Disconnected")
47 Записывает в bIsDraggedOver значение false
49 Если (SocketViewModel->GetDirection() == EGPD_Input)
51   Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SNiagaraConvertPinSocket::GetBackgroundBrush) .OnMouseDoubleClick(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::OnMouseDoubleClick) .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .OnClicked(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::ExpandButtonClicked) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetExpansionBrush) .ColorAndOpacity(FSlateColor::UseForeground()) .Visibility(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetExpansionBrushVisibility) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(TAttribute<FMargin>(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetSocketPadding)) [ SNew(STextBlock) .Text(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetDisplayNameText) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 1) [ SNew(SImage) .Image(this, &SNiagaraConvertPinSocket::GetSocketBrush) ] ] ]
92 Иначе
94   Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SNiagaraConvertPinSocket::GetBackgroundBrush) .OnMouseDoubleClick(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::OnMouseDoubleClick) .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 3, 1) [ SNew(SImage) .Image(this, &SNiagaraConvertPinSocket::GetSocketBrush) .Visibility(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetSocketIconVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .OnClicked(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::ExpandButtonClicked) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetExpansionBrush) .ColorAndOpacity(FSlateColor::UseForeground()) .Visibility(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetExpansionBrushVisibility) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0) [ SNew(STextBlock) .Text(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetDisplayPathText) .Visibility(SocketViewModel.ToSharedRef(), &FNiagaraConvertPinSocketViewModel::GetSocketTextVisibility) ] ] ]
```

<a id="sym-392910"></a>

## SNiagaraConvertPinSocket::OnArrangeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 139 · function

```
void SNiagaraConvertPinSocket::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 139–146

```
141 Вызывает SCompoundWidget::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
143 Объявляет — FVector2D ConnectionPosition = SocketViewModel->GetDirection() == EGPD_Input ? FGeometryHelper::VerticalMiddleRightOf(AllottedGeometry): FGeometryHelper::VerticalMiddleLeftOf(AllottedGeometry);
145 Вызывает SocketViewModel->SetAbsoluteConnectionPosition(ConnectionPosition)
```

<a id="sym-392911"></a>

## SNiagaraConvertPinSocket::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 148 · function

```
FReply SNiagaraConvertPinSocket::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 148–178

```
150 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
152   Если (MouseEvent.IsAltDown())
155     Объявляет — TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> ConnectedSockets;
156     Вызывает SocketViewModel->GetConnectedSockets(ConnectedSockets)
157     Если (ConnectedSockets.Num() > 0)
159       Вызывает SocketViewModel->DisconnectAll()
161     Возвращает FReply::Handled()
164   Если (SocketViewModel->CanBeConnected())
166     Возвращает FReply::Handled() .DetectDrag(SharedThis(this), MouseEvent.GetEffectingButton()) .CaptureMouse(SharedThis(this))
171 Иначе
171   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
174     Возвращает FReply::Handled() .CaptureMouse(SharedThis(this))
177 Возвращает FReply::Unhandled()
```

<a id="sym-392912"></a>

## SNiagaraConvertPinSocket::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 180 · function

```
FReply SNiagaraConvertPinSocket::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 180–190

```
182 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
184   Объявляет — TSharedRef<SWidget> MenuContent = OnSummonContextMenu();
185   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
186   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
187   Возвращает FReply::Handled()
189 Возвращает FReply::Unhandled()
```

<a id="sym-392913"></a>

## SNiagaraConvertPinSocket::OnDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 192 · function

```
FReply SNiagaraConvertPinSocket::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 192–199

```
194 Объявляет — TSharedRef<FNiagaraConvertDragDropOp> DragDropOp = MakeShareable(new FNiagaraConvertDragDropOp(SocketViewModel.ToSharedRef()));
195 Записывает в DragDropOp->CurrentHoverText значение SocketViewModel->GetDisplayPathText()
196 Вызывает DragDropOp->SetupDefaults()
197 Вызывает DragDropOp->Construct()
198 Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
```

<a id="sym-392914"></a>

## SNiagaraConvertPinSocket::OnDragEnter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 201 · function

```
void SNiagaraConvertPinSocket::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

AST · строки 201–209

```
203 Объявляет — TSharedPtr<FNiagaraConvertDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FNiagaraConvertDragDropOp>();
204 Если (DragDropOp.IsValid())
206   Вызывает DragDropOp->ResetToDefaultToolTip()
207   Записывает в bIsDraggedOver значение true
```

<a id="sym-392915"></a>

## SNiagaraConvertPinSocket::OnDragLeave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 211 · function

```
void SNiagaraConvertPinSocket::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

AST · строки 211–219

```
213 Объявляет — TSharedPtr<FNiagaraConvertDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FNiagaraConvertDragDropOp>();
214 Если (DragDropOp.IsValid())
216   Вызывает DragDropOp->ResetToDefaultToolTip()
217   Записывает в bIsDraggedOver значение false
```

<a id="sym-392916"></a>

## SNiagaraConvertPinSocket::OnDragOver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 221 · function

```
FReply SNiagaraConvertPinSocket::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 221–249

```
223 Объявляет — TSharedPtr<FNiagaraConvertDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FNiagaraConvertDragDropOp>();
224 Если (DragDropOp.IsValid() && SocketViewModel->CanBeConnected() && SocketViewModel != DragDropOp->SocketViewModel)
226   Вызывает DragDropOp->ResetToDefaultToolTip()
227   Записывает в bIsDraggedOver значение true
229   Объявляет — FText ConnectionMessage;
230   Объявляет — bool bWarning = false;
231   Объявляет — bool bCanConnectSockets = SocketViewModel->CanConnect(DragDropOp->SocketViewModel, ConnectionMessage, bWarning);
232   Записывает в DragDropOp->CurrentHoverText значение ConnectionMessage
233   Если (bCanConnectSockets == false)
235     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
237   Иначе
237     Если (bWarning)
239       Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OKWarn"))
241     Иначе
243       Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
246   Возвращает FReply::Handled()
248 Возвращает FReply::Unhandled()
```

<a id="sym-392917"></a>

## SNiagaraConvertPinSocket::OnDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 251 · function

```
FReply SNiagaraConvertPinSocket::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 251–268

```
253 Объявляет — TSharedPtr<FNiagaraConvertDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FNiagaraConvertDragDropOp>();
254 Если (DragDropOp.IsValid() && SocketViewModel->CanBeConnected() && SocketViewModel != DragDropOp->SocketViewModel)
256   Объявляет — FText ConnectionMessage;
257   Объявляет — bool bWarning = false;
258   Объявляет — bool bCanConnectSockets = SocketViewModel->CanConnect(DragDropOp->SocketViewModel, ConnectionMessage, bWarning);
259   Если (bCanConnectSockets)
261     Объявляет — FScopedTransaction ConnectTransaction(NSLOCTEXT("NiagaraConvertPinSocket", "ConvertNodeConnectTransaction", "Connect inner convert pins"));
262     Вызывает SocketViewModel->Connect(DragDropOp->SocketViewModel)
264   Записывает в bIsDraggedOver значение false
265   Возвращает FReply::Handled()
267 Возвращает FReply::Unhandled()
```

<a id="sym-392918"></a>

## SNiagaraConvertPinSocket::GetBackgroundBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 270 · function

```
const FSlateBrush * SNiagaraConvertPinSocket::GetBackgroundBrush() const
```

AST · строки 270–275

```
272 Возвращает IsHovered() || (bIsDraggedOver && SocketViewModel->CanBeConnected()) ? BackgroundHoveredBrush : BackgroundBrush
```

<a id="sym-392919"></a>

## SNiagaraConvertPinSocket::GetSocketBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 277 · function

```
const FSlateBrush * SNiagaraConvertPinSocket::GetSocketBrush() const
```

AST · строки 277–282

```
279 Возвращает SocketViewModel->GetIsConnected() ? ConnectedBrush : DisconnectedBrush
```

<a id="sym-392920"></a>

## SNiagaraConvertPinSocket::OnSummonContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 284 · function

```
TSharedRef<SWidget> SNiagaraConvertPinSocket::OnSummonContextMenu()
```

AST · строки 284–306

```
286 Объявляет — FMenuBuilder SocketMenuBuilder(true, nullptr);
288 Вызывает SocketMenuBuilder.BeginSection("NiagaraConvertPinSocketPinActions", LOCTEXT("PinActionsMenuHeader", "Pin Actions"))
289 Вызывает SocketMenuBuilder.AddMenuEntry( LOCTEXT("BreakAllConnections", "Break Link(s)"), LOCTEXT("RemoveConvertPinToolTip", "Break all links for this internal pin."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraConvertPinSocket::OnBreakConnections)))
295 Объявляет — TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> ConnectedSockets;
296 Вызывает SocketViewModel->GetConnectedSockets(ConnectedSockets)
297 Если (ConnectedSockets.Num() > 1)
299   Вызывает SocketMenuBuilder.AddSubMenu( LOCTEXT("BreakSpecificConnection", "Break Link To..."), LOCTEXT("BreakSpecificConnectionToolTip", "Break a specific link to an internal pin."), FNewMenuDelegate::CreateSP(this, &SNiagaraConvertPinSocket::GenerateBreakSpecificSubMenu, ConnectedSockets))
305 Возвращает SocketMenuBuilder.MakeWidget()
```

<a id="sym-392921"></a>

## SNiagaraConvertPinSocket::GenerateBreakSpecificSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 308 · function

```
void SNiagaraConvertPinSocket::GenerateBreakSpecificSubMenu(FMenuBuilder & MenuBuilder,TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> ConnectedSockets)
```

AST · строки 308–321

```
310 Если (ConnectedSockets.Num() > 0)
312   Перебор — for (TSharedRef<FNiagaraConvertPinSocketViewModel> ConnectedSocket : ConnectedSockets)
314     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("BreakSpecificConnectionFormat", "Break link to {0}"), ConnectedSocket->GetDisplayPathText()), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraConvertPinSocket::OnBreakConnection, ConnectedSocket)))
```

<a id="sym-392922"></a>

## SNiagaraConvertPinSocket::OnBreakConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 323 · function

```
void SNiagaraConvertPinSocket::OnBreakConnections()
```

Передаёт управление SocketViewModel->DisconnectAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает SocketViewModel->DisconnectAll()
```

<a id="sym-392923"></a>

## SNiagaraConvertPinSocket::OnBreakConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.cpp, строка 328 · function

```
void SNiagaraConvertPinSocket::OnBreakConnection(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketToDisconnect)
```

Передаёт управление SocketViewModel->DisconnectSpecific с аргументами SocketToDisconnect. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает SocketViewModel->DisconnectSpecific(SocketToDisconnect)
```

<a id="sym-392924"></a>

## FNiagaraConvertDragDropOp::FNiagaraConvertDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 17 · prototype

```
FNiagaraConvertDragDropOp::FNiagaraConvertDragDropOp(TSharedRef<FNiagaraConvertPinSocketViewModel> InSocketViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392906)

<a id="sym-392925"></a>

## FNiagaraConvertDragDropOp::OnDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 20 · prototype

```
void FNiagaraConvertDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392907)

Комментарий исходника

```
~ FDragDropOperation interface.
```

<a id="sym-392926"></a>

## FNiagaraConvertDragDropOp::OnDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 21 · prototype

```
void FNiagaraConvertDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392908)

<a id="sym-392927"></a>

## SNiagaraConvertPinSocket::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 31 · function

```
SNiagaraConvertPinSocket::SLATE_BEGIN_ARGS(SNiagaraConvertPinSocket)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-392928"></a>

## SNiagaraConvertPinSocket::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 32 · prototype

```
SNiagaraConvertPinSocket::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-392929"></a>

## SNiagaraConvertPinSocket::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 34 · prototype

```
void SNiagaraConvertPinSocket::Construct(const FArguments & InArgs,TSharedRef<FNiagaraConvertPinSocketViewModel> InSocketViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392909)

<a id="sym-392930"></a>

## SNiagaraConvertPinSocket::OnArrangeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 37 · prototype

```
void SNiagaraConvertPinSocket::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392910)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-392931"></a>

## SNiagaraConvertPinSocket::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 38 · prototype

```
FReply SNiagaraConvertPinSocket::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392911)

<a id="sym-392932"></a>

## SNiagaraConvertPinSocket::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 39 · prototype

```
FReply SNiagaraConvertPinSocket::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392912)

<a id="sym-392933"></a>

## SNiagaraConvertPinSocket::OnDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 40 · prototype

```
FReply SNiagaraConvertPinSocket::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392913)

<a id="sym-392934"></a>

## SNiagaraConvertPinSocket::OnDragEnter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 41 · prototype

```
void SNiagaraConvertPinSocket::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392914)

<a id="sym-392935"></a>

## SNiagaraConvertPinSocket::OnDragLeave

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 42 · prototype

```
void SNiagaraConvertPinSocket::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392915)

<a id="sym-392936"></a>

## SNiagaraConvertPinSocket::OnDragOver

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 43 · prototype

```
FReply SNiagaraConvertPinSocket::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392916)

<a id="sym-392937"></a>

## SNiagaraConvertPinSocket::OnDrop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 44 · prototype

```
FReply SNiagaraConvertPinSocket::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0393.md#sym-392917)

<a id="sym-392938"></a>

## SNiagaraConvertPinSocket::GetBackgroundBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 47 · prototype

```
const FSlateBrush * SNiagaraConvertPinSocket::GetBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392918)

<a id="sym-392939"></a>

## SNiagaraConvertPinSocket::GetSocketBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 49 · prototype

```
const FSlateBrush * SNiagaraConvertPinSocket::GetSocketBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392919)

<a id="sym-392940"></a>

## SNiagaraConvertPinSocket::OnSummonContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 51 · prototype

```
TSharedRef<SWidget> SNiagaraConvertPinSocket::OnSummonContextMenu()
```

[Разбор связанной реализации](symbols-0393.md#sym-392920)

<a id="sym-392941"></a>

## SNiagaraConvertPinSocket::GenerateBreakSpecificSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 52 · prototype

```
void SNiagaraConvertPinSocket::GenerateBreakSpecificSubMenu(FMenuBuilder & MenuBuilder,TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> ConnectedSockets)
```

[Разбор связанной реализации](symbols-0393.md#sym-392921)

<a id="sym-392942"></a>

## SNiagaraConvertPinSocket::OnBreakConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 54 · prototype

```
void SNiagaraConvertPinSocket::OnBreakConnections()
```

[Разбор связанной реализации](symbols-0393.md#sym-392922)

<a id="sym-392943"></a>

## SNiagaraConvertPinSocket::OnBreakConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraConvertPinSocket.h, строка 56 · prototype

```
void SNiagaraConvertPinSocket::OnBreakConnection(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketToDisconnect)
```

[Разбор связанной реализации](symbols-0393.md#sym-392923)

<a id="sym-392944"></a>

## SNiagaraDebugCaptureView::OnNumFramesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 19 · function

```
void SNiagaraDebugCaptureView::OnNumFramesChanged(int32 InNumFrames)
```

AST · строки 19–22

```
21 Записывает в NumFrames значение FMath::Max(1, InNumFrames)
```

<a id="sym-392945"></a>

## SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 24 · function

```
void SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 24–69

```
26 Цикл — for(TObjectIterator<UNiagaraComponent> NiagaraComponentIt; NiagaraComponentIt; ++NiagaraComponentIt)
28   Объявляет — UNiagaraComponent* NiagaraComponent = *NiagaraComponentIt;
32   Если (!IsValid(NiagaraComponent) || NiagaraComponent->HasAnyFlags(RF_ClassDefaultObject))
34     Переходит к следующей итерации — continue;
38   Если (NiagaraComponent->GetAsset() != &SystemViewModel->GetSystem())
40     Переходит к следующей итерации — continue;
43   Объявляет — UWorld* World = NiagaraComponent->GetWorld();
44   Если (!World)
46     Переходит к следующей итерации — continue;
51   Если (World->IsPreviewWorld() && NiagaraComponent != SystemViewModel->GetPreviewComponent())
53     Переходит к следующей итерации — continue;
56   Объявляет — FText ComponentName;
57   Объявляет — FText ComponentTooltip;
58   Вызывает GetComponentNameAndTooltip(NiagaraComponent, ComponentName, ComponentTooltip)
60   Вызывает MenuBuilder.AddMenuEntry( ComponentName, ComponentTooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([&, WeakNiagaraComponent=MakeWeakObjectPtr(NiagaraComponent)]() { WeakTargetComponent = WeakNiagaraComponent; })))
```

<a id="sym-392946"></a>

## SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent::__anonff088f8b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 65 · function

```
SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent::__anonff088f8b0102()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&, WeakNiagaraComponent=MakeWeakObjectPtr(NiagaraComponent)]
66 Записывает в WeakTargetComponent значение WeakNiagaraComponent
```

<a id="sym-392947"></a>

## SNiagaraDebugCaptureView::GetComponentNameAndTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 71 · function

```
void SNiagaraDebugCaptureView::GetComponentNameAndTooltip(const UNiagaraComponent * InComponent,FText & OutName,FText & OutTooltip) const
```

AST · строки 71–93

```
73 Объявляет — const UNiagaraComponent* PreviewComponent = SystemViewModel->GetPreviewComponent();
75 Если (InComponent == nullptr)
77   Записывает в OutName значение LOCTEXT("NullComponentLabel", "Unknown")
78   Записывает в OutTooltip значение LOCTEXT("NullComponentTooltip", "Unknown")
80 Иначе
80   Если (PreviewComponent == InComponent)
82     Записывает в OutName значение LOCTEXT("PreviewComponentLabel", "Editor Viewport")
83     Записывает в OutTooltip значение LOCTEXT("PreviewComponentTooltip", "The instance of the Niagara Component in the Niagara editor viewport.")
85   Иначе
87     Объявляет — const UWorld* World = InComponent->GetWorld();
88     Объявляет — const EWorldType::Type WorldType = World ? EWorldType::Type(World->WorldType) : EWorldType::None;
89     Объявляет — const AActor* Actor = InComponent->GetOwner();
90     Записывает в OutName значение FText::Format(LOCTEXT("SourceComponentLabel","World: \"{0} - {1}\" Actor: \"{2}\""), World ? FText::FromString(World->GetName()) : FText::GetEmpty(), FText::FromString(LexToString(WorldType)), Actor ? FText::FromString(Actor->GetActorNameOrLabel()) : FText::GetEmpty())
91     Записывает в OutTooltip значение OutName
```

<a id="sym-392948"></a>

## SNiagaraDebugCaptureView::GenerateCaptureMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 95 · function

```
TSharedRef<SWidget> SNiagaraDebugCaptureView::GenerateCaptureMenuContent()
```

AST · строки 95–146

```
97 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
99 Вызывает MenuBuilder.BeginSection("CaptureFrameMode", LOCTEXT("CaptureModeMenu", "Capture Mode"))
101 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SingleFrameCaptureMode", "Single Frame"), LOCTEXT("SingleFrameCaptureModeTooltip", "Capture a single frame and display it in the current window."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){FrameMode = ENiagaraDebugCaptureFrameMode::SingleFrame;}), FCanExecuteAction(), FIsActionChecked::CreateLambda([&]() { return FrameMode == ENiagaraDebugCaptureFrameMode::SingleFrame; }) ), NAME_None, EUserInterfaceActionType::Check )
116 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MultiFrameCaptureMode", "Multi Frame (Standalone Editor)"), LOCTEXT("MultiFrameCaptureModeTooltip", "Capture the specified number of frames and open the results in the standalone Sim Cache editor."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){FrameMode = ENiagaraDebugCaptureFrameMode::MultiFrame;}), FCanExecuteAction(), FIsActionChecked::CreateLambda([&]() { return FrameMode == ENiagaraDebugCaptureFrameMode::MultiFrame; }) ), NAME_None, EUserInterfaceActionType::Check )
133 Вызывает MenuBuilder.EndSection()
134 Вызывает MenuBuilder.BeginSection("TargetSelection", LOCTEXT("TargetSelectionMenu", "Component Selection"))
136 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TargetSelection", "Target Component"), LOCTEXT("TargetSelectionTooltip", "Select the Niagara Component of this system for capturing."), FNewMenuDelegate::CreateRaw(this, &SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent) )
142 Вызывает MenuBuilder.EndSection()
145 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-392949"></a>

## SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 106 · function

```
SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0202()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Записывает в FrameMode значение ENiagaraDebugCaptureFrameMode::SingleFrame
```

<a id="sym-392950"></a>

## SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 109 · function

```
SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0302()
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&]
110 Возвращает FrameMode == ENiagaraDebugCaptureFrameMode::SingleFrame
```

<a id="sym-392951"></a>

## SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 121 · function

```
SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0402()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this]
121 Записывает в FrameMode значение ENiagaraDebugCaptureFrameMode::MultiFrame
```

<a id="sym-392952"></a>

## SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 124 · function

```
SNiagaraDebugCaptureView::GenerateCaptureMenuContent::__anonff088f8b0502()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&]
125 Возвращает FrameMode == ENiagaraDebugCaptureFrameMode::MultiFrame
```

<a id="sym-392953"></a>

## SNiagaraDebugCaptureView::GenerateFilterMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 148 · function

```
TSharedRef<SWidget> SNiagaraDebugCaptureView::GenerateFilterMenuContent()
```

AST · строки 148–158

```
150 Объявляет — TSharedRef<SWidget> Content = SNew(SBox) .MinDesiredHeight(400.0f) .MinDesiredWidth(200.0f) [ OverviewFilterWidget.ToSharedRef() ];
157 Возвращает Content
```

<a id="sym-392954"></a>

## SNiagaraDebugCaptureView::GetCaptureLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 160 · function

```
FText SNiagaraDebugCaptureView::GetCaptureLabel()
```

AST · строки 160–171

```
162 Выбор ветви — switch(FrameMode)
164   Ветка ENiagaraDebugCaptureFrameMode::SingleFrame
165     Возвращает LOCTEXT("CaptureSingle", "Capture (Single)")
166   Ветка ENiagaraDebugCaptureFrameMode::MultiFrame
167     Возвращает LOCTEXT("CaptureMulti", "Capture (Multi)")
168   Ветка default
169     Возвращает FText()
```

<a id="sym-392955"></a>

## SNiagaraDebugCaptureView::GetCaptureTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 173 · function

```
FText SNiagaraDebugCaptureView::GetCaptureTooltip()
```

AST · строки 173–184

```
175 Выбор ветви — switch(FrameMode)
177   Ветка ENiagaraDebugCaptureFrameMode::SingleFrame
178     Возвращает LOCTEXT("CapturSingleToolTip", "Captures a single frame, and displays it in the current window.")
179   Ветка ENiagaraDebugCaptureFrameMode::MultiFrame
180     Возвращает LOCTEXT("CaptureMultiToolTip", "Captures the specified number of frames, and opens the cache in a standalone editor.")
181   Ветка default
182     Возвращает FText()
```

<a id="sym-392956"></a>

## SNiagaraDebugCaptureView::GetCaptureIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 186 · function

```
FSlateIcon SNiagaraDebugCaptureView::GetCaptureIcon()
```

AST · строки 186–197

```
188 Выбор ветви — switch(FrameMode)
190   Ветка ENiagaraDebugCaptureFrameMode::SingleFrame
191     Возвращает FSlateIcon (FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.SimCache.CaptureSingleIcon")
192   Ветка ENiagaraDebugCaptureFrameMode::MultiFrame
193     Возвращает FSlateIcon (FNiagaraEditorStyle::Get().GetStyleSetName(), "NiagaraEditor.SimCache.CaptureMultiIcon")
194   Ветка default
195     Возвращает FSlateIcon()
```

<a id="sym-392957"></a>

## GetTempCacheName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 201 · function

```
FName GetTempCacheName(const FString & SystemName)
```

AST · строки 201–204

```
203 Возвращает FNiagaraEditorUtilities::GetUniqueObjectName<UNiagaraSimCache>(GetTransientPackage(), TEXT("TempCache_") + SystemName)
```

<a id="sym-392958"></a>

## SNiagaraDebugCaptureView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 206 · function

```
void SNiagaraDebugCaptureView::Construct(const FArguments & InArgs,const TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,const TSharedRef<FNiagaraSimCacheViewModel> InSimCacheViewModel)
```

AST · строки 206–305

```
208 Записывает в NumFrames значение FMath::Max(1, GetDefault<UNiagaraSettings>()->QuickSimCacheCaptureFrameCount)
210 Записывает в WeakTargetComponent значение InSystemViewModel->GetPreviewComponent()
211 Записывает в SimCacheViewModel значение InSimCacheViewModel
212 Записывает в SystemViewModel значение InSystemViewModel
214 Записывает в CapturedCache значение NewObject<UNiagaraSimCache>(GetTransientPackage(), GetTempCacheName(InSystemViewModel->GetSystem().GetName()))
215 Вызывает SimCacheViewModel.Get()->Initialize(CapturedCache)
216 Вызывает CapturedCache->SetFlags(RF_Transient)
218 Объявляет — FDetailsViewArgs DetailsViewArgs;
219 Записывает в DetailsViewArgs.bShowOptions значение false
221 Вызывает SAssignNew(OverviewFilterWidget, SNiagaraSimCacheOverview) .SimCacheViewModel(SimCacheViewModel)
224 Объявляет — FSlimHorizontalToolBarBuilder DebugCaptureToolbarBuilder (MakeShareable(new FUICommandList), FMultiBoxCustomization::None);
226 Вызывает DebugCaptureToolbarBuilder.BeginSection("Filter")
228 Вызывает DebugCaptureToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &SNiagaraDebugCaptureView::GenerateFilterMenuContent), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(SimCacheViewModel.ToSharedRef(), &FNiagaraSimCacheViewModel::GetSelectedText)), LOCTEXT("FilterCombo_Tooltip", "Change filter and selection"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"Icons.Filter") )
236 Вызывает DebugCaptureToolbarBuilder.EndSection()
238 Вызывает DebugCaptureToolbarBuilder.BeginSection("Capture")
240 Вызывает DebugCaptureToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SNiagaraDebugCaptureView::OnCaptureSelected)), NAME_None, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SNiagaraDebugCaptureView::GetCaptureLabel)), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SNiagaraDebugCaptureView::GetCaptureTooltip)), TAttribute< FSlateIcon >::Create(TAttribute< FSlateIcon >::FGetter::CreateRaw(this, &SNiagaraDebugCaptureView::GetCaptureIcon)) )
247 Вызывает DebugCaptureToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &SNiagaraDebugCaptureView::GenerateCaptureMenuContent), LOCTEXT("CaptureCombo_Label", "Capture Options"), LOCTEXT("CaptureCombo_Tooltip", "Capture Options Menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(),"LevelEditor.Build"), true )
257 Вызывает DebugCaptureToolbarBuilder.EndSection()
259 Вызывает DebugCaptureToolbarBuilder.BeginSection("Frames")
261 Вызывает DebugCaptureToolbarBuilder.AddWidget( SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NumberOfFrames", "Frames")) .IsEnabled_Lambda([this]{return FrameMode == ENiagaraDebugCaptureFrameMode::MultiFrame;}) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<int32>) .Value(NumFrames) .MinValue(1) .OnValueChanged(this, &SNiagaraDebugCaptureView::OnNumFramesChanged) .IsEnabled_Lambda([this]{return FrameMode == ENiagaraDebugCaptureFrameMode::MultiFrame;}) ] )
282 Вызывает DebugCaptureToolbarBuilder.EndSection()
284 Вызывает DebugCaptureToolbarBuilder.BeginSection("Export")
286 Объявляет — TSharedRef<FNiagaraSimCacheViewModel> SimCacheViewModelRef = SimCacheViewModel.ToSharedRef();
287 Вызывает DebugCaptureToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CopyActiveToClipboard), FCanExecuteAction::CreateSP(SimCacheViewModelRef, &FNiagaraSimCacheViewModel::CanCopyActiveToClipboard) ), NAME_None, LOCTEXT("CopyToCSV", "Copy to CSV"), LOCTEXT("CopyToCSVTooltip", "Copies the currently selected view to the clipboard in CSV format."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") )
298 Вызывает DebugCaptureToolbarBuilder.EndSection()
300 Операция — ChildSlot [ DebugCaptureToolbarBuilder.MakeWidget() ]
```

<a id="sym-392959"></a>

## SNiagaraDebugCaptureView::Construct::__anonff088f8b0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 269 · function

```
SNiagaraDebugCaptureView::Construct::__anonff088f8b0602
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает FrameMode == ENiagaraDebugCaptureFrameMode::MultiFrame
```

<a id="sym-392960"></a>

## SNiagaraDebugCaptureView::Construct::__anonff088f8b0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 278 · function

```
SNiagaraDebugCaptureView::Construct::__anonff088f8b0702
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this]
278 Возвращает FrameMode == ENiagaraDebugCaptureFrameMode::MultiFrame
```

<a id="sym-392961"></a>

## SNiagaraDebugCaptureView::SNiagaraDebugCaptureView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 307 · function

```
SNiagaraDebugCaptureView::SNiagaraDebugCaptureView()
```

Выполняет присваивание CapturedCache из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–310

```
309 Записывает в CapturedCache значение nullptr
```

<a id="sym-392962"></a>

## SNiagaraDebugCaptureView::~SNiagaraDebugCaptureView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 312 · function

```
SNiagaraDebugCaptureView::~SNiagaraDebugCaptureView()
```

AST · строки 312–319

```
314 Если (CapturedCache.IsValid())
316   Вызывает CapturedCache->MarkAsGarbage()
317   Вызывает CapturedCache.Reset()
```

<a id="sym-392963"></a>

## SNiagaraDebugCaptureView::OnCaptureSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 321 · function

```
void SNiagaraDebugCaptureView::OnCaptureSelected()
```

AST · строки 321–334

```
323 Выбор ветви — switch(FrameMode)
325   Ветка ENiagaraDebugCaptureFrameMode::SingleFrame
326     Вызывает OnSingleFrameSelected()
327     Выходит из ближайшего цикла или switch — break;
328   Ветка ENiagaraDebugCaptureFrameMode::MultiFrame
329     Вызывает OnMultiFrameSelected()
330     Выходит из ближайшего цикла или switch — break;
331   Ветка default
332     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-392964"></a>

## SNiagaraDebugCaptureView::OnSingleFrameSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 336 · function

```
void SNiagaraDebugCaptureView::OnSingleFrameSelected()
```

AST · строки 336–364

```
338 Объявляет — UNiagaraComponent* TargetComponent = WeakTargetComponent.Get();
339 Если (!bIsCaptureActive && TargetComponent && CapturedCache.IsValid())
341   Объявляет — TSharedPtr<ISequencer> Sequencer = SystemViewModel.Get()->GetSequencer();
342   Вызывает Sequencer->OnPlay(false)
344   Объявляет — FQualifiedFrameTime StartTime = Sequencer->GetGlobalTime();
345   Объявляет — float CurrentAge = TargetComponent->GetDesiredAge();
347   Объявляет — UNiagaraSimCache* OutCache = CapturedCache.Get();
349   Вызывает SimCacheCapture.CaptureCurrentFrameImmediate(CapturedCache.Get(), FNiagaraSimCacheCreateParameters::CreateForDebugging(), TargetComponent, OutCache, true, 0.01666f)
351   Если (OutCache)
354     Объявляет — FFrameRate SystemFrameRate (60, 1);
355     Объявляет — FFrameTime NewTime = StartTime.ConvertTo(SystemFrameRate) + FQualifiedFrameTime(1, SystemFrameRate).Time;
357     Вызывает TargetComponent->SetDesiredAge(CurrentAge + 0.01666f)
359     Вызывает Sequencer->SetGlobalTime(ConvertFrameTime(NewTime, SystemFrameRate, StartTime.Rate))
361     Вызывает OnCaptureComplete(CapturedCache.Get())
```

<a id="sym-392965"></a>

## SNiagaraDebugCaptureView::OnMultiFrameSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 366 · function

```
void SNiagaraDebugCaptureView::OnMultiFrameSelected()
```

AST · строки 366–385

```
368 Объявляет — UNiagaraComponent* TargetComponent = WeakTargetComponent.Get();
369 Если (!bIsCaptureActive && TargetComponent)
371   Объявляет — UNiagaraSimCache* MultiFrameCache = NewObject<UNiagaraSimCache>(GetTransientPackage(), GetTempCacheName(TargetComponent->GetFXSystemAsset()->GetName()));
372   Вызывает MultiFrameCache->SetFlags(RF_Transient)
374   Объявляет — FNiagaraSimCacheCaptureParameters CaptureParameters;
375   Записывает в CaptureParameters.NumFrames значение NumFrames
376   Записывает в CaptureParameters.bCaptureAllFramesImmediatly значение true
377   Записывает в CaptureParameters.ImmediateCaptureDeltaTime значение 0.01666f
379   Записывает в bIsCaptureActive значение true
381   Вызывает SimCacheCapture.OnCaptureComplete().AddSP(this, &SNiagaraDebugCaptureView::OnCaptureComplete)
383   Вызывает SimCacheCapture.CaptureNiagaraSimCache(MultiFrameCache, FNiagaraSimCacheCreateParameters::CreateForDebugging(), TargetComponent, CaptureParameters)
```

<a id="sym-392966"></a>

## SNiagaraDebugCaptureView::OnCaptureComplete

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.cpp, строка 387 · function

```
void SNiagaraDebugCaptureView::OnCaptureComplete(UNiagaraSimCache * CapturedSimCache)
```

AST · строки 387–405

```
389 Записывает в bIsCaptureActive значение false
390 Вызывает SystemViewModel.Get()->GetSequencer().Get()->Pause()
392 Вызывает SimCacheViewModel->RefreshSelection()
394 Выбор ветви — switch(FrameMode)
396   Ветка ENiagaraDebugCaptureFrameMode::SingleFrame
397     Вызывает RequestSpreadsheetTab.ExecuteIfBound()
398     Выходит из ближайшего цикла или switch — break;
399   Ветка ENiagaraDebugCaptureFrameMode::MultiFrame
400     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CapturedSimCache, EToolkitMode::Standalone)
401     Выходит из ближайшего цикла или switch — break;
402   Ветка default
403     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-392967"></a>

## SNiagaraDebugCaptureView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 22 · function

```
SNiagaraDebugCaptureView::SLATE_BEGIN_ARGS(SNiagaraDebugCaptureView)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-392968"></a>

## SNiagaraDebugCaptureView::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 25 · prototype

```
SNiagaraDebugCaptureView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-392969"></a>

## SNiagaraDebugCaptureView::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 27 · prototype

```
SNiagaraDebugCaptureView::DECLARE_DELEGATE(FOnRequestSpreadsheetTab)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestSpreadsheetTab). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-392970"></a>

## SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 30 · prototype

```
void SNiagaraDebugCaptureView::CreateComponentSelectionMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0393.md#sym-392945)

<a id="sym-392971"></a>

## SNiagaraDebugCaptureView::GetComponentNameAndTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 31 · prototype

```
void SNiagaraDebugCaptureView::GetComponentNameAndTooltip(const UNiagaraComponent * InComponent,FText & OutName,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392947)

<a id="sym-392972"></a>

## SNiagaraDebugCaptureView::GenerateCaptureMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 32 · prototype

```
TSharedRef<SWidget> SNiagaraDebugCaptureView::GenerateCaptureMenuContent()
```

[Разбор связанной реализации](symbols-0393.md#sym-392948)

<a id="sym-392973"></a>

## SNiagaraDebugCaptureView::GenerateFilterMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 33 · prototype

```
TSharedRef<SWidget> SNiagaraDebugCaptureView::GenerateFilterMenuContent()
```

[Разбор связанной реализации](symbols-0393.md#sym-392953)

<a id="sym-392974"></a>

## SNiagaraDebugCaptureView::GetCaptureLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 35 · prototype

```
FText SNiagaraDebugCaptureView::GetCaptureLabel()
```

[Разбор связанной реализации](symbols-0393.md#sym-392954)

<a id="sym-392975"></a>

## SNiagaraDebugCaptureView::GetCaptureTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 36 · prototype

```
FText SNiagaraDebugCaptureView::GetCaptureTooltip()
```

[Разбор связанной реализации](symbols-0393.md#sym-392955)

<a id="sym-392976"></a>

## SNiagaraDebugCaptureView::GetCaptureIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 37 · prototype

```
FSlateIcon SNiagaraDebugCaptureView::GetCaptureIcon()
```

[Разбор связанной реализации](symbols-0393.md#sym-392956)

<a id="sym-392977"></a>

## SNiagaraDebugCaptureView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 38 · prototype

```
void SNiagaraDebugCaptureView::Construct(const FArguments & InArgs,const TSharedRef<FNiagaraSystemViewModel> SystemViewModel,const TSharedRef<FNiagaraSimCacheViewModel> SimCacheViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392958)

<a id="sym-392978"></a>

## SNiagaraDebugCaptureView::SNiagaraDebugCaptureView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 39 · prototype

```
SNiagaraDebugCaptureView::SNiagaraDebugCaptureView()
```

[Разбор связанной реализации](symbols-0393.md#sym-392961)

<a id="sym-392979"></a>

## SNiagaraDebugCaptureView::OnRequestSpreadsheetTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 41 · function

```
FOnRequestSpreadsheetTab & SNiagaraDebugCaptureView::OnRequestSpreadsheetTab()
```

Границы Ctags · строки 41–41

```
41 Возвращает RequestSpreadsheetTab
```

<a id="sym-392980"></a>

## SNiagaraDebugCaptureView::OnCaptureSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 44 · prototype

```
void SNiagaraDebugCaptureView::OnCaptureSelected()
```

[Разбор связанной реализации](symbols-0393.md#sym-392963)

<a id="sym-392981"></a>

## SNiagaraDebugCaptureView::OnSingleFrameSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 45 · prototype

```
void SNiagaraDebugCaptureView::OnSingleFrameSelected()
```

[Разбор связанной реализации](symbols-0393.md#sym-392964)

<a id="sym-392982"></a>

## SNiagaraDebugCaptureView::OnMultiFrameSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 46 · prototype

```
void SNiagaraDebugCaptureView::OnMultiFrameSelected()
```

[Разбор связанной реализации](symbols-0393.md#sym-392965)

<a id="sym-392983"></a>

## SNiagaraDebugCaptureView::OnCaptureComplete

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugCaptureView.h, строка 47 · prototype

```
void SNiagaraDebugCaptureView::OnCaptureComplete(UNiagaraSimCache * CapturedSimCache)
```

[Разбор связанной реализации](symbols-0393.md#sym-392966)

<a id="sym-392984"></a>

## NiagaraDebuggerLocal::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 52 · prototype

```
NiagaraDebuggerLocal::DECLARE_DELEGATE_TwoParams(FOnExecConsoleCommand,const TCHAR *,bool)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExecConsoleCommand,const TCHAR *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-392985"></a>

## NiagaraDebuggerLocal::CreateTAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 55 · function

```
TAttribute<T> NiagaraDebuggerLocal::CreateTAttribute(TFunction<T ()> InFunction)
```

AST · строки 55–58

```
57 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateLambda(InFunction))
```

<a id="sym-392986"></a>

## NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 60 · function

```
void NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry(FMenuBuilder & MenuBuilder,const FText & Label,const TCHAR * ConsoleVariableName)
```

AST · строки 60–80

```
62 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(ConsoleVariableName);
63 Если ( !ensure(ConsoleVariable) )
65   Завершает вызов без значения
68 Вызывает MenuBuilder.AddMenuEntry( Label, FText::Format(LOCTEXT("ConsoleVariableFormat", "{0}\nSee console variable '{1}'"), ConsoleVariable->GetDetailedHelp(), FText::FromString(ConsoleVariableName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ConsoleVariable]() { ConsoleVariable->Set(!ConsoleVariable->GetBool()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([ConsoleVariable]() { return ConsoleVariable->GetBool(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-392987"></a>

## NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry::__anon8b6f083a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 73 · function

```
NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry::__anon8b6f083a0102()
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [ConsoleVariable]
73 Вызывает ConsoleVariable->Set(!ConsoleVariable->GetBool())
```

<a id="sym-392988"></a>

## NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry::__anon8b6f083a0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 75 · function

```
NiagaraDebuggerLocal::CreateConsoleVariableMenuEntry::__anon8b6f083a0202()
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [ConsoleVariable]
75 Возвращает ConsoleVariable->GetBool()
```

<a id="sym-392989"></a>

## NiagaraDebugHudTab::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 87 · function

```
void NiagaraDebugHudTab::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager)
```

AST · строки 87–126

```
89 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
91 Объявляет — UNiagaraDebugHUDSettings* DebugHudSettings = GetMutableDefault<UNiagaraDebugHUDSettings>();
93 Объявляет — FDetailsViewArgs DetailsViewArgs;
94 Записывает в DetailsViewArgs.bHideSelectionTip значение true
95 Записывает в DetailsViewArgs.NotifyHook значение DebugHudSettings
97 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
98 Записывает в StructureViewArgs.bShowObjects значение true
99 Записывает в StructureViewArgs.bShowAssets значение true
100 Записывает в StructureViewArgs.bShowClasses значение true
101 Записывает в StructureViewArgs.bShowInterfaces значение true
104 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr);
105 Вызывает StructureDetailsView->GetDetailsView()->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDebugHUDSettingsDetailsCustomization::MakeInstance, DebugHudSettings))
107 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FNiagaraDebugHUDSettingsData::StaticStruct(), reinterpret_cast<uint8*>(&DebugHudSettings->Data));
108 Вызывает StructureDetailsView->SetStructureData(StructOnScope)
110 Вызывает TabManager->RegisterTabSpawner( TabName, FOnSpawnTab::CreateLambda( [=](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("DebugHudTitle", "Debug Hud")) [ StructureDetailsView->GetWidget().ToSharedRef() ]; } ) ) .SetDisplayName(LOCTEXT("DebugHudTabTitle", "Debug Hud")) .SetTooltipText(LOCTEXT("DebugHudTooltipText", "Open the Debug Hud tab."))
```

<a id="sym-392990"></a>

## NiagaraDebugHudTab::RegisterTabSpawner::__anon8b6f083a0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 114 · function

```
NiagaraDebugHudTab::RegisterTabSpawner::__anon8b6f083a0302(const FSpawnTabArgs&)
```

Лямбда AST · строки 114–121

```
113 Захват лямбды — [=]
115 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("DebugHudTitle", "Debug Hud")) [ StructureDetailsView->GetWidget().ToSharedRef() ]
```

<a id="sym-392991"></a>

## NiagaraDebugSpawnTab::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 133 · function

```
void NiagaraDebugSpawnTab::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager,TSharedPtr<FNiagaraDebugger> & Debugger)
```

AST · строки 133–152

```
135 Вызывает TabManager->RegisterTabSpawner( TabName, FOnSpawnTab::CreateLambda( [=](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("DebugSpawnTitle", "Debug Spawn")) [ SNew(SNiagaraDebuggerSpawn) .Debugger(Debugger) ]; } ) ) .SetDisplayName(LOCTEXT("DebugSpawnTabTitle", "Debug Spawn")) .SetTooltipText(LOCTEXT("DebugSpawnTooltipText", "Open the Debug Spawn tab."))
```

<a id="sym-392992"></a>

## NiagaraDebugSpawnTab::RegisterTabSpawner::__anon8b6f083a0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 139 · function

```
NiagaraDebugSpawnTab::RegisterTabSpawner::__anon8b6f083a0402(const FSpawnTabArgs&)
```

Лямбда AST · строки 139–147

```
138 Захват лямбды — [=]
140 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("DebugSpawnTitle", "Debug Spawn")) [ SNew(SNiagaraDebuggerSpawn) .Debugger(Debugger) ]
```

<a id="sym-392993"></a>

## NiagaraDebuggerMeshCaptureSpawnTab::RegisterTabSpawner

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 159 · function

```
void NiagaraDebuggerMeshCaptureSpawnTab::RegisterTabSpawner(const TSharedPtr<FTabManager> & TabManager)
```

AST · строки 159–177

```
161 Вызывает TabManager->RegisterTabSpawner( TabName, FOnSpawnTab::CreateLambda( [=](const FSpawnTabArgs&) { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("NiagaraDebuggerMeshCapture", "Mesh Capture")) [ SNew(SNiagaraDebuggerMeshCapture) ]; } ) ) .SetDisplayName(LOCTEXT("NiagaraDebuggerMeshCaptureTitle", "Mesh Capture")) .SetTooltipText(LOCTEXT("NiagaraDebuggerMeshCaptureTooltipText", "Open the mesh capture tab."))
```

<a id="sym-392994"></a>

## NiagaraDebuggerMeshCaptureSpawnTab::RegisterTabSpawner::__anon8b6f083a0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 165 · function

```
NiagaraDebuggerMeshCaptureSpawnTab::RegisterTabSpawner::__anon8b6f083a0502(const FSpawnTabArgs&)
```

Лямбда AST · строки 165–172

```
164 Захват лямбды — [=]
166 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("NiagaraDebuggerMeshCapture", "Mesh Capture")) [ SNew(SNiagaraDebuggerMeshCapture) ]
```

<a id="sym-392995"></a>

## NiagaraPerformanceTab::SPerformanceWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 187 · function

```
NiagaraPerformanceTab::SPerformanceWidget::SLATE_BEGIN_ARGS(SPerformanceWidget)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-392996"></a>

## NiagaraPerformanceTab::SPerformanceWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 188 · prototype

```
NiagaraPerformanceTab::SPerformanceWidget::SLATE_ARGUMENT(NiagaraDebuggerLocal::FOnExecConsoleCommand,ExecConsoleCommand)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-392997"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 191 · function

```
void NiagaraPerformanceTab::SPerformanceWidget::Construct(const FArguments & InArgs)
```

AST · строки 191–287

```
193 Объявляет — using namespace NiagaraDebuggerLocal;
195 Записывает в ExecConsoleCommand значение InArgs._ExecConsoleCommand
197 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateLambda([&]() { ExecConsoleCommand.ExecuteIfBound(TEXT("stat particleperf"), true); return FReply::Handled(); })) .Text(LOCTEXT("ToggleParticlePerf", "Toggle ParticlePerf")) .ToolTipText(LOCTEXT("ToggleParticlePerfTooltip", "Toggles particle performance stat display on & off")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateLambda([&]() { ExecConsoleCommand.ExecuteIfBound(*FString::Printf(TEXT("fx.ParticlePerfStats.RunTest %d"), PerfTestNumFrames), true); return FReply::Handled(); } )) .ToolTipText(LOCTEXT("RunPerfTestTooltip", "Runs performance tests for the number of frames and dumps results to the log / csv.")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("RunPerfTest", "Run Performance Test")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<int>) .Value(CreateTAttribute<TOptional<int>>([&]() { return TOptional<int>(PerfTestNumFrames); })) .AllowSpin(true) .MinValue(1) .MaxValue(TOptional<int>()) .MinSliderValue(1) .MaxSliderValue(60*10) .OnValueChanged(SNumericEntryBox<int>::FOnValueChanged::CreateLambda([&](int InNewValue) { PerfTestNumFrames = InNewValue; })) ] ] ] + SUniformGridPanel::Slot(0, 1) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateLambda([&]() { ExecConsoleCommand.ExecuteIfBound(TEXT("stat NiagaraBaselines"), true); return FReply::Handled(); })) .Text(LOCTEXT("ToggleBaseline", "Toggle Baseline")) .ToolTipText(LOCTEXT("ToggleBaselineTooltip", "Toggles baseline performance display on & off.")) ] + SUniformGridPanel::Slot(0, 2) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateLambda( [&]() { ExecConsoleCommand.ExecuteIfBound(TEXT("fx.Niagara.SystemSimulation.AllowASync 1"), true); return FReply::Handled(); } )) .Text(LOCTEXT("EnableAsyncSim", "Enable Async Simulation")) .ToolTipText(LOCTEXT("EnableAsyncSimTooltip", "Overrides existing settings to enable async simulations.")) ] + SUniformGridPanel::Slot(1, 2) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateLambda( [&]() { ExecConsoleCommand.ExecuteIfBound(TEXT("fx.Niagara.SystemSimulation.AllowASync 0"), true); return FReply::Handled(); } )) .Text(LOCTEXT("DisableAsyncSim", "Disable Async Simulation")) .ToolTipText(LOCTEXT("DisableAsyncSimTooltip", "Overrides existing settings to disable async simulations.")) ] ] ]
```

<a id="sym-392998"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 212 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0602()
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [&]
212 Вызывает ExecConsoleCommand.ExecuteIfBound(TEXT("stat particleperf"), true)
212 Возвращает FReply::Handled()
```

<a id="sym-392999"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 221 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0702()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [&]
221 Вызывает ExecConsoleCommand.ExecuteIfBound(*FString::Printf(TEXT("fx.ParticlePerfStats.RunTest %d"), PerfTestNumFrames), true)
221 Возвращает FReply::Handled()
```

<a id="sym-393000"></a>

## NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraDebugger.cpp, строка 236 · function

```
NiagaraPerformanceTab::SPerformanceWidget::Construct::__anon8b6f083a0802()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [&]
236 Возвращает TOptional<int>(PerfTestNumFrames)
```

