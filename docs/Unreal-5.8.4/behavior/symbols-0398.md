# Записи 397001–398000

[По модулям](README.md) · [Предыдущий том](symbols-0397.md) · [Следующий том](symbols-0399.md)

<a id="sym-397001"></a>

## SNiagaraParameterEditor::SetMaximumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 60 · prototype

```
void SNiagaraParameterEditor::SetMaximumDesiredWidth(TOptional<float> InMaximumDesiredWidth)
```

[Разбор связанной реализации](symbols-0388.md#sym-387029)

Комментарий исходника

```
Sets the maximum desired width for this parameter editor.  If the option parameter is not set it clears the current value.
```

<a id="sym-397002"></a>

## SNiagaraParameterEditor::GetHorizontalAlignment

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 63 · prototype

```
EHorizontalAlignment SNiagaraParameterEditor::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387030)

Комментарий исходника

```
Gets the desired horizontal alignment of this parameter editor for it's parent container.
```

<a id="sym-397003"></a>

## SNiagaraParameterEditor::GetVerticalAlignment

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 66 · prototype

```
EVerticalAlignment SNiagaraParameterEditor::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387031)

Комментарий исходника

```
Gets the desired horizontal alignment of this parameter editor for it's parent container.
```

<a id="sym-397004"></a>

## SNiagaraParameterEditor::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 69 · prototype

```
FVector2D SNiagaraParameterEditor::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387032)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-397005"></a>

## SNiagaraParameterEditor::CanChangeContinuously

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 72 · function

```
bool SNiagaraParameterEditor::CanChangeContinuously() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-397006"></a>

## SNiagaraParameterEditor::SetIsEditingExclusively

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 77 · prototype

```
void SNiagaraParameterEditor::SetIsEditingExclusively(bool bInIsEditingExclusively)
```

[Разбор связанной реализации](symbols-0388.md#sym-387034)

Комментарий исходника

```
Sets whether this is currently the exclusive editor of this parameter, meaning that the corresponding details view
should not be updated.  This hack is necessary because the details view closes all color pickers when
it's changed!
```

<a id="sym-397007"></a>

## SNiagaraParameterEditor::ExecuteOnBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 80 · prototype

```
void SNiagaraParameterEditor::ExecuteOnBeginValueChange()
```

[Разбор связанной реализации](symbols-0388.md#sym-387035)

Комментарий исходника

```
Executes the OnBeginValueChange delegate
```

<a id="sym-397008"></a>

## SNiagaraParameterEditor::ExecuteOnEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 83 · prototype

```
void SNiagaraParameterEditor::ExecuteOnEndValueChange()
```

[Разбор связанной реализации](symbols-0388.md#sym-387036)

Комментарий исходника

```
Executes the OnEndValueChange delegate.
```

<a id="sym-397009"></a>

## SNiagaraParameterEditor::ExecuteOnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 86 · prototype

```
void SNiagaraParameterEditor::ExecuteOnValueChanged()
```

[Разбор связанной реализации](symbols-0388.md#sym-387037)

Комментарий исходника

```
Executes the OnValueChanged delegate.
```

<a id="sym-397010"></a>

## SNiagaraParameterEditor::GetTypeInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 89 · function

```
TSharedPtr<TNumericUnitTypeInterface<NumericType>> SNiagaraParameterEditor::GetTypeInterface(EUnit TypeUnit)
```

AST · строки 89–96

```
91 Если (FUnitConversion::Settings().ShouldDisplayUnits())
93   Возвращает MakeShareable(new TNumericUnitTypeInterface<NumericType>(TypeUnit))
95 Возвращает MakeShareable(new TNumericUnitTypeInterface<NumericType>(EUnit::Unspecified))
```

<a id="sym-397011"></a>

## TSharedRefCollectionBase::FIterator::FIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 17 · function

```
TSharedRefCollectionBase::FIterator::FIterator(const TIndexable * InSource,int32 InIndex)
```

AST · строки 17–21

```
18 Инициализирует — : Source(InSource) , Index(InIndex)
20 Пустое тело функции.
```

<a id="sym-397012"></a>

## TSharedRefCollectionBase::FIterator::operator !=

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 23 · function

```
bool TSharedRefCollectionBase::FIterator::operator !=(const FIterator & Other)
```

AST · строки 23–26

```
25 Возвращает Source != Other.Source || Index != Other.Index
```

<a id="sym-397013"></a>

## TSharedRefCollectionBase::FIterator::operator ++

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 28 · function

```
FIterator & TSharedRefCollectionBase::FIterator::operator ++()
```

Границы Ctags · строки 28–32

```
30 Операция — Index++
31 Возвращает *this
```

<a id="sym-397014"></a>

## TSharedRefCollectionBase::FIterator::operator *

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 34 · function

```
const TSharedRef<TTargetItem> TSharedRefCollectionBase::FIterator::operator *() const
```

AST · строки 34–37

```
36 Возвращает (*Source)[Index]
```

<a id="sym-397015"></a>

## TSharedRefCollectionBase::TSharedRefCollectionBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 44 · function

```
TSharedRefCollectionBase::TSharedRefCollectionBase()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-397016"></a>

## TSharedRefCollectionBase::TSharedRefCollectionBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 48 · function

```
TSharedRefCollectionBase::TSharedRefCollectionBase(const TIndexable * InSource)
```

AST · строки 48–51

```
49 Инициализирует — : Source(InSource)
50 Пустое тело функции.
```

<a id="sym-397017"></a>

## TSharedRefCollectionBase::begin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 53 · function

```
FIterator TSharedRefCollectionBase::begin() const
```

AST · строки 53–56

```
55 Возвращает Source != nullptr ? FIterator(Source, 0) : FIterator(nullptr, INDEX_NONE)
```

<a id="sym-397018"></a>

## TSharedRefCollectionBase::end

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 58 · function

```
FIterator TSharedRefCollectionBase::end() const
```

AST · строки 58–61

```
60 Возвращает Source != nullptr ? FIterator(Source, Source->Num()) : FIterator(nullptr, INDEX_NONE)
```

<a id="sym-397019"></a>

## TSharedRefCollectionBase::Num

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 63 · function

```
int32 TSharedRefCollectionBase::Num() const
```

AST · строки 63–66

```
65 Возвращает Source != nullptr ? Source->Num() : 0
```

<a id="sym-397020"></a>

## TSharedRefCollectionBase::operator []

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 68 · function

```
TSharedRef<TTargetItem> TSharedRefCollectionBase::operator [](int32 Index) const
```

AST · строки 68–73

```
70 Вызывает checkf(Source != nullptr, TEXT("Source is invalid"))
71 Вызывает checkf(Index >= 0 && Index < Source->Num(), TEXT("Index out of range"))
72 Возвращает (*Source)[Index]
```

<a id="sym-397021"></a>

## TSharedRefCollectionBase::IndexOfByPredicate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 76 · function

```
int32 TSharedRefCollectionBase::IndexOfByPredicate(TPredicate Predicate)
```

AST · строки 76–79

```
78 Возвращает Source != nullptr ? Source->IndexOfByPredicate(Predicate) : INDEX_NONE
```

<a id="sym-397022"></a>

## TSharedRefCollectionBase::FindByPredicate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 82 · function

```
TSharedPtr<TTargetItem> TSharedRefCollectionBase::FindByPredicate(TPredicate Predicate)
```

AST · строки 82–86

```
84 Объявляет — int32 FoundIndex = IndexOfByPredicate(Predicate);
85 Возвращает Source != nullptr && FoundIndex != INDEX_NONE ? (*Source)[FoundIndex] : TSharedPtr<TTargetItem>()
```

<a id="sym-397023"></a>

## TSharedRefCollectionBase::FindAllByPredicate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 89 · function

```
void TSharedRefCollectionBase::FindAllByPredicate(TArray<TSharedRef<TTargetItem>> & OutFound,TPredicate Predicate)
```

AST · строки 89–102

```
91 Если (Source == nullptr)
93   Завершает вызов без значения
95 Перебор — for (const TSharedRef<TTargetItem>& Item : (*Source))
97   Если (Predicate(Item))
99     Вызывает OutFound.Add(Item)
```

<a id="sym-397024"></a>

## IAdapter::~IAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 122 · prototype

```
IAdapter::~IAdapter()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397025"></a>

## IAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 123 · prototype

```
bool IAdapter::IsValidAdapter() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397026"></a>

## IAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 124 · prototype

```
bool IAdapter::IsValidWriteAdapter() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397027"></a>

## TAdapterRefListOneSource::IFactory::~IFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 134 · prototype

```
TAdapterRefListOneSource::IFactory::~IFactory()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397028"></a>

## TAdapterRefListOneSource::IFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 135 · prototype

```
void TAdapterRefListOneSource::IFactory::CreateAdapters(TSourceObject * SourceObject,TArray<TSharedRef<TAdapter>> & OutAdapters) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397029"></a>

## TAdapterRefListOneSource::IFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 136 · prototype

```
void TAdapterRefListOneSource::IFactory::CreateAdapters(const TSourceObject * SourceObject,TArray<TSharedRef<TAdapter>> & OutAdapters) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397030"></a>

## TAdapterRefListOneSource::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 139 · function

```
void TAdapterRefListOneSource::Initialize(TSourceObject * SourceObject,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 139–143

```
141 Записывает в SourceWeak значение SourceObject
142 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397031"></a>

## TAdapterRefListOneSource::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 145 · function

```
void TAdapterRefListOneSource::Initialize(const TSourceObject * SourceObject,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 145–149

```
147 Записывает в SourceConstWeak значение SourceObject
148 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397032"></a>

## TAdapterRefListOneSource::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 151 · function

```
TSharedRefCollection<TAdapter> TAdapterRefListOneSource::Get()
```

AST · строки 151–170

```
153 Если (ensureMsgf(SourceWeak.IsSet(), TEXT("Adapter is only valid for const use.")))
155   Если (AdapterList.IsSet() == false)
157     Объявляет — TArray<TSharedRef<TAdapter>> Adapters;
158     Вызывает AdapterFactory->CreateAdapters(SourceWeak.GetValue().Get(), Adapters)
159     Вызывает AdapterList.Emplace(Adapters)
162 Иначе
164   Если (AdapterList.IsSet() == false)
166     Записывает в AdapterList значение TArray<TSharedRef<TAdapter>>()
169 Возвращает TSharedRefCollection<TAdapter>(&AdapterList.GetValue())
```

<a id="sym-397033"></a>

## TAdapterRefListOneSource::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 172 · function

```
TConstSharedRefCollection<TAdapter> TAdapterRefListOneSource::Get() const
```

AST · строки 172–188

```
174 Если (AdapterList.IsSet() == false)
176   Объявляет — TArray<TSharedRef<TAdapter>> Adapters;
177   Если (SourceWeak.IsSet())
179     Вызывает AdapterFactory->CreateAdapters(SourceWeak.GetValue().Get(), Adapters)
181   Иначе
183     Вызывает AdapterFactory->CreateAdapters(SourceConstWeak.Get(), Adapters)
185   Вызывает AdapterList.Emplace(Adapters)
187 Возвращает TConstSharedRefCollection<TAdapter>(&AdapterList.GetValue())
```

<a id="sym-397034"></a>

## TAdapterRefListTwoSources::IFactory::~IFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 205 · prototype

```
TAdapterRefListTwoSources::IFactory::~IFactory()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397035"></a>

## TAdapterRefListTwoSources::IFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 206 · prototype

```
void TAdapterRefListTwoSources::IFactory::CreateAdapters(TSourceObject1 * SourceObject1,TSourceObject2 * SourceObject2,TArray<TSharedRef<TAdapter>> & OutAdapters) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397036"></a>

## TAdapterRefListTwoSources::IFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 207 · prototype

```
void TAdapterRefListTwoSources::IFactory::CreateAdapters(const TSourceObject1 * SourceObject1,const TSourceObject2 * SourceObject2,TArray<TSharedRef<TAdapter>> & OutAdapters) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397037"></a>

## TAdapterRefListTwoSources::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 210 · function

```
void TAdapterRefListTwoSources::Initialize(TSourceObject1 * SourceObject1,TSourceObject2 * SourceObject2,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 210–215

```
212 Записывает в SourceWeak1 значение SourceObject1
213 Записывает в SourceWeak2 значение SourceObject2
214 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397038"></a>

## TAdapterRefListTwoSources::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 217 · function

```
void TAdapterRefListTwoSources::Initialize(const TSourceObject1 * SourceObject1,const TSourceObject2 * SourceObject2,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 217–222

```
219 Записывает в SourceConstWeak1 значение SourceObject1
220 Записывает в SourceConstWeak2 значение SourceObject2
221 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397039"></a>

## TAdapterRefListTwoSources::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 224 · function

```
TSharedRefCollection<TAdapter> TAdapterRefListTwoSources::Get()
```

AST · строки 224–243

```
226 Если (ensureMsgf(SourceWeak1.IsSet() && SourceWeak2.IsSet(), TEXT("Adapter is only valid for const use.")))
228   Если (AdapterList.IsSet() == false)
230     Объявляет — TArray<TSharedRef<TAdapter>> Adapters;
231     Вызывает AdapterFactory->CreateAdapters(SourceWeak1.GetValue().Get(), SourceWeak2.GetValue().Get(), Adapters)
232     Вызывает AdapterList.Emplace(Adapters)
235 Иначе
237   Если (AdapterList.IsSet() == false)
239     Записывает в AdapterList значение TArray<TSharedRef<TAdapter>>()
242 Возвращает TSharedRefCollection<TAdapter>(&AdapterList.GetValue())
```

<a id="sym-397040"></a>

## TAdapterRefListTwoSources::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 245 · function

```
TConstSharedRefCollection<TAdapter> TAdapterRefListTwoSources::Get() const
```

AST · строки 245–261

```
247 Если (AdapterList.IsSet() == false)
249   Объявляет — TArray<TSharedRef<TAdapter>> Adapters;
250   Если (SourceWeak1.IsSet() && SourceWeak2.IsSet())
252     Вызывает AdapterFactory->CreateAdapters(SourceWeak1.GetValue().Get(), SourceWeak2.GetValue().Get(), Adapters)
254   Иначе
256     Вызывает AdapterFactory->CreateAdapters(SourceConstWeak1.Get(), SourceConstWeak2.Get(), Adapters)
258   Вызывает AdapterList.Emplace(Adapters)
260 Возвращает TConstSharedRefCollection<TAdapter>(&AdapterList.GetValue())
```

<a id="sym-397041"></a>

## TAdapterRefListThreeSources::IFactory::~IFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 280 · prototype

```
TAdapterRefListThreeSources::IFactory::~IFactory()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397042"></a>

## TAdapterRefListThreeSources::IFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 281 · prototype

```
void TAdapterRefListThreeSources::IFactory::CreateAdapters(TSourceObject1 * SourceObject1,TSourceObject2 * SourceObject2,TSourceObject3 * SourceObject3,TArray<TSharedRef<TAdapter>> & OutAdapters) const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397043"></a>

## TAdapterRefListThreeSources::IFactory::CreateAdapters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 282 · prototype

```
void TAdapterRefListThreeSources::IFactory::CreateAdapters(const TSourceObject1 * SourceObject1,const TSourceObject2 * SourceObject2,const TSourceObject3 * SourceObject3,TArray<TSharedRef<TAdapter>> & OutAdapters) const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397044"></a>

## TAdapterRefListThreeSources::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 285 · function

```
void TAdapterRefListThreeSources::Initialize(TSourceObject1 * SourceObject1,TSourceObject2 * SourceObject2,TSourceObject3 * SourceObject3,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 285–291

```
287 Записывает в SourceWeak1 значение SourceObject1
288 Записывает в SourceWeak2 значение SourceObject2
289 Записывает в SourceWeak3 значение SourceObject3
290 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397045"></a>

## TAdapterRefListThreeSources::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 293 · function

```
void TAdapterRefListThreeSources::Initialize(const TSourceObject1 * SourceObject1,const TSourceObject2 * SourceObject2,const TSourceObject3 * SourceObject3,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 293–299

```
295 Записывает в SourceConstWeak1 значение SourceObject1
296 Записывает в SourceConstWeak2 значение SourceObject2
297 Записывает в SourceConstWeak3 значение SourceObject3
298 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397046"></a>

## TAdapterRefListThreeSources::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 301 · function

```
TSharedRefCollection<TAdapter> TAdapterRefListThreeSources::Get()
```

AST · строки 301–320

```
303 Если (ensureMsgf(SourceWeak1.IsSet() && SourceWeak2.IsSet() && SourceWeak3.IsSet(), TEXT("Adapter is only valid for const use.")))
305   Если (AdapterList.IsSet() == false)
307     Объявляет — TArray<TSharedRef<TAdapter>> Adapters;
308     Вызывает AdapterFactory->CreateAdapters(SourceWeak1.GetValue().Get(), SourceWeak2.GetValue().Get(), SourceWeak3.GetValue().Get(), Adapters)
309     Вызывает AdapterList.Emplace(Adapters)
312 Иначе
314   Если (AdapterList.IsSet() == false)
316     Записывает в AdapterList значение TArray<TSharedRef<TAdapter>>()
319 Возвращает TSharedRefCollection<TAdapter>(&AdapterList.GetValue())
```

<a id="sym-397047"></a>

## TAdapterRefListThreeSources::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 322 · function

```
TConstSharedRefCollection<TAdapter> TAdapterRefListThreeSources::Get() const
```

AST · строки 322–338

```
324 Если (AdapterList.IsSet() == false)
326   Объявляет — TArray<TSharedRef<TAdapter>> Adapters;
327   Если (SourceWeak1.IsSet() && SourceWeak2.IsSet() && SourceWeak3.IsSet())
329     Вызывает AdapterFactory->CreateAdapters(SourceWeak1.GetValue().Get(), SourceWeak2.GetValue().Get(), SourceWeak3.GetValue().Get(), Adapters)
331   Иначе
333     Вызывает AdapterFactory->CreateAdapters(SourceConstWeak1.Get(), SourceConstWeak2.Get(), SourceConstWeak3.Get(), Adapters)
335   Вызывает AdapterList.Emplace(Adapters)
337 Возвращает TConstSharedRefCollection<TAdapter>(&AdapterList.GetValue())
```

<a id="sym-397048"></a>

## TAdapterPtr::IFactory::~IFactory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 359 · prototype

```
TAdapterPtr::IFactory::~IFactory()
```

Явное объявление · строки 359–359

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397049"></a>

## TAdapterPtr::IFactory::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 360 · prototype

```
TSharedRef<TAdapter> TAdapterPtr::IFactory::CreateAdapter(TSourceObject * InSourceObject) const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397050"></a>

## TAdapterPtr::IFactory::CreateAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 361 · prototype

```
TSharedRef<TAdapter> TAdapterPtr::IFactory::CreateAdapter(const TSourceObject * InSourceObject) const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397051"></a>

## TAdapterPtr::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 364 · function

```
void TAdapterPtr::Initialize(TSourceObject * InSourceObject,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 364–368

```
366 Записывает в SourceWeak значение InSourceObject
367 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397052"></a>

## TAdapterPtr::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 370 · function

```
void TAdapterPtr::Initialize(const TSourceObject * InSourceObject,TSharedRef<const IFactory> InAdapterFactory)
```

AST · строки 370–374

```
372 Записывает в SourceConstWeak значение InSourceObject
373 Записывает в AdapterFactory значение InAdapterFactory
```

<a id="sym-397053"></a>

## TAdapterPtr::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 376 · function

```
TSharedRef<TAdapter> TAdapterPtr::Get()
```

AST · строки 376–384

```
378 Вызывает checkf(SourceWeak.IsSet(), TEXT("Adapter is only valid for const use."))
379 Если (Adapter.IsSet() == false)
381   Вызывает Adapter.Emplace(AdapterFactory->CreateAdapter(SourceWeak.GetValue().Get()))
383 Возвращает Adapter.GetValue()
```

<a id="sym-397054"></a>

## TAdapterPtr::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/AdapterShared.h, строка 386 · function

```
TSharedRef<const TAdapter> TAdapterPtr::Get() const
```

AST · строки 386–400

```
388 Если (Adapter.IsSet() == false)
390   Если (SourceWeak.IsSet())
392     Вызывает Adapter.Emplace(AdapterFactory->CreateAdapter(SourceWeak.GetValue().Get()))
394   Иначе
396     Вызывает Adapter.Emplace(AdapterFactory->CreateAdapter(SourceConstWeak.Get()))
399 Возвращает Adapter.GetValue()
```

<a id="sym-397055"></a>

## UE::Niagara::FEmitterAdapter::FEmitterAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 19 · function

```
UE::Niagara::FEmitterAdapter::FEmitterAdapter()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-397056"></a>

## UE::Niagara::FEmitterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 23 · prototype

```
TSharedRef<FEmitterAdapter> UE::Niagara::FEmitterAdapter::Create(UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387564)

<a id="sym-397057"></a>

## UE::Niagara::FEmitterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 25 · prototype

```
TSharedRef<FEmitterAdapter> UE::Niagara::FEmitterAdapter::Create(const UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387565)

<a id="sym-397058"></a>

## UE::Niagara::FEmitterAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 27 · prototype

```
TSharedRef<const FEmitterAdapter> UE::Niagara::FEmitterAdapter::CreateConst(const UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387566)

<a id="sym-397059"></a>

## UE::Niagara::FEmitterAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 29 · prototype

```
bool UE::Niagara::FEmitterAdapter::IsValidAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387567)

<a id="sym-397060"></a>

## UE::Niagara::FEmitterAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 31 · prototype

```
bool UE::Niagara::FEmitterAdapter::IsValidWriteAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387568)

<a id="sym-397061"></a>

## UE::Niagara::FEmitterAdapter::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 33 · function

```
FName UE::Niagara::FEmitterAdapter::GetName() const
```

AST · строки 33–33

```
33 Возвращает EmitterName
```

<a id="sym-397062"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 35 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387569)

<a id="sym-397063"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 37 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterSpawnScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387570)

<a id="sym-397064"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 39 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387571)

<a id="sym-397065"></a>

## UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 41 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetEmitterUpdateScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387572)

<a id="sym-397066"></a>

## UE::Niagara::FEmitterAdapter::GetParticleSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 43 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleSpawnScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387573)

<a id="sym-397067"></a>

## UE::Niagara::FEmitterAdapter::GetParticleSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 45 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleSpawnScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387574)

<a id="sym-397068"></a>

## UE::Niagara::FEmitterAdapter::GetParticleUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 47 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleUpdateScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387575)

<a id="sym-397069"></a>

## UE::Niagara::FEmitterAdapter::GetParticleUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 49 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetParticleUpdateScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387576)

<a id="sym-397070"></a>

## UE::Niagara::FEmitterAdapter::GetNumScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 51 · prototype

```
int32 UE::Niagara::FEmitterAdapter::GetNumScripts() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387577)

<a id="sym-397071"></a>

## UE::Niagara::FEmitterAdapter::GetScriptAt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 52 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FEmitterAdapter::GetScriptAt(int32 Index)
```

[Разбор связанной реализации](symbols-0388.md#sym-387578)

<a id="sym-397072"></a>

## UE::Niagara::FEmitterAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 54 · prototype

```
FScriptSharedRefCollection UE::Niagara::FEmitterAdapter::GetScripts()
```

[Разбор связанной реализации](symbols-0388.md#sym-387579)

<a id="sym-397073"></a>

## UE::Niagara::FEmitterAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 56 · prototype

```
FScriptConstSharedRefCollection UE::Niagara::FEmitterAdapter::GetScripts() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387580)

<a id="sym-397074"></a>

## UE::Niagara::FEmitterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 59 · prototype

```
void UE::Niagara::FEmitterAdapter::Initialize(UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387581)

<a id="sym-397075"></a>

## UE::Niagara::FEmitterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/EmitterAdapter.h, строка 61 · prototype

```
void UE::Niagara::FEmitterAdapter::Initialize(const UNiagaraSystem * InOwningSystem,const FNiagaraEmitterHandle & InEmitterHandle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387582)

<a id="sym-397076"></a>

## UE::RangeQuery::IRangeQueryIterator::~IRangeQueryIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 16 · prototype

```
UE::RangeQuery::IRangeQueryIterator::~IRangeQueryIterator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397077"></a>

## UE::RangeQuery::IRangeQueryIterator::IsValidIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 18 · prototype

```
bool UE::RangeQuery::IRangeQueryIterator::IsValidIterator() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397078"></a>

## UE::RangeQuery::IRangeQueryIterator::NextItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 19 · prototype

```
void UE::RangeQuery::IRangeQueryIterator::NextItem()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397079"></a>

## UE::RangeQuery::IRangeQueryIterator::GetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 20 · prototype

```
TItem UE::RangeQuery::IRangeQueryIterator::GetItem() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397080"></a>

## UE::RangeQuery::IRangeQueryWrapperIterator::SetSourceIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 27 · prototype

```
void UE::RangeQuery::IRangeQueryWrapperIterator::SetSourceIterator(TSharedRef<IRangeQueryIterator<TSourceItem>> InSourceIterator)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397081"></a>

## UE::RangeQuery::TRangeQuery::FIterator::FIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 37 · function

```
UE::RangeQuery::TRangeQuery::FIterator::FIterator(IRangeQueryIterator<TItem> * InSourceIterator)
```

AST · строки 37–40

```
38 Инициализирует — : SourceIterator(InSourceIterator)
39 Пустое тело функции.
```

<a id="sym-397082"></a>

## UE::RangeQuery::TRangeQuery::FIterator::operator !=

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 42 · function

```
bool UE::RangeQuery::TRangeQuery::FIterator::operator !=(const FIterator & Other) const
```

AST · строки 42–45

```
44 Возвращает IsValidIterator() != Other.IsValidIterator()
```

<a id="sym-397083"></a>

## UE::RangeQuery::TRangeQuery::FIterator::operator ++

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 47 · function

```
FIterator & UE::RangeQuery::TRangeQuery::FIterator::operator ++()
```

Границы Ctags · строки 47–51

```
49 Вызывает SourceIterator->NextItem()
50 Возвращает *this
```

<a id="sym-397084"></a>

## UE::RangeQuery::TRangeQuery::FIterator::operator *

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 53 · function

```
TItem UE::RangeQuery::TRangeQuery::FIterator::operator *() const
```

Возвращает результат SourceIterator->GetItem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SourceIterator->GetItem()
```

<a id="sym-397085"></a>

## UE::RangeQuery::TRangeQuery::FIterator::IsValidIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 59 · function

```
bool UE::RangeQuery::TRangeQuery::FIterator::IsValidIterator() const
```

AST · строки 59–62

```
61 Возвращает SourceIterator != nullptr && SourceIterator->IsValidIterator()
```

<a id="sym-397086"></a>

## UE::RangeQuery::TRangeQuery::TRangeQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 68 · function

```
UE::RangeQuery::TRangeQuery::TRangeQuery()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-397087"></a>

## UE::RangeQuery::TRangeQuery::TRangeQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 72 · function

```
UE::RangeQuery::TRangeQuery::TRangeQuery(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator)
```

AST · строки 72–75

```
73 Инициализирует — : SourceIterator(InSourceIterator)
74 Пустое тело функции.
```

<a id="sym-397088"></a>

## UE::RangeQuery::TRangeQuery::GetSourceIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 77 · function

```
const TSharedPtr<IRangeQueryIterator<TItem>> & UE::RangeQuery::TRangeQuery::GetSourceIterator() const
```

Границы Ctags · строки 77–77

```
77 Возвращает SourceIterator
```

<a id="sym-397089"></a>

## UE::RangeQuery::TRangeQuery::SetSourceIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 78 · function

```
void UE::RangeQuery::TRangeQuery::SetSourceIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator)
```

Выполняет присваивание SourceIterator из InSourceIterator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в SourceIterator значение InSourceIterator
```

<a id="sym-397090"></a>

## UE::RangeQuery::TRangeQuery::begin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 83 · function

```
FIterator UE::RangeQuery::TRangeQuery::begin() const
```

AST · строки 83–86

```
85 Возвращает FIterator(SourceIterator.Get())
```

<a id="sym-397091"></a>

## UE::RangeQuery::TRangeQuery::end

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 88 · function

```
FIterator UE::RangeQuery::TRangeQuery::end() const
```

Возвращает результат FIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FIterator(nullptr)
```

<a id="sym-397092"></a>

## UE::RangeQuery::TRangeQuery::Add

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 93 · function

```
TRangeQuery<TItem> & UE::RangeQuery::TRangeQuery::Add(TSharedRef<IRangeQueryWrapperIterator<TItem,TItem>> InWrapper)
```

Границы Ctags · строки 93–99

```
95 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
96 Вызывает InWrapper->SetSourceIterator(SourceIterator.ToSharedRef())
97 Записывает в SourceIterator значение InWrapper
98 Возвращает *this
```

<a id="sym-397093"></a>

## UE::RangeQuery::TRangeQuery::Add

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 102 · function

```
TRangeQuery<TTargetItem> UE::RangeQuery::TRangeQuery::Add(TSharedRef<IRangeQueryWrapperIterator<TItem,TTargetItem>> InWrapper)
```

AST · строки 102–107

```
104 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
105 Вызывает InWrapper->SetSourceIterator(SourceIterator.ToSharedRef())
106 Возвращает TRangeQuery<TTargetItem>(InWrapper)
```

<a id="sym-397094"></a>

## UE::RangeQuery::TRangeQuery::operator +

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 109 · function

```
TRangeQuery<TItem> & UE::RangeQuery::TRangeQuery::operator +(TSharedRef<IRangeQueryWrapperIterator<TItem,TItem>> InWrapper)
```

Границы Ctags · строки 109–115

```
111 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
112 Вызывает InWrapper->SetSourceIterator(SourceIterator.ToSharedRef())
113 Записывает в SourceIterator значение InWrapper
114 Возвращает *this
```

<a id="sym-397095"></a>

## UE::RangeQuery::TRangeQuery::operator +

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 118 · function

```
TRangeQuery<TTargetItem> UE::RangeQuery::TRangeQuery::operator +(TSharedRef<IRangeQueryWrapperIterator<TItem,TTargetItem>> InWrapper)
```

AST · строки 118–123

```
120 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
121 Вызывает InWrapper->SetSourceIterator(SourceIterator.ToSharedRef())
122 Возвращает TRangeQuery<TTargetItem>(InWrapper)
```

<a id="sym-397096"></a>

## UE::RangeQuery::TRangeQuery::First

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 125 · function

```
TItem UE::RangeQuery::TRangeQuery::First() const
```

AST · строки 125–133

```
127 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
128 Перебор — for (const TItem& Item : *this)
130   Возвращает Item
132 Возвращает nullptr
```

<a id="sym-397097"></a>

## UE::RangeQuery::TRangeQuery::FirstOrDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 136 · function

```
TDefault UE::RangeQuery::TRangeQuery::FirstOrDefault(TDefault InDefault) const
```

AST · строки 136–144

```
138 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
139 Перебор — for (const TItem& Item : *this)
141   Возвращает Item
143 Возвращает InDefault
```

<a id="sym-397098"></a>

## UE::RangeQuery::TRangeQuery::AppendToArray

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 147 · function

```
void UE::RangeQuery::TRangeQuery::AppendToArray(TArray<TArrayItem> & OutArray)
```

AST · строки 147–154

```
149 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
150 Перебор — for (const TItem& Item : *this)
152   Вызывает OutArray.Add(Item)
```

<a id="sym-397099"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::CreateAsRef

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 164 · function

```
TSharedRef<TRangeQueryIndexableIterator<TItem,TIndexable>> UE::RangeQuery::TRangeQueryIndexableIterator::CreateAsRef(const TIndexable * InIndexableRange)
```

AST · строки 164–169

```
166 Объявляет — TSharedRef<TRangeQueryIndexableIterator<TItem, TIndexable>> Iterator = MakeShared<TRangeQueryIndexableIterator<TItem, TIndexable>>();
167 Вызывает Iterator->SetSource(InIndexableRange, false)
168 Возвращает Iterator
```

<a id="sym-397100"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::CreateAsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 171 · function

```
TSharedRef<TRangeQueryIndexableIterator<TItem,TIndexable>> UE::RangeQuery::TRangeQueryIndexableIterator::CreateAsCopy(const TIndexable & InIndexableRange)
```

AST · строки 171–179

```
173 Объявляет — TIndexable* IndexableRangeCopy = new TIndexable();
174 Записывает в *IndexableRangeCopy значение InIndexableRange
176 Объявляет — TSharedRef<TRangeQueryIndexableIterator<TItem, TIndexable>> Iterator = MakeShared<TRangeQueryIndexableIterator<TItem, TIndexable>>();
177 Вызывает Iterator->SetSource(IndexableRangeCopy, true)
178 Возвращает Iterator
```

<a id="sym-397101"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::TRangeQueryIndexableIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 181 · function

```
UE::RangeQuery::TRangeQueryIndexableIterator::TRangeQueryIndexableIterator()
```

AST · строки 181–183

```
182 Пустое тело функции.
```

<a id="sym-397102"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::~TRangeQueryIndexableIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 185 · function

```
UE::RangeQuery::TRangeQueryIndexableIterator::~TRangeQueryIndexableIterator()
```

AST · строки 185–191

```
187 Если (bOwnsRange)
189   Операция — delete IndexableRange
```

<a id="sym-397103"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::IsValidIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 193 · function

```
bool UE::RangeQuery::TRangeQueryIndexableIterator::IsValidIterator() const
```

AST · строки 193–196

```
195 Возвращает Index >= 0 && IndexableRange != nullptr && Index < IndexableRange->Num()
```

<a id="sym-397104"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::NextItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 198 · function

```
void UE::RangeQuery::TRangeQueryIndexableIterator::NextItem()
```

AST · строки 198–201

```
200 Операция — Index++
```

<a id="sym-397105"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::GetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 203 · function

```
TItem UE::RangeQuery::TRangeQueryIndexableIterator::GetItem() const
```

AST · строки 203–206

```
205 Возвращает (*IndexableRange)[Index]
```

<a id="sym-397106"></a>

## UE::RangeQuery::TRangeQueryIndexableIterator::SetSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 209 · function

```
void UE::RangeQuery::TRangeQueryIndexableIterator::SetSource(const TIndexable * InIndexableRange,bool bInOwnsRange)
```

AST · строки 209–214

```
211 Записывает в IndexableRange значение InIndexableRange
212 Записывает в Index значение 0
213 Записывает в bOwnsRange значение bInOwnsRange
```

<a id="sym-397107"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 226 · prototype

```
UE::RangeQuery::TRangeQueryPredicateIterator::DECLARE_DELEGATE_RetVal_OneParam(bool,FPredicate,const TItem &)
```

Явное объявление · строки 226–226

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPredicate,const TItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-397108"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::TRangeQueryPredicateIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 229 · function

```
UE::RangeQuery::TRangeQueryPredicateIterator::TRangeQueryPredicateIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator,FPredicate InPredicate)
```

AST · строки 229–233

```
230 Инициализирует — : SourceIterator(InSourceIterator) , Predicate(InPredicate)
232 Пустое тело функции.
```

<a id="sym-397109"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::TRangeQueryPredicateIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 235 · function

```
UE::RangeQuery::TRangeQueryPredicateIterator::TRangeQueryPredicateIterator(FPredicate InPredicate)
```

AST · строки 235–238

```
236 Инициализирует — : Predicate(InPredicate)
237 Пустое тело функции.
```

<a id="sym-397110"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::SetSourceIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 240 · function

```
void UE::RangeQuery::TRangeQueryPredicateIterator::SetSourceIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator)
```

Выполняет присваивание SourceIterator из InSourceIterator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в SourceIterator значение InSourceIterator
```

<a id="sym-397111"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::IsValidIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 245 · function

```
bool UE::RangeQuery::TRangeQueryPredicateIterator::IsValidIterator() const
```

AST · строки 245–257

```
247 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
248 Если (bMovedToInitialValidItem == false)
250   Если (SourceIterator->IsValidIterator() && Predicate.Execute(SourceIterator->GetItem()) == false)
252     Вызывает MoveToNextValidItem()
254   Записывает в bMovedToInitialValidItem значение true
256 Возвращает SourceIterator->IsValidIterator()
```

<a id="sym-397112"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::NextItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 259 · function

```
void UE::RangeQuery::TRangeQueryPredicateIterator::NextItem()
```

AST · строки 259–263

```
261 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
262 Вызывает MoveToNextValidItem()
```

<a id="sym-397113"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::GetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 265 · function

```
TItem UE::RangeQuery::TRangeQueryPredicateIterator::GetItem() const
```

AST · строки 265–269

```
267 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
268 Возвращает SourceIterator->GetItem()
```

<a id="sym-397114"></a>

## UE::RangeQuery::TRangeQueryPredicateIterator::MoveToNextValidItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 272 · function

```
void UE::RangeQuery::TRangeQueryPredicateIterator::MoveToNextValidItem() const
```

AST · строки 272–279

```
274 Вызывает SourceIterator->NextItem()
275 Цикл с условием — while (SourceIterator->IsValidIterator() && Predicate.Execute(SourceIterator->GetItem()) == false)
277   Вызывает SourceIterator->NextItem()
```

<a id="sym-397115"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 291 · prototype

```
UE::RangeQuery::TRangeQuerySelectIterator::DECLARE_DELEGATE_RetVal_OneParam(TSelectedItem,FSelecter,const TItem &)
```

Явное объявление · строки 291–291

```
Объявляет одноадресный делегат. Аргументы объявления — (TSelectedItem,FSelecter,const TItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-397116"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::TRangeQuerySelectIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 294 · function

```
UE::RangeQuery::TRangeQuerySelectIterator::TRangeQuerySelectIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator,FSelecter InSelecter)
```

AST · строки 294–298

```
295 Инициализирует — : SourceIterator(InSourceIterator) , Selecter(InSelecter)
297 Пустое тело функции.
```

<a id="sym-397117"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::TRangeQuerySelectIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 300 · function

```
UE::RangeQuery::TRangeQuerySelectIterator::TRangeQuerySelectIterator(FSelecter InSelecter)
```

AST · строки 300–303

```
301 Инициализирует — : Selecter(InSelecter)
302 Пустое тело функции.
```

<a id="sym-397118"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::SetSourceIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 305 · function

```
void UE::RangeQuery::TRangeQuerySelectIterator::SetSourceIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator)
```

Выполняет присваивание SourceIterator из InSourceIterator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в SourceIterator значение InSourceIterator
```

<a id="sym-397119"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::IsValidIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 310 · function

```
bool UE::RangeQuery::TRangeQuerySelectIterator::IsValidIterator() const
```

AST · строки 310–314

```
312 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
313 Возвращает SourceIterator->IsValidIterator()
```

<a id="sym-397120"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::NextItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 316 · function

```
void UE::RangeQuery::TRangeQuerySelectIterator::NextItem()
```

AST · строки 316–320

```
318 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
319 Вызывает SourceIterator->NextItem()
```

<a id="sym-397121"></a>

## UE::RangeQuery::TRangeQuerySelectIterator::GetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 322 · function

```
TSelectedItem UE::RangeQuery::TRangeQuerySelectIterator::GetItem() const
```

AST · строки 322–326

```
324 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
325 Возвращает Selecter.Execute(SourceIterator->GetItem())
```

<a id="sym-397122"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 337 · prototype

```
UE::RangeQuery::TRangeQuerySelectRangeIterator::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<IRangeQueryIterator<TSelectedItem>>,FRangeSelecter,TItem)
```

Явное объявление · строки 337–337

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IRangeQueryIterator<TSelectedItem>>,FRangeSelecter,TItem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-397123"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::TRangeQuerySelectRangeIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 340 · function

```
UE::RangeQuery::TRangeQuerySelectRangeIterator::TRangeQuerySelectRangeIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator,FRangeSelecter InRangeSelecter)
```

AST · строки 340–344

```
341 Инициализирует — : SourceIterator(InSourceIterator) , RangeSelecter(InRangeSelecter)
343 Пустое тело функции.
```

<a id="sym-397124"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::TRangeQuerySelectRangeIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 346 · function

```
UE::RangeQuery::TRangeQuerySelectRangeIterator::TRangeQuerySelectRangeIterator(FRangeSelecter InRangeSelecter)
```

AST · строки 346–350

```
347 Инициализирует — : RangeSelecter(InRangeSelecter)
348 Пустое тело функции.
```

<a id="sym-397125"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::SetSourceIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 352 · function

```
void UE::RangeQuery::TRangeQuerySelectRangeIterator::SetSourceIterator(TSharedRef<IRangeQueryIterator<TItem>> InSourceIterator)
```

Выполняет присваивание SourceIterator из InSourceIterator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в SourceIterator значение InSourceIterator
```

<a id="sym-397126"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::IsValidIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 357 · function

```
bool UE::RangeQuery::TRangeQuerySelectRangeIterator::IsValidIterator() const
```

AST · строки 357–373

```
359 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
360 Если (bMovedToInitialValidRangeIterator == false)
362   Если (SourceIterator->IsValidIterator())
364     Вызывает SelectedRangeIterator.Emplace(RangeSelecter.Execute(SourceIterator->GetItem()))
365     Если (SelectedRangeIterator.GetValue()->IsValidIterator() == false)
367       Вызывает MoveToNextValidRangeIterator()
370   Записывает в bMovedToInitialValidRangeIterator значение true
372 Возвращает SelectedRangeIterator.IsSet() && SelectedRangeIterator.GetValue()->IsValidIterator()
```

<a id="sym-397127"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::NextItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 375 · function

```
void UE::RangeQuery::TRangeQuerySelectRangeIterator::NextItem()
```

AST · строки 375–384

```
377 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
378 Вызывает checkf(SelectedRangeIterator.IsSet(), TEXT("Iterator is not valid."))
379 Вызывает SelectedRangeIterator.GetValue()->NextItem()
380 Если (SelectedRangeIterator.GetValue()->IsValidIterator() == false && SourceIterator->IsValidIterator())
382   Вызывает MoveToNextValidRangeIterator()
```

<a id="sym-397128"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::GetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 386 · function

```
TSelectedItem UE::RangeQuery::TRangeQuerySelectRangeIterator::GetItem() const
```

AST · строки 386–391

```
388 Вызывает checkf(SourceIterator.IsValid(), TEXT("Source iterator is not set."))
389 Вызывает checkf(SelectedRangeIterator.IsSet(), TEXT("Iterator is not valid."))
390 Возвращает SelectedRangeIterator.GetValue()->GetItem()
```

<a id="sym-397129"></a>

## UE::RangeQuery::TRangeQuerySelectRangeIterator::MoveToNextValidRangeIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 394 · function

```
void UE::RangeQuery::TRangeQuerySelectRangeIterator::MoveToNextValidRangeIterator() const
```

AST · строки 394–409

```
396 Вызывает SourceIterator->NextItem()
397 Если (SourceIterator->IsValidIterator())
399   Вызывает SelectedRangeIterator.Emplace(RangeSelecter.Execute(SourceIterator->GetItem()))
400   Цикл с условием — while (SelectedRangeIterator.GetValue()->IsValidIterator() == false && SourceIterator->IsValidIterator())
402     Вызывает SourceIterator->NextItem()
403     Если (SourceIterator->IsValidIterator())
405       Вызывает SelectedRangeIterator.Emplace(RangeSelecter.Execute(SourceIterator->GetItem()))
```

<a id="sym-397130"></a>

## UE::RangeQuery::Where

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 419 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TItem>> UE::RangeQuery::Where(typename TRangeQueryPredicateIterator<TItem>::FPredicate Predicate)
```

AST · строки 419–422

```
421 Возвращает MakeShared<TRangeQueryPredicateIterator<TItem>>(Predicate)
```

<a id="sym-397131"></a>

## UE::RangeQuery::Where

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 425 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TItem>> UE::RangeQuery::Where(TPredicate Predicate)
```

AST · строки 425–429

```
427 Возвращает MakeShared<TRangeQueryPredicateIterator<TItem>>( TRangeQueryPredicateIterator<TItem>::FPredicate::CreateLambda([Predicate](const TItem& Item) { return Predicate(Item); }))
```

<a id="sym-397132"></a>

## UE::RangeQuery::Where::__anon3d369dea0102

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 428 · function

```
UE::RangeQuery::Where::__anon3d369dea0102(const TItem& Item)
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — [Predicate]
428 Возвращает Predicate(Item)
```

<a id="sym-397133"></a>

## UE::RangeQuery::WhereValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 432 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TItem>> UE::RangeQuery::WhereValid()
```

AST · строки 432–436

```
434 Возвращает MakeShared<TRangeQueryPredicateIterator<TItem>>( TRangeQueryPredicateIterator<TItem>::FPredicate::CreateLambda([](const TItem& Item) { return Item.IsValid(); }))
```

<a id="sym-397134"></a>

## UE::RangeQuery::WhereValid::__anon3d369dea0202

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 435 · function

```
UE::RangeQuery::WhereValid::__anon3d369dea0202(const TItem& Item)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — []
435 Возвращает Item.IsValid()
```

<a id="sym-397135"></a>

## UE::RangeQuery::Select

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 439 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TSelectedItem>> UE::RangeQuery::Select(typename TRangeQuerySelectIterator<TItem,TSelectedItem>::FSelecter Selecter)
```

AST · строки 439–442

```
441 Возвращает MakeShared<TRangeQuerySelectIterator<TItem, TSelectedItem>>(Selecter)
```

<a id="sym-397136"></a>

## UE::RangeQuery::Select

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 445 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TSelectedItem>> UE::RangeQuery::Select(TSelecter Selecter)
```

AST · строки 445–449

```
447 Возвращает MakeShared<TRangeQuerySelectIterator<TItem, TSelectedItem>>( TRangeQuerySelectIterator<TItem, TSelectedItem>::FSelecter::CreateLambda([Selecter](const TItem& Item) { return Selecter(Item); }))
```

<a id="sym-397137"></a>

## UE::RangeQuery::Select::__anon3d369dea0302

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 448 · function

```
UE::RangeQuery::Select::__anon3d369dea0302(const TItem& Item)
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [Selecter]
448 Возвращает Selecter(Item)
```

<a id="sym-397138"></a>

## UE::RangeQuery::SelectRange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 452 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TSelectedItem>> UE::RangeQuery::SelectRange(typename TRangeQuerySelectRangeIterator<TItem,TSelectedItem>::FRangeSelecter RangeSelecter)
```

AST · строки 452–455

```
454 Возвращает MakeShared<TRangeQuerySelectRangeIterator<TItem, TSelectedItem>>(RangeSelecter)
```

<a id="sym-397139"></a>

## UE::RangeQuery::SelectRange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 458 · function

```
TSharedRef<IRangeQueryWrapperIterator<TItem,TSelectedItem>> UE::RangeQuery::SelectRange(TRangeSelecter RangeSelecter)
```

AST · строки 458–462

```
460 Возвращает MakeShared<TRangeQuerySelectRangeIterator<TItem, TSelectedItem>>( TRangeQuerySelectRangeIterator<TItem, TSelectedItem>::FRangeSelecter::CreateLambda([RangeSelecter](const TItem& Item) { return RangeSelecter(Item); }))
```

<a id="sym-397140"></a>

## UE::RangeQuery::SelectRange::__anon3d369dea0402

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 461 · function

```
UE::RangeQuery::SelectRange::__anon3d369dea0402(const TItem& Item)
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [RangeSelecter]
461 Возвращает RangeSelecter(Item)
```

<a id="sym-397141"></a>

## UE::RangeQuery::MakeIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 465 · function

```
TSharedRef<IRangeQueryIterator<TItem>> UE::RangeQuery::MakeIterator(const TIterable * Iterable)
```

AST · строки 465–468

```
467 Возвращает TRangeQueryIndexableIterator<TItem, TIterable>::CreateAsRef(Iterable)
```

<a id="sym-397142"></a>

## UE::RangeQuery::MakeIterator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 471 · function

```
TSharedRef<IRangeQueryIterator<TItem>> UE::RangeQuery::MakeIterator(const TIterable & Iterable)
```

AST · строки 471–474

```
473 Возвращает TRangeQueryIndexableIterator<TItem, TIterable>::CreateAsCopy(Iterable)
```

<a id="sym-397143"></a>

## UE::RangeQuery::MakeQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 477 · function

```
TRangeQuery<TItem> UE::RangeQuery::MakeQuery(const TIterable * Iterable)
```

AST · строки 477–480

```
479 Возвращает TRangeQuery<TItem>(MakeIterator<TItem, TIterable>(Iterable))
```

<a id="sym-397144"></a>

## UE::RangeQuery::MakeQuery

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/RangeQuery.h, строка 483 · function

```
TRangeQuery<TItem> UE::RangeQuery::MakeQuery(const TIterable & Iterable)
```

AST · строки 483–486

```
485 Возвращает TRangeQuery<TItem>(MakeIterator<TItem, TIterable>(Iterable))
```

<a id="sym-397145"></a>

## UE::Niagara::FStackFunctionAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 25 · prototype

```
TSharedRef<FStackFunctionAdapter> UE::Niagara::FStackFunctionAdapter::Create(UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,UNiagaraScript * InOwningScript,UNiagaraNodeFunctionCall * InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0388.md#sym-387588)

<a id="sym-397146"></a>

## UE::Niagara::FStackFunctionAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 27 · prototype

```
TSharedRef<FStackFunctionAdapter> UE::Niagara::FStackFunctionAdapter::Create(const UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,const UNiagaraScript * InOwningScript,const UNiagaraNodeFunctionCall * InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0388.md#sym-387589)

<a id="sym-397147"></a>

## UE::Niagara::FStackFunctionAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 29 · prototype

```
TSharedRef<const FStackFunctionAdapter> UE::Niagara::FStackFunctionAdapter::CreateConst(const UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,const UNiagaraScript * InOwningScript,const UNiagaraNodeFunctionCall * InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0388.md#sym-387590)

<a id="sym-397148"></a>

## UE::Niagara::FStackFunctionAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 31 · prototype

```
bool UE::Niagara::FStackFunctionAdapter::IsValidAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387591)

<a id="sym-397149"></a>

## UE::Niagara::FStackFunctionAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 33 · prototype

```
bool UE::Niagara::FStackFunctionAdapter::IsValidWriteAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387592)

<a id="sym-397150"></a>

## UE::Niagara::FStackFunctionAdapter::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 35 · function

```
EFunctionType UE::Niagara::FStackFunctionAdapter::GetType() const
```

AST · строки 35–35

```
35 Возвращает Type
```

<a id="sym-397151"></a>

## UE::Niagara::FStackFunctionAdapter::GetFunctionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 37 · prototype

```
FString UE::Niagara::FStackFunctionAdapter::GetFunctionName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387593)

<a id="sym-397152"></a>

## UE::Niagara::FStackFunctionAdapter::GetModuleScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 39 · prototype

```
UNiagaraScript * UE::Niagara::FStackFunctionAdapter::GetModuleScript() const
```

Реализация для этой записи пока не установлена.

<a id="sym-397153"></a>

## UE::Niagara::FStackFunctionAdapter::GetSetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 41 · prototype

```
void UE::Niagara::FStackFunctionAdapter::GetSetParameters(TArray<FNiagaraVariableBase> & OutParameters) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387594)

<a id="sym-397154"></a>

## UE::Niagara::FStackFunctionAdapter::SetsParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 43 · prototype

```
bool UE::Niagara::FStackFunctionAdapter::SetsParameter(const FNiagaraVariableBase & InParameter) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387595)

<a id="sym-397155"></a>

## UE::Niagara::FStackFunctionAdapter::GetInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 45 · prototype

```
TSharedRefCollection<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::GetInputs()
```

[Разбор связанной реализации](symbols-0388.md#sym-387596)

<a id="sym-397156"></a>

## UE::Niagara::FStackFunctionAdapter::GetInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 47 · prototype

```
TConstSharedRefCollection<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::GetInputs() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387597)

