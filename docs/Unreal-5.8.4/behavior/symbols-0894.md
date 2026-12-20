# Записи 893001–894000

[По модулям](README.md) · [Предыдущий том](symbols-0893.md) · [Следующий том](symbols-0895.md)

<a id="sym-893001"></a>

## IRemoteControlModule::EndManualEditorTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 616 · prototype

```
int32 IRemoteControlModule::EndManualEditorTransaction(const FGuid & TransactionId)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893002"></a>

## IRemoteControlModule::GetEntityFactories

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 619 · prototype

```
const TMap<FName,TSharedPtr<IRemoteControlPropertyFactory>> & IRemoteControlModule::GetEntityFactories() const
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893003"></a>

## IRemoteControlModule::CanBeAccessedRemotely

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 625 · prototype

```
bool IRemoteControlModule::CanBeAccessedRemotely(UObject * InObject) const
```

Явное объявление · строки 625–625

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893004"></a>

## IRemoteControlModule::RegisterPropertyIdPropertyHandler

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 629 · function

```
TSharedRef<InPropertyIdPropertyHandlerType> IRemoteControlModule::RegisterPropertyIdPropertyHandler(InArgTypes &&...InArgs)
```

AST · строки 629–634

```
631 Объявляет — TSharedRef<InPropertyIdPropertyHandlerType> KeyPropertyHandler = MakeShared<InPropertyIdPropertyHandlerType>(Forward<InArgTypes>(InArgs)...);
632 Вызывает this->RegisterPropertyIdPropertyHandlerImpl(KeyPropertyHandler)
633 Возвращает KeyPropertyHandler
```

<a id="sym-893005"></a>

## IRemoteControlModule::GetPropertyIdHandlerFor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 636 · prototype

```
TSharedPtr<IPropertyIdHandler> IRemoteControlModule::GetPropertyIdHandlerFor(FProperty * InProperty)
```

Явное объявление · строки 636–636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893006"></a>

## IRemoteControlModule::RegisterPropertyIdPropertyHandlerImpl

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlModule.h, строка 639 · prototype

```
void IRemoteControlModule::RegisterPropertyIdPropertyHandlerImpl(const TSharedRef<IPropertyIdHandler> & InKeyPropertyHandler)
```

Явное объявление · строки 639–639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893007"></a>

## IRemoteControlPropertyHandle::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 28 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetPropertyHandle(FName PresetName,FGuid PropertyId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892401)

Комментарий исходника

```
Get the property handle based on field path
@param PresetName Preset Name
@param PropertyId Unique property Id
@param FieldPath full path to the property field. 
@note 

@return IRemoteControlPropertyHandle pointer or nullptr
```

<a id="sym-893008"></a>

## IRemoteControlPropertyHandle::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 38 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetPropertyHandle(FName PresetName,FName PropertyLabel)
```

[Разбор связанной реализации](symbols-0893.md#sym-892402)

Комментарий исходника

```
Get the property handle based on field path
@param PresetName Preset Name
@param PropertyLabel Exposed property label
@param FieldPath full path to the property field

@return IRemoteControlPropertyHandle pointer or nullptr
```

<a id="sym-893009"></a>

## IRemoteControlPropertyHandle::~IRemoteControlPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 41 · prototype

```
IRemoteControlPropertyHandle::~IRemoteControlPropertyHandle()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893010"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 51 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(float & OutValue) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893011"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 52 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(double & OutValue) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893012"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 53 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(bool & OutValue) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893013"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 54 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(int8 & OutValue) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893014"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 55 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(int16 & OutValue) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893015"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 56 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(int32 & OutValue) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893016"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 57 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(int64 & OutValue) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893017"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 58 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(uint8 & OutValue) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893018"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 59 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(uint16 & OutValue) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893019"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 60 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(uint32 & OutValue) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893020"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 61 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(uint64 & OutValue) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893021"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 62 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FString & OutValue) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893022"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 63 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FText & OutValue) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893023"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 64 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FName & OutValue) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893024"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 65 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FVector & OutValue) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893025"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 66 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FVector2D & OutValue) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893026"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 67 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FVector4 & OutValue) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893027"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 68 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FQuat & OutValue) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893028"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 69 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FRotator & OutValue) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893029"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 70 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FColor & OutValue) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893030"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 71 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(FLinearColor & OutValue) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893031"></a>

## IRemoteControlPropertyHandle::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 72 · prototype

```
bool IRemoteControlPropertyHandle::GetValue(UObject * & OutValue) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893032"></a>

## IRemoteControlPropertyHandle::GetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 73 · prototype

```
bool IRemoteControlPropertyHandle::GetValueInArray(UObject * & OutValue,int32 InIndex) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893033"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 83 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(float InValue)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893034"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 84 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(double InValue)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893035"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 85 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(bool InValue)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893036"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 86 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(int8 InValue)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893037"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 87 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(int16 InValue)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893038"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 88 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(int32 InValue)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893039"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 89 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(int64 InValue)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893040"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 90 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(uint8 InValue)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893041"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 91 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(uint16 InValue)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893042"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 92 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(uint32 InValue)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893043"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 93 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(uint64 InValue)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893044"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 94 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(const FString & InValue)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893045"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 95 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(const FText & InValue)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893046"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 96 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(const FName & InValue)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893047"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 97 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FVector InValue)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893048"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 98 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FVector2D InValue)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893049"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 99 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FVector4 InValue)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893050"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 100 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FQuat InValue)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893051"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 101 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FRotator InValue)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893052"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 102 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FColor InValue)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893053"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 103 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(FLinearColor InValue)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893054"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 104 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(const TCHAR * InValue)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893055"></a>

## IRemoteControlPropertyHandle::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 105 · prototype

```
bool IRemoteControlPropertyHandle::SetValue(UObject * InValue)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893056"></a>

## IRemoteControlPropertyHandle::SetValueInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 106 · prototype

```
bool IRemoteControlPropertyHandle::SetValueInArray(UObject * InValue,int32 InIndex)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893057"></a>

## IRemoteControlPropertyHandle::GetChildHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 116 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetChildHandle(FName ChildName,bool bRecurse=true) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893058"></a>

## IRemoteControlPropertyHandle::GetChildHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 124 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetChildHandle(int32 Index) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893059"></a>

## IRemoteControlPropertyHandle::GetNumChildren

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 129 · prototype

```
int32 IRemoteControlPropertyHandle::GetNumChildren() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893060"></a>

## IRemoteControlPropertyHandle::GetChildHandleByFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 138 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandle::GetChildHandleByFieldPath(const FString & InFieldPath)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893061"></a>

## IRemoteControlPropertyHandle::AsArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 145 · prototype

```
TSharedPtr<IRemoteControlPropertyHandleArray> IRemoteControlPropertyHandle::AsArray()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893062"></a>

## IRemoteControlPropertyHandle::AsSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 150 · prototype

```
TSharedPtr<IRemoteControlPropertyHandleSet> IRemoteControlPropertyHandle::AsSet()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893063"></a>

## IRemoteControlPropertyHandle::AsMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 155 · prototype

```
TSharedPtr<IRemoteControlPropertyHandleMap> IRemoteControlPropertyHandle::AsMap()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893064"></a>

## IRemoteControlPropertyHandle::GetRCProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 160 · prototype

```
TSharedPtr<FRemoteControlProperty> IRemoteControlPropertyHandle::GetRCProperty() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893065"></a>

## IRemoteControlPropertyHandle::GetIndexInArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 165 · prototype

```
int32 IRemoteControlPropertyHandle::GetIndexInArray() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893066"></a>

## IRemoteControlPropertyHandle::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 170 · prototype

```
FProperty * IRemoteControlPropertyHandle::GetProperty() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893067"></a>

## IRemoteControlPropertyHandle::GetParentProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 175 · prototype

```
FProperty * IRemoteControlPropertyHandle::GetParentProperty() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893068"></a>

## IRemoteControlPropertyHandle::GetFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 180 · prototype

```
const FString & IRemoteControlPropertyHandle::GetFieldPath() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893069"></a>

## IRemoteControlPropertyHandle::GetParentFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 185 · prototype

```
const FString & IRemoteControlPropertyHandle::GetParentFieldPath() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893070"></a>

## IRemoteControlPropertyHandle::ShouldGenerateTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 190 · prototype

```
bool IRemoteControlPropertyHandle::ShouldGenerateTransaction() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893071"></a>

## IRemoteControlPropertyHandle::SetGenerateTransaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 195 · prototype

```
void IRemoteControlPropertyHandle::SetGenerateTransaction(bool bInGenerateTransaction)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893072"></a>

## IRemoteControlPropertyHandleArray::~IRemoteControlPropertyHandleArray

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 204 · prototype

```
IRemoteControlPropertyHandleArray::~IRemoteControlPropertyHandleArray()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893073"></a>

## IRemoteControlPropertyHandleArray::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 209 · prototype

```
int32 IRemoteControlPropertyHandleArray::GetNumElements() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893074"></a>

## IRemoteControlPropertyHandleArray::GetElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 214 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandleArray::GetElement(int32 Index)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893075"></a>

## IRemoteControlPropertyHandleSet::~IRemoteControlPropertyHandleSet

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 223 · prototype

```
IRemoteControlPropertyHandleSet::~IRemoteControlPropertyHandleSet()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893076"></a>

## IRemoteControlPropertyHandleSet::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 228 · prototype

```
int32 IRemoteControlPropertyHandleSet::GetNumElements()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893077"></a>

## IRemoteControlPropertyHandleSet::FindElement

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 233 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandleSet::FindElement(const void * ElementToFind)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893078"></a>

## IRemoteControlPropertyHandleMap::~IRemoteControlPropertyHandleMap

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 242 · prototype

```
IRemoteControlPropertyHandleMap::~IRemoteControlPropertyHandleMap()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893079"></a>

## IRemoteControlPropertyHandleMap::GetNumElements

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 247 · prototype

```
int32 IRemoteControlPropertyHandleMap::GetNumElements()
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893080"></a>

## IRemoteControlPropertyHandleMap::Find

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/IRemoteControlPropertyHandle.h, строка 252 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> IRemoteControlPropertyHandleMap::Find(const void * KeyPtr)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893081"></a>

## FRCSignatureField::FRCSignatureField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 19 · prototype

```
FRCSignatureField::FRCSignatureField()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893082"></a>

## FRCSignatureField::CreateField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 21 · prototype

```
FRCSignatureField FRCSignatureField::CreateField(const FRCFieldPathInfo & InFieldPathInfo,const UObject * InOwnerObject,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891578)

<a id="sym-893083"></a>

## FRCSignatureField::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 23 · prototype

```
void FRCSignatureField::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891579)

<a id="sym-893084"></a>

## FRCSignatureField::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 25 · function

```
bool FRCSignatureField::operator ==(const FRCSignatureField & InOtherField) const
```

AST · строки 25–30

```
27 Возвращает FieldPath == InOtherField.FieldPath && ObjectRelativePath == InOtherField.ObjectRelativePath && SupportedClass == InOtherField.SupportedClass
```

<a id="sym-893085"></a>

## FRCSignature::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 62 · function

```
bool FRCSignature::operator ==(const FGuid & InSignatureId) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InSignatureId.

AST · строки 62–65

```
64 Возвращает Id == InSignatureId
```

<a id="sym-893086"></a>

## FRCSignature::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 67 · prototype

```
void FRCSignature::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891580)

<a id="sym-893087"></a>

## FRCSignature::AddFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 73 · prototype

```
int32 FRCSignature::AddFields(TConstArrayView<FRCSignatureField> InFields)
```

[Разбор связанной реализации](symbols-0892.md#sym-891581)

Комментарий исходника

```
Adds the given fields to this signature and ensuring no repeated field is present
@return the number of new fields added
```

<a id="sym-893088"></a>

## FRCSignature::ApplySignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignature.h, строка 81 · prototype

```
int32 FRCSignature::ApplySignature(URemoteControlPreset * InPreset,TConstArrayView<TWeakObjectPtr<UObject>> InObjects) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891582)

Комментарий исходника

```
Applies this Signature to the given Objects by exposing all this Signature's fields to the given preset
@param InPreset the preset where these properties will be exposed to
@param InObjects the objects whose properties or properties of its subojects to expose
@return the number of properties affected in total
```

<a id="sym-893089"></a>

## FRCSignatureAction::~FRCSignatureAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureAction.h, строка 62 · prototype

```
FRCSignatureAction::~FRCSignatureAction()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893090"></a>

## FRCSignatureAction::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureAction.h, строка 68 · function

```
void FRCSignatureAction::Initialize(const FRCSignatureField & InField)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-893091"></a>

## FRCSignatureAction::IsSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureAction.h, строка 77 · function

```
bool FRCSignatureAction::IsSupported(const FRCSignatureField & InField) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-893092"></a>

## FRCSignatureAction::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureAction.h, строка 87 · function

```
bool FRCSignatureAction::Execute(const FRCSignatureActionContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-893093"></a>

## FRCSignatureAction::PostEditChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureAction.h, строка 94 · function

```
void FRCSignatureAction::PostEditChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-893094"></a>

## FRCSignatureAction::GetIcon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureAction.h, строка 99 · function

```
FRCSignatureActionIcon FRCSignatureAction::GetIcon() const
```

Возвращает результат FRCSignatureActionIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FRCSignatureActionIcon()
```

<a id="sym-893095"></a>

## FRCSignatureActionInstance::FRCSignatureActionInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 24 · prototype

```
FRCSignatureActionInstance::FRCSignatureActionInstance()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893096"></a>

## FRCSignatureActionInstance::FRCSignatureActionInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 26 · prototype

```
FRCSignatureActionInstance::FRCSignatureActionInstance(const UScriptStruct * InScriptStruct,const FRCSignatureField & InFieldOwner)
```

[Разбор связанной реализации](symbols-0892.md#sym-891583)

<a id="sym-893097"></a>

## FRCSignatureActionInstance::GetAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 28 · prototype

```
const FRCSignatureAction * FRCSignatureActionInstance::GetAction() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891584)

<a id="sym-893098"></a>

## FRCSignatureActionInstance::MakeStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 30 · prototype

```
TSharedRef<FStructOnScope> FRCSignatureActionInstance::MakeStructOnScope()
```

[Разбор связанной реализации](symbols-0892.md#sym-891585)

<a id="sym-893099"></a>

## FRCSignatureActionInstance::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 32 · prototype

```
void FRCSignatureActionInstance::PostLoad(const FRCSignatureField & InFieldOwner)
```

[Разбор связанной реализации](symbols-0892.md#sym-891586)

<a id="sym-893100"></a>

## FRCSignatureActionInstance::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 34 · prototype

```
bool FRCSignatureActionInstance::Execute(const FRCSignatureActionContext & InContext) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891587)

<a id="sym-893101"></a>

## FRCSignatureActionInstance::PostEditChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureActionInstance.h, строка 37 · prototype

```
void FRCSignatureActionInstance::PostEditChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0892.md#sym-891588)

<a id="sym-893102"></a>

## URCSignatureRegistry::GetSignatures

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 15 · function

```
TConstArrayView<FRCSignature> URCSignatureRegistry::GetSignatures() const
```

AST · строки 15–18

```
17 Возвращает Signatures
```

<a id="sym-893103"></a>

## URCSignatureRegistry::FindSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 25 · prototype

```
const FRCSignature * URCSignatureRegistry::FindSignature(const FGuid & InSignatureId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891589)

Комментарий исходника

```
Find an existing Signature matching the given id
@param InSignatureId the id of the signature to find
@return const pointer to the signature if found, nullptr otherwise
```

<a id="sym-893104"></a>

## URCSignatureRegistry::FindSignatureMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 32 · prototype

```
FRCSignature * URCSignatureRegistry::FindSignatureMutable(const FGuid & InSignatureId)
```

[Разбор связанной реализации](symbols-0892.md#sym-891590)

Комментарий исходника

```
Find an existing Signature matching the given id
@param InSignatureId the id of the signature to find
@return pointer to the signature if found, nullptr otherwise
```

<a id="sym-893105"></a>

## URCSignatureRegistry::AddSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 35 · prototype

```
FRCSignature & URCSignatureRegistry::AddSignature()
```

[Разбор связанной реализации](symbols-0892.md#sym-891591)

Комментарий исходника

```
Adds a new Signature to this registry
```

<a id="sym-893106"></a>

## URCSignatureRegistry::RemoveSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 42 · prototype

```
int32 URCSignatureRegistry::RemoveSignature(const FGuid & InSignatureId)
```

[Разбор связанной реализации](symbols-0892.md#sym-891592)

Комментарий исходника

```
Removes the Signature with the matching Signature Id
@param InSignatureId the id of the signature to remove
@return the number of signatures removed
```

<a id="sym-893107"></a>

## URCSignatureRegistry::EmptySignatures

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 45 · prototype

```
void URCSignatureRegistry::EmptySignatures()
```

[Разбор связанной реализации](symbols-0892.md#sym-891594)

Комментарий исходника

```
Removes all the Signature in this registry
```

<a id="sym-893108"></a>

## URCSignatureRegistry::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCSignatureRegistry.h, строка 48 · prototype

```
void URCSignatureRegistry::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891595)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-893109"></a>

## URCVirtualPropertyBase::GetContainerPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 32 · prototype

```
const uint8 * URCVirtualPropertyBase::GetContainerPtr() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891598)

Комментарий исходника

```
Return pointer to memory const container
```

<a id="sym-893110"></a>

## URCVirtualPropertyBase::GetContainerPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 35 · prototype

```
uint8 * URCVirtualPropertyBase::GetContainerPtr()
```

[Разбор связанной реализации](symbols-0892.md#sym-891599)

Комментарий исходника

```
Return pointer to memory container
```

<a id="sym-893111"></a>

## URCVirtualPropertyBase::GetValuePtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 38 · prototype

```
const uint8 * URCVirtualPropertyBase::GetValuePtr() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891600)

Комментарий исходника

```
Return pointer to const value
```

<a id="sym-893112"></a>

## URCVirtualPropertyBase::GetValuePtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 41 · prototype

```
uint8 * URCVirtualPropertyBase::GetValuePtr()
```

[Разбор связанной реализации](symbols-0892.md#sym-891601)

Комментарий исходника

```
Return pointer to value
```

<a id="sym-893113"></a>

## URCVirtualPropertyBase::GetBagPropertyDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 44 · prototype

```
const FPropertyBagPropertyDesc * URCVirtualPropertyBase::GetBagPropertyDesc() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891602)

Комментарий исходника

```
Return Pointer to Bag Property Description
```

<a id="sym-893114"></a>

## URCVirtualPropertyBase::GetPropertyBagInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 47 · prototype

```
const FInstancedPropertyBag * URCVirtualPropertyBase::GetPropertyBagInstance() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891603)

Комментарий исходника

```
Pointer to Instanced property which is holds  bag of properties
```

<a id="sym-893115"></a>

## URCVirtualPropertyBase::OnPreChangePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 50 · function

```
void URCVirtualPropertyBase::OnPreChangePropertyValue()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-893116"></a>

## URCVirtualPropertyBase::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 53 · function

```
void URCVirtualPropertyBase::OnModifyPropertyValue()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-893117"></a>

## URCVirtualPropertyBase::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 57 · function

```
void URCVirtualPropertyBase::Init()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-893118"></a>

## URCVirtualPropertyBase::InitPropertyBagPropertyDescription

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 59 · function

```
void URCVirtualPropertyBase::InitPropertyBagPropertyDescription(FPropertyBagPropertyDesc & InOutPropertyDesc)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-893119"></a>

## URCVirtualPropertyBase::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 65 · function

```
void URCVirtualPropertyBase::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-893120"></a>

## URCVirtualPropertyBase::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 68 · prototype

```
const FProperty * URCVirtualPropertyBase::GetProperty() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891596)

Комментарий исходника

```
Returns const FProperty for this RC virtual property
```

<a id="sym-893121"></a>

## URCVirtualPropertyBase::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 71 · prototype

```
FProperty * URCVirtualPropertyBase::GetProperty()
```

[Разбор связанной реализации](symbols-0892.md#sym-891597)

Комментарий исходника

```
Returns FProperty for this RC virtual property
```

<a id="sym-893122"></a>

## URCVirtualPropertyBase::GetValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 74 · prototype

```
EPropertyBagPropertyType URCVirtualPropertyBase::GetValueType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891604)

Комментарий исходника

```
Return property bag property type
```

<a id="sym-893123"></a>

## URCVirtualPropertyBase::GetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 81 · prototype

```
FString URCVirtualPropertyBase::GetMetadataValue(FName Key) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891605)

Комментарий исходника

```
Get the meta-data matching the given key.
NOTE: This meta-data is available at runtime and is different from the property bag property's meta-data
@return the value mapped to the key
```

<a id="sym-893124"></a>

## URCVirtualPropertyBase::SetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 87 · prototype

```
void URCVirtualPropertyBase::SetMetadataValue(FName Key,FString Data)
```

[Разбор связанной реализации](symbols-0892.md#sym-891606)

Комментарий исходника

```
Adds/sets the meta-data with the given key and value.
NOTE: This meta-data is available at runtime and is different from the property bag property's meta-data
```

<a id="sym-893125"></a>

## URCVirtualPropertyBase::RemoveMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 93 · prototype

```
void URCVirtualPropertyBase::RemoveMetadataValue(FName Key)
```

[Разбор связанной реализации](symbols-0892.md#sym-891607)

Комментарий исходника

```
Removes the meta-data matching the given key.
NOTE: This meta-data is available at runtime and is different from the property bag property's meta-data
```

<a id="sym-893126"></a>

## URCVirtualPropertyBase::GetValueTypeObjectWeakPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 96 · prototype

```
const UObject * URCVirtualPropertyBase::GetValueTypeObjectWeakPtr() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891608)

Комментарий исходника

```
Return pointer to object that defines the Enum, Struct, or Class.
```

<a id="sym-893127"></a>

## URCVirtualPropertyBase::SerializeToBackend

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 103 · prototype

```
void URCVirtualPropertyBase::SerializeToBackend(IStructSerializerBackend & OutBackend)
```

[Разбор связанной реализации](symbols-0892.md#sym-891609)

Комментарий исходника

```
Serialize Virtual Property to given Backend

@param OutBackend Struct Serialize Backend
```

<a id="sym-893128"></a>

## URCVirtualPropertyBase::DeserializeFromBackend

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 110 · prototype

```
bool URCVirtualPropertyBase::DeserializeFromBackend(IStructDeserializerBackend & InBackend)
```

[Разбор связанной реализации](symbols-0892.md#sym-891610)

Комментарий исходника

```
Deserialize Virtual Property from a given Backend

@param InBackend  - Deserializer containing a payload with value data
```

<a id="sym-893129"></a>

## URCVirtualPropertyBase::IsNumericType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 113 · prototype

```
bool URCVirtualPropertyBase::IsNumericType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891613)

Комментарий исходника

```
Whether this Virtual Property is a numeric type, i.e. an Integral or Floating point type
```

<a id="sym-893130"></a>

## URCVirtualPropertyBase::IsVectorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 116 · prototype

```
bool URCVirtualPropertyBase::IsVectorType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891614)

Комментарий исходника

```
Whether this Virtual Property represents an FVector
```

<a id="sym-893131"></a>

## URCVirtualPropertyBase::IsVector2DType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 119 · prototype

```
bool URCVirtualPropertyBase::IsVector2DType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891615)

Комментарий исходника

```
Whether this Virtual Property represents an FVector2D
```

<a id="sym-893132"></a>

## URCVirtualPropertyBase::IsColorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 122 · prototype

```
bool URCVirtualPropertyBase::IsColorType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891616)

Комментарий исходника

```
Whether this Virtual Property represents an FColor
```

<a id="sym-893133"></a>

## URCVirtualPropertyBase::IsLinearColorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 125 · prototype

```
bool URCVirtualPropertyBase::IsLinearColorType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891617)

Комментарий исходника

```
Whether this Virtual Property represents an FColor
```

<a id="sym-893134"></a>

## URCVirtualPropertyBase::IsRotatorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 128 · prototype

```
bool URCVirtualPropertyBase::IsRotatorType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891618)

Комментарий исходника

```
Whether this Virtual Property represents an FRotator
```

<a id="sym-893135"></a>

## URCVirtualPropertyBase::IsValueEqual

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 131 · prototype

```
bool URCVirtualPropertyBase::IsValueEqual(URCVirtualPropertyBase * InVirtualProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891619)

Комментарий исходника

```
Compare this virtual property value with given property value
```

<a id="sym-893136"></a>

## URCVirtualPropertyBase::IsValueGreaterThan

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 134 · prototype

```
bool URCVirtualPropertyBase::IsValueGreaterThan(URCVirtualPropertyBase * InVirtualProperty) const
```

Комментарий исходника

```
Operator > comparison of self with a given virtual property
```

<a id="sym-893137"></a>

## URCVirtualPropertyBase::IsValueGreaterThanOrEqualTo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 137 · prototype

```
bool URCVirtualPropertyBase::IsValueGreaterThanOrEqualTo(URCVirtualPropertyBase * InVirtualProperty) const
```

Комментарий исходника

```
Operator >= comparison of self with a given virtual property
```

<a id="sym-893138"></a>

## URCVirtualPropertyBase::IsValueLesserThan

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 140 · prototype

```
bool URCVirtualPropertyBase::IsValueLesserThan(URCVirtualPropertyBase * InVirtualProperty) const
```

Комментарий исходника

```
Operator < comparison of self with a given virtual property
```

<a id="sym-893139"></a>

## URCVirtualPropertyBase::IsValueLesserThanOrEqualTo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 143 · prototype

```
bool URCVirtualPropertyBase::IsValueLesserThanOrEqualTo(URCVirtualPropertyBase * InVirtualProperty) const
```

Комментарий исходника

```
Operator <= comparison of self with a given virtual property
```

<a id="sym-893140"></a>

## URCVirtualPropertyBase::CopyCompleteValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 152 · prototype

```
bool URCVirtualPropertyBase::CopyCompleteValue(const FProperty * InTargetProperty,uint8 * InTargetValuePtr)
```

[Разбор связанной реализации](symbols-0892.md#sym-891620)

Комментарий исходника

```
Copy this virtual property's data onto a given FProperty

@param InTargetProperty - The property onto which our value is to be copied
@param InTargetValuePtr - The memory location for the target property

@return true if copied successfully
```

<a id="sym-893141"></a>

## URCVirtualPropertyBase::CopyCompleteValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 162 · prototype

```
bool URCVirtualPropertyBase::CopyCompleteValue(const FProperty * InTargetProperty,uint8 * InTargetValuePtr,bool bPassByteEnumPropertyComparison)
```

[Разбор связанной реализации](symbols-0892.md#sym-891621)

Комментарий исходника

```
Copy this virtual property's data onto a given FProperty

@param InTargetProperty - The property onto which our value is to be copied
@param InTargetValuePtr - The memory location for the target property
@param bPassByteEnumPropertyComparison - Go to the copy if the Property and the Target property are Enum and Byte

@return true if copied successfully
```

<a id="sym-893142"></a>

## URCVirtualPropertyBase::CopyCompleteValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 170 · prototype

```
bool URCVirtualPropertyBase::CopyCompleteValue(URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891622)

Комментарий исходника

```
Copy this virtual property's data onto a given Virtual Property

@param InVirtualProperty - The virtual property onto which our value is to be copied

@return true if copied successfully
```

<a id="sym-893143"></a>

## URCVirtualPropertyBase::GetValueBool

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 174 · prototype

```
bool URCVirtualPropertyBase::GetValueBool(bool & OutBoolValue) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891629)

Комментарий исходника

```
Get Bool value from Virtual Property
```

<a id="sym-893144"></a>

## URCVirtualPropertyBase::GetValueInt8

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 178 · prototype

```
bool URCVirtualPropertyBase::GetValueInt8(int8 & OutInt8) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891630)

Комментарий исходника

```
Get Int8 value from Virtual Property
```

<a id="sym-893145"></a>

## URCVirtualPropertyBase::GetValueByte

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 182 · prototype

```
bool URCVirtualPropertyBase::GetValueByte(uint8 & OutByte) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891631)

Комментарий исходника

```
Get Byte value from Virtual Property
```

<a id="sym-893146"></a>

## URCVirtualPropertyBase::GetValueEnum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 186 · prototype

```
bool URCVirtualPropertyBase::GetValueEnum(uint8 & OutByte) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891632)

Комментарий исходника

```
Get raw Enum value from Virtual Property
```

<a id="sym-893147"></a>

## URCVirtualPropertyBase::GetValueInt16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 190 · prototype

```
bool URCVirtualPropertyBase::GetValueInt16(int16 & OutInt16) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891633)

Комментарий исходника

```
Get Int16 value from Virtual Property
```

<a id="sym-893148"></a>

## URCVirtualPropertyBase::GetValueUint16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 194 · prototype

```
bool URCVirtualPropertyBase::GetValueUint16(uint16 & OutUInt16) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891634)

Комментарий исходника

```
Get Uint16 value from Virtual Property
```

<a id="sym-893149"></a>

## URCVirtualPropertyBase::GetValueInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 198 · prototype

```
bool URCVirtualPropertyBase::GetValueInt32(int32 & OutInt32) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891635)

Комментарий исходника

```
Get Int32 value from Virtual Property
```

<a id="sym-893150"></a>

## URCVirtualPropertyBase::GetValueUInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 202 · prototype

```
bool URCVirtualPropertyBase::GetValueUInt32(uint32 & OutUInt32) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891636)

Комментарий исходника

```
Get Uint32 value from Virtual Property
```

<a id="sym-893151"></a>

## URCVirtualPropertyBase::GetValueInt64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 206 · prototype

```
bool URCVirtualPropertyBase::GetValueInt64(int64 & OuyInt64) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891637)

Комментарий исходника

```
Get Int64 value from Virtual Property
```

<a id="sym-893152"></a>

## URCVirtualPropertyBase::GetValueUint64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 210 · prototype

```
bool URCVirtualPropertyBase::GetValueUint64(uint64 & OuyUInt64) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891638)

Комментарий исходника

```
Get Uint64 value from Virtual Property
```

<a id="sym-893153"></a>

## URCVirtualPropertyBase::GetValueFloat

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 214 · prototype

```
bool URCVirtualPropertyBase::GetValueFloat(float & OutFloat) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891639)

Комментарий исходника

```
Get Float value from Virtual Property
```

<a id="sym-893154"></a>

## URCVirtualPropertyBase::GetValueDouble

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 218 · prototype

```
bool URCVirtualPropertyBase::GetValueDouble(double & OutDouble) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891640)

Комментарий исходника

```
Get Double value from Virtual Property
```

<a id="sym-893155"></a>

## URCVirtualPropertyBase::GetValueString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 222 · prototype

```
bool URCVirtualPropertyBase::GetValueString(FString & OutStringValue) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891641)

Комментарий исходника

```
Get String value from Virtual Property
```

<a id="sym-893156"></a>

## URCVirtualPropertyBase::GetValueName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 226 · prototype

```
bool URCVirtualPropertyBase::GetValueName(FName & OutNameValue) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891642)

Комментарий исходника

```
Get Name value from Virtual Property
```

<a id="sym-893157"></a>

## URCVirtualPropertyBase::GetValueText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 230 · prototype

```
bool URCVirtualPropertyBase::GetValueText(FText & OutTextValue) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891643)

Комментарий исходника

```
Get Text value from Virtual Property
```

<a id="sym-893158"></a>

## URCVirtualPropertyBase::GetValueNumericInteger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 234 · prototype

```
bool URCVirtualPropertyBase::GetValueNumericInteger(int64 & OutInt64Value) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891644)

Комментарий исходника

```
Get Numeric value from Virtual Property
```

<a id="sym-893159"></a>

## URCVirtualPropertyBase::GetValueVector

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 238 · prototype

```
bool URCVirtualPropertyBase::GetValueVector(FVector & OutVector) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891645)

Комментарий исходника

```
Get Vector value from Virtual Property
```

<a id="sym-893160"></a>

## URCVirtualPropertyBase::GetValueVector2D

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 242 · prototype

```
bool URCVirtualPropertyBase::GetValueVector2D(FVector2D & OutVector2D) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891646)

Комментарий исходника

```
Get Vector2D value from Virtual Property
```

<a id="sym-893161"></a>

## URCVirtualPropertyBase::GetValueRotator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 246 · prototype

```
bool URCVirtualPropertyBase::GetValueRotator(FRotator & OutRotator) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891647)

Комментарий исходника

```
Get Rotator value from Virtual Property
```

<a id="sym-893162"></a>

## URCVirtualPropertyBase::GetValueColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 250 · prototype

```
bool URCVirtualPropertyBase::GetValueColor(FColor & OutColor) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891648)

Комментарий исходника

```
Get Color value from Virtual Property
```

<a id="sym-893163"></a>

## URCVirtualPropertyBase::GetValueLinearColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 254 · prototype

```
bool URCVirtualPropertyBase::GetValueLinearColor(FLinearColor & OutLinearColor) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891649)

Комментарий исходника

```
Get LinearColor value from Virtual Property
```

<a id="sym-893164"></a>

## URCVirtualPropertyBase::GetValueObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 258 · prototype

```
UObject * URCVirtualPropertyBase::GetValueObject() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891650)

Комментарий исходника

```
Get Object value from Virtual Property
```

<a id="sym-893165"></a>

## URCVirtualPropertyBase::GetDisplayValueAsString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 264 · prototype

```
FString URCVirtualPropertyBase::GetDisplayValueAsString() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891651)

Комментарий исходника

```
Infers correct type internally, fetches value from memory and returns the value as a string 
that can be immediately used for dispaly (without needing to create a generic readonly property widget)
```

<a id="sym-893166"></a>

## URCVirtualPropertyBase::SetValueBool

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 268 · prototype

```
bool URCVirtualPropertyBase::SetValueBool(const bool InBoolValue)
```

[Разбор связанной реализации](symbols-0892.md#sym-891652)

Комментарий исходника

```
Set Bool value from Virtual Property
```

<a id="sym-893167"></a>

## URCVirtualPropertyBase::SetValueInt8

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 272 · prototype

```
bool URCVirtualPropertyBase::SetValueInt8(const int8 InInt8)
```

[Разбор связанной реализации](symbols-0892.md#sym-891653)

Комментарий исходника

```
Set Int8 value from Virtual Property
```

<a id="sym-893168"></a>

## URCVirtualPropertyBase::SetValueByte

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 276 · prototype

```
bool URCVirtualPropertyBase::SetValueByte(const uint8 InByte)
```

[Разбор связанной реализации](symbols-0892.md#sym-891654)

Комментарий исходника

```
Set Byte value from Virtual Property
```

<a id="sym-893169"></a>

## URCVirtualPropertyBase::SetValueInt16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 280 · prototype

```
bool URCVirtualPropertyBase::SetValueInt16(const int16 InInt16)
```

[Разбор связанной реализации](symbols-0892.md#sym-891655)

Комментарий исходника

```
Set Int16 value from Virtual Property
```

<a id="sym-893170"></a>

## URCVirtualPropertyBase::SetValueUint16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 284 · prototype

```
bool URCVirtualPropertyBase::SetValueUint16(const uint16 InUInt16)
```

[Разбор связанной реализации](symbols-0892.md#sym-891656)

Комментарий исходника

```
Set Uint16 value from Virtual Property
```

<a id="sym-893171"></a>

## URCVirtualPropertyBase::SetValueInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 288 · prototype

```
bool URCVirtualPropertyBase::SetValueInt32(const int32 InInt32)
```

[Разбор связанной реализации](symbols-0892.md#sym-891657)

Комментарий исходника

```
Set Int32 value from Virtual Property
```

<a id="sym-893172"></a>

## URCVirtualPropertyBase::SetValueUInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 292 · prototype

```
bool URCVirtualPropertyBase::SetValueUInt32(const uint32 InUInt32)
```

[Разбор связанной реализации](symbols-0892.md#sym-891658)

Комментарий исходника

```
Set Uint32 value from Virtual Property
```

<a id="sym-893173"></a>

## URCVirtualPropertyBase::SetValueInt64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 296 · prototype

```
bool URCVirtualPropertyBase::SetValueInt64(const int64 InInt64)
```

[Разбор связанной реализации](symbols-0892.md#sym-891659)

Комментарий исходника

```
Set Int64 value from Virtual Property
```

<a id="sym-893174"></a>

## URCVirtualPropertyBase::SetValueUint64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 300 · prototype

```
bool URCVirtualPropertyBase::SetValueUint64(const uint64 InUInt64)
```

[Разбор связанной реализации](symbols-0892.md#sym-891660)

Комментарий исходника

```
Set Uint64 value from Virtual Property
```

<a id="sym-893175"></a>

## URCVirtualPropertyBase::SetValueFloat

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 304 · prototype

```
bool URCVirtualPropertyBase::SetValueFloat(const float InFloat)
```

[Разбор связанной реализации](symbols-0892.md#sym-891661)

Комментарий исходника

```
Set Float value from Virtual Property
```

<a id="sym-893176"></a>

## URCVirtualPropertyBase::SetValueDouble

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 308 · prototype

```
bool URCVirtualPropertyBase::SetValueDouble(const double InDouble)
```

[Разбор связанной реализации](symbols-0892.md#sym-891662)

Комментарий исходника

```
Set Double value from Virtual Property
```

<a id="sym-893177"></a>

## URCVirtualPropertyBase::SetValueString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 312 · prototype

```
bool URCVirtualPropertyBase::SetValueString(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0892.md#sym-891663)

Комментарий исходника

```
Set String value from Virtual Property
```

<a id="sym-893178"></a>

## URCVirtualPropertyBase::SetValueName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 316 · prototype

```
bool URCVirtualPropertyBase::SetValueName(const FName & InNameValue)
```

[Разбор связанной реализации](symbols-0892.md#sym-891664)

Комментарий исходника

```
Set Name value from Virtual Property
```

<a id="sym-893179"></a>

## URCVirtualPropertyBase::SetValueText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 320 · prototype

```
bool URCVirtualPropertyBase::SetValueText(const FText & InTextValue)
```

[Разбор связанной реализации](symbols-0892.md#sym-891665)

Комментарий исходника

```
Set Text value from Virtual Property
```

<a id="sym-893180"></a>

## URCVirtualPropertyBase::SetValueNumericInteger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 324 · prototype

```
bool URCVirtualPropertyBase::SetValueNumericInteger(const int64 InInt64Value)
```

[Разбор связанной реализации](symbols-0892.md#sym-891666)

Комментарий исходника

```
Set Numeric value from Virtual Property
```

<a id="sym-893181"></a>

## URCVirtualPropertyBase::SetValueVector

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 328 · prototype

```
bool URCVirtualPropertyBase::SetValueVector(const FVector & InVector)
```

[Разбор связанной реализации](symbols-0892.md#sym-891667)

Комментарий исходника

```
Set Vector value from Virtual Property
```

<a id="sym-893182"></a>

## URCVirtualPropertyBase::SetValueVector2D

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 332 · prototype

```
bool URCVirtualPropertyBase::SetValueVector2D(const FVector2D & InVector2D)
```

[Разбор связанной реализации](symbols-0892.md#sym-891668)

Комментарий исходника

```
Set Vector2D value from Virtual Property
```

<a id="sym-893183"></a>

## URCVirtualPropertyBase::SetValueRotator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 336 · prototype

```
bool URCVirtualPropertyBase::SetValueRotator(const FRotator & InRotator)
```

[Разбор связанной реализации](symbols-0892.md#sym-891669)

Комментарий исходника

```
Set Rotator value from Virtual Property
```

<a id="sym-893184"></a>

## URCVirtualPropertyBase::SetValueColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 340 · prototype

```
bool URCVirtualPropertyBase::SetValueColor(const FColor & InColor)
```

[Разбор связанной реализации](symbols-0892.md#sym-891670)

Комментарий исходника

```
Set Color value from Virtual Property
```

<a id="sym-893185"></a>

## URCVirtualPropertyBase::SetValueLinearColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 344 · prototype

```
bool URCVirtualPropertyBase::SetValueLinearColor(const FLinearColor & InLinearColor)
```

[Разбор связанной реализации](symbols-0892.md#sym-891671)

Комментарий исходника

```
Set LinearColor value from Virtual Property
```

<a id="sym-893186"></a>

## URCVirtualPropertyBase::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 348 · prototype

```
FName URCVirtualPropertyBase::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891672)

Комментарий исходника

```
Get FProperty Name
```

<a id="sym-893187"></a>

## URCVirtualPropertyBase::GetVirtualPropertyTypeDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 351 · prototype

```
FName URCVirtualPropertyBase::GetVirtualPropertyTypeDisplayName(const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891673)

Комментарий исходника

```
Fetches a user-friendly representation of the Virtual Property's type name (i.e. Controller type), given a Property Bag type and value object (for structures)
```

<a id="sym-893188"></a>

## URCVirtualPropertyBase::SetDisplayIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 354 · prototype

```
void URCVirtualPropertyBase::SetDisplayIndex(const int32 InDisplayIndex)
```

[Разбор связанной реализации](symbols-0892.md#sym-891674)

Комментарий исходника

```
Updates the display index of the virtual property (transaction aware)
```

<a id="sym-893189"></a>

## URCVirtualPropertyBase::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 356 · function

```
void URCVirtualPropertyBase::UpdateEntityUsage(const URemoteControlPreset * InPreset,TMap<FGuid,TSet<UObject * >> & InEntityToBehavior) const
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-893190"></a>

## URCVirtualPropertyInContainer::GetPropertyBagInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 402 · prototype

```
const FInstancedPropertyBag * URCVirtualPropertyInContainer::GetPropertyBagInstance() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891675)

Комментарий исходника

```
~ Begin URCVirtualPropertyBase interface
```

<a id="sym-893191"></a>

## URCVirtualPropertySelfContainer::AddProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 429 · prototype

```
void URCVirtualPropertySelfContainer::AddProperty(const FName InPropertyName,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-0892.md#sym-891676)

Комментарий исходника

```
Adds a new property to the bag. If property with this name already in bag the function just return

@param InPropertyName				Name of the property
@param InValueType					Property Type
@param InValueTypeObject				Property Type object if exists
```

<a id="sym-893192"></a>

## URCVirtualPropertySelfContainer::DuplicateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 439 · prototype

```
bool URCVirtualPropertySelfContainer::DuplicateProperty(const FName & InPropertyName,const FProperty * InSourceProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891677)

Комментарий исходника

```
Duplicates property from give Property. If property with this name already in bag the function just return

@param InPropertyName				Name of the property
@param InSourceProperty				Source FProperty for duplication

@return true if property duplicated successfully
```

<a id="sym-893193"></a>

## URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 450 · prototype

```
bool URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy(const FName & InPropertyName,const FProperty * InSourceProperty,const uint8 * InSourceContainerPtr)
```

[Разбор связанной реализации](symbols-0892.md#sym-891678)

Комментарий исходника

```
Duplicates property from give Property and copy the value. If property with this name already in bag the function just return

@param InPropertyName				Name of the property
@param InSourceProperty				Source FProperty for duplication
@param InSourceContainerPtr			Pointer to source container

@return true if property duplicated and value copied successfully
```

<a id="sym-893194"></a>

## URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 459 · prototype

```
bool URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy(URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891679)

Комментарий исходника

```
Duplicates property from given Virtual Property. If property with this name already in bag the function just return

@param InVirtualProperty				Virtual Property to duplicate from

@return true if property duplicated and value copied successfully
```

<a id="sym-893195"></a>

## URCVirtualPropertySelfContainer::UpdateValueWithProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 469 · prototype

```
bool URCVirtualPropertySelfContainer::UpdateValueWithProperty(const FProperty * InProperty,const void * InPropertyContainer)
```

[Разбор связанной реализации](symbols-0892.md#sym-891680)

Комментарий исходника

```
Update property bag value using the property and the container passed.

@param InProperty Property used to update the bag property value
@param InPropertyContainer Container to take the value using the property

@return true if SetValue of the bag returned Success otherwise false
```

<a id="sym-893196"></a>

## URCVirtualPropertySelfContainer::UpdateValueWithProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 478 · prototype

```
bool URCVirtualPropertySelfContainer::UpdateValueWithProperty(const URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891681)

Комментарий исходника

```
Update property bag value using URCVirtualPropertyBase passed.

@param InVirtualProperty Virtual Property to update from

@return true if value copied successfully
```

<a id="sym-893197"></a>

## URCVirtualPropertySelfContainer::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 481 · prototype

```
void URCVirtualPropertySelfContainer::Reset()
```

[Разбор связанной реализации](symbols-0892.md#sym-891682)

Комментарий исходника

```
Resets the property bag instance to empty and remove Virtual Property data
```

<a id="sym-893198"></a>

## URCVirtualPropertySelfContainer::CreateStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 484 · prototype

```
TSharedPtr<FStructOnScope> URCVirtualPropertySelfContainer::CreateStructOnScope()
```

[Разбор связанной реализации](symbols-0892.md#sym-891684)

Комментарий исходника

```
Creates new Struct on Scope for this Property Bag UStruct and Memory
```

<a id="sym-893199"></a>

## URCVirtualPropertySelfContainer::GetPropertyBagInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualProperty.h, строка 488 · prototype

```
const FInstancedPropertyBag * URCVirtualPropertySelfContainer::GetPropertyBagInstance() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891683)

Комментарий исходника

```
~ Begin URCVirtualPropertyBase interface
```

<a id="sym-893200"></a>

## URCVirtualPropertyContainerBase::AddProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 59 · prototype

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::AddProperty(const FName & InPropertyName,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject=nullptr,TArray<FPropertyBagPropertyDescMetaData> MetaData=TArray<FPropertyBagPropertyDescMetaData> ())
```

[Разбор связанной реализации](symbols-0892.md#sym-891688)

Комментарий исходника

```
Add property to this container.
That will add property to Property Bag and Create Remote Control Virtual Property

@param InPropertyName				Property Name to add
@param InPropertyClass				Class of the Virtual Property 
@param InValueType					Property Type
@param InValueTypeObject				Property Type object if exists
@param MetaData                      Property Metadata used by Slate widgets (eg: Delta, LinearDeltaSensitivity, etc)

@return Virtual Property Object
```

<a id="sym-893201"></a>

## URCVirtualPropertyContainerBase::DuplicateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 71 · prototype

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::DuplicateProperty(const FName & InPropertyName,const FProperty * InSourceProperty,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass)
```

[Разбор связанной реализации](symbols-0892.md#sym-891689)

Комментарий исходника

```
Duplicates a property from given FProperty.
That will add property to Property Bag and Create Remote Control Virtual Property

@param InPropertyName				Name of the property
@param InSourceProperty				Source FProperty for duplication
@param InPropertyClass				Class of the Virtual Property 

@return Virtual Property Object
```

<a id="sym-893202"></a>

## URCVirtualPropertyContainerBase::DuplicatePropertyWithCopy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 84 · prototype

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::DuplicatePropertyWithCopy(const FName & InPropertyName,const FProperty * InSourceProperty,const uint8 * InSourceContainerPtr,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass)
```

[Разбор связанной реализации](symbols-0892.md#sym-891690)

Комментарий исходника

```
Duplicates a property from a given FProperty and copies the property value
That will add property to Property Bag and Create Remote Control Virtual Property

@param InPropertyName				Name of the property
@param InSourceProperty				Source FProperty for duplication
@param InPropertyClass				Class of the Virtual Property
@param InSourceContainerPtr			Pointer to source container

@return Virtual Property Object
```

<a id="sym-893203"></a>

## URCVirtualPropertyContainerBase::DuplicateVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 94 · prototype

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::DuplicateVirtualProperty(URCVirtualPropertyInContainer * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891691)

Комментарий исходника

```
Given a virtual property this funciton duplicates it (via DuplicateObject)
and syncs the internal Controller Container and PropertyBag containers as well.

@param InVirtualProperty				Virtual Property to be duplicated

@return Virtual Property Object
```

<a id="sym-893204"></a>

## URCVirtualPropertyContainerBase::HasVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 99 · prototype

```
bool URCVirtualPropertyContainerBase::HasVirtualProperty(const URCVirtualPropertyBase * InVirtualProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891692)

Комментарий исходника

```
Returns whether this container contains the given property.
```

<a id="sym-893205"></a>

## URCVirtualPropertyContainerBase::RemoveProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 104 · prototype

```
bool URCVirtualPropertyContainerBase::RemoveProperty(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0892.md#sym-891693)

Комментарий исходника

```
Removes a property from the container by name if it exists.
```

<a id="sym-893206"></a>

## URCVirtualPropertyContainerBase::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 107 · prototype

```
void URCVirtualPropertyContainerBase::Reset()
```

[Разбор связанной реализации](symbols-0892.md#sym-891694)

Комментарий исходника

```
Resets the property bag instance to empty and remove Virtual Properties
```

<a id="sym-893207"></a>

## URCVirtualPropertyContainerBase::GetVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 112 · prototype

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualProperty(const FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891695)

Комментарий исходника

```
Returns virtual property by specified name.
```

<a id="sym-893208"></a>

## URCVirtualPropertyContainerBase::GetVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 117 · prototype

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualProperty(const FGuid & InId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891696)

Комментарий исходника

```
Returns virtual property by unique Id.
```

<a id="sym-893209"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertyByDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 122 · prototype

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualPropertyByDisplayName(const FName InDisplayName) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891697)

Комментарий исходника

```
Returns virtual property by user-friendly display name (Controller Name)
```

<a id="sym-893210"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 127 · prototype

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId(const FName InFieldId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891698)

Комментарий исходника

```
Returns the first found virtual property matching the specified Field Id
```

<a id="sym-893211"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 132 · prototype

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId(const FName InFieldId,const EPropertyBagPropertyType InType) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891699)

Комментарий исходника

```
Returns the first virtual property matching the specified Field Id and ValueType
```

<a id="sym-893212"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertiesByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 137 · prototype

```
TArray<URCVirtualPropertyBase * > URCVirtualPropertyContainerBase::GetVirtualPropertiesByFieldId(const FName InFieldId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891700)

Комментарий исходника

```
Returns all virtual properties with the specified Field Id
```

<a id="sym-893213"></a>

## URCVirtualPropertyContainerBase::GetNumVirtualProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 142 · prototype

```
int32 URCVirtualPropertyContainerBase::GetNumVirtualProperties() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891701)

Комментарий исходника

```
Returns number of virtual properties.
```

<a id="sym-893214"></a>

## URCVirtualPropertyContainerBase::GetPropertyBagStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 147 · prototype

```
const UPropertyBag * URCVirtualPropertyContainerBase::GetPropertyBagStruct() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891702)

Комментарий исходника

```
Returns the Property Bag Struct of this Container
```

<a id="sym-893215"></a>

## URCVirtualPropertyContainerBase::GetPropertyBagMutableValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 152 · prototype

```
FStructView URCVirtualPropertyContainerBase::GetPropertyBagMutableValue()
```

[Разбор связанной реализации](symbols-0892.md#sym-891703)

Комментарий исходника

```
Creates new Struct View for this Property Bag UStruct and Memory
```

<a id="sym-893216"></a>

## URCVirtualPropertyContainerBase::CreateStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 157 · prototype

```
TSharedPtr<FStructOnScope> URCVirtualPropertyContainerBase::CreateStructOnScope()
```

[Разбор связанной реализации](symbols-0892.md#sym-891704)

Комментарий исходника

```
Creates new Struct on Scope for this Property Bag UStruct and Memory
```

<a id="sym-893217"></a>

## URCVirtualPropertyContainerBase::SetControllerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 162 · prototype

```
FName URCVirtualPropertyContainerBase::SetControllerDisplayName(FGuid InGuid,FName InNewName)
```

[Разбор связанной реализации](symbols-0892.md#sym-891705)

Комментарий исходника

```
Rename the controller with the given InGuid with the InNewName passed as candidate and return the new name
```

<a id="sym-893218"></a>

## URCVirtualPropertyContainerBase::GenerateUniquePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 167 · prototype

```
FName URCVirtualPropertyContainerBase::GenerateUniquePropertyName(const FName & InPropertyName,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject,const URCVirtualPropertyContainerBase * InContainer)
```

[Разбор связанной реализации](symbols-0892.md#sym-891706)

Комментарий исходника

```
Generates unique name for the property for specified property container
```

<a id="sym-893219"></a>

## URCVirtualPropertyContainerBase::GenerateUniquePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 172 · prototype

```
FName URCVirtualPropertyContainerBase::GenerateUniquePropertyName(const FName & InPropertyName,const URCVirtualPropertyContainerBase * InContainer)
```

[Разбор связанной реализации](symbols-0892.md#sym-891707)

Комментарий исходника

```
Generates unique name for the property for specified property container
```

<a id="sym-893220"></a>

## URCVirtualPropertyContainerBase::GenerateUniqueDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 177 · prototype

```
FName URCVirtualPropertyContainerBase::GenerateUniqueDisplayName(const FName & InPropertyName,const URCVirtualPropertyContainerBase * InContainer)
```

[Разбор связанной реализации](symbols-0892.md#sym-891708)

Комментарий исходника

```
Generates unique display name for the controllers
```

<a id="sym-893221"></a>

## URCVirtualPropertyContainerBase::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 183 · prototype

```
void URCVirtualPropertyContainerBase::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0892.md#sym-891709)

Комментарий исходника

```
@brief Called internally when entity Ids are renewed.
@param InEntityIdMap Map of old Id to new Id.
```

<a id="sym-893222"></a>

## URCVirtualPropertyContainerBase::CacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 186 · prototype

```
void URCVirtualPropertyContainerBase::CacheControllersLabels()
```

[Разбор связанной реализации](symbols-0892.md#sym-891710)

Комментарий исходника

```
Cache this preset's controllers labels.
```

<a id="sym-893223"></a>

## URCVirtualPropertyContainerBase::FixAndCacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 189 · prototype

```
void URCVirtualPropertyContainerBase::FixAndCacheControllersLabels()
```

[Разбор связанной реализации](symbols-0892.md#sym-891711)

Комментарий исходника

```
Fix controllers labels for older presets.
```

<a id="sym-893224"></a>

## URCVirtualPropertyContainerBase::PostEditUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 193 · prototype

```
void URCVirtualPropertyContainerBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0892.md#sym-891712)

Комментарий исходника

```
Called after applying a transaction to the object. Used to broadcast Undo related container changes to UI.
```

<a id="sym-893225"></a>

## URCVirtualPropertyContainerBase::OnPreChangePropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 196 · function

```
void URCVirtualPropertyContainerBase::OnPreChangePropertyValue(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-893226"></a>

## URCVirtualPropertyContainerBase::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 199 · prototype

```
void URCVirtualPropertyContainerBase::OnModifyPropertyValue(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0892.md#sym-891713)

Комментарий исходника

```
Delegate when object changed
```

<a id="sym-893227"></a>

## URCVirtualPropertyContainerBase::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 203 · prototype

```
URCVirtualPropertyContainerBase::DECLARE_MULTICAST_DELEGATE(FOnVirtualPropertyContainerModified)
```

Явное объявление · строки 203–203

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVirtualPropertyContainerModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-893228"></a>

## URCVirtualPropertyContainerBase::OnVirtualPropertyContainerModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 204 · function

```
FOnVirtualPropertyContainerModified & URCVirtualPropertyContainerBase::OnVirtualPropertyContainerModified()
```

Границы Ctags · строки 204–204

```
204 Возвращает OnVirtualPropertyContainerModifiedDelegate
```

<a id="sym-893229"></a>

## URCVirtualPropertyContainerBase::AddVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RCVirtualPropertyContainer.h, строка 207 · prototype

```
void URCVirtualPropertyContainerBase::AddVirtualProperty(URCVirtualPropertyBase * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891687)

<a id="sym-893230"></a>

## FRemoteControlActor::FRemoteControlActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 24 · prototype

```
FRemoteControlActor::FRemoteControlActor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893231"></a>

## FRemoteControlActor::FRemoteControlActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 26 · function

```
FRemoteControlActor::FRemoteControlActor(URemoteControlPreset * InOwner,FName InLabel,const TArray<URemoteControlBinding * > & InBindings)
```

AST · строки 26–33

```
27 Инициализирует — : FRemoteControlEntity(InOwner, InLabel, InBindings)
29 Если (InBindings.Num())
31   Записывает в Path значение InBindings[0]->Resolve()
```

<a id="sym-893232"></a>

## FRemoteControlActor::BindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 36 · function

```
void FRemoteControlActor::BindObject(UObject * InObjectToBind)
```

AST · строки 36–42

```
38 Если (InObjectToBind && InObjectToBind->IsA<AActor>())
40   Вызывает FRemoteControlEntity::BindObject(InObjectToBind)
```

<a id="sym-893233"></a>

## FRemoteControlActor::GetUnderlyingEntityIdentifier

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 44 · function

```
uint32 FRemoteControlActor::GetUnderlyingEntityIdentifier() const
```

Возвращает результат GetTypeHash с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetTypeHash(Path)
```

<a id="sym-893234"></a>

## FRemoteControlActor::GetSupportedBindingClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 49 · function

```
UClass * FRemoteControlActor::GetSupportedBindingClass() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает AActor::StaticClass()
```

<a id="sym-893235"></a>

## FRemoteControlActor::GetActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 52 · function

```
AActor * FRemoteControlActor::GetActor() const
```

AST · строки 52–59

```
54 Если (Bindings.Num() && Bindings[0].IsValid())
56   Возвращает Cast<AActor>(Bindings[0]->Resolve())
58 Возвращает nullptr
```

<a id="sym-893236"></a>

## FRemoteControlActor::SetActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlActor.h, строка 61 · function

```
void FRemoteControlActor::SetActor(AActor * InActor)
```

Передаёт управление BindObject с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает BindObject(InActor)
```

<a id="sym-893237"></a>

## UE::RemoteControlBinding::IsValidObjectForRebinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 20 · prototype

```
bool UE::RemoteControlBinding::IsValidObjectForRebinding(UObject * InObject,UWorld * PresetWorld)
```

[Разбор связанной реализации](symbols-0892.md#sym-891714)

Комментарий исходника

```
@return whether an object is a valid rebinding target.
```

<a id="sym-893238"></a>

## UE::RemoteControlBinding::IsValidActorForRebinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 24 · prototype

```
bool UE::RemoteControlBinding::IsValidActorForRebinding(AActor * InActor,UWorld * PresetWorld)
```

[Разбор связанной реализации](symbols-0892.md#sym-891715)

Комментарий исходника

```
@return whether an actor is a valid rebinding target.
```

<a id="sym-893239"></a>

## UE::RemoteControlBinding::IsValidSubObjectForRebinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 28 · prototype

```
bool UE::RemoteControlBinding::IsValidSubObjectForRebinding(UObject * InComponent,UWorld * PresetWorld)
```

[Разбор связанной реализации](symbols-0892.md#sym-891716)

Комментарий исходника

```
@return whether a subobject is a valid rebinding target.
```

<a id="sym-893240"></a>

## URemoteControlBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 43 · prototype

```
void URemoteControlBinding::SetBoundObject(const TSoftObjectPtr<UObject> & InObject)
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893241"></a>

## URemoteControlBinding::UnbindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 48 · prototype

```
void URemoteControlBinding::UnbindObject(const TSoftObjectPtr<UObject> & InBoundObject)
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893242"></a>

## URemoteControlBinding::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 54 · prototype

```
UObject * URemoteControlBinding::Resolve() const
```

Явное объявление · строки 54–54

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893243"></a>

## URemoteControlBinding::ResolveForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 61 · prototype

```
UObject * URemoteControlBinding::ResolveForWorld(const UWorld * InWorld) const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893244"></a>

## URemoteControlBinding::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 66 · prototype

```
bool URemoteControlBinding::IsValid() const
```

Явное объявление · строки 66–66

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893245"></a>

## URemoteControlBinding::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 71 · prototype

```
bool URemoteControlBinding::IsBound(const TSoftObjectPtr<UObject> & Object) const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893246"></a>

## URemoteControlBinding::PruneDeletedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 77 · prototype

```
bool URemoteControlBinding::PruneDeletedObjects()
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-893247"></a>

## URemoteControlBinding::GetLastBoundObjectPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 82 · prototype

```
FSoftObjectPath URemoteControlBinding::GetLastBoundObjectPath() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891720)

Комментарий исходника

```
Get the last object this binding was pointing to.
```

<a id="sym-893248"></a>

## URemoteControlLevelIndependantBinding::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 106 · prototype

```
void URemoteControlLevelIndependantBinding::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891728)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-893249"></a>

## URemoteControlLevelIndependantBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 110 · prototype

```
void URemoteControlLevelIndependantBinding::SetBoundObject(const TSoftObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891721)

Комментарий исходника

```
~ Begin URemoteControlBinding Interface
```

<a id="sym-893250"></a>

## URemoteControlLevelIndependantBinding::UnbindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 111 · prototype

```
void URemoteControlLevelIndependantBinding::UnbindObject(const TSoftObjectPtr<UObject> & InBoundObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891722)

<a id="sym-893251"></a>

## URemoteControlLevelIndependantBinding::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 112 · prototype

```
UObject * URemoteControlLevelIndependantBinding::Resolve() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891723)

<a id="sym-893252"></a>

## URemoteControlLevelIndependantBinding::ResolveForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 113 · prototype

```
UObject * URemoteControlLevelIndependantBinding::ResolveForWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891724)

<a id="sym-893253"></a>

## URemoteControlLevelIndependantBinding::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 114 · prototype

```
bool URemoteControlLevelIndependantBinding::IsValid() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891725)

<a id="sym-893254"></a>

## URemoteControlLevelIndependantBinding::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 115 · prototype

```
bool URemoteControlLevelIndependantBinding::IsBound(const TSoftObjectPtr<UObject> & Object) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891726)

<a id="sym-893255"></a>

## URemoteControlLevelIndependantBinding::PruneDeletedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 116 · prototype

```
bool URemoteControlLevelIndependantBinding::PruneDeletedObjects()
```

[Разбор связанной реализации](symbols-0892.md#sym-891727)

<a id="sym-893256"></a>

## FRemoteControlInitialBindingContext::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 163 · function

```
bool FRemoteControlInitialBindingContext::IsEmpty() const
```

AST · строки 163–169

```
165 Возвращает SupportedClass.GetUniqueID().ToString().IsEmpty() && ComponentName.IsNone() && OwnerActorClass.GetUniqueID().ToString().IsEmpty() && OwnerActorName.IsNone()
```

<a id="sym-893257"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 171 · function

```
bool operator ==(const FRemoteControlInitialBindingContext & LHS,const FRemoteControlInitialBindingContext & RHS)
```

AST · строки 171–178

```
173 Возвращает LHS.SupportedClass == RHS.SupportedClass && LHS.ComponentName == RHS.ComponentName && LHS.OwnerActorClass == RHS.OwnerActorClass && LHS.OwnerActorName == RHS.OwnerActorName && LHS.SubObjectPath == RHS.SubObjectPath
```

<a id="sym-893258"></a>

## operator !=

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 180 · function

```
bool operator !=(const FRemoteControlInitialBindingContext & LHS,const FRemoteControlInitialBindingContext & RHS)
```

AST · строки 180–183

```
182 Возвращает !(LHS == RHS)
```

<a id="sym-893259"></a>

## FRemoteControlInitialBindingContext::HasValidComponentName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 185 · function

```
bool FRemoteControlInitialBindingContext::HasValidComponentName() const
```

AST · строки 185–188

```
187 Возвращает !ComponentName.IsNone()
```

<a id="sym-893260"></a>

## FRemoteControlInitialBindingContext::HasValidSubObjectPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 190 · function

```
bool FRemoteControlInitialBindingContext::HasValidSubObjectPath() const
```

AST · строки 190–193

```
192 Возвращает !SubObjectPath.IsEmpty()
```

<a id="sym-893261"></a>

## URemoteControlLevelDependantBinding::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 203 · prototype

```
void URemoteControlLevelDependantBinding::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891738)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-893262"></a>

## URemoteControlLevelDependantBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 207 · prototype

```
void URemoteControlLevelDependantBinding::SetBoundObject(const TSoftObjectPtr<UObject> & BoundObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891729)

Комментарий исходника

```
~ Begin URemoteControlBinding Interface
```

<a id="sym-893263"></a>

## URemoteControlLevelDependantBinding::UnbindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 208 · prototype

```
void URemoteControlLevelDependantBinding::UnbindObject(const TSoftObjectPtr<UObject> & BoundObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891732)

<a id="sym-893264"></a>

## URemoteControlLevelDependantBinding::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 209 · prototype

```
UObject * URemoteControlLevelDependantBinding::Resolve() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891733)

<a id="sym-893265"></a>

## URemoteControlLevelDependantBinding::ResolveForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 210 · prototype

```
UObject * URemoteControlLevelDependantBinding::ResolveForWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891734)

<a id="sym-893266"></a>

## URemoteControlLevelDependantBinding::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 211 · prototype

```
bool URemoteControlLevelDependantBinding::IsValid() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891735)

<a id="sym-893267"></a>

## URemoteControlLevelDependantBinding::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 212 · prototype

```
bool URemoteControlLevelDependantBinding::IsBound(const TSoftObjectPtr<UObject> & Object) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891736)

<a id="sym-893268"></a>

## URemoteControlLevelDependantBinding::PruneDeletedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 213 · prototype

```
bool URemoteControlLevelDependantBinding::PruneDeletedObjects()
```

[Разбор связанной реализации](symbols-0892.md#sym-891737)

<a id="sym-893269"></a>

## URemoteControlLevelDependantBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 220 · prototype

```
void URemoteControlLevelDependantBinding::SetBoundObject(const TSoftObjectPtr<ULevel> & Level,const TSoftObjectPtr<UObject> & BoundObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891743)

Комментарий исходника

```
Set the bound object by specifying the level it resides in.
@Note Useful is you want to set the bound object without loading the level/object.
```

<a id="sym-893270"></a>

## URemoteControlLevelDependantBinding::SetBoundObject_OverrideContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 225 · prototype

```
void URemoteControlLevelDependantBinding::SetBoundObject_OverrideContext(const TSoftObjectPtr<UObject> & InObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891730)

Комментарий исходника

```
Set the bound object and reinitialize the context used for rebinding purposes.
```

<a id="sym-893271"></a>

## URemoteControlLevelDependantBinding::InitializeForNewLevel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 231 · prototype

```
void URemoteControlLevelDependantBinding::InitializeForNewLevel()
```

[Разбор связанной реализации](symbols-0892.md#sym-891731)

Комментарий исходника

```
Initialize this binding to be used with the new current level.
Copies the binding from the last successful resolve in case the level was duplicated.
```

<a id="sym-893272"></a>

## URemoteControlLevelDependantBinding::GetSupportedOwnerClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 236 · prototype

```
UClass * URemoteControlLevelDependantBinding::GetSupportedOwnerClass() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891741)

Комментарий исходника

```
Get the suppported class of the bound object or of the owner of the bound object in the case of a bound component.
```

<a id="sym-893273"></a>

## URemoteControlLevelDependantBinding::GetCurrentWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 239 · prototype

```
UWorld * URemoteControlLevelDependantBinding::GetCurrentWorld(bool bAllowPIE=false) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891742)

Комментарий исходника

```
Get the current world associated with the preset or the editor world as a fallback.
```

<a id="sym-893274"></a>

## URemoteControlLevelDependantBinding::ResolveForCurrentWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 243 · prototype

```
TSoftObjectPtr<UObject> URemoteControlLevelDependantBinding::ResolveForCurrentWorld(bool bAllowPIE=false) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891739)

Комментарий исходника

```
Attempt resolving the binding for the current world.
```

<a id="sym-893275"></a>

## URemoteControlLevelDependantBinding::UpdateBindingContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlBinding.h, строка 246 · prototype

```
void URemoteControlLevelDependantBinding::UpdateBindingContext(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891740)

Комментарий исходника

```
Update this binding's context with the object passed as argument.
```

<a id="sym-893276"></a>

## FRemoteControlEntity::FRemoteControlEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 20 · prototype

```
FRemoteControlEntity::FRemoteControlEntity()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893277"></a>

## FRemoteControlEntity::~FRemoteControlEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 22 · function

```
FRemoteControlEntity::~FRemoteControlEntity()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-893278"></a>

## FRemoteControlEntity::GetStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 25 · prototype

```
const UScriptStruct * FRemoteControlEntity::GetStruct() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891763)

Комментарий исходника

```
Get the type of this remote control entity.
```

<a id="sym-893279"></a>

## FRemoteControlEntity::Rename

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 33 · prototype

```
FName FRemoteControlEntity::Rename(FName NewLabel)
```

[Разбор связанной реализации](symbols-0892.md#sym-891764)

Комментарий исходника

```
Change this entity's label.
@param NewLabel the desired label.
@return The assigned label.
@note The returned label can be different from the desired one if the label was already tkaen in the preset.
```

<a id="sym-893280"></a>

## FRemoteControlEntity::GetLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 38 · function

```
FName FRemoteControlEntity::GetLabel() const
```

AST · строки 38–38

```
38 Возвращает Label
```

<a id="sym-893281"></a>

## FRemoteControlEntity::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 43 · function

```
FGuid FRemoteControlEntity::GetId() const
```

AST · строки 43–43

```
43 Возвращает Id
```

<a id="sym-893282"></a>

## FRemoteControlEntity::GetOwner

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 48 · function

```
URemoteControlPreset * FRemoteControlEntity::GetOwner()
```

Возвращает результат Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Owner.Get()
```

<a id="sym-893283"></a>

## FRemoteControlEntity::GetBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 53 · prototype

```
TArray<UObject * > FRemoteControlEntity::GetBoundObjects() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891744)

Комментарий исходника

```
Get all resolved bindings under this entity.
```

<a id="sym-893284"></a>

## FRemoteControlEntity::GetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 58 · prototype

```
UObject * FRemoteControlEntity::GetBoundObject() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891748)

Комментарий исходника

```
Resolve the first binding for this entity.
```

<a id="sym-893285"></a>

## FRemoteControlEntity::GetBoundObjectForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 65 · prototype

```
UObject * FRemoteControlEntity::GetBoundObjectForWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891752)

Комментарий исходника

```
Return the Entity Object in the given world
@param InWorld World where to retrieve the object
@return The object in the given world or nullptr if not found
```

<a id="sym-893286"></a>

## FRemoteControlEntity::GetBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 70 · prototype

```
const TArray<TWeakObjectPtr<URemoteControlBinding>> & FRemoteControlEntity::GetBindings() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891753)

Комментарий исходника

```
Get the unresolved bindings of this exposed entity.
```

<a id="sym-893287"></a>

## FRemoteControlEntity::GetMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 75 · prototype

```
const TMap<FName,FString> & FRemoteControlEntity::GetMetadata() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891754)

Комментарий исходника

```
Get the entity's metadata.
```

<a id="sym-893288"></a>

## FRemoteControlEntity::RemoveMetadataEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 80 · prototype

```
void FRemoteControlEntity::RemoveMetadataEntry(FName Key)
```

[Разбор связанной реализации](symbols-0892.md#sym-891755)

Комментарий исходника

```
Remove a metadata entry.
```

<a id="sym-893289"></a>

## FRemoteControlEntity::SetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 85 · prototype

```
void FRemoteControlEntity::SetMetadataValue(FName Key,FString Value)
```

[Разбор связанной реализации](symbols-0892.md#sym-891756)

Комментарий исходника

```
Find or add a value in the entity's metadata map.
```

<a id="sym-893290"></a>

## FRemoteControlEntity::BindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 91 · prototype

```
void FRemoteControlEntity::BindObject(UObject * InObjectToBind)
```

[Разбор связанной реализации](symbols-0892.md#sym-891757)

Комментарий исходника

```
Change the object this exposed entity is currently pointing to.
@Note You should call CanBindObject before calling this method.
```

<a id="sym-893291"></a>

## FRemoteControlEntity::CanBindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 96 · function

```
bool FRemoteControlEntity::CanBindObject(const UObject * InObjectToBind) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-893292"></a>

## FRemoteControlEntity::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 101 · prototype

```
bool FRemoteControlEntity::IsBound() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891758)

Комментарий исходника

```
Returns whether this entity can be resolved using its bound objects.
```

<a id="sym-893293"></a>

## FRemoteControlEntity::GetUnderlyingEntityIdentifier

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 107 · function

```
uint32 FRemoteControlEntity::GetUnderlyingEntityIdentifier() const
```

AST · строки 107–111

```
109 Вызывает ensureAlwaysMsgf(false, TEXT("GetUnderlyingEntityIdentifier must be implemented in derived structs."))
110 Возвращает 0
```

<a id="sym-893294"></a>

## FRemoteControlEntity::GetSupportedBindingClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 116 · function

```
UClass * FRemoteControlEntity::GetSupportedBindingClass() const
```

Возвращает результат UObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает UObject::StaticClass()
```

<a id="sym-893295"></a>

## FRemoteControlEntity::GetLastBindingPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 121 · prototype

```
FSoftObjectPath FRemoteControlEntity::GetLastBindingPath() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891759)

Комментарий исходника

```
Get the last valid binding path for this entity.
```

<a id="sym-893296"></a>

## FRemoteControlEntity::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 123 · prototype

```
bool FRemoteControlEntity::operator ==(const FRemoteControlEntity & InEntity) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891760)

<a id="sym-893297"></a>

## FRemoteControlEntity::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 124 · prototype

```
bool FRemoteControlEntity::operator ==(FGuid InEntityId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891761)

<a id="sym-893298"></a>

## FRemoteControlEntity::FRemoteControlEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 141 · prototype

```
FRemoteControlEntity::FRemoteControlEntity(URemoteControlPreset * InPreset,FName InLabel,const TArray<URemoteControlBinding * > & InBindings)
```

[Разбор связанной реализации](symbols-0892.md#sym-891762)

<a id="sym-893299"></a>

## FRemoteControlEntity::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntity.h, строка 163 · prototype

```
FRemoteControlEntity::DECLARE_DELEGATE_OneParam(FOnEntityModified,const FGuid &)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEntityModified,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893300"></a>

## IRemoteControlPropertyFactory::~IRemoteControlPropertyFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntityFactory.h, строка 19 · function

```
IRemoteControlPropertyFactory::~IRemoteControlPropertyFactory()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-893301"></a>

## IRemoteControlPropertyFactory::CreateRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntityFactory.h, строка 29 · prototype

```
TSharedPtr<FRemoteControlProperty> IRemoteControlPropertyFactory::CreateRemoteControlProperty(URemoteControlPreset * Preset,UObject * Object,FRCFieldPathInfo FieldPath,FRemoteControlPresetExposeArgs Args)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893302"></a>

## IRemoteControlPropertyFactory::PostSetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntityFactory.h, строка 36 · function

```
void IRemoteControlPropertyFactory::PostSetObjectProperties(UObject * Object,bool bInSuccess) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-893303"></a>

## IRemoteControlPropertyFactory::SupportExposedClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlEntityFactory.h, строка 43 · prototype

```
bool IRemoteControlPropertyFactory::SupportExposedClass(UClass * Class) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-893304"></a>

## FRemoteControlField::FRemoteControlField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 33 · prototype

```
FRemoteControlField::FRemoteControlField()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893305"></a>

## FRemoteControlField::FRemoteControlField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 36 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRemoteControlField::FRemoteControlField(const FRemoteControlField &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893306"></a>

## FRemoteControlField::FRemoteControlField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 37 · prototype

```
FRemoteControlField::FRemoteControlField(FRemoteControlField &&)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893307"></a>

## FRemoteControlField::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 38 · prototype

```
FRemoteControlField & FRemoteControlField::operator =(const FRemoteControlField &)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-893308"></a>

## FRemoteControlField::operator =

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 39 · prototype

```
FRemoteControlField & FRemoteControlField::operator =(FRemoteControlField &&)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-893309"></a>

## FRemoteControlField::ResolveFieldOwners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 48 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<UObject * > FRemoteControlField::ResolveFieldOwners(const TArray<UObject * > & SectionObjects) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891832)

Комментарий исходника

```
Resolve the field's owners using the section's top level objects.
@param SectionObjects The top level objects of the section.
@return The list of UObjects that own the exposed field.
```

<a id="sym-893310"></a>

## FRemoteControlField::BindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 51 · prototype

```
void FRemoteControlField::BindObject(UObject * InObjectToBind)
```

[Разбор связанной реализации](symbols-0892.md#sym-891833)

Комментарий исходника

```
~ Begin FRemoteControlEntity interface
```

<a id="sym-893311"></a>

## FRemoteControlField::CanBindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 52 · prototype

```
bool FRemoteControlField::CanBindObject(const UObject * InObjectToBind) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891834)

<a id="sym-893312"></a>

## FRemoteControlField::ClearMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 57 · prototype

```
void FRemoteControlField::ClearMask(ERCMask InMaskBit)
```

[Разбор связанной реализации](symbols-0892.md#sym-891835)

Комментарий исходника

```
Disables the given mask.
```

<a id="sym-893313"></a>

## FRemoteControlField::EnableMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 61 · prototype

```
void FRemoteControlField::EnableMask(ERCMask InMaskBit)
```

[Разбор связанной реализации](symbols-0892.md#sym-891836)

Комментарий исходника

```
Enables the given mask.
```

<a id="sym-893314"></a>

## FRemoteControlField::HasMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 65 · prototype

```
bool FRemoteControlField::HasMask(ERCMask InMaskBit) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891837)

Комментарий исходника

```
Returns true if the given mask is enabled, false otherwise.
```

<a id="sym-893315"></a>

## FRemoteControlField::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 69 · function

```
bool FRemoteControlField::SupportsMasking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-893316"></a>

## FRemoteControlField::GetActiveMasks

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 73 · prototype

```
ERCMask FRemoteControlField::GetActiveMasks() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891838)

Комментарий исходника

```
Retrieves the enabled masks.
```

<a id="sym-893317"></a>

## FRemoteControlField::IsEditorOnly

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 76 · function

```
bool FRemoteControlField::IsEditorOnly() const
```

AST · строки 76–76

```
76 Возвращает bIsEditorOnly
```

<a id="sym-893318"></a>

## FRemoteControlField::FRemoteControlField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 133 · prototype

```
FRemoteControlField::FRemoteControlField(URemoteControlPreset * InPreset,EExposedFieldType InType,FName InLabel,FRCFieldPathInfo InFieldPathInfo,const TArray<URemoteControlBinding * > InBindings)
```

[Разбор связанной реализации](symbols-0892.md#sym-891831)

<a id="sym-893319"></a>

## FRemoteControlField::PostSerialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 134 · prototype

```
void FRemoteControlField::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891839)

<a id="sym-893320"></a>

## FRemoteControlField::ResolveFieldOwnersUsingComponentHierarchy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 143 · prototype

```
TArray<UObject * > FRemoteControlField::ResolveFieldOwnersUsingComponentHierarchy(const TArray<UObject * > & SectionObjects) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891840)

Комментарий исходника

```
Resolve the field's owners using the section's top level objects and the deprecated component hierarchy.
@param SectionObjects The top level objects of the section.
@return The list of UObjects that own the exposed field.
```

<a id="sym-893321"></a>

## FRemoteControlProperty::FRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 156 · prototype

```
FRemoteControlProperty::FRemoteControlProperty()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893322"></a>

## FRemoteControlProperty::FRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 159 · prototype

```
FRemoteControlProperty::FRemoteControlProperty(FName InLabel,FRCFieldPathInfo FieldPathInfo,TArray<FString> InComponentHierarchy)
```

[Разбор связанной реализации](symbols-0892.md#sym-891841)

<a id="sym-893323"></a>

## FRemoteControlProperty::FRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 161 · prototype

```
FRemoteControlProperty::FRemoteControlProperty(URemoteControlPreset * InPreset,FName InLabel,FRCFieldPathInfo InFieldPathInfo,const TArray<URemoteControlBinding * > & InBindings)
```

[Разбор связанной реализации](symbols-0892.md#sym-891842)

<a id="sym-893324"></a>

## FRemoteControlProperty::GetUnderlyingEntityIdentifier

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 164 · prototype

```
uint32 FRemoteControlProperty::GetUnderlyingEntityIdentifier() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891843)

Комментарий исходника

```
~ Begin FRemoteControlEntity interface
```

<a id="sym-893325"></a>

## FRemoteControlProperty::GetSupportedBindingClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 165 · prototype

```
UClass * FRemoteControlProperty::GetSupportedBindingClass() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891853)

<a id="sym-893326"></a>

## FRemoteControlProperty::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 166 · prototype

```
bool FRemoteControlProperty::IsBound() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891854)

<a id="sym-893327"></a>

## FRemoteControlProperty::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 171 · prototype

```
bool FRemoteControlProperty::SupportsMasking() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891855)

Комментарий исходника

```
~ Begin FRemoteControlField interface
```

<a id="sym-893328"></a>

## FRemoteControlProperty::CheckIsBoundToPropertyPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 179 · prototype

```
bool FRemoteControlProperty::CheckIsBoundToPropertyPath(const FString & InPropertyPath) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891856)

Комментарий исходника

```
Check whether given property path is bound to the property 
@param InPropertyPath Given Property Path
return true if the property bound to given path
```

<a id="sym-893329"></a>

## FRemoteControlProperty::CheckIsBoundToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 186 · prototype

```
bool FRemoteControlProperty::CheckIsBoundToString(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891857)

Комментарий исходника

```
Check whether given property string is bound to the property
@param InPathString Given Property String, this is the path without duplicates
return true if the property bound to given path
```

<a id="sym-893330"></a>

## FRemoteControlProperty::ContainsBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 193 · prototype

```
bool FRemoteControlProperty::ContainsBoundObjects(TArray<UObject * > InObjects) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891858)

Комментарий исходника

```
Check whether any of the given objects are bound to this property
@param InObjects Objects to check
return true if at least one object is bound to the property
```

<a id="sym-893331"></a>

## FRemoteControlProperty::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 199 · function

```
void FRemoteControlProperty::PostLoad()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-893332"></a>

## FRemoteControlProperty::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 206 · function

```
void FRemoteControlProperty::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-893333"></a>

## FRemoteControlProperty::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 213 · prototype

```
FProperty * FRemoteControlProperty::GetProperty() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891844)

Комментарий исходника

```
Get the underlying property.
@return The exposed property or nullptr if it couldn't be resolved.
@note This field's binding must be valid to get the property.
```

<a id="sym-893334"></a>

## FRemoteControlProperty::GetFieldContainerAddress

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 220 · prototype

```
void * FRemoteControlProperty::GetFieldContainerAddress() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891845)

Комментарий исходника

```
Get the container address.
@return The container address of the value exposed by this field or nullptr if it couldn't be resolved.
@note This field's binding must be valid to get the container address.
```

<a id="sym-893335"></a>

## FRemoteControlProperty::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 226 · prototype

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlProperty::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891846)

Комментарий исходника

```
Get the property handle with ability set and get property value directly.
@return The property handle for exposed property.
```

<a id="sym-893336"></a>

## FRemoteControlProperty::EnableEditCondition

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 231 · prototype

```
void FRemoteControlProperty::EnableEditCondition()
```

[Разбор связанной реализации](symbols-0892.md#sym-891847)

Комментарий исходника

```
Enable the edit condition for the underlying property on the owner objects.
```

<a id="sym-893337"></a>

## FRemoteControlProperty::IsEditableInPackaged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 234 · prototype

```
bool FRemoteControlProperty::IsEditableInPackaged(FString * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891848)

Комментарий исходника

```
Returns whether the property is editable in a packaged build.
```

<a id="sym-893338"></a>

## FRemoteControlProperty::IsEditableInEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 237 · prototype

```
bool FRemoteControlProperty::IsEditableInEditor(FString * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891849)

Комментарий исходника

```
Returns whether the property is editable in the Editor.
```

<a id="sym-893339"></a>

## FRemoteControlProperty::IsEditable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 240 · prototype

```
bool FRemoteControlProperty::IsEditable(FString * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891850)

Комментарий исходника

```
Returns whether the property is editable, will check for editor or packaged automatically
```

<a id="sym-893340"></a>

## FRemoteControlProperty::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 242 · prototype

```
bool FRemoteControlProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891851)

<a id="sym-893341"></a>

## FRemoteControlProperty::PostSerialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 243 · prototype

```
void FRemoteControlProperty::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891852)

<a id="sym-893342"></a>

## FRemoteControlProperty::InitializeMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 253 · prototype

```
void FRemoteControlProperty::InitializeMetadata()
```

[Разбор связанной реализации](symbols-0892.md#sym-891859)

Комментарий исходника

```
Assign the default metadata for this exposed property. (ie. Min, Max...)
```

<a id="sym-893343"></a>

## FRemoteControlFunction::FRemoteControlFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 276 · prototype

```
FRemoteControlFunction::FRemoteControlFunction()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893344"></a>

## FRemoteControlFunction::FRemoteControlFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 279 · prototype

```
FRemoteControlFunction::FRemoteControlFunction(FName InLabel,FRCFieldPathInfo FieldPathInfo,UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0892.md#sym-891861)

<a id="sym-893345"></a>

## FRemoteControlFunction::FRemoteControlFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 281 · prototype

```
FRemoteControlFunction::FRemoteControlFunction(URemoteControlPreset * InPreset,FName InLabel,FRCFieldPathInfo InFieldPathInfo,UFunction * InFunction,const TArray<URemoteControlBinding * > & InBindings)
```

[Разбор связанной реализации](symbols-0892.md#sym-891862)

<a id="sym-893346"></a>

## FRemoteControlFunction::GetUnderlyingEntityIdentifier

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 284 · prototype

```
uint32 FRemoteControlFunction::GetUnderlyingEntityIdentifier() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891863)

Комментарий исходника

```
~ Begin FRemoteControlEntity interface
```

<a id="sym-893347"></a>

## FRemoteControlFunction::GetSupportedBindingClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 285 · prototype

```
UClass * FRemoteControlFunction::GetSupportedBindingClass() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891866)

<a id="sym-893348"></a>

## FRemoteControlFunction::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 286 · prototype

```
bool FRemoteControlFunction::IsBound() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891867)

<a id="sym-893349"></a>

## FRemoteControlFunction::IsCallableInPackaged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 290 · function

```
bool FRemoteControlFunction::IsCallableInPackaged() const
```

AST · строки 290–290

```
290 Возвращает bIsCallableInPackaged
```

<a id="sym-893350"></a>

## FRemoteControlFunction::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 293 · prototype

```
UFunction * FRemoteControlFunction::GetFunction() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891869)

Комментарий исходника

```
Returns the underlying exposed function.
```

<a id="sym-893351"></a>

## FRemoteControlFunction::RegenerateArguments

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 300 · prototype

```
void FRemoteControlFunction::RegenerateArguments()
```

[Разбор связанной реализации](symbols-0892.md#sym-891870)

Комментарий исходника

```
Recreates the function arguments but tries to preserve old values when possible.
Useful for updating function arguments after a blueprint recompile.
```

<a id="sym-893352"></a>

## FRemoteControlFunction::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 304 · prototype

```
bool FRemoteControlFunction::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891864)

<a id="sym-893353"></a>

## FRemoteControlFunction::PostSerialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 305 · prototype

```
void FRemoteControlFunction::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891865)

<a id="sym-893354"></a>

## FRemoteControlFunction::AssignDefaultFunctionArguments

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 323 · prototype

```
void FRemoteControlFunction::AssignDefaultFunctionArguments()
```

[Разбор связанной реализации](symbols-0892.md#sym-891871)

Комментарий исходника

```
Parse function metadata to get the function's default parameters
```

<a id="sym-893355"></a>

## FRemoteControlFunction::HashFunctionArguments

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlField.h, строка 327 · prototype

```
uint32 FRemoteControlFunction::HashFunctionArguments(UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0892.md#sym-891872)

Комментарий исходника

```
Hash function arguments using their type and size.
```

<a id="sym-893356"></a>

## FRCFieldMetadata::FRCFieldMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldMetadata.h, строка 14 · prototype

```
FRCFieldMetadata::FRCFieldMetadata()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893357"></a>

## FRCFieldMetadata::~FRCFieldMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldMetadata.h, строка 15 · function

```
FRCFieldMetadata::~FRCFieldMetadata()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-893358"></a>

## FRCFieldResolvedData::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 29 · function

```
bool FRCFieldResolvedData::IsValid() const
```

AST · строки 29–34

```
31 Возвращает Field != nullptr && ContainerAddress != nullptr && Struct != nullptr
```

<a id="sym-893359"></a>

## FRCFieldPathSegment::FRCFieldPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 44 · prototype

```
FRCFieldPathSegment::FRCFieldPathSegment()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893360"></a>

## FRCFieldPathSegment::FRCFieldPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 47 · prototype

```
FRCFieldPathSegment::FRCFieldPathSegment(FStringView SegmentName)
```

[Разбор связанной реализации](symbols-0892.md#sym-891887)

Комментарий исходника

```
Builds a segment from a name.
```

<a id="sym-893361"></a>

## FRCFieldPathSegment::IsResolved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 50 · prototype

```
bool FRCFieldPathSegment::IsResolved() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891888)

Комментарий исходника

```
Returns true if a Field was found for a given owner
```

<a id="sym-893362"></a>

## FRCFieldPathSegment::ToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 58 · prototype

```
FString FRCFieldPathSegment::ToString(bool bDuplicateContainer=false) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891889)

Комментарий исходника

```
Converts this segment to a string
FieldName, FieldName[Index]
If bDuplicateContainer is asked, format will be different if its indexed
FieldName.FieldName[Index]  -> This is to bridge for PathToProperty
```

<a id="sym-893363"></a>

## FRCFieldPathSegment::ClearResolvedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 64 · prototype

```
void FRCFieldPathSegment::ClearResolvedData()
```

[Разбор связанной реализации](symbols-0892.md#sym-891890)

Комментарий исходника

```
Reset resolved pointers
```

<a id="sym-893364"></a>

## FRCFieldPathInfo::FRCFieldPathInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 129 · prototype

```
FRCFieldPathInfo::FRCFieldPathInfo()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893365"></a>

## FRCFieldPathInfo::FRCFieldPathInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 137 · prototype

```
FRCFieldPathInfo::FRCFieldPathInfo(const FString & PathInfo,bool bSkipDuplicates=false)
```

[Разбор связанной реализации](symbols-0892.md#sym-891876)

Комментарий исходника

```
Builds a path info from a string of format with '.' delimiters
Optionally can reduce duplicates when dealing with containers
If true -> Struct.ArrayName.ArrayName[2].Member will collapse to Struct.ArrayName[2].Member
This is when being used with PathToProperty
```

<a id="sym-893366"></a>

## FRCFieldPathInfo::FRCFieldPathInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 142 · prototype

```
FRCFieldPathInfo::FRCFieldPathInfo(FProperty * Property)
```

[Разбор связанной реализации](symbols-0892.md#sym-891877)

Комментарий исходника

```
Builds a path info from a property.
```

<a id="sym-893367"></a>

## FRCFieldPathInfo::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 144 · function

```
bool FRCFieldPathInfo::operator ==(const FRCFieldPathInfo & Other) const
```

Результат определяет оператор == для левого операнда PathHash и правого операнда Other.PathHash.

AST · строки 144–147

```
146 Возвращает PathHash == Other.PathHash
```

<a id="sym-893368"></a>

## FRCFieldPathInfo::operator !=

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 149 · function

```
bool FRCFieldPathInfo::operator !=(const FRCFieldPathInfo & Other) const
```

Результат определяет оператор != для левого операнда PathHash и правого операнда Other.PathHash.

AST · строки 149–152

```
151 Возвращает PathHash != Other.PathHash
```

<a id="sym-893369"></a>

## FRCFieldPathInfo::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 156 · prototype

```
bool FRCFieldPathInfo::Resolve(UObject * Owner)
```

[Разбор связанной реализации](symbols-0892.md#sym-891878)

Комментарий исходника

```
Go through each segment and finds the property associated + container address for a given UObject owner
```

<a id="sym-893370"></a>

## FRCFieldPathInfo::IsResolved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 159 · prototype

```
bool FRCFieldPathInfo::IsResolved() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891879)

Комментарий исходника

```
Returns true if last segment was resolved
```

<a id="sym-893371"></a>

## FRCFieldPathInfo::IsEqual

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 162 · prototype

```
bool FRCFieldPathInfo::IsEqual(FStringView OtherPath) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891880)

Комментарий исходника

```
Returns true if the hash of the string corresponds to the string we were built with
```

<a id="sym-893372"></a>

## FRCFieldPathInfo::IsEqual

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 165 · prototype

```
bool FRCFieldPathInfo::IsEqual(const FRCFieldPathInfo & OtherPath) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891881)

Комментарий исходника

```
Returns true if hash of both PathInfo matches
```

<a id="sym-893373"></a>

## FRCFieldPathInfo::ToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 172 · prototype

```
FString FRCFieldPathInfo::ToString(int32 EndSegment=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891882)

Комментарий исходника

```
Converts this PathInfo to a string
Walks the full path by default
If EndSegment is not none, will stop at the desired segment
```

<a id="sym-893374"></a>

## FRCFieldPathInfo::ToPathPropertyString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 179 · prototype

```
FString FRCFieldPathInfo::ToPathPropertyString(int32 EndSegment=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891883)

Комментарий исходника

```
Converts this PathInfo to a string of PathToProperty format
Struct.ArrayName.ArrayName[Index]
If EndSegment is not none, will stop at the desired segment
```

<a id="sym-893375"></a>

## FRCFieldPathInfo::GetSegmentCount

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 182 · function

```
int32 FRCFieldPathInfo::GetSegmentCount() const
```

Возвращает результат Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает Segments.Num()
```

<a id="sym-893376"></a>

## FRCFieldPathInfo::GetFieldSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 185 · prototype

```
const FRCFieldPathSegment & FRCFieldPathInfo::GetFieldSegment(int32 Index) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891884)

Комментарий исходника

```
Gets a segment from this path
```

<a id="sym-893377"></a>

## FRCFieldPathInfo::GetResolvedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 191 · prototype

```
FRCFieldResolvedData FRCFieldPathInfo::GetResolvedData() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891885)

Комментарий исходника

```
Returns the resolved data of the last segment
If last segment is not resolved, data won't be valid
```

<a id="sym-893378"></a>

## FRCFieldPathInfo::GetFieldName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 194 · prototype

```
FName FRCFieldPathInfo::GetFieldName() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891886)

Комментарий исходника

```
Returns last segment's name
```

<a id="sym-893379"></a>

## FRCFieldPathInfo::ToPropertyChangedEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 197 · prototype

```
FPropertyChangedEvent FRCFieldPathInfo::ToPropertyChangedEvent(EPropertyChangeType::Type InChangeType=EPropertyChangeType::Unspecified) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891891)

Комментарий исходника

```
Builds a property change event from all the segments
```

<a id="sym-893380"></a>

## FRCFieldPathInfo::ToEditPropertyChain

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 200 · prototype

```
void FRCFieldPathInfo::ToEditPropertyChain(FEditPropertyChain & OutPropertyChain) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891892)

Комментарий исходника

```
Builds an EditPropertyChain from the segments
```

<a id="sym-893381"></a>

## FRCFieldPathInfo::ToPropertyPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 204 · prototype

```
TSharedRef<FPropertyPath> FRCFieldPathInfo::ToPropertyPath() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891893)

Комментарий исходника

```
Converts this RCPath to a property path.
```

<a id="sym-893382"></a>

## FRCFieldPathInfo::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 215 · prototype

```
void FRCFieldPathInfo::Initialize(const FString & PathInfo,bool bCleanDuplicates)
```

[Разбор связанной реализации](symbols-0892.md#sym-891894)

Комментарий исходника

```
Initialize from a string of format with '.' delimiters
Optionally can reduce duplicates when dealing with containers
If true -> Struct.ArrayName.ArrayName[2].Member will collapse to Struct.ArrayName[2].Member
This is when being used with PathToProperty
```

<a id="sym-893383"></a>

## FRCFieldPathInfo::ResolveInternalRecursive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFieldPath.h, строка 218 · prototype

```
bool FRCFieldPathInfo::ResolveInternalRecursive(UStruct * OwnerType,void * ContainerAddress,int32 SegmentIndex)
```

[Разбор связанной реализации](symbols-0892.md#sym-891875)

Комментарий исходника

```
Recursively resolves all segment until the final one
```

<a id="sym-893384"></a>

## URemoteControlFunctionLibrary::ExposeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFunctionLibrary.h, строка 92 · prototype

```
bool URemoteControlFunctionLibrary::ExposeProperty(URemoteControlPreset * Preset,UObject * SourceObject,const FString & Property,FRemoteControlOptionalExposeArgs Args)
```

[Разбор связанной реализации](symbols-0892.md#sym-891900)

Комментарий исходника

```
Expose a property in a remote control preset.
@param Preset the preset to expose the property in.
@param SourceObject the object that contains the property to expose.
@param Property the name or path of the property to expose.
@param Args optional arguments.
@return Whether the operation was successful.
```

<a id="sym-893385"></a>

## URemoteControlFunctionLibrary::ExposeFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFunctionLibrary.h, строка 103 · prototype

```
bool URemoteControlFunctionLibrary::ExposeFunction(URemoteControlPreset * Preset,UObject * SourceObject,const FString & Function,FRemoteControlOptionalExposeArgs Args)
```

[Разбор связанной реализации](symbols-0892.md#sym-891901)

Комментарий исходника

```
Expose a function in a remote control preset.
@param Preset the preset to expose the property in.
@param SourceObject the object that contains the property to expose.
@param Function the name of the function to expose.
@param Args optional arguments.
@return Whether the operation was successful.
```

<a id="sym-893386"></a>

## URemoteControlFunctionLibrary::ExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFunctionLibrary.h, строка 113 · prototype

```
bool URemoteControlFunctionLibrary::ExposeActor(URemoteControlPreset * Preset,AActor * Actor,FRemoteControlOptionalExposeArgs Args)
```

[Разбор связанной реализации](symbols-0892.md#sym-891902)

Комментарий исходника

```
Expose an actor in a remote control preset.
@param Preset the preset to expose the property in.
@param Actor the actor to expose.
@param Args optional arguments.
@return Whether the operation was successful.
```

<a id="sym-893387"></a>

## URemoteControlFunctionLibrary::ApplyColorWheelDelta

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFunctionLibrary.h, строка 125 · prototype

```
bool URemoteControlFunctionLibrary::ApplyColorWheelDelta(UObject * TargetObject,const FString & PropertyName,const FColorWheelColor & DeltaValue,const FColorWheelColor & ReferenceColor,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891903)

Комментарий исходника

```
Add/subtract from the value of an FLinearColor property using a delta value based on color wheel coordinates.
@param TargetObject the object that contains the property to modify.
@param PropertyName the name of the property to modify.
@param DeltaValue the amount to change the color by.
@param ReferenceColor if the color's current position on the wheel is ambiguous as calculated from RGB values (e.g. black), use this reference color's position instead.
@param bIsInteractive if true, this is treated as an interactive change. If false, it will be treated as the final value set change.
@return Whether the operation was successful.
```

<a id="sym-893388"></a>

## URemoteControlFunctionLibrary::ApplyColorGradingWheelDelta

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlFunctionLibrary.h, строка 137 · prototype

```
bool URemoteControlFunctionLibrary::ApplyColorGradingWheelDelta(UObject * TargetObject,const FString & PropertyName,const FColorGradingWheelColor & DeltaValue,const FColorGradingWheelColor & ReferenceColor,bool bIsInteractive,float MinValue=0.f,float MaxValue=2.f)
```

[Разбор связанной реализации](symbols-0892.md#sym-891904)

Комментарий исходника

```
Add/subtract from the value of an FVector4 property interpreted as RGBV using a delta value based on color wheel coordinates.
@param TargetObject the object that contains the property to modify.
@param PropertyName the name of the property to modify.
@param DeltaValue the amount to change the color by.
@param ReferenceColor if the color's current position on the wheel is ambiguous as calculated from RGB values (e.g. black), use this reference color's position instead.
@param bIsInteractive if true, this is treated as an interactive change. If false, it will be treated as the final value set change.
@return Whether the operation was successful.
```

<a id="sym-893389"></a>

## FRemoteControlInstanceMaterial::FRemoteControlInstanceMaterial

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 25 · prototype

```
FRemoteControlInstanceMaterial::FRemoteControlInstanceMaterial()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893390"></a>

## FRemoteControlInstanceMaterial::FRemoteControlInstanceMaterial

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 29 · prototype

```
FRemoteControlInstanceMaterial::FRemoteControlInstanceMaterial(URemoteControlPreset * InPreset,FName InLabel,UDEditorParameterValue * InEditorParameterValue,const FRCFieldPathInfo & InOriginalFieldPathInfo,UObject * InInstance,const FRCFieldPathInfo & InFieldPath,const TArray<URemoteControlBinding * > & InBindings)
```

[Разбор связанной реализации](symbols-0892.md#sym-891912)

<a id="sym-893391"></a>

## FRemoteControlInstanceMaterial::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 38 · prototype

```
void FRemoteControlInstanceMaterial::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0892.md#sym-891913)

<a id="sym-893392"></a>

## FRemoteControlInstanceMaterial::CheckIsBoundToPropertyPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 40 · prototype

```
bool FRemoteControlInstanceMaterial::CheckIsBoundToPropertyPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891915)

<a id="sym-893393"></a>

## FRemoteControlInstanceMaterial::ContainsBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 41 · prototype

```
bool FRemoteControlInstanceMaterial::ContainsBoundObjects(TArray<UObject * > InObjects) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891916)

<a id="sym-893394"></a>

## FRemoteControlInstanceMaterial::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 42 · prototype

```
void FRemoteControlInstanceMaterial::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891917)

<a id="sym-893395"></a>

## FRemoteControlInstanceMaterialFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 66 · prototype

```
TSharedRef<IRemoteControlPropertyFactory> FRemoteControlInstanceMaterialFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891918)

<a id="sym-893396"></a>

## FRemoteControlInstanceMaterialFactory::CreateRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 69 · prototype

```
TSharedPtr<FRemoteControlProperty> FRemoteControlInstanceMaterialFactory::CreateRemoteControlProperty(URemoteControlPreset * Preset,UObject * Object,FRCFieldPathInfo FieldPath,FRemoteControlPresetExposeArgs Args)
```

[Разбор связанной реализации](symbols-0892.md#sym-891919)

Комментарий исходника

```
~ Begin IRemoteControlPropertyFactory interface
```

<a id="sym-893397"></a>

## FRemoteControlInstanceMaterialFactory::PostSetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 70 · prototype

```
void FRemoteControlInstanceMaterialFactory::PostSetObjectProperties(UObject * Object,bool bInSuccess) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891920)

<a id="sym-893398"></a>

## FRemoteControlInstanceMaterialFactory::SupportExposedClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlInstanceMaterial.h, строка 71 · prototype

```
bool FRemoteControlInstanceMaterialFactory::SupportExposedClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891921)

<a id="sym-893399"></a>

## FRemoteControlLogger::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 28 · function

```
FRemoteControlLogger & FRemoteControlLogger::Get()
```

Границы Ctags · строки 28–36

```
30 Объявляет — static FRemoteControlLogger* Instance = nullptr;
31 Если (Instance == nullptr)
33   Записывает в Instance значение new FRemoteControlLogger
35 Возвращает *Instance
```

<a id="sym-893400"></a>

## FRemoteControlLogger::FRemoteControlLogger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 41 · prototype

```
FRemoteControlLogger::FRemoteControlLogger()
```

[Разбор связанной реализации](symbols-0892.md#sym-891938)

<a id="sym-893401"></a>

## FRemoteControlLogger::~FRemoteControlLogger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 42 · prototype

```
FRemoteControlLogger::~FRemoteControlLogger()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893402"></a>

## FRemoteControlLogger::Log

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 51 · prototype

```
void FRemoteControlLogger::Log(const FName & InputType,FLogCallback InLogTextCallback,EVerbosityLevel Verbosity=EVerbosityLevel::Log)
```

[Разбор связанной реализации](symbols-0892.md#sym-891939)

Комментарий исходника

```
Log the message

@param InputType Type of the log, protocol, api, webapi
@param InLogTextCallback	Log callback which should return the Text to log
@param Verbosity			Log level
```

<a id="sym-893403"></a>

## FRemoteControlLogger::EnableLog

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 57 · prototype

```
void FRemoteControlLogger::EnableLog(const bool bEnable)
```

[Разбор связанной реализации](symbols-0892.md#sym-891940)

Комментарий исходника

```
Enable/Disable the log for Remote Control
@param bEnable enable flag
```

<a id="sym-893404"></a>

## FRemoteControlLogger::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 60 · function

```
bool FRemoteControlLogger::IsEnabled() const
```

AST · строки 60–60

```
60 Возвращает bIsEnabled
```

<a id="sym-893405"></a>

## FRemoteControlLogger::ClearLog

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 63 · prototype

```
void FRemoteControlLogger::ClearLog() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891941)

Комментарий исходника

```
Removes all messages from log
```

<a id="sym-893406"></a>

## FRemoteControlLogger::GetMessageLogListing

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlLogger.h, строка 67 · function

```
TSharedPtr<IMessageLogListing> FRemoteControlLogger::GetMessageLogListing() const
```

AST · строки 67–67

```
67 Возвращает MessageLogListing
```

<a id="sym-893407"></a>

## FRemoteControlObjectVersion::FRemoteControlObjectVersion

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlObjectVersion.h, строка 45 · function

```
FRemoteControlObjectVersion::FRemoteControlObjectVersion()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-893408"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 37 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnVirtualPropertyContainerModified)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVirtualPropertyContainerModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-893409"></a>

## FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 42 · prototype

```
FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs()
```

[Разбор связанной реализации](symbols-0893.md#sym-892176)

<a id="sym-893410"></a>

## FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 43 · prototype

```
FRemoteControlPresetExposeArgs::FRemoteControlPresetExposeArgs(FString Label,FGuid GroupId,bool bEnableEditCondition=true)
```

[Разбор связанной реализации](symbols-0893.md#sym-892177)

<a id="sym-893411"></a>

## FRemoteControlPropertyIdArgs::FRemoteControlPropertyIdArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 56 · prototype

```
FRemoteControlPropertyIdArgs::FRemoteControlPropertyIdArgs()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893412"></a>

## FRemoteControlPropertyIdArgs::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 58 · function

```
bool FRemoteControlPropertyIdArgs::IsValid() const
```

AST · строки 58–62

```
60 Возвращает VirtualProperty && (SourceObject || SourceClass) && (!SuperType.IsNone() || !SubType.IsNone())
```

<a id="sym-893413"></a>

## FExposedProperty::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 110 · function

```
bool FExposedProperty::IsValid() const
```

AST · строки 110–113

```
112 Возвращает !!Property
```

<a id="sym-893414"></a>

## FExposedFunction::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 125 · function

```
bool FExposedFunction::IsValid() const
```

AST · строки 125–128

```
127 Возвращает Function && DefaultParameters
```

<a id="sym-893415"></a>

## FRCPresetGuidRenewGuard::FRCPresetGuidRenewGuard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 140 · prototype

```
FRCPresetGuidRenewGuard::FRCPresetGuidRenewGuard()
```

[Разбор связанной реализации](symbols-0893.md#sym-892178)

<a id="sym-893416"></a>

## FRCPresetGuidRenewGuard::~FRCPresetGuidRenewGuard

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 141 · prototype

```
FRCPresetGuidRenewGuard::~FRCPresetGuidRenewGuard()
```

[Разбор связанной реализации](symbols-0893.md#sym-892179)

<a id="sym-893417"></a>

## FRCPresetGuidRenewGuard::IsAllowingPresetGuidRenewal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 143 · prototype

```
bool FRCPresetGuidRenewGuard::IsAllowingPresetGuidRenewal()
```

[Разбор связанной реализации](symbols-0893.md#sym-892180)

<a id="sym-893418"></a>

## FRemoteControlPresetGroup::FRemoteControlPresetGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 157 · function

```
FRemoteControlPresetGroup::FRemoteControlPresetGroup()
```

AST · строки 157–159

```
158 Инициализирует — :TagColor(ForceInit)
159 Пустое тело функции.
```

<a id="sym-893419"></a>

## FRemoteControlPresetGroup::FRemoteControlPresetGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 161 · function

```
FRemoteControlPresetGroup::FRemoteControlPresetGroup(FName InName,FGuid InId)
```

AST · строки 161–165

```
162 Инициализирует — : Name(InName) , Id(MoveTemp(InId)) , TagColor(MakeSimilarSaturatedColor())
165 Пустое тело функции.
```

<a id="sym-893420"></a>

## FRemoteControlPresetGroup::GetFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 168 · prototype

```
const TArray<FGuid> & FRemoteControlPresetGroup::GetFields() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892181)

Комментарий исходника

```
Get the fields under this group.
```

<a id="sym-893421"></a>

## FRemoteControlPresetGroup::AccessFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 171 · prototype

```
TArray<FGuid> & FRemoteControlPresetGroup::AccessFields()
```

[Разбор связанной реализации](symbols-0893.md#sym-892182)

Комментарий исходника

```
Get the fields under this group (Non-const)
```

<a id="sym-893422"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 173 · function

```
bool operator ==(const FRemoteControlPresetGroup & LHS,const FRemoteControlPresetGroup & RHS)
```

Результат определяет оператор == для левого операнда LHS.Id и правого операнда RHS.Id.

AST · строки 173–176

```
175 Возвращает LHS.Id == RHS.Id
```

<a id="sym-893423"></a>

## FRemoteControlPresetGroup::MakeSimilarSaturatedColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 183 · function

```
FLinearColor FRemoteControlPresetGroup::MakeSimilarSaturatedColor(float InSaturationLevel=0.5f)
```

AST · строки 183–188

```
185 Объявляет — const uint8 Hue = (uint8)(FMath::FRand() * 255.f);
186 Объявляет — const uint8 Saturation = (uint8)(255.f * InSaturationLevel);
187 Возвращает FLinearColor::MakeFromHSV8(Hue, Saturation, 255)
```

<a id="sym-893424"></a>

## FRemoteControlPresetLayout::FRemoteControlPresetLayout

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 224 · prototype

```
FRemoteControlPresetLayout::FRemoteControlPresetLayout()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893425"></a>

## FRemoteControlPresetLayout::FRemoteControlPresetLayout

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 225 · prototype

```
FRemoteControlPresetLayout::FRemoteControlPresetLayout(URemoteControlPreset * OwnerPreset)
```

[Разбор связанной реализации](symbols-0893.md#sym-892183)

<a id="sym-893426"></a>

## FRemoteControlPresetLayout::GetDefaultGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 228 · prototype

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::GetDefaultGroup()
```

[Разбор связанной реализации](symbols-0893.md#sym-892184)

Комментарий исходника

```
Get or create the default group.
```

<a id="sym-893427"></a>

## FRemoteControlPresetLayout::GetDefaultGroupOrder

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 230 · function

```
TArray<FGuid> & FRemoteControlPresetLayout::GetDefaultGroupOrder()
```

Границы Ctags · строки 230–230

```
230 Возвращает DefaultGroupOrder
```

<a id="sym-893428"></a>

## FRemoteControlPresetLayout::SetDefaultGroupOrder

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 232 · function

```
void FRemoteControlPresetLayout::SetDefaultGroupOrder(const TArray<FGuid> & InNewDefaultGroupOrder)
```

Выполняет присваивание DefaultGroupOrder из InNewDefaultGroupOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в DefaultGroupOrder значение InNewDefaultGroupOrder
```

<a id="sym-893429"></a>

## FRemoteControlPresetLayout::IsDefaultGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 234 · prototype

```
bool FRemoteControlPresetLayout::IsDefaultGroup(FGuid GroupId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892185)

Комментарий исходника

```
Returns true when the given group id is a default one.
```

<a id="sym-893430"></a>

## FRemoteControlPresetLayout::GetTagColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 237 · prototype

```
FLinearColor FRemoteControlPresetLayout::GetTagColor(FGuid GroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892186)

Комментарий исходника

```
Returns the tag color of the given group id.
```

<a id="sym-893431"></a>

## FRemoteControlPresetLayout::GetGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 244 · prototype

```
FRemoteControlPresetGroup * FRemoteControlPresetLayout::GetGroup(FGuid GroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892187)

Комментарий исходника

```
Get a group by searching by ID.
@param GroupId the id to use.
@return A pointer to the found group or nullptr.
```

<a id="sym-893432"></a>

## FRemoteControlPresetLayout::GetGroupByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 252 · prototype

```
FRemoteControlPresetGroup * FRemoteControlPresetLayout::GetGroupByName(FName GroupName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892189)

Комментарий исходника

```
Get a group by searching by name.
@param GroupName the name to use.
@return A pointer to the found group or nullptr.
```

<a id="sym-893433"></a>

## FRemoteControlPresetLayout::CreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 256 · prototype

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::CreateGroup(FName GroupName,FGuid GroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892191)

Комментарий исходника

```
Create a group by giving it a name and ID
```

<a id="sym-893434"></a>

## FRemoteControlPresetLayout::CreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 259 · prototype

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::CreateGroup(FName GroupName=NAME_None)
```

[Разбор связанной реализации](symbols-0893.md#sym-892192)

Комментарий исходника

```
Create a group in the layout with a given name.
```

<a id="sym-893435"></a>

## FRemoteControlPresetLayout::FindGroupFromField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 267 · prototype

```
FRemoteControlPresetGroup * FRemoteControlPresetLayout::FindGroupFromField(FGuid FieldId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892194)

Комментарий исходника

```
Search for a group that contains a certain field.
@param FieldId the field to search a group for.
@return A pointer to the found group or nullptr.
```

<a id="sym-893436"></a>

## FRemoteControlPresetLayout::SwapGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 270 · prototype

```
void FRemoteControlPresetLayout::SwapGroups(FGuid OriginGroupId,FGuid TargetGroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892195)

Комментарий исходника

```
Swap two groups.
```

<a id="sym-893437"></a>

## FRemoteControlPresetLayout::SwapFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 273 · prototype

```
void FRemoteControlPresetLayout::SwapFields(const FFieldSwapArgs & InFieldSwapArgs)
```

[Разбор связанной реализации](symbols-0893.md#sym-892196)

Комментарий исходника

```
Swap fields across groups or in the same one.
```

<a id="sym-893438"></a>

## FRemoteControlPresetLayout::SwapFieldsDefaultGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 276 · prototype

```
void FRemoteControlPresetLayout::SwapFieldsDefaultGroup(const FFieldSwapArgs & FieldSwapArgs,const FGuid InFieldRealGroup,TArray<FGuid> InEntities)
```

[Разбор связанной реализации](symbols-0893.md#sym-892197)

Комментарий исходника

```
Swap fields across groups or in the same one for the default group.
```

<a id="sym-893439"></a>

## FRemoteControlPresetLayout::DeleteGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 279 · prototype

```
void FRemoteControlPresetLayout::DeleteGroup(FGuid GroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892198)

Комментарий исходника

```
Delete a group from the layout.
```

<a id="sym-893440"></a>

## FRemoteControlPresetLayout::RenameGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 282 · prototype

```
void FRemoteControlPresetLayout::RenameGroup(FGuid GroupId,FName NewGroupName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892200)

Комментарий исходника

```
Rename a group in the layout.
```

<a id="sym-893441"></a>

## FRemoteControlPresetLayout::GetGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 285 · prototype

```
const TArray<FRemoteControlPresetGroup> & FRemoteControlPresetLayout::GetGroups() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892201)

Комментарий исходника

```
Get this layout's groups.
```

<a id="sym-893442"></a>

## FRemoteControlPresetLayout::AccessGroups

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 291 · prototype

```
TArray<FRemoteControlPresetGroup> & FRemoteControlPresetLayout::AccessGroups()
```

[Разбор связанной реализации](symbols-0893.md#sym-892202)

Комментарий исходника

```
Non-Const getter for this layout's groups. 
@Note Use carefully, as adding/removing groups should be done using their respective methods.
```

<a id="sym-893443"></a>

## FRemoteControlPresetLayout::AddField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 294 · prototype

```
void FRemoteControlPresetLayout::AddField(FGuid GroupId,FGuid FieldId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892203)

Комментарий исходника

```
Append a field to the group's field list.
```

<a id="sym-893444"></a>

## FRemoteControlPresetLayout::InsertFieldAt

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 297 · prototype

```
void FRemoteControlPresetLayout::InsertFieldAt(FGuid GroupId,FGuid FieldId,int32 Index)
```

[Разбор связанной реализации](symbols-0893.md#sym-892204)

Комментарий исходника

```
Insert a field in the group.
```

<a id="sym-893445"></a>

## FRemoteControlPresetLayout::RemoveField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 300 · prototype

```
void FRemoteControlPresetLayout::RemoveField(FGuid GroupId,FGuid FieldId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892205)

Комментарий исходника

```
Remove a field using the field's name.
```

<a id="sym-893446"></a>

## FRemoteControlPresetLayout::RemoveFieldAt

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 303 · prototype

```
void FRemoteControlPresetLayout::RemoveFieldAt(FGuid GroupId,int32 Index)
```

[Разбор связанной реализации](symbols-0893.md#sym-892206)

Комментарий исходника

```
Remove a field at a provided index.
```

<a id="sym-893447"></a>

## FRemoteControlPresetLayout::GetOwner

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 306 · prototype

```
URemoteControlPreset * FRemoteControlPresetLayout::GetOwner()
```

[Разбор связанной реализации](symbols-0893.md#sym-892207)

Комментарий исходника

```
Get the preset that owns this layout.
```

<a id="sym-893448"></a>

## FRemoteControlPresetLayout::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 312 · prototype

```
void FRemoteControlPresetLayout::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0893.md#sym-892208)

Комментарий исходника

```
@brief Called internally when entity Ids are renewed.
@param InEntityIdMap Map of old Id to new Id.
```

<a id="sym-893449"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 315 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGroupAdded,const FRemoteControlPresetGroup &)
```

Явное объявление · строки 315–315

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroupAdded,const FRemoteControlPresetGroup &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893450"></a>

## FRemoteControlPresetLayout::OnGroupAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 316 · function

```
FOnGroupAdded & FRemoteControlPresetLayout::OnGroupAdded()
```

Границы Ctags · строки 316–316

```
316 Возвращает OnGroupAddedDelegate
```

<a id="sym-893451"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 318 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGroupDeleted,FRemoteControlPresetGroup)
```

Явное объявление · строки 318–318

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroupDeleted,FRemoteControlPresetGroup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893452"></a>

## FRemoteControlPresetLayout::OnGroupDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 319 · function

```
FOnGroupDeleted & FRemoteControlPresetLayout::OnGroupDeleted()
```

Границы Ctags · строки 319–319

```
319 Возвращает OnGroupDeletedDelegate
```

<a id="sym-893453"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 321 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGroupOrderChanged,const TArray<FGuid> &)
```

Явное объявление · строки 321–321

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroupOrderChanged,const TArray<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893454"></a>

## FRemoteControlPresetLayout::OnGroupOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 322 · function

```
FOnGroupOrderChanged & FRemoteControlPresetLayout::OnGroupOrderChanged()
```

Границы Ctags · строки 322–322

```
322 Возвращает OnGroupOrderChangedDelegate
```

<a id="sym-893455"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 324 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGroupRenamed,const FGuid &,FName)
```

Явное объявление · строки 324–324

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroupRenamed,const FGuid &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893456"></a>

## FRemoteControlPresetLayout::OnGroupRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 325 · function

```
FOnGroupRenamed & FRemoteControlPresetLayout::OnGroupRenamed()
```

Границы Ctags · строки 325–325

```
325 Возвращает OnGroupRenamedDelegate
```

<a id="sym-893457"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 327 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnFieldAdded,const FGuid &,const FGuid &,int32)
```

Явное объявление · строки 327–327

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFieldAdded,const FGuid &,const FGuid &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-893458"></a>

## FRemoteControlPresetLayout::OnFieldAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 328 · function

```
FOnFieldAdded & FRemoteControlPresetLayout::OnFieldAdded()
```

Границы Ctags · строки 328–328

```
328 Возвращает OnFieldAddedDelegate
```

<a id="sym-893459"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 330 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnFieldDeleted,const FGuid &,const FGuid &,int32)
```

Явное объявление · строки 330–330

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFieldDeleted,const FGuid &,const FGuid &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-893460"></a>

## FRemoteControlPresetLayout::OnFieldDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 331 · function

```
FOnFieldDeleted & FRemoteControlPresetLayout::OnFieldDeleted()
```

Границы Ctags · строки 331–331

```
331 Возвращает OnFieldDeletedDelegate
```

<a id="sym-893461"></a>

## FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 333 · prototype

```
FRemoteControlPresetLayout::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFieldOrderChanged,const FGuid &,const TArray<FGuid> &)
```

Явное объявление · строки 333–333

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFieldOrderChanged,const FGuid &,const TArray<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893462"></a>

## FRemoteControlPresetLayout::OnFieldOrderChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 334 · function

```
FOnFieldOrderChanged & FRemoteControlPresetLayout::OnFieldOrderChanged()
```

Границы Ctags · строки 334–334

```
334 Возвращает OnFieldOrderChangedDelegate
```

<a id="sym-893463"></a>

## FRemoteControlPresetLayout::CreateGroupInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 338 · prototype

```
FRemoteControlPresetGroup & FRemoteControlPresetLayout::CreateGroupInternal(FName GroupName,FGuid GroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892209)

Комментарий исходника

```
Create a group by providing a name and ID.
```

<a id="sym-893464"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 374 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostLoadRemoteControlPreset,URemoteControlPreset *)
```

Явное объявление · строки 374–374

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostLoadRemoteControlPreset,URemoteControlPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893465"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 378 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostInitPropertiesRemoteControlPreset,URemoteControlPreset *)
```

Явное объявление · строки 378–378

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostInitPropertiesRemoteControlPreset,URemoteControlPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893466"></a>

## URemoteControlPreset::URemoteControlPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 381 · prototype

```
URemoteControlPreset::URemoteControlPreset()
```

[Разбор связанной реализации](symbols-0893.md#sym-892210)

<a id="sym-893467"></a>

## URemoteControlPreset::PostInitProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 384 · prototype

```
void URemoteControlPreset::PostInitProperties()
```

[Разбор связанной реализации](symbols-0893.md#sym-892211)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-893468"></a>

## URemoteControlPreset::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 385 · prototype

```
void URemoteControlPreset::PostLoad()
```

[Разбор связанной реализации](symbols-0893.md#sym-892213)

<a id="sym-893469"></a>

## URemoteControlPreset::PostDuplicate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 386 · prototype

```
void URemoteControlPreset::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0893.md#sym-892214)

<a id="sym-893470"></a>

## URemoteControlPreset::BeginDestroy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 387 · prototype

```
void URemoteControlPreset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0893.md#sym-892215)

<a id="sym-893471"></a>

## URemoteControlPreset::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 390 · prototype

```
void URemoteControlPreset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0893.md#sym-892212)

<a id="sym-893472"></a>

## URemoteControlPreset::GetPresetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 397 · function

```
const FGuid & URemoteControlPreset::GetPresetId() const
```

Границы Ctags · строки 397–397

```
397 Возвращает PresetId
```

<a id="sym-893473"></a>

## URemoteControlPreset::GetPresetName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 402 · prototype

```
FName URemoteControlPreset::GetPresetName() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892216)

Комментарий исходника

```
Returns the FName that represents this asset or hosted preset.
```

<a id="sym-893474"></a>

## URemoteControlPreset::ExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 410 · prototype

```
TWeakPtr<FRemoteControlActor> URemoteControlPreset::ExposeActor(AActor * Actor,FRemoteControlPresetExposeArgs Args=FRemoteControlPresetExposeArgs ())
```

[Разбор связанной реализации](symbols-0893.md#sym-892217)

Комментарий исходника

```
Expose an actor on this preset.
@param Actor the actor to expose.
@param Args The arguments used to expose the actor.
@return The exposed actor.
```

<a id="sym-893475"></a>

## URemoteControlPreset::FindExposedProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 418 · prototype

```
TSharedPtr<FRemoteControlProperty> URemoteControlPreset::FindExposedProperty(UObject * InOuterObject,const FRCFieldPathInfo & InFieldPath) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892219)

Комментарий исходника

```
Gets a given object's property exposed property guid in this preset
@param InOuterObject the object to check
@param InFieldPath the path to the property
@return The exposed property if found, nullptr otherwise
```

<a id="sym-893476"></a>

## URemoteControlPreset::ExposeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 427 · prototype

```
TWeakPtr<FRemoteControlProperty> URemoteControlPreset::ExposeProperty(UObject * Object,FRCFieldPathInfo FieldPath,FRemoteControlPresetExposeArgs Args=FRemoteControlPresetExposeArgs ())
```

[Разбор связанной реализации](symbols-0893.md#sym-892240)

Комментарий исходника

```
Expose a property on this preset.
@param Object the object that holds the property.
@param FieldPath The name/path to the property.
@param Args Optional arguments used to expose the property.
@return The exposed property.
```

<a id="sym-893477"></a>

## URemoteControlPreset::ExposeFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 436 · prototype

```
TWeakPtr<FRemoteControlFunction> URemoteControlPreset::ExposeFunction(UObject * Object,UFunction * Function,FRemoteControlPresetExposeArgs Args=FRemoteControlPresetExposeArgs ())
```

[Разбор связанной реализации](symbols-0893.md#sym-892242)

Комментарий исходника

```
Expose a function on this preset.
@param Object the object that holds the property.
@param Function The function to expose.
@param Args Optional arguments used to expose the property.
@return The exposed function.
```

<a id="sym-893478"></a>

## URemoteControlPreset::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 442 · function

```
TArray<TWeakPtr<const ExposableEntityType>> URemoteControlPreset::GetExposedEntities() const
```

AST · строки 442–453

```
444 Операция — static_assert(TIsDerivedFrom<ExposableEntityType, FRemoteControlEntity>::Value, "ExposableEntityType must derive from FRemoteControlEntity.");
445 Объявляет — TArray<TWeakPtr<const ExposableEntityType>> ReturnedEntities;
446 Объявляет — TArray<TSharedPtr<const FRemoteControlEntity>> Entities = GetEntities(ExposableEntityType::StaticStruct());
447 Вызывает Algo::Transform(Entities, ReturnedEntities, [](const TSharedPtr<const FRemoteControlEntity>& Entity) { return StaticCastSharedPtr<const ExposableEntityType>(Entity); })
452 Возвращает ReturnedEntities
```

<a id="sym-893479"></a>

## URemoteControlPreset::GetExposedEntities::__anonc8a9200f0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 449 · function

```
URemoteControlPreset::GetExposedEntities::__anonc8a9200f0102(const TSharedPtr<const FRemoteControlEntity>& Entity)
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — []
450 Возвращает StaticCastSharedPtr<const ExposableEntityType>(Entity)
```

<a id="sym-893480"></a>

## URemoteControlPreset::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 459 · function

```
TArray<TWeakPtr<ExposableEntityType>> URemoteControlPreset::GetExposedEntities()
```

AST · строки 459–471

```
461 Операция — static_assert(TIsDerivedFrom<ExposableEntityType, FRemoteControlEntity>::Value, "ExposableEntityType must derive from FRemoteControlEntity.");
463 Объявляет — TArray<TWeakPtr<ExposableEntityType>> ReturnedEntities;
464 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> Entities = GetEntities(ExposableEntityType::StaticStruct());
465 Вызывает Algo::Transform(Entities, ReturnedEntities, [](const TSharedPtr<FRemoteControlEntity>& Entity) { return StaticCastSharedPtr<ExposableEntityType>(Entity); })
470 Возвращает ReturnedEntities
```

<a id="sym-893481"></a>

## URemoteControlPreset::GetExposedEntities::__anonc8a9200f0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 467 · function

```
URemoteControlPreset::GetExposedEntities::__anonc8a9200f0202(const TSharedPtr<FRemoteControlEntity>& Entity)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — []
468 Возвращает StaticCastSharedPtr<ExposableEntityType>(Entity)
```

<a id="sym-893482"></a>

## URemoteControlPreset::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 473 · function

```
TArray<TWeakPtr<FRemoteControlEntity>> URemoteControlPreset::GetExposedEntities(UScriptStruct * EntityType)
```

AST · строки 473–479

```
475 Объявляет — TArray<TWeakPtr<FRemoteControlEntity>> ReturnedEntities;
476 Объявляет — const TArray<TSharedPtr<FRemoteControlEntity>> Entities = GetEntities(EntityType);
477 Вызывает ReturnedEntities.Append(Entities)
478 Возвращает ReturnedEntities
```

<a id="sym-893483"></a>

## URemoteControlPreset::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 487 · function

```
TWeakPtr<const ExposableEntityType> URemoteControlPreset::GetExposedEntity(const FGuid & ExposedEntityId) const
```

AST · строки 487–491

```
489 Операция — static_assert(TIsDerivedFrom<ExposableEntityType, FRemoteControlEntity>::Value, "ExposableEntityType must derive from FRemoteControlEntity.");
490 Возвращает StaticCastSharedPtr<const ExposableEntityType>(FindEntityById(ExposedEntityId, ExposableEntityType::StaticStruct()))
```

<a id="sym-893484"></a>

## URemoteControlPreset::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 499 · function

```
TWeakPtr<ExposableEntityType> URemoteControlPreset::GetExposedEntity(const FGuid & ExposedEntityId)
```

AST · строки 499–503

```
501 Операция — static_assert(TIsDerivedFrom<ExposableEntityType, FRemoteControlEntity>::Value, "ExposableEntityType must derive from FRemoteControlEntity.");
502 Возвращает StaticCastSharedPtr<ExposableEntityType>(FindEntityById(ExposedEntityId, ExposableEntityType::StaticStruct()))
```

<a id="sym-893485"></a>

## URemoteControlPreset::GetExposedEntityType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 506 · prototype

```
const UScriptStruct * URemoteControlPreset::GetExposedEntityType(const FGuid & ExposedEntityId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892294)

Комментарий исходника

```
Get the type of an exposed entity by querying with its id. (ie. FRemoteControlActor)
```

<a id="sym-893486"></a>

## URemoteControlPreset::GetExposedEntityTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 509 · prototype

```
const TSet<TObjectPtr<UScriptStruct>> & URemoteControlPreset::GetExposedEntityTypes() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892295)

Комментарий исходника

```
Get all types of exposed entities currently exposed. (ie. FRemoteControlActor)
```

<a id="sym-893487"></a>

## URemoteControlPreset::HasEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 512 · prototype

```
const bool URemoteControlPreset::HasEntities() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892296)

Комментарий исходника

```
Returns true when Exposed Entities is populated.
```

<a id="sym-893488"></a>

## URemoteControlPreset::IsExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 515 · prototype

```
bool URemoteControlPreset::IsExposed(const FGuid & ExposedEntityId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892298)

Комментарий исходника

```
Returns whether an entity is exposed on the preset.
```

<a id="sym-893489"></a>

## URemoteControlPreset::RenameExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 524 · prototype

```
FName URemoteControlPreset::RenameExposedEntity(const FGuid & ExposedEntityId,FName NewLabel)
```

[Разбор связанной реализации](symbols-0893.md#sym-892297)

Комментарий исходника

```
Change the label of an entity.
@param ExposedEntityId the id of the entity to rename.
@param NewLabel the new label to assign to the entity.
@return The assigned label, which might be suffixed if the label already exists in the registry, 
        or NAME_None if the entity was not found.
```

<a id="sym-893490"></a>

## URemoteControlPreset::GetExposedEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 530 · prototype

```
FGuid URemoteControlPreset::GetExposedEntityId(FName Label) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892291)

Комментарий исходника

```
Get the ID of an exposed entity using its label.
@return an invalid guid if the exposed entity was not found.
```

<a id="sym-893491"></a>

## URemoteControlPreset::GetField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 536 · prototype

```
TOptional<FRemoteControlField> URemoteControlPreset::GetField(FGuid FieldId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892299)

Комментарий исходника

```
Get a field ptr using it's id.
```

<a id="sym-893492"></a>

## URemoteControlPreset::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 542 · prototype

```
TOptional<FRemoteControlFunction> URemoteControlPreset::GetFunction(FName FunctionLabel) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892268)

Комментарий исходника

```
Get an exposed function using its label.
```

<a id="sym-893493"></a>

## URemoteControlPreset::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 548 · prototype

```
TOptional<FRemoteControlProperty> URemoteControlPreset::GetProperty(FName PropertyLabel) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892270)

Комментарий исходника

```
Get an exposed property using its label.
```

<a id="sym-893494"></a>

## URemoteControlPreset::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 554 · prototype

```
TOptional<FRemoteControlFunction> URemoteControlPreset::GetFunction(FGuid FunctionId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892269)

Комментарий исходника

```
Get an exposed function using its id.
```

<a id="sym-893495"></a>

## URemoteControlPreset::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 560 · prototype

```
TOptional<FRemoteControlProperty> URemoteControlPreset::GetProperty(FGuid PropertyId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892271)

Комментарий исходника

```
Get an exposed property using its id.
```

<a id="sym-893496"></a>

## URemoteControlPreset::RenameField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 568 · prototype

```
void URemoteControlPreset::RenameField(FName OldFieldLabel,FName NewFieldLabel)
```

[Разбор связанной реализации](symbols-0893.md#sym-892272)

Комментарий исходника

```
Rename a field.
@param OldFieldLabel the target field's label.
@param NewFieldLabel the field's new label.
```

<a id="sym-893497"></a>

## URemoteControlPreset::ResolveExposedProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 578 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<FExposedProperty> URemoteControlPreset::ResolveExposedProperty(FName PropertyLabel) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892273)

<a id="sym-893498"></a>

## URemoteControlPreset::ResolveExposedFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 589 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<FExposedFunction> URemoteControlPreset::ResolveExposedFunction(FName FunctionLabel) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892274)

<a id="sym-893499"></a>

## URemoteControlPreset::Unexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 596 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URemoteControlPreset::Unexpose(FName EntityLabel)
```

[Разбор связанной реализации](symbols-0893.md#sym-892275)

Комментарий исходника

```
Unexpose an entity from the preset.
@param EntityLabel The label of the entity to unexpose.
```

<a id="sym-893500"></a>

## URemoteControlPreset::Unexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 602 · prototype

```
void URemoteControlPreset::Unexpose(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892276)

Комментарий исходника

```
Unexpose an entity from the preset.
@param EntityId the entity's id.
```

<a id="sym-893501"></a>

## URemoteControlPreset::CacheLayoutData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 605 · prototype

```
void URemoteControlPreset::CacheLayoutData()
```

[Разбор связанной реализации](symbols-0893.md#sym-892277)

Комментарий исходника

```
Cache this preset's layout data.
```

<a id="sym-893502"></a>

## URemoteControlPreset::CacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 608 · prototype

```
void URemoteControlPreset::CacheControllersLabels() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892278)

Комментарий исходника

```
Cache this preset's controllers labels.
```

<a id="sym-893503"></a>

## URemoteControlPreset::ResolvedBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 612 · prototype

```
TArray<UObject * > URemoteControlPreset::ResolvedBoundObjects(FName FieldLabel)
```

[Разбор связанной реализации](symbols-0893.md#sym-892279)

Комментарий исходника

```
Resolves exposed property/function bounded objects
```

<a id="sym-893504"></a>

## URemoteControlPreset::RebindUnboundEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 617 · prototype

```
void URemoteControlPreset::RebindUnboundEntities()
```

[Разбор связанной реализации](symbols-0893.md#sym-892280)

Комментарий исходника

```
Attempt to rebind all currently unbound properties.
```

<a id="sym-893505"></a>

## URemoteControlPreset::RebindAllEntitiesUnderSameActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 622 · prototype

```
void URemoteControlPreset::RebindAllEntitiesUnderSameActor(const FGuid & EntityId,AActor * NewActor,bool bUseRebindingContext=true)
```

[Разбор связанной реализации](symbols-0893.md#sym-892282)

Комментарий исходника

```
Given a RC Entity, rebind all entities with the same owner to a new actor.
```

<a id="sym-893506"></a>

## URemoteControlPreset::RenewEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 627 · prototype

```
void URemoteControlPreset::RenewEntityIds()
```

[Разбор связанной реализации](symbols-0893.md#sym-892283)

Комментарий исходника

```
Renews all exposed entity guids. Necessary when duplicating.
```

<a id="sym-893507"></a>

## URemoteControlPreset::RenewControllerIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 632 · prototype

```
void URemoteControlPreset::RenewControllerIds()
```

[Разбор связанной реализации](symbols-0893.md#sym-892284)

Комментарий исходника

```
Renews all controller guids. Necessary when duplicating.
```

<a id="sym-893508"></a>

## URemoteControlPreset::SetControllerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 640 · prototype

```
FName URemoteControlPreset::SetControllerDisplayName(FGuid InControllerGuid,const FName & InNewName) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892285)

Комментарий исходника

```
Rename the given controller with the new name if the name is unique
@param InControllerGuid Id of the controller to rename
@param InNewName New name for the controller
@return New name of the controller
```

<a id="sym-893509"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 642 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresetEntityEvent,URemoteControlPreset *,const FGuid &)
```

Явное объявление · строки 642–642

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetEntityEvent,URemoteControlPreset *,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893510"></a>

## URemoteControlPreset::OnEntityExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 643 · function

```
FOnPresetEntityEvent & URemoteControlPreset::OnEntityExposed()
```

Границы Ctags · строки 643–643

```
643 Возвращает OnEntityExposedDelegate
```

<a id="sym-893511"></a>

## URemoteControlPreset::OnEntityUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 644 · function

```
FOnPresetEntityEvent & URemoteControlPreset::OnEntityUnexposed()
```

Границы Ctags · строки 644–644

```
644 Возвращает OnEntityUnexposedDelegate
```

<a id="sym-893512"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 646 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresetExposedPropertiesModified,URemoteControlPreset *,const TSet<FGuid> &)
```

Явное объявление · строки 646–646

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetExposedPropertiesModified,URemoteControlPreset *,const TSet<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893513"></a>

## URemoteControlPreset::OnExposedPropertiesModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 650 · function

```
FOnPresetExposedPropertiesModified & URemoteControlPreset::OnExposedPropertiesModified()
```

Границы Ctags · строки 650–650

```
650 Возвращает OnPropertyChangedDelegate
```

<a id="sym-893514"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 652 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresetEntitiesUpdatedEvent,URemoteControlPreset *,const TSet<FGuid> &)
```

Явное объявление · строки 652–652

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetEntitiesUpdatedEvent,URemoteControlPreset *,const TSet<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893515"></a>

## URemoteControlPreset::OnEntitiesUpdated

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 656 · function

```
FOnPresetEntitiesUpdatedEvent & URemoteControlPreset::OnEntitiesUpdated()
```

Границы Ctags · строки 656–656

```
656 Возвращает OnEntitiesUpdatedDelegate
```

<a id="sym-893516"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 658 · function

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEntityRebind,const FGuid &)
```

Границы Ctags · строки 658–659

```
659 Возвращает OnEntityRebindDelegate
```

<a id="sym-893517"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 661 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresetPropertyExposed,URemoteControlPreset *,FName)
```

Явное объявление · строки 661–661

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetPropertyExposed,URemoteControlPreset *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893518"></a>

## URemoteControlPreset::OnPropertyExposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 663 · function

```
FOnPresetPropertyExposed & URemoteControlPreset::OnPropertyExposed()
```

Границы Ctags · строки 663–663

```
663 Возвращает OnPropertyExposedDelegate
```

<a id="sym-893519"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 665 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresetPropertyUnexposed,URemoteControlPreset *,FName)
```

Явное объявление · строки 665–665

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetPropertyUnexposed,URemoteControlPreset *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893520"></a>

## URemoteControlPreset::OnPropertyUnexposed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 667 · function

```
FOnPresetPropertyUnexposed & URemoteControlPreset::OnPropertyUnexposed()
```

Границы Ctags · строки 667–667

```
667 Возвращает OnPropertyUnexposedDelegate
```

<a id="sym-893521"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 671 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPropertyIdsRenewed,URemoteControlPreset *,const FGuidToGuidMap &)
```

Явное объявление · строки 671–671

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyIdsRenewed,URemoteControlPreset *,const FGuidToGuidMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893522"></a>

## URemoteControlPreset::OnPropertyIdsRenewed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 672 · function

```
FOnPropertyIdsRenewed & URemoteControlPreset::OnPropertyIdsRenewed()
```

Границы Ctags · строки 672–672

```
672 Возвращает OnPropertyIdsRenewedDelegate
```

<a id="sym-893523"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 674 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPresetFieldRenamed,URemoteControlPreset *,FName,FName)
```

Явное объявление · строки 674–674

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetFieldRenamed,URemoteControlPreset *,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-893524"></a>

## URemoteControlPreset::OnFieldRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 675 · function

```
FOnPresetFieldRenamed & URemoteControlPreset::OnFieldRenamed()
```

Границы Ctags · строки 675–675

```
675 Возвращает OnPresetFieldRenamed
```

<a id="sym-893525"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 677 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPresetMetadataModified,URemoteControlPreset *)
```

Явное объявление · строки 677–677

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetMetadataModified,URemoteControlPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893526"></a>

## URemoteControlPreset::OnMetadataModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 678 · function

```
FOnPresetMetadataModified & URemoteControlPreset::OnMetadataModified()
```

Границы Ctags · строки 678–678

```
678 Возвращает OnMetadataModifiedDelegate
```

<a id="sym-893527"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 680 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_FourParams(FOnActorPropertyModified,URemoteControlPreset *,FRemoteControlActor &,UObject *,FProperty *)
```

Явное объявление · строки 680–680

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorPropertyModified,URemoteControlPreset *,FRemoteControlActor &,UObject *,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-893528"></a>

## URemoteControlPreset::OnActorPropertyModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 681 · function

```
FOnActorPropertyModified & URemoteControlPreset::OnActorPropertyModified()
```

Границы Ctags · строки 681–681

```
681 Возвращает OnActorPropertyModifiedDelegate
```

<a id="sym-893529"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 683 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPresetLayoutModified,URemoteControlPreset *)
```

Явное объявление · строки 683–683

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresetLayoutModified,URemoteControlPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-893530"></a>

## URemoteControlPreset::OnPresetLayoutModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 684 · function

```
FOnPresetLayoutModified & URemoteControlPreset::OnPresetLayoutModified()
```

Границы Ctags · строки 684–684

```
684 Возвращает OnPresetLayoutModifiedDelegate
```

<a id="sym-893531"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 686 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnControllerAdded,URemoteControlPreset *,const FName,const FGuid &)
```

Явное объявление · строки 686–686

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerAdded,URemoteControlPreset *,const FName,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-893532"></a>

## URemoteControlPreset::OnControllerAdded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 687 · function

```
FOnControllerAdded & URemoteControlPreset::OnControllerAdded()
```

Границы Ctags · строки 687–687

```
687 Возвращает OnControllerAddedDelegate
```

<a id="sym-893533"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 689 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnControllerRemoved,URemoteControlPreset *,const FGuid &)
```

Явное объявление · строки 689–689

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerRemoved,URemoteControlPreset *,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893534"></a>

## URemoteControlPreset::OnControllerRemoved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 690 · function

```
FOnControllerRemoved & URemoteControlPreset::OnControllerRemoved()
```

Границы Ctags · строки 690–690

```
690 Возвращает OnControllerRemovedDelegate
```

<a id="sym-893535"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 692 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnControllerRenamed,URemoteControlPreset *,const FName,const FName)
```

Явное объявление · строки 692–692

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerRenamed,URemoteControlPreset *,const FName,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-893536"></a>

## URemoteControlPreset::OnControllerRenamed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 693 · function

```
FOnControllerRenamed & URemoteControlPreset::OnControllerRenamed()
```

Границы Ctags · строки 693–693

```
693 Возвращает OnControllerRenamedDelegate
```

<a id="sym-893537"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 695 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnControllerIdsRenewed,URemoteControlPreset *,const FGuidToGuidMap &)
```

Явное объявление · строки 695–695

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerIdsRenewed,URemoteControlPreset *,const FGuidToGuidMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893538"></a>

## URemoteControlPreset::OnControllerIdsRenewed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 696 · function

```
FOnControllerIdsRenewed & URemoteControlPreset::OnControllerIdsRenewed()
```

Границы Ctags · строки 696–696

```
696 Возвращает OnControllerIdsRenewedDelegate
```

<a id="sym-893539"></a>

## URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 698 · prototype

```
URemoteControlPreset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnControllerModified,URemoteControlPreset *,const TSet<FGuid> &)
```

Явное объявление · строки 698–698

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerModified,URemoteControlPreset *,const TSet<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-893540"></a>

## URemoteControlPreset::OnControllerModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 699 · function

```
FOnControllerModified & URemoteControlPreset::OnControllerModified()
```

Границы Ctags · строки 699–699

```
699 Возвращает OnControllerModifiedDelegate
```

<a id="sym-893541"></a>

## URemoteControlPreset::NotifyExposedPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 702 · prototype

```
void URemoteControlPreset::NotifyExposedPropertyChanged(FName PropertyLabel)
```

[Разбор связанной реализации](symbols-0893.md#sym-892286)

<a id="sym-893542"></a>

## URemoteControlPreset::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 704 · prototype

```
void URemoteControlPreset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0893.md#sym-892287)

<a id="sym-893543"></a>

## URemoteControlPreset::GetEntityName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 713 · prototype

```
FName URemoteControlPreset::GetEntityName(const FName InDesiredName,UObject * InObject,const FRCFieldPathInfo & InFieldPath) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892267)

Комментарий исходника

```
Get entity name from given Desired or UObject + Field Path 
@param InDesiredName		Given name, it might be none
@param InObject			Bound object input
@param InFieldPath		Bound field path
@return Computing name of the entity
```

<a id="sym-893544"></a>

## URemoteControlPreset::GenerateUniqueLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 716 · prototype

```
FName URemoteControlPreset::GenerateUniqueLabel(const FName InDesiredName) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892220)

Комментарий исходника

```
Generate label from Registry
```

<a id="sym-893545"></a>

## URemoteControlPreset::GetSignatureRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 719 · function

```
URCSignatureRegistry * URemoteControlPreset::GetSignatureRegistry() const
```

AST · строки 719–722

```
721 Возвращает Signatures
```

<a id="sym-893546"></a>

## URemoteControlPreset::GetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 751 · prototype

```
URCVirtualPropertyBase * URemoteControlPreset::GetController(const FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892221)

Комментарий исходника

```
Fetches a controller by internal property name.
```

<a id="sym-893547"></a>

## URemoteControlPreset::GetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 754 · prototype

```
URCVirtualPropertyBase * URemoteControlPreset::GetController(const FGuid & InId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892222)

Комментарий исходника

```
Fetches a controller by unique Id.
```

<a id="sym-893548"></a>

## URemoteControlPreset::GetControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 757 · prototype

```
TArray<URCVirtualPropertyBase * > URemoteControlPreset::GetControllers() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892223)

Комментарий исходника

```
Fetches all controller
```

<a id="sym-893549"></a>

## URemoteControlPreset::GetControllerByDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 760 · prototype

```
URCVirtualPropertyBase * URemoteControlPreset::GetControllerByDisplayName(const FName InDisplayName) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892224)

Комментарий исходника

```
Fetches a virtual property by specified name.
```

<a id="sym-893550"></a>

## URemoteControlPreset::GetControllerByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 763 · prototype

```
URCVirtualPropertyBase * URemoteControlPreset::GetControllerByFieldId(const FName InFieldId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892225)

Комментарий исходника

```
Fetches the first found Controller matching the specified Field Id
```

<a id="sym-893551"></a>

## URemoteControlPreset::GetControllerByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 766 · prototype

```
URCVirtualPropertyBase * URemoteControlPreset::GetControllerByFieldId(const FName InFieldId,const EPropertyBagPropertyType InType) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892226)

Комментарий исходника

```
Fetches the first Controller matching the specified Field Id and ValueType
```

<a id="sym-893552"></a>

## URemoteControlPreset::GetControllersByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 769 · prototype

```
TArray<URCVirtualPropertyBase * > URemoteControlPreset::GetControllersByFieldId(const FName InFieldId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892227)

Комментарий исходника

```
Fetches an array of all Controllers with the specified Field Id.
```

<a id="sym-893553"></a>

## URemoteControlPreset::GetControllersTypesByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 772 · prototype

```
TArray<EPropertyBagPropertyType> URemoteControlPreset::GetControllersTypesByFieldId(const FName InFieldId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892228)

Комментарий исходника

```
Fetches an array of all Controllers Types with the specified Field Id.
```

<a id="sym-893554"></a>

## URemoteControlPreset::AddController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 775 · prototype

```
URCVirtualPropertyInContainer * URemoteControlPreset::AddController(TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject=nullptr,const FName InPropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-0893.md#sym-892229)

Комментарий исходника

```
Adds a Virtual Property (Controller) to the Remote Control Preset
```

<a id="sym-893555"></a>

## URemoteControlPreset::HasController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 778 · prototype

```
bool URemoteControlPreset::HasController(const URCVirtualPropertyBase * InController) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892230)

Комментарий исходника

```
Returns true if the preset contains this controller.
```

<a id="sym-893556"></a>

## URemoteControlPreset::RemoveController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 781 · prototype

```
bool URemoteControlPreset::RemoveController(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892231)

Комментарий исходника

```
Removes a given Virtual Property (by Name) from the Remote Control preset
```

<a id="sym-893557"></a>

## URemoteControlPreset::DuplicateController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 784 · prototype

```
URCVirtualPropertyInContainer * URemoteControlPreset::DuplicateController(URCVirtualPropertyInContainer * InVirtualProperty)
```

[Разбор связанной реализации](symbols-0893.md#sym-892232)

Комментарий исходника

```
Duplicates a given Virtual Property from the Remote Control preset
```

<a id="sym-893558"></a>

## URemoteControlPreset::ResetControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 787 · prototype

```
void URemoteControlPreset::ResetControllers()
```

[Разбор связанной реализации](symbols-0893.md#sym-892233)

Комментарий исходника

```
Removes all virtual properties held by this Remote Control preset
```

<a id="sym-893559"></a>

## URemoteControlPreset::GetNumControllers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 790 · prototype

```
int32 URemoteControlPreset::GetNumControllers() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892234)

Комментарий исходника

```
Returns the number of Virtual Properties contained in this Remote Control preset
```

<a id="sym-893560"></a>

## URemoteControlPreset::GetControllerContainerStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 794 · prototype

```
TSharedPtr<FStructOnScope> URemoteControlPreset::GetControllerContainerStructOnScope()
```

[Разбор связанной реализации](symbols-0893.md#sym-892235)

Комментарий исходника

```
Returns the Struct On Scope of the Controller Container (value ptr of the virtual properties)*
Currently used by the UI class SRCControllerPanelList for user value entry via the RC Controllers panel
```

<a id="sym-893561"></a>

## URemoteControlPreset::GetControllerContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 797 · function

```
URCVirtualPropertyContainerBase * URemoteControlPreset::GetControllerContainer() const
```

AST · строки 797–800

```
799 Возвращает ControllerContainer
```

<a id="sym-893562"></a>

## URemoteControlPreset::SetControllerContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 803 · prototype

```
void URemoteControlPreset::SetControllerContainer(URCVirtualPropertyContainerBase * InControllerContainer)
```

[Разбор связанной реализации](symbols-0893.md#sym-892236)

Комментарий исходника

```
Sets the Controller Container (holds all Virtual Properties)
```

<a id="sym-893563"></a>

## URemoteControlPreset::IsControllerContainerValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 806 · function

```
bool URemoteControlPreset::IsControllerContainerValid()
```

Результат определяет оператор != для левого операнда ControllerContainer и правого операнда nullptr.

AST · строки 806–809

```
808 Возвращает ControllerContainer != nullptr
```

<a id="sym-893564"></a>

## URemoteControlPreset::OnNotifyPreChangeVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 814 · prototype

```
void URemoteControlPreset::OnNotifyPreChangeVirtualProperty(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0893.md#sym-892237)

Комментарий исходника

```
Called when a virtual property's value is being scrubbed by the user in the UI.
This call is routed to the Controller for evaluating associated Logic & Behaviours
```

<a id="sym-893565"></a>

## URemoteControlPreset::OnModifyController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 817 · prototype

```
void URemoteControlPreset::OnModifyController(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0893.md#sym-892238)

Комментарий исходника

```
Called when a virtual property is modified. This call is routed to the Controller for evaluating associated Logic & Behaviours
```

<a id="sym-893566"></a>

## URemoteControlPreset::OnVirtualPropertyContainerModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 820 · prototype

```
FOnVirtualPropertyContainerModified & URemoteControlPreset::OnVirtualPropertyContainerModified() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892239)

<a id="sym-893567"></a>

## URemoteControlPreset::OnExpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 836 · prototype

```
void URemoteControlPreset::OnExpose(const FExposeInfo & Info)
```

[Разбор связанной реализации](symbols-0893.md#sym-892300)

Комментарий исходника

```
~ Callbacks called by the object targets
```

<a id="sym-893568"></a>

## URemoteControlPreset::OnUnexpose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 837 · prototype

```
void URemoteControlPreset::OnUnexpose(FGuid UnexposedFieldId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892301)

<a id="sym-893569"></a>

## URemoteControlPreset::CacheFieldLayoutData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 840 · prototype

```
void URemoteControlPreset::CacheFieldLayoutData()
```

[Разбор связанной реализации](symbols-0893.md#sym-892302)

Комментарий исходника

```
~ Cache operations.
```

<a id="sym-893570"></a>

## URemoteControlPreset::RegisterDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 843 · prototype

```
void URemoteControlPreset::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0893.md#sym-892308)

Комментарий исходника

```
~ Register/Unregister delegates
```

<a id="sym-893571"></a>

## URemoteControlPreset::UnregisterDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 844 · prototype

```
void URemoteControlPreset::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0893.md#sym-892309)

<a id="sym-893572"></a>

## URemoteControlPreset::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 847 · prototype

```
void URemoteControlPreset::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0893.md#sym-892303)

Комментарий исходника

```
~ Keep track of any property change to notify if one of the exposed property has changed
```

<a id="sym-893573"></a>

## URemoteControlPreset::OnPreObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 848 · prototype

```
void URemoteControlPreset::OnPreObjectPropertyChanged(UObject * Object,const class FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0893.md#sym-892304)

<a id="sym-893574"></a>

## URemoteControlPreset::OnObjectTransacted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 849 · prototype

```
void URemoteControlPreset::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0893.md#sym-892306)

<a id="sym-893575"></a>

## URemoteControlPreset::FixAndCacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 852 · prototype

```
void URemoteControlPreset::FixAndCacheControllersLabels() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892307)

Комментарий исходника

```
Fix controllers labels for older presets.
```

<a id="sym-893576"></a>

## URemoteControlPreset::OnActorDeleted

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 856 · prototype

```
void URemoteControlPreset::OnActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0893.md#sym-892310)

Комментарий исходника

```
~ Handle events that can incur bindings to be modified.
```

<a id="sym-893577"></a>

## URemoteControlPreset::OnPieEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 857 · prototype

```
void URemoteControlPreset::OnPieEvent(bool)
```

[Разбор связанной реализации](symbols-0893.md#sym-892311)

<a id="sym-893578"></a>

## URemoteControlPreset::OnReplaceObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 858 · prototype

```
void URemoteControlPreset::OnReplaceObjects(const TMap<UObject *,UObject * > & ReplacementObjectMap)
```

[Разбор связанной реализации](symbols-0893.md#sym-892313)

<a id="sym-893579"></a>

## URemoteControlPreset::OnMapChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 859 · prototype

```
void URemoteControlPreset::OnMapChange(uint32)
```

[Разбор связанной реализации](symbols-0893.md#sym-892314)

<a id="sym-893580"></a>

## URemoteControlPreset::OnBlueprintRecompiled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 860 · prototype

```
void URemoteControlPreset::OnBlueprintRecompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0893.md#sym-892318)

<a id="sym-893581"></a>

## URemoteControlPreset::OnPackageReloaded

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 863 · prototype

```
void URemoteControlPreset::OnPackageReloaded(EPackageReloadPhase Phase,FPackageReloadedEvent * Event)
```

[Разбор связанной реализации](symbols-0893.md#sym-892319)

Комментарий исходника

```
Handles a package reloaded, used to detect a multi-user session being joined in order to update entities.
```

<a id="sym-893582"></a>

## URemoteControlPreset::CleanUpBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 866 · prototype

```
void URemoteControlPreset::CleanUpBindings()
```

[Разбор связанной реализации](symbols-0893.md#sym-892320)

Комментарий исходника

```
Remove deleted actors from bindings
```

<a id="sym-893583"></a>

## URemoteControlPreset::OnBeginFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 870 · prototype

```
void URemoteControlPreset::OnBeginFrame()
```

[Разбор связанной реализации](symbols-0893.md#sym-892324)

Комментарий исходника

```
~ Frame events handlers.
```

<a id="sym-893584"></a>

## URemoteControlPreset::OnEndFrame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 871 · prototype

```
void URemoteControlPreset::OnEndFrame()
```

[Разбор связанной реализации](symbols-0893.md#sym-892325)

<a id="sym-893585"></a>

## URemoteControlPreset::OnMapLoadFinished

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 874 · prototype

```
void URemoteControlPreset::OnMapLoadFinished(UWorld * LoadedWorld)
```

[Разбор связанной реализации](symbols-0893.md#sym-892321)

Комментарий исходника

```
Handles dynamic level change.
```

<a id="sym-893586"></a>

## URemoteControlPreset::GetFieldPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 877 · prototype

```
FRemoteControlField * URemoteControlPreset::GetFieldPtr(FGuid FieldId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892288)

Комментарий исходника

```
Get a field ptr using it's id.
```

<a id="sym-893587"></a>

## URemoteControlPreset::FindEntityById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 880 · prototype

```
TSharedPtr<const FRemoteControlEntity> URemoteControlPreset::FindEntityById(const FGuid & EntityId,const UScriptStruct * EntityType=FRemoteControlEntity::StaticStruct ()) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892289)

Комментарий исходника

```
~ Helper methods that interact with the expose registry.,
```

<a id="sym-893588"></a>

## URemoteControlPreset::FindEntityById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 881 · prototype

```
TSharedPtr<FRemoteControlEntity> URemoteControlPreset::FindEntityById(const FGuid & EntityId,const UScriptStruct * EntityType=FRemoteControlEntity::StaticStruct ())
```

[Разбор связанной реализации](symbols-0893.md#sym-892290)

<a id="sym-893589"></a>

## URemoteControlPreset::GetEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 882 · prototype

```
TArray<TSharedPtr<FRemoteControlEntity>> URemoteControlPreset::GetEntities(UScriptStruct * EntityType)
```

[Разбор связанной реализации](symbols-0893.md#sym-892292)

<a id="sym-893590"></a>

## URemoteControlPreset::GetEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 883 · prototype

```
TArray<TSharedPtr<const FRemoteControlEntity>> URemoteControlPreset::GetEntities(UScriptStruct * EntityType) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892293)

<a id="sym-893591"></a>

## URemoteControlPreset::Expose

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 887 · prototype

```
TSharedPtr<FRemoteControlEntity> URemoteControlPreset::Expose(FRemoteControlEntity && Entity,UScriptStruct * EntityType,const FGuid & GroupId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892244)

Комментарий исходника

```
Expose an entity in the registry.
```

<a id="sym-893592"></a>

## URemoteControlPreset::PerformChainReaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 893 · prototype

```
void URemoteControlPreset::PerformChainReaction(const FRemoteControlPropertyIdArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892245)

Комментарий исходника

```
Calls to the PropertyIdRegistry PerformChainReaction to update the value(s) of the property(ies) that are bound to a PropertyIdAction.
@param InArgs Argument used to update the property(ies) value.
```

<a id="sym-893593"></a>

## URemoteControlPreset::UpdateIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 899 · prototype

```
void URemoteControlPreset::UpdateIdentifiedField(const TSharedRef<FRemoteControlField> & InFieldToIdentify) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892246)

Комментарий исходника

```
Calls to the PropertyIdRegistry UpdateIdentifiedField to updates a field from the set of identified fields.
@param InFieldToIdentify the entity to identify.
```

<a id="sym-893594"></a>

## URemoteControlPreset::FindOrAddBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 902 · prototype

```
URemoteControlBinding * URemoteControlPreset::FindOrAddBinding(const TSoftObjectPtr<UObject> & Object)
```

[Разбор связанной реализации](symbols-0893.md#sym-892247)

Комментарий исходника

```
Try to get a binding and creates a new one if it doesn't exist.
```

<a id="sym-893595"></a>

## URemoteControlPreset::GetPropertyIdRegistry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 908 · function

```
TObjectPtr<URemoteControlPropertyIdRegistry> URemoteControlPreset::GetPropertyIdRegistry() const
```

AST · строки 908–908

```
908 Возвращает PropertyIdRegistry
```

<a id="sym-893596"></a>

## URemoteControlPreset::SetModifyOperationFlagsForProtocols

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 911 · function

```
void URemoteControlPreset::SetModifyOperationFlagsForProtocols(ERCModifyOperationFlags InOperationFlags)
```

Выполняет присваивание ModifyOperationFlagsForProtocols из InOperationFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 911–911

```
911 Записывает в ModifyOperationFlagsForProtocols значение InOperationFlags
```

<a id="sym-893597"></a>

## URemoteControlPreset::GetModifyOperationFlagsForProtocols

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 914 · function

```
ERCModifyOperationFlags URemoteControlPreset::GetModifyOperationFlagsForProtocols() const
```

AST · строки 914–914

```
914 Возвращает ModifyOperationFlagsForProtocols
```

<a id="sym-893598"></a>

## URemoteControlPreset::UpdateEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 917 · prototype

```
void URemoteControlPreset::UpdateEntityUsage()
```

[Разбор связанной реализации](symbols-0893.md#sym-892330)

Комментарий исходника

```
Updates the usage of entities by controllers. Specifically the number of controlling behaviors.
```

<a id="sym-893599"></a>

## URemoteControlPreset::GetEntityUsage

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 920 · function

```
const TMap<FGuid,int32> & URemoteControlPreset::GetEntityUsage() const
```

Границы Ctags · строки 920–923

```
922 Возвращает BoundEntityIds
```

<a id="sym-893600"></a>

## URemoteControlPreset::IsEntityBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 926 · prototype

```
bool URemoteControlPreset::IsEntityBound(const FGuid & InEntityGuid) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892331)

Комментарий исходника

```
Returns true if an entity is bound to a controller/behavior.
```

<a id="sym-893601"></a>

## URemoteControlPreset::GetEntityBoundCount

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 929 · prototype

```
int32 URemoteControlPreset::GetEntityBoundCount(const FGuid & InEntityGuid) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892332)

Комментарий исходника

```
Returns the number of behaviors an entity is bound to.
```

<a id="sym-893602"></a>

## URemoteControlPreset::GetNextControllerDisplayIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 932 · prototype

```
int32 URemoteControlPreset::GetNextControllerDisplayIndex() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892333)

Комментарий исходника

```
The display index to put it at the bottom of the list.
```

<a id="sym-893603"></a>

## URemoteControlPreset::FindMatchingBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 937 · prototype

```
URemoteControlBinding * URemoteControlPreset::FindMatchingBinding(const URemoteControlBinding * InBinding,UObject * InObject)
```

[Разбор связанной реализации](symbols-0893.md#sym-892248)

Комментарий исходника

```
Find a binding that has the same boundobjectmap but that currently points to the object passed as argument.
```

<a id="sym-893604"></a>

## URemoteControlPreset::OnEntityModified

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 940 · prototype

```
void URemoteControlPreset::OnEntityModified(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892249)

Комментарий исходника

```
Handler called upon an entity being modified.
```

<a id="sym-893605"></a>

## URemoteControlPreset::InitializeEntitiesMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 943 · prototype

```
void URemoteControlPreset::InitializeEntitiesMetadata()
```

[Разбор связанной реализации](symbols-0893.md#sym-892250)

Комментарий исходника

```
Initialize entities metadata based on the module's externally registered initializers.
```

<a id="sym-893606"></a>

## URemoteControlPreset::InitializeEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 946 · prototype

```
void URemoteControlPreset::InitializeEntityMetadata(const TSharedPtr<FRemoteControlEntity> & Entity)
```

[Разбор связанной реализации](symbols-0893.md#sym-892251)

Комментарий исходника

```
Initialize an entity's metadata based on the module's externally registered initializers.
```

<a id="sym-893607"></a>

## URemoteControlPreset::InitializeEntityMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 949 · prototype

```
void URemoteControlPreset::InitializeEntityMetadata(URCVirtualPropertyBase * Controller)
```

[Разбор связанной реализации](symbols-0893.md#sym-892252)

Комментарий исходника

```
Initialize an controllers's metadata based on the module's externally registered initializers.
```

<a id="sym-893608"></a>

## URemoteControlPreset::RegisterEntityDelegates

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 952 · prototype

```
void URemoteControlPreset::RegisterEntityDelegates()
```

[Разбор связанной реализации](symbols-0893.md#sym-892253)

Комментарий исходника

```
Register delegates for all exposed entities.
```

<a id="sym-893609"></a>

## URemoteControlPreset::RegisterOnCompileEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 955 · prototype

```
void URemoteControlPreset::RegisterOnCompileEvent(const TSharedPtr<FRemoteControlFunction> & RCFunction)
```

[Разбор связанной реализации](symbols-0893.md#sym-892254)

Комментарий исходника

```
Register an event triggered when the exposed function's owner blueprint is compiled.
```

<a id="sym-893610"></a>

## URemoteControlPreset::CreatePropertyWatcher

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 958 · prototype

```
void URemoteControlPreset::CreatePropertyWatcher(const TSharedPtr<FRemoteControlProperty> & RCProperty)
```

[Разбор связанной реализации](symbols-0893.md#sym-892255)

Комментарий исходника

```
Create a property watcher that will trigger the property change delegate upon having a different value from the last frame.
```

<a id="sym-893611"></a>

## URemoteControlPreset::PropertyShouldBeWatched

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 961 · prototype

```
bool URemoteControlPreset::PropertyShouldBeWatched(const TSharedPtr<FRemoteControlProperty> & RCProperty) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892257)

Комментарий исходника

```
Returns whether a given property should have a watcher that checks for property changes across frames.
```

<a id="sym-893612"></a>

## URemoteControlPreset::CreatePropertyWatchers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 964 · prototype

```
void URemoteControlPreset::CreatePropertyWatchers()
```

[Разбор связанной реализации](symbols-0893.md#sym-892258)

Комментарий исходника

```
Create property watchers for exposed properties that need them.
```

<a id="sym-893613"></a>

## URemoteControlPreset::RemoveUnusedBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 967 · prototype

```
void URemoteControlPreset::RemoveUnusedBindings()
```

[Разбор связанной реализации](symbols-0893.md#sym-892259)

Комментарий исходника

```
Remove bindings that do not have properties pointing to them.
```

<a id="sym-893614"></a>

## URemoteControlPreset::PostLoadProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 970 · prototype

```
void URemoteControlPreset::PostLoadProperties()
```

[Разбор связанной реализации](symbols-0893.md#sym-892260)

Комментарий исходника

```
Call post load function for exposed properties.
```

<a id="sym-893615"></a>

## URemoteControlPreset::HandleDisplayClusterConfigChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 973 · prototype

```
void URemoteControlPreset::HandleDisplayClusterConfigChange(UObject * DisplayClusterConfigData)
```

[Разбор связанной реализации](symbols-0893.md#sym-892261)

Комментарий исходника

```
Handle a change on a ndisplay config data, used to replace bindings.
```

<a id="sym-893616"></a>

## URemoteControlPreset::FRCPropertyWatcher::FRCPropertyWatcher

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1086 · prototype

```
URemoteControlPreset::FRCPropertyWatcher::FRCPropertyWatcher(const TSharedPtr<FRemoteControlProperty> & InWatchedProperty,FSimpleDelegate && InOnWatchedValueChanged)
```

[Разбор связанной реализации](symbols-0893.md#sym-892326)

<a id="sym-893617"></a>

## URemoteControlPreset::FRCPropertyWatcher::CheckForChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1089 · prototype

```
void URemoteControlPreset::FRCPropertyWatcher::CheckForChange()
```

[Разбор связанной реализации](symbols-0893.md#sym-892327)

Комментарий исходника

```
Checks if the property value has changed since the last frame and updates the last frame value.
```

<a id="sym-893618"></a>

## URemoteControlPreset::FRCPropertyWatcher::GetWatchedPropertyResolvedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1093 · prototype

```
TOptional<FRCFieldResolvedData> URemoteControlPreset::FRCPropertyWatcher::GetWatchedPropertyResolvedData() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892328)

Комментарий исходника

```
Optionally resolve the property path if possible.
```

<a id="sym-893619"></a>

## URemoteControlPreset::FRCPropertyWatcher::SetLastFrameValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1095 · prototype

```
void URemoteControlPreset::FRCPropertyWatcher::SetLastFrameValue(const FRCFieldResolvedData & ResolvedData)
```

[Разбор связанной реализации](symbols-0893.md#sym-892329)

Комментарий исходника

```
Store the latest property value in LastFrameValue.
```

<a id="sym-893620"></a>

## URemoteControlPreset::GetWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1112 · prototype

```
UWorld * URemoteControlPreset::GetWorld(const URemoteControlPreset * Preset=nullptr,bool bAllowPIE=false)
```

[Разбор связанной реализации](symbols-0893.md#sym-892263)

<a id="sym-893621"></a>

## URemoteControlPreset::GetWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1113 · prototype

```
UWorld * URemoteControlPreset::GetWorld(bool bAllowPIE=false) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892264)

<a id="sym-893622"></a>

## URemoteControlPreset::GetEmbeddedWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1114 · prototype

```
UWorld * URemoteControlPreset::GetEmbeddedWorld() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892265)

<a id="sym-893623"></a>

## URemoteControlPreset::IsEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1117 · prototype

```
bool URemoteControlPreset::IsEmbeddedPreset() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892266)

Комментарий исходника

```
Returns true if the preset is hosted within another asset.
```

<a id="sym-893624"></a>

## URemoteControlPreset::GetDetailsTabIdentifierOverrides

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1120 · function

```
const TArray<FName> & URemoteControlPreset::GetDetailsTabIdentifierOverrides() const
```

Границы Ctags · строки 1120–1120

```
1120 Возвращает DetailsTabIdentifierOverrides
```

<a id="sym-893625"></a>

## URemoteControlPreset::SetDetailsTabIdentifierOverrides

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPreset.h, строка 1121 · function

```
void URemoteControlPreset::SetDetailsTabIdentifierOverrides(const TArray<FName> & NewOverrides)
```

Выполняет присваивание DetailsTabIdentifierOverrides из NewOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1121–1121

```
1121 Записывает в DetailsTabIdentifierOverrides значение NewOverrides
```

<a id="sym-893626"></a>

## ARemoteControlPresetActor::ARemoteControlPresetActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPresetActor.h, строка 19 · prototype

```
ARemoteControlPresetActor::ARemoteControlPresetActor()
```

[Разбор связанной реализации](symbols-0893.md#sym-892334)

<a id="sym-893627"></a>

## FRCPropertyIdWrapper::FRCPropertyIdWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 30 · prototype

```
FRCPropertyIdWrapper::FRCPropertyIdWrapper()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893628"></a>

## FRCPropertyIdWrapper::FRCPropertyIdWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 32 · prototype

```
FRCPropertyIdWrapper::FRCPropertyIdWrapper(const TSharedRef<FRemoteControlProperty> & InRCProperty)
```

[Разбор связанной реализации](symbols-0893.md#sym-892644)

<a id="sym-893629"></a>

## FRCPropertyIdWrapper::GetEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 37 · prototype

```
const FGuid & FRCPropertyIdWrapper::GetEntityId() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892645)

Комментарий исходника

```
Get the type of the wrapped entity.
@return Entity Id of this PropertyIdWrapper.
```

<a id="sym-893630"></a>

## FRCPropertyIdWrapper::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 42 · prototype

```
FName FRCPropertyIdWrapper::GetPropertyId() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892646)

Комментарий исходника

```
Get the type of the wrapped entity.
@return PropertyId of this PropertyIdWrapper.
```

<a id="sym-893631"></a>

## FRCPropertyIdWrapper::SetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 47 · prototype

```
void FRCPropertyIdWrapper::SetPropertyId(FName InNewPropertyId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892647)

Комментарий исходника

```
Get the type of the wrapped entity.
@param InNewPropertyId The new PropertyId to assign to this PropertyIdWrapper.
```

<a id="sym-893632"></a>

## FRCPropertyIdWrapper::GetSuperType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 52 · prototype

```
const FName & FRCPropertyIdWrapper::GetSuperType() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892648)

Комментарий исходника

```
Get the super type of the wrapped property.
@return The super type of this PropertyIdWrapper.
```

<a id="sym-893633"></a>

## FRCPropertyIdWrapper::GetSubType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 57 · prototype

```
const FName & FRCPropertyIdWrapper::GetSubType() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892649)

Комментарий исходника

```
Get the sub type of the wrapped entity.
@return The sub type of this PropertyIdWrapper.
```

<a id="sym-893634"></a>

## FRCPropertyIdWrapper::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 62 · prototype

```
bool FRCPropertyIdWrapper::IsValid() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892650)

Комментарий исходника

```
Returns whether the type and the underlying data is valid.
@return True if EntityId and either SuperType or SubType is valid, false otherwise.
```

<a id="sym-893635"></a>

## FRCPropertyIdWrapper::IsValidPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 67 · prototype

```
bool FRCPropertyIdWrapper::IsValidPropertyId() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892651)

Комментарий исходника

```
Returns whether the type and the underlying data is valid.
@return True if the PropertyId is different from the default value.
```

<a id="sym-893636"></a>

## FRCPropertyIdWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 72 · prototype

```
bool FRCPropertyIdWrapper::operator ==(const FGuid & WrappedId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892653)

<a id="sym-893637"></a>

## FRCPropertyIdWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 74 · prototype

```
bool FRCPropertyIdWrapper::operator ==(const FRCPropertyIdWrapper & Other) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892654)

<a id="sym-893638"></a>

## FRCPropertyIdWrapper::UpdateTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 77 · prototype

```
void FRCPropertyIdWrapper::UpdateTypes(const TSharedRef<FRemoteControlProperty> & InRCProperty,UObject * InOwner,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0893.md#sym-892655)

<a id="sym-893639"></a>

## URemoteControlPropertyIdRegistry::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 120 · prototype

```
void URemoteControlPropertyIdRegistry::Initialize()
```

[Разбор связанной реализации](symbols-0893.md#sym-892656)

Комментарий исходника

```
Initialize the Registry with the given Preset.
```

<a id="sym-893640"></a>

## URemoteControlPropertyIdRegistry::GetSourcePreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 122 · prototype

```
URemoteControlPreset * URemoteControlPropertyIdRegistry::GetSourcePreset() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892657)

<a id="sym-893641"></a>

## URemoteControlPropertyIdRegistry::PostEditChangeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 125 · prototype

```
void URemoteControlPropertyIdRegistry::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0893.md#sym-892658)

<a id="sym-893642"></a>

## URemoteControlPropertyIdRegistry::PerformChainReaction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 132 · prototype

```
void URemoteControlPropertyIdRegistry::PerformChainReaction(const FRemoteControlPropertyIdArgs & InArgs)
```

[Разбор связанной реализации](symbols-0893.md#sym-892659)

Комментарий исходника

```
Update the value(s) of the property(ies) that are bound to a PropertyIdAction.
@param InArgs Argument used to update the property(ies) value.
```

<a id="sym-893643"></a>

## URemoteControlPropertyIdRegistry::AddIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 138 · prototype

```
void URemoteControlPropertyIdRegistry::AddIdentifiedField(const TSharedRef<FRemoteControlField> & InFieldToIdentify)
```

[Разбор связанной реализации](symbols-0893.md#sym-892662)

Комментарий исходника

```
Add a field to the set of identified fields.
@param InFieldToIdentify the entity to identify.
```

<a id="sym-893644"></a>

## URemoteControlPropertyIdRegistry::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 144 · prototype

```
bool URemoteControlPropertyIdRegistry::IsEmpty() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892663)

Комментарий исходника

```
Check if there is any PropertyId Field.
@return True if the Registry is Empty, false otherwise.
```

<a id="sym-893645"></a>

## URemoteControlPropertyIdRegistry::UpdateIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 150 · prototype

```
void URemoteControlPropertyIdRegistry::UpdateIdentifiedField(const TSharedRef<FRemoteControlField> & InFieldToIdentify)
```

[Разбор связанной реализации](symbols-0893.md#sym-892664)

Комментарий исходника

```
Updates a field from the set of identified fields.
@param InFieldToIdentify the entity to identify.
```

<a id="sym-893646"></a>

## URemoteControlPropertyIdRegistry::RemoveIdentifiedField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 156 · prototype

```
void URemoteControlPropertyIdRegistry::RemoveIdentifiedField(const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892665)

Комментарий исходника

```
Remove an identified field from the registry using its id.
@param InEntityId Id of the Property to remove.
```

<a id="sym-893647"></a>

## URemoteControlPropertyIdRegistry::GetFieldIdsNameList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 162 · prototype

```
TSet<FName> URemoteControlPropertyIdRegistry::GetFieldIdsNameList() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892666)

Комментарий исходника

```
Get the list of existing Property Ids.
@return The list of existing Property Ids that has a valid FieldId.
```

<a id="sym-893648"></a>

## URemoteControlPropertyIdRegistry::GetFullPropertyIdsNamePossibilitiesList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 169 · prototype

```
TSet<FName> URemoteControlPropertyIdRegistry::GetFullPropertyIdsNamePossibilitiesList() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892667)

Комментарий исходника

```
Returns all the possible Ids that can be used.

@return A Set with the possible Ids to use.
```

<a id="sym-893649"></a>

## URemoteControlPropertyIdRegistry::GetEntityIdsForPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 176 · prototype

```
TSet<FGuid> URemoteControlPropertyIdRegistry::GetEntityIdsForPropertyId(const FName & InPropertyId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892668)

Комментарий исходника

```
Return all EntityIds that has the given PropertyId.
@param InPropertyId Property Id to match.
@return The list of existing EntityIds that has the given PropertyId.
```

<a id="sym-893650"></a>

## URemoteControlPropertyIdRegistry::GetEntityIdsList

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 182 · prototype

```
TSet<FGuid> URemoteControlPropertyIdRegistry::GetEntityIdsList()
```

[Разбор связанной реализации](symbols-0893.md#sym-892669)

Комментарий исходника

```
Get the list of existing Property Ids.
@return The list of existing Property Ids that has a valid FieldId.
```

<a id="sym-893651"></a>

## URemoteControlPropertyIdRegistry::Contains

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 192 · prototype

```
bool URemoteControlPropertyIdRegistry::Contains(FName InContainerPropertyId,FName InTargetPropertyId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892670)

Комментарий исходника

```
Returns whether the 2 Ids are equal or if the Target one is contained in the Container one.\n
ex: 100.A and 100 will return true but not the other way around.

@param InContainerPropertyId Container PropertyId, will create sub-string from this to later check if the target one is equal to one of them.
@param InTargetPropertyId Target Id to check if it is part of the container one.
@return True if the PropertyIds are equal or if the Target one is contained in at least 1 sub-string of the Container one.
```

<a id="sym-893652"></a>

## URemoteControlPropertyIdRegistry::GetPossiblePropertyIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 201 · prototype

```
TSet<FName> URemoteControlPropertyIdRegistry::GetPossiblePropertyIds(FName InPropId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892671)

Комментарий исходника

```
Returns the possible Ids based on given one.\n
ex: 100.A.B will return 100 and 100.A and 100.A.B

@param InPropId Property Id used to generate all the other Ids that can be used with this one.
@return A Set with the possible Ids to use.
```

<a id="sym-893653"></a>

## URemoteControlPropertyIdRegistry::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 203 · function

```
URemoteControlPropertyIdRegistry::DECLARE_MULTICAST_DELEGATE(FOnPropertyIdUpdated)
```

Границы Ctags · строки 203–204

```
204 Возвращает OnPropertyIdUpdatedDelegate
```

<a id="sym-893654"></a>

## URemoteControlPropertyIdRegistry::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 208 · function

```
URemoteControlPropertyIdRegistry::DECLARE_MULTICAST_DELEGATE(FOnPropertyIdActionNeedsRefresh)
```

Границы Ctags · строки 208–209

```
209 Возвращает OnPropertyIdActionNeedsRefreshDelegate
```

<a id="sym-893655"></a>

## URemoteControlPropertyIdRegistry::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlPropertyIdRegistry.h, строка 216 · prototype

```
void URemoteControlPropertyIdRegistry::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

[Разбор связанной реализации](symbols-0893.md#sym-892672)

Комментарий исходника

```
@brief Called internally when entity Ids are renewed.
@param InEntityIdMap Map of old Id to new Id.
```

<a id="sym-893656"></a>

## FRemoteControlProtocolMapping::FRemoteControlProtocolMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 67 · prototype

```
FRemoteControlProtocolMapping::FRemoteControlProtocolMapping()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893657"></a>

## FRemoteControlProtocolMapping::FRemoteControlProtocolMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 68 · prototype

```
FRemoteControlProtocolMapping::FRemoteControlProtocolMapping(FProperty * InProperty,uint8 InRangeValueSize,const FGuid & InMappingId=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0893.md#sym-892679)

<a id="sym-893658"></a>

## FRemoteControlProtocolMapping::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 70 · prototype

```
bool FRemoteControlProtocolMapping::operator ==(const FRemoteControlProtocolMapping & InProtocolMapping) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892680)

<a id="sym-893659"></a>

## FRemoteControlProtocolMapping::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 71 · prototype

```
bool FRemoteControlProtocolMapping::operator ==(FGuid InProtocolMappingId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892681)

<a id="sym-893660"></a>

## FRemoteControlProtocolMapping::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 75 · function

```
const FGuid & FRemoteControlProtocolMapping::GetId() const
```

Границы Ctags · строки 75–75

```
75 Возвращает Id
```

<a id="sym-893661"></a>

## FRemoteControlProtocolMapping::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 78 · function

```
bool FRemoteControlProtocolMapping::IsValid() const
```

Возвращает результат Id.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает Id.IsValid()
```

<a id="sym-893662"></a>

## FRemoteControlProtocolMapping::GetRangeValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 82 · function

```
ValueType FRemoteControlProtocolMapping::GetRangeValue()
```

AST · строки 82–87

```
84 Вызывает check(TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType())
85 Вызывает check(InterpolationRangePropertyData.Num() && InterpolationRangePropertyData.Num() == sizeof(ValueType))
86 Возвращает *reinterpret_cast<ValueType*>(InterpolationRangePropertyData.GetData())
```

<a id="sym-893663"></a>

## FRemoteControlProtocolMapping::GetRangeValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 92 · function

```
TEnableIf<std::is_same_v<FStructProperty,PropertyType>,ValueType>::Type FRemoteControlProtocolMapping::GetRangeValue()
```

AST с фрагментами · строки 92–96

```
94 Операция — check(InterpolationRangePropertyData.Num() && InterpolationRangePropertyData.Num() == sizeof(ValueType)) return *reinterpret_cast<ValueType*>(InterpolationRangePropertyData.GetData())
```

<a id="sym-893664"></a>

## FRemoteControlProtocolMapping::SetRangeValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 100 · function

```
void FRemoteControlProtocolMapping::SetRangeValue(ValueType InRangeValue)
```

AST · строки 100–105

```
102 Вызывает check(TRemoteControlTypeTraits<ValueType>::IsSupportedRangeType())
103 Вызывает check(InterpolationRangePropertyData.Num() && InterpolationRangePropertyData.Num() == sizeof(ValueType))
104 Записывает в *reinterpret_cast<ValueType*>(InterpolationRangePropertyData.GetData()) значение InRangeValue
```

<a id="sym-893665"></a>

## FRemoteControlProtocolMapping::SetRangeValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 110 · function

```
TEnableIf<std::is_same_v<FStructProperty,PropertyType>,void>::Type FRemoteControlProtocolMapping::SetRangeValue(ValueType InRangeValue)
```

AST · строки 110–116

```
112 Вызывает check(InterpolationRangePropertyData.Num() && InterpolationRangePropertyData.Num() == sizeof(ValueType))
113 Записывает в *reinterpret_cast<ValueType*>(InterpolationRangePropertyData.GetData()) значение InRangeValue
115 Вызывает RefreshCachedData(PropertyType::StaticClass()->GetFName())
```

<a id="sym-893666"></a>

## FRemoteControlProtocolMapping::CanGetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 120 · function

```
bool FRemoteControlProtocolMapping::CanGetMappingValueAsPrimitive() const
```

AST · строки 120–133

```
122 Если (RemoteControlTypeTraits::TIsStringLikeValue<ValueType>::Value)
124   Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType()
126 Иначе
128   Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType() && !InterpolationMappingPropertyData.IsEmpty() && InterpolationMappingPropertyData.Num() == sizeof(ValueType)
```

<a id="sym-893667"></a>

## FRemoteControlProtocolMapping::GetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 138 · function

```
TEnableIf<!RemoteControlTypeTraits::TIsStringLikeValue<ValueType>::Value,ValueType>::Type FRemoteControlProtocolMapping::GetMappingValueAsPrimitive()
```

AST · строки 138–143

```
140 Вызывает check(TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType())
141 Вызывает check(InterpolationMappingPropertyData.Num() && InterpolationMappingPropertyData.Num() == sizeof(ValueType))
142 Возвращает *reinterpret_cast<ValueType*>(InterpolationMappingPropertyData.GetData())
```

<a id="sym-893668"></a>

## FRemoteControlProtocolMapping::GetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 148 · function

```
TEnableIf<RemoteControlTypeTraits::TIsStringLikeValue<ValueType>::Value,ValueType>::Type FRemoteControlProtocolMapping::GetMappingValueAsPrimitive()
```

AST · строки 148–152

```
150 Вызывает check(TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType())
151 Возвращает *reinterpret_cast<ValueType*>(InterpolationMappingPropertyData.GetData())
```

<a id="sym-893669"></a>

## FRemoteControlProtocolMapping::GetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 157 · function

```
TEnableIf<std::is_same_v<FStructProperty,PropertyType>,ValueType>::Type FRemoteControlProtocolMapping::GetMappingValueAsPrimitive()
```

AST · строки 157–161

```
159 Вызывает check(InterpolationMappingPropertyData.Num() && InterpolationMappingPropertyData.Num() == sizeof(ValueType))
160 Возвращает *reinterpret_cast<ValueType*>(InterpolationMappingPropertyData.GetData())
```

<a id="sym-893670"></a>

## FRemoteControlProtocolMapping::SetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 165 · function

```
void FRemoteControlProtocolMapping::SetMappingValueAsPrimitive(ValueType InMappingPropertyValue)
```

AST · строки 165–172

```
167 Вызывает check(TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType())
168 Вызывает check(InterpolationMappingPropertyData.Num() && InterpolationMappingPropertyData.Num() == sizeof(ValueType))
169 Записывает в *reinterpret_cast<ValueType*>(InterpolationMappingPropertyData.GetData()) значение InMappingPropertyValue
171 Вызывает RefreshCachedData(NAME_None)
```

<a id="sym-893671"></a>

## FRemoteControlProtocolMapping::SetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 177 · function

```
TEnableIf<std::is_same_v<FStructProperty,PropertyType>,void>::Type FRemoteControlProtocolMapping::SetMappingValueAsPrimitive(ValueType InMappingPropertyValue)
```

AST · строки 177–183

```
179 Вызывает check(InterpolationMappingPropertyData.Num() && InterpolationMappingPropertyData.Num() == sizeof(ValueType))
180 Записывает в *reinterpret_cast<ValueType*>(InterpolationMappingPropertyData.GetData()) значение InMappingPropertyValue
182 Вызывает RefreshCachedData(NAME_None)
```

<a id="sym-893672"></a>

## FRemoteControlProtocolMapping::CopyRawRangeData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 188 · function

```
bool FRemoteControlProtocolMapping::CopyRawRangeData(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 188–198

```
190 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Src{InPropertyHandle->GetProperty(), InterpolationRangePropertyData};
191 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{InPropertyHandle};
192 Если (RemoteControlPropertyUtilities::Deserialize<PropertyType>(Src, Dst))
194   Вызывает RefreshCachedData(InPropertyHandle->GetPropertyClass()->GetFName())
195   Возвращает true
197 Возвращает false
```

<a id="sym-893673"></a>

## FRemoteControlProtocolMapping::SetRawRangeData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 202 · function

```
bool FRemoteControlProtocolMapping::SetRawRangeData(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 202–211

```
204 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{InPropertyHandle->GetProperty(), InterpolationRangePropertyData};
205 Если (RemoteControlPropertyUtilities::Serialize<PropertyType>(InPropertyHandle, Dst))
207   Вызывает RefreshCachedData(InPropertyHandle->GetPropertyClass()->GetFName())
208   Возвращает true
210 Возвращает false
```

<a id="sym-893674"></a>

## FRemoteControlProtocolMapping::SetRawRangeData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 214 · function

```
bool FRemoteControlProtocolMapping::SetRawRangeData(URemoteControlPreset * InOwningPreset,const FProperty * InProperty,const void * InSource)
```

AST · строки 214–223

```
216 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{InProperty, InterpolationRangePropertyData};
217 Если (RemoteControlPropertyUtilities::Serialize<FProperty>({InProperty, InSource}, Dst))
219   Вызывает RefreshCachedData(InProperty-> GetFName())
220   Возвращает true
222 Возвращает false
```

<a id="sym-893675"></a>

## FRemoteControlProtocolMapping::CopyRawMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 227 · function

```
bool FRemoteControlProtocolMapping::CopyRawMappingData(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 227–238

```
229 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Src{InPropertyHandle->GetProperty(), InterpolationMappingPropertyData, InterpolationMappingPropertyElementNum};
230 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{InPropertyHandle};
231 Если (RemoteControlPropertyUtilities::Deserialize<PropertyType>(Src, Dst))
233   Записывает в InterpolationMappingPropertyElementNum значение Dst.Num()
234   Вызывает RefreshCachedData(NAME_None)
235   Возвращает true
237 Возвращает false
```

<a id="sym-893676"></a>

## FRemoteControlProtocolMapping::SetRawMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 242 · function

```
bool FRemoteControlProtocolMapping::SetRawMappingData(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 242–252

```
244 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{InPropertyHandle->GetProperty(), InterpolationMappingPropertyData};
245 Если (RemoteControlPropertyUtilities::Serialize<PropertyType>(InPropertyHandle, Dst))
247   Записывает в InterpolationMappingPropertyElementNum значение Dst.Num()
248   Вызывает RefreshCachedData(NAME_None)
249   Возвращает true
251 Возвращает false
```

<a id="sym-893677"></a>

## FRemoteControlProtocolMapping::SetRawMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 256 · function

```
bool FRemoteControlProtocolMapping::SetRawMappingData(URemoteControlPreset * InOwningPreset,const FProperty * InProperty,const void * InSource)
```

AST · строки 256–266

```
258 Объявляет — RemoteControlPropertyUtilities::FRCPropertyVariant Dst{InProperty, InterpolationMappingPropertyData};
259 Если (RemoteControlPropertyUtilities::Serialize<FProperty>({InProperty, InSource}, Dst))
261   Записывает в InterpolationMappingPropertyElementNum значение Dst.Num()
262   Вызывает RefreshCachedData(NAME_None)
263   Возвращает true
265 Возвращает false
```

<a id="sym-893678"></a>

## FRemoteControlProtocolMapping::GetMappingPropertyAsStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 269 · prototype

```
TSharedPtr<FStructOnScope> FRemoteControlProtocolMapping::GetMappingPropertyAsStructOnScope()
```

[Разбор связанной реализации](symbols-0893.md#sym-892682)

Комментарий исходника

```
Get Mapping value as a Struct on Scope, only in case BoundProperty is FStructProperty
```

<a id="sym-893679"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 274 · prototype

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const PropertyType * InProperty)
```

[Разбор связанной реализации](symbols-0894.md#sym-893688)

Комментарий исходника

```
Checks that the source data matches the expected size of the property
```

<a id="sym-893680"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 277 · prototype

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const FName & InPropertyTypeName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892683)

Комментарий исходника

```
Checks that the source data matches the expected size of the property
```

<a id="sym-893681"></a>

## FRemoteControlProtocolMapping::RefreshCachedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 280 · prototype

```
void FRemoteControlProtocolMapping::RefreshCachedData(const FName & InRangePropertyTypeName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892684)

Комментарий исходника

```
Refreshes (deserializes) mapping data to cache. If the RangePropertyTypeName is NAME_None, it is not set.
```

<a id="sym-893682"></a>

## FRemoteControlProtocolMapping::SetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 328 · function

```
void FRemoteControlProtocolMapping::SetMappingValueAsPrimitive(FString InMappingPropertyValue)
```

Границы Ctags · строки 328–336

```
330 Вызывает check(TRemoteControlTypeTraits<FString>::IsSupportedMappingType())
332 Объявляет — const FString Value = InMappingPropertyValue;
333 Объявляет — TArray<uint8> Buffer;
334 Вызывает StringToBytes(Value, Buffer.GetData(), TNumericLimits<int16>::Max())
335 Записывает в InterpolationMappingPropertyData значение Buffer
```

<a id="sym-893683"></a>

## FRemoteControlProtocolMapping::SetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 340 · function

```
void FRemoteControlProtocolMapping::SetMappingValueAsPrimitive(FName InMappingPropertyValue)
```

Границы Ctags · строки 340–345

```
342 Вызывает check(TRemoteControlTypeTraits<FName>::IsSupportedMappingType())
344 Вызывает SetMappingValueAsPrimitive(InMappingPropertyValue.ToString())
```

<a id="sym-893684"></a>

## FRemoteControlProtocolMapping::SetMappingValueAsPrimitive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 349 · function

```
void FRemoteControlProtocolMapping::SetMappingValueAsPrimitive(FText InMappingPropertyValue)
```

Границы Ctags · строки 349–354

```
351 Вызывает check(TRemoteControlTypeTraits<FText>::IsSupportedMappingType())
353 Вызывает SetMappingValueAsPrimitive(InMappingPropertyValue.ToString())
```

<a id="sym-893685"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 358 · function

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const FBoolProperty * InProperty)
```

Границы Ctags · строки 358–361

```
360 Возвращает ensure(InProperty->GetElementSize() == InSource.Num())
```

<a id="sym-893686"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 364 · function

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const FNumericProperty * InProperty)
```

Границы Ctags · строки 364–367

```
366 Возвращает ensure(InProperty->GetElementSize() >= InSource.Num())
```

<a id="sym-893687"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 370 · function

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const FStructProperty * InProperty)
```

Границы Ctags · строки 370–374

```
372 Объявляет — UScriptStruct* ScriptStruct = InProperty->Struct;
373 Возвращает ensure(ScriptStruct->GetStructureSize() == InSource.Num())
```

<a id="sym-893688"></a>

## FRemoteControlProtocolMapping::PropertySizeMatchesData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 377 · function

```
bool FRemoteControlProtocolMapping::PropertySizeMatchesData(const TArray<uint8> & InSource,const PropertyType * InProperty)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 377–380

```
379 Возвращает true
```

<a id="sym-893689"></a>

## FRemoteControlProtocolEntity::~FRemoteControlProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 392 · function

```
FRemoteControlProtocolEntity::~FRemoteControlProtocolEntity()
```

AST · строки 392–392

```
392 Пустое тело функции.
```

<a id="sym-893690"></a>

## FRemoteControlProtocolEntity::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 399 · prototype

```
void FRemoteControlProtocolEntity::Init(URemoteControlPreset * InOwner,FGuid InPropertyId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892685)

Комментарий исходника

```
Initialize after allocation
@param InOwner The preset that owns this entity.
@param InPropertyId exposed property id.
```

<a id="sym-893691"></a>

## FRemoteControlProtocolEntity::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 402 · function

```
const FGuid & FRemoteControlProtocolEntity::GetPropertyId() const
```

Границы Ctags · строки 402–402

```
402 Возвращает PropertyId
```

<a id="sym-893692"></a>

## FRemoteControlProtocolEntity::ApplyProtocolValueToProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 412 · prototype

```
bool FRemoteControlProtocolEntity::ApplyProtocolValueToProperty(const double InProtocolValue)
```

[Разбор связанной реализации](symbols-0893.md#sym-892688)

Комментарий исходника

```
Interpolate and apply protocol value to the property

@param InProtocolValue				Double value from the protocol
@param ModifyOperationFlags			(optional) Flags that specify how the property is modified when the value is applied.
@return								True if the value was applied successfully
```

<a id="sym-893693"></a>

## FRemoteControlProtocolEntity::GetRangePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 419 · function

```
FName FRemoteControlProtocolEntity::GetRangePropertyName() const
```

AST · строки 419–419

```
419 Возвращает NAME_None
```

<a id="sym-893694"></a>

## FRemoteControlProtocolEntity::GetRangePropertySize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 422 · prototype

```
uint8 FRemoteControlProtocolEntity::GetRangePropertySize() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892686)

Комментарий исходника

```
Get Size of the range property value
```

<a id="sym-893695"></a>

## FRemoteControlProtocolEntity::GetRangePropertyMaxValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 425 · prototype

```
const FString & FRemoteControlProtocolEntity::GetRangePropertyMaxValue() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892687)

Комментарий исходника

```
Get the upper most value for the range property type, used for normalization
```

<a id="sym-893696"></a>

## FRemoteControlProtocolEntity::IsEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 428 · function

```
bool FRemoteControlProtocolEntity::IsEnabled() const
```

AST · строки 428–428

```
428 Возвращает bIsEnabled
```

<a id="sym-893697"></a>

## FRemoteControlProtocolEntity::GetBindingStatus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 431 · function

```
ERCBindingStatus FRemoteControlProtocolEntity::GetBindingStatus() const
```

AST · строки 431–431

```
431 Возвращает BindingStatus
```

<a id="sym-893698"></a>

## FRemoteControlProtocolEntity::ToggleBindingStatus

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 437 · prototype

```
ERCBindingStatus FRemoteControlProtocolEntity::ToggleBindingStatus()
```

[Разбор связанной реализации](symbols-0893.md#sym-892689)

Комментарий исходника

```
Toggle the binding
@return Current binding state
```

<a id="sym-893699"></a>

## FRemoteControlProtocolEntity::ResetDefaultBindingState

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 440 · prototype

```
void FRemoteControlProtocolEntity::ResetDefaultBindingState()
```

[Разбор связанной реализации](symbols-0893.md#sym-892690)

Комментарий исходника

```
Reset the binding set to default
```

<a id="sym-893700"></a>

## FRemoteControlProtocolEntity::SetEnabled

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 443 · function

```
void FRemoteControlProtocolEntity::SetEnabled(bool bInEnable)
```

Выполняет присваивание bIsEnabled из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–443

```
443 Записывает в bIsEnabled значение bInEnable
```

<a id="sym-893701"></a>

## FRemoteControlProtocolEntity::IsSame

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 449 · function

```
bool FRemoteControlProtocolEntity::IsSame(const FRemoteControlProtocolEntity * InOther)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 449–449

```
449 Возвращает false
```

<a id="sym-893702"></a>

## FRemoteControlProtocolEntity::ClearMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 454 · prototype

```
void FRemoteControlProtocolEntity::ClearMask(ERCMask InMaskBit)
```

[Разбор связанной реализации](symbols-0893.md#sym-892691)

Комментарий исходника

```
Disables the given mask.
```

<a id="sym-893703"></a>

## FRemoteControlProtocolEntity::EnableMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 456 · prototype

```
void FRemoteControlProtocolEntity::EnableMask(ERCMask InMaskBit)
```

[Разбор связанной реализации](symbols-0893.md#sym-892692)

Комментарий исходника

```
Enables the given mask.
```

<a id="sym-893704"></a>

## FRemoteControlProtocolEntity::HasMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 458 · prototype

```
bool FRemoteControlProtocolEntity::HasMask(ERCMask InMaskBit) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892693)

Комментарий исходника

```
Returns true if the given mask is enabled, false otherwise.
```

<a id="sym-893705"></a>

## FRemoteControlProtocolEntity::GetOverridenMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 461 · function

```
ERCMask FRemoteControlProtocolEntity::GetOverridenMask() const
```

AST · строки 461–461

```
461 Возвращает static_cast<ERCMask>(OverridenMasks)
```

<a id="sym-893706"></a>

## FRemoteControlProtocolEntity::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 465 · prototype

```
const FName FRemoteControlProtocolEntity::GetPropertyName(const FName & ForColumnName)
```

[Разбор связанной реализации](symbols-0893.md#sym-892694)

Комментарий исходника

```
Retrieves the name of property corresponding to the given column name.
```

<a id="sym-893707"></a>

## FRemoteControlProtocolEntity::RegisterProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 468 · function

```
void FRemoteControlProtocolEntity::RegisterProperties()
```

Границы Ctags · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-893708"></a>

## FRemoteControlProtocolEntity::GetOwner

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 472 · function

```
const TWeakObjectPtr<URemoteControlPreset> & FRemoteControlProtocolEntity::GetOwner() const
```

Границы Ctags · строки 472–472

```
472 Возвращает Owner
```

<a id="sym-893709"></a>

## FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 483 · prototype

```
FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData()
```

Явное объявление · строки 483–483

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893710"></a>

## FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 485 · function

```
FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData(const uint8 * InRange,const uint8 * InMapping,int32 InRangeSize=sizeof (uint8),int32 InMappingSize=sizeof (uint8),int32 InNumMappingElements=1)
```

AST · строки 485–495

```
490 Инициализирует — : NumElements(InNumMappingElements)
493 Записывает в Range значение TArray<uint8>(InRange, InRangeSize)
494 Записывает в Mapping значение TArray<uint8>(InMapping, InMappingSize)
```

<a id="sym-893711"></a>

## FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 497 · function

```
FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData(const TArray<uint8> & InRange,const uint8 * InMapping,int32 InMappingSize=sizeof (uint8),const int32 InNumMappingElements=1)
```

AST · строки 497–505

```
501 Инициализирует — : Range(TArray<uint8>(InRange)) , NumElements(InNumMappingElements)
504 Записывает в Mapping значение TArray<uint8>(InMapping, InMappingSize)
```

<a id="sym-893712"></a>

## FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 507 · function

```
FRemoteControlProtocolEntity::FRangeMappingData::FRangeMappingData(const TArray<uint8> & InRange,const TArray<uint8> & InMapping,const int32 InNumMappingElements=1)
```

AST · строки 507–513

```
510 Инициализирует — : Range(TArray<uint8>(InRange)) , Mapping(TArray<uint8>(InMapping)) , NumElements(InNumMappingElements)
513 Пустое тело функции.
```

<a id="sym-893713"></a>

## FRemoteControlProtocolEntity::TRangeMappingData::TRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 523 · prototype

```
FRemoteControlProtocolEntity::TRangeMappingData::TRangeMappingData()
```

Явное объявление · строки 523–523

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893714"></a>

## FRemoteControlProtocolEntity::TRangeMappingData::TRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 525 · function

```
FRemoteControlProtocolEntity::TRangeMappingData::TRangeMappingData(const RangeType & InRange,const MappingType & InMapping)
```

AST · строки 525–528

```
526 Инициализирует — : Range(InRange) , Mapping(InMapping)
528 Пустое тело функции.
```

<a id="sym-893715"></a>

## FRemoteControlProtocolEntity::TRangeMappingData::TRangeMappingData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 530 · function

```
FRemoteControlProtocolEntity::TRangeMappingData::TRangeMappingData(const FRangeMappingData & InRangeMappingData)
```

AST · строки 530–534

```
532 Записывает в Range значение reinterpret_cast<RangeType>(InRangeMappingData.Range.GetData())
533 Записывает в Mapping значение reinterpret_cast<MappingType>(InRangeMappingData.Mapping.GetData())
```

<a id="sym-893716"></a>

## FRemoteControlProtocolEntity::GetRangeMappingBuffers

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 538 · prototype

```
TArray<FRangeMappingData> FRemoteControlProtocolEntity::GetRangeMappingBuffers()
```

Комментарий исходника

```
Get Ranges and Mapping Value pointers
```

<a id="sym-893717"></a>

## FRemoteControlProtocolEntity::GetInterpolatedPropertyBuffer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 554 · prototype

```
bool FRemoteControlProtocolEntity::GetInterpolatedPropertyBuffer(FProperty * InProperty,double InProtocolValue,TArray<uint8> & OutBuffer)
```

[Разбор связанной реализации](symbols-0893.md#sym-892695)

Комментарий исходника

```
Serialize interpolated property value to Cbor buffer
@param InProperty Property to apply serialization
@param InProtocolValue double value from the protocol
@param OutBuffer serialized buffer
@return true if serialized correctly
```

<a id="sym-893718"></a>

## FRemoteControlProtocolBinding::FRemoteControlProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 607 · prototype

```
FRemoteControlProtocolBinding::FRemoteControlProtocolBinding()
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893719"></a>

## FRemoteControlProtocolBinding::FRemoteControlProtocolBinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 608 · prototype

```
FRemoteControlProtocolBinding::FRemoteControlProtocolBinding(const FName InProtocolName,const FGuid & InPropertyId,TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> InRemoteControlProtocolEntityPtr,const FGuid & InBindingId=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0893.md#sym-892697)

<a id="sym-893720"></a>

## FRemoteControlProtocolBinding::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 610 · prototype

```
bool FRemoteControlProtocolBinding::operator ==(const FRemoteControlProtocolBinding & InProtocolBinding) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892698)

<a id="sym-893721"></a>

## FRemoteControlProtocolBinding::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 611 · prototype

```
bool FRemoteControlProtocolBinding::operator ==(FGuid InProtocolBindingId) const
```

[Разбор связанной реализации](symbols-0893.md#sym-892699)

<a id="sym-893722"></a>

## FRemoteControlProtocolBinding::GetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 615 · function

```
const FGuid & FRemoteControlProtocolBinding::GetId() const
```

Границы Ctags · строки 615–615

```
615 Возвращает Id
```

<a id="sym-893723"></a>

## FRemoteControlProtocolBinding::GetProtocolName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 618 · function

```
FName FRemoteControlProtocolBinding::GetProtocolName() const
```

AST · строки 618–618

```
618 Возвращает ProtocolName
```

<a id="sym-893724"></a>

## FRemoteControlProtocolBinding::GetPropertyId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 621 · function

```
const FGuid & FRemoteControlProtocolBinding::GetPropertyId() const
```

Границы Ctags · строки 621–621

```
621 Возвращает PropertyId
```

<a id="sym-893725"></a>

## FRemoteControlProtocolBinding::GetStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 624 · prototype

```
TSharedPtr<FStructOnScope> FRemoteControlProtocolBinding::GetStructOnScope() const
```

[Разбор связанной реализации](symbols-0893.md#sym-892706)

Комментарий исходника

```
Get bound struct scope wrapper
```

<a id="sym-893726"></a>

## FRemoteControlProtocolBinding::GetRemoteControlProtocolEntityPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 627 · function

```
TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>> FRemoteControlProtocolBinding::GetRemoteControlProtocolEntityPtr() const
```

AST · строки 627–627

```
627 Возвращает RemoteControlProtocolEntityPtr
```

<a id="sym-893727"></a>

## FRemoteControlProtocolBinding::AddMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 633 · prototype

```
void FRemoteControlProtocolBinding::AddMapping(const FRemoteControlProtocolMapping & InProtocolMapping)
```

[Разбор связанной реализации](symbols-0893.md#sym-892702)

Комментарий исходника

```
Add binding mapping to the protocol bound struct
@param InProtocolMapping input mapping with value range and value data
```

<a id="sym-893728"></a>

## FRemoteControlProtocolBinding::RemoveMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 640 · prototype

```
int32 FRemoteControlProtocolBinding::RemoveMapping(const FGuid & InMappingId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892700)

Комментарий исходника

```
Remove the bound struct mapping based on given mapping id
@param InMappingId mapping unique id
@return The number of elements removed.
```

<a id="sym-893729"></a>

## FRemoteControlProtocolBinding::ClearMappings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 645 · prototype

```
void FRemoteControlProtocolBinding::ClearMappings()
```

[Разбор связанной реализации](symbols-0893.md#sym-892701)

Комментарий исходника

```
Empty all mapping for the bound struct
```

<a id="sym-893730"></a>

## FRemoteControlProtocolBinding::FindMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 652 · prototype

```
FRemoteControlProtocolMapping * FRemoteControlProtocolBinding::FindMapping(const FGuid & InMappingId)
```

[Разбор связанной реализации](symbols-0893.md#sym-892705)

Комментарий исходника

```
Remove the bound struct mapping based on given mapping id
@param InMappingId mapping unique id
@return FRemoteControlProtocolMapping struct pointer
```

<a id="sym-893731"></a>

## FRemoteControlProtocolBinding::ForEachMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 659 · prototype

```
void FRemoteControlProtocolBinding::ForEachMapping(FGetProtocolMappingCallback InCallback)
```

[Разбор связанной реализации](symbols-0893.md#sym-892703)

Комментарий исходника

```
Loop through all mappings
@param InCallback mapping reference callback with mapping struct reference as an argument
@return FRemoteControlProtocolMapping struct pointer
```

<a id="sym-893732"></a>

## FRemoteControlProtocolBinding::SetRangeToMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 668 · function

```
bool FRemoteControlProtocolBinding::SetRangeToMapping(const FGuid & InMappingId,T InRangeValue)
```

AST · строки 668–678

```
670 Если (FRemoteControlProtocolMapping* Mapping = FindMapping(InMappingId))
672   Вызывает Mapping->SetRangeValue(InRangeValue)
674   Возвращает true
677 Возвращает false
```

<a id="sym-893733"></a>

## FRemoteControlProtocolBinding::SetPropertyDataToMapping

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 689 · prototype

```
bool FRemoteControlProtocolBinding::SetPropertyDataToMapping(const FGuid & InMappingId,const void * InPropertyValuePtr)
```

[Разбор связанной реализации](symbols-0893.md#sym-892704)

Комментарий исходника

```
Set mapping property data to bound mapping struct.
Range data could be a value container of the primitive value like FFloatProperty.
And it could be more complex Properties such as FStructProperty data pointer.

@param InMappingId mapping unique id
@param InPropertyValuePtr property value pointer
@return true if it was set successfully
```

<a id="sym-893734"></a>

## FRemoteControlProtocolBinding::IsRangeTypeSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 693 · function

```
bool FRemoteControlProtocolBinding::IsRangeTypeSupported()
```

AST · строки 693–693

```
693 Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType()
```

<a id="sym-893735"></a>

## FRemoteControlProtocolBinding::IsRangePropertyTypeSupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 697 · function

```
bool FRemoteControlProtocolBinding::IsRangePropertyTypeSupported()
```

AST · строки 697–697

```
697 Возвращает TRemoteControlPropertyTypeTraits<PropertyType>::IsSupportedMappingType()
```

<a id="sym-893736"></a>

## FRemoteControlProtocolBinding::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 700 · prototype

```
bool FRemoteControlProtocolBinding::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0893.md#sym-892709)

Комментарий исходника

```
Custom struct serialize
```

<a id="sym-893737"></a>

## FRemoteControlProtocolBinding::AddStructReferencedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 703 · prototype

```
void FRemoteControlProtocolBinding::AddStructReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0893.md#sym-892707)

<a id="sym-893738"></a>

## FRemoteControlProtocolBinding::GetRemoteControlProtocolEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolBinding.h, строка 707 · prototype

```
FRemoteControlProtocolEntity * FRemoteControlProtocolBinding::GetRemoteControlProtocolEntity()
```

[Разбор связанной реализации](symbols-0893.md#sym-892708)

Комментарий исходника

```
Return FRemoteControlProtocolEntity pointer from RemoteControlProtocolEntityPtr
```

<a id="sym-893739"></a>

## UE::RemoteControl::ProtocolEntityProcessor::DoesScriptStructSupportMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolEntityProcessor.h, строка 15 · prototype

```
bool UE::RemoteControl::ProtocolEntityProcessor::DoesScriptStructSupportMasking(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0893.md#sym-892736)

Комментарий исходника

```
Returns true if the script struct supports masking
```

<a id="sym-893740"></a>

## UE::RemoteControl::ProtocolEntityProcessor::DoesPropertySupportMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolEntityProcessor.h, строка 18 · prototype

```
bool UE::RemoteControl::ProtocolEntityProcessor::DoesPropertySupportMasking(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0893.md#sym-892737)

Комментарий исходника

```
Returns true if the property supports masking.
```

<a id="sym-893741"></a>

## UE::RemoteControl::ProtocolEntityProcessor::ProcessEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Public/RemoteControlProtocolEntityProcessor.h, строка 21 · prototype

```
void UE::RemoteControl::ProtocolEntityProcessor::ProcessEntities(const TMap<TSharedPtr<TStructOnScope<FRemoteControlProtocolEntity>>,double> & EntityToValueMap)
```

[Разбор связанной реализации](symbols-0893.md#sym-892738)

Комментарий исходника

```
Processes provided entities and their respective protocol values
```

<a id="sym-893742"></a>

## UE::RemoteControl::MakeRemoteFunctionCallParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCAllowedRemoteFunctionCallUtilities.cpp, строка 12 · function

```
FRCRemoteFunctionCallParams UE::RemoteControl::MakeRemoteFunctionCallParams(const UObject * InObject,const UFunction * InFunction)
```

AST · строки 12–18

```
14 Объявляет — FRCRemoteFunctionCallParams CallParameters;
15 Записывает в CallParameters.ObjectClass значение InObject ? InObject->GetClass() : nullptr
16 Записывает в CallParameters.FunctionName значение InFunction ? InFunction->GetName() : FString()
17 Возвращает CallParameters
```

<a id="sym-893743"></a>

## UE::RemoteControl::IsRemoteFunctionCallAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCAllowedRemoteFunctionCallUtilities.cpp, строка 20 · function

```
bool UE::RemoteControl::IsRemoteFunctionCallAllowed(const FRCRemoteFunctionCallParams & InParams,const FRCAllowedRemoteFunctionCall & InAllowedCall)
```

AST · строки 20–41

```
22 Если (!InParams.ObjectClass || InParams.FunctionName.IsEmpty())
24   Возвращает false
29 Объявляет — const UClass* const AllowedClass = InAllowedCall.ClassPath.ResolveClass();
30 Если (!AllowedClass)
32   Возвращает false
35 Объявляет — const bool bClassRuleSatisfied = InParams.ObjectClass == AllowedClass || (InAllowedCall.bAllowChildClasses && InParams.ObjectClass->IsChildOf(AllowedClass));
38 Объявляет — const bool bFunctionRuleSatisfied = !InAllowedCall.FunctionName.IsSet() || InParams.FunctionName.Equals(*InAllowedCall.FunctionName, ESearchCase::IgnoreCase);
40 Возвращает bClassRuleSatisfied && bFunctionRuleSatisfied
```

<a id="sym-893744"></a>

## UE::RemoteControl::IsRemoteFunctionCallAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCAllowedRemoteFunctionCallUtilities.cpp, строка 43 · function

```
bool UE::RemoteControl::IsRemoteFunctionCallAllowed(const FRCRemoteFunctionCallParams & InParams,TConstArrayView<FRCAllowedRemoteFunctionCall> InAllowedCalls)
```

AST · строки 43–58

```
45 Если (!InParams.ObjectClass || InParams.FunctionName.IsEmpty())
47   Возвращает false
50 Перебор — for (const FRCAllowedRemoteFunctionCall& AllowedCall : InAllowedCalls)
52   Если (IsRemoteFunctionCallAllowed(InParams, AllowedCall))
54     Возвращает true
57 Возвращает false
```

<a id="sym-893745"></a>

## PropertyContainers::CreateContainerForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 22 · function

```
URCPropertyContainerBase * PropertyContainers::CreateContainerForProperty(UObject * InOwner,const FProperty * InSrcProperty)
```

AST · строки 22–37

```
24 Вызывает ensure(IsInGameThread())
26 Вызывает check(InOwner)
27 Вызывает check(InSrcProperty)
28 Вызывает check(InSrcProperty->IsValidLowLevel())
30 Объявляет — URCPropertyContainerRegistry* ContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
31 Объявляет — FName PropertyTypeName = InSrcProperty->GetClass()->GetFName();
32 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InSrcProperty))
34   Записывает в PropertyTypeName значение StructProperty->Struct->GetFName()
36 Возвращает ContainerRegistry->CreateContainer(InOwner, PropertyTypeName, InSrcProperty)
```

<a id="sym-893746"></a>

## PropertyContainers::CreatePropertyInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 41 · function

```
FProperty * PropertyContainers::CreatePropertyInternal(const FFieldVariant & InParent,const FFieldVariant & InChild,const FName & InPropertyName)
```

AST · строки 41–293

```
43 Объявляет — const FFieldVariant PropertyScope = InParent;
45 Объявляет — FProperty* NewProperty = nullptr;
46 Объявляет — const FName FieldClassTypeName = !InParent.IsUObject() ? InParent.ToField()->GetClass()->GetFName() : NAME_None;
47 Если (FieldClassTypeName == NAME_Object || FieldClassTypeName == NAME_Interface || FieldClassTypeName == NAME_SoftObjectProperty)
49   Объявляет — UClass* SubType = InChild.Get<UClass>();
50   Если (SubType == nullptr)
53     Записывает в SubType значение UObject::StaticClass()
56   Если (SubType)
58     Объявляет — const bool bIsInterface = SubType->HasAnyClassFlags(CLASS_Interface);
59     Если (bIsInterface)
61       Объявляет — FInterfaceProperty* NewPropertyObj = new FInterfaceProperty(PropertyScope, InPropertyName);
65       Вызывает NewPropertyObj->SetInterfaceClass(SubType)
66       Записывает в NewProperty значение NewPropertyObj
68     Иначе
70       Объявляет — FObjectPropertyBase* NewPropertyObj = nullptr;
71       Если (FieldClassTypeName == NAME_SoftObjectProperty)
73         Записывает в NewPropertyObj значение new FSoftObjectProperty(PropertyScope, InPropertyName)
75       Иначе
77         Записывает в NewPropertyObj значение new FObjectProperty(PropertyScope, InPropertyName)
81       Если (SubType->HasAnyClassFlags(CLASS_DefaultToInstanced))
83         Вызывает NewPropertyObj->SetPropertyFlags(CPF_InstancedReference)
89       Вызывает NewPropertyObj->SetPropertyClass(SubType)
90       Вызывает NewPropertyObj->SetPropertyFlags(CPF_HasGetValueTypeHash)
91       Записывает в NewProperty значение NewPropertyObj
95 Иначе
95   Если (FieldClassTypeName == NAME_StructProperty)
97     Если (UScriptStruct* SubType = InChild.Get<UScriptStruct>())
99       Объявляет — FString StructureError;
100       Если (FStructureEditorUtils::EStructureError::Ok == FStructureEditorUtils::IsStructureValid(SubType, nullptr, &StructureError))
102         Объявляет — FStructProperty* NewPropertyStruct = new FStructProperty(PropertyScope, InPropertyName);
103         Записывает в NewPropertyStruct->Struct значение SubType
104         Записывает в NewProperty значение NewPropertyStruct
106         Если (SubType->StructFlags & STRUCT_HasInstancedReference)
108           Вызывает NewProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
111         Если (FBlueprintEditorUtils::StructHasGetTypeHash(SubType))
114           Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
117       Иначе
119         Вызывает UE_LOGF(LogRemoteControlCommon, Error, "Invalid property '%ls' structure '%ls' error: %ls", *InPropertyName.ToString(), *SubType->GetName(), *StructureError)
127   Иначе
127     Если (FieldClassTypeName == NAME_Class)
129       Объявляет — UClass* SubType = InChild.Get<UClass>();
131       Если (SubType == nullptr)
134         Записывает в SubType значение UObject::StaticClass()
136         Вызывает UE_LOGF(LogRemoteControlCommon, Error, "Invalid property '%ls' class, replaced with Object.  Please fix or remove.", *InPropertyName.ToString())
141       Если (SubType)
143         Если (InParent.IsA<FSoftClassProperty>())
145           Объявляет — FSoftClassProperty* SoftClassProperty = new FSoftClassProperty(PropertyScope, InPropertyName);
149           Вызывает SoftClassProperty->SetMetaClass(SubType)
150           Записывает в SoftClassProperty->PropertyClass значение UClass::StaticClass()
151           Вызывает SoftClassProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
152           Записывает в NewProperty значение SoftClassProperty
154         Иначе
156           Объявляет — FClassProperty* NewPropertyClass = new FClassProperty(PropertyScope, InPropertyName);
160           Вызывает NewPropertyClass->SetMetaClass(SubType)
161           Записывает в NewPropertyClass->PropertyClass значение UClass::StaticClass()
162           Вызывает NewPropertyClass->SetPropertyFlags(CPF_HasGetValueTypeHash)
163           Записывает в NewProperty значение NewPropertyClass
169     Иначе
169       Если (FieldClassTypeName == NAME_BoolProperty)
171         Объявляет — FBoolProperty* BoolProperty = new FBoolProperty(PropertyScope, InPropertyName);
172         Вызывает BoolProperty->SetBoolSize(sizeof(bool), true)
173         Записывает в NewProperty значение BoolProperty
177       Иначе
177         Если (FieldClassTypeName == NAME_EnumProperty)
179           Объявляет — UEnum* Enum = InChild.Get<UEnum>();
180           Если (Enum)
182             Объявляет — FEnumProperty* EnumProp = new FEnumProperty(PropertyScope, InPropertyName);
183             Объявляет — FNumericProperty* UnderlyingProp = new FByteProperty(EnumProp, TEXT("UnderlyingType"));
185             Вызывает EnumProp->SetEnum(Enum)
186             Вызывает EnumProp->AddCppProperty(UnderlyingProp)
188             Записывает в NewProperty значение EnumProp
193         Иначе
193           Если (FieldClassTypeName == NAME_Int8Property)
195             Записывает в NewProperty значение new FInt8Property(PropertyScope, InPropertyName)
196             Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
198           Иначе
198             Если (FieldClassTypeName == NAME_ByteProperty)
200               Объявляет — UEnum* Enum = InChild.Get<UEnum>();
201               Если (Enum && Enum->GetCppForm() == UEnum::ECppForm::EnumClass)
203                 Объявляет — FEnumProperty* EnumProp = new FEnumProperty(PropertyScope, InPropertyName);
204                 Объявляет — FNumericProperty* UnderlyingProp = new FByteProperty(EnumProp, TEXT("UnderlyingType"));
206                 Вызывает EnumProp->SetEnum(Enum)
207                 Вызывает EnumProp->AddCppProperty(UnderlyingProp)
209                 Записывает в NewProperty значение EnumProp
211               Иначе
213                 Объявляет — FByteProperty* ByteProp = new FByteProperty(PropertyScope, InPropertyName);
214                 Записывает в ByteProp->Enum значение InChild.Get<UEnum>()
216                 Записывает в NewProperty значение ByteProp
219               Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
221             Иначе
221               Если (FieldClassTypeName == NAME_Int16Property)
223                 Записывает в NewProperty значение new FInt16Property(PropertyScope, InPropertyName)
224                 Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
226               Иначе
226                 Если (FieldClassTypeName == NAME_UInt16Property)
228                   Записывает в NewProperty значение new FUInt16Property(PropertyScope, InPropertyName)
229                   Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
231                 Иначе
231                   Если (FieldClassTypeName == NAME_IntProperty)
233                     Записывает в NewProperty значение new FIntProperty(PropertyScope, InPropertyName)
234                     Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
236                   Иначе
236                     Если (FieldClassTypeName == NAME_UInt32Property)
238                       Записывает в NewProperty значение new FUInt32Property(PropertyScope, InPropertyName)
239                       Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
241                     Иначе
241                       Если (FieldClassTypeName == NAME_Int64Property)
243                         Записывает в NewProperty значение new FInt64Property(PropertyScope, InPropertyName)
244                         Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
246                       Иначе
246                         Если (FieldClassTypeName == NAME_UInt64Property)
248                           Записывает в NewProperty значение new FUInt64Property(PropertyScope, InPropertyName)
249                           Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
251                         Иначе
251                           Если (FieldClassTypeName == NAME_FloatProperty)
253                             Записывает в NewProperty значение new FFloatProperty(PropertyScope, InPropertyName)
254                             Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
256                           Иначе
256                             Если (FieldClassTypeName == NAME_DoubleProperty)
258                               Записывает в NewProperty значение new FDoubleProperty(PropertyScope, InPropertyName)
259                               Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
263                             Иначе
263                               Если (FieldClassTypeName == NAME_StrProperty)
265                                 Записывает в NewProperty значение new FStrProperty(PropertyScope, InPropertyName)
266                                 Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
268                               Иначе
268                                 Если (FieldClassTypeName == NAME_NameProperty)
270                                   Записывает в NewProperty значение new FNameProperty(PropertyScope, InPropertyName)
271                                   Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
273                                 Иначе
273                                   Если (FieldClassTypeName == NAME_TextProperty)
275                                     Записывает в NewProperty значение new FTextProperty(PropertyScope, InPropertyName)
278                                   Иначе
278                                     Если (InParent.IsA<FFieldPathProperty>())
280                                       Объявляет — FFieldPathProperty* NewFieldPathProperty = new FFieldPathProperty(PropertyScope, InPropertyName);
281                                       Записывает в NewFieldPathProperty->PropertyClass значение FProperty::StaticClass()
282                                       Вызывает NewFieldPathProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
283                                       Записывает в NewProperty значение NewFieldPathProperty
285                                     Иначе
288                                       Записывает в NewProperty значение new FIntProperty(PropertyScope, InPropertyName)
289                                       Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
292 Возвращает NewProperty
```

<a id="sym-893747"></a>

## PropertyContainers::CreateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 296 · function

```
FProperty * PropertyContainers::CreateProperty(const FFieldVariant & InParent,const FFieldVariant & InChild,const FName & InPropertyName)
```

AST · строки 296–428

```
298 Объявляет — FFieldVariant PropertyScope = InParent;
301 Объявляет — const FName PropertyName = (InPropertyName == NAME_None) ? TEXT("Value") : InPropertyName;
303 Объявляет — FProperty* NewProperty = nullptr;
305 Объявляет — const FName FieldClassTypeName = !InParent.IsUObject() ? InParent.ToField()->GetClass()->GetFName() : NAME_None;
308 Объявляет — bool bIsArray = false;
309 Объявляет — bool bIsMap = false;
310 Объявляет — bool bIsSet = false;
311 Объявляет — FArrayProperty* NewArrayProperty = nullptr;
312 Объявляет — FMapProperty* NewMapProperty = nullptr;
313 Объявляет — FSetProperty* NewSetProperty = nullptr;
314 Объявляет — FProperty* NewContainerProperty = nullptr;
315 Если (FieldClassTypeName == NAME_ArrayProperty)
317   Записывает в bIsArray значение true
318   Записывает в NewArrayProperty значение new FArrayProperty(PropertyScope, PropertyName)
319   Записывает в PropertyScope значение NewArrayProperty
320   Записывает в NewContainerProperty значение NewArrayProperty
322 Иначе
322   Если (FieldClassTypeName == NAME_MapProperty)
324     Записывает в bIsMap значение true
325     Записывает в NewMapProperty значение new FMapProperty(PropertyScope, PropertyName)
326     Записывает в PropertyScope значение NewMapProperty
327     Записывает в NewContainerProperty значение NewMapProperty
329   Иначе
329     Если (FieldClassTypeName == NAME_SetProperty)
331       Записывает в bIsSet значение true
332       Записывает в NewSetProperty значение new FSetProperty(PropertyScope, PropertyName)
333       Записывает в PropertyScope значение NewSetProperty
334       Записывает в NewContainerProperty значение NewSetProperty
337 Если (FieldClassTypeName == NAME_DelegateProperty)
339   Вызывает unimplemented()
341 Иначе
341   Если (FieldClassTypeName == NAME_MulticastDelegateProperty)
343     Вызывает unimplemented()
345   Иначе
347     Записывает в NewProperty значение CreatePropertyInternal(PropertyScope, InChild, PropertyName)
350 Если (NewContainerProperty && NewProperty && NewProperty->HasAnyPropertyFlags(CPF_ContainsInstancedReference | CPF_InstancedReference))
352   Вызывает NewContainerProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
355 Если (bIsArray)
357   Если (NewProperty)
359     Записывает в NewArrayProperty->Inner значение NewProperty
360     Записывает в NewProperty значение NewArrayProperty
363   Иначе
365     Операция — delete NewArrayProperty
366     Записывает в NewArrayProperty значение nullptr
369 Иначе
369   Если (bIsMap)
371     Если (NewProperty)
373       Если (!NewProperty->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
375         Вызывает UE_LOGF(LogRemoteControlCommon, Error, "Property has key of type %ls which cannot be hashed and is therefore invalid.", TEXT("@todo"))
378       Записывает в NewMapProperty->KeyProp значение NewProperty
379       Объявляет — const FName ValueName = FName(*(PropertyName.GetPlainNameString() + FString(TEXT("_Value"))));
380       Записывает в NewMapProperty->ValueProp значение CreatePropertyInternal(PropertyScope, nullptr, ValueName)
382       Если (!NewMapProperty->ValueProp)
384         Операция — delete NewMapProperty
385         Записывает в NewMapProperty значение nullptr
386         Записывает в NewProperty значение nullptr
388       Иначе
391         Если (NewMapProperty->ValueProp->HasAnyPropertyFlags(CPF_ContainsInstancedReference | CPF_InstancedReference))
393           Вызывает NewContainerProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
396         Записывает в NewProperty значение NewMapProperty
400     Иначе
402       Операция — delete NewMapProperty
403       Записывает в NewMapProperty значение nullptr
406   Иначе
406     Если (bIsSet)
408       Если (NewProperty)
410         Если (!NewProperty->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
412           Вызывает UE_LOGF(LogRemoteControlCommon, Error, "Property is set of type %ls which cannot be hashed and is therefore invalid.", TEXT("@todo"))
413           Вызывает NewProperty->SetPropertyFlags(CPF_HasGetValueTypeHash)
416         Записывает в NewSetProperty->ElementProp значение NewProperty
417         Записывает в NewProperty значение NewSetProperty
420       Иначе
422         Операция — delete NewSetProperty
423         Записывает в NewSetProperty значение nullptr
427 Возвращает NewProperty
```

<a id="sym-893748"></a>

## URCPropertyContainerBase::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 432 · function

```
void URCPropertyContainerBase::SetValue(const uint8 * InData,const SIZE_T & InSize)
```

AST · строки 432–439

```
434 Вызывает this->Modify()
436 Объявляет — FProperty* Prp = GetValueProperty();
437 Объявляет — uint8* DstData = Prp->ContainerPtrToValuePtr<uint8>(this);
438 Вызывает FMemory::Memcpy(DstData, InData, InSize > 0 ? InSize : Prp->GetSize())
```

<a id="sym-893749"></a>

## URCPropertyContainerBase::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 441 · function

```
SIZE_T URCPropertyContainerBase::GetValue(uint8 * OutData)
```

AST · строки 441–451

```
443 Вызывает check(OutData != nullptr)
445 Объявляет — FProperty* Prp = GetValueProperty();
446 Вызывает Prp->InitializeValue(OutData)
448 Объявляет — uint8* SrcData = Prp->ContainerPtrToValuePtr<uint8>(this);
449 Вызывает FMemory::Memcpy(OutData, SrcData, Prp->GetSize())
450 Возвращает Prp->GetSize()
```

<a id="sym-893750"></a>

## URCPropertyContainerBase::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 453 · function

```
SIZE_T URCPropertyContainerBase::GetValue(TArray<uint8> & OutData)
```

AST · строки 453–462

```
455 Объявляет — FProperty* Prp = GetValueProperty();
456 Вызывает OutData.SetNumZeroed(Prp->GetSize())
457 Вызывает Prp->InitializeValue(OutData.GetData())
459 Объявляет — uint8* SrcData = Prp->ContainerPtrToValuePtr<uint8>(this);
460 Вызывает FMemory::Memcpy(OutData.GetData(), SrcData, Prp->GetSize())
461 Возвращает Prp->GetSize()
```

<a id="sym-893751"></a>

## URCPropertyContainerBase::GetValueProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 464 · function

```
FProperty * URCPropertyContainerBase::GetValueProperty()
```

AST · строки 464–476

```
466 Если (ValueProperty.IsValid())
468   Возвращает ValueProperty.Get()
471 Объявляет — static FName ValuePropertyName = TEXT("Value");
472 Записывает в ValueProperty значение FindFProperty<FProperty>(GetClass(), ValuePropertyName)
473 Вызывает ensure(ValueProperty.IsValid())
475 Возвращает ValueProperty.Get()
```

<a id="sym-893752"></a>

## FRCPropertyContainerKey::ToClassName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 478 · function

```
FName FRCPropertyContainerKey::ToClassName() const
```

AST · строки 478–483

```
480 Объявляет — auto ValueTrimmed = ValueTypeName.ToString();
481 Вызывает ValueTrimmed.RemoveFromEnd("Property")
482 Возвращает FName(FString::Printf(TEXT("PropertyContainer_%s"), *ValueTrimmed))
```

<a id="sym-893753"></a>

## URCPropertyContainerRegistry::CreateContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 486 · function

```
URCPropertyContainerBase * URCPropertyContainerRegistry::CreateContainer(UObject * InOwner,const FName & InValueTypeName,const FProperty * InValueSrcProperty)
```

AST · строки 486–503

```
488 Вызывает check(InValueSrcProperty && InValueSrcProperty->IsValidLowLevel())
490 Объявляет — const FName SanitizedName = FName(InValueTypeName.ToString().Replace(TEXT(":"), TEXT("_")));
491 Объявляет — const TSubclassOf<URCPropertyContainerBase> ClassForPropertyType = FindOrAddContainerClass(SanitizedName, InValueSrcProperty);
492 Если (ClassForPropertyType)
494   Возвращает NewObject<URCPropertyContainerBase>(InOwner ? InOwner : static_cast<UObject*>(GetTransientPackage()), ClassForPropertyType)
498 Иначе
500   Вызывает UE_LOGF(LogRemoteControlCommon, Warning, "Could not create PropertyContainer found for %ls", *SanitizedName.ToString())
501   Возвращает nullptr
```

<a id="sym-893754"></a>

## URCPropertyContainerRegistry::FindOrAddContainerClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCPropertyContainer.cpp, строка 505 · function

```
TSubclassOf<URCPropertyContainerBase> & URCPropertyContainerRegistry::FindOrAddContainerClass(const FName & InValueTypeName,const FProperty * InValueSrcProperty)
```

Границы Ctags · строки 505–548

```
507 Вызывает check(InValueSrcProperty)
509 Объявляет — static const FString EmptyStr = TEXT("");
510 Объявляет — FString PropertyPathStr = InValueSrcProperty->GetPathName();
512 Вызывает PropertyPathStr.ReplaceInline(TEXT(":"), TEXT("_"))
513 Вызывает PropertyPathStr.ReplaceInline(*(InValueSrcProperty->GetOutermost()->GetPathName() + TEXT(".")), *EmptyStr)
515 Объявляет — const FRCPropertyContainerKey Key = FRCPropertyContainerKey{FName(PropertyPathStr)};
516 Если (TSubclassOf<URCPropertyContainerBase>* ExistingContainerClass = CachedContainerClasses.Find(Key))
518   Возвращает *ExistingContainerClass
521 Объявляет — UPackage* Outer = GetOutermost();
522 Объявляет — UClass* ContainerClass = NewObject<UClass>(Outer, Key.ToClassName(), RF_Public | RF_Transient);
523 Объявляет — UClass* ParentClass = URCPropertyContainerBase::StaticClass();
524 Вызывает ContainerClass->SetSuperStruct(ParentClass)
526 Объявляет — FProperty* ValueProperty = CastField<FProperty>(FField::Duplicate(InValueSrcProperty, ContainerClass, "Value"));
527 Ветка препроцессора — #if WITH_EDITORONLY_DATA
528   Вызывает FField::CopyMetaData(InValueSrcProperty, ValueProperty)
530 Обновляет ValueProperty->PropertyFlags операцией |= с CPF_Edit
533 Вызывает ContainerClass->AddCppProperty(ValueProperty)
535 Вызывает ContainerClass->Bind()
536 Вызывает ContainerClass->StaticLink(true)
537 Вызывает ContainerClass->AssembleReferenceTokenStream(true)
539 Ветка препроцессора — #if WITH_EDITOR
540   Если (FBlueprintActionDatabase* ActionDB = FBlueprintActionDatabase::TryGet())
543     Вызывает ActionDB->RefreshClassActions(ContainerClass)
547 Возвращает CachedContainerClasses.Add(Key, MoveTemp(ContainerClass))
```

<a id="sym-893755"></a>

## RemoteControlTypeUtilities::GetPropertySize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCTypeUtilities.cpp, строка 11 · function

```
SIZE_T RemoteControlTypeUtilities::GetPropertySize(const FProperty * InProperty,void * InData)
```

AST · строки 11–30

```
13 Вызывает check(InProperty)
15 Объявляет — const int32 ElementSize = InProperty->GetElementSize();
16 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
18   Возвращает FScriptArrayHelper(ArrayProperty, InData).Num() * ElementSize
20 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
22   Возвращает FScriptSetHelper(SetProperty, InData).Num() * ElementSize
24 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
26   Возвращает FScriptMapHelper(MapProperty, InData).Num() * ElementSize
29 Возвращает ElementSize
```

<a id="sym-893756"></a>

## RemoteControlTypeUtilities::GetPropertySize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RCTypeUtilities.cpp, строка 33 · function

```
SIZE_T RemoteControlTypeUtilities::GetPropertySize(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 33–42

```
35 Вызывает check(InPropertyHandle.IsValid() && InPropertyHandle->IsValidHandle())
37 Объявляет — TArray<void*> Data;
38 Вызывает InPropertyHandle->AccessRawData(Data)
39 Вызывает check(Data.IsValidIndex(0))
41 Возвращает GetPropertySize(InPropertyHandle->GetProperty(), Data[0])
```

<a id="sym-893757"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RemoteControlCommonModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteControlCommon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-893758"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RemoteControlCommonModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteControlCommon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-893759"></a>

## URemoteControlSettings::URemoteControlSettings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RemoteControlSettings.cpp, строка 5 · function

```
URemoteControlSettings::URemoteControlSettings()
```

AST · строки 5–43

```
7 Объявляет — auto AllowAnyFunction = [](const TCHAR* InObjectPath) { FRCAllowedRemoteFunctionCall AllowedEntry; AllowedEntry.ClassPath = FSoftClassPath(InObjectPath); AllowedEntry.bAllowChildClasses = false; return AllowedEntry; };
15 Объявляет — auto AllowFunction = [](const TCHAR* InObjectPath, const TCHAR* InFunctionPath, bool bAllowChildClasses) { FRCAllowedRemoteFunctionCall AllowedEntry; AllowedEntry.ClassPath = FSoftClassPath(InObjectPath); AllowedEntry.FunctionName = InFunctionPath; AllowedEntry.bAllowChildClasses = bAllowChildClasses; return AllowedEntry; };
25 Записывает в AllowedRemoteFunctionCalls значение { // Allow any function residing in the Stage App Function library AllowAnyFunction(TEXT("/Script/EpicStageApp.StageAppFunctionLibrary")), // Disallow child classes for blueprint function libraries AllowFunction(TEXT("/Script/DisplayCluster.DisplayClusterBlueprintLib"), TEXT("FindLightCardsForRootActor"), /*bAllowChildClasses*/false), AllowFunction(TEXT("/Script/Engine.KismetSystemLibrary"), TEXT("GetDisplayName"), /*bAllowChildClasses*/false), AllowFunction(TEXT("/Script/RemoteControl.RemoteControlFunctionLibrary"), TEXT("ApplyColorWheelDelta"), /*bAllowChildClasses*/false), AllowFunction(TEXT("/Script/RemoteControl.RemoteControlFunctionLibrary"), TEXT("ApplyColorGradingWheelDelta"), /*bAllowChildClasses*/false), // Allow child classes for Actors/Components AllowFunction(TEXT("/Script/Engine.Actor"), TEXT("SetActorLabel"), /*bAllowChildClasses*/true), AllowFunction(TEXT("/Script/Engine.Actor"), TEXT("K2_DestroyActor"), /*bAllowChildClasses*/true), AllowFunction(TEXT("/Script/Engine.SceneComponent"), TEXT("K2_GetComponentToWorld"), /*bAllowChildClasses*/true), AllowFunction(TEXT("/Script/Engine.SceneComponent"), TEXT("K2_SetWorldTransform"), /*bAllowChildClasses*/true), AllowFunction(TEXT("/Script/Engine.SceneComponent"), TEXT("SetAbsolute"), /*bAllowChildClasses*/true), }
```

<a id="sym-893760"></a>

## URemoteControlSettings::URemoteControlSettings::__anon180aaa6d0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RemoteControlSettings.cpp, строка 8 · function

```
URemoteControlSettings::URemoteControlSettings::__anon180aaa6d0102(const TCHAR* InObjectPath)
```

Лямбда AST · строки 8–13

```
7 Захват лямбды — []
9 Объявляет — FRCAllowedRemoteFunctionCall AllowedEntry;
10 Записывает в AllowedEntry.ClassPath значение FSoftClassPath(InObjectPath)
11 Записывает в AllowedEntry.bAllowChildClasses значение false
12 Возвращает AllowedEntry
```

<a id="sym-893761"></a>

## URemoteControlSettings::URemoteControlSettings::__anon180aaa6d0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/RemoteControlSettings.cpp, строка 16 · function

```
URemoteControlSettings::URemoteControlSettings::__anon180aaa6d0202(const TCHAR* InObjectPath, const TCHAR* InFunctionPath, bool bAllowChildClasses)
```

Лямбда AST · строки 16–22

```
15 Захват лямбды — []
17 Объявляет — FRCAllowedRemoteFunctionCall AllowedEntry;
18 Записывает в AllowedEntry.ClassPath значение FSoftClassPath(InObjectPath)
19 Записывает в AllowedEntry.FunctionName значение InFunctionPath
20 Записывает в AllowedEntry.bAllowChildClasses значение bAllowChildClasses
21 Возвращает AllowedEntry
```

<a id="sym-893762"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 29 · function

```
END_DEFINE_SPEC(FRCAllowedRemoteFunctionCallSpec)
```

Границы Ctags · строки 29–267

```
33 Объявляет — using namespace UE::RemoteControl;
35 Вызывает BeforeEach([this]() { TestClass = USceneComponent::StaticClass(); TestSubClass = UPrimitiveComponent::StaticClass(); check(TestClass); TestFunctionName = GET_FUNCTION_NAME_STRING_CHECKED(USceneComponent, IsVisible); TestFunction = TestClass->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(USceneComponent, IsVisible)); check(TestFunction); })
46 Вызывает Describe("MakeRemoteFunctionCallParams", [this] { It("Accepts null values, but returns invalid params where object class is null and function name is unset.", [this] { const FRCRemoteFunctionCallParams Params = MakeRemoteFunctionCallParams(nullptr, nullptr); TestNull("ObjectClass", Params.ObjectClass); TestTrue("FunctionName empty", Params.FunctionName.IsEmpty()); }); It("Correctly makes the parameters from valid object and function pointers", [this] { UObject* const TestObject = NewObject<UObject>(GetTransientPackage(), TestClass); const FRCRemoteFunctionCallParams Params = MakeRemoteFunctionCallParams(TestObject, TestFunction); TestEqual("ObjectClass", Params.ObjectClass, TestClass); TestEqual("FunctionName", Params.FunctionName, TestFunctionName); TestObject->MarkAsGarbage(); }); })
67 Вызывает Describe("IsRemoteFunctionCallAllowed", [this] { Describe("Allowed class path is not set", [this] { BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.ClassPath = {}; AllowedFunctionCall.FunctionName = TestFunctionName; }); It("Returns false for any call parameter configuration", [this]() { FRCRemoteFunctionCallParams Params; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.ObjectClass = TestClass; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.FunctionName.Reset(); TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); }); Describe("Allowed class path is set", [this] { BeforeEach([this]() { AllowedFunctionCall.ClassPath = TestClass; }); It("Returns false when object class is not specified regardless of allow rule", [this]() { FRCRemoteFunctionCallParams Params; Params.ObjectClass = {}; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false when function name is not specified regardless of allow rule", [this]() { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = {}; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false when object class is not a child", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = UActorComponent::StaticClass(); // Actor component is not a child of Scene component. Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); Describe("Allowing a specific function from a class", [this] { BeforeEach([this]() { // Specify a function name in addition to the object class set above. AllowedFunctionCall.FunctionName = TestFunctionName; }); It("Returns false when class matches but function name does not", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true when class and function name matches", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false for a valid subclass and function name when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true for a valid subclass and function name when bAllowChildClasses is enabled", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true when class and function name match case insensitive", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName.ToLower(); TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); }); Describe("Allowing any function from a class", [this] { BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.FunctionName.Reset(); }); It("Returns true when class matches regardless of function name", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false for a valid subclass when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true for a valid subclass when bAllowChildClasses is enabled regardless of function name", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); }); }); })
214 Вызывает Describe("IsRemoteFunctionCallAllowed_Array", [this] { It("Returns false when allowed function array is empty", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, TConstArrayView<FRCAllowedRemoteFunctionCall>())); }); It("Returns false when none of the allowed functions in the array match", [this] { const FRCAllowedRemoteFunctionCall AllowedFunctionCalls[] = { { .ClassPath = TestClass, .FunctionName = OtherFunctionName }, { .ClassPath = UPrimitiveComponent::StaticClass(), .FunctionName = TestFunctionName, } }; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, MakeArrayView(AllowedFunctionCalls))); }); It("Returns true when at least one of the allowed functions in the array matches", [this] { const FRCAllowedRemoteFunctionCall AllowedFunctionCalls[] = { { .ClassPath = TestClass, .FunctionName = TestFunctionName }, { .ClassPath = UPrimitiveComponent::StaticClass(), .FunctionName = TestFunctionName, } }; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, MakeArrayView(AllowedFunctionCalls))); }); })
263 Вызывает AfterEach([this]() { AllowedFunctionCall = {}; })
```

<a id="sym-893763"></a>

## END_DEFINE_SPEC::__anon498d352f0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anon498d352f0102()
```

Лямбда AST · строки 36–44

```
35 Захват лямбды — [this]
37 Записывает в TestClass значение USceneComponent::StaticClass()
38 Записывает в TestSubClass значение UPrimitiveComponent::StaticClass()
39 Вызывает check(TestClass)
41 Записывает в TestFunctionName значение GET_FUNCTION_NAME_STRING_CHECKED(USceneComponent, IsVisible)
42 Записывает в TestFunction значение TestClass->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(USceneComponent, IsVisible))
43 Вызывает check(TestFunction)
```

<a id="sym-893764"></a>

## END_DEFINE_SPEC::__anon498d352f0202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 47 · function

```
END_DEFINE_SPEC::__anon498d352f0202
```

Лямбда AST · строки 47–65

```
46 Захват лямбды — [this]
48 Вызывает It("Accepts null values, but returns invalid params where object class is null and function name is unset.", [this] { const FRCRemoteFunctionCallParams Params = MakeRemoteFunctionCallParams(nullptr, nullptr); TestNull("ObjectClass", Params.ObjectClass); TestTrue("FunctionName empty", Params.FunctionName.IsEmpty()); })
55 Вызывает It("Correctly makes the parameters from valid object and function pointers", [this] { UObject* const TestObject = NewObject<UObject>(GetTransientPackage(), TestClass); const FRCRemoteFunctionCallParams Params = MakeRemoteFunctionCallParams(TestObject, TestFunction); TestEqual("ObjectClass", Params.ObjectClass, TestClass); TestEqual("FunctionName", Params.FunctionName, TestFunctionName); TestObject->MarkAsGarbage(); })
```

<a id="sym-893765"></a>

## END_DEFINE_SPEC::__anon498d352f0202::__anon498d352f0302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anon498d352f0202::__anon498d352f0302
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [this]
50 Объявляет — const FRCRemoteFunctionCallParams Params = MakeRemoteFunctionCallParams(nullptr, nullptr);
51 Вызывает TestNull("ObjectClass", Params.ObjectClass)
52 Вызывает TestTrue("FunctionName empty", Params.FunctionName.IsEmpty())
```

<a id="sym-893766"></a>

## END_DEFINE_SPEC::__anon498d352f0202::__anon498d352f0402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 56 · function

```
END_DEFINE_SPEC::__anon498d352f0202::__anon498d352f0402
```

Лямбда AST · строки 56–64

```
55 Захват лямбды — [this]
57 Объявляет — UObject* const TestObject = NewObject<UObject>(GetTransientPackage(), TestClass);
59 Объявляет — const FRCRemoteFunctionCallParams Params = MakeRemoteFunctionCallParams(TestObject, TestFunction);
60 Вызывает TestEqual("ObjectClass", Params.ObjectClass, TestClass)
61 Вызывает TestEqual("FunctionName", Params.FunctionName, TestFunctionName)
63 Вызывает TestObject->MarkAsGarbage()
```

<a id="sym-893767"></a>

## END_DEFINE_SPEC::__anon498d352f0502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anon498d352f0502
```

Лямбда AST · строки 68–212

```
67 Захват лямбды — [this]
69 Вызывает Describe("Allowed class path is not set", [this] { BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.ClassPath = {}; AllowedFunctionCall.FunctionName = TestFunctionName; }); It("Returns false for any call parameter configuration", [this]() { FRCRemoteFunctionCallParams Params; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.ObjectClass = TestClass; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.FunctionName.Reset(); TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); })
91 Вызывает Describe("Allowed class path is set", [this] { BeforeEach([this]() { AllowedFunctionCall.ClassPath = TestClass; }); It("Returns false when object class is not specified regardless of allow rule", [this]() { FRCRemoteFunctionCallParams Params; Params.ObjectClass = {}; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false when function name is not specified regardless of allow rule", [this]() { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = {}; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false when object class is not a child", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = UActorComponent::StaticClass(); // Actor component is not a child of Scene component. Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); Describe("Allowing a specific function from a class", [this] { BeforeEach([this]() { // Specify a function name in addition to the object class set above. AllowedFunctionCall.FunctionName = TestFunctionName; }); It("Returns false when class matches but function name does not", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true when class and function name matches", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false for a valid subclass and function name when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true for a valid subclass and function name when bAllowChildClasses is enabled", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true when class and function name match case insensitive", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName.ToLower(); TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); }); Describe("Allowing any function from a class", [this] { BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.FunctionName.Reset(); }); It("Returns true when class matches regardless of function name", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false for a valid subclass when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true for a valid subclass when bAllowChildClasses is enabled regardless of function name", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); }); })
```

<a id="sym-893768"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 70 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0602
```

Лямбда AST · строки 70–89

```
69 Захват лямбды — [this]
71 Вызывает BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.ClassPath = {}; AllowedFunctionCall.FunctionName = TestFunctionName; })
78 Вызывает It("Returns false for any call parameter configuration", [this]() { FRCRemoteFunctionCallParams Params; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.ObjectClass = TestClass; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); Params.FunctionName.Reset(); TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
```

<a id="sym-893769"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0602::__anon498d352f0702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 72 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0602::__anon498d352f0702()
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [this]
74 Записывает в AllowedFunctionCall.ClassPath значение {}
75 Записывает в AllowedFunctionCall.FunctionName значение TestFunctionName
```

<a id="sym-893770"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0602::__anon498d352f0802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0602::__anon498d352f0802()
```

Лямбда AST · строки 79–88

```
78 Захват лямбды — [this]
80 Объявляет — FRCRemoteFunctionCallParams Params;
81 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
82 Записывает в Params.FunctionName значение TestFunctionName
83 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
84 Записывает в Params.ObjectClass значение TestClass
85 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
86 Вызывает Params.FunctionName.Reset()
87 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893771"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902
```

Лямбда AST · строки 92–211

```
91 Захват лямбды — [this]
93 Вызывает BeforeEach([this]() { AllowedFunctionCall.ClassPath = TestClass; })
98 Вызывает It("Returns false when object class is not specified regardless of allow rule", [this]() { FRCRemoteFunctionCallParams Params; Params.ObjectClass = {}; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
106 Вызывает It("Returns false when function name is not specified regardless of allow rule", [this]() { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = {}; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
114 Вызывает It("Returns false when object class is not a child", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = UActorComponent::StaticClass(); // Actor component is not a child of Scene component. Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
122 Вызывает Describe("Allowing a specific function from a class", [this] { BeforeEach([this]() { // Specify a function name in addition to the object class set above. AllowedFunctionCall.FunctionName = TestFunctionName; }); It("Returns false when class matches but function name does not", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true when class and function name matches", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false for a valid subclass and function name when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true for a valid subclass and function name when bAllowChildClasses is enabled", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true when class and function name match case insensitive", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName.ToLower(); TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); })
175 Вызывает Describe("Allowing any function from a class", [this] { BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.FunctionName.Reset(); }); It("Returns true when class matches regardless of function name", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns false for a valid subclass when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); It("Returns true for a valid subclass when bAllowChildClasses is enabled regardless of function name", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); }); })
```

<a id="sym-893772"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0a02()
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [this]
95 Записывает в AllowedFunctionCall.ClassPath значение TestClass
```

<a id="sym-893773"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 99 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0b02()
```

Лямбда AST · строки 99–104

```
98 Захват лямбды — [this]
100 Объявляет — FRCRemoteFunctionCallParams Params;
101 Записывает в Params.ObjectClass значение {}
102 Записывает в Params.FunctionName значение TestFunctionName
103 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893774"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 107 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0c02()
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [this]
108 Объявляет — FRCRemoteFunctionCallParams Params;
109 Записывает в Params.ObjectClass значение TestClass
110 Записывает в Params.FunctionName значение {}
111 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893775"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 115 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0d02
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [this]
116 Объявляет — FRCRemoteFunctionCallParams Params;
117 Записывает в Params.ObjectClass значение UActorComponent::StaticClass()
118 Записывает в Params.FunctionName значение TestFunctionName
119 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893776"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02
```

Лямбда AST · строки 123–173

```
122 Захват лямбды — [this]
124 Вызывает BeforeEach([this]() { // Specify a function name in addition to the object class set above. AllowedFunctionCall.FunctionName = TestFunctionName; })
130 Вызывает It("Returns false when class matches but function name does not", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
138 Вызывает It("Returns true when class and function name matches", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
146 Вызывает It("Returns false for a valid subclass and function name when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
156 Вызывает It("Returns true for a valid subclass and function name when bAllowChildClasses is enabled", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
166 Вызывает It("Returns true when class and function name match case insensitive", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName.ToLower(); TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
```

<a id="sym-893777"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f0f02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f0f02()
```

Лямбда AST · строки 125–128

```
124 Захват лямбды — [this]
127 Записывает в AllowedFunctionCall.FunctionName значение TestFunctionName
```

<a id="sym-893778"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1002

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 131 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1002
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — [this]
132 Объявляет — FRCRemoteFunctionCallParams Params;
133 Записывает в Params.ObjectClass значение TestClass
134 Записывает в Params.FunctionName значение OtherFunctionName
135 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893779"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 139 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1102
```

Лямбда AST · строки 139–144

```
138 Захват лямбды — [this]
140 Объявляет — FRCRemoteFunctionCallParams Params;
141 Записывает в Params.ObjectClass значение TestClass
142 Записывает в Params.FunctionName значение TestFunctionName
143 Вызывает TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893780"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 147 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1202
```

Лямбда AST · строки 147–154

```
146 Захват лямбды — [this]
148 Записывает в AllowedFunctionCall.bAllowChildClasses значение false
150 Объявляет — FRCRemoteFunctionCallParams Params;
151 Записывает в Params.ObjectClass значение TestSubClass
152 Записывает в Params.FunctionName значение TestFunctionName
153 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893781"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1302
```

Лямбда AST · строки 157–164

```
156 Захват лямбды — [this]
158 Записывает в AllowedFunctionCall.bAllowChildClasses значение true
160 Объявляет — FRCRemoteFunctionCallParams Params;
161 Записывает в Params.ObjectClass значение TestSubClass
162 Записывает в Params.FunctionName значение TestFunctionName
163 Вызывает TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893782"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f0e02::__anon498d352f1402
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [this]
168 Объявляет — FRCRemoteFunctionCallParams Params;
169 Записывает в Params.ObjectClass значение TestClass
170 Записывает в Params.FunctionName значение TestFunctionName.ToLower()
171 Вызывает TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893783"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 176 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502
```

Лямбда AST · строки 176–210

```
175 Захват лямбды — [this]
177 Вызывает BeforeEach([this]() { // Explicitly unset here for test clarity AllowedFunctionCall.FunctionName.Reset(); })
183 Вызывает It("Returns true when class matches regardless of function name", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
191 Вызывает It("Returns false for a valid subclass when bAllowChildClasses is disabled", [this] { AllowedFunctionCall.bAllowChildClasses = false; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
201 Вызывает It("Returns true for a valid subclass when bAllowChildClasses is enabled regardless of function name", [this] { AllowedFunctionCall.bAllowChildClasses = true; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestSubClass; Params.FunctionName = OtherFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall)); })
```

<a id="sym-893784"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1602()
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [this]
180 Вызывает AllowedFunctionCall.FunctionName.Reset()
```

<a id="sym-893785"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 184 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1702
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [this]
185 Объявляет — FRCRemoteFunctionCallParams Params;
186 Записывает в Params.ObjectClass значение TestClass
187 Записывает в Params.FunctionName значение OtherFunctionName
188 Вызывает TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893786"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 192 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1802
```

Лямбда AST · строки 192–199

```
191 Захват лямбды — [this]
193 Записывает в AllowedFunctionCall.bAllowChildClasses значение false
195 Объявляет — FRCRemoteFunctionCallParams Params;
196 Записывает в Params.ObjectClass значение TestSubClass
197 Записывает в Params.FunctionName значение OtherFunctionName
198 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893787"></a>

## END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 202 · function

```
END_DEFINE_SPEC::__anon498d352f0502::__anon498d352f0902::__anon498d352f1502::__anon498d352f1902
```

Лямбда AST · строки 202–209

```
201 Захват лямбды — [this]
203 Записывает в AllowedFunctionCall.bAllowChildClasses значение true
205 Объявляет — FRCRemoteFunctionCallParams Params;
206 Записывает в Params.ObjectClass значение TestSubClass
207 Записывает в Params.FunctionName значение OtherFunctionName
208 Вызывает TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, AllowedFunctionCall))
```

<a id="sym-893788"></a>

## END_DEFINE_SPEC::__anon498d352f1a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anon498d352f1a02
```

Лямбда AST · строки 215–261

```
214 Захват лямбды — [this]
216 Вызывает It("Returns false when allowed function array is empty", [this] { FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = OtherFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, TConstArrayView<FRCAllowedRemoteFunctionCall>())); })
224 Вызывает It("Returns false when none of the allowed functions in the array match", [this] { const FRCAllowedRemoteFunctionCall AllowedFunctionCalls[] = { { .ClassPath = TestClass, .FunctionName = OtherFunctionName }, { .ClassPath = UPrimitiveComponent::StaticClass(), .FunctionName = TestFunctionName, } }; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, MakeArrayView(AllowedFunctionCalls))); })
243 Вызывает It("Returns true when at least one of the allowed functions in the array matches", [this] { const FRCAllowedRemoteFunctionCall AllowedFunctionCalls[] = { { .ClassPath = TestClass, .FunctionName = TestFunctionName }, { .ClassPath = UPrimitiveComponent::StaticClass(), .FunctionName = TestFunctionName, } }; FRCRemoteFunctionCallParams Params; Params.ObjectClass = TestClass; Params.FunctionName = TestFunctionName; TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, MakeArrayView(AllowedFunctionCalls))); })
```

<a id="sym-893789"></a>

## END_DEFINE_SPEC::__anon498d352f1a02::__anon498d352f1b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 217 · function

```
END_DEFINE_SPEC::__anon498d352f1a02::__anon498d352f1b02
```

Лямбда AST · строки 217–222

```
216 Захват лямбды — [this]
218 Объявляет — FRCRemoteFunctionCallParams Params;
219 Записывает в Params.ObjectClass значение TestClass
220 Записывает в Params.FunctionName значение OtherFunctionName
221 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, TConstArrayView<FRCAllowedRemoteFunctionCall>()))
```

<a id="sym-893790"></a>

## END_DEFINE_SPEC::__anon498d352f1a02::__anon498d352f1c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 225 · function

```
END_DEFINE_SPEC::__anon498d352f1a02::__anon498d352f1c02
```

Лямбда AST · строки 225–241

```
224 Захват лямбды — [this]
226 Объявляет — const FRCAllowedRemoteFunctionCall AllowedFunctionCalls[] = { { .ClassPath = TestClass, .FunctionName = OtherFunctionName }, { .ClassPath = UPrimitiveComponent::StaticClass(), .FunctionName = TestFunctionName, } };
237 Объявляет — FRCRemoteFunctionCallParams Params;
238 Записывает в Params.ObjectClass значение TestClass
239 Записывает в Params.FunctionName значение TestFunctionName
240 Вызывает TestFalse("IsAllowed", IsRemoteFunctionCallAllowed(Params, MakeArrayView(AllowedFunctionCalls)))
```

<a id="sym-893791"></a>

## END_DEFINE_SPEC::__anon498d352f1a02::__anon498d352f1d02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 244 · function

```
END_DEFINE_SPEC::__anon498d352f1a02::__anon498d352f1d02
```

Лямбда AST · строки 244–260

```
243 Захват лямбды — [this]
245 Объявляет — const FRCAllowedRemoteFunctionCall AllowedFunctionCalls[] = { { .ClassPath = TestClass, .FunctionName = TestFunctionName }, { .ClassPath = UPrimitiveComponent::StaticClass(), .FunctionName = TestFunctionName, } };
256 Объявляет — FRCRemoteFunctionCallParams Params;
257 Записывает в Params.ObjectClass значение TestClass
258 Записывает в Params.FunctionName значение TestFunctionName
259 Вызывает TestTrue("IsAllowed", IsRemoteFunctionCallAllowed(Params, MakeArrayView(AllowedFunctionCalls)))
```

<a id="sym-893792"></a>

## END_DEFINE_SPEC::__anon498d352f1e02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCAllowedRemoteFunctionCallTests.cpp, строка 264 · function

```
END_DEFINE_SPEC::__anon498d352f1e02()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this]
265 Записывает в AllowedFunctionCall значение {}
```

<a id="sym-893793"></a>

## UPropertyContainerTestObject::UPropertyContainerTestObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTestData.h, строка 58 · function

```
UPropertyContainerTestObject::UPropertyContainerTestObject()
```

AST · строки 58–62

```
59 Инициализирует — : SomeUInt32(44), SomeFloat(45.0f), SomeVector(FVector(0.2f, 0.3f, 0.6f)), SomeRotator(FRotator::ZeroRotator)
62 Пустое тело функции.
```

<a id="sym-893794"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 16 · function

```
FPropertyContainerSpec,"Plugins.RemoteControl.PropertyContainer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FPropertyContainerSpec)
```

Границы Ctags · строки 16–149

```
20 Вызывает Describe("Registry", [this]() { It("Returns_Valid_Subsystem", [this] { URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); TestNotNull("PropertyContainerRegistry", PropertyContainerRegistry); }); })
30 Вызывает Describe("Metadata", [this] { It("Clamp_Min_Max", [this] { FProperty* FloatProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeClampedFloat)); check(FloatProperty); TestTrue("ClampMin", FloatProperty->HasMetaData("ClampMin")); TestTrue("ClampMax", FloatProperty->HasMetaData("ClampMax")); TestEqual("ClampMin Value", FloatProperty->GetFloatMetaData("ClampMin"), 0.2f); TestEqual("ClampMax Value", FloatProperty->GetFloatMetaData("ClampMax"), 0.92f); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, FloatProperty); TestNotNull("Container", Container); }); })
50 Вызывает Describe("Float", [this] { It("Can_Create_Value", [this] { FProperty* FloatProperty = UCameraComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCameraComponent, PostProcessBlendWeight)); check(FloatProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, FloatProperty); TestNotNull("Container", Container); }); It("Can_Set_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeFloat)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, ValueProperty); void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); }); It("Can_Get_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeFloat)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, ValueProperty); float InputValue = 84.3f; ObjectInstance->SomeFloat = InputValue; void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); Container->GetValue((uint8*)ValuePtr); float OutputValue = ObjectInstance->SomeFloat; TestEqual("Input and Output", OutputValue, InputValue); }); })
99 Вызывает Describe("Vector", [this] { It("Can_Create_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty); TestNotNull("Container", Container); }); It("Can_Set_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty); void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); }); It("Can_Get_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty); FVector InputValue(0.45f, 0.65f, -1.24f); ObjectInstance->SomeVector = InputValue; void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); Container->GetValue((uint8*)ValuePtr); FVector OutputValue = ObjectInstance->SomeVector; TestEqual("Input and Output", OutputValue, InputValue); }); })
```

<a id="sym-893795"></a>

## END_DEFINE_SPEC::__anon3c900c210102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 21 · function

```
END_DEFINE_SPEC::__anon3c900c210102()
```

Лямбда AST · строки 21–27

```
20 Захват лямбды — [this]
22 Вызывает It("Returns_Valid_Subsystem", [this] { URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); TestNotNull("PropertyContainerRegistry", PropertyContainerRegistry); })
```

<a id="sym-893796"></a>

## END_DEFINE_SPEC::__anon3c900c210102::__anon3c900c210202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anon3c900c210102::__anon3c900c210202
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [this]
24 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
25 Вызывает TestNotNull("PropertyContainerRegistry", PropertyContainerRegistry)
```

<a id="sym-893797"></a>

## END_DEFINE_SPEC::__anon3c900c210302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 31 · function

```
END_DEFINE_SPEC::__anon3c900c210302
```

Лямбда AST · строки 31–48

```
30 Захват лямбды — [this]
32 Вызывает It("Clamp_Min_Max", [this] { FProperty* FloatProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeClampedFloat)); check(FloatProperty); TestTrue("ClampMin", FloatProperty->HasMetaData("ClampMin")); TestTrue("ClampMax", FloatProperty->HasMetaData("ClampMax")); TestEqual("ClampMin Value", FloatProperty->GetFloatMetaData("ClampMin"), 0.2f); TestEqual("ClampMax Value", FloatProperty->GetFloatMetaData("ClampMax"), 0.92f); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, FloatProperty); TestNotNull("Container", Container); })
```

<a id="sym-893798"></a>

## END_DEFINE_SPEC::__anon3c900c210302::__anon3c900c210402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anon3c900c210302::__anon3c900c210402
```

Лямбда AST · строки 33–47

```
32 Захват лямбды — [this]
34 Объявляет — FProperty* FloatProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeClampedFloat));
35 Вызывает check(FloatProperty)
37 Вызывает TestTrue("ClampMin", FloatProperty->HasMetaData("ClampMin"))
38 Вызывает TestTrue("ClampMax", FloatProperty->HasMetaData("ClampMax"))
40 Вызывает TestEqual("ClampMin Value", FloatProperty->GetFloatMetaData("ClampMin"), 0.2f)
41 Вызывает TestEqual("ClampMax Value", FloatProperty->GetFloatMetaData("ClampMax"), 0.92f)
43 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
44 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, FloatProperty);
46 Вызывает TestNotNull("Container", Container)
```

<a id="sym-893799"></a>

## END_DEFINE_SPEC::__anon3c900c210502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anon3c900c210502
```

Лямбда AST · строки 51–97

```
50 Захват лямбды — [this]
52 Вызывает It("Can_Create_Value", [this] { FProperty* FloatProperty = UCameraComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCameraComponent, PostProcessBlendWeight)); check(FloatProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, FloatProperty); TestNotNull("Container", Container); })
62 Вызывает It("Can_Set_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeFloat)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, ValueProperty); void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); })
76 Вызывает It("Can_Get_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeFloat)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, ValueProperty); float InputValue = 84.3f; ObjectInstance->SomeFloat = InputValue; void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); Container->GetValue((uint8*)ValuePtr); float OutputValue = ObjectInstance->SomeFloat; TestEqual("Input and Output", OutputValue, InputValue); })
```

<a id="sym-893800"></a>

## END_DEFINE_SPEC::__anon3c900c210502::__anon3c900c210602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anon3c900c210502::__anon3c900c210602
```

Лямбда AST · строки 53–61

```
52 Захват лямбды — [this]
54 Объявляет — FProperty* FloatProperty = UCameraComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCameraComponent, PostProcessBlendWeight));
55 Вызывает check(FloatProperty)
57 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
58 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, FloatProperty);
60 Вызывает TestNotNull("Container", Container)
```

<a id="sym-893801"></a>

## END_DEFINE_SPEC::__anon3c900c210502::__anon3c900c210702

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anon3c900c210502::__anon3c900c210702
```

Лямбда AST · строки 63–75

```
62 Захват лямбды — [this]
64 Объявляет — UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage());
66 Объявляет — FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeFloat));
67 Вызывает check(ValueProperty)
69 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
70 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, ValueProperty);
72 Объявляет — void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance);
74 Вызывает Container->SetValue((uint8*)ValuePtr)
```

<a id="sym-893802"></a>

## END_DEFINE_SPEC::__anon3c900c210502::__anon3c900c210802

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon3c900c210502::__anon3c900c210802
```

Лямбда AST · строки 77–96

```
76 Захват лямбды — [this]
78 Объявляет — UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage());
80 Объявляет — FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeFloat));
81 Вызывает check(ValueProperty)
83 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
84 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_FloatProperty, ValueProperty);
86 Объявляет — float InputValue = 84.3f;
87 Записывает в ObjectInstance->SomeFloat значение InputValue
89 Объявляет — void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance);
90 Вызывает Container->SetValue((uint8*)ValuePtr)
92 Вызывает Container->GetValue((uint8*)ValuePtr)
93 Объявляет — float OutputValue = ObjectInstance->SomeFloat;
95 Вызывает TestEqual("Input and Output", OutputValue, InputValue)
```

<a id="sym-893803"></a>

## END_DEFINE_SPEC::__anon3c900c210902

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anon3c900c210902
```

Лямбда AST · строки 100–148

```
99 Захват лямбды — [this]
101 Вызывает It("Can_Create_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty); TestNotNull("Container", Container); })
113 Вызывает It("Can_Set_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty); void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); })
127 Вызывает It("Can_Get_Value", [this] { UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage()); FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector)); check(ValueProperty); URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>(); URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty); FVector InputValue(0.45f, 0.65f, -1.24f); ObjectInstance->SomeVector = InputValue; void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance); Container->SetValue((uint8*)ValuePtr); Container->GetValue((uint8*)ValuePtr); FVector OutputValue = ObjectInstance->SomeVector; TestEqual("Input and Output", OutputValue, InputValue); })
```

<a id="sym-893804"></a>

## END_DEFINE_SPEC::__anon3c900c210902::__anon3c900c210a02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 102 · function

```
END_DEFINE_SPEC::__anon3c900c210902::__anon3c900c210a02
```

Лямбда AST · строки 102–112

```
101 Захват лямбды — [this]
103 Объявляет — UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage());
105 Объявляет — FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector));
106 Вызывает check(ValueProperty)
108 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
109 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty);
111 Вызывает TestNotNull("Container", Container)
```

<a id="sym-893805"></a>

## END_DEFINE_SPEC::__anon3c900c210902::__anon3c900c210b02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anon3c900c210902::__anon3c900c210b02
```

Лямбда AST · строки 114–126

```
113 Захват лямбды — [this]
115 Объявляет — UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage());
117 Объявляет — FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector));
118 Вызывает check(ValueProperty)
120 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
121 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty);
123 Объявляет — void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance);
125 Вызывает Container->SetValue((uint8*)ValuePtr)
```

<a id="sym-893806"></a>

## END_DEFINE_SPEC::__anon3c900c210902::__anon3c900c210c02

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Private/Tests/RCPropertyContainerTests.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon3c900c210902::__anon3c900c210c02
```

Лямбда AST · строки 128–147

```
127 Захват лямбды — [this]
129 Объявляет — UPropertyContainerTestObject* ObjectInstance = NewObject<UPropertyContainerTestObject>(GetTransientPackage());
131 Объявляет — FProperty* ValueProperty = UPropertyContainerTestObject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyContainerTestObject, SomeVector));
132 Вызывает check(ValueProperty)
134 Объявляет — URCPropertyContainerRegistry* PropertyContainerRegistry = GEngine->GetEngineSubsystem<URCPropertyContainerRegistry>();
135 Объявляет — URCPropertyContainerBase* Container = PropertyContainerRegistry->CreateContainer(GetTransientPackage(), NAME_VectorProperty, ValueProperty);
137 Объявляет — FVector InputValue(0.45f, 0.65f, -1.24f);
138 Записывает в ObjectInstance->SomeVector значение InputValue
140 Объявляет — void* ValuePtr = ValueProperty->ContainerPtrToValuePtr<void>(ObjectInstance);
141 Вызывает Container->SetValue((uint8*)ValuePtr)
143 Вызывает Container->GetValue((uint8*)ValuePtr)
144 Объявляет — FVector OutputValue = ObjectInstance->SomeVector;
146 Вызывает TestEqual("Input and Output", OutputValue, InputValue)
```

<a id="sym-893807"></a>

## UE::RemoteControl::MakeRemoteFunctionCallParams

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCAllowedRemoteFunctionCallUtilities.h, строка 27 · prototype

```
UE_API FRCRemoteFunctionCallParams UE::RemoteControl::MakeRemoteFunctionCallParams(const UObject * InObject,const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0894.md#sym-893742)

Комментарий исходника

```
Makes a remote function call with the given function and object.
```

<a id="sym-893808"></a>

## UE::RemoteControl::IsRemoteFunctionCallAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCAllowedRemoteFunctionCallUtilities.h, строка 35 · prototype

```
UE_API bool UE::RemoteControl::IsRemoteFunctionCallAllowed(const FRCRemoteFunctionCallParams & InParams,const FRCAllowedRemoteFunctionCall & InAllowedCall)
```

[Разбор связанной реализации](symbols-0894.md#sym-893743)

Комментарий исходника

```
Checks whether the given parameters match the single allowed call.
@param InParams the call parameters (object class and function) to test
@param InAllowedCall the call to match
@return true if the remote call from the parameters is allowed
```

<a id="sym-893809"></a>

## UE::RemoteControl::IsRemoteFunctionCallAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCAllowedRemoteFunctionCallUtilities.h, строка 43 · prototype

```
UE_API bool UE::RemoteControl::IsRemoteFunctionCallAllowed(const FRCRemoteFunctionCallParams & InParams,TConstArrayView<FRCAllowedRemoteFunctionCall> InAllowedCalls)
```

[Разбор связанной реализации](symbols-0894.md#sym-893744)

Комментарий исходника

```
Returns true if the given remote call satisfy at least one of the given filters
@param InParams the call parameters (object class and function) to test
@param InAllowedCalls allowlist of calls
@return true if the remote call from the parameters is allowed
```

<a id="sym-893810"></a>

## URCPropertyContainerBase::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 21 · prototype

```
void URCPropertyContainerBase::SetValue(const uint8 * InData,const SIZE_T & InSize=0)
```

[Разбор связанной реализации](symbols-0894.md#sym-893748)

Комментарий исходника

```
Sets the value from the incoming raw data. Provide size for array, string, etc.
```

<a id="sym-893811"></a>

## URCPropertyContainerBase::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 26 · function

```
TEnableIf<TIsPointer<ValueType>::Value,void>::Type URCPropertyContainerBase::SetValue(const ValueType & InValue)
```

AST · строки 26–49

```
28 Операция — using DecayedValueType = typename TDecay<TRemovePointer<ValueType>>::Type;
30 Ветка препроцессора — #if WITH_EDITOR
31   Вызывает Modify()
32   Объявляет — FProperty* Property = GetValueProperty();
33   Объявляет — FEditPropertyChain EditChain;
34   Вызывает EditChain.AddHead(Property)
35   Вызывает PreEditChange(EditChain)
38 Объявляет — DecayedValueType* ValuePtr = GetValueProperty()->ContainerPtrToValuePtr<DecayedValueType>(this);
39 Вызывает GetValueProperty()->CopyCompleteValue( (void*)ValuePtr, (const DecayedValueType*)InValue)
43 Ветка препроцессора — #if WITH_EDITOR
44   Объявляет — FPropertyChangedEvent EditPropertyChangeEvent(Property, EPropertyChangeType::ValueSet);
45   Вызывает PostEditChangeProperty(EditPropertyChangeEvent)
46   Объявляет — FPropertyChangedChainEvent EditChangeChainEvent(EditChain, EditPropertyChangeEvent);
47   Вызывает PostEditChangeChainProperty(EditChangeChainEvent)
```

<a id="sym-893812"></a>

## URCPropertyContainerBase::SetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 53 · function

```
TEnableIf<!TIsPointer<ValueType>::Value,void>::Type URCPropertyContainerBase::SetValue(const ValueType & InValue)
```

Передаёт управление SetValue с аргументами &InValue. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает SetValue(&InValue)
```

<a id="sym-893813"></a>

## URCPropertyContainerBase::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 59 · prototype

```
SIZE_T URCPropertyContainerBase::GetValue(uint8 * OutData)
```

[Разбор связанной реализации](symbols-0894.md#sym-893749)

Комментарий исходника

```
Writes to the provided raw data pointer. Returns size for array, string, etc.
```

<a id="sym-893814"></a>

## URCPropertyContainerBase::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 62 · prototype

```
SIZE_T URCPropertyContainerBase::GetValue(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0894.md#sym-893750)

Комментарий исходника

```
Writes to the provided data array. Returns size for array, string, etc.
```

<a id="sym-893815"></a>

## URCPropertyContainerBase::GetValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 66 · function

```
ValueType * URCPropertyContainerBase::GetValue()
```

AST · строки 66–69

```
68 Возвращает GetValueProperty()->ContainerPtrToValuePtr<ValueType>(this)
```

<a id="sym-893816"></a>

## URCPropertyContainerBase::GetValueProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 72 · prototype

```
FProperty * URCPropertyContainerBase::GetValueProperty()
```

[Разбор связанной реализации](symbols-0894.md#sym-893751)

Комментарий исходника

```
Returns the Property for Value
```

<a id="sym-893817"></a>

## FRCPropertyContainerKey::ToClassName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 87 · prototype

```
FName FRCPropertyContainerKey::ToClassName() const
```

[Разбор связанной реализации](symbols-0894.md#sym-893752)

<a id="sym-893818"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 90 · function

```
uint64 GetTypeHash(const FRCPropertyContainerKey & InValue)
```

Возвращает результат GetTypeHash с аргументами InValue.ValueTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает GetTypeHash(InValue.ValueTypeName)
```

<a id="sym-893819"></a>

## operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 91 · function

```
bool operator ==(const FRCPropertyContainerKey & Lhs,const FRCPropertyContainerKey & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.ValueTypeName и правого операнда Rhs.ValueTypeName.

AST · строки 91–91

```
91 Возвращает Lhs.ValueTypeName == Rhs.ValueTypeName
```

<a id="sym-893820"></a>

## operator !=

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 92 · function

```
bool operator !=(const FRCPropertyContainerKey & Lhs,const FRCPropertyContainerKey & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.ValueTypeName и правого операнда Rhs.ValueTypeName.

AST · строки 92–92

```
92 Возвращает Lhs.ValueTypeName != Rhs.ValueTypeName
```

<a id="sym-893821"></a>

## URCPropertyContainerRegistry::CreateContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 102 · prototype

```
URCPropertyContainerBase * URCPropertyContainerRegistry::CreateContainer(UObject * InOwner,const FName & InValueTypeName,const FProperty * InValueSrcProperty)
```

[Разбор связанной реализации](symbols-0894.md#sym-893753)

Комментарий исходника

```
Creates a (UObject) container, with a single Value property of the given type.
```

<a id="sym-893822"></a>

## URCPropertyContainerRegistry::FindOrAddContainerClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 109 · prototype

```
TSubclassOf<URCPropertyContainerBase> & URCPropertyContainerRegistry::FindOrAddContainerClass(const FName & InValueTypeName,const FProperty * InValueSrcProperty)
```

[Разбор связанной реализации](symbols-0894.md#sym-893754)

Комментарий исходника

```
Finds (cached) or creates a new container for the given property.
```

<a id="sym-893823"></a>

## PropertyContainers::CreateContainerForProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 114 · prototype

```
URCPropertyContainerBase * PropertyContainers::CreateContainerForProperty(UObject * InOwner,const FProperty * InSrcProperty)
```

[Разбор связанной реализации](symbols-0894.md#sym-893745)

<a id="sym-893824"></a>

## PropertyContainers::CreateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyContainer.h, строка 118 · prototype

```
FProperty * PropertyContainers::CreateProperty(const FFieldVariant & InParent,const FFieldVariant & InChild,const FName & InPropertyName=NAME_None,EObjectFlags InObjectFlags=EObjectFlags::RF_Public)
```

Комментарий исходника

```
@note: use with caution, currently only used for testing
```

<a id="sym-893825"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 34 · prototype

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893826"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 38 · prototype

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0894.md#sym-893854)

Комментарий исходника

```
Construct from an IPropertyHandle.
```

<a id="sym-893827"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 42 · prototype

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant(const FProperty * InProperty,const void * InPropertyData,const int32 & InNumElements=1)
```

[Разбор связанной реализации](symbols-0894.md#sym-893855)

Комментарий исходника

```
Construct from a Property, PropertyData ptr, and the expected element count (needed for arrays, strings, etc.).
```

<a id="sym-893828"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 45 · prototype

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant(const FProperty * InProperty,TArray<uint8> & InPropertyData,const int32 & InNumElements=-1)
```

[Разбор связанной реализации](symbols-0894.md#sym-893856)

Комментарий исходника

```
Construct from a Property and backing data array. Preferred over a raw ptr.
```

<a id="sym-893829"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::~FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 47 · prototype

```
RemoteControlPropertyUtilities::FRCPropertyVariant::~FRCPropertyVariant()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-893830"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 50 · prototype

```
FProperty * RemoteControlPropertyUtilities::FRCPropertyVariant::GetProperty() const
```

[Разбор связанной реализации](symbols-0894.md#sym-893857)

Комментарий исходника

```
Gets the property.
```

<a id="sym-893831"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 54 · function

```
PropertyType * RemoteControlPropertyUtilities::FRCPropertyVariant::GetProperty() const
```

AST · строки 54–59

```
56 Операция — static_assert(TIsDerivedFrom<PropertyType, FProperty>::Value, "PropertyType must derive from FProperty");
58 Возвращает CastField<PropertyType>(GetProperty())
```

<a id="sym-893832"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 62 · prototype

```
TArray<uint8> * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyContainer() const
```

[Разбор связанной реализации](symbols-0894.md#sym-893858)

Комментарий исходника

```
Gets the property container (byte array), if available.
```

<a id="sym-893833"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 65 · prototype

```
void * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyData(const FProperty * InContainer=nullptr,int32 InIdx=0) const
```

[Разбор связанной реализации](symbols-0894.md#sym-893859)

Комментарий исходника

```
Gets the data pointer
```

<a id="sym-893834"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 69 · function

```
ValueType * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyValue(const FProperty * InContainer=nullptr,int32 InIdx=0) const
```

AST · строки 69–72

```
71 Возвращает (ValueType*)(GetPropertyData(InContainer, InIdx))
```

<a id="sym-893835"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::IsHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 75 · function

```
bool RemoteControlPropertyUtilities::FRCPropertyVariant::IsHandle() const
```

AST · строки 75–78

```
77 Возвращает bHasHandle
```

<a id="sym-893836"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 81 · prototype

```
void RemoteControlPropertyUtilities::FRCPropertyVariant::Init(int32 InSize=-1)
```

[Разбор связанной реализации](symbols-0894.md#sym-893860)

Комментарий исходника

```
Initialize/allocate if necessary.
```

<a id="sym-893837"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::Num

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 84 · function

```
int32 RemoteControlPropertyUtilities::FRCPropertyVariant::Num() const
```

AST · строки 84–87

```
86 Возвращает NumElements
```

<a id="sym-893838"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::Size

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 90 · function

```
int32 RemoteControlPropertyUtilities::FRCPropertyVariant::Size() const
```

AST · строки 90–93

```
92 Возвращает PropertyContainer ? PropertyContainer->Num() : GetElementSize() * Num()
```

<a id="sym-893839"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetElementSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 96 · prototype

```
int32 RemoteControlPropertyUtilities::FRCPropertyVariant::GetElementSize() const
```

[Разбор связанной реализации](symbols-0894.md#sym-893861)

Комментарий исходника

```
Gets individual element size (for arrays, etc.).
```

<a id="sym-893840"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::InferNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 99 · prototype

```
void RemoteControlPropertyUtilities::FRCPropertyVariant::InferNum(const FRCPropertyVariant * InOtherProperty=nullptr)
```

[Разбор связанной реализации](symbols-0894.md#sym-893862)

Комментарий исходника

```
Calculate number of elements based on available info. If OtherProperty is specified, that's used instead.
```

<a id="sym-893841"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 102 · function

```
bool RemoteControlPropertyUtilities::FRCPropertyVariant::operator ==(const FRCPropertyVariant & InOther) const
```

AST · строки 102–105

```
104 Возвращает GetProperty() == InOther.GetProperty()
```

<a id="sym-893842"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::operator !=

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 107 · function

```
bool RemoteControlPropertyUtilities::FRCPropertyVariant::operator !=(const FRCPropertyVariant & InOther) const
```

AST · строки 107–110

```
109 Возвращает GetProperty() != InOther.GetProperty()
```

<a id="sym-893843"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 114 · prototype

```
FString * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyValue(const FProperty * InContainer,int32 InIdx) const
```

[Разбор связанной реализации](symbols-0894.md#sym-893863)

<a id="sym-893844"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 125 · prototype

```
TEnableIf<(TIsDerivedFrom<PropertyType,FProperty>::Value &&!std::is_same_v<PropertyType,FProperty> &&!std::is_same_v<PropertyType,FNumericProperty>)||std::is_same_v<PropertyType,FEnumProperty>,bool>::Type RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

[Разбор связанной реализации](symbols-0894.md#sym-893864)

<a id="sym-893845"></a>

## RemoteControlPropertyUtilities::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 136 · prototype

```
TEnableIf<(TIsDerivedFrom<PropertyType,FProperty>::Value &&!std::is_same_v<PropertyType,FProperty> &&!std::is_same_v<PropertyType,FNumericProperty>)||std::is_same_v<PropertyType,FEnumProperty>,bool>::Type RemoteControlPropertyUtilities::Serialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

[Разбор связанной реализации](symbols-0894.md#sym-893865)

<a id="sym-893846"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 140 · prototype

```
bool RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0894.md#sym-893866) · [вариант 2](symbols-0894.md#sym-893867) · [вариант 3](symbols-0894.md#sym-893874)

Комментарий исходника

```
Specialization for FBoolProperty.
```

<a id="sym-893847"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 144 · prototype

```
bool RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0894.md#sym-893866) · [вариант 2](symbols-0894.md#sym-893867) · [вариант 3](symbols-0894.md#sym-893874)

Комментарий исходника

```
Specialization for FStructProperty.
```

<a id="sym-893848"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 151 · prototype

```
TEnableIf<std::is_same_v<PropertyType,FProperty>||std::is_same_v<PropertyType,FNumericProperty>,bool>::Type RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

[Разбор связанной реализации](symbols-0894.md#sym-893868)

<a id="sym-893849"></a>

## RemoteControlPropertyUtilities::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 158 · prototype

```
TEnableIf<std::is_same_v<PropertyType,FProperty>||std::is_same_v<PropertyType,FNumericProperty>,bool>::Type RemoteControlPropertyUtilities::Serialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

[Разбор связанной реализации](symbols-0894.md#sym-893869)

<a id="sym-893850"></a>

## RemoteControlPropertyUtilities::FindSetterArgument

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 160 · prototype

```
FProperty * RemoteControlPropertyUtilities::FindSetterArgument(UFunction * SetterFunction,const FProperty * PropertyToModify)
```

[Разбор связанной реализации](symbols-0894.md#sym-893870)

<a id="sym-893851"></a>

## RemoteControlPropertyUtilities::FindLightSetterFunctionInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 163 · prototype

```
FName RemoteControlPropertyUtilities::FindLightSetterFunctionInternal(const FProperty * Property,UClass * OwnerClass)
```

[Разбор связанной реализации](symbols-0894.md#sym-893871)

Комментарий исходника

```
LightComponent derived components use a lot of property setters, without specifying BlueprintSetter, so handle here.
```

<a id="sym-893852"></a>

## RemoteControlPropertyUtilities::FindSetterFunctionInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 165 · prototype

```
UFunction * RemoteControlPropertyUtilities::FindSetterFunctionInternal(const FProperty * Property,UClass * OwnerClass)
```

[Разбор связанной реализации](symbols-0894.md#sym-893872)

<a id="sym-893853"></a>

## RemoteControlPropertyUtilities::FindSetterFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.h, строка 167 · prototype

```
UFunction * RemoteControlPropertyUtilities::FindSetterFunction(const FProperty * Property,UClass * OwnerClass=nullptr)
```

[Разбор связанной реализации](symbols-0894.md#sym-893873)

<a id="sym-893854"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 22 · function

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 22–27

```
23 Инициализирует — : bHasHandle(true)
25 Записывает в PropertyHandle значение InPropertyHandle
26 Записывает в Property значение PropertyHandle->GetProperty()
```

<a id="sym-893855"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 31 · function

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant(const FProperty * InProperty,const void * InPropertyData,const int32 & InNumElements)
```

AST · строки 31–36

```
32 Инициализирует — : NumElements(InNumElements)
34 Записывает в Property значение InProperty
35 Записывает в PropertyData значение const_cast<void*>(InPropertyData)
```

<a id="sym-893856"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 39 · function

```
RemoteControlPropertyUtilities::FRCPropertyVariant::FRCPropertyVariant(const FProperty * InProperty,TArray<uint8> & InPropertyData,const int32 & InNumElements)
```

AST · строки 39–46

```
41 Записывает в Property значение InProperty
43 Записывает в PropertyData значение InPropertyData.GetData()
44 Записывает в PropertyContainer значение &InPropertyData
45 Записывает в NumElements значение InNumElements > 0 ? InNumElements : InPropertyData.Num() / InProperty->GetSize()
```

<a id="sym-893857"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 49 · function

```
FProperty * RemoteControlPropertyUtilities::FRCPropertyVariant::GetProperty() const
```

AST · строки 49–65

```
51 Если (Property.IsValid())
54   Возвращает const_cast<FProperty*>(Property.Get())
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (bHasHandle && PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
60     Возвращает PropertyHandle->GetProperty()
64 Возвращает nullptr
```

<a id="sym-893858"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyContainer

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 68 · function

```
TArray<uint8> * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyContainer() const
```

AST · строки 68–76

```
70 Если (PropertyContainer)
72   Возвращает PropertyContainer
75 Возвращает nullptr
```

<a id="sym-893859"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 79 · function

```
void * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyData(const FProperty * InContainer,int32 InIdx) const
```

AST · строки 79–100

```
81 Ветка препроцессора — #if WITH_EDITOR
82   Если (bHasHandle)
84     Объявляет — TArray<void*> Data;
85     Объявляет — TSharedPtr<IPropertyHandle> InnerHandle = PropertyHandle;
87     Вызывает InnerHandle->AccessRawData(Data)
88     Вызывает check(Data.IsValidIndex(0))
90     Возвращает Data[0]
94 Если (PropertyContainer)
96   Возвращает PropertyContainer->GetData()
99 Возвращает PropertyData
```

<a id="sym-893860"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::Init

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 103 · function

```
void RemoteControlPropertyUtilities::FRCPropertyVariant::Init(int32 InSize)
```

AST · строки 103–119

```
105 Записывает в InSize значение InSize > 0 ? InSize : GetElementSize()
106 Если (!bHasHandle)
108   Если (PropertyContainer)
110     Вызывает PropertyContainer->SetNumZeroed(InSize)
111     Записывает в PropertyData значение PropertyContainer->GetData()
113   Иначе
115     Записывает в PropertyData значение FMemory::Malloc(InSize, GetProperty()->GetMinAlignment())
117   Записывает в NumElements значение 1
```

<a id="sym-893861"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetElementSize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 122 · function

```
int32 RemoteControlPropertyUtilities::FRCPropertyVariant::GetElementSize() const
```

AST · строки 122–139

```
124 Объявляет — int32 ElementSize = GetProperty()->GetSize();
125 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(GetProperty()))
127   Записывает в ElementSize значение ArrayProperty->Inner->GetSize()
129 Иначе
129   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(GetProperty()))
131     Записывает в ElementSize значение SetProperty->ElementProp->GetSize()
133   Иначе
133     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(GetProperty()))
135       Записывает в ElementSize значение MapProperty->ValueProp->GetSize()
138 Возвращает ElementSize
```

<a id="sym-893862"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::InferNum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 142 · function

```
void RemoteControlPropertyUtilities::FRCPropertyVariant::InferNum(const FRCPropertyVariant * InOtherProperty)
```

AST с фрагментами · строки 142–199

```
144 Объявляет — const FRCPropertyVariant* SrcVariant = InOtherProperty ? InOtherProperty : this;
146 Объявляет — const int32 ElementSize = SrcVariant->GetElementSize();
147 Объявляет — int32 TotalSize = ElementSize;
149 Если (SrcVariant->PropertyContainer != nullptr)
154   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SrcVariant->GetProperty()))
156     Объявляет — FScriptArrayHelper Helper(ArrayProperty, SrcVariant->GetPropertyData());
157     Записывает в NumElements значение Helper.Num()
158     Завершает вызов без значения
160   Иначе
160     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(SrcVariant->GetProperty()))
163     Иначе
163       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(SrcVariant->GetProperty()))
167 Ветка препроцессора — #if WITH_EDITOR
168   Объявляет — else if(SrcVariant->bHasHandle)
170   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = SrcVariant->PropertyHandle->AsArray())
172     Объявляет — uint32 N;
173     Если (ArrayHandle->GetNumElements(N) == FPropertyAccess::Success)
175       Записывает в NumElements значение N
176       Завершает вызов без значения
179   Иначе
179     Если (TSharedPtr<IPropertyHandleSet> SetHandle = SrcVariant->PropertyHandle->AsSet())
181       Объявляет — uint32 N;
182       Если (SetHandle->GetNumElements(N) == FPropertyAccess::Success)
184         Записывает в NumElements значение N
185         Завершает вызов без значения
188     Иначе
188       Если (TSharedPtr<IPropertyHandleMap> MapHandle = SrcVariant->PropertyHandle->AsMap())
190         Объявляет — uint32 N;
191         Если (MapHandle->GetNumElements(N) == FPropertyAccess::Success)
193           Записывает в NumElements значение N
194           Завершает вызов без значения
```

<a id="sym-893863"></a>

## RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 202 · function

```
FString * RemoteControlPropertyUtilities::FRCPropertyVariant::GetPropertyValue(const FProperty * InContainer,int32 InIdx) const
```

Границы Ctags · строки 202–205

```
204 Возвращает GetProperty<FStrProperty>()->GetPropertyValuePtr(GetPropertyData(InContainer, InIdx))
```

<a id="sym-893864"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 216 · function

```
TEnableIf<(TIsDerivedFrom<PropertyType,FProperty>::Value &&!std::is_same_v<PropertyType,FProperty> &&!std::is_same_v<PropertyType,FNumericProperty>)||std::is_same_v<PropertyType,FEnumProperty>,bool>::Type RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST · строки 216–273

```
218 Операция — using ValueType = typename TRemoteControlPropertyTypeTraits<PropertyType>::ValueType;
220 Объявляет — TArray<uint8>* SrcPropertyContainer = InSrc.GetPropertyContainer();
221 Вызывает checkf(SrcPropertyContainer != nullptr, TEXT("Deserialize requires Src to have a backing container."))
223 Вызывает OutDst.Init(InSrc.Size())
225 Объявляет — ValueType* DstCurrentValue = OutDst.GetPropertyValue<ValueType>();
226 Вызывает InSrc.GetProperty()->InitializeValue(DstCurrentValue)
228 Объявляет — const int32 SrcSize = InSrc.Size();
231 Если (OutDst.GetProperty()->GetElementSize() != SrcSize)
233   Если (const FNumericProperty* DstProperty = OutDst.GetProperty<FNumericProperty>())
236     Если (DstProperty->IsInteger())
238       Если (SrcSize == 1)
240         Объявляет — uint8* SrcValue = InSrc.GetPropertyValue<uint8>();
241         Если (SrcValue)
243           Вызывает DstProperty->SetIntPropertyValue(DstCurrentValue, static_cast<uint64>(*SrcValue))
244           Возвращает true
247       Иначе
247         Если (SrcSize == 2)
249           Объявляет — uint16* SrcValue = InSrc.GetPropertyValue<uint16>();
250           Если (SrcValue)
252             Вызывает DstProperty->SetIntPropertyValue(DstCurrentValue, static_cast<uint64>(*SrcValue))
253             Возвращает true
256         Иначе
256           Если (SrcSize == 4)
258             Объявляет — uint32* SrcValue = InSrc.GetPropertyValue<uint32>();
259             Если (SrcValue)
261               Вызывает DstProperty->SetIntPropertyValue(DstCurrentValue, static_cast<uint64>(*SrcValue))
262               Возвращает true
269 Объявляет — FMemoryReader Reader(*SrcPropertyContainer);
270 Вызывает InSrc.GetProperty()->SerializeItem(FStructuredArchiveFromArchive(Reader).GetSlot(), DstCurrentValue, nullptr)
272 Возвращает true
```

<a id="sym-893865"></a>

## RemoteControlPropertyUtilities::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 284 · function

```
TEnableIf<(TIsDerivedFrom<PropertyType,FProperty>::Value &&!std::is_same_v<PropertyType,FProperty> &&!std::is_same_v<PropertyType,FNumericProperty>)||std::is_same_v<PropertyType,FEnumProperty>,bool>::Type RemoteControlPropertyUtilities::Serialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST · строки 284–303

```
286 Операция — using ValueType = typename TRemoteControlPropertyTypeTraits<PropertyType>::ValueType;
288 Объявляет — ValueType* SrcValue = InSrc.GetPropertyValue<ValueType>();
290 Объявляет — TArray<uint8>* DstPropertyContainer = OutDst.GetPropertyContainer();
291 Вызывает checkf(DstPropertyContainer != nullptr, TEXT("Serialize requires Dst to have a backing container."))
293 Вызывает DstPropertyContainer->Empty()
294 Вызывает OutDst.Init(InSrc.GetProperty()->GetSize())
295 Вызывает InSrc.GetProperty()->InitializeValue(DstPropertyContainer->GetData())
297 Объявляет — FMemoryWriter Writer(*DstPropertyContainer);
298 Вызывает OutDst.GetProperty()->SerializeItem(FStructuredArchiveFromArchive(Writer).GetSlot(), SrcValue, nullptr)
300 Вызывает OutDst.InferNum(&InSrc)
302 Возвращает true
```

<a id="sym-893866"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 307 · function

```
bool RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST · строки 307–321

```
309 Операция — using ValueType = TRemoteControlPropertyTypeTraits<FBoolProperty>::ValueType;
311 Объявляет — TArray<uint8>* SrcPropertyContainer = InSrc.GetPropertyContainer();
312 Вызывает checkf(SrcPropertyContainer != nullptr, TEXT("Deserialize requires Src to have a backing container."))
314 Вызывает OutDst.Init(InSrc.Size())
316 Объявляет — const ValueType* SrcCurrentValue = InSrc.GetPropertyValue<ValueType>();
317 Объявляет — ValueType* DstCurrentValue = OutDst.GetPropertyValue<ValueType>();
318 Вызывает OutDst.GetProperty<FBoolProperty>()->SetPropertyValue(DstCurrentValue, *SrcCurrentValue)
320 Возвращает true
```

<a id="sym-893867"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 325 · function

```
bool RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST · строки 325–338

```
327 Объявляет — TArray<uint8>* SrcPropertyContainer = InSrc.GetPropertyContainer();
328 Вызывает checkf(SrcPropertyContainer != nullptr, TEXT("Deserialize requires Src to have a backing container."))
330 Вызывает OutDst.Init(InSrc.Size())
331 Объявляет — void* DstCurrentValue = OutDst.GetPropertyValue<void>();
332 Вызывает InSrc.GetProperty<FStructProperty>()->Struct->InitializeStruct(DstCurrentValue)
334 Объявляет — FMemoryReader Reader(*SrcPropertyContainer);
335 Вызывает InSrc.GetProperty()->SerializeItem(FStructuredArchiveFromArchive(Reader).GetSlot(), DstCurrentValue, nullptr)
337 Возвращает true
```

<a id="sym-893868"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 345 · function

```
TEnableIf<std::is_same_v<PropertyType,FProperty>||std::is_same_v<PropertyType,FNumericProperty>,bool>::Type RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST с фрагментами · строки 345–351

```
347 Объявляет — const FProperty* Property = OutDst.GetProperty();
348 Вызывает FOREACH_CAST_PROPERTY(Property, Deserialize<CastPropertyType>(InSrc, OutDst))
350 Возвращает true
```

<a id="sym-893869"></a>

## RemoteControlPropertyUtilities::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 358 · function

```
TEnableIf<std::is_same_v<PropertyType,FProperty>||std::is_same_v<PropertyType,FNumericProperty>,bool>::Type RemoteControlPropertyUtilities::Serialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST с фрагментами · строки 358–364

```
360 Объявляет — const FProperty* Property = InSrc.GetProperty();
361 Вызывает FOREACH_CAST_PROPERTY(Property, Serialize<CastPropertyType>(InSrc, OutDst))
363 Возвращает true
```

<a id="sym-893870"></a>

## RemoteControlPropertyUtilities::FindSetterArgument

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 366 · function

```
FProperty * RemoteControlPropertyUtilities::FindSetterArgument(UFunction * SetterFunction,const FProperty * PropertyToModify)
```

AST · строки 366–390

```
368 Объявляет — FProperty* SetterArgument = nullptr;
370 Если (!ensure(SetterFunction))
372   Возвращает nullptr
376 Цикл — for (TFieldIterator<FProperty> PropertyIt(SetterFunction); PropertyIt; ++PropertyIt)
378   Если (PropertyIt->HasAnyPropertyFlags(CPF_Parm) && !PropertyIt->HasAnyPropertyFlags(CPF_ReturnParm))
380     Если (PropertyIt->SameType(PropertyToModify))
382       Записывает в SetterArgument значение *PropertyIt
385     Выходит из ближайшего цикла или switch — break;
389 Возвращает SetterArgument
```

<a id="sym-893871"></a>

## RemoteControlPropertyUtilities::FindLightSetterFunctionInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 393 · function

```
FName RemoteControlPropertyUtilities::FindLightSetterFunctionInternal(const FProperty * Property,UClass * OwnerClass)
```

AST с фрагментами · строки 393–465

```
395 Объявляет — static const FName LightAffectDynamicIndirectLightingPropertyName = TEXT("bAffectDynamicIndirectLighting");
396 Объявляет — static const FName LightAffectTranslucentLightingPropertyName = TEXT("bAffectTranslucentLighting");
397 Объявляет — static const FName LightBloomMaxBrightnessPropertyName = TEXT("BloomMaxBrightness");
398 Объявляет — static const FName LightBloomScalePropertyName = TEXT("BloomScale");
399 Объявляет — static const FName LightBloomThresholdPropertyName = TEXT("BloomThreshold");
400 Объявляет — static const FName LightBloomTintPropertyName = TEXT("BloomTint");
401 Объявляет — static const FName LightColorPropertyName = TEXT("LightColor");
402 Объявляет — static const FName LightEnableLightShaftBloomPropertyName = TEXT("bEnableLightShaftBloom");
403 Объявляет — static const FName LightForceCachedShadowsForMovablePrimitivesPropertyName = TEXT("bForceCachedShadowsForMovablePrimitives");
404 Объявляет — static const FName LightFunctionDisabledBrightnessPropertyName = TEXT("LightFunctionDisabledBrightness");
405 Объявляет — static const FName LightFunctionFadeDistancePropertyName = TEXT("LightFunctionFadeDistance");
406 Объявляет — static const FName LightFunctionMaterialPropertyName = TEXT("LightFunctionMaterial");
407 Объявляет — static const FName LightFunctionScalePropertyName = TEXT("LightFunctionScale");
408 Объявляет — static const FName LightIESBrightnessScalePropertyName = TEXT("IESBrightnessScale");
409 Объявляет — static const FName LightIESTexturePropertyName = TEXT("IESTexture");
410 Объявляет — static const FName LightIndirectLightingIntensityPropertyName = TEXT("IndirectLightingIntensity");
411 Объявляет — static const FName LightIntensityPropertyName = TEXT("Intensity");
412 Объявляет — static const FName LightLightingChannelsPropertyName = TEXT("LightingChannels");
413 Объявляет — static const FName LightShadowBiasPropertyName = TEXT("ShadowBias");
414 Объявляет — static const FName LightShadowSlopeBiasPropertyName = TEXT("ShadowSlopeBias");
415 Объявляет — static const FName LightSpecularScalePropertyName = TEXT("SpecularScale");
416 Объявляет — static const FName LightDiffuseScalePropertyName = TEXT("DiffuseScale");
417 Объявляет — static const FName LightTemperaturePropertyName = TEXT("Temperature");
418 Объявляет — static const FName LightTransmissionPropertyName = TEXT("Transmission");
419 Объявляет — static const FName LightUseIESBrightnessPropertyName = TEXT("bUseIESBrightness");
420 Объявляет — static const FName LightUseTemperaturePropertyName = TEXT("bUseTemperature");
421 Объявляет — static const FName LightVolumetricScatteringIntensityPropertyName = TEXT("VolumetricScatteringIntensity");
423 Объявляет — static TMap<FName, FName> LightPropertiesToFunctions = { #if WITH_EDITOR // This is used by LightComponentDetails in place of the property, but only available in editor... { LightIntensityPropertyName, TEXT("SetLightBrightness") }, #else // ... so at runtime, use SetIntensity { LightIntensityPropertyName, TEXT("SetIntensity") }, #endif { LightAffectDynamicIndirectLightingPropertyName, TEXT("SetAffectDynamicIndirectLighting") }, { LightAffectTranslucentLightingPropertyName , TEXT("SetAffectTranslucentLighting") }, { LightBloomMaxBrightnessPropertyName, TEXT("SetBloomMaxBrightness") }, { LightBloomScalePropertyName, TEXT("SetBloomScale") }, { LightBloomThresholdPropertyName, TEXT("SetBloomThreshold") }, { LightBloomTintPropertyName, TEXT("SetBloomTint") }, { LightColorPropertyName, TEXT("SetLightFColor") }, // special case, setter needs to be same type as property { LightEnableLightShaftBloomPropertyName, TEXT("SetEnableLightShaftBloom") }, { LightForceCachedShadowsForMovablePrimitivesPropertyName, TEXT("SetForceCachedShadowsForMovablePrimitives") }, { LightFunctionDisabledBrightnessPropertyName, TEXT("SetLightFunctionDisabledBrightness") }, { LightFunctionFadeDistancePropertyName, TEXT("SetLightFunctionFadeDistance") }, { LightFunctionMaterialPropertyName, TEXT("SetLightFunctionMaterial") }, { LightFunctionScalePropertyName, TEXT("SetLightFunctionScale") }, { LightIESBrightnessScalePropertyName, TEXT("SetIESBrightnessScale") }, { LightIESTexturePropertyName, TEXT("SetIESTexture") }, { LightIndirectLightingIntensityPropertyName, TEXT("SetIndirectLightingIntensity") }, { LightLightingChannelsPropertyName, TEXT("SetLightingChannels") }, { LightShadowBiasPropertyName, TEXT("SetShadowBias") }, { LightShadowSlopeBiasPropertyName, TEXT("SetShadowSlopeBias") }, { LightSpecularScalePropertyName, TEXT("SetSpecularScale") }, { LightDiffuseScalePropertyName, TEXT("SetDiffuseScale") }, { LightTemperaturePropertyName, TEXT("SetTemperature") }, { LightTransmissionPropertyName, TEXT("SetTransmission") }, { LightUseIESBrightnessPropertyName, TEXT("SetUseIESBrightness") }, { LightUseTemperaturePropertyName, TEXT("SetUseTemperature") }, { LightVolumetricScatteringIntensityPropertyName, TEXT("SetVolumetricScatteringIntensity") }, };
459 Если (LightPropertiesToFunctions.Contains(Property->GetFName()))
461   Возвращает LightPropertiesToFunctions[Property->GetFName()]
464 Возвращает NAME_None
```

<a id="sym-893872"></a>

## RemoteControlPropertyUtilities::FindSetterFunctionInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 467 · function

```
UFunction * RemoteControlPropertyUtilities::FindSetterFunctionInternal(const FProperty * Property,UClass * OwnerClass)
```

AST · строки 467–551

```
470 Объявляет — const TWeakObjectPtr<UFunction> SetterPtr = CachedSetterFunctions.FindRef(Property);
471 Если (SetterPtr.IsValid())
473   Возвращает SetterPtr.Get()
476 Объявляет — static const FName RelativeLocationPropertyName = USceneComponent::GetRelativeLocationPropertyName();
477 Объявляет — static const FName RelativeRotationPropertyName = USceneComponent::GetRelativeRotationPropertyName();
478 Объявляет — static const FName RelativeScalePropertyName = USceneComponent::GetRelativeScale3DPropertyName();
480 Объявляет — static TMap<FName, FName> CommonPropertiesToFunctions = { { RelativeLocationPropertyName, "K2_SetRelativeLocation"}, { RelativeRotationPropertyName, "K2_SetRelativeRotation" }, { RelativeScalePropertyName, "SetRelativeScale3D" } };
486 Объявляет — FString SetterName;
487 Объявляет — UFunction* SetterFunction = nullptr;
488 Если (OwnerClass->IsChildOf<ULightComponent>())
490   Объявляет — const FName FoundSetterName = FindLightSetterFunctionInternal(Property, OwnerClass);
491   Если (!FoundSetterName.IsNone())
493     Записывает в SetterName значение FoundSetterName.ToString()
496 Ветка препроцессора — #if WITH_EDITOR
497   Если (SetterName.IsEmpty())
499     Записывает в SetterName значение Property->GetMetaData(*NAME_BlueprintSetter.ToString())
502   Если (!SetterName.IsEmpty())
504     Записывает в SetterFunction значение OwnerClass->FindFunctionByName(*SetterName)
506   Иначе
508     Если (CommonPropertiesToFunctions.Contains(Property->GetFName()))
510       Записывает в SetterFunction значение OwnerClass->FindFunctionByName(*CommonPropertiesToFunctions[Property->GetFName()].ToString())
515 Если (!SetterFunction)
517   Объявляет — FString PropertyName = Property->GetName();
518   Если (Property->IsA<FBoolProperty>())
520     Вызывает PropertyName.RemoveFromStart("b", ESearchCase::CaseSensitive)
523   Объявляет — static const TArray<FString> SetterPrefixes = { FString("Set"), FString("K2_Set"), FString("BP_Set") };
529   Перебор — for (const FString& Prefix : SetterPrefixes)
531     Объявляет — const FName SetterFunctionName = FName(Prefix + PropertyName);
532     Записывает в SetterFunction значение OwnerClass->FindFunctionByName(SetterFunctionName)
533     Если (SetterFunction)
535       Выходит из ближайшего цикла или switch — break;
540 Если (SetterFunction && FindSetterArgument(SetterFunction, Property))
542   Вызывает CachedSetterFunctions.Add(Property, SetterFunction)
544 Иначе
547   Записывает в SetterFunction значение nullptr
550 Возвращает SetterFunction
```

<a id="sym-893873"></a>

## RemoteControlPropertyUtilities::FindSetterFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 553 · function

```
UFunction * RemoteControlPropertyUtilities::FindSetterFunction(const FProperty * Property,UClass * OwnerClass)
```

AST · строки 553–573

```
556 Если (!ensure(Property) || !Property->GetOwnerClass())
558   Возвращает nullptr
561 Объявляет — UFunction* SetterFunction = nullptr;
562 Если (OwnerClass && OwnerClass != Property->GetOwnerClass())
564   Записывает в SetterFunction значение FindSetterFunctionInternal(Property, OwnerClass)
567 Если (!SetterFunction)
569   Записывает в SetterFunction значение FindSetterFunctionInternal(Property, Property->GetOwnerClass())
572 Возвращает SetterFunction
```

<a id="sym-893874"></a>

## RemoteControlPropertyUtilities::Deserialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 577 · function

```
bool RemoteControlPropertyUtilities::Deserialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST с фрагментами · строки 577–583

```
579 Объявляет — const FProperty* Property = OutDst.GetProperty();
580 Вызывает FOREACH_CAST_PROPERTY(Property, Deserialize<CastPropertyType>(InSrc, OutDst))
582 Возвращает true
```

<a id="sym-893875"></a>

## RemoteControlPropertyUtilities::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCPropertyUtilities.inl, строка 587 · function

```
bool RemoteControlPropertyUtilities::Serialize(const FRCPropertyVariant & InSrc,FRCPropertyVariant & OutDst)
```

AST с фрагментами · строки 587–593

```
589 Объявляет — const FProperty* Property = InSrc.GetProperty();
590 Вызывает FOREACH_CAST_PROPERTY(Property, Serialize<CastPropertyType>(InSrc, OutDst))
592 Возвращает true
```

<a id="sym-893876"></a>

## RemoteControlTypeTraits::Concepts::CNumerical::Requires

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 22 · prototype

```
decltype(std::is_same_v<typename TNumericLimits<T>::NumericType,T> &&!std::is_same_v<T,bool>) RemoteControlTypeTraits::Concepts::CNumerical::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-893877"></a>

## RemoteControlTypeTraits::Concepts::CPropertyValuePair::Requires

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 31 · prototype

```
decltype(TIsDerivedFrom<PropertyType,TProperty<ValueType,PropertyType>>::Value) RemoteControlTypeTraits::Concepts::CPropertyValuePair::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-893878"></a>

## RemoteControlTypeTraits::Concepts::CPropertyHasTCppType::Requires

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 38 · prototype

```
decltype(std::is_same_v<typename PropertyType::TCppType,void>) RemoteControlTypeTraits::Concepts::CPropertyHasTCppType::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-893879"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 110 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-893880"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 113 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-893881"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 116 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMin()
```

AST · строки 116–116

```
116 Возвращает TNumericLimits<Type>::Min()
```

<a id="sym-893882"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 119 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMax()
```

AST · строки 119–119

```
119 Возвращает TNumericLimits<Type>::Max()
```

<a id="sym-893883"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 122 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 122–122

```
122 Возвращает static_cast<Type>(0)
```

<a id="sym-893884"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 125 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 125–125

```
125 Возвращает static_cast<Type>(1)
```

<a id="sym-893885"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 136 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-893886"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 139 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-893887"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 141 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMin()
```

AST · строки 141–141

```
141 Возвращает static_cast<Type>(0.0)
```

<a id="sym-893888"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 143 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMax()
```

AST · строки 143–143

```
143 Возвращает static_cast<Type>(1.0)
```

<a id="sym-893889"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 145 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 145–145

```
145 Возвращает static_cast<Type>(0.0)
```

<a id="sym-893890"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 147 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 147–147

```
147 Возвращает static_cast<Type>(1.0)
```

<a id="sym-893891"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 161 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-893892"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 164 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–164

```
164 Возвращает true
```

<a id="sym-893893"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 176 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–176

```
176 Возвращает true
```

<a id="sym-893894"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 179 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–179

```
179 Возвращает true
```

<a id="sym-893895"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 190 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-893896"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 193 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–193

```
193 Возвращает true
```

<a id="sym-893897"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 205 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–205

```
205 Возвращает false
```

<a id="sym-893898"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 208 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–208

```
208 Возвращает true
```

<a id="sym-893899"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 210 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMin()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 210–210

```
210 Возвращает false
```

<a id="sym-893900"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 212 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMax()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 212–212

```
212 Возвращает true
```

<a id="sym-893901"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 214 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-893902"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 216 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-893903"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 227 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

AST · строки 227–227

```
227 Возвращает TRemoteControlTypeTraits<bool>::IsSupportedRangeType()
```

<a id="sym-893904"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 230 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

AST · строки 230–230

```
230 Возвращает TRemoteControlTypeTraits<bool>::IsSupportedMappingType()
```

<a id="sym-893905"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 233 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMin()
```

AST · строки 233–233

```
233 Возвращает TRemoteControlTypeTraits<bool>::DefaultRangeValueMin()
```

<a id="sym-893906"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 236 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMax()
```

AST · строки 236–236

```
236 Возвращает TRemoteControlTypeTraits<bool>::DefaultRangeValueMax()
```

<a id="sym-893907"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 239 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMin()
```

AST · строки 239–239

```
239 Возвращает TRemoteControlTypeTraits<bool>::DefaultMappingValueMin()
```

<a id="sym-893908"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 242 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMax()
```

AST · строки 242–242

```
242 Возвращает TRemoteControlTypeTraits<bool>::DefaultMappingValueMax()
```

<a id="sym-893909"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 254 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–254

```
254 Возвращает false
```

<a id="sym-893910"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 257 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 257–257

```
257 Возвращает true
```

<a id="sym-893911"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 259 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMin()
```

AST · строки 259–259

```
259 Возвращает {}
```

<a id="sym-893912"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 261 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMax()
```

AST · строки 261–261

```
261 Возвращает {}
```

<a id="sym-893913"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 263 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 263–263

```
263 Возвращает {}
```

<a id="sym-893914"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 265 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 265–265

```
265 Возвращает {}
```

<a id="sym-893915"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 276 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

AST · строки 276–276

```
276 Возвращает TRemoteControlTypeTraits<FString>::IsSupportedRangeType()
```

<a id="sym-893916"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 279 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

AST · строки 279–279

```
279 Возвращает TRemoteControlTypeTraits<FString>::IsSupportedMappingType()
```

<a id="sym-893917"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 282 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMin()
```

AST · строки 282–282

```
282 Возвращает TRemoteControlTypeTraits<FString>::DefaultRangeValueMin()
```

<a id="sym-893918"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 285 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMax()
```

AST · строки 285–285

```
285 Возвращает TRemoteControlTypeTraits<FString>::DefaultRangeValueMax()
```

<a id="sym-893919"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 288 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMin()
```

AST · строки 288–288

```
288 Возвращает TRemoteControlTypeTraits<FString>::DefaultMappingValueMin()
```

<a id="sym-893920"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 291 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMax()
```

AST · строки 291–291

```
291 Возвращает TRemoteControlTypeTraits<FString>::DefaultMappingValueMax()
```

<a id="sym-893921"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 301 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 301–301

```
301 Возвращает false
```

<a id="sym-893922"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 304 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 304–304

```
304 Возвращает true
```

<a id="sym-893923"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 306 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMin()
```

AST · строки 306–306

```
306 Возвращает {}
```

<a id="sym-893924"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 308 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMax()
```

AST · строки 308–308

```
308 Возвращает {}
```

<a id="sym-893925"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 310 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 310–310

```
310 Возвращает {}
```

<a id="sym-893926"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 312 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 312–312

```
312 Возвращает {}
```

<a id="sym-893927"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 323 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

AST · строки 323–323

```
323 Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedRangeType()
```

<a id="sym-893928"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 326 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

AST · строки 326–326

```
326 Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType()
```

<a id="sym-893929"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 329 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMin()
```

AST · строки 329–329

```
329 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMin()
```

<a id="sym-893930"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 332 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMax()
```

AST · строки 332–332

```
332 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMax()
```

<a id="sym-893931"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 335 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMin()
```

AST · строки 335–335

```
335 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMin()
```

<a id="sym-893932"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 338 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMax()
```

AST · строки 338–338

```
338 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax()
```

<a id="sym-893933"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 348 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 348–348

```
348 Возвращает false
```

<a id="sym-893934"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 351 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 351–351

```
351 Возвращает true
```

<a id="sym-893935"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 353 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMin()
```

AST · строки 353–353

```
353 Возвращает {}
```

<a id="sym-893936"></a>

## TRemoteControlTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 355 · function

```
Type TRemoteControlTypeTraits::DefaultRangeValueMax()
```

AST · строки 355–355

```
355 Возвращает {}
```

<a id="sym-893937"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 357 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 357–357

```
357 Возвращает {}
```

<a id="sym-893938"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 359 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 359–359

```
359 Возвращает {}
```

<a id="sym-893939"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 370 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

AST · строки 370–370

```
370 Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedRangeType()
```

<a id="sym-893940"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 373 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

AST · строки 373–373

```
373 Возвращает TRemoteControlTypeTraits<ValueType>::IsSupportedMappingType()
```

<a id="sym-893941"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 376 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMin()
```

AST · строки 376–376

```
376 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMin()
```

<a id="sym-893942"></a>

## TRemoteControlPropertyTypeTraits::DefaultRangeValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 379 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultRangeValueMax()
```

AST · строки 379–379

```
379 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultRangeValueMax()
```

<a id="sym-893943"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 382 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMin()
```

AST · строки 382–382

```
382 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMin()
```

<a id="sym-893944"></a>

## TRemoteControlPropertyTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 385 · function

```
ValueType TRemoteControlPropertyTypeTraits::DefaultMappingValueMax()
```

AST · строки 385–385

```
385 Возвращает TRemoteControlTypeTraits<ValueType>::DefaultMappingValueMax()
```

<a id="sym-893945"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 398 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 398–398

```
398 Возвращает false
```

<a id="sym-893946"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 401 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-893947"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 412 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–412

```
412 Возвращает false
```

<a id="sym-893948"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 415 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 415–415

```
415 Возвращает false
```

<a id="sym-893949"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 426 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 426–426

```
426 Возвращает false
```

<a id="sym-893950"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 429 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 429–429

```
429 Возвращает false
```

<a id="sym-893951"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 442 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 442–442

```
442 Возвращает false
```

<a id="sym-893952"></a>

## TRemoteControlPropertyTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 445 · function

```
bool TRemoteControlPropertyTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 445–445

```
445 Возвращает true
```

<a id="sym-893953"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 455 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 455–455

```
455 Возвращает false
```

<a id="sym-893954"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 458 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 458–458

```
458 Возвращает true
```

<a id="sym-893955"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 460 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 460–460

```
460 Возвращает Type::ZeroVector
```

<a id="sym-893956"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 462 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 462–462

```
462 Возвращает Type::OneVector
```

<a id="sym-893957"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 472 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 472–472

```
472 Возвращает false
```

<a id="sym-893958"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 475 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 475–475

```
475 Возвращает true
```

<a id="sym-893959"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 477 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 477–477

```
477 Возвращает Type::ZeroVector
```

<a id="sym-893960"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 479 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 479–479

```
479 Возвращает Type::UnitVector
```

<a id="sym-893961"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 489 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 489–489

```
489 Возвращает false
```

<a id="sym-893962"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 492 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 492–492

```
492 Возвращает true
```

<a id="sym-893963"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 494 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

Возвращает результат Type с аргументами EForceInit::ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает Type(EForceInit::ForceInitToZero)
```

<a id="sym-893964"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 496 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

Возвращает результат Type с аргументами 1.0f, 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–496

```
496 Возвращает Type(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-893965"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 506 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 506–506

```
506 Возвращает false
```

<a id="sym-893966"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 509 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 509–509

```
509 Возвращает true
```

<a id="sym-893967"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 511 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 511–511

```
511 Возвращает Type::ZeroRotator
```

<a id="sym-893968"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 513 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

Возвращает результат Type с аргументами 90.0f, 90.0f, 90.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–513

```
513 Возвращает Type(90.0f, 90.0f, 90.0f)
```

<a id="sym-893969"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 523 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 523–523

```
523 Возвращает false
```

<a id="sym-893970"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 526 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 526–526

```
526 Возвращает true
```

<a id="sym-893971"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 528 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

Возвращает результат Type с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает Type(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-893972"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 530 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 530–530

```
530 Возвращает Type::Identity
```

<a id="sym-893973"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 540 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 540–540

```
540 Возвращает false
```

<a id="sym-893974"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 543 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 543–543

```
543 Возвращает true
```

<a id="sym-893975"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 545 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 545–551

```
547 Возвращает Type( TRemoteControlTypeTraits<FRotator>::DefaultMappingValueMin(), TRemoteControlTypeTraits<FVector>::DefaultMappingValueMin(), TRemoteControlTypeTraits<FVector>::DefaultMappingValueMax())
```

<a id="sym-893976"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 553 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 553–559

```
555 Возвращает Type( TRemoteControlTypeTraits<FRotator>::DefaultMappingValueMax(), TRemoteControlTypeTraits<FVector>::DefaultMappingValueMax(), TRemoteControlTypeTraits<FVector>::DefaultMappingValueMax())
```

<a id="sym-893977"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 569 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 569–569

```
569 Возвращает false
```

<a id="sym-893978"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 572 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 572–572

```
572 Возвращает true
```

<a id="sym-893979"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 574 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 574–574

```
574 Возвращает Type::ZeroValue
```

<a id="sym-893980"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 576 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

Возвращает результат Type с аргументами 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–576

```
576 Возвращает Type(1, 1)
```

<a id="sym-893981"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 586 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 586–586

```
586 Возвращает false
```

<a id="sym-893982"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 589 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 589–589

```
589 Возвращает true
```

<a id="sym-893983"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 591 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 591–591

```
591 Возвращает Type::ZeroValue
```

<a id="sym-893984"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 593 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

Возвращает результат Type с аргументами 1, 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает Type(1, 1, 1)
```

<a id="sym-893985"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 603 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 603–603

```
603 Возвращает false
```

<a id="sym-893986"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 606 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 606–606

```
606 Возвращает true
```

<a id="sym-893987"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 608 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 608–613

```
610 Возвращает Type( TRemoteControlTypeTraits<FVector>::DefaultMappingValueMin(), TRemoteControlTypeTraits<FVector>::DefaultMappingValueMax())
```

<a id="sym-893988"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 615 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 615–620

```
617 Возвращает Type( TRemoteControlTypeTraits<FVector>::DefaultMappingValueMax(), TRemoteControlTypeTraits<FVector>::DefaultMappingValueMax() * 2.0f)
```

<a id="sym-893989"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 630 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 630–630

```
630 Возвращает false
```

<a id="sym-893990"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 633 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 633–633

```
633 Возвращает true
```

<a id="sym-893991"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 635 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 635–640

```
637 Возвращает Type( TRemoteControlTypeTraits<FVector2D>::DefaultMappingValueMin(), TRemoteControlTypeTraits<FVector2D>::DefaultMappingValueMax())
```

<a id="sym-893992"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 642 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 642–647

```
644 Возвращает Type( TRemoteControlTypeTraits<FVector2D>::DefaultMappingValueMax(), TRemoteControlTypeTraits<FVector2D>::DefaultMappingValueMax() * 2.0f)
```

<a id="sym-893993"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 657 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 657–657

```
657 Возвращает false
```

<a id="sym-893994"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 660 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 660–660

```
660 Возвращает true
```

<a id="sym-893995"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 662 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 662–662

```
662 Возвращает Type(TRemoteControlTypeTraits<FBox>::DefaultMappingValueMin())
```

<a id="sym-893996"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 664 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 664–664

```
664 Возвращает Type(TRemoteControlTypeTraits<FBox>::DefaultMappingValueMax())
```

<a id="sym-893997"></a>

## TRemoteControlTypeTraits::IsSupportedRangeType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 674 · function

```
bool TRemoteControlTypeTraits::IsSupportedRangeType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 674–674

```
674 Возвращает false
```

<a id="sym-893998"></a>

## TRemoteControlTypeTraits::IsSupportedMappingType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 677 · function

```
bool TRemoteControlTypeTraits::IsSupportedMappingType()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 677–677

```
677 Возвращает true
```

<a id="sym-893999"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMin

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 679 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMin()
```

AST · строки 679–684

```
681 Возвращает Type(TRemoteControlTypeTraits<uint8>::DefaultMappingValueMin(), TRemoteControlTypeTraits<uint8>::DefaultMappingValueMin(), TRemoteControlTypeTraits<uint8>::DefaultMappingValueMin())
```

<a id="sym-894000"></a>

## TRemoteControlTypeTraits::DefaultMappingValueMax

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/Public/RCTypeTraits.h, строка 686 · function

```
Type TRemoteControlTypeTraits::DefaultMappingValueMax()
```

AST · строки 686–692

```
689 Возвращает Type(TRemoteControlTypeTraits<uint8>::DefaultRangeValueMax(), TRemoteControlTypeTraits<uint8>::DefaultRangeValueMax(), TRemoteControlTypeTraits<uint8>::DefaultRangeValueMax())
```