<a id="sym-397157"></a>

## UE::Niagara::FStackFunctionAdapter::FindInputByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 49 · prototype

```
TSharedPtr<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::FindInputByName(FName InputName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387598)

<a id="sym-397158"></a>

## UE::Niagara::FStackFunctionAdapter::FindInputByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 51 · prototype

```
TSharedPtr<const FStackFunctionInputAdapter> UE::Niagara::FStackFunctionAdapter::FindInputByName(FName InputName) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387600)

<a id="sym-397159"></a>

## UE::Niagara::FStackFunctionAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 54 · prototype

```
void UE::Niagara::FStackFunctionAdapter::Initialize(UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,UNiagaraScript * InOwningScript,UNiagaraNodeFunctionCall * InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0388.md#sym-387602)

<a id="sym-397160"></a>

## UE::Niagara::FStackFunctionAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionAdapter.h, строка 56 · prototype

```
void UE::Niagara::FStackFunctionAdapter::Initialize(const UNiagaraSystem * InOwningSystem,FGuid InOwningEmitterHandleId,const UNiagaraScript * InOwningScript,const UNiagaraNodeFunctionCall * InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0388.md#sym-387603)

<a id="sym-397161"></a>

## UE::Niagara::FStackFunctionInputAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 28 · prototype

```
TSharedRef<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionInputAdapter::Create(UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387604)

<a id="sym-397162"></a>

## UE::Niagara::FStackFunctionInputAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 30 · prototype

```
TSharedRef<FStackFunctionInputAdapter> UE::Niagara::FStackFunctionInputAdapter::Create(const UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387605)

<a id="sym-397163"></a>

## UE::Niagara::FStackFunctionInputAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 32 · prototype

```
TSharedRef<const FStackFunctionInputAdapter> UE::Niagara::FStackFunctionInputAdapter::CreateConst(const UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387606)

<a id="sym-397164"></a>

## UE::Niagara::FStackFunctionInputAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 34 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::IsValidAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387607)

<a id="sym-397165"></a>

## UE::Niagara::FStackFunctionInputAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 36 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::IsValidWriteAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387608)

<a id="sym-397166"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 38 · prototype

```
FName UE::Niagara::FStackFunctionInputAdapter::GetName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387609)

<a id="sym-397167"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 40 · prototype

```
const FNiagaraTypeDefinition & UE::Niagara::FStackFunctionInputAdapter::GetType() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387610)

<a id="sym-397168"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetValueMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 42 · function

```
EValueMode UE::Niagara::FStackFunctionInputAdapter::GetValueMode() const
```

AST · строки 42–42

```
42 Возвращает ValueMode
```

<a id="sym-397169"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 44 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(bool & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387611)

<a id="sym-397170"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 46 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387612)

<a id="sym-397171"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 48 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387613)

<a id="sym-397172"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 50 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(FVector2f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387614)

<a id="sym-397173"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 52 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(FVector3f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387615)

<a id="sym-397174"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 54 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(FVector4f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387616)

<a id="sym-397175"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 56 · prototype

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValueData(TNotNull<UStruct * > ValueType,const uint8 * & OutData) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387617)

<a id="sym-397176"></a>

## UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 59 · function

```
bool UE::Niagara::FStackFunctionInputAdapter::TryGetLocalValue(TValue & OutValue) const
```

AST · строки 59–68

```
61 Объявляет — const uint8* ValueData;
62 Если (TryGetLocalValueData(TValue::StaticStruct(), ValueData))
64   Вызывает TValue::StaticStruct()->CopyScriptStruct(&OutValue, ValueData)
65   Возвращает true
67 Возвращает false
```

<a id="sym-397177"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 70 · prototype

```
FNiagaraVariableBase UE::Niagara::FStackFunctionInputAdapter::GetLinkedValue() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387618)

<a id="sym-397178"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetDataValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 72 · prototype

```
UNiagaraDataInterface * UE::Niagara::FStackFunctionInputAdapter::GetDataValue() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387619)

<a id="sym-397179"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetObjectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 74 · prototype

```
UObject * UE::Niagara::FStackFunctionInputAdapter::GetObjectValue() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387620)

<a id="sym-397180"></a>

## UE::Niagara::FStackFunctionInputAdapter::GetDynamicValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 76 · prototype

```
TSharedPtr<FStackFunctionAdapter> UE::Niagara::FStackFunctionInputAdapter::GetDynamicValue() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387621)

<a id="sym-397181"></a>

## UE::Niagara::FStackFunctionInputAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 79 · prototype

```
void UE::Niagara::FStackFunctionInputAdapter::Initialize(UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387622)

<a id="sym-397182"></a>

## UE::Niagara::FStackFunctionInputAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackFunctionInputAdapter.h, строка 81 · prototype

```
void UE::Niagara::FStackFunctionInputAdapter::Initialize(const UNiagaraNodeFunctionCall * InFunctionCallNode,const FNiagaraVariableBase & InInputParameter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387623)

<a id="sym-397183"></a>

## UE::Niagara::FStackScriptAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 19 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FStackScriptAdapter::Create(UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0388.md#sym-387628)

<a id="sym-397184"></a>

## UE::Niagara::FStackScriptAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 21 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FStackScriptAdapter::Create(const UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,const UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0388.md#sym-387629)

<a id="sym-397185"></a>

## UE::Niagara::FStackScriptAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 23 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FStackScriptAdapter::CreateConst(const UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,const UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0388.md#sym-387630)

<a id="sym-397186"></a>

## UE::Niagara::FStackScriptAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 25 · prototype

```
bool UE::Niagara::FStackScriptAdapter::IsValidAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387631)

<a id="sym-397187"></a>

## UE::Niagara::FStackScriptAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 27 · prototype

```
bool UE::Niagara::FStackScriptAdapter::IsValidWriteAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387632)

<a id="sym-397188"></a>

## UE::Niagara::FStackScriptAdapter::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 29 · prototype

```
ENiagaraScriptUsage UE::Niagara::FStackScriptAdapter::GetUsage() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387633)

<a id="sym-397189"></a>

## UE::Niagara::FStackScriptAdapter::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 31 · prototype

```
FGuid UE::Niagara::FStackScriptAdapter::GetUsageId() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387634)

<a id="sym-397190"></a>

## UE::Niagara::FStackScriptAdapter::GetModules

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 33 · prototype

```
TSharedRefCollection<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::GetModules()
```

[Разбор связанной реализации](symbols-0388.md#sym-387635)

<a id="sym-397191"></a>

## UE::Niagara::FStackScriptAdapter::GetModules

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 35 · prototype

```
TConstSharedRefCollection<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::GetModules() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387636)

<a id="sym-397192"></a>

## UE::Niagara::FStackScriptAdapter::FindModuleByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 37 · prototype

```
TSharedPtr<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindModuleByName(const FName & InName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387637)

<a id="sym-397193"></a>

## UE::Niagara::FStackScriptAdapter::FindModuleByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 39 · prototype

```
TSharedPtr<const FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindModuleByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387639)

<a id="sym-397194"></a>

## UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 41 · prototype

```
void UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter(const FNiagaraVariableBase & InParameter,TArray<TSharedRef<FStackFunctionAdapter>> & OutSetParametersModules)
```

[Разбор связанной реализации](symbols-0388.md#sym-387641)

<a id="sym-397195"></a>

## UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 43 · prototype

```
void UE::Niagara::FStackScriptAdapter::FindSetParametersModulesBySetParameter(const FNiagaraVariableBase & InParameter,TArray<TSharedRef<const FStackFunctionAdapter>> & OutSetParametersModules) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387643)

<a id="sym-397196"></a>

## UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 45 · prototype

```
TSharedPtr<FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter(const FNiagaraVariableBase & InParameter)
```

[Разбор связанной реализации](symbols-0388.md#sym-387645)

<a id="sym-397197"></a>

## UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 47 · prototype

```
TSharedPtr<const FStackFunctionAdapter> UE::Niagara::FStackScriptAdapter::FindFirstSetParametersModuleBySetParameter(const FNiagaraVariableBase & InParameter) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387647)

<a id="sym-397198"></a>

## UE::Niagara::FStackScriptAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 50 · prototype

```
void UE::Niagara::FStackScriptAdapter::Initialize(UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0388.md#sym-387649)

<a id="sym-397199"></a>

## UE::Niagara::FStackScriptAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapter.h, строка 52 · prototype

```
void UE::Niagara::FStackScriptAdapter::Initialize(const UNiagaraSystem * InOwningSystem,const FGuid & InOwningEmitterHandleId,const UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0388.md#sym-387650)

<a id="sym-397200"></a>

## UE::Niagara::IStackScriptAdapterOwner::~IStackScriptAdapterOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapterCollection.h, строка 14 · prototype

```
UE::Niagara::IStackScriptAdapterOwner::~IStackScriptAdapterOwner()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397201"></a>

## UE::Niagara::IStackScriptAdapterOwner::GetNumScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapterCollection.h, строка 16 · prototype

```
int32 UE::Niagara::IStackScriptAdapterOwner::GetNumScripts() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397202"></a>

## UE::Niagara::IStackScriptAdapterOwner::GetScriptAt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapterCollection.h, строка 17 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::IStackScriptAdapterOwner::GetScriptAt(int32 Index)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397203"></a>

## UE::Niagara::FStackScriptAdapterCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapterCollection.h, строка 23 · prototype

```
void UE::Niagara::FStackScriptAdapterCollection::Initialize(TSharedRef<IStackScriptAdapterOwner> InScriptOwner)
```

[Разбор связанной реализации](symbols-0388.md#sym-387651)

<a id="sym-397204"></a>

## UE::Niagara::FStackScriptAdapterCollection::Num

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapterCollection.h, строка 25 · prototype

```
int32 UE::Niagara::FStackScriptAdapterCollection::Num() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387652)

<a id="sym-397205"></a>

## UE::Niagara::FStackScriptAdapterCollection::operator []

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/StackScriptAdapterCollection.h, строка 27 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FStackScriptAdapterCollection::operator [](int32 Index) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387653)

<a id="sym-397206"></a>

## UE::Niagara::FUserParameterAdapter::FUserParameterAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 24 · function

```
UE::Niagara::FUserParameterAdapter::FUserParameterAdapter()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-397207"></a>

## UE::Niagara::FUserParameterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 28 · prototype

```
TSharedRef<FUserParameterAdapter> UE::Niagara::FUserParameterAdapter::Create(UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

[Разбор связанной реализации](symbols-0388.md#sym-387654)

<a id="sym-397208"></a>

## UE::Niagara::FUserParameterAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 30 · prototype

```
TSharedRef<FUserParameterAdapter> UE::Niagara::FUserParameterAdapter::Create(const UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

[Разбор связанной реализации](symbols-0388.md#sym-387655)

<a id="sym-397209"></a>

## UE::Niagara::FUserParameterAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 32 · prototype

```
TSharedRef<const FUserParameterAdapter> UE::Niagara::FUserParameterAdapter::CreateConst(const UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

[Разбор связанной реализации](symbols-0388.md#sym-387656)

<a id="sym-397210"></a>

## UE::Niagara::FUserParameterAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 34 · prototype

```
bool UE::Niagara::FUserParameterAdapter::IsValidAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387657)

<a id="sym-397211"></a>

## UE::Niagara::FUserParameterAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 36 · prototype

```
bool UE::Niagara::FUserParameterAdapter::IsValidWriteAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387658)

<a id="sym-397212"></a>

## UE::Niagara::FUserParameterAdapter::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 38 · prototype

```
FName UE::Niagara::FUserParameterAdapter::GetName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387659)

<a id="sym-397213"></a>

## UE::Niagara::FUserParameterAdapter::GetNamespacedName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 40 · function

```
FName UE::Niagara::FUserParameterAdapter::GetNamespacedName() const
```

Возвращает результат UserParameterWithOffset.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает UserParameterWithOffset.GetName()
```

<a id="sym-397214"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 42 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(bool & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387660)

<a id="sym-397215"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 44 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387661)

<a id="sym-397216"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 46 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387662)

<a id="sym-397217"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 48 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector2f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387663)

<a id="sym-397218"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 50 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector3f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387664)

<a id="sym-397219"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 52 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector4f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387665)

<a id="sym-397220"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 54 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FVector & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387666)

<a id="sym-397221"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 56 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387667)

<a id="sym-397222"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 58 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FQuat4f & OutValue) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387668)

<a id="sym-397223"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 60 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(FNiagaraPosition & OutValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-397224"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 62 · prototype

```
bool UE::Niagara::FUserParameterAdapter::TryGetValueData(TNotNull<UStruct * > ValueType,const uint8 * & OutData) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387669)

<a id="sym-397225"></a>

## UE::Niagara::FUserParameterAdapter::TryGetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 65 · function

```
bool UE::Niagara::FUserParameterAdapter::TryGetValue(TValue & OutValue) const
```

AST · строки 65–74

```
67 Объявляет — const uint8* ValueData;
68 Если (TryGetValueData(TValue::StaticStruct(), ValueData))
70   Вызывает TValue::StaticStruct()->CopyScriptStruct(&OutValue, ValueData)
71   Возвращает true
73 Возвращает false
```

<a id="sym-397226"></a>

## UE::Niagara::FUserParameterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 77 · prototype

```
void UE::Niagara::FUserParameterAdapter::Initialize(UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

[Разбор связанной реализации](symbols-0388.md#sym-387670)

<a id="sym-397227"></a>

## UE::Niagara::FUserParameterAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 79 · prototype

```
void UE::Niagara::FUserParameterAdapter::Initialize(const UNiagaraSystem * InSystem,const FNiagaraVariableWithOffset & InUserParameterWithOffset)
```

[Разбор связанной реализации](symbols-0388.md#sym-387671)

<a id="sym-397228"></a>

## UE::Niagara::FSystemAdapter::FSystemAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 91 · function

```
UE::Niagara::FSystemAdapter::FSystemAdapter()
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-397229"></a>

## UE::Niagara::FSystemAdapter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 95 · prototype

```
TSharedRef<FSystemAdapter> UE::Niagara::FSystemAdapter::Create(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0388.md#sym-387682)

<a id="sym-397230"></a>

## UE::Niagara::FSystemAdapter::CreateConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 97 · prototype

```
TSharedRef<const FSystemAdapter> UE::Niagara::FSystemAdapter::CreateConst(const UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0388.md#sym-387683)

<a id="sym-397231"></a>

## UE::Niagara::FSystemAdapter::IsValidAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 99 · prototype

```
bool UE::Niagara::FSystemAdapter::IsValidAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387684)

<a id="sym-397232"></a>

## UE::Niagara::FSystemAdapter::IsValidWriteAdapter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 101 · prototype

```
bool UE::Niagara::FSystemAdapter::IsValidWriteAdapter() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387685)

<a id="sym-397233"></a>

## UE::Niagara::FSystemAdapter::GetUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 103 · prototype

```
TSharedRefCollection<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameters()
```

[Разбор связанной реализации](symbols-0388.md#sym-387686)

<a id="sym-397234"></a>

## UE::Niagara::FSystemAdapter::GetUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 105 · prototype

```
TConstSharedRefCollection<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameters() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387687)

<a id="sym-397235"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 107 · prototype

```
TSharedPtr<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByName(const FName & InName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387688)

<a id="sym-397236"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 109 · prototype

```
TSharedPtr<const FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387690)

<a id="sym-397237"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 111 · prototype

```
TSharedPtr<FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName(const FName & InNamespacedName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387692)

<a id="sym-397238"></a>

## UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 113 · prototype

```
TSharedPtr<const FUserParameterAdapter> UE::Niagara::FSystemAdapter::GetUserParameterByNamespacedName(const FName & InNamespacedName) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387694)

<a id="sym-397239"></a>

## UE::Niagara::FSystemAdapter::GetEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 115 · prototype

```
TSharedRefCollection<FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitters()
```

[Разбор связанной реализации](symbols-0388.md#sym-387696)

<a id="sym-397240"></a>

## UE::Niagara::FSystemAdapter::GetEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 117 · prototype

```
TConstSharedRefCollection<FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitters() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387697)

<a id="sym-397241"></a>

## UE::Niagara::FSystemAdapter::GetEmitterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 119 · prototype

```
TSharedPtr<FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitterByName(FName InEmitterName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387698)

<a id="sym-397242"></a>

## UE::Niagara::FSystemAdapter::GetEmitterByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 121 · prototype

```
TSharedPtr<const FEmitterAdapter> UE::Niagara::FSystemAdapter::GetEmitterByName(FName InEmitterName) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387700)

<a id="sym-397243"></a>

## UE::Niagara::FSystemAdapter::GetSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 123 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetSpawnScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387702)

<a id="sym-397244"></a>

## UE::Niagara::FSystemAdapter::GetSpawnScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 125 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetSpawnScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387703)

<a id="sym-397245"></a>

## UE::Niagara::FSystemAdapter::GetUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 127 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetUpdateScript()
```

[Разбор связанной реализации](symbols-0388.md#sym-387704)

<a id="sym-397246"></a>

## UE::Niagara::FSystemAdapter::GetUpdateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 129 · prototype

```
TSharedRef<const FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetUpdateScript() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387705)

<a id="sym-397247"></a>

## UE::Niagara::FSystemAdapter::GetNumScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 131 · prototype

```
int32 UE::Niagara::FSystemAdapter::GetNumScripts() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387706)

<a id="sym-397248"></a>

## UE::Niagara::FSystemAdapter::GetScriptAt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 133 · prototype

```
TSharedRef<FStackScriptAdapter> UE::Niagara::FSystemAdapter::GetScriptAt(int32 Index)
```

[Разбор связанной реализации](symbols-0388.md#sym-387707)

<a id="sym-397249"></a>

## UE::Niagara::FSystemAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 135 · prototype

```
FScriptSharedRefCollection UE::Niagara::FSystemAdapter::GetScripts()
```

[Разбор связанной реализации](symbols-0388.md#sym-387708)

<a id="sym-397250"></a>

## UE::Niagara::FSystemAdapter::GetScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 137 · prototype

```
FScriptConstSharedRefCollection UE::Niagara::FSystemAdapter::GetScripts() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387709)

<a id="sym-397251"></a>

## UE::Niagara::FSystemAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 140 · prototype

```
void UE::Niagara::FSystemAdapter::Initialize(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0388.md#sym-387710)

<a id="sym-397252"></a>

## UE::Niagara::FSystemAdapter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SystemAdapter/SystemAdapter.h, строка 142 · prototype

```
void UE::Niagara::FSystemAdapter::Initialize(const UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0388.md#sym-387711)

<a id="sym-397253"></a>

## FNiagaraSystemToolkitModeBase::FNiagaraSystemToolkitModeBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 16 · prototype

```
FNiagaraSystemToolkitModeBase::FNiagaraSystemToolkitModeBase(FName InModeName,TWeakPtr<FNiagaraSystemToolkit> InSystemToolkit)
```

[Разбор связанной реализации](symbols-0389.md#sym-388209)

<a id="sym-397254"></a>

## FNiagaraSystemToolkitModeBase::RegisterTabFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 19 · prototype

```
void FNiagaraSystemToolkitModeBase::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0389.md#sym-388217)

<a id="sym-397255"></a>

## FNiagaraSystemToolkitModeBase::GetActiveSelectionDetailsIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 21 · prototype

```
int FNiagaraSystemToolkitModeBase::GetActiveSelectionDetailsIndex() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388218)

<a id="sym-397256"></a>

## FNiagaraSystemToolkitModeBase::OnActiveDocumentChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 23 · prototype

```
void FNiagaraSystemToolkitModeBase::OnActiveDocumentChanged(TSharedPtr<class SDockTab> NewActiveTab)
```

[Разбор связанной реализации](symbols-0389.md#sym-388211)

<a id="sym-397257"></a>

## FNiagaraSystemToolkitModeBase::OnSystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 24 · prototype

```
void FNiagaraSystemToolkitModeBase::OnSystemSelectionChanged()
```

[Разбор связанной реализации](symbols-0389.md#sym-388214)

<a id="sym-397258"></a>

## FNiagaraSystemToolkitModeBase::PostActivateMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 26 · prototype

```
void FNiagaraSystemToolkitModeBase::PostActivateMode()
```

[Разбор связанной реализации](symbols-0389.md#sym-388215)

<a id="sym-397259"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Viewport

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 28 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388225)

<a id="sym-397260"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_CurveEd

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 29 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_CurveEd(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388227)

<a id="sym-397261"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Sequencer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 30 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Sequencer(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388228)

<a id="sym-397262"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 31 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemScript(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388229)

<a id="sym-397263"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 32 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameters(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388230)

<a id="sym-397264"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 33 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemParameterDefinitions(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388231)

<a id="sym-397265"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Details

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 34 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388232)

<a id="sym-397266"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SelectedEmitterGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 35 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SelectedEmitterGraph(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388237)

<a id="sym-397267"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_DebugCacheSpreadsheet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 36 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_DebugCacheSpreadsheet(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388238)

<a id="sym-397268"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_PreviewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 37 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388226)

<a id="sym-397269"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_GeneratedCode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 38 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_GeneratedCode(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388239)

<a id="sym-397270"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_MessageLog

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 39 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_MessageLog(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388240)

<a id="sym-397271"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 40 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SystemOverview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388241)

<a id="sym-397272"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 41 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadScripts(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388244)

<a id="sym-397273"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScriptStats

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 42 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_ScriptStats(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388246)

<a id="sym-397274"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Baker

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 43 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Baker(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388247)

<a id="sym-397275"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_Versioning

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 44 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_Versioning(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388248)

<a id="sym-397276"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_UserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 45 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_UserParameters(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388249)

<a id="sym-397277"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_UserParametersHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 46 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_UserParametersHierarchyEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388254)

<a id="sym-397278"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_SummaryViewEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 47 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_SummaryViewEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388266)

<a id="sym-397279"></a>

## FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 48 · prototype

```
TSharedRef<SDockTab> FNiagaraSystemToolkitModeBase::SpawnTab_ScratchPadHierarchyEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0389.md#sym-388267)

<a id="sym-397280"></a>

## FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 65 · prototype

```
EVisibility FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderTextVisibility() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388234)

<a id="sym-397281"></a>

## FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 66 · prototype

```
FText FNiagaraSystemToolkitModeBase::GetObjectSelectionSubHeaderText() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388235)

<a id="sym-397282"></a>

## FNiagaraSystemToolkitModeBase::GetObjectSelectionNoSelectionTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 67 · prototype

```
EVisibility FNiagaraSystemToolkitModeBase::GetObjectSelectionNoSelectionTextVisibility() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388236)

<a id="sym-397283"></a>

## FNiagaraSystemToolkitModeBase::UpdateSelectionForActiveDocument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 68 · prototype

```
void FNiagaraSystemToolkitModeBase::UpdateSelectionForActiveDocument()
```

[Разбор связанной реализации](symbols-0389.md#sym-388216)

<a id="sym-397284"></a>

## FNiagaraSystemToolkitModeBase::OnParameterPanelViewModelExternalSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 69 · prototype

```
void FNiagaraSystemToolkitModeBase::OnParameterPanelViewModelExternalSelectionChanged()
```

[Разбор связанной реализации](symbols-0389.md#sym-388213)

<a id="sym-397285"></a>

## FNiagaraSystemToolkitModeBase::OnEditedScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 70 · prototype

```
void FNiagaraSystemToolkitModeBase::OnEditedScriptGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0389.md#sym-388212)

<a id="sym-397286"></a>

## FNiagaraSystemToolkitModeBase::CreateSummaryViewWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 72 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkitModeBase::CreateSummaryViewWidget() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388258)

<a id="sym-397287"></a>

## FNiagaraSystemToolkitModeBase::UpdateSummaryViewOnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 73 · prototype

```
void FNiagaraSystemToolkitModeBase::UpdateSummaryViewOnSelectionChanged() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388259)

<a id="sym-397288"></a>

## FNiagaraSystemToolkitModeBase::OnSummaryViewEditorClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 74 · prototype

```
void FNiagaraSystemToolkitModeBase::OnSummaryViewEditorClosed(TSharedRef<SDockTab> DockTab) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388260)

<a id="sym-397289"></a>

## FNiagaraSystemToolkitModeBase::SummonScratchPadScriptHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 76 · prototype

```
FReply FNiagaraSystemToolkitModeBase::SummonScratchPadScriptHierarchyEditor()
```

[Разбор связанной реализации](symbols-0389.md#sym-388261)

<a id="sym-397290"></a>

## FNiagaraSystemToolkitModeBase::CreateScratchPadHierarchyWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 77 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkitModeBase::CreateScratchPadHierarchyWidget()
```

[Разбор связанной реализации](symbols-0389.md#sym-388262)

<a id="sym-397291"></a>

## FNiagaraSystemToolkitModeBase::UpdateScratchPadActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 78 · prototype

```
void FNiagaraSystemToolkitModeBase::UpdateScratchPadActiveScriptChanged(TSharedPtr<SDockTab> DockTab)
```

[Разбор связанной реализации](symbols-0389.md#sym-388263)

<a id="sym-397292"></a>

## FNiagaraSystemToolkitModeBase::OnScratchPadHierarchyEditorClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 79 · prototype

```
void FNiagaraSystemToolkitModeBase::OnScratchPadHierarchyEditorClosed(TSharedRef<SDockTab> DockTab)
```

[Разбор связанной реализации](symbols-0389.md#sym-388264)

<a id="sym-397293"></a>

## FNiagaraSystemToolkitModeBase::GetSummonScratchPadHierarchyEditorButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Toolkits/SystemToolkitModes/NiagaraSystemToolkitModeBase.h, строка 80 · prototype

```
EVisibility FNiagaraSystemToolkitModeBase::GetSummonScratchPadHierarchyEditorButtonVisibility() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388265)

<a id="sym-397294"></a>

## UNiagaraPythonScriptModuleInput::UNiagaraPythonScriptModuleInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 44 · function

```
UNiagaraPythonScriptModuleInput::UNiagaraPythonScriptModuleInput()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-397295"></a>

## UNiagaraPythonScriptModuleInput::IsSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 50 · prototype

```
bool UNiagaraPythonScriptModuleInput::IsSet() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389040)

<a id="sym-397296"></a>

## UNiagaraPythonScriptModuleInput::IsLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 53 · prototype

```
bool UNiagaraPythonScriptModuleInput::IsLocalValue() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389041)

<a id="sym-397297"></a>

## UNiagaraPythonScriptModuleInput::IsLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 56 · prototype

```
bool UNiagaraPythonScriptModuleInput::IsLinkedValue() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389042)

<a id="sym-397298"></a>

## UNiagaraPythonScriptModuleInput::AsFloat

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 59 · prototype

```
float UNiagaraPythonScriptModuleInput::AsFloat() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389043)

<a id="sym-397299"></a>

## UNiagaraPythonScriptModuleInput::AsInt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 62 · prototype

```
int32 UNiagaraPythonScriptModuleInput::AsInt() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389044)

<a id="sym-397300"></a>

## UNiagaraPythonScriptModuleInput::AsBool

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 65 · prototype

```
bool UNiagaraPythonScriptModuleInput::AsBool() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389045)

<a id="sym-397301"></a>

## UNiagaraPythonScriptModuleInput::AsVec2

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 68 · prototype

```
FVector2D UNiagaraPythonScriptModuleInput::AsVec2() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389046)

<a id="sym-397302"></a>

## UNiagaraPythonScriptModuleInput::AsVec3

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 71 · prototype

```
FVector UNiagaraPythonScriptModuleInput::AsVec3() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389047)

<a id="sym-397303"></a>

## UNiagaraPythonScriptModuleInput::AsVec4

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 74 · prototype

```
FVector4 UNiagaraPythonScriptModuleInput::AsVec4() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389048)

<a id="sym-397304"></a>

## UNiagaraPythonScriptModuleInput::AsColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 77 · prototype

```
FLinearColor UNiagaraPythonScriptModuleInput::AsColor() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389049)

<a id="sym-397305"></a>

## UNiagaraPythonScriptModuleInput::AsQuat

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 80 · prototype

```
FQuat UNiagaraPythonScriptModuleInput::AsQuat() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389050)

<a id="sym-397306"></a>

## UNiagaraPythonScriptModuleInput::AsEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 83 · prototype

```
FString UNiagaraPythonScriptModuleInput::AsEnum() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389051)

<a id="sym-397307"></a>

## UNiagaraPythonScriptModuleInput::AsLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 86 · prototype

```
FString UNiagaraPythonScriptModuleInput::AsLinkedValue() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389052)

<a id="sym-397308"></a>

## UUpgradeNiagaraScriptResults::UUpgradeNiagaraScriptResults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 99 · prototype

```
UUpgradeNiagaraScriptResults::UUpgradeNiagaraScriptResults()
```

[Разбор связанной реализации](symbols-0390.md#sym-389053)

<a id="sym-397309"></a>

## UUpgradeNiagaraScriptResults::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 101 · prototype

```
void UUpgradeNiagaraScriptResults::Init()
```

[Разбор связанной реализации](symbols-0390.md#sym-389054)

<a id="sym-397310"></a>

## UUpgradeNiagaraScriptResults::GetOldInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 114 · prototype

```
UNiagaraPythonScriptModuleInput * UUpgradeNiagaraScriptResults::GetOldInput(const FString & InputName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389055)

<a id="sym-397311"></a>

## UUpgradeNiagaraScriptResults::SetFloatInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 117 · prototype

```
void UUpgradeNiagaraScriptResults::SetFloatInput(const FString & InputName,float Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389056)

<a id="sym-397312"></a>

## UUpgradeNiagaraScriptResults::SetIntInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 120 · prototype

```
void UUpgradeNiagaraScriptResults::SetIntInput(const FString & InputName,int32 Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389057)

<a id="sym-397313"></a>

## UUpgradeNiagaraScriptResults::SetBoolInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 123 · prototype

```
void UUpgradeNiagaraScriptResults::SetBoolInput(const FString & InputName,bool Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389058)

<a id="sym-397314"></a>

## UUpgradeNiagaraScriptResults::SetVec2Input

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 126 · prototype

```
void UUpgradeNiagaraScriptResults::SetVec2Input(const FString & InputName,FVector2D Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389059)

<a id="sym-397315"></a>

## UUpgradeNiagaraScriptResults::SetVec3Input

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 129 · prototype

```
void UUpgradeNiagaraScriptResults::SetVec3Input(const FString & InputName,FVector Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389060)

<a id="sym-397316"></a>

## UUpgradeNiagaraScriptResults::SetVec4Input

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 132 · prototype

```
void UUpgradeNiagaraScriptResults::SetVec4Input(const FString & InputName,FVector4 Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389061)

<a id="sym-397317"></a>

## UUpgradeNiagaraScriptResults::SetColorInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 135 · prototype

```
void UUpgradeNiagaraScriptResults::SetColorInput(const FString & InputName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389062)

<a id="sym-397318"></a>

## UUpgradeNiagaraScriptResults::SetQuatInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 138 · prototype

```
void UUpgradeNiagaraScriptResults::SetQuatInput(const FString & InputName,FQuat Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389063)

<a id="sym-397319"></a>

## UUpgradeNiagaraScriptResults::SetEnumInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 141 · prototype

```
void UUpgradeNiagaraScriptResults::SetEnumInput(const FString & InputName,FString Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389064)

<a id="sym-397320"></a>

## UUpgradeNiagaraScriptResults::SetEnumInputFromInt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 144 · prototype

```
void UUpgradeNiagaraScriptResults::SetEnumInputFromInt(const FString & InputName,int32 Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389065)

<a id="sym-397321"></a>

## UUpgradeNiagaraScriptResults::SetLinkedInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 147 · prototype

```
void UUpgradeNiagaraScriptResults::SetLinkedInput(const FString & InputName,FString Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389066)

<a id="sym-397322"></a>

## UUpgradeNiagaraScriptResults::SetNewInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 150 · prototype

```
void UUpgradeNiagaraScriptResults::SetNewInput(const FString & InputName,UNiagaraPythonScriptModuleInput * Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389067)

<a id="sym-397323"></a>

## UUpgradeNiagaraScriptResults::ResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 153 · prototype

```
void UUpgradeNiagaraScriptResults::ResetToDefault(const FString & InputName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389068)

<a id="sym-397324"></a>

## UUpgradeNiagaraScriptResults::CopyOldInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 155 · prototype

```
TArray<UNiagaraClipboardFunctionInput * > UUpgradeNiagaraScriptResults::CopyOldInputs() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389069)

<a id="sym-397325"></a>

## UUpgradeNiagaraScriptResults::CopyNewInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 156 · prototype

```
TArray<UNiagaraClipboardFunctionInput * > UUpgradeNiagaraScriptResults::CopyNewInputs() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389070)

<a id="sym-397326"></a>

## UUpgradeNiagaraScriptResults::GetNewInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 159 · prototype

```
UNiagaraPythonScriptModuleInput * UUpgradeNiagaraScriptResults::GetNewInput(const FName & InputName) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389072)

<a id="sym-397327"></a>

## UUpgradeNiagaraScriptResults::CopyInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 160 · prototype

```
TArray<UNiagaraClipboardFunctionInput * > UUpgradeNiagaraScriptResults::CopyInputs(const TArray<TObjectPtr<UNiagaraPythonScriptModuleInput>> & Source) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389071)

<a id="sym-397328"></a>

## UNiagaraPythonModule::UNiagaraPythonModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 185 · function

```
UNiagaraPythonModule::UNiagaraPythonModule()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-397329"></a>

## UNiagaraPythonModule::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 187 · prototype

```
void UNiagaraPythonModule::Init(UNiagaraStackModuleItem * InModuleItem)
```

[Разбор связанной реализации](symbols-0390.md#sym-389073)

<a id="sym-397330"></a>

## UNiagaraPythonModule::GetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 191 · prototype

```
UNiagaraStackModuleItem * UNiagaraPythonModule::GetObject() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389074)

Комментарий исходника

```
Returns the raw underlying object
```

<a id="sym-397331"></a>

## UNiagaraPythonEmitter::UNiagaraPythonEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 207 · function

```
UNiagaraPythonEmitter::UNiagaraPythonEmitter()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-397332"></a>

## UNiagaraPythonEmitter::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 209 · prototype

```
void UNiagaraPythonEmitter::Init(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389075)

<a id="sym-397333"></a>

## UNiagaraPythonEmitter::GetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 213 · prototype

```
UNiagaraEmitter * UNiagaraPythonEmitter::GetObject()
```

[Разбор связанной реализации](symbols-0390.md#sym-389076)

Комментарий исходника

```
Returns the raw underlying object
```

<a id="sym-397334"></a>

## UNiagaraPythonEmitter::GetProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 217 · prototype

```
FVersionedNiagaraEmitterData UNiagaraPythonEmitter::GetProperties() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389077)

Комментарий исходника

```
returns the emitter properties, such as determinism or interpolated spawning
```

<a id="sym-397335"></a>

## UNiagaraPythonEmitter::SetProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 221 · prototype

```
void UNiagaraPythonEmitter::SetProperties(FVersionedNiagaraEmitterData Data)
```

[Разбор связанной реализации](symbols-0390.md#sym-389078)

Комментарий исходника

```
sets the new emitter properties
```

<a id="sym-397336"></a>

## UNiagaraPythonEmitter::GetModules

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 225 · prototype

```
TArray<UNiagaraPythonModule * > UNiagaraPythonEmitter::GetModules() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389079)

Комментарий исходника

```
returns a list of all modules contained in this emitter
```

<a id="sym-397337"></a>

## UNiagaraPythonEmitter::HasModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 229 · prototype

```
bool UNiagaraPythonEmitter::HasModule(const FString & ModuleName) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389080)

Комментарий исходника

```
returns true if the emitter contains a certain module
```

<a id="sym-397338"></a>

## UNiagaraPythonEmitter::GetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 233 · prototype

```
UNiagaraPythonModule * UNiagaraPythonEmitter::GetModule(const FString & ModuleName) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389081)

Комментарий исходника

```
returns a module by name
```

<a id="sym-397339"></a>

## UNiagaraPythonEmitter::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 237 · function

```
bool UNiagaraPythonEmitter::IsValid() const
```

Возвращает результат EmitterViewModel.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает EmitterViewModel.IsValid()
```

<a id="sym-397340"></a>

## UUpgradeNiagaraEmitterContext::UUpgradeNiagaraEmitterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 252 · function

```
UUpgradeNiagaraEmitterContext::UUpgradeNiagaraEmitterContext()
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-397341"></a>

## UUpgradeNiagaraEmitterContext::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 254 · prototype

```
void UUpgradeNiagaraEmitterContext::Init(UNiagaraPythonEmitter * InOldEmitter,UNiagaraPythonEmitter * InNewEmitter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389082)

<a id="sym-397342"></a>

## UUpgradeNiagaraEmitterContext::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 255 · prototype

```
bool UUpgradeNiagaraEmitterContext::IsValid() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389083)

<a id="sym-397343"></a>

## UUpgradeNiagaraEmitterContext::GetUpgradeData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/UpgradeNiagaraScriptResults.h, строка 256 · prototype

```
const TArray<FVersionedNiagaraEmitterData * > & UUpgradeNiagaraEmitterContext::GetUpgradeData() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389084)

<a id="sym-397344"></a>

## UNiagaraHierarchyScriptParameterRefreshContext::SetNiagaraGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 22 · function

```
void UNiagaraHierarchyScriptParameterRefreshContext::SetNiagaraGraph(UNiagaraGraph * InGraph)
```

Выполняет присваивание NiagaraGraph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в NiagaraGraph значение InGraph
```

<a id="sym-397345"></a>

## UNiagaraHierarchyScriptParameterRefreshContext::GetNiagaraGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 23 · function

```
const UNiagaraGraph * UNiagaraHierarchyScriptParameterRefreshContext::GetNiagaraGraph() const
```

AST · строки 23–23

```
23 Возвращает NiagaraGraph
```

<a id="sym-397346"></a>

## UNiagaraHierarchyScriptParameter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 36 · prototype

```
void UNiagaraHierarchyScriptParameter::Initialize(const UNiagaraScriptVariable & InParameterScriptVariable)
```

[Разбор связанной реализации](symbols-0390.md#sym-389089)

<a id="sym-397347"></a>

## UNiagaraHierarchyScriptParameter::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 38 · prototype

```
bool UNiagaraHierarchyScriptParameter::IsValid() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389090)

<a id="sym-397348"></a>

## UNiagaraHierarchyScriptParameter::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 40 · prototype

```
FString UNiagaraHierarchyScriptParameter::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389091)

<a id="sym-397349"></a>

## UNiagaraHierarchyScriptParameter::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 41 · prototype

```
FText UNiagaraHierarchyScriptParameter::GetTooltip() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389092)

<a id="sym-397350"></a>

## UNiagaraHierarchyScriptParameter::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 43 · prototype

```
UNiagaraScriptVariable * UNiagaraHierarchyScriptParameter::GetScriptVariable() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389093)

<a id="sym-397351"></a>

## UNiagaraHierarchyScriptParameter::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 44 · prototype

```
TOptional<FNiagaraVariable> UNiagaraHierarchyScriptParameter::GetVariable() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389094)

<a id="sym-397352"></a>

## UNiagaraScriptParametersHierarchyViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 62 · prototype

```
UE_API void UNiagaraScriptParametersHierarchyViewModel::Initialize(TSharedRef<FNiagaraScriptViewModel> InScriptViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389095)

<a id="sym-397353"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 63 · prototype

```
UE_API TSharedRef<FNiagaraScriptViewModel> UNiagaraScriptParametersHierarchyViewModel::GetScriptViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389096)

<a id="sym-397354"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 66 · prototype

```
UE_API UHierarchyRoot * UNiagaraScriptParametersHierarchyViewModel::GetHierarchyRoot() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389097)

Комментарий исходника

```
UDataHierarchyViewModelBase
```

<a id="sym-397355"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetOuterForSourceRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 68 · prototype

```
UE_API UObject * UNiagaraScriptParametersHierarchyViewModel::GetOuterForSourceRoot() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389098)

Комментарий исходника

```
We set the outer for the source root to the graph, so that both source & hierarchy items have the same outer.
```

<a id="sym-397356"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetCategoryDataClass

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 69 · prototype

```
UE_API TSubclassOf<UHierarchyCategory> UNiagaraScriptParametersHierarchyViewModel::GetCategoryDataClass() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389099)

<a id="sym-397357"></a>

## UNiagaraScriptParametersHierarchyViewModel::CreateCustomViewModelForElement

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 70 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> UNiagaraScriptParametersHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

[Разбор связанной реализации](symbols-0390.md#sym-389100)

<a id="sym-397358"></a>

## UNiagaraScriptParametersHierarchyViewModel::PrepareSourceItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 71 · prototype

```
UE_API void UNiagaraScriptParametersHierarchyViewModel::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel> SourceRootViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389101)

<a id="sym-397359"></a>

## UNiagaraScriptParametersHierarchyViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 72 · prototype

```
UE_API void UNiagaraScriptParametersHierarchyViewModel::SetupCommands()
```

[Разбор связанной реализации](symbols-0390.md#sym-389102)

<a id="sym-397360"></a>

## UNiagaraScriptParametersHierarchyViewModel::CreateDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 73 · prototype

```
UE_API TSharedRef<FHierarchyDragDropOp> UNiagaraScriptParametersHierarchyViewModel::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

[Разбор связанной реализации](symbols-0390.md#sym-389103)

<a id="sym-397361"></a>

## UNiagaraScriptParametersHierarchyViewModel::SupportsDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 74 · function

```
bool UNiagaraScriptParametersHierarchyViewModel::SupportsDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-397362"></a>

## UNiagaraScriptParametersHierarchyViewModel::SupportsMultiEditInDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 75 · function

```
bool UNiagaraScriptParametersHierarchyViewModel::SupportsMultiEditInDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-397363"></a>

## UNiagaraScriptParametersHierarchyViewModel::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 76 · prototype

```
UE_API void UNiagaraScriptParametersHierarchyViewModel::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389104)

<a id="sym-397364"></a>

## UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 78 · prototype

```
UE_API void UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged(TOptional<TInstancedStruct<FNiagaraParametersChangedData>> ParametersChangedData)
```

[Разбор связанной реализации](symbols-0390.md#sym-389105)

<a id="sym-397365"></a>

## UNiagaraScriptParametersHierarchyViewModel::MatchesContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 81 · prototype

```
UE_API bool UNiagaraScriptParametersHierarchyViewModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389107)

<a id="sym-397366"></a>

## FNiagaraHierarchyScriptParameterDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 89 · function

```
FNiagaraHierarchyScriptParameterDragDropOp::DRAG_DROP_OPERATOR_TYPE(FNiagaraHierarchyScriptParameterDragDropOp,FHierarchyDragDropOp)
```

Границы Ctags · строки 89–91

```
91 Пустое тело функции.
```

<a id="sym-397367"></a>

## FNiagaraHierarchyScriptParameterDragDropOp::CreateCustomDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 93 · prototype

```
TSharedRef<SWidget> FNiagaraHierarchyScriptParameterDragDropOp::CreateCustomDecorator() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389109)

<a id="sym-397368"></a>

## FNiagaraHierarchyScriptCategoryViewModel::FNiagaraHierarchyScriptCategoryViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 98 · function

```
FNiagaraHierarchyScriptCategoryViewModel::FNiagaraHierarchyScriptCategoryViewModel(UHierarchyCategory * Category,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraScriptParametersHierarchyViewModel> ViewModel)
```

AST · строки 98–99

```
99 Инициализирует — : FHierarchyCategoryViewModel(Category, InParent, ViewModel)
99 Пустое тело функции.
```

<a id="sym-397369"></a>

## FNiagaraHierarchyScriptCategoryViewModel::SortChildrenData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 103 · function

```
void FNiagaraHierarchyScriptCategoryViewModel::SortChildrenData()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-397370"></a>

## FNiagaraHierarchyScriptCategoryViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 104 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyScriptCategoryViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0390.md#sym-389110)

<a id="sym-397371"></a>

## FNiagaraHierarchyScriptParameterViewModel::FNiagaraHierarchyScriptParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 109 · function

```
FNiagaraHierarchyScriptParameterViewModel::FNiagaraHierarchyScriptParameterViewModel(UNiagaraHierarchyScriptParameter * ScriptParameter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraScriptParametersHierarchyViewModel> ViewModel)
```

AST · строки 109–110

```
110 Инициализирует — : FHierarchyItemViewModel(ScriptParameter, InParent, ViewModel)
110 Пустое тело функции.
```

<a id="sym-397372"></a>

## FNiagaraHierarchyScriptParameterViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 113 · function

```
bool FNiagaraHierarchyScriptParameterViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-397373"></a>

## FNiagaraHierarchyScriptParameterViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 114 · prototype

```
bool FNiagaraHierarchyScriptParameterViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389111)

<a id="sym-397374"></a>

## FNiagaraHierarchyScriptParameterViewModel::GetObjectForEditing

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 115 · function

```
UObject * FNiagaraHierarchyScriptParameterViewModel::GetObjectForEditing()
```

AST · строки 115–115

```
115 Возвращает Cast<UNiagaraHierarchyScriptParameter>(GetDataMutable())->GetScriptVariable()
```

<a id="sym-397375"></a>

## FNiagaraHierarchyScriptParameterViewModel::AllowEditingInDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 117 · function

```
bool FNiagaraHierarchyScriptParameterViewModel::AllowEditingInDetailsPanel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-397376"></a>

## FNiagaraHierarchyScriptParameterViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 118 · function

```
bool FNiagaraHierarchyScriptParameterViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-397377"></a>

## FNiagaraHierarchyScriptParameterViewModel::CanContainInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 119 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyScriptParameterViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

[Разбор связанной реализации](symbols-0390.md#sym-389112)

<a id="sym-397378"></a>

## FNiagaraHierarchyScriptParameterViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 121 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyScriptParameterViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel>,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0390.md#sym-389113)

<a id="sym-397379"></a>

## FNiagaraHierarchyScriptParameterViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 123 · function

```
FResultWithUserFeedback FNiagaraHierarchyScriptParameterViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда true.

AST · строки 123–123

```
123 Возвращает bIsForHierarchy == true
```

<a id="sym-397380"></a>

## FNiagaraHierarchyScriptRootViewModel::FNiagaraHierarchyScriptRootViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 128 · function

```
FNiagaraHierarchyScriptRootViewModel::FNiagaraHierarchyScriptRootViewModel(UHierarchyRoot * Root,TWeakObjectPtr<UNiagaraScriptParametersHierarchyViewModel> ViewModel,bool bInIsForHierarchy)
```

AST · строки 128–129

```
129 Инициализирует — : FHierarchyRootViewModel(Root, ViewModel, bInIsForHierarchy)
129 Пустое тело функции.
```

<a id="sym-397381"></a>

## FNiagaraHierarchyScriptRootViewModel::SortChildrenData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.h, строка 133 · function

```
void FNiagaraHierarchyScriptRootViewModel::SortChildrenData()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-397382"></a>

## UNiagaraHierarchyModule::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 32 · prototype

```
void UNiagaraHierarchyModule::Initialize(const UNiagaraNodeFunctionCall & ModuleNode)
```

[Разбор связанной реализации](symbols-0390.md#sym-389115)

<a id="sym-397383"></a>

## UNiagaraHierarchyModuleInput::UNiagaraHierarchyModuleInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 41 · function

```
UNiagaraHierarchyModuleInput::UNiagaraHierarchyModuleInput()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-397384"></a>

## UNiagaraHierarchyModuleInput::~UNiagaraHierarchyModuleInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 42 · prototype

```
UNiagaraHierarchyModuleInput::~UNiagaraHierarchyModuleInput()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397385"></a>

## UNiagaraHierarchyModuleInput::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 44 · prototype

```
void UNiagaraHierarchyModuleInput::Initialize(const UNiagaraNodeFunctionCall & FunctionCall,FGuid InputGuid)
```

[Разбор связанной реализации](symbols-0390.md#sym-389116)

<a id="sym-397386"></a>

## UNiagaraHierarchyModuleInput::SetDisplayNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 46 · function

```
void UNiagaraHierarchyModuleInput::SetDisplayNameOverride(const FText & InText)
```

Выполняет присваивание DisplayNameOverride из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в DisplayNameOverride значение InText
```

<a id="sym-397387"></a>

## UNiagaraHierarchyModuleInput::GetDisplayNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 47 · function

```
FText UNiagaraHierarchyModuleInput::GetDisplayNameOverride() const
```

AST · строки 47–47

```
47 Возвращает DisplayNameOverride
```

<a id="sym-397388"></a>

## UNiagaraHierarchyModuleInput::GetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 49 · function

```
FText UNiagaraHierarchyModuleInput::GetTooltipOverride() const
```

AST · строки 49–49

```
49 Возвращает TooltipOverride
```

<a id="sym-397389"></a>

## UNiagaraHierarchyAssignmentInput::UNiagaraHierarchyAssignmentInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 66 · function

```
UNiagaraHierarchyAssignmentInput::UNiagaraHierarchyAssignmentInput()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-397390"></a>

## UNiagaraHierarchyAssignmentInput::~UNiagaraHierarchyAssignmentInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 67 · prototype

```
UNiagaraHierarchyAssignmentInput::~UNiagaraHierarchyAssignmentInput()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397391"></a>

## UNiagaraHierarchyAssignmentInput::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 69 · prototype

```
void UNiagaraHierarchyAssignmentInput::Initialize(const UNiagaraNodeAssignment & AssignmentNode,FName AssignmentTarget)
```

[Разбор связанной реализации](symbols-0390.md#sym-389117)

<a id="sym-397392"></a>

## UNiagaraHierarchyAssignmentInput::GetTooltipOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 71 · function

```
FText UNiagaraHierarchyAssignmentInput::GetTooltipOverride() const
```

AST · строки 71–71

```
71 Возвращает TooltipOverride
```

<a id="sym-397393"></a>

## UNiagaraHierarchyEmitterProperties::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 83 · prototype

```
void UNiagaraHierarchyEmitterProperties::Initialize(const FVersionedNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389118)

<a id="sym-397394"></a>

## UNiagaraHierarchyRenderer::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 91 · prototype

```
void UNiagaraHierarchyRenderer::Initialize(const UNiagaraRendererProperties & Renderer)
```

[Разбор связанной реализации](symbols-0390.md#sym-389119)

<a id="sym-397395"></a>

## UNiagaraHierarchyEventHandler::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 99 · prototype

```
void UNiagaraHierarchyEventHandler::Initialize(const FNiagaraEventScriptProperties & EventHandler)
```

[Разбор связанной реализации](symbols-0390.md#sym-389120)

<a id="sym-397396"></a>

## UNiagaraHierarchyEventHandlerProperties::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 107 · prototype

```
void UNiagaraHierarchyEventHandlerProperties::Initialize(const FNiagaraEventScriptProperties & EventHandler)
```

[Разбор связанной реализации](symbols-0390.md#sym-389121)

<a id="sym-397397"></a>

## UNiagaraHierarchyEventHandlerProperties::MakeIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 109 · prototype

```
FHierarchyElementIdentity UNiagaraHierarchyEventHandlerProperties::MakeIdentity(const FNiagaraEventScriptProperties & EventHandler)
```

[Разбор связанной реализации](symbols-0390.md#sym-389122)

<a id="sym-397398"></a>

## UNiagaraHierarchySimStage::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 117 · prototype

```
void UNiagaraHierarchySimStage::Initialize(const UNiagaraSimulationStageBase & SimStage)
```

[Разбор связанной реализации](symbols-0390.md#sym-389123)

<a id="sym-397399"></a>

## UNiagaraHierarchySimStageProperties::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 125 · prototype

```
void UNiagaraHierarchySimStageProperties::Initialize(const UNiagaraSimulationStageBase & SimStage)
```

[Разбор связанной реализации](symbols-0390.md#sym-389124)

<a id="sym-397400"></a>

## UNiagaraHierarchySimStageProperties::MakeIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 127 · prototype

```
FHierarchyElementIdentity UNiagaraHierarchySimStageProperties::MakeIdentity(const UNiagaraSimulationStageBase & SimStage)
```

[Разбор связанной реализации](symbols-0390.md#sym-389125)

<a id="sym-397401"></a>

## UNiagaraHierarchyObjectProperty::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 136 · prototype

```
void UNiagaraHierarchyObjectProperty::Initialize(FGuid ObjectGuid,FString PropertyName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389126)

Комментарий исходника

```
To know what object this ObjectProperty is referring to, a persistent guid that can be mapped back to an object is required.
```

<a id="sym-397402"></a>

## UNiagaraSummaryViewViewModel::UNiagaraSummaryViewViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 144 · function

```
UNiagaraSummaryViewViewModel::UNiagaraSummaryViewViewModel()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-397403"></a>

## UNiagaraSummaryViewViewModel::~UNiagaraSummaryViewViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 145 · prototype

```
UNiagaraSummaryViewViewModel::~UNiagaraSummaryViewViewModel()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397404"></a>

## UNiagaraSummaryViewViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 147 · prototype

```
void UNiagaraSummaryViewViewModel::Initialize(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389127)

<a id="sym-397405"></a>

## UNiagaraSummaryViewViewModel::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 148 · prototype

```
void UNiagaraSummaryViewViewModel::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389128)

<a id="sym-397406"></a>

## UNiagaraSummaryViewViewModel::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 150 · prototype

```
TSharedRef<FNiagaraEmitterViewModel> UNiagaraSummaryViewViewModel::GetEmitterViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389129)

<a id="sym-397407"></a>

## UNiagaraSummaryViewViewModel::GetHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 152 · prototype

```
UHierarchyRoot * UNiagaraSummaryViewViewModel::GetHierarchyRoot() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389216)

<a id="sym-397408"></a>

## UNiagaraSummaryViewViewModel::CreateCustomViewModelForElement

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 153 · prototype

```
TSharedPtr<FHierarchyElementViewModel> UNiagaraSummaryViewViewModel::CreateCustomViewModelForElement(UHierarchyElement * ItemBase,TSharedPtr<FHierarchyElementViewModel> Parent)
```

[Разбор связанной реализации](symbols-0390.md#sym-389217)

<a id="sym-397409"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 155 · prototype

```
void UNiagaraSummaryViewViewModel::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel>)
```

[Разбор связанной реализации](symbols-0390.md#sym-389218)

<a id="sym-397410"></a>

## UNiagaraSummaryViewViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 156 · prototype

```
void UNiagaraSummaryViewViewModel::SetupCommands()
```

[Разбор связанной реализации](symbols-0390.md#sym-389224)

<a id="sym-397411"></a>

## UNiagaraSummaryViewViewModel::CreateDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 158 · prototype

```
TSharedRef<FHierarchyDragDropOp> UNiagaraSummaryViewViewModel::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

[Разбор связанной реализации](symbols-0390.md#sym-389225)

<a id="sym-397412"></a>

## UNiagaraSummaryViewViewModel::SupportsDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 160 · function

```
bool UNiagaraSummaryViewViewModel::SupportsDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-397413"></a>

## UNiagaraSummaryViewViewModel::SupportsMultiEditInDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 161 · function

```
bool UNiagaraSummaryViewViewModel::SupportsMultiEditInDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-397414"></a>

## UNiagaraSummaryViewViewModel::GetInstanceCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 162 · prototype

```
TArray<TTuple<UClass *,FOnGetDetailCustomizationInstance>> UNiagaraSummaryViewViewModel::GetInstanceCustomizations()
```

[Разбор связанной реализации](symbols-0390.md#sym-389226)

<a id="sym-397415"></a>

## UNiagaraSummaryViewViewModel::GetObjectsForProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 164 · prototype

```
TMap<FGuid,UObject * > UNiagaraSummaryViewViewModel::GetObjectsForProperties()
```

[Разбор связанной реализации](symbols-0390.md#sym-389227)

<a id="sym-397416"></a>

## UNiagaraSummaryViewViewModel::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 166 · prototype

```
UNiagaraNodeFunctionCall * UNiagaraSummaryViewViewModel::GetFunctionCallNode(const FGuid & NodeIdentity)
```

[Разбор связанной реализации](symbols-0390.md#sym-389232)

<a id="sym-397417"></a>

## UNiagaraSummaryViewViewModel::ClearFunctionCallNodeCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 167 · prototype

```
void UNiagaraSummaryViewViewModel::ClearFunctionCallNodeCache(const FGuid & NodeIdentity)
```

[Разбор связанной реализации](symbols-0390.md#sym-389233)

<a id="sym-397418"></a>

## UNiagaraSummaryViewViewModel::GetInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 168 · prototype

```
TOptional<struct FInputData> UNiagaraSummaryViewViewModel::GetInputData(const UNiagaraHierarchyModuleInput & Input)
```

[Разбор связанной реализации](symbols-0390.md#sym-389234)

<a id="sym-397419"></a>

## UNiagaraSummaryViewViewModel::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 171 · prototype

```
void UNiagaraSummaryViewViewModel::OnScriptGraphChanged(const FEdGraphEditAction & Action,const UNiagaraScript & Script)
```

[Разбор связанной реализации](symbols-0390.md#sym-389228)

<a id="sym-397420"></a>

## UNiagaraSummaryViewViewModel::OnRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 172 · prototype

```
void UNiagaraSummaryViewViewModel::OnRenderersChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389229)

<a id="sym-397421"></a>

## UNiagaraSummaryViewViewModel::OnSimStagesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 173 · prototype

```
void UNiagaraSummaryViewViewModel::OnSimStagesChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389230)

<a id="sym-397422"></a>

## UNiagaraSummaryViewViewModel::OnEventHandlersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 174 · prototype

```
void UNiagaraSummaryViewViewModel::OnEventHandlersChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389231)

<a id="sym-397423"></a>

## FNiagaraFunctionViewModel::FNiagaraFunctionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 184 · function

```
FNiagaraFunctionViewModel::FNiagaraFunctionViewModel(UNiagaraHierarchyModule * HierarchyModule,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 184–186

```
185 Инициализирует — : FHierarchyItemViewModel(HierarchyModule, InParent, ViewModel)
186 Пустое тело функции.
```

<a id="sym-397424"></a>

## FNiagaraFunctionViewModel::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 190 · prototype

```
TWeakObjectPtr<UNiagaraNodeFunctionCall> FNiagaraFunctionViewModel::GetFunctionCallNode() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389130)

<a id="sym-397425"></a>

## FNiagaraFunctionViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 192 · prototype

```
bool FNiagaraFunctionViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389135)

<a id="sym-397426"></a>

## FNiagaraFunctionViewModel::IsDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 194 · function

```
bool FNiagaraFunctionViewModel::IsDynamicInput() const
```

AST · строки 194–194

```
194 Возвращает bIsDynamicInput
```

<a id="sym-397427"></a>

## FNiagaraFunctionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 196 · prototype

```
void FNiagaraFunctionViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0390.md#sym-389136)

<a id="sym-397428"></a>

## FNiagaraFunctionViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 197 · prototype

```
void FNiagaraFunctionViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389139)

<a id="sym-397429"></a>

## FNiagaraFunctionViewModel::RefreshChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 198 · prototype

```
void FNiagaraFunctionViewModel::RefreshChildrenInputs(bool bClearCache=false)
```

[Разбор связанной реализации](symbols-0390.md#sym-389140)

<a id="sym-397430"></a>

## FNiagaraFunctionViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 200 · prototype

```
FString FNiagaraFunctionViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389133)

<a id="sym-397431"></a>

## FNiagaraFunctionViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 202 · prototype

```
FResultWithUserFeedback FNiagaraFunctionViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389134)

<a id="sym-397432"></a>

## FNiagaraFunctionViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 203 · function

```
FResultWithUserFeedback FNiagaraFunctionViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 203–203

```
203 Возвращает bIsForHierarchy == false
```

<a id="sym-397433"></a>

## FNiagaraFunctionViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 204 · function

```
bool FNiagaraFunctionViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-397434"></a>

## FNiagaraFunctionViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 205 · prototype

```
FResultWithUserFeedback FNiagaraFunctionViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel>,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0390.md#sym-389144)

<a id="sym-397435"></a>

## FNiagaraFunctionViewModel::IsExpandedByDefaultInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 207 · function

```
bool FNiagaraFunctionViewModel::IsExpandedByDefaultInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–207

```
207 Возвращает false
```

<a id="sym-397436"></a>

## FNiagaraFunctionViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 209 · function

```
bool FNiagaraFunctionViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–209

```
209 Возвращает true
```

<a id="sym-397437"></a>

## FNiagaraFunctionViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 210 · function

```
bool FNiagaraFunctionViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 210–210

```
210 Вызывает ClearCache()
210 Возвращает GetFunctionCallNode().IsValid()
```

<a id="sym-397438"></a>

## FNiagaraFunctionViewModel::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 212 · prototype

```
void FNiagaraFunctionViewModel::OnScriptApplied(UNiagaraScript * NiagaraScript,FGuid Guid)
```

[Разбор связанной реализации](symbols-0390.md#sym-389131)

<a id="sym-397439"></a>

## FNiagaraFunctionViewModel::ClearCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 214 · prototype

```
void FNiagaraFunctionViewModel::ClearCache() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389132)

<a id="sym-397440"></a>

## FNiagaraModuleInputViewModel::FNiagaraModuleInputViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 233 · function

```
FNiagaraModuleInputViewModel::FNiagaraModuleInputViewModel(UNiagaraHierarchyModuleInput * ModuleInput,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 233–234

```
234 Инициализирует — : FHierarchyItemViewModel(ModuleInput, InParent, ViewModel)
234 Пустое тело функции.
```

<a id="sym-397441"></a>

## FNiagaraModuleInputViewModel::GetInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 237 · prototype

```
TOptional<FInputData> FNiagaraModuleInputViewModel::GetInputData() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389149)

<a id="sym-397442"></a>

## FNiagaraModuleInputViewModel::GetSummaryInputNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 238 · prototype

```
FText FNiagaraModuleInputViewModel::GetSummaryInputNameOverride() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389158)

<a id="sym-397443"></a>

## FNiagaraModuleInputViewModel::GetModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 241 · prototype

```
TWeakObjectPtr<UNiagaraNodeFunctionCall> FNiagaraModuleInputViewModel::GetModuleNode() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389148)

<a id="sym-397444"></a>

## FNiagaraModuleInputViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 243 · prototype

```
FString FNiagaraModuleInputViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389152)

<a id="sym-397445"></a>

## FNiagaraModuleInputViewModel::GetSearchTerms

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 244 · prototype

```
TArray<FString> FNiagaraModuleInputViewModel::GetSearchTerms() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389153)

<a id="sym-397446"></a>

## FNiagaraModuleInputViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 246 · prototype

```
bool FNiagaraModuleInputViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389154)

<a id="sym-397447"></a>

## FNiagaraModuleInputViewModel::ClearCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 248 · prototype

```
void FNiagaraModuleInputViewModel::ClearCache() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389155)

<a id="sym-397448"></a>

## FNiagaraModuleInputViewModel::RefreshChildDynamicInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 250 · prototype

```
void FNiagaraModuleInputViewModel::RefreshChildDynamicInputs(bool bClearCache=false)
```

[Разбор связанной реализации](symbols-0390.md#sym-389156)

<a id="sym-397449"></a>

## FNiagaraModuleInputViewModel::IsExpandedByDefaultInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 252 · function

```
bool FNiagaraModuleInputViewModel::IsExpandedByDefaultInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–252

```
252 Возвращает false
```

<a id="sym-397450"></a>

## FNiagaraModuleInputViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 253 · prototype

```
FResultWithUserFeedback FNiagaraModuleInputViewModel::CanHaveChildren() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389150)

<a id="sym-397451"></a>

## FNiagaraModuleInputViewModel::CanContainInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 254 · prototype

```
FResultWithUserFeedback FNiagaraModuleInputViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

[Разбор связанной реализации](symbols-0390.md#sym-389151)

<a id="sym-397452"></a>

## FNiagaraModuleInputViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 255 · prototype

```
FResultWithUserFeedback FNiagaraModuleInputViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389159)

<a id="sym-397453"></a>

## FNiagaraModuleInputViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 256 · function

```
bool FNiagaraModuleInputViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 256–256

```
256 Возвращает true
```

<a id="sym-397454"></a>

## FNiagaraModuleInputViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 257 · function

```
bool FNiagaraModuleInputViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 257–257

```
257 Вызывает ClearCache()
257 Возвращает GetInputData().IsSet()
```

<a id="sym-397455"></a>

## FNiagaraModuleInputViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 258 · prototype

```
void FNiagaraModuleInputViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389160)

<a id="sym-397456"></a>

## FNiagaraModuleInputViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 260 · prototype

```
FResultWithUserFeedback FNiagaraModuleInputViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel>,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0390.md#sym-389145)

<a id="sym-397457"></a>

## FNiagaraModuleInputViewModel::PostAddFixup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 261 · prototype

```
void FNiagaraModuleInputViewModel::PostAddFixup()
```

[Разбор связанной реализации](symbols-0390.md#sym-389146)

<a id="sym-397458"></a>

## FNiagaraModuleInputViewModel::AppendDynamicContextMenuForSingleElement

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 263 · prototype

```
void FNiagaraModuleInputViewModel::AppendDynamicContextMenuForSingleElement(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0390.md#sym-389147)

<a id="sym-397459"></a>

## FNiagaraModuleInputViewModel::FindInputDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 265 · prototype

```
TOptional<FInputData> FNiagaraModuleInputViewModel::FindInputDataInternal() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389161)

<a id="sym-397460"></a>

## FNiagaraModuleInputViewModel::AddNativeChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 266 · prototype

```
void FNiagaraModuleInputViewModel::AddNativeChildrenInputs()
```

[Разбор связанной реализации](symbols-0390.md#sym-389162)

<a id="sym-397461"></a>

## FNiagaraModuleInputViewModel::CanAddNativeChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 267 · prototype

```
bool FNiagaraModuleInputViewModel::CanAddNativeChildrenInputs() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389164)

<a id="sym-397462"></a>

## FNiagaraModuleInputViewModel::GetNativeChildInputIdentities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 268 · prototype

```
TArray<FHierarchyElementIdentity> FNiagaraModuleInputViewModel::GetNativeChildInputIdentities() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389165)

<a id="sym-397463"></a>

## FNiagaraAssignmentInputViewModel::FNiagaraAssignmentInputViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 276 · function

```
FNiagaraAssignmentInputViewModel::FNiagaraAssignmentInputViewModel(UNiagaraHierarchyAssignmentInput * ModuleInput,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 276–277

```
277 Инициализирует — : FHierarchyItemViewModel(ModuleInput, InParent, ViewModel)
277 Пустое тело функции.
```

<a id="sym-397464"></a>

## FNiagaraAssignmentInputViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 279 · prototype

```
FResultWithUserFeedback FNiagaraAssignmentInputViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel>,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-0390.md#sym-389166)

<a id="sym-397465"></a>

## FNiagaraAssignmentInputViewModel::GetAssignmentNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 281 · prototype

```
TWeakObjectPtr<UNiagaraNodeAssignment> FNiagaraAssignmentInputViewModel::GetAssignmentNode() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389167)

<a id="sym-397466"></a>

## FNiagaraAssignmentInputViewModel::GetInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 282 · prototype

```
TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData> FNiagaraAssignmentInputViewModel::GetInputData() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389168)

<a id="sym-397467"></a>

## FNiagaraAssignmentInputViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 284 · function

```
FResultWithUserFeedback FNiagaraAssignmentInputViewModel::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–284

```
284 Возвращает false
```

<a id="sym-397468"></a>

## FNiagaraAssignmentInputViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 286 · prototype

```
FString FNiagaraAssignmentInputViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389169)

<a id="sym-397469"></a>

## FNiagaraAssignmentInputViewModel::GetSearchTerms

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 287 · prototype

```
TArray<FString> FNiagaraAssignmentInputViewModel::GetSearchTerms() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389170)

<a id="sym-397470"></a>

## FNiagaraAssignmentInputViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 289 · prototype

```
bool FNiagaraAssignmentInputViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389171)

<a id="sym-397471"></a>

## FNiagaraAssignmentInputViewModel::ClearCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 291 · prototype

```
void FNiagaraAssignmentInputViewModel::ClearCache() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389172)

<a id="sym-397472"></a>

## FNiagaraAssignmentInputViewModel::IsExpandedByDefaultInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 293 · function

```
bool FNiagaraAssignmentInputViewModel::IsExpandedByDefaultInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–293

```
293 Возвращает false
```

<a id="sym-397473"></a>

## FNiagaraAssignmentInputViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 294 · prototype

```
FResultWithUserFeedback FNiagaraAssignmentInputViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389173)

<a id="sym-397474"></a>

## FNiagaraAssignmentInputViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 295 · function

```
bool FNiagaraAssignmentInputViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 295–295

```
295 Возвращает true
```

<a id="sym-397475"></a>

## FNiagaraAssignmentInputViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 296 · function

```
bool FNiagaraAssignmentInputViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 296–296

```
296 Вызывает ClearCache()
296 Возвращает GetInputData().IsSet()
```

<a id="sym-397476"></a>

## FNiagaraAssignmentInputViewModel::FindInputDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 298 · prototype

```
TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData> FNiagaraAssignmentInputViewModel::FindInputDataInternal() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389174)

<a id="sym-397477"></a>

## FNiagaraHierarchySummaryCategoryViewModel::FNiagaraHierarchySummaryCategoryViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 307 · function

```
FNiagaraHierarchySummaryCategoryViewModel::FNiagaraHierarchySummaryCategoryViewModel(UHierarchyCategory * Category,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 307–308

```
308 Инициализирует — : FHierarchyCategoryViewModel(Category, InParent, ViewModel)
308 Пустое тело функции.
```

<a id="sym-397478"></a>

## FNiagaraHierarchySummaryCategoryViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 310 · prototype

```
bool FNiagaraHierarchySummaryCategoryViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389175)

<a id="sym-397479"></a>

## FNiagaraHierarchySummaryCategoryViewModel::IsExpandedByDefaultInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 313 · function

```
bool FNiagaraHierarchySummaryCategoryViewModel::IsExpandedByDefaultInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–313

```
313 Возвращает false
```

<a id="sym-397480"></a>

## FNiagaraHierarchySummaryCategoryViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 314 · prototype

```
FResultWithUserFeedback FNiagaraHierarchySummaryCategoryViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389176)

<a id="sym-397481"></a>

## FNiagaraHierarchyPropertyViewModel::FNiagaraHierarchyPropertyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 321 · function

```
FNiagaraHierarchyPropertyViewModel::FNiagaraHierarchyPropertyViewModel(UNiagaraHierarchyObjectProperty * ObjectProperty,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 321–322

```
322 Инициализирует — : FHierarchyItemViewModel(ObjectProperty, InParent, ViewModel)
322 Пустое тело функции.
```

<a id="sym-397482"></a>

## FNiagaraHierarchyPropertyViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 324 · prototype

```
FString FNiagaraHierarchyPropertyViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389215)

<a id="sym-397483"></a>

## FNiagaraHierarchyPropertyViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 326 · prototype

```
bool FNiagaraHierarchyPropertyViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389177)

<a id="sym-397484"></a>

## FNiagaraHierarchyPropertyViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 328 · function

```
bool FNiagaraHierarchyPropertyViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 328–328

```
328 Возвращает true
```

<a id="sym-397485"></a>

## FNiagaraHierarchyPropertyViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 329 · prototype

```
bool FNiagaraHierarchyPropertyViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389178)

<a id="sym-397486"></a>

## FNiagaraHierarchyPropertyViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 331 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyPropertyViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389179)

<a id="sym-397487"></a>

## FNiagaraHierarchyRendererViewModel::FNiagaraHierarchyRendererViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 338 · function

```
FNiagaraHierarchyRendererViewModel::FNiagaraHierarchyRendererViewModel(UNiagaraHierarchyRenderer * Renderer,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 338–339

```
339 Инициализирует — : FHierarchyItemViewModel(Renderer, InParent, ViewModel)
339 Пустое тело функции.
```

<a id="sym-397488"></a>

## FNiagaraHierarchyRendererViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 341 · prototype

```
FString FNiagaraHierarchyRendererViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389180)

<a id="sym-397489"></a>

## FNiagaraHierarchyRendererViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 342 · function

```
bool FNiagaraHierarchyRendererViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–342

```
342 Возвращает false
```

<a id="sym-397490"></a>

## FNiagaraHierarchyRendererViewModel::GetRendererProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 344 · prototype

```
UNiagaraRendererProperties * FNiagaraHierarchyRendererViewModel::GetRendererProperties() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389195)

<a id="sym-397491"></a>

## FNiagaraHierarchyRendererViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 346 · prototype

```
bool FNiagaraHierarchyRendererViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389181)

<a id="sym-397492"></a>

## FNiagaraHierarchyRendererViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 348 · prototype

```
void FNiagaraHierarchyRendererViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389182)

<a id="sym-397493"></a>

## FNiagaraHierarchyRendererViewModel::IsExpandedByDefaultInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 350 · function

```
bool FNiagaraHierarchyRendererViewModel::IsExpandedByDefaultInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–350

```
350 Возвращает false
```

<a id="sym-397494"></a>

## FNiagaraHierarchyRendererViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 352 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyRendererViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389184)

<a id="sym-397495"></a>

## FNiagaraHierarchyRendererViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 353 · function

```
FResultWithUserFeedback FNiagaraHierarchyRendererViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 353–353

```
353 Возвращает bIsForHierarchy == false
```

<a id="sym-397496"></a>

## FNiagaraHierarchyRendererViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 355 · function

```
bool FNiagaraHierarchyRendererViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 355–355

```
355 Возвращает true
```

<a id="sym-397497"></a>

## FNiagaraHierarchyRendererViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 356 · function

```
bool FNiagaraHierarchyRendererViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 356–356

```
356 Возвращает GetRendererProperties() != nullptr
```

<a id="sym-397498"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::FNiagaraHierarchyEmitterPropertiesViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 364 · function

```
FNiagaraHierarchyEmitterPropertiesViewModel::FNiagaraHierarchyEmitterPropertiesViewModel(UNiagaraHierarchyEmitterProperties * EmitterProperties,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 364–365

```
365 Инициализирует — : FHierarchyItemViewModel(EmitterProperties, InParent, ViewModel)
365 Пустое тело функции.
```

<a id="sym-397499"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 367 · prototype

```
FString FNiagaraHierarchyEmitterPropertiesViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389185)

<a id="sym-397500"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 368 · function

```
bool FNiagaraHierarchyEmitterPropertiesViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 368–368

```
368 Возвращает false
```

<a id="sym-397501"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 370 · prototype

```
bool FNiagaraHierarchyEmitterPropertiesViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389186)

<a id="sym-397502"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::IsExpandedByDefaultInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 372 · function

```
bool FNiagaraHierarchyEmitterPropertiesViewModel::IsExpandedByDefaultInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 372–372

```
372 Возвращает false
```

<a id="sym-397503"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 374 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyEmitterPropertiesViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389187)

<a id="sym-397504"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 375 · function

```
FResultWithUserFeedback FNiagaraHierarchyEmitterPropertiesViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 375–375

```
375 Возвращает bIsForHierarchy == false
```

<a id="sym-397505"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 377 · function

```
bool FNiagaraHierarchyEmitterPropertiesViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 377–377

```
377 Возвращает true
```

<a id="sym-397506"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 378 · function

```
bool FNiagaraHierarchyEmitterPropertiesViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–378

```
378 Возвращает true
```

<a id="sym-397507"></a>

## FNiagaraHierarchyEventHandlerViewModel::FNiagaraHierarchyEventHandlerViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 385 · function

```
FNiagaraHierarchyEventHandlerViewModel::FNiagaraHierarchyEventHandlerViewModel(UNiagaraHierarchyEventHandler * EventHandler,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 385–386

```
386 Инициализирует — : FHierarchyItemViewModel(EventHandler, InParent, ViewModel)
386 Пустое тело функции.
```

<a id="sym-397508"></a>

## FNiagaraHierarchyEventHandlerViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 388 · prototype

```
FString FNiagaraHierarchyEventHandlerViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389188)

<a id="sym-397509"></a>

## FNiagaraHierarchyEventHandlerViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 389 · function

```
bool FNiagaraHierarchyEventHandlerViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 389–389

```
389 Возвращает false
```

<a id="sym-397510"></a>

## FNiagaraHierarchyEventHandlerViewModel::GetEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 391 · prototype

```
FNiagaraEventScriptProperties * FNiagaraHierarchyEventHandlerViewModel::GetEventScriptProperties() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389189)

<a id="sym-397511"></a>

## FNiagaraHierarchyEventHandlerViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 393 · prototype

```
bool FNiagaraHierarchyEventHandlerViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389190)

<a id="sym-397512"></a>

## FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 395 · prototype

```
void FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389191)

<a id="sym-397513"></a>

## FNiagaraHierarchyEventHandlerViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 397 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyEventHandlerViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389194)

<a id="sym-397514"></a>

## FNiagaraHierarchyEventHandlerViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 398 · function

```
FResultWithUserFeedback FNiagaraHierarchyEventHandlerViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 398–398

```
398 Возвращает bIsForHierarchy == false
```

<a id="sym-397515"></a>

## FNiagaraHierarchyEventHandlerViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 400 · function

```
bool FNiagaraHierarchyEventHandlerViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 400–400

```
400 Возвращает true
```

<a id="sym-397516"></a>

## FNiagaraHierarchyEventHandlerViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 401 · function

```
bool FNiagaraHierarchyEventHandlerViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 401–401

```
401 Возвращает GetEventScriptProperties() != nullptr
```

<a id="sym-397517"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::FNiagaraHierarchyEventHandlerPropertiesViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 408 · function

```
FNiagaraHierarchyEventHandlerPropertiesViewModel::FNiagaraHierarchyEventHandlerPropertiesViewModel(UNiagaraHierarchyEventHandlerProperties * EventHandlerProperties,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 408–409

```
409 Инициализирует — : FHierarchyItemViewModel(EventHandlerProperties, InParent, ViewModel)
409 Пустое тело функции.
```

<a id="sym-397518"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 411 · prototype

```
FString FNiagaraHierarchyEventHandlerPropertiesViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389196)

<a id="sym-397519"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 412 · function

```
bool FNiagaraHierarchyEventHandlerPropertiesViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–412

```
412 Возвращает false
```

<a id="sym-397520"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::GetEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 414 · prototype

```
FNiagaraEventScriptProperties * FNiagaraHierarchyEventHandlerPropertiesViewModel::GetEventScriptProperties() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389197)

<a id="sym-397521"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 416 · prototype

```
bool FNiagaraHierarchyEventHandlerPropertiesViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389198)

<a id="sym-397522"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 418 · prototype

```
void FNiagaraHierarchyEventHandlerPropertiesViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389199)

<a id="sym-397523"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 420 · prototype

```
FResultWithUserFeedback FNiagaraHierarchyEventHandlerPropertiesViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389200)

<a id="sym-397524"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 421 · function

```
FResultWithUserFeedback FNiagaraHierarchyEventHandlerPropertiesViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 421–421

```
421 Возвращает bIsForHierarchy == false
```

<a id="sym-397525"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 423 · function

```
bool FNiagaraHierarchyEventHandlerPropertiesViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 423–423

```
423 Возвращает true
```

<a id="sym-397526"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 424 · function

```
bool FNiagaraHierarchyEventHandlerPropertiesViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 424–424

```
424 Возвращает GetEventScriptProperties() != nullptr
```

<a id="sym-397527"></a>

## FNiagaraHierarchySimStageViewModel::FNiagaraHierarchySimStageViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 431 · function

```
FNiagaraHierarchySimStageViewModel::FNiagaraHierarchySimStageViewModel(UNiagaraHierarchySimStage * SimStage,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 431–432

```
432 Инициализирует — : FHierarchyItemViewModel(SimStage, InParent, ViewModel)
432 Пустое тело функции.
```

<a id="sym-397528"></a>

## FNiagaraHierarchySimStageViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 434 · prototype

```
FString FNiagaraHierarchySimStageViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389201)

<a id="sym-397529"></a>

## FNiagaraHierarchySimStageViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 435 · function

```
bool FNiagaraHierarchySimStageViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 435–435

```
435 Возвращает false
```

<a id="sym-397530"></a>

## FNiagaraHierarchySimStageViewModel::GetSimStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 437 · prototype

```
UNiagaraSimulationStageBase * FNiagaraHierarchySimStageViewModel::GetSimStage() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389202)

<a id="sym-397531"></a>

## FNiagaraHierarchySimStageViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 439 · prototype

```
bool FNiagaraHierarchySimStageViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389203)

<a id="sym-397532"></a>

## FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 441 · prototype

```
void FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389204)

<a id="sym-397533"></a>

## FNiagaraHierarchySimStageViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 443 · prototype

```
FResultWithUserFeedback FNiagaraHierarchySimStageViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389207)

<a id="sym-397534"></a>

## FNiagaraHierarchySimStageViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 444 · function

```
FResultWithUserFeedback FNiagaraHierarchySimStageViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 444–444

```
444 Возвращает bIsForHierarchy == false
```

<a id="sym-397535"></a>

## FNiagaraHierarchySimStageViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 446 · function

```
bool FNiagaraHierarchySimStageViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 446–446

```
446 Возвращает true
```

<a id="sym-397536"></a>

## FNiagaraHierarchySimStageViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 447 · function

```
bool FNiagaraHierarchySimStageViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 447–447

```
447 Возвращает GetSimStage() != nullptr
```

<a id="sym-397537"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::FNiagaraHierarchySimStagePropertiesViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 454 · function

```
FNiagaraHierarchySimStagePropertiesViewModel::FNiagaraHierarchySimStagePropertiesViewModel(UNiagaraHierarchySimStageProperties * SimStage,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UNiagaraSummaryViewViewModel> ViewModel)
```

AST · строки 454–455

```
455 Инициализирует — : FHierarchyItemViewModel(SimStage, InParent, ViewModel)
455 Пустое тело функции.
```

<a id="sym-397538"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 457 · prototype

```
FString FNiagaraHierarchySimStagePropertiesViewModel::ToString() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389208)

<a id="sym-397539"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::CanRenameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 458 · function

```
bool FNiagaraHierarchySimStagePropertiesViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 458–458

```
458 Возвращает false
```

<a id="sym-397540"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::GetSimStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 460 · prototype

```
UNiagaraSimulationStageBase * FNiagaraHierarchySimStagePropertiesViewModel::GetSimStage() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389209)

<a id="sym-397541"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 462 · prototype

```
bool FNiagaraHierarchySimStagePropertiesViewModel::IsFromBaseEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389210)

<a id="sym-397542"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 464 · prototype

```
void FNiagaraHierarchySimStagePropertiesViewModel::RefreshChildrenDataInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389211)

<a id="sym-397543"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 466 · prototype

```
FResultWithUserFeedback FNiagaraHierarchySimStagePropertiesViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-0390.md#sym-389213)

<a id="sym-397544"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 467 · function

```
FResultWithUserFeedback FNiagaraHierarchySimStagePropertiesViewModel::CanHaveChildren() const
```

Результат определяет оператор == для левого операнда bIsForHierarchy и правого операнда false.

AST · строки 467–467

```
467 Возвращает bIsForHierarchy == false
```

<a id="sym-397545"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 469 · function

```
bool FNiagaraHierarchySimStagePropertiesViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–469

```
469 Возвращает true
```

<a id="sym-397546"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 470 · function

```
bool FNiagaraHierarchySimStagePropertiesViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 470–470

```
470 Возвращает GetSimStage() != nullptr
```

<a id="sym-397547"></a>

## FNiagaraHierarchyInputParameterHierarchyDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 478 · function

```
FNiagaraHierarchyInputParameterHierarchyDragDropOp::DRAG_DROP_OPERATOR_TYPE(FNiagaraInputParameterHierarchyDragDropOp,FHierarchyDragDropOp)
```

Границы Ctags · строки 478–480

```
480 Пустое тело функции.
```

<a id="sym-397548"></a>

## FNiagaraHierarchyInputParameterHierarchyDragDropOp::CreateCustomDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 482 · prototype

```
TSharedRef<SWidget> FNiagaraHierarchyInputParameterHierarchyDragDropOp::CreateCustomDecorator() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389214)

<a id="sym-397549"></a>

## SNiagaraHierarchyModule::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 487 · function

```
SNiagaraHierarchyModule::SLATE_BEGIN_ARGS(SNiagaraHierarchyModule)
```

AST · строки 487–488

```
488 Пустое тело функции.
```

<a id="sym-397550"></a>

## SNiagaraHierarchyModule::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 492 · prototype

```
void SNiagaraHierarchyModule::Construct(const FArguments & InArgs,TSharedPtr<struct FNiagaraFunctionViewModel> InModuleViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389235)

<a id="sym-397551"></a>

## SNiagaraHierarchyModule::GetModuleDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.h, строка 494 · prototype

```
FText SNiagaraHierarchyModule::GetModuleDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389236)

<a id="sym-397552"></a>

## UNiagaraHierarchyUserParameterRefreshContext::SetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 17 · function

```
void UNiagaraHierarchyUserParameterRefreshContext::SetSystem(UNiagaraSystem * InSystem)
```

Выполняет присваивание System из InSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–17

```
17 Записывает в System значение InSystem
```

<a id="sym-397553"></a>

## UNiagaraHierarchyUserParameterRefreshContext::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 18 · function

```
const UNiagaraSystem * UNiagaraHierarchyUserParameterRefreshContext::GetSystem() const
```

AST · строки 18–18

```
18 Возвращает System
```

<a id="sym-397554"></a>

## UNiagaraHierarchyUserParameter::UNiagaraHierarchyUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 30 · function

```
UNiagaraHierarchyUserParameter::UNiagaraHierarchyUserParameter()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-397555"></a>

## UNiagaraHierarchyUserParameter::~UNiagaraHierarchyUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 31 · prototype

```
UNiagaraHierarchyUserParameter::~UNiagaraHierarchyUserParameter()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397556"></a>

## UNiagaraHierarchyUserParameter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 33 · prototype

```
void UNiagaraHierarchyUserParameter::Initialize(UNiagaraScriptVariable & InUserParameterScriptVariable)
```

[Разбор связанной реализации](symbols-0390.md#sym-389237)

<a id="sym-397557"></a>

## UNiagaraHierarchyUserParameter::GetUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 35 · function

```
const FNiagaraVariable & UNiagaraHierarchyUserParameter::GetUserParameter() const
```

Границы Ctags · строки 35–35

```
35 Возвращает UserParameterScriptVariable->Variable
```

<a id="sym-397558"></a>

## UNiagaraHierarchyUserParameter::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 37 · function

```
FString UNiagaraHierarchyUserParameter::ToString() const
```

AST · строки 37–37

```
37 Возвращает GetUserParameter().GetName().ToString()
```

<a id="sym-397559"></a>

## UNiagaraHierarchyUserParameter::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 39 · function

```
const UNiagaraScriptVariable * UNiagaraHierarchyUserParameter::GetScriptVariable() const
```

AST · строки 39–39

```
39 Возвращает UserParameterScriptVariable
```

<a id="sym-397560"></a>

## FNiagaraHierarchyUserParameterViewModel::FNiagaraHierarchyUserParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 47 · function

```
FNiagaraHierarchyUserParameterViewModel::FNiagaraHierarchyUserParameterViewModel(UNiagaraHierarchyUserParameter * InItem,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 47–48

```
48 Инициализирует — : FHierarchyItemViewModel(InItem, InParent, InHierarchyViewModel)
48 Пустое тело функции.
```

<a id="sym-397561"></a>

## FNiagaraHierarchyUserParameterViewModel::GetObjectForEditing

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 51 · prototype

```
UObject * FNiagaraHierarchyUserParameterViewModel::GetObjectForEditing()
```

[Разбор связанной реализации](symbols-0390.md#sym-389238)

Комментарий исходника

```
For editing in the details panel we want to handle the script variable that is represented by the hierarchy item, not the hierarchy item itself.
```

<a id="sym-397562"></a>

## FNiagaraHierarchyUserParameterViewModel::AllowEditingInDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 53 · function

```
bool FNiagaraHierarchyUserParameterViewModel::AllowEditingInDetailsPanel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-397563"></a>

## FNiagaraHierarchyUserParameterViewModel::RepresentsExternalData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 55 · function

```
bool FNiagaraHierarchyUserParameterViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-397564"></a>

## FNiagaraHierarchyUserParameterViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 56 · prototype

```
bool FNiagaraHierarchyUserParameterViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389239)

<a id="sym-397565"></a>

## UNiagaraUserParametersHierarchyViewModel::UNiagaraUserParametersHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 64 · function

```
UNiagaraUserParametersHierarchyViewModel::UNiagaraUserParametersHierarchyViewModel()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-397566"></a>

## UNiagaraUserParametersHierarchyViewModel::~UNiagaraUserParametersHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 65 · prototype

```
UNiagaraUserParametersHierarchyViewModel::~UNiagaraUserParametersHierarchyViewModel()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397567"></a>

## UNiagaraUserParametersHierarchyViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 67 · prototype

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraUserParametersHierarchyViewModel::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389240)

<a id="sym-397568"></a>

## UNiagaraUserParametersHierarchyViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 69 · prototype

```
void UNiagaraUserParametersHierarchyViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389241)

<a id="sym-397569"></a>

## UNiagaraUserParametersHierarchyViewModel::GetHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 71 · prototype

```
UHierarchyRoot * UNiagaraUserParametersHierarchyViewModel::GetHierarchyRoot() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389244)

<a id="sym-397570"></a>

## UNiagaraUserParametersHierarchyViewModel::CreateCustomViewModelForElement

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 72 · prototype

```
TSharedPtr<FHierarchyElementViewModel> UNiagaraUserParametersHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * ItemBase,TSharedPtr<FHierarchyElementViewModel> Parent)
```

[Разбор связанной реализации](symbols-0390.md#sym-389245)

<a id="sym-397571"></a>

## UNiagaraUserParametersHierarchyViewModel::PrepareSourceItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 74 · prototype

```
void UNiagaraUserParametersHierarchyViewModel::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel>)
```

[Разбор связанной реализации](symbols-0390.md#sym-389246)

<a id="sym-397572"></a>

## UNiagaraUserParametersHierarchyViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 75 · prototype

```
void UNiagaraUserParametersHierarchyViewModel::SetupCommands()
```

[Разбор связанной реализации](symbols-0390.md#sym-389247)

<a id="sym-397573"></a>

## UNiagaraUserParametersHierarchyViewModel::CreateDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 77 · prototype

```
TSharedRef<FHierarchyDragDropOp> UNiagaraUserParametersHierarchyViewModel::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

[Разбор связанной реализации](symbols-0390.md#sym-389248)

<a id="sym-397574"></a>

## UNiagaraUserParametersHierarchyViewModel::SupportsDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 79 · function

```
bool UNiagaraUserParametersHierarchyViewModel::SupportsDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-397575"></a>

## UNiagaraUserParametersHierarchyViewModel::SupportsMultiEditInDetailsPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 80 · function

```
bool UNiagaraUserParametersHierarchyViewModel::SupportsMultiEditInDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-397576"></a>

## UNiagaraUserParametersHierarchyViewModel::GetInstanceCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 81 · prototype

```
TArray<TTuple<UClass *,FOnGetDetailCustomizationInstance>> UNiagaraUserParametersHierarchyViewModel::GetInstanceCustomizations()
```

[Разбор связанной реализации](symbols-0390.md#sym-389249)

<a id="sym-397577"></a>

## UNiagaraUserParametersHierarchyViewModel::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 83 · prototype

```
void UNiagaraUserParametersHierarchyViewModel::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0390.md#sym-389242)

<a id="sym-397578"></a>

## FNiagaraUserParameterHierarchyDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 91 · function

```
FNiagaraUserParameterHierarchyDragDropOp::DRAG_DROP_OPERATOR_TYPE(FNiagaraUserParameterHierarchyDragDropOp,FHierarchyDragDropOp)
```

Границы Ctags · строки 91–93

```
93 Пустое тело функции.
```

<a id="sym-397579"></a>

## FNiagaraUserParameterHierarchyDragDropOp::CreateCustomDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.h, строка 95 · prototype

```
TSharedRef<SWidget> FNiagaraUserParameterHierarchyDragDropOp::CreateCustomDecorator() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389243)

<a id="sym-397580"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FNiagaraCurveSelectionTreeNodeDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 22 · function

```
FNiagaraCurveSelectionTreeNodeDataId::FNiagaraCurveSelectionTreeNodeDataId()
```

AST · строки 22–25

```
23 Инициализирует — : Object(nullptr)
24 Пустое тело функции.
```

<a id="sym-397581"></a>

## FNiagaraCurveSelectionTreeNodeDataId::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 27 · prototype

```
bool FNiagaraCurveSelectionTreeNodeDataId::operator ==(const FNiagaraCurveSelectionTreeNodeDataId & Other) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389600)

<a id="sym-397582"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 33 · prototype

```
FNiagaraCurveSelectionTreeNodeDataId FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName(FName UniqueName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389601)

<a id="sym-397583"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FromGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 34 · prototype

```
FNiagaraCurveSelectionTreeNodeDataId FNiagaraCurveSelectionTreeNodeDataId::FromGuid(FGuid Guid)
```

[Разбор связанной реализации](symbols-0390.md#sym-389602)

<a id="sym-397584"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 35 · prototype

```
FNiagaraCurveSelectionTreeNodeDataId FNiagaraCurveSelectionTreeNodeDataId::FromObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0390.md#sym-389603)

<a id="sym-397585"></a>

## FNiagaraCurveSelectionTreeNode::FNiagaraCurveSelectionTreeNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 51 · prototype

```
FNiagaraCurveSelectionTreeNode::FNiagaraCurveSelectionTreeNode()
```

[Разбор связанной реализации](symbols-0390.md#sym-389604)

<a id="sym-397586"></a>

## FNiagaraCurveSelectionTreeNode::GetDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 53 · prototype

```
const FNiagaraCurveSelectionTreeNodeDataId & FNiagaraCurveSelectionTreeNode::GetDataId() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389606)

<a id="sym-397587"></a>

## FNiagaraCurveSelectionTreeNode::SetDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 55 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetDataId(const FNiagaraCurveSelectionTreeNodeDataId & InDataId)
```

[Разбор связанной реализации](symbols-0390.md#sym-389607)

<a id="sym-397588"></a>

## FNiagaraCurveSelectionTreeNode::GetNodeUniqueId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 57 · prototype

```
FGuid FNiagaraCurveSelectionTreeNode::GetNodeUniqueId() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389605)

<a id="sym-397589"></a>

## FNiagaraCurveSelectionTreeNode::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 59 · prototype

```
FText FNiagaraCurveSelectionTreeNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389608)

<a id="sym-397590"></a>

## FNiagaraCurveSelectionTreeNode::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 61 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetDisplayName(FText InDisplayName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389609)

<a id="sym-397591"></a>

## FNiagaraCurveSelectionTreeNode::GetSecondDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 63 · prototype

```
FText FNiagaraCurveSelectionTreeNode::GetSecondDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389610)

<a id="sym-397592"></a>

## FNiagaraCurveSelectionTreeNode::SetSecondDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 65 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetSecondDisplayName(FText InSecondDisplayName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389611)

<a id="sym-397593"></a>

## FNiagaraCurveSelectionTreeNode::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 67 · prototype

```
FText FNiagaraCurveSelectionTreeNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389612)

<a id="sym-397594"></a>

## FNiagaraCurveSelectionTreeNode::SetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 69 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetToolTipText(FText InToolTipText)
```

[Разбор связанной реализации](symbols-0390.md#sym-389613)

<a id="sym-397595"></a>

## FNiagaraCurveSelectionTreeNode::GetStyleMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 71 · prototype

```
ENiagaraCurveSelectionNodeStyleMode FNiagaraCurveSelectionTreeNode::GetStyleMode() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389614)

<a id="sym-397596"></a>

## FNiagaraCurveSelectionTreeNode::GetExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 73 · prototype

```
FName FNiagaraCurveSelectionTreeNode::GetExecutionCategory() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389615)

<a id="sym-397597"></a>

## FNiagaraCurveSelectionTreeNode::GetExecutionSubcategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 75 · prototype

```
FName FNiagaraCurveSelectionTreeNode::GetExecutionSubcategory() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389616)

<a id="sym-397598"></a>

## FNiagaraCurveSelectionTreeNode::GetIsParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 77 · prototype

```
bool FNiagaraCurveSelectionTreeNode::GetIsParameter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389617)

<a id="sym-397599"></a>

## FNiagaraCurveSelectionTreeNode::SetStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 79 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetStyle(ENiagaraCurveSelectionNodeStyleMode InStyleMode,FName InExecutionCategory,FName InExecutionSubcategory,bool bInIsParameter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389618)

<a id="sym-397600"></a>

## FNiagaraCurveSelectionTreeNode::GetParent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 81 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> FNiagaraCurveSelectionTreeNode::GetParent() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389619)

<a id="sym-397601"></a>

## FNiagaraCurveSelectionTreeNode::SetParent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 84 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetParent(TSharedPtr<FNiagaraCurveSelectionTreeNode> InParent)
```

[Разбор связанной реализации](symbols-0390.md#sym-389620)

<a id="sym-397602"></a>

## FNiagaraCurveSelectionTreeNode::GetChildNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 87 · prototype

```
const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & FNiagaraCurveSelectionTreeNode::GetChildNodes() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389621)

<a id="sym-397603"></a>

## FNiagaraCurveSelectionTreeNode::SetChildNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 89 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetChildNodes(const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> InChildNodes)
```

[Разбор связанной реализации](symbols-0390.md#sym-389622)

<a id="sym-397604"></a>

## FNiagaraCurveSelectionTreeNode::FindNodeWithDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 91 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & Nodes,FNiagaraCurveSelectionTreeNodeDataId DataId)
```

[Разбор связанной реализации](symbols-0390.md#sym-389623)

<a id="sym-397605"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 93 · prototype

```
TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> FNiagaraCurveSelectionTreeNode::GetCurveDataInterface() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389625)

<a id="sym-397606"></a>

## FNiagaraCurveSelectionTreeNode::GetCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 95 · prototype

```
FRichCurve * FNiagaraCurveSelectionTreeNode::GetCurve() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389626)

<a id="sym-397607"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 97 · prototype

```
FName FNiagaraCurveSelectionTreeNode::GetCurveName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389627)

<a id="sym-397608"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 99 · prototype

```
FLinearColor FNiagaraCurveSelectionTreeNode::GetCurveColor() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389628)

<a id="sym-397609"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveIsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 101 · prototype

```
bool FNiagaraCurveSelectionTreeNode::GetCurveIsReadOnly() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389629)

<a id="sym-397610"></a>

## FNiagaraCurveSelectionTreeNode::SetCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 103 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetCurveDataInterface(UNiagaraDataInterfaceCurveBase * InCurveDataInterface)
```

[Разбор связанной реализации](symbols-0390.md#sym-389630)

<a id="sym-397611"></a>

## FNiagaraCurveSelectionTreeNode::SetPlaceholderDataInterfaceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 105 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetPlaceholderDataInterfaceHandle(TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle> InPlaceholderDataInterfaceHandle)
```

[Разбор связанной реализации](symbols-0390.md#sym-389631)

<a id="sym-397612"></a>

## FNiagaraCurveSelectionTreeNode::SetCurveData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 107 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetCurveData(UNiagaraDataInterfaceCurveBase * InCurveDataInterface,FRichCurve * InCurve,FName InCurveName,FLinearColor InCurveColor)
```

[Разбор связанной реализации](symbols-0390.md#sym-389632)

<a id="sym-397613"></a>

## FNiagaraCurveSelectionTreeNode::GetDisplayedObjectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 109 · prototype

```
const TOptional<FObjectKey> & FNiagaraCurveSelectionTreeNode::GetDisplayedObjectKey() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389633)

<a id="sym-397614"></a>

## FNiagaraCurveSelectionTreeNode::SetDisplayedObjectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 111 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetDisplayedObjectKey(FObjectKey InDisplayedObjectKey)
```

[Разбор связанной реализации](symbols-0390.md#sym-389634)

<a id="sym-397615"></a>

## FNiagaraCurveSelectionTreeNode::GetShowInTree

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 113 · prototype

```
bool FNiagaraCurveSelectionTreeNode::GetShowInTree() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389636)

<a id="sym-397616"></a>

## FNiagaraCurveSelectionTreeNode::SetShowInTree

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 115 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetShowInTree(bool bInShouldShowInTree)
```

[Разбор связанной реализации](symbols-0390.md#sym-389637)

<a id="sym-397617"></a>

## FNiagaraCurveSelectionTreeNode::GetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 117 · prototype

```
bool FNiagaraCurveSelectionTreeNode::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389638)

<a id="sym-397618"></a>

## FNiagaraCurveSelectionTreeNode::SetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 119 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetIsExpanded(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0390.md#sym-389639)

<a id="sym-397619"></a>

## FNiagaraCurveSelectionTreeNode::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 121 · prototype

```
bool FNiagaraCurveSelectionTreeNode::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389640)

<a id="sym-397620"></a>

## FNiagaraCurveSelectionTreeNode::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 123 · prototype

```
void FNiagaraCurveSelectionTreeNode::SetIsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0390.md#sym-389641)

<a id="sym-397621"></a>

## FNiagaraCurveSelectionTreeNode::GetIsEnabledAndParentIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 125 · prototype

```
bool FNiagaraCurveSelectionTreeNode::GetIsEnabledAndParentIsEnabled() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389642)

<a id="sym-397622"></a>

## FNiagaraCurveSelectionTreeNode::GetSortIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 127 · prototype

```
const TArray<int32> & FNiagaraCurveSelectionTreeNode::GetSortIndices() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389643)

<a id="sym-397623"></a>

## FNiagaraCurveSelectionTreeNode::UpdateSortIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 129 · prototype

```
void FNiagaraCurveSelectionTreeNode::UpdateSortIndices(int32 Index)
```

[Разбор связанной реализации](symbols-0390.md#sym-389644)

<a id="sym-397624"></a>

## FNiagaraCurveSelectionTreeNode::ResetCachedEnabledState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 131 · prototype

```
void FNiagaraCurveSelectionTreeNode::ResetCachedEnabledState()
```

[Разбор связанной реализации](symbols-0390.md#sym-389645)

<a id="sym-397625"></a>

## FNiagaraCurveSelectionTreeNode::GetOnCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 133 · prototype

```
FSimpleMulticastDelegate & FNiagaraCurveSelectionTreeNode::GetOnCurveChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389635)

<a id="sym-397626"></a>

## FNiagaraCurveSelectionTreeNode::NotifyCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 135 · prototype

```
void FNiagaraCurveSelectionTreeNode::NotifyCurveChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389646)

<a id="sym-397627"></a>

## UNiagaraCurveSelectionViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 173 · prototype

```
UNiagaraCurveSelectionViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRequestSelectNode,FGuid)
```

Явное объявление · строки 173–173

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestSelectNode,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397628"></a>

## UNiagaraCurveSelectionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 176 · prototype

```
void UNiagaraCurveSelectionViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389647)

<a id="sym-397629"></a>

## UNiagaraCurveSelectionViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 178 · prototype

```
void UNiagaraCurveSelectionViewModel::Finalize()
```

[Разбор связанной реализации](symbols-0390.md#sym-389648)

<a id="sym-397630"></a>

## UNiagaraCurveSelectionViewModel::GetRootNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 180 · prototype

```
const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & UNiagaraCurveSelectionViewModel::GetRootNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389649)

<a id="sym-397631"></a>

## UNiagaraCurveSelectionViewModel::FocusAndSelectCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 182 · prototype

```
void UNiagaraCurveSelectionViewModel::FocusAndSelectCurveDataInterface(UNiagaraDataInterfaceCurveBase & CurveDataInterface)
```

[Разбор связанной реализации](symbols-0390.md#sym-389650)

<a id="sym-397632"></a>

## UNiagaraCurveSelectionViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 184 · prototype

```
void UNiagaraCurveSelectionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-0390.md#sym-389657)

<a id="sym-397633"></a>

## UNiagaraCurveSelectionViewModel::RefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 186 · prototype

```
void UNiagaraCurveSelectionViewModel::RefreshDeferred()
```

[Разбор связанной реализации](symbols-0390.md#sym-389658)

<a id="sym-397634"></a>

## UNiagaraCurveSelectionViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 188 · prototype

```
void UNiagaraCurveSelectionViewModel::Tick()
```

[Разбор связанной реализации](symbols-0390.md#sym-389659)

<a id="sym-397635"></a>

## UNiagaraCurveSelectionViewModel::OnRefreshed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 190 · prototype

```
FSimpleMulticastDelegate & UNiagaraCurveSelectionViewModel::OnRefreshed()
```

[Разбор связанной реализации](symbols-0390.md#sym-389660)

<a id="sym-397636"></a>

## UNiagaraCurveSelectionViewModel::OnRequestSelectNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 192 · prototype

```
FOnRequestSelectNode & UNiagaraCurveSelectionViewModel::OnRequestSelectNode()
```

[Разбор связанной реализации](symbols-0390.md#sym-389661)

<a id="sym-397637"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 195 · prototype

```
TSharedRef<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForCurveDataInterface(const FNiagaraCurveSelectionTreeNodeDataId & DataId,UNiagaraDataInterfaceCurveBase & CurveDataInterface,bool bIsParameter) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389651)

<a id="sym-397638"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 197 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForUserParameters(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraSystem & System) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389652)

<a id="sym-397639"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 199 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForFunction(const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraNodeFunctionCall & FunctionCallNode,UNiagaraStackEditorData & StackEditorData,FName ExecutionCategory,FName ExecutionSubCategory,FName InputName,bool bIsParameterDynamicInput,FCompileConstantResolver & ConstantResolver,FGuid & OwningEmitterHandleId) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389653)

<a id="sym-397640"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 206 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForScript(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraScript & Script,FString ScriptDisplayName,UNiagaraStackEditorData & StackEditorData,FName ExecutionCategory,FName ExecutionSubcategory,const FNiagaraEmitterHandle * OwningEmitterHandle) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389654)

<a id="sym-397641"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 212 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForSystem(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraSystem & System) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389655)

<a id="sym-397642"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 214 · prototype

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForEmitter(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,const FNiagaraEmitterHandle & EmitterHandle) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389656)

<a id="sym-397643"></a>

## UNiagaraCurveSelectionViewModel::DataInterfaceCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 216 · prototype

```
void UNiagaraCurveSelectionViewModel::DataInterfaceCurveChanged(TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> ChangedCurveDataInterfaceWeak) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389662)

<a id="sym-397644"></a>

## UNiagaraCurveSelectionViewModel::StackEditorDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 218 · prototype

```
void UNiagaraCurveSelectionViewModel::StackEditorDataChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389663)

<a id="sym-397645"></a>

## UNiagaraCurveSelectionViewModel::UserParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraCurveSelectionViewModel.h, строка 220 · prototype

```
void UNiagaraCurveSelectionViewModel::UserParametersChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389664)

<a id="sym-397646"></a>

## FNiagaraEmitterHandleViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 25 · prototype

```
FNiagaraEmitterHandleViewModel::DECLARE_MULTICAST_DELEGATE(FOnPropertyChanged)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-397647"></a>

## FNiagaraEmitterHandleViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 26 · prototype

```
FNiagaraEmitterHandleViewModel::DECLARE_MULTICAST_DELEGATE(FOnNameChanged)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNameChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-397648"></a>

## FNiagaraEmitterHandleViewModel::FNiagaraEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 29 · prototype

```
FNiagaraEmitterHandleViewModel::FNiagaraEmitterHandleViewModel(bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0390.md#sym-389665)

Комментарий исходника

```
Creates a new emitter editor view model.  This must be initialized before it can be used.
```

<a id="sym-397649"></a>

## FNiagaraEmitterHandleViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 34 · prototype

```
void FNiagaraEmitterHandleViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InOwningSystemViewModel,int32 InEmitterHandleIndex,TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

[Разбор связанной реализации](symbols-0390.md#sym-389673)

Комментарий исходника

```
Initializes the emitter editor view model with the supplied emitter handle and simulation.
```

<a id="sym-397650"></a>

## FNiagaraEmitterHandleViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 37 · prototype

```
bool FNiagaraEmitterHandleViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389666)

Комментарий исходника

```
Returns whether or not this view model represents a valid emitter handle.
```

<a id="sym-397651"></a>

## FNiagaraEmitterHandleViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 40 · prototype

```
void FNiagaraEmitterHandleViewModel::Reset()
```

[Разбор связанной реализации](symbols-0390.md#sym-389674)

Комментарий исходника

```
Resets the data in the view model.
```

<a id="sym-397652"></a>

## FNiagaraEmitterHandleViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 43 · prototype

```
void FNiagaraEmitterHandleViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0390.md#sym-389675)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-397653"></a>

## FNiagaraEmitterHandleViewModel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 44 · function

```
FString FNiagaraEmitterHandleViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNiagaraEmitterHandleViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает TEXT("FNiagaraEmitterHandleViewModel")
```

<a id="sym-397654"></a>

## FNiagaraEmitterHandleViewModel::SetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 50 · prototype

```
void FNiagaraEmitterHandleViewModel::SetSimulation(TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

[Разбор связанной реализации](symbols-0390.md#sym-389676)

Комментарий исходника

```
Sets the simulation for the emitter this handle references.
```

<a id="sym-397655"></a>

## FNiagaraEmitterHandleViewModel::GetId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 53 · prototype

```
FGuid FNiagaraEmitterHandleViewModel::GetId() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389677)

Комментарий исходника

```
Gets the id of the emitter handle.
```

<a id="sym-397656"></a>

## FNiagaraEmitterHandleViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 56 · prototype

```
FName FNiagaraEmitterHandleViewModel::GetName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389681)

Комментарий исходника

```
Gets the name of the emitter handle.
```

<a id="sym-397657"></a>

## FNiagaraEmitterHandleViewModel::SetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 59 · prototype

```
void FNiagaraEmitterHandleViewModel::SetName(FName InName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389682)

Комментарий исходника

```
Sets the name of the emitter handle.
```

<a id="sym-397658"></a>

## FNiagaraEmitterHandleViewModel::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 62 · prototype

```
FText FNiagaraEmitterHandleViewModel::GetNameText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389683)

Комментарий исходника

```
Gets the text representation of the emitter handle name.
```

<a id="sym-397659"></a>

## FNiagaraEmitterHandleViewModel::CanRenameEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 65 · prototype

```
bool FNiagaraEmitterHandleViewModel::CanRenameEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389684)

Комментарий исходника

```
Gets whether or not this emitter can be renamed.
```

<a id="sym-397660"></a>

## FNiagaraEmitterHandleViewModel::OnNameTextComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 68 · prototype

```
void FNiagaraEmitterHandleViewModel::OnNameTextComitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0390.md#sym-389685)

Комментарий исходника

```
Called when the contents of the name text control is committed.
```

<a id="sym-397661"></a>

## FNiagaraEmitterHandleViewModel::VerifyNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 71 · prototype

```
bool FNiagaraEmitterHandleViewModel::VerifyNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0390.md#sym-389686)

Комментарий исходника

```
Prevent invalid name being set on emitter.
```

<a id="sym-397662"></a>

## FNiagaraEmitterHandleViewModel::GetErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 74 · prototype

```
FText FNiagaraEmitterHandleViewModel::GetErrorText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389678)

Комментарий исходника

```
Called to get the error state of the emitter handle.
```

<a id="sym-397663"></a>

## FNiagaraEmitterHandleViewModel::GetErrorTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 75 · prototype

```
EVisibility FNiagaraEmitterHandleViewModel::GetErrorTextVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389680)

<a id="sym-397664"></a>

## FNiagaraEmitterHandleViewModel::GetErrorTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 76 · prototype

```
FSlateColor FNiagaraEmitterHandleViewModel::GetErrorTextColor() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389679)

<a id="sym-397665"></a>

## FNiagaraEmitterHandleViewModel::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 79 · prototype

```
bool FNiagaraEmitterHandleViewModel::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389687)

Комментарий исходника

```
Gets whether or not this emitter handle is enabled.
```

<a id="sym-397666"></a>

## FNiagaraEmitterHandleViewModel::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 83 · prototype

```
bool FNiagaraEmitterHandleViewModel::SetIsEnabled(bool bInIsEnabled,bool bRequestRecompile=true)
```

[Разбор связанной реализации](symbols-0390.md#sym-389688)

Комментарий исходника

```
Sets whether or not this emitter handle is enabled. Returns true if state was changed.
Requests a recompile by default. Useful to turn off for batch operations.
```

<a id="sym-397667"></a>

## FNiagaraEmitterHandleViewModel::GetIsIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 86 · prototype

```
bool FNiagaraEmitterHandleViewModel::GetIsIsolated() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389689)

Комментарий исходника

```
Gets whether or not the emitter for this handle has been isolated in the UI.
```

<a id="sym-397668"></a>

## FNiagaraEmitterHandleViewModel::SetIsIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 89 · prototype

```
void FNiagaraEmitterHandleViewModel::SetIsIsolated(bool InIsIsolated)
```

[Разбор связанной реализации](symbols-0390.md#sym-389690)

Комментарий исходника

```
Sets whether or not this emitter is isolated. May affect other emitters in the system.
```

<a id="sym-397669"></a>

## FNiagaraEmitterHandleViewModel::ToggleIsIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 91 · prototype

```
void FNiagaraEmitterHandleViewModel::ToggleIsIsolated()
```

[Разбор связанной реализации](symbols-0390.md#sym-389691)

<a id="sym-397670"></a>

## FNiagaraEmitterHandleViewModel::RequestCaptureThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 93 · prototype

```
void FNiagaraEmitterHandleViewModel::RequestCaptureThumbnail()
```

[Разбор связанной реализации](symbols-0390.md#sym-389692)

<a id="sym-397671"></a>

## FNiagaraEmitterHandleViewModel::GetIsEnabledCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 96 · prototype

```
ECheckBoxState FNiagaraEmitterHandleViewModel::GetIsEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389694)

Комментарий исходника

```
Gets the check state for the is enabled check box.
```

<a id="sym-397672"></a>

## FNiagaraEmitterHandleViewModel::OnIsEnabledCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 99 · prototype

```
void FNiagaraEmitterHandleViewModel::OnIsEnabledCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0390.md#sym-389695)

Комментарий исходника

```
Called when the check state of the enabled check box changes.
```

<a id="sym-397673"></a>

## FNiagaraEmitterHandleViewModel::GetEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 102 · prototype

```
FNiagaraEmitterHandle * FNiagaraEmitterHandleViewModel::GetEmitterHandle()
```

[Разбор связанной реализации](symbols-0390.md#sym-389696)

Комментарий исходника

```
Gets the emitter handled being view and edited by this view model.
```

<a id="sym-397674"></a>

## FNiagaraEmitterHandleViewModel::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 105 · prototype

```
TSharedRef<FNiagaraEmitterViewModel> FNiagaraEmitterHandleViewModel::GetEmitterViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389697)

Комментарий исходника

```
Gets the view model for the emitter this handle references.
```

<a id="sym-397675"></a>

## FNiagaraEmitterHandleViewModel::GetEmitterStackViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 108 · prototype

```
UNiagaraStackViewModel * FNiagaraEmitterHandleViewModel::GetEmitterStackViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389698)

Комментарий исходника

```
Gets the stack view model which represents the emitter pointed to by this handle.
```

<a id="sym-397676"></a>

## FNiagaraEmitterHandleViewModel::GetOwningSystemEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 111 · prototype

```
ENiagaraSystemViewModelEditMode FNiagaraEmitterHandleViewModel::GetOwningSystemEditMode() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389693)

Комментарий исходника

```
Gets the current edit mode of the emitter's owning system.
```

<a id="sym-397677"></a>

## FNiagaraEmitterHandleViewModel::GetIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 114 · prototype

```
bool FNiagaraEmitterHandleViewModel::GetIsRenamePending() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389699)

Комментарий исходника

```
Gets whether or not this emitter handle has a rename pending.
```

<a id="sym-397678"></a>

## FNiagaraEmitterHandleViewModel::SetIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 117 · prototype

```
void FNiagaraEmitterHandleViewModel::SetIsRenamePending(bool bInIsRenamePending)
```

[Разбор связанной реализации](symbols-0390.md#sym-389700)

Комментарий исходника

```
Sets whether or not this emitter handle has a rename pending.
```

<a id="sym-397679"></a>

## FNiagaraEmitterHandleViewModel::RequestEmitterSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 119 · prototype

```
void FNiagaraEmitterHandleViewModel::RequestEmitterSelection(bool bClearSelection)
```

[Разбор связанной реализации](symbols-0390.md#sym-389701)

<a id="sym-397680"></a>

## FNiagaraEmitterHandleViewModel::OnPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 122 · prototype

```
FOnPropertyChanged & FNiagaraEmitterHandleViewModel::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389703)

Комментарий исходника

```
Gets a multicast delegate which is called any time a property on the handle changes.
```

<a id="sym-397681"></a>

## FNiagaraEmitterHandleViewModel::OnNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 125 · prototype

```
FOnNameChanged & FNiagaraEmitterHandleViewModel::OnNameChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389704)

Комментарий исходника

```
Gets a multicast delegate which is called any time this handle is renamed.
```

<a id="sym-397682"></a>

## FNiagaraEmitterHandleViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 127 · prototype

```
void FNiagaraEmitterHandleViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0390.md#sym-389667)

<a id="sym-397683"></a>

## FNiagaraEmitterHandleViewModel::GetRendererEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 128 · prototype

```
void FNiagaraEmitterHandleViewModel::GetRendererEntries(TArray<UNiagaraStackEntry * > & InRenderingEntries)
```

[Разбор связанной реализации](symbols-0390.md#sym-389668)

<a id="sym-397684"></a>

## FNiagaraEmitterHandleViewModel::GetOwningSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 129 · prototype

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraEmitterHandleViewModel::GetOwningSystemViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389669)

<a id="sym-397685"></a>

## FNiagaraEmitterHandleViewModel::AddMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 132 · prototype

```
FGuid FNiagaraEmitterHandleViewModel::AddMessage(UNiagaraMessageData * NewMessage,const FGuid & InNewGuid=FGuid ()) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389670)

Комментарий исходника

```
Add a serialized message to the Emitter this viewmodel is managing. Returns a key to the new message.
```

<a id="sym-397686"></a>

## FNiagaraEmitterHandleViewModel::RemoveMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 135 · prototype

```
void FNiagaraEmitterHandleViewModel::RemoveMessage(const FGuid & MessageKey) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389671)

Комментарий исходника

```
Remove a serialized message from the Emitter this viewmodel is managing.
```

<a id="sym-397687"></a>

## FNiagaraEmitterHandleViewModel::BeginDebugEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterHandleViewModel.h, строка 137 · prototype

```
void FNiagaraEmitterHandleViewModel::BeginDebugEmitter()
```

[Разбор связанной реализации](symbols-0390.md#sym-389702)

<a id="sym-397688"></a>

## FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 40 · prototype

```
FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE(FOnEmitterChanged)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEmitterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-397689"></a>

## FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 41 · prototype

```
FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE(FOnPropertyChanged)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-397690"></a>

## FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 42 · prototype

```
FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnScriptCompiled,UNiagaraScript *,const FGuid &)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptCompiled,UNiagaraScript *,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-397691"></a>

## FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 43 · prototype

```
FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE(FOnParentRemoved)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParentRemoved). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-397692"></a>

## FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 44 · prototype

```
FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnScriptGraphChanged,const FEdGraphEditAction &,const UNiagaraScript &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptGraphChanged,const FEdGraphEditAction &,const UNiagaraScript &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-397693"></a>

## FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 45 · prototype

```
FNiagaraEmitterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnScriptParameterStoreChanged,const FNiagaraParameterStore &,const UNiagaraScript &)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptParameterStoreChanged,const FNiagaraParameterStore &,const UNiagaraScript &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-397694"></a>

## FNiagaraEmitterViewModel::FNiagaraEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 50 · prototype

```
FNiagaraEmitterViewModel::FNiagaraEmitterViewModel(bool bInIsForDataProcessingOnly)
```

[Разбор связанной реализации](symbols-0390.md#sym-389705)

Комментарий исходника

```
Creates a new emitter editor view model.  It must be initialized before use.
```

<a id="sym-397695"></a>

## FNiagaraEmitterViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 54 · prototype

```
bool FNiagaraEmitterViewModel::Initialize(const FVersionedNiagaraEmitter & InEmitter,TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

[Разбор связанной реализации](symbols-0390.md#sym-389707)

Комментарий исходника

```
Initialize this view model with an emitter and simulation.
```

<a id="sym-397696"></a>

## FNiagaraEmitterViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 57 · prototype

```
void FNiagaraEmitterViewModel::Reset()
```

[Разбор связанной реализации](symbols-0390.md#sym-389708)

Комментарий исходника

```
Resets this view model to initial conditions.
```

<a id="sym-397697"></a>

## FNiagaraEmitterViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 61 · prototype

```
INiagaraParameterDefinitionsSubscriber * FNiagaraEmitterViewModel::GetParameterDefinitionsSubscriber()
```

[Разбор связанной реализации](symbols-0390.md#sym-389709)

<a id="sym-397698"></a>

## FNiagaraEmitterViewModel::GetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 66 · prototype

```
TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> FNiagaraEmitterViewModel::GetSimulation() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389712)

Комментарий исходника

```
Gets the currently assigned simulation if there is one.
```

<a id="sym-397699"></a>

## FNiagaraEmitterViewModel::SetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 69 · prototype

```
void FNiagaraEmitterViewModel::SetSimulation(TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

[Разбор связанной реализации](symbols-0390.md#sym-389713)

Комментарий исходника

```
Sets the current simulation for the emitter.
```

<a id="sym-397700"></a>

## FNiagaraEmitterViewModel::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 72 · prototype

```
FVersionedNiagaraEmitter FNiagaraEmitterViewModel::GetEmitter()
```

[Разбор связанной реализации](symbols-0390.md#sym-389714)

Комментарий исходника

```
Gets the emitter represented by this view model.
```

<a id="sym-397701"></a>

## FNiagaraEmitterViewModel::HasParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 75 · prototype

```
bool FNiagaraEmitterViewModel::HasParentEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389715)

Комментарий исходника

```
Gets whether or not this emitter has a parent emitter.
```

<a id="sym-397702"></a>

## FNiagaraEmitterViewModel::GetParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 78 · prototype

```
FVersionedNiagaraEmitter FNiagaraEmitterViewModel::GetParentEmitter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389716)

Комментарий исходника

```
Gets the parent emitter for the emitter represented by this view model, if it has one.
```

<a id="sym-397703"></a>

## FNiagaraEmitterViewModel::GetParentNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 81 · prototype

```
FText FNiagaraEmitterViewModel::GetParentNameText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389717)

Комментарий исходника

```
Gets the text representation of the parent emitter name.
```

<a id="sym-397704"></a>

## FNiagaraEmitterViewModel::GetParentPathNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 84 · prototype

```
FText FNiagaraEmitterViewModel::GetParentPathNameText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389718)

Комментарий исходника

```
Gets the text representation of the parent emitter path.
```

<a id="sym-397705"></a>

## FNiagaraEmitterViewModel::CreateNewParentWindow

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 86 · prototype

```
void FNiagaraEmitterViewModel::CreateNewParentWindow(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389719)

<a id="sym-397706"></a>

## FNiagaraEmitterViewModel::UpdateParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 87 · prototype

```
void FNiagaraEmitterViewModel::UpdateParentEmitter(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod,TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389720)

<a id="sym-397707"></a>

## FNiagaraEmitterViewModel::RemoveParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 90 · prototype

```
void FNiagaraEmitterViewModel::RemoveParentEmitter()
```

[Разбор связанной реализации](symbols-0390.md#sym-389721)

Комментарий исходника

```
Removes the parent emitter from this emitter.
```

<a id="sym-397708"></a>

## FNiagaraEmitterViewModel::GetStatsText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 94 · prototype

```
FText FNiagaraEmitterViewModel::GetStatsText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389722)

Комментарий исходника

```
~ TODO: Instead of a single string here, we should probably have separate controls with tooltips etc.
```

<a id="sym-397709"></a>

## FNiagaraEmitterViewModel::GetSharedScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 97 · prototype

```
TSharedRef<FNiagaraScriptViewModel> FNiagaraEmitterViewModel::GetSharedScriptViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389723)

Комментарий исходника

```
Geta a view model for the update/spawn Script.
```

<a id="sym-397710"></a>

## FNiagaraEmitterViewModel::GetSummaryHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 99 · prototype

```
UNiagaraSummaryViewViewModel * FNiagaraEmitterViewModel::GetSummaryHierarchyViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389724)

<a id="sym-397711"></a>

## FNiagaraEmitterViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 102 · prototype

```
ENiagaraScriptCompileStatus FNiagaraEmitterViewModel::GetLatestCompileStatus()
```

[Разбор связанной реализации](symbols-0390.md#sym-389731)

Комментарий исходника

```
Get the latest status of this view-model's script compilation.
```

<a id="sym-397712"></a>

## FNiagaraEmitterViewModel::OnEmitterChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 105 · prototype

```
FOnEmitterChanged & FNiagaraEmitterViewModel::OnEmitterChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389732)

Комментарий исходника

```
Gets a multicast delegate which is called when the emitter for this view model changes to a different emitter.
```

<a id="sym-397713"></a>

## FNiagaraEmitterViewModel::OnPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 108 · prototype

```
FOnPropertyChanged & FNiagaraEmitterViewModel::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389733)

Комментарий исходника

```
Gets a delegate which is called when a property on the emitter changes.
```

<a id="sym-397714"></a>

## FNiagaraEmitterViewModel::OnScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 111 · prototype

```
FOnScriptCompiled & FNiagaraEmitterViewModel::OnScriptCompiled()
```

[Разбор связанной реализации](symbols-0390.md#sym-389734)

Комментарий исходника

```
Gets a delegate which is called when the shared script is compiled.
```

<a id="sym-397715"></a>

## FNiagaraEmitterViewModel::OnParentRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 114 · prototype

```
FOnParentRemoved & FNiagaraEmitterViewModel::OnParentRemoved()
```

[Разбор связанной реализации](symbols-0390.md#sym-389735)

Комментарий исходника

```
Gets a delegate which is called when this emitters parent is removed.
```

<a id="sym-397716"></a>

## FNiagaraEmitterViewModel::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 117 · prototype

```
FOnScriptGraphChanged & FNiagaraEmitterViewModel::OnScriptGraphChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389736)

Комментарий исходника

```
Gets a multicast delegate which is called any time a graph on a script owned by this emitter changes.
```

<a id="sym-397717"></a>

## FNiagaraEmitterViewModel::OnScriptParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 120 · prototype

```
FOnScriptParameterStoreChanged & FNiagaraEmitterViewModel::OnScriptParameterStoreChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389737)

Комментарий исходника

```
Gets a multicast delegate which is called any time a parameter store on a script owned by this emitter changes.
```

<a id="sym-397718"></a>

## FNiagaraEmitterViewModel::OnEmitterSelectionRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 122 · prototype

```
FOnEmitterSelectionRequested & FNiagaraEmitterViewModel::OnEmitterSelectionRequested()
```

[Разбор связанной реализации](symbols-0390.md#sym-389738)

<a id="sym-397719"></a>

## FNiagaraEmitterViewModel::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 125 · prototype

```
const UNiagaraEmitterEditorData & FNiagaraEmitterViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389725)

Комментарий исходника

```
Gets editor specific data which can be stored per emitter.  If this data hasn't been created the default version will be returned.
```

<a id="sym-397720"></a>

## FNiagaraEmitterViewModel::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 128 · prototype

```
UNiagaraEmitterEditorData & FNiagaraEmitterViewModel::GetEditorData()
```

[Разбор связанной реализации](symbols-0390.md#sym-389726)

Комментарий исходника

```
Gets editor specific data which is stored per emitter.  If this data hasn't been created then it will be created.
```

<a id="sym-397721"></a>

## FNiagaraEmitterViewModel::GetEmitterMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 130 · prototype

```
void FNiagaraEmitterViewModel::GetEmitterMessageStores(TArray<FNiagaraMessageSourceAndStore> & OutMessageStores)
```

[Разбор связанной реализации](symbols-0390.md#sym-389727)

<a id="sym-397722"></a>

## FNiagaraEmitterViewModel::AddEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 133 · prototype

```
void FNiagaraEmitterViewModel::AddEventHandler(FNiagaraEventScriptProperties & EventScriptProperties,bool bResetGraphForOutput=false)
```

[Разбор связанной реализации](symbols-0390.md#sym-389728)

Комментарий исходника

```
Add an event script to the owned emitter. Sets the Usage, UsageID and Source of the EventScriptProperties.
```

<a id="sym-397723"></a>

## FNiagaraEmitterViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 135 · prototype

```
void FNiagaraEmitterViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0390.md#sym-389706)

<a id="sym-397724"></a>

## FNiagaraEmitterViewModel::SetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 145 · prototype

```
void FNiagaraEmitterViewModel::SetEmitter(FVersionedNiagaraEmitter InEmitter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389711)

Комментарий исходника

```
Sets this view model to a different emitter.
```

<a id="sym-397725"></a>

## FNiagaraEmitterViewModel::OnVMCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 147 · prototype

```
void FNiagaraEmitterViewModel::OnVMCompiled(FVersionedNiagaraEmitter InEmitter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389730)

<a id="sym-397726"></a>

## FNiagaraEmitterViewModel::OnGPUCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 148 · prototype

```
void FNiagaraEmitterViewModel::OnGPUCompiled(FVersionedNiagaraEmitter InEmitter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389729)

<a id="sym-397727"></a>

## FNiagaraEmitterViewModel::AddScriptEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 150 · prototype

```
void FNiagaraEmitterViewModel::AddScriptEventHandlers()
```

[Разбор связанной реализации](symbols-0390.md#sym-389739)

<a id="sym-397728"></a>

## FNiagaraEmitterViewModel::RemoveScriptEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 152 · prototype

```
void FNiagaraEmitterViewModel::RemoveScriptEventHandlers()
```

[Разбор связанной реализации](symbols-0390.md#sym-389740)

<a id="sym-397729"></a>

## FNiagaraEmitterViewModel::ScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 154 · prototype

```
void FNiagaraEmitterViewModel::ScriptGraphChanged(const FEdGraphEditAction & InAction,const UNiagaraScript * OwningScript)
```

[Разбор связанной реализации](symbols-0390.md#sym-389741)

<a id="sym-397730"></a>

## FNiagaraEmitterViewModel::ScriptParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 156 · prototype

```
void FNiagaraEmitterViewModel::ScriptParameterStoreChanged(const FNiagaraParameterStore * ChangedParameterStore,const UNiagaraScript * OwningScript)
```

[Разбор связанной реализации](symbols-0390.md#sym-389742)

<a id="sym-397731"></a>

## FNiagaraEmitterViewModel::OnEmitterPropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 158 · prototype

```
void FNiagaraEmitterViewModel::OnEmitterPropertiesChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389743)

<a id="sym-397732"></a>

## FNiagaraEmitterViewModel::OnSummaryViewHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 160 · prototype

```
void FNiagaraEmitterViewModel::OnSummaryViewHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

[Разбор связанной реализации](symbols-0390.md#sym-389744)

<a id="sym-397733"></a>

## FNiagaraEmitterViewModel::UpdateSelectionOnSummaryViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 162 · prototype

```
void FNiagaraEmitterViewModel::UpdateSelectionOnSummaryViewStateChanged() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389745)

<a id="sym-397734"></a>

## FNiagaraEmitterViewModel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 164 · prototype

```
FString FNiagaraEmitterViewModel::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389746)

<a id="sym-397735"></a>

## FNiagaraEmitterViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraEmitterViewModel.h, строка 165 · prototype

```
void FNiagaraEmitterViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0390.md#sym-389747)

<a id="sym-397736"></a>

## FNiagaraOverviewGraphViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 21 · prototype

```
FNiagaraOverviewGraphViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodesPasted,const TSet<UEdGraphNode * > &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodesPasted,const TSet<UEdGraphNode * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397737"></a>

## FNiagaraOverviewGraphViewModel::FNiagaraOverviewGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 24 · prototype

```
FNiagaraOverviewGraphViewModel::FNiagaraOverviewGraphViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389757)

Комментарий исходника

```
Create a new view model with the supplied system editor data and graph widget.
```

<a id="sym-397738"></a>

## FNiagaraOverviewGraphViewModel::~FNiagaraOverviewGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 26 · prototype

```
FNiagaraOverviewGraphViewModel::~FNiagaraOverviewGraphViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389758)

<a id="sym-397739"></a>

## FNiagaraOverviewGraphViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 28 · prototype

```
void FNiagaraOverviewGraphViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389759)

<a id="sym-397740"></a>

## FNiagaraOverviewGraphViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 30 · prototype

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraOverviewGraphViewModel::GetSystemViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389767)

<a id="sym-397741"></a>

## FNiagaraOverviewGraphViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 32 · prototype

```
const TSharedRef<FNiagaraSystemViewModel> FNiagaraOverviewGraphViewModel::GetSystemViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389768)

<a id="sym-397742"></a>

## FNiagaraOverviewGraphViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 35 · prototype

```
FText FNiagaraOverviewGraphViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389760)

Комментарий исходника

```
Gets the display text for this graph.
```

<a id="sym-397743"></a>

## FNiagaraOverviewGraphViewModel::GetGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 38 · prototype

```
UEdGraph * FNiagaraOverviewGraphViewModel::GetGraph() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389761)

Комментарий исходника

```
Gets the graph which is used to edit and view the system
```

<a id="sym-397744"></a>

## FNiagaraOverviewGraphViewModel::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 41 · prototype

```
TSharedRef<FUICommandList> FNiagaraOverviewGraphViewModel::GetCommands()
```

[Разбор связанной реализации](symbols-0390.md#sym-389762)

Комментарий исходника

```
Gets commands used for editing the graph.
```

<a id="sym-397745"></a>

## FNiagaraOverviewGraphViewModel::GetNodeSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 44 · prototype

```
TSharedRef<FNiagaraObjectSelection> FNiagaraOverviewGraphViewModel::GetNodeSelection()
```

[Разбор связанной реализации](symbols-0390.md#sym-389763)

Комментарий исходника

```
Gets the currently selected graph nodes.
```

<a id="sym-397746"></a>

## FNiagaraOverviewGraphViewModel::GetViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 46 · prototype

```
const FNiagaraGraphViewSettings & FNiagaraOverviewGraphViewModel::GetViewSettings() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389764)

<a id="sym-397747"></a>

## FNiagaraOverviewGraphViewModel::SetViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 48 · prototype

```
void FNiagaraOverviewGraphViewModel::SetViewSettings(const FNiagaraGraphViewSettings & InOverviewGraphViewSettings)
```

[Разбор связанной реализации](symbols-0390.md#sym-389765)

<a id="sym-397748"></a>

## FNiagaraOverviewGraphViewModel::OnNodesPasted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 51 · prototype

```
FOnNodesPasted & FNiagaraOverviewGraphViewModel::OnNodesPasted()
```

[Разбор связанной реализации](symbols-0390.md#sym-389766)

Комментарий исходника

```
Gets a multicast delegate which is called when nodes are pasted in the graph.
```

<a id="sym-397749"></a>

## FNiagaraOverviewGraphViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 54 · prototype

```
void FNiagaraOverviewGraphViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0390.md#sym-389787)

Комментарий исходника

```
~ FEditorUndoClient interface.
```

<a id="sym-397750"></a>

## FNiagaraOverviewGraphViewModel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 55 · function

```
void FNiagaraOverviewGraphViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает PostUndo(bSuccess)
```

<a id="sym-397751"></a>

## FNiagaraOverviewGraphViewModel::UpdateOverviewGraphNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 57 · prototype

```
void FNiagaraOverviewGraphViewModel::UpdateOverviewGraphNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389769)

<a id="sym-397752"></a>

## FNiagaraOverviewGraphViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 59 · prototype

```
void FNiagaraOverviewGraphViewModel::SetupCommands()
```

[Разбор связанной реализации](symbols-0390.md#sym-389770)

<a id="sym-397753"></a>

## FNiagaraOverviewGraphViewModel::SelectAllNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 61 · prototype

```
void FNiagaraOverviewGraphViewModel::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389771)

<a id="sym-397754"></a>

## FNiagaraOverviewGraphViewModel::DeleteSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 62 · prototype

```
void FNiagaraOverviewGraphViewModel::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389772)

<a id="sym-397755"></a>

## FNiagaraOverviewGraphViewModel::CanDeleteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 63 · prototype

```
bool FNiagaraOverviewGraphViewModel::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389773)

<a id="sym-397756"></a>

## FNiagaraOverviewGraphViewModel::CutSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 64 · prototype

```
void FNiagaraOverviewGraphViewModel::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389774)

<a id="sym-397757"></a>

## FNiagaraOverviewGraphViewModel::CanCutNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 65 · prototype

```
bool FNiagaraOverviewGraphViewModel::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389775)

<a id="sym-397758"></a>

## FNiagaraOverviewGraphViewModel::CopySelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 66 · prototype

```
void FNiagaraOverviewGraphViewModel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389776)

<a id="sym-397759"></a>

## FNiagaraOverviewGraphViewModel::CanCopyNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 67 · prototype

```
bool FNiagaraOverviewGraphViewModel::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389777)

<a id="sym-397760"></a>

## FNiagaraOverviewGraphViewModel::PasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 68 · prototype

```
void FNiagaraOverviewGraphViewModel::PasteNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389778)

<a id="sym-397761"></a>

## FNiagaraOverviewGraphViewModel::CanPasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 69 · prototype

```
bool FNiagaraOverviewGraphViewModel::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389779)

<a id="sym-397762"></a>

## FNiagaraOverviewGraphViewModel::DuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 70 · prototype

```
void FNiagaraOverviewGraphViewModel::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389780)

<a id="sym-397763"></a>

## FNiagaraOverviewGraphViewModel::CanDuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 71 · prototype

```
bool FNiagaraOverviewGraphViewModel::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389781)

<a id="sym-397764"></a>

## FNiagaraOverviewGraphViewModel::RenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 72 · prototype

```
void FNiagaraOverviewGraphViewModel::RenameNode()
```

[Разбор связанной реализации](symbols-0390.md#sym-389782)

<a id="sym-397765"></a>

## FNiagaraOverviewGraphViewModel::CanRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 73 · prototype

```
bool FNiagaraOverviewGraphViewModel::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389783)

<a id="sym-397766"></a>

## FNiagaraOverviewGraphViewModel::GetDisplayNameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 75 · prototype

```
FText FNiagaraOverviewGraphViewModel::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389784)

<a id="sym-397767"></a>

## FNiagaraOverviewGraphViewModel::GraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 77 · prototype

```
void FNiagaraOverviewGraphViewModel::GraphSelectionChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389785)

<a id="sym-397768"></a>

## FNiagaraOverviewGraphViewModel::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraOverviewGraphViewModel.h, строка 79 · prototype

```
void FNiagaraOverviewGraphViewModel::SystemSelectionChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389786)

<a id="sym-397769"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 19 · prototype

```
const TArray<UNiagaraScriptVariable * > INiagaraParameterDefinitionsPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389911)

Комментарий исходника

```
~ Begin INiagaraImmutableParameterPanelViewModel interface
```

<a id="sym-397770"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 21 · prototype

```
const TArray<FNiagaraGraphParameterReference> INiagaraParameterDefinitionsPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389912)

<a id="sym-397771"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 24 · prototype

```
const TArray<UNiagaraGraph * > INiagaraParameterDefinitionsPanelViewModel::GetEditableGraphsConst() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397772"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 26 · prototype

```
const TArray<UNiagaraParameterDefinitions * > INiagaraParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets(bool bSkipSubscribedParameterDefinitions) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397773"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 29 · prototype

```
const TArray<UNiagaraParameterDefinitions * > INiagaraParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397774"></a>

## INiagaraParameterDefinitionsPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 30 · prototype

```
void INiagaraParameterDefinitionsPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397775"></a>

## INiagaraParameterDefinitionsPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 31 · prototype

```
void INiagaraParameterDefinitionsPanelViewModel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397776"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 32 · prototype

```
bool INiagaraParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete,FText & OutCanUnsubscribeLibraryToolTip) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397777"></a>

## INiagaraParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 35 · prototype

```
const UNiagaraParameterDefinitions * INiagaraParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById(const FGuid & DefinitionsId) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397778"></a>

## INiagaraParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 38 · prototype

```
void INiagaraParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397779"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 39 · prototype

```
bool INiagaraParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe,FText & OutCanSubscribeParametersToolTip) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397780"></a>

## INiagaraParameterDefinitionsPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 42 · function

```
void INiagaraParameterDefinitionsPanelViewModel::OnParameterItemSelected(const FNiagaraParameterDefinitionsPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-397781"></a>

## INiagaraParameterDefinitionsPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 43 · function

```
FReply INiagaraParameterDefinitionsPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FReply::Handled()
```

<a id="sym-397782"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FNiagaraScriptToolkitParameterDefinitionsPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 49 · prototype

```
FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FNiagaraScriptToolkitParameterDefinitionsPanelViewModel(const TSharedPtr<FNiagaraStandaloneScriptViewModel> & InScriptViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389913)

<a id="sym-397783"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 51 · prototype

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Init(const FScriptToolkitUIContext & InUIContext)
```

[Разбор связанной реализации](symbols-0390.md#sym-389915)

<a id="sym-397784"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 53 · prototype

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0390.md#sym-389914)

<a id="sym-397785"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 56 · prototype

```
const TArray<UNiagaraGraph * > FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389916)

Комментарий исходника

```
~ Begin INiagaraImmutableParameterPanelViewModel interface
```

<a id="sym-397786"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 58 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets(bool bSkipSubscribedParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389917)

<a id="sym-397787"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 62 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389918)

Комментарий исходника

```
~ Begin INiagaraParameterDefinitionsPanelViewModel interface
```

<a id="sym-397788"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 63 · prototype

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389919)

<a id="sym-397789"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 64 · prototype

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389920)

<a id="sym-397790"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 65 · prototype

```
bool FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete,FText & OutCanUnsubscribeLibraryToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389921)

<a id="sym-397791"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 66 · prototype

```
const UNiagaraParameterDefinitions * FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById(const FGuid & DefinitionsId) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389922)

<a id="sym-397792"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 67 · prototype

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389923)

<a id="sym-397793"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 68 · prototype

```
bool FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe,FText & OutCanSubscribeParametersToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389924)

<a id="sym-397794"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 70 · prototype

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemSelected(const FNiagaraParameterDefinitionsPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389926)

<a id="sym-397795"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 71 · prototype

```
FReply FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389927)

<a id="sym-397796"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FNiagaraSystemToolkitParameterDefinitionsPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 83 · prototype

```
FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FNiagaraSystemToolkitParameterDefinitionsPanelViewModel(const TSharedPtr<FNiagaraSystemViewModel> & InSystemViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389928)

<a id="sym-397797"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 85 · prototype

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Init(const FSystemToolkitUIContext & InUIContext)
```

[Разбор связанной реализации](symbols-0390.md#sym-389930)

<a id="sym-397798"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 87 · prototype

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0390.md#sym-389929)

<a id="sym-397799"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 90 · prototype

```
const TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389931)

Комментарий исходника

```
~ Begin INiagaraImmutableParameterPanelViewModel interface
```

<a id="sym-397800"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 92 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets(bool bSkipSubscribedParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389932)

<a id="sym-397801"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 96 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389933)

Комментарий исходника

```
~ Begin INiagaraParameterDefinitionsPanelViewModel interface
```

<a id="sym-397802"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 97 · prototype

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389934)

<a id="sym-397803"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 98 · prototype

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389935)

<a id="sym-397804"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 99 · prototype

```
bool FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete,FText & OutCanUnsubscribeLibraryToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389936)

<a id="sym-397805"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 100 · prototype

```
const UNiagaraParameterDefinitions * FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById(const FGuid & DefinitionsId) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389937)

<a id="sym-397806"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 101 · prototype

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389938)

<a id="sym-397807"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 102 · prototype

```
bool FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe,FText & OutCanSubscribeParametersToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389939)

<a id="sym-397808"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsPanelViewModel.h, строка 104 · prototype

```
FReply FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389941)

<a id="sym-397809"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::~INiagaraParameterDefinitionsSubscriberViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 20 · prototype

```
INiagaraParameterDefinitionsSubscriberViewModel::~INiagaraParameterDefinitionsSubscriberViewModel()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397810"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SubscribeToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 22 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::SubscribeToParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions)
```

[Разбор связанной реализации](symbols-0390.md#sym-389942)

<a id="sym-397811"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::UnsubscribeFromParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 24 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::UnsubscribeFromParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveUniqueId)
```

[Разбор связанной реализации](symbols-0390.md#sym-389943)

<a id="sym-397812"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 27 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeWithParameterDefinitions(FSynchronizeWithParameterDefinitionsArgs Args=FSynchronizeWithParameterDefinitionsArgs ())
```

[Разбор связанной реализации](symbols-0390.md#sym-389944)

Комментарий исходника

```
Synchronizes all Parameter Definitions UNiagaraScriptVariables with all graph parameters.
```

<a id="sym-397813"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeScriptVarWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 30 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeScriptVarWithParameterDefinitions(UNiagaraScriptVariable * ScriptVarToSynchronize,bool bForce)
```

[Разбор связанной реализации](symbols-0390.md#sym-389945)

Комментарий исходника

```
Synchronizes a specific graph parameter with a subscribed parameter definition library's matching parameter (if it exists.)
```

<a id="sym-397814"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 33 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::SubscribeAllParametersToDefinitions(const FGuid & DefinitionsUniqueId)
```

[Разбор связанной реализации](symbols-0390.md#sym-389946)

Комментарий исходника

```
Find all parameters owned by the object viewed by the INiagaraParameterDefinitionsSubscriberViewModel and mark them as synchronizing with the target Parameter Definitions, then synchronize them.
```

<a id="sym-397815"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 36 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions(const FGuid & ScriptVarId,bool bIsSynchronizing)
```

[Разбор связанной реализации](symbols-0390.md#sym-389948)

Комментарий исходника

```
Find the parameter owned by the object viewed by the INiagaraParameterDefinitionsSubscriberViewModel and set its synchronizing state with a valid Parameter Definitions if possible. If set to synchronize, synchronize it immediately.
```

<a id="sym-397816"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsOverridingLibraryDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 39 · prototype

```
void INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsOverridingLibraryDefaultValue(const FGuid & ScriptVarId,bool bIsOverriding)
```

[Разбор связанной реализации](symbols-0390.md#sym-389951)

Комментарий исходника

```
Find the parameter owned by the object viewed by the INiagaraParameterDefinitionsSubscriberViewModel and set its overriding state with a valid Parameter Definitions if possible. If set to no longer override, synchronize it immediately.
```

<a id="sym-397817"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 41 · prototype

```
TArray<UNiagaraParameterDefinitions * > INiagaraParameterDefinitionsSubscriberViewModel::GetSubscribedParameterDefinitions()
```

[Разбор связанной реализации](symbols-0390.md#sym-389953)

<a id="sym-397818"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 44 · prototype

```
TArray<UNiagaraParameterDefinitions * > INiagaraParameterDefinitionsSubscriberViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions)
```

[Разбор связанной реализации](symbols-0390.md#sym-389954)

Комментарий исходника

```
Get all parameter libraries under the editor and niagara packages, along with those that are in the same package as the UObject this viewmodel is editing.
```

<a id="sym-397819"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetAllScriptVars

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 47 · prototype

```
TArray<UNiagaraScriptVariable * > INiagaraParameterDefinitionsSubscriberViewModel::GetAllScriptVars()
```

[Разбор связанной реализации](symbols-0390.md#sym-389956)

Комментарий исходника

```
Get all UNiagaraScriptVariables held by the UNiagaraGraphs of the UNiagaraScriptSourceBases from GetAllSourceScripts().
```

<a id="sym-397820"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 50 · prototype

```
UNiagaraParameterDefinitions * INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsById(const FGuid & LibraryId)
```

[Разбор связанной реализации](symbols-0390.md#sym-389957)

Комментарий исходника

```
Find a subscribed Parameter Definitions with a matching Id GUID, or otherwise return nullptr.
```

<a id="sym-397821"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindScriptVarById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 53 · prototype

```
UNiagaraScriptVariable * INiagaraParameterDefinitionsSubscriberViewModel::FindScriptVarById(const FGuid & ScriptVarId)
```

[Разбор связанной реализации](symbols-0390.md#sym-389958)

Комментарий исходника

```
Find a viewed object owned UNiagaraScriptVariable with a matching Id GUID, or otherwise return nullptr.
```

<a id="sym-397822"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsScriptVarByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 56 · prototype

```
UNiagaraScriptVariable * INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsScriptVarByName(const FName & ScriptVarName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389960)

Комментарий исходника

```
Find a parameter definitions owned UNiagaraSCriptVariable with a matching parameter name FName, or otherwise return nullptr.
```

<a id="sym-397823"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetOnSubscribedParameterDefinitionsChangedDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 59 · prototype

```
FOnSubscribedParameterDefinitionsChanged & INiagaraParameterDefinitionsSubscriberViewModel::GetOnSubscribedParameterDefinitionsChangedDelegate()
```

[Разбор связанной реализации](symbols-0390.md#sym-389962)

Комментарий исходника

```
Public passthrough to get the OnChanged() delegate owned by the viewed INiagaraParameterDefinitionsSubscriber.
```

<a id="sym-397824"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 63 · prototype

```
INiagaraParameterDefinitionsSubscriber * INiagaraParameterDefinitionsSubscriberViewModel::GetParameterDefinitionsSubscriber()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397825"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetSourceObjectPackagePathName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.h, строка 67 · prototype

```
FString INiagaraParameterDefinitionsSubscriberViewModel::GetSourceObjectPackagePathName()
```

[Разбор связанной реализации](symbols-0390.md#sym-389963)

Комментарий исходника

```
Get the path to the package of the UObject this viewmodel is editing.
```

<a id="sym-397826"></a>

## FNiagaraSystemToolkitParameterPanelUtilities::CreateDragEventForParameterItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 46 · prototype

```
FReply FNiagaraSystemToolkitParameterPanelUtilities::CreateDragEventForParameterItem(const FNiagaraParameterPanelItemBase & DraggedItem,const FPointerEvent & MouseEvent,const TArray<FNiagaraGraphParameterReference> & GraphParameterReferencesForItem,const TSharedPtr<TArray<FName>> & ParametersWithNamespaceModifierRenamePending)
```

[Разбор связанной реализации](symbols-0390.md#sym-389964)

<a id="sym-397827"></a>

## FNiagaraScriptToolkitParameterPanelUtilities::CreateDragEventForParameterItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 56 · prototype

```
FReply FNiagaraScriptToolkitParameterPanelUtilities::CreateDragEventForParameterItem(const FNiagaraParameterPanelItemBase & DraggedItem,const FPointerEvent & MouseEvent,const TArray<FNiagaraGraphParameterReference> & GraphParameterReferencesForItem,const TSharedPtr<TArray<FName>> & ParametersWithNamespaceModifierRenamePending)
```

[Разбор связанной реализации](symbols-0390.md#sym-389965)

<a id="sym-397828"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 66 · prototype

```
bool FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip)
```

[Разбор связанной реализации](symbols-0390.md#sym-389966)

<a id="sym-397829"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 68 · prototype

```
bool FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem(const TArray<FNiagaraParameterPanelItem> & CachedViewedItems,const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip)
```

[Разбор связанной реализации](symbols-0390.md#sym-389967)

<a id="sym-397830"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 70 · prototype

```
bool FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip)
```

[Разбор связанной реализации](symbols-0390.md#sym-389969)

<a id="sym-397831"></a>

## INiagaraImmutableParameterPanelViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 84 · prototype

```
INiagaraImmutableParameterPanelViewModel::DECLARE_DELEGATE_OneParam(FOnRequestRefresh,bool)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRefresh,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397832"></a>

## INiagaraImmutableParameterPanelViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 85 · prototype

```
INiagaraImmutableParameterPanelViewModel::DECLARE_DELEGATE_OneParam(FOnRequestRefreshNextTick,bool)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRefreshNextTick,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397833"></a>

## INiagaraImmutableParameterPanelViewModel::~INiagaraImmutableParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 87 · prototype

```
INiagaraImmutableParameterPanelViewModel::~INiagaraImmutableParameterPanelViewModel()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-397834"></a>

## INiagaraImmutableParameterPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 93 · prototype

```
const TArray<UNiagaraGraph * > INiagaraImmutableParameterPanelViewModel::GetEditableGraphsConst() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397835"></a>

## INiagaraImmutableParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 95 · prototype

```
const TArray<UNiagaraScriptVariable * > INiagaraImmutableParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397836"></a>

## INiagaraImmutableParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 97 · prototype

```
const TArray<FNiagaraGraphParameterReference> INiagaraImmutableParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397837"></a>

## INiagaraImmutableParameterPanelViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 101 · prototype

```
void INiagaraImmutableParameterPanelViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0390.md#sym-389972)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-397838"></a>

## INiagaraImmutableParameterPanelViewModel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 102 · function

```
void INiagaraImmutableParameterPanelViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает PostUndo(bSuccess)
```

<a id="sym-397839"></a>

## INiagaraImmutableParameterPanelViewModel::CopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 105 · prototype

```
void INiagaraImmutableParameterPanelViewModel::CopyParameterReference(const FNiagaraParameterPanelItemBase & ItemToCopy) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389973)

<a id="sym-397840"></a>

## INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterReferenceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 107 · prototype

```
bool INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterReferenceAndToolTip(const FNiagaraParameterPanelItemBase & ItemToCopy,FText & OutCanCopyParameterToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389974)

<a id="sym-397841"></a>

## INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 109 · prototype

```
void INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData(const FNiagaraParameterPanelItemBase ItemToCopy) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389975)

<a id="sym-397842"></a>

## INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterMetaDataAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 111 · prototype

```
bool INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterMetaDataAndToolTip(const FNiagaraParameterPanelItemBase & ItemToCopy,FText & OutCanCopyToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389976)

<a id="sym-397843"></a>

## INiagaraImmutableParameterPanelViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 116 · function

```
void INiagaraImmutableParameterPanelViewModel::Refresh() const
```

Передаёт управление RefreshFull с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает RefreshFull(false)
```

<a id="sym-397844"></a>

## INiagaraImmutableParameterPanelViewModel::RefreshFull

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 119 · prototype

```
void INiagaraImmutableParameterPanelViewModel::RefreshFull(bool bDoCategoryExpansion) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389970)

Комментарий исходника

```
RefreshFull allows for optional category tree expansion/collapse, which can be more expensive.
```

<a id="sym-397845"></a>

## INiagaraImmutableParameterPanelViewModel::RefreshNextTick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 122 · function

```
void INiagaraImmutableParameterPanelViewModel::RefreshNextTick() const
```

Передаёт управление RefreshFullNextTick с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает RefreshFullNextTick(false)
```

<a id="sym-397846"></a>

## INiagaraImmutableParameterPanelViewModel::RefreshFullNextTick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 125 · prototype

```
void INiagaraImmutableParameterPanelViewModel::RefreshFullNextTick(bool bDoCategoryExpansion) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389971)

Комментарий исходника

```
Equeue a full refresh, parameterized by inputs next tick
```

<a id="sym-397847"></a>

## INiagaraImmutableParameterPanelViewModel::RefreshDueToActiveDocumentChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 128 · function

```
void INiagaraImmutableParameterPanelViewModel::RefreshDueToActiveDocumentChanged()
```

Границы Ctags · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-397848"></a>

## INiagaraImmutableParameterPanelViewModel::GetOnRequestRefreshDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 130 · function

```
FOnRequestRefresh & INiagaraImmutableParameterPanelViewModel::GetOnRequestRefreshDelegate()
```

Границы Ctags · строки 130–130

```
130 Возвращает OnRequestRefreshDelegate
```

<a id="sym-397849"></a>

## INiagaraImmutableParameterPanelViewModel::GetOnRequestRefreshNextTickDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 131 · function

```
FOnRequestRefreshNextTick & INiagaraImmutableParameterPanelViewModel::GetOnRequestRefreshNextTickDelegate()
```

Границы Ctags · строки 131–131

```
131 Возвращает OnRequestRefreshNextTickDelegate
```

<a id="sym-397850"></a>

## INiagaraImmutableParameterPanelViewModel::UsesCategoryFilteringForInitialExpansion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 134 · function

```
bool INiagaraImmutableParameterPanelViewModel::UsesCategoryFilteringForInitialExpansion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-397851"></a>

## INiagaraImmutableParameterPanelViewModel::IsCategoryExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 135 · function

```
bool INiagaraImmutableParameterPanelViewModel::IsCategoryExpandedByDefault(const FNiagaraParameterPanelCategory & Category) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-397852"></a>

## INiagaraImmutableParameterPanelViewModel::UpdateCategoryExpansionState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 136 · function

```
void INiagaraImmutableParameterPanelViewModel::UpdateCategoryExpansionState(const FNiagaraParameterPanelCategory & Category,bool bIsExpanded)
```

Границы Ctags · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-397853"></a>

## INiagaraParameterPanelViewModel::FSectionDesc::FSectionDesc

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 151 · function

```
INiagaraParameterPanelViewModel::FSectionDesc::FSectionDesc(const FGuid & InId,const FText & InName,const FText & InDesc)
```

AST · строки 151–151

```
151 Инициализирует — : SectionId(InId), DisplayName(InName), Description(InDesc)
151 Пустое тело функции.
```

<a id="sym-397854"></a>

## INiagaraParameterPanelViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 158 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParameterPanelViewModelExternalSelectionChanged,const UObject *)
```

Явное объявление · строки 158–158

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParameterPanelViewModelExternalSelectionChanged,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397855"></a>

## INiagaraParameterPanelViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 161 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_DELEGATE_OneParam(FOnSelectParameterItemByName,const FName)
```

Явное объявление · строки 161–161

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectParameterItemByName,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397856"></a>

## INiagaraParameterPanelViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 164 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_DELEGATE_OneParam(FOnNotifyParameterPendingRename,const FName)
```

Явное объявление · строки 164–164

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNotifyParameterPendingRename,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397857"></a>

## INiagaraParameterPanelViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 165 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_DELEGATE_OneParam(FOnNotifyParameterPendingNamespaceModifierRename,const FName)
```

Явное объявление · строки 165–165

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNotifyParameterPendingNamespaceModifierRename,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-397858"></a>

## INiagaraParameterPanelViewModel::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 168 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_DELEGATE_RetVal(TSharedPtr<TArray<FName>>,FOnGetParametersWithNamespaceModifierRenamePending)
```

Явное объявление · строки 168–168

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<TArray<FName>>,FOnGetParametersWithNamespaceModifierRenamePending). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-397859"></a>

## INiagaraParameterPanelViewModel::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 171 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_DELEGATE_RetVal(TArray<FName>,FOnGetSelectedParameterNames)
```

Явное объявление · строки 171–171

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FName>,FOnGetSelectedParameterNames). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-397860"></a>

## INiagaraParameterPanelViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 173 · prototype

```
INiagaraParameterPanelViewModel::DECLARE_MULTICAST_DELEGATE(FOnInvalidateCachedDependencies)
```

Явное объявление · строки 173–173

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInvalidateCachedDependencies). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-397861"></a>

## INiagaraParameterPanelViewModel::INiagaraParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 175 · prototype

```
INiagaraParameterPanelViewModel::INiagaraParameterPanelViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389977)

<a id="sym-397862"></a>

## INiagaraParameterPanelViewModel::RefreshFull

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 178 · prototype

```
void INiagaraParameterPanelViewModel::RefreshFull(bool bDoCategoryExpansion) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389979)

<a id="sym-397863"></a>

## INiagaraParameterPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 180 · prototype

```
const TArray<UNiagaraGraph * > INiagaraParameterPanelViewModel::GetEditableGraphsConst() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397864"></a>

## INiagaraParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 183 · prototype

```
const TArray<UNiagaraScriptVariable * > INiagaraParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397865"></a>

## INiagaraParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 185 · prototype

```
const TArray<FNiagaraGraphParameterReference> INiagaraParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397866"></a>

## INiagaraParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 187 · prototype

```
const TArray<UNiagaraParameterDefinitions * > INiagaraParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397867"></a>

## INiagaraParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 190 · prototype

```
void INiagaraParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397868"></a>

## INiagaraParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 192 · prototype

```
void INiagaraParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397869"></a>

## INiagaraParameterPanelViewModel::CanAddType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 194 · prototype

```
bool INiagaraParameterPanelViewModel::CanAddType(const FNiagaraTypeDefinition & InType,TOptional<FNiagaraParameterPanelCategory> Category)
```

[Разбор связанной реализации](symbols-0390.md#sym-389980)

<a id="sym-397870"></a>

## INiagaraParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 196 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397871"></a>

## INiagaraParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 198 · prototype

```
void INiagaraParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDelete)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397872"></a>

## INiagaraParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 200 · prototype

```
void INiagaraParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397873"></a>

## INiagaraParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 202 · prototype

```
TSharedPtr<SWidget> INiagaraParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397874"></a>

## INiagaraParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 204 · prototype

```
FNiagaraParameterUtilities::EParameterContext INiagaraParameterPanelViewModel::GetParameterContext() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397875"></a>

## INiagaraParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 206 · prototype

```
TArray<FNiagaraVariable> INiagaraParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397876"></a>

## INiagaraParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 208 · prototype

```
TArray<FNiagaraParameterPanelItem> INiagaraParameterPanelViewModel::GetViewedParameterItems() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397877"></a>

## INiagaraParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 210 · prototype

```
const TArray<FNiagaraParameterPanelCategory> & INiagaraParameterPanelViewModel::GetDefaultCategories() const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397878"></a>

## INiagaraParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 212 · prototype

```
FMenuAndSearchBoxWidgets INiagaraParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397879"></a>

## INiagaraParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 214 · prototype

```
FReply INiagaraParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DropOperation)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397880"></a>

## INiagaraParameterPanelViewModel::GetSectionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 216 · function

```
bool INiagaraParameterPanelViewModel::GetSectionEnabled(FText Section) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-397881"></a>

## INiagaraParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 218 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397882"></a>

## INiagaraParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 220 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397883"></a>

## INiagaraParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 222 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397884"></a>

## INiagaraParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 224 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-397885"></a>

## INiagaraParameterPanelViewModel::GetCanDeleteParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 227 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanDeleteParameterAndToolTip(const FNiagaraParameterPanelItem & ItemToDelete,FText & OutCanDeleteParameterToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389981)

<a id="sym-397886"></a>

## INiagaraParameterPanelViewModel::ChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 229 · prototype

```
void INiagaraParameterPanelViewModel::ChangeParameterType(const TArray<FNiagaraParameterPanelItem> ItemsToModify,const FNiagaraTypeDefinition NewType)
```

[Разбор связанной реализации](symbols-0390.md#sym-389993)

<a id="sym-397887"></a>

## INiagaraParameterPanelViewModel::GetCanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 230 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanChangeParameterType(const TArray<FNiagaraParameterPanelItem> & ItemToChange,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389994)

<a id="sym-397888"></a>

## INiagaraParameterPanelViewModel::GetChangeTypeSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 231 · prototype

```
void INiagaraParameterPanelViewModel::GetChangeTypeSubMenu(FMenuBuilder & MenuBuilder,TArray<FNiagaraParameterPanelItem> Item)
```

[Разбор связанной реализации](symbols-0390.md#sym-389995)

<a id="sym-397889"></a>

## INiagaraParameterPanelViewModel::PasteParameterMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 233 · prototype

```
void INiagaraParameterPanelViewModel::PasteParameterMetaData(const TArray<FNiagaraParameterPanelItem> SelectedItems)
```

[Разбор связанной реализации](symbols-0390.md#sym-389982)

<a id="sym-397890"></a>

## INiagaraParameterPanelViewModel::GetCanPasteParameterMetaDataAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 234 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanPasteParameterMetaDataAndToolTip(FText & OutCanPasteToolTip)
```

[Разбор связанной реализации](symbols-0390.md#sym-389983)

<a id="sym-397891"></a>

## INiagaraParameterPanelViewModel::GetAllowMultiSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 236 · function

```
bool INiagaraParameterPanelViewModel::GetAllowMultiSelect() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-397892"></a>

## INiagaraParameterPanelViewModel::DuplicateParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 238 · prototype

```
void INiagaraParameterPanelViewModel::DuplicateParameters(const TArray<FNiagaraParameterPanelItem> ItemToDuplicate)
```

[Разбор связанной реализации](symbols-0390.md#sym-389984)

<a id="sym-397893"></a>

## INiagaraParameterPanelViewModel::GetCanDuplicateParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 239 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanDuplicateParameterAndToolTip(const TArray<FNiagaraParameterPanelItem> & ItemsToDuplicate,FText & OutCanDuplicateParameterToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389986)

<a id="sym-397894"></a>

## INiagaraParameterPanelViewModel::GetCanDebugParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 240 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanDebugParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDebug) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389985)

<a id="sym-397895"></a>

## INiagaraParameterPanelViewModel::GetCanRenameParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 242 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanRenameParameterAndToolTip(const FNiagaraParameterPanelItem & ItemToRename,const FText & NewVariableNameText,bool bCheckEmptyNameText,FText & OutCanRenameParameterToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389987)

<a id="sym-397896"></a>

## INiagaraParameterPanelViewModel::GetCanSubscribeParameterToLibraryAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 244 · prototype

```
bool INiagaraParameterPanelViewModel::GetCanSubscribeParameterToLibraryAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const bool bSubscribing,FText & OutCanSubscribeParameterToolTip) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389989)

<a id="sym-397897"></a>

## INiagaraParameterPanelViewModel::SetParameterNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 246 · prototype

```
void INiagaraParameterPanelViewModel::SetParameterNamespace(const FNiagaraParameterPanelItem ItemToModify,FNiagaraNamespaceMetadata NewNamespaceMetaData,bool bDuplicateParameter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389990)

<a id="sym-397898"></a>

## INiagaraParameterPanelViewModel::SetParameterNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 248 · prototype

```
void INiagaraParameterPanelViewModel::SetParameterNamespaceModifier(const FNiagaraParameterPanelItem ItemToModify,const FName NewNamespaceModifier,bool bDuplicateParameter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389992)

<a id="sym-397899"></a>

## INiagaraParameterPanelViewModel::SetParameterCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 250 · prototype

```
void INiagaraParameterPanelViewModel::SetParameterCustomNamespaceModifier(const FNiagaraParameterPanelItem ItemToModify,bool bDuplicateParameter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389997)

<a id="sym-397900"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 252 · prototype

```
void INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu(FMenuBuilder & MenuBuilder,bool bDuplicateParameter,FNiagaraParameterPanelItem Item)
```

[Разбор связанной реализации](symbols-0390.md#sym-389998)

<a id="sym-397901"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 254 · prototype

```
void INiagaraParameterPanelViewModel::GetChangeNamespaceModifierSubMenu(FMenuBuilder & MenuBuilder,bool bDuplicateParameter,FNiagaraParameterPanelItem Item)
```

[Разбор связанной реализации](symbols-0391.md#sym-390001)

<a id="sym-397902"></a>

## INiagaraParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 256 · function

```
void INiagaraParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

Границы Ctags · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-397903"></a>

## INiagaraParameterPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 258 · function

```
FReply INiagaraParameterPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает FReply::Handled()
```

<a id="sym-397904"></a>

## INiagaraParameterPanelViewModel::OnParameterItemActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 260 · prototype

```
void INiagaraParameterPanelViewModel::OnParameterItemActivated(const FNiagaraParameterPanelItem & ActivatedItem) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390005)

<a id="sym-397905"></a>

## INiagaraParameterPanelViewModel::GetCachedViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 262 · prototype

```
const TArray<FNiagaraParameterPanelItem> & INiagaraParameterPanelViewModel::GetCachedViewedParameterItems() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390006)

<a id="sym-397906"></a>

## INiagaraParameterPanelViewModel::SelectParameterItemByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 264 · prototype

```
void INiagaraParameterPanelViewModel::SelectParameterItemByName(const FName ParameterName,const bool bRequestRename)
```

[Разбор связанной реализации](symbols-0391.md#sym-390007)

<a id="sym-397907"></a>

## INiagaraParameterPanelViewModel::GetOnExternalSelectionChangedDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 266 · function

```
FOnParameterPanelViewModelExternalSelectionChanged & INiagaraParameterPanelViewModel::GetOnExternalSelectionChangedDelegate()
```

Границы Ctags · строки 266–266

```
266 Возвращает OnParameterPanelViewModelExternalSelectionChangedDelegate
```

<a id="sym-397908"></a>

## INiagaraParameterPanelViewModel::GetOnSelectParameterItemByNameDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 268 · function

```
FOnSelectParameterItemByName & INiagaraParameterPanelViewModel::GetOnSelectParameterItemByNameDelegate()
```

Границы Ctags · строки 268–268

```
268 Возвращает OnSelectParameterItemByNameDelegate
```

<a id="sym-397909"></a>

## INiagaraParameterPanelViewModel::GetOnNotifyParameterPendingRenameDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 270 · function

```
FOnNotifyParameterPendingRename & INiagaraParameterPanelViewModel::GetOnNotifyParameterPendingRenameDelegate()
```

Границы Ctags · строки 270–270

```
270 Возвращает OnNotifyParameterPendingRenameDelegate
```

<a id="sym-397910"></a>

## INiagaraParameterPanelViewModel::GetOnNotifyParameterPendingNamespaceModifierRenameDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 271 · function

```
FOnNotifyParameterPendingNamespaceModifierRename & INiagaraParameterPanelViewModel::GetOnNotifyParameterPendingNamespaceModifierRenameDelegate()
```

Границы Ctags · строки 271–271

```
271 Возвращает OnNotifyParameterPendingNamespaceModifierRenameDelegate
```

<a id="sym-397911"></a>

## INiagaraParameterPanelViewModel::GetParametersWithNamespaceModifierRenamePendingDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 272 · function

```
FOnGetParametersWithNamespaceModifierRenamePending & INiagaraParameterPanelViewModel::GetParametersWithNamespaceModifierRenamePendingDelegate()
```

Границы Ctags · строки 272–272

```
272 Возвращает OnGetParametersWithNamespaceModifierRenamePendingDelegate
```

<a id="sym-397912"></a>

## INiagaraParameterPanelViewModel::GetOnInvalidateCachedDependencies

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 273 · function

```
FOnInvalidateCachedDependencies & INiagaraParameterPanelViewModel::GetOnInvalidateCachedDependencies()
```

Границы Ctags · строки 273–273

```
273 Возвращает OnInvalidateCachedDependenciesDelegate
```

<a id="sym-397913"></a>

## INiagaraParameterPanelViewModel::GetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 275 · function

```
FText INiagaraParameterPanelViewModel::GetActiveSection() const
```

AST · строки 275–278

```
277 Возвращает Sections.IsValidIndex(ActiveSectionIndex) ? Sections[ActiveSectionIndex].DisplayName : FText::GetEmpty()
```

<a id="sym-397914"></a>

## INiagaraParameterPanelViewModel::GetShowSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 279 · function

```
bool INiagaraParameterPanelViewModel::GetShowSections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–279

```
279 Возвращает false
```

<a id="sym-397915"></a>

## INiagaraParameterPanelViewModel::GetNamespaceActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 280 · function

```
bool INiagaraParameterPanelViewModel::GetNamespaceActive(const FName & InNamespace) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–280

```
280 Возвращает true
```

<a id="sym-397916"></a>

## INiagaraParameterPanelViewModel::GetSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 281 · function

```
const TArray<FSectionDesc> & INiagaraParameterPanelViewModel::GetSections() const
```

Границы Ctags · строки 281–281

```
281 Возвращает Sections
```

<a id="sym-397917"></a>

## INiagaraParameterPanelViewModel::GetTooltipForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 282 · prototype

```
FText INiagaraParameterPanelViewModel::GetTooltipForSection(FText & InSection) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390055)

<a id="sym-397918"></a>

## INiagaraParameterPanelViewModel::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 283 · prototype

```
void INiagaraParameterPanelViewModel::SetActiveSection(FText & InSection)
```

[Разбор связанной реализации](symbols-0391.md#sym-390054)

<a id="sym-397919"></a>

## INiagaraParameterPanelViewModel::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 284 · prototype

```
void INiagaraParameterPanelViewModel::SetActiveSection(int32 InSection)
```

[Разбор связанной реализации](symbols-0391.md#sym-390053)

<a id="sym-397920"></a>

## INiagaraParameterPanelViewModel::SetMainParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 285 · function

```
void INiagaraParameterPanelViewModel::SetMainParameterPanelViewModel(TWeakPtr<INiagaraParameterPanelViewModel> InMainParameterPanelViewModel)
```

Выполняет присваивание MainParameterPanelViewModel из InMainParameterPanelViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–285

```
285 Записывает в MainParameterPanelViewModel значение InMainParameterPanelViewModel
```

<a id="sym-397921"></a>

## INiagaraParameterPanelViewModel::IsVariableSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 288 · function

```
bool INiagaraParameterPanelViewModel::IsVariableSelected(const FNiagaraVariableBase & InVar) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–288

```
288 Возвращает false
```

<a id="sym-397922"></a>

## INiagaraParameterPanelViewModel::GetVariableObjectSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 290 · function

```
TSharedPtr<FNiagaraObjectSelection> INiagaraParameterPanelViewModel::GetVariableObjectSelection()
```

AST · строки 290–290

```
290 Возвращает TSharedPtr<FNiagaraObjectSelection>()
```

<a id="sym-397923"></a>

## INiagaraParameterPanelViewModel::IncludeViewItemsInSelectParameterItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 301 · function

```
bool INiagaraParameterPanelViewModel::IncludeViewItemsInSelectParameterItem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 301–301

```
301 Возвращает false
```

<a id="sym-397924"></a>

## INiagaraParameterPanelViewModel::InvalidateCachedDependencies

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 303 · function

```
void INiagaraParameterPanelViewModel::InvalidateCachedDependencies() const
```

Передаёт управление OnInvalidateCachedDependenciesDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает OnInvalidateCachedDependenciesDelegate.Broadcast()
```

<a id="sym-397925"></a>

## INiagaraParameterPanelViewModel::OnINiagaraParameterPanelViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 321 · function

```
void INiagaraParameterPanelViewModel::OnINiagaraParameterPanelViewModelSelectionChanged(UNiagaraScriptVariable * InVar)
```

Границы Ctags · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-397926"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::FNiagaraSystemToolkitParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 328 · prototype

```
FNiagaraSystemToolkitParameterPanelViewModel::FNiagaraSystemToolkitParameterPanelViewModel(const TSharedPtr<FNiagaraSystemViewModel> & InSystemViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390008)

Комментарий исходника

```
Construct a SystemToolkit Parameter Panel View Model from a System View Model and an optional SystemGraphSelectionViewModel.
```

<a id="sym-397927"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 330 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::Init(const FSystemToolkitUIContext & InUIContext)
```

[Разбор связанной реализации](symbols-0391.md#sym-390011)

<a id="sym-397928"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 332 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0391.md#sym-390009)

<a id="sym-397929"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 335 · function

```
const TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableGraphsConst() const
```

Возвращает результат GetEditableGraphs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает GetEditableGraphs()
```

<a id="sym-397930"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 337 · prototype

```
const TArray<UNiagaraScriptVariable * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390016)

<a id="sym-397931"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 339 · prototype

```
const TArray<FNiagaraGraphParameterReference> FNiagaraSystemToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390047)

<a id="sym-397932"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 341 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraSystemToolkitParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390048)

<a id="sym-397933"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 345 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390019)

Комментарий исходника

```
~ Begin INiagaraParameterPanelViewModel interface
```

<a id="sym-397934"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 347 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0391.md#sym-390021)

<a id="sym-397935"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 349 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390024)

<a id="sym-397936"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 351 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDelete)
```

[Разбор связанной реализации](symbols-0391.md#sym-390025)

<a id="sym-397937"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 353 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390026)

<a id="sym-397938"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 355 · prototype

```
FReply FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390027)

<a id="sym-397939"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 357 · prototype

```
TSharedPtr<SWidget> FNiagaraSystemToolkitParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

[Разбор связанной реализации](symbols-0391.md#sym-390028)

<a id="sym-397940"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 359 · prototype

```
FNiagaraParameterUtilities::EParameterContext FNiagaraSystemToolkitParameterPanelViewModel::GetParameterContext() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390031)

<a id="sym-397941"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 361 · prototype

```
TArray<FNiagaraVariable> FNiagaraSystemToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390046)

<a id="sym-397942"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 363 · prototype

```
TArray<FNiagaraParameterPanelItem> FNiagaraSystemToolkitParameterPanelViewModel::GetViewedParameterItems() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390056)

<a id="sym-397943"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 365 · prototype

```
const TArray<FNiagaraParameterPanelCategory> & FNiagaraSystemToolkitParameterPanelViewModel::GetDefaultCategories() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390033)

<a id="sym-397944"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 367 · prototype

```
FMenuAndSearchBoxWidgets FNiagaraSystemToolkitParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0391.md#sym-390034)

<a id="sym-397945"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 369 · prototype

```
FReply FNiagaraSystemToolkitParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0391.md#sym-390035)

<a id="sym-397946"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 371 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390036)

<a id="sym-397947"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 373 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390039)

<a id="sym-397948"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 375 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390040)

<a id="sym-397949"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 377 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetCanSetParameterCustomNamespaceModifierAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390041)

<a id="sym-397950"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 380 · prototype

```
TSharedRef<SWidget> FNiagaraSystemToolkitParameterPanelViewModel::CreateAddParameterMenuForAssignmentNode(UNiagaraNodeAssignment * AssignmentNode,const TSharedPtr<SComboButton> & AddButton)
```

[Разбор связанной реализации](symbols-0391.md#sym-390042)

<a id="sym-397951"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::DebugParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 382 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::DebugParameters(const TArray<FNiagaraParameterPanelItem> ItemToDuplicate) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390032)

<a id="sym-397952"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 384 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390014)

<a id="sym-397953"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::IsVariableSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 385 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::IsVariableSelected(const FNiagaraVariableBase & InVar) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390015)

<a id="sym-397954"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::RefreshDueToActiveDocumentChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 386 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::RefreshDueToActiveDocumentChanged()
```

[Разбор связанной реализации](symbols-0391.md#sym-390038)

<a id="sym-397955"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetSectionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 388 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetSectionEnabled(FText Section) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390017)

<a id="sym-397956"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetShowSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 390 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetShowSections() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 390–390

```
390 Возвращает true
```

<a id="sym-397957"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetNamespaceActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 391 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::GetNamespaceActive(const FName & InNamespace) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 391–391

```
391 Возвращает true
```

<a id="sym-397958"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetVariableObjectSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 393 · function

```
TSharedPtr<FNiagaraObjectSelection> FNiagaraSystemToolkitParameterPanelViewModel::GetVariableObjectSelection()
```

AST · строки 393–393

```
393 Возвращает VariableObjectSelection
```

<a id="sym-397959"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 395 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::SetActiveSection(int32 InSection)
```

[Разбор связанной реализации](symbols-0391.md#sym-390023)

<a id="sym-397960"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::IsCategoryExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 397 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::IsCategoryExpandedByDefault(const FNiagaraParameterPanelCategory & Category) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390050)

<a id="sym-397961"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::UsesCategoryFilteringForInitialExpansion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 398 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::UsesCategoryFilteringForInitialExpansion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 398–398

```
398 Возвращает true
```

<a id="sym-397962"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::UpdateCategoryExpansionState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 400 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::UpdateCategoryExpansionState(const FNiagaraParameterPanelCategory & Category,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0391.md#sym-390049)

<a id="sym-397963"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnINiagaraParameterPanelViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 402 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnINiagaraParameterPanelViewModelSelectionChanged(UNiagaraScriptVariable * InVar)
```

[Разбор связанной реализации](symbols-0391.md#sym-390013)

<a id="sym-397964"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::IncludeViewItemsInSelectParameterItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 403 · function

```
bool FNiagaraSystemToolkitParameterPanelViewModel::IncludeViewItemsInSelectParameterItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–403

```
403 Возвращает true
```

<a id="sym-397965"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::ShouldRouteThroughScratchParameterMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 407 · prototype

```
bool FNiagaraSystemToolkitParameterPanelViewModel::ShouldRouteThroughScratchParameterMap(const FNiagaraParameterPanelCategory * Category=nullptr,const FNiagaraVariableBase * Variable=nullptr)
```

[Разбор связанной реализации](symbols-0391.md#sym-390018)

<a id="sym-397966"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetAllGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 409 · prototype

```
const TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterPanelViewModel::GetAllGraphsConst() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390051)

<a id="sym-397967"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 411 · prototype

```
TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableGraphs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390052)

<a id="sym-397968"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterScriptGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 413 · prototype

```
TArray<TWeakObjectPtr<UNiagaraGraph>> FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterScriptGraphs() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390064)

<a id="sym-397969"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterHandles

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 415 · prototype

```
TArray<FNiagaraEmitterHandle * > FNiagaraSystemToolkitParameterPanelViewModel::GetEditableEmitterHandles() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390065)

<a id="sym-397970"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 417 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::AddScriptVariable(const UNiagaraScriptVariable * NewScriptVar)
```

[Разбор связанной реализации](symbols-0391.md#sym-390066)

<a id="sym-397971"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 419 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390068)

<a id="sym-397972"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 421 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::RemoveParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveId) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390069)

<a id="sym-397973"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 423 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnGraphChanged(const struct FEdGraphEditAction & InAction) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390070)

<a id="sym-397974"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 425 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRenamedExternally(const FNiagaraVariableBase & InOldVar,const FNiagaraVariableBase & InNewVar,UNiagaraEmitter * InOptionalEmitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390071)

<a id="sym-397975"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRemovedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 426 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::OnParameterRemovedExternally(const FNiagaraVariableBase & InOldVar,UNiagaraEmitter * InOptionalEmitter)
```

[Разбор связанной реализации](symbols-0391.md#sym-390074)

<a id="sym-397976"></a>

## FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 428 · prototype

```
void FNiagaraSystemToolkitParameterPanelViewModel::ReconcileOnGraphChangedBindings()
```

[Разбор связанной реализации](symbols-0391.md#sym-390075)

<a id="sym-397977"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::FNiagaraScriptToolkitParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 464 · prototype

```
FNiagaraScriptToolkitParameterPanelViewModel::FNiagaraScriptToolkitParameterPanelViewModel(TSharedPtr<FNiagaraScriptViewModel> InScriptViewModel)
```

[Разбор связанной реализации](symbols-0391.md#sym-390077)

Комментарий исходника

```
Construct a ScriptToolkit Parameter Panel View Model from a Script View Model.
```

<a id="sym-397978"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 466 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::Init(const FScriptToolkitUIContext & InUIContext)
```

[Разбор связанной реализации](symbols-0391.md#sym-390079)

<a id="sym-397979"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 468 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::Cleanup()
```

[Разбор связанной реализации](symbols-0391.md#sym-390078)

<a id="sym-397980"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 471 · function

```
const TArray<UNiagaraGraph * > FNiagaraScriptToolkitParameterPanelViewModel::GetEditableGraphsConst() const
```

Возвращает результат GetEditableGraphs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает GetEditableGraphs()
```

<a id="sym-397981"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 473 · prototype

```
const TArray<UNiagaraScriptVariable * > FNiagaraScriptToolkitParameterPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390109)

<a id="sym-397982"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 475 · prototype

```
const TArray<FNiagaraGraphParameterReference> FNiagaraScriptToolkitParameterPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390111)

<a id="sym-397983"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 477 · prototype

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraScriptToolkitParameterPanelViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390112)

<a id="sym-397984"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 481 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::AddParameter(FNiagaraVariable NewVariable,const FNiagaraParameterPanelCategory Category,const bool bRequestRename,const bool bMakeUniqueName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390080)

Комментарий исходника

```
~ Begin INiagaraParameterPanelViewModel interface
```

<a id="sym-397985"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 483 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::FindOrAddParameter(FNiagaraVariable Variable,const FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0391.md#sym-390081)

<a id="sym-397986"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 485 · prototype

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390082)

<a id="sym-397987"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 487 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::DeleteParameters(const TArray<FNiagaraParameterPanelItem> & ItemToDelete)
```

[Разбор связанной реализации](symbols-0391.md#sym-390083)

<a id="sym-397988"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 489 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::RenameParameter(const FNiagaraParameterPanelItem & ItemToRename,const FName NewName)
```

[Разбор связанной реализации](symbols-0391.md#sym-390084)

<a id="sym-397989"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::ChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 491 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::ChangeParameterType(const TArray<FNiagaraParameterPanelItem> ItemsToModify,const FNiagaraTypeDefinition NewType)
```

[Разбор связанной реализации](symbols-0391.md#sym-390085)

<a id="sym-397990"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::DuplicateParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 493 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::DuplicateParameters(const TArray<FNiagaraParameterPanelItem> ItemsToDuplicate)
```

[Разбор связанной реализации](symbols-0391.md#sym-390088)

<a id="sym-397991"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 495 · prototype

```
void FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390098)

<a id="sym-397992"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 497 · prototype

```
FReply FNiagaraScriptToolkitParameterPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0391.md#sym-390089)

<a id="sym-397993"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 499 · prototype

```
TSharedPtr<SWidget> FNiagaraScriptToolkitParameterPanelViewModel::CreateContextMenuForItems(const TArray<FNiagaraParameterPanelItem> & Items,const TSharedPtr<FUICommandList> & ToolkitCommands)
```

[Разбор связанной реализации](symbols-0391.md#sym-390090)

<a id="sym-397994"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetParameterContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 501 · prototype

```
FNiagaraParameterUtilities::EParameterContext FNiagaraScriptToolkitParameterPanelViewModel::GetParameterContext() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390097)

<a id="sym-397995"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 503 · prototype

```
TArray<FNiagaraVariable> FNiagaraScriptToolkitParameterPanelViewModel::GetEditableStaticSwitchParameters() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390110)

<a id="sym-397996"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetViewedParameterItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 505 · prototype

```
TArray<FNiagaraParameterPanelItem> FNiagaraScriptToolkitParameterPanelViewModel::GetViewedParameterItems() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390113)

<a id="sym-397997"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 507 · prototype

```
const TArray<FNiagaraParameterPanelCategory> & FNiagaraScriptToolkitParameterPanelViewModel::GetDefaultCategories() const
```

[Разбор связанной реализации](symbols-0391.md#sym-390099)

<a id="sym-397998"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetAllowMultiSelect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 509 · function

```
bool FNiagaraScriptToolkitParameterPanelViewModel::GetAllowMultiSelect() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 509–509

```
509 Возвращает true
```

<a id="sym-397999"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::GetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 512 · prototype

```
FMenuAndSearchBoxWidgets FNiagaraScriptToolkitParameterPanelViewModel::GetParameterMenu(FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0391.md#sym-390100)

<a id="sym-398000"></a>

## FNiagaraScriptToolkitParameterPanelViewModel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/NiagaraParameterPanelViewModel.h, строка 514 · prototype

```
FReply FNiagaraScriptToolkitParameterPanelViewModel::HandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0391.md#sym-390101)

